# nb-text — texte riche de Dowze Note : mise en page et édition

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

`nb-text` met en page et édite le texte tapé d'une note : corps de la note (paginé ou sans
pages), zones de texte, cellules de tableau, formules LaTeX et vue « texte seul ». Il
correspond à la ligne `nb-text` du plan (`docs/PLAN_PRODUCTION.md` §3.1) et à la « couche texte
complète » de la phase 1 (§4, fonction difficile n° 13). Décisions : `docs/adr/ADR-005-texte.md`.

Le texte **vit dans `nb-model`** (RGA de caractères, marques de style ancrées aux caractères,
styles de paragraphe lus au saut de ligne qui précède, cases, tableaux et cellules). Ce crate ne
duplique pas le modèle : il en lit des instantanés et émet des ops avec les aides d'édition de
`Note`.

```text
src/
  style.rs      valeurs par défaut (Inter 14, #171a20, liens #4278ff), styles prédéfinis,
                tailles 8…72 et bornes 4–144, polices Desktop, zone 240×120 (3,10,5,5), thème
  fonts.rs      polices embarquées (OFL) + système (fontique), piles de familles, repli
  snapshot.rs   instantané d'un champ : paragraphes stylés, rangs ↔ octets UTF-8
  layout.rs     mise en page parley : styles, listes et numéros, cases, citations, blocs de
                code, bidi, lignes du papier, habillage, pagination, cache par paragraphe
  display.rs    sortie indépendante du moteur de rendu (glyphes positionnés, décorations),
                trait TextPainter (accroche de nb-render), contours de glyphes
  geometry.rs   toucher → position, curseur, rectangles de sélection, flèches (bidi, colonne)
  editor.rs     TextEditor : sélection, saisie, IME, annulation groupée (2 s), raccourcis
                Markdown, menus « / » et « : », mise en forme, liens, clavier, collage
  highlight.rs  coloration syntaxique (27 entrées : 26 langages + texte brut)
  clipboard.rs  fragment riche (JSON Dowze Note), texte brut, HTML, Markdown
  html.rs       export HTML, import HTML tolérant (navigateurs, Word, Google Docs)
  markdown.rs   import (pulldown-cmark) et export Markdown
  slash.rs      menus « / » (9 commandes, filtre flou) et « : » (émojis)
  find.rs       recherche (casse, accents, mot entier) et remplacement
  spell.rs      accroche du correcteur de la plateforme, cache par paragraphe
  table.rs      tableaux : lecture, mise en page des cellules, axes, tailles, en-tête
  math.rs       LaTeX → syntaxe mathématique Typst → glyphes et tracés (Libertinus Math)
  textbox.rs    zones de texte : taille fixe, hauteur auto, largeur ajustée au texte
  textonly.rs   vue texte seul, ordre de lecture, compteur de mots, éligibilité
  raster.rs     rendu CPU de référence (tiny-skia + swash) pour les images de test
fonts/          Inter, JetBrains Mono, Noto Sans Arabic/Hebrew, Libertinus Math + licences OFL
golden/         images de référence (inspectées à l'œil)
```

## Utilisation

```rust
use nb_model::op::BODY_TEXT;
use nb_model::prelude::*;
use nb_text::{layout::Flow, style::LETTER, TextEditor, TextEngine};

let mut note = Note::new(NoteHeader::default(), SiteId(1));
note.append_page();
let mut engine = TextEngine::default();          // polices embarquées + système
let mut ed = TextEditor::new(&note, BODY_TEXT);
ed.insert_text(&mut note, "# ", 0);              // raccourci Markdown → Titre 1
ed.insert_text(&mut note, "Chapitre 1", 50);
let flow = Flow::paged(LETTER, 36.0);            // 612 × 792, marges 36
let layout = engine.layout(ed.snapshot(), &flow, &ed.overlay());
let caret = layout.caret_rect(ed.selection.caret_pos(), 1.5);
// nb-render : layout.display.paint(&mut mon_peintre) ; tests : raster::render_png(...)
```

