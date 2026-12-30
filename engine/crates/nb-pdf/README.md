# nb-pdf — le PDF dans Dowze Note

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Tout ce qui touche au PDF (`docs/PLAN_PRODUCTION.md` §3.1, phase 1 « PDF ») : rendu en tuiles à
tout zoom, texte avec boîtes de caractères, plan, liens, formulaires, PDF protégés, import dans une
note (`nb-model`), opérations du gestionnaire de pages, export fidèle (krilla), export en images,
conversion Office → PDF. Décision et alternatives : `docs/adr/ADR-006-pdf.md`.

Le crate produit et consomme les types de `nb-model` (`PageBackground`, `PdfPageSource`,
`PdfLayout`, `Payload::CreatePages` / `ModifyPages` / `SetPdfField`…) ; il ne duplique pas le modèle.

```text
src/
  backend/mod.rs     trait PdfBackend / PdfDocument, PageInfo, Bitmap (RGBA prémultiplié), RenderRequest,
                     CancelToken, PasswordPrompt + open_with_prompt, default_backend()
  backend/hayro.rs   moteur 100 % Rust (hayro 0.9, vello_cpu) ; texte par un Device qui relève les glyphes
  backend/pdfium.rs  moteur pdfium (pdfium-render 0.9, bibliothèque dynamique) sur un fil « acteur »
  backend/cache.rs   DocumentCache : documents par asset, LRU borné, variantes remplies (formulaires)
  structure.rs       boîtes, /Rotate, plan, liens, champs (hayro-syntax, commun aux deux moteurs)
  text.rs            TextPage : caractères + boîtes, lignes, recherche, sélection, mot, surligneur aimanté
  geom.rs            Affine, RectF, quarts de tour, placement selon LayoutBehavior
  tiles.rs           tuiles 512 px, niveaux 2^(n/2), TileRenderer (fils, priorités, annulation), TileCache LRU
  night.rs           inversion « mode nuit » au rendu (négatif ou luminance)
  forms.rs           remplissage (/V, /AS, /AP), aplatissement des annotations, déchiffrement (lopdf)
  import.rs          import PDF → CreatePages, « Ajouter de l'espace », pivoter / supprimer / déplacer /
                     copier-coller le fond, images en pages, plan rapporté aux pages de la note
  export/mod.rs      note → PDF (krilla) : papier, pages PDF vectorielles, encre, formes, blocs, liens, plan, PDF/A
  export/ink.rs      contours nb-ink → chemins ; formes ; flèches
  export/text.rs     trait TextLayout (contrat pour nb-text) + BasicTextLayout (secours, une police)
  export/images.rs   PNG / JPEG par page ; crochet PageRasterizer (nb-render hors écran)
  office.rs          Office → PDF par `soffice --headless` (fonction `office`, postes de travail)
tests/               render.rs, roundtrip.rs, perf.rs ; common/ = générateurs de PDF (krilla + lopdf)
golden/              images de référence (PNG) produites et vérifiées par les tests
```

## Moteurs

