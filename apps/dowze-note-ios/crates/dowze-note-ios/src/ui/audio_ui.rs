//! Audio dans l'éditeur (spec 26) : barre d'enregistrement (décompte, minuteur, vumètre,
//! pause / reprise, arrêt, pilule « enregistrement en cours dans… ») et panneau audio (lecture,
//! ±10 s, vitesse, liste des enregistrements : lire, renommer, exporter, supprimer). Tout passe
//! par `Command::Audio` (`nb-audio`, même contrat que le bureau) ; modèle de la barre :
//! `dowze_note_ios_core::audio_session::record_bar`.

use dowze_note_ios_core::l10n::tk;
use dowze_note_ios_core::audio_session::{bar_command, record_bar, BarButton};
use dowze_note_ios_core::theme::Token;
use nb_app::audio::{AudioCommand, AudioRecord, AudioReply, SPEEDS};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::CGSize;
use objc2_ui_kit::{UIButton, UIButtonConfiguration, UILabel, UILayoutConstraintAxis, UIProgressView, UIStackView, UIStackViewAlignment, UIView, UIViewController};

use super::popovers::PanelController;
use super::theme;
use super::util::{self, action, menu, ns};
use crate::app::state;

/// Barre d'enregistrement posée sous la barre de navigation de l'éditeur.
pub struct RecordBarView {
    pub view: Retained<UIView>,
    status: Retained<UILabel>,
    timer: Retained<UILabel>,
    meter: Retained<UIProgressView>,
    primary: Retained<UIButton>,
    stop: Retained<UIButton>,
    last: std::cell::Cell<BarButton>,
}

impl RecordBarView {
    pub fn new(mtm: MainThreadMarker, handle: u64) -> Self {
        let view = UIView::new(mtm);
        view.setBackgroundColor(Some(&theme::color(Token::Surface2)));
        view.layer().setCornerRadius(18.0);
        view.setHidden(true);
        let dot = util::label("●", unsafe { objc2_ui_kit::UIFontTextStyleBody }, mtm);
        unsafe { dot.setTextColor(Some(&theme::color(Token::Danger))) };
        let status = util::label("", unsafe { objc2_ui_kit::UIFontTextStyleSubheadline }, mtm);
        let timer = util::label("0:00", unsafe { objc2_ui_kit::UIFontTextStyleHeadline }, mtm);
        let meter = UIProgressView::new(mtm);
        meter.setProgressTintColor(Some(&theme::color(Token::Accent)));
        util::activate(&[meter.widthAnchor().constraintEqualToConstant(60.0)]);
        let primary = util::icon_button("pause.fill", tk("ios-audio-pause"), mtm, move || {
            let b = state::with(|a| record_bar(&a.core.audio_record(Some(handle))).button).unwrap_or(BarButton::None);
            if let Some(c) = bar_command(b) {
                state::audio(Some(handle), c);
            }
        });
        let stop = util::icon_button("stop.fill", tk("ios-common-arreter-enregistrement"), mtm, move || {
            state::audio(Some(handle), AudioCommand::Stop);
            crate::audio::set_active(false);
        });
        let views = [Retained::into_super(dot), Retained::into_super(status.clone()), Retained::into_super(timer.clone()), Retained::into_super(meter.clone()), Retained::into_super(Retained::into_super(primary.clone())), Retained::into_super(Retained::into_super(stop.clone()))];
        let views: Vec<Retained<UIView>> = views.into_iter().collect();
        let stack = UIStackView::initWithArrangedSubviews(UIStackView::alloc(mtm), &objc2_foundation::NSArray::from_retained_slice(&views));
        stack.setAxis(UILayoutConstraintAxis::Horizontal);
        stack.setAlignment(UIStackViewAlignment::Center);
        stack.setSpacing(10.0);
        view.addSubview(&stack);
        util::pin_edges(&stack, &view, 6.0);
        util::ax_group(&view);
        RecordBarView { view, status, timer, meter, primary, stop, last: std::cell::Cell::new(BarButton::None) }
    }

