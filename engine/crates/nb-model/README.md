# nb-model — modèle de données de Dowze Note

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

`nb-model` est le noyau de données de Dowze Note. Une note y est un **journal d'opérations CRDT**,
matérialisé en un état que le moteur de rendu interroge. Le crate n'a ni interface, ni E/S,
ni threads, ni horloge système, ni aléa : il se compile pour `wasm32-unknown-unknown`.

Il correspond au spike S3 de la phase 0 (`docs/PLAN_PRODUCTION.md` §3.4, §4). Sa sémantique est
alignée sur la spécification du journal :

- `docs/specs/format-ntb.md` et `docs/specs/format-ntb.fbs` ;
- `docs/specs/persistance.md` ;
- `docs/specs/api-serveur.md` §5 et §9.

Les noms et le code sont les nôtres. Un crate `.ntb` pourra être branché en phase 1 grâce à une
correspondance champ par champ (§ « Correspondance `.ntb` »). Décision d'architecture :
`docs/adr/ADR-002-modele-donnees.md`.

```text
src/
  ids.rs        SiteId, OpId (Lamport), ItemId (= SeqId), Uuid, AssetHash, hachage déterministe
  values.rs     géométrie, couleurs, énumérations, fonds de page, assets, ancres, extrémités
  path.rs       codec des chemins, identique octet pour octet à format-ntb §5 (en-tête, f16/f32)
  lww.rs        registre LWW + macro Props / Patch / State (sérialisation compacte des stamps)
  rga.rs        séquence RGA en blocs : insertion, pierres tombales, résurrection, déplacement
  text.rs       texte riche : caractères (scalaires Unicode), marques, paragraphes, runs
  entities.rs   placement, métadonnées, pages, encre, formes, blocs, tableaux, connecteurs,
                groupes, enregistrements, commentaires
  op.rs         Op, Payload, dépendances causales, correspondance des types `.ntb`
  state.rs      NoteState : application totale des ops + requêtes pour le rendu
  engine.rs     livraison causale : FIFO par site, attente des dépendances, doublons
  undo.rs       inverses gardés, pile d'annulation par site
  note.rs       Note : horloge, journal, annulation, file d'envoi, acquittements, instantanés,
                historique (versions), relecture audio
  edit.rs       aides d'édition (rangs visibles → ops robustes en concurrence)
  log.rs        journal en ordre causal, ops manquantes, normalisation d'ops importées
  sync.rs       vecteurs de version, OpAck / NakError, file d'envoi avec renvoi
  presence.rs   ops transitoires : présence des pairs, aperçus d'interaction
  codec.rs      sérialisation postcard + enveloppe versionnée
```

Taille : environ 7 000 lignes dans `src/` (dont environ 750 de tests unitaires) et 1 900 lignes
de tests d'intégration. Il y a 76 tests et un doctest.

## Conception

### Identifiants et horloges

- `SiteId(u16)` : site attribué par le serveur. `SiteId::SERVER = 65535` est réservé aux ops du
  serveur (`AssetPersisted`). Le site 0 est le créateur par défaut d'une note locale.
- `OpId { counter: u32, site }` : horloge de Lamport, avec un ordre total (compteur, puis site).
  C'est l'ordre de rejeu et l'arbitre de tous les registres LWW. La disposition `.ntb`
  (`site u16`, bourrage, `timestamp u32`) relève du crate de conversion.
