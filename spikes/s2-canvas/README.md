# Spike S2 — canevas wgpu + entrées stylet (macOS et web)

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Petite application winit + wgpu qui écrit sur une page Letter avec `nb-ink` et `nb-render`.
Objectif (PLAN §4, phase 0) : vérifier la chaîne lissage → prédiction → contour → tessellation →
GPU, la latence entrée → image et la tenue à 10 000 traits par page.

Espace de travail Cargo autonome (`[workspace]` propre), dépend des crates du moteur par chemin.
Toujours construire avec `CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-ink`.

## Lancer

```sh
export CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-ink
cd ~/Desktop/Notability-Rust/spikes/s2-canvas

cargo run --release                       # fenêtre macOS (présentation sans vsync, MSAA ×4)
cargo run --release -- --stress --replay  # 10 000 traits + rejeu synthétique, stats à la fermeture
cargo run --release -- --vsync --direct   # vsync ; sans cache de tuiles (comparaison)
cargo run --release -- bench              # banc sans fenêtre, déterministe (voir plus bas)
cargo run --release -- bench --replay s2-recording.txt   # rejoue un enregistrement
cargo run --release -- golden             # (ré)écrit golden/*.png
cargo test --release                      # compare au disque golden/*.png + format d'enregistrement

./build-web.sh                            # wasm + wasm-bindgen → web/pkg
cd web && python3 -m http.server 8091     # http://localhost:8091/  (?webgl, ?stress, ?replay)
```

Outils : `cargo install wasm-bindgen-cli --version 0.2.130` (même version que la crate
`wasm-bindgen`). Pas de `wasm-opt` installé (binaryen) : tailles ci-dessous sans optimisation
post-lien.

## Clavier (pas de barre d'outils)

