//! Segments conservés, frise de lecture et correspondance temps de lecture ↔ horloge audio.
//!
//! Conventions (`format-ntb.md` §6.12) :
//! * un enregistrement couvre `[start_time, end_time]` sur l'**horloge audio de la note** (ms
//!   Unix) ; `end_time − start_time` = durée du fichier ;
//! * `segments` = morceaux **conservés** du fichier, en ms relatives au début du fichier ;
//!   vide = tout le fichier. Une prise interrompue par des pauses produit des segments
//!   contigus (un par prise) ; rogner, couper ou scinder retire ou répartit des morceaux sans
//!   réécrire l'audio ;
//! * une op a pour temps audio `audio_time`, sinon `client_time` ; l'instant `c` correspond au
//!   fichier de l'enregistrement qui le contient, à la position `c − start_time`, ramenée dans
//!   les segments conservés.
//!
//! La **frise** met bout à bout les segments conservés de tous les enregistrements, dans
//! l'ordre de la liste (ordre Z, sinon heure de création) : c'est le « temps de lecture ».

use nb_model::entities::{EntityBody, RecordingState};
use nb_model::ids::EntityId;
use nb_model::state::NoteState;
use nb_model::values::{AssetMeta, RecordingSegment};

/// Segments conservés normalisés : triés, bornés à `[0, duration]`, sans segment vide ni
/// chevauchement. Liste vide en entrée = un segment couvrant tout.
pub fn kept_segments(segments: &[RecordingSegment], duration_ms: u64) -> Vec<RecordingSegment> {
    if segments.is_empty() {
        return if duration_ms > 0 { vec![RecordingSegment { start_ms: 0, end_ms: duration_ms }] } else { Vec::new() };
    }
    let mut v: Vec<RecordingSegment> = segments
        .iter()
        .map(|s| RecordingSegment { start_ms: s.start_ms.min(duration_ms), end_ms: s.end_ms.min(duration_ms) })
        .filter(|s| s.end_ms > s.start_ms)
        .collect();
    v.sort_by_key(|s| (s.start_ms, s.end_ms));
    let mut out: Vec<RecordingSegment> = Vec::with_capacity(v.len());
    for s in v {
        match out.last_mut() {
            // Chevauchement strict : fusion. Les segments contigus (pauses) restent séparés.
            Some(last) if s.start_ms < last.end_ms => last.end_ms = last.end_ms.max(s.end_ms),
            _ => out.push(s),
        }
    }
    out
}

/// Durée conservée (somme des segments).
pub fn kept_duration(segments: &[RecordingSegment]) -> u64 {
    segments.iter().map(|s| s.end_ms - s.start_ms).sum()
}

/// Forme compacte à écrire : liste vide si un seul segment couvre tout le fichier.
pub fn compact_segments(kept: &[RecordingSegment], duration_ms: u64) -> Vec<RecordingSegment> {
    if kept.len() == 1 && kept[0].start_ms == 0 && kept[0].end_ms >= duration_ms {
        Vec::new()
    } else {
        kept.to_vec()
    }
}

/// Temps d'extrait (0 = début du premier segment conservé) → position dans le fichier.
pub fn clip_to_file(kept: &[RecordingSegment], clip_ms: u64) -> Option<u64> {
    let mut acc = 0;
    for s in kept {
        let len = s.end_ms - s.start_ms;
        if clip_ms < acc + len {
            return Some(s.start_ms + clip_ms - acc);
        }
        acc += len;
    }
    // Fin exacte de l'extrait.
    (clip_ms == acc).then(|| kept.last().map(|s| s.end_ms).unwrap_or(0))
}

/// Position dans le fichier → temps d'extrait. Un instant coupé est ramené au début du segment
/// conservé suivant (ou à la fin du précédent s'il n'y en a pas) ; `exact` dit s'il était
/// conservé.
pub fn file_to_clip(kept: &[RecordingSegment], file_ms: u64) -> Option<(u64, bool)> {
    let mut acc = 0;
    for s in kept {
        if file_ms < s.start_ms {
            return Some((acc, false));
        }
        if file_ms < s.end_ms {
            return Some((acc + file_ms - s.start_ms, true));
        }
        acc += s.end_ms - s.start_ms;
    }
    let last = kept.last()?;
    Some((acc, file_ms == last.end_ms))
}

