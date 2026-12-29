# ADR-003 — Moteur d'encre : lyon + wgpu, union par profondeur, tuiles et couche en direct

**Français** | [English](../en/adr/ADR-003-moteur-encre.md) | [简体中文](../zh-CN/adr/ADR-003-moteur-encre.md)

- **Statut** : proposé (spike S2 de la phase 0, réalisé dans `engine/crates/nb-ink`,
  `engine/crates/nb-render` et `spikes/s2-canvas`) ; à confirmer sur iPad avant la phase 1
- **Date** : 13 novembre 2026
- **Portée** : saisie, construction, stockage et rendu de l'encre sur toutes les plateformes
- **Documents liés** : `docs/PLAN_PRODUCTION.md` §3.3, §4 (S2), §5 ; `docs/specs/constantes-rendu.md`
  (R5) ; `docs/specs/pipeline-traits.md` ; `docs/specs/format-ntb.md` §5 ;
  `engine/crates/nb-ink/README.md` ; `engine/crates/nb-render/README.md` ;
  `spikes/s2-canvas/README.md` (mode d'emploi, mesures, images de référence)

## Contexte

Le plan veut un trait « indiscernable à l'aveugle » de celui de Notability, ≤ 20 ms pointe → pixel
sur iPad Pro et 120 i/s avec 10 000 traits par page, sur iPad, iPhone, Mac, Windows, Linux,
Android et Web. Le prototype Dioxus dessinait l'encre en SVG dans une webview : latence visible,
ni échantillons fusionnés ni prédits.

Les spécifications R5 montrent comment la référence (Desktop/Web, PixiJS) procède : une cubique de
Hermite pondérée par le temps par échantillon, multiplicateur de largeur en f16 par élément,
contour à largeur variable, tessellation libtess règle non nulle, tuiles en cache, trait
transitoire hors cache. Le comportement iPad (pression, inclinaison, stabilisation, plume,
prédiction) n'est pas observable dans ce bundle.

Contraintes du spike : Mac Intel + Radeon Pro 5500M, pas de Xcode, pas de tablette, machine
partagée (charge 15 à 170).

## Décisions

### 1. Rendu : tessellation CPU (lyon + éventails) → wgpu ; ni vello ni Skia

| Option | Pour | Contre | Verdict |
|---|---|---|---|
| **lyon + wgpu (retenu)** | 100 % Rust, wasm ; maillages mis en cache (un trait validé est tessellé une fois) ; WebGL2 possible ; contrôle total de l'ordre (surligneur sous l'encre), du grain, de la profondeur ; même chemin natif/web | Il faut écrire tuiles, cache, AA | Retenu |
| vello (calcul GPU) | Qualité vectorielle excellente, pas de tessellation | Exige des compute shaders : **pas de WebGL2** ; reconstruit la scène à chaque image (10 000 traits × 120 i/s) sans cache natif de géométrie ; API encore mouvante | Écarté pour le canevas ; candidat pour l'export / les vignettes |
| Skia (skia-safe) | Mûr, rapide, AA analytique | Binaire C++ lourd (wasm > 5 Mo), construction croisée iOS/Android/wasm pénible, moins de contrôle sur la présentation à faible latence | Écarté |

Tessellation : **éventails** pour les morceaux convexes (points, enveloppes exactes de deux plumes
dans les virages serrés) et **lyon** pour chaque morceau courbe séparément. L'**union** des
morceaux d'un trait est faite au GPU par **test de profondeur** : une profondeur par trait, test
`Less` avec écriture → chaque échantillon n'est écrit qu'une fois par trait. Conséquences :
pas de double mélange pour les encres translucides (surligneur, crayon), pas de calcul d'union
CPU (le surligneur sur un mot cursif passait de 190 ms à 1,2 ms), et le trait en direct peut être
tessellé **par morceaux** (seule la queue est refaite : 0,18 ms par image). La couverture est
vérifiée par un test contre la somme de Minkowski exacte (plume ronde et elliptique).

### 2. Anticrénelage : MSAA ×4 (×1 en repli), papier analytique

MSAA ×4 partout où le format le permet (natif, WebGPU, WebGL2 — vérifié sur les trois). Le papier
(lignes 0,5, points de rayon 1, grilles) est calculé dans le fragment shader avec une couverture
analytique qui conserve l'intensité des lignes plus fines qu'un pixel. Les bords de l'encre
validée sont résolus une fois dans les tuiles. Un AA analytique des contours (distance au bord)
reste possible plus tard si le MSAA coûte trop sur les iPad d'entrée de gamme.

### 3. Tuiles et cache

