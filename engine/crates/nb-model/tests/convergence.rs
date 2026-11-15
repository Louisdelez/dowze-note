//! Convergence (proptest) : 3 à 5 répliques éditent au hasard, les messages sont livrés dans
//! un ordre aléatoire, avec retards et doublons ; à la fin, toutes les répliques ont le même
//! état matérialisé et produisent un instantané identique octet pour octet.

mod common;

use common::note;
use nb_model::entities::EntityBody;
use nb_model::op::{PdfFieldChange, BODY_TEXT};
use nb_model::prelude::*;
use nb_model::text::Alignment;
use proptest::prelude::*;

#[derive(Clone, Debug)]
enum Action {
    Edit { replica: usize, kind: u8, a: u32, b: u32, c: u32 },
    Deliver { to: usize, pick: u32, keep_duplicate: bool },
    Undo { replica: usize },
    Redo { replica: usize },
}

fn action() -> impl Strategy<Value = Action> {
    prop_oneof![
        6 => (0usize..5, 0u8..20, any::<u32>(), any::<u32>(), any::<u32>())
            .prop_map(|(replica, kind, a, b, c)| Action::Edit { replica, kind, a, b, c }),
        5 => (0usize..5, any::<u32>(), any::<bool>())
            .prop_map(|(to, pick, keep_duplicate)| Action::Deliver { to, pick, keep_duplicate }),
        1 => (0usize..5).prop_map(|replica| Action::Undo { replica }),
        1 => (0usize..5).prop_map(|replica| Action::Redo { replica }),
    ]
}

/// Générateur pseudo-aléatoire déterministe (SplitMix64) pour le brassage final.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }
}

fn pick<T: Copy>(v: &[T], k: u32) -> Option<T> {
    (!v.is_empty()).then(|| v[k as usize % v.len()])
}

fn live_of(s: &NoteState, f: impl Fn(&EntityBody) -> bool) -> Vec<EntityId> {
    s.live_entities().filter(|e| f(&e.body)).map(|e| e.id).collect()
}

