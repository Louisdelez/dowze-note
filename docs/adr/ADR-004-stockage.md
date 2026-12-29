# ADR-004 — Stockage local et format d'échange `.ntb`

**Français** | [English](../en/adr/ADR-004-stockage.md) | [简体中文](../zh-CN/adr/ADR-004-stockage.md)

- **Statut** : accepté (phase 1, crates `engine/crates/nb-store` et `engine/crates/nb-ntb`)
- **Date** : 13 novembre 2026
- **Documents liés** : `docs/specs/persistance.md` ; `docs/specs/format-ntb.md` et `.fbs` ;
  `docs/specs/api-serveur.md` §5 ; ADR-002 (modèle de données)

## Contexte

L'original stocke tout dans IndexedDB (bases `note`, `metadata`, `media`). Un seul serveur de
persistance, dans un SharedWorker ou une fenêtre cachée, sert toutes les fenêtres. Le cache
d'une note est son `NoteBundle` complet, réécrit au plus toutes les 5 s, plus les ops hors ligne.
Dowze Note doit faire de même sur toutes ses plateformes :

- natif : iPad, Mac, Windows, Linux, Android ;
- web.

Il doit aussi échanger des `.ntb` avec l'original.

## Décisions

### Stockage (`nb-store`)

1. **Un trait `Store`, deux backends.**
   - Natif : SQLite embarqué via `rusqlite` (`bundled`), en mode WAL avec
     `synchronous = NORMAL`. Une table par store de la spécification, mêmes clés et index.
   - Web : `MemStore` (Rust pur) persisté dans IndexedDB, avec une transaction par `flush`.

   Les opérations composées (ouvrir une note = instantané + queue, compaction, corbeille…)
   sont écrites une seule fois dans le trait. Un proptest différentiel garantit que les deux
   backends ont la même sémantique.
2. **sqlite-wasm + OPFS écarté pour l'instant.** Il exige de compiler SQLite en C pour wasm, avec
   un clang qui n'est pas disponible sur nos postes. IndexedDB, de son côté, est éprouvé par
   l'original. On pourra rouvrir la question derrière le même trait.
3. **Un seul écrivain.**
   - Natif : `StoreServer`, un fil qui possède la base, avec des clients par fenêtre et des
     diffusions.
   - Web : le SharedWorker.
4. **Améliorations par rapport à l'original.**
   - Instantanés et compaction locale (10 000 ops ou 16 Mio), sans changer le format d'échange.
   - Refus d'une base plus récente au lieu de l'effacer.
   - Op refusée neutralisée plutôt que supprimée.

### Échange (`nb-ntb`)

1. **FlatBuffers écrit à la main** (environ 400 lignes), plutôt que `planus` ou `flatc`.
   - Les unions de structs ne sont pas générables.
   - Les structs placés au-delà de la taille d'objet doivent être tolérés.
   - La sortie doit être déterministe.
2. **Une couche de conversion explicite.** Elle réécrit les extensions Dowze Note (`MoveText`,
   suppressions de marques, ops neutralisées) et complète `Page` / `Origin`. À l'import, elle
   résout les valeurs implicites : fond par défaut, ancres de pages, page des connecteurs.
3. **Import `.note` iOS** : le décodeur du prototype (`dowze-note-import`) est réutilisé derrière la
   fonction `legacy-note`. Le résultat est converti en ops, avec le PDF d'origine en fond
   vectoriel.

## Conséquences

- **Aller-retour `.ntb` sans perte** pour les ops exprimables : état identique et seconde
  écriture identique octet pour octet, sur les 34 types durables. Les quelques champs Dowze Note sans
  équivalent sont listés dans le README de `nb-ntb`.
- **Arrêt brutal.** Un `SIGKILL` pendant les écritures laisse une base intègre, avec des lots
  entiers.
- **Web.** Les écritures sont durables après `flush().await`. L'hôte doit appeler `flush` avant
  tout envoi réseau pour respecter le journal d'écriture anticipée.
- **Assets en BLOB SQLite.** Le passage à des fichiers par SHA-512 reste possible si les
  volumes l'exigent.
- **Notes compactées.** Leur export `.ntb` demande le journal complet ; la compaction locale
  n'élague que les ops confirmées et anciennes.
