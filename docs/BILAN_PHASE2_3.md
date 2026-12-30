# Bilan des phases 2 et 3 — 13 novembre 2026

**Français** | [English](en/BILAN_PHASE2_3.md) | [简体中文](zh-CN/BILAN_PHASE2_3.md)

Référence : `docs/PLAN_PRODUCTION.md` §4, phases 2 (« audio, recherche, révision ») et 3 (« synchronisation »).

## Phase 2 — ce qui existe

| Composant | Dossier | État | Vérification |
|---|---|---|---|
| Audio | `engine/crates/nb-audio` | ✔ Opus (ropus), lecture symphonia, écriture Ogg résistante aux plantages, capture cpal, vitesse WSOLA, relecture synchronisée | tests du moteur ; capture réelle non testée |
| Recherche | `engine/crates/nb-search` | ✔ tantivy (natif), index maison (wasm), repli des accents français, extraits surlignés | tests ; index mis à jour à chaque enregistrement et à chaque op distante |
| Révision | `nb-model` (`Payload::Study`), `nb-app` | ✔ paquets, cartes, séance À revoir / Difficile / Bien / Facile, import TXT / CSV / `.apkg` (3 000 cartes max), export CSV | capture 37, 38 |
| Formats | `engine/crates/nb-ntb` | ✔ export Markdown, RTF, texte, images de pages ; archive de bibliothèque | aller-retour |
| Client de synchro | `engine/crates/nb-sync`, `nb-proto` | ✔ état, ops en attente, pairs, lecture seule ; désactivé par défaut | test de convergence contre le vrai serveur |
| Commandes communes | `engine/crates/nb-app` | ✔ couche `EditCommand` : sélection, pages, papier, mise en page, outils, images (rognage 8 poignées, rotation, miroir) | 76 tests, clippy propre, wasm |
| **Bureau** | `apps/dowze-note-desktop` | ✔ onglets et sélecteur ⌘K, présentation sur 2e écran, mode concentration, impression, export PNG/JPEG, pipette et roue chromatique, liens, rechercher/remplacer, tableaux, formules, corps sans pages, 12 modèles de page dessinés par nous, autocollants, image → encre, pincement trackpad, enregistreur et panneau audio | 46 captures dans `apps/dowze-note-desktop/captures/` |

## Phase 3 — serveur de synchronisation

`server/` : axum + PostgreSQL 17, types du protocole partagés avec les clients (`nb-proto`).

- Comptes (lien par e-mail, Apple, Google, Microsoft via OIDC), synchronisation temps réel (un acteur par note),
  partage, historique des versions, commentaires, quotas, fonctions IA branchées sur l'API Claude (clé lue dans l'environnement).
- **Convergence** : trois vrais clients `nb-sync` éditent en même temps avec coupures, doublons et désordre →
  documents identiques au serveur.
- **Charge** : 200 connexions, 10 022 ops/s, confirmation p50 8,1 ms, aucun rejet. 14 tests d'intégration.

## Écarts connus

- Bureau : les images sont toujours dessinées sous l'encre ; le copier-coller ne transporte ni blocs de texte ni groupes ;
  onglets non réordonnables à la souris ; synchro en `ws://` seulement, sans rattrapage REST ; corps éditable seulement sans pages.
- Export M4A : contient de l'Opus, pas de l'AAC.
- Plafond de commentaires : 256 (offres) contre 2 000 (API) — à trancher.
- Dupliquer ou restaurer en copie garde les identifiants d'op d'origine.
- Un `.ntb` simple perd les paquets et les cartes de révision.
- Entrée stylet Windows (`WM_POINTER`) écrite mais jamais compilée pour Windows.

## Non vérifié ici (matériel ou comptes manquants)

Deuxième écran, vraie tablette ou stylet, gestes réels du trackpad, micro réel, boîte d'impression, saisie IME réelle,
stockage objet cloud, Stripe, App Store, Google Play, calendriers, API Claude (pas de clé), image Docker (pas de Docker).

## En cours

- Web et iPad/iPhone : adoption des nouveautés de `nb-app` (audio, recherche, révision, synchro, édition).
- `nb-model` : commit sans entrée d'annulation (remplace un contournement), champ instantané dans `LogChunk`,
  test de bout en bout de deux applications contre le vrai serveur.
- **Phase 4 démarrée** : transcription (whisper), écriture manuscrite / OCR / maths / graphes,
  Learn (résumés, quiz, cartes, Chat, MCP), import YouTube, conversion Office.
