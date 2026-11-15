//! Prise PCM en direct (« tap ») : les blocs **mono 48 kHz** enregistrés, au fil de la capture,
//! pour la transcription en direct (`nb-transcribe`) ou tout autre abonné non temps réel.
//!
//! * Côté producteur (fil d'encodage natif, rappel du worklet Web) : aucune allocation, aucun
//!   verrou. Deux tampons circulaires `rtrb` préalloués : les échantillons et les en-têtes de bloc.
//! * Si l'abonné est en retard et qu'un bloc ne tient pas, le bloc **entier** est jeté et compté
//!   ([`PcmTapReader::dropped_blocks`], [`PcmTapReader::dropped_samples`]). L'abonné voit le trou
//!   grâce à la position de fichier de chaque bloc et peut le combler par du silence.
//! * Horodatage : position dans le **fichier** (échantillons à 48 kHz, la même que l'Ogg écrit)
//!   et instant sur l'**horloge audio de la note** (`start_time + position`, ms). Les pauses ne
//!   produisent rien (comme dans le fichier).
//!
//! Le bloc part au moment où la session le reçoit (≈ 10 ms après la capture en natif), au lieu
//! d'attendre la page Ogg d'une seconde.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use crate::pcm::SAMPLE_RATE;

/// Capacité par défaut : 10 s à 48 kHz.
pub const DEFAULT_TAP_CAPACITY: usize = 48_000 * 10;
/// En-têtes de blocs en attente au plus.
const MAX_BLOCKS: usize = 4096;

/// En-tête d'un bloc.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PcmBlockInfo {
    /// Fréquence (toujours [`SAMPLE_RATE`]).
    pub rate: u32,
    /// Position du premier échantillon dans le fichier (échantillons à 48 kHz).
    pub file_sample: u64,
    /// Instant du premier échantillon sur l'horloge audio de la note (ms Unix).
    pub clock_ms: i64,
    /// Nombre d'échantillons.
    pub len: u32,
}

impl PcmBlockInfo {
    /// Position du premier échantillon dans le fichier (ms).
    pub fn file_ms(&self) -> u64 {
        self.file_sample * 1000 / self.rate as u64
    }

    /// Position qui suit le bloc (échantillons).
    pub fn end_sample(&self) -> u64 {
        self.file_sample + self.len as u64
    }
}

#[derive(Debug, Default)]
struct Shared {
    dropped_blocks: AtomicU64,
    dropped_samples: AtomicU64,
    closed: AtomicBool,
}

/// Côté producteur (dans la session d'enregistrement).
pub struct PcmTap {
    data: rtrb::Producer<f32>,
    heads: rtrb::Producer<PcmBlockInfo>,
    shared: Arc<Shared>,
}

impl std::fmt::Debug for PcmTap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PcmTap").field("free", &self.data.slots()).finish()
    }
}

/// Côté abonné.
pub struct PcmTapReader {
    data: rtrb::Consumer<f32>,
    heads: rtrb::Consumer<PcmBlockInfo>,
    shared: Arc<Shared>,
}

impl std::fmt::Debug for PcmTapReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PcmTapReader").field("pending", &self.data.slots()).field("dropped_blocks", &self.dropped_blocks()).finish()
    }
}

/// Crée une prise de `capacity` échantillons (préalloués ici, hors du fil audio).
pub fn pcm_tap(capacity: usize) -> (PcmTap, PcmTapReader) {
    let (dp, dc) = rtrb::RingBuffer::new(capacity.max(1));
    let (hp, hc) = rtrb::RingBuffer::new(MAX_BLOCKS);
    let shared = Arc::new(Shared::default());
    (PcmTap { data: dp, heads: hp, shared: shared.clone() }, PcmTapReader { data: dc, heads: hc, shared })
}

impl PcmTap {
    /// Publie un bloc. Sans allocation ni attente ; renvoie `false` si le bloc a été jeté
    /// (abonné en retard) ou si l'abonné a disparu.
    pub fn push(&mut self, file_sample: u64, clock_ms: i64, pcm: &[f32]) -> bool {
        if pcm.is_empty() {
            return true;
        }
        if self.data.is_abandoned() {
            return false;
        }
        if self.data.slots() < pcm.len() || self.heads.slots() == 0 || pcm.len() > u32::MAX as usize {
            self.shared.dropped_blocks.fetch_add(1, Ordering::Relaxed);
            self.shared.dropped_samples.fetch_add(pcm.len() as u64, Ordering::Relaxed);
            return false;
        }
        let Ok(chunk) = self.data.write_chunk_uninit(pcm.len()) else { return false };
        chunk.fill_from_iter(pcm.iter().copied());
        // L'en-tête est publié après les données : l'abonné ne lit jamais un bloc incomplet.
        let _ = self.heads.push(PcmBlockInfo { rate: SAMPLE_RATE, file_sample, clock_ms, len: pcm.len() as u32 });
        true
    }

