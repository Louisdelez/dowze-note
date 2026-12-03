# Politique de sauvegarde et de restauration

> Brouillon du 14 novembre 2026. Les valeurs dépendent de l'hébergeur `<À DÉCIDER>` ; la
> procédure de rejeu des effacements est implémentée (`server/src/compliance.rs`).

## Ce qui est sauvegardé

| Élément | Méthode | Fréquence | Conservation |
|---|---|---|---|
| PostgreSQL | sauvegarde physique continue (WAL archivé + base complète, ex. pgBackRest ou service géré) | continue, base complète quotidienne | 35 jours, restauration à l'instant près sur 7 jours |
| Stockage objet (notes, instantanés, assets, exports) | versionnement du compartiment + réplication vers une seconde région de l'UE | continue | versions non courantes supprimées après 35 jours |
| Secrets (`DOWZE_NOTE_SIGNING_SECRET`, `DOWZE_NOTE_DATA_KEY`, clés des magasins) | coffre de secrets de l'hébergeur, jamais dans les sauvegardes de données | à chaque rotation | versions précédentes 35 jours |

Les sauvegardes sont chiffrées au repos `<À VÉRIFIER chez l'hébergeur>`, dans l'UE, accessibles à
deux personnes nommées `<À DÉCIDER>`, chaque accès journalisé. Les jetons de calendrier et URL ICS
restent chiffrés avec `DOWZE_NOTE_DATA_KEY` à l'intérieur des sauvegardes.

## Effacement et sauvegardes

Une donnée effacée (suppression de compte, purge de la corbeille) reste dans les sauvegardes
jusqu'à leur rotation (35 jours au plus), sans être utilisée. Les objets supprimés du stockage
(versions non courantes) suivent la même durée.

## Restauration

1. Restaurer la base (et, si besoin, le stockage objet) à l'instant choisi.
2. Démarrer le serveur avec `DOWZE_NOTE_OPERATOR_TOKEN` défini, **sans ouvrir le trafic public**.
3. Rejouer les effacements survenus après l'instant restauré :

   ```sh
   curl -X POST -H "Authorization: Bearer $DOWZE_NOTE_OPERATOR_TOKEN" \
        https://<api>/v1/operator/privacy/replay-deletions
   ```

   Le serveur relit `privacy_events` (`kind = 'account_erased'`) et efface à nouveau tout compte
   qui y figure mais existe encore dans la base restaurée. Pour que cela fonctionne quand la
   restauration remonte avant l'effacement, **exporter `privacy_events` de la base courante avant
   la restauration et le réimporter ensuite** (table sans clé étrangère, insertion simple ;
   doublons sans effet).
4. Vérifier : `select count(*) from users u join privacy_events e on e.user_id = u.user_id
   where e.kind = 'account_erased' and u.deleted_at_ms is null` doit valoir 0.
5. Ouvrir le trafic ; noter l'opération dans le registre des incidents.

## Essais

Restauration complète dans un environnement isolé chaque trimestre `<À DÉCIDER>`, avec mesure du
temps de reprise (objectif `<4 h>`) et de la perte de données maximale (objectif `<5 min>`).
