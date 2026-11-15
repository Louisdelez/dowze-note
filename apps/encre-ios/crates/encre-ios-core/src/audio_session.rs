//! Audio : `AVAudioSession` → `nb_app::audio::AudioCommand::Interruption`, cadence de
//! l'horloge (`Command::Tick`), barre d'enregistrement de l'éditeur.
//!
//! Tout l'audio (capture, segments, lecture, relecture) est le service unique `nb-audio` de
//! `nb-app` (`AudioController`, même contrat que le bureau). La coquille iOS ne fait que
//! configurer la session (catégorie `playAndRecord`, mode `spokenAudio`) et relayer les
//! notifications du système.

use nb_app::audio::{AudioCommand, AudioRecord};

/// `AVAudioSessionRouteChangeReason`.
pub mod route {
    pub const NEW_DEVICE_AVAILABLE: u64 = 1;
    pub const OLD_DEVICE_UNAVAILABLE: u64 = 2;
    pub const CATEGORY_CHANGE: u64 = 3;
    pub const OVERRIDE: u64 = 4;
    pub const WAKE_FROM_SLEEP: u64 = 6;
    pub const NO_SUITABLE_ROUTE: u64 = 7;
    pub const CONFIGURATION_CHANGE: u64 = 8;
}

/// Événement de session.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionEvent {
    /// `AVAudioSessionInterruptionTypeBegan` (appel, Siri, autre app).
    InterruptionBegan,
    /// `…TypeEnded` ; `should_resume` : option `ShouldResume`.
    InterruptionEnded { should_resume: bool },
    /// `AVAudioSessionRouteChangeNotification` : raison et nom de l'entrée courante.
    RouteChanged { reason: u64, input: Option<String> },
    /// Passage en arrière-plan de l'app.
    Background,
}

/// Commande audio correspondante (`None` : rien à faire).
pub fn interruption_command(ev: &SessionEvent) -> Option<AudioCommand> {
    let (kind, should_resume, input) = match ev {
        SessionEvent::InterruptionBegan => (0, false, None),
        SessionEvent::InterruptionEnded { should_resume } => (1, *should_resume, None),
        SessionEvent::RouteChanged { reason, input } => match *reason {
            route::NEW_DEVICE_AVAILABLE | route::OLD_DEVICE_UNAVAILABLE | route::OVERRIDE | route::CONFIGURATION_CHANGE => (2, false, input.clone()),
            route::NO_SUITABLE_ROUTE => (3, false, None),
            _ => return None,
        },
        SessionEvent::Background => (4, false, None),
    };
    Some(AudioCommand::Interruption { kind, should_resume, input })
}

/// Intervalle de l'horloge (ms) : chaque image pendant une capture ou une lecture (vumètre,
/// minuteur, relecture), sinon 4 fois par seconde (synchronisation, recherche au repos).
pub fn tick_interval_ms(rec: &AudioRecord) -> u32 {
    if rec.recording_state != 0 || rec.playback_state == 1 {
        16
    } else {
        250
    }
}

/// Bouton principal de la barre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarButton {
    Pause,
    Resume,
    SkipCountdown,
    None,
}

/// Barre d'enregistrement de l'éditeur (modèle).
#[derive(Clone, Debug, PartialEq)]
pub struct RecordBar {
    pub visible: bool,
    /// « Enregistrement », « En pause », « 3… », « Écriture… ».
    pub status: String,
    pub timer: String,
    /// Barres du vumètre allumées / total.
    pub bars: (u32, u32),
    pub button: BarButton,
    pub show_stop: bool,
    /// Pilule « Enregistrement en cours dans … » (autre note).
    pub elsewhere: Option<String>,
    /// Libellé VoiceOver.
    pub a11y: String,
}

