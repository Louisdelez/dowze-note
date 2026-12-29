# nb-ink — moteur d'encre de Dowze Note

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Crate **sans GPU, compilable en wasm** (`wasm32-unknown-unknown`), qui transforme des échantillons
de stylet en traits vectoriels stockables (`EncodedCenterPath`) et dessinables (contours).
Spécification : `docs/PLAN_PRODUCTION.md` §3.3, `docs/specs/constantes-rendu.md` (R5),
`docs/specs/pipeline-traits.md`, `docs/specs/format-ntb.md` §5.

```text
InputSample ─▶ StrokeBuilder ─▶ Stroke (ligne centrale attribuée)
   │             filtre de référence (doublons, < 0,001 ms) · One-Euro (stabilisation iPad)
   │             modèle de plume · lissage du multiplicateur · prédiction · maintien → droite
   ▼
outline::stroke_outline ─▶ Outline (contours ; union par règle non nulle ou au GPU) ─▶ nb-render
fit::EncodedStroke ─▶ octets EncodedCenterPath (en-tête 3 o, f16/f32, attributs 6 o)
eraser::{hit_test, whole_stroke_hits, split_stroke} ─▶ gommes entière et partielle
```

## Modules

| Module | Rôle |
|---|---|
| `constants` | **Table unique** `InkConstants` (≈ 80 champs). `apply_text` lit `clé = valeur` ou des lignes de tableau Markdown `| clé | valeur |` : une table mesurée sur iPad remplace les valeurs sans toucher au code. `[O]` = observé dans le bundle Desktop/Web, `[iPad]` = provisoire. Table des 14 crans, palettes, tailles de gomme. |
| `sample` | `InputSample` : x, y (pt de page), t (ms), pression, altitude, azimut, roulis, type de pointeur, drapeaux `COALESCED / PREDICTED / ESTIMATED / HOVER`. Conversion `tiltX/tiltY` → altitude/azimut. |
| `filter` | Filtre One-Euro 2D (niveau 0 = aucun filtrage ; 0,3 / 0,6 / 1,0 = interpolation log des bornes), passe-bas de pression. |
| `tool` | `Tool` et `StrokeStyle` (valeurs du modèle), `PenKind` résolu, `Brush` (couleur, largeur, plume, graine, phase de tirets, stabilisation), `Layer` (surligneur < encre < ruban). |
| `stroke` | `StrokeBuilder` : `add` (réels), `add_event` (fusionnés + prédits), `set_predicted` (queue remplacée à chaque événement), prédiction interne si la plateforme n'en donne pas, `update_hold` (ligne droite après 400 ms immobile), `finish` (rattrapage de la position de levée, effilement final). `width_model` par plume, `WidthSmoother` de référence. |
| `outline` | Rééchantillonnage (Hermite pondéré par le temps, contrôles à 0,333 — comme la référence — ou Catmull-Rom centripète pour les points décodés), contour à largeur variable, bouts et jointures ronds, plume elliptique (calligraphie), tirets/points, segments « serrés » remplacés par l'enveloppe convexe exacte de deux plumes. |
| `encoding` | Codec binaire `EncodedCenterPath` / `CustomPath` / `FillPath` octet pour octet (`format-ntb.md` §5) : en-tête `version<<3 | précision` + u16, types 0–7, f16/f32, attributs (multiplicateur de largeur f16, force f16, altitude u8, azimut u8), contrôle du nombre et de la longueur, précision automatique (`bits32` au-delà de ±256). |
| `fit` | `hermite_elements` (référence : une cubique par échantillon), `fit_points` (Schneider, option compacte ~10×), `flatten` (sous-chemins séparés aux moveto), `EncodedStroke` (origine = premier point). |
| `eraser` | `hit_test`, `whole_stroke_hits` (priorité surligneur > ruban > encre), `split_stroke` (découpe de la ligne centrale à la frontière `rayon + largeur/2`). |
| `boolean` | **Gomme partielle exacte** (référence §7) : contour du trait − contour de la gomme (opérations booléennes `i_overlay`, Rust pur, wasm), morceaux regroupés par portion de ligne centrale, phase de tirets continue ; codage des chemins personnalisés / de remplissage (non attribués, pair-impair) ; motif de tirets ∩ chemin personnalisé. |
| `shapes` | Reconnaissance « tracer puis maintenir » : ligne, flèche, triangle, rectangle, carré, losange, polygones réguliers 5–8, étoile, ellipse, cercle ; aimantation angulaire (15°) ; géométrie `nb_model::ShapeGeometry` → polyligne ; poignées et édition ; aire et périmètre ; guides d'alignement (6 ancrages, tolérance ≈ 24 px ÷ √zoom). |
| `connector` | Connecteurs : extrémités cardinales (`Auto` = côté en face), fractionnelles, libres ; routage orthogonal (coudes `BendPin`), courbe, droit ; recalculé depuis les boîtes courantes (suit les objets déplacés) ; extrémités décoratives (8 types du modèle) ; point de libellé. |
| `select` | Touche sur chaque type de géométrie (trait, polygone, contour exact, boîte tournée), tolérance max(largeur, 10 px) ; lasso libre (un point / 2 pt) et rectangle (coupe ou contient, objets verrouillés exclus) ; poignées (coins, côtés, rotation) ; transformations (proportionnelle, rotation par 15° avec ⇧ sinon 1°) ; application à un placement du modèle ; alignements. |
| `tools` | Règle (bords, accroche du trait, angle affiché, 45° suivant, +90°, graduations) ; mesure (8 unités, étalonnage, longueur/aire, étiquette 20 × (texte + 16), couleur du texte selon la luminance) ; vue Zoom (cadre, grossissement, avance automatique et retour à la ligne) ; ruban (9 motifs, 12 tailles [?]) ; réglages du laser ; **surligneur intelligent** : trait `TextLineSource` (fourni par `nb-text` / `nb-pdf`) et calcul des rectangles. |
| `glyphs` | Petite police au trait (chiffres, unités, `°`, `²`) pour les étiquettes du canevas en attendant `nb-text`. |
| `model` | Pont avec **`nb-model`** : encres et placements du modèle → traits en coordonnées de page (`decode_ink` : sous-chemins, chemin personnalisé, remplissage) ; ops `CreateInk` (style map : graine, phase), lot de gomme (`SetDeleted` avant les `CreateInk`), `CreateShape`, `ModifyPlacements` (transformation → origine, rotation, échelle), restyle encres/formes, groupe/dégroupe, ordre z, verrou, duplication. |
| `simplify` | Douglas-Peucker avec contrôle de la largeur et de l'opacité. |
| `laser` | Traînée éphémère qui s'efface (650 ms). |
| `noise` | Bruit de grain du crayon, identique bit à bit au shader WGSL de `nb-render`. |
| `synth` | Traits synthétiques déterministes (stylet simulé 240 Hz) : mots cursifs, spirale, vague, hachures, page de stress. |