/// Garde la partie `[from, to)` de l'extrait (barres de rognage), en temps d'extrait.
pub fn trim_clip(kept: &[RecordingSegment], from_clip: u64, to_clip: u64) -> Vec<RecordingSegment> {
    let mut out = Vec::new();
    let mut acc = 0;
    for s in kept {
        let len = s.end_ms - s.start_ms;
        let (a, b) = (from_clip.max(acc), to_clip.min(acc + len));
        if a < b {
            out.push(RecordingSegment { start_ms: s.start_ms + a - acc, end_ms: s.start_ms + b - acc });
        }
        acc += len;
    }
    out
}

/// Coupe l'extrait à `at_clip` : (avant, après).
pub fn split_clip(kept: &[RecordingSegment], at_clip: u64) -> (Vec<RecordingSegment>, Vec<RecordingSegment>) {
    let total = kept_duration(kept);
    (trim_clip(kept, 0, at_clip), trim_clip(kept, at_clip, total))
}

/// Retire l'intervalle de fichier `[from, to)` des segments conservés.
pub fn cut_file(kept: &[RecordingSegment], from_file: u64, to_file: u64) -> Vec<RecordingSegment> {
    let mut out = Vec::new();
    for s in kept {
        if to_file <= s.start_ms || from_file >= s.end_ms {
            out.push(*s);
            continue;
        }
        if from_file > s.start_ms {
            out.push(RecordingSegment { start_ms: s.start_ms, end_ms: from_file });
        }
        if to_file < s.end_ms {
            out.push(RecordingSegment { start_ms: to_file, end_ms: s.end_ms });
        }
    }
    out
}

/// Enregistrement vu par l'audio.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordingInfo {
    /// Entité.
    pub id: EntityId,
    /// Asset audio.
    pub asset: AssetMeta,
    /// Début sur l'horloge audio (ms Unix).
    pub start_time: i64,
    /// Fin sur l'horloge audio.
    pub end_time: i64,
    /// Nom (vide = nom par défaut).
    pub name: String,
    /// Segments conservés normalisés.
    pub kept: Vec<RecordingSegment>,
    /// Ordre dans la liste.
    pub order: i64,
}

impl RecordingInfo {
    /// Depuis l'état matérialisé.
    pub fn from_state(id: EntityId, r: &RecordingState, order: i64) -> Self {
        let duration = (r.end_time.value - r.start_time.value).max(0) as u64;
        RecordingInfo {
            id,
            asset: r.asset.value.clone(),
            start_time: r.start_time.value,
            end_time: r.end_time.value,
            name: r.name.value.clone(),
            kept: kept_segments(&r.segments.value, duration),
            order,
        }
    }

    /// Enregistrements vivants d'une note, dans l'ordre de la liste (Z, puis identifiant).
    pub fn list(state: &NoteState) -> Vec<RecordingInfo> {
        let mut v: Vec<RecordingInfo> = state
            .live_entities()
            .filter_map(|e| match &e.body {
                EntityBody::Recording(r) => Some(RecordingInfo::from_state(e.id, r, e.z())),
                _ => None,
            })
            .collect();
        v.sort_by_key(|r| (r.order, r.id));
        v
    }

    /// Durée du fichier (ms).
    pub fn file_duration_ms(&self) -> u64 {
        (self.end_time - self.start_time).max(0) as u64
    }

    /// Durée conservée (ms).
    pub fn duration_ms(&self) -> u64 {
        kept_duration(&self.kept)
    }

    /// Nom affiché : le nom, sinon « Enregistrement N » (`index` à partir de 0). Le format `.ntb`
    /// affiche « Recording ID <site-timestamp> » ; la coquille localise.
    pub fn display_name(&self, index: usize) -> String {
        if self.name.is_empty() {
            format!("Enregistrement {}", index + 1)
        } else {
            self.name.clone()
        }
    }

    /// Vrai si l'instant `clock` tombe dans l'intervalle du fichier.
    pub fn contains_clock(&self, clock: i64) -> bool {
        clock >= self.start_time && clock <= self.end_time
    }
}

/// Morceau de la frise : un segment conservé d'un enregistrement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clip {
    /// Indice de l'enregistrement dans [`Timeline::recordings`].
    pub recording: usize,
    /// Début dans le fichier (ms).
    pub file_start_ms: u64,
    /// Fin dans le fichier (ms).
    pub file_end_ms: u64,
    /// Début sur la frise (ms).
    pub timeline_start_ms: u64,
}

