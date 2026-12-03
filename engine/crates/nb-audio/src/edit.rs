//! Montage des enregistrements → ops `nb-model` (écran 26 §4.3) : renommer, rogner, scinder,
//! fusionner, supprimer, réordonner ; export audio (Ogg Opus, WAV, M4A).
//!
//! Rogner et scinder ne réécrivent jamais l'audio : ils changent la `Segmentation`
//! (`ModifyRecording`). Scinder crée un second enregistrement sur le **même asset** et le même
//! intervalle d'horloge, avec la seconde moitié des segments : le lien encre ↔ audio reste
//! exact. Fusionner deux morceaux d'un même asset réunit leurs segments ; fusionner des
//! enregistrements différents produit un nouvel asset où chaque audio garde sa place sur
//! l'horloge (le vide entre eux est du silence retiré par la segmentation).

use nb_model::entities::{RecordingPatch, RecordingProps};
use nb_model::ids::EntityId;
use nb_model::op::{DeleteTarget, Payload};
use nb_model::values::{AssetMeta, RecordingSegment};

use crate::container::{m4a_opus_bytes, wav_bytes};
use crate::decode::AudioReader;
use crate::error::{AudioError, Result};
use crate::ogg::{OggOpusWriter, MIME_OGG_OPUS};
use crate::opus::OpusEncoder;
use crate::pcm::{ms_to_samples, SAMPLE_RATE};
use crate::session::{asset_meta, stream_serial, FILE_PREFIX};
use crate::timeline::{compact_segments, kept_duration, split_clip, trim_clip, RecordingInfo};

/// Écart maximal entre deux enregistrements fusionnés (silence encodé entre eux).
pub const MAX_MERGE_GAP_MS: i64 = 6 * 3_600_000;

fn modify(id: EntityId, patch: RecordingPatch) -> Payload {
    Payload::ModifyRecording { recording: id, patch: Box::new(patch) }
}

/// Renommer.
pub fn rename(id: EntityId, name: &str) -> Payload {
    modify(id, RecordingPatch { name: Some(name.to_string()), ..Default::default() })
}

/// Remplace les segments conservés.
pub fn set_kept(rec: &RecordingInfo, kept: &[RecordingSegment]) -> Payload {
    modify(rec.id, RecordingPatch { segments: Some(compact_segments(kept, rec.file_duration_ms())), ..Default::default() })
}

/// Rétablit l'enregistrement entier (segmentation vide).
pub fn restore_full(id: EntityId) -> Payload {
    modify(id, RecordingPatch { segments: Some(Vec::new()), ..Default::default() })
}

/// Rogner : garde `[from, to)` de l'extrait (barres sombres de « Modifier l'extrait »).
pub fn trim(rec: &RecordingInfo, from_clip_ms: u64, to_clip_ms: u64) -> Result<Payload> {
    if from_clip_ms >= to_clip_ms || to_clip_ms > rec.duration_ms() {
        return Err(AudioError::InvalidArgument(format!("rognage {from_clip_ms}..{to_clip_ms} hors de 0..{}", rec.duration_ms())));
    }
    Ok(set_kept(rec, &trim_clip(&rec.kept, from_clip_ms, to_clip_ms)))
}

/// Scinder à `at_clip_ms` : modifie l'enregistrement (première partie) et en crée un second
/// (seconde partie, nommé `second_name`). À valider ensemble (`Note::commit_group`).
pub fn split(rec: &RecordingInfo, at_clip_ms: u64, second_name: &str) -> Result<Vec<Payload>> {
    if at_clip_ms == 0 || at_clip_ms >= rec.duration_ms() {
        return Err(AudioError::InvalidArgument("point de coupe aux bornes de l'extrait".into()));
    }
    let (a, b) = split_clip(&rec.kept, at_clip_ms);
    Ok(vec![
        set_kept(rec, &a),
        Payload::CreateRecording(Box::new(RecordingProps {
            asset: rec.asset.clone(),
            start_time: rec.start_time,
            end_time: rec.end_time,
            name: second_name.to_string(),
            segments: compact_segments(&b, rec.file_duration_ms()),
            z: Some(rec.order + 1),
        })),
    ])
}

/// Supprimer (une ou plusieurs ; la coquille demande confirmation).
pub fn delete(ids: &[EntityId]) -> Payload {
    Payload::SetDeleted { delete: ids.iter().map(|&i| DeleteTarget::Entity(i)).collect(), revive: Vec::new() }
}

