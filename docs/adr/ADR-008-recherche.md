# ADR-008 — Recherche plein texte

**Français** | [English](../en/adr/ADR-008-recherche.md) | [简体中文](../zh-CN/adr/ADR-008-recherche.md)

- **Statut** : accepté (phase 2, crate `engine/crates/nb-search`)
- **Date** : 13 novembre 2026
- **Documents liés** : `docs/INVENTAIRE_FONCTIONS.md` §15 ; `docs/specs/persistance.md` ;
  ADR-002 (modèle de données) ; ADR-004 (stockage) ; ADR-006 (PDF)

## Contexte

La recherche doit couvrir, dans toute la bibliothèque, les titres, le texte tapé, le texte des
PDF, les transcriptions et la reconnaissance d'écriture. Les résultats sont groupés par note,
avec des extraits. Dans une note, ⌘F surligne chaque occurrence et permet de passer à la
précédente ou à la suivante, y compris sur le canevas (PDF, écriture).

Contraintes :

- le français : accents, casse et ligatures ;
- la frappe en cours (préfixe) et les fautes ;
- les mêmes résultats sur toutes les plateformes, web compris ;
- une indexation incrémentale à partir du flux d'ops ;
- au moins 5 000 notes.

## Décisions

1. **Un modèle de document à nous, indépendant de l'index.** Chaque note devient un
   `SearchDoc`, c'est-à-dire une liste de segments typés : titre, champ de texte,
   commentaire, page PDF, page d'écriture, morceau de transcription.
   - Chaque segment garde son texte d'origine et, au besoin, une boîte par caractère : boîtes
     de `nb-pdf`, ou boîte du mot reconnu.
   - Les extraits, ⌘F et le surlignage sur le canevas se calculent sur ce document, et non
     sur l'index. L'index ne sert qu'à **trouver et classer les notes**.
2. **Pliage et découpage partagés** (`fold`) :
   - NFKD, marques combinantes retirées, minuscules, ligatures `œ/æ/ß` ;
   - chaque mot garde sa plage de caractères dans le texte d'origine ;
   - le même code sert à l'indexation, aux requêtes et au surlignage, ce qui évite tout
     décalage entre ce qui est trouvé et ce qui est surligné.
3. **Sémantique de requête fixe**, la même pour les deux index :
   - tous les mots doivent figurer dans la note ;
   - le dernier mot est un préfixe pendant la frappe, ainsi que tout mot suivi de `*` ;
   - fautes tolérées selon la longueur du mot : 0, 1 ou 2.
   - Classement : BM25 (k1 = 1,2, b = 0,75), titre ×2, et un poids par type de correspondance
     (exact 1, préfixe 0,8, approché 0,6).
4. **Deux index derrière un trait `SearchIndex`** :
   - **tantivy** en natif. C'est le plus rapide : 0,7 s pour indexer 5 000 notes de 300
     mots, 2,8 ms par requête. Il reçoit notre découpeur.
   - **`MemIndex`** en Rust pur pour le web : 1,6 s et 3,8 ms. **tantivy 0.27 ne compile pas
     pour `wasm32-unknown-unknown`**, faute de backend `getrandom` pour le web (vérifié dans un
     crate d'essai). Forcer `getrandom/wasm_js` demanderait une option de compilation globale,
     imposée à tout l'espace de travail ; nous ne le faisons pas.

   Les deux index renvoient les mêmes notes sur le jeu de requêtes du banc.
5. **Indexation incrémentale.**
   - `Indexer::on_ops` calcule, à partir des ops appliquées, les segments touchés : titre,
     champs de texte (y compris suppression ou résurrection d'un bloc et des cellules de son
     tableau), commentaires. Il relit ces segments dans l'état.
   - Les sources externes (PDF, écriture, transcriptions) ont leurs propres points d'entrée.
     Leurs types d'entrée sont définis ici : `PdfPageText`, `HandwritingResult`,
     `TranscriptPart`.
6. **Persistance par `nb-store`.**
   - Les documents des notes modifiées sont écrits dans les réglages `search/doc/<uuid>`
     (postcard).
   - L'index est reconstruit au démarrage : 0,8 à 1,5 s pour 5 000 notes, en arrière-plan.
     Ce choix évite d'avoir deux formats d'index sur disque et un risque d'incohérence après
     un arrêt brutal.

## Conséquences

- Le web et le natif donnent les mêmes résultats ; seules les performances diffèrent.
- Un index persistant sur disque (répertoire tantivy en natif) pourra remplacer la
  reconstruction si les bibliothèques dépassent quelques dizaines de milliers de notes. Le
  trait le permet sans toucher aux appelants.
- Le document de recherche duplique le texte de la note : environ 14 Mo pour 5 000 notes de
  300 mots. C'est le prix d'extraits et de ⌘F disponibles sans ouvrir la note.
- Les cartes d'étude ne sont pas indexées pour l'instant.