impl Clip {
    /// Durée (ms).
    pub fn len_ms(&self) -> u64 {
        self.file_end_ms - self.file_start_ms
    }

    /// Fin sur la frise (ms).
    pub fn timeline_end_ms(&self) -> u64 {
        self.timeline_start_ms + self.len_ms()
    }
}

/// Position résolue sur la frise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Located {
    /// Indice du morceau.
    pub clip: usize,
    /// Indice de l'enregistrement.
    pub recording: usize,
    /// Position dans le fichier (ms).
    pub file_ms: u64,
}

/// Frise de lecture d'une note : tous les enregistrements bout à bout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline {
    /// Enregistrements, dans l'ordre de la liste.
    pub recordings: Vec<RecordingInfo>,
    /// Morceaux, dans l'ordre de lecture.
    pub clips: Vec<Clip>,
    total_ms: u64,
}

impl Timeline {
    /// Construit la frise.
    pub fn new(recordings: Vec<RecordingInfo>) -> Self {
        let mut clips = Vec::new();
        let mut t = 0;
        for (i, r) in recordings.iter().enumerate() {
            for s in &r.kept {
                clips.push(Clip { recording: i, file_start_ms: s.start_ms, file_end_ms: s.end_ms, timeline_start_ms: t });
                t += s.end_ms - s.start_ms;
            }
        }
        Timeline { recordings, clips, total_ms: t }
    }

    /// Frise d'une note.
    pub fn from_state(state: &NoteState) -> Self {
        Self::new(RecordingInfo::list(state))
    }

    /// Durée totale (ms).
    pub fn total_ms(&self) -> u64 {
        self.total_ms
    }

    /// Vrai sans enregistrement (le bouton Lecture est masqué).
    pub fn is_empty(&self) -> bool {
        self.clips.is_empty()
    }

    /// Indice d'un enregistrement.
    pub fn index_of(&self, id: EntityId) -> Option<usize> {
        self.recordings.iter().position(|r| r.id == id)
    }

    /// Plage de la frise occupée par un enregistrement (segment de la frise Web).
    pub fn recording_span(&self, recording: usize) -> Option<(u64, u64)> {
        let first = self.clips.iter().find(|c| c.recording == recording)?;
        let last = self.clips.iter().rev().find(|c| c.recording == recording).unwrap_or(first);
        Some((first.timeline_start_ms, last.timeline_end_ms()))
    }

    /// Résout un temps de lecture. La fin exacte de la frise renvoie la fin du dernier morceau.
    pub fn locate(&self, t_ms: u64) -> Option<Located> {
        if self.clips.is_empty() || t_ms > self.total_ms {
            return None;
        }
        let i = match self.clips.binary_search_by(|c| c.timeline_start_ms.cmp(&t_ms)) {
            Ok(i) => i,
            Err(0) => 0,
            Err(i) => i - 1,
        };
        let c = &self.clips[i];
        Some(Located { clip: i, recording: c.recording, file_ms: c.file_start_ms + (t_ms - c.timeline_start_ms).min(c.len_ms()) })
    }

    /// Instant de l'horloge audio correspondant à un temps de lecture.
    pub fn clock_at(&self, t_ms: u64) -> Option<i64> {
        let l = self.locate(t_ms)?;
        Some(self.recordings[l.recording].start_time + l.file_ms as i64)
    }

    /// Temps de lecture d'une position de fichier ; un instant coupé est ramené au morceau
    /// conservé suivant de l'enregistrement. `bool` = position exacte.
    pub fn time_of(&self, recording: usize, file_ms: u64) -> Option<(u64, bool)> {
        let mut last_end = None;
        for c in self.clips.iter().filter(|c| c.recording == recording) {
            if file_ms < c.file_start_ms {
                return Some((c.timeline_start_ms, false));
            }
            if file_ms < c.file_end_ms {
                return Some((c.timeline_start_ms + file_ms - c.file_start_ms, true));
            }
            last_end = Some((c.timeline_end_ms(), file_ms == c.file_end_ms));
        }
        last_end
    }

    /// Correspondance inverse « toucher une entité → temps de lecture » : `clock` est le temps
    /// audio de l'entité. Préfère un enregistrement où l'instant est conservé ; sinon le plus
    /// proche morceau conservé. `None` si aucun enregistrement ne couvre l'instant.
    pub fn seek_time_for_clock(&self, clock: i64) -> Option<u64> {
        let mut fallback = None;
        for (i, r) in self.recordings.iter().enumerate() {
            if !r.contains_clock(clock) {
                continue;
            }
            match self.time_of(i, (clock - r.start_time) as u64) {
                Some((t, true)) => return Some(t),
                Some((t, false)) => {
                    fallback.get_or_insert(t);
                }
                None => {}
            }
        }
        fallback
    }

