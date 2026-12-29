# Dowze Note Web — coquille DOM en Rust autour du canevas wasm

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Application Web et PWA de Dowze Note, conforme à `docs/adr/ADR-001-interface.md` (option « B-Web ») :
l'interface (bibliothèque, éditeur, menus, réglages) est du **DOM accessible écrit en Rust avec
Dioxus web** ; la page est un `<canvas>` dessiné par **nb-render** (WebGPU, repli WebGL2) ; toute la
logique des écrans vient de **nb-app**. Pas de Slint, pas d'encre en SVG. Le design est celui de
l'app de bureau (`apps/dowze-note-desktop`, captures de `spikes/s1-ui/captures/`) : papier chaud,
sarcelle `#1d8582`, icônes Lucide.

```text
apps/dowze-note-web/
  Cargo.toml              espace de travail autonome (ni la racine, ni engine/)
  build.sh                cargo + wasm-bindgen (+ wasm-opt s'il est installé) → dist/
  crates/dowze-note-export     module d'export PDF chargé à la demande (pkg-export/ : krilla et sa
                          police hors du module principal)
  crates/dowze-note-pdf-worker module du Web Worker PDF (pkg-pdf/ : nb-pdf seul) : tuiles, géométrie
                          des pages à importer, aperçus des modèles
  crates/dowze-note-audio-worker module du Web Worker d'encodage audio (pkg-audio/ : session nb-audio)
  crates/dowze-note-recognize-worker module du Web Worker de reconnaissance (pkg-recognize/ : rten,
                          PP-OCRv5, Pix2Text MFR sur option), chargé à la demande
  crates/dowze-note-services   module des services chargé à la demande (pkg-services/ : calendrier
                          nb-calendar + fuseaux chrono-tz, Learn / chat nb_app::learn)
  crates/dowze-note-views      vues et commandes de Learn échangées en JSON avec pkg-services
  patches/two-face        two-face réduit : grammaires de coloration chargées après le démarrage
  src/
    lib.rs      démarrage : stockage, contrôleurs, clavier, glisser-déposer, Dioxus
    core.rs     état de l'onglet (LibraryController, EditorController, UiState, PDF) et actions
    persist.rs  IndexedDB (nb-store IdbStore) → nb_app::store::Server (LocalServer), écriture
                différée (take_changes), stockage persistant, multi-onglets
    canvas.rs   CanvasView de nb-app sur <canvas id="ink"> : PointerEvent fusionnés/prédits (+ roulis),
                blocs image (set_asset_source), vignettes non bloquantes (begin_thumbnail +
                Readback::try_take), mesures, rejeu
    pdfworker.rs fonds PDF : fournisseur nb-render dont les tuiles sont rendues dans le Web Worker
                (web/pdf-worker.mjs) ; annulation des demandes périmées en fin d'image
    text.rs     pont IME (textarea caché) vers la session de texte de nb-app (EditCommand::Text*) ;
                texte, curseur, sélection dessinés par le canevas (CanvasView.text)
    engines.rs  recherche (index nb-search tenu par les ops) et synchronisation (nb-sync,
                WebSocket du navigateur), horloge 150 ms
    audio.rs    nb-audio via AudioController : lecture WebAudio, relecture synchronisée ; barre audio
    capture.rs  capture hors du fil principal : contexte et worklet préparés à l'ouverture de
                l'éditeur, PCM du worklet vers le Web Worker d'encodage, prises écrites dans
                IndexedDB chaque seconde et récupérées au démarrage
    account.rs  compte : connexion par lien e-mail (PKCE), appareil, synchronisation
    net.rs      exécuteur HTTP commun des services (synchronisation, calendrier, abonnement)
    services.rs chargement de pkg-services, magasin de la page servi au module (postcard)
    transcribe.rs transcription par le serveur (§14), panneau et recherche dans les transcriptions
    live.rs     transcription en direct (§14.2, WebSocket) : morceaux Ogg toutes les 3 s, sous-titres
    locale.rs   langue (navigateur ou réglage) et catalogues Fluent chargés à l'exécution
    fonts.rs    paquets de polices chargés à l'exécution (latin au démarrage, le reste à la demande)
    recognize.rs reconnaissance (worker rten, cache de lignes, OCR, LaTeX par le serveur), graphes
    learn.rs    panneau Learn / chat (vues de pkg-services, insertion dans la note)
    calendar.rs « À venir », calendrier, carte de rappel (vues de pkg-services)
    billing.rs  abonnement : droits, portes, incitation, Stripe Checkout et portail
    pdfimport.rs import PDF et modèles sans moteur de rendu dans le module principal
    present.rs  présentation (Window Management API, sinon window.open ; captureStream du canevas)
    hooks.rs    crochets de test window.dowzeNote.* (état, étude, archive, synchronisation)
    io.rs       import (PDF, images, .ntb, .note), export PDF / PNG / JPEG (module à la demande),
                .ntb, Markdown / RTF / TXT, archive de la bibliothèque, impression, mise à jour
    keys.rs     raccourcis clavier
    ui/         composants Dioxus : bibliothèque, éditeur (onglets, vue partagée, concentration),
                boîte à outils, popovers, pages, modales, réglages, recherche dans la note et
                liens (find.rs), sélecteur, modèles, autocollants (extras.rs), étude (study.rs)
  web/          index.html, boot.mjs, sw.mjs, manifest.webmanifest, style.css, icons/,
                recognize-worker.mjs, billing/{success,cancel}/ (retours de Stripe Checkout)
  captures/     captures d'écran de la vérification
```

