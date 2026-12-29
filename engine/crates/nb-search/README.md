# nb-search — recherche plein texte

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Recherche de la bibliothèque et recherche dans une note (⌘F) pour Dowze Note. Décisions : ADR-008.

## Ce qui est indexé

| Source | Segment (`SegmentKey`) | Entrée | Boîtes de surlignage |
|---|---|---|---|
| Titre | `Title` | état de la note | non |
| Texte tapé (corps, blocs, cellules) | `Text(TextKey)` | ops / état | non (le moteur de texte place la sélection) |
| Commentaires | `Comment(id)` | ops / état | non |
| Texte des PDF | `Pdf { asset, page }` | `PdfPageText` (caractères et boîtes de `nb-pdf`) | oui, une par caractère |
| Reconnaissance d'écriture | `Handwriting(page)` | `HandwritingResult` (mots, boîtes, traits, alternatives) | oui, boîte du mot |
| Transcriptions | `Transcript { recording, start_ms }` | `TranscriptPart` | non (position temporelle) |

## Utilisation

```rust
use nb_search::{SearchEngine, MemIndex};

let mut engine: SearchEngine<MemIndex> = SearchEngine::load(&store)?; // ou TantivyIndex en natif
engine.index_note(note_id, note.state());          // ouverture, import
engine.on_ops(note_id, note.state(), &applied_ops); // ensuite : incrémental
engine.set_pdf_text(note_id, &page_text);
let hits = engine.search("photosynth", 50, |id| !in_trash(id)); // groupé par note, extraits
let mut find = engine.find_in_note(note_id, "mitochondrie");     // ⌘F
find.next_hit(); find.prev_hit();                               // ⌘G / ⌘⇧G
engine.persist(&mut store)?;                                     // réglages `search/doc/<uuid>`
```

## Requêtes

- **Pliage** : minuscules, accents retirés (NFKD), ligatures `œ → oe`, `æ → ae`, `ß → ss`.
  « ÉTÉ », « ete » et « été » sont équivalents. Les positions renvoyées sont celles du texte
  d'origine (en caractères).
- **Préfixe** : le dernier mot pendant la frappe (pas d'espace final), ou tout mot suivi de `*`.
- **Fautes de frappe** : distance d'édition 0 jusqu'à 4 lettres, 1 de 5 à 8, 2 au-delà.
- Une note correspond si **tous** les mots s'y trouvent. Score BM25 (k1 = 1,2, b = 0,75) ; le
  titre compte double ; exact > préfixe > approché.

## Index

- `MemIndex` : Rust pur, dictionnaire trié (préfixes par intervalle), toutes cibles.
- `TantivyIndex` (fonction `tantivy`, par défaut, natif uniquement) : tantivy 0.27 en RAM
  avec notre découpeur. tantivy ne compile pas pour `wasm32-unknown-unknown` (dépendance
  `getrandom` sans backend web).

Les deux index sont reconstruits au démarrage à partir des documents persistés. Le document
d'une note sert aussi aux extraits et à ⌘F.

## Mesures

Release, Apple Silicon, 5 000 notes synthétiques de 300 mots (`cargo test -p nb-search --release -- --ignored`) :

| Index | Indexation | Requête (moyenne) | Persistance | Rechargement |
|---|---|---|---|---|
| `MemIndex` | 1,6 s | 3,8 ms | 26 ms (14,3 Mo) | 1,5 s |
| `TantivyIndex` | 0,7 s | 2,8 ms | 17 ms | 0,8 s |

Les deux index renvoient les mêmes résultats sur le jeu de requêtes du banc.

## Tests

`cargo test -p nb-search` couvre :

- le pliage ;
- la même suite sur les deux index ;
- l'indexation incrémentale à partir d'ops ;
- les boîtes PDF et d'écriture ;
- la navigation précédent / suivant ;
- la persistance et le rechargement.

Le banc est marqué `#[ignore]`.