## Modèles de plume

| Plume | Largeur | Opacité | Source |
|---|---|---|---|
| Bille (`FixedWidth`, stylo Desktop) | `w × s·(o·l + 1 − l)` : loi vitesse du Desktop (o 0,27→0,6, s 1,3→1,0 selon w, vitesse max 700 u/ms), lissée (1 valeur sur 2, ×0,8…×1,25, moyenne de 4). En pratique ≈ `w × s(w)` : un trait de 2 pt est rendu à 2,58 pt. | 1 | [O] §1.2 |
| Stylo-plume (`VariableWidth`) | `w × f(pression) × (1 − 0,32·vitesse) × effilements` (départ 2,2 w, fin 3 w proportionnelle à la vitesse de levée), même lissage | 1 | [iPad] provisoire |
| Crayon | `w × inclinaison (×3,5 couché) × (0,8 + 0,4 p)` | pression → 0,30…0,95, réduite si couché ; grain 0,15…0,5 au rendu | [O] grain §5.1, reste [iPad] |
| Calligraphie | plume elliptique : grand axe `w`, petit axe `w·max(1 − aplatissement, 0,12)`, angle `NibAngle` (+ roulis figé au début du trait) | 1 | [iPad] |
| Surligneur | comme la bille, couleur `#fff600` α 0,42, sous l'encre | 0,42 | [O] §6 |
| Tirets / points | largeur uniforme `w` ; tirets 2 w / 1 w bouts carrés ; points 0,001 w / 2 w ronds ; phase par sous-chemin | 1 | [O] §4 |
| Ruban, laser | largeur fixe ; laser à opacité dégressive | — | [iPad] |

Valeurs par défaut stockées : force 1,0 (appareil sans pression), altitude π/2, azimut 0 [O].

## Utilisation

```rust
use nb_ink::*;
let c = InkConstants::default();
let mut b = StrokeBuilder::begin(Brush::fountain(&c), &c, &first_sample);
b.add_event(&coalesced, &predicted);   // à chaque événement
b.update_hold(now_ms);                 // à chaque image
let live = b.preview_points();         // stables + prédits → contour en direct
let stroke = b.finish();
let enc = EncodedStroke::encode(&stroke, &c);  // octets EncodedCenterPath
let outline = stroke_outline(&stroke.points, &stroke.brush, &c);
```