/// Applique une édition aléatoire valide au regard de l'état de la réplique.
fn edit(n: &mut Note, kind: u8, a: u32, b: u32, c: u32) {
    let s = n.state();
    let pages: Vec<PageId> = s.pages().map(|p| p.id).collect();
    let all_pages: Vec<PageId> = s.page_props.keys().copied().collect();
    let inks = live_of(s, |b| matches!(b, EntityBody::Ink(_)));
    // Champs de texte : corps de la note + entités vivantes qui portent un texte.
    let mut fields: Vec<EntityId> = s.live_entities().map(|e| e.id).filter(|id| s.text(*id).is_some()).collect();
    if s.text(BODY_TEXT).is_some() || a % 7 == 0 {
        fields.push(BODY_TEXT);
    }
    let tables = live_of(s, |b| matches!(b, EntityBody::Block(x) if x.table.is_some()));
    let placed: Vec<EntityId> = s.live_entities().filter(|e| e.placement.is_some()).map(|e| e.id).collect();
    let all_entities: Vec<EntityId> = s.entities.keys().copied().collect();
    let color = Color::rgb(a as u8, b as u8, c as u8);
    let Some(page) = pick(&pages, a) else {
        n.append_page();
        return;
    };
    match kind {
        0 => {
            n.add_pages(Some(a as usize % pages.len()), 1 + b % 2, PageProps::default());
        }
        1 => {
            n.move_page(a as usize % pages.len(), b as usize % pages.len());
        }
        2 => {
            let p = pick(&all_pages, b).unwrap();
            n.set_deleted(vec![DeleteTarget::Page(p)], c % 3 == 0 && pages.len() > 1);
        }
        3 => {
            n.create_ink(page, Point::new(a as f32 % 500.0, b as f32 % 700.0), InkProps { color, width: (c % 10) as f32 + 0.5, ..Default::default() });
        }
        4 => {
            if let Some(ink) = pick(&inks, b) {
                n.append_ink_path(ink, vec![2, (a % 256) as u8, 0, (b % 256) as u8, 0], vec![c as u8]);
            }
        }
        5 => {
            if let Some(ink) = pick(&inks, b) {
                let patch = if c % 2 == 0 {
                    InkPatch { color: Some(color), ..Default::default() }
                } else {
                    InkPatch { width: Some((a % 30) as f32), style: Some(StrokeStyle::Dots), ..Default::default() }
                };
                n.commit(Payload::ModifyInks { inks: vec![ink], placement: Default::default(), patch: patch.into() });
            }
        }
        6 => {
            if let Some(e) = pick(&placed, b) {
                if c % 3 == 0 {
                    n.bring_to_front(&[e]);
                } else if c % 3 == 1 {
                    n.translate(&[e], (a % 20) as f32, 1.0);
                } else {
                    n.commit(Payload::ModifyPlacements(vec![PlacementChange { target: e, patch: PlacementPatch { page: Some(page), rotation: Some((a % 7) as f32), ..Default::default() } }]));
                }
            }
        }
        7 => {
            if let Some(e) = pick(&all_entities, b) {
                n.set_deleted(vec![DeleteTarget::Entity(e)], c % 2 == 0);
            }
        }
        8 => {
            n.create_text_block(page, Point::new(10.0, (a % 600) as f32));
        }
        9 => {
            if let Some(f) = pick(&fields, b) {
                let words = ["a", "bc", "def", "\n", "ghij", "é", "日本"];
                n.insert_text(f, a as usize % 64, words[c as usize % words.len()]);
            }
        }
        10 => {
            if let Some(f) = pick(&fields, b) {
                let start = a as usize % 32;
                n.delete_text(f, start..start + 1 + c as usize % 4);
            }
        }
        11 => {
            if let Some(f) = pick(&fields, b) {
                let len = n.state().text(f).map_or(0, |t| t.len());
                if len > 1 {
                    let start = a as usize % (len - 1);
                    let end = (start + 1 + c as usize % 5).min(len - 1).max(start + 1);
                    let style = match c % 4 {
                        0 => CharStylePatch { bold: Some(c % 8 < 4), ..Default::default() },
                        1 => CharStylePatch { italic: Some(true), color: Some(Some(color)), ..Default::default() },
                        2 => CharStylePatch { link: Some(Some("https://x".into())), ..Default::default() },
                        _ => CharStylePatch { font_size: Some(Some((a % 40) as f32)), ..Default::default() },
                    };
                    if c % 9 == 0 {
                        n.clear_char_style(f, start..end);
                    } else {
                        n.set_char_style(f, start..end, style);
                    }
                }
            }
        }
        12 => {
            if let Some(f) = pick(&fields, b) {
                let len = n.state().text(f).map_or(0, |t| t.len());
                let i = a as usize % len.max(1);
                if c % 2 == 0 {
                    n.set_checkbox(f, i, c % 4 == 0);
                } else {
                    let lists = [ListKind::None, ListKind::Bullet, ListKind::Number, ListKind::CheckBox, ListKind::BlockQuote, ListKind::CodeBlock];
                    n.set_paragraph_style(f, i..i + 1, ParagraphStylePatch { list: Some(lists[c as usize % 6]), alignment: Some(Alignment::Right), ..Default::default() });
                }
            }
        }
        13 => {
            let layouts = [LayoutMode::Paged, LayoutMode::Pageless, LayoutMode::Whiteboard];
            n.commit(Payload::SetMetadata(MetadataPatch { title: Some(format!("t{a}")), layout: Some(layouts[b as usize % 3]), ..Default::default() }.into()));
        }
        14 => match (pick(&tables, b), c % 4) {
            (None, _) | (_, 0) => {
                n.create_block(page, Point::default(), BlockProps { kind: BlockKind::Table, ..Default::default() }, Some(TableInit { rows: 1 + a % 3, columns: 1 + b % 3, ..Default::default() }));
            }
            (Some(t), 1) => {
                let axis = if a % 2 == 0 { Axis::Rows } else { Axis::Columns };
                let ids: Vec<AxisId> = n.state().block(t).unwrap().table.as_ref().unwrap().axis(axis).ids().collect();
                n.commit(Payload::InsertTableAxis { table: t, axis, after: pick(&ids, b), count: 1, sizes: vec![(a % 90) as f32] });
            }
            (Some(t), 2) => {
                let tbl = n.state().block(t).unwrap().table.clone().unwrap();
                let rows: Vec<AxisId> = tbl.rows.ids().collect();
                let cols: Vec<AxisId> = tbl.columns.ids().collect();
                if let (Some(r), Some(col)) = (pick(&rows, a), pick(&cols, b)) {
                    n.commit(Payload::CreateTableCell(TableCell { table: t, row: r, column: col }));
                }
            }
            (Some(t), _) => {
                let tbl = n.state().block(t).unwrap().table.clone().unwrap();
                let cols: Vec<AxisId> = tbl.columns.ids().collect();
                if let Some(col) = pick(&cols, a) {
                    if b % 3 == 0 {
                        n.set_deleted(vec![DeleteTarget::TableAxis { table: t, axis: Axis::Columns, id: col }], true);
                    } else {
                        n.commit(Payload::ModifyTable { table: t, column_widths: vec![(col, (a % 300) as f32)], row_heights: vec![], header_row: Some(b % 2 == 0) });
                    }
                }
            }
        },
        15 => {
            let comments = live_of(n.state(), |b| matches!(b, EntityBody::Comment(_)));
            match pick(&comments, b) {
                Some(cm) if c % 2 == 0 => {
                    n.commit(Payload::ModifyComment { comment: cm, patch: CommentPatch { resolved: Some(a % 2 == 0), text: Some(format!("r{a}")), ..Default::default() }.into() });
                }
                Some(cm) => {
                    n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Reply(cm), text: "re".into(), resolved: false }.into()));
                }
                None => {
                    n.commit(Payload::CreateComment(CommentProps { anchor: CommentAnchor::Canvas { page, origin: Point::default() }, text: "c".into(), resolved: false }.into()));
                }
            }
        }
        16 => {
            if let (Some(x), Some(y)) = (pick(&placed, a), pick(&placed, b)) {
                let conns = live_of(n.state(), |b| matches!(b, EntityBody::Connector(_)));
                match pick(&conns, c) {
                    Some(k) if c % 2 == 0 => {
                        n.commit(Payload::ModifyConnectors { connectors: vec![k], placement: Default::default(), patch: ConnectorPatch { end_cap: Some(Cap::Diamond), end: Some(Endpoint::Attached { entity: y, side: Side::Top }), ..Default::default() }.into() });
                    }
                    _ => {
                        n.commit(Payload::CreateConnector { placement: PlacementProps { page, ..Default::default() }, props: ConnectorProps { start: Endpoint::Attached { entity: x, side: Side::Auto }, end: Endpoint::Fractional { entity: y, at: Point::new(0.5, 0.5) }, ..Default::default() }.into() });
                    }
                }
            }
        }
        17 => {
            if placed.len() >= 2 {
                let groups = live_of(n.state(), |b| matches!(b, EntityBody::Group(_)));
                let members = vec![pick(&placed, a).unwrap(), pick(&placed, b).unwrap()];
                match pick(&groups, c) {
                    Some(g) => {
                        n.commit(Payload::ModifyGroup { group: g, patch: GroupPatch { members: Some(members) } });
                    }
                    None => {
                        n.commit(Payload::CreateGroup(GroupProps { members }));
                    }
                }
            }
        }
        18 => {
            if let Some(f) = pick(&fields, b) {
                let Some(t) = n.state().text(f) else { return };
                let len = t.len();
                if len > 2 {
                    let from = a as usize % (len - 1);
                    let chars = t.char_range(from, from + 1);
                    let to = c as usize % (len - 1);
                    let anchor = if to == 0 { None } else { t.chars.nth_slot(to - 1) };
                    n.commit(Payload::MoveText { field: f, chars, to: MoveTarget::After(anchor) });
                }
            }
        }
        _ => {
            let value = if c % 2 == 0 { Some(PdfFieldValue::Text(format!("v{a}"))) } else { Some(PdfFieldValue::Bool(b % 2 == 0)) };
            n.commit(Payload::SetPdfField(PdfFieldChange { asset: AssetHash([1; 8]), key: format!("f{}", a % 3), value }.into()));
        }
    }
}

