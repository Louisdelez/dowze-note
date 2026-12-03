//! Conteneur Ogg (RFC 3533) pour Opus (RFC 7845) : écriture incrémentale résistante aux
//! plantages, lecture des pages et réparation d'un fichier tronqué.
//!
//! Écriture : une page par seconde (50 paquets de 20 ms), écrite et vidée vers le système à
//! chaque page. Un plantage du processus perd donc au plus ~1 s d'audio ; une coupure de courant
//! au plus l'intervalle de synchronisation disque choisi par l'appelant
//! ([`crate::session::FSYNC_EVERY_PAGES`]). Le dernier paquet est toujours retenu jusqu'à la page
//! suivante pour que la page finale (`EOS`) porte au moins un paquet et la position de fin
//! exacte (rognage de la dernière trame).
//!
//! Réparation : [`recover`] garde le plus long préfixe de pages valides (CRC vérifié), coupe le
//! reste et pose le drapeau `EOS` sur la dernière page.

use std::io::Write;

use crate::error::{AudioError, Result};
use crate::opus::{opus_head, opus_tags, parse_opus_head, OpusPacket, VENDOR};
use crate::pcm::SAMPLE_RATE;

/// Drapeau « suite d'un paquet ».
pub const FLAG_CONTINUED: u8 = 0x01;
/// Drapeau « début de flux ».
pub const FLAG_BOS: u8 = 0x02;
/// Drapeau « fin de flux ».
pub const FLAG_EOS: u8 = 0x04;
/// Paquets par page (1 s de trames de 20 ms).
pub const PACKETS_PER_PAGE: usize = 50;
/// Type MIME des enregistrements Dowze Note.
pub const MIME_OGG_OPUS: &str = "audio/ogg; codecs=opus";

const CRC_TABLE: [u32; 256] = {
    let mut t = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut r = (i as u32) << 24;
        let mut j = 0;
        while j < 8 {
            r = if r & 0x8000_0000 != 0 { (r << 1) ^ 0x04c1_1db7 } else { r << 1 };
            j += 1;
        }
        t[i] = r;
        i += 1;
    }
    t
};

/// CRC-32 Ogg (polynôme 0x04c11db7, sans réflexion, valeur initiale 0).
pub fn crc32(data: &[u8]) -> u32 {
    data.iter().fold(0u32, |crc, &b| (crc << 8) ^ CRC_TABLE[(((crc >> 24) as u8) ^ b) as usize])
}

/// Construit une page Ogg à partir de paquets **complets**.
pub fn build_page(flags: u8, granule: i64, serial: u32, seq: u32, packets: &[&[u8]]) -> Vec<u8> {
    let mut lacing = Vec::new();
    for p in packets {
        let mut n = p.len();
        while n >= 255 {
            lacing.push(255u8);
            n -= 255;
        }
        lacing.push(n as u8);
    }
    debug_assert!(lacing.len() <= 255, "trop de segments pour une page");
    let body: usize = packets.iter().map(|p| p.len()).sum();
    let mut page = Vec::with_capacity(27 + lacing.len() + body);
    page.extend_from_slice(b"OggS");
    page.push(0);
    page.push(flags);
    page.extend_from_slice(&granule.to_le_bytes());
    page.extend_from_slice(&serial.to_le_bytes());
    page.extend_from_slice(&seq.to_le_bytes());
    page.extend_from_slice(&[0; 4]);
    page.push(lacing.len() as u8);
    page.extend_from_slice(&lacing);
    for p in packets {
        page.extend_from_slice(p);
    }
    let crc = crc32(&page);
    page[22..26].copy_from_slice(&crc.to_le_bytes());
    page
}

/// Écrivain Ogg Opus mono 48 kHz incrémental.
#[derive(Debug)]
pub struct OggOpusWriter<W: Write> {
    sink: W,
    serial: u32,
    seq: u32,
    pre_skip: u16,
    pending: Vec<OpusPacket>,
    /// Granule (échantillons décodés, `pre-skip` compris : le décodeur produit d'abord
    /// `pre-skip` échantillons à jeter) des paquets déjà écrits.
    granule_written: u64,
    bytes: u64,
    pages: u64,
    finished: bool,
}

