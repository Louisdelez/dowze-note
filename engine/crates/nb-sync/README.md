# nb-sync — client de synchronisation

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

C'est la partie client de `docs/specs/api-serveur.md` : §4.3 (bibliothèque), §5 (ops) et §11
(présence). Les types de fil sont ceux de `nb-proto`. Décisions : ADR-009.

## Architecture

- **`client::SyncClient`** est un automate **sans E/S**, le même sur toutes les cibles.
  - En entrée, il reçoit : trames reçues, connexion et déconnexion, heure courante, commandes
    de l'application.
  - En sortie, il produit des `Output` : `Send(trame)`, `Close` ou `Event(SyncEvent)`.
  - Les tests le pilotent directement face à un faux serveur qui applique les règles de §5.5.
- **`native::run`** (fonction `native-ws`, par défaut) est une boucle tokio-tungstenite. Elle
  gère la connexion, les commandes (`Command`), les minuteries et la reconnexion.
- **`web::WebSocketTransport`** (`wasm32`) enveloppe le `WebSocket` du navigateur, en mode
  binaire. L'hôte appelle `drain()` à chaque tour de boucle et transmet les trames au client.

## Garanties

- **File d'envoi = `nb-store`.** Les ops `Pending` de chaque note ouverte sont poussées par
  lots, dans la limite de 4 Mio et d'une op de 1 Mio au plus. Un lot sans réponse au bout de
  30 s est renvoyé.
- **Résultats.**
  - Une op `accepted` ou `duplicate` est marquée envoyée dans le stockage.
  - Un refus définitif neutralise l'op : elle garde son rang, ce qui ne bloque pas les
    suivantes, et `SyncEvent::Acks` la transmet à `Note::on_ack`.
  - Un refus réessayable est renvoyé après `retry_after_ms`.
  - Sur `out_of_order`, le client renvoie à partir de `expected_seq`.
- **Livraisons.** Les ops reçues sont écrites durablement (`append_ops` puis curseur
  `sync/<note>/known_seq`) **avant** l'envoi de `ops.received`. Au-delà de 5 000 ops de
  retard, le client émet `CatchUpViaRest` et le rattrapage se fait en REST
  (`apply_log_chunk`).
- **Reconnexion.**
  - Délai de 0,5 s à 30 s, doublé à chaque échec, avec ±20 % de gigue ; il revient à 0,5 s
    après 60 s de connexion stable.
  - Après trois battements manqués (25 s chacun), le client ferme la connexion.
  - À la reconnexion, chaque note est rouverte avec `known_seq` et son réplica mémorisé.
