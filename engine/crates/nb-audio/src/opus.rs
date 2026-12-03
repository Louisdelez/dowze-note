//! Encodage Opus pur Rust (`ropus`, portage bit à bit de la référence xiph) et en-têtes
//! RFC 7845 (`OpusHead`, `OpusTags`).
//!
//! Réglages Dowze Note : mono, 48 kHz, trames de 20 ms, **64 kbit/s** VBR (débit observé côté Web,
//! `persistance.md` §8.1), application « Audio » (fidélité de forme d'onde ; la voix reste signalée par `Signal::Voice`), complexité 8, DTX coupé (une trame par
//! 20 ms, la durée du fichier reste exacte).

use ropus::{Application, Bitrate, Channels, Encoder, Signal};

use crate::error::{AudioError, Result};
use crate::pcm::SAMPLE_RATE;

/// Durée d'une trame (ms).
pub const FRAME_MS: u64 = 20;
/// Échantillons par trame à 48 kHz.
pub const FRAME_SAMPLES: usize = 960;
/// Débit cible (bit/s).
pub const BITRATE: u32 = 64_000;
/// Taille maximale d'un paquet.
pub const MAX_PACKET: usize = 4000;
/// Fournisseur inscrit dans `OpusTags`.
pub const VENDOR: &str = "Dowze Note nb-audio (ropus)";

/// Encodeur Opus mono 48 kHz qui découpe un flux PCM continu en trames de 20 ms.
pub struct OpusEncoder {
    enc: Encoder,
    pending: Vec<f32>,
    out: Vec<u8>,
    /// Échantillons réels reçus (hors bourrage final).
    samples_in: u64,
}

impl std::fmt::Debug for OpusEncoder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpusEncoder").field("pending", &self.pending.len()).field("samples_in", &self.samples_in).finish()
    }
}

/// Paquet Opus produit : octets et nombre d'échantillons (48 kHz) qu'il représente.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpusPacket {
    /// Octets du paquet.
    pub data: Vec<u8>,
    /// Échantillons décodés par paquet (960 pour 20 ms).
    pub samples: u32,
}

impl OpusEncoder {
    /// Encodeur aux réglages Dowze Note.
    pub fn new() -> Result<Self> {
        Self::with_bitrate(BITRATE)
    }

    /// Encodeur à un débit donné (bit/s).
    pub fn with_bitrate(bitrate: u32) -> Result<Self> {
        let enc = Encoder::builder(SAMPLE_RATE, Channels::Mono, Application::Audio)
            .bitrate(Bitrate::Bits(bitrate))
            .complexity(8)
            .signal(Signal::Voice)
            .vbr(true)
            .dtx(false)
            .build()
            .map_err(|e| AudioError::Codec(format!("{e:?}")))?;
        Ok(OpusEncoder { enc, pending: Vec::with_capacity(FRAME_SAMPLES), out: vec![0; MAX_PACKET], samples_in: 0 })
    }

    /// Décalage d'encodeur à écrire dans `OpusHead` (`pre-skip`, échantillons à 48 kHz).
    pub fn pre_skip(&self) -> u16 {
        self.enc.lookahead() as u16
    }

    /// Échantillons réels reçus depuis la création.
    pub fn samples_in(&self) -> u64 {
        self.samples_in
    }

    /// Ajoute du PCM mono 48 kHz ; renvoie les paquets complets.
    pub fn push(&mut self, pcm: &[f32], out: &mut Vec<OpusPacket>) -> Result<()> {
        self.samples_in += pcm.len() as u64;
        let mut rest = pcm;
        while !rest.is_empty() {
            let take = (FRAME_SAMPLES - self.pending.len()).min(rest.len());
            self.pending.extend_from_slice(&rest[..take]);
            rest = &rest[take..];
            if self.pending.len() == FRAME_SAMPLES {
                out.push(self.encode_pending()?);
            }
        }
        Ok(())
    }

