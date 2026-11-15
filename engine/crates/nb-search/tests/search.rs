//! Recherche : même suite sur l'index mémoire et sur tantivy ; indexation incrémentale depuis
//! les ops ; persistance ; banc d'essai sur 5 000 notes (ignoré par défaut).

use nb_model::prelude::*;
use nb_search::*;
use nb_store::{MemStore, Store};

fn note_with(site: u16, title: &str, body: &str) -> (Note, EntityId) {
    let mut n = Note::new(NoteHeader::default(), SiteId(site));
    n.commit(Payload::SetMetadata(MetadataPatch { title: Some(title.into()), ..Default::default() }.into()));
    let p = n.append_page();
    let b = n.create_text_block(p, Point::default());
    n.insert_text(b, 0, body);
    (n, b)
}

fn suite<I: SearchIndex + Default>() {
    let mut e: SearchEngine<I> = SearchEngine::new();
    let docs = [
        (Uuid(1), "Biologie cellulaire", "La photosynthèse a lieu dans les chloroplastes. L'été dernier, nous avons étudié la mitose."),
        (Uuid(2), "Histoire", "Les œuvres de la Renaissance ; Noël à Florence. La mitose n'a rien à voir ici."),
        (Uuid(3), "Mitose", "Phases : prophase, métaphase, anaphase, télophase."),
        (Uuid(4), "Cuisine", "Crème brûlée et pâte feuilletée."),
    ];
    for (id, title, body) in docs {
        let (n, _) = note_with(1, title, body);
        e.index_note(id, n.state());
    }
    let ids = |hits: &[NoteHit]| hits.iter().map(|h| h.note.0).collect::<Vec<_>>();
    // Pliage casse / accents / ligatures, dans les deux sens.
    assert_eq!(ids(&e.search("ete ", 10, |_| true)), vec![1]);
    assert_eq!(ids(&e.search("ÉTÉ ", 10, |_| true)), vec![1]);
    assert_eq!(ids(&e.search("oeuvres ", 10, |_| true)), vec![2]);
    assert_eq!(ids(&e.search("noel ", 10, |_| true)), vec![2]);
    assert_eq!(ids(&e.search("creme brulee ", 10, |_| true)), vec![4]);
    // Préfixe pendant la frappe ; pas de préfixe après une espace.
    assert_eq!(ids(&e.search("photosyn", 10, |_| true)), vec![1]);
    assert!(e.search("photosyn ", 10, |_| true).is_empty());
    assert_eq!(ids(&e.search("pro* phases ", 10, |_| true)), vec![3]);
    // Fautes de frappe.
    assert_eq!(ids(&e.search("photosinthese ", 10, |_| true)), vec![1]);
    assert_eq!(ids(&e.search("chloroplaste ", 10, |_| true)), vec![1]);
    // Tous les mots, titre et corps confondus ; le titre l'emporte.
    assert_eq!(ids(&e.search("biologie mitose ", 10, |_| true)), vec![1]);
    let m = e.search("mitose ", 10, |_| true);
    assert_eq!(m.len(), 3);
    assert_eq!(m[0].note, Uuid(3), "correspondance dans le titre en tête");
    // Filtre (corbeille, dossier…).
    assert_eq!(e.search("mitose ", 10, |n| n != Uuid(3)).len(), 2);
    // Extraits surlignés.
    let h = &e.search("ete ", 10, |_| true)[0];
    assert_eq!(h.title, "Biologie cellulaire");
    let s = &h.snippets[0];
    let hl: Vec<String> = s.highlights.iter().map(|r| s.text.chars().skip(r.start).take(r.end - r.start).collect()).collect();
    assert_eq!(hl, vec!["été".to_string()]);
    // Retrait.
    e.remove_note(Uuid(3));
    assert_eq!(e.search("mitose ", 10, |_| true).len(), 2);
}

#[test]
fn memory_index_suite() {
    suite::<MemIndex>();
}

#[cfg(feature = "tantivy")]
#[test]
fn tantivy_index_suite() {
    suite::<TantivyIndex>();
}