impl<W: Write> OggOpusWriter<W> {
    /// Écrit les deux pages d'en-tête et les vide vers `sink`.
    pub fn new(mut sink: W, serial: u32, pre_skip: u16, comments: &[(&str, &str)]) -> Result<Self> {
        let head = build_page(FLAG_BOS, 0, serial, 0, &[&opus_head(1, pre_skip, SAMPLE_RATE)]);
        let tags = opus_tags(VENDOR, comments);
        let tags_page = build_page(0, 0, serial, 1, &[&tags]);
        sink.write_all(&head)?;
        sink.write_all(&tags_page)?;
        sink.flush()?;
        Ok(OggOpusWriter {
            sink,
            serial,
            seq: 2,
            pre_skip,
            pending: Vec::new(),
            granule_written: 0,
            bytes: (head.len() + tags_page.len()) as u64,
            pages: 2,
            finished: false,
        })
    }

    /// Octets écrits.
    pub fn bytes_written(&self) -> u64 {
        self.bytes
    }

    /// Pages écrites (en-têtes compris).
    pub fn pages_written(&self) -> u64 {
        self.pages
    }

    /// Échantillons (48 kHz) durables, `pre-skip` exclu.
    pub fn durable_samples(&self) -> u64 {
        self.granule_written.saturating_sub(self.pre_skip as u64)
    }

    /// Accès au puits (synchronisation disque par l'appelant).
    pub fn sink_mut(&mut self) -> &mut W {
        &mut self.sink
    }