/// Réordonner : `ids` dans le nouvel ordre.
pub fn reorder(ids: &[EntityId]) -> Vec<Payload> {
    ids.iter().enumerate().map(|(i, &id)| modify(id, RecordingPatch { z: Some(Some(i as i64)), ..Default::default() })).collect()
}

/// Heuristique « audio importé » : pas un fichier produit par Dowze Note.
pub fn looks_imported(rec: &RecordingInfo) -> bool {
    !rec.asset.file_name.starts_with(FILE_PREFIX)
}

/// Plan de fusion.
#[derive(Clone, Debug, PartialEq)]
pub enum MergePlan {
    /// Même asset (morceaux issus d'un « Scinder ») : ops directes.
    Segments(Vec<Payload>),
    /// Assets différents : il faut produire un nouvel audio ([`render_merge`]).
    Render(Vec<RecordingInfo>),
}

/// Prépare la fusion de `recs` (≥ 2). Refusée avec un audio importé (écran 26 §4.3).
pub fn plan_merge(recs: &[RecordingInfo], is_imported: impl Fn(&RecordingInfo) -> bool) -> Result<MergePlan> {
    if recs.len() < 2 {
        return Err(AudioError::InvalidArgument("au moins deux enregistrements".into()));
    }
    if recs.iter().any(&is_imported) {
        return Err(AudioError::InvalidArgument("fusion impossible avec un audio importé".into()));
    }
    let first = &recs[0];
    if recs.iter().all(|r| r.asset.hash == first.asset.hash && r.start_time == first.start_time && r.end_time == first.end_time) {
        let mut kept: Vec<RecordingSegment> = recs.iter().flat_map(|r| r.kept.iter().copied()).collect();
        kept = crate::timeline::kept_segments(&kept, first.file_duration_ms());
        let mut ops = vec![set_kept(first, &kept)];
        ops.push(delete(&recs[1..].iter().map(|r| r.id).collect::<Vec<_>>()));
        return Ok(MergePlan::Segments(ops));
    }
    let mut sorted = recs.to_vec();
    sorted.sort_by_key(|r| r.start_time);
    for w in sorted.windows(2) {
        if w[1].start_time < w[0].end_time {
            return Err(AudioError::InvalidArgument("enregistrements qui se chevauchent sur l'horloge".into()));
        }
        if w[1].start_time - w[0].end_time > MAX_MERGE_GAP_MS {
            return Err(AudioError::InvalidArgument("enregistrements trop éloignés pour être fusionnés".into()));
        }
    }
    Ok(MergePlan::Render(sorted))
}

/// Résultat d'une fusion avec nouvel audio.
#[derive(Clone, Debug)]
pub struct MergedAudio {
    /// Octets Ogg Opus du nouvel asset.
    pub bytes: Vec<u8>,
    /// Métadonnées de l'asset (SHA-512).
    pub asset: AssetMeta,
    /// Ops : création du nouvel enregistrement puis suppression des anciens.
    pub payloads: Vec<Payload>,
}

