# nb-proto — protocole de synchronisation

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Ce crate définit les types de fil partagés par le client (`nb-sync`) et le serveur. Ils
suivent `docs/specs/api-serveur.md` §4.3, §5 et §11. Le serveur doit dépendre de ce crate
plutôt que de recopier les types.

## Trames

- **WebSocket.** Chaque trame est **binaire** : un octet de version (`PROTOCOL_VERSION = 2`),
  puis une `Envelope { msg_id, reply_to, body: Message }` encodée en postcard. Les fonctions
  `encode` et `decode` s'en chargent ; une version inconnue renvoie `ProtoError::Version`.
- **REST.** Les corps `application/vnd.dowze-note.ops` (`OpBatch`, `OpResults`, `LogChunk`) suivent
  le même schéma, avec `encode_value` et `decode_value`.
- **Ops.** Elles voyagent déjà encodées : `WireOp { id, seq, bytes }`, où `bytes` provient de
  `nb_model::codec::encode_op`. Le serveur vérifie le rang et les tailles sans décoder la
  charge utile, puis stocke les octets tels quels. Il les relivre en
  `DeliveredOp { server_seq, server_time_ms, op }`.

- **Rattrapage après la rétention.** Quand le début du journal a été supprimé, `LogChunk` porte
  `snapshot: Some(LogSnapshot { up_to_seq, bytes })` (instantané `nb-model` au rang qui précède
  la première op conservée) et `from_seq = up_to_seq + 1`.

## Versions

| Version | Changement |
|---|---|
| 1 | version initiale |
| 2 | champ `LogChunk::snapshot` (en fin de structure) ; un corps de version 1 est refusé par l'octet de version (`ProtoError::Version(1)`) |
| 2 (ajout) | `MutationKind::FolderRestore` en dernière variante : les discriminants existants ne changent pas, pas de nouvelle version |

## Messages

| Domaine | Messages |
|---|---|
| Session | `Hello`, `Welcome`, `Goodbye`, `Error`, `Ping`, `Pong` |
| Bibliothèque | `LibraryWatch`, `LibraryDelta`, `LibraryResync`, `LibraryMutate`, `LibraryMutateResult` (14 types de mutation, clé d'idempotence ; `folder.restore` ajouté en fin d'enum) |
| Compte | `EntitlementsChanged`, `Notify` |
| Note | `NoteOpen` (avec `known_seq`, réplica), `NoteOpened`, `NoteClose`, `NoteRevoked` |
| Ops | `OpsPush`, `OpsResult` (`Accepted`, `Duplicate`, `Rejected { error, expected_seq }`), `OpsDeliver`, `OpsReceived`, `OpsTransient` |
| Présence | `PresenceSet`, `PresencePeers`, `PresenceLeft` |

## Erreurs

`ErrorCode` regroupe le catalogue de §2 et les codes de synchronisation. Chaque code a une
valeur par défaut pour `retryable` (`ErrorCode::default_retryable`).

## Limites

| Constante | Valeur |
|---|---|
| `MAX_OP_BYTES` | 1 Mio |
| `MAX_BATCH_BYTES` | 4 Mio (`split_batches`) |
| `DELIVERY_WINDOW` | 8 livraisons non accusées par note |
| `REDELIVERY_MS` | 10 s |
| `HEARTBEAT_MS` | 25 s ; fermeture après 3 battements manqués |
| `CATCH_UP_VIA_REST_OPS` | 5 000 ; au-delà, rattrapage en REST |
| `MAX_MUTATIONS_PER_BATCH` | 500 |

## Compatibilité

postcard n'est pas auto-descriptif, d'où deux règles :

- une nouvelle variante s'ajoute **en fin** d'enum ;
- tout changement incompatible incrémente `PROTOCOL_VERSION`.

Le même principe vaut pour `nb_model::op::Payload` : la variante `Study`, ajoutée en phase 2,
est en dernière position. Un serveur qui stocke les octets sans les décoder n'est pas touché.
