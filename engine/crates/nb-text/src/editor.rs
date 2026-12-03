//! Moteur d'édition d'un champ de texte riche.
//!
//! [`TextEditor`] garde l'état d'édition (sélection, colonne visée, style de saisie, IME,
//! regroupement d'annulation, menus « / » et « : ») et transforme chaque commande en ops
//! `nb-model` émises par [`Note`]. Le modèle reste la seule source de vérité : après chaque
//! modification, l'éditeur relit un [`FieldSnapshot`]. La géométrie (toucher, flèches haut/bas,
//! début de ligne) vient d'un [`FieldLayout`] fourni par l'appelant.
//!
//! Unités : rangs de caractères visibles (scalaires Unicode) comme les ops ; les déplacements
//! au caractère respectent les graphèmes (émojis composés, drapeaux, lettres accentuées
//! décomposées).
//!
//! Annulation : les frappes (et les suppressions) successives de moins de **2 s** forment une
//! seule étape (`constantes-rendu.md` §14) ; toute autre commande ferme le groupe.

use std::ops::Range;

use nb_model::ids::{CharId, EntityId};
use nb_model::note::Note;
use nb_model::op::Payload;
use nb_model::text::{Boundary, CharStyle, CharStylePatch, ListKind, MarkKind, ParagraphStyle, ParagraphStylePatch, RichText};
use nb_model::values::Point;
use unicode_segmentation::UnicodeSegmentation;

use crate::clipboard::{self, ClipboardData, PasteMode, RichFragment};
use crate::geometry::{Affinity, CaretPos};
use crate::highlight::normalize_language;
use crate::layout::{FieldLayout, Overlay, Preedit};
use crate::slash::{EmojiMenu, SlashCommand, SlashMenu};
use crate::snapshot::FieldSnapshot;
use crate::style::TextPreset;

/// Délai de regroupement des frappes dans une même étape d'annulation (ms).
pub const UNDO_GROUP_MS: i64 = 2000;
/// Niveau d'indentation maximal.
pub const MAX_INDENT: u8 = 8;
/// Espaces insérés par Tab dans un bloc de code.
pub const CODE_TAB: &str = "    ";

/// Sélection : ancre (fixe) et foyer (mobile), rangs du champ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Selection {
    /// Ancre.
    pub anchor: usize,
    /// Foyer (position du curseur).
    pub focus: usize,
    /// Affinité du foyer.
    pub affinity: Affinity,
}

impl Selection {
    /// Curseur simple.
    pub fn caret(pos: usize) -> Self {
        Selection { anchor: pos, focus: pos, affinity: Affinity::Downstream }
    }

    /// Plage ordonnée.
    pub fn range(&self) -> Range<usize> {
        self.anchor.min(self.focus)..self.anchor.max(self.focus)
    }

    /// Vrai si la sélection est vide.
    pub fn is_collapsed(&self) -> bool {
        self.anchor == self.focus
    }

    /// Position du curseur (foyer).
    pub fn caret_pos(&self) -> CaretPos {
        CaretPos { pos: self.focus, affinity: self.affinity }
    }
}

/// Granularité d'une sélection au pointeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Granularity {
    /// Caractère (clic simple).
    #[default]
    Char,
    /// Mot (double clic, appui long).
    Word,
    /// Ligne visuelle.
    Line,
    /// Paragraphe (triple clic).
    Paragraph,
}

/// Déplacement du curseur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    /// Graphème à gauche (ordre visuel).
    Left,
    /// Graphème à droite (ordre visuel).
    Right,
    /// Mot précédent (ordre logique).
    WordBackward,
    /// Mot suivant.
    WordForward,
    /// Ligne au-dessus (colonne visée).
    Up,
    /// Ligne en dessous.
    Down,
    /// Début de la ligne visuelle.
    LineStart,
    /// Fin de la ligne visuelle.
    LineEnd,
    /// Début du paragraphe (ou du précédent si déjà au début).
    ParagraphStart,
    /// Fin du paragraphe (ou du suivant si déjà à la fin).
    ParagraphEnd,
    /// Début du champ.
    DocStart,
    /// Fin du champ.
    DocEnd,
    /// Page au-dessus (`lines` lignes).
    PageUp(usize),
    /// Page en dessous.
    PageDown(usize),
}

/// Unité de suppression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeleteUnit {
    /// Graphème.
    Char,
    /// Mot.
    Word,
    /// Jusqu'au bord de la ligne visuelle.
    Line,
}

/// Attribut de caractère à bascule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharAttr {
    /// Gras.
    Bold,
    /// Italique.
    Italic,
    /// Souligné.
    Underline,
    /// Barré.
    Strikethrough,
    /// Exposant.
    Superscript,
    /// Indice.
    Subscript,
    /// Code en ligne.
    Code,
}

/// Valeur d'un attribut sur une sélection : unique ou « mixte » (`None`).
pub type Tri<T> = Option<T>;

/// Attributs effectifs de la sélection (barre de mise en forme, slice `text-attributes`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SelectionAttributes {
    /// Gras.
    pub bold: Tri<bool>,
    /// Italique.
    pub italic: Tri<bool>,
    /// Souligné.
    pub underline: Tri<bool>,
    /// Barré.
    pub strikethrough: Tri<bool>,
    /// Exposant.
    pub superscript: Tri<bool>,
    /// Indice.
    pub subscript: Tri<bool>,
    /// Code.
    pub code: Tri<bool>,
    /// Police (`Some(None)` = police de la note).
    pub font_family: Tri<Option<String>>,
    /// Taille.
    pub font_size: Tri<Option<f32>>,
    /// Couleur.
    pub color: Tri<Option<nb_model::values::Color>>,
    /// Surlignage.
    pub highlight: Tri<Option<nb_model::values::Color>>,
    /// Lien.
    pub link: Tri<Option<String>>,
    /// Style de paragraphe (premier paragraphe) et décoration commune.
    pub paragraph: ParagraphStyle,
    /// Décoration identique sur tous les paragraphes.
    pub list: Tri<ListKind>,
    /// Style prédéfini correspondant (selon la taille) ; `None` = « Personnalisé » ou mixte.
    pub preset: Option<TextPreset>,
}

/// Demande adressée à l'interface (popover, presse-papiers système, navigation).
#[derive(Clone, Debug, PartialEq)]
pub enum UiRequest {
    /// Ouvrir le popover de lien (⌘K) : lien existant sous la sélection, texte sélectionné.
    EditLink {
        /// URL actuelle.
        url: Option<String>,
        /// Texte de la sélection.
        text: String,
    },
    /// Ouvrir un lien (clic avec modificateur, ou toucher en lecture).
    OpenLink(String),
    /// Copier vers le presse-papiers système.
    Copy(ClipboardData),
    /// Couper (déjà supprimé du modèle).
    Cut(ClipboardData),
    /// Lire le presse-papiers puis appeler [`TextEditor::paste`].
    Paste(PasteMode),
    /// Ouvrir la recherche.
    Find,
    /// Ouvrir le sélecteur d'émojis.
    EmojiPicker,
    /// La case du paragraphe a été basculée.
    CheckboxToggled(usize),
}

/// Touche (indépendante de la plateforme).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    /// Caractère imprimable (déjà traduit par le clavier).
    Char(char),
    /// Entrée.
    Enter,
    /// Tabulation.
    Tab,
    /// Retour arrière.
    Backspace,
    /// Suppression avant.
    Delete,
    /// Flèche gauche.
    Left,
    /// Flèche droite.
    Right,
    /// Flèche haut.
    Up,
    /// Flèche bas.
    Down,
    /// Début.
    Home,
    /// Fin.
    End,
    /// Page précédente.
    PageUp,
    /// Page suivante.
    PageDown,
    /// Échap.
    Escape,
}

/// Modificateurs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Modifiers {
    /// Maj.
    pub shift: bool,
    /// Option / Alt.
    pub alt: bool,
    /// Contrôle.
    pub ctrl: bool,
    /// Commande (⌘) / Windows.
    pub meta: bool,
}

/// Conventions clavier de la plateforme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum KeyPlatform {
    /// macOS, iPadOS : ⌘ est le modificateur principal, ⌥ déplace par mot.
    #[default]
    Apple,
    /// Windows, Linux, Android, Web hors Mac : Ctrl principal et par mot.
    Other,
}

/// Événement clavier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    /// Touche.
    pub key: Key,
    /// Modificateurs.
    pub mods: Modifiers,
}

impl KeyEvent {
    /// Touche sans modificateur.
    pub fn plain(key: Key) -> Self {
        KeyEvent { key, mods: Modifiers::default() }
    }
}

/// Résultat d'une touche.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct KeyOutcome {
    /// La touche a été consommée.
    pub handled: bool,
    /// Le modèle a changé (remettre en page).
    pub changed: bool,
    /// Demande à l'interface.
    pub request: Option<UiRequest>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EditKind {
    Typing,
    Deleting,
}

#[derive(Clone, Copy, Debug)]
struct UndoGroup {
    kind: EditKind,
    last_ms: i64,
    caret: usize,
}

/// Ancre stable d'une position : caractère qui la précède (survit aux éditions distantes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StableAnchor(Option<CharId>);

