//! Champ de saisie caché des coquilles (clavier logiciel, IME) : de l'ancien contenu du champ au
//! nouveau, la plus petite modification à rejouer sur le texte de la note.
//!
//! Les coquilles (ordinateur, Android, iOS) ne montrent pas le champ système où le clavier écrit :
//! le texte visible est celui de la note, dessiné par `nb-text`. Vider ce champ après chaque
//! caractère casse les claviers qui renvoient le contenu du champ (Gboard : « BonjourOnjour »,
//! IME japonais / chinois de macOS, menu des accents, dictée). Les coquilles gardent donc le texte
//! du champ et, à chaque changement, rejouent seulement la différence : [`ime_diff`] la calcule
//! (préfixe et suffixe communs, en caractères Unicode) et
//! [`crate::commands::EditCommand::TextImeEdit`] l'applique à la zone en édition.
//!
//! Rangs : **caractères** (`char`), comme `nb-text`, jamais octets ni UTF-16 (convertir avant).

/// Modification à rejouer autour du curseur du texte de la note.
///
/// Ordre : déplacer le curseur de `move_before`, supprimer `delete_before` caractères avant et
/// `delete_after` après, insérer `insert` (le curseur se place après), puis déplacer de
/// `move_after`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ImeEdit {
    pub move_before: i32,
    pub delete_before: u32,
    pub delete_after: u32,
    pub insert: String,
    pub move_after: i32,
}

impl ImeEdit {
    /// Aucune modification ni déplacement.
    pub fn is_noop(&self) -> bool {
        self.move_before == 0 && self.delete_before == 0 && self.delete_after == 0 && self.insert.is_empty() && self.move_after == 0
    }

    /// Modification du texte (hors déplacements du curseur).
    pub fn changes_text(&self) -> bool {
        self.delete_before > 0 || self.delete_after > 0 || !self.insert.is_empty()
    }
}

/// Différence entre l'ancien contenu du champ (`old`, curseur `old_caret`) et le nouveau (`new`,
/// curseur `new_caret`), curseurs en rangs de caractères. La zone changée est la plus petite
/// possible (préfixe et suffixe communs), le préfixe étant borné par le plus petit des deux
/// curseurs : pour « aa » → « aaa », l'insertion a lieu au curseur. Le texte hors de la zone
/// n'est pas réécrit (ses styles restent).
pub fn ime_diff(old: &str, new: &str, old_caret: usize, new_caret: usize) -> ImeEdit {
    let a: Vec<char> = old.chars().collect();
    let b: Vec<char> = new.chars().collect();
    let oc = old_caret.min(a.len());
    let nc = new_caret.min(b.len());
    let mut prefix = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    prefix = prefix.min(oc.min(nc));
    let max_suffix = (a.len() - prefix).min(b.len() - prefix);
    let suffix = a[prefix..].iter().rev().zip(b[prefix..].iter().rev()).take_while(|(x, y)| x == y).count().min(max_suffix);
    let (start, old_end, new_end) = (prefix, a.len() - suffix, b.len() - suffix);
    let insert: String = b[start..new_end].iter().collect();
    // Point d'appui : le curseur, ramené dans la zone remplacée.
    let anchor = oc.clamp(start, old_end);
    let after_insert = start + (new_end - start);
    ImeEdit {
        move_before: anchor as i32 - oc as i32,
        delete_before: (anchor - start) as u32,
        delete_after: (old_end - anchor) as u32,
        insert,
        move_after: nc as i32 - after_insert as i32,
    }
}

/// Rang de caractère d'un décalage en octets UTF-8 (curseur d'un champ Slint, winit…), borné
/// à une frontière de caractère.
pub fn char_index(s: &str, byte: usize) -> usize {
    s.char_indices().take_while(|(i, _)| *i < byte).count()
}

/// Rang de caractère d'un décalage en unités UTF-16 (Android `InputConnection`, iOS
/// `UITextInput`).
pub fn char_index_utf16(s: &str, units: usize) -> usize {
    let mut n = 0;
    let mut u = 0;
    for c in s.chars() {
        if u >= units {
            break;
        }
        u += c.len_utf16();
        n += 1;
    }
    n
}

/// Longueur au-delà de laquelle la coquille vide le champ (à une coupure de mot) : les claviers
/// n'ont pas besoin de plus de contexte et le diff reste court.
pub const MAX_FIELD: usize = 400;

