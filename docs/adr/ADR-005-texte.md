# ADR-005 — Texte riche : parley + fontique, édition sur le CRDT de nb-model, Typst pour les maths

**Français** | [English](../en/adr/ADR-005-texte.md) | [简体中文](../zh-CN/adr/ADR-005-texte.md)

- **Statut** : proposé (phase 1, réalisé dans `engine/crates/nb-text`) ; valeurs iPad à mesurer
- **Date** : 13 novembre 2026
- **Portée** : mise en page et édition du texte tapé (corps de note, zones de texte, cellules de
  tableau), blocs de code, formules, vue « texte seul »
- **Documents liés** : `docs/PLAN_PRODUCTION.md` §3.1 (`nb-text`), §4 (phase 1), §7 (n° 13) ;
  `docs/INVENTAIRE_FONCTIONS.md` §5, §6 ; `docs/specs/ecrans/16-texte.md` ;
  `docs/specs/etats-ui.md` §1.3, §1.8–1.10 ; `docs/specs/constantes-rendu.md` §12, §14 ;
  `docs/ANALYSE_REA.md` §3.2, §5 ; `docs/adr/ADR-002-modele-donnees.md` ;
  `engine/crates/nb-text/README.md`

## Contexte

La couche texte de Notability mélange un éditeur riche (styles, listes, cases, citations, code
coloré en 26 langages, liens, menu « / », raccourcis Markdown), une mise en page de page (texte
paginé, aligné sur les lignes du papier, habillé autour des images), des écritures de droite à
gauche, les émojis et le CJK, des tableaux, des formules LaTeX et une vue « texte seul ». Le
modèle de données existe déjà (`nb-model`, ADR-002) : RGA de caractères, marques de style
ancrées aux identifiants de caractères, styles de paragraphe lus au saut de ligne qui précède,
cases (`UpdateCheckbox`), tableaux. Tout doit tourner sur iPad, Mac, Windows, Linux, Android et
Web (wasm32), et se dessiner dans le canevas wgpu de `nb-render`.

## Décisions

### 1. Mise en page : parley + fontique (et non cosmic-text)

| Option | Pour | Contre | Verdict |
|---|---|---|---|
| **parley 0.13 + fontique (retenu)** | Texte riche natif (styles par plage, exposant/indice par `VerticalAlign`), bidi, mise en forme HarfRust ; coupure de lignes **pilotable ligne par ligne** (`BreakLines` : x, largeur, retour arrière) — exactement ce qu'il faut pour l'habillage et la pagination ; curseurs et sélections bidi (`Cursor`, `Selection`) ; fontique : repli par écriture, polices système sur les 3 OS de bureau, rien sur wasm | API encore jeune (0.x) | Retenu |
| cosmic-text | Mûr, éditeur intégré, rastérisation swash | Styles par « attrs » moins riches (pas d'alignement vertical), largeur de ligne unique par tampon (habillage ligne par ligne impossible sans réécrire la coupure), gestion système `fontdb` à part de nos besoins | Écarté |
| Mise en page maison sur rustybuzz | Contrôle total | Bidi, coupure UAX #14, curseurs : des mois | Écarté |

Une `parley::Layout` **par paragraphe** : chaque paragraphe a son alignement, sa direction, ses
retraits ; un changement ne refaçonne que son paragraphe (cache par empreinte du contenu et du
style). Parley place les glyphes horizontalement (alignement compris) ; **nb-text fixe lui-même
l'ordonnée de chaque ligne**, ce qui donne d'un même mouvement :

- la **pagination** (pages empilées sans espace, comme le modèle ; une ligne qui dépasse la zone
  de texte passe en haut de la page suivante) ;
- l'**alignement sur les lignes du papier** (ligne de base posée sur la grille, deux pas quand
  la police est trop grande — « interligne doublé ») ;
- l'**habillage** : pour chaque ligne, l'intervalle libre le plus large entre les obstacles est
  passé à `BreakLines` (x, largeur) ; si la ligne obtenue est plus haute que prévu et croise un
  autre obstacle, on revient en arrière (`revert`) et on recoupe ; sans place suffisante, la
  ligne passe sous l'obstacle.

### 2. Édition : directement sur le CRDT, sans modèle intermédiaire

`TextEditor` garde l'état d'édition (sélection en rangs visibles + ancres stables sur les
identifiants de caractères pour suivre les éditions distantes, colonne visée, style de saisie,
IME, menus) et émet les ops de `nb-model` (`insert_text`, `delete_text`, `set_char_style`,
`set_paragraph_style`, `set_checkbox`, `ClearStyle`). Après chaque commande, il relit un
instantané (`RichText::paragraphs`). Conséquences :

- un seul modèle, convergence garantie par `nb-model` ; l'éditeur se recale après des ops
  distantes (`sync_remote`) ;
- les marques sont extensibles à droite : le texte tapé hérite du caractère précédent ; quand le
  style voulu diffère (début de paragraphe, ⌘B sur sélection vide, fin de lien), une marque
  corrective est posée dans la même étape d'annulation ;
