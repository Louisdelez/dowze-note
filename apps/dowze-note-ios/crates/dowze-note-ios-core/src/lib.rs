//! # dowze-note-ios-core — logique de la coquille iOS sans UIKit
//!
//! Tout ce qui peut être décidé sans toucher à UIKit vit ici, pour être **testé sur l'hôte**
//! (`cargo test -p dowze-note-ios-core`) alors que la coquille (`dowze-note-ios`) ne peut être que
//! vérifiée à la compilation tant que Xcode n'est pas installé :
//!
//! * [`geometry`] : points, tailles, rectangles, marges (pt UIKit) ;
//! * [`layout`] : colonnes du `UISplitViewController`, grille et liste des notes (Dynamic Type),
//!   emplacements et aimantation de la boîte à outils, tailles des popovers, trieur de pages ;
//! * [`gestures`] : arbitre des touchers du canevas (Pencil ↔ doigts, rejet de la paume, option
//!   « dessiner au doigt », pincer/glisser à deux doigts, tap à deux doigts = annuler, à trois
//!   doigts = rétablir) ;
//! * [`pencil`] : double-tap et pression (squeeze) du Pencil selon les préférences système et
//!   celles de Dowze Note, aperçu de survol ;
//! * [`input`] : `UITouch` brut → échantillons `nb-app` / `nb-ink`, suivi des propriétés
//!   estimées (`estimationUpdateIndex`) ;
//! * [`text_input`] : modèle de `UITextInput` (positions UTF-16, texte marqué de l'IME) au-dessus
//!   d'un moteur de texte (le `TextEditor` de `nb-text` dans la coquille) ;
//! * [`shortcuts`] : table des raccourcis clavier (`UIKeyCommand`) de l'inventaire §25 ;
//! * [`frame`] : cadence du `CADisplayLink` (120 Hz en tracé, pause au repos) ;
//! * [`audio_session`] : notifications `AVAudioSession` → commandes `nb-audio`, barre
//!   d'enregistrement, cadence de l'horloge ;
//! * [`edit_menu`] : menu d'édition de la sélection → `EditCommand` ;
//! * [`scenes`] : une fenêtre par note (iPad), présentation sur écran externe ;
//! * [`formats`] : formats d'export et d'import ;
//! * [`sync_ui`], [`study_ui`] : réglages de synchronisation, révision des cartes ;
//! * [`settings`] : préférences propres à iOS ;
//! * [`store_kit`] : achats par le StoreKit d'origine (identifiant de transaction au serveur) ;
//! * [`managed`] : configuration gérée (MDM) ; [`paywall`] : feuilles d'incitation ;
//! * [`links`] : liens `dowze-note://`, adresses du serveur ; [`reminders`] : rappels en notification ;
//! * [`transcript_ui`] : libellés des transcriptions ;
//! * [`auth`] : connexion (lien par e-mail, Sign in with Apple), jetons, suppression du compte ;
//! * [`consent`] : accord pour l'IA ; [`report`] : signalement d'une réponse de l'IA ;
//! * [`net_plan`] : exécuteur de la file réseau de `nb-app` ;
//! * [`l10n`] : langue de l'appareil, catalogues de la coquille ;
//! * [`theme`], [`a11y`] : couleurs de Dowze Note et libellés VoiceOver.

pub mod a11y;
pub mod auth;
pub mod consent;
pub mod l10n;
pub mod net_plan;
pub mod report;
pub mod audio_session;
pub mod edit_menu;
pub mod formats;
pub mod scenes;
pub mod study_ui;
pub mod sync_ui;
pub mod frame;
pub mod geometry;
pub mod graph_form;
pub mod gestures;
pub mod input;
pub mod layout;
pub mod links;
pub mod managed;
pub mod paywall;
pub mod pencil;
pub mod privacy_manifest;
pub mod reminders;
pub mod settings;
pub mod shortcuts;
pub mod store_kit;
pub mod text_input;
pub mod theme;
pub mod transcript_ui;

pub use geometry::{Insets, Point, Rect, Size};
