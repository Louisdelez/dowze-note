# ADR-002 — Modèle de données : journal d'ops CRDT écrit par nous

**Français** | [English](../en/adr/ADR-002-modele-donnees.md) | [简体中文](../zh-CN/adr/ADR-002-modele-donnees.md)

- **Statut** : accepté (spike S3 de la phase 0, réalisé dans `engine/crates/nb-model`)
- **Date** : 13 novembre 2026
- **Portée** : `nb-model` ; contraint `nb-store`, `nb-sync`, `nb-ntb`, `nb-render` et le serveur
- **Documents liés** :
  - `docs/PLAN_PRODUCTION.md` §3.4, §4 (S3) et §5 ;
  - `docs/ANALYSE_REA.md` §4 ;
  - `docs/specs/format-ntb.md` et `docs/specs/format-ntb.fbs` ;
  - `docs/specs/persistance.md` ;
  - `docs/specs/api-serveur.md` §5 et §9 ;
  - `engine/crates/nb-model/README.md`.

## Contexte

Le prototype stocke une note comme un document JSON « à plat ». Il ne permet ni
synchronisation, ni collaboration, ni historique de versions, ni relecture audio fiable. L'analyse
de l'application d'origine (`ANALYSE_REA.md` §4) montre qu'une note y est un journal
d'opérations CRDT :

- identifiants de Lamport `Id{site:u16, timestamp:u32}` ;
- `AudioTime` porté par chaque op ;
- texte en RGA (`SeqId`, `Boundary`) ;
- 36 types de charge ;
- acquittements serveur `OpAck` avec `NakError`, `Duplicate` et `Retryable`.

Ce modèle porte des fonctions centrales du produit : synchronisation trait ↔ audio, versions sur
90 jours, collaboration en direct, annulation par op. L'interopérabilité `.ntb` demande en plus
une correspondance un pour un avec ces ops.

Exigences du spike S3 :

| Exigence | Détail |
|---|---|
| Convergence | Hors ligne, livraison dans le désordre et doublons tolérés ; prouvée par proptest sur 1 M d'ops |
| Cible | Compilation wasm |
| Annulation | Par site, sûre en collaboration |
| Instantanés | Avec compaction |
| Historique | État à un instant donné, et état à un temps audio donné |
| Performances | Apply ≥ 100 000 ops/s ; rechargement d'une grosse note en moins d'une seconde |

## Options étudiées