/// Produit l'audio fusionné. `open` ouvre l'audio d'un enregistrement.
pub fn render_merge(sorted: &[RecordingInfo], name: &str, mut open: impl FnMut(&RecordingInfo) -> Result<AudioReader>) -> Result<MergedAudio> {
    let start = sorted.first().ok_or_else(|| AudioError::InvalidArgument("rien à fusionner".into()))?.start_time;
    let end = sorted.iter().map(|r| r.end_time).max().unwrap_or(start);
    let mut enc = OpusEncoder::new()?;
    let id = format!("merge-{start}-{end}");
    let mut w = OggOpusWriter::new(Vec::new(), stream_serial(&id), enc.pre_skip(), &[("ENCODER", "Dowze Note")])?;
    let mut packets = Vec::new();
    let mut kept = Vec::new();
    let mut written: u64 = 0; // échantillons
    let silence = vec![0f32; 48_000];
    for r in sorted {
        let offset = ms_to_samples((r.start_time - start) as u64);
        while written < offset {
            let n = ((offset - written) as usize).min(silence.len());
            enc.push(&silence[..n], &mut packets)?;
            written += n as u64;
        }
        let file_len = ms_to_samples(r.file_duration_ms());
        let mut reader = open(r)?;
        let mut buf = Vec::with_capacity(48_000);
        let mut got = 0u64;
        while got < file_len {
            buf.clear();
            let n = reader.read(&mut buf, ((file_len - got) as usize).min(48_000))?;
            if n == 0 {
                break;
            }
            enc.push(&buf, &mut packets)?;
            got += n as u64;
            for p in packets.drain(..) {
                w.push(p)?;
            }
        }
        // Fichier plus court que l'intervalle annoncé : complété par du silence.
        while got < file_len {
            let n = ((file_len - got) as usize).min(silence.len());
            enc.push(&silence[..n], &mut packets)?;
            got += n as u64;
        }
        written += file_len;
        let base = (r.start_time - start) as u64;
        kept.extend(r.kept.iter().map(|s| RecordingSegment { start_ms: base + s.start_ms, end_ms: base + s.end_ms }));
        for p in packets.drain(..) {
            w.push(p)?;
        }
    }
    enc.finish(&mut packets)?;
    for p in packets.drain(..) {
        w.push(p)?;
    }
    let bytes = w.finish(enc.samples_in())?;
    let asset = asset_meta(&bytes, &format!("{FILE_PREFIX}{id}.ogg"), MIME_OGG_OPUS);
    let duration = (end - start) as u64;
    let payloads = vec![
        Payload::CreateRecording(Box::new(RecordingProps {
            asset: asset.clone(),
            start_time: start,
            end_time: end,
            name: name.to_string(),
            segments: compact_segments(&kept, duration),
            z: sorted.iter().map(|r| r.order).min(),
        })),
        delete(&sorted.iter().map(|r| r.id).collect::<Vec<_>>()),
    ];
    Ok(MergedAudio { bytes, asset, payloads })
}

/// Format d'export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    /// Ogg Opus (`.ogg`), réencodé à 64 kbit/s.
    Ogg,
    /// WAV PCM 16 bits mono 48 kHz (`.wav`).
    Wav,
    /// M4A (`.m4a`) : Opus dans MP4. Voir ADR-007 (AAC via le système : question ouverte).
    M4a,
}

impl ExportFormat {
    /// Extension.
    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Ogg => "ogg",
            ExportFormat::Wav => "wav",
            ExportFormat::M4a => "m4a",
        }
    }

    /// Type MIME.
    pub fn mime(self) -> &'static str {
        match self {
            ExportFormat::Ogg => MIME_OGG_OPUS,
            ExportFormat::Wav => "audio/wav",
            ExportFormat::M4a => "audio/mp4",
        }
    }
}

/// Exporte la partie conservée d'un enregistrement (segments mis bout à bout).
pub fn export(rec: &RecordingInfo, reader: &mut AudioReader, format: ExportFormat) -> Result<Vec<u8>> {
    let mut pcm = Vec::with_capacity(ms_to_samples(kept_duration(&rec.kept)) as usize);
    for s in &rec.kept {
        reader.seek_ms(s.start_ms)?;
        let want = ms_to_samples(s.end_ms - s.start_ms) as usize;
        let mut got = 0;
        while got < want {
            let n = reader.read(&mut pcm, (want - got).min(48_000))?;
            if n == 0 {
                pcm.resize(pcm.len() + want - got, 0.0);
                break;
            }
            got += n;
        }
    }
    encode_pcm(&pcm, format)
}

/// Encode du PCM mono 48 kHz dans le format demandé.
pub fn encode_pcm(pcm: &[f32], format: ExportFormat) -> Result<Vec<u8>> {
    match format {
        ExportFormat::Wav => Ok(wav_bytes(pcm, SAMPLE_RATE)),
        ExportFormat::Ogg | ExportFormat::M4a => {
            let mut enc = OpusEncoder::new()?;
            let mut packets = Vec::new();
            enc.push(pcm, &mut packets)?;
            enc.finish(&mut packets)?;
            if format == ExportFormat::M4a {
                return Ok(m4a_opus_bytes(&packets, enc.pre_skip(), pcm.len() as u64));
            }
            let mut w = OggOpusWriter::new(Vec::new(), 1, enc.pre_skip(), &[("ENCODER", "Dowze Note")])?;
            for p in packets {
                w.push(p)?;
            }
            w.finish(pcm.len() as u64)
        }
    }
}