- **annulation groupée** : les frappes (ou les suppressions) successives séparées de moins de
  **2 s** forment un groupe (`UndoManager::begin_group/end_group`) ; toute autre commande ferme
  le groupe ; les raccourcis Markdown sont une étape à part (annuler rend « # ») ;
- l'état « coché » ne passe que par `SetCheckbox` (marque d'un seul paragraphe) pour qu'une
  nouvelle ligne n'en hérite pas.

Correctif apporté à `nb-model` (additif) : `undo::retain_owned_by` et l'ensemble
`Note::restorers`. Sans lui, « taper a, l'effacer, annuler, annuler » laissait le « a » : la
résurrection émise par l'annulation changeait le tampon du caractère et l'inverse de
l'insertion ne s'en croyait plus propriétaire. Les ops émises par l'annulation et le
rétablissement du site comptent désormais comme les siennes pour les caractères. Trouvé par le
test de propriétés.

### 3. Sortie indépendante du moteur de rendu

`DisplayList` : suites de glyphes (police = octets + indice, taille, coordonnées variables,
couleur, graisse/inclinaison synthétiques) et décorations (rectangles pleins ou arrondis,
traits, ondulations, disques, chemins), dans l'ordre de peinture (fonds, glyphes, traits).
`nb-render` les reçoit par le trait `TextPainter` ; `glyph_outline` donne le contour d'un glyphe
pour la tessellation lyon (ou un atlas). Un rastériseur CPU (tiny-skia + swash, émojis couleur
COLR/sbix/CBDT compris) produit les images de référence.

### 4. Coloration syntaxique : syntect + two-face, regex pure Rust

syntect avec `fancy-regex` (Oniguruma, en C, compliquerait wasm) ; les grammaires de two-face
complètent celles de syntect (TypeScript, Kotlin, Swift, Racket…) : les **26 langages + texte
brut** de la référence sont présents (test). Thème clair défini en code (portées → palette).
Résultats en cache par bloc. tree-sitter-highlight a été écarté : grammaires en C, compilation
wasm32-unknown-unknown laborieuse, 26 grammaires à vendre.

### 5. Maths : moteur de Typst, police Libertinus Math

| Option | Verdict |
|---|---|
| **Typst (typst 0.15, retenu)** | Pur Rust, mise en page TeX de qualité avec la table OpenType MATH (fractions, radicaux, délimiteurs extensibles, matrices, limites), compilé en wasm par typst.app. Coût : ~150 crates, temps de compilation, binaire plus gros (fonctionnalité `math`, désactivable) |
| ReX | Abandonné depuis 2019, police propre, pas de matrices fiables |
| Mise en page maison | Des mois pour approcher TeX |
| KaTeX/MathJax | JavaScript : exclu hors Web |

LaTeX → Typst : convertisseur écrit ici (`math::latex_to_typst`) pour le sous-ensemble courant
(fractions, racines, indices, grandes opérations, matrices, `cases`, `\left…\right`, accents,
alphabets `\mathbb`…, `\text`, espaces). Police : Libertinus Math 7.051 (OFL, version amont avec
table MATH ; la version Google Fonts en est dépourvue). Sortie : glyphes et tracés dans la même
`DisplayList`. **Repli** sans la fonctionnalité `math` (ou si la compilation échoue) :
`MathError`, l'interface affiche la source LaTeX en chasse fixe.

### 6. Polices

Seules des polices libres sont livrées (`fonts/`, licences jointes) : Inter 4.1 (enregistrée
sous « Inter », défaut 14 pt), JetBrains Mono (code, ligatures désactivées), Noto Sans Arabic et
Hebrew (RTL sans système), Libertinus Math. Les polices Desktop propriétaires viennent du
système ou d'un remplaçant métrique. Le repli système (CJK, émojis) passe par fontique ; les
graphèmes en présentation émoji (U+FE0F, ZWJ, drapeaux) visent d'abord une police d'émojis
couleur. Sur le Web, la coquille enregistre ses polices de repli.

## Performances

Note de 50 pages Letter produite par `examples/perf.rs` (560 paragraphes, titres, listes, blocs
de code Rust colorés, gras), `--release`, Intel Core i9-9880H, **machine très chargée** (charge
moyenne 25 à 35 : autres agents en parallèle) — ordres de grandeur :

| Mesure | Résultat |
|---|---|
| Note | 158 571 caractères, 560 paragraphes, 2 169 lignes, **53 pages** Letter |
| Base de polices embarquées | 0,2 ms |
| Instantané complet du champ (`RichText::paragraphs`) | 26 ms (35 ms sous forte charge) |
| Mise en page à froid (façonnage de tous les paragraphes) | **113 ms** (140 à 170 ms sous forte charge) |
| Mise en page à chaud (tout en cache) | 1,2 ms |
| Frappe : ops + instantané tenu à jour localement | 0,02 ms |
| Frappe : remise en page de la note entière | p50 **0,95 ms**, p95 1,07 ms |
| **Frappe : total** | p50 **0,97 ms**, p95 **1,09 ms** |

