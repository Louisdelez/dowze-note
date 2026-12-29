# nb-ntb — format `.ntb`

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

`nb-ntb` lit et écrit le format d'échange de Notability Web/Desktop (`.ntb`). Il passe sans
perte entre le journal `.ntb` et le journal d'ops de Dowze Note (`nb-model`). Il importe aussi les
anciennes notes iOS (`.note`) en ops, derrière la fonction `legacy-note`.

Le code est écrit uniquement à partir de nos spécifications, `docs/specs/format-ntb.md` et
`docs/specs/format-ntb.fbs`. Aucun code d'origine, aucun gabarit ni aucun fichier tiers n'est
repris : toutes les données de test sont fabriquées par nos tests.

| Module | Rôle |
|---|---|
| `fb` | FlatBuffers minimal, écrit à la main (voir la décision plus bas) |
| `codec` | Correspondance champ par champ entre les 36 tables d'op et `nb_model::Op`, mêmes `id` et défauts que le `.fbs` |
| `convert` | Réécriture des extensions Dowze Note à l'écriture ; résolution des valeurs implicites à la lecture |
| `archive` | Conteneur ZIP |
| `export` | Couche texte en Markdown, RTF et texte brut ; images de pages via le crochet `PageRenderer` |
| `images` | Import d'images en pages (PNG, JPEG, GIF, WebP, BMP) |
| `library` | Archive de bibliothèque (`library.json` + un `.ntb` par note) et restauration |
| `study` | Cartes d'étude : import saisie / TXT / CSV / Anki `.apkg`, limite de 3 000 cartes, export CSV |
| `legacy` | Import `.note` iOS (fonction `legacy-note`) |

Taille : environ 2 850 lignes de code et 640 lignes de tests.

## Décision : FlatBuffers écrit à la main plutôt que `planus`

1. **Unions de structs.** `CommentAnchor` et `ConnectorEndpoint` placent un struct hors ligne,
   pointé directement par l'union (spécification §2.6). `flatc` et `planus` ne savent pas
   produire ce cas.
2. **Structs au-delà de la taille d'objet.** L'écrivain de référence place des structs au-delà
   de la taille d'objet annoncée (§2.4). Notre lecteur ne contrôle que les bornes du tampon : il
   accepte ces fichiers et refuse tout accès hors tampon.
3. **Sortie déterministe.** Les mêmes ops donnent toujours les mêmes octets :
   - parent écrit avant ses enfants, références positives ;
   - alignement naturel des scalaires et des structs (8 octets pour `Uuid` et `AssetHash`) ;
   - vtables partagées.
4. **Peu de code et aucune génération.** Le lecteur et l'écrivain génériques tiennent en environ
   400 lignes. La correspondance avec `nb-model` aurait de toute façon été écrite à la main.

## Lecture

`archive::read` procède ainsi :

1. Il vérifie l'archive :
   - `version` vaut `1` ;
   - `manifest.json` est du JSON valide ;
   - `noteBundle` est présent ;
   - `SchemaVersion` ne dépasse pas 21 ;
   - le nom de chaque asset est le SHA-512 de son contenu (extension ignorée) ;
   - la vignette est lue si elle existe ;
   - les autres entrées sont conservées telles quelles.
2. Il décode les ops et écarte les transitoires.
3. Il les passe dans `normalize_foreign_ops` : tri par `Id`, une seule copie par `Id` (de
   préférence celle qui a un `ServerTime`), rangs `seq` par site.
4. Il résout ce que `.ntb` laisse implicite :
   - `CreatePage` sans `Background` reçoit le fond par défaut de la note ;
   - une page d'ancrage devient son emplacement courant ;
   - la page d'un connecteur est celle d'une extrémité libre, sinon celle de l'entité
     d'accroche.

Le lecteur accepte les entrées deflate et stockées.

## Écriture

`archive::write` produit, dans l'ordre : `version`, `noteBundle`, `manifest.json`,
`assets/<sha512>` sans extension, `thumbnail.png`, puis les entrées supplémentaires. Les entrées
sont en deflate avec des dates fixes, et `SchemaVersion` vaut 21.

