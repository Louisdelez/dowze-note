# ADR-006 — PDF : pdfium + hayro derrière un trait, krilla pour l'export, lopdf pour les formulaires

**Français** | [English](../en/adr/ADR-006-pdf.md) | [简体中文](../zh-CN/adr/ADR-006-pdf.md)

- **Statut** : proposé (phase 1, réalisé dans `engine/crates/nb-pdf`)
- **Date** : 13 novembre 2026
- **Portée** : rendu, texte, structure, formulaires, import dans une note, export PDF et images,
  conversion Office sur toutes les plateformes
- **Documents liés** : `docs/PLAN_PRODUCTION.md` §3.1 (`nb-pdf`), §4 phase 1 ; `docs/INVENTAIRE_FONCTIONS.md`
  §6 (import PDF, Office, formulaires, `LayoutBehavior`), §7 (mode nuit), §8 (pages, plans), §18 ;
  `docs/specs/format-ntb.md` §6.3, §6.4, §6.13 ; `docs/specs/ecrans/07-import.md`,
  `21-export-impression.md`, `23-gestionnaire-pages.md` ; `engine/crates/nb-pdf/README.md`

## Contexte

Le plan exige un PDF « fidèle » partout : import de très gros fichiers avec sommaire, annotation,
champs de formulaire, rotation, copie du fond, inversion en mode nuit, et un export où les pages
d'origine restent **vectorielles**. Les cibles vont de l'iPad au navigateur (wasm), avec un canevas
en tuiles de 512 px (ADR-003). Le prototype pixellisait chaque page en PNG à l'import (hayro) et
écrivait l'export à la main avec `pdf-writer` (Helvetica WinAnsi, pas de page d'origine).

Contraintes : 100 % Rust côté logique ; licences permissives ; le web sans bibliothèque native ;
pas de PDF tiers dans le dépôt (tests sur des fichiers que nous fabriquons).

## Décisions

### 1. Rendu : trait `PdfBackend`, pdfium en natif, hayro sur le web et en secours

| Option | Pour | Contre | Verdict |
|---|---|---|---|
| **pdfium (pdfium-render, dynamique)** | Moteur de Chromium : compatibilité maximale (polices non incorporées, JBIG2, XFA partiel, formulaires), texte et boîtes de caractères éprouvés | C++ : binaire par plateforme (≈ 5–8 Mo), non réentrant, statique obligatoire sur iOS | **Natif** |
| **hayro (Rust)** | Pur Rust, wasm, réentrant (fils de tuiles en parallèle), polices standard incluses, mot de passe RC4/AES, rendu des annotations | Plus jeune ; quelques fonctions avancées absentes | **Web + secours** |
| MuPDF | Excellent rendu | **AGPL** (ou licence commerciale) | Écarté |
| PDF.js (web) | Référence navigateur | JavaScript, pas de partage de code avec le natif | Écarté |
| Pixelliser à l'import (prototype) | Simple | Flou au zoom, mémoire, export non vectoriel | Écarté |

Un seul trait (`PdfBackend` → `PdfDocument : Send + Sync`) : ouverture (mot de passe), géométrie,
rendu d'une zone par une transformation quelconque, texte, plan, liens, champs. Les deux moteurs
rendent dans le même « espace de page rendue » ; la **structure** (plan, liens, champs, boîtes) est
lue par le même code (`hayro-syntax`, paresseux) pour les deux, d'où des résultats identiques sur
toutes les plateformes. pdfium tourne sur un **fil acteur** (seul propriétaire de la bibliothèque).

