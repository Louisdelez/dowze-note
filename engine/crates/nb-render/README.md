# nb-render — rendu GPU de Dowze Note (wgpu 30)

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Rendu des pages et de l'encre sur **wgpu 30** : Metal / Vulkan / D3D12 en natif, **WebGPU** et
**WebGL2** (repli) sur le web. Décision et alternatives : `docs/adr/ADR-003-moteur-encre.md`.

## Ce que fait la crate

| Module | Rôle |
|---|---|
| `mesh` | Tessellation des contours de `nb-ink` : **éventails** pour les morceaux convexes, **lyon** pour chaque morceau courbe. Sommet de 24 o (position, profondeur, couleur, opacité, mode + graine / motif de ruban). Maillages : encre décodée du modèle (`decoded_ink_mesh` : remplissage, chemin personnalisé pair-impair, tirets ∩ chemin personnalisé), **formes** (`shape_mesh` : remplissage, bordure pleine / tirets / points, pointe de flèche), **connecteurs** (route + extrémités), **LOD** (`stroke_mesh_lod`), superpositions (sélection et poignées, lasso, guides, règle graduée avec angle, pastilles de mesure, petite police), laser, anneau de gomme. |
| `renderer` | `Renderer` : **dispositions** paginée (`stack_pages`), sans pages, **tableau blanc infini** (grille de points adaptative ×4, §11.3) ; papier analytique par page ; contenu validé en **tuiles de 512 px** par niveau de zoom ; **niveau de détail** sous 0,75 px/pt ; **blocs image** (rotation, recadrage, miroirs) ; **fonds de page fournis** (`PageBackgroundProvider`, pour `nb-pdf`, mis en cache par page et par échelle 0,5–4 px/pt) ; **couche texte** (`TextLayerProvider` → `GlyphRun`, pour `nb-text`, entre surligneur et encre) ; couche en direct ; `render_view` dans un sous-rectangle (**vue Zoom**) ; MSAA ×4. |
| `store` | Contenu validé sur le GPU par blocs de 65 536 sommets et par couche ; fusion des traits voisins en un `draw_indexed` ; **compactage** automatique d'un bloc fermé quand moins de 50 % de ses sommets sont vivants (copie GPU des sommets, indices reconstruits depuis les indices locaux). Deux pas de profondeur par objet (contour au-dessus du remplissage). |
| `paper` | `Page` (rectangle, marges, papier) et `Paper` (`Flair` lignes / grille / points, espacement, couleurs, épaisseur 0,5, rayon des points 1, `bleeds`, `centered`). Letter 612 × 792 et marges 36 par défaut. |
| `camera` | Zoom (pixels par point), origine, cadrage de page, zoom autour d'un point, transformations page → clip et écran → clip. |
| `offscreen` | Rendu hors écran complet → RGBA → PNG ; décodage PNG et comparaison ; **vignettes** (`render_thumbnail` : plus petit côté ≥ 864 px, Letter → 864 × 1118). |
| `graph` (fonction `graph`, par défaut) | Graphes de fonctions : géométrie `nb-plot` (courbes, axes, graduations, quadrillage, marqueurs) en polylignes épaissies, **étiquettes** mises en page par `nb-text` (`label::LabelShaper`, parley + polices embarquées : lettres, chiffres, π) et remplies en règle non nulle. Image de référence `golden/graph.png` (`tests/graph.rs`, `DOWZE_NOTE_UPDATE_GOLDEN=1` pour la réécrire). |
| `gpu` | Demande d'adaptateur/périphérique ; contexte sans fenêtre (`headless`, natif). |
| `shaders/ink.wgsl` | Encre (alpha prémultiplié), mode « multiplier », grain du crayon (bruit de valeur identique à `nb_ink::noise`), hachures du ruban, papier analytique anticrénelé, composition des tuiles. |

### Union des morceaux d'un trait : test de profondeur

Chaque trait reçoit une profondeur unique (`store::stroke_depth` : couche puis identifiant ; plus
petit = dessus). Tous ses morceaux (morceaux courbes, enveloppes des virages serrés, tirets,
bouts) partagent cette profondeur ; avec le test `Less` et l'écriture de profondeur, chaque
échantillon MSAA n'est écrit **qu'une fois par trait**. On obtient l'union exacte sans la calculer
sur le CPU et sans double mélange des encres translucides (surligneur, crayon). Effet mesuré : le
surligneur sur un mot cursif passait de 190 ms de tessellation lyon (300 contours qui se
chevauchent) à 1,2 ms.

### Tuiles

* Niveau courant = plus petit niveau dont l'échelle ≥ zoom (rendu net, réduction ≤ ×1,41).
* Budget de 6 tuiles rendues par image ; tant que des tuiles manquent, le papier est dessiné
  directement et les tuiles d'autres niveaux déjà en cache sont étirées **sous les trous seulement**.