| Plateforme | Moteur par défaut | Secours |
|---|---|---|
| macOS x86_64 / arm64, Windows, Linux | pdfium (dynamique) | hayro si la bibliothèque manque |
| Android | pdfium (`libpdfium.so` dans l'APK, `jniLibs/<abi>/`) | hayro |
| iOS / iPadOS | pdfium **statique** (fonction `pdfium-static`, `.xcframework`) | hayro |
| Web (`wasm32-unknown-unknown`) | hayro | — |

`default_backend()` choisit pdfium s'il est compilé et que sa bibliothèque se charge, sinon hayro.
Les deux moteurs rendent dans le **même espace** (« page rendue » : origine en haut à gauche de la
CropBox visible, y vers le bas, `/Rotate` appliqué) et partagent la lecture de structure
(`structure.rs`) : plan, liens et champs sont identiques partout.

pdfium n'est pas réentrant : un fil dédié possède la bibliothèque et les documents, les autres fils
lui envoient des messages (`PdfiumDocument` est `Send + Sync`). hayro est réentrant : les fils de
tuiles rendent en parallèle.

### Obtenir pdfium (non versionné dans le dépôt)

Binaires précompilés de **bblanchon/pdfium-binaries** (compilés depuis les sources Chromium ;
pdfium est sous BSD-3-Clause, ses dépendances tierces — FreeType, libjpeg-turbo, zlib, ICU… —
sous licences permissives listées dans l'archive). Version figée : **chromium/8125**, celle
qu'attend `pdfium-render 0.9.5` (fonction `pdfium_latest` = `pdfium_8125`).

```text
crates/nb-pdf/scripts/fetch-pdfium.sh <plateforme>     # → crates/nb-pdf/vendor/pdfium/<plateforme>/
```

| Cible | Archive | Fichier livré | Où l'embarquer |
|---|---|---|---|
| macOS x86_64 | `pdfium-mac-x64.tgz` | `lib/libpdfium.dylib` | `DowzeNote.app/Contents/Frameworks/` (signé avec l'app) ; universel : `lipo -create` avec arm64 |
| macOS arm64 | `pdfium-mac-arm64.tgz` | `lib/libpdfium.dylib` | idem |
| Windows x64 / arm64 | `pdfium-win-x64.tgz`, `pdfium-win-arm64.tgz` | `bin/pdfium.dll` | à côté de `DowzeNote.exe` (paquet Velopack) |
| Linux x64 / arm64 | `pdfium-linux-x64.tgz`, `pdfium-linux-arm64.tgz` | `lib/libpdfium.so` | `lib/` à côté de l'exécutable (AppImage, Flatpak) |
| Android | `pdfium-android-arm64.tgz`, `-arm`, `-x64`, `-x86` | `lib/libpdfium.so` | `app/src/main/jniLibs/<abi>/` |
| iOS | `pdfium-ios-device-arm64.tgz`, `pdfium-ios-simulator-arm64.tgz` | bibliothèque statique | lien statique (`--features pdfium-static`, `xcframework`) : l'App Store refuse les `.dylib` hors framework |

Recherche à l'exécution (`backend::pdfium::library_candidates`) : chemin explicite, variable
`PDFIUM_DYNAMIC_LIB_PATH` (fichier ou dossier), dossier de l'exécutable, `../Frameworks`, `../lib`,
`lib/`, répertoire courant, bibliothèques du système. Sur le web, pdfium n'est **pas** utilisé (les
builds wasm de pdfium ont un tas non extensible ou pèsent plusieurs Mo) : hayro suffit.

## Conventions avec le modèle

* **Pages PDF** (`format-ntb.md` §6.4) : un import émet **un `CreatePages` par plage** de pages PDF
  consécutives de même taille (un PDF homogène de 1 000 pages = une op). `PdfPageSource` :
  `page_offset` = première page, `pages_consumed` = nombre de pages, `crop_boxes` = une taille par
  page, `total_pages`. La page affichée est `NoteState::pdf_page_index` (rang tenu par le modèle).
  Toute modification de fond (pivoter, coller) vise **une** page avec une source d'**une** page.
* **`LayoutBehavior`** (`geom::placement`) : la boîte de référence (CropBox visible ; MediaBox pour
  `DownscaleMaxBox`) est ajustée dans la page de note, proportions gardées, centrée ;
  `FitCropBox` (défaut) agrandit ou réduit, `Downscale*` ne fait que réduire. À l'import, la page
  de note prend la taille de la boîte : les trois modes coïncident jusqu'à ce que la page change de
  taille (fond collé ailleurs, gabarit). La rotation de page (`quarter_turns`) s'applique après.
* **Pivoter** : `quarter_turns ± 1`, taille affichée échangée ; les entités de la page et les
  extrémités libres des connecteurs **suivent** (origine transformée, rotation ± π/2). Annulable en
  une étape ; l'annulation rend aussi le bon rang PDF.
* **« Ajouter de l'espace »** (Aucun, Gauche, Droite, Les deux) : la CropBox/MediaBox de chaque page
  est élargie dans un PDF dérivé (lopdf) qui devient l'asset ; largeur par défaut 0,5 × la page
  (valeur Notability inconnue, `07-import.md` question 1).
* **PDF protégés** : `open_with_prompt` demande le mot de passe (crochet `PasswordPrompt`, 5 essais,
  annulation possible). À l'import, l'asset stocké est **déchiffré** : rendu et export n'en ont plus
  besoin. (Notability refuse ces fichiers ; Dowze Note les accepte après saisie.)
* **Formulaires** : les valeurs sont dans la note (`SetPdfField`, LWW par (asset, nom complet)).
  `forms::note_values` les lit, `forms::fill` dérive un PDF rempli (`/V`, `/AS`, apparences
  régénérées en Helvetica WinAnsi, `/NeedAppearances`) ; `DocumentCache::get_filled` le met en cache
  pour les tuiles. Types : texte (une ou plusieurs lignes), case à cocher, radio, liste / liste
  déroulante ; boutons poussoirs et signatures en lecture seule.
* **Mode nuit** : `Inversion::Full` (négatif) ou `Luminance` (teinte conservée), appliquée aux
  tuiles de fond PDF seulement (les images importées ne sont pas inversées, §7 de l'inventaire).

## Tuiles

```rust
let doc = cache.get(&asset_hash)?;                                    // DocumentCache
let pdf_page = state.pdf_page_index(page_id).unwrap();
let src = TileSource::for_page(doc, pdf_page, &background, Inversion::None)?;
let level = level_for_zoom(zoom);                                     // échelle 2^(level/2)
for (x, y) in visible_tiles(page_size, level, &viewport) {
    renderer.request(&src, level, x, y, priority, move |key, tile| { /* téléverser la texture */ });
}
renderer.retain(|k| still_visible(k));                                // annule ce qui est sorti de l'écran
```

Tuile = 512 × 512 RGBA prémultiplié (1 Mio), page PDF sur fond blanc dans sa zone visible,
transparente ailleurs (le papier de `nb-render` se voit dessous). Demandes identiques fusionnées ;
annulation avant rendu (pdfium et hayro ne s'interrompent pas en cours de page).

**Mémoire des tuiles** : un seul cache LRU borné **en octets**, commun à tous les documents (la tuile
la moins récemment lue part d'abord, quel que soit son PDF).

| Plateforme | `DEFAULT_CACHE_BYTES` | Fils (`with_defaults`) |
|---|---|---|
| Web (`wasm32`) | 48 Mio (48 tuiles) | 0 (rendu synchrone) |
| iOS, Android | 96 Mio | jusqu'à 4 |
| macOS, Windows, Linux | 160 Mio (comme `nb-render`) | jusqu'à 4 |

```rust
let r = TileRenderer::new(threads, 32 << 20);   // budget explicite, en octets
r.set_cache_budget(16 << 20);                     // à chaud (pression mémoire) : éviction immédiate
let used = r.stats().cache_bytes;                 // octets occupés ; r.cache_budget() = budget
```

Le budget ne compte que les pixels des tuiles ; les documents ouverts sont bornés à part
(`DocumentCache`, en nombre).

## Texte

`PdfDocument::text(page)` → `TextPage` : caractères (`ch`, boîte, corps), espaces et fins de ligne
reconstruits, direction d'écriture déduite (texte tourné compris). `search` (casse, blancs souples),
`char_at` / `nearest_char` / `word_at` / `selection_rects` (sélection), `snap_highlight` (surligneur
intelligent : plage de texte sous un trait, rectangles par ligne).

## Export

```rust
let layout = BasicTextLayout::new(FontData { data: inter_bytes, index: 0 }).unwrap(); // ou nb-text
let ctx = ExportContext { assets: &store, backend: &*default_backend(), text: &layout, ink: InkConstants::default() };
let (pdf, report) = export_pdf(state, &ctx, &ExportOptions::default())?;
```

* pages PDF d'origine **vectorielles** (XObject incorporé par krilla/hayro-write), formulaires
  écrits puis annotations **aplaties** (krilla n'incorpore que le flux de contenu), liens recréés
  (internes si la page visée est exportée), plan des PDF rapporté aux pages exportées ;
* encre : contours `nb-ink` remplis en un seul chemin par trait (union exacte), surligneur en
  « multiplier » avec l'opacité de sa couleur, sous l'encre ; rubans au-dessus ;
* **graphes de fonctions** (fonction `graph`, par défaut ; entité `EntityBody::Graph`) : géométrie
  recalculée par `nb-plot` depuis les paramètres du modèle, courbes / axes / graduations /
  quadrillage / marqueurs en **chemins vectoriels** (traits ronds), étiquettes en **vrai texte**
  (mise en page `nb-text`, police embarquée sous-ensemble + `ToUnicode` : « temps », « π/2 »,
  « (3, 9) » se sélectionnent et se cherchent), rotation du placement comprise (`tests/graph.rs`) ;
* formes (lignes et Bézier, flèches, polygones, ellipses, tirets/points, remplissage), connecteurs
  (droits, orthogonaux, courbes, terminaisons), tableaux (grille + texte des cellules) ;
* images PNG/JPEG/GIF/WebP : recadrage (rectangle en pixels de l'image), miroirs, rotation et échelle
  du placement, coins arrondis ;
* texte réel (police sous-ensemble + `ToUnicode`) via le trait `TextLayout` : `nb-text` fournira
  ses suites de glyphes ; d'ici là `BasicTextLayout` (une police, tailles, couleurs, liens,
  soulignement, barré, surlignage ; corps de la note réparti sur les pages) ;
* options : papier oui/non, annotations seules, plage de pages, tableau blanc → une page à la taille
  du contenu, PDF/A-2b/3b (pages PDF alors pixellisées à `rasterize_dpi` : krilla refuse les PDF
  incorporés en PDF/A ; date de création obligatoire), titre.

Images : `export::images::export_images(state, &mut rasterizer, pages, dpi, ImageFormat::Png | Jpeg(q))`.
Le crochet `PageRasterizer` reçoit le rendu hors écran de `nb-render` (identique à l'écran) ;
`PdfRasterizer` (défaut) exporte en PDF puis rend chaque page avec le moteur PDF.

## Office → PDF

`office::convert_bytes(bytes, "cours.docx", timeout)` lance `soffice --headless --norestore
--convert-to pdf --outdir <tmp>` avec un profil LibreOffice jetable
(`-env:UserInstallation=file:///…`), tue le processus au-delà du délai et renvoie le PDF (à importer
avec `import::prepare`). `soffice` est cherché dans `DOWZE_NOTE_SOFFICE`, le `PATH`, puis
`/Applications/LibreOffice.app`, `/usr/lib/libreoffice`, `%ProgramFiles%\LibreOffice`. Fonction
`office`, compilée seulement sur macOS, Windows et Linux ; ailleurs la conversion est faite par le
serveur (même LibreOffice). Extensions : doc(x), odt, rtf, ppt(x), odp, key, xls(x), ods, csv, pages,
txt.

## Tests

```text
CARGO_TARGET_DIR=target-pdf cargo test -p nb-pdf                      # 14 unitaires + 11 rendu + 10 aller-retour
CARGO_TARGET_DIR=target-pdf cargo test -p nb-pdf --features office    # + 2 (conversion sautée sans LibreOffice)
CARGO_TARGET_DIR=target-pdf cargo test --release -p nb-pdf --test perf -- --ignored --nocapture
CARGO_TARGET_DIR=target-pdf cargo clippy -p nb-pdf --all-targets --all-features -- -D warnings
CARGO_TARGET_DIR=target-pdf cargo build -p nb-pdf --target wasm32-unknown-unknown
PDFIUM_DYNAMIC_LIB_PATH=$PWD/crates/nb-pdf/vendor/pdfium/mac-x64/lib cargo test -p nb-pdf   # les deux moteurs
NB_PDF_UPDATE_GOLDEN=1 cargo test -p nb-pdf                            # régénère golden/
```

Aucun PDF tiers : `tests/common` fabrique les fichiers avec krilla et lopdf (3 pages avec texte,
formes, image, liens, plan à deux niveaux, page 2 en `/Rotate 90` avec CropBox réduite ;
formulaire texte/case/radio/liste ; 1 000 pages ; chiffrement RC4 128). Police de test : Tuffy
(domaine public, `tests/fonts/`).

| Test | Vérifie |
|---|---|
| `render.rs` | géométrie (`/Rotate`, CropBox), images de référence, accord des deux moteurs, tuiles = rendu complet à 3 zooms, tuiles en quart de tour, mode nuit, rendu en arrière-plan + annulation, texte et recherche (page tournée comprise), surligneur aimanté, plan et liens, lecture des champs, mot de passe (faux puis bon, annulation), cache de documents borné |
| `roundtrip.rs` | import (plages, tailles, rangs), export → nouveau rendu (pages vectorielles identiques à l'original, encre, surligneur « multiplier », texte réel extractible, liens, plan), options (plage, annotations seules, PDF/A-2b), PNG/JPEG, tableau blanc sur une page, formulaire rempli puis exporté, pivoter / copier-coller le fond / déplacer / supprimer + annulation, marge ajoutée sur page tournée, import d'un PDF chiffré, images en pages, plan rapporté à la note, papier (lignes, carreaux, points) et corps de texte réparti sur deux pages |
| `perf.rs` | 1 000 pages : ouverture, première tuile, page entière à 200 %, 1 000 vignettes avec cache borné, texte, import, export |

Images de référence (`golden/`, inspectées à l'œil) : `sample_p1..3` (page tournée et recadrée),
`roundtrip_p1..3` (annotations sur PDF), `annotations_only_p3`, `form_filled`, `form_exported`,
`rotated_page` (annotations qui suivent la rotation), `add_space_right_p2`, `night_p1`,
`paper_lines`, `paper_grid`, `paper_dots`.

## Mesures (`--release`, Intel i9-9880H, machine partagée, charge 4–23)

PDF synthétique de 1 000 pages Letter (texte + formes, 0,7 Mo). Deux passages ; pdfium =
chromium/8125 (`mac-x64`).

| Mesure | hayro | pdfium |
|---|---|---|
| Ouverture | **3,3–6,5 ms**, +2,3 Mo | **4,2 ms**, +2,3 Mo¹ |
| Géométrie des 1 000 pages (après ouverture) | 4–10 µs | 3 µs |
| Première tuile 512 px (page 500, zoom 100 %) | **5,6–9,7 ms** | **5,5–7,0 ms** |
| Page entière à 200 % (12 tuiles, 4 fils) | 11–19 ms | 12 ms (fil pdfium unique) |
| 1 000 vignettes (une tuile par page, cache plafonné à 32 Mo) | 0,43–0,51 s, pic +55 Mo | 1,1–1,5 s, pic +34 Mo¹ |
| Texte d'une page | ≈ 2 ms | ≈ 1 ms |

¹ Allocations Rust seulement : le tas C++ de pdfium n'est pas compté. pdfium est sérialisé sur un
fil : il ne profite pas des 4 fils de tuiles (hayro, si).

| Note de 1 000 pages PDF + 100 blocs texte | Valeur |
|---|---|
| Import (une op `CreatePages`) | 3 ms |
| **Export** (pages vectorielles, krilla) | **110–120 ms**, 1,0 Mo, pic +21 Mo |

Accord des moteurs (`backends_agree`, seuil 48 niveaux) : 0,43 %, 0,03 % et 0,11 % de pixels
différents sur les trois pages d'essai, tous sur des bords anticrénelés.

## Licences des dépendances

Toutes permissives, aucune copyleft (189 crates, `cargo metadata`) : hayro, hayro-syntax,
hayro-write, krilla, pdfium-render, skrifa, png, sha2, subsetter (MIT OR Apache-2.0) ; lopdf,
rustybuzz (MIT) ; jpeg-encoder ((MIT OR Apache-2.0) AND IJG) ; tiny-skia-path, brotli (BSD-3) ;
quelques Zlib, ISC (libloading), Unicode-3.0, BSL-1.0 (ryu, en option avec Apache-2.0). Polices
standard embarquées par hayro : Foxit (BSD, celles de pdfium). Binaire pdfium : BSD-3-Clause +
licences des tiers (FreeType FTL/GPL au choix → FTL, libjpeg-turbo, zlib, ICU…) à reproduire dans
les mentions de l'application.

## Limites connues

* pdfium n'a été exécuté que sur macOS x86_64 ; iOS (statique), Android, Windows, Linux et arm64
  sont vérifiés à la compilation seulement.
* Annulation au milieu d'une page impossible (ni pdfium ni hayro n'exposent de point d'arrêt
  pratique) : l'annulation agit avant le rendu de chaque tuile.
* Export : les formulaires sont **aplatis** (plus interactifs) ; les annotations du PDF source
  autres que les liens sont aplaties aussi. Texte des formulaires en Helvetica WinAnsi (caractères
  hors Latin-1 → `?`).
* Texte riche : `BasicTextLayout` n'a qu'une police (pas de gras/italique réels, pas de
  bidirectionnel ni de mise en forme complexe) ; blocs maths exportés en source LaTeX ; légendes
  d'images non exportées. `nb-text` remplacera la mise en page via `TextLayout`.
* Crayon : opacité moyenne par trait, sans grain ; connecteurs orthogonaux simplifiés (un coude).
* PDF/A : pages PDF pixellisées (contrainte krilla) ; PDF/A-1 non proposé (transparence).
* Recadrage d'image interprété en pixels de l'image, rayon des coins arrondis 10 pt : à confirmer.
* Plusieurs versions de `hayro-syntax` (0.7 pour krilla, 0.9 pour le rendu) et de `skrifa` dans
  l'arbre : poids wasm à réduire quand krilla suivra hayro 0.9.