Boucle d'une coquille : événement → `TextEditor` (clavier `handle_key`, pointeur
`pointer_down/drag/up`, IME `set_preedit/commit_preedit`, presse-papiers `copy/paste`) →
`engine.layout(snapshot, flow, overlay)` → `display` + géométrie du curseur. Les ops distantes
sont suivies d'un `sync_remote` (la sélection suit les caractères). Les horodatages (`now`, en
ms) viennent de l'hôte : le crate n'a ni horloge ni fil.

## Ce qui est couvert

| Domaine | Détail |
|---|---|
| Styles de caractère | gras, italique, souligné, barré, surlignage, couleur, police, taille, exposant, indice (taille × 0,7), code en ligne (chasse fixe + fond), lien (`#4278ff` souligné) |
| Paragraphes | alignement (naturel, gauche, centre, droite), interligne, retraits (8 niveaux, 24 pt), direction (naturelle, LTR, RTL) |
| Listes | puces (●, ○, ■ selon le niveau), numéros (1., a., i. selon le niveau ; compteurs remis à zéro par un paragraphe non numéroté ou une autre liste au même niveau), cases (cochées : coche blanche sur bleu, texte atténué) ; marqueurs à droite en RTL |
| Blocs | citations (barre verticale), blocs de code (fond arrondi, chasse fixe, sans ligatures, coloration, informations pour le sélecteur de langage et le bouton Copier) |
| Écritures | bidi complet (parley), arabe et hébreu embarqués, CJK et émojis couleur par les polices du système, graphèmes respectés par le curseur et l'effacement |
| Flux | largeur, pagination (pages empilées sans espace, marges), sans pages, lignes du papier (ligne de base sur la grille, deux pas si la police est trop grande), habillage autour de rectangles (segment le plus large ou passage dessous) |
| Zones de texte | 240 × 120 par défaut, marges (3, 10, 5, 5), hauteur auto, largeur ajustée au texte, débordement en taille fixe |
| Édition | curseur et sélection (caractère, mot, ligne, paragraphe ; Maj ; colonne visée), poignées tactiles, IME, annulation groupée par 2 s, Markdown (`#`, `##`, `###`, `-`, `*`, `1.`, `[]`, `[x]`, `>`, ```` ``` ````, ```` ```langage ```` + Entrée), Entrée/Retour arrière dans les listes, Maj+Entrée dans une citation, Tab/Maj+Tab, menu « / », menu « : », raccourcis ⌘B/I/U, ⌘⇧X, ⌘., ⌘,, ⌘K, ⌘⇧C, ⌘E, ⌘A/Z/⇧Z/C/X/V/⇧V/F |
| Presse-papiers | format riche Dowze Note (`application/x-dowze-note-rich-text+json`), HTML, Markdown, texte brut ; « coller en adaptant le style » |
| Recherche | occurrences dans un champ ou toute la note, casse/accents/mot entier, suivante/précédente, remplacer tout (une étape d'annulation) |
| Tableaux | lignes, colonnes, largeurs, hauteurs (agrandies au contenu), en-tête, insertion/suppression d'axes, cellules éditables, toucher, bordures de redimensionnement |
| Maths | LaTeX → Typst (fractions, racines, indices, sommes, intégrales, matrices, cas, `\left…\right`, accents, alphabets, `\text`) |
| Texte seul | sections dans l'ordre de lecture (corps, puis blocs de haut en bas), colonne de 640 pt, compteur de mots, éligibilité |

## Polices

| Fichier | Rôle | Licence |
|---|---|---|
| `InterVariable.ttf`, `InterVariable-Italic.ttf` (4.1) | texte par défaut (enregistrées sous « Inter ») | SIL OFL 1.1 (`Inter-OFL.txt`) |
| `JetBrainsMono.ttf`, `JetBrainsMono-Italic.ttf` (2.304) | code | SIL OFL 1.1 |
| `NotoSansArabic.ttf`, `NotoSansHebrew.ttf` | droite à gauche sans polices système (Web, tests) | SIL OFL 1.1 |
| `LibertinusMath-Regular.otf` (7.051) | formules (table OpenType MATH) | SIL OFL 1.1 |
| `web/*.ttf` | sous-ensembles HarfBuzz des polices ci-dessus (paquets Web, repli minimal) | SIL OFL 1.1 (Inter et JetBrains Mono ne déclarent pas de nom de police réservé : sous-ensembles autorisés sous le même nom) |

Les dix autres polices Desktop (Arial, Times New Roman, Courier New, Verdana, Tahoma, Trebuchet
MS, Georgia, Comic Sans MS, Helvetica, Calibri) sont propriétaires : elles viennent du système
quand il les a, sinon d'un remplaçant métrique s'il est installé (Liberation, Arimo, Tinos,
Cousine, Carlito), sinon d'Inter. Sur le Web, la coquille sert les polices de repli CJK et
émojis à la demande et les enregistre avec `FontSystem::register_font` /
`add_script_fallback`.

## Polices chargées à l'exécution (Web)

Sans la fonctionnalité `embedded-fonts` (défaut : activée), le binaire ne contient que la
police de repli `fonts/web/DowzeNoteFallback.ttf` (Inter instancié wght 400, ASCII + Latin-1 + π et
quelques signes, **15,7 Ko gzip**). La coquille charge les paquets et les enregistre ;
l'enregistrement est global au module, donc vu par tous les moteurs (texte, étiquettes de
graphes, export PDF) :

