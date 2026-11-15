//! Aides partagées par les tests d'intégration.
#![allow(dead_code)]

use nb_model::codec;
use nb_model::prelude::*;

/// Nouvelle note pour un site.
pub fn note(site: u16) -> Note {
    let mut n = Note::new(NoteHeader { note_id: Uuid(42), created_at: 0, creator: None, legacy_note_id: None, schema: 1 }, SiteId(site));
    n.set_time(1_000);
    n
}

/// Envoie à `to` tout ce que `from` a et que `to` n'a pas.
pub fn pull(to: &mut Note, from: &Note) {
    let ops: Vec<Op> = from.ops_since(to.version()).expect("journal complet").into_iter().cloned().collect();
    to.receive_all(ops);
}

/// Synchronise toutes les répliques entre elles.
pub fn sync_all(notes: &mut [Note]) {
    for _ in 0..2 {
        for i in 0..notes.len() {
            for j in 0..notes.len() {
                if i != j {
                    let (a, b) = if i < j {
                        let (l, r) = notes.split_at_mut(j);
                        (&mut l[i], &r[0])
                    } else {
                        let (l, r) = notes.split_at_mut(i);
                        (&mut r[0], &l[j])
                    };
                    pull(a, b);
                }
            }
        }
    }
}

/// Vérifie qu'une réplique fraîche qui reçoit le journal, et un rechargement depuis
/// instantané, donnent le même état ; vérifie aussi l'aller-retour binaire des ops.
pub fn check_replication(n: &Note) {
    let mut fresh = note(999);
    for op in n.log().iter() {
        let bytes = codec::encode_op(op);
        assert_eq!(&codec::decode_op(&bytes).unwrap(), op);
    }
    let ops: Vec<Op> = n.log().iter().rev().cloned().collect(); // ordre inverse : tout passe par l'attente
    fresh.receive_all(ops);
    assert_eq!(fresh.pending_len(), 0);
    assert_eq!(fresh.state(), n.state());
    let reloaded = Note::from_snapshot(SiteId(998), &n.snapshot_bytes(), []).unwrap();
    assert_eq!(reloaded.state(), n.state());
    assert_eq!(reloaded.version(), n.version());
}

/// Texte brut d'un champ.
pub fn text(n: &Note, field: EntityId) -> String {
    n.state().text(field).map(|t| t.plain_text()).unwrap_or_default()
}
