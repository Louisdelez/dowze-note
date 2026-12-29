# ADR-010 — Serveur : architecture, ordre des ops, montée en charge

**Français** | [English](../en/adr/ADR-010-serveur.md) | [简体中文](../zh-CN/adr/ADR-010-serveur.md)

- **Statut** : accepté (phase 3, `server/`)
- **Date** : 13 novembre 2026
- **Portée** : `server/` ; contraint `nb-proto`, `nb-sync`, l'exploitation
- **Documents liés** :
  - `docs/specs/api-serveur.md` ;
  - `docs/specs/offres-quotas.md` ;
  - `docs/PLAN_PRODUCTION.md` §3.5 et phase 3 ;
  - `docs/adr/ADR-002-modele-donnees.md` ;
  - `server/README.md`.

## Contexte

Le serveur valide, ordonne, stocke et diffuse les ops des notes. Il ne fusionne pas leur contenu,
qui est un CRDT (ADR-002). Il porte aussi les comptes, la bibliothèque, les assets, le partage,
l'historique, les droits et les services (IA, transcription, calendrier, facturation,
organisations).

Les exigences fortes viennent de §5.5 :

- `server_seq` sans trou par note ;
- acceptation dans l'ordre du rang `seq` de chaque réplica ;
- refus définitif remplacé par une op neutre ;
- livraisons accusées après écriture durable ;
- reprise sans perte.

## Décision

### Pile

