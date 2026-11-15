//! Règles de validation des ops côté serveur (§5.5 règle 10, §10) :
//! références d'assets, commentaires, ops réservées au serveur.

use nb_model::ids::{AssetHash, EntityId, OpId};
use nb_model::op::{DeleteTarget, Op, Payload};
use nb_model::values::CommentAnchor;
use serde::ser::{self, Serialize};

/// Taille maximale d'un commentaire (caractères, `offres-quotas.md` §2).
pub const MAX_COMMENT_CHARS: usize = 256;

/// SHA-512 (hex) des assets référencés par une charge utile (hors valeurs par défaut nulles).
///
/// Le parcours passe par serde : toute structure `AssetHash` rencontrée (dans `AssetMeta` des
/// images, des fonds PDF, des enregistrements, des champs PDF, et dans les patchs) est relevée,
/// sans dépendre de la forme exacte des types du modèle.
pub fn asset_refs(payload: &Payload) -> Vec<String> {
    let mut c = Collector { out: Vec::new(), capture: None };
    let _ = payload.serialize(&mut c);
    let mut v: Vec<String> = c.out.into_iter().filter(|h| h.0 != [0u64; 8]).map(|h| h.to_string()).collect();
    v.sort();
    v.dedup();
    v
}

struct Collector {
    out: Vec<AssetHash>,
    capture: Option<Vec<u64>>,
}

#[derive(Debug)]
struct NoErr;

impl std::fmt::Display for NoErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("collecteur")
    }
}
impl std::error::Error for NoErr {}
impl ser::Error for NoErr {
    fn custom<T: std::fmt::Display>(_: T) -> Self {
        NoErr
    }
}

macro_rules! noop {
    ($($f:ident($t:ty)),*) => { $(fn $f(self, _v: $t) -> Result<(), NoErr> { Ok(()) })* };
}

impl ser::Serializer for &mut Collector {
    type Ok = ();
    type Error = NoErr;
    type SerializeSeq = Self;
    type SerializeTuple = Self;
    type SerializeTupleStruct = Self;
    type SerializeTupleVariant = Self;
    type SerializeMap = Self;
    type SerializeStruct = Self;
    type SerializeStructVariant = Self;

    noop!(serialize_bool(bool), serialize_i8(i8), serialize_i16(i16), serialize_i32(i32), serialize_i64(i64), serialize_u8(u8),
          serialize_u16(u16), serialize_u32(u32), serialize_f32(f32), serialize_f64(f64), serialize_char(char), serialize_str(&str),
          serialize_bytes(&[u8]));