#[test]
fn incremental_indexing_from_ops_and_external_sources() {
    let mut e: SearchEngine<MemIndex> = SearchEngine::new();
    let id = Uuid(10);
    let (mut n, b) = note_with(1, "Cours", "alpha");
    e.index_note(id, n.state());
    // Frappe : seules les ops passent par l'indexeur.
    n.insert_text(b, 5, " bêta");
    let ops: Vec<Op> = n.log().iter().rev().take(1).cloned().collect();
    e.on_ops(id, n.state(), &ops);
    assert_eq!(e.search("beta ", 5, |_| true).len(), 1);
    // Corps de la note, commentaire, cellule de tableau.
    n.insert_text(nb_model::op::BODY_TEXT, 0, "gamma");
    let p = n.state().page_at(0).unwrap();
    n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Canvas { page: p, origin: Point::default() }, text: "delta".into(), resolved: false }.into()));
    let t = n.create_block(p, Point::default(), BlockProps { kind: BlockKind::Table, ..Default::default() }, None);
    let cell = n.commit(Payload::CreateTableCell(TableCell { table: t, row: t.item(0), column: t.item(0) }));
    n.insert_text(cell, 0, "epsilon");
    let all: Vec<Op> = n.log().iter().cloned().collect();
    e.on_ops(id, n.state(), &all[all.len() - 6..]);
    for w in ["gamma ", "delta ", "epsilon "] {
        assert_eq!(e.search(w, 5, |_| true).len(), 1, "{w}");
    }
    // Suppression du bloc : son texte disparaît de l'index.
    let del = n.set_deleted(vec![DeleteTarget::Entity(b)], true);
    let op = n.log().get(del).cloned().unwrap();
    e.on_ops(id, n.state(), &[op]);
    assert!(e.search("alpha ", 5, |_| true).is_empty());
    // Titre.
    n.commit(Payload::SetMetadata(MetadataPatch { title: Some("Révisions".into()), ..Default::default() }.into()));
    let op = n.log().iter().last().cloned().unwrap();
    e.on_ops(id, n.state(), &[op]);
    assert_eq!(e.search("revisions ", 5, |_| true)[0].title, "Révisions");
    // PDF avec boîtes de caractères → surlignage sur la page.
    let boxes: Vec<(char, Rect)> = "Théorème de Pythagore".chars().enumerate().map(|(i, c)| (c, Rect { origin: Point::new(i as f32 * 6.0, 100.0), size: Size::new(6.0, 12.0) })).collect();
    e.set_pdf_text(id, &PdfPageText { asset: AssetHash([1; 8]), page: 2, chars: boxes });
    let cur = e.find_in_note(id, "pythagore ");
    let hit = cur.hit().unwrap();
    assert!(matches!(hit.key, SegmentKey::Pdf { page: 2, .. }));
    assert_eq!(hit.range, 12..21);
    assert_eq!(hit.boxes.len(), 9);
    assert_eq!(hit.boxes[0].origin.x, 72.0);
    // Écriture manuscrite (alternatives indexées) et transcription.
    e.set_handwriting(id, &HandwritingResult {
        page: p,
        language: "fr-FR".into(),
        words: vec![RecognizedWord { text: "équation".into(), bbox: Rect::default(), strokes: vec![], alternatives: vec!["equation".into(), "éducation".into()] }],
    });
    assert_eq!(e.search("education ", 5, |_| true).len(), 1);
    let rec = OpId::new(SiteId(1), 99);
    e.set_transcript(id, rec, &[TranscriptPart { recording: rec, start_ms: 0, end_ms: 4_000, text: "le professeur explique".into() }]);
    assert_eq!(e.search("professeur ", 5, |_| true).len(), 1);
    e.set_transcript(id, rec, &[]);
    assert!(e.search("professeur ", 5, |_| true).is_empty());
}

#[test]
fn find_in_note_navigation() {
    let mut e: SearchEngine<MemIndex> = SearchEngine::new();
    let (n, _) = note_with(1, "Chat", "Le chat dort. Un chat noir. Les chats jouent.");
    e.index_note(Uuid(1), n.state());
    let mut c = e.find_in_note(Uuid(1), "chat ");
    let ranges: Vec<_> = c.hits.iter().map(|h| (h.key, h.range.clone())).collect();
    // Titre + deux « chat » ; « chats » n'est pas une faute tolérée pour un mot de 4 lettres.
    assert_eq!(ranges.len(), 3);
    assert_eq!(ranges[1].1, 3..7);
    assert_eq!(c.current, Some(0));
    c.next_hit();
    c.next_hit();
    assert_eq!(c.current, Some(2));
    c.next_hit();
    assert_eq!(c.current, Some(0), "retour au début");
    c.prev_hit();
    assert_eq!(c.current, Some(2), "retour à la fin");
    let mut p = e.find_in_note(Uuid(1), "chat");
    assert_eq!(p.hits.len(), 4, "pendant la frappe, préfixe : « chats » aussi");
    p.prev_hit();
    assert_eq!(p.current, Some(3));
    assert!(e.find_in_note(Uuid(1), "zebre ").hit().is_none());
}