```rust
use nb_text::fonts::{self, FontPack};
fonts::register_pack_font(FontPack::Latin, bytes);          // une fois par fichier du paquet
fonts::register_fallback_font(cjk_bytes, &["Hani", "Hira", "Kana"]);
fonts::fonts_generation();   // change à chaque enregistrement → redessiner
fonts::fonts_ready();        // paquet latin présent (avant un export PDF)
fonts::missing_packs(text, has_code); fonts::external_scripts(text);
fonts::web_pack_manifest();  // JSON : paquets, fichiers, écritures
```

Chaque `TextEngine` se resynchronise au début de `layout` et vide ses caches si des polices
sont arrivées ; `LabelShaper` et `MathRenderer` font de même. Le repli ayant les mêmes chasses
qu'Inter, le latin ne se remet pas en page à l'arrivée du paquet `latin`.

Paquets (`fonts/web/`, régénérés par `fonts/web/build.sh` avec `hb-subset`) :

| Paquet | Fichiers | Brut | gzip -9 | brotli 11 |
|---|---|---|---|---|
| repli (inclus) | `DowzeNoteFallback.ttf` | 32 Ko | 16 Ko | 14 Ko |
| `latin` (requis) | `Inter-Latin.ttf` + `-Italic` (latin de base, Latin-1, étendu A/B, ponctuation, `opsz` instancié) | 516 Ko | 244 Ko | 209 Ko |
| `mono` | `JetBrainsMono-Latin.ttf` + `-Italic` | 293 Ko | 145 Ko | 130 Ko |
| `extended` | `Inter-Extended.ttf` + `-Italic` (grec, cyrillique, vietnamien, symboles) | 927 Ko | 494 Ko | 410 Ko |
| `hebrew` | `NotoSansHebrew.ttf` | 113 Ko | 71 Ko | 62 Ko |
| `arabic` | `NotoSansArabic.ttf` | 845 Ko | 454 Ko | 370 Ko |
| `math` | `LibertinusMath-Regular.otf` | 589 Ko | 452 Ko | 383 Ko |

Premier affichage d'une note latine : repli inclus (16 Ko) + `latin` (244 Ko gzip) au lieu de
1,9 Mo gzip embarqués. CJK et émojis ne sont pas livrés (taille) : la coquille sert ses
polices (ex. Noto Sans CJK par écriture, Noto Color Emoji) et les enregistre avec
`register_fallback_font`.

## Tests

```text
CARGO_TARGET_DIR=target-text cargo test -p nb-text                     # unitaires + intégration
UPDATE_GOLDEN=1 CARGO_TARGET_DIR=target-text cargo test -p nb-text --test golden --test blocks
CARGO_TARGET_DIR=target-text cargo clippy -p nb-text --all-targets -- -D warnings
CARGO_TARGET_DIR=target-text cargo build -p nb-text --target wasm32-unknown-unknown
CARGO_TARGET_DIR=target-text cargo run --release -p nb-text --example perf
```

