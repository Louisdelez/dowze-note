# nb-store — stockage local

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

`nb-store` est la persistance locale de Dowze Note. Il suit `docs/specs/persistance.md`, sans copier
le code d'origine : bibliothèque, journal d'ops par note, instantanés, assets, vignettes, audio,
file de mutations, réglages et recherches récentes. La décision d'architecture est dans
`docs/adr/ADR-004-stockage.md`.

| Module | Cible | Rôle |
|---|---|---|
| `store` | toutes | trait `Store` : primitives par backend, opérations composées écrites une seule fois (ouverture, compaction, corbeille, favoris, récents, flux audio prêts) |
| `sqlite` | natif | `SqliteStore` : SQLite embarqué (rusqlite), WAL, migrations par `user_version` |
| `memory` | toutes | `MemStore` : même sémantique en mémoire, avec journal des lignes modifiées et export / import complets |
| `idb` | `wasm32` | `IdbStore` : `MemStore` persisté dans IndexedDB, un object store par table, une transaction par `flush` |
| `server` | natif | un seul écrivain pour toutes les fenêtres, avec diffusions |

Taille : environ 2 400 lignes de code et 470 lignes de tests.

## Tables (schéma 1)

| Table | Clé | Index | Contenu |
|---|---|---|---|
| `library` | ligne unique | — | espaces par défaut, curseur de séquence, identifiant d'appareil |
| `workspace` | id | — | espaces de travail |
| `organizer` | id | espace, parent, type, verrou | dossiers, sujets (couleur, émoji, verrou), séparateurs, ordre des frères |
| `note` | id | espace, organiseur, favori, enregistrements, `deleted_at`, dernière ouverture | résumés de notes |
| `op` | `local_seq` (rang d'écriture) ; unique (note, site, compteur) | (note, `local_seq`), (note, envoi) | journal : `seq`, horodatage, `server_seq`, état d'envoi, op encodée |
| `snapshot` | (note, `covered`) | — | instantanés `nb-model` ; on garde les *n* derniers |
| `asset` | SHA-512 | état d'envoi | contenu, type MIME, taille |
| `thumbnail` | note | état d'envoi | PNG, site, horodatage logique |
| `audio_stream`, `audio_segment` | id | (note), (dernière écriture), (flux, date) | enregistrement en cours, segments |
| `mutation` | clé d'idempotence | date | mutations de bibliothèque en attente |
| `setting` | clé | — | réglages |
| `recent_search` | requête en minuscules | date | 20 recherches au plus |

## Garanties

- **Atomicité.** Chaque appel d'écriture est une transaction. Un lot d'ops est écrit entièrement
  ou pas du tout. Le test d'arrêt brutal le vérifie :
  1. un processus enfant écrit des lots de 50 ops en boucle ;
  2. il est tué par `SIGKILL` après 40 lots ;
  3. au rechargement, `integrity_check` passe, le nombre d'ops est un multiple de 50, tout lot
     annoncé est présent et la note se rouvre.
- **WAL et `synchronous = NORMAL`.** Aucun arrêt de l'application ne perd de donnée validée. Une
  coupure de courant peut perdre les dernières transactions, mais jamais corrompre la base.
- **Journal d'écriture anticipée.** L'op est écrite avant tout envoi réseau (`append_ops`, puis
  `pending_ops` pour la file). Les acquittements (`mark_uploaded`) reportent `server_time` dans
  l'op stockée.
- **Refus définitif.** `neutralize_op` remplace l'op par une op neutralisée, en cohérence avec
  `nb-model`.
- **Ouvrir une note** (`open_note`) : dernier instantané, puis ops de rang local supérieur. Les
  ops locales non confirmées repartent dans la file d'envoi.
- **Compaction** (`compact_note`) : un nouvel instantané est écrit quand la queue dépasse
  10 000 ops ou 16 Mio. Il couvre le plus long préfixe d'ops stockées que la note en mémoire
  contient. `prune_ops` supprime ensuite les ops confirmées et anciennes couvertes par
  l'instantané (rétention de l'historique).
- **Migrations.** `user_version` ; chaque migration s'exécute dans une transaction. Une base plus
  récente que le code est **refusée** (`StoreError::TooNew`) : jamais d'effacement silencieux,
  contrairement à l'original qui supprime la base.
- **Même sémantique partout.** Un proptest applique les mêmes 1 à 60 opérations aléatoires à
  SQLite et à `MemStore`, puis compare tous les résultats et toutes les requêtes, ainsi que le
  rechargement de `MemStore`.