Deux optimisations ont été nécessaires (première mesure : 67 ms par frappe) :

1. l'instantané n'est plus relu après une frappe ou un effacement local : l'éditeur le tient à
   jour (`FieldSnapshot::apply_insert` / `apply_delete`). Le style hérité est celui du caractère
   précédent, sauf si une marque se termine juste après lui (fin de lien, d'effacement de
   style) ou en début de paragraphe : on relit alors le champ. Le test de propriétés vérifie
   après chaque commande que l'instantané est identique au modèle ;
2. les éléments d'affichage de chaque ligne sont calculés une fois par paragraphe façonné et
   partagés (`DisplayItem::Group`, décalé de la position de la ligne) : la liste d'affichage
   d'une note de 53 pages se reconstruit en 0,2 ms. `nb-render` peut garder la géométrie de
   chaque groupe en cache par pointeur.

La remise en page après une frappe ne refaçonne qu'un paragraphe ; le reste est le
replacement vertical des 2 169 lignes (0,7 ms). Une ouverture de note paie la mise en page à
froid (113 ms pour 53 pages) : à terme, ne façonner d'abord que les pages visibles.

### Taille du module wasm

Façade `cdylib` minimale, `wasm32-unknown-unknown`, `--release`, `opt-level = "s"`, LTO :

| Fonctionnalités | `.wasm` | gzip -9 |
|---|---|---|
| polices embarquées + coloration (sans `math`) | 7,3 Mo | 3,7 Mo |
| défaut (avec `math` : Typst) | 33,2 Mo | 12,1 Mo |

Les polices embarquées pèsent 3,4 Mo à elles seules ; Typst ajoute ~26 Mo (bibliothèque
standard, données ICU, grammaires de syntect en double). **Sur le Web, `math` doit être un
second module chargé à la demande** (ou les formules rendues côté serveur), et les polices
servies à part plutôt qu'incluses. Les deux variantes compilent ; l'exécution de Typst dans
un navigateur n'a pas encore été vérifiée ici (pas de banc wasm).

### Polices chargées à l'exécution (avenant du 14 novembre 2026)

Le module Web principal dépassait son budget de 7 Mo à cause des polices embarquées
(3,4 Mo bruts, ≈ 1,9 Mo gzip). Décision :

- fonctionnalité `embedded-fonts` (défaut, natif) ; le Web la retire (nb-text, nb-render,
  nb-pdf et nb-app ont chacun une fonctionnalité `embedded-fonts` qui se propage) ;
- sans elle, seul un **repli minimal** est inclus : Inter instancié (wght 400, opsz 14), ASCII,
  Latin-1, π et quelques signes, 15,7 Ko gzip — mêmes chasses qu'Inter, donc pas de saut de mise
  en page à l'arrivée des vraies polices ;
- **registre global** de polices (`nb_text::fonts`) : la coquille enregistre des **paquets**
  (`latin` requis, puis `mono`, `extended`, `arabic`, `hebrew`, `math`) produits par `hb-subset`
  (`fonts/web/build.sh`), ou des polices de repli par écriture (CJK, émojis). Chaque moteur
  (texte, étiquettes, formules, export) se resynchronise à son prochain usage et vide ses caches ;
- **invalidation** : `fonts_generation()` change à chaque enregistrement ; `nb-app` compare la
  génération dans `CanvasView::sync` et reconstruit couche texte, graphes et tuiles ;
- **export** : `fonts_ready()` (aussi `nb_pdf::export::fonts_ready()`) ; `PdfService::export`
  refuse tant que le paquet `latin` manque.

Le paquet `latin` pèse 244 Ko gzip (romain + italique, axe `wght` conservé, `opsz` instancié à
14 : −30 %) ; le reste est chargé à la demande (`missing_packs`, `external_scripts`). Les
sous-ensembles sont des polices OFL dérivées sans changement de nom de famille interne : la
famille d'enregistrement (« Inter », « Inter Extended ») est fixée par le code.

## Conséquences

- Un seul moteur de texte pour toutes les plateformes et pour la vue texte seul, la recherche,
  le compteur de mots, l'export.
- `nb-render` n'a qu'à dessiner une liste de glyphes et de décorations.
- La fonctionnalité `math` pèse sur la compilation ; elle reste séparable.

## Suites

1. Mise en page à l'ouverture limitée aux pages visibles (façonnage paresseux du reste) ;
   instantané incrémental aussi pour Entrée, collage et éditions distantes.
2. Mesurer sur iPad : ligne de base sur les lignes du papier, tailles des puces et cases, marges
   des blocs de code, comportement exact de Maj+Entrée et de l'habillage (un ou deux côtés).
3. Correcteur : implémentations NSSpellChecker / ISpellChecker / Hunspell / navigateur.
4. Habillage sur contour d'image (pas seulement rectangle) ; césure.
5. Conversion des marques `.ntb` (`nb-ntb`) : correspondance des attributs de paragraphe.