## Construire et lancer

Prérequis : Rust stable avec la cible `wasm32-unknown-unknown`, `wasm-bindgen-cli` **0.2.130** (même
version que la crate `wasm-bindgen`), et facultativement `wasm-opt` (binaryen). Aucun outil
JavaScript : pas d'esbuild, pas de npm (voir `docs/BUILD.md`, remarque macOS).

```sh
cd apps/dowze-note-web
./build.sh                       # profil wasm-release (LTO, opt-level s) → dist/ (+ pkg-export,
                                 # pkg-pdf, pkg-audio, syntaxes.bin)
PROFILE=dev ./build.sh           # construction rapide pour le développement
cd dist && python3 -m http.server 8093   # http://localhost:8093/
```

`CARGO_TARGET_DIR` vaut `apps/dowze-note-web/target` par défaut. La construction écrit la version
(`date-empreinte du wasm`) dans `index.html`, `boot.mjs` et `sw.mjs` et la liste des fichiers que le
service worker met en cache.

Paramètres d'URL : `?webgl` force le repli WebGL2 (contexte `desynchronized`).

## Ce qui est fait, par écran (`docs/specs/ecrans/`)

| Écran | État |
|---|---|
| 01 Connexion / onboarding | Écran de bienvenue au premier lancement, mode local sans compte ; connexion par lien e-mail (Réglages › Compte) : `POST /v1/auth/magic-link` avec PKCE, retour du lien sur l'app (`?code&state`), échange du code, appareil enregistré, synchronisation activée, notes du compte ajoutées à la bibliothèque, déconnexion |
| 04 Bibliothèque | Barre latérale (Toutes, Récentes, Favorites, Non classées, Supprimées récemment), arbre de dossiers / sujets / séparateurs repliable, recherche par titre avec recherches récentes (5), grille ou liste, tri (création, modification, nom), sélection multiple et barre de sélection, glisser une note sur un dossier ou « Non classées », glisser un dossier (avant / dedans / après), vignettes réelles des notes, états vides |
| 05 Menu d'une note | Ouvrir, Renommer, Dupliquer, Favori, Déplacer…, Exporter PDF / .ntb, Supprimer (corbeille + « Annuler » dans le toast) ; clic droit ou ⋯ |
| 06 Menu d'un dossier | Nouveau sous-dossier (6 niveaux au plus), Nouvelle note ici, Renommer en place, Modifier (couleur, émoji), Importer ici, Supprimer (notes → corbeille) |
| 08 Nouvelle note | Note, tableau blanc, note avec choix du papier (vierge, lignes, carreaux, points ; Lettre, A4, Légal, A5) |
| 10 Éditeur | Barre (retour, bibliothèque à côté, titre éditable, disposition Paginée / Sans pages avec confirmation, pages, insérer, recherche ⌘F, vue partagée, concentration, présentation, statut de synchronisation, options), canevas nb-render, navigateur de pages, barre de zoom (crans 10–500 %), bandeau « hors des pages », lecture seule |
| 39 Multi-notes | Onglets des notes ouvertes, sélecteur ⌘K (⏎ ouvrir, ⌥⏎ ouvrir à droite), vue partagée (deux canevas nb-app dans un seul `<canvas>` : panneau de droite rendu hors écran puis recopié), bouton « Échanger », panneau actif au toucher ; mode concentration (barres masquées, Échap) ; présentation sur un autre écran (Window Management API, sinon fenêtre `window.open`), recopie du canevas par `captureStream` |
| 09 Modèles | Catalogue de nb-app (aperçus rendus par nb-pdf, portrait / paysage), nouvelle page modèle ou nouvelle note |
| 11 Boîte à outils | Outils de nb-app (stylo, crayon, surligneur, gomme, texte, sélection, formes, insérer, micro, main, loupe, ruban, règle, laser, plume), annuler/rétablir, raccourcis lettres et ⌘1…⌘9, personnalisation (ordre, copies, masquer, position haut / bas) |
| 12 Stylo / surligneur | Couleurs récentes (7), palette compacte (16) et étendue (14 × 5), HEX, pipette (API EyeDropper du navigateur, sinon pixel du canevas au prochain appui), épaisseur 14 crans, style (pression, fixe, tirets, points), stabilisation, plateau de styles (8) |
| 13 Gomme | Trait entier / partielle, 12 tailles |
| 14 Sélection | Lasso ou rectangle, déplacer ; barre `EditCommand` : couper, copier, coller, dupliquer, supprimer, grouper / dégrouper, plans (premier, avancer, reculer, arrière), verrouiller (clic droit sur la page : déverrouiller), épaisseur, couleur, enregistrer comme autocollant ; image seule : rogner (8 poignées sur le canevas, Terminer / Réinitialiser / Annuler), pivoter, miroirs, convertir en encre (vectorisation de nb-app) |
| 15 Formes | 8 formes, remplissage ; formes parfaites « tracer puis maintenir » |
| 16 Texte | Session de texte de nb-app : zones, cellules de tableau, corps des notes sans pages ; IME (composition), presse-papiers (HTML), Markdown, menus « / » et « : » ; barre : gras, italique, souligné, barré, listes, cases, tailles, couleurs, lien (⌘K : popover adresse / texte, ⌘ + clic ouvre), opérations de tableau ; recherche et remplacement dans la note (⌘F, casse, mot entier, occurrences surlignées) ; tableaux (menu Insérer) |
| 17 Autocollants | Sélection enregistrée comme autocollant (vignette rendue hors écran), insertion depuis le menu Insérer |
| 19 Options | Exporter PDF / .ntb / Markdown / RTF / TXT / pages en PNG ou JPEG, imprimer, papier, page modèle, cartes d'étude, personnaliser, dupliquer, supprimer, réglages |
| 24 / 25 / 28 Learn et chat | Panneau Learn (onglets Synthèse, Quiz, Fiches, Chat) : tâches en flux, insertion en une étape d'annulation, séance de quiz, fiches arrivant par la synchronisation, chat sur la note ou toute la bibliothèque avec fils, outils soumis à accord, annulation, nouvel essai ; badge d'usage de l'IA |
| 27 Transcription | Bouton « Transcrire » par enregistrement, transcription par le serveur, segments horodatés (segment en cours surligné pendant la lecture), langue, copie, recherche dans les transcriptions → lecture à l'instant ; transcriptions indexées dans la recherche de la bibliothèque |
| 37 Graphiques | Insérer → Graphique… (une ou deux fonctions, bornes, quadrillage, points remarquables, π), « Modifier le graphique », Convertir → Graphique |
| Convertir (sélection d'encre) | Texte (PP-OCRv5 dans un worker), formule LaTeX (serveur, ou Pix2Text local sur option), graphique ; modèles téléchargés une fois (Réglages › Écriture et dessin) ; OCR des pages PDF numérisées et des images importées |
| 43 / 52 Abonnement | Carte « Abonnement » (offre, échéance, jauges, offres, code, portail), incitations aux portes (limite de notes, chat, Learn, refus du serveur), Stripe Checkout et retour sur l'app |
| 49 / 50 Calendrier | « À venir » en tête de la bibliothèque, calendrier jour par jour, sources (Google, Outlook, ICS), événement manuel, import de syllabus, cours (export ICS), « Prendre des notes » / « Enregistrer » / « Rejoindre », carte de rappel et notification système |
| 21 Export | PDF et images de pages (module à la demande : nb-pdf / krilla, texte nb-text), `.ntb` (nb-ntb), texte Markdown / RTF / TXT (`EditCommand::ExportText`) ; archive de toute la bibliothèque (zip) et restauration (Réglages › Compte) ; téléchargements par `Blob` |
| 23 Pages | Liste des pages avec vignettes réelles (`ThumbnailArea::Page`), aller, signet, pivoter, insérer après, dupliquer, supprimer, réordonner (glisser ou Alt + flèches), papier — toutes par `EditCommand` |
| 26 Audio | nb-audio par `AudioController` : enregistrer (⌘R ; micro `getUserMedia` → AudioWorklet → Web Worker d'encodage Opus Ogg, rien dans le fil principal), pause, arrêt, vumètre ; prise écrite dans IndexedDB chaque seconde et récupérée au démarrage si l'onglet a été fermé ; lecture WebAudio (Espace, ±10 s, frise, vitesses, liste : lire, renommer, exporter Ogg / WAV, supprimer) ; relecture synchronisée : l'encre écrite après la position est atténuée ou masquée |
| 28 Recherche | Index nb-search tenu à jour par les ops, recherche au repos ; extraits surlignés (texte, écriture, PDF…) sur les cartes de la bibliothèque ; ouvrir une note depuis la recherche ouvre ⌘F sur la requête |
| 33 Étude | Panneau des cartes d'étude : paquets, cartes (ajouter, suspendre, supprimer), séance de révision (afficher la réponse, 4 notes avec échéances), import TXT / CSV / Anki `.apkg` (limite du plan gratuit), export CSV |
| 41 Réglages | Compte (mode local, stockage, archive de la bibliothèque), apparence, éditeur, écriture, bibliothèque, **synchronisation** (adresse du serveur, jeton, statut, ops en attente, pairs ; désactivée par défaut), supprimées récemment, à propos |
| 54 Erreurs | Modale d'erreur, bandeau d'écriture impossible avec « Réessayer », canevas indisponible (pas de GPU), onglet en lecture seule, hors ligne, mise à jour disponible |

Accessibilité : rôles ARIA (`tree`, `toolbar`, `menu`, `dialog`, `radiogroup`, `switch`…), libellés
sur tous les boutons d'icône, navigation au clavier (flèches dans la boîte à outils, les menus et
le gestionnaire de pages ; Échap ; focus piégé dans les modales et rendu à la fermeture), canevas
annoncé comme application.

## Accessibilité (WCAG 2.2 AA)

- **Structure** : repères (`nav` Bibliothèque, `main` liste ou éditeur, `search`, onglets des notes
  ouvertes en `nav`), lien « Aller au contenu » en tête, titres de fenêtres reliés
  (`aria-labelledby`), barres d'outils à flèches (`roving_keys`), états `aria-pressed` /
  `aria-checked` / `aria-current` / `aria-selected`, listes et arbres valides (plus d'élément
  interactif imbriqué ni de rôle orphelin).
- **Fenêtres** (`a11y.rs`) : toutes piègent Tab / ⇧Tab et se ferment à Échap (réglages, fenêtres
  de la bibliothèque, calendrier, incitation, graphique, raccourcis) ; `a11y::track_layer` retient
  l'élément qui avait le focus à l'ouverture d'une fenêtre ou d'un menu et le lui rend à la
  fermeture (sinon canevas ou liste).
- **Annonces** : régions `#sr-polite` / `#sr-assertive` d'`index.html` ; toasts et opérations en
  cours (`role=status`), statut de synchronisation et erreurs, début / pause / fin
  d'enregistrement, sous-titres de la transcription en direct (`role=log`), états de la
  transcription et de la reconnaissance.
- **Canevas** : `role=application` avec un résumé (`aria-describedby`) ; **plan de la note**
  juste après dans l'ordre de tabulation, caché tant qu'aucun de ses éléments n'a le focus puis
  affiché en panneau : texte du corps et des blocs dans l'ordre de lecture (page par page, haut en
  bas), nombre de traits et écriture reconnue par l'index de reconnaissance quand elle existe,
  objets nommés (bloc de texte, image, forme, formule, tableau, enregistrement) qu'on
  sélectionne au clavier (barre de sélection ensuite), « Modifier » un bloc de texte, « Ajouter un
  bloc de texte » sur une page (alternative au pointeur). Plan recalculé au plus une fois par
  seconde pendant l'écriture.