    /// Enregistrement en cours d'écriture à `clock` (pour une étiquette « Enregistrement N »).
    pub fn recording_at_clock(&self, clock: i64) -> Option<usize> {
        self.recordings.iter().position(|r| r.contains_clock(clock))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(a: u64, b: u64) -> RecordingSegment {
        RecordingSegment { start_ms: a, end_ms: b }
    }

    #[test]
    fn normalization() {
        assert_eq!(kept_segments(&[], 5000), vec![seg(0, 5000)]);
        assert_eq!(kept_segments(&[seg(3000, 9000), seg(0, 1000), seg(500, 1500), seg(2000, 2000)], 6000), vec![seg(0, 1500), seg(3000, 6000)]);
        // Prises contiguës (pauses) gardées séparées.
        assert_eq!(kept_segments(&[seg(0, 1000), seg(1000, 2000)], 2000).len(), 2);
        assert_eq!(compact_segments(&[seg(0, 5000)], 5000), vec![]);
    }

    #[test]
    fn clip_file_mapping() {
        let k = vec![seg(1000, 3000), seg(5000, 6000)];
        assert_eq!(kept_duration(&k), 3000);
        assert_eq!(clip_to_file(&k, 0), Some(1000));
        assert_eq!(clip_to_file(&k, 2500), Some(5500));
        assert_eq!(clip_to_file(&k, 3000), Some(6000));
        assert_eq!(clip_to_file(&k, 3001), None);
        assert_eq!(file_to_clip(&k, 500), Some((0, false)));
        assert_eq!(file_to_clip(&k, 4000), Some((2000, false)));
        assert_eq!(file_to_clip(&k, 5500), Some((2500, true)));
    }

    #[test]
    fn trim_split_cut() {
        let k = vec![seg(0, 2000), seg(2000, 5000)]; // une pause à 2 s
        assert_eq!(trim_clip(&k, 500, 4000), vec![seg(500, 2000), seg(2000, 4000)]);
        let (a, b) = split_clip(&k, 3000);
        assert_eq!(a, vec![seg(0, 2000), seg(2000, 3000)]);
        assert_eq!(b, vec![seg(3000, 5000)]);
        assert_eq!(kept_duration(&a) + kept_duration(&b), 5000);
        assert_eq!(cut_file(&k, 1000, 2500), vec![seg(0, 1000), seg(2500, 5000)]);
    }

    fn rec(id: u32, start: i64, dur: i64, kept: Vec<RecordingSegment>) -> RecordingInfo {
        RecordingInfo {
            id: EntityId::new(nb_model::ids::SiteId(1), id),
            asset: AssetMeta::default(),
            start_time: start,
            end_time: start + dur,
            name: String::new(),
            kept: kept_segments(&kept, dur as u64),
            order: id as i64,
        }
    }

    #[test]
    fn timeline_round_trip() {
        // Enregistrement 1 : 10 s, rogné à [2 s, 8 s] ; enregistrement 2 : 5 s entier.
        let tl = Timeline::new(vec![rec(1, 1_000_000, 10_000, vec![seg(2000, 8000)]), rec(2, 2_000_000, 5_000, vec![])]);
        assert_eq!(tl.total_ms(), 11_000);
        assert_eq!(tl.recording_span(1), Some((6_000, 11_000)));
        assert_eq!(tl.clock_at(0), Some(1_002_000));
        assert_eq!(tl.clock_at(6_500), Some(2_000_500));
        assert_eq!(tl.clock_at(11_000), Some(2_005_000));
        assert_eq!(tl.clock_at(11_001), None);
        for t in [0u64, 1234, 5999, 6000, 9000] {
            let c = tl.clock_at(t).unwrap();
            assert_eq!(tl.seek_time_for_clock(c), Some(t));
        }
        // Instant rogné → début du morceau conservé ; hors enregistrement → rien.
        assert_eq!(tl.seek_time_for_clock(1_000_500), Some(0));
        assert_eq!(tl.seek_time_for_clock(1_009_000), Some(6_000));
        assert_eq!(tl.seek_time_for_clock(1_500_000), None);
    }
}