| Option | Pour | Contre |
|---|---|---|
| **Automerge 2/3** (Rust, wasm) | Modèle JSON général, texte riche (marques type Peritext), stockage colonnaire très compact, protocole de sync éprouvé, historique complet intégré | Identifiants d'acteur de 16 octets et changements groupés : pas de correspondance 1:1 avec les ops `.ntb` (`site u16`, 36 types). Pas de gestionnaire d'annulation. Pas de champ « temps audio » par op (seulement des métadonnées par changement). Mémoire et latence plus élevées sur de très gros documents. Le modèle d'encre (chemins f16 diffusés en direct) serait un détournement de listes ou d'octets opaques. |
| **Yrs** (portage Rust de Yjs) | Très rapide, encodage compact, `UndoManager` avec origines suivies, protocole de présence (« awareness »), large écosystème | Conflits de `Y.Map` départagés par identifiant client, pas par LWW Lamport par champ. Pas de déplacement natif dans les tableaux (expérimental). Le ramasse-miettes des suppressions est incompatible avec l'historique, sauf à le désactiver. Client id `u64` aléatoire. Sémantique et ids éloignés du `.ntb` : la couche de conversion deviendrait une réécriture. |
| **Loro** (Rust) | Texte Fugue (minimise l'entrelacement), texte riche type Peritext, listes et arbres avec déplacement, voyage dans le temps (`checkout`), instantanés « superficiels », gestionnaire d'annulation, excellentes performances | Projet jeune (1.0 fin 2024), API et format encore mouvants. Ids de pair `u64`. Même problème de correspondance avec les 36 ops observées et `audio_time` par op. Dépendance lourde pour wasm. Nous lierions le format de stockage de Dowze Note à celui d'un tiers. |
| **diamond-types** | Texte très rapide | Texte seul : il manquerait tout le canevas. |
| **CRDT maison, aligné sur le modèle observé** | Correspondance 1:1 avec les ops `.ntb` (`OpId` ↔ `Id`). Sémantique choisie champ par champ : LWW Lamport, RGA, marques, déplacements. `audio_time`, `server_time`, `OpAck` et ops transitoires natifs. Format et coût mémoire maîtrisés, peu de dépendances (serde, postcard, half). | La justesse est à notre charge : il faut une batterie de tests de propriétés et du fuzzing. Moins d'optimisations : pas de stockage colonnaire, mémoire par champ plus élevée. Les cas fins (entrelacement à reculons, déplacements de blocs de texte) sont à traiter nous-mêmes. |

## Décision

Nous écrivons notre propre CRDT dans `nb-model`. Sa sémantique est alignée sur le modèle
observé : Lamport `OpId{counter, site}`, LWW par champ, pierres tombales ressuscitables, RGA pour
le texte, les pages et les axes de tableau, déplacement par emplacement + registre LWW, marques de
style ancrées aux caractères. Les 36 types d'op portent nos propres noms.

Le modèle suit la spécification `format-ntb` partout où elle tranche :

- les paragraphes sont identifiés par le saut de ligne qui les précède ;
- un élément de texte correspond à un scalaire Unicode ;
- `TextField` absent désigne le corps de la note ;
- l'ordre Z implicite vaut le `ClientTime` de la création ;
- le temps audio vaut `AudioTime`, sinon `ClientTime` ;
- des cellules de tableau concurrentes sont des alias (le texte est rangé par coordonnées) ;
- les chemins d'encre utilisent le même codec, octet pour octet ;
- la file `AddPathElements` ignore les moveto de tête des lots ajoutés.

Chaque op Dowze Note a un type `.ntb` (`Payload::ntb_kind`), à trois extensions près : `MoveText`, la
suppression de marque et `Neutralized`.

Ajouts par rapport au modèle observé :

1. Un **rang dense par site** (`seq`) dans chaque op. Il rend les vecteurs de version exacts, la
   déduplication triviale et le calcul « ops manquantes depuis un vecteur » direct. Il donne aussi
   au serveur le moyen de détecter un trou (`out_of_order`). Pour une op importée, il se déduit
   des compteurs.
2. Une op **neutralisée** (`Payload::Neutralized`) remplace dans le journal une op refusée
   définitivement par le serveur. L'état est reconstruit sans elle, et la suite des rangs reste
   continue pour les pairs.

La sérialisation interne utilise **postcard** (serde) dans une enveloppe versionnée. FlatBuffers
(`planus`) est réservé au crate d'interopérabilité `nb-ntb`. Le README du crate détaille les
raisons.

Les bibliothèques étudiées restent des références de conception :

- Peritext (Automerge, Loro) pour les marques extensibles ;
- l'`UndoManager` de Yjs pour l'annulation par origine ;
- Fugue (Loro) pour l'entrelacement.

Si les tests de frappe concurrente « à reculons » révèlent un problème d'ergonomie, nous
remplacerons la règle d'intégration RGA par Fugue. Cela reste local à `rga.rs` et ne change pas
le format des ops.

## Conséquences

### Positives (mesurées sur le spike)

- **Convergence** : 1 000 662 ops persistées sur 992 scénarios aléatoires, de 3 à 5 répliques,
  avec livraison brassée, retards et doublons. Aucune divergence, et des instantanés identiques
  octet pour octet. Deux mutations volontaires du code (LWW, intégration RGA) sont détectées en
  moins d'une seconde.

- **Mesures sur 1 M d'ops** (i9-9880H, release) :

  | Mesure | Valeur |
  |---|---|
  | Application, ordre causal | ≈ 920 000 ops/s |
  | Application, ordre brassé | ≈ 690 000 ops/s |
  | Journal encodé | 80 o/op |
  | Instantané | 75,1 Mo |
  | Rechargement | 0,56 s |
  | État à t/2 | 0,23 s |

- **Annulation sûre en collaboration** : chaque inverse est gardé par l'op d'origine.
- **wasm** : `cargo build --target wasm32-unknown-unknown -p nb-model` passe (pas de threads, de
  fichiers, d'horloge ni d'aléa).
- **Interopérabilité `.ntb`** : la conversion reste mécanique (table des 36 ops dans le README).

### Négatives et risques

- La justesse dépend de nos tests. Le fuzzing (`cargo-fuzz`) et l'objectif §5 (10 M d'ops sans
  divergence) sont inscrits en phase 1.
- La mémoire de l'état est d'environ 1,1 Ko par trait, à cause d'un registre par champ. Une forme
  gelée ou une arène est prévue en phase 1.
- L'historique rejoue depuis la base compactée, sans points de reprise : à ajouter dans
  `nb-store`.
- Postcard ne décrit pas son contenu. Toute évolution incompatible des types demande une montée
  de `FORMAT_VERSION` et une migration ; les variantes d'enum ne s'ajoutent qu'en fin.
- Le serveur doit valider les ops (causalité, rang dense, contraintes de fond de page, longueur
  du titre), faute de quoi une op mal formée peut rester en attente chez les clients.

### Points ouverts avec le serveur

`api-serveur.md` §5.1 propose des identifiants `u32` / `u64`, alors que `.ntb` impose `u16` /
`u32`. Il faut aussi y transporter le rang `seq` et prévoir un marqueur neutre pour les ops
refusées. Le détail est dans le README du crate.

### Suivi

À réévaluer à la fin de la phase 1, sur les fichiers de référence réels (`tests/golden/`), selon
trois critères :

1. mémoire sur les plus grosses notes du banc ;
2. ergonomie de la frappe concurrente ;
3. coût de la conversion `.ntb`.

Si l'un d'eux échoue nettement, la sortie de secours est Loro pour le texte seul, derrière la même
interface `RichText`.
