# ADR-009 — Client de synchronisation et protocole partagé

**Français** | [English](../en/adr/ADR-009-sync-client.md) | [简体中文](../zh-CN/adr/ADR-009-sync-client.md)

- **Statut** : accepté (phase 2, crates `engine/crates/nb-proto` et `engine/crates/nb-sync`)
- **Date** : 13 novembre 2026
- **Documents liés** : `docs/specs/api-serveur.md` §4.3, §5, §11 ; ADR-002 (modèle de
  données) ; ADR-004 (stockage)

## Contexte

L'éditeur produit des ops CRDT (ADR-002) que `nb-store` journalise avec un état d'envoi
(ADR-004). Le client doit respecter le protocole de §5 :

- push et résultats par op : accepté, doublon, refusé, réessayable, `out_of_order` avec
  `expected_seq` ;
- livraisons accusées après écriture durable ;
- reprise avec `known_seq` ;
- présence, ops transitoires, mutations de bibliothèque idempotentes.

Il doit le faire de la même façon en natif (tokio) et sur le web (`WebSocket` du navigateur),
et rester testable sans réseau.

## Décisions

1. **Un crate de protocole partagé, `nb-proto`.**
   - Le client et le serveur utilisent les mêmes types.
   - Les trames WebSocket sont **binaires** : un octet de version, puis une `Envelope` en
     postcard. Les corps REST binaires (`OpBatch`, `OpResults`, `LogChunk`) sont encodés de la
     même façon.
   - Pourquoi postcard plutôt que JSON : les ops sont déjà en postcard (ADR-002), les trames
     sont plus compactes, et il n'y a pas de seconde sérialisation à maintenir.
   - Compatibilité : les variantes s'ajoutent en fin d'enum ; une rupture incrémente la
     version.
2. **Les ops voyagent encodées.** `WireOp` porte l'identifiant et le rang en clair, plus les
   octets de l'op. Le serveur valide l'ordre (`seq` dense par site) et les tailles sans
   décoder la charge utile, et stocke les octets tels quels.
   - Le modèle peut donc gagner des variantes (par exemple `Payload::Study`) sans redéployer
     le serveur.
   - Le serveur n'a pas besoin de `nb-model` pour relayer.
3. **Un client sans E/S.** `SyncClient` est un automate : il reçoit des trames, l'heure et des
   commandes, et produit des trames à envoyer, des fermetures et des événements. Les
   transports sont de fines couches :
   - `native::run` avec tokio-tungstenite ;
   - `web::WebSocketTransport` avec web-sys.

   Les tests pilotent l'automate face à un faux serveur qui applique les règles de §5.5, avec
   pertes, doublons, réordonnancements et reconnexions.
4. **`nb-store` est la seule source de vérité.**
   - La file d'envoi est l'ensemble des ops `Pending`. Il n'y a pas de seconde file en
     mémoire qui pourrait diverger après un arrêt brutal.
   - Les ops livrées sont écrites, puis le curseur `known_seq` est avancé, **avant**
     `ops.received`. Une livraison accusée est donc toujours sur disque.
   - Les mutations de bibliothèque sont dans la table de file d'attente de `nb-store`, avec
     leur clé d'idempotence.
5. **Gestion des refus.**
   - Un refus définitif **neutralise** l'op (ADR-002) : elle garde son rang, donc les ops
     suivantes du site restent valides. La note est rejouée sans elle.
   - Un refus réessayable attend `retry_after_ms`.
   - `out_of_order` renvoie tout à partir de `expected_seq`.
   - Un lot sans réponse au bout de 30 s est renvoyé ; le serveur répondra « doublon » pour
     ce qu'il avait déjà.
6. **Reconnexion et santé de la connexion.**
   - Délai exponentiel de 0,5 s à 30 s, avec ±20 % de gigue ; il revient au minimum après
     60 s de connexion stable.
   - Un battement toutes les 25 s ; fermeture après 3 battements manqués.
   - Au-delà de 5 000 ops de retard, rattrapage en REST.
   - `AuthExpired` attend un nouveau jeton. `ClientOutdated` arrête les reconnexions.