/// Éditeur d'un champ de texte.
#[derive(Debug, Clone)]
pub struct TextEditor {
    /// Champ édité (`BODY_TEXT`, bloc texte, cellule).
    pub field: EntityId,
    /// Sélection.
    pub selection: Selection,
    /// Granularité du geste de sélection en cours.
    pub granularity: Granularity,
    drag_origin: Option<Range<usize>>,
    goal_x: Option<f32>,
    /// Style de saisie modifié avec une sélection vide (⌘B puis frappe).
    pub pending_style: Option<CharStylePatch>,
    /// Composition IME.
    pub preedit: Option<Preedit>,
    group: Option<UndoGroup>,
    /// Menu « / » ouvert.
    pub slash: Option<SlashMenu>,
    /// Menu « : » ouvert.
    pub emoji: Option<EmojiMenu>,
    /// Dernier langage de bloc de code utilisé (repris par « ``` »).
    pub last_code_language: Option<String>,
    /// Plages mal orthographiées (calculées par [`crate::spell`]).
    pub misspellings: Vec<Range<usize>>,
    /// Raccourcis Markdown actifs.
    pub markdown_shortcuts: bool,
    /// Conventions clavier.
    pub platform: KeyPlatform,
    snapshot: FieldSnapshot,
    anchors: (StableAnchor, StableAnchor),
    /// L'instantané a été tenu à jour localement depuis la dernière op (pas de relecture).
    fresh: bool,
}

/// Rang du caractère visible qui suit l'ancre (position stable → rang).
fn rank_after(t: &RichText, anchor: Option<CharId>) -> Option<usize> {
    let Some(id) = anchor else { return Some(0) };
    if let Some(i) = t.chars.index_of(id) {
        return Some(i + 1);
    }
    // Caractère supprimé : compter les visibles avant son emplacement.
    let slot = t.chars.slot_of(id);
    let mut n = 0;
    for s in t.chars.slots() {
        if s.slot == slot {
            return Some(n);
        }
        if s.visible {
            n += 1;
        }
    }
    None
}

/// Différence entre deux styles (champs de `want` qui diffèrent de `have`).
pub fn style_diff(have: &CharStyle, want: &CharStyle) -> CharStylePatch {
    macro_rules! d {
        ($($f:ident),*) => { CharStylePatch { $( $f: (have.$f != want.$f).then(|| want.$f.clone()), )* } };
    }
    d!(bold, italic, underline, strikethrough, highlight, link, color, font_family, font_size, superscript, subscript, code)
}

fn split_link(p: CharStylePatch) -> (CharStylePatch, Option<Option<String>>) {
    let mut p = p;
    let link = p.link.take();
    (p, link)
}

impl TextEditor {
    /// Éditeur d'un champ, curseur au début.
    pub fn new(note: &Note, field: EntityId) -> Self {
        let mut e = TextEditor {
            field,
            selection: Selection::caret(0),
            granularity: Granularity::Char,
            drag_origin: None,
            goal_x: None,
            pending_style: None,
            preedit: None,
            group: None,
            slash: None,
            emoji: None,
            last_code_language: None,
            misspellings: Vec::new(),
            markdown_shortcuts: true,
            platform: KeyPlatform::default(),
            snapshot: FieldSnapshot::default(),
            anchors: (StableAnchor(None), StableAnchor(None)),
            fresh: false,
        };
        e.refresh(note);
        e
    }

    // ------------------------------------------------------------------ état

    /// Instantané courant du champ.
    pub fn snapshot(&self) -> &FieldSnapshot {
        &self.snapshot
    }

    /// Longueur du champ.
    pub fn len(&self) -> usize {
        self.snapshot.len
    }

    /// Vrai si le champ est vide.
    pub fn is_empty(&self) -> bool {
        self.snapshot.len == 0
    }

    /// Texte brut du champ.
    pub fn text(&self) -> String {
        self.snapshot.plain_text()
    }

    /// Texte sélectionné.
    pub fn selected_text(&self) -> String {
        self.snapshot.text_in(self.selection.range())
    }

