//! Transcriptions (whisper.cpp local) : sections par enregistrement, segments (toucher = aller
//! au passage), lancer / annuler, langue, modèles (téléchargement avec avancement,
//! suppression), copier tout, sous-titres en direct.

use dowze_note_ios_core::l10n::tk;
use dowze_note_ios_core::transcript_ui::{can_cancel, can_start, model_status, section_status};
use nb_app::api::{Command, Reply};
use nb_app::billing::Gate;
use nb_app::transcribe::{TranscribeCommand, TranscribeReply};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::{UIFontTextStyleBody, UIFontTextStyleCallout, UIFontTextStyleFootnote};

use super::list_panel::ListPanel;
use super::util;
use crate::app::state::{self, Change};

fn transcribe(handle: u64, cmd: TranscribeCommand) -> Option<TranscribeReply> {
    match state::dispatch(Command::Transcribe { handle: Some(handle), cmd }) {
        Reply::Transcribe(TranscribeReply::Error { message }) => {
            state::broadcast(&Change::Toast(message));
            None
        }
        Reply::Transcribe(r) => Some(r),
        _ => None,
    }
}

/// Panneau « Transcriptions » de la note `handle`.
pub fn transcript_panel(handle: u64, mtm: MainThreadMarker) -> Retained<ListPanel> {
    let panel = ListPanel::new(mtm, tk("ios-common-transcriptions"), move |p, stack| {
        let r = state::with(|a| a.core.transcript_record(Some(handle))).unwrap_or_default();
        let live_on = state::with(|a| a.core.live_captions).unwrap_or(false);
        let weak = p.weak();
        p.row(stack, tk("ios-transcript-sous-titres-direct"), if live_on { tk("ios-transcript-actives-pendant-enregistrements") } else { tk("ios-transcript-desactives") }, if live_on { "captions.bubble.fill" } else { "captions.bubble" }, Some(Box::new(move || {
            if !live_on {
                if let Some(vc) = weak.load() {
                    if !crate::services::gate(&vc, Gate::LiveTranscription) {
                        return;
                    }
                }
            }
            state::dispatch(Command::SetLiveCaptions { enabled: !live_on });
            state::broadcast(&Change::Transcript { handle, caption: None });
        })), None);
        if let Some(l) = &r.live {
            p.header(stack, tk("ios-transcript-direct"));
            let text = format!("{}{}{}", l.stable, if l.stable.is_empty() { "" } else { " " }, l.tail);
            p.text(stack, if text.trim().is_empty() { tk("ios-transcript-ecoute") } else { &text }, unsafe { UIFontTextStyleBody });
            if l.incomplete {
                p.text(stack, tk("ios-transcript-transcription-direct-interrompue"), unsafe { UIFontTextStyleFootnote });
            }
            if !l.error.is_empty() {
                p.text(stack, &l.error, unsafe { UIFontTextStyleFootnote });
            }
        }
        if r.sections.is_empty() && r.live.is_none() {
            p.text(stack, tk("ios-transcript-aucun-enregistrement-transcrire"), unsafe { UIFontTextStyleFootnote });
        }
        for s in &r.sections {
            p.header(stack, &s.title);
            p.text(stack, &section_status(s.state, s.progress, &s.error), unsafe { UIFontTextStyleFootnote });
            let rec = s.recording.clone();
            if can_start(s.state) {
                p.row(stack, tk("ios-transcript-transcrire"), "", "text.bubble", Some(Box::new(move || {
                    transcribe(handle, TranscribeCommand::Start { recording: rec.clone() });
                })), None);
            } else if can_cancel(s.state) {
                p.row(stack, tk("ios-common-annuler"), "", "xmark.circle", Some(Box::new(move || {
                    transcribe(handle, TranscribeCommand::Cancel { recording: rec.clone() });
                })), None);
            }
            for seg in &s.segments {
                let (rec, ms) = (s.recording.clone(), seg.file_ms);
                let who = seg.speaker.map(|n| format!("{} · ", dowze_note_ios_core::l10n::t_args("ios-transcript-speaker", &[("n", (n + 1).into())]))).unwrap_or_default();
                p.row(stack, &seg.text, &format!("{who}{}", seg.time_label), if seg.active { "speaker.wave.2.fill" } else { "text.alignleft" }, Some(Box::new(move || {
                    if let Some(TranscribeReply::Seek { timeline_ms }) = transcribe(handle, TranscribeCommand::SeekTo { recording: rec.clone(), file_ms: ms }) {
                        state::audio(Some(handle), nb_app::audio::AudioCommand::Seek { ms: timeline_ms });
                    }
                })), None);
            }
        }
        if r.sections.iter().any(|s| !s.segments.is_empty()) {
            p.row(stack, "Copier tout", "", "doc.on.doc", Some(Box::new(move || {
                if let Some(TranscribeReply::Text(t)) = transcribe(handle, TranscribeCommand::CopyAll) {
                    unsafe { objc2_ui_kit::UIPasteboard::generalPasteboard().setString(Some(&util::ns(&t))) };
                }
            })), None);
        }
        // Langue.
        p.header(stack, tk("ios-common-langue"));
        let mtm = p.mtm();
        let langs: Vec<_> = std::iter::once(("auto".to_owned(), tk("ios-transcript-detection-automatique").to_owned())).chain(r.languages.iter().map(|l| (l.code.clone(), l.name.clone()))).collect();
        let current = langs.iter().find(|(c, _)| *c == r.language).map(|(_, n)| n.clone()).unwrap_or_else(|| r.language.clone());
        let items = langs
            .into_iter()
            .map(|(code, name)| {
                let on = code == r.language;
                Retained::into_super(util::checked(
                    util::action(&name, None, mtm, move || {
                        transcribe(handle, TranscribeCommand::SetLanguage { code: code.clone() });
                        state::broadcast(&Change::Transcript { handle, caption: None });
                    }),
                    on,
                ))
            })
            .collect();
        p.row(stack, &current, tk("ios-transcript-langue-parlee"), "globe", None, Some(util::menu(tk("ios-common-langue"), items, mtm)));
        // Modèles.
        p.header(stack, tk("ios-common-modeles"));
        if !r.local_engine {
            p.text(stack, tk("ios-transcript-moteur-local-indisponible-transcription-passe"), unsafe { UIFontTextStyleFootnote });
        }
        for m in &r.models {
            let status = model_status(&m.id, m.size_mb, m.state, m.progress, m.selected);
            let (id1, id2, id3, id4) = (m.id.clone(), m.id.clone(), m.id.clone(), m.id.clone());
            let mut items: Vec<Retained<objc2_ui_kit::UIMenuElement>> = Vec::new();
            if m.state == 3 && !m.selected {
                items.push(Retained::into_super(util::action(tk("ios-transcript-utiliser-ce-modele"), Some("checkmark"), mtm, move || {
                    transcribe(handle, TranscribeCommand::SetModel { id: id1.clone() });
                    state::broadcast(&Change::Transcript { handle, caption: None });
                })));
            }
            if matches!(m.state, 0 | 1 | 4) {
                let size = u64::from(m.size_mb);
                items.push(Retained::into_super(util::action(tk("ios-transcript-telecharger"), Some("arrow.down.circle"), mtm, move || {
                    // Place libre vérifiée avant le téléchargement (modèle + 200 Mo de marge).
                    let needed = size + 200;
                    if let Some(free) = crate::files::free_disk_mb().filter(|f| *f < needed) {
                        state::broadcast(&Change::Toast(dowze_note_ios_core::l10n::t_args("transcribe-disk-full", &[("needed", needed.into()), ("free", free.into())])));
                        return;
                    }
                    transcribe(handle, TranscribeCommand::DownloadModel { id: id2.clone() });
                })));
            }
            if m.state == 2 {
                items.push(Retained::into_super(util::action(tk("ios-transcript-interrompre"), Some("pause.circle"), mtm, move || {
                    transcribe(handle, TranscribeCommand::CancelDownload { id: id3.clone() });
                })));
            }
            if matches!(m.state, 1 | 3) {
                items.push(Retained::into_super(util::destructive(util::action(tk("ios-common-supprimer"), Some("trash"), mtm, move || {
                    transcribe(handle, TranscribeCommand::DeleteModel { id: id4.clone() });
                    state::broadcast(&Change::Transcript { handle, caption: None });
                }))));
            }
            let sub = if m.error.is_empty() { String::new() } else { m.error.clone() };
            p.row(stack, &status, &sub, "cpu", None, (!items.is_empty()).then(|| util::menu(&m.id, items, mtm)));
        }
        p.text(stack, tk("ios-transcript-modeles-sont-telecharges-fois-puis"), unsafe { UIFontTextStyleCallout });
    });
    panel.reload_on(move |c| matches!(c, Change::Transcript { handle: h, .. } if *h == handle));
    panel
}