Distribution : binaires figés de `bblanchon/pdfium-binaries` (chromium/8125, version de
`pdfium-render 0.9.5`), téléchargés par `scripts/fetch-pdfium.sh` en CI et embarqués dans le paquet
(Frameworks, à côté de l'exe, `jniLibs`, lien statique iOS via la fonction `pdfium-static`). Si la
bibliothèque manque, `default_backend()` retombe sur hayro sans erreur visible.

### 2. Tuiles

Tuiles de 512 px aux niveaux `2^(n/2)` (mêmes que `nb-render`), page PDF placée selon
`LayoutBehavior` et `quarter_turns`, blanc sous la zone visible, transparente ailleurs (le papier
de la note dessous). `TileRenderer` : file à priorités, N fils, fusion des demandes identiques,
annulation par jeton avant rendu, cache LRU borné en octets ; synchrone sur wasm. Documents ouverts
par asset dans un `DocumentCache` LRU. Le mode nuit est une inversion **au rendu** (négatif ou
luminance), jamais une modification des données.

### 3. Correspondance avec le modèle (`.ntb`)

* Import = un `CreatePages` par plage de pages consécutives de même taille ; `PdfPageSource`
  (`page_offset`, `pages_consumed`, `crop_boxes` en tailles, `total_pages`, `layout`). Le rang de
  chaque page est tenu par `nb-model` (`pdf_page_index`).
* Modifier un fond (pivoter, coller) = `ModifyPages` sur **une** page avec une source d'**une**
  page. Pivoter fait suivre les entités de la page (op `ModifyPlacements` dans la même étape
  d'annulation).
* `LayoutBehavior` : ajuster (`FitCropBox`) ou seulement réduire (`Downscale*`) la CropBox, ou la
  MediaBox pour `DownscaleMaxBox`, centrée. « Ajouter de l'espace » élargit les boîtes dans un PDF
  dérivé (l'asset) plutôt que d'ajouter un champ au modèle : représentable en `.ntb` tel quel.
* PDF protégé : l'asset stocké est déchiffré à l'import.
* Formulaires : valeurs dans la note (`SetPdfField`), PDF rempli **dérivé** à la demande (lopdf) pour
  l'affichage et l'export ; le fichier d'origine n'est jamais modifié.

### 4. Export : krilla (et non pdf-writer seul)

| Option | Pour | Contre | Verdict |
|---|---|---|---|
| **krilla** | Haut niveau sur pdf-writer : sous-ensembles de polices TrueType/CFF + `ToUnicode` (texte réel), images PNG/JPEG/GIF/WebP, transparence et modes de fusion, annotations de lien, plan, métadonnées, **validation PDF/A**, et **incorporation de pages PDF** (hayro-write) | Pages incorporées = flux de contenu seul (annotations perdues) ; PDF incorporé interdit en PDF/A | **Retenu** |
| pdf-writer seul (prototype) | Contrôle total, léger | Sous-ensembles de polices, images, incorporation de pages, PDF/A : tout à réécrire | Écarté |
| lopdf comme base (modifier le PDF source) | Garde les formulaires interactifs | Fusion de plusieurs sources et ajout de contenu laborieux, pas de sous-ensemble de police | Retenu **pour les formulaires seulement** |
| pdfium (FPDF_ImportPages + objets) | Garde tout | Indisponible sur le web ; API d'écriture de contenu pauvre | Écarté |

Conséquence : avant l'incorporation, lopdf écrit les valeurs de formulaire puis **aplatit** les
apparences des annotations dans le contenu de la page ; les liens sont recréés par krilla (internes
si la page visée est exportée). En PDF/A-2b/3b, les pages d'origine sont pixellisées (résolution
réglable). Le texte passe par le trait `TextLayout` (suites de glyphes) que `nb-text` implémentera ;
`BasicTextLayout` (une police, retour au mot) sert en attendant. L'export en images passe par le
crochet `PageRasterizer` (rendu hors écran de `nb-render`) ; défaut : export PDF puis rendu.

### 5. Office → PDF

Sur les postes de travail, fonction `office` : `soffice --headless --convert-to pdf` avec un profil
LibreOffice jetable et un délai ; ailleurs, conversion côté serveur avec le même LibreOffice. Le
PDF obtenu suit le chemin d'import normal.

## Conséquences

### Positives (mesurées, release, hayro / pdfium chromium/8125 sur macOS x86_64)

* 1 000 pages : ouverture 3,3 / 4,2 ms (+2,3 Mo côté Rust), première tuile 5,6 / 5,5 ms, page
  entière à 200 % en 11–19 / 12 ms, 1 000 vignettes en 0,43 / 1,1 s sous un cache de 32 Mo (pdfium,
  sérialisé sur un fil, ne profite pas du parallélisme), import en une op, export vectoriel de la
  note en 110–120 ms.
* Les deux moteurs concordent : 0,03 à 0,43 % de pixels différents (bords anticrénelés) sur les
  pages d'essai, texte, plan, liens et champs identiques.
* Aller-retour import → export → rendu : pages d'origine quasi identiques hors annotations (écart moyen < 3 niveaux sur les zones contrôlées) ;
  texte d'origine et texte ajouté extractibles ; liens et plan conservés.
* Un seul code de structure et de placement pour toutes les plateformes ; wasm compile (hayro).

### Négatives et risques

* pdfium n'a été exécuté que sur macOS x86_64 ; les autres cibles sont vérifiées à la compilation.
  Piège corrigé : pdfium-render pose `FPDF_REVERSE_BYTE_ORDER` par défaut (sortie RGBA, non BGRA) ;
  le moteur le fixe explicitement et `backends_agree` contrôle l'ordre des canaux.
* Formulaires aplatis à l'export (non interactifs) ; texte des champs en Helvetica WinAnsi.
* Deux versions de `hayro-syntax` (0.7 via krilla, 0.9) et trois de `skrifa` : poids du wasm.
* Valeurs Notability inconnues : largeur de « Ajouter de l'espace », sens de rotation et suivi des
  annotations (choisi : elles suivent), unité du recadrage d'image (choisi : pixels).

### Suivi

1. CI : `fetch-pdfium.sh` pour les autres familles de cibles (Windows, Linux, Android, iOS, arm64).
2. Brancher `nb-text` (`TextLayout`) et `nb-render` (`PageRasterizer`, tuiles PDF sous l'encre).
3. Formulaires interactifs à l'export (réécrire l'AcroForm sur les pages produites).
4. Interruption du rendu en cours de page (point d'arrêt dans le `Device` hayro ; rendu progressif
   pdfium `FPDF_RenderPageBitmap_Start`).
5. Demande à `nb-model` / `nb-ntb` : préciser l'unité de `BlockProps::crop` ; garder `crop_boxes`
   en tailles (choix actuel compatible `.ntb`).
