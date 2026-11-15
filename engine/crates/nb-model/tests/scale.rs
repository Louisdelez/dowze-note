//! Test d'échelle : 1 000 000 d'ops (ignoré par défaut).
//!
//! ```text
//! CARGO_TARGET_DIR=target-model cargo test --release -p nb-model --test scale -- --ignored --nocapture
//! ```
//!
//! Mesure : génération par 4 sites avec synchronisation périodique, débit d'application sur
//! une réplique fraîche (ordre causal puis ordre brassé entre sites), taille du journal et de
//! l'instantané, temps de rechargement, historique, mémoire de l'état.

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Instant;

use common::note;
use nb_model::codec;
use nb_model::engine::Engine;
use nb_model::path::{self, PathElement, SampleAttrs, Segment};
use nb_model::prelude::*;

struct Counting;

static LIVE: AtomicIsize = AtomicIsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        LIVE.fetch_add(l.size() as isize, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size() as isize, Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        LIVE.fetch_add(new as isize - l.size() as isize, Ordering::Relaxed);
        unsafe { System.realloc(p, l, new) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn live_mb() -> f64 {
    LIVE.load(Ordering::Relaxed) as f64 / 1e6
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}

/// Trait aux coordonnées relatives à l'origine de l'entité (format-ntb.md §5.3) : f16.
fn stroke(rng: &mut Rng, n: usize) -> Vec<u8> {
    let mut x = rng.below(40) as f32;
    let mut y = rng.below(40) as f32;
    let els: Vec<PathElement> = (0..n)
        .map(|i| {
            x += 1.5;
            y += 0.7;
            PathElement {
                segment: if i == 0 { Segment::MoveTo(Point::new(x, y)) } else { Segment::LineTo(Point::new(x, y)) },
                attrs: Some(SampleAttrs { width: 2.0, force: 0.4, altitude: 1.1, azimuth: 2.0 }),
            }
        })
        .collect();
    path::encode(&els)
}

struct SiteState {
    inks: Vec<EntityId>,
    block: Option<EntityId>,
    typed: usize,
}

fn local_edit(n: &mut Note, st: &mut SiteState, rng: &mut Rng) {
    let pages = n.state().page_count();
    let page = n.state().page_at(rng.below(pages as u64) as usize).unwrap();
    let r = rng.below(100);
    match r {
        0..=24 => {
            let len = 6 + rng.below(6) as usize;
            let props = InkProps { path: stroke(rng, len), width: 2.0, ..Default::default() };
            let origin = Point::new(rng.below(500) as f32, rng.below(700) as f32);
            let id = n.create_ink(page, origin, props);
            st.inks.push(id);
            if st.inks.len() > 64 {
                st.inks.remove(0);
            }
        }
        25..=54 if !st.inks.is_empty() => {
            let ink = st.inks[rng.below(st.inks.len() as u64) as usize];
            let bytes = stroke(rng, 5);
            n.append_ink_path(ink, bytes, Vec::new());
        }
        55..=74 => {
            let block = match st.block {
                Some(b) if st.typed < 2_000 => b,
                _ => {
                    st.typed = 0;
                    let b = n.create_text_block(page, Point::new(36.0, 36.0));
                    st.block = Some(b);
                    b
                }
            };
            let ch = (b'a' + rng.below(26) as u8) as char;
            n.insert_text(block, st.typed, &ch.to_string());
            st.typed += 1;
        }
        75..=82 if !st.inks.is_empty() => {
            let ink = st.inks[rng.below(st.inks.len() as u64) as usize];
            n.translate(&[ink], 1.0, 2.0);
        }
        83..=87 if !st.inks.is_empty() => {
            let ink = st.inks[rng.below(st.inks.len() as u64) as usize];
            n.commit(Payload::ModifyInks { inks: vec![ink], placement: Default::default(), patch: InkPatch { color: Some(Color::rgb(rng.next() as u8, 0, 0)), ..Default::default() }.into() });
        }
        88..=91 if st.block.is_some() && st.typed > 10 => {
            let s = rng.below(st.typed as u64 - 5) as usize;
            n.set_char_style(st.block.unwrap(), s..s + 4, CharStylePatch { bold: Some(true), ..Default::default() });
        }
        92..=94 if !st.inks.is_empty() => {
            let ink = st.inks[rng.below(st.inks.len() as u64) as usize];
            n.set_deleted(vec![DeleteTarget::Entity(ink)], rng.below(2) == 0);
        }
        95..=96 => {
            n.append_page();
        }
        97..=98 if st.block.is_some() && st.typed > 2 => {
            let i = rng.below(st.typed as u64 - 1) as usize;
            if n.delete_text(st.block.unwrap(), i..i + 1).is_some() {
                st.typed -= 1;
            }
        }
        _ => {
            n.commit(Payload::SetMetadata(MetadataPatch { title: Some(format!("Note {}", rng.below(1000))), ..Default::default() }.into()));
        }
    }
}

#[test]
#[ignore]
fn one_million_ops() {
    const TOTAL: usize = 1_000_000;
    const SITES: usize = 4;
    const ROUND: usize = 2_500; // ops locales entre deux synchronisations

    // ---------------------------------------------------------------- génération
    let t0 = Instant::now();
    let mut notes: Vec<Note> = (0..SITES).map(|i| note(i as u16 + 1)).collect();
    notes[0].append_page();
    let first: Vec<Op> = notes[0].take_outgoing(usize::MAX);
    for n in &mut notes[1..] {
        n.receive_all(first.iter().cloned());
    }
    let mut sites: Vec<SiteState> = (0..SITES).map(|_| SiteState { inks: Vec::new(), block: None, typed: 0 }).collect();
    let mut rng = Rng(0x5EED_1234_5678_9ABC);
    let mut produced = 1usize;
    let mut time = 1_700_000_000_000i64;
    let mut local_time = std::time::Duration::ZERO;
    let mut remote_time = std::time::Duration::ZERO;
    while produced < TOTAL {
        let tl = Instant::now();
        let mut batches: Vec<Vec<Op>> = Vec::new();
        for (i, n) in notes.iter_mut().enumerate() {
            for _ in 0..ROUND.min((TOTAL - produced) / SITES + 1) {
                time += 50;
                n.set_time(time);
                local_edit(n, &mut sites[i], &mut rng);
            }
            let out = n.take_outgoing(usize::MAX);
            produced += out.len();
            n.outbox().on_disconnect();
            *n.outbox() = OpQueue::new();
            batches.push(out);
        }
        local_time += tl.elapsed();
        let tr = Instant::now();
        for (i, n) in notes.iter_mut().enumerate() {
            for (j, b) in batches.iter().enumerate() {
                if i != j {
                    n.receive_all(b.iter().cloned());
                }
            }
        }
        remote_time += tr.elapsed();
    }
    let gen_time = t0.elapsed();
    let log: Vec<Op> = notes[0].log().iter().cloned().collect();
    let reference = notes[0].state().clone();
    for n in &notes[1..] {
        assert_eq!(n.state(), &reference, "les 4 sites convergent");
    }
    let mid_time = log[log.len() / 2].time();
    let mut history_note = notes.swap_remove(0);
    drop(notes);
    let n_ops = log.len();
    let mut kinds = std::collections::BTreeMap::<PayloadKind, usize>::new();
    for op in &log {
        *kinds.entry(op.payload.kind()).or_default() += 1;
    }

    // ---------------------------------------------------------------- tailles
    let log_bytes: usize = log.iter().map(|o| codec::encode_op(o).len()).sum();
    let batch = codec::encode_ops(log.iter());

    // ---------------------------------------------------------------- application (ordre causal)
    let mem0 = live_mb();
    let t = Instant::now();
    let mut engine = Engine::new();
    let mut sink = Vec::new();
    for op in log.iter().cloned() {
        engine.receive(op, &mut sink);
        sink.clear();
    }
    let apply_causal = t.elapsed();
    let state_mb = live_mb() - mem0;
    assert_eq!(engine.state(), &reference);

    // ---------------------------------------------------------------- application (sites brassés)
    let mut per_site: std::collections::BTreeMap<SiteId, std::collections::VecDeque<Op>> = Default::default();
    for op in &log {
        per_site.entry(op.id.site).or_default().push_back(op.clone());
    }
    let mut queues: Vec<std::collections::VecDeque<Op>> = per_site.into_values().collect();
    let mut shuffled = Vec::with_capacity(n_ops);
    while queues.iter().any(|q| !q.is_empty()) {
        let k = rng.below(queues.len() as u64) as usize;
        for _ in 0..1 + rng.below(50) {
            if let Some(op) = queues[k].pop_front() {
                shuffled.push(op);
            }
        }
    }
    drop(engine);
    let t = Instant::now();
    let mut engine2 = Engine::new();
    let mut max_pending = 0;
    for op in shuffled {
        engine2.receive(op, &mut sink);
        sink.clear();
        max_pending = max_pending.max(engine2.pending_len());
    }
    let apply_shuffled = t.elapsed();
    assert_eq!(engine2.pending_len(), 0);
    assert_eq!(engine2.state(), &reference);
    drop(engine2);

    // ---------------------------------------------------------------- instantané / rechargement
    let t = Instant::now();
    let snap = history_note.snapshot_bytes();
    let snap_time = t.elapsed();
    let t = Instant::now();
    let reloaded = Note::from_snapshot(SiteId(77), &snap, []).unwrap();
    let reload_time = t.elapsed();
    assert_eq!(reloaded.state(), &reference);
    drop(reloaded);
    // Rechargement avec queue : instantané à mi-parcours + 500 000 ops.
    let t = Instant::now();
    let decoded = codec::decode_ops(&batch).unwrap();
    let decode_ops_time = t.elapsed();
    drop(decoded);

    // ---------------------------------------------------------------- historique
    let t = Instant::now();
    let past = history_note.state_at(mid_time).unwrap();
    let history_time = t.elapsed();
    let t = Instant::now();
    let folded = history_note.compact(mid_time).unwrap();
    let compact_time = t.elapsed();
    let t = Instant::now();
    let past2 = history_note.state_at(mid_time).unwrap();
    let history_after_compact = t.elapsed();
    assert_eq!(past, past2);

    let stats = reference.stats();
    let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3;
    println!("\n=== nb-model : test d'échelle ===");
    println!("ops                          : {n_ops}");
    println!("mélange                      : {kinds:?}");
    println!("état final                   : {stats:?}");
    println!("génération (4 sites + sync)  : {:.0} ms (ops locales {:.0} ms → {:.0} ops/s ; réception 3 M ops {:.0} ms)", ms(gen_time), ms(local_time), n_ops as f64 / local_time.as_secs_f64(), ms(remote_time));
    println!("application ordre causal     : {:.0} ms  → {:.0} ops/s", ms(apply_causal), n_ops as f64 / apply_causal.as_secs_f64());
    println!("application sites brassés    : {:.0} ms  → {:.0} ops/s (attente max {max_pending})", ms(apply_shuffled), n_ops as f64 / apply_shuffled.as_secs_f64());
    println!("mémoire de l'état (Engine)   : {state_mb:.1} Mo");
    println!("journal (ops postcard)       : {:.1} Mo, {:.1} o/op", log_bytes as f64 / 1e6, log_bytes as f64 / n_ops as f64);
    println!("lot d'ops encodé             : {:.1} Mo, décodage {:.0} ms", batch.len() as f64 / 1e6, ms(decode_ops_time));
    println!("instantané                   : {:.1} Mo, écriture {:.0} ms", snap.len() as f64 / 1e6, ms(snap_time));
    println!("rechargement instantané      : {:.0} ms", ms(reload_time));
    println!("état à t/2 (rejeu)           : {:.0} ms", ms(history_time));
    println!("compaction de {folded} ops    : {:.0} ms ; état à t/2 ensuite : {:.0} ms", ms(compact_time), ms(history_after_compact));
}
