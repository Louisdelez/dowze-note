//! Structure d'un PDF lue avec `hayro-syntax` (commune aux deux moteurs) : géométrie des pages,
//! plan (signets), liens, champs de formulaire.
//!
//! La lecture est paresseuse : seuls les objets touchés sont analysés, ce qui garde l'ouverture
//! d'un fichier de 1 000 pages rapide.

use std::collections::HashMap;

use hayro::hayro_syntax::object::{Array, Dict, Name, Object, ObjectIdentifier, Rect as HRect};
use hayro::hayro_syntax::page::{Page, Rotation};
use hayro::hayro_syntax::Pdf;
use nb_model::values::PdfFieldValue;

use crate::backend::PageInfo;
use crate::geom::RectF;
use crate::util::decode_pdf_text;

/// Entrée du plan (signet).
#[derive(Clone, Debug, PartialEq)]
pub struct OutlineItem {
    /// Titre.
    pub title: String,
    /// Page de destination (base 0), si elle est dans le document.
    pub page: Option<usize>,
    /// Ordonnée de destination dans l'espace de page rendue, si précisée.
    pub top: Option<f32>,
    /// Ouvert par défaut (`/Count` positif).
    pub open: bool,
    /// Sous-entrées.
    pub children: Vec<OutlineItem>,
}

impl OutlineItem {
    /// Profondeur maximale de l'arbre (1 pour une feuille).
    pub fn depth(&self) -> usize {
        1 + self.children.iter().map(OutlineItem::depth).max().unwrap_or(0)
    }
}

/// Cible d'un lien.
#[derive(Clone, Debug, PartialEq)]
pub enum LinkTarget {
    /// Adresse externe.
    Uri(String),
    /// Page du document.
    Page {
        /// Page (base 0).
        page: usize,
        /// Ordonnée dans l'espace de page rendue.
        top: Option<f32>,
    },
}

/// Lien d'une page.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    /// Zone active (espace de page rendue).
    pub rect: RectF,
    /// Cible.
    pub target: LinkTarget,
}

/// Type de champ de formulaire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldKind {
    /// Champ texte.
    Text {
        /// Plusieurs lignes.
        multiline: bool,
        /// Longueur maximale.
        max_len: Option<u32>,
        /// Mot de passe (masqué).
        password: bool,
    },
    /// Case à cocher.
    CheckBox,
    /// Boutons radio (un seul choix).
    Radio,
    /// Liste ou liste déroulante.
    Choice {
        /// Liste déroulante.
        combo: bool,
        /// Saisie libre.
        editable: bool,
        /// Sélection multiple.
        multi: bool,
    },
    /// Bouton poussoir (non modifiable par l'utilisateur dans Dowze Note).
    PushButton,
    /// Signature (lecture seule).
    Signature,
}

/// Widget (apparence) d'un champ sur une page.
#[derive(Clone, Debug, PartialEq)]
pub struct Widget {
    /// Page (base 0).
    pub page: usize,
    /// Zone (espace de page rendue).
    pub rect: RectF,
    /// Nom de l'état « coché » (cases et radios).
    pub on_state: Option<String>,
}

/// Champ de formulaire terminal.
#[derive(Clone, Debug, PartialEq)]
pub struct FormField {
    /// Nom complet (`parent.enfant`) : clé de `ModifyPDFField`.
    pub name: String,
    /// Type.
    pub kind: FieldKind,
    /// Valeur actuelle dans le fichier.
    pub value: Option<PdfFieldValue>,
    /// Options (listes ; états des radios).
    pub options: Vec<String>,
    /// Widgets.
    pub widgets: Vec<Widget>,
    /// Lecture seule.
    pub read_only: bool,
    /// Obligatoire.
    pub required: bool,
}

/// Géométrie d'une page hayro.
pub fn page_info(page: &Page<'_>) -> PageInfo {
    let m = page.media_box();
    let c = page.intersected_crop_box();
    let rotate = match page.rotation() {
        Rotation::None => 0,
        Rotation::Horizontal => 90,
        Rotation::Flipped => 180,
        Rotation::FlippedHorizontal => 270,
    };
    let to = |r: HRect| RectF::new(r.x0 as f32, r.y0 as f32, r.x1 as f32, r.y1 as f32);
    let mut crop = to(c);
    if crop.is_empty() {
        crop = to(m);
    }
    PageInfo { media_box: to(m), crop_box: crop, rotate }
}

