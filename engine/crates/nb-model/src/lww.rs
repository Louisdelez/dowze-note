//! Registres « dernier écrivain gagnant » (LWW) et macro de génération des enregistrements
//! d'entités.
//!
//! Chaque champ d'une entité est un [`Reg`] : une valeur et l'[`OpId`] de l'op qui l'a écrite.
//! Une écriture n'est retenue que si son identifiant est supérieur à celui en place ; l'ordre
//! d'application n'a donc aucune influence sur le résultat (commutativité, idempotence).

use crate::ids::OpId;
use serde::{Deserialize, Serialize};

/// Registre LWW.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reg<T> {
    /// Valeur courante.
    pub value: T,
    /// Op qui a écrit la valeur courante.
    pub stamp: OpId,
}

impl<T> Reg<T> {
    /// Registre initialisé par l'op `stamp`.
    pub fn new(value: T, stamp: OpId) -> Self {
        Reg { value, stamp }
    }

    /// Écrit `value` si `stamp` est plus récent que l'écriture en place. Renvoie `true` si la
    /// valeur a été remplacée.
    pub fn set(&mut self, value: T, stamp: OpId) -> bool {
        if stamp > self.stamp {
            self.value = value;
            self.stamp = stamp;
            true
        } else {
            false
        }
    }

    /// Référence vers la valeur.
    pub fn get(&self) -> &T {
        &self.value
    }
}