/// Tous les types d'édition.
const ALL_KINDS: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19];
/// Éditions de texte uniquement (insertion surreprésentée).
const TEXT_KINDS: &[u8] = &[9, 9, 9, 9, 10, 10, 11, 12, 18];

fn run(replicas: usize, actions: Vec<Action>, seed: u64, kinds: &[u8]) -> Result<usize, TestCaseError> {
    let mut notes: Vec<Note> = (0..replicas).map(|i| note(i as u16 + 1)).collect();
    let mut inbox: Vec<Vec<Op>> = vec![Vec::new(); replicas];
    if kinds == TEXT_KINDS {
        // Un bloc de texte partagé par toutes les répliques.
        let p = notes[0].append_page();
        let b = notes[0].create_text_block(p, Point::default());
        notes[0].insert_text(b, 0, "0123456789");
        let ops: Vec<Op> = notes[0].take_outgoing(usize::MAX);
        for n in &mut notes[1..] {
            n.receive_all(ops.iter().cloned());
        }
        for n in &mut notes {
            n.undo_manager().clear();
        }
    }
    let mut time = 1_000;
    for act in actions {
        time += 7;
        let author = match act {
            Action::Edit { replica, kind, a, b, c } => {
                let r = replica % replicas;
                notes[r].set_time(time);
                edit(&mut notes[r], kinds[kind as usize % kinds.len()], a, b, c);
                r
            }
            Action::Undo { replica } => {
                let r = replica % replicas;
                notes[r].undo();
                r
            }
            Action::Redo { replica } => {
                let r = replica % replicas;
                notes[r].redo();
                r
            }
            Action::Deliver { to, pick, keep_duplicate } => {
                let r = to % replicas;
                if !inbox[r].is_empty() {
                    let i = pick as usize % inbox[r].len();
                    let op = if keep_duplicate { inbox[r][i].clone() } else { inbox[r].swap_remove(i) };
                    notes[r].receive(op);
                }
                continue;
            }
        };
        // Diffusion des nouvelles ops locales (elles restent en vol jusqu'à livraison).
        let out = notes[author].take_outgoing(usize::MAX);
        for (j, ib) in inbox.iter_mut().enumerate() {
            if j != author {
                ib.extend(out.iter().cloned());
            }
        }
    }
    // Livraison finale : messages en vol + journaux complets, brassés, avec doublons.
    let mut rng = Rng(seed);
    let logs: Vec<Vec<Op>> = notes.iter().map(|n| n.log().iter().cloned().collect()).collect();
    for (r, n) in notes.iter_mut().enumerate() {
        let mut all: Vec<Op> = core::mem::take(&mut inbox[r]);
        for (j, l) in logs.iter().enumerate() {
            if j != r {
                all.extend(l.iter().cloned());
            }
        }
        let dups: Vec<Op> = all.iter().filter(|_| rng.next() % 4 == 0).cloned().collect();
        all.extend(dups);
        rng.shuffle(&mut all);
        n.receive_all(all);
        prop_assert_eq!(n.pending_len(), 0);
    }
    let reference = notes[0].snapshot_bytes();
    for n in &notes[1..] {
        prop_assert_eq!(n.version(), notes[0].version());
        prop_assert!(n.state() == notes[0].state(), "états divergents");
        prop_assert!(n.snapshot_bytes() == reference, "instantanés différents");
    }
    // L'état reconstruit depuis l'instantané est identique (sérialisation fidèle).
    let reloaded = Note::from_snapshot(SiteId(99), &reference, []).unwrap();
    prop_assert!(reloaded.state() == notes[0].state());
    Ok(notes[0].log().len())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 96, ..ProptestConfig::default() })]

    #[test]
    fn replicas_converge(
        replicas in 3usize..=5,
        actions in prop::collection::vec(action(), 1..160),
        seed in any::<u64>(),
    ) {
        run(replicas, actions, seed, ALL_KINDS)?;
    }

    #[test]
    fn text_replicas_converge(
        replicas in 3usize..=5,
        actions in prop::collection::vec(action(), 1..200),
        seed in any::<u64>(),
    ) {
        run(replicas, actions, seed, TEXT_KINDS)?;
    }
}

