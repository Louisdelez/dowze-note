# Dowze Note pour iPad et iPhone — UIKit piloté depuis Rust

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Application iPadOS / iOS de Dowze Note **écrite à 100 % en Rust** : aucune ligne de Swift, d'Objective-C
ni de SwiftUI (décision du propriétaire, `docs/adr/ADR-001-interface.md`, dernière section). Les
contrôles sont de vrais objets UIKit créés et pilotés depuis Rust avec `objc2` / `objc2-ui-kit`
(donc VoiceOver, Dynamic Type, mode sombre, Stage Manager, menus et popovers système « gratuits ») ;
le canevas est une `UIView` Rust adossée à une `CAMetalLayer` dans laquelle `nb-render` (wgpu / Metal)
dessine.

> **État (13 novembre 2026)** : tout le code **se vérifie à la compilation** (`cargo check` et
> `cargo clippy -D warnings` pour `aarch64-apple-ios`, `aarch64-apple-ios-sim`, `x86_64-apple-ios`)
> et la logique sans UIKit est **testée sur l'hôte** (35 tests). Rien n'a encore été **lié, signé
> ni exécuté** : Xcode n'est pas installé sur la machine de développement. Voir § 6.

## 1. Architecture

```text
apps/dowze-note-ios/                     espace de travail cargo autonome (CARGO_TARGET_DIR=apps/dowze-note-ios/target)
├── crates/dowze-note-ios-core/          logique SANS UIKit, testée sur l'hôte
│   ├── geometry.rs                 points, tailles, rectangles, marges (pt UIKit)
│   ├── layout.rs                   colonnes du split view, grille/liste des notes (Dynamic Type),
│   │                               boîte à outils (emplacements, aimantation, iPhone en bas),
│   │                               tailles des popovers, trieur de pages, barre de l'éditeur
│   ├── gestures.rs                 arbitre des touchers : Pencil / doigts / paume, « dessiner au doigt »,
│   │                               pincer-glisser à 2 doigts, tap 2 doigts = annuler, 3 doigts = rétablir
│   ├── pencil.rs                   double-tap et pression (Pencil Pro) selon préférences système/Dowze Note,
│   │                               outil temporaire maintenu, aperçu de survol
│   ├── input.rs                    nb_ink::touch (RawTouch, EstimationTracker, PalmRejection) réexporté ;
│   │                               PointerEvent nb-app (roulis, indice d'estimation), UpdateEstimated
│   ├── text_input.rs               modèle UITextInput : positions UTF-16 ↔ rangs, texte marqué (IME)
│   ├── shortcuts.rs                raccourcis clavier de l'inventaire §25 par contexte
│   ├── frame.rs                    cadence du CADisplayLink (120 Hz en tracé, pause au repos)
│   ├── audio_session.rs            AVAudioSession → AudioCommand::Interruption, barre d'enregistrement, cadence
│   ├── edit_menu.rs                menu d'édition de la sélection → EditCommand (couleur, groupe, ordre, verrou, image)
│   ├── scenes.rs                   une fenêtre par note (iPad), sélecteur (iPhone), géométrie de la présentation
│   ├── formats.rs                  formats d'export (PDF, .ntb, Markdown, RTF, texte, PNG, JPEG) et d'import
│   ├── sync_ui.rs, study_ui.rs     réglages de synchronisation, boutons de révision
│   ├── store_kit.rs, managed.rs    StoreKit d'origine → BillingCommand (produits, issue d'une transaction,
│   │                               vérification par identifiant, restauration) ; configuration gérée
│   ├── paywall.rs, links.rs        feuilles d'incitation (Decision) ; liens dowze-note://
│   ├── reminders.rs                notification locale du rappel (délai, texte, identifiants)
│   ├── transcript_ui.rs            libellés des transcriptions, modèles, sous-titres en direct
│   ├── graph_form.rs               saisie des bornes et des fonctions d'un graphe
│   ├── settings.rs                 préférences iOS (NSUserDefaults, JSON)
│   └── theme.rs, a11y.rs           couleurs de Dowze Note (clair/sombre), libellés VoiceOver
├── crates/dowze-note-ios/               l'application (code iOS sous cfg(target_os = "ios"))
│   ├── main.rs                     UIApplicationMain (stub explicatif sur l'hôte)
│   ├── app/                        délégué d'application (barre des menus), délégué de scène
│   │                               (multi-fenêtre, ouvrir dans une nouvelle fenêtre, URL, restauration),
│   │                               état partagé (AppCore de nb-app sur SQLite), NSUserDefaults
│   ├── ui/library.rs               UISplitViewController : barre latérale (collections, sujets, dossiers,
│   │                               séparateurs), notes en grille/liste (mise en page compositionnelle),
│   │                               UISearchController, menus contextuels, balayages, glisser-déposer
│   ├── ui/editor.rs                éditeur : canevas, barre de navigation (titre renommable, annuler,
│   │                               rétablir, micro, pages, partage, ⋯), menu de sélection, raccourcis
│   ├── ui/toolbox.rs               boîte à outils flottante déplaçable et aimantée, menus de position
│   ├── ui/popovers.rs              popovers stylo/crayon/surligneur/plume, gomme, sélection, formes,
│   │                               texte, palette du Pencil (UIColorWell, curseurs à crans)
│   ├── ui/page_sorter.rs           gestionnaire de pages (réorganiser, dupliquer, signet, supprimer)
│   ├── ui/paper.rs                 papier et format (page ou toutes les pages)
│   ├── ui/photos.rs                PHPickerViewController (photos), images déposées au point de dépôt,
│   │                               insertion par nb_app::images
│   ├── ui/share.rs                 UIActivityViewController, UIDocumentPicker (import/export Fichiers),
│   │                               glisser-déposer de fichiers depuis/vers d'autres apps
│   ├── ui/settings.rs              réglages (Pencil, gestes, écriture, apparence, papier par défaut)
│   ├── ui/keys.rs                  UIKeyCommand, barre des menus d'iPadOS (UIMenuBuilder)
│   ├── canvas/view.rs              DowzeNoteCanvasView : +layerClass = CAMetalLayer, touches fusionnés/prédits,
│   │                               force, altitude, azimut, roulis, propriétés estimées, UIHoverGestureRecognizer,
│   │                               UIPencilInteraction (tap, squeeze), UIIndirectScribbleInteraction
│   ├── canvas/gpu.rs               wgpu sur la CAMetalLayer + nb_app::canvas::CanvasView
│   ├── canvas/display_link.rs      CADisplayLink (preferredFrameRateRange 80–120 Hz)
│   ├── canvas/text_input.rs        UIView conforme à UITextInput (+ UITextPosition/UITextRange Rust)
│   │                               qui pilote le TextEditor de nb-text
│   ├── audio.rs                    AVAudioSession (playAndRecord, spokenAudio), interruptions, routes, autorisation
│   ├── ui/audio_ui.rs              barre d'enregistrement, panneau audio (nb-audio via Command::Audio)
│   ├── ui/presentation.rs          scène de l'écran externe (rôle ExternalDisplayNonInteractive)
│   ├── ui/switcher.rs              sélecteur de notes ; ui/study.rs cartes d'étude ; ui/features.rs modèles,
│   │                               autocollants, recherche ; ui/list_panel.rs panneau reconstruisible
│   ├── services.rs                 Vision, whisper, calendrier, abonnement, Learn : pas d'horloge, requêtes,
│   │                               StoreKit (observateur), UNUserNotificationCenter, ASWebAuthenticationSession
│   ├── net.rs                      NSURLSession (serveur Dowze Note + jeton, réponses sur le fil principal)
│   ├── ui/transcript_ui.rs, ui/learn_ui.rs, ui/calendar_ui.rs, ui/billing_ui.rs, ui/graph_ui.rs
│   │                               transcriptions, Learn et chat, calendrier, abonnement, graphe et écriture
│   └── files.rs                    dossiers, import (PDF, .ntb), export (PDF, .ntb), URL sécurisées
├── resources/                      Info.plist (modèle), droits, Assets.xcassets (icône, couleurs), icônes PNG
└── scripts/                        check-ios.sh (sans Xcode), build-ios.sh (avec Xcode)
```