Tuiles de **512 px** par niveau de zoom 2^(n/2) (rendu au niveau ≥ zoom), budget de 6 tuiles par
image, aperçu étiré des autres niveaux **sous les trous seulement**, LRU de 160 tuiles. Un trait
d'encre validé est **ajouté** à la tuile existante (rendu MSAA dans une texture intermédiaire puis
composition) au lieu de la re-rendre ; une suppression la re-rend (l'ancienne image reste affichée
en attendant). Mesures (2388 × 1668, MSAA ×4, 10 000 traits) : page statique 1,6–4 ms ; défilement
p95 5,7–9,7 ms ; écriture par-dessus p50 4,9 / p95 8,4 ms ; re-rendu complet des 20 tuiles 39 ms.
Le niveau de détail pour les zooms faibles et la compaction des blocs GPU restent à faire.

### 4. Stockage : format de référence, octet pour octet

`EncodedCenterPath` exact (`format-ntb.md` §5) : en-tête `version<<3 | précision` + u16, types 0–7,
f16 (ou f32 au-delà de ±256), attributs multiplicateur de largeur / force / altitude / azimut.
Construction de référence par défaut (une cubique de Hermite par échantillon, contrôles à 0,333),
mode compact (Schneider, ~10× plus petit) disponible. Ce qui est rendu après validation est
**décodé depuis les octets stockés** : on voit exactement ce qui est enregistré.

### 5. Constantes : une seule table remplaçable

`nb_ink::InkConstants` (≈ 80 champs) porte les valeurs R5 `[O]` et les hypothèses `[iPad]` ;
`apply_text` lit un tableau Markdown ou des lignes `clé = valeur`. Le banc d'observation iPad
remplacera les lois `[iPad]` sans toucher au code.

### 6. Latence : stratégie par plateforme

Principes communs : échantillons **fusionnés** traités tous, queue **prédite** dessinée puis
remplacée à chaque événement (extrapolation interne si la plateforme n'en fournit pas), trait en
cours dans une couche en direct redessinée à chaque image, image rendue **dès l'entrée** (pas
d'attente d'une boucle de jeu), une seule image en vol (`desired_maximum_frame_latency = 1`).

| Plateforme | Entrées | Présentation | État |
|---|---|---|---|
| **iPadOS / iOS** | vue `DowzeNoteInkView` (objc2 `define_class!`) : `coalescedTouchesForTouch:` + `predictedTouchesForTouch:`, force / `maximumPossibleForce`, altitude, azimut, roulis (Pencil Pro), `touchesEstimatedPropertiesUpdated:` pour la pression corrigée ; survol (`UIHoverGestureRecognizer`) pour l'aperçu de la plume | `CAMetalLayer` : `presentsWithTransaction = false`, `maximumDrawableCount = 2`, `displaySyncEnabled` gardé, cadence 120 Hz (`CADisplayLink` `preferredFrameRateRange`), rendu déclenché dans le rappel du toucher | Code vérifié par `cargo check/clippy --target aarch64-apple-ios`, **jamais exécuté** (pas de Xcode) |
| **macOS** | winit (souris, trackpad, pincement) ; tablettes via `NSEvent` (pression, inclinaison) à ajouter | Metal `AutoNoVsync`/Mailbox, latence de trame 1 | Fonctionne ; latence en fenêtre non mesurée ici (fenêtre masquée dans la session) |
| **Web** | `PointerEvent` + `getCoalescedEvents()` / `getPredictedEvents()` (web-sys), pression, inclinaison, altitude/azimut, torsion | WebGPU ; repli WebGL2 avec contexte `desynchronized: true` créé avant wgpu | Mesuré : p50 9,2 ms / p95 17 ms événement → `present()` (hors composition) |
| **Android** | `MotionEvent` : `getHistorical*` (fusionnés), `AXIS_PRESSURE`, `AXIS_TILT`, `AXIS_ORIENTATION` ; prédiction `MotionEventPredictor` (androidx.input) via JNI | rendu **en tampon avant** (`GLFrontBufferedRenderer` / `SurfaceControl`, androidx.graphics) pour le trait en cours, tampon arrière pour le reste ; wgpu Vulkan | Plan seulement |
| **Windows / Linux** | `WM_POINTER` (`GetPointerPenInfoHistory`) ; libinput/Wayland tablet-v2 | DXGI flip model + `SetMaximumFrameLatency(1)` ; Wayland présentation | Plan seulement |

Mesures du spike : entrée → image prête en natif sans fenêtre p50 9,7 / p95 13,9 ms à 120 Hz
(attente de la prochaine image comprise) ; maillage en direct 0,18 ms. Le budget de 20 ms pointe
→ pixel sur iPad paraît tenable ; il reste à le mesurer à la caméra 240 i/s.