- **Clavier** : anneau de focus visible partout (2 px + halo, 3 px sur le canevas), ordre de
  tabulation suivant l'écran, fenêtre **Raccourcis clavier** (`?`, `⌘/`, bouton clavier de la
  barre latérale) ; les raccourcis à une lettre (outils) ne réagissent que lorsque le canevas a
  le focus (2.1.4) ; le pont IME est hors de l'ordre de tabulation ; la barre latérale repliée
  (écran étroit) est retirée de l'ordre de tabulation.
- **Contrastes** : jetons revus (sarcelle `#136966` en clair, `#4fc2ba` en sombre ; texte
  secondaire, danger, `--border-strong` pour les champs ≥ 3:1) ; tous les couples texte / fond
  ≥ 4,5:1 dans les deux thèmes (axe, `color-contrast`). `prefers-contrast: more` renforce
  bordures et texte secondaire ; `forced-colors` (contraste élevé de Windows) : icônes en
  `CanvasText` / `ButtonText`, états par contour `Highlight`, bordures visibles ;
  `prefers-reduced-motion` coupe animations, transitions et défilement animé.
- **Taille du texte** : `html { font-size: 87.5% }` et tailles en `rem` (suivent la taille de
  police du navigateur et du système) ; contrôles en `min-height` ; fenêtres, grille des notes et
  navigation des réglages dimensionnées en `rem` ; vérifié au zoom 200 % (640 px CSS) et avec une
  police par défaut doublée, sans défilement horizontal ni texte coupé (`a11y-zoom.mjs`). Les
  icônes gardent leur taille en pixels (elles suivent le zoom, pas la taille de police).