    /// L'abonné a fermé sa prise : le producteur peut la retirer.
    pub fn is_abandoned(&self) -> bool {
        self.data.is_abandoned()
    }
}

impl Drop for PcmTap {
    fn drop(&mut self) {
        self.shared.closed.store(true, Ordering::Release);
    }
}

impl PcmTapReader {
    /// Lit le bloc suivant : ajoute ses échantillons à `out` et rend son en-tête.
    pub fn read_block(&mut self, out: &mut Vec<f32>) -> Option<PcmBlockInfo> {
        let head = self.heads.pop().ok()?;
        let n = head.len as usize;
        match self.data.read_chunk(n) {
            Ok(c) => {
                let (a, b) = c.as_slices();
                out.extend_from_slice(a);
                out.extend_from_slice(b);
                c.commit_all();
                Some(head)
            }
            // Impossible tant que les en-têtes suivent les données ; prudence.
            Err(_) => None,
        }
    }

    /// Lit tous les blocs disponibles.
    pub fn drain(&mut self, out: &mut Vec<f32>) -> Vec<PcmBlockInfo> {
        let mut v = Vec::new();
        while let Some(h) = self.read_block(out) {
            v.push(h);
        }
        v
    }

    /// Blocs jetés depuis l'abonnement.
    pub fn dropped_blocks(&self) -> u64 {
        self.shared.dropped_blocks.load(Ordering::Relaxed)
    }

    /// Échantillons jetés depuis l'abonnement.
    pub fn dropped_samples(&self) -> u64 {
        self.shared.dropped_samples.load(Ordering::Relaxed)
    }

    /// Le producteur est fermé (enregistrement arrêté) et tout a été lu.
    pub fn is_finished(&self) -> bool {
        self.shared.closed.load(Ordering::Acquire) && self.heads.is_empty()
    }
}

/// Ensemble des prises d'une session (plusieurs abonnés possibles).
#[derive(Debug, Default)]
pub struct TapSet {
    taps: Vec<PcmTap>,
}

impl TapSet {
    /// Ajoute une prise.
    pub fn add(&mut self, tap: PcmTap) {
        self.taps.push(tap);
    }

    /// Nombre de prises actives.
    pub fn len(&self) -> usize {
        self.taps.len()
    }

    /// Aucune prise.
    pub fn is_empty(&self) -> bool {
        self.taps.is_empty()
    }

    /// Publie vers toutes les prises ; retire celles dont l'abonné a disparu (hors fil audio
    /// temps réel : `retain` ne réalloue pas).
    pub fn publish(&mut self, file_sample: u64, clock_ms: i64, pcm: &[f32]) {
        for t in &mut self.taps {
            t.push(file_sample, clock_ms, pcm);
        }
        self.taps.retain(|t| !t.is_abandoned());
    }

    /// Ferme toutes les prises (fin d'enregistrement).
    pub fn close(&mut self) {
        self.taps.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_in_order_with_timestamps() {
        let (mut tap, mut rd) = pcm_tap(1000);
        assert!(tap.push(0, 1_000, &[0.1; 480]));
        assert!(tap.push(480, 1_010, &[0.2; 480]));
        let mut out = Vec::new();
        let heads = rd.drain(&mut out);
        assert_eq!(out.len(), 960);
        assert_eq!(heads[1], PcmBlockInfo { rate: 48_000, file_sample: 480, clock_ms: 1_010, len: 480 });
        assert_eq!(heads[1].file_ms(), 10);
        assert!(!rd.is_finished());
        drop(tap);
        assert!(rd.is_finished());
    }

    #[test]
    fn slow_consumer_drops_whole_blocks() {
        let (mut tap, mut rd) = pcm_tap(1000);
        assert!(tap.push(0, 0, &[0.0; 600]));
        assert!(!tap.push(600, 12, &[0.0; 600])); // ne tient pas : jeté
        assert_eq!((rd.dropped_blocks(), rd.dropped_samples()), (1, 600));
        let mut out = Vec::new();
        assert_eq!(rd.read_block(&mut out).unwrap().len, 600);
        assert!(tap.push(1200, 25, &[0.0; 600]));
        let h = rd.read_block(&mut out).unwrap();
        // Le trou est visible par la position de fichier.
        assert_eq!(h.file_sample, 1200);
    }

    #[test]
    fn abandoned_reader_is_removed() {
        let mut set = TapSet::default();
        let (t, rd) = pcm_tap(100);
        set.add(t);
        drop(rd);
        set.publish(0, 0, &[0.0; 10]);
        assert!(set.is_empty());
    }
}
