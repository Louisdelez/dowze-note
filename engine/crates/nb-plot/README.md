# nb-plot — traceur de fonctions

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Écran 37 (`docs/specs/ecrans/37-editeur-graphe.md`) : jusqu'à deux fonctions de `x`, bornes
automatiques ou imposées, points remarquables, garde d'asymptote, échantillonnage adaptatif,
unités en π, mode « courbe seule ». Rust pur, seule dépendance `serde` : compile pour
`wasm32-unknown-unknown`.

```rust
let mut spec = nb_plot::GraphSpec::of(&["f(x) = x^2", "y = 2x + 3"]);
spec.x_range = Some((-5.0, 5.0));          // sinon automatique
let g = nb_plot::plot(&spec)?;             // polylignes + étiquettes + points remarquables
```

## Modules

| Module | Rôle |
|---|---|
| `expr` | Analyseur maison : `+ - * / ^ **`, `!`, `|x|`, multiplication implicite (`2x`, `2(x+1)`, `(x+1)(x-1)`, `3sin x`, `xsinx`), Unicode (`× · ÷ − √ π ² ³ ⁻¹`), constantes (`pi`, `e`, `tau`, `phi`), 23 fonctions d'une variable et 6 de deux (`min`, `max`, `mod`, `root`, `logb`, `atan2`), `sin^2 x`, `sin^-1 x`, formes `expr`, `y = …`, `f(x) = …`. Erreurs avec position. |
| `latex` | LaTeX de la reconnaissance → expression : `\frac`, `\sqrt[n]`, `^{}`, `\left( \right)`, `\cdot`, `\sin`, `\log_{b}`, `\operatorname`. |
| `analysis` | Échantillonnage adaptatif (subdivision tant que le milieu s'écarte de la corde de plus de 0,15 pt, profondeur 14, budget de 40 000 évaluations), bords de domaine resserrés par dichotomie (`sqrt`, `ln`), coupure aux pôles et aux sauts (`floor`, `mod`) ; racines (changements de signe + bissection, racines doubles par minimum de |f|, pôles écartés), extremums (section dorée), intersections (racines de f − g), asymptotes verticales. |
| `lib` | `GraphSpec` (ce qui est **stocké** pour la réédition, sérialisable), bornes automatiques (x : ±10 ou ±2π, élargi jusqu'à ±100 pour montrer des points remarquables isolés ; y : percentiles 2–98 % pour ne pas être écrasé par les asymptotes, axe des x inclus s'il est proche), graduations 1-2-5 ou en π/k, quadrillage, axes, étiquettes, marqueurs, découpe Liang–Barsky à la zone de tracé. |

## Sortie

`Graph` : `polylines` (points en pt, origine en haut à gauche, y vers le bas, couleur RGBA,
largeur, rôle `Grid | Axis | Tick | Curve(i) | Marker`), `labels` (texte, ancrage, taille),
`key_points` (racines, minimum/maximum si une seule fonction, intersections si deux),
`asymptotes`, bornes effectives. `label_box` donne la boîte estimée d'une étiquette ; la
fonction `model` convertit les paramètres du modèle (`GraphState` ↔ `GraphSpec`). Le graphe placé est une entité du modèle
(`EntityBody::Graph`, paramètres éditables) ; `nb-render::graph` dessine cette géométrie avec
des étiquettes `nb-text` (lettres, π), `nb-app::graph` l'insère et la modifie.

## Tests

`cargo test -p nb-plot` : 23 tests (analyseur, LaTeX, racines dont doubles et sur `tan`,
extremums, intersections, asymptotes de `1/(x−1)`, `1/x²`, `tan`, garde d'asymptote sans
segment vertical, bord de domaine de `sqrt`, budget sur `sin(1/x)`, escalier `floor`, bornes
imposées et invalides, plus de deux fonctions refusé, mode courbe seule, JSON aller-retour,
étiquettes π, temps de calcul).

## Limites

- Fonctions de `x` seulement (pas de courbes implicites, paramétriques ni polaires — absentes
  de la référence).
- Étiquettes des points remarquables : placées sans chevauchement (intersections, puis
  extremums, puis racines ; huit positions autour du point ; une étiquette sans place libre
  dans le cadre est omise, le marqueur reste). Largeur estimée (0,56 corps par caractère), pas
  mesurée.
- Bornes par défaut, quadrillage et style des points remarquables de l'original : non
  documentés (écran 37 §9), valeurs Dowze Note.