## Tests (55)

`cargo test -p nb-ink` (avec `CARGO_TARGET_DIR=…/engine/target-ink`) :

* encodage : exemples A et B de `format-ntb.md` §5.6 relus et réécrits **octet pour octet**,
  quantification altitude/azimut, erreurs (version, type, troncature, nombre d'éléments) ;
* ajustement : aller-retour Hermite (une cubique par échantillon, 19 o/élément, écart < 0,05 pt),
  aller-retour compact (écart ≤ tolérance, largeur conservée), sous-chemins, `bits32` automatique ;
* largeurs : bille constante = `w·s(w)`, pression et effilements du stylo-plume, amincissement
  à la vitesse (souris), crayon pression → opacité et inclinaison → largeur, lissage de référence ;
* contour : aire d'une capsule, calligraphie fine le long de la plume, tirets/points (période,
  bouts carrés), point isolé, **égalité avec la somme de Minkowski exacte** (spirale et zigzag,
  plume ronde et elliptique, grille de 0,15 pt) ;
* gomme : coupe au bon endroit (rayon + demi-largeur), trait manqué / entièrement gommé, bout
  rogné, bord d'un trait épais, priorité surligneur ;
* gomme exacte : coupe en deux avec bord suivant la gomme (aire = capsule − bande), gomme fine le
  long du centre (deux lamelles), second passage sur un chemin personnalisé, aller-retour du
  codage, phase des tirets ; aller-retour par un `nb_model::Note` (`CreateInk` → décodage → lot de
  gomme → deux encres avec chemin personnalisé) et `ModifyPlacements` ;
* formes : reconnaissance des 12 types sur des tracés bruités, gribouillis refusé, flèche et
  aimantation angulaire, poignées d'ellipse, guides, aire/périmètre ;
* connecteurs : routage orthogonal qui suit une boîte déplacée (côtés `Auto`), coude imposé,
  libellé, extrémités, raccourcissement ;
* sélection : touche (trait, forme pleine, boîte tournée), tolérance 10 px, rectangle et lasso
  (verrouillé exclu), poignée de coin proportionnelle, rotation par 15°, alignement ;
* outils : accroche à la règle et angles, unités et étalonnage, avance de la vue Zoom, surligneur
  intelligent sur trois lignes ; transformations affines (décomposition, cisaillement refusé) ;
* filtre (niveau 0 transparent, réduction du tremblement), prédiction remplacée, maintien →
  droite, laser, bruit, couleurs, table de constantes (aller-retour texte, tableau Markdown).

`cargo build -p nb-ink --target wasm32-unknown-unknown` passe ; `cargo clippy -- -D warnings`
propre (natif et wasm).

## Écarts connus avec la référence

* **Erratum de la spec** : dans l'exemple A de `format-ntb.md` §5.6, `00 4a` vaut 12,0 en f16
  (0x4A00), pas 13 ; le test l'indique.
* Gomme partielle : faite comme la référence (soustraction booléenne, `EncodedCustomPath`) mais sur
  des contours aplatis (tolérance 0,015 pt) et non sur des Bézier ; un passage de 260 pt sur la
  page de 10 000 traits coûte ~130 ms (≈ 0,9 ms par trait découpé) : à paralléliser / limiter aux
  segments récents si besoin.
* Formes : la reconnaissance est une heuristique (coins Douglas-Peucker + ajustement d'ellipse) ;
  seuils à régler sur des tracés iPad réels. Courbes à 3 points et flèches à deux traits non
  reconnues. Convention d'origine de l'ellipse (coin haut-gauche) à confirmer.
* Hypothèses `[?]` de `tools` : dimensions de la règle, tailles et motifs du ruban, marges de
  l'avance automatique de la vue Zoom.
* Fusion des sommets à 0,35 et tolérance `min(0,05 w ; 0,25)` : consignées dans la table mais on
  facettise plus finement (0,015 pt) pour rester lisse aux forts zooms.
* Grain du crayon : la référence Web le calcule en espace écran (cellule = largeur de vue / 300) ;
  ici il est ancré dans la page et décalé par la graine (hypothèse iPad à vérifier).
* Toutes les lois `[iPad]` (pression, inclinaison, effilement, stabilisation, calligraphie, ruban,
  laser) sont des hypothèses du spike à remplacer par les mesures du banc.
