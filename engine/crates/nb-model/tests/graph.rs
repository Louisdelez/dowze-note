//! Graphes de fonctions (extension Dowze Note) : création, modification, annulation, convergence,
//! instantané.
use nb_model::prelude::*;

fn props() -> GraphProps {
    GraphProps {
        functions: vec![GraphFunction { source: "x^2".into(), color: Color { r: 31, g: 111, b: 235, a: 255 } }],
        x_range: Some(GraphRange { min: -5.0, max: 5.0 }),
        ..Default::default()
    }
}

#[test]
fn create_modify_undo() {
    let mut n = Note::new(NoteHeader::default(), SiteId(1));
    let page = n.append_page();
    let g = n.create_graph(page, Point::new(40.0, 60.0), props());
    let st = n.state();
    let e = st.live_entity(g).unwrap();
    assert_eq!(e.body.kind(), EntityKind::Graph);
    let EntityBody::Graph(gs) = &e.body else { panic!() };
    assert_eq!(gs.functions.value[0].source, "x^2");
    assert_eq!(gs.size.value, Size::new(360.0, 270.0));
    n.modify_graph(g, GraphPatch { functions: Some(vec![GraphFunction { source: "sin x".into(), color: Color { r: 0, g: 0, b: 0, a: 255 } }]), pi_units: Some(true), ..Default::default() });
    let EntityBody::Graph(gs) = &n.state().live_entity(g).unwrap().body else { panic!() };
    assert!(gs.pi_units.value);
    assert!(!n.undo().is_empty());
    let EntityBody::Graph(gs) = &n.state().live_entity(g).unwrap().body else { panic!() };
    assert_eq!(gs.functions.value[0].source, "x^2");
    assert!(!gs.pi_units.value);
    assert!(!n.undo().is_empty());
    assert!(n.state().live_entity(g).is_none());
    assert!(!n.redo().is_empty());
    assert!(n.state().live_entity(g).is_some());
}

#[test]
fn replicas_converge_and_snapshot_roundtrips() {
    let mut a = Note::new(NoteHeader::default(), SiteId(1));
    let mut b = Note::new(NoteHeader::default(), SiteId(2));
    let page = a.append_page();
    let g = a.create_graph(page, Point::new(0.0, 0.0), props());
    b.receive_all(a.take_outgoing(100));
    // Modifications concurrentes de champs différents et du même champ.
    a.modify_graph(g, GraphPatch { x_label: Some("t".into()), y_range: Some(Some(GraphRange { min: 0.0, max: 30.0 })), ..Default::default() });
    b.modify_graph(g, GraphPatch { x_label: Some("temps".into()), grid: Some(false), ..Default::default() });
    a.receive_all(b.take_outgoing(100));
    b.receive_all(a.take_outgoing(100));
    assert_eq!(a.state(), b.state());
    let EntityBody::Graph(gs) = &a.state().live_entity(g).unwrap().body else { panic!() };
    assert!(!gs.grid.value);
    assert_eq!(gs.y_range.value, Some(GraphRange { min: 0.0, max: 30.0 }));
    let snap = Snapshot::decode(&a.snapshot_bytes()).unwrap();
    assert_eq!(&snap.state, a.state());
    // Pas d'équivalent .ntb.
    assert!(a.log().iter().all(|o| !matches!(o.payload, Payload::CreateGraph { .. } | Payload::ModifyGraphs { .. }) || o.payload.ntb_kind().is_none()));
}