## Coordination multi-fenêtres

Le modèle est celui de l'original (`persistance.md` §1, §9) : un seul écrivain par profil.

- **Natif.** `server::StoreServer::spawn(store)` lance un fil qui possède la base. Chaque
  fenêtre est un `StoreClient` :
  - `call` exécute une requête sur ce fil ;
  - `append_ops` écrit puis diffuse ;
  - `events()` reçoit les diffusions des autres fenêtres (`OpsAppended`, `LibraryChanged`,
    `ThumbnailUpdated`, `AssetAvailable`).

  Les requêtes sont sérialisées. Deux fenêtres sur la même note partagent le même site via le
  serveur. Sur desktop multi-processus, le même protocole passe par l'IPC de l'hôte.
- **Web.** `IdbStore` vit dans le SharedWorker (`nb_shared_worker`), qui joue le rôle de serveur.
  Les fenêtres lui parlent par `MessagePort`. Un verrou Web Locks garantit qu'il n'y a qu'un
  serveur.

## Web : pourquoi IndexedDB et pas sqlite-wasm

`rusqlite` 0.42 sait cibler `wasm32-unknown-unknown` via `sqlite-wasm-rs`. Mais il faut alors
compiler le C de SQLite pour wasm, avec un clang muni de la cible wasm. Ce n'est pas le cas du
clang d'Apple ni de notre poste. Nous avons choisi `MemStore` + IndexedDB :

- c'est du Rust pur, qui se compile partout ;
- c'est le même stockage que l'original sur le web ;
- les données d'une note sont de toute façon chargées en mémoire à l'ouverture.

Le mode OPFS + sqlite-wasm reste possible plus tard derrière le même trait, si les volumes
l'exigent. Le test complet dans un navigateur viendra avec la coquille web : ici, le backend web
est seulement compilé (`cargo build --target wasm32-unknown-unknown -p nb-store`).

## Tests

| Test | Contenu |
|---|---|
| suite `exercise` | bibliothèque, organiseurs, filtres, tris, corbeille, récents, journal, envoi, neutralisation, compaction, élagage, assets, vignettes, audio, mutations, réglages, recherches, purge. Exécutée sur SQLite en mémoire, SQLite fichier (puis réouverture et contrôle du mode WAL) et `MemStore` |
| rechargement | `MemStore` rechargé depuis ses lignes et depuis son journal incrémental |
| migrations | refus d'un schéma futur |
| proptest | différentiel SQLite / mémoire |
| serveur | deux fenêtres, écritures concurrentes, diffusions |
| arrêt brutal | `SIGKILL` pendant les écritures |

```text
CARGO_TARGET_DIR=target-model cargo test -p nb-store
CARGO_TARGET_DIR=target-model cargo clippy -p nb-store --all-targets -- -D warnings
CARGO_TARGET_DIR=target-model cargo build --target wasm32-unknown-unknown -p nb-store
```

## Ajouts de la phase 2

- `settings_with_prefix` et `delete_setting` : documents de recherche (`search/doc/<uuid>`),
  curseurs de synchronisation (`sync/<note>/known_seq`, `sync/<note>/replica`).
- Journal de révisions d'étude, propre à l'utilisateur : `append_review`, `reviews`,
  `reset_reviews` (« Reset Progress »). Les clés `study/<note>/<instant>-<carte>` sont triées
  par instant.

- Références d'assets relevées dans les ops à chaque `append_ops` (`asset_refs`,
  `notes_for_asset`, réglages `asset/ref/…` et `asset/note/…`), tranche d'asset `asset_range`
  (SQLite : `substr` sur le BLOB), notes ayant des ops à envoyer (`notes_with_pending_ops`).

## Limites et suite

- Assets stockés en BLOB dans SQLite, ce qui suffit pour quelques Gio. Le passage à des fichiers
  nommés par SHA-512, avec une table d'état, est prévu si les PDF volumineux le demandent.
- La recherche plein texte est dans `nb-search` (tantivy en natif, index compact sur le web).
  Ses documents sont persistés ici.
- Le journal de révisions d'étude n'est pas encore synchronisé entre appareils. La route
  `GET /v1/study/due` du service est prévue pour cela.
- La file d'envoi des assets et des vignettes (tentatives, délais) relève de `nb-sync`. Le
  stockage ne fournit que les états et les listes « à envoyer ».
- `IdbStore` n'est pas encore testé dans un navigateur.
