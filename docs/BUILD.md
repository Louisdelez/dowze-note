# Construire Dowze Note pour chaque plateforme

**Français** | [English](en/BUILD.md) | [简体中文](zh-CN/BUILD.md)

Prérequis communs : Rust stable (1.85 ou plus récent) et la CLI Dioxus **0.7.10**.

```bash
cargo binstall dioxus-cli@0.7.10   # ou: cargo install dioxus-cli --version 0.7.10
```

Toutes les commandes `dx` se lancent depuis `apps/dowze-note/`. Les paquets produits sont écrits dans `target/dx/dowze-note/…`,
ou dans le dossier donné par `--out-dir`.

## Bureau

| OS | Dépendances | Commande | Résultat |
|---|---|---|---|
| macOS | Xcode Command Line Tools | `dx bundle --platform macos --release` | `DowzeNote.app`, `.dmg` |
| Windows | WebView2 (déjà présent sur Windows 10/11), MSVC | `dx bundle --platform windows --release` | `.msi`, `.exe` (NSIS) |
| Linux | `libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev librsvg2-dev` | `dx bundle --platform linux --release` | `.deb`, `.AppImage` |

En développement, `dx serve --platform desktop` recharge l'application à chaque modification.
Les données sont stockées dans `~/Library/Application Support/ch.DowzeNote.DowzeNote` (macOS), `%APPDATA%\Dowze Note\Dowze Note\data` (Windows)
ou `~/.local/share/dowze-note` (Linux). La variable `DOWZE_NOTE_DATA_DIR` permet de choisir un autre dossier.
Les exports vont dans le dossier Téléchargements.

Signature : sur macOS, configurer `[bundle.macos] signing_identity` dans `Dioxus.toml`, puis notariser avec
`xcrun notarytool`. Sur Windows, configurer `[bundle.windows] certificate_thumbprint`.

## Web et PWA — coquille DOM en Rust (`apps/dowze-note-web`)

Nouvelle application Web (ADR-001, option « B-Web ») : interface DOM écrite en Rust avec **Dioxus web**,
canevas **nb-render** (WebGPU, repli WebGL2), logique **nb-app**, stockage **nb-store** (IndexedDB).
Elle remplace le prototype `apps/dowze-note` pour le Web et GitHub Pages. Détails : `apps/dowze-note-web/README.md`.

Prérequis : cible `wasm32-unknown-unknown`, `wasm-bindgen-cli` **0.2.130** (même version que la crate),
`wasm-opt` (binaryen) facultatif. **Aucun outil JavaScript** (ni `dx`, ni esbuild, ni npm) : la
construction n'est que `cargo` + `wasm-bindgen` + des fichiers `.mjs` écrits à la main, ce qui évite le
blocage d'esbuild par la protection du Bureau de macOS.

```bash
rustup target add wasm32-unknown-unknown
cargo binstall wasm-bindgen-cli@0.2.130        # ou : cargo install wasm-bindgen-cli --version 0.2.130
cd apps/dowze-note-web
./build.sh                                     # profil wasm-release → dist/ (≈ 10 min à froid)
PROFILE=dev ./build.sh                         # développement (≈ 1–3 min en incrémental)
cd dist && python3 -m http.server 8093         # http://localhost:8093/  (?webgl : forcer WebGL2)
```

- `CARGO_TARGET_DIR` vaut `apps/dowze-note-web/target` par défaut ; `OUT=…` choisit le dossier de sortie.
- `build.sh` construit aussi le module d'export PDF (`dist/pkg-export/`, chargé à la demande), le module du Web Worker de rendu des tuiles PDF (`dist/pkg-pdf/` + `pdf-worker.mjs`), le worker audio (`pkg-audio/`), le worker de reconnaissance (`pkg-recognize/` + `recognize-worker.mjs`, chargé à la demande), le module des services (`pkg-services/` : calendrier, Learn / chat, chargé à la demande) ; `MODELS=engine/models ./build.sh` copie les modèles PP-OCRv5 dans `dist/models/` (hors précache). Il écrit la version (date + empreinte du wasm) dans `index.html`, `boot.mjs`, `sw.mjs` et la
  liste des fichiers mis en cache par le service worker ; il affiche les tailles (brut, gzip, brotli).
