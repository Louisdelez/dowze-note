//! Entrée du direct par la **prise PCM** de `nb-audio` (`nb_audio::tap`), avec le fichier Ogg du
//! flux en secours.
//!
//! La prise livre des blocs mono 48 kHz horodatés par leur position dans le fichier, environ
//! 10 ms après la capture, alors que le fichier Ogg ne grandit que d'une page par seconde.
//! [`TapFeed`] les convertit en 16 kHz, continu et **aligné sur les ms du fichier** (les temps
//! de la transcription restent ceux de l'asset) :
//!
//! * trou (blocs jetés parce que l'abonné était en retard, ou abonnement en cours
//!   d'enregistrement) : comblé depuis l'Ogg dès que la page correspondante est écrite (≤ ~1 s) ;
//!   sans Ogg, ou si l'Ogg ne l'a toujours pas après [`GAP_WAIT_MS`], par du silence ;
//! * prise muette pendant plus de [`TAP_STALL_MS`] alors que l'enregistrement continue : bascule
//!   sur le suivi du fichier Ogg (même chemin qu'avant la prise) ; la prise reprend la main dès
//!   qu'elle redonne des blocs.

use std::collections::VecDeque;

use nb_audio::tap::{PcmBlockInfo, PcmTapReader};

use crate::pcm::{OggTail, Resampler16k};

/// Attente maximale de l'Ogg pour combler un trou avant de le remplir de silence (ms).
pub const GAP_WAIT_MS: u64 = 2_500;
/// Prise muette au-delà de ce délai : l'Ogg prend le relais (ms).
pub const TAP_STALL_MS: u64 = 1_500;

/// Provenance de l'audio livré (ms à 16 kHz).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TapFeedStats {
    /// Audio venu de la prise.
    pub tap_ms: u64,
    /// Audio venu du fichier Ogg (rattrapage, trous, secours).
    pub ogg_ms: u64,
    /// Silence inséré (trou introuvable).
    pub silence_ms: u64,
    /// Blocs jetés par la prise (abonné en retard).
    pub dropped_blocks: u64,
}

/// Entrée 16 kHz du direct.
pub struct TapFeed {
    reader: PcmTapReader,
    ogg: Option<OggTail>,
    rs: Resampler16k,
    pending: VecDeque<(PcmBlockInfo, Vec<f32>)>,
    scratch: Vec<f32>,
    /// Prochaine position du fichier à livrer (échantillons 48 kHz).
    pos48: u64,
    /// PCM 16 kHz de l'Ogg non encore livré, et position (16 kHz) de son premier échantillon.
    ogg_buf: Vec<f32>,
    ogg_pos16: u64,
    last_tap_ms: Option<u64>,
    gap_since: Option<u64>,
    stats: TapFeedStats,
}

impl std::fmt::Debug for TapFeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TapFeed").field("pos48", &self.pos48).field("stats", &self.stats).finish()
    }
}

impl TapFeed {
    /// Prise seule, ou avec l'Ogg du flux (`OggTail`) en secours.
    pub fn new(reader: PcmTapReader, ogg: Option<OggTail>) -> Self {
        TapFeed {
            reader,
            ogg,
            rs: Resampler16k::new(nb_audio::pcm::SAMPLE_RATE),
            pending: VecDeque::new(),
            scratch: Vec::new(),
            pos48: 0,
            ogg_buf: Vec::new(),
            ogg_pos16: 0,
            last_tap_ms: None,
            gap_since: None,
            stats: TapFeedStats::default(),
        }
    }

    /// Provenance de l'audio livré.
    pub fn stats(&self) -> TapFeedStats {
        TapFeedStats { dropped_blocks: self.reader.dropped_blocks(), ..self.stats }
    }

    /// Position atteinte dans le fichier (ms).
    pub fn position_ms(&self) -> u64 {
        self.pos48 / 48
    }

    /// L'enregistrement est arrêté et tout a été livré.
    pub fn is_finished(&self) -> bool {
        self.reader.is_finished() && self.pending.is_empty()
    }

