//! Index tantivy (natif) : un document tantivy par note, champs `title` et `body`, mêmes mots
//! que l'index mémoire grâce au découpeur de Dowze Note enregistré comme tokenizer tantivy.

use std::collections::HashMap;

use nb_model::ids::Uuid;
use tantivy::collector::TopDocs;
use tantivy::query::{BooleanQuery, BoostQuery, FuzzyTermQuery, Occur, Query as TQuery, TermQuery};
use tantivy::schema::{Field, IndexRecordOption, Schema, TextFieldIndexing, TextOptions, Value, STORED, STRING};
use tantivy::tokenizer::{Token, TokenStream, Tokenizer};
use tantivy::{doc, Index, IndexReader, IndexWriter, ReloadPolicy, TantivyDocument, Term};

use crate::doc::{SearchDoc, SegmentKey};
use crate::fold::tokenize;
use crate::index::SearchIndex;
use crate::query::Query;

/// Découpeur de Dowze Note pour tantivy.
#[derive(Clone, Default)]
pub struct DowzeNoteTokenizer;

/// Flux de mots.
pub struct DowzeNoteTokenStream {
    tokens: Vec<Token>,
    idx: usize,
}

impl Tokenizer for DowzeNoteTokenizer {
    type TokenStream<'a> = DowzeNoteTokenStream;
    fn token_stream<'a>(&'a mut self, text: &'a str) -> DowzeNoteTokenStream {
        let tokens = tokenize(text)
            .into_iter()
            .enumerate()
            .map(|(i, t)| Token { offset_from: t.span.start, offset_to: t.span.end, position: i, text: t.term, position_length: 1 })
            .collect();
        DowzeNoteTokenStream { tokens, idx: 0 }
    }
}

impl TokenStream for DowzeNoteTokenStream {
    fn advance(&mut self) -> bool {
        if self.idx < self.tokens.len() {
            self.idx += 1;
            true
        } else {
            false
        }
    }
    fn token(&self) -> &Token {
        &self.tokens[self.idx - 1]
    }
    fn token_mut(&mut self) -> &mut Token {
        &mut self.tokens[self.idx - 1]
    }
}

/// Index tantivy en mémoire (reconstruit depuis `nb-store` au chargement).
pub struct TantivyIndex {
    writer: IndexWriter,
    reader: IndexReader,
    note: Field,
    title: Field,
    body: Field,
    dirty: bool,
    count: HashMap<Uuid, ()>,
}

impl Default for TantivyIndex {
    fn default() -> Self {
        Self::new().expect("index tantivy en mémoire")
    }
}

impl TantivyIndex {
    /// Index vide en RAM.
    pub fn new() -> tantivy::Result<Self> {
        let mut sb = Schema::builder();
        let text = TextOptions::default()
            .set_indexing_options(TextFieldIndexing::default().set_tokenizer("dowze-note").set_index_option(IndexRecordOption::WithFreqs));
        let note = sb.add_text_field("note", STRING | STORED);
        let title = sb.add_text_field("title", text.clone());
        let body = sb.add_text_field("body", text);
        let index = Index::create_in_ram(sb.build());
        index.tokenizers().register("dowze-note", DowzeNoteTokenizer);
        let writer = index.writer_with_num_threads(1, 30_000_000)?;
        let reader = index.reader_builder().reload_policy(ReloadPolicy::Manual).try_into()?;
        Ok(TantivyIndex { writer, reader, note, title, body, dirty: false, count: HashMap::new() })
    }

    fn commit(&mut self) {
        if self.dirty {
            self.writer.commit().expect("commit tantivy");
            self.reader.reload().expect("rechargement tantivy");
            self.dirty = false;
        }
    }
}

impl SearchIndex for TantivyIndex {
    fn upsert(&mut self, doc: &SearchDoc) {
        let key = doc.note.to_string();
        self.writer.delete_term(Term::from_field_text(self.note, &key));
        let mut body = String::new();
        for s in doc.segments.iter().filter(|s| s.key != SegmentKey::Title) {
            body.push_str(&s.text);
            body.push('\n');
        }
        self.writer.add_document(doc!(self.note => key, self.title => doc.title(), self.body => body)).expect("ajout tantivy");
        self.count.insert(doc.note, ());
        self.dirty = true;
    }

    fn remove(&mut self, note: Uuid) {
        self.writer.delete_term(Term::from_field_text(self.note, &note.to_string()));
        self.count.remove(&note);
        self.dirty = true;
    }

    fn search_notes(&mut self, q: &Query, limit: usize) -> Vec<(Uuid, f32)> {
        if q.is_empty() || limit == 0 {
            return Vec::new();
        }
        self.commit();
        let mut must: Vec<(Occur, Box<dyn TQuery>)> = Vec::new();
        for t in &q.terms {
            let mut should: Vec<(Occur, Box<dyn TQuery>)> = Vec::new();
            for (field, boost) in [(self.title, 2.0f32), (self.body, 1.0)] {
                let term = Term::from_field_text(field, &t.text);
                let mut variants: Vec<Box<dyn TQuery>> = vec![Box::new(TermQuery::new(term.clone(), IndexRecordOption::WithFreqs))];
                if t.prefix {
                    variants.push(Box::new(BoostQuery::new(Box::new(FuzzyTermQuery::new_prefix(term.clone(), 0, true)), 0.8)));
                }
                if t.fuzzy > 0 {
                    variants.push(Box::new(BoostQuery::new(Box::new(FuzzyTermQuery::new(term, t.fuzzy as u8, true)), 0.6)));
                }
                for v in variants {
                    should.push((Occur::Should, Box::new(BoostQuery::new(v, boost))));
                }
            }
            must.push((Occur::Must, Box::new(BooleanQuery::new(should))));
        }
        let query = BooleanQuery::new(must);
        let searcher = self.reader.searcher();
        let Ok(top) = searcher.search(&query, &TopDocs::with_limit(limit).order_by_score()) else { return Vec::new() };
        let mut out = Vec::with_capacity(top.len());
        for (score, addr) in top {
            let Ok(d) = searcher.doc::<TantivyDocument>(addr) else { continue };
            if let Some(n) = d.get_first(self.note).and_then(|v| v.as_str()).and_then(parse_uuid) {
                out.push((n, score));
            }
        }
        out
    }

    fn len(&self) -> usize {
        self.count.len()
    }
}

fn parse_uuid(s: &str) -> Option<Uuid> {
    let hex: String = s.chars().filter(|c| *c != '-').collect();
    u128::from_str_radix(&hex, 16).ok().map(Uuid)
}