- `ItemId { op, index }` correspond au `SeqId` : le n-ième élément produit par une op (caractère
  d'une chaîne, page d'un `CreatePages`, ligne d'un `InsertTableAxis`).
- `EntityId = OpId` : une entité est identifiée par son op de création.
- Chaque op porte en plus un **rang dense par site** (`seq` = 1, 2, 3…). Il rend les vecteurs de
  version exacts, la détection de trou (`out_of_order`) triviale et le calcul « ops manquantes »
  direct. Pour une op importée, il se déduit en triant les ops du site par compteur :
  `log::normalize_foreign_ops`.
- Horodatages :
  - `client_time` : ms Unix, fourni par l'hôte ;
  - `server_time` : posé à l'acquittement ;
  - `audio_time` : horloge audio de la note ; absent, il vaut `client_time` (`Op::audio_clock`).

### Sémantique CRDT

| Objet | Mécanisme |
|---|---|
| Champs d'entité (couleur, largeur, position…) | Registre LWW par champ, départagé par `OpId`. Valeur de base = op de création |
| Ordre Z | Explicite (registre), sinon `client_time` de la création : une entité plus récente passe devant ; tri par (Z, `OpId`) |
| Suppression | Pierre tombale LWW ressuscitable : entités, pages, axes de tableau, caractères, marques |
| Texte | RGA : insertion après une ancre ; entre frères, le plus grand id d'abord ; un élément par scalaire Unicode |
| Ordre des pages, axes de tableau | Même RGA, sans contenu |
| Déplacement (pages, texte) | Nouvel emplacement + registre LWW « emplacement courant » : jamais de doublon |
| Styles de caractère | Marques ancrées aux caractères (`Before` / `After` / `StartOfDoc` / `EndOfDoc`) ; LWW par attribut et par caractère ; extensibles à droite sauf les liens |
| Styles de paragraphe, cases | Marques lues au **saut de ligne qui précède** chaque paragraphe (le premier n'en a pas) |
| Encre en cours de tracé | Lots `AppendInkPath` triés par op, ajoutés après la dernière réécriture du chemin (moveto de tête ignorés) ; queue provisoire LWW |
| Cellules de tableau créées en même temps | Texte rangé par coordonnées (table, ligne, colonne) : les deux entités sont des alias ; la plus petite est canonique |
| Champs PDF | LWW par (PDF, nom du champ) |

**RGA et ordre des `SeqId`.** Dans `.ntb`, les k caractères d'un `InsertString` sont tous des
enfants de l'ancre, rangés par `SeqId` décroissant (dans une même op, le rang 0 vient en
premier). Ici, ils forment une chaîne. Les deux formes donnent le même parcours, grâce à la
propriété de Lamport : tout élément a un compteur supérieur à celui de son ancre. Les
comparaisons à l'intérieur d'une même op n'interviennent jamais dans l'intégration. Les cas
d'entrelacement sont couverts par les tests.

### Livraison hors ordre et convergence

`NoteState::apply` est une fonction **totale** : une référence vers un objet absent ou d'un autre
type est ignorée de façon déterministe. `Engine` garantit l'ordre causal :

1. FIFO par site, par rang ;
2. dépendances explicites : une op attend les ops créatrices de tout ce qu'elle référence. Elle
   n'est jamais jetée ;
3. doublons ignorés.

Toutes les écritures commutent une fois leurs dépendances satisfaites. N'importe quel ordre de
livraison, avec retards et doublons, converge donc vers le même état. Les instantanés produits
sont même identiques octet pour octet.

### Annulation (par site, sûre en collaboration)

Avant d'appliquer une op locale, on calcule son **inverse** : anciennes valeurs des champs,
suppression de ce qui a été créé, résurrection de ce qui a été supprimé, retour aux anciens
emplacements, suppression de la marque de style.

Chaque inverse est **gardé** par l'op d'origine. Un champ n'est restauré que s'il porte encore la
valeur écrite par cette op ; la modification d'un pair est conservée. Un groupe sans plus rien
d'effectif est sauté.

L'annulation émet des ops ordinaires ; leurs inverses alimentent le rétablissement.

### Acquittements serveur (`api-serveur.md` §5.5)

`Note::on_ack` / `OpQueue` traitent quatre cas :

| Statut | Traitement |
|---|---|
| Accepté | L'op sort de la file ; `server_time` est reporté dans le journal ; `server_seq` est rendu |
| Doublon | Succès, avec les valeurs d'origine |
| Refus réessayable | L'op **et les suivantes** repartent en file, ce qui évite les trous (`out_of_order`). Délai : `retry_after_ms` du serveur, sinon exponentiel de 1 s à 60 s |
| Refus définitif | L'op est **neutralisée** dans le journal (`Payload::Neutralized`, même id, même rang) et l'état est reconstruit sans elle. Les ops qui en dépendaient perdent leurs références. La suite des rangs reste continue pour les pairs |

### Instantanés, compaction, historique, relecture

- `Note::snapshot_bytes()` encode l'état, le vecteur de version et les ops en attente.
  `Note::from_snapshot(site, bytes, tail)` recharge, puis rejoue la queue.
- `Note::compact(before)` intègre à la base, conservée encodée, le plus long préfixe d'ops
  antérieures. L'état courant ne change pas. Un pair trop en retard reçoit `NeedSnapshot`.
- **Versions** (`api-serveur.md` §9) : `Note::history_sessions(&SessionRules::default())` découpe
  le journal :
  - nouvelle version après 10 min sans op ;
  - 30 min au plus par version ;
  - coupure **avant** une op qui efface au moins 90 % du texte de la note.

  `Note::state_through(last_op)` donne le contenu d'une version, et `Note::state_at(t)` l'état à
  un instant.
- **Relecture audio** : `NoteState::entities_on_page_at_audio_time(page, t)` répond
  immédiatement, car chaque entité garde le temps audio de sa création, sur l'horloge audio de la
  note. `Note::state_at_audio_time(t)` fait un rejeu complet.

### Ops sans annulation, site provisoire

- `Note::commit_untracked(payload)` émet une op locale comme `commit` (identifiant, rang,
  horodatages, file d'envoi) **sans entrée d'annulation** ni effet sur la pile de
  rétablissement : arrivée d'un enregistrement audio, ops produites par le système.
- `resite::resite` réécrit les ops jamais envoyées d'un site provisoire sur le réplica attribué
  par le serveur : identifiants `(réplica, base + rang)` au-delà de tout compteur connu,
  références dans les charges utiles (par la forme serde, où tout `OpId` est un objet
  `{counter, site}`), rangs `seq` à la suite. Utilisé par `nb-sync` à la première ouverture en
  ligne.

### Ops transitoires

Une op est transitoire si elle porte `transient` (interaction + délai), ou si c'est une
`Presence` ou une `EndTransient`. Elle n'a pas de rang, ne touche pas l'état, n'est jamais
journalisée et expire. `PresenceTracker` garde la présence des pairs et les ops des interactions
en cours.

### Graphes de fonctions (extension Dowze Note, écran 37)

- `EntityBody::Graph(Box<GraphState>)`, `EntityKind::Graph`, ops `Payload::CreateGraph` et
  `Payload::ModifyGraphs` (placées après `Study`, en fin d'enum : compatibilité postcard),
  `PayloadKind::{CreateGraph, ModifyGraphs}`. Registre LWW par champ (`GraphProps`) : cadre
  (`size`), fonctions (`GraphFunction` : source + couleur), bornes X/Y (`GraphRange`),
  libellés, unités π, courbes seules, quadrillage, points remarquables, épaisseur, corps des
  étiquettes. Annulation, convergence et instantanés comme les autres entités (`tests/graph.rs`) ;
  `ntb_kind() = None` : `nb-ntb` les garde dans une entrée d'extension. Aides
  `Note::create_graph` / `Note::modify_graph`.

### Étude : paquets, cartes, répétition espacée (`study`)

- **Paquets et cartes.** Ce sont des entités de la note, sans placement, créées et modifiées
  par `Payload::Study(StudyOp)` (variante d'extension en fin d'enum).
  - Ils se synchronisent et s'annulent comme le reste ; ils se suppriment par `SetDeleted`.
  - Une carte porte `deck`, `front`, `back`, `origin`, `suspended` et `order`, chacun en
    registre LWW.
  - Chaque face (`CardFace`) contient du texte, des plages de style (`CharStyle`), et
    éventuellement un extrait d'encre (chemins encodés comme en `.ntb`, origine page et zone)
    ou une image.
  - Vues : `NoteState::decks()`, `cards(deck)`, `card_count()`. Aides d'édition :
    `create_deck`, `create_cards` (une étape d'annulation), `modify_card`…
- **Progression.** Elle est propre à l'utilisateur et reste hors du journal partagé.
  `Scheduler::replay` rejoue un journal de `Review { card, at_ms, rating }` de façon
  déterministe.
  - L'algorithme est de la famille SM-2, avec les notes Again, Hard, Good et Easy.
  - Phases : nouvelle, apprentissage (étapes de 1 et 10 min), révision, réapprentissage
    (10 min).
  - Facilité initiale 2,5, minimum 1,3. Again en révision retire 0,2 ; Hard retire 0,15 ;
    Easy ajoute 0,15, avec un bonus de 1,3. Une révision en retard compte une partie du
    retard.
  - `preview` donne l'échéance qu'aurait chaque bouton. `queue` place d'abord les cartes en
    apprentissage, puis les cartes échues, puis au plus N nouvelles. `counts` donne les
    compteurs.
- **Stockage du journal de révisions.** C'est `nb-store` qui le conserve (`append_review`,
  `reviews`, `reset_reviews`).

## Correspondance `.ntb`

`Payload::ntb_kind()` donne le discriminant `.ntb` de chaque op, ou `None` pour une extension.

| `.ntb` | Dowze Note | Notes pour le convertisseur |
|---|---|---|
| 1 `SetMetadata` | `SetMetadata` | Enveloppe `Set*` sans valeur (« non défini ») → valeur de création, puis défaut |
| 2 `AssetCloudPersisted` | `AssetPersisted` | site 65535 |
| 3 `CreatePage` | `CreatePages` | `Location` ↔ `after` ; `PageCount` ↔ `count` |
| 4 `ModifyPage` | `ModifyPages { patch, move_to }` | `MoveTo.ToId` ↔ `MoveTarget::After` |
| 5 / 6 `Create/ModifyRecording` | `CreateRecording` / `ModifyRecording` | |
| 7 / 8 `InsertChar` / `InsertString` | `InsertText` | 1 scalaire → 7, sinon 8 ; `TextField` absent ↔ `BODY_TEXT` |
| 9 / 10 `RemoveChar(s)` | `RemoveText` | 1 caractère → 9, sinon 10 |
| 11 `ReviveChars` | `ReviveText` | |
| 12 `ModifyStyle` | `SetCharStyle` | `SetX` sans valeur ↔ `Some(None)` / `Some(false)` |
| 13 `ModifyParagraphStyle` | `SetParagraphStyle { start, end }` | sauts de ligne (`SeqId` facultatifs) ; `IsChecked` obsolète → `UpdateCheckbox` |
| 14 `ClearStyle` | `ClearStyle` | |
| 15–17 `CreateInk` / `AddPathElements` / `ModifyInk` | `CreateInk` / `AppendInkPath` / `ModifyInks` | chemins recopiés **tels quels** (même codec) ; `StyleMap` = `style_map` |
| 18 / 19 `Create/ModifyShape` | `CreateShape` / `ModifyShapes` | `ArrowHead::Single` ↔ `arrow_head` |
| 20 / 21 `Create/ModifyGroup` | `CreateGroup` / `ModifyGroup` | |
| 22 / 23 `Create/ModifyBlock` | `CreateBlock` / `ModifyBlocks` | `PositionLocked` ↔ `placement.locked` |
| 24 `ModifyPositions` | `ModifyPlacements` | `.ntb` exige `Page` et `Origin` ensemble : l'exportateur complète avec l'origine courante |
| 25 `DeleteEntities` | `SetDeleted { delete, revive }` | les six listes ↔ cibles `Entity` / `Page` / `TableAxis` |
| 26 `TransientInteractionEnded` | `EndTransient` | toujours transitoire |
| 27 `ModifyPDFField` | `SetPdfField` | |
| 28 `UpdateCheckbox` | `SetCheckbox` | `Location` absent = premier paragraphe |
| 29 `PeerInteraction` | `Presence` | toujours transitoire |
| 30 / 31 `Create/ModifyComment` | `CreateComment` / `ModifyComment` | ancres canevas (page, point), texte (ancre, focus), entités, réponse |
| 32 / 33 `Create/ModifyConnector` | `CreateConnector` / `ModifyConnectors` | extrémité libre = page + position |
| 34–36 tableaux | `ModifyTable` / `CreateTableCell` / `InsertTableAxis` | axes initiaux : `(op du bloc, i)` |
| — | `MoveText` | extension : à exporter en suppression + réinsertion |
| — | `SetDeleted` d'une `Mark` | extension (annulation d'un style) : à exporter en `ModifyStyle` compensatoires calculés sur l'état |
| — | `Neutralized` | jamais exportée |

Importation : `log::normalize_foreign_ops` écarte les ops transitoires, trie par `Id` (un fichier
n'est pas en ordre de rejeu), garde une copie par `Id` (de préférence celle qui porte un
`ServerTime`) et numérote les rangs.

## Décision de sérialisation : postcard (serde)

Les ops et les instantanés internes sont encodés avec **postcard**. C'est un format serde
compact, à entiers en varint et sans schéma embarqué, placé dans une enveloppe `ENCR` + type +
`FORMAT_VERSION`. L'alternative était FlatBuffers via `planus`, avec notre propre `.fbs`.

1. **Un seul schéma, le code Rust**, sans code généré à tenir à jour pendant la phase 1.
2. **Compacité** : 80 o/op en moyenne sur le test d'échelle, chemins d'encre compris. FlatBuffers
   paie des vtables, des offsets et de l'alignement sur chaque petite table.
3. **Le « zéro copie » n'apporte rien ici** : une op est appliquée une fois, et un instantané est
   reconstruit en structures mémoire de toute façon.
4. **Portabilité** : `no_std` + `alloc`, compatible wasm ; le format postcard 1.x est gelé.

Contrepartie : il n'y a pas d'ajout de champ rétrocompatible comme avec FlatBuffers. Règle :
variantes d'enum ajoutées en fin, et montée de `FORMAT_VERSION` avec migration pour tout
changement incompatible.

Le format `.ntb` (FlatBuffers) est lu et écrit par le crate séparé `nb-ntb` (FlatBuffers écrit à
la main, voir son README), selon la table ci-dessus. Les chemins d'encre sont déjà dans le format
binaire `.ntb`.

Ajustements faits en phase 1 pour une correspondance exacte :

- `PdfPageSource` décrit une **plage** de pages (`page_offset`, `pages_consumed`, une
  `crop_boxes` par page), comme `PDFAsset`. La page PDF affichée est
  `NoteState::pdf_page_index(page)`, soit `page_offset` + rang de la page dans l'op qui a posé le
  fond.
- `Alignment` ne garde que les valeurs `.ntb` : naturel, gauche, centre, droite.
- `Note::translate` écrit la page et l'origine ensemble, comme `ModifyPositions`.
- `Rga::elem_of_slot` passe d'un emplacement à son élément ; il sert aux ancres de pages.

## Chiffres mesurés

Machine : Intel Core i9-9880H 2,3 GHz, 16 Go, macOS, `--release`. La machine était chargée
(compilation d'autres crates, charge moyenne de 20 à 40) : les durées sont des ordres de grandeur,
les tailles sont exactes.

```text
CARGO_TARGET_DIR=target-model cargo test --release -p nb-model --test scale -- --ignored --nocapture
```

**Mélange de 1 005 001 ops.** Il est produit par 4 sites qui se synchronisent toutes les
2 500 ops locales. Les chemins sont relatifs à l'origine du trait, donc en f16 :

| Type d'op | Part |
|---|---|
| `CreateInk` (6 à 11 éléments) | 25 % |
| `AppendInkPath` (lots de 5 éléments) | 30 % |
| `InsertText` (frappe caractère par caractère) | 20 % |
| `ModifyPlacements` | 8 % |
| `ModifyInks` | 5 % |
| `SetCharStyle` | 4 % |
| `SetDeleted` | 3 % |
| `CreatePages` | 2 % |
| `RemoveText` | 2 % |
| `SetMetadata` | 1 % |

**État final** : 20 171 pages, 251 243 entités et 181 680 caractères.

| Mesure | Valeur |
|---|---|
| Application, ordre causal (réplique fraîche) | **≈ 920 000 ops/s** au calme ; 150 000 ops/s sous forte charge |
| Application, sites brassés (attente max. ≈ 12 000 ops) | ≈ 690 000 ops/s au calme |
| Ops locales (inverse d'annulation + file d'envoi) | 100 000 à 150 000 ops/s |
| Journal encodé | 80,5 Mo, **80 o/op** |
| Instantané | **75,1 Mo** ; écriture 0,2 à 0,3 s au calme |
| Rechargement depuis l'instantané | **≈ 0,6 s** au calme |
| Mémoire de l'état matérialisé | 281 Mo, soit ≈ 1,1 Ko par trait, chemin compris |
| État à t/2 (rejeu de 500 000 ops) | ≈ 0,25 s au calme |
| Taille en mémoire d'une `Op` / d'une `Payload` | 144 o / 72 o |

« Au calme » renvoie à la première série de mesures, faite avant l'alignement sur la
spécification, sur une machine moins chargée. Les chemins de code critiques (RGA, LWW, moteur)
n'ont pas changé depuis.

**Convergence** :

- proptest standard : 2 × 96 cas, de 3 à 5 répliques, jusqu'à 200 actions ;
- variante longue (ignorée par défaut) : 992 scénarios, 1 984 000 actions,
  **1 000 662 ops persistées, aucune divergence** ;
- mutations volontaires du code (règle de saut du RGA, ordre LWW) : détectées en moins d'une
  seconde.

## Tests

```text
CARGO_TARGET_DIR=target-model cargo test -p nb-model                 # 76 tests + doctest
CARGO_TARGET_DIR=target-model cargo test --release -p nb-model -- --include-ignored --nocapture
CARGO_TARGET_DIR=target-model cargo clippy -p nb-model --all-targets -- -D warnings
CARGO_TARGET_DIR=target-model cargo build --target wasm32-unknown-unknown -p nb-model
```

| Fichier | Contenu |
|---|---|
| `src/*` (unitaires) | RGA, marques et paragraphes, codec des chemins (exemples A et B de la spécification, octet pour octet), LWW et sérialisation compacte, file d'envoi, vecteurs de version, livraison hors ordre, présence, enveloppes, normalisation d'ops importées |
| `tests/ops.rs` | un test par famille d'op : réplication en ordre inverse, aller-retour binaire, rechargement. Couverture des 36 types `.ntb`. Alias de cellules concurrentes. `ModifyPages` déplacement + fond annulable |
| `tests/text_rga.rs` | frappe concurrente au même endroit, début de document, insertion dans une plage supprimée, suppression / résurrection, styles qui se chevauchent, frappe en lisière de gras, coupure de paragraphe, déplacements concurrents, collage de 20 000 caractères |
| `tests/undo.rs` | annuler / rétablir ; restauration du seul champ annulé ; pas d'écrasement d'une écriture distante plus récente ; groupe mort sauté ; texte d'un pair conservé ; suppression annulée avec modification concurrente ; trait entier ; pages et marques ; annulations concurrentes |
| `tests/history.rs` | état à un instant, compaction, instantané + queue + ops en attente, relecture audio, acquittements, versions (pause, plafond, effacement massif), op refusée neutralisée |
| `tests/convergence.rs` | proptest : 3 à 5 répliques, 20 types d'édition (corps de la note compris) + annuler / rétablir, livraison aléatoire avec retards et doublons ; variante texte ; variante longue de 1 M d'ops |
| `tests/scale.rs` | test d'échelle sur 1 M d'ops |

## Limites connues

- **Mémoire** : un `Reg` par champ, soit environ 1,1 Ko par trait. Une forme gelée pour les
  entités jamais modifiées est à faire.
- **Historique** : rejeu depuis la base, sans points de reprise. Pierres tombales jamais
  collectées.
- **RGA** : pas d'entrelacement pour la frappe vers l'avant. Deux frappes concurrentes
  « à reculons » peuvent s'entrelacer ; Fugue corrigerait ce cas (voir l'ADR).
- **Groupes** : la liste des membres est un LWW unique.
- **Validation** minimale (le serveur valide) : une op qui référence un objet jamais créé reste en
  attente (`pending_len`).
- **Extensions** sans équivalent `.ntb` : `MoveText`, suppression de marque, `Neutralized`. Le
  convertisseur doit les réécrire (table ci-dessus).
- **Enveloppes `Set*` « non défini »** : elles sont importées comme la valeur de création. Le sens
  est identique, mais l'aller-retour octet pour octet d'un tel champ n'est pas garanti.
- La taille du binaire wasm reste à mesurer : il faut d'abord une façade `cdylib`.

## Points à trancher avec les autres équipes

1. **Identifiants serveur.** `api-serveur.md` §5.1 propose `replica_id u32` et `counter u64`, alors
   que `.ntb` impose `site u16` et `timestamp u32`. Le modèle suit `.ntb`. Le serveur doit
   l'adopter, ou le convertisseur borner les valeurs.
2. **Détection de trou.** Avec des compteurs de Lamport, le serveur ne peut pas voir un trou
   (règle 5 de §5.5) sans rang dense par réplica. Il faut transporter `seq` (ou l'id de l'op
   précédente du réplica) dans `ops.push`.
3. **Refus définitif.** Pour ne pas bloquer les ops suivantes du réplica, le serveur doit
   enregistrer l'op refusée comme consommée et livrer aux pairs un marqueur neutre, équivalent de
   `Payload::Neutralized`.
4. **Erreur dans `format-ntb.md` §5.6, exemple A.** Le contrôle 1 est annoncé en (13, 0), mais les
   octets `00 4a` codent 12,0 en f16 (13 s'écrit `80 4a`). Le test reproduit les octets.

## Ce qui reste pour la phase 1

1. Fait : `nb-ntb` (lecture et écriture `.ntb`, import `.note`) et `nb-store` (stockage local).
   Reste à jouer les aller-retours sur des fichiers témoins produits par le banc d'observation.
2. Base d'historique persistée dans `nb-store`.
3. Points de reprise d'historique ; réduction mémoire (arène de chemins, état gelé).
4. Gomme partielle par sous-chemins (moveto internes, `StyleMap` par sous-chemin).
5. Validation (`format-ntb.md` §7) côté serveur et à l'import.
6. Fuzzing (`cargo-fuzz`), objectif 10 M d'ops sans divergence. Façade wasm-bindgen / UniFFI.