7. **Réplica et site provisoire** (ajouté après le test de bout en bout avec `nb-app`).
   L'application édite parfois une note avant que le serveur ne lui ait attribué de réplica
   (première ouverture, hors ligne) : elle utilise alors un site provisoire local. Le test a
   montré deux défauts sans traitement : ces ops ne partaient jamais (le client n'envoie que
   les ops du réplica), et le site provisoire pouvait coïncider avec le réplica d'un autre
   appareil (identifiants en collision). Décision : à `note.opened`, `nb-sync` réécrit les ops
   jamais envoyées des autres sites sur le réplica (`nb_model::resite`, `rewrite_pending_ops`)
   avant tout envoi, puis l'application rouvre la note sous le réplica ; elle ouvre
   directement sous le réplica quand il est déjà connu.
8. **Protocole 2 : instantané dans `LogChunk`.** Après suppression du début du journal
   (rétention), `GET /log` porte l'instantané qui le remplace. Le client l'installe comme base
   locale s'il couvre l'instantané local, sinon il signale l'erreur plutôt que de perdre des
   ops locales.

9. **Bibliothèque appliquée au stockage.** Les deltas et l'état complet du serveur sont
   appliqués à `nb-store` par `nb-sync` (et non laissés à chaque coquille) ; l'application
   relit sa vue. Les commandes locales produisent leurs mutations par différence de la
   bibliothèque avant et après la commande, ce qui couvre toutes les commandes sans les
   modifier une à une. L'espace privé local adopte l'identifiant du serveur à la première
   synchronisation, avant l'envoi de toute mutation.
10. **Sites provisoires réservés.** Les sites provisoires sont pris dans `[0xF000, 0xFFF0)`, avec
    un départ aléatoire par appareil ; le serveur n'y attribue jamais de réplica. Un client
    n'écrit aucune op distante tant qu'une op locale attend son réplica (réécriture d'abord,
    sinon report sans accusé). Une op locale non envoyée ne peut donc jamais partager
    l'identifiant d'une op distante : le cas où un appareil intégrait les ops d'un autre avant
    de réécrire les siennes, et perdait l'une des deux éditions, est impossible.

11. **Synchronisation indépendante des notes ouvertes.** Le client s'abonne lui-même, en
    arrière-plan, aux notes qui ont des ops en attente (copie, import, restauration), le temps
    de les envoyer. À la première attribution du réplica, tout le journal en attente est
    réécrit dans l'ordre de Lamport, pour que les rangs suivent la causalité même quand les ops
    copiées viennent de plusieurs sites, dont celui du réplica.
12. **`folder.restore`** (extension) : ajouté en fin d'enum, sans changer de version ; le serveur
    restaure le dossier, ses sous-dossiers et les notes envoyées à la corbeille au même instant.
13. **Une seule file HTTP.** Les rattrapages REST de la synchronisation passent par la même file
    que le calendrier et l'abonnement (`take_net_requests` / `NetResponse`) : les coquilles
    n'ont qu'un exécuteur HTTP générique.

14. **Assets.** Les références d'assets sont relevées dans les ops par `nb-store` à l'écriture
    du journal (aucun appelant ne peut l'oublier). Téléversement et téléchargement passent par
    la file HTTP commune, par morceaux, avec reprise (parties mémorisées, `Range`) et empreinte
    vérifiée des deux côtés ; le téléchargement est paresseux (notes ouvertes) avec des espaces
    réservés dans la vue.
15. **Copie serveur.** Une note déjà synchronisée se duplique par `POST /v1/notes/{id}/duplicate`
    plutôt que par une copie locale : l'historique compacté localement n'est pas perdu.

## Conséquences

- `nb-proto` est stable et le serveur peut en dépendre dès maintenant. Tout changement passe
  par la règle « ajout en fin d'enum ».
- L'application (`nb-app`) n'a pas à connaître le protocole : elle écrit ses ops dans
  `nb-store`, envoie `Command::Flush`, et applique les `SyncEvent` à ses notes ouvertes.
- La synchronisation des assets et des vignettes (envoi HTTP par contenu) et celle du journal
  de révisions d'étude ne sont pas couvertes ici ; elles viendront ensuite.
- Le transport web n'est pas encore testé dans un navigateur réel ; seule sa compilation pour
  `wasm32` est vérifiée.