- **Bibliothèque** (module `library`).
  - `library.watch` à chaque connexion avec la dernière séquence connue ; chaque
    `library.delta` est **appliqué à `nb-store`** (espaces, dossiers, sujets, séparateurs,
    notes, titres, déplacements, corbeille, suppressions) avant d'être signalé à
    l'application.
  - `library.resync` (ou un trou de séquence) : `library_resync_needed()` devient vrai ; l'hôte
    lit `GET /v1/library` et passe le corps à `apply_library_snapshot`, qui remplace l'état local
    (sauf les créations locales encore en file) puis reprend les deltas.
  - À la première synchronisation, l'espace privé local prend l'identifiant de celui du
    serveur (dossiers, notes et mutations en file réécrits) ; aucune mutation ne part avant.
  - Sens montant : `diff_mutations(avant, après)` déduit d'une commande locale les mutations
    §4.3, dans un ordre sûr (dossiers parents d'abord, suppressions en dernier). Une note créée
    localement est rouverte côté serveur dès que sa `note.create` est appliquée.
  - `sort_key` ↔ `sibling_order` : 16 chiffres hexadécimaux qui conservent l'ordre des
    flottants.
- **Notes non ouvertes.** Toutes les 2 s (`BACKGROUND_SCAN_MS`), le client cherche les notes
  qui ont des ops en attente sans être ouvertes par l'application (copie, import,
  restauration, ops écrites sans éditeur) ; il s'y abonne en arrière-plan, envoie, puis se
  désabonne une fois tout acquitté. Si le réplica vient d'être attribué, toutes les ops en
  attente sont réécrites (même celles qui portent par hasard le site du réplica : journal
  copié de plusieurs sites, renuméroté dans l'ordre de Lamport).
- **Site provisoire.** Une note éditée avant que le serveur n'attribue de réplica à l'appareil
  porte des ops sous un site local provisoire, pris dans la plage réservée
  `[SiteId::PROVISIONAL_START, SiteId::PROVISIONAL_END)` (`0xF000…0xFFEF`), où le serveur
  n'attribue jamais de réplica. Aucune op distante n'est écrite pour une note qui a encore des
  ops locales sous un autre site que son réplica : elles sont d'abord réécrites, et si le
  réplica n'est pas encore attribué l'écriture est différée (pas d'accusé, le serveur
  relivrera). Une op livrée sous un site provisoire est refusée. À `note.opened`, ces ops jamais envoyées sont
  réécrites sur le réplica (`nb_model::resite` : identifiants, références, rangs) dans le
  stockage (`rewrite_pending_ops`), puis `SyncEvent::Resited` demande à l'application de
  rouvrir la note sous le réplica.
- **Rattrapage depuis un instantané.** Si `GET /log` renvoie un instantané (journal élagué),
  `apply_log_chunk` l'installe comme instantané local quand il couvre l'instantané local
  existant, avance `known_seq` et émet `SyncEvent::SnapshotLoaded`.
- **Présence et transitoires.** La présence est envoyée au plus toutes les 100 ms. Les ops
  transitoires sont diffusées sans être stockées.
- **Mutations de bibliothèque.** Elles sont mises en file dans `nb-store` avec leur clé
  d'idempotence et envoyées par lots de 500 au plus. Une mutation refusée définitivement est
  retirée de la file ; une mutation réessayable reste en file.

## HTTP (rattrapages)

Le client est sans E/S : les requêtes REST passent par l'application. Dans `nb-app`,
`SyncService::take_requests` produit `GET /v1/library` (après `library.resync`) et
`GET /v1/notes/{id}/log?after_seq=` (après `catch_up_via_rest`, page par page) ; elles sortent
par la file HTTP commune de `AppCore::take_net_requests` (source `NetSource::Sync`, avec le
calendrier et l'abonnement) et reviennent par `Command::NetResponse`. Échec (statut 0 ou
erreur) : nouvelle tentative après 5 s.

## Assets (dans `nb-app`, `SyncService`)

- **Références** : `nb-store` relève, à chaque écriture du journal (ops locales ou distantes),
  les assets référencés par les ops (`Payload::assets` : images, fonds PDF, enregistrements,
  images de cartes) : `asset_refs(note)`, `notes_for_asset(hash)`.
- **Téléversement** : assets locaux non envoyés, référencés par une note connue du serveur :
  `POST /v1/assets/prepare` (`present` : rien à envoyer), puis envoi direct, ou par parties au-delà
  du morceau (8 Mio par défaut) : chaque partie lue par tranche (`asset_range`), parties reçues
  mémorisées (reprise après coupure ou redémarrage), puis `complete`. Le serveur vérifie
  l'empreinte. À la fin, les ops refusées avec `asset_pending` repartent tout de suite.
- **Téléchargement paresseux** : assets des notes ouvertes absents du stockage,
  `GET /v1/assets/{sha}?note_id=&direct=true` par morceaux `Range`, empreinte vérifiée avant
  écriture (sinon nouvel essai) ; `EditorRecord::missing_assets` sert d'espace réservé dans la
  vue jusqu'à l'arrivée (`NoteEvent::AssetArrived` redessine).
- **Copie** : une note synchronisée se copie côté serveur (`POST /v1/notes/{id}/duplicate`, après
  envoi de ses ops en attente) : journal, instantanés et références d'assets du serveur, même si
  l'historique local a été compacté.

## Intégration

```rust
let mut client = SyncClient::new(SyncConfig::new(device_id, "dowze-note-desktop/1.0", token));
// natif
nb_sync::native::run("wss://api.example/v1/sync", &mut client, &mut store, rx, |ev| ui.push(ev), now_ms).await?;
// à chaque modification locale : store.append_ops(note, &ops, Pending) puis tx.send(Command::Flush)
```

Que faire de chaque événement :

| Événement | Action de l'application |
|---|---|
| `RemoteOps` | `note.receive_all(ops)` |
| `Acks` | `note.on_ack(..)` |
| `Transient` | `note.receive(..)` |
| `Peers` / `PeerLeft` | mettre à jour les curseurs des pairs |
| `NoteRevoked` | passer la note en lecture seule |
| `AuthExpired` | rafraîchir le jeton, puis `set_access_token` |

## Tests

- `tests/sync.rs` : 16 scénarios (dont site provisoire, collision d'identifiants provisoires
  reproduite puis corrigée, rattrapage par instantané) ;
- `tests/library.rs` : deltas (création, renommage, déplacement, corbeille, suppression),
  espace privé, état complet, mutations ordonnées ; dont des sessions aléatoires qui convergent avec pertes,
  doublons et reconnexions.
- `tests/ws.rs` : un vrai échange WebSocket en boucle locale.
- Contre le vrai serveur : `server/nb-sync-it` (`convergence.rs` avec des clients `nb-sync`,
  `app_e2e.rs` avec deux cœurs `nb-app`).