    /// Ajoute un paquet ; écrit une page dès que [`PACKETS_PER_PAGE`] + 1 paquets attendent.
    /// Renvoie `true` si une page a été écrite.
    pub fn push(&mut self, packet: OpusPacket) -> Result<bool> {
        self.pending.push(packet);
        if self.pending.len() > PACKETS_PER_PAGE {
            self.flush_page()?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Écrit tous les paquets en attente sauf le dernier (voir le module).
    pub fn flush_page(&mut self) -> Result<()> {
        if self.pending.len() < 2 {
            return Ok(());
        }
        let keep = self.pending.pop();
        let samples: u64 = self.pending.iter().map(|p| p.samples as u64).sum();
        let granule = self.granule_written + samples;
        self.write_pending(0, granule)?;
        self.granule_written = granule;
        self.pending.extend(keep);
        Ok(())
    }

    /// Termine le flux : page `EOS` dont la granule vaut `pre-skip + total_samples` (rognage de
    /// la dernière trame). `total_samples` = échantillons réels encodés ; l'encodeur doit avoir
    /// été vidé ([`crate::opus::OpusEncoder::finish`]).
    pub fn finish(mut self, total_samples: u64) -> Result<W> {
        self.finish_in_place(total_samples)?;
        Ok(self.sink)
    }

    fn finish_in_place(&mut self, total_samples: u64) -> Result<()> {
        if self.finished {
            return Ok(());
        }
        let in_pending: u64 = self.pending.iter().map(|p| p.samples as u64).sum();
        let max_end = self.granule_written + in_pending;
        let end = (self.pre_skip as u64 + total_samples).clamp(self.granule_written, max_end);
        if self.pending.is_empty() {
            // Aucun paquet : page EOS vide (flux de durée nulle).
            let page = build_page(FLAG_EOS, end as i64, self.serial, self.seq, &[]);
            self.sink.write_all(&page)?;
            self.bytes += page.len() as u64;
            self.pages += 1;
        } else {
            self.write_pending(FLAG_EOS, end)?;
        }
        self.granule_written = end;
        self.sink.flush()?;
        self.finished = true;
        Ok(())
    }

    fn write_pending(&mut self, flags: u8, granule: u64) -> Result<()> {
        // Au plus 255 segments par page : découpe en plusieurs pages si besoin (gros paquets).
        let mut start = 0;
        while start < self.pending.len() {
            let mut segs = 0;
            let mut end = start;
            while end < self.pending.len() {
                let s = self.pending[end].data.len() / 255 + 1;
                if segs + s > 255 {
                    break;
                }
                segs += s;
                end += 1;
            }
            if end == start {
                return Err(AudioError::InvalidArgument("paquet Opus trop grand pour une page".into()));
            }
            let last = end == self.pending.len();
            let g = if last {
                granule
            } else {
                self.granule_written + self.pending[..end].iter().map(|p| p.samples as u64).sum::<u64>()
            };
            let refs: Vec<&[u8]> = self.pending[start..end].iter().map(|p| p.data.as_slice()).collect();
            let page = build_page(if last { flags } else { 0 }, g as i64, self.serial, self.seq, &refs);
            self.seq += 1;
            self.sink.write_all(&page)?;
            self.bytes += page.len() as u64;
            self.pages += 1;
            start = end;
        }
        self.pending.clear();
        self.sink.flush()?;
        Ok(())
    }
}

/// Page lue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageInfo {
    /// Décalage dans le fichier.
    pub offset: usize,
    /// Longueur totale de la page.
    pub len: usize,
    /// Drapeaux.
    pub flags: u8,
    /// Position de granule.
    pub granule: i64,
    /// Numéro de série du flux logique.
    pub serial: u32,
    /// Numéro de page.
    pub seq: u32,
}

/// Lit les pages valides depuis le début ; s'arrête à la première page tronquée ou corrompue.
pub fn scan_pages(data: &[u8]) -> Vec<PageInfo> {
    let mut pages = Vec::new();
    let mut off = 0;
    while off + 27 <= data.len() {
        let h = &data[off..];
        if &h[..4] != b"OggS" || h[4] != 0 {
            break;
        }
        let nseg = h[26] as usize;
        if off + 27 + nseg > data.len() {
            break;
        }
        let body: usize = h[27..27 + nseg].iter().map(|&b| b as usize).sum();
        let len = 27 + nseg + body;
        if off + len > data.len() {
            break;
        }
        let stored = u32::from_le_bytes([h[22], h[23], h[24], h[25]]);
        let mut copy = data[off..off + len].to_vec();
        copy[22..26].fill(0);
        if crc32(&copy) != stored {
            break;
        }
        pages.push(PageInfo {
            offset: off,
            len,
            flags: h[5],
            granule: i64::from_le_bytes(h[6..14].try_into().unwrap_or([0; 8])),
            serial: u32::from_le_bytes([h[14], h[15], h[16], h[17]]),
            seq: u32::from_le_bytes([h[18], h[19], h[20], h[21]]),
        });
        off += len;
    }
    pages
}

/// Paquets d'un flux Ogg (paquets coupés entre pages réassemblés), avec la granule de la page
/// où chaque paquet se termine.
pub fn read_packets(data: &[u8]) -> Vec<(Vec<u8>, i64)> {
    let mut out = Vec::new();
    let mut partial: Vec<u8> = Vec::new();
    for p in scan_pages(data) {
        let h = &data[p.offset..p.offset + p.len];
        let nseg = h[26] as usize;
        let lacing = &h[27..27 + nseg];
        let mut pos = 27 + nseg;
        for &l in lacing {
            partial.extend_from_slice(&h[pos..pos + l as usize]);
            pos += l as usize;
            if l < 255 {
                out.push((std::mem::take(&mut partial), p.granule));
            }
        }
    }
    out
}

/// Bilan d'une réparation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recovered {
    /// Octets valides gardés.
    pub valid_len: usize,
    /// Octets coupés en fin de fichier.
    pub dropped: usize,
    /// Le drapeau `EOS` a été posé.
    pub eos_patched: bool,
    /// Durée récupérée (échantillons à 48 kHz, `pre-skip` exclu).
    pub samples: u64,
    /// `pre-skip` du flux.
    pub pre_skip: u16,
}

impl Recovered {
    /// Durée récupérée (ms).
    pub fn duration_ms(&self) -> u64 {
        crate::pcm::samples_to_ms(self.samples)
    }
}

/// Répare en mémoire un Ogg Opus tronqué (plantage, coupure de courant).
pub fn recover(data: &mut Vec<u8>) -> Result<Recovered> {
    let pages = scan_pages(data);
    if pages.len() < 2 {
        return Err(AudioError::Corrupt("en-têtes Ogg Opus incomplets".into()));
    }
    let head_page = &pages[0];
    let head = &data[head_page.offset + 27 + data[head_page.offset + 26] as usize..head_page.offset + head_page.len];
    let (_, pre_skip) = parse_opus_head(head).ok_or_else(|| AudioError::Corrupt("OpusHead absent".into()))?;
    let last = pages.last().cloned().unwrap_or_else(|| pages[1].clone());
    let valid_len = last.offset + last.len;
    let dropped = data.len() - valid_len;
    data.truncate(valid_len);
    let mut eos_patched = false;
    if last.flags & FLAG_EOS == 0 {
        let page = &mut data[last.offset..last.offset + last.len];
        page[5] |= FLAG_EOS;
        page[22..26].fill(0);
        let crc = crc32(page);
        page[22..26].copy_from_slice(&crc.to_le_bytes());
        eos_patched = true;
    }
    let samples = (last.granule.max(0) as u64).saturating_sub(pre_skip as u64);
    Ok(Recovered { valid_len, dropped, eos_patched, samples, pre_skip })
}