Avant l'encodage, `convert::to_ntb_ops` rend le journal exprimable en `.ntb` :

| Cas Dowze Note | Écrit en `.ntb` |
|---|---|
| Ancre de page (emplacement de séquence) | Identifiant de page |
| Déplacement de pages par restauration (annulation) | `MoveTo` après la page qui précède |
| `MoveText` | `InsertString` à la destination, avec les mêmes identifiants que nos emplacements, puis `RemoveChars` des anciens caractères (site de conversion 65534). Les références ultérieures sont renvoyées vers les nouveaux caractères |
| Marque de style supprimée à la fin du journal (annulation d'un style) | Omise, ainsi que les suppressions et résurrections de marques |
| Op neutralisée, op transitoire | Omise |
| `Page` ou `Origin` seul dans une op de placement | Complété par la valeur courante (`.ntb` les exige ensemble) |
| Retour à l'ordre Z implicite | `ZIndex` explicite égal au `client_time` de la création |

## Couverture de l'aller-retour

Test `every_op_kind_roundtrips_to_identical_state` : une note est écrite, relue, puis rejouée
dans une réplique fraîche.

- L'**état matérialisé est identique**, horodatages LWW compris.
- La **seconde écriture est identique octet pour octet**.
- Le bundle contient les **34 types durables** ; les types 26 et 29 sont transitoires par
  définition et ne sont jamais écrits.

| Types `.ntb` | Ce qui est couvert |
|---|---|
| 1 `SetMetadata` | tous les champs, dont `CoverPageId` et l'enveloppe `SetString` « non défini » |
| 2 `AssetCloudPersisted` | site 65535 |
| 3 / 4 pages | plage PDF (`PageOffset`, `PagesConsumed`, `CropBoxes`, rotation) ; déplacement ; signet |
| 5 / 6 enregistrements | asset, segments, `ZIndex` |
| 7–11 texte | `InsertChar`, `InsertString` (emoji hors plan de base), `RemoveChar`, `RemoveChars`, `ReviveChars`, corps de la note (`TextField` absent) |
| 12–14 styles | les douze attributs ; enveloppes vides ; plage de paragraphes ; `ClearStyle` caractère et paragraphe |
| 15–17 encre | chemins recopiés octet pour octet, `StyleMap`, plume, effets, ruban, remplissage, diffusion avec queue provisoire |
| 18 / 19 formes | ligne avec contrôles et flèche, polygone, ellipse, cote, `SmartHighlight`, `Force` |
| 20 / 21 groupes | |
| 22 / 23 blocs | texte (papier, marges, ajustement de largeur), image (recadrage, miroir, légende, URL), maths, tableau |
| 24 positions | page, origine, rotation, échelle, `ZIndex` |
| 25 suppressions | six listes : entités, pages, axes de tableau |
| 27 champs PDF | texte et booléen |
| 28 cases à cocher | dont le premier paragraphe (sans `Location`) |
| 30 / 31 commentaires | quatre ancres, résolution, déplacement d'épingle |
| 32 / 33 connecteurs | trois sortes d'extrémités, coudes, terminaisons, étiquette |
| 34–36 tableaux | axes, cellules, tailles, en-tête |

Les autres tests vérifient :

| Test | Contenu |
|---|---|
| `undo_redo_history_roundtrips` | 15 annulations et 5 rétablissements ; mêmes textes, paragraphes, pages et entités |
| `extensions_are_rewritten` | `MoveText` (aller, retour, suppression d'un caractère déplacé), marque annulée, page remise en place, op neutralisée : même rendu |
| `reader_accepts_stored_entries_extensions_and_extra_files` | entrées stockées, assets `<sha512>.pdf`, entrées iPad conservées |
| `reader_rejections` | les huit refus du lecteur |
| `minimal_file_per_spec_procedure` | procédure §9 |
| `foreign_order_duplicates_and_default_background` | désordre, doublons, fond implicite |
| `random_notes_roundtrip` | proptest de 48 notes aléatoires : rendu identique et réécriture stable |
| `legacy` (fonction `legacy-note`) | `.note` synthétique (archive à clés construite par le test) et document du prototype avec fond PDF, image pivotée, texte stylé, surligneur à temps audio, enregistrement |

## Import `.note` (fonction `legacy-note`)

La fonction s'appuie sur le crate `dowze-note-import` du prototype, inclus par chemin. Il décode
`Session.plist` et produit un `dowze_note_core::Note`, que `legacy::from_core_note` convertit en ops :

- métadonnées ;
- pages (papier, ou **fond PDF vectoriel** : le PDF d'origine est retrouvé dans le paquet sous
  `…/PDFs/<nom>`, au lieu de l'image rastérisée par le prototype) ;
- traits : origine plus chemin relatif en f16, largeur et force issues de la pression ;
- textes stylés ;
- images, avec recadrage et rotation ;
- enregistrements et temps audio des éléments ;
- ordre Z conservé.

## Autres formats (phase 2)

### Export de la couche texte (`export`)

- **Ordre de lecture.** Le texte du corps vient d'abord. Ensuite, page par page, les blocs
  sont pris de haut en bas puis de gauche à droite : texte, légendes d'images, tableaux et
  formules.
- **`to_markdown`.**
  - CommonMark, plus les tableaux et les cases à cocher GFM.
  - Gras, italique et barré ; surlignage en `==…==` ; liens ; code en ligne et blocs de code
    avec leur langage ; listes et citations.
  - Formules en `$$…$$`. Les caractères spéciaux sont échappés.
- **`to_rtf`.**
  - RTF 1.x avec une table des couleurs (texte et surlignage).
  - Gras, italique, souligné, barré, exposant, indice et taille.
  - Listes en texte, tableaux `\trowd`, Unicode en `\uN?`.
- **`to_plain_text`.** Cellules séparées par des tabulations.
- **Images de pages.** `export_page_images` appelle un `PageRenderer`, que `nb-render`
  implémente avec son rendu hors écran. Le crochet reçoit le format (PNG ou JPEG avec sa
  qualité), l'échelle et le choix « papier ou fond transparent ». Les noms de fichier suivent
  le modèle `<titre> - page <n>.png`.

### Import d'images (`images`)

- Le format et la taille sont lus dans l'en-tête, sans décodage.
- Chaque image crée une page à la suite, avec le fond par défaut de la note. L'image y est
  centrée dans les marges et réduite si besoin, jamais agrandie (1 px = 1 pt).
- Une seule annulation retire la page et son image.
- Les octets vont dans le magasin d'assets de `nb-store`.
- Un fichier non reconnu (HEIC par exemple) fait échouer tout l'import, sans import partiel.

### Archive de bibliothèque (`library`)

- **Contenu de l'archive.**
  - `library.json` : espaces, organiseurs, résumés de notes (corbeille comprise), flux audio
    et révisions d'étude.
  - `notes/<uuid>.ntb` : un fichier lisible par tout lecteur `.ntb`, avec les assets
    référencés et la vignette.
  - `audio/<uuid>` : les flux audio bruts.
- **Entrées privées du `.ntb`.** Elles permettent une restauration sans perte :
  - `dowze-note/snapshot` : l'instantané local, car le journal a pu être compacté ;
  - `dowze-note/ops` : le journal natif qui suit l'instantané, ops d'étude comprises.
- **`restore_library`.**
  - Une note déjà présente est restaurée en **copie**, sous un nouvel identifiant, ou ignorée
    selon `OnConflict`.
  - Les ops restaurées sont marquées « à envoyer » ; le serveur ignore les doublons.

### Cartes d'étude (`study`)

- **Formats lus.**
  - Saisie manuelle : terme et définition séparés par une tabulation ou une virgule ; cartes
    séparées par une fin de ligne ou un `;`.
  - TXT d'Anki, avec ses en-têtes `#separator` et `#html`.
  - CSV RFC 4180 : séparateur détecté, en-tête reconnu et ignoré.
  - `.apkg` : `collection.anki2`, `anki21`, ou `anki21b` compressé en zstd (`ruzstd`). La base
    est lue en mémoire avec `rusqlite` (fonction `serialize`).
- **Nettoyage des champs Anki.**
  - Le HTML est réduit à du texte.
  - Les textes à trous `{{c1::…}}` sont convertis.
  - L'audio et les images sont retirés, comme dans l'original.
- **Limite.** `FREE_IMPORT_CARD_LIMIT = 3000` (`offres-quotas.md`) est vérifiée avant toute
  écriture. `apply_import` crée le paquet et ses cartes en une étape d'annulation.
- **wasm.** `.apkg` n'est pas pris en charge (pas de SQLite) : la fonction renvoie
  `Unsupported`, et le client web passe par le service (`POST /v1/study/imports`). Les autres
  formats fonctionnent partout.
- **`export_csv`.** Écrit `front,back` en CRLF, avec échappement RFC 4180.

### Fichiers réels

Si `DOWZE_NOTE_NTB_SAMPLES` désigne un dossier, `cargo test -p nb-ntb --test formats` relit chaque
`.ntb` qu'il contient, sous-dossiers compris. Il le réécrit, le relit, puis compare les ops,
les assets et l'état matérialisé. Aucun fichier n'est copié dans le dépôt.

## Limites

- **Sans équivalent `.ntb`** (perdus à l'écriture, documentés) :
  - `PositionLocked` des traits et des connecteurs ;
  - modification de l'outil, de la durée audio, de la force ou du surligneur intelligent après
    création ;
  - commentaire déjà résolu à sa création ;
  - champ PDF remis à sa valeur d'origine (écrit en texte vide) ;
  - page, origine, rotation et échelle des connecteurs.
- **Enveloppe `Set*` « non défini »** : elle est lue comme la valeur de création ou le défaut.
  Le rendu est identique, mais pas l'octet d'un fichier étranger.
- **Ancres de pages sous concurrence** : la résolution « page → emplacement courant » se fait
  dans l'ordre des `Id`. Pour des déplacements de pages concurrents, la position peut différer de
  celle de l'auteur ; le résultat reste déterministe.
- **Identifiants de conversion** : les ops ajoutées par la réécriture de `MoveText` utilisent le
  site 65534.
- **Notes compactées** : la compaction locale de `nb-store` supprime le début du journal.
  `nb-ntb` doit recevoir le journal complet ; il ne reconstruit pas d'ops à partir d'un état.
  L'archive de bibliothèque contourne le problème avec l'entrée privée `dowze-note/snapshot`, mais
  le `.ntb` d'une note compactée, lu par un autre logiciel, ne contient que la fin du journal.
- **Graphes de fonctions** (extension Dowze Note `CreateGraph` / `ModifyGraphs`) : pas d'objet
  `.ntb` équivalent. Ces ops, et les ops génériques qui visent un graphe (`SetDeleted`,
  `ModifyPlacements`), sont écrites en entier dans l'entrée ZIP **`dowze-note/ext-ops`**
  (`b"ENX1"` + postcard, module `ext`) ; le bundle n'en garde que la partie exprimable. Dowze Note
  les réinjecte à la lecture (aller-retour exact, test `graphs_survive_roundtrip_in_extension_entry`) ;
  un autre lecteur ignore l'entrée et voit la note sans graphes.
- **Ops d'étude** (paquets, cartes) : elles n'ont pas d'équivalent `.ntb` et sont omises à
  l'écriture, ainsi que les suppressions qui ne visent qu'elles. L'archive de bibliothèque les
  conserve.

## Commandes

```text
CARGO_TARGET_DIR=target-model cargo test -p nb-ntb [--features legacy-note]
CARGO_TARGET_DIR=target-model cargo clippy -p nb-ntb --all-targets [--features legacy-note] -- -D warnings
CARGO_TARGET_DIR=target-model cargo build --target wasm32-unknown-unknown -p nb-ntb
```
