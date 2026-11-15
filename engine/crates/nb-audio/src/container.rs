//! Conteneurs d'export : WAV (PCM 16 bits) et M4A (Opus dans ISO-BMFF, « Encapsulation of Opus
//! in ISO Base Media File Format »). L'Ogg Opus est dans [`crate::ogg`].

use crate::opus::OpusPacket;
use crate::pcm::f32_to_i16;

/// WAV mono PCM 16 bits.
pub fn wav_bytes(pcm: &[f32], rate: u32) -> Vec<u8> {
    let data_len = (pcm.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + pcm.len() * 2);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&(rate * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for &s in pcm {
        v.extend_from_slice(&f32_to_i16(s).to_le_bytes());
    }
    v
}

/// Boîte ISO-BMFF : taille + type + contenu.
fn bx(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(8 + body.len());
    v.extend_from_slice(&((8 + body.len()) as u32).to_be_bytes());
    v.extend_from_slice(kind);
    v.extend_from_slice(body);
    v
}

/// Boîte « pleine » (version + drapeaux).
fn full(kind: &[u8; 4], version: u8, flags: u32, body: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(4 + body.len());
    b.push(version);
    b.extend_from_slice(&flags.to_be_bytes()[1..]);
    b.extend_from_slice(body);
    bx(kind, &b)
}

fn cat(parts: &[Vec<u8>]) -> Vec<u8> {
    parts.concat()
}

const MATRIX: [u32; 9] = [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000];

/// M4A mono Opus 48 kHz : `packets` (trames de 20 ms), `pre_skip` et nombre d'échantillons
/// réels (liste d'édition pour le rognage exact du début et de la fin).
pub fn m4a_opus_bytes(packets: &[OpusPacket], pre_skip: u16, real_samples: u64) -> Vec<u8> {
    let ftyp = bx(b"ftyp", &cat(&[b"M4A ".to_vec(), 0u32.to_be_bytes().to_vec(), b"M4A isomiso2mp41".to_vec()]));
    let media_samples: u64 = packets.iter().map(|p| p.samples as u64).sum();
    let dur_ms = (real_samples / 48) as u32;
    let mdat_payload: usize = packets.iter().map(|p| p.data.len()).sum();
    let build_moov = |chunk_offset: u32| -> Vec<u8> {
        let mut mvhd = Vec::new();
        mvhd.extend_from_slice(&[0; 8]); // création, modification
        mvhd.extend_from_slice(&1000u32.to_be_bytes());
        mvhd.extend_from_slice(&dur_ms.to_be_bytes());
        mvhd.extend_from_slice(&0x0001_0000u32.to_be_bytes()); // vitesse
        mvhd.extend_from_slice(&0x0100u16.to_be_bytes()); // volume
        mvhd.extend_from_slice(&[0; 10]);
        for m in MATRIX {
            mvhd.extend_from_slice(&m.to_be_bytes());
        }
        mvhd.extend_from_slice(&[0; 24]);
        mvhd.extend_from_slice(&2u32.to_be_bytes()); // prochain identifiant de piste
        let mvhd = full(b"mvhd", 0, 0, &mvhd);

        let mut tkhd = Vec::new();
        tkhd.extend_from_slice(&[0; 8]);
        tkhd.extend_from_slice(&1u32.to_be_bytes());
        tkhd.extend_from_slice(&[0; 4]);
        tkhd.extend_from_slice(&dur_ms.to_be_bytes());
        tkhd.extend_from_slice(&[0; 8]);
        tkhd.extend_from_slice(&0u16.to_be_bytes()); // couche
        tkhd.extend_from_slice(&0u16.to_be_bytes()); // groupe
        tkhd.extend_from_slice(&0x0100u16.to_be_bytes()); // volume
        tkhd.extend_from_slice(&[0; 2]);
        for m in MATRIX {
            tkhd.extend_from_slice(&m.to_be_bytes());
        }
        tkhd.extend_from_slice(&[0; 8]); // largeur, hauteur
        let tkhd = full(b"tkhd", 0, 7, &tkhd);

        // Liste d'édition : saute `pre_skip`, garde `real_samples`.
        let mut elst = Vec::new();
        elst.extend_from_slice(&1u32.to_be_bytes());
        elst.extend_from_slice(&dur_ms.to_be_bytes());
        elst.extend_from_slice(&(pre_skip as u32).to_be_bytes());
        elst.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        let edts = bx(b"edts", &full(b"elst", 0, 0, &elst));

        let mut mdhd = Vec::new();
        mdhd.extend_from_slice(&[0; 8]);
        mdhd.extend_from_slice(&48_000u32.to_be_bytes());
        mdhd.extend_from_slice(&(media_samples as u32).to_be_bytes());
        mdhd.extend_from_slice(&0x55c4u16.to_be_bytes()); // « und »
        mdhd.extend_from_slice(&[0; 2]);
        let mdhd = full(b"mdhd", 0, 0, &mdhd);
        let mut hdlr = vec![0; 4];
        hdlr.extend_from_slice(b"soun");
        hdlr.extend_from_slice(&[0; 12]);
        hdlr.extend_from_slice(b"SoundHandler\0");
        let hdlr = full(b"hdlr", 0, 0, &hdlr);

        let smhd = full(b"smhd", 0, 0, &[0; 4]);
        let dinf = bx(b"dinf", &full(b"dref", 0, 0, &cat(&[1u32.to_be_bytes().to_vec(), full(b"url ", 0, 1, &[])])));

        let mut dops = vec![0u8, 1]; // version, canaux de sortie
        dops.extend_from_slice(&pre_skip.to_be_bytes());
        dops.extend_from_slice(&48_000u32.to_be_bytes());
        dops.extend_from_slice(&0i16.to_be_bytes());
        dops.push(0);
        let mut entry = vec![0; 6];
        entry.extend_from_slice(&1u16.to_be_bytes()); // référence de données
        entry.extend_from_slice(&[0; 8]);
        entry.extend_from_slice(&1u16.to_be_bytes()); // canaux
        entry.extend_from_slice(&16u16.to_be_bytes());
        entry.extend_from_slice(&[0; 4]);
        entry.extend_from_slice(&(48_000u32 << 16).to_be_bytes());
        entry.extend_from_slice(&bx(b"dOps", &dops));
        let stsd = full(b"stsd", 0, 0, &cat(&[1u32.to_be_bytes().to_vec(), bx(b"Opus", &entry)]));
        let n = packets.len() as u32;
        let stts = full(b"stts", 0, 0, &cat(&[1u32.to_be_bytes().to_vec(), n.to_be_bytes().to_vec(), 960u32.to_be_bytes().to_vec()]));
        let stsc = full(b"stsc", 0, 0, &cat(&[1u32.to_be_bytes().to_vec(), 1u32.to_be_bytes().to_vec(), n.to_be_bytes().to_vec(), 1u32.to_be_bytes().to_vec()]));
        let mut stsz = Vec::new();
        stsz.extend_from_slice(&0u32.to_be_bytes());
        stsz.extend_from_slice(&n.to_be_bytes());
        for p in packets {
            stsz.extend_from_slice(&(p.data.len() as u32).to_be_bytes());
        }
        let stsz = full(b"stsz", 0, 0, &stsz);
        let stco = full(b"stco", 0, 0, &cat(&[1u32.to_be_bytes().to_vec(), chunk_offset.to_be_bytes().to_vec()]));
        let stbl = bx(b"stbl", &cat(&[stsd, stts, stsc, stsz, stco]));
        let minf = bx(b"minf", &cat(&[smhd, dinf, stbl]));
        let mdia = bx(b"mdia", &cat(&[mdhd, hdlr, minf]));
        let trak = bx(b"trak", &cat(&[tkhd, edts, mdia]));
        bx(b"moov", &cat(&[mvhd, trak]))
    };
    let moov_len = build_moov(0).len();
    let offset = (ftyp.len() + moov_len + 8) as u32;
    let moov = build_moov(offset);
    let mut out = Vec::with_capacity(offset as usize + mdat_payload);
    out.extend_from_slice(&ftyp);
    out.extend_from_slice(&moov);
    out.extend_from_slice(&((8 + mdat_payload) as u32).to_be_bytes());
    out.extend_from_slice(b"mdat");
    for p in packets {
        out.extend_from_slice(&p.data);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header() {
        let w = wav_bytes(&[0.0, 0.5, -0.5], 48_000);
        assert_eq!(w.len(), 44 + 6);
        assert_eq!(&w[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([w[24], w[25], w[26], w[27]]), 48_000);
    }

    #[test]
    fn m4a_structure() {
        let pk = vec![OpusPacket { data: vec![1, 2, 3], samples: 960 }; 4];
        let m = m4a_opus_bytes(&pk, 312, 3000);
        assert_eq!(&m[4..8], b"ftyp");
        let pos = m.windows(4).position(|w| w == b"mdat").unwrap();
        // stco pointe juste après l'en-tête de mdat.
        let stco = m.windows(4).position(|w| w == b"stco").unwrap();
        let off = u32::from_be_bytes([m[stco + 12], m[stco + 13], m[stco + 14], m[stco + 15]]) as usize;
        assert_eq!(off, pos + 4);
        assert_eq!(&m[off..off + 3], &[1, 2, 3]);
    }
}