- **HTTP et WebSocket** : axum 0.8 et tokio.
- **Base** : PostgreSQL 17 via sqlx (requêtes à l'exécution, migrations embarquées).
- **Stockage objet** : derrière le trait `BlobStore`, implémenté avec `object_store` (disque local
  ou S3).
- **Bus** : derrière le trait `Bus`, en mémoire ou Redis pub/sub.
- **Traces** : `tracing`, avec accroche OpenTelemetry (fonction `otel`). Métriques Prometheus.
- **Fil** : types de `nb-proto` (postcard). Les ops voyagent encodées et sont **stockées sans
  réencodage**. Le serveur ne les décode que pour valider, compacter et calculer l'historique.

### Un acteur par note : l'ordre

Un acteur tokio par note ouverte (`sync/hub.rs`) est le **seul écrivain** du journal de la note
sur le nœud.

1. **Validation**, op par op :
   - réplica de l'appareil ;
   - rang attendu (`duplicate` / `out_of_order` avec `expected_seq`) ;
   - décodage `nb-model` ;
   - compteur de Lamport croissant ;
   - dépendances causales connues ;
   - droit d'écriture, ou droit de commenter pour les lecteurs si `viewers_can_comment` ;
   - règles des commentaires (256 caractères, auteur, compteur) ;
   - assets disponibles (sinon `asset_pending`) ;
   - taille d'op d'au plus 1 Mio.
2. **Refus définitif** : le rang est consommé par une op `Neutralized` (même identifiant, même
   rang), stockée et diffusée. Le renvoi d'une op neutralisée rejoue le refus, jamais un succès.
3. **Validation groupée** : l'acteur regroupe jusqu'à 256 commandes en attente dans une seule
   transaction (`insert … select from unnest(…)` pour les ops). En cas d'échec, l'état mémoire
   est restauré et les ops reçoivent `server_busy` (réessayable).
4. **Après validation** :
   - la queue récente (20 000 ops) est publiée en mémoire partagée ;
   - les connexions abonnées sont prévenues ;
   - elles pompent leurs livraisons : fenêtre de 8, renvoi à l'identique après 10 s, lecture en
     base au-delà de la queue en mémoire, `catch_up_via_rest` au-delà de 5 000 ops.
5. **Présence** : regroupée toutes les 100 ms ; pair inactif après 60 s ; au plus 10
   `presence.set` par seconde.
6. **Limites de session** : 50 éditeurs et 200 lecteurs en direct par défaut.
7. **Arrêt de l'acteur** après 60 s sans abonné ni commande. Le canal est fermé, le reste est
   traité, puis l'entrée de la table est retirée. Une nouvelle commande relance un acteur qui
   recharge l'état depuis la base. Il n'y a donc jamais deux écrivains sur un nœud.
8. **Garde-fou en base** : clés `(note_id, server_seq)` et `(note_id, replica_id, seq)`.

### Compaction et historique

- **Instantanés** : au-delà de 10 000 ops ou 16 Mio depuis le dernier, une tâche de fond
  matérialise la note avec `nb-model` (`Note::from_snapshot` + queue) et écrit
  `Note::snapshot_bytes()` dans le stockage objet. Ils servent `GET /snapshot`, l'historique et
  la purge.
- **Purge** : elle supprime les ops plus anciennes que la rétention (90 jours) et couvertes par
  un instantané conservé.
- **Versions** : `Note::history_sessions` les calcule côté serveur, depuis la plus ancienne base
  nécessaire, avec mise en cache par `(note, head_seq)`. `version_id` est le `server_seq` de la
  dernière op. L'état d'une version dépend du plan du lecteur : `available`, `locked`, ou
  masquée.

### Bibliothèque, droits, tâches

- **Bibliothèque** : une séquence par utilisateur (`users.library_seq`) et un journal
  `library_log` d'entités touchées. Les deltas sont recalculés à la lecture : état courant ou
  retrait si l'entité n'est plus visible. Les mutations sont idempotentes par `mutation_id`, avec
  un arbitrage LWW par champ (`field_clock` : `issued_at_ms`, puis `user_id`).
- **Rôle effectif** : une fonction SQL `note_role(user, note)` prend le maximum de :
  - propriétaire ;
  - membre ;
  - rôle d'espace ;
  - lien public visité, sauf contrôle d'organisation.
- **Droits** : les plans sont en table, rechargés chaque minute. Les compteurs sont incrémentés
  de façon atomique sur toutes les fenêtres de la clé.
- **Tâches** (IA, transcription, export) : file PostgreSQL (`for update skip locked`), réessais
  à délai croissant, événements en table relus par SSE avec `Last-Event-ID`.

### Phase 4 : IA, MCP, imports

- **Modèles**
  - Le trait `AiProvider` porte des requêtes à **sorties structurées** (schéma JSON
    `output_config.format`) et à **outils stricts**.
  - `claude-sonnet-5-5` sert pour la qualité (résumé, quiz, cartes, « Finish my notes »,
    chat), `claude-haiku-5-5` pour les tâches légères.
  - Il n'y a pas de repli côté serveur : la spécification ne l'exige pas.
- **Matériel d'étude dans la note**
  - Les cartes générées sont des ops `Payload::Study` écrites sur le réplica serveur 65535.
  - Le hub construit ces ops sur une note `nb-model` amorcée (rang et horloge de Lamport
    alignés, commande `ServerOps`). Ces ops ne référencent que des entités qu'elles créent, ce
    qui évite toute réécriture d'identifiants.
- **Chat avec outils** :
  - le serveur exécute seul les outils de lecture de titres ;
  - les autres outils attendent l'approbation (tour `tool_result`) ;
  - les blocs de l'assistant sont conservés tels quels pour être renvoyés au modèle ;
  - l'annulation abandonne le futur de génération.
- **MCP** : SDK officiel `rmcp` (Streamable HTTP sans état) monté dans le routeur axum, derrière
  une couche d'autorisation par jeton d'application connectée (OAuth 2.1 + PKCE, enregistrement
  dynamique).
- **Processus séparés**
  - Conversions Office : LibreOffice dans un processus isolé, avec délai, limites et préfixe
    `bwrap` / `firejail`.
  - Transcription : `nb-transcribe` (whisper.cpp) dans le service `transcribe-worker`, car
    `rusqlite`, que tire `nb-transcribe`, ne peut pas cohabiter avec `sqlx`.

## Plan de montée en charge

1. **Un nœud** (aujourd'hui). Le test de charge, 200 connexions × 50 ops/s pendant 60 s, est
   mesuré dans `server/README.md` et résumé plus bas.
2. **Plusieurs nœuds sans état de session.**
   - Les routes REST sont sans état. Les jetons d'accès sont signés : leur vérification se fait
     sans base, seule la révocation est vérifiée, avec un cache de 10 s.
   - Le bus passe à Redis (`DOWZE_NOTE_REDIS_URL`) : chaque nœud publie les événements utilisateur
     (deltas de bibliothèque, droits, notifications, révocations) et les événements de note,
     puis distribue localement ce qu'il reçoit.
3. **Propriété des notes par hachage cohérent.**
   - Une note ouverte est servie par un seul nœud, choisi par hachage cohérent (rendez-vous) de
     `note_id` sur l'ensemble des nœuds vivants, publié dans Redis avec des baux de 10 s.
   - La répartition des WebSocket se fait par appareil. Un nœud qui reçoit `note.open` pour une
     note dont il n'est pas propriétaire relaie push, livraisons et présence vers le nœud
     propriétaire, sur un canal interne (gRPC, ou un flux Redis par note).
   - Variante plus simple : le répartiteur route `/v1/sync` par appareil, puis le client
     rattache ses notes au bon nœud.
   - Au changement de propriétaire (bail perdu, `draining`), l'ancien nœud arrête ses acteurs,
     ce qui provoque `goodbye{draining, resume_token}`. Le nouveau recharge depuis la base. La
     contrainte `(note_id, server_seq)` empêche tout double écrivain, même en cas de partition.
4. **Partitionnement PostgreSQL.**
   - `note_ops` est déjà partitionnée par **hachage de `note_id`** (16 partitions). Les index
     restent compacts, et `VACUUM` ou la purge se font partition par partition.
   - Étape suivante : sous-partitionnement par plage de `server_time_ms` pour supprimer les
     données au-delà de la rétention par `DROP PARTITION`.
   - Au-delà d'une base : répartition des partitions par `note_id` sur plusieurs serveurs
     (Citus, ou routage applicatif cohérent avec la propriété des notes du point 3). Les tables
     de comptes et de bibliothèque restent sur un primaire avec réplicas en lecture.
5. **Stockage** : instantanés et assets sont dans S3, et les URL présignées déchargent les
   transferts. Un CDN peut servir les URL de lecture signées.

## Mesures

Machine : Intel i9-9880H, 8 cœurs et 16 fils, macOS, PostgreSQL 17 local avec `fsync` et
`synchronous_commit` actifs. Serveur et générateur sont deux processus distincts.

Commande : `loadtest --sockets 200 --rate 50 --duration 60 --notes 40`.

| Mesure | Valeur |
|---|---|
| Débit | 10 022 ops/s acceptées ; 40 080 ops/s livrées aux pairs ; 0 refus |
| Latence d'acquittement | p50 8,1 ms ; p99 66,2 ms |
| CPU du serveur | 3,4 cœurs en moyenne (environ 21 % de la machine), hors PostgreSQL |
| Mémoire du serveur | RSS de 136 Mio |

Le détail est dans la section Charge de `server/README.md`.

## Conséquences

- L'ordre par note ne dépend pas de verrous en base : il est porté par l'acteur. La base ne voit
  que des insertions groupées, ce qui permet de valider plusieurs milliers de lots par seconde
  sur un nœud.
- Le serveur dépend de `nb-model` pour décoder et matérialiser. Toute évolution du format
  (`FORMAT_VERSION`, nouvelles variantes en fin d'enum) doit être déployée sur le serveur
  **avant** les clients.
- Points ouverts :
  - relais inter-nœuds (point 3) à implémenter ;
  - vérification réelle des reçus App Store et Google Play ;
  - fuseau des compteurs mensuels ;
  - champ « instantané » dans `LogChunk` (à proposer à `nb-proto`, ajout en fin de structure
    avec `PROTOCOL_VERSION` incrémenté).
