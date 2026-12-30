# Spike S1 — interface Slint + canevas wgpu

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Prototype jetable qui répond à la question de `docs/PLAN_PRODUCTION.md` §3.2 : peut-on écrire tout
le « chrome » de Dowze Note en Slint, autour d'un canevas wgpu maison, sur toutes les cibles ? La
décision est consignée dans [`docs/adr/ADR-001-interface.md`](../../docs/adr/ADR-001-interface.md).

Workspace cargo autonome (exclu du workspace racine), sans dépendance à `engine/`. Le canevas
(`src/canvas.rs`) est volontairement minimal : fond « papier » animé + traits en capsules
anti-crénelées (un seul tirage instancié, compatible WebGL2). Ce n'est pas `nb-render`.

## Contenu

| Fichier | Rôle |
|---|---|
| `ui/theme.slint` | Identité visuelle « Dowze Note » (originale) : neutres papier chaud, accent encre sarcelle, rayons 10 px ; table des icônes |
| `ui/widgets.slint` | Bouton-icône focalisable (Tab, Espace/Entrée, anneau de focus, rôle/label AccessKit), bouton texte, dialogue modal (Échap), pastille de couleur |
| `ui/state.slint` | Structures et globals partagés avec Rust (`Library`, `Editor`, `Dialogs`) |
| `ui/library.slint` | Bibliothèque : barre latérale (collections, séparateurs repliables, sujets avec couleur/emoji/compteur, zones de dépôt), grille/liste de notes avec vignettes, recherche, menu de tri (`PopupWindow`), menus contextuels (`ContextMenuArea`), `DragArea` sur chaque note |
| `ui/editor.slint` | Éditeur : barre supérieure, boîte à outils flottante (déplaçable, ancrage gauche/droite/bas), plateau de styles, popover du stylo (grille 14 × 5, curseur 14 crans, styles), page = image wgpu + zones de texte, vue partagée, liste de personnalisation (glisser pour réordonner, dupliquer, masquer) |
| `ui/app.slint` | Fenêtre principale (barre de menus, écrans, dialogues dont `AboutSlint`) et `NoteWindow` (deuxième fenêtre) |
| `src/lib.rs` | Logique (modèles, outils, presets, annulation), interop wgpu (`set_rendering_notifier` + `Image::try_from(wgpu::Texture)`), mesures, points d'entrée Web/Android |
| `src/canvas.rs` | Rendu wgpu de la page |
| `src/metrics.rs` | Statistiques (intervalle entre images, CPU, latence) |
| `src/shots.rs` | `--shots <dossier>` : parcours scripté qui enregistre des captures PNG (`Window::take_snapshot`) |
| `src/bin/baseline.rs` | Référence : le même canevas dans une fenêtre winit + wgpu nue, sans UI |
| `tests/a11y.rs` | Audit de l'arbre d'accessibilité avec le backend de test de Slint |
| `assets/icons/` | Icônes [Lucide](https://lucide.dev) 1.72.0 (licence ISC, `LICENSE-lucide.txt`) |
| `web/index.html`, `build-web.sh` | Cible Web |

## Lancer

Prérequis : Rust ≥ 1.92. Le moteur Skia de Slint télécharge des binaires précompilés
(`skia-bindings`) à la première construction.

### macOS / Windows / Linux

```sh
cargo run --release                          # application
cargo run --release -- --editor --split      # directement dans l'éditeur, vue partagée
cargo run --release -- --bench 6             # mesure automatique (JSON sur stdout)
cargo run --release -- --bench 6 --ui-anim   # idem avec l'indicateur d'enregistrement animé
cargo run --release -- --bench 6 --stress 2000
cargo run --release -- --exit-after-first-frame   # temps jusqu'à la première image
cargo run --release -- --shots /chemin/captures   # captures PNG scriptées
cargo run --release --bin baseline -- 6      # référence winit + wgpu sans UI
DOWZE_NOTE_RENDERER=femtovg-wgpu cargo run --release --features femtovg -- --bench 6   # autre moteur
SLINT_EMIT_DEBUG_INFO=1 cargo test --test a11y -- --nocapture   # audit d'accessibilité
```

Interactions : clic sur une note → éditeur ; glisser une note sur un sujet ; clic droit → menu
contextuel ; « + » à côté de SUJETS → dialogue modal ; dans l'éditeur, cliquer l'outil actif
(stylo, crayon, surligneur) ouvre son popover ; la poignée ⋮⋮ déplace la boîte à outils (lâcher
près d'un bord l'ancre) ; l'icône réglages de la boîte ouvre la personnalisation ; outil Texte →
clic dans la page crée une zone de texte ; « ✦ » affiche les statistiques de rendu en bas à gauche.

### Web (wasm)

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130   # même version que Cargo.lock
./build-web.sh                                      # → dist-web/
python3 -m http.server 8092 --bind 127.0.0.1 -d dist-web
# http://127.0.0.1:8092/         WebGPU si disponible
# http://127.0.0.1:8092/?webgl   WebGPU masqué → repli WebGL2
```

### Android

```sh
cargo install cargo-apk          # ou cargo binstall cargo-apk
rustup target add aarch64-linux-android
export ANDROID_HOME=~/Library/Android/sdk
export ANDROID_NDK_ROOT=$ANDROID_HOME/ndk/27.2.12479018
export JAVA_HOME=/usr/local/opt/openjdk@17      # javac requis par le backend Android de Slint
export CARGO_APK_RELEASE_KEYSTORE=~/.android/debug.keystore CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
CARGO_TARGET_DIR=target-android cargo apk build --lib --release
# → target-android/release/apk/dowze-note-s1-ui.apk ; cargo apk run --lib --release avec un appareil branché
```

### iOS / iPadOS

Non construit : la machine du spike n'a pas Xcode. Chemin officiel (docs Slint « iOS ») :
`rustup target add aarch64-apple-ios aarch64-apple-ios-sim`, `cargo build --target aarch64-apple-ios`,
puis un projet Xcode généré par XcodeGen (`project.yml`) qui appelle cargo dans une phase de
script. Voir l'ADR pour l'état du support.

## Résultats

Machine : MacBook Pro Intel i9-9880H (16 fils), AMD Radeon Pro 5500M (Metal), écran Retina
2560 × 1640 à l'échelle 2, 60 Hz, macOS 26.6. **Machine partagée** avec d'autres agents qui
compilaient en même temps (charge moyenne entre 5 et 60) : les comparaisons ont été faites en
alternance dans les mêmes conditions.

### Surcoût de l'UI autour du canevas (`--bench 6`, entrée synthétique 250 Hz, release)

Mesures : *intervalle* entre deux images ; *CPU par image* = de `BeforeRendering` à
`AfterRendering` (canevas + UI Slint, hors attente de la synchronisation verticale et hors
présentation) ; *entrée → image* = de l'événement d'entrée (horodaté au filtre winit ou à
l'injection) à la fin de l'image qui l'affiche (soumission ; la composition et l'affichage ajoutent
1–2 trames, identiques pour toutes les configurations).

| Configuration | i/s | CPU/image p50 / p95 | canevas p50 | entrée → image p50 / p95 / p99 |
|---|---|---|---|---|
| Référence winit + wgpu (`baseline`) | 60,0 | 0,61–0,63 / 0,82–0,86 ms | — | 16,5 / 17,0 / 17,3 ms |
| Slint 1.18.1 + **Skia (wgpu)** | 60,0 | 0,87–0,90 / 1,2 ms | 0,30 ms | 15,6 / 17,0 / 17,5 ms |
| Slint + Skia, UI animée (`--ui-anim`) | 60,0 | 0,92 / 1,1–1,3 ms | 0,32 ms | 15,6–16,3 / 16,9 / 17,6 ms |
| Slint + FemtoVG (wgpu), charge ≈ 5 | 60,0 | 13,6 / 14,2 ms | 0,21 ms | 16,5 / 17,2 / 22 ms |
| Slint + FemtoVG (wgpu), charge ≈ 20–50 | 41–47 | 18–26 / 20–31 ms | 0,4–0,5 ms | 21–29 / 24–37 / 33–55 ms |

Transmission winit → rappel `TouchArea` de Slint : 0,03–0,04 ms (p95 0,06 ms).

Lecture : avec Skia, Slint ajoute ≈ 0,3 ms de CPU par image et aucune latence. FemtoVG-wgpu
recrée ses `RenderPipeline` à chaque image (profil `sample` : `femtovg::renderer::wgpu::
CommandToPipelineAndBindGroupMapper::update_renderpass` → `create_render_pipeline` → naga → MSL),
d'où 13–20 ms par image : à éviter ; c'est hélas le seul moteur GPU de Slint sur le Web.

### Démarrage (`--exit-after-first-frame`, release, à chaud)

| | Première image (depuis `main`) | Processus complet |
|---|---|---|
| Référence winit + wgpu | 0,52–0,69 s | — |
| Slint + Skia | 0,90–0,94 s | 0,97–1,01 s |
| Slint + FemtoVG | 0,84–1,03 s | 0,92–1,12 s |

Premier lancement d'un binaire neuf : 2–5 s (caches Metal et vérifications du système).
L'essentiel est l'initialisation wgpu/Metal ; Slint ajoute ≈ 0,3 s (polices, scène, AccessKit).

### Tailles

| Artefact | Taille |
|---|---|
| macOS x86_64 release (Skia), non strippé / strippé | 27,9 Mo / 22,0 Mo |
| macOS x86_64 release (FemtoVG) | 23,6 Mo |
| `baseline` | 6,3 Mo |
| Web `dowze_note_s1_ui_bg.wasm` (`opt-level = "z"`, LTO, strip, sans `wasm-opt`) | 6,66 Mo, **2,27 Mo gzip** ; JS 163 Ko |
| Android APK arm64 (release, Skia) | 11,3 Mo (`.so` 31 Mo non compressé) |

### Fonctions vérifiées

macOS (captures scriptées `--shots` + mesures) :

- canevas wgpu dans l'UI : `slint::Image::try_from(wgpu::Texture)` rendu dans `BeforeRendering`
  sur le même `Device`/`Queue`, texture recréée au redimensionnement, à l'échelle de l'écran (hi-DPI
  net) ; vue partagée = deux textures ; seconde fenêtre = son propre moteur de rendu ;
- bibliothèque, tri, recherche, grille/liste, glisser une note sur un sujet (`DragArea`/`DropArea`,
  compteurs mis à jour), dialogues modaux, popover du stylo, personnalisation, clair/sombre ;
- clavier : Tab parcourt les boutons (anneau de focus), Espace/Entrée active, flèches sur le
  curseur d'épaisseur, Échap ferme les feuilles ; saisie dans `LineEdit` et dans les zones de texte ;
- IME : winit transmet la préédition au `TextInput` de Slint (accents morts et CJK pris en charge par
  le backend winit ; non testé à la main faute de session interactive) ;
- menus : `MenuBar` devient la barre de menus macOS native ; `ContextMenuArea` au clic droit.

Web (volet navigateur de l'app, Chromium) : rendu correct, WebGPU (`BrowserWebGpu`) et repli
WebGL2 (`Gl`, ANGLE Metal) vérifiés ; trait au pointeur, popover, recherche au clavier ✔. Limites :
**aucun nœud d'accessibilité** (le DOM ne contient que `<canvas>` ; 0 attribut ARIA) ; l'IME est
émulé (`wasm_input_helper.rs` rejoue la composition en touches) et l'insertion de texte par
`insertText` n'a pas abouti dans le test ; pas d'emoji (pas de police système dans le wasm). Le
volet navigateur était masqué pendant les essais (requestAnimationFrame ralenti) : pas de mesure de
performance Web.

Android : **l'APK se construit** (`cargo apk build --lib --release`, 8 min 50 s à froid ; Skia sur
wgpu 30, `android-activity` 0.6, IME via `InputConnection`, clippy propre pour
`aarch64-linux-android`). Seul écueil : `cargo apk` exige une clé de signature en release
(variables `CARGO_APK_RELEASE_KEYSTORE*`, ici la clé de débogage). **Non exécuté** : aucun
appareil branché, et ni l'émulateur ni une image système x86_64 ne sont installés (il faudrait
`sdkmanager "emulator" "system-images;android-35;google_apis;x86_64"` et une construction
`x86_64-linux-android`). Le backend Android de Slint 1.18.1 **n'a pas d'intégration AccessKit** (TalkBack muet).

### Accessibilité

- Slint construit un arbre AccessKit à partir des propriétés `accessible-*`. Le test
  `tests/a11y.rs` parcourt cet arbre (bibliothèque, éditeur, feuille de personnalisation), compte
  les rôles, vérifie qu'aucun élément interactif n'est sans libellé et active « Nouvelle note » par
  l'action par défaut d'accessibilité (comme VoiceOver). Résultat (✔ réussi) :

  | Écran | Nœuds accessibles | Rôles |
  |---|---|---|
  | Bibliothèque | 111 | 24 éléments de liste (collections, sujets, notes), 7 boutons, 1 liste, 1 champ texte, repères `navigation` et `main`, 55 textes, 21 images |
  | Éditeur | 29 | 20 boutons (outils, barre supérieure, plateau), 2 groupes, 1 champ (titre) |
  | Personnalisation | 112 | 49 boutons (dupliquer/masquer/poignées), 12 éléments de liste, 3 groupes |

  Aucun élément interactif sans libellé ; « Nouvelle note » activée par l'action d'accessibilité
  ouvre bien l'éditeur. À corriger dans un vrai produit : les vignettes et icônes décoratives
  apparaissent comme 21 nœuds `Image` sans libellé (il faut `accessible-role: none`), et le
  contenu d'un `PopupWindow` n'est dans l'arbre que lorsqu'il est ouvert.
- Contrôle par les API macOS (`AXUIElement`) : impossible ici, l'autorisation d'accessibilité
  n'est pas accordée au terminal (`AXIsProcessTrusted() == false`). Pour le faire : Réglages
  Système › Confidentialité › Accessibilité, autoriser le terminal, puis Accessibility Inspector
  (Xcode) ou VoiceOver (⌘F5).
- Points faibles relevés : les rôles sont fixes à la compilation (`accessible-role` doit être
  constant) ; les éléments dessinés dans le canevas (traits, sélection) devront exposer leur propre
  sous-arbre — Slint ne le permet pas pour une image.

### Entrées stylet

`PointerEvent` de Slint ne transporte ni pression, ni inclinaison, ni échantillons fusionnés ou
prédits. Le spike lit les événements bruts par `slint::winit_030::WinitWindowAccessor::
on_winit_window_event` (horodatage de la latence) : c'est la voie à suivre sur ordinateur, le
canevas devant recevoir ses entrées de la plateforme et non de Slint.

### Licence

Slint est utilisé sous la *Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0*
(texte dans la caisse `slint` 1.18.1, `LICENSES/`). Condition remplie dans le spike : widget
`AboutSlint` dans le dialogue « À propos » (Réglages › roue dentée, ou menu Aide). Analyse dans
l'ADR.

## Captures

`captures/` (réduites à 1280 px, produites par `--shots` avec Skia) : bibliothèque claire, après
glisser-déposer d'une note sur « Carnet d'idées » (compteurs 1 → 3), dialogue modal, popover du
stylo, zone de texte saisie, vue partagée sombre, personnalisation de la boîte à outils,
bibliothèque sombre, « À propos » avec `AboutSlint`.

## Limites connues du spike

- Un seul trait par pointeur, pas de pression ; le surligneur est dessiné au-dessus de l'encre.
- La boîte à outils se réordonne dans la feuille de personnalisation, pas directement dans la barre.
- Le thème de la seconde fenêtre est indépendant (globals Slint par fenêtre).
- Mise en page de la barre supérieure non adaptée aux fenêtres étroites (< 900 px).
- La prise de focus automatique d'une nouvelle zone de texte (minuteur Slint) ne fonctionne pas : il
  faut cliquer dans la zone (Slint n'offre pas de `focus()` sur un élément répété depuis l'extérieur).
- Port 8092 utilisé pour les essais Web ; serveur arrêté après les essais.