/// Répare un fichier sur disque (coupe la fin invalide, pose `EOS`).
#[cfg(not(target_arch = "wasm32"))]
pub fn recover_file(path: &std::path::Path) -> Result<Recovered> {
    let mut data = std::fs::read(path)?;
    let r = recover(&mut data)?;
    if r.dropped > 0 || r.eos_patched {
        let mut f = std::fs::OpenOptions::new().write(true).truncate(true).open(path)?;
        f.write_all(&data)?;
        f.sync_all()?;
    }
    Ok(r)
}

/// Durée (échantillons, `pre-skip` exclu) d'un Ogg Opus valide, d'après sa dernière page.
pub fn duration_samples(data: &[u8]) -> Option<u64> {
    let pages = scan_pages(data);
    let first = pages.first()?;
    let head = &data[first.offset + 27 + data[first.offset + 26] as usize..first.offset + first.len];
    let (_, pre_skip) = parse_opus_head(head)?;
    let last = pages.last()?;
    Some((last.granule.max(0) as u64).saturating_sub(pre_skip as u64))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pkt(n: usize) -> OpusPacket {
        OpusPacket { data: vec![0xAB; n], samples: 960 }
    }

    #[test]
    fn crc_known_value() {
        // Page vide de référence : vérification croisée par relecture.
        let p = build_page(FLAG_BOS, 0, 7, 0, &[b"abc"]);
        assert_eq!(scan_pages(&p).len(), 1);
        let mut bad = p.clone();
        bad[30] ^= 1;
        assert!(scan_pages(&bad).is_empty());
    }

    #[test]
    fn pages_every_second_and_eos() {
        let mut w = OggOpusWriter::new(Vec::new(), 1, 312, &[]).unwrap();
        for _ in 0..120 {
            w.push(pkt(150)).unwrap();
        }
        assert_eq!(w.pages_written(), 4); // 2 en-têtes + 2 pages audio
        let data = w.finish(120 * 960 - 500 - 312).unwrap();
        let pages = scan_pages(&data);
        assert_eq!(pages.len(), 5);
        assert_eq!(pages[2].granule, 50 * 960);
        let last = pages.last().unwrap();
        assert_eq!(last.flags & FLAG_EOS, FLAG_EOS);
        assert_eq!(last.granule as u64, 120 * 960 - 500);
        assert_eq!(read_packets(&data).len(), 2 + 120);
        assert_eq!(duration_samples(&data), Some(120 * 960 - 500 - 312));
    }

    #[test]
    fn large_packets_split_pages() {
        let mut w = OggOpusWriter::new(Vec::new(), 1, 0, &[]).unwrap();
        for _ in 0..10 {
            w.push(pkt(3000)).unwrap(); // 12 segments chacun
        }
        let data = w.finish(9600).unwrap();
        let packets = read_packets(&data);
        assert_eq!(packets.len(), 12);
        assert!(packets[2..].iter().all(|(p, _)| p.len() == 3000));
    }

    #[test]
    fn recover_truncated() {
        let mut w = OggOpusWriter::new(Vec::new(), 1, 312, &[]).unwrap();
        for _ in 0..175 {
            w.push(pkt(160)).unwrap();
        }
        // « Plantage » : pas de finish ; on coupe au milieu de la page suivante.
        let mut data = w.sink_mut().clone();
        let full = data.len();
        data.extend_from_slice(&build_page(0, 999_999, 1, 99, &[&[1u8; 400]])[..200]);
        let r = recover(&mut data).unwrap();
        assert_eq!(r.valid_len, full);
        assert_eq!(r.dropped, 200);
        assert!(r.eos_patched);
        // 3 pages de 50 paquets durables = 3 s, moins le pre-skip.
        assert_eq!(r.samples, 150 * 960 - 312);
        assert_eq!(r.duration_ms(), 2993);
        let again = recover(&mut data).unwrap();
        assert!(!again.eos_patched && again.dropped == 0);
    }
}