- **Non vérifié** : VoiceOver réel (voir docs/BUILD.md), NVDA / JAWS, lecture de l'écriture non
  reconnue (le plan dit seulement le nombre de traits), dessin au clavier (exception 2.1.1 :
  le tracé dépend du chemin).

## Persistance et onglets

- **nb-store** : `IdbStore::open` charge la base IndexedDB `dowze-note` dans un `MemStore` ; chaque
  écriture marque des lignes, écrites ensuite dans **une transaction IndexedDB par lot** (journal
  d'écriture anticipée des ops, comme `IdbStore::flush`) ; écriture aussi au masquage de l'onglet.
  `navigator.storage.persist()` est demandé au démarrage.
- **Un seul écrivain** : verrou Web Locks `dowze-note-writer`. Le premier onglet écrit ; les suivants sont
  en lecture (bandeau, édition désactivée) et relisent IndexedDB quand l'écrivain annonce une écriture
  (BroadcastChannel `dowze-note`). « Utiliser ici » : l'écrivain écrit ce qui reste, rend le verrou et
  passe en lecture. Un SharedWorker hôte du stockage n'a pas été retenu : `Store` (nb-store) et les
  traits de nb-app sont synchrones, un SharedWorker ne répond que par messages.

## PWA

`manifest.webmanifest` (installable, icônes 192/512 + masquable, gestion des fichiers .pdf/.ntb/.note),
`sw.mjs` : cache versionné par construction, ressources en cache d'abord, navigation en réseau
d'abord avec repli sur le cache, nouvelle version en attente jusqu'au clic sur « Mettre à jour »
(message `SKIP_WAITING`, rechargement). Toutes les URL sont relatives : le site fonctionne sous un
sous-chemin (GitHub Pages).

## Langues (nb-i18n, catalogues à l'exécution)

Toutes les chaînes de la coquille sont des clés `web-<module>-…` du catalogue `shell` de nb-i18n
(`engine/crates/nb-i18n/locales/shell/{fr,en}.ftl`, bloc « Coquille Web ») lues par
`util::t(clé)` / `util::tf(clé, args)` ; restent en dur les noms techniques (libellés wgpu, nom
d'appareil, messages des bancs et de `window.dowzeNote`). nb-app a la fonctionnalité
`i18n-runtime` : aucun catalogue dans le wasm. `locale.rs` : `set_locale(langue)`, puis pour
chaque `(langue, espace)` de `needed_catalogs` `i18n/<espace>/<langue>.ftl?v=<empreinte>`
(empreintes de `i18n/manifest.json`, écrits par `engine/crates/nb-i18n/tools/export-catalogs.sh`
dans `build.sh`) → `add_catalog` ; l'interface est montée après (écran de démarrage jusque-là).
Langue : celle du navigateur, ou le réglage Apparence → Langue (`localStorage["dowzeNote.locale"]`,
la page se recharge). `<html lang dir>` suit (`rtl` pour l'arabe et l'hébreu). Le service worker
précache fr et en ; la page lui envoie les fichiers de la langue courante (`CACHE_LOCALE`), qu'il
garde et reprend à l'installation de la version suivante : démarrage hors ligne dans la langue de
l'utilisateur. Les 21 autres langues retombent sur l'anglais pour les clés `web-` jusqu'à leur
traduction. Les modules à la demande (`pkg-services`, `pkg-export`) ont aussi `i18n-runtime` : la
page leur donne les catalogues déjà chargés (`loaded_catalogs` / `catalog_text`, sans second
téléchargement) par `svc_add_catalog` puis `svc_set_locale`, et `add_catalog` / `set_locale` avant
le premier export. Les messages avec un compte passent un nombre (`util::tn`, `Arg::from(n)`) et
leurs catalogues ont un sélecteur `{ $n -> [one] … *[other] … }` (« 1 note », « 2 notes »).
Les titres des collections de la barre latérale viennent de `Collection::title()`
(nb-app). Banc : `bench/i18n.mjs`.

## Polices (nb-text sans `embedded-fonts`)

Le module ne contient que le repli minimal de nb-text (Inter instancié, ASCII + Latin-1, 16 Ko
gzip, mêmes chasses qu'Inter). `fonts.rs` : paquet `latin` (2 fichiers, 244 Ko gzip, précaché)
chargé dès le démarrage sans retarder le montage ; à l'ouverture d'une note puis toutes les 2 s
si son journal a changé, `missing_packs_for_note` (`mono`, `extended`, `hebrew`, `arabic`,
`math`) ; une image est demandée après chaque `register_pack` (`CanvasView::sync` refait texte,
étiquettes et tuiles). Fichiers copiés par `build.sh` dans `dist/fonts/` (chemins du manifeste
`nb_app::fonts::manifest()`), mis en cache par le service worker au premier usage. **CJK et
émojis : aucune police livrée** (`external_scripts_for_note` est seulement journalisé) ; ces
caractères restent invisibles. L'export (`pkg-export`) garde `embedded-fonts` : module à la
demande, polices incluses, `fonts_ready()` toujours vrai. `dowzeNote.fontsState()` pour les bancs.

## Crochets de test (`window.dowzeNote`)

| Crochet | Rôle |
|---|---|
| `dowzeNote.replay(n, stylet)` | rejeu de `n` mots cursifs (stylet simulé 240 Hz, échantillons prédits) dans la même file que les vrais `PointerEvent` |
| `dowzeNote.stats()` / `dowzeNote.resetStats()` | latence entrée → présentation, attente en file, CPU par image, écart entre images |
| `dowzeNote.importBytes(nom, Uint8Array[, "note"])` | import sans sélecteur de fichiers |
| `dowzeNote.exportTest("pdf" \| "ntb" \| "md" \| "rtf" \| "txt" \| "png" \| "jpeg")` | export sans téléchargement (taille, durée) |
| `dowzeNote.textDebug()`, `dowzeNote.textInsert(t)`, `dowzeNote.textKey(k, ⌘)` | état et commandes du texte |
| `dowzeNote.state()` | état de l'éditeur (pages, sélection, rognage et poignées, onglets, vue partagée, modes) |
| `dowzeNote.studyImport(nom, octets)` | import de cartes d'étude sans sélecteur |
| `dowzeNote.libraryExport()` / `dowzeNote.libraryRestore(octets)` | archive de la bibliothèque |
| `dowzeNote.configureSync(url, jeton)` / `dowzeNote.syncState()` | synchronisation (banc de convergence) |
| `dowzeNote.audio("record" \| "stop" \| "play" \| "hide" \| "dim" \| "seek0")`, `dowzeNote.audioState()` | audio |
| `dowzeNote.openNote(id)`, `dowzeNote.setting(clé)`, `dowzeNote.armPick()` | ouvrir une note par identifiant, lire un réglage, pipette sans l'API EyeDropper |
| `dowzeNote.wasmMemory()` | mémoire linéaire du wasm |
| `dowzeNote.fontsState()` | paquets de polices enregistrés, écritures sans police |
| `dowzeNote.a11yOpen(nom)`, `dowzeNote.a11yHelp()` | ouvre une fenêtre ou un panneau par son nom (banc d'accessibilité : `settings-<section>`, `rename`, `move`, `delete`, `empty-trash`, `customise`, `paper`, `error`, `switcher`, `templates`, `find`, `study`, `learn`, `calendar`, `graph`, `help`, `pages`, `open-first`, `theme-dark` / `theme-light`, `close`) |

Bancs (`bench/`, Node ≥ 22, Chromium sans tête lancé avec `--remote-debugging-port=9333`,
`--enable-unsafe-webgpu` et, pour l'audio, `--use-fake-device-for-media-stream
--use-fake-ui-for-media-stream --autoplay-policy=no-user-gesture-required`) : `bench.mjs` (temps
jusqu'à l'interactivité, PDF de 200 pages, latence, hors ligne, mise à jour), `lat.mjs` /
`lat2.mjs` (latence, aussi pendant l'enregistrement et en vue partagée), `tti.mjs`, `p2.mjs`
(fonctions de la phase 2), `p3.mjs` (début d'enregistrement, reprise d'une prise interrompue,
premières touches après la création d'une zone de texte, `.apkg`, pipette ; avec
`ONLY_LOGIN=1 SLOG=<journal du serveur>` : connexion par lien e-mail et synchronisation entre
deux navigateurs, second Chromium sur le port 9334), `sync.mjs`, `i18n.mjs` (langues, hors
ligne), `a11y.mjs` (axe-core sur tous les écrans, clair et sombre ; clavier, focus, arbre
d'accessibilité, plan de la note ; `AXE=<axe.min.js>` ou `npm install --prefix bench
axe-core@4.10.3`), `a11y-zoom.mjs` (zoom 200 %, police du système ×2, couleurs forcées,
contraste renforcé, mouvement réduit ; textes coupés, défilement horizontal, captures dans
`SHOTS`). Données : `bench/gen/`
(`mkpdf.py`, `mkapkg.py`).

## Mesures

Voir la section « Mesures » de `docs/BUILD.md` (taille du wasm, temps jusqu'à l'interactivité,
latence, mémoire avec un PDF de 200 pages).

## Dépendance à nb-app

La coquille dépend directement de `nb-app` avec les fonctions `canvas`, `pdf`, **`text`** (nb-text
sans les maths Typst), `transcribe` (sans moteur sur wasm : vue, persistance, recherche),
`recognize` (cœur : segmentation, rendu des lignes, index ; moteurs dans le worker), `plot`,
`billing`, `learn` (insertion dans la note ; le service tourne dans `pkg-services`) et **`audio`**
(fonction `audio` de la coquille, par défaut). `pkg-services` dépend de nb-app avec `calendar` et
`learn`. Toute l'édition passe par `EditorController::apply_with(EditCommand, …)` ; la coquille ne
garde que le DOM, les entrées de la plateforme et les services du navigateur (WebSocket, fetch,
getUserMedia, WebAudio, fenêtres, Notification). Stockage : `nb_app::store::Server` / `Client`
(`LocalServer` en wasm). Langue : `nb_app::i18n::set_locale` au démarrage (français par défaut
tant que les textes de la coquille ne sont pas tous des clés du catalogue « shell » ;
`localStorage["dowzeNote.locale"] = "auto"` suit le navigateur) ; compte, connexion, assets en cours
de téléchargement et copie serveur utilisent déjà les clés `auth-*`, `account-*`, `editor-*`,
`library-*`.

## Vue partagée, présentation

- Un seul `<canvas>` : le panneau de gauche est rendu directement dans la surface
  (`Renderer::render_view` avec une fenêtre d'affichage), celui de droite par son propre
  `CanvasView` dans une texture hors écran, recopiée dans la surface (une passe de plus, en vue
  partagée seulement). `Session` du panneau actif = `core.session`, l'autre = `core.other` ;
  toucher l'autre panneau l'active ; « Échanger » échange aussi les canevas.
- Présentation : `window.getScreenDetails()` (permission « gestion des fenêtres ») choisit un
  écran autre que celui de Dowze Note et y place la fenêtre ; sans l'API, fenêtre `window.open`
  ordinaire. La fenêtre affiche `canvas.captureStream()` recadré sur le panneau présenté ; Échap
  ou la fermeture de la fenêtre arrête.

## Synchronisation

Désactivée par défaut (`dowzeNote.sync.url` vide). La connexion au compte (lien e-mail, voir
`src/account.rs`) l'active d'elle-même : l'appareil est enregistré (`POST /v1/devices`) et devient
l'appareil de la synchronisation, le jeton d'accès est actualisé quand il expire. Le service
(`nb_app::sync::SyncService`) ne tourne que dans l'onglet écrivain ; transport
`nb_sync::web::WebSocketTransport` ; le lien de connexion ouvert dans un nouvel onglet en fait
l'onglet écrivain.

- **Bibliothèque** synchronisée par nb-app : relecture complète (`GET /v1/library`) et deltas,
  espace privé local renommé sur celui du serveur, espaces « Partagées avec moi » (collection
  `shared` du modèle de vue, affichée quand elle contient des notes). Les changements locaux
  (création, renommage, dossiers, corbeille…) deviennent des mutations : à chaque passage de
  l'horloge (150 ms), si l'interface a changé, la bibliothèque est comparée à la référence
  précédente (`library_changed_locally`, comme `AppCore` autour des commandes de bibliothèque),
  puis la référence est reprise après chaque application de changements du serveur.
- **File HTTP de la synchronisation** (`SyncService::take_requests` : bibliothèque, rattrapage
  de journal, envoi d'assets en morceaux avec reprise, téléchargement `Range`) exécutée par
  l'exécuteur commun `net::execute` (aussi utilisé par le calendrier et l'abonnement), réponses
  par `http_response`.
- **Assets absents** (`missing_assets`) : espaces réservés à leur place sur la page (image, page
  PDF) et pastille « pièces jointes en cours de téléchargement » ; à l'arrivée
  (`NoteEvent::AssetArrived`) les fonds et textures sont reconstruits.
- **Dupliquer** une note connue du serveur : copie côté serveur (`duplicate_on_server`), la
  copie arrive par la bibliothèque ; sinon copie locale.
- Site d'une session : réplica attribué s'il est connu, sinon site provisoire (`nb-sync`).

Réglages › Synchronisation : adresse et jeton à la main (avancé), statut, ops en attente, pairs.

## Services du serveur (transcription, reconnaissance, Learn, calendrier, abonnement)

| Fonction | Où | Notes |
|---|---|---|
| Transcription | module principal (`transcribe.rs`, `TranscribeController::without_engine`) | serveur §14 : asset audio (`/v1/assets/prepare` + `PUT`), `POST /v1/transcriptions`, suivi ; `insert_transcript` (persistance, recherche) ; panneau Audio : segments, segment en cours surligné, recherche → lecture à l'instant (`SeekTo`) |
| Transcription en direct | module principal (`live.rs`) | §14.2 WebSocket `/v1/live-transcription` (porte `LiveTranscription`) : bouton « En direct » de la barre d'enregistrement (`localStorage["dowzeNote.live"]`) ; message `start` (jeton, note, prise, `ogg-opus`, langue), puis toutes les 3 s une trame binaire `[index u32][début ms i64][en-têtes Ogg + pages depuis le dernier envoi]` lue dans la prise en cours ; `partial` (italique) et `final` dans un sous-titre au-dessus de la barre ; à l'arrêt, dernier morceau + `finish`, et la transcription `finished` est rattachée à l'enregistrement (`attach_latest`) |
| Reconnaissance | page + **worker à la demande** (`pkg-recognize`, rten + PP-OCRv5) | reconnaisseur `latin`, ou `eslav` chargé seulement quand la langue d'écriture est en cyrillique (russe, ukrainien… ; réglage ou `dowzeNote.recognizeLanguage`) ; écriture → texte (lignes rendues dans la page, lues dans le worker, cache puis conversion nb-app en une étape d'annulation), recherche dans l'écriture au repos, OCR des pages PDF sans texte et des images → recherche ; modèles (≈ 21 Mo) dans la Cache API |
| LaTeX | serveur `POST /v1/handwriting/recognize` (`mode: "math"`, §15) ; sur option Pix2Text MFR local (≈ 120 Mo) dans le même worker | |
| Graphiques | module principal (`nb-plot`, rendu du canevas) | Insérer → Graphique…, « Modifier le graphique » (sélection), Convertir → Graphique |
| Learn et chat | **module à la demande** `pkg-services` | synthèse / points clés / actions / « Compléter mes notes » (insertion en une étape d'annulation dans la page), quiz, fiches, chat en flux SSE avec outils soumis à accord |
| Calendrier | **module à la demande** `pkg-services` (nb-calendar, fuseaux chrono-tz) | « À venir », jour par jour, Google / Outlook par redirection OAuth (`return_to` = `<app>?calendar=connected`), ICS, événements manuels, syllabus, carte de rappel + notification système ; la bibliothèque de la page est servie au module par un magasin mandataire synchrone (`services.rs`) |
| Abonnement | module principal (`billing.rs`) | droits, portes (création de notes, chat, Learn), incitation, Stripe Checkout, retour sur `<app>/billing/success`, portail |

**Retour de Stripe** : le serveur renvoie vers `DOWZE_NOTE_BILLING_RETURN_URL` + `/success?session_id=…`
(ou `/cancel`) ; régler `DOWZE_NOTE_BILLING_RETURN_URL=https://<app>/billing`. Les pages statiques
`billing/success/`, `billing/cancel/` et `billing/` de `dist/` renvoient vers l'app avec
`?billing=success|cancel|portal` (aucune règle de réécriture côté hébergeur). **Retour OAuth du
calendrier** : ajouter l'origine de l'app à `DOWZE_NOTE_OAUTH_REDIRECT_PREFIXES`.

**Modèles de reconnaissance** : `MODELS=<engine/models> ./build.sh` les copie dans `dist/models/`
(hors précache du service worker) ; sinon réglage `dowzeNote.web.models.url` vers un CDN. Le worker
les lit une fois et les garde dans la Cache API (`models-dowze-note-v1`, nom hors du préfixe
`dowze-note-` que le service worker purge).

Bancs : `bench/p4.mjs` (tout, dont transcription en direct, OCR cyrillique et polices, contre le serveur local et `bench/mock/providers.py` : Stripe et
Google Agenda factices), `bench/sync4.mjs` (deux navigateurs : image, page PDF, enregistrement).
Écriture synthétique : `bench/gen/inkgen` (police manuscrite du système, nb-recognize `synth`).

## Fonds PDF dans un Web Worker

`CanvasView.pdf` reste vide : la coquille pose son propre fournisseur (`src/pdfworker.rs`).

- Un worker module (`web/pdf-worker.mjs` + `pkg-pdf/`, nb-pdf/hayro seul) rend les tuiles de 512 px ;
  les octets de chaque PDF lui sont transférés **une fois** (ArrayBuffer), les pixels reviennent en
  buffers transférés (RGBA droit).
- nb-render demande l'aperçu 0,25 px/pt puis les tuiles au niveau de l'écran ; une demande absente
  part au worker (priorité : aperçu d'abord, puis la plus récente) et la réponse est `Pending`
  jusqu'à l'arrivée ; les zones sont composées puis données `Ready`.
- En fin d'image, les demandes qui ne sont plus voulues (pages quittées en défilant vite) sont
  retirées de la file du worker (`retain`), une tuile à la fois est rendue pour que l'annulation
  passe entre deux tuiles.
- Cache de 48 Mo **dans le worker** (`TileCache` de nb-pdf) ; côté page, seulement les tuiles reçues
  en attente de composition (16 Mo au plus). Le worker et son wasm sont précachés par le service
  worker.

## Taille du wasm

Analyse : `twiggy` sur une construction avec les noms de fonctions. Ce qui a grossi depuis la
phase 1 et ce qui est sorti du module principal :

- **Moteur de rendu PDF** (hayro / vello_cpu / fearless_simd, décodeurs JBIG2 et JPEG 2000, ≈ 3 Mo
  brut) : il était lié par `PdfService::new()` (import, modèles) et par le décodeur des anciennes
  notes iOS. L'import PDF et les modèles passent maintenant par le Web Worker PDF, qui lit la
  géométrie des pages (`page_infos`) et rend les aperçus ; le fil principal appelle les mêmes
  fonctions de nb-pdf que nb-app avec un document « géométrie seulement » (`src/pdfimport.rs`).
  L'import `.note` (décodeur du prototype) est dans le module à la demande.
- **Grammaires de coloration** (two-face, 0,96 Mo déjà compressés) : `patches/two-face` remplace le
  crate pour l'app seulement ; `syntaxes.bin` est chargé après le démarrage (précaché par le
  service worker) et donné à two-face avant toute mise en page de code dans la pratique (un bloc
  de code mis en page avant l'arrivée des grammaires reste sans couleur jusqu'au rechargement).
- **Encodeur Opus** de la capture : dans le Web Worker audio (`pkg-audio`, 0,2 Mo gzip).
- **Polices de nb-text** (3,4 Mo brut, ≈ 1,9 Mo gzip) : chargées à l'exécution (voir
  « Polices ») ; seul le repli de 16 Ko gzip reste.
- Restent dans le module principal : wgpu + naga (WebGPU et repli WebGL2), la mise en forme du texte (parley, skrifa,
  harfrust), symphonia (lecture audio, construit par le service nb-audio), serde_json, Dioxus.
  L'import d'études, les modèles, les autocollants, l'image → encre et les tableaux sont de petits
  morceaux de code atteints par le répartiteur `EditorController::apply_with` de nb-app : les
  sortir demanderait de ne plus passer par ce répartiteur ; ce n'était pas nécessaire pour passer
  sous 7 Mo gzip.
- **Module d'export** (`pkg-export/`, chargé à la demande) : PDF, images de pages, import `.note`.
- **Phase 3** (services) : le calendrier (nb-calendar + **données de fuseaux chrono-tz ≈ 0,9 Mo
  brut**) et Learn / chat (`LearnService`, son transport SSE) sont dans `pkg-services/` (1,1 Mo
  gzip, chargé au repos ou au premier usage) : −0,5 Mo gzip sur le module principal. Le moteur
  de reconnaissance (rten, PP-OCRv5, Pix2Text) est dans `pkg-recognize/` (0,65 Mo gzip, worker).
  Restent dans le module principal : transcription (vue, persistance, recherche), cœur de la
  reconnaissance (segmentation, rendu des lignes, index), graphes (`nb-plot`, rendus par le
  canevas), abonnement (portes synchrones) et les composants des panneaux.
- **Catalogues de nb-i18n** (23 langues × cœur + coquilles, ≈ 0,41 Mo gzip par module) :
  chargés à l'exécution (`i18n-runtime`, voir « Langues ») dans le module principal et les
  modules à la demande : services 1,14 → **0,70 Mo gzip**, export 5,89 → **5,46 Mo gzip**.
- Résultat (14 novembre 2026, sans `wasm-opt`) : **15,7 Mo brut · 5,42 Mo gzip -9 · 4,27 Mo
  brotli** (avant les catalogues et les polices à l'exécution : 7,55 Mo gzip).

## Limites connues

- Audio : le changement de micro en cours de prise n'est pas proposé ; une prise interrompue perd
  au plus la dernière seconde. Transcription en direct : pas de reprise de session après une
  coupure du WebSocket (le sous-titre affiche l'arrêt ; la transcription après coup reste
  possible).
- Reconnaissance : reconnaisseurs `latin` et `eslav` (cyrillique) ; les autres alphabets ne sont
  pas proposés ; la conversion en LaTeX passe par le serveur, dont le moteur de
  démonstration ne renvoie rien (`NullRecognizer`) ; Pix2Text local sur option (≈ 120 Mo).
- Calendrier : la carte de rappel suit le planificateur de nb-calendar ; la notification système
  n'est montrée que si la page est ouverte (pas de service worker de notifications push).
- Langues : clés `web-` en français et en anglais seulement (repli anglais ailleurs) ; quelques
  textes du modèle de vue de nb-app restent en français (« Note sans titre » au renommage, suffixe
  « (copie) »).
- Présentation : image recopiée du canevas (une image de retard, résolution du panneau), pas de
  second rendu à la résolution de l'écran externe.
- Polices CJK et émojis non livrées (ni embarquées, ni chargées) : caractères invisibles.
- Maths LaTeX : `nb-text` sans la fonction `math` (Typst ajouterait ≈ 26 Mo de wasm).
- L'aperçu 0,25 px/pt n'utilise pas les vignettes de pages : elles contiennent l'encre, qui serait
  dessinée deux fois sous le contenu.
- Import d'un PDF (ouverture, plan, découpage en plages) : encore sur le fil principal.
- `wasm-opt` n'est pas installé sur ce poste (il l'est en CI).
