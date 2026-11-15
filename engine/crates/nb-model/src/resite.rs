//! Réécriture des ops d'un **site provisoire** sur le réplica attribué par le serveur.
//!
//! Une note peut être éditée avant que le serveur n'ait attribué de réplica à l'appareil (note
//! jamais ouverte en ligne, première ouverture hors ligne) : les ops portent alors un site
//! provisoire choisi localement, que le serveur refuserait (« réplica appartenant à
//! l'appareil ») et qui peut coïncider avec le réplica d'un autre appareil. Tant qu'elles n'ont
//! jamais été envoyées, ces ops sont réécrites sur le réplica :
//!
//! * identifiants : `(site provisoire, c)` → `(réplica, base + rang)`, dans l'ordre des
//!   compteurs, avec `base` supérieur à tout compteur connu — l'ordre relatif est conservé et
//!   chaque op reste supérieure à ses ancres (propriété de Lamport) ;
//! * **toutes** les références à ces identifiants dans les charges utiles (entités, pages,
//!   caractères, axes, marques, ancres de commentaires…) ;
//! * rangs `seq` denses à la suite de ceux du réplica.
//!
//! La réécriture passe par la forme serde de la charge utile : tout `OpId` y apparaît comme un
//! objet `{counter, site}`, ce qui couvre aussi les variantes ajoutées plus tard sans code
//! dédié. Une charge qui ne survit pas à l'aller-retour est signalée en erreur plutôt que
//! réécrite approximativement.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::ids::{OpId, SiteId};
use crate::op::{Op, Payload};

/// Erreur de réécriture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResiteError(pub String);

impl core::fmt::Display for ResiteError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "réécriture de site impossible : {}", self.0)
    }
}

impl std::error::Error for ResiteError {}

/// Résultat d'une réécriture.
#[derive(Clone, Debug, PartialEq)]
pub struct Resited {
    /// Ops réécrites, dans l'ordre des rangs.
    pub ops: Vec<Op>,
    /// Ancien identifiant → nouveau.
    pub map: BTreeMap<OpId, OpId>,
}

fn remap_value(v: &mut Value, map: &BTreeMap<OpId, OpId>) {
    match v {
        Value::Object(o) => {
            if o.len() == 2 {
                if let (Some(Value::Number(c)), Some(Value::Number(s))) = (o.get("counter"), o.get("site")) {
                    if let (Some(c), Some(s)) = (c.as_u64(), s.as_u64()) {
                        if let (Ok(c), Ok(s)) = (u32::try_from(c), u16::try_from(s)) {
                            if let Some(n) = map.get(&OpId::new(SiteId(s), c)) {
                                o.insert("counter".into(), Value::from(n.counter));
                                o.insert("site".into(), Value::from(n.site.0));
                            }
                        }
                        return;
                    }
                }
            }
            for x in o.values_mut() {
                remap_value(x, map);
            }
        }
        Value::Array(a) => {
            for x in a {
                remap_value(x, map);
            }
        }
        _ => {}
    }
}

/// Réécrit une charge utile selon `map` (ancien identifiant → nouveau).
pub fn remap_payload(p: &Payload, map: &BTreeMap<OpId, OpId>) -> Result<Payload, ResiteError> {
    let err = |e: serde_json::Error| ResiteError(e.to_string());
    let mut v = serde_json::to_value(p).map_err(err)?;
    // Garde-fou : la forme serde doit redonner exactement la charge (flottants, entiers larges).
    let same: Payload = serde_json::from_value(v.clone()).map_err(err)?;
    if &same != p {
        return Err(ResiteError(format!("charge non représentable : {:?}", p.kind())));
    }
    remap_value(&mut v, map);
    serde_json::from_value(v).map_err(err)
}

/// Réécrit `ops` du site `from` sur le site `to`.
///
/// * `max_counter` : plus grand compteur connu de la note (toutes ops confondues) ;
/// * `last_seq` : dernier rang déjà utilisé par `to`.
///
/// Les ops d'autres sites sont ignorées (elles ne peuvent pas référencer des ops jamais
/// envoyées).
pub fn resite(ops: &[Op], from: SiteId, to: SiteId, max_counter: u32, last_seq: u32) -> Result<Resited, ResiteError> {
    resite_sites(ops, &[from], to, max_counter, last_seq)
}

/// Réécrit sur le site `to` les ops de **plusieurs** sites (`from`), par exemple le journal d'une
/// note dupliquée localement. Elles sont renumérotées dans l'ordre de Lamport `(compteur, site)`,
/// qui respecte la causalité entre sites : une op reste après ses dépendances, et les rangs `seq`
/// suivent cet ordre.
pub fn resite_sites(ops: &[Op], from: &[SiteId], to: SiteId, max_counter: u32, last_seq: u32) -> Result<Resited, ResiteError> {
    let mut local: Vec<&Op> = ops.iter().filter(|o| from.contains(&o.id.site)).collect();
    local.sort_by_key(|o| o.id);
    let mut map = BTreeMap::new();
    for (i, o) in local.iter().enumerate() {
        let c = max_counter
            .checked_add(1 + i as u32)
            .ok_or_else(|| ResiteError("compteur de Lamport épuisé".into()))?;
        map.insert(o.id, OpId::new(to, c));
    }
    let mut out = Vec::with_capacity(local.len());
    for (i, o) in local.iter().enumerate() {
        out.push(Op { id: map[&o.id], seq: last_seq + 1 + i as u32, payload: remap_payload(&o.payload, &map)?, ..(*o).clone() });
    }
    Ok(Resited { ops: out, map })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::note::{Note, NoteHeader};
    use crate::values::Point;

    #[test]
    fn resited_ops_replay_to_the_same_document() {
        // Site provisoire 1, dont les identifiants coïncident avec ceux d'un autre appareil.
        let mut a = Note::new(NoteHeader::default(), SiteId(1));
        let p = a.append_page();
        let b = a.create_text_block(p, Point::new(10.0, 10.0));
        a.insert_text(b, 0, "Bonjour");
        a.set_char_style(b, 0..3, crate::text::CharStylePatch { bold: Some(true), ..Default::default() });
        a.delete_text(b, 1..2);
        a.commit(Payload::CreateComment(Box::new(crate::entities::CommentProps {
            anchor: crate::values::CommentAnchor::Entities(vec![b]),
            text: "ok".into(),
            resolved: false,
        })));
        let ops = a.take_outgoing(usize::MAX);
        let r = resite(&ops, SiteId(1), SiteId(7), 100, 0).unwrap();
        assert!(r.ops.iter().all(|o| o.id.site == SiteId(7) && o.id.counter > 100));
        assert_eq!(r.ops.iter().map(|o| o.seq).collect::<Vec<_>>(), (1..=ops.len() as u32).collect::<Vec<_>>());
        // Plus aucune référence au site provisoire.
        for o in &r.ops {
            let mut deps = Vec::new();
            o.payload.dependencies(&mut deps);
            assert!(deps.iter().all(|d| d.site != SiteId(1) || *d == OpId::ZERO), "{:?}", o.payload);
        }
        let mut c = Note::new(NoteHeader::default(), SiteId(9));
        c.receive_all(r.ops.clone());
        assert_eq!(c.pending_len(), 0);
        // Même document, aux identifiants près.
        let text = |n: &Note| n.state().live_entities().filter_map(|e| n.state().text(e.id)).map(|t| t.plain_text()).collect::<Vec<_>>();
        assert_eq!(text(&c), vec!["Bnjour".to_string()]);
        assert_eq!(c.state().page_count(), 1);
        assert_eq!(c.state().stats().live_entities, a.state().stats().live_entities);
    }
}