/// Applique `e` à `text` (curseur `caret`, en caractères) et rend le nouveau texte et curseur :
/// sert de référence aux tests et aux coquilles qui gardent un miroir du champ.
pub fn apply(text: &str, caret: usize, e: &ImeEdit) -> (String, usize) {
    let mut v: Vec<char> = text.chars().collect();
    let at = (caret as i64 + e.move_before as i64).clamp(0, v.len() as i64) as usize;
    let from = at.saturating_sub(e.delete_before as usize);
    let to = (at + e.delete_after as usize).min(v.len());
    let ins: Vec<char> = e.insert.chars().collect();
    let n = ins.len();
    v.splice(from..to, ins);
    let c = ((from + n) as i64 + e.move_after as i64).clamp(0, v.len() as i64) as usize;
    (v.into_iter().collect(), c)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le diff rejoué sur l'ancien texte donne le nouveau, curseur compris.
    fn check(old: &str, oc: usize, new: &str, nc: usize) -> ImeEdit {
        let e = ime_diff(old, new, oc, nc);
        assert_eq!(apply(old, oc, &e), (new.to_string(), nc), "{old:?} → {new:?} : {e:?}");
        e
    }

    #[test]
    fn append_and_backspace() {
        let e = check("Bonjour", 7, "Bonjour ", 8);
        assert_eq!(e, ImeEdit { insert: " ".into(), ..Default::default() });
        let e = check("Bonjour", 7, "Bonjou", 6);
        assert_eq!(e, ImeEdit { delete_before: 1, ..Default::default() });
        // Gboard renvoie tout le champ : seul le dernier caractère est nouveau.
        let e = check("Bonjou", 6, "Bonjour", 7);
        assert_eq!((e.insert.as_str(), e.delete_before), ("r", 0));
        // Caractères répétés : l'insertion a lieu au curseur.
        assert_eq!(check("aa", 2, "aaa", 3), ImeEdit { insert: "a".into(), ..Default::default() });
        assert_eq!(check("aa", 1, "aaa", 2), ImeEdit { insert: "a".into(), ..Default::default() });
    }

    #[test]
    fn mid_word_replacement_and_accent_menu() {
        // Correction automatique d'un mot au milieu du champ.
        let e = check("le chta dort", 12, "le chat dort", 12);
        assert_eq!((e.move_before, e.delete_before, e.delete_after, e.insert.as_str(), e.move_after), (-5, 2, 0, "at", 5));
        // Menu des accents : le caractère précédent remplacé.
        let e = check("cafe", 4, "café", 4);
        assert_eq!(e, ImeEdit { delete_before: 1, insert: "é".into(), ..Default::default() });
    }

    #[test]
    fn dictation_replaces_a_range() {
        // La dictée réécrit une phrase entière, curseur au milieu.
        let e = check("il fait beau ici", 7, "il pleut ici", 8);
        assert_eq!(e.delete_before + e.delete_after, 9, "« fait beau » seulement : « il » et « ici » restent");
        assert_eq!(e.insert, "pleut");
        // Tout remplacé.
        check("abc", 3, "xyz", 3);
        // Sélection remplacée en tête de champ.
        check("Bonjour", 0, "Salut Bonjour", 6);
    }

    #[test]
    fn unicode_boundaries() {
        // Émoji (hors BMP, 2 unités UTF-16, 4 octets) et caractère combinant.
        check("ok", 2, "ok👍", 3);
        check("ok👍", 3, "ok", 2);
        check("ok👍", 3, "ok👍🏽", 4);
        check("cafe", 4, "cafe\u{301}", 5);
        check("cafe\u{301}", 5, "cafe", 4);
        assert_eq!(char_index("é👍a", 2), 1);
        assert_eq!(char_index("é👍a", 6), 2);
        assert_eq!(char_index("é👍a", 3), 2, "milieu d'un caractère : frontière suivante");
        assert_eq!(char_index_utf16("é👍a", 3), 2);
        assert_eq!(char_index_utf16("é👍a", 1), 1);
    }

    #[test]
    fn noop_and_caret_only() {
        let e = check("Bonjour", 3, "Bonjour", 3);
        assert!(e.is_noop());
        let e = check("Bonjour", 3, "Bonjour", 5);
        assert!(!e.changes_text());
        assert_eq!(e.move_after, 2);
        check("", 0, "", 0);
        check("", 0, "日本語", 3);
    }
}