    /// Nouvelle vue audio de la note.
    pub fn update(&self, rec: &AudioRecord) {
        let m = record_bar(rec);
        self.view.setHidden(!m.visible);
        if !m.visible {
            return;
        }
        let status = match &m.elsewhere {
            Some(note) if rec.recording_state == 0 => dowze_note_ios_core::l10n::t_args("ios-audio-recording-in", &[("note", note.as_str().into())]),
            _ => m.status.clone(),
        };
        self.status.setText(Some(&ns(&status)));
        self.timer.setText(Some(&ns(&m.timer)));
        self.timer.setHidden(rec.recording_state == 0);
        self.meter.setProgress(if m.bars.1 == 0 { 0.0 } else { m.bars.0 as f32 / m.bars.1 as f32 });
        self.meter.setHidden(rec.recording_state != 2);
        if self.last.replace(m.button) != m.button {
            let (sym, label) = match m.button {
                BarButton::Pause => ("pause.fill", tk("ios-audio-pause")),
                BarButton::Resume => ("record.circle", tk("ios-audio-reprendre")),
                BarButton::SkipCountdown => ("forward.end.fill", tk("ios-audio-passer-decompte")),
                BarButton::None => ("hourglass", tk("ios-common-ecriture")),
            };
            let cfg = UIButtonConfiguration::plainButtonConfiguration(MainThreadMarker::from(&*self.primary));
            cfg.setImage(util::symbol(sym).as_deref());
            self.primary.setConfiguration(Some(&cfg));
            util::ax_label(&self.primary, label);
        }
        self.primary.setHidden(m.button == BarButton::None);
        self.stop.setHidden(!m.show_stop);
        util::ax_label(&self.view, &m.a11y);
    }
}