## Conséquences

* `nb-ink` (sans GPU, wasm) est la source unique de la géométrie : export PDF, vignettes et rendu
  serveur pourront réutiliser contours et codec.
* `nb-render` dépend de wgpu 30 (Rust ≥ 1.87) et de lyon 1.0.
* Écarts connus à combler : gomme partielle par opérations booléennes + `EncodedCustomPath`
  (actuellement coupe de la ligne centrale avec bouts ronds) ; rendu des chemins personnalisés
  et de remplissage (pair-impair) ; grain du crayon ancré dans la page (la référence Web le fait
  en espace écran) ; erratum de l'exemple A de `format-ntb.md` §5.6 (`0x4A00` = 12 et non 13).
* Toutes les lois `[iPad]` (pression → largeur, inclinaison, effilement, stabilisation,
  calligraphie, ruban, laser) sont provisoires : banc d'observation puis test à l'aveugle.

## Alternatives écartées

* **SVG / Canvas 2D dans une webview** (prototype) : latence et absence d'échantillons natifs.
* **Union CPU des morceaux (lyon sur tous les contours ensemble)** : exacte mais coût explosif
  quand un trait épais se recouvre (190 ms pour un mot surligné).
* **Capsules SDF instanciées** : AA analytique gratuit mais double mélange aux jointures des
  encres translucides et pas de forme elliptique simple pour la calligraphie.
* **Stencil par trait** : union correcte mais un appel de tracé par trait (10 000 par tuile).

## Addendum — phase 1 (13 novembre 2026)

Décisions complémentaires prises en livrant gomme exacte, formes, connecteurs, sélection, outils
et rendu de document (détails : READMEs de `nb-ink`, `nb-render`, `spikes/s2-canvas`).

1. **Booléens : `i_overlay`** (Rust pur, compatible wasm, règles non nulle / pair-impair) plutôt
   qu'une implémentation maison ou `geo` (plus lourd) : la gomme partielle soustrait le contour de
   la gomme du contour (aplati à 0,015 pt) du trait, comme la référence, et écrit un
   `EncodedCustomPath` rendu en pair-impair ; tirets = motif ∩ chemin personnalisé. Coût mesuré :
   ~0,9 ms par trait découpé.
2. **Modèle unique** : `nb-ink` dépend de `nb-model` et parle ses types (`ShapeGeometry`,
   `Endpoint`, `Cap`, `Bend`, `PlacementProps/Patch`, `InkProps`, `Payload`) ; le module
   `nb_ink::model` décode les entités en géométrie de page et construit les ops (lot de gomme
   « suppression avant créations », formes, placements, restyle, groupe, z, verrou, duplication).
3. **Sous-couches par objet** : deux pas de profondeur par objet validé (le contour d'une forme
   passe au-dessus de son remplissage sans casser l'union par profondeur) ; 2²¹ objets par couche.
4. **Niveau de détail** : second magasin GPU de maillages simplifiés (ligne centrale à 0,35 pt,
   arcs grossiers) utilisé par les tuiles sous 0,75 px/pt : 3,6 fois moins de sommets, re-rendu
   2,5 fois plus rapide à 35 %.
5. **Compactage** des blocs GPU fermés à moins de 50 % de sommets vivants : copie GPU → GPU des
   sommets, indices reconstruits depuis des indices locaux conservés en mémoire centrale (≈ 32 Mo
   pour 10 000 traits) ; rendu identique vérifié par un test GPU.
6. **Document** : pages empilées (paginé), page unique extensible (sans pages), tableau blanc
   infini (tuiles non bornées, grille de points adaptative de la référence) ; papier par page.
7. **Points d'extension** : `PageBackgroundProvider` (fonds de page rendus, `nb-pdf`),
   `TextLayerProvider` → `GlyphRun` (couche texte entre surligneur et encre, `nb-text`),
   `TextLineSource` (rectangles de lignes pour le surligneur intelligent), blocs image texturés
   (rotation, recadrage, miroirs), `render_view` (vue Zoom dans un sous-rectangle),
   `render_thumbnail` (vignettes 864 px).

Écarts ouverts : ordre z non entrelacé entre types d'objets (couches fixes) ; reconnaissance des
formes heuristique à régler sur des tracés iPad ; courbes à 3 points et flèches en deux traits
non reconnues ; valeurs `[?]` de la règle, du ruban et de la vue Zoom ; interface complète des
poignées, de la mesure et des réglages (spike S1 / `nb-app`).