### Principes

* **Une seule langue.** Les classes Objective-C nécessaires (délégués, contrôleurs, vues, cibles
  d'actions, positions de texte) sont définies en Rust avec `objc2::define_class!` et enregistrées
  dans le runtime au lancement ; `UIApplicationMain` reçoit le nom de la classe du délégué Rust.
* **Pas de storyboard.** Écran de lancement par `UILaunchScreen` (couleur du catalogue), scènes par
  `UIApplicationSceneManifest` → `DowzeNoteSceneDelegate`.
* **Cœur partagé.** Tout l'état d'écran vient de `nb-app` (`AppCore`, `LibraryController`,
  `EditorController`, `CanvasView`) ; la coquille ne fait que présenter et relayer. Toute
  modification passe par `AppCore::dispatch(Command)` quand une commande existe (bibliothèque :
  favori, dupliquer, récupérer, purger, vider la corbeille, recherche validée, sujets / dossiers /
  séparateurs, renommer, supprimer, déplacer, déplier, tri, présentation ; éditeur :
  `PointerEvent`, `UpdateEstimated`, `SetInsets`, outils, couleur, épaisseur, annuler, zoom,
  pages). Restent des appels directs à `EditorController`, faute de commande : couper / copier /
  coller / dupliquer / supprimer la sélection, opérations du gestionnaire de pages, papier,
  disposition, styles de la boîte à outils (popovers), emplacement de la boîte, insertion
  d'image (`nb_app::images`), vignettes (`CanvasView::begin_thumbnail`). Les rappels de
  `nb-app` sont mis en file puis distribués *après* l'emprunt de l'état (pas de double emprunt quand
  UIKit rappelle une source de données pendant un `reloadData`).
* **Canevas maître de ses touchers.** Les reconnaisseurs de gestes UIKit annuleraient les touchers
  et retarderaient le trait : le canevas reçoit tous les `UITouch` et l'arbitre de `dowze-note-ios-core`
  décide (Pencil → trait ; doigts → navigation, annuler, rétablir ; paume → ignorée). Seuls le
  survol et le déplacement de la boîte à outils utilisent des reconnaisseurs.
* **Latence.** `coalescedTouches` + `predictedTouches` vers `StrokeBuilder` (via
  `Command::PointerEvent`) ; forces / angles définitifs (`touchesEstimatedPropertiesUpdated:`) par
  `Command::UpdateEstimated` ; `CAMetalLayer.presentsWithTransaction = NO`, 3 drawables,
  `CADisplayLink` à 120 Hz pendant le tracé, pause au repos.
* **Accessibilité.** Libellés, indications et traits sur chaque bouton, cellule, curseur et
  interrupteur ; canevas `allowsDirectInteraction` (VoiceOver laisse passer le Pencil) avec une valeur
  « Page n sur m, zoom z % » ; polices `preferredFontForTextStyle` + Dynamic Type (grilles
  recalculées), grand visualiseur de contenu sur les boutons de la barre.
* **iPhone.** Classe compacte : split view replié, menu « Dossiers », boîte à outils en bas,
  popovers en feuilles (détentes moyenne et grande), barre de l'éditeur réduite.

## 2. Ce qui est fait, par exigence

| Exigence | Où | État |
|---|---|---|
| `UIApplicationMain`, délégué d'application et de scène Rust, multi-fenêtre / Stage Manager | `app/` | compile |
| Info.plist : micro, reconnaissance vocale, photos (lecture, ajout), caméra ; types .ntb/.note/.pdf ; UTI exportée `ch.dowzenote.ntb`, importée `ch.dowzenote.legacy-note` ; ouverture sur place ; Fichiers ; audio en arrière-plan ; 120 Hz iPhone | `resources/Info.plist` | `plutil -lint` OK |
| Écran de lancement, icône (depuis `apps/dowze-note/assets/icon.svg`, pleine page) | `resources/` | PNG générés |
| Bibliothèque : split view, barre latérale, grille/liste compositionnelle, recherche, menus contextuels, balayages, glisser-déposer (dossiers, nouvelle fenêtre, autres apps) | `ui/library.rs`, `ui/share.rs` | compile |
| Éditeur : barre (renommer, annuler/rétablir, micro, pages, partage, ⋯), boîte à outils flottante, popovers, trieur de pages, papier, partage, sélecteur de documents, Fichiers | `ui/` | compile |
| Réglages, VoiceOver, Dynamic Type, mode sombre, `UIKeyCommand`, iPhone compact | `ui/` + `dowze-note-ios-core` | compile / tests |
| Canevas Metal + wgpu, touches fusionnés/prédits, force, altitude, azimut, propriétés estimées, filtrage Pencil/doigt, rejet de la paume, « dessiner au doigt » | `canvas/` + `gestures.rs`, `input.rs` | compile / tests |
| Survol (`zOffset`), `UIPencilInteraction` (tap, squeeze), roulis (iOS 17.5+, vérifié par `respondsToSelector:`) | `canvas/view.rs`, `pencil.rs` | compile / tests |
| Pincer, glisser à 2 doigts, tap 2 doigts = annuler, 3 doigts = rétablir | `gestures.rs` | tests |
| `CADisplayLink` 120 Hz (`preferredFrameRateRange`) | `canvas/display_link.rs`, `frame.rs` | compile / tests |
| Scribble (`UIIndirectScribbleInteraction`) et `UITextInput` → `TextEditor` de nb-text (IME, texte marqué) | `canvas/text_input.rs`, `text_input.rs` | compile / tests |
| Audio : service unique `nb-audio` (`AudioController::native`, cpal / Core Audio) par `Command::Audio`, session `playAndRecord` + `spokenAudio`, interruptions et routes → `AudioCommand::Interruption`, barre d'enregistrement, panneau audio, relecture sur le canevas | `audio.rs`, `ui/audio_ui.rs`, `audio_session.rs` | compile / tests |

| Vignettes : note (enregistrée toutes les N ops et à la fermeture, affichée dans la grille) et pages (gestionnaire), rendu hors écran **non bloquant** (`begin_thumbnail` + `Readback::try_take`, une par image) | `canvas/view.rs`, `ui/library.rs`, `ui/page_sorter.rs` | compile |
| Images : `PHPickerViewController`, fichiers image, glisser-déposer au point de dépôt (`nb_app::images`) | `ui/photos.rs`, `ui/share.rs` | compile |
| `UITextInput` / Scribble : curseur, rectangles de sélection (`UITextSelectionRect` Rust), cadre, toucher par `AppCore::editing_text_geometry` | `canvas/text_input.rs` | compile |

Limites connues : déplacements verticaux du curseur au clavier, relecture audio et transcription
(phase 2/4), effets d'un `PointerEvent` (bloc de texte créé, menu de sélection) relus dans l'état
faute d'être renvoyés par la commande.

### Phase 2 (commandes de `nb-app`)

| Fonction | Où | État |
|---|---|---|
| `Command::Edit` / `EditCommand` partout où une commande existe (pointeur → `Effect`, sélection, images, pages, papier, disposition, outils, boîte, texte, recherche, cartes, formats) | `canvas/`, `ui/` | compile |
| Menu d'édition de la sélection (`UIEditMenuInteraction`) : couper, copier, coller, dupliquer, supprimer, couleur, grouper / dégrouper, ordre (4), verrouiller, déverrouiller la page ; image seule : rogner (appliquer, annuler, image entière), pivoter, miroir ; enregistrer comme autocollant | `ui/editor.rs`, `edit_menu.rs` | compile / tests |
| Gestionnaire de pages : aller, déplacer, dupliquer, signet, pivoter, supprimer, ajouter ; papier et format (page ou toutes) ; disposition | `ui/page_sorter.rs`, `ui/paper.rs` | compile |
| Plusieurs notes : une fenêtre par note sur iPad (réactivée si déjà ouverte, Split View / Stage Manager du système), sélecteur de notes (⌘⇧S, menu ⋯ ; seul moyen sur iPhone) | `scenes.rs`, `ui/switcher.rs`, `app/scene.rs` | compile / tests |
| Présentation sur écran externe : scène `UIWindowSceneSessionRoleExternalDisplayNonInteractive`, canevas recopié à l'échelle de l'écran | `ui/presentation.rs`, `canvas/view.rs` | compile / tests |
| Mode concentration (barre, boîte et bibliothèque masquées, bouton de sortie, Échap) | `ui/editor.rs` | compile |
| Modèles (aperçus, nouvelle page ou fond), autocollants (enregistrer, insérer, renommer, supprimer), image → encre (photo ou fichier), photos en pages | `ui/features.rs`, `ui/photos.rs` | compile |
| Recherche : extraits dans la liste des notes ; ⌘F, ⌘G, ⇧⌘G dans la note | `ui/library.rs`, `ui/features.rs` | compile |
| Cartes d'étude : paquets, cartes, import TXT / CSV / `.apkg`, export CSV, révision (4 notes avec échéances) | `ui/study.rs`, `study_ui.rs` | compile / tests |
| Exports par la feuille de partage : PDF, `.ntb`, Markdown, RTF, texte, pages PNG / JPEG, archive de bibliothèque ; imports (sélecteur, glisser-déposer, « Ouvrir dans ») : `.ntb`, PDF, images, `.apkg` / CSV / TXT, archive | `ui/share.rs`, `files.rs`, `formats.rs` | compile / tests |
| Synchronisation : état, serveur et jeton, « Synchroniser maintenant » ; désactivée par défaut (adresse vide), transport WebSocket natif, horloge `Command::Tick` | `ui/settings.rs`, `app/state.rs`, `sync_ui.rs` | compile / tests |
| Pencil : double-tap et pression → gomme / outil précédent selon les préférences ; curseur de survol (disque de la pointe) | `canvas/view.rs`, `pencil.rs` | compile / tests |
| Formules (fonction `math` de `nb-app`) | `Cargo.toml` | compile |

### Phase 3 (transcription, reconnaissance, Learn, calendrier, abonnement)

| Fonction | Où | État |
|---|---|---|
| Transcription locale (whisper.cpp par `nb-transcribe`, CPU) : panneau « Transcriptions » depuis le panneau audio — sections par enregistrement, état et avancement, lancer / annuler, segments (toucher → `SeekTo` → `AudioCommand::Seek`), intervenants, langue, modèles (télécharger avec avancement, interrompre, utiliser, supprimer), copier tout ; sous-titres en direct (`SetLiveCaptions`, porte `LiveTranscription`) et bandeau de sous-titres dans l'éditeur | `ui/transcript_ui.rs`, `ui/editor.rs`, `services.rs`, `transcript_ui.rs` | compile / tests |
| Reconnaissance Apple Vision (`VisionRecognizer` ligne + OCR `default_ocr`) installée au lancement ; menu de sélection « Convertir » → texte / formule (LaTeX) / graphique (`ConvertSelection`) ; indexation de l'écriture au repos (une page par pas d'horloge) vers la recherche ; réglages (langue, formules, indexation) | `services.rs`, `ui/graph_ui.rs`, `edit_menu.rs` | compile / tests |
| Graphes (`nb-plot`) : Insérer › Graphique…, « Modifier le graphique… » sur un graphe seul sélectionné (`GraphCommand::Insert` / `Update`) — 1 ou 2 fonctions, bornes x / y (π accepté), quadrillage, points remarquables, graduations en π, courbes seules | `ui/graph_ui.rs`, `graph_form.rs` | compile / tests |
| Learn et Chat (`Command::Learn`) : tâches de la note (synthèse, points clés, actions, quiz, fiches, textes à trous, compléter mes notes) avec état, annulation et insertion ; séance de quiz ; chat de la note (menu ⋯) ou de toute la bibliothèque (bouton + de la bibliothèque) avec accord des outils, arrêt, nouvel essai, fils précédents ; actions de la coquille (`open_note`, `start_recording`, `open_learn` → `ChatToolResult`, PDF converti importé, liens) ; quota | `ui/learn_ui.rs`, `services.rs` | compile |
| Calendrier (`CalendarController`, piloté par la coquille) : requêtes HTTP par `NSURLSession` (base du serveur + jeton, ou ICS absolu), connexion Google / Microsoft par `ASWebAuthenticationSession` (retour `dowze-note://calendar-connected` → `OAuthReturned`), lien ICS, synchroniser, « À venir » jour par jour (ouvrir / démarrer une note / enregistrer), carte de rappel dans le panneau **et** notification locale `UNUserNotificationCenter` (catégorie avec « Enregistrer » et « Rejoindre », programmée sur `next_wake_ms`), import de syllabus (sélecteur de documents → `SyllabusStart` → relecture → « Ajouter le cours ») | `ui/calendar_ui.rs`, `services.rs`, `net.rs`, `reminders.rs`, `links.rs` | compile / tests |
| Abonnement (`BillingController`) avec **StoreKit d'origine** (`SKProductsRequest`, `SKPaymentQueue`, observateur Rust) : prix localisés, achat `SKMutablePayment` avec `applicationUsername` = `appAccountToken` (UUID), vérification par **identifiant de transaction** (`POST /v1/billing/apple/transactions`) puis droits poussés (`EntitlementsPushed`), transaction terminée seulement après accord du serveur ; annulé / en attente / échec → `StoreResult` ; restauration (`restoreCompletedTransactions`, chaque identifiant vérifié) ; gérer l'abonnement ; code d'offre ; feuilles d'incitation aux portes (création de notes, transcription en direct, chat, Learn) ; configuration gérée `com.apple.configuration.managed` (`ManagedConfigSource`, relue à chaque changement) | `ui/billing_ui.rs`, `services.rs`, `store_kit.rs`, `managed.rs`, `paywall.rs` | compile / tests |
| Liens `dowze-note://` (scène) : calendrier, Stripe (`StripeReturned`), `dowze-note://note/<id>` | `app/scene.rs`, `links.rs` | compile / tests |
| Info.plist : `CFBundleURLTypes` (`dowze-note`), `NSAppTransportSecurity` / `NSAllowsLocalNetworking` (serveur sur le réseau local), `NSLocalNetworkUsageDescription`, textes d'autorisation (micro, reconnaissance vocale, photos, appareil photo, notifications) | `resources/` | `plutil` |

