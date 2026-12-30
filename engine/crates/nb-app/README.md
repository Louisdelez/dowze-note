# nb-app — cœur applicatif de Dowze Note

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

`nb-app` est la partie de l'application **commune à toutes les coquilles**, toutes en Rust
(`docs/adr/ADR-001-interface.md`, décision « 100 % Rust ») : Slint sur ordinateur
(`apps/dowze-note-desktop`), **UIKit piloté depuis Rust par `objc2`** sur iPad et iPhone
(`apps/dowze-note-ios` ; pas de SwiftUI), DOM sur le Web (`apps/dowze-note-web`), Slint ou vues Android via
`jni`. Les trois coquilles consomment la même API (`api::AppCore`, contrôleurs, `CanvasView`). Il contient les modèles de vue, les
commandes et les machines à états des écrans P0/P1 (`docs/specs/ecrans/`), les règles de
`docs/specs/etats-ui.md`, le contrôleur de la bibliothèque sur `nb-store` et le contrôleur de
l'éditeur qui relie les entrées à `nb-ink`, aux ops `nb-model` et au rendu `nb-render`.

Aucune interface ici : les coquilles affichent les vues produites et relaient les actions.

## Modules

| Module | Rôle | Spécification |
|---|---|---|
| `types` | Données simples partagées : couleur `0xRRGGBBAA`, identifiants texte, échantillons de pointeur (pression, altitude, azimut, type), disposition, papier, format | — |
| `ui_state` | **Mode concentration** et **présentation** (recopie gauche / droite ; Échap ferme d'abord les surfaces, puis la concentration, puis la présentation) ; une seule modale (en ouvrir une remplace), un popover + un enfant accepté par le parent, rouvrir = fermer, changer d'outil ferme, la frappe ferme sauf « / » et émoji ; un seul panneau latéral (480 px, 400–640) ; Échap ferme la surface la plus haute ; section de réglages mémorisée | etats-ui §0.2, §1.2, §3.4, §7.1 |
| `toolbox` | Boîte à outils **persistée** : instances (type + style + plateau), copies (stylo, crayon, surligneur, gomme, sélection), outils masqués, 4 emplacements + flottant ; toucher inactif = activer, actif = plateau ; règle/loupe/micro = bascules ; style d'encre → outil actif s'il trace, **sinon surligneur** ; « Formes » retient la dernière forme sauf la flèche ; ⌘1…⌘9 sur les outils sélectionnables ; lettres V H T P ⇧P E C R O D Y A L ; plateau ≤ 8 préréglages ; personnalisation par copie de travail (OK / abandon) | 11, 12, 13, etats-ui §1.1, §9 |
| `zoom` | % relatif à la largeur ajustée ; 10–100 % entre 0,2× et 1× l'ajustement, 100–500 % jusqu'à 5× ; crans de 25 ; menu 10…500 ; aimantation à l'ajustement sous 6 % | 10 §4, §7 |
| `prefs` | Préférences JSON (table `setting`) : thème, vue **grille**, tri **création**, **5 recherches**, **7 couleurs** récentes, dossiers dépliés, réglages de l'éditeur, boîte à outils | etats-ui §1.5, §3.2, §7.2 |
| `store` | Traits étroits `LibraryStore` et `NoteStore`, implémentés une fois pour tout transport `StoreAccess` : `nb_store::server::StoreClient` en natif (un fil écrivain par profil, diffusions entre fenêtres) et `store::local::LocalServer` / `LocalClient` mono-fil (Web, tests) ; alias `store::Server` / `store::Client` de la cible ; `memory_server`, `sqlite_server` ; site local distinct par session d'édition | ADR-004 |
| `library` | Collections (toutes, récentes = 10 dernières ouvertes, favorites, non classées, supprimées), arbre dossiers/sujets/séparateurs (6 niveaux, ordre des frères, dépliage), compteur direct, création en renommage immédiat, modifier (couleur **ou** émoji), suppression récursive vers la corbeille, déplacement par dépôt avant/dedans/après (sans boucle), notes : créer, renommer (200 car.), dupliquer (contenu recopié), favori, corbeille 30 jours, récupérer (vers « Non classées » si le dossier n'existe plus), purge, glisser-déposer (toute la sélection), sélection multiple, recherche (dossiers puis notes), tri, vue, états vides | 04, 05, 06 |
| `editor` | Note ouverte : pages empilées (paginée, sans pages, tableau blanc), ouverture ajustée en largeur 32 px sous la page, défilement borné, zoom, navigateur de pages (2,5 s), ajout / suppression / déplacement / duplication / signet de page, papier et format (page ou toutes), disposition ; outils : encre (`StrokeBuilder`, règle, maintien → forme parfaite), gomme trait entier (aperçu pâli puis suppression au relâchement) ou exacte (découpe vectorielle), lasso libre ou rectangle, déplacer, couper/copier/coller (décalé), dupliquer, recolorer, supprimer, formes dessinées (8 types, polygone 5–8, remplissage), laser, main, loupe d'écriture, texte (blocs `nb-model`, diff → ops) ; annulation **groupée** (traits à moins de 1 s, un passage de gomme, une modification de pages) ; bandeau « hors des pages » ; journal d'écriture anticipée (`flush`) et ops distantes (`receive_remote`) | 08, 10, 11–16, 23, 32, 33, 35 |
| `canvas` (fonction `canvas`) | `CanvasView` : `nb_render::Renderer` synchronisé **par ops** (entités citées depuis la dernière image re-tessellées ; pages/disposition → reconstruction), couche en direct (trait en cours par morceaux, gomme, lasso, sélection, forme, règle, laser, cadre de la loupe), panneau de la vue Zoom, **blocs image** (recadrage, miroirs, rotation ; octets par `set_asset_source` ou `provide_image`), fonds PDF, couche texte, **vignettes** de la note ou d'une page (`begin_thumbnail` → `Readback::try_take`, relecture asynchrone, aussi en wasm ; `thumbnail_png` bloquant en natif) | 23 |
| `images` | Blocs image : signature, dimensions, décodage (PNG, JPEG, GIF, WebP ; crate `image`, réduction à 2048 px), quad (coins + UV) d'un bloc, insertion au centre de la vue ou à un point de dépôt | 32 |
| `pdf` (fonction `pdf`) | `nb-pdf` : import d'un PDF en note ou à la fin de la note, fonds de page pour `nb-render` **par tuiles non bloquantes** (`request_tile` → `Pending` puis zone composée des tuiles `nb_pdf::tiles` ; fils de `TileRenderer` en natif, `PdfService::pump_backgrounds` hors de l'image en wasm ; page entière en repli), export PDF (krilla), Office → PDF (fonction `office`) | 07, 21 |
| `text` (fonction `text`) | `nb-text` : mise en page des zones de texte, des tableaux, des formules (fonction `math`) et du corps sans pages ; couche texte du canevas (`TextLayerProvider` : contours de glyphes, fonds émis après le texte), texte des PDF exportés (`nb_pdf::export::text::TextLayout` : gras, italique, bidi), mise en forme par `TextEditor` (gras, italique, souligné, barré, listes, tailles, couleurs, commandes « / »), **géométrie du bloc en édition dans le repère de la vue** (`TextViewGeometry` : cadre, curseur, sélection, toucher → rang ; pour `UITextInput`, Scribble, IME Web) | 16 |
| `text_edit` (fonction `text`) | **Édition dans le canevas** : session `nb_text::TextEditor` par champ (zone de texte, cellule de tableau, corps `BODY_TEXT` en disposition sans pages) ; outil Texte : toucher → curseur, double / triple clic → mot / paragraphe, glisser → sélection, ⌘ + clic → lien ; clavier (`text_key` : flèches, effacements, Entrée, Tab entre cellules, raccourcis ⌘B/I/U/K/A/C/X/V/Z/F, Markdown, menus « / » et « : »), saisie, composition IME, presse-papiers (texte + HTML) ; liens ; recherche et remplacement dans toute la note (surlignage, défilement, une étape d'annulation pour « tout ») ; tableaux (insertion, lignes / colonnes, en-tête) ; formules (insertion, source LaTeX, taille ajustée) ; état pour l'interface (`TextUi` : curseur, cadre, attributs, menus) ; marques de la couche en direct (curseur, sélection, occurrences) | 16, 17 |
| `ntb` | Import / export `.ntb` (`nb-ntb`) ; `.note` iOS avec la fonction `legacy-note` | 07, 21 |
| `engines` | Traits de repli (`TextEngine`, `PdfEngine`) et implémentations simples, utiles sans les fonctions `text` / `pdf` (wasm minimal) | — |
| `commands` | **Couche de commandes d'édition commune aux trois coquilles** : `EditCommand` (données simples) appliquée par `EditorController::apply` / `apply_with` (stockage pour les images) → `EditReply` ; `Command::Edit { handle, cmd }` d'`AppCore` passe par le même chemin, la coquille de bureau aussi. Groupes (`CreateGroup` de `nb-model`), ordre Z (placement `z`), verrou, rotation de page, coller à un point, blocs image (pivoter, miroir, rognage) | 11–19, 23 |
| `crop` | Rognage d'un bloc image : cadre local ↔ document ↔ pixels de l'image (miroirs compris), huit poignées bornées à l'image, zone gardée laissée à sa place (origine, taille et recadrage en une op `ModifyBlocks`) | 18 |
| `tabs` | Onglets des notes ouvertes d'une fenêtre (`NoteTabs` : ouvrir active ou insère après l'onglet actif, fermer active le voisin, 12 au plus — le moins récemment utilisé sort, déplacer) et entrées du **sélecteur de notes** (`switcher_entries` : dernières ouvertes puis modifiées, filtre titre / extrait) | 39 |
| `colors` | Roue chromatique TSV (point ↔ couleur, image de la roue), conversions TSV ↔ RVB, couleur prise à la **pipette** (pixel posé sur le papier) | 12 |
| `vectorize` | Image → encre : seuil d'Otsu, squelette (Zhang–Suen), tracé en lignes centrales, simplification, épaisseur estimée ; insertion en traits d'encre réels (une étape d'annulation) | 17 |
| `templates` | 12 modèles de page **dessinés par Dowze Note** (PDF vectoriels générés : agendas, Cornell, portées, tablature, millimétré, points, hexagones, storyboard…), aperçus rendus, application en nouvelle page ou en fond d'une page | 09 |
| `stickers` | Autocollants personnels : sélection (encre, formes) enregistrée sous un nom avec vignette, carnet persisté (`dowzeNote.stickers`), insertion centrée (une étape) | 17 |
| `image_export` (fonction `pdf`) | Pages en images PNG / JPEG (rendu de l'export PDF, sans GPU) | 21 |
| `search` | **Recherche** (`nb-search`) : moteur de la bibliothèque (`SearchService`, dans `LibraryController::search`) chargé depuis les documents persistés (`search/doc/<uuid>`), mis à jour **à chaque application d'ops** (`on_editor` après `flush` et `receive_remote`, `index_note` à l'ouverture, `remove_note` à la purge), **persisté au repos** (2 s après la dernière modification) et complété au repos (notes sans document, 8 par passage) ; résultats groupés par note avec **extraits surlignés** (`SearchHitView`, `SnippetView` : texte, plages, origine titre / texte / PDF / écriture / transcription) ; la vue de la bibliothèque classe par pertinence et porte les extraits (`NoteCard::snippets`) ; ⌘F (`EditCommand::Find`) par `find_in_state` : accents, ligatures et casse ignorés, préfixe, fautes de frappe (repli : sous-chaîne `nb-text` ; options casse / mot entier : `nb-text`) ; index `MemIndex` (toutes cibles) ou `TantivyIndex` (fonction `tantivy`, natif) | 04, 10 |
| `sync` | **Synchronisation** (`nb-sync` / `nb-proto`), **désactivée par défaut** (réglage `dowzeNote.sync.url` vide) : `SyncService` autour du client sans E/S, exécuté sur le magasin par `call_store` ; commandes `Flush` / `OpenNote` / `CloseNote` / `Presence` / `Mutation` ; vue `SyncRecord` (statut, ops en attente, pairs, notes en lecture seule, dernière erreur) ; `tick` (connexion, trames, battements, reconnexion avec délai croissant) renvoie les événements de note, appliqués par `apply_event` (`RemoteOps` → `receive_all`, `Acks` → `on_ack`, `Transient` → `receive`, `NoteRevoked` → `EditorController::read_only`) ; transport fourni par la coquille (`SyncTransport`) : `sync::ws::WsTransport` natif (fonction `sync-ws`, tokio-tungstenite sur un fil, `ws://`), `nb_sync::web::WebSocketTransport` sur le Web | 22, 54 |
| `study` | **Cartes d'étude** : paquets et cartes de la note (ops `Payload::Study`), compteurs nouvelles / en apprentissage / à réviser, séance (`StudyStart`, `StudyReveal`, `StudyRate` Again / Hard / Good / Easy avec l'échéance de chaque bouton, `StudyEnd`), révisions enregistrées dans `nb-store` (`LibraryStore::append_review`) et rejouées par `nb_model::study::Scheduler` ; import TXT / CSV / `.apkg` (pas en wasm) avec la **limite de 3 000 cartes** vérifiée avant toute écriture, export CSV | 51 |
| `formats` | **Autres formats** (`nb-ntb`) : couche texte en Markdown, RTF, texte brut (`EditCommand::ExportText`) ; **images de pages par `nb-render`** (`CanvasPageRenderer` implémente le crochet `PageRenderer` : rendu hors écran du canevas, natif) ; **images en pages** (`ImportImagesAsPages`, une page par image, une étape par image, aucun import partiel) ; **archive de la bibliothèque** (`export_library` / `restore_library`, note déjà présente restaurée en copie ou ignorée) | 07, 21 |
| `learn` (fonction `learn`, par défaut, sans dépendance) | **Learn et IA par le serveur** (`docs/specs/api-serveur.md` §3 et §13 ; écrans 24, 25, 28, 53) : `LearnService` (adresse et jeton de la synchronisation, **désactivé** tant qu'elle est vide), commandes `LearnCommand` → `LearnReply`, modèle de vue `LearnRecord`, actions `LearnAction` pour la coquille ; tâches synthèse / points clés / actions / quiz / fiches / textes à trous / « Compléter mes notes » (`POST /v1/ai/jobs` puis flux SSE des événements, relecture par interrogation si le flux tombe, annulation), synthèse et notes complétées insérées en **bloc de texte en une étape d'annulation** (`insert_markdown`, Markdown → styles nb-text ; refus `note_changed` si la note a changé depuis la demande), **fiches écrites par le serveur** dans les paquets d'étude de la note (ops `Payload::Study` du réplica serveur, arrivent par la synchronisation : jamais insérées par le client), séance de quiz (choix, passer, précédent, « Explique-moi », score, séance serveur), discussion sur une note ou toute la bibliothèque (fils, flux SSE, recherche automatique, outils soumis à accord : `read_note` / `create_note` exécutés par le serveur, `open_note` / `start_recording` / `open_learn` par la coquille puis résultat renvoyé, reprise du flux, annulation, conflit de tour rejoué, 4 images au plus, 20 Mo), droits et quotas (badge, blocage), consentement MCP (`POST /v1/mcp/oauth/consent`, apps connectées, révocation), import YouTube, conversion Office par le serveur (`/v1/assets` puis `/v1/conversions`, PDF rendu à la coquille) ; erreurs du catalogue §21 en messages français. Transport `LearnTransport` : `http::HttpThreadTransport` (HTTP/1.1 + SSE sur `std::net`, `http://` seulement) en natif ; implémentation `fetch` à fournir par la coquille Web. Faux serveur `learn::mock::MockLearnServer` (tests, captures) | 24, 25, 28, 53 |
| `audio` (fonction `audio`, par défaut ; `audio-native` = cpal) | **Audio** (`nb-audio`) : `AudioController` enveloppe l'**unique** `AudioService` de l'app (`native` : `CpalFactory` dans `<données>/audio-streams`, `SystemKeepAwake`, `RealtimePlayer` ; `new(service)` pour le Web ; `synthetic` pour les tests et les captures) ; commandes `AudioCommand` (enregistrer, arrêter, pause / reprise, passer le décompte, choisir le micro, lecture / pause, lire un enregistrement, saut, ±10 s, glisser, vitesse, voix, égaliseur, toucher entité / caractère / point → saut, renommer, rogner, scinder, fusionner, supprimer, réordonner, exporter, réservations, interruptions) → `AudioReply` ; modèle de vue `AudioRecord` (capture, minuteur, vumètre, micro, « enregistrement en cours dans… », lecture, position, frise, liste, réglages, relecture) ; horodatage des ops (`stamp` → `EditorController::set_audio_time`), trait : temps audio du poser et `audio_duration` = levée − poser ; événements : `CommitRecording` (asset dans `nb-store`, op **sans entrée d'annulation** `commit_untracked`, puis `commit_settled`), `Commit` (`commit_group`, annulable), `StoreAsset`, toasts (`AudioNotice`, clés de la spec + texte français) ; `recover` au démarrage ; relecture appliquée au canevas (`CanvasView::apply_replay` : encre future atténuée ou masquée, trait en cours révélé progressivement) | 26 |
| `transcribe` (fonction `transcribe`, **coupée par défaut** ; whisper.cpp natif, cmake requis) | **Transcription** (`nb-transcribe`) : `TranscribeController` (`native(store, cache)` : modèles dans `<cache>/whisper`, reprises dans `<cache>/transcribe-jobs` ; `without_engine` sur le Web) ; commandes `TranscribeCommand` (lancer / annuler, langue `auto` ou code parmi 100, modèle, télécharger / annuler / supprimer un modèle, direct sur la **prise PCM** de l'audio (`set_live_tap`, ≈ 13 ms) avec le fichier Ogg du flux en secours, ou sur le fichier seul, copier tout, aller au passage → `Seek { timeline_ms }`) ; `tick` (événements des tâches, téléchargements, direct) ; modèle de vue `TranscriptViewRecord` (une section par enregistrement : état, avancement, segments `mm:ss` filtrés par la segmentation, **segment en cours pendant la relecture** ; section en direct stable + provisoire ; langues ; modèles et téléchargement) ; persistance `transcript/<sha512>` ; indexation `SearchService::set_transcript` ; `transcript_hits` (instant du mot trouvé) ; `.ntb` avec `transcripts/<sha512>.json` (`write_ntb_with_transcripts`, `read_ntb_transcripts`) | 27 |
| `billing` (fonction `billing`) | **Abonnements et droits** : `BillingController` (derniers droits connus dans le réglage `billing.entitlements`) ; `BillingCommand` → `BillingReply` (magasin et produits de la coquille, configuration gérée, relecture, achat → `StoreAction` StoreKit 2 / Play Billing ou URL Checkout, résultat du magasin, retour Stripe, restauration, gestion, essai, code) ; `BillingView` (`PlanView` : offre, échéance, gestion, jauges de notes et d'IA, carte de montée, organisation inactive ; état d'achat ; politiques) ; portes `check(Gate) → Decision` (permis, masqué, incitation avec achat ou « contactez l'administrateur ») et `from_error` ; `managed` : `ManagedConfigSource` fourni par la coquille, `Policies::effective` (MDM ∧ organisation ∧ réglage IA) | 43, 52, `docs/mdm/` |
| `calendar` (fonction `calendar`) | **Calendrier et réunions** (`nb-calendar`) : `CalendarController` (chargé depuis le réglage `calendar.state`) ; commandes `CalendarCommand` → `CalendarReply` (connexion Google / Microsoft avec URL d'autorisation à ouvrir, retour `dowze-note://calendar-connected`, déconnexion, lien ICS lu par le serveur ou par le client, « Synchroniser », « Je n'ai pas de calendrier », événements manuels, sélection des séries, cloche, pagination par jour, « nouvelle note pour cet événement » (dossier par série ou cours, note datée, une seule fois), cours / séances / examens, carte de rappel (tick, ignorer, enregistrer, rejoindre, ne plus prévenir), import de syllabus, `notify calendar_changed`) ; vue `CalendarView` (état de connexion, état de l'Accueil, jour affiché, « À venir », groupes, cours, carte, prochain réveil, syllabus) ; E/S par `take_requests` / `HttpResponse`, avis par `take_notices` ; `nb_app::calendar::nb_calendar` réexporte les types des formulaires (`ManualEventForm`, `ClassItem`, `DateItem`) pour les coquilles | 49, 46 §4.4, 50 |
| `net` | Calendrier et abonnement dans `AppCore` : file unique des requêtes HTTP (`TakeNetRequests` / `NetResponse`), vues, carte de rappel sur `Tick` | ci-dessous |
| `i18n` | Langue courante et textes (`set_locale`, `t`, `t_args`, dates, heures, nombres ; crate `nb-i18n`, 23 langues) | ci-dessous |
| `api` | Surface des coquilles : `AppCore`, `Command`, `Reply`, `AppListener`, enregistrements `*Record` | ci-dessous |

## Surface des coquilles (`api`)

`api::AppCore` regroupe une bibliothèque et ses éditeurs ouverts. Contrat :

* **Données simples** : `LibraryRecord`, `RowRecord`, `CardRecord`, `EditorRecord`, `ToolRecord`
  ne contiennent que des nombres, booléens, chaînes, vecteurs ; les identifiants de note et de
  dossier sont des chaînes hexadécimales (UUID) ; les couleurs des `u32` `0xRRGGBBAA`.
* **Commandes** : `AppCore::dispatch(Command) -> Reply` (énumérations à données simples) :
  bibliothèque (`CreateNote`, `RenameNote`, `TrashNote`, `MoveNote`, `ToggleFavorite`,
  `Duplicate`, `Restore`, `Purge`, `EmptyTrash`, `Search`, `CommitSearch`, `SelectCollection`),
  dossiers (`CreateOrganizer` dossier / sujet / séparateur, `RenameFolder`, `EditFolder`
  couleur **ou** émoji, `DeleteFolder`, `MoveFolder` avant / dedans / après, `ToggleExpanded`),
  présentation (`SetSort`, `SetView`), éditeur (`OpenNote`, `CloseNote`, `Resize`, `SetInsets`,
  `Pointer` simple ou `PointerEvent` complet, `UpdateEstimated`, `TapTool`, `SetColor`,
  `SetWidthStep`, `Undo`, `Redo`, `ZoomStep`, `AddPage`). Chaque commande persiste le journal.
* **Entrées stylet** : `PointerSample` porte pression, altitude, azimut, **roulis** et un
  identifiant d'**estimation** (iOS `estimationUpdateIndex`) ; `EditorController::update_estimated`
  (ou `Command::UpdateEstimated`) corrige force / altitude / azimut d'un échantillon déjà envoyé :
  le trait est rejoué à la levée avec les valeurs définitives (une correction arrivée après la
  levée est refusée). Quand `nb-ink` exposera `StrokeBuilder::update_sample`, l'aperçu en direct
  suivra aussi les corrections.
* **Marges de contenu** : `Insets` (boîte à outils ancrée, zone sûre) via `resize_with_insets` /
  `set_insets` / `Command::SetInsets` : ajustement en largeur, ouverture 32 px sous la marge du
  haut et bornes du défilement en tiennent compte.
* **Rappels** : `AppListener` (`library_changed`, `editor_changed`), `Send + Sync`. Ce qui ne
  passe pas par les commandes (vues détaillées, `CanvasView`) se lit sur `core.lib` /
  `core.editors` ; `AppCore::editing_text_geometry(handle)` donne le bloc de texte en cours.
* **Canevas** : hors de cette surface ; la coquille native crée un `canvas::CanvasView` sur sa
  surface GPU (`CAMetalLayer` / `SurfaceView`) avec le `wgpu::Device` qu'elle obtient, et
  appelle `render` à chaque image avec l'`EditorController` du panneau. Les entrées stylet riches
  (fusionnées, prédites, altitude, azimut) passent par `EditorController::pointer` avec un
  `PointerEvent` complet.

Avec la décision « 100 % Rust » (ADR-001), les coquilles appellent `AppCore` directement en Rust :
aucune liaison UniFFI n'est nécessaire. Les types restent des données simples (`serde`) pour
la coquille Web (`wasm-bindgen`) et pour un éventuel pont `jni` côté Android.

## Commandes d'édition (`commands`)

Identifiants d'entité en texte `"site:compteur"` (`entity_key`, `parse_entity_key`) ; coordonnées
en pixels logiques de la vue ; couleurs `0xRRGGBBAA` ; énumérations en `u8` documentées sur
chaque variante.

| Famille | Commandes |
|---|---|
| Entrées, vue | `Pointer { event }` (→ `Effect`), `Resize`, `SetInsets`, `UpdateEstimated`, `ZoomSet`, `ZoomStep`, `ZoomReset`, `ZoomBy`, `Scroll`, `Undo`, `Redo` |
| Sélection | `SelectAll` (→ `Effect`), `ClearSelection`, `Cut`, `Copy`, `Paste { at }` (→ `Effect`), `Duplicate`, `Delete`, `Recolor`, `Restyle { width, stroke }`, `Group`, `Ungroup`, `ZOrder { op }` (premier plan, avancer, reculer, arrière-plan), `Lock`, `UnlockPage` (→ `Index`) |
| Images | `InsertImage { bytes, name, at }` (→ `Created`, stockage requis), `BeginCrop`, `CommitCrop`, `CancelCrop`, `ResetCrop`, `RotateImage`, `FlipImage` |
| Pages | `GoToPage`, `PageStep`, `AddPage { after }` (→ `Index`), `DeletePage`, `DuplicatePage`, `MovePage`, `RotatePage`, `ToggleBookmark`, `SetPaper { page, paper, size }`, `SetLayout` |
| Outils | `TapTool` (→ `Effect`, champ `tap` : 0 activé, 1 plateau, 2 bascule, 3 inconnu), `ActivateTool { kind }`, `ToggleRuler`, `ToggleZoomView`, `SetColor` (recolore aussi la sélection), `SetWidthStep`, `SetStroke`, `SetStabilization`, `SetEraser`, `SetSelectMode`, `SetShape`, `AddPreset`, `ApplyPreset`, `RemovePreset`, `SetDock` (haut, bas, gauche, droite, libre), `CustomiseBegin` / `Move` / `Duplicate` / `Hide` / `Unhide` / `Done` |
| Texte | `SetText`, `TextFocus { id }` (`"site:compteur"` ou `"body"`), `TextDone`, `TextEnd`, `FormatText { id, start, end, op, value, rgba }` (sur la sélection de la session si le champ est édité), `TextKey { key, shift, alt, ctrl, meta }`, `TextInsert`, `TextPreedit { text, cursor }`, `TextCommitPreedit`, `TextCancelPreedit`, `TextSetSelection`, `TextCopy`, `TextCut`, `TextPaste { plain, html, match_style }`, `TextSetLink`, `TextRemoveLink`, `TextLinkRequest`, `LinkAt { x, y }` |
| Recherche | `Find { query, case_sensitive, whole_word }`, `FindStep { dir }`, `ReplaceCurrent`, `ReplaceAll`, `FindClose` |
| Tableaux, formules | `InsertTable { rows, cols, at }` (→ `Created`, première cellule en édition), `TableOp { op }` (ligne dessous / dessus, colonne droite / gauche, supprimer, en-tête), `InsertMath { latex, at }` (→ `Created`), `SetMathLatex { id, latex }` |
| Note | `SetTitle { title }` (`AppCore` met aussi la bibliothèque à jour), `Title` (→ `Title { title }`) |
| Modèles | `InsertTemplate { id, size, landscape, accent, page }` (→ `Index` ; `page` absent = nouvelle page à la fin, sinon fond de la page ; service PDF requis : `apply_services`) |
| Autocollants | `SaveSticker { name }` (→ `Created { id }`, stockage requis), `InsertSticker { id, at }` (→ `Effect`) |
| Image → encre | `InsertImageAsInk { bytes, at, max_side, color }` (→ `Effect`, traits sélectionnés), `ConvertImageToInk` (image sélectionnée remplacée par ses traits, → `Effect`) |
| Images de pages | `ExportPageImages { format, quality, scale, pages }` (→ `Files` ; PNG ou JPEG ; service PDF requis) |
| Vignettes | `ThumbnailsDue` (→ `Thumbnails { note, pages: [{ index, page, revision }] }` : la coquille rend avec `CanvasView::begin_thumbnail` — `ThumbnailArea::Note` ou `Page(i)` — puis renvoie la vignette de la note par `Command::StoreThumbnail`) |

Réponses : `Ok`, `Effect(EffectRecord)` (contenu modifié, nouvelle zone de texte, menu de
sélection, sélection changée, identifiants et boîte de la sélection dans la vue, image seule
sélectionnée, rognage en cours, `tap` pour `TapTool`), `Created { id }`, `Index { value }`,
`Title { title }`, `Files(Vec<ExportFile>)`, `Thumbnails(ThumbnailsRecord)`,
`Text(TextRecord)` (modifié, presse-papiers à écrire — texte et HTML —, collage demandé, lien à
ouvrir, popover de lien, ouvrir la recherche, fin de l'édition, occurrences de la recherche),
`Error { message }`. `Command::Pointer` et `Command::PointerEvent` d'`AppCore` renvoient aussi
`Reply::Effect` (avec `open_link` et `text_editing` : la coquille focalise sa source clavier),
tout comme `Command::TapTool` (champ `tap` ; `Reply::Tap` n'existe plus).

Appels : `EditorController::apply` (sans stockage), `apply_with` (stockage : images,
autocollants, image sélectionnée → encre) et `apply_services` (stockage + service PDF : modèles,
images de pages) — `AppCore::dispatch(Command::Edit)` passe par `apply_services`, comme la
coquille de bureau.

### Nouvelles variantes pour les coquilles iOS et Web

| `Command` (bibliothèque) | Réponse |
|---|---|
| `TemplateCatalog` | `Templates(Vec<TemplateRecord { id, name, category }>)` |
| `TemplatePreview { id, size, landscape, accent, width }` | `File` (PNG) |
| `Stickers` | `Stickers(Vec<StickerRecord { id, name, created, width, height, thumb_png }>)` |
| `RenameSticker { id, name }`, `DeleteSticker { id }`, `SetStickerThumbnail { id, png }` | `Ok` / `Error` |
| `NoteThumbnail { id }` | `File` (PNG enregistré) ou `Error` |
| `StoreThumbnail { handle, png }` | `Ok` (vignette rendue par la coquille ; remet le compteur à zéro) |
| `TapTool { handle, tool }` | `Effect` (champ `tap`) |
| `Edit { handle, cmd }` avec `SetTitle`, `Title`, `InsertTemplate`, `SaveSticker`, `InsertSticker`, `InsertImageAsInk`, `ConvertImageToInk`, `ExportPageImages`, `ThumbnailsDue` | voir le tableau ci-dessus |

`Reply` gagne `Files`, `Title`, `Thumbnails`, `Templates`, `Stickers` ; `Reply::Tap` est retiré.

Boucle d'une coquille pour le texte : l'outil Texte ouvre la session (effet `text_editing`) ;
la coquille garde un champ de saisie invisible posé sur le curseur (`TextUi::caret`) comme source
clavier / IME et envoie `TextKey` (touches non textuelles et raccourcis), `TextInsert` (caractères
validés) et `TextPreedit` (composition) ; le texte, le curseur, la sélection et la composition
sont dessinés par le canevas. `EditorController::text_keys_apple` choisit les conventions (⌘ ou
Ctrl) ; sur macOS, Slint livre ⌘ comme « control » : la coquille les échange.

Règles : la sélection (lasso, rectangle, tout sélectionner) prend encre, formes, blocs image et
texte ; sélectionner un membre d'un groupe sélectionne le groupe ; un élément verrouillé n'est
ni sélectionnable ni effaçable (« Déverrouiller la page » le rend) ; un changement d'ordre Z
renumérote les profondeurs du canevas. Le rognage montre l'image entière atténuée hors de la
zone gardée ; toucher hors de la zone applique.

## Transcription : brancher une coquille

`AppCore::enable_transcribe(controller, stream_dir)` : natif
`TranscribeController::native(&store, <cache de l'app>)` — les modèles whisper sont **téléchargés
au premier usage** dans `<cache>/whisper` (jamais dans le paquet de l'app) ; Web
`TranscribeController::without_engine(&store)` (moteur serveur, `insert_transcript`). `stream_dir`
= dossier des flux audio en cours d'écriture (`<données>/audio-streams`, secours du direct).
`Command::Tick` appelle `tick` (tâches, téléchargements, direct) et, si les sous-titres sont
activés, **démarre le direct au début de la capture** (prise PCM `subscribe_pcm(
DEFAULT_TAP_CAPACITY)` de l'audio, repli sur le fichier Ogg si la prise est indisponible) puis
l'arrête à la fin en le rattachant au dernier enregistrement (une transcription après coup le
remplace ensuite). Variantes ajoutées pour iOS et le Web :

| Commande | Réponse | Rôle |
|---|---|---|
| `Transcribe { handle, cmd: TranscribeCommand::Start { recording } }` / `Cancel { recording }` | `Transcribe(Ok)` | transcription après coup d'un enregistrement (`"site:compteur"`) |
| `Transcribe { cmd: SetLanguage { code } }` (`auto` ou code) / `SetModel { id }` | `Transcribe(Ok \| Error)` | langue (défaut : détection automatique), modèle |
| `Transcribe { cmd: DownloadModel { id } }` / `CancelDownload { id }` / `DeleteModel { id }` | `Transcribe(Ok)` | téléchargement avec reprise, avancement dans `models[].progress` |
| `Transcribe { cmd: StartLive { stream_dir } }` / `StopLive { recording }` | `Transcribe(Ok)` | direct manuel (`stream_dir` vide : celui d'`enable_transcribe`) ; la prise PCM est branchée par `AppCore` |
| `Transcribe { cmd: CopyAll }` | `Transcribe(Text)` | texte de toutes les transcriptions de la note |
| `Transcribe { cmd: SeekTo { recording, file_ms } }` | `Transcribe(Seek { timeline_ms })` | aller au passage, puis `Audio(Seek { ms })` |
| `SetLiveCaptions { enabled }` | `Ok` | sous-titres en direct pendant la capture (`dowzeNote.transcribe.live`) |
| `TranscriptHits { handle, query }` | `TranscriptHits(Vec<TranscriptHitRecord>)` | passages trouvés : enregistrement, ms du fichier, **position de la frise du mot**, texte |

Vue : `AppCore::transcript_record(handle)` → `TranscriptViewRecord` (sections, segments,
`current` = segment en cours pendant la relecture, `live` = texte stable + queue provisoire,
langues, modèles avec taille et avancement).

## Audio de réunion (micro + son de l'ordinateur)

`AudioCommand::SetSources { sources }` (0 micro, 1 son de l'ordinateur, 2 les deux ; mémorisé),
`SetMix { mic_gain_db, system_gain_db, headphones }` (écouteurs : pas d'atténuation du micro,
`duck_db` 0 ; sinon atténuation par défaut contre l'écho ; mémorisé), `SystemAudioStatus` et
`RequestSystemAudioPermission` (réponse `AudioReply::SystemAudio(SystemAudioRecord)` : moteur,
permission 0 accordée / 1 refusée / 2 jamais demandée / 3 non vérifiable / 4 indisponible,
`settings_url` du réglage du système à ouvrir). `AudioRecord` porte `sources`, `mic_level`,
`system_level`, `mix` (gains, écouteurs, calage, dérive) et `system_audio`. Notice
`errorRecordingNoSystemAudioTitle` quand le son de l'ordinateur manque (la capture continue au
micro seul). Sur le Web, l'iPad et l'iPhone, seul le micro existe (`permission` 4).

## Points d'accroche : transcription et reconnaissance

Les fonctions cargo `transcribe` (transcription de l'audio, whisper) et `recognize` (écriture
manuscrite, OCR, maths ; graphes avec `plot`), hors du jeu par défaut, portent les modules des
agents correspondants. Les coquilles lisent leur disponibilité dans
`nb_app::features` (`TRANSCRIBE`, `RECOGNIZE`, `MATH`, `AUDIO`, `list()`) et grisent les entrées.
`EditCommand::ConvertSelection { target: ConvertTarget::{Text, Latex, Graph} }` existe déjà et
répond `Error { message: "fonction non disponible" }` tant que `recognize` n'apporte pas son
module (test `convert_selection_hook_is_disabled_without_recognize`).

### Reconnaissance et graphes (`recognize`, `plot`)

Modules `recognize` (`nb-recognize`) et `graph` (`nb-plot`), additifs, hors du jeu par défaut :

* `recognize::RecognitionService` : moteur d'écriture et de maths fournis par la coquille
  (`set_backend` : Vision avec `recognize-vision`, Windows Ink avec `recognize-windows`, TrOCR
  avec `recognize-onnx` ; `set_math_backend` : Pix2Text MFR avec `recognize-onnx`),
  `convert_selection_to_text` / `convert_selection_to_math` (une étape d'annulation, encre
  supprimée, couleur gardée pour les maths), langue globale et par note (`RecognizeCommand`,
  réglage `recognize/settings`), indexation en arrière-plan (`on_editor` puis `pump` au repos :
  une page à la fois, mots + identifiants de traits envoyés à `SearchService::set_handwriting`,
  état `recognize/index`), `ocr_page` (pages sans couche texte → `SearchService::set_page_text`).
* `recognize::install(service)` branche le service sur
  `EditCommand::ConvertSelection { target }` (réponse `Created { id }` du bloc ou du groupe).
* `graph` : le graphe est une **entité du modèle** (`EntityBody::Graph`, ops `CreateGraph` /
  `ModifyGraphs`) : `insert_graph` (« Placer »), `graph_spec` + `update_graph` (« Modifier »,
  seuls les champs changés), `graph_at`, `GraphCommand` / `apply` ; sélection, déplacement,
  duplication et annulation comme les blocs ; **rotation** du placement respectée au rendu, à
  la touche (`graph_at`, repère inverse) et à l'export PDF (`nb-pdf`) ; rendu par `nb-render::graph` avec étiquettes
  `nb-text`. `graph_from_selection` / `insert_graph_from_selection` : « Convertir → Graphique ».
  Ajouts hors des modules propres : une branche `EntityBody::Graph` dans
  `EditorController::selectables` et une dans `CanvasView::entity_mesh` (fonction `plot`).
* OCR : `RecognitionService::set_ocr_backend` (`nb_recognize::backends::default_ocr` : Vision
  sur Apple, PP-OCRv5 ailleurs, ocrs en repli) et `ocr_into_search`. TrOCR seulement avec
  `recognize-trocr-research` (recherche, jamais en version).

* **Modèles** (`recognize_models`) : paquets `ppocr` (PP-OCRv5 : OCR par défaut hors Apple et
  repli d'écriture, 30 Mo, Apache-2.0), `mfr` (Pix2Text MFR : Convertir → LaTeX, **120 Mo, sur
  demande**, MIT), `ocrs` (12 Mo) ; tailles et empreintes SHA-256 (`nb-recognize/models.sha256`),
  `ModelStore` (dossier du cache de l'application, état, suppression), `ModelDownloads`
  (fonction `recognize-download` : un fil par paquet, reprise `.part`, vérification,
  annulation ; `DOWZE_NOTE_MODELS_SRC` copie un dossier local, `DOWZE_NOTE_MODELS_BASE` héberge les
  artefacts Dowze Note). **Jamais embarqués** dans l'application ; TrOCR n'est jamais proposé.
  `platform_backends` : Vision sur Apple (`recognize-vision`), sinon PP-OCRv5 si son paquet est
  prêt ; Pix2Text si `mfr` est prêt (`recognize-onnx`).
* **Fil de fond** (`recognize_worker`, natif) : moteurs construits **dans** le fil ; une tâche à la
  fois confiée au repos par `RecognitionService::pump_worker` (écriture de la note affichée,
  puis pages PDF et images en file), résultats versés par `apply_worker` dans l'index et la
  recherche. PDF : **couche texte** indexée telle quelle (boîtes ramenées en pt de la page de
  note), sinon OCR de la page rendue à 2 px/pt ; images insérées : OCR. Pages déjà lues
  mémorisées (`recognize/ocr-done`). `queue_note_ocr` met en file les fonds PDF et images d'une
  note.
* **`RecognitionRuntime`** (natif) : dossier des modèles, téléchargements, fil de fond, service
  installé, persistance au repos (10 s) ; `tick(now, éditeur affiché, recherche, stockage)`
  branche les moteurs dès qu'un paquet arrive. `AppCore::enable_recognition(dossier)` l'active et
  `Command::Tick` le fait tourner.
* **Commandes** (toutes les coquilles, `AppCore::dispatch`) :
  * `Command::Recognize { handle, cmd: RecognizeCommand }` : `ConvertToText`, `ConvertToMath`,
    `SetNoteLanguage(Option<tag>)` (avec `handle`) ; `SetDefaultLanguage(tag)`,
    `SetMathConversion(bool)`, `SetIndexing(bool)` (avec ou sans `handle`) → `Created { id }` /
    `Ok` / `Error` ;
  * `Command::RecognitionModel { pack, action }` (`ppocr`, `mfr`, `ocrs` ; 0 télécharger,
    1 annuler, 2 supprimer) ;
  * `Command::RecognitionStatus { handle }` → `Reply::Recognition(RecognitionRecord)` : moteur,
    maths et OCR disponibles, langue globale et de la note, 23 langues (disponibles pour le
    moteur), réglages, pages indexées / en attente / en échec, pages à lire, paquets (taille, état
    0 absent · 1 téléchargement · 2 prêt · 3 échec, progression, erreur) ;
  * `EditCommand::ConvertSelection { target: Text | Latex | Graph }` (inchangé) ;
  * graphes (fonction `plot`) : `InsertGraph { spec, page, origin }` → `Created { id }`,
    `UpdateGraph { id, spec }`, `GraphOf { id }` (`None` : le graphe sélectionné),
    `PreviewGraph { spec }` (aperçu sans rien modifier), `GraphFromSelection` (paramètres lus dans
    l'écriture + place proposée), `RotateGraph { clockwise }` → `EditReply::Graph(GraphRecord)` /
    `Reply::Graph` : paramètres (`nb_plot::GraphSpec`, réexporté `nb_app::graph::nb_plot`),
    erreur d'expression, aperçu (chemins SVG `M … L …` et couleurs `0xRRGGBBAA`, repère du graphe
    en pt), étiquettes, points remarquables (`kind` 0 racine · 1 minimum · 2 maximum ·
    3 intersection), place proposée ; `EffectRecord::single_graph`.

Tests : `cargo test -p nb-app --features recognize,plot,recognize-download` (moteurs factices,
aucun modèle ni réseau : conversion, graphe depuis l'écriture, commandes de graphe, fil de fond
— écriture indexée puis image lue et retrouvée par la recherche, rien relu deux fois —,
catalogue et empreintes, copie locale refusée sur empreinte fausse, `dispatch`).

## Une réplique par appareil

* **Première page** : écrite à la **création locale** de la note
  (`LibraryController::create_note` → `editor::first_page_ops`), jamais à l'ouverture. Ouvrir
  une note vide (créée ailleurs, partagée, pas encore reçue) n'écrit rien : deux appareils
  n'ajoutent plus chacun leur page. Une note encore vide reçoit sa page au premier contenu
  (`EditorController::ensure_page`, sans entrée d'annulation) ; seul cas résiduel : deux
  appareils qui écrivent tous deux dans la même note vide avant d'avoir échangé quoi que ce soit.
* **Plusieurs vues d'une note** (panneaux, fenêtres, deux `OpenNote` sur la même note) : un
  seul site par note sur l'appareil, celui de la première vue (ou la réplique du serveur) ;
  chaque vue garde son `EditorController` (vue, outil, sélection, **annulation propre à la
  vue**), et les nouvelles ops sont remises aux autres vues aussitôt après chaque commande
  (`take_view_ops` / `receive_from_view`, appelés par `AppCore::dispatch` et par la coquille de
  bureau après chaque action), avant toute autre op locale : les rangs du site restent
  contigus, chaque op n'est écrite et envoyée qu'une fois. `AppCore::views_of(id)` donne les
  poignées d'une note. Fermer une vue garde la note ouverte pour la synchronisation tant qu'une
  autre l'affiche ; un changement de réplique (`Resited`) rouvre toutes les vues sur le même site.

## Bibliothèque partagée et assets en attente

* `Collection::Shared` (ligne `shared` de la barre latérale, `Command::SelectCollection { id:
  "shared" }`) : notes des espaces `SharedWithMe` créés par la synchronisation ; la ligne
  n'apparaît que s'il y en a. `Collection::from_id` traduit les identifiants de lignes pour toutes
  les coquilles. `LibraryStore::shared_workspaces` liste ces espaces. Titre : clé
  `library-shared-with-me` (texte français de repli tant que la clé n'est pas au catalogue).
* `CanvasView::assets_arrived()` : à appeler quand des assets manquants
  (`EditorRecord::missing_assets`) sont arrivés — redemande les images à la source d'assets et
  reconstruit les fonds de page.
* `TranscribeController::take_finished()` : notes dont une transcription après coup vient de se
  terminer (notification système « Transcription terminée »).

## Cibles et transports

* **wasm32** : `cargo check -p nb-app --target wasm32-unknown-unknown` passe (fonctions par
  défaut). Stockage par `store::local::LocalServer` (un `MemStore` par onglet) : la coquille
  remplit le magasin (`replace_store`, chargement IndexedDB), reçoit un rappel après chaque
  écriture (`set_on_write`) et reprend les lignes modifiées (`take_changes`, `remark` si l'écriture
  échoue) ; diffusions entre onglets par `set_on_publish` / `deliver`. Vignettes par
  `begin_thumbnail` + `Readback::try_take` à chaque image ; fonds PDF pompés par
  `PdfService::pump_backgrounds(n)` (p. ex. `requestIdleCallback`).
* **Pourquoi des traits de stockage synchrones** (décision) : les contrôleurs lisent un magasin
  en mémoire (SQLite local, `MemStore`) en microsecondes ; une interface `async` alourdirait tous
  les écrans sans gain. La persistance lente est déjà hors du chemin : fil écrivain en natif, file
  de changements (`take_changes`) sur le Web, transmissible telle quelle à un worker qui écrit
  IndexedDB. Cette file tient lieu de file de commandes ; aucun trait `async` n'est prévu.
* **Commandes des moteurs de la phase 2** (toutes les coquilles) :
  * `Command::SearchLibrary { query, limit }` → `Reply::Search(Vec<SearchHitView>)` ; la
    recherche de la vue (`Search { query }`) donne aussi `NoteCard::snippets`.
  * `Command::ExportLibrary` → `Reply::File` ; `Command::RestoreLibrary { bytes, skip_existing }`
    → `Reply::Restored`.
  * `Command::SyncConfigure { url, token }`, `SyncStatus` → `Reply::Sync(SyncRecord)`,
    `SyncFlush` ; `Command::Tick { now_ms }` (≈ 4 fois par seconde) fait avancer la
    synchronisation (événements appliqués aux notes ouvertes) et la recherche au repos ;
    `AppCore::set_sync_transport` branche le transport.
  * `EditCommand::Study*` (`StudyDecks`, `StudyCards`, `StudyCreateDeck`, `StudyRenameDeck`,
    `StudyDeleteDeck`, `StudyAddCard`, `StudyEditCard`, `StudySuspendCard`, `StudyDeleteCard`,
    `StudyImport`, `StudyExportCsv`, `StudyStart`, `StudyReveal`, `StudyRate`, `StudyEnd`) →
    `EditReply::Study(StudyView)` / `Created` / `File` ; `EditCommand::ExportText { format }` →
    `File` ; `EditCommand::ImportImagesAsPages { files, after }` (par `apply_with`).
  * Note en **lecture seule** (accès retiré) : `EditorController::read_only` ; seules la vue, la
    navigation, la copie, la recherche, la révision et les exports restent permis.
  * Ouverture d'une note (`OpenNote`) : indexée, abonnée à la synchronisation ; fermeture :
    ops indexées et poussées ; après chaque commande : `flush`, index, `Flush` si des ops ont été
    écrites.
* **Vignettes** : la note (à la fermeture et toutes les `THUMBNAIL_EVERY_OPS` = 40 ops écrites :
  `EditorController::thumbnail_due` / `thumbnail_saved`) et chaque page
  (`ThumbnailArea::Page(i)`, gestionnaire de pages).

## Audio : brancher une coquille

Une seule instance pour toute l'application : `AppCore::enable_audio(controller)` (ou, comme le
bureau, un `AudioController` partagé par les fenêtres). À chaque image pendant une capture ou une
lecture (sinon ≈ 4 fois par seconde) : `Command::Tick` (ou `AudioController::tick`) ; la vue est
`EditorRecord::audio` / `AppCore::audio_record` ; le canevas reçoit la relecture par
`AudioController::render_replay(ed, canvas)`. Les commandes passent par
`Command::Audio { handle, cmd }`. Avant de quitter, de supprimer une note ou d'en changer :
`AudioCommand::Guard` (`AppCore` refuse déjà la suppression de la note qui enregistre et
l'ouverture d'une note pendant l'écriture de l'audio).

* **macOS / bureau** : demander l'accès au micro **de façon asynchrone** avant le premier
  enregistrement (`AVCaptureDevice requestAccessForMediaType:` ; sinon cpal bloque sur la question
  du système) ; `NSMicrophoneUsageDescription` dans `Info.plist`.
* **iPad / iPhone (UIKit piloté depuis Rust)** : `UIBackgroundModes` = `audio` (la capture continue
  en arrière-plan) et `NSMicrophoneUsageDescription` dans `Info.plist` ; transmettre les
  notifications `AVAudioSession` (`interruptionNotification`, `routeChangeNotification`, micro
  coupé, passage en arrière-plan) par `AudioCommand::Interruption` (→ `handle_interruption`) ;
  `AudioController::native` (cpal) convient aussi sur iOS.
* **Web** : construire le service avec `WebFactory` (capture AudioWorklet, Opus pur Rust) et
  `ManualPlayer` (rendu par le rappel WebAudio), le passer à `AudioController::new` ; **attendre
  `WebMicCapture::open()`** (promesse `getUserMedia`) puis `WebFactory::provide` avant
  `AudioCommand::Record` ; ranger les morceaux du flux dans IndexedDB (récupération après
  fermeture de l'onglet) ; changer de micro passe par un nouveau `getUserMedia`.

## Learn et IA : brancher une coquille

* **Commande** : `Command::Learn { handle, cmd }` (réponse `Reply::Learn(LearnReply)`) ; `handle`
  donne la note ouverte pour `StartJob` (empreinte du texte, compte de mots) et `InsertResult`.
  Modèle de vue : `AppCore::learn_record(handle)` ; actions : `take_learn_actions()` ; toasts :
  `take_learn_notices()`. L'horloge `Command::Tick` lit les réponses ; `SyncConfigure` règle aussi
  le serveur de l'IA.
* **Variantes de `LearnCommand`** : `Refresh`, `StartJob { note_id, kind, length, count,
  difficulty, language }`, `CancelJob`, `LoadStudy`, `InsertResult { kind, force }`, `QuizStart`,
  `QuizAnswer { choice }`, `QuizSkip`, `QuizPrevious`, `QuizNext`, `QuizExplain`, `QuizRestart`,
  `QuizClose`, `ChatOpen { note_id }` (`None` = bibliothèque), `ChatThreads`, `ChatSelect`,
  `ChatDelete`, `ChatAttach { bytes, name }`, `ChatRemoveAttachment`, `ChatSend { text,
  selection }`, `ChatAnswerTool { tool_call_id, approve }`, `ChatToolResult { tool_call_id, ok,
  text }`, `ChatCancel`, `ChatRetry`, `McpOpen { link }`, `McpAnswer { approve, allow_write }`,
  `McpClose`, `ConnectedApps`, `RevokeApp`, `YoutubeImport { url, language }`, `ConvertOffice {
  note_id, bytes, file_name }`, `ReportAnswer { target: ReportTarget::Chat | Job, id, turn_index,
  reason, comment }`.
* **Signaler une réponse** (`ReportAnswer`, `POST /v1/ai/reports`) : `reason` ∈
  `REPORT_REASONS` (`inaccurate`, `harmful`, `offensive`, `sexual`, `self_harm`, `privacy`,
  `copyright`, `other` ; libellés `report_reason_label`), commentaire facultatif (≤ 1 000
  caractères). Chat : `id` = fil (vide : le fil ouvert) et `turn_index` = **`ChatMessageRecord::
  turn_index`**, le rang du tour côté serveur — jamais la position du message dans la liste (elle
  diverge dès qu'il y a des tours d'outils). Tâche : `id` = `JobRecord::job_id`. Résultat dans
  `LearnRecord::report` (`ReportState` : `Sending`, `Sent` (201), `AlreadyReported` (200),
  `Failed` : `rate_limited` (429) « Trop de signalements », `not_found` (404), `invalid_request`
  (400)) et un toast.
* **Actions** (`LearnAction`) : `RunTool` (outil accepté exécuté par la coquille : ouvrir la note,
  démarrer l'enregistrement, ouvrir l'étude, puis `ChatToolResult`), `OpenUrl` (retour du
  consentement MCP), `PdfReady` (PDF converti à insérer), `NoteCreated` (note créée côté serveur,
  elle arrive par la synchronisation).
* **Web** : implémenter `LearnTransport` avec `fetch` (corps en flux pour le SSE ; `EventSource`
  n'envoie pas l'en-tête `Authorization`) et le passer par `AppCore::learn.set_transport`.
* **Serveur réel** : `scripts/learn-it.sh` crée une base jetable, lance `dowze-note-server` (offre
  `unlimited`, fournisseur de démonstration), crée un compte et une note, puis lance le test ignoré
  `learn::tests::real_server_learn_and_chat` (droits, discussion en flux, fils, tâches et erreurs
  `input_too_short` / `transcript_missing`).

## Calendrier et abonnement : brancher une coquille (`net`)

Les contrôleurs sans E/S du calendrier et de l'abonnement vivent dans `AppCore` (champs
`calendar` et `billing`, créés au premier usage) ; toutes les coquilles les pilotent de la même
façon, sans appeler le serveur elles-mêmes.

| Nouveauté (additive) | Rôle |
|---|---|
| `Command::Calendar(CalendarCommand)` (fonction `calendar`) | toute commande du calendrier → `Reply::Calendar(CalendarReply)` |
| `Command::Billing(BillingCommand)` (fonction `billing`) | toute commande de l'abonnement → `Reply::Billing(BillingReply)` |
| `Command::TakeNetRequests` | → `Reply::NetRequests(Vec<NetRequestRecord>)` : requêtes HTTP en attente des deux contrôleurs (aussi `AppCore::take_net_requests()`) |
| `Command::NetResponse { id, status, body, content_type }` | réponse d'une requête (`status = 0` : échec réseau) → `Reply::Calendar` ou `Reply::Billing` du contrôleur concerné |
| `Reply::Calendar(..)`, `Reply::Billing(..)`, `Reply::NetRequests(..)` | réponses ci-dessus |
| `AppCore::calendar_view(now)`, `take_calendar_notices()` | vue et avis du calendrier |
| `AppCore::billing_view(now)` | vue de l'offre, **notes possédées comptées par le cœur** |
| `AppCore::billing_check(gate)` | décision d'accès ; `owned` de `Gate::CreateNotes` / `RestoreNotes` rempli par le cœur |
| `AppCore::owned_note_count()`, `LibraryController::owned_note_count()` | notes de l'espace privé, corbeille comprise (même règle que le serveur) |
| `StoreResult::AppStoreTransaction { transaction_id }` | StoreKit 1 : identifiant de `SKPaymentTransaction` ; le cœur appelle `POST /v1/billing/apple/transactions` (« Vérification… » pendant l'appel) |
| `BillingCommand::RestoreAppleTransactions { transaction_ids }` | StoreKit 1 : `restoreCompletedTransactions` → un seul `POST /v1/billing/restore` (`apple_transaction_ids`, dédoublonnés) |

Boucle de la coquille :

1. `SyncConfigure { url, token }` active aussi les requêtes au serveur des deux contrôleurs (URL
   non vide). `Command::Billing(SetStore { .. })` déclare le magasin ; s'il arrive après la
   connexion, le jeton de compte (`appAccountToken` / `obfuscatedAccountId`) est demandé alors.
2. Après chaque commande et à chaque `Tick` : `TakeNetRequests`. Chaque `NetRequestRecord` porte
   `method`, `path` (relatif à l'URL de la synchronisation, avec `Authorization: Bearer <jeton>`),
   `body`, `content_type`, et `external` (URL absolue d'un flux ICS : sans jeton, 5 redirections
   https au plus, 20 s, 5 Mo).
3. Rendre chaque réponse par `NetResponse` ; relire `calendar_view` / `billing_view`.
4. `Tick` rejoue la carte de rappel à son échéance (`ReminderTick`, au plus toutes les 30 s) : la
   coquille n'a plus à l'appeler.

Les commandes du calendrier qui créent des notes ou des dossiers (`NewNoteForEvent`,
`CourseFolder`, `ReminderRecord`, `SyllabusSubmit`, `AddCourse`) passent par la synchronisation
de la bibliothèque comme les autres commandes, et préviennent `library_changed`.

## Champ de saisie caché des coquilles (`ime`)

Les coquilles dessinent le texte de la note avec `nb-text` et ne montrent pas le champ système
où écrit le clavier. **Ne pas vider ce champ après chaque caractère** : Gboard, les IME japonais
et chinois, le menu des accents de macOS et la dictée renvoient ou réécrivent le contenu du champ
(« BonjourOnjour »). Garder le texte du champ et un miroir (texte, curseur), puis à chaque
changement :

1. `nb_app::ime::ime_diff(ancien, nouveau, ancien_curseur, nouveau_curseur) -> ImeEdit` — rangs
   en **caractères** ; convertir avant : `char_index(s, octets)` (Slint, winit, UTF-8) ou
   `char_index_utf16(s, unités)` (Android `InputConnection`, iOS `UITextInput`) ;
2. `EditCommand::TextImeEdit { move_before, delete_before, delete_after, insert, move_after }`
   rejoue la modification autour du curseur de la zone en édition (une insertion pure remplace la
   sélection, comme une frappe ; une composition IME en cours est validée par le texte inséré) ;
3. vider le champ (et le miroir) quand le curseur de la note bouge autrement (clic, flèches,
   autre zone) et au-delà de `ime::MAX_FIELD` (400) caractères, à une coupure de mot.

La différence est la plus petite possible (préfixe et suffixe communs ; préfixe borné par le plus
petit des deux curseurs, pour que « aa » → « aaa » insère au curseur) : le texte hors de la zone
changée n'est pas réécrit et garde ses styles. `ime::apply` rejoue un `ImeEdit` sur une chaîne
(miroir, tests). Tests : ajout, retour arrière, correction en milieu de mot, menu des accents,
dictée qui remplace une plage, émoji et caractères combinants, rien à faire ; et sur l'éditeur
(`text_edit::tests::ime_field_diff_replayed_on_the_note`).

## Localisation (`i18n`, crate `nb-i18n`)

API pour les coquilles (`nb_app::i18n`) :

```rust
nb_app::i18n::set_locale("fr-CA");          // → "fr" (négociation : zh-TW → zh-Hant, no → nb, iw → he…)
nb_app::i18n::t("library-untitled-note");   // "Note sans titre"
nb_app::i18n::t_args("relative-minutes-ago", &[("count", 5.into())]);
nb_app::i18n::is_rtl();                     // ar, he
nb_app::i18n::format_date(2026, 11, 13, 5, DateStyle::Long);  // « 13 nov. 2026 » / « Nov 13, 2026 »
nb_app::i18n::format_time(14, 5);           // « 14:05 » / « 2:05 PM »
nb_app::i18n::format_relative(-7_200_000);  // « il y a 2 heures »
nb_app::i18n::format_number(1234.5, 1);     // « 1 234,5 »
```

* Appeler `set_locale` au lancement (langue du système) puis à chaque changement, **avant** de
  relire les vues : les textes des modèles de vue sont produits à la demande dans la langue
  courante. Chaîne de repli : langue demandée → anglais → français ; une clé absente rend la clé
  elle-même (visible, jamais vide). 23 langues ; seules `fr` et `en` sont relues, les autres sont
  des brouillons traduits par machine (en-tête de chaque `.ftl`).
* **Espace « shell »** (`engine/crates/nb-i18n/locales/shell/<langue>.ftl`, 23 langues, fonction
  `shell` de `nb-i18n`, active par défaut) : textes propres aux coquilles (aujourd'hui les 676
  clés de la coquille iOS : `ios-*`, `auth-*`, `account-*`, `consent-*`, `report-*`…), chargés
  dans le même faisceau que le cœur : `nb_app::i18n::t("ios-…")` les trouve avec la même chaîne
  de repli. Ajouter ses clés dans `shell/fr.ftl` **et** `shell/en.ftl` (préfixe de coquille ou
  d'écran, jamais une clé du cœur), puis les 21 autres langues ; le test
  `shell_catalogs_cover_every_locale_without_overlap` le vérifie. `shell_keys`, `shell_coverage`
  pour les coquilles. Poids : ≈ 876 Kio de texte (≈ 247 Kio compressés) dans chaque binaire.
* **Catalogues à l'exécution (Web)** : fonction `i18n-runtime` de nb-app (→ `nb-i18n/runtime-only`)
  : aucun catalogue intégré (module wasm ≈ 414 Kio gzip plus léger). La coquille récupère les
  fichiers et les donne au cœur :
  1. `engine/crates/nb-i18n/tools/export-catalogs.sh <dossier servi>` copie `core/<langue>.ftl`,
     `shell/<langue>.ftl` et `manifest.json` (empreintes pour le cache) ;
  2. `let tag = nb_app::i18n::set_locale(navigator_language);` puis, pour chaque
     `(langue, espace)` de `nb_app::i18n::needed_catalogs(tag)` (langue, `en`, `fr` ; espaces
     `core` et `shell`), `fetch("<dossier>/<espace>/<langue>.ftl")` et
     `nb_app::i18n::add_catalog(langue, espace, &texte)?` (texte vérifié, langue globale
     rechargée aussitôt) ;
  3. `nb_app::i18n::catalog_state()` : `Missing` (rien de chargé : `t` rend les clés, afficher un
     état de chargement), `Partial { missing }`, `Ready` ; `loaded_catalogs()`,
     `I18n::loaded_locales()`. Changer de langue : `set_locale` puis de nouveau
     `needed_catalogs`.
  Sans la fonction (natif, défaut), rien ne change. En natif de développement avec
  `--all-features`, les fichiers du dépôt sont lus à la demande pour garder les tests valables.
* Les clés sont **les nôtres** (`library-*`, `calendar-*`, `billing-*`, `paywall-*`, `ai-*`…),
  dans `engine/crates/nb-i18n/locales/<langue>.ftl` (Fluent). Les coquilles peuvent y ajouter
  leurs propres chaînes d'interface avec le même préfixe d'écran, dans `fr.ftl` **et** `en.ftl`
  (le test `every_key_exists_in_every_locale` signale les autres langues manquantes).
* Les toasts audio gardent leurs clés de spécification (`AudioNotice::key`) ;
  `nb_app::i18n::audio_notice_text(key, args)` donne le texte dans la langue courante.

Migration (mécanique, sans changement de signature pour les coquilles) :

| Changement | À faire côté coquille |
|---|---|
| `Collection::title()` rend un `String` localisé (avant : `&'static str`) ; `Collection::title_key()` | rien si le titre est affiché tel quel ; `.to_string()` superflu |
| `ToolKind::label_text()`, `ShapeKind::label_text()` (+ `label_key()`) | remplacer `label()` (resté français) par `label_text()` |
| `TemplateInfo::name_text()`, `category_text()` (+ `name_key()`, `category_key()`) | remplacer `name` / `category` affichés |
| Messages de `library`, `commands`, `formats`, `pdf`, `ntb`, `images`, `image_export`, `engines`, `study`, `calendar`, `billing` | déjà localisés : rien à faire |
| `SyncStatus::label_text()` (+ `label_key()`) ; `SyncRecord::label` est désormais localisé | `label()` reste l'identifiant français stable (attribut `data-status` du Web) : ne pas l'afficher |
| Messages de `sync`, `api`, `transcribe`, `recognize` (`ConvertError` affiché), `graph`, `audio` (`notice_text` délègue à `nb_i18n::audio_notice_text`) | déjà localisés : rien à faire |
| `learn.rs` (erreurs `ai-error-*`, progressions `ai-progress-*`, accords et résultats d'outils `ai-approve-*` / `ai-tool-*`, compteurs `ai-usage-*`, signalements `ai-report-*`), `commands.rs` / `editor.rs` (`editor-*`), points remarquables de `graph.rs` (`graph-key-*`) | **localisés** : `LearnKind::progress_label()` et `learn::report_reason_label()` rendent désormais un `String` ; le reste ne change pas de signature |
| Messages d'erreur des téléchargements de modèles (`recognize_models.rs`) | restent en français (journal, rarement affichés) |
| Étiquettes dessinées **dans** les PDF des modèles de page | restent françaises (police WinAnsi) |

Changement de langue en cours de route : `set_locale` puis relire les vues (`AppCore` les
reconstruit à la commande suivante). Test `tests/locale_switch.rs` (binaire à part, la langue étant
globale) : erreur Learn, message de l'éditeur et motif de signalement en anglais puis retour au
français.

Points remarquables d'un graphe (`graph::record_of`, `GraphRecord::key_points`) : une ligne par
position — les points confondus (racine de f, racine de g, intersection à l'origine) sont
regroupés, `labels` les nomme par fonction (« Racine de f », « Intersection f ∩ g »), `color` est
celle de la courbe ; `graph::plot` (utilisé par l'aperçu et le canevas) ne garde qu'une étiquette
de coordonnées par position.

## Tests

```text
CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-app cargo test -p nb-app
CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-app cargo clippy -p nb-app --all-targets
```

93 tests sans fenêtre ni GPU (fonctions par défaut ; plus 1 test ignoré contre le vrai serveur) : Learn et IA contre le faux serveur (tâches en flux et insertion en une étape d'annulation, fiches laissées à la synchronisation, « Compléter mes notes » sans transcription, quiz et explication, quota épuisé, discussion avec outils accordés ou refusés, recherche automatique, fils, images jointes, conflit de tour rejoué, annulation, consentement MCP, apps connectées, YouTube, conversion Office, serveur absent, hors ligne, `Command::Learn`), première page écrite à la création et non à l'ouverture (deux répliques fusionnées → une page), deux vues d'une note sur une réplique (un site, ops écrites une fois, annulation par vue), commandes pour iOS (titre, modèles et aperçu, autocollants, image → encre, images de pages, vignettes, outil touché → effet), exclusivités de l'interface, zoom, récents bornés, boîte à outils
(bascules, règle de couleur, raccourcis, personnalisation, plateau), bibliothèque (dossiers,
profondeur, cycles, déplacement, corbeille, restauration, recherche, tri, favoris, récentes,
sélection multiple, duplication, persistance des préférences), éditeur (ouverture ajustée,
regroupement d'annulation à 1 s, gomme entière et exacte, lasso / déplacement / coller, pages,
papier, dispositions, zoom, formes, texte, titre 200 caractères, persistance par le stockage),
`.ntb` aller-retour, import PDF → note → export PDF, texte riche (mise en page, gras, taille,
couche texte, texte PDF, géométrie du bloc en édition dans la vue), `AppCore` (commandes et
rappels, commandes de bibliothèque et de dossiers, événement complet, estimations, marges),
stockage mono-fil (diffusions, changements à écrire), blocs image (insertion, recadrage, miroir,
annulation), fonds PDF par tuiles (`Pending` puis pixels exacts, repli hors grille), pression
estimée corrigée avant la levée, marges de contenu, commandes d'édition (effet du pointeur,
ordre Z, verrou, groupes, pages, réglages d'outils, images : sélection, déplacement, rognage,
annulation, pivot, miroir, coller à un point ; aller-retour `Command::Edit`), géométrie du
rognage, image → encre, modèles de page (dont aperçus), autocollants, date locale, onglets et
sélecteur de notes, roue chromatique et pipette, concentration et présentation (ordre d'Échap),
images déposées → note (une page par image), édition du texte dans le canevas (frappe,
navigation, composition IME, double clic → mot, ⌘B, ⌘C, Échap ; Markdown, menu « / », lien ⌘K,
collage HTML ; recherche sur plusieurs zones, remplacer, tout remplacer en une étape ; tableau :
Tab, lignes, colonnes ; formule ; corps sans pages ; même chemin par `apply`), recherche
(extraits surlignés sur le texte d'origine, préfixe, filtre, indexation au repos des notes sans
document, persistance au repos puis rechargement, purge ; index suivi des ops de l'éditeur ;
⌘F avec accents ignorés et plages en caractères, options exactes, remplacement), synchronisation
(désactivée sans serveur, réglage persisté, faux transport : `hello`, `welcome` → en ligne, note
rouverte, `note.revoked` → lecture seule appliquée à l'éditeur, coupure → hors ligne ; ops en
attente comptées), cartes d'étude (paquets, cartes, séance : Good en apprentissage revient,
Easy sort, révisions persistées et relues, suppression en une étape ; import CSV / saisie,
limite de 3 000 sans écriture, extension inconnue, export CSV), formats (Markdown échappé,
RTF, texte ; images en pages avec assets recopiés, pas d'import partiel, une étape par image ;
archive exportée puis restaurée, ignorée ou copiée), audio (micro synthétique : enregistrer,
réservations pendant la capture, trait horodaté au poser avec sa durée, arrêt → asset dans le
stockage et op sans entrée d'annulation, relu depuis le stockage ; toucher une entité ou un point
→ saut et lecture ; relecture : entité future atténuée puis normale ; ±10 s, glisser, vitesse,
voix, égaliseur, pause ; export WAV ; renommer, scinder, réordonner, fusionner, rogner, supprimer,
annuler la suppression ; une seule capture dans l'app, pilule « autre note », arrêt depuis une
autre note → enregistrement écrit dans sa note fermée ; flux interrompu récupéré au démarrage par
`AppCore` ; refus de supprimer la note qui enregistre), et le tout par `AppCore::dispatch`.
Vérifier aussi la
cible Web :
`cargo check -p nb-app --target wasm32-unknown-unknown`.

## Limites connues

* Sélection : déplacement seulement (pas encore de poignées de redimensionnement / rotation
  branchées, bien que `nb-ink::select` les fournisse).
* Texte : le corps (`BODY_TEXT`) ne s'édite qu'en disposition sans pages (en disposition paginée
  il n'est ni dessiné ni édité) ; pas de poignées de redimensionnement des zones ni des colonnes
  de tableau (la largeur suit le modèle) ; curseur fixe (pas de clignotement) ; le menu « : »
  (émojis) n'a que la petite table intégrée de `nb-text` ; une formule se modifie par son
  popover (outil Texte sur la formule), pas en ligne.
* Recherche : le texte des PDF et l'écriture reconnue ne sont pas encore indexés ; les
  transcriptions le sont (fonction `transcribe`) ; ⌘F ne surligne que le texte tapé (les passages
  audio sont listés par `TranscriptHits`).
* Audio : la relecture atténue l'encre et les formes, pas les images ni le texte ; une correction
  d'estimation arrivée après la levée est ignorée ; la capture du son système (réunions) attend
  la phase 5 (`nb-audio`) ; l'export M4A contient de l'Opus (pas d'AAC).
* Synchronisation : pas de serveur ni de TLS (`ws://` seulement) ; le rattrapage REST
  (`CatchUpViaRest`) et l'intégration des deltas de bibliothèque attendent le client HTTP du
  serveur (phase 3) ; le réplica attribué par le serveur n'est pas encore adopté comme site local.
* Images de pages par `nb-render` : papier toujours dessiné (`paper: false` ignoré) ; natif
  seulement (relecture bloquante) — sur le Web, `image_export` (rendu du PDF) ou
  `begin_thumbnail` + `try_take`.
* Fonctions : `math` (formules par Typst, ≈ 26 Mo de wasm) est séparée de `text` ; la coquille de
  bureau l'active, le Web peut maintenant prendre `text` sans `math` ; la coquille iOS doit
  ajouter `math` si elle veut les formules (sinon la source LaTeX est affichée en texte).
* Blocs image : dessinés sous l'encre (l'ordre Z ne fait pas passer une image devant un trait) ;
  coller ne recopie pas les zones de texte (leur contenu vit à part) ; les groupes ne sont pas
  recopiés par copier-coller.
* Connecteurs, autocollants, enregistrement audio : phase 2.
* Estimations iOS : une correction reçue après la levée du stylet n'est pas appliquée.