| Touche | Action |
|---|---|
| 1 … 9 | stylo-plume · bille · crayon · calligraphie · surligneur · tirets · points · ruban · laser |
| E / ⇧E (ou 0) | gomme partielle **exacte** (soustraction du contour) / gomme de trait entier (aperçu à 30 % jusqu'à la levée, priorité surligneur > ruban > encre) |
| L | lasso : entourer pour sélectionner, glisser l'intérieur pour déplacer (une étape d'annulation) |
| (maintien) | tracer puis maintenir 400 ms avec une plume : forme parfaite reconnue (K : désactiver) |
| U / A | poser / retirer la règle (un trait commencé près d'un bord le longe) / angle au 45° suivant |
| z | vue Zoom : cadre sur la page, panneau agrandi en bas ; avance automatique après chaque trait |
| W | disposition : une page → trois pages empilées → tableau blanc infini |
| [ ] (ou − +) | cran d'épaisseur précédent / suivant (14 crans ; tailles de gomme pour la gomme) |
| C | couleur suivante (palette compacte de 16) |
| S | stabilisation 0 → 0,3 → 0,6 → 1,0 |
| P | prédiction oui/non |
| G | papier : vierge → lignes → grille → points |
| T | charge / retire la page de stress de 10 000 traits |
| R | démarre / arrête l'enregistrement (natif : écrit `s2-recording.txt`) |
| Y | rejoue le dernier enregistrement (ou un enregistrement synthétique, toutes les plumes) |
| ⌘Z / ⌘⇧Z | annuler / rétablir (traits espacés de < 1 s groupés ; une gomme = une étape) |
| molette, trackpad | défilement ; ⌘/Ctrl + molette ou pincement : zoom ; F : page entière |
| espace + glisser, bouton du milieu | défilement à la main |
| H | HUD (barres : temps d'image vert/orange/rouge, latences en bleu, repère 16,7 ms) |
| D | tuiles oui/non · I : imprime les histogrammes · Échap : vide la page |

## Entrées

* **macOS (winit)** : souris/trackpad, pas de pression (le Mac de test n'a pas de tablette) ;
  horodatage = réception de l'événement.
* **Web** : `PointerEvent` lus directement (web-sys) : `pressure`, `tiltX/tiltY` ou
  `altitudeAngle/azimuthAngle`, `twist`, **`getCoalescedEvents()`** et
  **`getPredictedEvents()`** (la référence Web les ignore), `setPointerCapture`,
  `touch-action: none`. Horodatage `event.timeStamp` (même horloge que `performance.now()`).
  WebGPU si disponible, sinon WebGL2 dont le contexte est créé par nous avec
  **`desynchronized: true`** avant wgpu.
* **iOS** : `src/ios_input.rs` (`cfg(target_os = "ios")`) — conversion `UITouch` →
  `InputSample` (pression / `maximumPossibleForce`, altitude, azimut, roulis, propriétés
  estimées) et vue `DowzeNoteInkView` (sous-classe `UIView` en objc2 `define_class!`) qui transmet
  fusionnés + prédits. Vérifié par `cargo check/clippy --target aarch64-apple-ios` ; jamais lié ni
  exécuté (pas de Xcode).
* **Rejeu** : enregistrements texte (`d|m|u|p t x y pression altitude azimut`) ; l'enregistrement
  synthétique simule un stylet à 240 Hz avec 2 échantillons prédits par événement.

## Mesures

Machine : MacBook Pro Intel i9 + Radeon Pro 5500M, macOS 26, écran 60 Hz. **Partagée avec
d'autres agents qui compilaient** (charge moyenne 15 à 170) : les chiffres absolus sont
pessimistes et varient d'un passage à l'autre.

### Natif, banc sans fenêtre (`bench`, Metal, MSAA ×4, 2388 × 1668 px = iPad Pro 11")

Passage refait sur **machine calme** (charge moyenne 2 à 4). Temps d'image = CPU + attente de la
fin du GPU.

| Scénario (10 000 traits) | p50 | p95 | p99 |
|---|---|---|---|
| Page entière, tuiles en cache | 1,1 ms | 1,2–1,7 ms | 5 ms |
| Sans tuiles (tout redessiné) | 3,5–4,5 ms | 4,9–6,6 ms | 6–8 ms |
| Défilement 200 % | 1,5–1,8 ms | 2,1–2,2 ms | 5,4–5,9 ms |
| Zoom continu ×1→×3→×1 | 1,4–1,6 ms | 3,5–4,1 ms | 6,1–6,6 ms |
| **Écriture rejouée (120 Hz) par-dessus** | **1,5 ms** | **2,4 ms** | 3,0 ms |
| dont maillage du trait en direct (CPU) | 0,04 ms | 0,10 ms | 0,16 ms |
| **Entrée → image prête** (attente de l'image 120 Hz suivante comprise) | **5,7 ms** | **9,6 ms** | 9,9 ms |
| Re-rendu des tuiles à 35 % : LOD / complet | 2,3 / 5,9 ms | — | — |
| Gomme exacte, passage de 260 pt (≈ 145 traits découpés) | 130 ms | 220 ms | — |

* Chargement de la page de stress : 1,3–1,8 s (134–185 µs/trait) ; 106 Mo GPU ;
  `EncodedCenterPath` 6,5 Mo (664 o/trait).
* Trait de 281 échantillons : contour + tessellation 0,21–0,25 ms.
* Compactage : un trait sur deux supprimé → 51 compactages, 92,7 → 46,6 Mo, 67 ms.
* Passages antérieurs sur machine chargée (charge 15 à 170) : écriture p50 4,9 / p95 8,4 ms.

### Natif, fenêtre

L'application s'ouvre (Metal, `Bgra8Unorm`, présentation `AutoNoVsync`, latence de trame 1) mais,
lancée depuis cette session, sa fenêtre est restée **masquée** (macOS la déclare non visible ;
wgpu ne fournit alors pas de drawable) : la latence entrée → présentation **dans la fenêtre n'a
pas pu être mesurée ici**. À refaire au premier plan : `cargo run --release -- --stress --replay
--quit-after 50` imprime l'histogramme à la fermeture.

### Web (Chromium du panneau intégré, même Mac, 60 Hz)

Latence = `PointerEvent.timeStamp` → retour de `present()` dans le rappel `requestAnimationFrame`
(n'inclut pas la composition du navigateur, ≈ +1 image, ni le balayage de l'écran).

| Configuration | Latence p50 | p95 | p99 | Image (CPU) p50 / p95 |
|---|---|---|---|---|
| WebGPU, rejeu par-dessus 10 000 traits | 9,3 ms | 17,0 ms | 505 ms¹ | 0,40 / 0,60 ms |
| WebGL2 (ANGLE/Metal, `desynchronized`), rejeu | 9,2 ms | 16,7 ms | 17,8 ms | 0,70 / 1,1 ms |

¹ pics au démarrage du rejeu pendant que le panneau du navigateur était masqué (rAF ralenti).

* Page de stress en wasm : 2,7 s, 106 Mo GPU.
* Taille : `s2_canvas_bg.wasm` **3,11 Mo**, **1 067 Ko** en gzip -9 avec la phase 1 (`i_overlay`,
  `nb-model`) ; 2,83 Mo / 973 Ko au spike S2 (profil `wasm-release`, opt-level s, LTO, sans `wasm-opt`).
* Vérification visuelle par captures : trait tracé à la souris réelle au bon endroit, page de
  10 000 traits, rejeu de toutes les plumes (surligneur sous l'encre) en WebGPU et en WebGL2.

## Images de référence (`golden/`)

Rendu hors écran (Metal, MSAA ×4, `Rgba8Unorm`), comparées par `cargo test` (≤ 0,5 % de pixels à
plus de 24 niveaux d'écart). 28 images, toutes inspectées.

| Fichier | Contenu |
|---|---|
| `fountain.png`, `detail_fountain.png` | stylo-plume : pression, effilements, boucles cursives (×3, ×8) |
| `ballpoint.png`, `detail_check_ballpoint.png` | bille (loi vitesse Desktop), coin vif |
| `calligraphy.png`, `detail_calligraphy.png` | plume plate 30° ; centre de spirale sans trou |
| `pencil.png` | crayon : grain 0,15–0,5, pression → opacité, hachures couchées |
| `highlighter.png` | surligneur translucide sous l'encre, papier ligné |
| `dash.png`, `dots.png` | tirets 2w/1w bouts carrés, points 2w |
| `eraser.png` | coupe de la ligne centrale (phase 0) |
| **`eraser_exact.png`** | gomme exacte : bords qui suivent la gomme, deux lamelles laissées par une gomme fine sur un surligneur, tirets coupés, crayon |
| **`shapes.png`** | tracés bruités (bleu clair) et formes reconnues : rectangle, carré, triangle, losange, penta/hexa/octogone, étoile, cercle, ellipse (bordure en tirets), ligne, flèche ; remplissages ; surligneur en ligne droite |
| **`connectors.png`** | orthogonal, courbe, droit ; ancrage `Auto`, fractionnel, libre ; extrémités triangle plein/creux, flèche, losange plein/creux, ovale plein/creux ; point de libellé |
| **`selection.png`** | lasso en tirets, boîte de sélection et poignées, guide d'alignement rouge, copie tournée (pas de 15°) et agrandie |
| **`tools.png`** | règle graduée et inclinée avec angle, trait accroché au bord, cote 8,11 cm, surface 8,96 cm², 9 motifs de ruban (dernier révélé), point laser |
| **`layout_paged.png`** | trois pages empilées (dont une paysage), papiers lignes / grille / points, à 40 % |
| **`whiteboard.png`** | tableau blanc infini, grille de points adaptative |
| **`zoom_view.png`** | cadre bleu sur la page et panneau agrandi ×6 |
| **`media.png`** | fond de page fourni (PDF procédural), blocs image tournés / recadrés / en miroir, couche texte (glyphes) avec surligneur dessous et encre dessus |
| **`lod.png`**, **`lod_full.png`** | page de 10 000 traits à 50 % : maillages LOD et complets |
| **`thumbnail.png`** | API de vignette (864 × 1118) |
| `tape_laser.png`, `paper_*.png`, `overview.png` | ruban, laser, papiers, vue d'ensemble |

## Reste à faire

* Mesurer sur iPad (Xcode, Apple Pencil) : brancher `DowzeNoteInkView` dans la coquille iOS,
  `CAMetalLayer` avec `presentsWithTransaction = false` et `maximumDrawableCount = 2`, mesure à la
  caméra 240 i/s (objectif ≤ 20 ms pointe → pixel).
* Android : `MotionEvent` historique (`getHistoricalX/Y/Pressure/AxisValue(AXIS_TILT,
  AXIS_ORIENTATION)`), rendu en tampon avant (`GLFrontBufferedRenderer` / `SurfaceControl`).
* Brancher le canevas sur `nb_model::Note` (le spike garde son petit document ; les conversions et
  les ops sont prêtes dans `nb_ink::model`).
* Interaction complète des formes (poignées à l'écran, connecteurs dessinés à la main), outil de
  mesure interactif, ruban révélé au toucher, réglages du laser : la géométrie est prête, il
  manque l'interface (spike S1 / `nb-app`).
* Test à l'aveugle (5 testeurs) une fois les lois `[iPad]` mesurées.