/// Modèle de la barre à partir de `EditorRecord::audio`.
pub fn record_bar(rec: &AudioRecord) -> RecordBar {
    let (status, button, stop) = match rec.recording_state {
        1 => (format!("{}…", rec.countdown), BarButton::SkipCountdown, true),
        2 => (crate::l10n::tk("ios-bar-enregistrement").to_owned(), BarButton::Pause, true),
        3 => (crate::l10n::tk("ios-bar-pause").to_owned(), BarButton::Resume, true),
        4 => (crate::l10n::tk("ios-bar-ecriture").to_owned(), BarButton::None, false),
        _ => (String::new(), BarButton::None, false),
    };
    let visible = rec.recording_state != 0 || rec.recording_elsewhere.is_some();
    let a11y = if rec.recording_state == 0 { String::new() } else { format!("{status}, {}", rec.elapsed_text) };
    RecordBar { visible, status, timer: rec.elapsed_text.clone(), bars: (rec.level_bars.min(rec.meter_bars), rec.meter_bars), button, show_stop: stop, elsewhere: rec.recording_elsewhere.clone(), a11y }
}

/// Commande du bouton principal.
pub fn bar_command(b: BarButton) -> Option<AudioCommand> {
    match b {
        BarButton::Pause => Some(AudioCommand::Pause),
        BarButton::Resume => Some(AudioCommand::Resume),
        BarButton::SkipCountdown => Some(AudioCommand::SkipCountdown),
        BarButton::None => None,
    }
}

/// Bouton micro de la barre de navigation : enregistrer ou arrêter.
pub fn mic_command(rec: &AudioRecord) -> AudioCommand {
    if rec.recording_state == 0 {
        AudioCommand::Record
    } else {
        AudioCommand::Stop
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interruptions_and_routes() {
        assert_eq!(interruption_command(&SessionEvent::InterruptionBegan), Some(AudioCommand::Interruption { kind: 0, should_resume: false, input: None }));
        assert_eq!(interruption_command(&SessionEvent::InterruptionEnded { should_resume: true }), Some(AudioCommand::Interruption { kind: 1, should_resume: true, input: None }));
        assert_eq!(
            interruption_command(&SessionEvent::RouteChanged { reason: route::OLD_DEVICE_UNAVAILABLE, input: Some("Micro iPad".into()) }),
            Some(AudioCommand::Interruption { kind: 2, should_resume: false, input: Some("Micro iPad".into()) })
        );
        assert_eq!(interruption_command(&SessionEvent::RouteChanged { reason: route::NO_SUITABLE_ROUTE, input: None }).map(|c| matches!(c, AudioCommand::Interruption { kind: 3, .. })), Some(true));
        assert_eq!(interruption_command(&SessionEvent::RouteChanged { reason: route::CATEGORY_CHANGE, input: None }), None);
        assert!(matches!(interruption_command(&SessionEvent::Background), Some(AudioCommand::Interruption { kind: 4, .. })));
    }

    #[test]
    fn bar_model_and_cadence() {
        let mut r = AudioRecord::default();
        assert!(!record_bar(&r).visible);
        assert_eq!(tick_interval_ms(&r), 250);
        assert_eq!(mic_command(&r), AudioCommand::Record);
        r.recording_state = 2;
        r.elapsed_text = "1:05".into();
        r.level_bars = 9;
        let b = record_bar(&r);
        assert!(b.visible && b.show_stop);
        assert_eq!((b.button, b.bars, b.a11y.as_str()), (BarButton::Pause, (4, 4), "Enregistrement, 1:05"));
        assert_eq!(tick_interval_ms(&r), 16);
        assert_eq!(mic_command(&r), AudioCommand::Stop);
        r.recording_state = 3;
        assert_eq!(bar_command(record_bar(&r).button), Some(AudioCommand::Resume));
        r.recording_state = 1;
        r.countdown = 2;
        assert_eq!(record_bar(&r).status, "2…");
        r.recording_state = 0;
        r.recording_elsewhere = Some("Chimie".into());
        assert!(record_bar(&r).visible && !record_bar(&r).show_stop);
    }
}