/// Index des pages par identifiant d'objet.
pub(crate) struct PageIndex {
    by_id: HashMap<ObjectIdentifier, usize>,
    infos: Vec<PageInfo>,
}

impl PageIndex {
    pub(crate) fn new(pdf: &Pdf) -> Self {
        let mut by_id = HashMap::new();
        let mut infos = Vec::with_capacity(pdf.pages().len());
        for (i, p) in pdf.pages().iter().enumerate() {
            if let Some(id) = p.raw().obj_id() {
                by_id.insert(id, i);
            }
            infos.push(page_info(p));
        }
        PageIndex { by_id, infos }
    }
}

fn catalog(pdf: &Pdf) -> Option<Dict<'_>> {
    pdf.xref().get::<Dict<'_>>(pdf.xref().root_id())
}

fn text_of(d: &Dict<'_>, key: &[u8]) -> Option<String> {
    d.get::<hayro::hayro_syntax::object::String<'_>>(key).map(|s| decode_pdf_text(s.as_bytes()))
}

fn has_name(d: &Dict<'_>, key: &[u8], value: &[u8]) -> bool {
    d.get::<Name<'_>>(key).is_some_and(|n| n.as_ref() == value)
}

/// Destination explicite → (page, ordonnée rendue).
fn resolve_dest(pdf: &Pdf, idx: &PageIndex, dest: Object<'_>, depth: u32) -> Option<(usize, Option<f32>)> {
    if depth > 8 {
        return None;
    }
    match dest {
        Object::Array(a) => dest_array(idx, &a),
        Object::Name(n) => named_dest(pdf, idx, n.as_ref(), depth),
        Object::String(s) => named_dest(pdf, idx, s.as_bytes(), depth),
        Object::Dict(d) => d.get::<Object<'_>>(b"D").and_then(|o| resolve_dest(pdf, idx, o, depth + 1)),
        _ => None,
    }
}

fn dest_array(idx: &PageIndex, a: &Array<'_>) -> Option<(usize, Option<f32>)> {
    let mut it = a.raw_iter();
    let first = it.next()?;
    let page = *idx.by_id.get(&ObjectIdentifier::from(first.as_obj_ref()?))?;
    let kind = it.next().and_then(|o| match o {
        hayro::hayro_syntax::object::MaybeRef::NotRef(Object::Name(n)) => Some(n.as_ref().to_vec()),
        _ => None,
    });
    let num = |o: Option<hayro::hayro_syntax::object::MaybeRef<Object<'_>>>| match o {
        Some(hayro::hayro_syntax::object::MaybeRef::NotRef(Object::Number(n))) => Some(n.as_f32()),
        _ => None,
    };
    // Ordonnée « haut » selon le type de destination (§12.3.2.2).
    let (left, top) = match kind.as_deref() {
        Some(b"XYZ") => {
            let l = num(it.next());
            (l, num(it.next()))
        }
        Some(b"FitH") | Some(b"FitBH") => (None, num(it.next())),
        Some(b"FitR") => {
            let l = num(it.next());
            let _b = num(it.next());
            let _r = num(it.next());
            (l, num(it.next()))
        }
        _ => (None, None),
    };
    let info = idx.infos.get(page)?;
    let top = top.map(|t| info.user_to_rendered().apply_f32(left.unwrap_or(info.crop_box.x0), t).1.max(0.0));
    Some((page, top))
}

fn named_dest(pdf: &Pdf, idx: &PageIndex, name: &[u8], depth: u32) -> Option<(usize, Option<f32>)> {
    let cat = catalog(pdf)?;
    // PDF 1.1 : dictionnaire /Dests du catalogue.
    if let Some(dests) = cat.get::<Dict<'_>>(b"Dests") {
        if let Some(o) = dests.get::<Object<'_>>(name) {
            return resolve_dest(pdf, idx, o, depth + 1);
        }
    }
    // PDF 1.2+ : arbre de noms /Names /Dests.
    let tree = cat.get::<Dict<'_>>(b"Names")?.get::<Dict<'_>>(b"Dests")?;
    let o = name_tree_lookup(&tree, name, 0)?;
    resolve_dest(pdf, idx, o, depth + 1)
}