    fn serialize_u64(self, v: u64) -> Result<(), NoErr> {
        if let Some(c) = &mut self.capture {
            c.push(v);
        }
        Ok(())
    }
    fn serialize_none(self) -> Result<(), NoErr> {
        Ok(())
    }
    fn serialize_some<T: ?Sized + Serialize>(self, v: &T) -> Result<(), NoErr> {
        v.serialize(self)
    }
    fn serialize_unit(self) -> Result<(), NoErr> {
        Ok(())
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<(), NoErr> {
        Ok(())
    }
    fn serialize_unit_variant(self, _: &'static str, _: u32, _: &'static str) -> Result<(), NoErr> {
        Ok(())
    }
    fn serialize_newtype_struct<T: ?Sized + Serialize>(self, name: &'static str, v: &T) -> Result<(), NoErr> {
        if name == "AssetHash" {
            self.capture = Some(Vec::with_capacity(8));
            v.serialize(&mut *self)?;
            if let Some(words) = self.capture.take() {
                if let Ok(w) = <[u64; 8]>::try_from(words) {
                    self.out.push(AssetHash(w));
                }
            }
            Ok(())
        } else {
            v.serialize(self)
        }
    }
    fn serialize_newtype_variant<T: ?Sized + Serialize>(self, _: &'static str, _: u32, _: &'static str, v: &T) -> Result<(), NoErr> {
        v.serialize(self)
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Self, NoErr> {
        Ok(self)
    }
    fn serialize_tuple(self, _: usize) -> Result<Self, NoErr> {
        Ok(self)
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Self, NoErr> {
        Ok(self)
    }
    fn serialize_tuple_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self, NoErr> {
        Ok(self)
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Self, NoErr> {
        Ok(self)
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Self, NoErr> {
        Ok(self)
    }
    fn serialize_struct_variant(self, _: &'static str, _: u32, _: &'static str, _: usize) -> Result<Self, NoErr> {
        Ok(self)
    }
}

macro_rules! compound {
    ($tr:ident, $m:ident $(, $k:ident)?) => {
        impl ser::$tr for &mut Collector {
            type Ok = ();
            type Error = NoErr;
            fn $m<T: ?Sized + Serialize>(&mut self, $($k: &'static str,)? v: &T) -> Result<(), NoErr> {
                $(let _ = $k;)?
                v.serialize(&mut **self)
            }
            fn end(self) -> Result<(), NoErr> {
                Ok(())
            }
        }
    };
}
compound!(SerializeSeq, serialize_element);
compound!(SerializeTuple, serialize_element);
compound!(SerializeTupleStruct, serialize_field);
compound!(SerializeTupleVariant, serialize_field);
compound!(SerializeStruct, serialize_field, key);
compound!(SerializeStructVariant, serialize_field, key);

impl ser::SerializeMap for &mut Collector {
    type Ok = ();
    type Error = NoErr;
    fn serialize_key<T: ?Sized + Serialize>(&mut self, k: &T) -> Result<(), NoErr> {
        k.serialize(&mut **self)
    }
    fn serialize_value<T: ?Sized + Serialize>(&mut self, v: &T) -> Result<(), NoErr> {
        v.serialize(&mut **self)
    }
    fn end(self) -> Result<(), NoErr> {
        Ok(())
    }
}

/// Nature d'une op vis-à-vis des commentaires.
#[derive(Debug, PartialEq, Eq)]
pub enum CommentEffect {
    /// Sans rapport.
    None,
    /// Création.
    Create {
        /// Texte.
        text: String,
        /// Réponse à.
        reply_to: Option<EntityId>,
        /// Résumé d'ancre.
        anchor_summary: String,
    },
    /// Modification d'un commentaire.
    Modify {
        /// Commentaire.
        comment: EntityId,
        /// Nouveau texte.
        text: Option<String>,
        /// Résolution.
        resolved: Option<bool>,
        /// L'ancre change.
        anchor_changed: bool,
    },
    /// Suppression ou résurrection d'entités (peut viser des commentaires).
    Delete {
        /// Supprimées.
        delete: Vec<EntityId>,
        /// Ressuscitées.
        revive: Vec<EntityId>,
    },
}

/// Analyse une op.
pub fn comment_effect(op: &Op) -> CommentEffect {
    match &op.payload {
        Payload::CreateComment(c) => {
            let (reply_to, summary) = match &c.anchor {
                CommentAnchor::Canvas { page, origin } => (None, format!("page {}:{} ({:.0}, {:.0})", page.op.site.0, page.op.counter, origin.x, origin.y)),
                CommentAnchor::Text { .. } => (None, "texte".to_string()),
                CommentAnchor::Entities(es) => (None, format!("{} élément(s)", es.len())),
                CommentAnchor::Reply(r) => (Some(*r), "réponse".to_string()),
            };
            CommentEffect::Create { text: c.text.clone(), reply_to, anchor_summary: summary }
        }
        Payload::ModifyComment { comment, patch } => CommentEffect::Modify {
            comment: *comment,
            text: patch.text.clone(),
            resolved: patch.resolved,
            anchor_changed: patch.anchor.is_some(),
        },
        Payload::SetDeleted { delete, revive } => {
            let ents = |v: &Vec<DeleteTarget>| -> Vec<EntityId> {
                v.iter().filter_map(|t| if let DeleteTarget::Entity(e) = t { Some(*e) } else { None }).collect()
            };
            CommentEffect::Delete { delete: ents(delete), revive: ents(revive) }
        }
        _ => CommentEffect::None,
    }
}

/// Identifiant texte d'un commentaire (`"<réplica>:<compteur>"` de l'op de création).
pub fn comment_key(id: OpId) -> String {
    format!("{}:{}", id.site.0, id.counter)
}

/// Ops interdites aux clients.
pub fn server_only(op: &Op) -> bool {
    matches!(op.payload, Payload::AssetPersisted { .. })
}

/// Mentions `@<uuid>` d'un texte.
pub fn mentions(text: &str) -> Vec<uuid::Uuid> {
    text.split('@').skip(1).filter_map(|s| s.get(..36).and_then(|u| u.parse().ok())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_model::prelude::*;

    #[test]
    fn collects_asset_hashes() {
        let mut words = [0u64; 8];
        words[0] = 0xabcdef;
        let h = AssetHash(words);
        let props = RecordingProps { asset: AssetMeta { hash: h, ..Default::default() }, ..Default::default() };
        let p = Payload::CreateRecording(Box::new(props));
        let refs = asset_refs(&p);
        assert_eq!(refs, vec![h.to_string()]);
        assert!(asset_refs(&Payload::Neutralized).is_empty());
        assert_eq!(mentions("salut @0190c4a2-6d6f-7aaa-8bbb-1234567890ab !").len(), 1);
    }
}