    fn rich<'a>(&self, note: &'a Note) -> Option<&'a RichText> {
        note.state().text(self.field)
    }

    /// Relit le modèle après une modification locale (sélection inchangée, bornée).
    pub fn refresh(&mut self, note: &Note) {
        self.snapshot = match self.rich(note) {
            Some(t) => FieldSnapshot::from_rich_text(t),
            None => FieldSnapshot::from_plain(""),
        };
        let n = self.snapshot.len;
        self.selection.anchor = self.selection.anchor.min(n);
        self.selection.focus = self.selection.focus.min(n);
        self.save_anchors(note);
    }

    fn save_anchors(&mut self, note: &Note) {
        let Some(t) = self.rich(note) else { return };
        let id = |pos: usize| StableAnchor(if pos == 0 { None } else { t.chars.nth(pos - 1) });
        self.anchors = (id(self.selection.anchor), id(self.selection.focus));
    }

    /// À appeler après réception d'ops distantes : la sélection suit les caractères.
    pub fn sync_remote(&mut self, note: &Note) {
        let (a, f) = self.anchors;
        let (old_a, old_f) = (self.selection.anchor, self.selection.focus);
        if let Some(t) = self.rich(note) {
            self.selection.anchor = rank_after(t, a.0).unwrap_or(old_a);
            self.selection.focus = rank_after(t, f.0).unwrap_or(old_f);
        }
        self.refresh(note);
        if let Some(pe) = &mut self.preedit {
            pe.at = self.selection.focus;
        }
    }

    /// Couche de décorations pour la mise en page.
    pub fn overlay(&self) -> Overlay {
        let typing = if self.selection.is_collapsed() {
            let pi = self.snapshot.para_index_at(self.selection.focus);
            let p = &self.snapshot.paragraphs[pi];
            if p.char_len == 0 {
                let mut s = self.snapshot.typing_style_at(self.selection.focus);
                if let Some(pp) = &self.pending_style {
                    s.apply_patch(pp);
                }
                Some((pi, s))
            } else {
                None
            }
        } else {
            None
        };
        Overlay { preedit: self.preedit.clone(), misspellings: self.misspellings.clone(), typing_style: typing }
    }

    /// Fixe la sélection (bornée au champ).
    pub fn set_selection(&mut self, note: &Note, anchor: usize, focus: usize) {
        let n = self.snapshot.len;
        self.selection = Selection { anchor: anchor.min(n), focus: focus.min(n), affinity: Affinity::Downstream };
        self.after_selection_change(note);
    }

    fn after_selection_change(&mut self, note: &Note) {
        self.pending_style = None;
        self.goal_x = None;
        self.group = None;
        self.save_anchors(note);
        self.update_menus();
    }

    /// Sélectionne tout.
    pub fn select_all(&mut self, note: &Note) {
        let n = self.snapshot.len;
        self.set_selection(note, 0, n);
    }

    /// Ferme le groupe d'annulation en cours (changement d'outil, perte du focus).
    pub fn close_undo_group(&mut self, note: &mut Note) {
        note.undo_manager().end_group();
        self.group = None;
    }

    fn begin_edit(&mut self, note: &mut Note, kind: Option<EditKind>, now: i64) {
        let cont = match (kind, self.group) {
            (Some(k), Some(g)) => g.kind == k && now - g.last_ms <= UNDO_GROUP_MS && now >= g.last_ms && g.caret == self.selection.focus,
            _ => false,
        };
        if !cont {
            note.undo_manager().end_group();
            note.undo_manager().begin_group();
            self.group = None;
        }
    }

    fn end_edit(&mut self, note: &mut Note, kind: Option<EditKind>, now: i64) {
        match kind {
            Some(k) => self.group = Some(UndoGroup { kind: k, last_ms: now, caret: self.selection.focus }),
            None => {
                note.undo_manager().end_group();
                self.group = None;
            }
        }
        self.goal_x = None;
        if self.fresh {
            self.save_anchors(note);
        } else {
            self.refresh(note);
        }
        self.fresh = false;
    }

    /// Supprime une plage et met l'instantané à jour sans relire le champ.
    fn local_delete(&mut self, note: &mut Note, range: Range<usize>) {
        if note.delete_text(self.field, range.clone()).is_some() {
            self.snapshot.apply_delete(range);
            self.fresh = true;
        }
    }

    /// Insertion rapide (sans saut de ligne) : le style hérité est celui du caractère
    /// précédent, sauf si une marque se termine juste après lui (lien, effacement) ; dans ce
    /// cas, ou en début de paragraphe, on renvoie `false` et l'appelant relit le champ.
    fn try_local_insert(&mut self, note: &mut Note, pos: usize, text: &str, want: &CharStyle) -> bool {
        let p = self.snapshot.para_at(pos);
        if pos == p.start || text.contains('\n') {
            return false;
        }
        let Some(pred) = p.style_at(pos - p.start - 1).cloned() else { return false };
        let Some(t) = self.rich(note) else { return false };
        let Some(prev) = t.chars.nth(pos - 1) else { return false };
        let after = Boundary::After(prev);
        let blocked = t.marks.values().any(|m| {
            !m.deleted.value && matches!(m.kind, MarkKind::Char(_) | MarkKind::ClearChar) && (m.end == after || m.start == after)
        });
        if blocked {
            return false;
        }
        let n = text.chars().count();
        if note.insert_text(self.field, pos, text).is_none() {
            return false;
        }
        let (rest, link) = split_link(style_diff(&pred, want));
        if !rest.is_empty() {
            note.set_char_style(self.field, pos..pos + n, rest);
        }
        if let Some(l) = link {
            note.set_char_style(self.field, pos..pos + n, CharStylePatch { link: Some(l), ..Default::default() });
        }
        self.snapshot.apply_insert(pos, text, want);
        self.fresh = true;
        true
    }

    // ------------------------------------------------------------- saisie

    /// Style que recevra un texte tapé en `pos` (style du caractère précédent dans le
    /// paragraphe ; un lien ne se prolonge pas à sa fin).
    pub fn typing_style(&self, pos: usize) -> CharStyle {
        let snap = &self.snapshot;
        let p = snap.para_at(pos);
        let rel = pos - p.start;
        let mut s = snap.typing_style_at(pos);
        if s.link.is_some() {
            let before = rel.checked_sub(1).and_then(|i| p.style_at(i)).and_then(|x| x.link.clone());
            let after = p.style_at(rel).and_then(|x| x.link.clone());
            if before.is_none() || before != after {
                s.link = None;
            }
        }
        if let Some(pp) = &self.pending_style {
            s.apply_patch(pp);
        }
        s
    }

    /// Remplace la sélection par `text` (frappe, collage brut, dictée). Déclenche les
    /// raccourcis Markdown et les menus « / » et « : ».
    pub fn insert_text(&mut self, note: &mut Note, text: &str, now: i64) {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        if text.is_empty() {
            return;
        }
        self.preedit = None;
        self.begin_edit(note, Some(EditKind::Typing), now);
        let range = self.selection.range();
        let want = self.typing_style(range.start);
        if !range.is_empty() {
            self.local_delete(note, range.clone());
        }
        let pos = range.start;
        let n = text.chars().count();
        if self.try_local_insert(note, pos, &text, &want) {
            self.selection = Selection::caret(pos + n);
        } else {
            note.insert_text(self.field, pos, &text);
            self.selection = Selection::caret(pos + n);
            self.refresh(note);
            self.fix_style(note, pos..pos + n, &want);
            self.fresh = false;
        }
        self.pending_style = None;
        self.end_edit(note, Some(EditKind::Typing), now);
        if self.markdown_shortcuts && text == " " {
            self.try_markdown_shortcut(note, now);
        }
        if text == "/" {
            self.maybe_open_slash(pos);
        } else if text == ":" {
            self.maybe_open_emoji(pos);
        }
        self.update_menus();
    }

    /// Corrige le style d'une plage fraîchement insérée pour qu'il vaille `want`.
    fn fix_style(&mut self, note: &mut Note, range: Range<usize>, want: &CharStyle) {
        if range.is_empty() {
            return;
        }
        // Le style des caractères insérés : on vérifie chaque segment (un collage peut couvrir
        // plusieurs suites).
        let mut patches: Vec<(Range<usize>, CharStylePatch)> = Vec::new();
        for pi in self.snapshot.para_range(range.clone()) {
            let q = &self.snapshot.paragraphs[pi];
            for r in &q.runs {
                let a = (q.start + r.range.start).max(range.start);
                let b = (q.start + r.range.end).min(range.end);
                if a < b {
                    let d = style_diff(&r.style, want);
                    if !d.is_empty() {
                        patches.push((a..b, d));
                    }
                }
            }
        }
        if patches.is_empty() {
            return;
        }
        for (r, d) in patches {
            let (rest, link) = split_link(d);
            if !rest.is_empty() {
                note.set_char_style(self.field, r.clone(), rest);
            }
            if let Some(l) = link {
                note.set_char_style(self.field, r, CharStylePatch { link: Some(l), ..Default::default() });
            }
        }
        self.refresh(note);
    }

    /// Entrée (`shift` : Maj+Entrée, prolonge une citation ou un bloc de code).
    pub fn insert_paragraph(&mut self, note: &mut Note, shift: bool, now: i64) {
        self.preedit = None;
        if self.slash.is_some() && self.apply_slash_selection(note, now) {
            return;
        }
        let range = self.selection.range();
        let pi = self.snapshot.para_index_at(range.start);
        let p = self.snapshot.paragraphs[pi].clone();
        // « ```langage » + Entrée → bloc de code.
        if self.markdown_shortcuts && range.is_empty() && p.style.list != ListKind::CodeBlock && p.text.starts_with("```") && range.start == p.end() {
            let lang = p.text.trim_start_matches('`').trim().to_owned();
            if lang.chars().all(|c| c.is_alphanumeric() || "+#-_.".contains(c)) {
                self.begin_edit(note, None, now);
                note.delete_text(self.field, p.start..p.end());
                let language = normalize_language(&lang).or_else(|| self.last_code_language.clone());
                self.refresh(note);
                self.set_para_style_at(note, p.start..p.start, ParagraphStylePatch {
                    list: Some(ListKind::CodeBlock),
                    code_language: Some(language.clone()),
                    ..Default::default()
                });
                if language.is_some() {
                    self.last_code_language = language;
                }
                self.selection = Selection::caret(p.start);
                self.end_edit(note, None, now);
                return;
            }
        }
        let empty = p.char_len == 0 && range.is_empty();
        // Élément de liste vide : désindenter, puis sortir de la liste.
        if empty && p.is_list() {
            self.begin_edit(note, None, now);
            let patch = if p.style.indent > 0 {
                ParagraphStylePatch { indent: Some(p.style.indent - 1), ..Default::default() }
            } else {
                ParagraphStylePatch { list: Some(ListKind::None), checked: Some(false), ..Default::default() }
            };
            self.set_para_style_at(note, p.start..p.start, patch);
            self.end_edit(note, None, now);
            return;
        }
        // Ligne vide en fin de bloc de code : sortir du bloc.
        if empty && p.style.list == ListKind::CodeBlock && !shift {
            let last = self.snapshot.paragraphs.get(pi + 1).is_none_or(|q| q.style.list != ListKind::CodeBlock);
            let prev_empty = pi > 0 && self.snapshot.paragraphs[pi - 1].char_len == 0;
            if last && prev_empty {
                self.begin_edit(note, None, now);
                // Retire la ligne vide précédente et convertit la courante.
                note.delete_text(self.field, p.start - 1..p.start);
                self.refresh(note);
                let at = p.start - 1;
                self.set_para_style_at(note, at..at, ParagraphStylePatch { list: Some(ListKind::None), code_language: Some(None), ..Default::default() });
                self.selection = Selection::caret(at);
                self.end_edit(note, None, now);
                return;
            }
        }
        // Citation vide + Entrée : sortir de la citation.
        if empty && p.style.list == ListKind::BlockQuote && !shift {
            self.begin_edit(note, None, now);
            self.set_para_style_at(note, p.start..p.start, ParagraphStylePatch { list: Some(ListKind::None), ..Default::default() });
            self.end_edit(note, None, now);
            return;
        }
        self.begin_edit(note, None, now);
        let typing = self.typing_style(range.start);
        if !range.is_empty() {
            note.delete_text(self.field, range.clone());
        }
        let pos = range.start;
        note.insert_text(self.field, pos, "\n");
        self.selection = Selection::caret(pos + 1);
        self.refresh(note);
        // Le nouveau paragraphe hérite du style ; une citation se termine (sauf Maj+Entrée).
        if p.style.list == ListKind::BlockQuote && !shift {
            self.set_para_style_at(note, pos + 1..pos + 1, ParagraphStylePatch { list: Some(ListKind::None), ..Default::default() });
        }
        // Après un titre (en fin de paragraphe), on revient au corps de texte.
        let at_end = pos == p.end();
        if at_end && typing.bold && TextPreset::from_size(typing.font_size.unwrap_or(0.0)).is_some_and(|t| t.bold()) {
            self.pending_style = Some(CharStylePatch { font_size: Some(None), bold: Some(false), ..Default::default() });
        } else if !at_end {
            self.pending_style = None;
        } else {
            let mut want = typing.clone();
            want.link = None;
            let base = CharStyle::default();
            let d = style_diff(&base, &want);
            self.pending_style = (!d.is_empty()).then_some(d);
        }
        let keep = self.pending_style.take();
        self.end_edit(note, None, now);
        self.pending_style = keep;
    }

    /// Supprime vers l'arrière (Retour arrière).
    pub fn delete_backward(&mut self, note: &mut Note, unit: DeleteUnit, layout: Option<&FieldLayout>, now: i64) {
        self.preedit = None;
        let range = self.selection.range();
        if !range.is_empty() {
            self.delete_range(note, range, now);
            return;
        }
        let pos = range.start;
        let pi = self.snapshot.para_index_at(pos);
        let p = self.snapshot.paragraphs[pi].clone();
        if pos == p.start && unit == DeleteUnit::Char {
            // En début de paragraphe décoré : retirer la décoration d'abord.
            let patch = if p.is_list() && p.style.indent > 0 {
                Some(ParagraphStylePatch { indent: Some(p.style.indent - 1), ..Default::default() })
            } else if p.style.list != ListKind::None {
                Some(ParagraphStylePatch { list: Some(ListKind::None), checked: Some(false), code_language: Some(None), ..Default::default() })
            } else if p.style.indent > 0 {
                Some(ParagraphStylePatch { indent: Some(p.style.indent - 1), ..Default::default() })
            } else {
                None
            };
            if let Some(patch) = patch {
                self.begin_edit(note, None, now);
                self.set_para_style_at(note, pos..pos, patch);
                self.end_edit(note, None, now);
                return;
            }
            if pos == 0 {
                return;
            }
        }
        let start = match unit {
            DeleteUnit::Char => self.prev_grapheme(pos),
            DeleteUnit::Word => self.prev_word(pos),
            DeleteUnit::Line => {
                let s = layout.map_or(p.start, |l| l.line_start(CaretPos::new(pos)).pos);
                if s == pos {
                    pos.saturating_sub(1)
                } else {
                    s
                }
            }
        };
        if start < pos {
            self.begin_edit(note, Some(EditKind::Deleting), now);
            self.local_delete(note, start..pos);
            self.selection = Selection::caret(start);
            self.end_edit(note, Some(EditKind::Deleting), now);
            self.update_menus();
        }
    }

    /// Supprime vers l'avant (Suppr).
    pub fn delete_forward(&mut self, note: &mut Note, unit: DeleteUnit, layout: Option<&FieldLayout>, now: i64) {
        self.preedit = None;
        let range = self.selection.range();
        if !range.is_empty() {
            self.delete_range(note, range, now);
            return;
        }
        let pos = range.start;
        let end = match unit {
            DeleteUnit::Char => self.next_grapheme(pos),
            DeleteUnit::Word => self.next_word(pos),
            DeleteUnit::Line => {
                let e = layout.map_or(self.snapshot.para_at(pos).end(), |l| l.line_end(CaretPos::new(pos)).pos);
                if e == pos {
                    (pos + 1).min(self.snapshot.len)
                } else {
                    e
                }
            }
        };
        if end > pos {
            self.begin_edit(note, Some(EditKind::Deleting), now);
            self.local_delete(note, pos..end);
            self.selection = Selection::caret(pos);
            self.end_edit(note, Some(EditKind::Deleting), now);
        }
    }

    /// Supprime une plage (étape d'annulation propre).
    pub fn delete_range(&mut self, note: &mut Note, range: Range<usize>, now: i64) {
        if range.is_empty() {
            return;
        }
        self.begin_edit(note, None, now);
        let want = self.typing_style(range.start);
        self.local_delete(note, range.clone());
        self.selection = Selection::caret(range.start);
        self.end_edit(note, None, now);
        let base = self.typing_style(range.start);
        let d = style_diff(&base, &want);
        self.pending_style = (!d.is_empty()).then_some(d);
        self.update_menus();
    }

    /// Remplace une plage par un texte (recherche / remplacement, correction orthographique).
    pub fn replace_range(&mut self, note: &mut Note, range: Range<usize>, text: &str, now: i64) {
        self.begin_edit(note, None, now);
        let want = self.snapshot.typing_style_at((range.start + 1).min(range.end.max(range.start + 1)).min(self.snapshot.len));
        if !range.is_empty() {
            note.delete_text(self.field, range.clone());
        }
        let n = text.chars().count();
        if n > 0 {
            note.insert_text(self.field, range.start, text);
        }
        self.selection = Selection::caret(range.start + n);
        self.refresh(note);
        self.fix_style(note, range.start..range.start + n, &want);
        self.end_edit(note, None, now);
    }

    // --------------------------------------------------------------- IME

    /// Met à jour la composition IME (texte provisoire non écrit dans le modèle). La sélection
    /// est d'abord supprimée.
    pub fn set_preedit(&mut self, note: &mut Note, text: &str, cursor: Option<Range<usize>>, now: i64) {
        if !self.selection.is_collapsed() {
            let r = self.selection.range();
            self.delete_range(note, r, now);
        }
        if text.is_empty() {
            self.preedit = None;
            return;
        }
        self.preedit = Some(Preedit { at: self.selection.focus, text: text.to_owned(), cursor });
    }

    /// Valide la composition : `text` est inséré (une seule op).
    pub fn commit_preedit(&mut self, note: &mut Note, text: &str, now: i64) {
        self.preedit = None;
        self.insert_text(note, text, now);
    }

    /// Abandonne la composition.
    pub fn cancel_preedit(&mut self) {
        self.preedit = None;
    }

    /// Rectangle du curseur pendant la composition (fenêtre de candidats).
    pub fn ime_cursor_area(&self, layout: &FieldLayout) -> nb_model::values::Rect {
        layout.caret_rect(self.selection.caret_pos(), 1.0)
    }

    // ----------------------------------------------------- déplacements

    fn prev_grapheme(&self, pos: usize) -> usize {
        if pos == 0 {
            return 0;
        }
        let p = self.snapshot.para_at(pos);
        if pos == p.start {
            return pos - 1;
        }
        let rel = pos - p.start;
        let b = p.byte_of(rel);
        let prev = p.text[..b].grapheme_indices(true).next_back().map_or(0, |(i, _)| i);
        p.start + p.char_of(prev)
    }

    fn next_grapheme(&self, pos: usize) -> usize {
        let p = self.snapshot.para_at(pos);
        if pos >= p.end() {
            return (pos + 1).min(self.snapshot.len);
        }
        let b = p.byte_of(pos - p.start);
        let g = p.text[b..].graphemes(true).next().map_or(0, str::len);
        p.start + p.char_of(b + g)
    }

    fn prev_word(&self, pos: usize) -> usize {
        let p = self.snapshot.para_at(pos);
        if pos == p.start {
            return pos.saturating_sub(1);
        }
        let b = p.byte_of(pos - p.start);
        let mut target = 0;
        for (i, w) in p.text[..b].split_word_bound_indices().rev() {
            if w.chars().any(|c| c.is_alphanumeric()) {
                target = i;
                break;
            }
        }
        p.start + p.char_of(target)
    }

    fn next_word(&self, pos: usize) -> usize {
        let p = self.snapshot.para_at(pos);
        if pos >= p.end() {
            return (pos + 1).min(self.snapshot.len);
        }
        let b = p.byte_of(pos - p.start);
        let mut target = p.text.len();
        for (i, w) in p.text[b..].split_word_bound_indices() {
            if w.chars().any(|c| c.is_alphanumeric()) {
                target = b + i + w.len();
                break;
            }
        }
        p.start + p.char_of(target)
    }

    /// Plage du mot autour de `pos` (espace et ponctuation : le segment lui-même).
    pub fn word_range_at(&self, pos: usize) -> Range<usize> {
        let p = self.snapshot.para_at(pos);
        if p.char_len == 0 {
            return pos..pos;
        }
        let rel_b = p.byte_of((pos - p.start).min(p.char_len));
        let mut found = None;
        for (i, w) in p.text.split_word_bound_indices() {
            let end = i + w.len();
            if rel_b >= i && rel_b < end {
                found = Some((i, end));
                break;
            }
            if rel_b == end && end == p.text.len() {
                found = Some((i, end));
            }
        }
        let (a, b) = found.unwrap_or((rel_b, rel_b));
        p.start + p.char_of(a)..p.start + p.char_of(b)
    }

    /// Plage du paragraphe autour de `pos` (saut de ligne exclu).
    pub fn paragraph_range_at(&self, pos: usize) -> Range<usize> {
        let p = self.snapshot.para_at(pos);
        p.start..p.end()
    }

    /// Déplace le curseur (ou étend la sélection si `extend`).
    pub fn move_caret(&mut self, note: &Note, layout: Option<&FieldLayout>, m: Movement, extend: bool) {
        self.preedit = None;
        let sel = self.selection;
        let caret = sel.caret_pos();
        // Sans extension, gauche/droite referment d'abord une sélection.
        if !extend && !sel.is_collapsed() && matches!(m, Movement::Left | Movement::Right) {
            let r = sel.range();
            let rtl = layout.is_some_and(|l| l.paragraphs.get(l.para_index(sel.focus)).is_some_and(|p| p.shaped.rtl));
            let pos = if (m == Movement::Left) != rtl { r.start } else { r.end };
            self.selection = Selection::caret(pos);
            self.after_move(note);
            return;
        }
        let mut keep_goal = false;
        let new = match m {
            Movement::Left | Movement::Right => match layout {
                Some(l) => l.move_visual(caret, m == Movement::Right),
                None => CaretPos::new(if m == Movement::Right { self.next_grapheme(sel.focus) } else { self.prev_grapheme(sel.focus) }),
            },
            Movement::WordBackward => CaretPos::new(self.prev_word(sel.focus)),
            Movement::WordForward => CaretPos::new(self.next_word(sel.focus)),
            Movement::Up | Movement::Down | Movement::PageUp(_) | Movement::PageDown(_) => {
                let delta: isize = match m {
                    Movement::Up => -1,
                    Movement::Down => 1,
                    Movement::PageUp(n) => -(n.max(1) as isize),
                    Movement::PageDown(n) => n.max(1) as isize,
                    _ => 0,
                };
                keep_goal = true;
                match layout {
                    Some(l) => {
                        let gx = *self.goal_x.get_or_insert_with(|| l.caret_x(caret));
                        l.move_vertical(caret, gx, delta)
                    }
                    None => {
                        // Sans géométrie : paragraphe précédent / suivant.
                        let pi = self.snapshot.para_index_at(sel.focus) as isize + delta.signum();
                        if pi < 0 {
                            CaretPos::new(0)
                        } else if pi as usize >= self.snapshot.paragraphs.len() {
                            CaretPos::new(self.snapshot.len)
                        } else {
                            let p = &self.snapshot.paragraphs[pi as usize];
                            let col = sel.focus - self.snapshot.para_at(sel.focus).start;
                            CaretPos::new(p.start + col.min(p.char_len))
                        }
                    }
                }
            }
            Movement::LineStart => match layout {
                Some(l) => l.line_start(caret),
                None => CaretPos::new(self.snapshot.para_at(sel.focus).start),
            },
            Movement::LineEnd => match layout {
                Some(l) => l.line_end(caret),
                None => CaretPos::new(self.snapshot.para_at(sel.focus).end()),
            },
            Movement::ParagraphStart => {
                let p = self.snapshot.para_at(sel.focus);
                CaretPos::new(if sel.focus == p.start && p.start > 0 { self.snapshot.para_at(p.start - 1).start } else { p.start })
            }
            Movement::ParagraphEnd => {
                let p = self.snapshot.para_at(sel.focus);
                CaretPos::new(if sel.focus == p.end() && p.end() < self.snapshot.len {
                    self.snapshot.para_at(p.end() + 1).end()
                } else {
                    p.end()
                })
            }
            Movement::DocStart => CaretPos::new(0),
            Movement::DocEnd => CaretPos::new(self.snapshot.len),
        };
        let goal = self.goal_x;
        self.selection = if extend {
            Selection { anchor: sel.anchor, focus: new.pos, affinity: new.affinity }
        } else {
            Selection { anchor: new.pos, focus: new.pos, affinity: new.affinity }
        };
        self.after_move(note);
        if keep_goal {
            self.goal_x = goal;
        }
    }

    fn after_move(&mut self, note: &Note) {
        self.pending_style = None;
        self.goal_x = None;
        self.group = None;
        self.save_anchors(note);
        self.update_menus();
    }

    // ------------------------------------------------------- pointeur

    /// Appui du pointeur (souris, doigt, stylet) : `clicks` = 1, 2 (mot) ou 3 (paragraphe).
    /// Renvoie une demande si une case a été basculée ou un lien ouvert (⌘/Ctrl + clic).
    pub fn pointer_down(&mut self, note: &mut Note, layout: &FieldLayout, pt: Point, clicks: u8, mods: Modifiers, now: i64) -> Option<UiRequest> {
        self.preedit = None;
        if let Some(pi) = layout.checkbox_at(pt) {
            self.toggle_checkbox(note, pi, now);
            return Some(UiRequest::CheckboxToggled(pi));
        }
        let primary = match self.platform {
            KeyPlatform::Apple => mods.meta,
            KeyPlatform::Other => mods.ctrl,
        };
        if primary {
            if let Some(url) = layout.link_at(pt) {
                return Some(UiRequest::OpenLink(url));
            }
        }
        let hit = layout.hit(pt);
        self.granularity = match clicks {
            0 | 1 => Granularity::Char,
            2 => Granularity::Word,
            _ => Granularity::Paragraph,
        };
        if mods.shift && clicks <= 1 {
            self.selection.focus = hit.pos;
            self.selection.affinity = hit.affinity;
            self.drag_origin = Some(self.selection.anchor..self.selection.anchor);
        } else {
            let r = self.granular_range(hit.pos);
            self.selection = Selection { anchor: r.start, focus: r.end, affinity: hit.affinity };
            self.drag_origin = Some(r);
        }
        self.after_move(note);
        None
    }

    fn granular_range(&self, pos: usize) -> Range<usize> {
        match self.granularity {
            Granularity::Char | Granularity::Line => pos..pos,
            Granularity::Word => self.word_range_at(pos),
            Granularity::Paragraph => self.paragraph_range_at(pos),
        }
    }

    /// Glisser du pointeur : étend la sélection à la granularité du geste.
    pub fn pointer_drag(&mut self, note: &Note, layout: &FieldLayout, pt: Point) {
        let hit = layout.hit(pt);
        let origin = self.drag_origin.clone().unwrap_or(self.selection.anchor..self.selection.anchor);
        let target = match self.granularity {
            Granularity::Line => layout.line_range(hit),
            _ => self.granular_range(hit.pos),
        };
        if target.start < origin.start {
            self.selection = Selection { anchor: origin.end, focus: target.start, affinity: Affinity::Downstream };
        } else {
            self.selection = Selection { anchor: origin.start, focus: target.end.max(hit.pos), affinity: hit.affinity };
        }
        self.save_anchors(note);
        self.update_menus();
    }

    /// Fin du geste.
    pub fn pointer_up(&mut self) {
        self.drag_origin = None;
    }

    /// Sélectionne la ligne visuelle sous le point.
    pub fn select_line_at(&mut self, note: &Note, layout: &FieldLayout, pt: Point) {
        let r = layout.line_range(layout.hit(pt));
        self.granularity = Granularity::Line;
        self.drag_origin = Some(r.clone());
        self.set_selection(note, r.start, r.end);
    }

    /// Déplace une poignée de sélection tactile (`focus` = poignée de fin).
    pub fn drag_handle(&mut self, note: &Note, layout: &FieldLayout, focus_handle: bool, pt: Point) {
        let hit = layout.hit(pt).pos;
        let r = self.selection.range();
        let (a, f) = if focus_handle { (r.start, hit.max(r.start + 1).min(self.snapshot.len)) } else { (r.end, hit.min(r.end.saturating_sub(1))) };
        self.selection = Selection { anchor: a, focus: f, affinity: Affinity::Downstream };
        self.save_anchors(note);
    }

    // ------------------------------------------------------ mise en forme

    /// Attributs effectifs de la sélection (ou du style de saisie si elle est vide).
    pub fn attributes(&self) -> SelectionAttributes {
        let r = self.selection.range();
        let mut styles: Vec<CharStyle> = Vec::new();
        if r.is_empty() {
            styles.push(self.typing_style(r.start));
        } else {
            for pi in self.snapshot.para_range(r.clone()) {
                let p = &self.snapshot.paragraphs[pi];
                for run in &p.runs {
                    let a = (p.start + run.range.start).max(r.start);
                    let b = (p.start + run.range.end).min(r.end);
                    if a < b {
                        styles.push(run.style.clone());
                    }
                }
            }
            if styles.is_empty() {
                styles.push(self.typing_style(r.start));
            }
        }
        fn uni<T: PartialEq + Clone>(v: &[CharStyle], f: impl Fn(&CharStyle) -> T) -> Option<T> {
            let first = f(&v[0]);
            v.iter().all(|s| f(s) == first).then_some(first)
        }
        let paras: Vec<&ParagraphStyle> = self.snapshot.para_range(r.clone()).map(|i| &self.snapshot.paragraphs[i].style).collect();
        let list = paras.iter().all(|p| p.list == paras[0].list).then_some(paras[0].list);
        let size = uni(&styles, |s| s.font_size);
        SelectionAttributes {
            bold: uni(&styles, |s| s.bold),
            italic: uni(&styles, |s| s.italic),
            underline: uni(&styles, |s| s.underline),
            strikethrough: uni(&styles, |s| s.strikethrough),
            superscript: uni(&styles, |s| s.superscript),
            subscript: uni(&styles, |s| s.subscript),
            code: uni(&styles, |s| s.code),
            font_family: uni(&styles, |s| s.font_family.clone()),
            font_size: size,
            color: uni(&styles, |s| s.color),
            highlight: uni(&styles, |s| s.highlight),
            link: uni(&styles, |s| s.link.clone()),
            paragraph: paras[0].clone(),
            list,
            preset: size.and_then(|s| TextPreset::from_size(s.unwrap_or(crate::style::DEFAULT_FONT_SIZE))),
        }
    }

    /// Applique des attributs de caractère à la sélection (ou au style de saisie si vide).
    pub fn set_char_style(&mut self, note: &mut Note, patch: CharStylePatch, now: i64) {
        let r = self.selection.range();
        if r.is_empty() {
            let mut p = self.pending_style.take().unwrap_or_default();
            merge_patch(&mut p, &patch);
            self.pending_style = Some(p);
            return;
        }
        self.begin_edit(note, None, now);
        let (rest, link) = split_link(patch);
        if !rest.is_empty() {
            note.set_char_style(self.field, r.clone(), rest);
        }
        if let Some(l) = link {
            note.set_char_style(self.field, r, CharStylePatch { link: Some(l), ..Default::default() });
        }
        self.end_edit(note, None, now);
    }

    /// Bascule un attribut (⌘B, ⌘I…). Exposant et indice s'excluent.
    pub fn toggle(&mut self, note: &mut Note, attr: CharAttr, now: i64) {
        let a = self.attributes();
        let on = !match attr {
            CharAttr::Bold => a.bold,
            CharAttr::Italic => a.italic,
            CharAttr::Underline => a.underline,
            CharAttr::Strikethrough => a.strikethrough,
            CharAttr::Superscript => a.superscript,
            CharAttr::Subscript => a.subscript,
            CharAttr::Code => a.code,
        }
        .unwrap_or(false);
        let mut p = CharStylePatch::default();
        match attr {
            CharAttr::Bold => p.bold = Some(on),
            CharAttr::Italic => p.italic = Some(on),
            CharAttr::Underline => p.underline = Some(on),
            CharAttr::Strikethrough => p.strikethrough = Some(on),
            CharAttr::Superscript => {
                p.superscript = Some(on);
                if on {
                    p.subscript = Some(false);
                }
            }
            CharAttr::Subscript => {
                p.subscript = Some(on);
                if on {
                    p.superscript = Some(false);
                }
            }
            CharAttr::Code => p.code = Some(on),
        }
        self.set_char_style(note, p, now);
    }

    /// Applique un style prédéfini (taille + gras) aux paragraphes de la sélection.
    pub fn apply_preset(&mut self, note: &mut Note, preset: TextPreset, now: i64) {
        let size = if preset == TextPreset::Body { None } else { Some(preset.size()) };
        let patch = CharStylePatch { font_size: Some(size), bold: Some(preset.bold()), ..Default::default() };
        let r = self.selection.range();
        let paras = self.snapshot.para_range(r.clone());
        let start = self.snapshot.paragraphs[paras.start].start;
        let end = self.snapshot.paragraphs[paras.end - 1].end();
        if start < end {
            self.begin_edit(note, None, now);
            note.set_char_style(self.field, start..end, patch.clone());
            self.end_edit(note, None, now);
        }
        if r.is_empty() {
            let mut p = self.pending_style.take().unwrap_or_default();
            merge_patch(&mut p, &patch);
            self.pending_style = Some(p);
        }
    }

    fn set_para_style_at(&mut self, note: &mut Note, range: Range<usize>, patch: ParagraphStylePatch) {
        let r = if range.is_empty() { range.start..range.start + 1 } else { range };
        note.set_paragraph_style(self.field, r, patch);
        self.refresh(note);
    }

    /// Applique un style de paragraphe aux paragraphes de la sélection.
    pub fn set_paragraph_style(&mut self, note: &mut Note, patch: ParagraphStylePatch, now: i64) {
        self.begin_edit(note, None, now);
        let r = self.selection.range();
        self.set_para_style_at(note, r, patch);
        self.end_edit(note, None, now);
    }

    /// Bascule une décoration (liste, citation, code) : re-choisir la décoration active la
    /// retire.
    pub fn toggle_list(&mut self, note: &mut Note, kind: ListKind, now: i64) {
        let r = self.selection.range();
        let all = self.snapshot.para_range(r.clone()).all(|i| self.snapshot.paragraphs[i].style.list == kind);
        let mut patch = ParagraphStylePatch { list: Some(if all { ListKind::None } else { kind }), ..Default::default() };
        if kind == ListKind::CheckBox && !all {
            patch.checked = Some(false);
        }
        if kind == ListKind::CodeBlock && !all {
            patch.code_language = Some(self.last_code_language.clone());
        }
        self.set_paragraph_style(note, patch, now);
    }

    /// Change le langage du bloc de code sous le curseur (tout le bloc).
    pub fn set_code_language(&mut self, note: &mut Note, language: &str, now: i64) {
        let lang = normalize_language(language);
        let pi = self.snapshot.para_index_at(self.selection.focus);
        let mut a = pi;
        while a > 0 && self.snapshot.paragraphs[a - 1].style.list == ListKind::CodeBlock {
            a -= 1;
        }
        let mut b = pi;
        while b + 1 < self.snapshot.paragraphs.len() && self.snapshot.paragraphs[b + 1].style.list == ListKind::CodeBlock {
            b += 1;
        }
        let range = self.snapshot.paragraphs[a].start..self.snapshot.paragraphs[b].end().max(self.snapshot.paragraphs[a].start + 1);
        self.begin_edit(note, None, now);
        self.set_para_style_at(note, range, ParagraphStylePatch { code_language: Some(lang.clone()), ..Default::default() });
        self.end_edit(note, None, now);
        if lang.is_some() {
            self.last_code_language = lang;
        }
    }

    /// Texte d'un bloc de code (bouton Copier).
    pub fn code_block_text(&self, paragraphs: Range<usize>) -> String {
        self.snapshot.paragraphs[paragraphs].iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join("\n")
    }

    /// Indente (+1) ou désindente (−1) les paragraphes de la sélection.
    pub fn indent(&mut self, note: &mut Note, delta: i8, now: i64) {
        let r = self.selection.range();
        let paras: Vec<_> = self.snapshot.para_range(r).collect();
        self.begin_edit(note, None, now);
        for i in paras {
            let p = &self.snapshot.paragraphs[i];
            let lvl = (p.style.indent as i16 + delta as i16).clamp(0, MAX_INDENT as i16) as u8;
            if lvl != p.style.indent {
                let start = p.start;
                self.set_para_style_at(note, start..start, ParagraphStylePatch { indent: Some(lvl), ..Default::default() });
            }
        }
        self.end_edit(note, None, now);
    }

    /// Coche ou décoche la case du paragraphe `para`.
    pub fn toggle_checkbox(&mut self, note: &mut Note, para: usize, now: i64) {
        let Some(p) = self.snapshot.paragraphs.get(para) else { return };
        let (start, checked) = (p.start, p.style.checked);
        self.begin_edit(note, None, now);
        note.set_checkbox(self.field, start, !checked);
        self.end_edit(note, None, now);
    }

    /// Pose un lien sur la sélection ; avec une sélection vide, insère `text` lié.
    pub fn set_link(&mut self, note: &mut Note, url: &str, text: Option<&str>, now: i64) {
        let r = self.selection.range();
        self.begin_edit(note, None, now);
        let range = if r.is_empty() {
            let t = text.filter(|t| !t.is_empty()).unwrap_or(url);
            let want = self.typing_style(r.start);
            note.insert_text(self.field, r.start, t);
            let n = t.chars().count();
            self.refresh(note);
            self.fix_style(note, r.start..r.start + n, &CharStyle { link: None, ..want });
            r.start..r.start + n
        } else if let Some(t) = text.filter(|t| *t != self.snapshot.text_in(r.clone())) {
            note.delete_text(self.field, r.clone());
            note.insert_text(self.field, r.start, t);
            r.start..r.start + t.chars().count()
        } else {
            r
        };
        note.set_char_style(self.field, range.clone(), CharStylePatch { link: Some(Some(url.to_owned())), ..Default::default() });
        self.selection = Selection::caret(range.end);
        self.end_edit(note, None, now);
    }

    /// Plage du lien sous le curseur.
    pub fn link_range_at(&self, pos: usize) -> Option<(Range<usize>, String)> {
        let p = self.snapshot.para_at(pos);
        let rel = pos - p.start;
        let run = p.runs.iter().find(|r| r.style.link.is_some() && r.range.start <= rel && rel <= r.range.end)?;
        let url = run.style.link.clone()?;
        // Fusionne les suites voisines portant la même URL.
        let mut a = run.range.start;
        let mut b = run.range.end;
        for r in &p.runs {
            if r.style.link.as_deref() == Some(url.as_str()) {
                if r.range.end == a {
                    a = r.range.start;
                }
                if r.range.start == b {
                    b = r.range.end;
                }
            }
        }
        Some((p.start + a..p.start + b, url))
    }

    /// Retire le lien sous le curseur (ou sur la sélection).
    pub fn remove_link(&mut self, note: &mut Note, now: i64) {
        let r = self.selection.range();
        let range = if r.is_empty() { self.link_range_at(r.start).map(|x| x.0) } else { Some(r) };
        if let Some(range) = range.filter(|r| !r.is_empty()) {
            self.begin_edit(note, None, now);
            note.set_char_style(self.field, range, CharStylePatch { link: Some(None), underline: Some(false), ..Default::default() });
            self.end_edit(note, None, now);
        }
    }

    // ------------------------------------------------- raccourcis Markdown

    fn try_markdown_shortcut(&mut self, note: &mut Note, now: i64) {
        let pos = self.selection.focus;
        let p = self.snapshot.para_at(pos).clone();
        if p.style.list == ListKind::CodeBlock {
            return;
        }
        let rel = pos - p.start;
        let prefix: String = p.text.chars().take(rel).collect();
        enum Sc {
            Heading(u8),
            List(ListKind, bool),
            Code,
        }
        let sc = match prefix.as_str() {
            "# " => Sc::Heading(1),
            "## " => Sc::Heading(2),
            "### " => Sc::Heading(3),
            "- " | "* " | "• " => Sc::List(ListKind::Bullet, false),
            "[] " | "[ ] " => Sc::List(ListKind::CheckBox, false),
            "[x] " | "[X] " => Sc::List(ListKind::CheckBox, true),
            "> " => Sc::List(ListKind::BlockQuote, false),
            "``` " => Sc::Code,
            s if s.len() >= 3 && s.ends_with(". ") && s[..s.len() - 2].chars().all(|c| c.is_ascii_digit()) => {
                Sc::List(ListKind::Number, false)
            }
            _ => return,
        };
        // Le raccourci est une étape d'annulation à part : annuler rend « # ».
        self.close_undo_group(note);
        self.begin_edit(note, None, now);
        note.delete_text(self.field, p.start..pos);
        self.selection = Selection::caret(p.start);
        self.refresh(note);
        match sc {
            Sc::Heading(level) => {
                let preset = TextPreset::from_heading_level(level);
                let patch = CharStylePatch { font_size: Some(Some(preset.size())), bold: Some(true), ..Default::default() };
                let end = p.start + p.char_len - rel;
                if end > p.start {
                    note.set_char_style(self.field, p.start..end, patch.clone());
                }
                self.end_edit(note, None, now);
                self.pending_style = Some(patch);
                return;
            }
            Sc::List(kind, checked) => {
                let mut patch = ParagraphStylePatch { list: Some(kind), ..Default::default() };
                if kind == ListKind::CheckBox {
                    patch.checked = Some(false);
                }
                self.set_para_style_at(note, p.start..p.start, patch);
                // L'état coché vise ce seul paragraphe (`UpdateCheckbox`) : une nouvelle ligne
                // n'en hérite pas.
                if checked {
                    note.set_checkbox(self.field, p.start, true);
                }
            }
            Sc::Code => {
                let lang = self.last_code_language.clone();
                self.set_para_style_at(note, p.start..p.start, ParagraphStylePatch {
                    list: Some(ListKind::CodeBlock),
                    code_language: Some(lang),
                    ..Default::default()
                });
            }
        }
        self.end_edit(note, None, now);
    }

    // --------------------------------------------------------- menus

    fn maybe_open_slash(&mut self, slash_pos: usize) {
        let p = self.snapshot.para_at(slash_pos);
        if p.style.list == ListKind::CodeBlock {
            return;
        }
        let rel = slash_pos - p.start;
        let before = if rel == 0 { None } else { p.text.chars().nth(rel - 1) };
        if before.is_none_or(char::is_whitespace) {
            self.slash = Some(SlashMenu::new(slash_pos));
        }
    }

    fn maybe_open_emoji(&mut self, colon_pos: usize) {
        let p = self.snapshot.para_at(colon_pos);
        if p.style.list == ListKind::CodeBlock {
            return;
        }
        let rel = colon_pos - p.start;
        let before = if rel == 0 { None } else { p.text.chars().nth(rel - 1) };
        if before.is_none_or(char::is_whitespace) {
            self.emoji = Some(EmojiMenu::new(colon_pos));
        }
    }

    /// Met à jour les menus « / » et « : » selon le texte entre le déclencheur et le curseur.
    fn update_menus(&mut self) {
        let focus = self.selection.focus;
        let collapsed = self.selection.is_collapsed();
        if let Some(m) = &mut self.slash {
            let ok = collapsed && focus > m.trigger && self.snapshot.char_at(m.trigger) == Some('/') && {
                let q = self.snapshot.text_in(m.trigger + 1..focus);
                !q.contains('\n') && m.set_query(&q)
            };
            if !ok {
                self.slash = None;
            }
        }
        if let Some(m) = &mut self.emoji {
            let ok = collapsed && focus > m.trigger && self.snapshot.char_at(m.trigger) == Some(':') && {
                let q = self.snapshot.text_in(m.trigger + 1..focus);
                !q.contains(char::is_whitespace) && m.set_query(&q)
            };
            if !ok {
                self.emoji = None;
            }
        }
    }

    /// Applique la commande choisie du menu « / » (Entrée) ; renvoie vrai si elle a été
    /// appliquée.
    pub fn apply_slash_selection(&mut self, note: &mut Note, now: i64) -> bool {
        let Some(m) = self.slash.take() else { return false };
        let Some(cmd) = m.selected() else { return false };
        self.apply_slash_command(note, m.trigger, cmd, now);
        true
    }

    /// Applique une commande du menu « / » : supprime « /requête » puis met en forme.
    pub fn apply_slash_command(&mut self, note: &mut Note, trigger: usize, cmd: SlashCommand, now: i64) -> Option<UiRequest> {
        self.slash = None;
        self.close_undo_group(note);
        self.begin_edit(note, None, now);
        let end = self.selection.focus.max(trigger + 1).min(self.snapshot.len);
        note.delete_text(self.field, trigger..end);
        self.selection = Selection::caret(trigger);
        self.refresh(note);
        let mut req = None;
        match cmd {
            SlashCommand::Heading1 | SlashCommand::Heading2 | SlashCommand::Heading3 => {
                let preset = match cmd {
                    SlashCommand::Heading1 => TextPreset::Heading1,
                    SlashCommand::Heading2 => TextPreset::Heading2,
                    _ => TextPreset::Heading3,
                };
                let p = self.snapshot.para_at(trigger).clone();
                let patch = CharStylePatch { font_size: Some(Some(preset.size())), bold: Some(true), ..Default::default() };
                if p.char_len > 0 {
                    note.set_char_style(self.field, p.start..p.end(), patch.clone());
                }
                self.end_edit(note, None, now);
                self.pending_style = Some(patch);
                return None;
            }
            SlashCommand::Check => self.set_para_style_at(note, trigger..trigger, ParagraphStylePatch { list: Some(ListKind::CheckBox), checked: Some(false), ..Default::default() }),
            SlashCommand::Bullet => self.set_para_style_at(note, trigger..trigger, ParagraphStylePatch { list: Some(ListKind::Bullet), ..Default::default() }),
            SlashCommand::Number => self.set_para_style_at(note, trigger..trigger, ParagraphStylePatch { list: Some(ListKind::Number), ..Default::default() }),
            SlashCommand::BlockQuote => self.set_para_style_at(note, trigger..trigger, ParagraphStylePatch { list: Some(ListKind::BlockQuote), ..Default::default() }),
            SlashCommand::CodeBlock => {
                let lang = self.last_code_language.clone();
                self.set_para_style_at(note, trigger..trigger, ParagraphStylePatch { list: Some(ListKind::CodeBlock), code_language: Some(lang), ..Default::default() })
            }
            SlashCommand::Emoji => req = Some(UiRequest::EmojiPicker),
        }
        self.end_edit(note, None, now);
        req
    }

    /// Valide l'émoji choisi du menu « : ».
    pub fn apply_emoji_selection(&mut self, note: &mut Note, now: i64) -> bool {
        let Some(m) = self.emoji.take() else { return false };
        let Some(e) = m.selected() else { return false };
        let end = self.selection.focus;
        self.close_undo_group(note);
        self.replace_range(note, m.trigger..end, e.emoji, now);
        true
    }

    // ---------------------------------------------------- presse-papiers

    /// Copie la sélection (texte brut, HTML, Markdown, format riche Dowze Note).
    pub fn copy(&self) -> ClipboardData {
        let frag = RichFragment::from_snapshot(&self.snapshot, self.selection.range());
        ClipboardData::from_fragment(&frag)
    }

    /// Coupe la sélection.
    pub fn cut(&mut self, note: &mut Note, now: i64) -> ClipboardData {
        let data = self.copy();
        let r = self.selection.range();
        self.delete_range(note, r, now);
        data
    }

    /// Colle : format riche, sinon HTML, sinon texte brut ; `MatchStyle` ne garde que le texte.
    pub fn paste(&mut self, note: &mut Note, data: &ClipboardData, mode: PasteMode, now: i64) {
        let frag = match mode {
            PasteMode::MatchStyle => None,
            PasteMode::Rich => data.to_fragment(),
        };
        let Some(frag) = frag.filter(|f| {
            f.paragraphs.len() > 1
                || f.paragraphs.iter().any(|p| p.style != ParagraphStyle::default() || p.runs.iter().any(|r| r.style != CharStyle::default()))
        }) else {
            let text = data.plain.clone();
            self.close_undo_group(note);
            self.insert_text(note, &text, now);
            self.close_undo_group(note);
            return;
        };
        self.paste_fragment(note, &frag, now);
    }

    /// Insère un fragment riche à la place de la sélection.
    pub fn paste_fragment(&mut self, note: &mut Note, frag: &RichFragment, now: i64) {
        if frag.paragraphs.is_empty() {
            return;
        }
        self.preedit = None;
        self.close_undo_group(note);
        self.begin_edit(note, None, now);
        let r = self.selection.range();
        if !r.is_empty() {
            note.delete_text(self.field, r.clone());
        }
        let pos = r.start;
        let text = frag.plain_text();
        let n = text.chars().count();
        if n > 0 {
            note.insert_text(self.field, pos, &text);
        }
        clipboard::apply_fragment_styles(self.field, note, pos, frag);
        // Paragraphes collés (sauf le premier, fusionné dans le paragraphe courant).
        let mut at = pos;
        for (k, fp) in frag.paragraphs.iter().enumerate() {
            let len = fp.char_len();
            if k > 0 {
                let mut full: ParagraphStylePatch = fp.style.clone().into();
                full.checked = Some(false);
                note.set_paragraph_style(self.field, at..at + 1, full);
                if fp.style.checked {
                    note.set_checkbox(self.field, at, true);
                }
            }
            at += len + 1;
        }
        self.selection = Selection::caret(pos + n);
        self.end_edit(note, None, now);
    }

    // ----------------------------------------------------- annulation

    /// Annule (étape groupée) et place le curseur sur la modification.
    pub fn undo(&mut self, note: &mut Note) -> bool {
        self.history(note, true)
    }

    /// Rétablit.
    pub fn redo(&mut self, note: &mut Note) -> bool {
        self.history(note, false)
    }

    fn history(&mut self, note: &mut Note, undo: bool) -> bool {
        self.preedit = None;
        self.slash = None;
        self.emoji = None;
        note.undo_manager().end_group();
        self.group = None;
        let before = self.snapshot.plain_text();
        let ids = if undo { note.undo() } else { note.redo() };
        self.refresh(note);
        let after = self.snapshot.plain_text();
        if before != after {
            // Curseur à la fin de la zone modifiée.
            let a: Vec<char> = before.chars().collect();
            let b: Vec<char> = after.chars().collect();
            let pre = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
            let suf = a[pre..].iter().rev().zip(b[pre..].iter().rev()).take_while(|(x, y)| x == y).count();
            let end = b.len() - suf;
            self.selection = if end > pre { Selection { anchor: pre, focus: end, affinity: Affinity::Downstream } } else { Selection::caret(pre) };
            self.save_anchors(note);
        }
        self.pending_style = None;
        !ids.is_empty()
    }

    // --------------------------------------------------------- clavier

    fn primary(&self, m: Modifiers) -> bool {
        match self.platform {
            KeyPlatform::Apple => m.meta,
            KeyPlatform::Other => m.ctrl,
        }
    }

    /// Traite une touche : déplacements, suppressions, raccourcis de mise en forme, menus.
    pub fn handle_key(&mut self, note: &mut Note, layout: Option<&FieldLayout>, ev: &KeyEvent, now: i64) -> KeyOutcome {
        let m = ev.mods;
        let primary = self.primary(m);
        let word_mod = match self.platform {
            KeyPlatform::Apple => m.alt,
            KeyPlatform::Other => m.ctrl,
        };
        let mut out = KeyOutcome { handled: true, changed: false, request: None };
        let before = note.state().text(self.field).map_or(0, |t| t.chars.slot_count() + t.marks.len());

        // Menus ouverts : flèches, Entrée, Échap.
        if self.slash.is_some() || self.emoji.is_some() {
            match ev.key {
                Key::Up | Key::Down => {
                    let down = ev.key == Key::Down;
                    if let Some(s) = &mut self.slash {
                        s.move_selection(down);
                    } else if let Some(e) = &mut self.emoji {
                        e.move_selection(down);
                    }
                    return out;
                }
                Key::Enter | Key::Tab if !m.shift => {
                    let applied = if self.slash.is_some() {
                        let trig = self.slash.as_ref().map(|s| (s.trigger, s.selected()));
                        match trig {
                            Some((t, Some(cmd))) => {
                                out.request = self.apply_slash_command(note, t, cmd, now);
                                true
                            }
                            _ => false,
                        }
                    } else {
                        self.apply_emoji_selection(note, now)
                    };
                    if applied {
                        out.changed = true;
                        return out;
                    }
                }
                Key::Escape => {
                    self.slash = None;
                    self.emoji = None;
                    return out;
                }
                _ => {}
            }
        }

        match (&ev.key, primary) {
            (Key::Char(c), true) => {
                let c = c.to_ascii_lowercase();
                match (c, m.shift) {
                    ('b', false) => self.toggle(note, CharAttr::Bold, now),
                    ('i', false) => self.toggle(note, CharAttr::Italic, now),
                    ('u', false) => self.toggle(note, CharAttr::Underline, now),
                    ('x', true) => self.toggle(note, CharAttr::Strikethrough, now),
                    ('.', false) => self.toggle(note, CharAttr::Superscript, now),
                    (',', false) => self.toggle(note, CharAttr::Subscript, now),
                    ('e', false) => self.toggle(note, CharAttr::Code, now),
                    ('c', true) => self.toggle_list(note, ListKind::CodeBlock, now),
                    ('k', false) => {
                        let link = self.link_range_at(self.selection.focus);
                        if self.selection.is_collapsed() {
                            if let Some((r, _)) = &link {
                                self.selection = Selection { anchor: r.start, focus: r.end, affinity: Affinity::Downstream };
                            }
                        }
                        out.request = Some(UiRequest::EditLink { url: link.map(|l| l.1), text: self.selected_text() });
                    }
                    ('a', false) => self.select_all(note),
                    ('z', false) => {
                        self.undo(note);
                    }
                    ('z', true) | ('y', false) => {
                        self.redo(note);
                    }
                    ('c', false) => out.request = Some(UiRequest::Copy(self.copy())),
                    ('x', false) => out.request = Some(UiRequest::Cut(self.cut(note, now))),
                    ('v', false) => out.request = Some(UiRequest::Paste(PasteMode::Rich)),
                    ('v', true) => out.request = Some(UiRequest::Paste(PasteMode::MatchStyle)),
                    ('f', false) => out.request = Some(UiRequest::Find),
                    _ => out.handled = false,
                }
            }
            (Key::Char(c), false) => {
                if m.ctrl && self.platform == KeyPlatform::Apple {
                    out.handled = false;
                } else {
                    let mut buf = [0u8; 4];
                    self.insert_text(note, c.encode_utf8(&mut buf), now);
                }
            }
            (Key::Enter, _) => self.insert_paragraph(note, m.shift, now),
            (Key::Tab, _) => {
                let p = self.snapshot.para_at(self.selection.focus).clone();
                if p.style.list == ListKind::CodeBlock {
                    if m.shift {
                        let rel = self.selection.focus - p.start;
                        let lead = p.text.chars().take_while(|c| *c == ' ').count().min(CODE_TAB.len());
                        if lead > 0 {
                            self.delete_range(note, p.start..p.start + lead, now);
                            self.selection = Selection::caret(p.start + rel.saturating_sub(lead));
                        }
                    } else {
                        self.insert_text(note, CODE_TAB, now);
                    }
                } else {
                    self.indent(note, if m.shift { -1 } else { 1 }, now);
                }
            }
            (Key::Backspace, _) => {
                let unit = if word_mod {
                    DeleteUnit::Word
                } else if primary && self.platform == KeyPlatform::Apple {
                    DeleteUnit::Line
                } else {
                    DeleteUnit::Char
                };
                self.delete_backward(note, unit, layout, now);
            }
            (Key::Delete, _) => {
                let unit = if word_mod {
                    DeleteUnit::Word
                } else if primary && self.platform == KeyPlatform::Apple {
                    DeleteUnit::Line
                } else {
                    DeleteUnit::Char
                };
                self.delete_forward(note, unit, layout, now);
            }
            (Key::Left | Key::Right, _) => {
                let right = ev.key == Key::Right;
                let mv = if primary && self.platform == KeyPlatform::Apple {
                    if right {
                        Movement::LineEnd
                    } else {
                        Movement::LineStart
                    }
                } else if word_mod {
                    if right {
                        Movement::WordForward
                    } else {
                        Movement::WordBackward
                    }
                } else if right {
                    Movement::Right
                } else {
                    Movement::Left
                };
                self.move_caret(note, layout, mv, m.shift);
            }
            (Key::Up | Key::Down, _) => {
                let down = ev.key == Key::Down;
                let mv = if primary && self.platform == KeyPlatform::Apple || (m.ctrl && self.platform == KeyPlatform::Other) {
                    if down {
                        Movement::DocEnd
                    } else {
                        Movement::DocStart
                    }
                } else if m.alt {
                    if down {
                        Movement::ParagraphEnd
                    } else {
                        Movement::ParagraphStart
                    }
                } else if down {
                    Movement::Down
                } else {
                    Movement::Up
                };
                self.move_caret(note, layout, mv, m.shift);
            }
            (Key::Home, _) => self.move_caret(note, layout, if m.ctrl { Movement::DocStart } else { Movement::LineStart }, m.shift),
            (Key::End, _) => self.move_caret(note, layout, if m.ctrl { Movement::DocEnd } else { Movement::LineEnd }, m.shift),
            (Key::PageUp, _) => self.move_caret(note, layout, Movement::PageUp(20), m.shift),
            (Key::PageDown, _) => self.move_caret(note, layout, Movement::PageDown(20), m.shift),
            (Key::Escape, _) => {
                self.preedit = None;
                out.handled = !self.selection.is_collapsed();
                let f = self.selection.focus;
                self.selection = Selection::caret(f);
            }
        }
        let after = note.state().text(self.field).map_or(0, |t| t.chars.slot_count() + t.marks.len());
        out.changed |= before != after || matches!(out.request, Some(UiRequest::Cut(_)));
        out
    }

    /// Recherche dans le champ (voir [`crate::find`]).
    pub fn find(&self, query: &str, opts: crate::find::FindOptions) -> Vec<Range<usize>> {
        crate::find::find_all(&self.snapshot, query, opts)
    }

    /// Remplace toutes les occurrences ; renvoie leur nombre (une seule étape d'annulation).
    pub fn replace_all(&mut self, note: &mut Note, query: &str, replacement: &str, opts: crate::find::FindOptions, _now: i64) -> usize {
        let matches = self.find(query, opts);
        if matches.is_empty() {
            return 0;
        }
        self.close_undo_group(note);
        note.undo_manager().begin_group();
        for r in matches.iter().rev() {
            let want = self.snapshot.typing_style_at(r.start + 1);
            note.delete_text(self.field, r.clone());
            if !replacement.is_empty() {
                note.insert_text(self.field, r.start, replacement);
                self.refresh(note);
                self.fix_style(note, r.start..r.start + replacement.chars().count(), &want);
            }
        }
        note.undo_manager().end_group();
        self.selection = Selection::caret(matches[0].start);
        self.refresh(note);
        matches.len()
    }

    /// Ops brutes émises pour une plage de paragraphes (utilitaire pour les extensions).
    pub fn paragraph_boundaries(&self, note: &Note, range: Range<usize>) -> Option<(Boundary, Boundary)> {
        let t = self.rich(note)?;
        let (s, e) = t.paragraph_range(range.start, range.end);
        Some(RichText::paragraph_boundaries(s, e))
    }

    /// Commit d'une charge utile arbitraire dans le groupe courant (extensions).
    pub fn commit(&mut self, note: &mut Note, payload: Payload, now: i64) {
        self.begin_edit(note, None, now);
        note.commit(payload);
        self.end_edit(note, None, now);
    }
}

fn merge_patch(into: &mut CharStylePatch, p: &CharStylePatch) {
    let mut q = p.clone();
    q.fill_missing(into);
    *into = q;
}