| Fichier | Contenu |
|---|---|
| `src/*` (unitaires) | styles et bornes, polices, instantanés, numéros, coloration (27 grammaires présentes), HTML et Markdown (aller-retour), menus, recherche, correcteur, conversion LaTeX |
| `tests/golden.rs` | styles, listes/citations/code, bidi, lignes du papier + habillage, IME + fautes |
| `tests/blocks.rs` | tableaux, formules, zones de texte, vue texte seul, pagination, cache ; CJK + émojis (macOS) |
| `tests/editor.rs` | annulation groupée, ⌘B sur sélection vide, Markdown, listes, menus, presse-papiers, IME, graphèmes, liens, recherche, géométrie (aller-retour toucher ↔ curseur, haut/bas), cases, éditions distantes, RTL, correcteur |
| `examples/perf.rs` | mesures (note de 53 pages, frappe) |
| `tests/props.rs` | proptest : 256 suites de 1 à 80 commandes (frappe, Entrée, effacements, déplacements, sélection, styles, listes, collage, IME, touches, clics, annuler/rétablir) ; après chaque pas, instantané = modèle, sélection valide, mise en page couvrant tout le champ, curseur fini ; à la fin, tout s'annule jusqu'au champ vide |

Images de référence (`golden/`, échelle 2) : `styles`, `lists_quotes_code`, `bidi`,
`paper_lines_wrap`, `preedit_spelling`, `table`, `math`, `text_only` (comparées à 0,2 % de
pixels près, tolérance 24 par canal) ; `system_cjk_emoji` est réécrite à chaque passage sur
macOS (polices du système) et sert à l'inspection.

## Chiffres mesurés

`examples/perf.rs`, `--release`, Intel Core i9-9880H, machine partagée avec d'autres agents
(ordres de grandeur ; détail dans `docs/adr/ADR-005-texte.md`) :

| Mesure | Résultat |
|---|---|
| Note de test | 158 571 caractères, 560 paragraphes (titres, listes, code Rust coloré, gras), 2 169 lignes, 53 pages Letter |
| Mise en page à froid | 113 ms |
| Mise en page à chaud | 1,2 ms |
| Frappe au milieu de la note (ops + instantané + remise en page complète) | p50 0,97 ms, p95 1,09 ms |
| Instantané complet du champ (relu seulement après Entrée, collage, ops distantes) | 26 ms |

## Changement apporté à `nb-model`

`undo::retain_owned_by` (nouvelle fonction, `retain_owned` inchangée) et un ensemble privé
`Note::restorers` : les ops émises par l'annulation et le rétablissement d'un site comptent
comme les siennes pour la pierre tombale d'un caractère. Corrige « taper a, l'effacer,
annuler, annuler » qui laissait le « a » (trouvé par `tests/props.rs`).

## Limites connues

- Habillage : un seul segment par ligne (le plus large), pas de texte des deux côtés d'un
  objet centré. Rectangles seulement (pas de contour d'image détouré).
- Lignes du papier : la ligne de base est posée à `baseline_offset` au-dessus de la ligne ; la
  valeur iPad est à mesurer.
- Paragraphe vide : sa hauteur suit le style de saisie seulement s'il porte le curseur.
- Recherche : pas de correspondance à cheval sur deux paragraphes ; repli des accents limité au
  latin courant.
- Maths : l'alignement `&` dans `cases` et `aligned` reste approximatif ; commandes LaTeX
  inconnues rendues en texte (avertissement renvoyé par `latex_to_typst`).
- Polices du système absentes sur le Web : la coquille doit fournir CJK et émojis.
- Taille wasm (release, LTO) : 7,3 Mo sans `math` (3,7 Mo gzip), 33 Mo avec Typst (12 Mo
  gzip) : charger les maths dans un second module sur le Web. Exécution wasm non testée
  (compilation seulement).
- Pas de césure ; pas de justification (absente de la référence).