    /// Termine le flux : pousse `pre-skip` échantillons de silence (l'anticipation de
    /// l'encodeur retient encore les derniers échantillons réels), complète la dernière trame et
    /// l'encode. La granule finale vaut alors `pre-skip + samples_in()`.
    pub fn finish(&mut self, out: &mut Vec<OpusPacket>) -> Result<()> {
        let mut tail = self.pre_skip() as usize;
        while tail > 0 {
            let take = (FRAME_SAMPLES - self.pending.len()).min(tail);
            self.pending.resize(self.pending.len() + take, 0.0);
            tail -= take;
            if self.pending.len() == FRAME_SAMPLES {
                out.push(self.encode_pending()?);
            }
        }
        if !self.pending.is_empty() {
            self.pending.resize(FRAME_SAMPLES, 0.0);
            out.push(self.encode_pending()?);
        }
        Ok(())
    }

    fn encode_pending(&mut self) -> Result<OpusPacket> {
        let n = self.enc.encode_float(&self.pending, &mut self.out).map_err(|e| AudioError::Codec(format!("{e:?}")))?;
        self.pending.clear();
        Ok(OpusPacket { data: self.out[..n].to_vec(), samples: FRAME_SAMPLES as u32 })
    }
}

/// En-tête `OpusHead` (RFC 7845 §5.1), famille de projection 0.
pub fn opus_head(channels: u8, pre_skip: u16, input_rate: u32) -> Vec<u8> {
    let mut h = Vec::with_capacity(19);
    h.extend_from_slice(b"OpusHead");
    h.push(1);
    h.push(channels);
    h.extend_from_slice(&pre_skip.to_le_bytes());
    h.extend_from_slice(&input_rate.to_le_bytes());
    h.extend_from_slice(&0i16.to_le_bytes());
    h.push(0);
    h
}

/// Lit `pre-skip` et le nombre de canaux d'un `OpusHead`.
pub fn parse_opus_head(h: &[u8]) -> Option<(u8, u16)> {
    if h.len() < 19 || &h[..8] != b"OpusHead" {
        return None;
    }
    Some((h[9], u16::from_le_bytes([h[10], h[11]])))
}

/// En-tête `OpusTags` (RFC 7845 §5.2) avec des commentaires `CLÉ=valeur`.
pub fn opus_tags(vendor: &str, comments: &[(&str, &str)]) -> Vec<u8> {
    let mut t = Vec::new();
    t.extend_from_slice(b"OpusTags");
    t.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
    t.extend_from_slice(vendor.as_bytes());
    t.extend_from_slice(&(comments.len() as u32).to_le_bytes());
    for (k, v) in comments {
        let c = format!("{k}={v}");
        t.extend_from_slice(&(c.len() as u32).to_le_bytes());
        t.extend_from_slice(c.as_bytes());
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcm::sine;

    #[test]
    fn frames_of_twenty_ms() {
        let mut e = OpusEncoder::new().unwrap();
        let mut p = Vec::new();
        e.push(&sine(440.0, 0.3, 48_000, 48_000 + 100), &mut p).unwrap();
        assert_eq!(p.len(), 50);
        e.finish(&mut p).unwrap();
        // 100 + pre-skip (312) échantillons restants → une trame.
        assert_eq!(p.len(), 51);
        assert!(p.iter().all(|x| x.samples == 960 && !x.data.is_empty()));
        // ≈ 64 kbit/s : environ 160 octets par trame en moyenne (VBR).
        let avg = p.iter().map(|x| x.data.len()).sum::<usize>() / p.len();
        assert!((60..=320).contains(&avg), "{avg}");
        assert!(e.pre_skip() > 0);
    }

    #[test]
    fn head_round_trip() {
        let h = opus_head(1, 312, 48_000);
        assert_eq!(h.len(), 19);
        assert_eq!(parse_opus_head(&h), Some((1, 312)));
    }
}