- Toutes les URL sont relatives : le site fonctionne à la racine comme sous un sous-chemin (GitHub Pages).
- PWA : installable (manifeste, icônes 192/512 et masquable), hors ligne après la première visite, invite
  « Mettre à jour » quand une nouvelle version est prête. Données dans IndexedDB (`dowze-note`), stockage
  persistant demandé ; un seul onglet écrit à la fois (Web Locks), les autres sont en lecture.
- CI : job `dowze-note-web` de `.github/workflows/build.yml` (construction + artefact), déployé par le job
  `pages` sur la branche `main`.

### Phase 3 : services du serveur (mesures du 14 novembre 2026)

Serveur `server/` local (PostgreSQL 55432, fournisseurs de démonstration : IA, transcription) et
`apps/dowze-note-web/bench/mock/providers.py` (Stripe et Google Agenda factices) ; Chromium sans tête.

| Mesure | Valeur |
|---|---|
| wasm principal | 20,3 Mo brut · **7,55 Mo gzip -9** · 6,03 Mo brotli (objectif 7 Mo) ; dont catalogues de `nb-i18n` (23 langues × cœur + coquilles, embarqués par nb-app depuis ce travail) ≈ 0,41 Mo gzip à eux seuls ; calendrier et Learn sortis (−0,5 Mo gzip) |
| Modules à la demande | services (calendrier + fuseaux, Learn / chat) 1,11 Mo gzip ; reconnaissance (rten, PP-OCRv5, Pix2Text) 0,65 Mo gzip ; modèles PP-OCRv5 20,7 Mo (Cache API) |
| Temps jusqu'à l'interactivité | **0,30 s** à froid (21 Mo transférés), **0,12–0,13 s** depuis le cache du service worker (machine chargée par d'autres constructions) ; les modules des services et de la reconnaissance ne sont pas chargés au démarrage |
| Latence entrée → `present()` (rejeu 40 mots) | note vierge : **p50 8,5 · p95 16,3 · p99 17,5–17,6 · max 18,9–20,6 ms** (2 passages) ; CPU par image p95 0,7–0,8 ms |
| Transcription (enregistrement de 4 s, serveur de démonstration) | asset envoyé, tâche terminée et segments affichés en ≈ 1 s ; recherche « démonstration » → lecture à 1,1 s |
| Écriture → texte (« bonjour le monde » écrit avec une police manuscrite, lignes lues par PP-OCRv5 latin) | « bon'our le monde » ; 3,6–3,9 s la première fois (chargement du worker et du modèle de 8 Mo depuis le cache), 14 ms ensuite ; recherche dans l'écriture : 3 pages indexées au repos |
| OCR d'une image importée (3 lignes imprimées) | 21 s la première fois (détecteur + reconnaisseur, 13 Mo, machine chargée), texte trouvé par la recherche de la bibliothèque (« bibliothèque ») |
| Graphiques | Insérer → Graphique… / `dowzeNote.insertGraph("sin(x)")` : graphe placé et rendu par le canevas ; Convertir → Graphique sur « y = x^2 - 1 » écrit avec la police de test : chaîne complète (lecture, analyse), mais le « x » de cette police est lu « \ » et l'analyseur refuse l'expression (message affiché) |
| Learn (fournisseur de démonstration) | synthèse en 0,3 s, insérée dans la note en une étape d'annulation ; quiz de 5 questions, séance ; chat : premier texte en 0,16 s (flux SSE lu par `fetch`) ; porte du chat (offre sans `ai_chat`) puis achat « Étude Max » |
| Calendrier | connexion Google par redirection OAuth (fournisseur factice) et retour sur l'app ; « À venir » : 4 événements ; jour suivant ; « Prendre des notes » crée et ouvre la note de l'événement |
| Abonnement | 6e note du plan gratuit → incitation « Passer à notes · 3,00 € » → Stripe Checkout factice → retour sur `/billing/success` de l'app → offre « Notes » active ; portail et retour sur `/billing` |
| Deux navigateurs (même compte) | note de A avec image, page PDF, enregistrement et traits : apparaît dans la bibliothèque de B, s'ouvre avec ses 4 entités et 2 pages ; assets reçus (image, PDF rendu, enregistrement lu) en ≈ 2 s après l'ouverture sous réseau ralenti (1,5 s de latence, 16 Ko/s), espaces réservés et pastille « 3 éléments en cours de téléchargement » entre-temps |

### Catalogues et polices à l'exécution, transcription en direct (mesures du 14 novembre 2026, suite)

nb-app avec `i18n-runtime` (catalogues Fluent servis dans `dist/i18n/`, écrits par
`engine/crates/nb-i18n/tools/export-catalogs.sh`) et nb-text sans `embedded-fonts` (paquets dans
`dist/fonts/`) ; chaînes de la coquille passées en clés `web-` ; bancs `bench/i18n.mjs`,
`bench/p4.mjs`, `bench/sync4.mjs`, `bench/tti.mjs`, `bench/lat.mjs` (profils Chromium neufs).

| Mesure | Valeur |
|---|---|
| wasm principal | 15,7 Mo brut · **5,42 Mo gzip -9** · 4,27 Mo brotli (avant : 7,55 Mo gzip ; catalogues ≈ −0,41, polices ≈ −1,9, clés et direct ≈ +0,1) ; JS de liaison 221 Ko |
| Modules à la demande (catalogues donnés par la page) | services **0,70 Mo gzip** (avant 1,14) ; export **5,46 Mo gzip** (avant 5,89, polices incluses) |
| Paquet de polices `latin` (précaché) | 244 Ko gzip ; chargé en parallèle des catalogues, enregistré avant la fin du démarrage ; `extended` + `hebrew` + `arabic` chargés en 1,6 s après la saisie de « Привет — שלום — مرحبا » (CJK : aucune police, écriture `Hani` seulement signalée) |
| Temps jusqu'à l'interactivité (catalogues compris) | **0,20–0,22 s** à froid (17,3 Mo transférés sans compression), **0,16–0,19 s** depuis le cache du service worker (3 passages) |
| Latence entrée → `present()` (rejeu 40 mots) | **p50 8,4–8,9 · p95 16,3–16,4 · p99 17,5–17,8 · max 18,5–23,4 ms** (4 passages, 2 profils) ; CPU par image p95 0,7–0,8 ms |
| Langue | navigateur en-US → anglais, fr-FR → français, de / ru / ar → libellés de nb-app traduits et clés `web-` en anglais (repli), `dir="rtl"` pour l'arabe ; aucune clé brute affichée (bibliothèque, réglages) ; hors ligne après un passage en allemand : démarrage en allemand depuis le cache (fr, en précachés, de envoyé au service worker) ; réglage « Langue du navigateur » → rechargement en anglais |
| Transcription en direct (serveur de démonstration) | premier segment définitif 3,0–3,9 s après le début de la prise (morceaux de 3 s), sous-titre affiché pendant la prise ; à l'arrêt, transcription de 2 à 4 segments rattachée à l'enregistrement |
| Reconnaisseur cyrillique | langue d'écriture `ru` → partie `rec:eslav` chargée seulement à ce moment (avant : `det`, `rec:latin`) ; OCR d'une image imprimée en russe en 11,7–12,9 s, note trouvée par « библиотеке » |
| Deux navigateurs | comme ci-dessus ; statut « À jour » sans erreur des deux côtés (l'ancien « NotFound » à la création d'une note ne revient plus) |

### Accessibilité, phase 7 (mesures du 14 novembre 2026)

Cible WCAG 2.2 AA. Bancs `apps/dowze-note-web/bench/a11y.mjs` (axe-core 4.10.3, règles `wcag2a`,
`wcag2aa`, `wcag21a`, `wcag21aa`, `wcag22aa`, `best-practice`, sur 30 écrans en thème clair et
sombre, plus accueil et bibliothèque vide : bibliothèque, menus, fenêtres, 8 sections des réglages, sélecteur de notes,
calendrier, raccourcis, éditeur, réglage d'outil, personnalisation, papier, modèles, recherche,
pages, Learn, étude, graphique, enregistrement et liste) et `a11y-zoom.mjs`.

| Mesure | Valeur |
|---|---|
| axe avant | 771 nœuds en infraction : **235 critiques** (`aria-required-children`, `aria-required-parent`, `aria-allowed-attr`), **162 graves** (`color-contrast` 152, `nested-interactive` 8, `aria-dialog-name` 2), 292 modérés (`region`), 82 mineurs (`aria-allowed-role`) ; le banc d'alors restait dans l'éditeur (bouton « retour » mal visé), l'écran liste de la bibliothèque n'y était donc pas audité seul |
| axe après | **0** infraction, toutes gravités, sur les 62 audits (32 en clair, 30 en sombre) |
| Clavier | 18 Tab depuis le haut de la bibliothèque : lien d'évitement, barre latérale, recherche, collections, actions, toutes avec anneau visible ; fenêtre des raccourcis : focus dedans, 30 Tab sans en sortir, Échap rend le focus au bouton d'ouverture ; canevas : Tab en sort (pas de piège) |
| Arbre d'accessibilité (Chromium) | 0 contrôle sans nom ; repères : bannière (évitement), navigation (bibliothèque, onglets, pages), main (éditeur), recherche, complémentaire (Learn), régions du plan ; canevas `application` avec sa description |
| Plan de la note | bloc de texte ajouté au clavier et tapé, lu dans le plan ; objet sélectionné depuis le plan (sélection 1) ; écriture « bonjour le monde » : « Écriture reconnue : bon'our le monde » 14 s après le tracé (index au repos, modèles en cache) |
| Zoom 200 % (640 × 410 px CSS) et police du système ×2 | bibliothèque, réglages, raccourcis, éditeur, fenêtre : ni défilement horizontal ni texte coupé (détecteur du banc + captures) ; couleurs forcées, contraste renforcé, mouvement réduit : captures vérifiées |
| Non-régression | p4 (dont direct, cyrillique, polices, export) et sync4 passent ; latence **p50 8,2–8,3 · p95 16,2 · p99 16,6–17,2 ms** ; TTI 0,22 s à froid, 0,17–0,23 s depuis le cache ; wasm principal 5,44 Mo gzip (+0,01) |
| VoiceOver | **non fait** : le contrôle de VoiceOver par AppleScript n'est pas autorisé sur ce Mac (`SCREnableAppleScript` absent) et l'activer est un réglage de sécurité du système ; seul l'arbre d'accessibilité de Chromium a été vérifié |

### Mesures (Mac Intel i9-9880H, Radeon Pro 5500M, machine partagée et chargée)

Banc : `dowzeNote.replay()` et crochets `window.dowzeNote` (voir le README de l'app), pilotés par CDP dans un
Chromium sans tête (profil jetable) ; le panneau de navigateur intégré de l'app Claude sert à la
vérification des écrans mais limite ses images à ≈ 1 par seconde quand il est masqué et refuse
l'inscription des service workers (« unknown error when fetching the script ») : les mesures de
latence et le test hors ligne ont donc été faits dans ce Chromium.

| Mesure | Valeur |
|---|---|
| wasm principal (profil `wasm-release`, LTO, `opt-level = "s"`, sans `wasm-opt`, non installé ici) | **17,3 Mo** brut · **6,65 Mo gzip -9** · **5,37 Mo brotli** (avant ces correctifs : 23,1 / 9,1 / 7,5 ; phase 1 : 17,6 / 6,7 / 5,5) ; JS de liaison 211 Ko. Sortis : moteur de rendu PDF (import et modèles par le Web Worker PDF, import `.note` dans le module à la demande), grammaires de coloration (`syntaxes.bin`, 0,96 Mo, chargé après le démarrage), encodeur Opus de la capture (worker audio) |
| …dont l'audio restant (lecture : symphonia ; montage : ropus) | ≈ 0,7 Mo gzip, dans le module principal (service nb-audio) |
| Module d'export (PDF, images de pages, import `.note`), chargé à la demande | 12,8 Mo brut · 5,4 Mo gzip |
| Module du Web Worker PDF (tuiles, géométrie d'import, aperçus des modèles), précaché | 3,9 Mo brut · 1,7 Mo gzip |
| Module du Web Worker audio (session nb-audio : rééchantillonnage, Opus, Ogg), précaché | 0,40 Mo brut · 0,19 Mo gzip |
| Temps jusqu'à l'interactivité (interface montée), serveur local | **0,18–0,22 s** à froid (18,1 Mo transférés, `syntaxes.bin` compris, chargé après) · **0,15–0,17 s** depuis le cache du service worker (3 passages, profils neufs ; avant : 0,21 / 0,19 s) |
| Latence entrée → `present()` (rejeu stylet 240 Hz, 40 mots, WebGPU, MSAA ×4, 2040 × 1536 px) | note vierge : **p50 8,4–8,7 · p95 16,3 · p99 16,8–17,6 ms** (2 passages) ; page PDF après le parcours de 40 pages : **p50 8,9 · p95 16,6 · p99 18,2 · max 22,9 ms** ; vue partagée et lecture audio : voir la phase 2 (p95 ≤ 16,6 ms) |
| Première seconde d'enregistrement (rejeu en cours, enregistrement lancé pendant l'écriture ; contexte audio et worklet préparés à l'ouverture de l'éditeur, encodage dans le worker) | 3 prises : écart entre images **p99 17,0 / 17,0 / 18,5 ms**, max 17,2–18,7 ms, aucune image longue ; CPU par image **p99 0,4–0,7 ms** ; latence p99 16,5–17,3 ms (avant : arrêts de 0,5 à 1 s au premier passage) |
| Reprise d'une prise interrompue (onglet fermé à 6,1 s d'enregistrement) | rouverte au démarrage suivant : prise de **5,0 s** validée dans sa note (pages Ogg écrites dans IndexedDB toutes les 250 ms) ; les prises de 3 s ou moins sont écartées par nb-audio |
| PDF de 200 pages (généré par nous) | import 100 ms (géométrie lue dans le worker) ; ouverture 2,1 s ; mémoire wasm ≈ 43 Mo après 40 pages parcourues et le rejeu ; cache de tuiles de 48 Mo dans le worker, 16 Mo côté page |
| Changement de page PDF (40 pages, une toutes les 250 ms) | CPU par image du fil principal **p50 1 · p95 3,5 · max 6,5 ms** ; écart entre images p50 16,7 · p95 18,6 ms ; aucune image > 50 ms |
| Vignettes | note (toutes les 40 ops et en quittant la note) et pages du gestionnaire, par relecture GPU asynchrone ; 8 vignettes de pages PDF affichées en moins de 1 s ; autocollants (zone de la sélection) |
| Export | PDF 200 pages : 0,35 Mo en 0,16 s (module chargé) ; `.ntb` : 29 Ko en 7 ms ; PNG d'une page (échelle 2) 0,4–1,5 s, JPEG 0,3–1 s ; Markdown / RTF / TXT < 5 ms ; archive de la bibliothèque (5 notes) 0,3 Mo |
| Hors ligne | rechargement sans réseau : l'application démarre et affiche la bibliothèque depuis IndexedDB |
| Connexion et synchronisation (serveur `server/` local, PostgreSQL 55432, deux Chromium et deux IndexedDB) | connexion par lien e-mail dans chaque navigateur (lien lu dans le journal du serveur de développement, ouvert dans un nouvel onglet) ; statut « Synchronisé » des deux côtés ; la note créée par A apparaît dans la bibliothèque de B ; traits de A reçus par B en 150 ms, de B reçus par A en 150–300 ms ; même nombre d'entités des deux côtés |
| Import `.apkg` (100 cartes, `collection.anki21`) | 100 cartes, textes à trous convertis, HTML réduit (lecteur SQLite pur Rust de nb-ntb, mêmes cartes que SQLite dans les tests) |
| Mise à jour | nouvelle version du service worker → bandeau « Mettre à jour » → rechargement sur la nouvelle version |

Le module principal ne contient ni l'export PDF, ni le moteur de rendu PDF, ni l'encodeur de la
capture, ni les grammaires de coloration (voir « Taille du wasm » dans le README de l'app, analyse
`twiggy`). Reste surtout wgpu (WebGPU + WebGL2/naga), les polices embarquées de nb-text et la mise en
forme du texte (parley, skrifa, harfrust), symphonia (lecture audio), serde_json et Dioxus.
`wasm-opt -Oz` tourne en CI.

Bancs : `apps/dowze-note-web/bench/` (scripts Node pour Chromium sans tête, voir le README de l'app).
Banc de la phase 2 : script CDP (commandes d'édition, rognage, onglets, vue partagée, concentration,
présentation, modèles, autocollants, image → encre, texte riche, recherche, étude, exports, audio
avec micro factice `--use-fake-device-for-media-stream`) ; captures `apps/dowze-note-web/captures/p2-*.jpg`.

## Web et PWA — ancien prototype Dioxus (`apps/dowze-note`)

```bash
dx serve --platform web --features web --no-default-features          # développement
dx bundle --platform web --release --features web --no-default-features --out-dir dist/web
```

Le dossier `public/` contient `manifest.webmanifest`, `sw.mjs` (service worker hors ligne, copié tel quel) et les icônes.

> Remarque macOS : si le projet est sur le Bureau, macOS peut empêcher les outils téléchargés par Dioxus
> (esbuild) de lire ce dossier. Le build se bloque alors. Le service worker porte l'extension `.mjs` pour ne pas
> passer par esbuild. Pour ajouter d'autres fichiers `.js`, accordez l'accès au Bureau au Terminal
> (Réglages Système → Confidentialité et sécurité → Fichiers et dossiers) ou déplacez le projet.

Sur un serveur HTTPS (ou `localhost`), le navigateur propose d'**installer** l'application. Ensuite, elle fonctionne
sans réseau. Les notes sont conservées dans IndexedDB (stockage persistant demandé).
GitHub Pages publie désormais la nouvelle coquille (`apps/dowze-note-web`) ; le job `web` construit encore ce prototype comme artefact.

## Android

> L'ancienne voie `dx … --platform android` (prototype Dioxus) est remplacée par la coquille **100 %
> Rust** `apps/dowze-note-android` : Slint + canevas nb-render, pont TalkBack AccessKit, Android piloté par
> JNI, classes Java exigées par Android générées en bytecode DEX par du Rust (aucune source Java), sans
> Gradle. Détails : `apps/dowze-note-android/README.md` ; décision : `docs/adr/ADR-001-interface.md`
> (addendum Android).

1. Prérequis : JDK 17, SDK (`platforms;android-35`, `build-tools;35.0.0`, `platform-tools`), NDK
   `27.2.12479018`, cibles `aarch64-linux-android` et `x86_64-linux-android`, pdfium
   (`engine/crates/nb-pdf/scripts/fetch-pdfium.sh android-arm64` et `android-x64`).
2. ```bash
   cd apps/dowze-note-android
   cargo test -p dexgen -p dowze-note-android-core -p xtask   # tests hôte
   cargo xtask apk --abi x86_64                          # débogage, émulateur
   cargo xtask apk --release                             # arm64-v8a + x86_64
   cargo xtask aab --release                             # Play Store
   cargo xtask install && cargo xtask run
   ```
3. Signature de production : `DOWZE_NOTE_ANDROID_KEYSTORE`, `DOWZE_NOTE_ANDROID_KEY_ALIAS`,
   `DOWZE_NOTE_ANDROID_KEYSTORE_PASS` (sinon clé de débogage, avec avertissement).

## iOS / iPadOS

> L'ancienne voie `dx … --platform ios` (prototype Dioxus) est abandonnée : Dowze Note pour iPad et iPhone
> est désormais **UIKit piloté depuis Rust** (`objc2`), sans Swift ni Objective-C — voir
> `docs/adr/ADR-001-interface.md` (décision finale) et `apps/dowze-note-ios/README.md` (architecture,
> détails, compte développeur, provisionnement, TestFlight).

**Aujourd'hui, sans Xcode** (Command Line Tools seulement) — vérification à la compilation et tests :

```bash
cd apps/dowze-note-ios
./scripts/check-ios.sh     # tests hôte + check + clippy -D warnings (aarch64-apple-ios, -sim, x86_64-apple-ios) + Info.plist
```

**Avec Xcode** :

1. Installer Xcode, puis :
   ```bash
   sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
   sudo xcodebuild -license accept
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
   ```
2. Simulateur (cible choisie selon le Mac, Intel ou Apple silicon) :
   ```bash
   cd apps/dowze-note-ios && ./scripts/build-ios.sh sim
   ```
3. Appareil (équipe Apple Developer, profil de développement, mode développeur sur l'iPad) :
   ```bash
   DOWZE_NOTE_TEAM_ID=ABCDE12345 ./scripts/build-ios.sh device
   ```
4. TestFlight / App Store (profil App Store, certificat « Apple Distribution », clé d'API App Store Connect) :
   ```bash
   DOWZE_NOTE_TEAM_ID=ABCDE12345 ASC_KEY_ID=… ASC_ISSUER_ID=… DOWZE_NOTE_BUILD=42 ./scripts/build-ios.sh ipa
   ```
5. Facultatif, projet Xcode (débogage, Instruments) : `brew install xcodegen`, puis
   `DOWZE_NOTE_TEAM_ID=ABCDE12345 ./scripts/gen-xcode.sh && open DowzeNote.xcodeproj` (aucune source Swift /
   Objective-C : une phase de script lance `cargo build` et pose l'exécutable dans le paquet).

Le script assemble `DowzeNote.app` sans projet Xcode : exécutable Rust, `Info.plist` (scènes, autorisations
micro / reconnaissance vocale / photos / caméra, audio en arrière-plan, scène de l'écran externe, types
`.ntb` `.note` `.pdf`, images, cartes d'étude, archive de bibliothèque, UTI, ouverture sur place),
catalogue d'assets compilé par `actool` (icône, couleurs), signature `codesign`, installation par
`simctl` ou `devicectl` (repli `ios-deploy`). Cibles : iOS / iPadOS 17 ou plus récent.

La transcription locale (whisper.cpp, fonction `transcribe` par défaut) exige **cmake** et un
compilateur C++ (`brew install cmake`). Sans SDK iOS, `check-ios.sh` la vérifie avec
`GGML_BLAS=OFF GGML_NATIVE=OFF` ; `--no-default-features` la retire. L'Info.plist déclare aussi le
schéma `dowze-note://` (retour de la connexion du calendrier et de Stripe), l'accès au réseau local
(serveur Dowze Note auto-hébergé) et les notifications de rappel. Achats dans l'app : StoreKit d'origine
(pas de Swift) ; activer « In-App Purchase » sur l'identifiant d'app, créer les produits
`ch.dowzenote.{notes,study,study_max}.{monthly,yearly}` dans App Store Connect et donner au serveur la clé
In-App Purchase (`DOWZE_NOTE_APPLE_IAP_KEY_ID`, `DOWZE_NOTE_APPLE_IAP_ISSUER_ID`, `DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY`).
Sign in with Apple : activer la capacité sur l'identifiant d'app (le droit
`com.apple.developer.applesignin` est dans `resources/DowzeNote.entitlements` et
`resources/xcode/DowzeNote.entitlements`). Le paquet contient `PrivacyInfo.xcprivacy` (manifeste de
confidentialité) ; `check-ios.sh` le valide et un test hôte le compare à
`docs/conformite/app-store-confidentialite.md`.

## Tests

```bash
cargo test -p dowze-note-core -p dowze-note-import
cargo build -p dowze-note-core -p dowze-note-import --target wasm32-unknown-unknown
```

Les tests d'import Notability sur de vrais fichiers ne s'exécutent que si `DOWZE_NOTE_NOTABILITY_SAMPLES` désigne un
dossier qui contient des fichiers `.note` / `.ntb`. Ces fichiers ne sont pas fournis.