**Pourquoi StoreKit d'origine.** StoreKit 2 (`Product.purchase`, `jwsRepresentation`,
`appAccountToken`) n'existe qu'en Swift ; un pont Swift est exclu (règle 100 % Rust). L'API
Objective-C d'origine ne donne pas de transaction signée (JWS) mais l'identifiant de transaction,
que le serveur résout auprès de l'App Store Server API. `applicationUsername` contenant un UUID est
recopié par Apple en `appAccountToken`.

**Côté serveur (`server/src/rights`), constaté en lecture :** `POST /v1/billing/apple/transactions
{transaction_id}` existe et résout l'identifiant par `GET /inApps/v1/transactions/{id}`. Il manque :
1. un repli **Sandbox** quand la production répond 404 (TestFlight et comptes de test) — l'URL de
   production seule est interrogée ;
2. `/v1/billing/restore` n'accepte qu'une liste de JWS : accepter aussi `{"apple_transaction_ids":
   [...]}` (la coquille vérifie aujourd'hui chaque identifiant un par un) ;
3. la résolution exige `DOWZE_NOTE_APPLE_IAP_KEY_ID`, `DOWZE_NOTE_APPLE_IAP_ISSUER_ID` et
   `DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY` (clé In-App Purchase d'App Store Connect) : à documenter pour
   l'hébergeur.

Ces souhaits ont été repris par `nb-app` et adoptés en phase 4 (ci-dessous).

### Phase 4 (blocages de la revue App Store, nouvelles API de `nb-app`)

| Fonction | Où | État |
|---|---|---|
| **Sign in with Apple** (`ASAuthorizationAppleIDProvider` / `ASAuthorizationController`, délégué et ancre Rust) : nonce aléatoire (`SecRandomCopyBytes`), SHA-256 dans la requête Apple, valeur brute au serveur avec le jeton d'identité et le code d'autorisation ; bouton officiel `ASAuthorizationAppleIDButton` (classe obtenue par le runtime) ; droit `com.apple.developer.applesignin` | `account.rs`, `ui/account_ui.rs`, `auth.rs`, `resources/*entitlements` | compile / tests |
| **Écran de connexion** : adresse du serveur, « Continuer avec Apple », lien par e-mail (`POST /v1/auth/magic-link`, retour `dowze-note://auth/magic?token=` → `/verify`) ; jetons dans le **trousseau** (`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`), jeton d'accès remis à `SyncConfigure`, renouvellement avant expiration et sur 401 (requête rejouée une fois), déconnexion | `account.rs`, `ui/account_ui.rs`, `net.rs`, `links.rs` | compile / tests |
| **Suppression du compte dans l'app** : Réglages › Compte › Supprimer le compte, confirmation, `DELETE /v1/me`, date d'effacement (délai de grâce de 30 jours) affichée, toutes les sessions fermées ; annulation = se reconnecter avant la date (le serveur annule à la connexion), bouton « Annuler la suppression (se reconnecter)… » ; lien vers la résiliation de l'abonnement App Store | `ui/account_ui.rs`, `account.rs` | compile / tests |
| **Accord pour l'IA** avant le premier usage de Learn, du chat et de l'analyse de syllabus : le contenu part chez Anthropic pour traitement ; accord enregistré (version du texte, date), retrait dans Réglages › Compte ; mineurs : IA désactivée par défaut (profil `GET /v1/me/privacy`), activation proposée (`PATCH /v1/me {ai_enabled}`), refus pour les moins de 13 ans et les établissements | `consent.rs`, `account.rs`, `ui/account_ui.rs`, `ui/learn_ui.rs`, `ui/calendar_ui.rs` | compile / tests |
| **Signaler une réponse de l'IA** (tours du chat par `turn_index`, résultats Learn ; `LearnCommand::ReportAnswer`, état `ReportState` affiché sous le bouton) : motif (les 8 de l'API : inexacte, dangereuse, offensante, sexuelle, automutilation, vie privée, droit d'auteur, autre), commentaire (≤ 1 000 caractères) ; hors ligne, 429 ou erreur du serveur → file sur l'appareil autour du cœur, renvoi toutes les minutes ; refus définitif → abandonné | `report.rs`, `account.rs`, `ui/account_ui.rs` | compile / tests |
| **`PrivacyInfo.xcprivacy`** : aucun suivi, types de données de `docs/conformite/app-store-confidentialite.md`, raisons d'API (`C617.1`, `35F9.1`, `CA92.1` + `AC6B.1`, `E174.1` — espace libre vérifié avant le téléchargement d'un modèle de transcription) ; copié dans le paquet par `build-ios.sh` et `project.yml` ; contrôlé par un test hôte contre l'étiquette | `resources/`, `privacy_manifest.rs` | `plutil` / tests |
| **File réseau unique de `nb-app`** : `Command::Calendar` / `Command::Billing` (contrôleurs du cœur, plus de copie dans la coquille), `TakeNetRequests` → exécuteur `NSURLSession` générique (en-têtes de la file, `Range`, multipart, délais, ICS limité à 5 Mo et à https) → `NetResponse` ; sert aussi la relecture de la bibliothèque, le rattrapage des journaux et les assets de la synchronisation | `net.rs`, `net_plan.rs`, `services.rs` | compile / tests |
| **StoreKit 1** : achat → `StoreResult::AppStoreTransaction { transaction_id }` (le cœur vérifie, « Vérification… ») ; restauration → `BillingCommand::RestoreAppleTransactions` ; vérification côté coquille retirée ; transactions terminées quand le cœur a tranché (succès ou refus définitif) | `services.rs` | compile |
| « Partagées avec moi » (`Collection::Shared`) dans la barre latérale et le menu « Dossiers » de l'iPhone, avant la corbeille, quand le cœur fournit la ligne ; lignes de collection de la vue du cœur séparées des dossiers (menu « Déplacer vers ») | `ui/library.rs` | compile |
| `owned_note_count()` (portes et jauge), `Command::Duplicate` → `Reply::Ok` pour une note synchronisée (« la copie arrive par la synchronisation ») ; espaces réservés des assets manquants : bandeau « N éléments en cours de téléchargement… » d'après `EditorRecord::missing_assets` | `ui/library.rs`, `ui/billing_ui.rs`, `ui/editor.rs` | compile |
| **Localisation** : langue choisie dans `NSLocale.preferredLanguages` (`l10n::preferred_locale` → `set_locale`, cœur et coquille), `CFBundleLocalizations` (23 langues) ; textes de la coquille en **clés** (676 messages, pluriels CLDR) dans `nb-i18n/locales/shell/` (23 langues) ; tableau de migration de `nb-app` appliqué (`label_text`, `name_text`, `category_text`) | `l10n.rs`, `locales/`, toute la coquille | tests |

**Catalogues.** Les 676 clés de la coquille vivent dans `nb-i18n` (`locales/shell/`, 23 langues,
même faisceau que le cœur) ; `l10n::SOURCES` est vide et toutes les recherches passent par
`nb_app::i18n`. Un test hôte vérifie que toute clé citée par le code (`t(…)`, `t_args(…)`, `tk(…)`)
existe dans les 23 langues. Restent en français : noms de fichiers par défaut, quelques messages de
journal et d'erreur interne.

**Serveur (points d'entrée en place) :**
* `POST /v1/auth/apple/native {identity_token, authorization_code, nonce (brut), given_name?,
  family_name?, client_id?, device_id?}` → `{user, tokens, apple: {private_email}}` : prénom et nom
  envoyés à la **première** autorisation (Apple ne les redonne jamais), `client_id` = identifiant du
  paquet.
* `POST /v1/ai/reports` `{target: "chat", thread_id, turn_index, reason, comment?}` ou `{target:
  "job", job_id, reason, comment?}` : 201 et 200 `already_reported` = envoyé, 429 = gardé en file,
  400 / 404 = abandonné ; commentaire limité à 1 000 caractères.
* Repli Sandbox de la résolution des transactions (TestFlight) : fait. Reste à l'hébergeur de
  fournir la clé In-App Purchase.

**Signalements :** le cœur envoie (`LearnCommand::ReportAnswer`, `LearnRecord::report`) avec le
`turn_index` du serveur (`ChatMessageRecord::turn_index` ; « Signaler » inactif tant qu'il est
`None`) ; le cœur ne gardant rien hors ligne, la coquille garde sa file persistée autour (échec
passager → renvoi toutes les minutes, refus définitif → abandon).

## 3. Vérifier sans Xcode (aujourd'hui)

```bash
cd apps/dowze-note-ios
./scripts/check-ios.sh          # tests hôte + check + clippy -D warnings pour 3 cibles iOS + plist
./scripts/check-ios.sh quick    # appareil seulement
```

Sans SDK iOS, les scripts de build C de deux dépendances (sqlite de `nb-store`, `psm` de typst)
ne trouvent pas d'en-têtes : le script leur prête le SDK macOS par `SDKROOT` — suffisant pour
vérifier (rien n'est lié). whisper.cpp (transcription, construit par cmake) est alors compilé sans
BLAS (`GGML_BLAS=OFF`, `GGML_NATIVE=OFF`) : CMake ne trouve pas Accelerate dans le SDK macOS pour
`CMAKE_SYSTEM_NAME=iOS`. Avec Xcode, le vrai SDK iOS est utilisé automatiquement (Accelerate
compris). Sans cmake, `cargo check --no-default-features` retire la transcription.

## 4. Construire et lancer une fois Xcode installé

### 4.1 Préparer la machine (une fois)

1. Installer **Xcode** (App Store), l'ouvrir une fois (accepter la licence, composants additionnels),
   puis ajouter la plateforme iOS (Xcode › Settings › Components › iOS) pour les simulateurs.
2. ```bash
   sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
   sudo xcodebuild -license accept
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
   ```
3. Vérifier : `xcrun --sdk iphoneos --show-sdk-path` affiche un chemin.

### 4.2 Simulateur

```bash
cd apps/dowze-note-ios
./scripts/build-ios.sh sim                          # build, DowzeNote.app, signature ad hoc, install, lancement
DOWZE_NOTE_SIM="iPad Pro 13-inch (M4)" ./scripts/build-ios.sh sim
```

Le script choisit la cible selon le Mac : `x86_64-apple-ios` sur Intel, `aarch64-apple-ios-sim` sur
Apple silicon. Les journaux de l'app s'affichent dans le terminal (`simctl launch --console-pty`).
Le simulateur n'a pas de Pencil : le trait s'essaie au pointeur (type `indirectPointer`, traité comme
un stylet sans pression) ou avec « dessiner au doigt » (Réglages).

### 4.3 Compte Apple Developer, équipe, provisionnement

1. **Compte** : un identifiant Apple suffit pour signer sur ses propres appareils (équipe « Personal
   Team », profils valables 7 jours) ; TestFlight et l'App Store exigent l'**Apple Developer Program**
   (99 $/an). Ajouter le compte dans Xcode › Settings › Accounts.
2. **Identifiant d'équipe** (`DOWZE_NOTE_TEAM_ID`) : developer.apple.com › Account › Membership details
   (10 caractères, ex. `ABCDE12345`), ou `security find-identity -v -p codesigning` (entre parenthèses).
3. **Certificat** : Xcode › Settings › Accounts › Manage Certificates › « + » › *Apple Development*
   (et *Apple Distribution* pour TestFlight).
4. **Identifiant d'app** : developer.apple.com › Certificates, IDs & Profiles › Identifiers › « + » ›
   App IDs › `ch.dowzenote.DowzeNote` (ou votre `DOWZE_NOTE_BUNDLE_ID`). Capacités : aucune n'est requise
   aujourd'hui (iCloud, Sign in with Apple viendront en phase 3).
5. **Appareil** : brancher l'iPad, *Se fier à cet ordinateur*, puis activer Réglages › Confidentialité
   et sécurité › **Mode développeur** (redémarrage). L'enregistrer dans Devices (Xcode le fait en
   ouvrant Window › Devices and Simulators).
6. **Profil de provisionnement** : Profiles › « + » › *iOS App Development* › App ID › certificat ›
   appareils › télécharger le `.mobileprovision` (double-clic pour l'installer) — ou le laisser
   chercher par le script dans `~/Library/Developer/Xcode/UserData/Provisioning Profiles` et
   `~/Library/MobileDevice/Provisioning Profiles`. Pour la distribution : profil *App Store Connect*.

### 4.4 Appareil

```bash
export DOWZE_NOTE_TEAM_ID=ABCDE12345
./scripts/build-ios.sh device                       # build arm64, profil, signature, install (devicectl), lancement
DOWZE_NOTE_PROFILE=~/Downloads/DowzeNote_Dev.mobileprovision DOWZE_NOTE_DEVICE=<UDID> ./scripts/build-ios.sh device --release
```

Installation par `xcrun devicectl` (Xcode 15+), sinon `ios-deploy` (`brew install ios-deploy`).
Au premier lancement d'une signature « Personal Team » : Réglages › Général › VPN et gestion de
l'appareil › faire confiance au développeur.

### 4.5 TestFlight / App Store

1. App Store Connect › Apps › « + » : nom *Dowze Note*, identifiant `ch.dowzenote.DowzeNote`, SKU.
2. Clé d'API : App Store Connect › Users and Access › Integrations › App Store Connect API › « + »
   (rôle *App Manager*) ; placer `AuthKey_<KEYID>.p8` dans `~/.appstoreconnect/private_keys/`.
3. ```bash
   export DOWZE_NOTE_TEAM_ID=ABCDE12345 ASC_KEY_ID=<KEYID> ASC_ISSUER_ID=<ISSUER-UUID>
   DOWZE_NOTE_BUILD=42 ./scripts/build-ios.sh ipa          # release, « Apple Distribution », DowzeNote.ipa, téléversement
   ```
   Sans clé d'API, téléverser `build/ipa/DowzeNote.ipa` avec l'app **Transporter**.
4. Dans App Store Connect › TestFlight : renseigner la conformité au chiffrement (l'Info.plist
   déclare `ITSAppUsesNonExemptEncryption = NO`), ajouter les testeurs internes/externes.
   Incrémenter `DOWZE_NOTE_BUILD` à chaque envoi.

### 4.6 Projet Xcode (facultatif, XcodeGen)

Le script `build-ios.sh` suffit. Pour déboguer dans Xcode (Instruments, points d'arrêt LLDB) :

```bash
brew install xcodegen
DOWZE_NOTE_TEAM_ID=ABCDE12345 ./scripts/gen-xcode.sh   # resources/xcode/Info.plist + DowzeNote.xcodeproj
open DowzeNote.xcodeproj                               # ▶︎ sur un simulateur ou un iPad
xcodebuild -project DowzeNote.xcodeproj -scheme Dowze Note -destination 'platform=iOS Simulator,name=iPad Pro 13-inch (M4)' build
```

`project.yml` décrit une app sans source Swift / Objective-C : une phase de script
(`scripts/xcode-cargo.sh`) lance `cargo build` pour la plateforme et l'architecture d'Xcode et pose
l'exécutable dans le paquet avant la signature ; Xcode compile le catalogue d'assets et signe.
L'Info.plist d'Xcode est dérivé du modèle (micro, reconnaissance vocale, photos, caméra, audio en
arrière-plan, types de documents, scène de l'écran externe). **Non vérifié** : en particulier,
qu'Xcode accepte une cible d'application sans aucune source compilée (sinon, repli : `build-ios.sh`).

### 4.7 Icônes

`resources/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png` (catalogue compilé par `actool`) et
`resources/icons/AppIcon-*.png` (repli) sont générés depuis `resources/AppIcon.svg` — notre icône
originale (`apps/dowze-note/assets/icon.svg`) en pleine page, iOS arrondit lui-même les coins. Pour
régénérer : `./scripts/build-ios.sh icons` (Quick Look + `sips`, sans transparence).

### 4.8 PDF

Par défaut, `nb-pdf` tente pdfium (bibliothèque dynamique, impossible hors framework sur iOS) puis
retombe sur **hayro** (Rust pur). Pour pdfium lié statiquement : fournir un `libpdfium.a` iOS et
`PDFIUM_STATIC_LIB_PATH=… DOWZE_NOTE_FEATURES=pdfium-static ./scripts/build-ios.sh device`.

## 5. Outils évalués (non retenus)

| Outil | Ce qu'il apporte | Pourquoi pas (ou pas encore) |
|---|---|---|
| `cargo-bundle` | `.app` à partir de `Cargo.toml` | Info.plist peu configurable (scènes, UTI, types de documents), pas d'`actool`, pas de signature ni d'installation |
| `cargo-mobile2` (Tauri) | génère un projet Xcode (XcodeGen) et lance | ajoute un projet Xcode à maintenir et un gabarit pensé pour WebView/winit ; notre script fait l'équivalent en 220 lignes lisibles |
| `xbuild` (rust-mobile) | build + signature sans Xcode (via `apple-codesign`) | expérimental, peu maintenu ; exige quand même le SDK iOS pour lier |
| `apple-codesign` (`rcodesign`) | signature et notarisation en Rust pur, utile en CI Linux | intéressant pour la CI : remplacerait `codesign` ; à évaluer quand une CI iOS existera |
| `ios-deploy` | installation/débogage sur appareil | repli si `devicectl` (Xcode 15+) est absent |

Évaluation sur documentation et expérience, **pas exécutée ici** (pas de Xcode).

## 6. Ce qui est vérifié / ce qui ne l'est pas

Vérifié ici (Mac Intel, macOS 26, Rust 1.98, Command Line Tools seulement) :

* `cargo test -p dowze-note-ios-core` : **55 tests** (mises en page, arbitre des gestes, Pencil et survol,
  conversion des touchers et corrections estimées → `UpdateEstimated`, modèle UITextInput avec IME japonais, raccourcis
  sans conflit, cadence d'affichage, interruptions et routes audio → commandes `nb-audio`, barre
  d'enregistrement, menu d'édition de la sélection, une fenêtre par note, géométrie de la
  présentation, formats d'import / export, adresse et état de synchronisation, révision, préférences,
  thème ; produits et issues des transactions StoreKit, configuration gérée, feuilles d'incitation,
  liens `dowze-note://`, rappels en notification, libellés des transcriptions, saisie des graphes,
  menu « Convertir » ; connexion, jetons et suppression du compte, accord pour l'IA, signalements,
  plan des requêtes de la file réseau, catalogues et langue, manifeste de confidentialité) ;
* `cargo check` et `cargo clippy --all-targets -- -D warnings` pour `aarch64-apple-ios`,
  `aarch64-apple-ios-sim` et `x86_64-apple-ios` (SDK macOS prêté aux scripts C), **whisper.cpp
  compris** (`whisper-rs` se compile pour iOS, CPU, sans BLAS dans ce mode) ;
* Info.plist et droits valides (`plutil -lint`), catalogue JSON valide.

**Non vérifié** (exige Xcode et un appareil) : édition de liens (frameworks, sqlite et pdfium
compilés pour iOS), signature, lancement ; comportement réel de UIKit (enregistrement des classes
Rust, cycle de vie des scènes, mise en page, popovers, menus, glisser-déposer, VoiceOver, Dynamic
Type) ; surface wgpu sur la `CAMetalLayer` ; vignettes et relecture GPU ; sélecteur de photos
(classe obtenue par le runtime) ; latence et 120 Hz ; Pencil (pression, inclinaison,
survol, tap, squeeze, roulis) ; Scribble et IME ; capture et lecture audio (cpal sur Core Audio,
session, interruptions, arrière-plan) ; écran externe (scène, recopie) ; fenêtres multiples et
réactivation d'une session ; transport WebSocket de synchronisation (aucun serveur ici) ; modèles,
autocollants et image → encre à l'écran ; projet Xcode (XcodeGen non installé ici) ; conflits
éventuels entre les `UIKeyCommand` des contrôleurs et ceux de la barre des menus. Phase 3 : édition
de liens de whisper.cpp et de Vision, vitesse de la transcription sur l'appareil, téléchargement
des modèles ; reconnaissance Vision réelle (conversion, indexation) ; toute requête au serveur
(Learn, chat, calendrier, abonnement — aucun serveur ici) ; `ASWebAuthenticationSession` et le
retour `dowze-note://` ; notifications locales et leurs actions ; StoreKit (produits, achat,
restauration, sandbox) — exige App Store Connect ; configuration gérée par MDM. Non fait : porte
`FlashcardImport` (le nombre de cartes n'est connu qu'après l'analyse du fichier par `nb-app`).
Phase 4 : Sign in with Apple réel (identifiant d'app, droit, point d'entrée du serveur), trousseau,
lien magique de bout en bout, suppression du compte et renouvellement des jetons contre un vrai
serveur, signalements contre le vrai serveur, file réseau et assets de la synchronisation contre
un serveur, rendu des textes traduits (longueurs, arabe et hébreu en miroir), acceptation du
manifeste de confidentialité par App Store Connect ; écran « Partagées avec moi » avec de vraies notes partagées.

## 7. Dépendances attendues des autres crates

* **nb-app** (consommé, non modifié) — utilisé : `Command::Edit` / `EditCommand` (dont l'`Effect`
  du pointeur), commandes de bibliothèque, de recherche, d'archive, de synchronisation, `Tick`,
  `Command::Audio` et `AudioController::native`, `editing_text_geometry` et la session de texte
  (`text_session`, commandes `Text*`), vignettes, `images`, `vectorize`, `templates`, `stickers`,
  `tabs::switcher_entries`, `image_export`, `ui_state` (concentration, présentation), fonction
  `math`. Restent des appels directs (aucune commande) : titre de la note (`set_title`), modèles,
  autocollants, image → encre, export d'images de pages, vignettes ; lecture seule de l'état
  (outils, pages, session de texte, vues audio). Souhaits : commandes pour ces opérations ; un
  `EffectRecord` aussi pour `Command::TapTool` (plateau ouvert) ; README de nb-app à jour.
* **nb-ink** — utilisé : `nb_ink::touch` (`RawTouch`, `TouchKind`, `EstimationTracker`,
  `PalmRejection`), `InputSample.major_radius`. L'arbitre des gestes garde son propre seuil de
  paume (il ajoute le délai après le Pencil et les gestes multi-doigts).