/// Panneau audio : lecture et enregistrements de la note.
pub fn audio_panel(handle: u64, mtm: MainThreadMarker) -> Retained<PanelController> {
    let rec = state::with(|a| a.core.audio_record(Some(handle))).unwrap_or_default();
    PanelController::new(mtm, "Audio", move |panel, stack| {
        let mtm = panel.mtm();
        let pos = util::label(&format!("{} / {}", rec.position_text, rec.duration_text), unsafe { objc2_ui_kit::UIFontTextStyleHeadline }, mtm);
        util::ax_label(&pos, &rec.position_a11y);
        stack.addArrangedSubview(&pos);
        let row = UIStackView::new(mtm);
        row.setAxis(UILayoutConstraintAxis::Horizontal);
        row.setSpacing(16.0);
        let back = util::icon_button("gobackward.10", tk("ios-audio-reculer-10-secondes"), mtm, move || {
            state::audio(Some(handle), AudioCommand::Skip { delta_ms: -nb_app::audio::SKIP_MS });
        });
        let play = util::icon_button(if rec.playback_state == 1 { "pause.fill" } else { "play.fill" }, if rec.playback_state == 1 { tk("ios-audio-pause") } else { tk("ios-audio-lire") }, mtm, move || {
            crate::audio::set_active(true);
            state::audio(Some(handle), AudioCommand::TogglePlayback);
        });
        play.setEnabled(rec.can_play);
        let fwd = util::icon_button("goforward.10", tk("ios-audio-avancer-10-secondes"), mtm, move || {
            state::audio(Some(handle), AudioCommand::Skip { delta_ms: nb_app::audio::SKIP_MS });
        });
        let speeds = SPEEDS
            .iter()
            .map(|s| {
                let s = *s;
                Retained::into_super(util::checked(
                    action(&format!("{s}×"), None, mtm, move || {
                        state::audio(Some(handle), AudioCommand::SetSpeed { speed: s });
                    }),
                    (rec.speed - s).abs() < 0.01,
                ))
            })
            .collect();
        let cfg = UIButtonConfiguration::plainButtonConfiguration(mtm);
        cfg.setTitle(Some(&ns(&format!("{}×", rec.speed))));
        let speed = UIButton::buttonWithConfiguration_primaryAction(&cfg, None);
        speed.setMenu(Some(&menu(tk("ios-audio-vitesse"), speeds, mtm)));
        speed.setShowsMenuAsPrimaryAction(true);
        util::ax_label(&speed, tk("ios-audio-vitesse-lecture"));
        for b in [back, play, fwd, speed] {
            row.addArrangedSubview(&b);
        }
        stack.addArrangedSubview(&row);
        let hidden = rec.replay_hidden;
        let replay = util::icon_button(if hidden { "eye" } else { "eye.slash" }, if hidden { tk("ios-audio-montrer-encre-venir") } else { tk("ios-audio-masquer-encre-venir") }, mtm, move || {
            state::audio(Some(handle), AudioCommand::SetReplayHidden { hidden: !hidden });
        });
        stack.addArrangedSubview(&replay);
        if rec.recordings.is_empty() {
            stack.addArrangedSubview(&util::label(tk("ios-audio-aucun-enregistrement-cette-note"), unsafe { objc2_ui_kit::UIFontTextStyleFootnote }, mtm));
        }
        let weak = objc2::rc::Weak::from_retained(&objc2::Message::retain(panel));
        for r in rec.recordings.iter() {
            let (id, name) = (r.id.clone(), r.name.clone());
            let (i1, i2, i3, i4) = (id.clone(), id.clone(), id.clone(), id.clone());
            let w2 = weak.clone();
            let w3 = weak.clone();
            let items = vec![
                Retained::into_super(action(tk("ios-audio-lire"), Some("play"), mtm, move || {
                    crate::audio::set_active(true);
                    state::audio(Some(handle), AudioCommand::PlayRecording { id: i1.clone() });
                })),
                Retained::into_super(action(tk("ios-common-renommer-2"), Some("pencil"), mtm, move || {
                    let Some(p) = w2.load() else { return };
                    let id = i2.clone();
                    util::prompt(&p, tk("ios-audio-renommer-enregistrement"), &name, tk("ios-common-renommer"), move |n| {
                        state::audio(Some(handle), AudioCommand::Rename { id: id.clone(), name: n });
                    });
                })),
                Retained::into_super(action(tk("ios-audio-exporter-wav"), Some("square.and.arrow.up"), mtm, move || {
                    let Some(p) = w3.load() else { return };
                    if let nb_app::api::Reply::Audio(AudioReply::File(f)) = state::audio(Some(handle), AudioCommand::Export { id: i3.clone(), format: 0 }) {
                        super::share::share_file(&p, f, None);
                    }
                })),
                Retained::into_super(util::destructive(action(tk("ios-common-supprimer"), Some("trash"), mtm, move || {
                    state::audio(Some(handle), AudioCommand::Delete { ids: vec![i4.clone()] });
                }))),
            ];
            let cfg = UIButtonConfiguration::plainButtonConfiguration(mtm);
            cfg.setTitle(Some(&ns(&format!("{} — {}", r.name, r.duration))));
            cfg.setImage(util::symbol("waveform").as_deref());
            cfg.setImagePadding(8.0);
            let b = UIButton::buttonWithConfiguration_primaryAction(&cfg, None);
            b.setMenu(Some(&menu(&r.name, items, mtm)));
            b.setShowsMenuAsPrimaryAction(true);
            b.setContentHorizontalAlignment(objc2_ui_kit::UIControlContentHorizontalAlignment::Leading);
            stack.addArrangedSubview(&b);
        }
        // Transcriptions de la note (whisper.cpp sur l'appareil) et sous-titres en direct.
        #[cfg(feature = "transcribe")]
        {
            let w = weak.clone();
            let t = util::icon_button("text.bubble", tk("ios-common-transcriptions"), mtm, move || {
                let Some(p) = w.load() else { return };
                let panel = super::transcript_ui::transcript_panel(handle, p.mtm());
                super::features::present_sheet(&p, &panel);
            });
            let cfg = UIButtonConfiguration::grayButtonConfiguration(mtm);
            cfg.setTitle(Some(&ns(tk("ios-audio-transcriptions"))));
            cfg.setImage(util::symbol("text.bubble").as_deref());
            cfg.setImagePadding(8.0);
            t.setConfiguration(Some(&cfg));
            stack.addArrangedSubview(&t);
        }
        let _ = CGSize::new(0.0, 0.0);
    })
}

/// Toast audio (clé + texte) : alerte brève.
pub fn show_notice(vc: &UIViewController, n: &nb_app::audio::AudioNotice) {
    if let nb_app::audio::AudioNotice::Show(t) = n {
        if t.error {
            util::alert(vc, "Audio", &t.text);
        } else {
            log::info!("dowze-note audio : {}", t.text);
        }
    }
}