    /// Ajoute à `out` le PCM 16 kHz disponible. `now_ms` : horloge monotone de l'appelant.
    pub fn poll(&mut self, now_ms: u64, out: &mut Vec<f32>) {
        // 1. Blocs de la prise.
        loop {
            self.scratch.clear();
            let Some(h) = self.reader.read_block(&mut self.scratch) else { break };
            self.pending.push_back((h, std::mem::take(&mut self.scratch)));
            self.last_tap_ms = Some(now_ms);
        }
        // 2. Pages Ogg nouvelles.
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(t) = self.ogg.as_mut() {
            if let Ok(pcm) = t.poll() {
                self.ogg_buf.extend_from_slice(&pcm);
            }
        }
        // 3. Livraison, dans l'ordre du fichier.
        loop {
            let Some((h, _)) = self.pending.front() else {
                let stalled = self.last_tap_ms.is_none_or(|t| now_ms.saturating_sub(t) > TAP_STALL_MS);
                if stalled && !self.reader.is_finished() {
                    self.take_ogg(u64::MAX, out);
                }
                break;
            };
            let h = *h;
            if h.end_sample() <= self.pos48 {
                self.pending.pop_front();
                continue;
            }
            if h.file_sample <= self.pos48 {
                let Some((_, data)) = self.pending.pop_front() else { break };
                let skip = (self.pos48 - h.file_sample) as usize;
                let before = out.len();
                self.rs.process(&data[skip..], 1, out);
                self.stats.tap_ms += ((out.len() - before) / 16) as u64;
                self.pos48 = h.end_sample();
                self.gap_since = None;
                continue;
            }
            // Trou [pos48, h.file_sample) : l'Ogg d'abord, le silence en dernier recours.
            self.take_ogg(h.file_sample, out);
            if self.pos48 >= h.file_sample {
                continue;
            }
            let since = *self.gap_since.get_or_insert(now_ms);
            if self.ogg.is_none() || now_ms.saturating_sub(since) > GAP_WAIT_MS {
                let n = ((h.file_sample - self.pos48) / 3) as usize;
                out.resize(out.len() + n, 0.0);
                self.stats.silence_ms += (n / 16) as u64;
                self.pos48 = h.file_sample;
                self.gap_since = None;
                continue;
            }
            break;
        }
        // L'Ogg déjà dépassé par la prise n'a plus d'utilité.
        let pos16 = self.pos48 / 3;
        if pos16 > self.ogg_pos16 {
            let drop = ((pos16 - self.ogg_pos16) as usize).min(self.ogg_buf.len());
            self.ogg_buf.drain(..drop);
            self.ogg_pos16 += drop as u64;
        }
    }

    /// Livre l'Ogg de `pos48` jusqu'à `until48` (exclu) dans la limite de ce qui est décodé.
    fn take_ogg(&mut self, until48: u64, out: &mut Vec<f32>) {
        if self.ogg.is_none() {
            return;
        }
        let from16 = self.pos48 / 3;
        if from16 < self.ogg_pos16 {
            return;
        }
        let avail_end16 = self.ogg_pos16 + self.ogg_buf.len() as u64;
        let end16 = avail_end16.min(until48 / 3);
        if end16 <= from16 {
            return;
        }
        let a = (from16 - self.ogg_pos16) as usize;
        let b = (end16 - self.ogg_pos16) as usize;
        out.extend_from_slice(&self.ogg_buf[a..b]);
        self.stats.ogg_ms += ((b - a) / 16) as u64;
        self.pos48 = end16 * 3;
        self.ogg_buf.drain(..b);
        self.ogg_pos16 = end16;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_audio::tap::pcm_tap;

    #[test]
    fn contiguous_blocks_and_silence_for_gaps() {
        let (mut tap, rd) = pcm_tap(48_000);
        let mut feed = TapFeed::new(rd, None);
        tap.push(0, 0, &[0.5; 4_800]);
        // Trou de 100 ms (bloc jeté), puis la suite.
        tap.push(9_600, 200, &[0.5; 4_800]);
        let mut out = Vec::new();
        feed.poll(0, &mut out);
        // 300 ms de fichier → 4 800 échantillons à 16 kHz (à l'anticipation du filtre près).
        assert!((out.len() as i64 - 4_800).abs() <= 16, "{}", out.len());
        assert_eq!(feed.position_ms(), 300);
        let st = feed.stats();
        assert_eq!(st.silence_ms, 100);
        assert!(out[1_700..1_800].iter().all(|&x| x == 0.0));
        drop(tap);
        feed.poll(10, &mut out);
        assert!(feed.is_finished());
    }
}