/// Génère, pour un type d'entité, trois structures :
///
/// * `Props` : toutes les valeurs (création, lecture) ;
/// * `Patch` : chaque champ en `Option` (modification partielle, inverse pour l'annulation) ;
/// * `State` : chaque champ en [`Reg`] (état matérialisé).
///
/// et les opérations génériques `apply`, `capture` (valeurs actuelles des champs touchés par un
/// patch, pour l'annulation) et `retain_owned` (garde collaborative de l'annulation).
macro_rules! lww_record {
    (
        $(#[$meta:meta])*
        $props:ident / $patch:ident / $state:ident {
            $( $(#[$fmeta:meta])* $field:ident : $ty:ty = $default:expr ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
        pub struct $props {
            $( $(#[$fmeta])* pub $field: $ty, )*
        }

        impl Default for $props {
            fn default() -> Self {
                Self { $( $field: $default, )* }
            }
        }

        #[doc = concat!("Modification partielle de [`", stringify!($props), "`] : seuls les champs `Some` sont écrits.")]
        #[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
        pub struct $patch {
            $( $(#[$fmeta])* pub $field: Option<$ty>, )*
        }

        impl $patch {
            /// Vrai si aucun champ n'est renseigné.
            pub fn is_empty(&self) -> bool {
                true $( && self.$field.is_none() )*
            }

            /// Vrai si tous les champs sont renseignés.
            pub fn is_full(&self) -> bool {
                true $( && self.$field.is_some() )*
            }

            /// Complète les champs absents avec ceux de `other`.
            pub fn fill_missing(&mut self, other: &Self) {
                $( if self.$field.is_none() { self.$field = other.$field.clone(); } )*
            }
        }

        impl $props {
            /// Écrit les champs renseignés de `patch`.
            pub fn apply_patch(&mut self, patch: &$patch) {
                $( if let Some(v) = &patch.$field { self.$field = v.clone(); } )*
            }
        }

        impl From<$props> for $patch {
            fn from(p: $props) -> Self {
                Self { $( $field: Some(p.$field), )* }
            }
        }

        #[doc = concat!("État matérialisé (un registre LWW par champ) de [`", stringify!($props), "`].")]
        #[doc = ""]
        #[doc = "Sérialisation compacte : l'op la plus ancienne (en général la création) est écrite une"]
        #[doc = "fois, puis chaque champ ne porte son op que si elle diffère."]
        #[derive(Clone, Debug, PartialEq)]
        pub struct $state {
            $( $(#[$fmeta])* pub $field: $crate::lww::Reg<$ty>, )*
        }

        impl $state {
            /// État initial écrit par l'op de création `stamp`.
            pub fn new(stamp: $crate::ids::OpId, p: $props) -> Self {
                Self { $( $field: $crate::lww::Reg::new(p.$field, stamp), )* }
            }

            /// Applique un patch ; renvoie `true` si au moins un champ a changé.
            pub fn apply(&mut self, stamp: $crate::ids::OpId, patch: &$patch) -> bool {
                let mut changed = false;
                $( if let Some(v) = &patch.$field { changed |= self.$field.set(v.clone(), stamp); } )*
                changed
            }

            /// Valeurs actuelles des champs touchés par `patch` (inverse pour l'annulation).
            pub fn capture(&self, patch: &$patch) -> $patch {
                $patch { $( $field: patch.$field.as_ref().map(|_| self.$field.value.clone()), )* }
            }

            /// Retire de `patch` les champs dont l'écriture courante n'est plus celle de `owner`.
            pub fn retain_owned(&self, patch: &mut $patch, owner: $crate::ids::OpId) {
                $( if self.$field.stamp != owner { patch.$field = None; } )*
            }

            /// Comme `retain_owned`, avec un prédicat de possession (op d'origine ou ops
            /// d'annulation / de rétablissement du site).
            pub fn retain_owned_if(&self, patch: &mut $patch, owns: &dyn Fn($crate::ids::OpId) -> bool) {
                $( if !owns(self.$field.stamp) { patch.$field = None; } )*
            }

            /// Valeurs courantes.
            pub fn props(&self) -> $props {
                $props { $( $field: self.$field.value.clone(), )* }
            }

            /// Op la plus ancienne parmi les champs.
            fn base_stamp(&self) -> $crate::ids::OpId {
                let mut base: Option<$crate::ids::OpId> = None;
                $( base = Some(base.map_or(self.$field.stamp, |b| b.min(self.$field.stamp))); )*
                base.unwrap_or($crate::ids::OpId::ZERO)
            }
        }

        const _: () = {
            #[derive(serde::Serialize)]
            struct ReprRef<'a> {
                base: $crate::ids::OpId,
                $( $field: (&'a $ty, Option<$crate::ids::OpId>), )*
            }

            #[derive(serde::Deserialize)]
            struct Repr {
                base: $crate::ids::OpId,
                $( $field: ($ty, Option<$crate::ids::OpId>), )*
            }

            impl serde::Serialize for $state {
                fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                    let base = self.base_stamp();
                    ReprRef {
                        base,
                        $( $field: (&self.$field.value, (self.$field.stamp != base).then_some(self.$field.stamp)), )*
                    }
                    .serialize(s)
                }
            }

            impl<'de> serde::Deserialize<'de> for $state {
                fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                    let r = Repr::deserialize(d)?;
                    Ok($state { $( $field: $crate::lww::Reg::new(r.$field.0, r.$field.1.unwrap_or(r.base)), )* })
                }
            }
        };
    };
}

pub(crate) use lww_record;

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    use crate::ids::SiteId;

    lww_record! {
        /// Enregistrement de test.
        DemoProps / DemoPatch / DemoState {
            /// A.
            a: u32 = 1,
            /// B.
            b: String = String::new(),
        }
    }

    #[test]
    fn reg_is_lww() {
        let s1 = OpId::new(SiteId(1), 5);
        let s2 = OpId::new(SiteId(2), 5);
        let mut r = Reg::new(0, OpId::ZERO);
        assert!(r.set(2, s2));
        assert!(!r.set(1, s1)); // plus ancien
        assert_eq!(*r.get(), 2);
        assert!(!r.set(9, s2)); // idempotent
    }

    #[test]
    fn record_patch_capture_retain() {
        let c = OpId::new(SiteId(1), 1);
        let m = OpId::new(SiteId(1), 2);
        let mut st = DemoState::new(c, DemoProps::default());
        let patch = DemoPatch { a: Some(7), b: None };
        let inv = st.capture(&patch);
        assert_eq!(inv, DemoPatch { a: Some(1), b: None });
        assert!(st.apply(m, &patch));
        let mut inv2 = inv.clone();
        st.retain_owned(&mut inv2, m);
        assert_eq!(inv2, inv);
        let mut inv3 = inv.clone();
        st.retain_owned(&mut inv3, c);
        assert!(inv3.is_empty());
        assert_eq!(st.props().a, 7);
        // Sérialisation : aller-retour exact, stamps égaux à la base non répétés.
        let bytes = postcard::to_allocvec(&st).unwrap();
        let back: DemoState = postcard::from_bytes(&bytes).unwrap();
        assert_eq!(back, st);
        let fresh = DemoState::new(c, DemoProps::default());
        assert!(postcard::to_allocvec(&fresh).unwrap().len() < bytes.len());
    }
}