/// Variante longue, sans réduction : scénarios aléatoires jusqu'à 1 000 000 d'ops persistées
/// (lancée à la demande, en `--release`).
#[test]
#[ignore]
fn replicas_converge_long_soak() {
    let mut rng = Rng(0xC0FFEE);
    let mut total_actions = 0usize;
    let mut total_ops = 0usize;
    let mut round = 0;
    while total_ops < 1_000_000 {
        round += 1;
        let replicas = 3 + (rng.next() % 3) as usize;
        let actions: Vec<Action> = (0..2_000)
            .map(|_| match rng.next() % 13 {
                0..=5 => Action::Edit { replica: rng.next() as usize, kind: (rng.next() % 20) as u8, a: rng.next() as u32, b: rng.next() as u32, c: rng.next() as u32 },
                6..=10 => Action::Deliver { to: rng.next() as usize, pick: rng.next() as u32, keep_duplicate: rng.next() % 3 == 0 },
                11 => Action::Undo { replica: rng.next() as usize },
                _ => Action::Redo { replica: rng.next() as usize },
            })
            .collect();
        total_actions += actions.len();
        let kinds = if round % 2 == 0 { ALL_KINDS } else { TEXT_KINDS };
        total_ops += run(replicas, actions, rng.next(), kinds).unwrap_or_else(|e| panic!("tour {round}: {e}"));
    }
    eprintln!("{round} scénarios, {total_actions} actions, {total_ops} ops persistées : aucune divergence");
}
