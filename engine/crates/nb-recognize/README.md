# nb-recognize — écriture, OCR et maths

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Plan de production §3.6 et phase 4, fonctions difficiles n° 5 et 6 (§7) ; inventaire §11 ;
écrans 14 (Convertir) et 37 (graphe). Les formes restent dans `nb_ink::shapes`.

```text
traits (nb-model / nb-ink) ─▶ ink::page_strokes / entity_strokes ─▶ segment (lignes, mots)
   ─▶ HandwritingRecognizer ── Vision (Apple) · Windows Ink · TrOCR (rten) · emplacement MyScript
   ─▶ engine::align_line : mots ↔ identifiants de traits
   ─▶ PageRecognition ─▶ nb_search::HandwritingResult (recherche + surlignage de l'encre)
                      └▶ texte (Convertir → Texte)
traits ─▶ math::render_formula ─▶ MathRecognizer (Pix2Text MFR / rten) ─▶ LaTeX ─▶ nb-text (Typst)
PDF / image ─▶ ocr::OcrEngine (ocrs · Vision) ─▶ nb_search::PdfPageText (pages sans couche texte)
index::HandwritingIndex : file + empreintes de l'indexation en arrière-plan
```

## Modules

| Module | Rôle |
|---|---|
| `ink` | `InkStroke` (points horodatés + identifiant d'entité) ; extraction des traits d'écriture d'une page ou d'une sélection depuis `NoteState` (placements appliqués, stylo et crayon seulement) ; empreinte (identifiants + boîtes). |
| `segment` | Lignes par **profil de projection vertical** (robuste aux points, accents, jambages, traits fragmentés) ; mots par recouvrement horizontal puis **seuil d'Otsu** sur les écarts (repli 0,5 × hauteur). |
| `raster` | Rendu anticrénelé maison de l'encre en image grise (pour les moteurs image), PNG, redimensionnement. |
| `recognizer` | Trait `HandwritingRecognizer` : `recognize_line` (obligatoire) et `recognize_page` (moteurs qui segmentent eux-mêmes et rendent les traits par mot). `NullRecognizer`. |
| `engine` | `Recognizer` : segmentation + moteur + **rattachement** (traits fournis par le moteur ; sinon boîtes de mots ; sinon portions de texte ↔ positions) ; `PageRecognition::{text, paragraph, to_search}`. |
| `index` | `HandwritingIndex` : pages en attente / indexées / en échec, priorité à la note ouverte, résultat obsolète ignoré, pause (mode sécurisé), JSON. |
| `lang` | Les **23 langues** de l'inventaire (BCP 47, écriture, codes Apple et Windows), langue par défaut d'après l'appareil. |
| `ocr` | Trait `OcrEngine`, `needs_ocr` (page sautée si elle a une couche texte), conversion en `PdfPageText` (une boîte par caractère). |
| `math` | Trait `MathRecognizer`, rendu 2D d'une formule, nettoyage du LaTeX. La conversion LaTeX → Typst existe déjà dans `nb_text::math::latex_to_typst` : non dupliquée. |
| `commercial` | **Emplacement** MyScript iink : trait `CommercialInkEngine`, adaptateur `CommercialRecognizer` (moteur par page), `MyScriptSlot` toujours « non configuré ». Aucun binaire, aucune clé. |
| `backends::vision` | Apple Vision (`VNRecognizeTextRequest`, précis, correction linguistique) par objc2 ; mode ligne ou page ; boîtes des mots (`boundingBoxForRange:`) ; `VisionOcr`. |
| `backends::windows_ink` | Windows Ink : `InkAnalyzer` (segmentation + reconnaissance système) ou `InkRecognizerContainer` (moteur choisi par langue) ; mots avec identifiants de traits. |
| `backends::onnx` | rten (Rust pur, wasm) : `VisionEncoderDecoder` générique (encodeur d'image + décodeur, glouton), `TrocrRecognizer`, `MfrRecognizer`, `OcrsEngine` ; `ModelSource` (`DirSource`, `BytesSource`) ; détokeniseur maison (BPE octets et SentencePiece). |
| `synth` (fonction `synth`) | Encre de test : glyphes de polices du système → squelette (Zhang–Suen) → traits horodatés avec gigue ; texte imprimé pour l'OCR. |

## Fonctions cargo

| Fonction | Contenu | Cibles |
|---|---|---|
| (aucune) | cœur : segmentation, rendu, alignement, index, langues, OCR/maths (interfaces), emplacement MyScript | toutes, wasm compris |
| `onnx` | rten 0.28 : **PaddleOCR PP-OCRv5** (OCR par défaut hors Apple, repli d'écriture), Pix2Text MFR | toutes, wasm compris |
| `trocr-research` | TrOCR — **recherche seulement** (poids IAM, non commerciaux). Hors défaut ; une construction **release** échoue sans `DOWZE_NOTE_ALLOW_RESEARCH_MODELS=1` (assertion à la compilation) | bancs |
| `ocrs` | ocrs 0.14 — OCR léger de repli (ASCII) | toutes, wasm compris |
| `vision` | objc2-vision 0.3 | macOS, iOS (sans effet ailleurs) |
| `windows-ink` | windows 0.62 | Windows (sans effet ailleurs) |
| `synth` | skrifa + tiny-skia, exemples `eval` et `dump` | bancs |

## Modèles et licences

Rien n'est embarqué ni commité : `sh crates/nb-recognize/fetch-models.sh [ppocr|mfr|ocrs|all|trocr-small|…]`
(`all` = PP-OCRv5 + Pix2Text MFR + ocrs, licences permissives ; TrOCR seulement sur demande explicite)
télécharge dans `engine/models/` (ligne ajoutée au `.gitignore`). En production, la coquille
télécharge au premier usage puis fournit les octets (`BytesSource`) ou le dossier (`DirSource`).

| Modèle | Usage | Licence | Taille | Remarques |
|---|---|---|---|---|
| PaddleOCR **PP-OCRv5** : reconnaissance `latin_PP-OCRv5_mobile_rec` (32 langues latines, 836 caractères), `eslav_…` (cyrillique), `en_…` ; détection **PP-OCRv5 mobile** (défaut), PP-OCRv3 mobile ou PP-OCRv5 serveur ; orientation `PP-LCNet_x1_0_doc_ori` | OCR (défaut hors Apple), redressement des pages, repli d'écriture | **Apache-2.0** (PaddleOCR, poids officiels `PaddlePaddle/*`) | rec. 7,9–8,0 Mo par langue ; dét. 4,8 Mo (v5 mobile), 2,4 Mo (v3 mobile), 88 Mo (v5 serveur) ; orientation 6,8 Mo ; défaut 27,5 Mo (dét. + latin + cyrillique + orientation) | **artefacts Dowze Note** : convertis par nous depuis les poids officiels (§ Provenance), empreintes dans `models.sha256` |
| `Xenova/trocr-small-handwritten` (ONNX de `microsoft/trocr-small-handwritten`) — **recherche seulement** | écriture (anglais) | MIT (dépôt Xenova ; code TrOCR de Microsoft sous MIT ; la fiche Microsoft du modèle *small* ne porte pas de licence) | 246 Mo f32, 63 Mo int8 | affiné sur **IAM**, dont les conditions d'usage visent la recherche non commerciale : risque juridique à faire valider |
| `Xenova/trocr-base-handwritten` | écriture (anglais) | MIT (fiche Microsoft *base* : MIT) | 1,3 Go f32, 337 Mo int8 | même remarque IAM |
| `breezedeus/pix2text-mfr-1.5` | maths → LaTeX | MIT | 120 Mo f32 (encodeur 87,5 + décodeur 32) | TrOCR adapté aux formules imprimées et manuscrites ; **ONNX publié par l'auteur du modèle** (pas de conversion tierce ; pas de poids PyTorch publiés à reconvertir) ; révision figée `1cef9f0`, empreintes dans `models.sha256` |
| ocrs `text-detection.onnx` + `text-recognition.onnx` | OCR | code MIT/Apache-2.0 ; modèles entraînés sur HierText (CC BY-SA 4.0) | 12 Mo | alphabet ASCII (pas d'accents) ; URL non garanties par l'auteur : à héberger nous-mêmes |
| Apple Vision | écriture, OCR | API du système | 0 | macOS 13+, iOS 16+ |
| Windows Ink | écriture (en ligne) | API du système | 0 | packs d'écriture Windows |

Polices du système (Bradley Hand, Noteworthy, Chalkboard, Marker Felt, Snell Roundhand, Arial
Unicode, Hiragino, Apple SD Gothic Neo, Ayuthaya) : **lues localement** par le banc pour
fabriquer l'encre de test, jamais copiées ni distribuées. Aucun jeu de données tiers utilisé.

### Autres modèles étudiés (non intégrés)

| Modèle | Licence | Pourquoi pas maintenant |
|---|---|---|
| TrOCR large handwritten | MIT (code) | 558 M paramètres, ≈ 2,2 Go f32 ; anglais seulement |
| PP-OCRv5 chinois / coréen / thaï | Apache-2.0 | mêmes modèles, non téléchargés ni mesurés (chinois 84 Mo) |
| TexTeller | Apache-2.0 | maths très bonnes y compris manuscrites, mais ≈ 1,2 Go f32 : candidat serveur |
| UniMERNet small/base | Apache-2.0 | poids `.pth` seulement (export ONNX à faire) |
| pix2tex (LaTeX-OCR) | MIT | formules imprimées ; faible en manuscrit |
| `fhswf/TrOCR_Math_handwritten` | AFL-3.0 | licence permissive mais peu documentée ; non mesuré |
| Modèles « en ligne » ouverts (trajectoires) | — | pas trouvé de modèle multilingue de qualité production sous licence permissive (Zinnia : BSD, caractères CJK seulement ; Tegaki : GPL) ; recherche non exhaustive |
| Google ML Kit Digital Ink (Android, iOS) | gratuit, **propriétaire** (conditions Google) | en ligne, 300+ langues, sur l'appareil ; à évaluer par le propriétaire pour Android |

## Provenance des modèles (artefacts Dowze Note)

PP-OCRv5 et le classifieur d'orientation sont **convertis par nous** depuis les poids officiels
`PaddlePaddle/*` (Hugging Face, révisions figées dans `tools/ppocr-convert.sh`), dans un
environnement Python isolé **hors du dépôt** :

```sh
sh crates/nb-recognize/tools/ppocr-convert.sh /chemin/temporaire   # venv, paddle2onnx, conversion
DOWZE_NOTE_MODELS_SRC=/chemin/temporaire/dowze-note-models sh crates/nb-recognize/fetch-models.sh ppocr
```

1. `uv venv --python 3.12` ; `paddlepaddle==3.0.0` (dernière roue macOS x86_64),
   `paddle2onnx==2.1.0` (roue officielle sur arm64/Linux ; **compilé depuis ses sources** sur
   macOS x86_64, avec protobuf 21.12 et `-Wno-invalid-specialization` pour clang 21),
   `onnx`, `onnxruntime`, `numpy`, `pyyaml`.
2. Téléchargement de `inference.json` / `inference.pdiparams` / `inference.yml` à la révision
   figée de chaque dépôt `PaddlePaddle/<modèle>`.
3. `paddle2onnx --model_dir <m> --model_filename inference.json --params_filename
   inference.pdiparams --save_file <m>.onnx --opset_version 11 --enable_onnx_checker True`.
4. Dictionnaire `dict.txt` = `PostProcess.character_dict` de `inference.yml` (une entrée par
   ligne ; le moteur ajoute « espace » en fin et le blanc CTC en tête).
5. Contrôles (`tools/ppocr-convert.py`, rapport `out/report.json`) : sur 3 entrées aléatoires
   et une image presque blanche, écart max ONNX ↔ **inférence Paddle officielle** ≤ 1,7·10⁻⁵
   (détections ≤ 1,2·10⁻⁶, orientation 3,9·10⁻⁷) ; ↔ fichiers tiers `monkt/paddleocr-onnx` :
   **identiques** (≤ 1,3·10⁻⁶) pour les détections v3/v5 serveur, en, eslav et l'orientation ;
   **modèle différent** pour la reconnaissance latine (504 classes chez eux, 838 dans les
   poids officiels actuels). La conversion est déterministe : deux exécutions donnent les mêmes
   octets (SHA-256 identiques).
6. Empreintes : `models.sha256` (vérifiées par `fetch-models.sh`). En attendant l'hébergement
   du propriétaire, `DOWZE_NOTE_MODELS_BASE` pointe vers une URL provisoire non résolue :
   installation par `DOWZE_NOTE_MODELS_SRC=<dossier>`.

Pix2Text MFR : ONNX publiés **par l'auteur du modèle** (breezedeus, MIT) — pas de tiers, et
pas de poids PyTorch publiés à reconvertir ; révision figée et empreintes. ocrs : modèles
publiés par l'auteur d'ocrs, empreintes figées.

## Plateformes

| Plateforme | Écriture | OCR | Maths |
|---|---|---|---|
| macOS, iPadOS, iOS | Vision (22 des 23 langues ici : toutes sauf le filipino) | Vision | Pix2Text MFR (rten) |
| Windows | Windows Ink (en ligne ; langues = packs installés) | **PP-OCRv5** (repli ocrs) | Pix2Text MFR |
| Linux | **aucune API système** : PP-OCRv5 reconnaisseur seul (Apache-2.0) | **PP-OCRv5** (repli ocrs) | Pix2Text MFR |
| Android | pas d'API du système ; PP-OCRv5 reconnaisseur seul, ou ML Kit Digital Ink (propriétaire, JNI) | **PP-OCRv5** (ou ML Kit, propriétaire) | Pix2Text MFR |
| Web (wasm) | PP-OCRv5 reconnaisseur seul — ou serveur | **PP-OCRv5** | Pix2Text MFR — ou serveur |

`backends::default_ocr(open)` choisit : Vision sur Apple, sinon PP-OCRv5 (dét. mobile v5 +
latin + cyrillique + classifieur d'orientation s'il est installé), sinon ocrs. `nb-app` : `RecognitionService::set_ocr_backend` puis
`ocr_into_search` (pages sans couche texte).

## Mesures

Intel Core i9-9880H (8 cœurs, MacBook Pro 2019), macOS 26.6, release, `examples/eval.rs` et `examples/page.rs`. **Encre
synthétique** : 20 phrases anglaises × 6 polices manuscrites (120 lignes) + 3 phrases pour
chacune de 22 autres langues (le filipino n'a pas de moteur Vision et n'est pas mesuré).
CER/WER après passage en minuscules et retrait de la ponctuation. « Traits ↔ mots » : parmi
les mots bien lus, part de ceux dont les traits rattachés sont exactement ceux de la vérité.

### Écriture

| Moteur | Lignes | CER | WER | Latence / ligne (méd., p90) | Traits ↔ mots |
|---|---|---|---|---|---|
| Vision — anglais | 120 | 0,7 % | 2,8 % | 302 ms, 324 ms | 96 % |
| Vision — fr / es / it / pt / nl / vi | 3 chacune | 0,9–2,7 % | 5–8 % | ≈ 300 ms | 94–100 % |
| Vision — ja / ru / zh-Hans / zh-Hant | 3 chacune | 0 % | 0 % | 230–340 ms | 100 % |
| Vision — da / nb / ko / th | 3 chacune | 2–3 % | 17–33 % | ≈ 300 ms | 100 % |
| Vision — de / tr / id / ms / pl / sv / uk | 3 chacune | 6,5–10,4 % | 33–53 % | ≈ 300 ms | 92–100 % |
| TrOCR small f32 (rten, **recherche seulement**) — anglais | 120 | 0,2 % | 0,9 % | 315 ms, 380 ms | 89 % |
| **PP-OCRv5 rec latin** (Apache-2.0, notre conversion) — anglais | 120 | 0,7 % | 3,4 % | **32 ms**, 43 ms | 90 % |
| PP-OCRv5 rec english — anglais | 120 | 0,5 % | 3,0 % | 32 ms, 45 ms | 89 % |
| PP-OCRv5 rec latin — nl / fr / it / da / ms / pt / fil | 3 chacune | 1,1–4 % | 6–25 % | 26–44 ms | 89–100 % |
| PP-OCRv5 rec latin — nb / es / de / id | 3 chacune | 4,6–7,6 % | 25–46 % | 30–42 ms | 86–100 % |
| PP-OCRv5 rec latin — pl / sv / tr / vi | 3 chacune | 8,8–12,2 % | 44–58 % | ≈ 30 ms | 71–100 % |
| PP-OCRv5 rec eslav — ru / uk | 3 chacune | 0 % / 16 % | 0 % / 73 % | 31 ms | 100 % |
| TrOCR small **int8** (rten) | 20 | 95 % | 100 % | 180 ms | — |
| TrOCR base **int8** (rten) | 20 | 146 % | 127 % | 3,0 s | — |

**Repli permissif pour l'écriture** : le reconnaisseur PP-OCRv5 seul, sur les lignes rendues
depuis les traits, lit l'anglais presque aussi bien que TrOCR (CER 0,5–0,7 % contre 0,2 %),
**10 fois plus vite** et en 32 langues latines + cyrillique, sous Apache-2.0 : c'est le repli
recommandé hors Apple/Windows (`PaddleHandwriting`). Il perd plus de diacritiques que Vision.

Page de 10 lignes (431 traits) : **Vision mode page 1,0 s** (100 ms/ligne, coût fixe de Vision
par appel amorti — mode par défaut), Vision mode ligne 3,0 s, TrOCR small 3,1 s.
Segmentation : 80 % des lignes ont exactement le bon nombre de mots (erreurs : jambage qui
passe sous la lettre suivante, « fox jumps »).

Lecture : les erreurs de Vision hors anglais/français viennent surtout des **diacritiques**
(ö → o, ü → u, ı → i, ą → a) et de lettres isolées ; l'anglais et les écritures CJK sont
quasi parfaits sur cette encre propre. TrOCR small (anglais seulement) fait mieux que Vision
en anglais ici, mais les chiffres publiés sur de **vraie** écriture (IAM) sont de l'ordre de
4 % de CER pour *small*, 3,4 % pour *base* : l'encre synthétique est plus facile qu'une
écriture réelle. Les modèles **int8** (quantification dynamique de l'export Xenova) donnent
du texte vide ou faux sous rten 0.28 : à n'utiliser qu'après correction (ou en f16 / f32).

### OCR (texte imprimé, Arial Unicode 28 px ; pages de 6 lignes accentuées, 10 en anglais)

| Moteur | en | fr | de | pl | tr | ru | Latence / page (natif) |
|---|---|---|---|---|---|---|---|
| ocrs (12 Mo) | 0 % | 10,8 % | 8,9 % | 11,3 % | 13,7 % | 94 % | 0,32–0,50 s |
| **PP-OCRv5, dét. mobile v5** (20,7 Mo) | 0 % | **0 %** | 0,4 % | **0 %** | **0 %** | 0 % | **0,14–0,39 s** |
| PP-OCRv5, dét. mobile v3 (18,4 Mo) | 0 % | 0 % | 0 % | 0 % | 1,4 % | 0 % | 0,15–0,42 s |
| PP-OCRv5, dét. serveur v5 (104 Mo) | 0 % | 0 % | 0 % | 0 % | 0,5 % | 0 % | 0,58–1,47 s |
| Vision (Apple) | 0 % | 0 % | 0,4 % | 0 % | 0 % | 0 % | 0,86–2,4 s |

CER, avec **nos** conversions des poids officiels (reconnaissance latine actuelle, 836
caractères). La conversion tierce essayée d'abord (`monkt/paddleocr-onnx`) portait une
**ancienne** reconnaissance latine (504 classes) qui perdait ą, ż, ı (pl 4,5 %, tr 3,7 %) ;
les poids officiels actuels lisent le polonais et le turc sans faute ici. ocrs remplace chaque
lettre accentuée par « ? ». **PP-OCRv5 est l'OCR par défaut hors Apple** (détection mobile
v5) ; ocrs reste le repli léger.

**Wasm** (sonde `wasm32-unknown-unknown` + SIMD128 sous Node 26, un fil) : module 4,5 Mo
(1,2 Mo gzip) ; chargement 0,1 s (dét. mobile + latin) ; page de 3 lignes **1,5–2,3 s**, texte
identique au natif ; avec la détection serveur, 8–9 s par page.

**Pages tournées** (`RotationMode`, `examples/rotation.rs` : 3 pages fr/de/en tournées de 0°,
90°, 180°, 270°, détection mobile v5 + latin) :

| Mode | CER 0° | 90° | 180° | 270° | Bonne orientation | Temps moyen / page |
|---|---|---|---|---|---|---|
| sans redressement | 0 % | 99,7 % | 83,4 % | 100 % | 3/12 | 116 ms |
| essais (forme des boîtes, puis confiance) | 0 % | 0 % | 0 % | 0 % | 12/12 | 256 ms (+120 %) |
| **classifieur PP-LCNet_x1_0_doc_ori** (6,8 Mo, Apache-2.0) | 0 % | 0 % | 0 % | 0 % | 12/12 | **185 ms (+60 %)** |

Mode `Auto` (défaut) : le classifieur s'il est installé, sinon les essais. Une page droite ne
coûte qu'une lecture avec les essais (confiance ≥ 0,9) ; le classifieur ajoute ≈ 70 ms à
chaque page (Intel i9, un appel). Une première mesure, machine chargée, donnait 275 / 661 /
467 ms : mêmes rapports. Texte en biais (angles non multiples de 90°) non traité.

### Maths (Pix2Text MFR 1.5, rten)

6 formules sur 10 exactes (`x^{2}+2x+1`, `y=3x-5`, `\frac{a+b}{2}`, `\sqrt{x}`, `2x+3=7`,
`x^{3}-x`) ; erreurs : casse (`\frac{I}{X}`, `e^{X}`), `c` lu `e`, `f(x)=x+1` mal lu.
Latence médiane 346 ms ; chargement 0,24 s. 5 formules passent directement dans `nb-plot`.

### Tailles et wasm

| Élément | Taille |
|---|---|
| Module wasm de sonde (nb-recognize + rten + TrOCR, release, LTO, SIMD128) | 4,5 Mo (1,2 Mo gzip) |
| TrOCR small f32 / int8 | 246 Mo / 63 Mo |
| TrOCR base f32 / int8 | 1,3 Go / 337 Mo |
| Pix2Text MFR 1.5 f32 | 120 Mo |
| ocrs (détection + reconnaissance) | 12 Mo |

**Wasm exécuté** (pas seulement compilé) : la sonde (`wasm32-unknown-unknown`, SIMD128) charge
TrOCR small f32 depuis des octets en 0,65 s et lit une ligne en **2,2 s** sous Node 26 (V8,
un seul fil), texte identique au natif. Navigateur réel non testé ; 246 Mo de modèle à
télécharger et à garder en mémoire : sur le Web, préférer le serveur ou un modèle plus petit.

## Recommandation

**Pour le propriétaire.**

1. **Apple (iPad, iPhone, Mac) : Vision** — sans frais, 22 des 23 langues (pas le filipino),
   ~100 ms par ligne en mode page, qualité très bonne en anglais, français, espagnol, italien,
   portugais, néerlandais, japonais, chinois, russe sur encre propre ; plus fragile sur les
   diacritiques (allemand, polonais, suédois, turc, ukrainien). C'est la plateforme principale
   de Notability : **Vision suffit pour lancer la recherche dans l'écriture et la conversion en
   texte sur Apple**.
2. **Windows : Windows Ink** (reconnaissance en ligne du système, langues = packs installés) —
   code prêt, à valider sur une machine Windows.
3. **Linux, Android, Web : PP-OCRv5** (Apache-2.0) — OCR par défaut (accents corrects en
   français, allemand, polonais, turc), pages tournées redressées, et repli d'écriture (anglais
   CER 0,5–0,7 %, 32 ms par ligne, langues latines et cyrilliques), 8 Mo par langue ; modèles
   convertis par nous depuis les poids officiels (provenance propre). TrOCR passe en **recherche seulement** (IAM). Il
   reste moins bon que Vision sur les diacritiques et ne lit pas les trajectoires ; pour une
   qualité homogène en 23 langues hors Apple et Windows, **MyScript iink** reste la seule
   option (ou ML Kit Digital Ink sur Android, gratuit mais propriétaire).
4. **Décision suggérée** : partir sans MyScript (Vision + Windows Ink + TrOCR anglais en repli,
   recherche seulement là où il n'y a pas de moteur), mesurer sur de **vraies** notes
   manuscrites (banc d'observation), et ne licencier MyScript que si la parité Android / Web /
   Linux en 23 langues est exigée — l'emplacement `commercial` permet de le brancher sans
   toucher au reste. Maths : Pix2Text MFR (MIT) partout ; TexTeller côté serveur si la
   qualité manque.

## Tests

`cargo test -p nb-recognize` (cœur, 12 tests ; 15 avec `synth,onnx,vision`) ; `tests/backends.rs` (5 tests sur les vrais moteurs, sautés si modèles ou polices absents : TrOCR + rattachement des traits, Pix2Text, Vision page/ligne en français avec traits, OCR Vision, OCR ocrs) ; `cargo test -p nb-recognize --features synth`
(squelette des glyphes) ; `cargo check -p nb-recognize --features onnx,ocrs --target wasm32-unknown-unknown` ;
`windows_ink.rs` vérifié par `cargo check --target x86_64-pc-windows-msvc` dans une caisse
sonde (le crate entier ne se vérifie pas en croisé vers Windows : `libsqlite3-sys` de `nb-store`
demande les en-têtes C de Windows). Banc : `cargo run --release -p nb-recognize --example eval --features synth,onnx,ocrs,vision`.

## Non vérifié / limites

- **Encre synthétique seulement** : glyphes de polices squelettisés + gigue. Aucune mesure sur
  de vraie écriture (pas de jeu de données libre de droits sous la main, pas de tablette) : les
  chiffres sont **optimistes**, surtout pour TrOCR et les maths. 3 phrases par langue hors
  anglais : intervalles de confiance larges.
- **Windows Ink** : compilé (`cargo check --target x86_64-pc-windows-msvc`), jamais exécuté.
- **iOS / iPadOS** : Vision n'a été exécuté que sur macOS ; le même code objc2 vise iOS
  (non compilé pour iOS ici).
- **Android** : rien d'intégré (ML Kit propriétaire à décider ; modèle ouvert possible).
- **Wasm** : exécuté sous Node, pas dans un navigateur ; ocrs non exécuté en wasm (compilé) ;
  `nb-recognize` tire `nb-search` → `nb-store` (et `wasm-bindgen`) pour les types de recherche.
- **Modèles int8** : sortie fausse sous rten 0.28 (TrOCR) ; cause non analysée.
- **Langue** : TrOCR ignore la langue (anglais) ; Vision reçoit la langue + l'anglais en repli.
  Pas de détection automatique de langue.
- **Segmentation** : colonnes côte à côte non séparées ; écriture inclinée en pente forte non
  testée ; mots cursifs collés pris comme un seul mot (le moteur les sépare ensuite).
- **Maths** : formules sur plusieurs lignes, matrices, systèmes non testés ; casse des lettres
  isolées peu fiable. Chimie et unités (inventaire §11) non testées.
- **Graphes** : entité `EntityBody::Graph` (ops `CreateGraph` / `ModifyGraphs`, extension
  Dowze Note) ; en `.ntb`, entrée d'extension `dowze-note/ext-ops` (relue par Dowze Note, ignorée par les
  autres lecteurs : la note s'y affiche sans ses graphes). Rotation et échelle respectées au
  rendu, à la touche et à l'export PDF ; les étiquettes ne tournent pas avec un cisaillement
  (placements non conformes refusés ailleurs).
- **PP-OCRv5** : pages tournées de 90°/180°/270° redressées ; texte en biais (autres angles)
  non traité (boîtes alignées) ; chinois, japonais, coréen, thaï non mesurés ; exécuté en wasm
  sous Node, pas dans un navigateur. Artefacts à héberger par le propriétaire
  (`DOWZE_NOTE_MODELS_BASE`, URL provisoire non résolue).
- **Index** : la reconnaissance tourne sur le fil appelant (au repos, une page à la fois) ; pas
  encore de fil de fond dédié. Le rattachement mots ↔ traits n'est pas persisté (recalculé).
- Licences de modèles : relevées sur les fiches Hugging Face et les dépôts ; la question IAM
  (TrOCR) et HierText CC BY-SA (ocrs) sont à faire valider.