fn name_tree_lookup<'a>(node: &Dict<'a>, key: &[u8], depth: u32) -> Option<Object<'a>> {
    if depth > 32 {
        return None;
    }
    if let Some(names) = node.get::<Array<'a>>(b"Names") {
        let mut it = names.iter::<Object<'a>>();
        while let Some(k) = it.next() {
            let v = it.next()?;
            if let Object::String(s) = &k {
                if s.as_bytes() == key {
                    return Some(v);
                }
            }
        }
    }
    if let Some(kids) = node.get::<Array<'a>>(b"Kids") {
        for kid in kids.iter::<Dict<'a>>() {
            if let Some(limits) = kid.get::<Array<'a>>(b"Limits") {
                let l: Vec<Object<'a>> = limits.iter::<Object<'a>>().collect();
                if let (Some(Object::String(lo)), Some(Object::String(hi))) = (l.first(), l.get(1)) {
                    if key < lo.as_bytes() || key > hi.as_bytes() {
                        continue;
                    }
                }
            }
            if let Some(v) = name_tree_lookup(&kid, key, depth + 1) {
                return Some(v);
            }
        }
    }
    None
}

fn action_dest(pdf: &Pdf, idx: &PageIndex, d: &Dict<'_>) -> Option<(usize, Option<f32>)> {
    if let Some(dest) = d.get::<Object<'_>>(b"Dest") {
        return resolve_dest(pdf, idx, dest, 0);
    }
    let a = d.get::<Dict<'_>>(b"A")?;
    if has_name(&a, b"S", b"GoTo") {
        return resolve_dest(pdf, idx, a.get::<Object<'_>>(b"D")?, 0);
    }
    None
}

/// Plan du document (`/Outlines`).
pub fn outline(pdf: &Pdf) -> Vec<OutlineItem> {
    let idx = PageIndex::new(pdf);
    outline_with(pdf, &idx)
}