#[test]
fn persistence_through_store() {
    let mut store = MemStore::new();
    let mut e: SearchEngine<MemIndex> = SearchEngine::new();
    for i in 0..20u128 {
        let (n, _) = note_with(1, &format!("Note {i}"), &format!("contenu numéro {i} mot{i}"));
        e.index_note(Uuid(i), n.state());
    }
    assert_eq!(e.persist(&mut store).unwrap(), 20);
    assert_eq!(e.persist(&mut store).unwrap(), 0, "rien de nouveau");
    e.remove_note(Uuid(3));
    assert_eq!(e.persist(&mut store).unwrap(), 1);
    let mut back: SearchEngine<MemIndex> = SearchEngine::load(&store).unwrap();
    assert_eq!(back.index().len(), 19);
    assert_eq!(back.search("mot7 ", 5, |_| true)[0].note, Uuid(7));
    assert!(back.search("mot3 ", 5, |_| true).is_empty());
    assert!(store.settings_with_prefix("search/doc/").unwrap().len() == 19);
}

/// Vocabulaire pseudo-français déterministe.
fn corpus(n: usize, words: usize) -> Vec<(Uuid, String, String)> {
    let syl = ["ma", "pho", "to", "syn", "thè", "se", "cel", "lu", "le", "mi", "tose", "é", "té", "œu", "vre", "ré", "vo", "lu", "tion", "chi", "mie", "géo", "mé", "trie", "al", "gè", "bre", "his", "toi", "re"];
    let mut seed = 0x1234_5678u64;
    let mut rnd = move |m: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % m as u64) as usize
    };
    let vocab: Vec<String> = (0..20_000).map(|_| (0..2 + rnd(3)).map(|_| syl[rnd(syl.len())]).collect()).collect();
    (0..n)
        .map(|i| {
            let title = (0..3).map(|_| vocab[rnd(2_000)].clone()).collect::<Vec<_>>().join(" ");
            let body = (0..words).map(|_| vocab[rnd(vocab.len()).min(rnd(vocab.len()))].clone()).collect::<Vec<_>>().join(" ");
            (Uuid(i as u128 + 1), title, body)
        })
        .collect()
}

fn bench<I: SearchIndex + Default>(name: &str, notes: &[(Uuid, String, String)]) {
    let states: Vec<(Uuid, Note)> = notes.iter().map(|(id, t, b)| (*id, note_with(1, t, b).0)).collect();
    let t0 = std::time::Instant::now();
    let mut e: SearchEngine<I> = SearchEngine::new();
    for (id, n) in &states {
        e.index_note(*id, n.state());
    }
    let _ = e.search("warmup ", 1, |_| true);
    let build = t0.elapsed();
    let queries: Vec<String> = notes.iter().step_by(25).flat_map(|(_, t, b)| {
        let w: Vec<&str> = b.split(' ').collect();
        vec![format!("{} ", w[3]), format!("{} {} ", w[5], t.split(' ').next().unwrap()), w[7].chars().take(4).collect::<String>(), format!("{}x ", w[9])]
    }).collect();
    let t1 = std::time::Instant::now();
    let mut found = 0;
    for q in &queries {
        found += e.search(q, 20, |_| true).len();
    }
    let per_q = t1.elapsed().as_secs_f64() * 1e3 / queries.len() as f64;
    let mut store = MemStore::new();
    let t2 = std::time::Instant::now();
    e.persist(&mut store).unwrap();
    let persist = t2.elapsed();
    let size: usize = store.settings_with_prefix("search/doc/").unwrap().iter().map(|(_, v)| v.len()).sum();
    let t3 = std::time::Instant::now();
    let mut back: SearchEngine<I> = SearchEngine::load(&store).unwrap();
    let _ = back.search("warmup ", 1, |_| true);
    let load = t3.elapsed();
    println!(
        "{name:8} : indexation {:.0} ms, {} requêtes en {:.2} ms/requête ({found} résultats), persistance {:.0} ms ({:.1} Mo), rechargement {:.0} ms",
        build.as_secs_f64() * 1e3,
        queries.len(),
        per_q,
        persist.as_secs_f64() * 1e3,
        size as f64 / 1e6,
        load.as_secs_f64() * 1e3
    );
}

#[test]
#[ignore]
fn benchmark_5000_notes() {
    let notes = corpus(5_000, 300);
    println!("\n=== nb-search : 5 000 notes de 300 mots ===");
    bench::<MemIndex>("mémoire", &notes);
    #[cfg(feature = "tantivy")]
    bench::<TantivyIndex>("tantivy", &notes);
}