* Ordre dans une tuile : papier → surligneurs → encre → rubans (le surligneur reste sous l'encre
  quel que soit l'ordre de tracé).
* **Ajout incrémental** : un trait d'encre validé (hors zone de ruban) n'invalide pas les tuiles ;
  il est rendu en MSAA dans une texture intermédiaire puis composé par-dessus la tuile existante.
  Une suppression (gomme, annulation) marque les tuiles « sales » : l'ancien contenu reste affiché
  jusqu'au nouveau rendu (pas de trou).
* Cache LRU de 160 tuiles (1 Mo chacune).

### Couche en direct

`LiveScene` : maillages en repère page ou écran, mélange normal ou « multiplier » (surligneur en
cours de tracé : la référence dessine le trait transitoire opaque puis applique l'opacité ;
« multiplier » donne le même aspect sur l'encre foncée sans calque supplémentaire). Profondeurs
< 0,25, au-dessus du contenu validé.

## Redessin et fonds de page progressifs

* `Renderer::pending_tiles(&camera)` compte **toute** tuile visible à refaire : absente (jamais
  rendue, évincée, autre niveau, seuil LOD changé), « sale » (suppression, annulation, gomme),
  avec des traits ajoutés pas encore composés (rétablissement, nouveau trait), ou dont le fond de
  page est attendu ; plus une unité si la couche texte doit être refaite. Une coquille doit
  redemander une image tant que la valeur est non nulle (test de régression `tests/pending.rs` :
  annulation, rétablissement, changement de LOD, compactage, budget d'une tuile par image).
* `PageBackgroundProvider::request_tile(page, rect, px_per_pt)` → `BackgroundTile::{Ready,
  Pending, None, Unsupported}` : fonds de page **par tuile et non bloquants** (le fournisseur rend
  dans un worker et répond `Pending` ; le moteur redemande à chaque image, dessine le papier en
  attendant et re-rend la tuile à l'arrivée). Le mode est appris **par page** à la première
  réponse : dès que `request_tile` répond autre chose que `Unsupported`, `page_image` n'est plus
  jamais appelée pour cette page (ni en mode tuiles, ni en mode direct, ni pour le papier de
  secours sous les tuiles). En attendant les tuiles, un **aperçu** de la page entière à
  0,25 px/pt (demandé une fois par `request_tile`) sert de repère. `page_image` (page entière,
  synchrone) n'est appelée que pour un fournisseur `Unsupported`, à une échelle plafonnée par
  `RenderOptions::bg_whole_max_scale` (2 px/pt par défaut) et ≤ 4096 px de côté.

## Utilisation

```rust
let mut r = Renderer::new(&device, &queue, format, pick_sample_count(&adapter, format), Page::letter(&c, Flair::Lines), &c);
let m = stroke_mesh(&stroke, &c);
r.add_stroke(id, stroke.brush.layer(), m.bounds.unwrap(), &m.mesh);
let stats = r.render(&surface_view, &camera, &live_scene, now_ms);   // soumet le travail
```

Hors écran : `Offscreen::new(&device, format, size).render(&mut r, &cam, &live, 0.0)` puis
`read_rgba` et `encode_png`.

## Mesures (Radeon Pro 5500M, Metal, MSAA ×4, 2388 × 1668 px, page de 10 000 traits)

Passage sur machine calme (charge moyenne 2 à 4) ; temps = CPU + attente de la fin du GPU.

| Scénario | p50 | p95 |
|---|---|---|
| Page entière, tuiles en cache | 1,1 ms | 1,2 ms |
| Même page sans tuiles (tout redessiné) | 3,5 ms | 4,9 ms |
| Défilement à 200 % | 1,5–1,8 ms | 2,1–2,2 ms |
| Zoom continu ×1 → ×3 → ×1 | 1,4–1,6 ms | 3,5–4,1 ms |
| **Écriture rejouée par-dessus (120 Hz)** | **1,5 ms** | **2,4 ms** |
| Re-rendu à chaud des 20 tuiles visibles | 13,6 ms | 16,6 ms |
| Re-rendu des tuiles à 35 % : **LOD** / complet | **2,3 ms** / 5,9 ms | — |
| Gomme exacte : passage de 260 pt (≈ 145 traits découpés) | 130 ms | 220 ms |

* Mémoire : 106 Mo pour 10 000 traits ; maillages LOD 714 k sommets (28,7 Mo) contre 2,55 M.
* Compactage : supprimer un trait sur deux (4 836) prend 67 ms, déclenche 51 compactages et ramène
  les tampons de 92,7 à 46,6 Mo (74 % de sommets vivants).
* 1re image à froid (envoi de 106 Mo + compilation des pipelines) : 0,9–1,8 s.

## Tests

`cargo test -p nb-render` (tessellation) ; dans `spikes/s2-canvas` (`cargo test`) : comparaison
des 28 images de référence et test GPU « le compactage ne change pas l'image » (3 000 traits, deux
tiers supprimés, écart < 0,1 % des pixels avec un rendu des seuls survivants). `cargo clippy -- -D warnings` propre en
natif et en `wasm32-unknown-unknown`.

## Limites et suites

* L'ordre z entre types d'objets n'est pas entrelacé : papier < fonds < images < surligneurs <
  texte < encre/formes/connecteurs < rubans (le `ZIndex` du modèle n'est respecté qu'à
  l'intérieur d'une couche, par l'identifiant).
* Le texte des libellés de connecteurs et des mesures utilise la petite police au trait ; les
  glyphes réels viendront de `nb-text` via `TextLayerProvider`.
* Tuiles de 512 px (consigne) ; la référence Web utilise 1024 px.
* Profondeur `Depth32Float` : 2²¹ objets par couche avant recyclage des identifiants.