pub(crate) fn outline_with(pdf: &Pdf, idx: &PageIndex) -> Vec<OutlineItem> {
    let Some(root) = catalog(pdf).and_then(|c| c.get::<Dict<'_>>(b"Outlines")) else { return Vec::new() };
    let mut seen = std::collections::HashSet::new();
    outline_level(pdf, idx, root.get::<Dict<'_>>(b"First"), 0, &mut seen)
}

fn outline_level(
    pdf: &Pdf,
    idx: &PageIndex,
    mut node: Option<Dict<'_>>,
    depth: u32,
    seen: &mut std::collections::HashSet<ObjectIdentifier>,
) -> Vec<OutlineItem> {
    let mut out = Vec::new();
    while let Some(n) = node {
        if depth > 64 || out.len() > 100_000 {
            break;
        }
        if let Some(id) = n.obj_id() {
            if !seen.insert(id) {
                break; // boucle dans la liste chaînée
            }
        }
        let (page, top) = action_dest(pdf, idx, &n).map_or((None, None), |(p, t)| (Some(p), t));
        out.push(OutlineItem {
            title: text_of(&n, b"Title").unwrap_or_default(),
            page,
            top,
            open: n.get::<i64>(b"Count").is_some_and(|c| c > 0),
            children: outline_level(pdf, idx, n.get::<Dict<'_>>(b"First"), depth + 1, seen),
        });
        node = n.get::<Dict<'_>>(b"Next");
    }
    out
}

fn rect_of(d: &Dict<'_>, info: &PageInfo) -> Option<RectF> {
    let r = d.get::<HRect>(b"Rect")?;
    let user = RectF::new(r.x0 as f32, r.y0 as f32, r.x1 as f32, r.y1 as f32);
    Some(info.user_to_rendered().map_rect(&user))
}

/// Liens d'une page.
pub fn links(pdf: &Pdf, page: usize) -> Vec<Link> {
    let idx = PageIndex::new(pdf);
    links_with(pdf, &idx, page)
}

pub(crate) fn links_with(pdf: &Pdf, idx: &PageIndex, page: usize) -> Vec<Link> {
    let Some(p) = pdf.pages().get(page) else { return Vec::new() };
    let info = idx.infos[page];
    let Some(annots) = p.raw().get::<Array<'_>>(b"Annots") else { return Vec::new() };
    let mut out = Vec::new();
    for a in annots.iter::<Dict<'_>>() {
        if !has_name(&a, b"Subtype", b"Link") {
            continue;
        }
        let Some(rect) = rect_of(&a, &info) else { continue };
        let target = if let Some(act) = a.get::<Dict<'_>>(b"A").filter(|act| has_name(act, b"S", b"URI")) {
            act.get::<hayro::hayro_syntax::object::String<'_>>(b"URI")
                .map(|s| LinkTarget::Uri(String::from_utf8_lossy(s.as_bytes()).into_owned()))
        } else {
            action_dest(pdf, idx, &a).map(|(page, top)| LinkTarget::Page { page, top })
        };
        if let Some(target) = target {
            out.push(Link { rect, target });
        }
    }
    out
}

const FF_READ_ONLY: u32 = 1;
const FF_REQUIRED: u32 = 1 << 1;
const FF_MULTILINE: u32 = 1 << 12;
const FF_PASSWORD: u32 = 1 << 13;
const FF_RADIO: u32 = 1 << 15;
const FF_PUSHBUTTON: u32 = 1 << 16;
const FF_COMBO: u32 = 1 << 17;
const FF_EDIT: u32 = 1 << 18;
const FF_MULTISELECT: u32 = 1 << 21;

#[derive(Clone, Default)]
struct Inherited {
    name: String,
    ft: Option<Vec<u8>>,
    ff: u32,
    max_len: Option<u32>,
}

/// Champs de formulaire terminaux (`/AcroForm /Fields`).
pub fn form_fields(pdf: &Pdf) -> Vec<FormField> {
    let idx = PageIndex::new(pdf);
    form_fields_with(pdf, &idx)
}

pub(crate) fn form_fields_with(pdf: &Pdf, idx: &PageIndex) -> Vec<FormField> {
    let Some(fields) = catalog(pdf).and_then(|c| c.get::<Dict<'_>>(b"AcroForm")).and_then(|a| a.get::<Array<'_>>(b"Fields")) else {
        return Vec::new();
    };
    // Widgets → page, par les /Annots des pages (le /P est facultatif).
    let mut annot_page: HashMap<ObjectIdentifier, usize> = HashMap::new();
    for (i, p) in pdf.pages().iter().enumerate() {
        if let Some(annots) = p.raw().get::<Array<'_>>(b"Annots") {
            for r in annots.raw_iter() {
                if let Some(r) = r.as_obj_ref() {
                    annot_page.insert(r.into(), i);
                }
            }
        }
    }
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for f in fields.iter::<Dict<'_>>() {
        collect_field(idx, &annot_page, &f, &Inherited::default(), 0, &mut seen, &mut out);
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn collect_field(
    idx: &PageIndex,
    annot_page: &HashMap<ObjectIdentifier, usize>,
    d: &Dict<'_>,
    parent: &Inherited,
    depth: u32,
    seen: &mut std::collections::HashSet<ObjectIdentifier>,
    out: &mut Vec<FormField>,
) {
    if depth > 32 {
        return;
    }
    if let Some(id) = d.obj_id() {
        if !seen.insert(id) {
            return;
        }
    }
    let mut inh = parent.clone();
    if let Some(t) = text_of(d, b"T") {
        inh.name = if inh.name.is_empty() { t } else { format!("{}.{}", inh.name, t) };
    }
    if let Some(ft) = d.get::<Name<'_>>(b"FT") {
        inh.ft = Some(ft.as_ref().to_vec());
    }
    if let Some(ff) = d.get::<i64>(b"Ff") {
        inh.ff = ff as u32;
    }
    if let Some(m) = d.get::<i64>(b"MaxLen") {
        inh.max_len = Some(m.max(0) as u32);
    }
    let kids: Vec<Dict<'_>> = d.get::<Array<'_>>(b"Kids").map(|k| k.iter::<Dict<'_>>().collect()).unwrap_or_default();
    let field_kids: Vec<&Dict<'_>> = kids.iter().filter(|k| k.contains_key(b"T")).collect();
    if !field_kids.is_empty() {
        for k in field_kids {
            collect_field(idx, annot_page, k, &inh, depth + 1, seen, out);
        }
        return;
    }
    // Champ terminal : widgets = lui-même (fusionné) ou ses enfants sans /T.
    let mut widget_dicts: Vec<&Dict<'_>> = kids.iter().collect();
    if widget_dicts.is_empty() {
        widget_dicts.push(d);
    }
    let kind = match inh.ft.as_deref() {
        Some(b"Tx") => FieldKind::Text { multiline: inh.ff & FF_MULTILINE != 0, max_len: inh.max_len, password: inh.ff & FF_PASSWORD != 0 },
        Some(b"Btn") if inh.ff & FF_PUSHBUTTON != 0 => FieldKind::PushButton,
        Some(b"Btn") if inh.ff & FF_RADIO != 0 => FieldKind::Radio,
        Some(b"Btn") => FieldKind::CheckBox,
        Some(b"Ch") => FieldKind::Choice { combo: inh.ff & FF_COMBO != 0, editable: inh.ff & FF_EDIT != 0, multi: inh.ff & FF_MULTISELECT != 0 },
        Some(b"Sig") => FieldKind::Signature,
        _ => return,
    };
    let mut widgets = Vec::new();
    let mut options = Vec::new();
    for w in widget_dicts {
        let page = w
            .obj_id()
            .and_then(|id| annot_page.get(&id).copied())
            .or_else(|| w.get_ref(b"P").and_then(|r| idx.by_id.get(&ObjectIdentifier::from(r)).copied()));
        let Some(page) = page else { continue };
        let Some(rect) = rect_of(w, &idx.infos[page]) else { continue };
        let on_state = w
            .get::<Dict<'_>>(b"AP")
            .and_then(|ap| ap.get::<Dict<'_>>(b"N"))
            .and_then(|n| n.keys().find(|k| k.as_ref() != b"Off").map(|k| k.as_str().to_owned()));
        if kind == FieldKind::Radio {
            if let Some(s) = &on_state {
                if !options.contains(s) {
                    options.push(s.clone());
                }
            }
        }
        widgets.push(Widget { page, rect, on_state });
    }
    if let FieldKind::Choice { .. } = kind {
        if let Some(opt) = find_inherited_array(d, b"Opt") {
            for o in opt.iter::<Object<'_>>() {
                let s = match o {
                    Object::String(s) => Some(decode_pdf_text(s.as_bytes())),
                    Object::Array(pair) => pair.iter::<hayro::hayro_syntax::object::String<'_>>().nth(1).map(|s| decode_pdf_text(s.as_bytes())),
                    _ => None,
                };
                options.extend(s);
            }
        }
    }
    let value = match (&kind, find_inherited_object(d, b"V")) {
        (FieldKind::CheckBox, Some(Object::Name(n))) => Some(PdfFieldValue::Bool(n.as_ref() != b"Off")),
        (FieldKind::CheckBox, None) => Some(PdfFieldValue::Bool(false)),
        (FieldKind::Radio, Some(Object::Name(n))) if n.as_ref() != b"Off" => Some(PdfFieldValue::Text(n.as_str().to_owned())),
        (FieldKind::Text { .. } | FieldKind::Choice { .. }, Some(Object::String(s))) => Some(PdfFieldValue::Text(decode_pdf_text(s.as_bytes()))),
        (FieldKind::Choice { .. }, Some(Object::Array(a))) => {
            let v: Vec<String> = a.iter::<hayro::hayro_syntax::object::String<'_>>().map(|s| decode_pdf_text(s.as_bytes())).collect();
            Some(PdfFieldValue::Text(v.join("\n")))
        }
        _ => None,
    };
    out.push(FormField {
        name: inh.name.clone(),
        kind,
        value,
        options,
        widgets,
        read_only: inh.ff & FF_READ_ONLY != 0,
        required: inh.ff & FF_REQUIRED != 0,
    });
}

fn find_inherited_object<'a>(d: &Dict<'a>, key: &[u8]) -> Option<Object<'a>> {
    let mut cur = Some(d.clone());
    for _ in 0..32 {
        let c = cur?;
        if let Some(v) = c.get::<Object<'a>>(key) {
            return Some(v);
        }
        cur = c.get::<Dict<'a>>(b"Parent");
    }
    None
}

fn find_inherited_array<'a>(d: &Dict<'a>, key: &[u8]) -> Option<Array<'a>> {
    match find_inherited_object(d, key)? {
        Object::Array(a) => Some(a),
        _ => None,
    }
}

/// Lecteur de structure gardé avec un document (index des pages calculé une fois).
pub(crate) struct Structure {
    pub(crate) index: PageIndex,
}

impl Structure {
    pub(crate) fn new(pdf: &Pdf) -> Self {
        Structure { index: PageIndex::new(pdf) }
    }
    pub(crate) fn info(&self, page: usize) -> Option<PageInfo> {
        self.index.infos.get(page).copied()
    }
    pub(crate) fn page_count(&self) -> usize {
        self.index.infos.len()
    }
}
