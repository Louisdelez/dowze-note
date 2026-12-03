//! Formulaires PDF : écriture des valeurs (`ModifyPDFField`) dans le fichier, aplatissement des
//! annotations pour l'export, déchiffrement.
//!
//! Les valeurs vivent dans la note (`NoteState::pdf_fields`, LWW par (asset, nom)) ; le PDF
//! d'origine n'est jamais modifié. On **dérive** un PDF rempli quand il faut l'afficher ou
//! l'exporter : `/V` et `/AS` mis à jour, apparences (`/AP`) régénérées pour les champs texte et
//! listes (Helvetica, WinAnsi), `/NeedAppearances` posé pour les lecteurs qui préfèrent les
//! recalculer.

use std::collections::{BTreeMap, HashMap};

use lopdf::{dictionary, Dictionary, Document, Object, ObjectId, Stream, StringFormat};
use nb_model::ids::AssetHash;
use nb_model::state::NoteState;
use nb_model::values::PdfFieldValue;

use crate::util::decode_pdf_text;
use crate::PdfError;

fn err(e: lopdf::Error) -> PdfError {
    PdfError::Invalid(e.to_string())
}

/// Charge un PDF avec lopdf (déchiffré si `password` est donné).
pub(crate) fn load(bytes: &[u8], password: Option<&str>) -> Result<Document, PdfError> {
    let mut doc = match password {
        Some(pw) => Document::load_mem_with_options(bytes, lopdf::LoadOptions::with_password(pw)).map_err(|e| match e {
            lopdf::Error::Decryption(_) | lopdf::Error::InvalidPassword => PdfError::PasswordRequired,
            e => err(e),
        })?,
        None => Document::load_mem(bytes).map_err(err)?,
    };
    if doc.is_encrypted() {
        doc.decrypt(password.unwrap_or("")).map_err(|_| PdfError::PasswordRequired)?;
    }
    Ok(doc)
}

pub(crate) fn save(doc: &mut Document) -> Result<Vec<u8>, PdfError> {
    let mut out = Vec::new();
    doc.save_to(&mut out).map_err(|e| PdfError::Export(e.to_string()))?;
    Ok(out)
}

/// Retire le chiffrement d'un PDF (à l'import d'un PDF protégé : l'asset stocké est déchiffré,
/// pour que le rendu et l'export n'aient plus besoin du mot de passe).
pub fn decrypt(bytes: &[u8], password: &str) -> Result<Vec<u8>, PdfError> {
    let mut doc = load(bytes, Some(password))?;
    doc.trailer.remove(b"Encrypt");
    save(&mut doc)
}

/// Valeurs de formulaire d'un PDF dans l'état de la note.
pub fn note_values(state: &NoteState, asset: &AssetHash) -> BTreeMap<String, PdfFieldValue> {
    state
        .pdf_fields
        .iter()
        .filter(|((h, _), _)| h == asset)
        .filter_map(|((_, k), v)| v.value.clone().map(|v| (k.clone(), v)))
        .collect()
}

/// Champ terminal (lopdf) : identifiant, widgets, type hérité.
struct LField {
    id: ObjectId,
    widgets: Vec<ObjectId>,
    ft: Vec<u8>,
    ff: i64,
    da: Option<Vec<u8>>,
}

fn deref<'a>(doc: &'a Document, o: &'a Object) -> Option<&'a Object> {
    doc.dereference(o).ok().map(|(_, o)| o)
}

fn dict_of<'a>(doc: &'a Document, o: &'a Object) -> Option<&'a Dictionary> {
    deref(doc, o)?.as_dict().ok()
}

fn collect(doc: &Document, id: ObjectId, prefix: &str, inherited: (Vec<u8>, i64, Option<Vec<u8>>), depth: u32, out: &mut HashMap<String, LField>) {
    if depth > 32 {
        return;
    }
    let Ok(d) = doc.get_dictionary(id) else { return };
    let name = match d.get(b"T").ok().and_then(|t| t.as_str().ok()) {
        Some(t) => {
            let t = decode_pdf_text(t);
            if prefix.is_empty() {
                t
            } else {
                format!("{prefix}.{t}")
            }
        }
        None => prefix.to_owned(),
    };
    let ft = d.get(b"FT").ok().and_then(|o| o.as_name().ok()).map(<[u8]>::to_vec).unwrap_or(inherited.0);
    let ff = d.get(b"Ff").ok().and_then(|o| o.as_i64().ok()).unwrap_or(inherited.1);
    let da = d.get(b"DA").ok().and_then(|o| o.as_str().ok()).map(<[u8]>::to_vec).or(inherited.2);
    let kids: Vec<ObjectId> = d
        .get(b"Kids")
        .ok()
        .and_then(|k| deref(doc, k))
        .and_then(|k| k.as_array().ok())
        .map(|a| a.iter().filter_map(|o| o.as_reference().ok()).collect())
        .unwrap_or_default();
    let field_kids: Vec<ObjectId> = kids.iter().copied().filter(|k| doc.get_dictionary(*k).is_ok_and(|kd| kd.has(b"T"))).collect();
    if !field_kids.is_empty() {
        for k in field_kids {
            collect(doc, k, &name, (ft.clone(), ff, da.clone()), depth + 1, out);
        }
        return;
    }
    let widgets = if kids.is_empty() { vec![id] } else { kids };
    out.insert(name, LField { id, widgets, ft, ff, da });
}

fn fields(doc: &Document) -> HashMap<String, LField> {
    let mut out = HashMap::new();
    let Some(acro) = doc.catalog().ok().and_then(|c| c.get(b"AcroForm").ok()).and_then(|a| dict_of(doc, a)) else { return out };
    let Some(list) = acro.get(b"Fields").ok().and_then(|f| deref(doc, f)).and_then(|f| f.as_array().ok()) else { return out };
    for f in list.iter().filter_map(|o| o.as_reference().ok()) {
        collect(doc, f, "", (Vec::new(), 0, None), 0, &mut out);
    }
    out
}

/// Encode en WinAnsi (Helvetica standard) ; caractères hors jeu → `?`.
fn win_ansi(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| match c {
            '€' => 0x80,
            '‚' => 0x82,
            'ƒ' => 0x83,
            '„' => 0x84,
            '…' => 0x85,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '•' => 0x95,
            '–' => 0x96,
            '—' => 0x97,
            'œ' => 0x9C,
            'Œ' => 0x8C,
            c if (c as u32) < 256 => c as u8,
            _ => b'?',
        })
        .collect()
}

fn escape(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() + 2);
    out.push(b'(');
    for &b in bytes {
        if matches!(b, b'(' | b')' | b'\\') {
            out.push(b'\\');
        }
        out.push(b);
    }
    out.push(b')');
    out
}

/// Taille de police d'un `/DA` (`/Helv 12 Tf 0 g`), 0 = automatique.
fn da_size(da: Option<&[u8]>) -> f32 {
    let s = da.map(|d| String::from_utf8_lossy(d).into_owned()).unwrap_or_default();
    let toks: Vec<&str> = s.split_whitespace().collect();
    toks.iter().position(|t| *t == "Tf").and_then(|i| i.checked_sub(1)).and_then(|i| toks[i].parse().ok()).unwrap_or(0.0)
}

fn rect_of(doc: &Document, d: &Dictionary) -> Option<[f32; 4]> {
    let a = d.get(b"Rect").ok().and_then(|o| deref(doc, o))?.as_array().ok()?;
    let v: Vec<f32> = a.iter().filter_map(|o| deref(doc, o).and_then(|o| o.as_float().ok())).collect();
    (v.len() == 4).then(|| [v[0].min(v[2]), v[1].min(v[3]), v[0].max(v[2]), v[1].max(v[3])])
}

/// Apparence d'un champ texte (une ou plusieurs lignes, Helvetica).
fn text_appearance(text: &str, w: f32, h: f32, size: f32, multiline: bool, font: ObjectId) -> Stream {
    let size = if size > 0.0 { size } else { (h * 0.65).clamp(4.0, 12.0) };
    let mut content = Vec::new();
    content.extend_from_slice(b"/Tx BMC q 1 1 ");
    content.extend_from_slice(format!("{} {} re W n BT /Helv {} Tf 0 g ", w - 2.0, h - 2.0, size).as_bytes());
    let lines: Vec<String> = if multiline { wrap(text, w - 4.0, size) } else { vec![text.replace('\n', " ")] };
    let lead = size * 1.15;
    let y0 = if multiline { h - 2.0 - size } else { (h - size) * 0.5 + size * 0.22 };
    content.extend_from_slice(format!("2 {y0} Td {lead} TL ").as_bytes());
    for (i, l) in lines.iter().enumerate() {
        if i > 0 {
            content.extend_from_slice(b"T* ");
        }
        content.extend_from_slice(&escape(&win_ansi(l)));
        content.extend_from_slice(b" Tj ");
    }
    content.extend_from_slice(b"ET Q EMC");
    Stream::new(
        dictionary! {
            "Type" => "XObject", "Subtype" => "Form",
            "BBox" => vec![0.into(), 0.into(), w.into(), h.into()],
            "Resources" => dictionary! { "Font" => dictionary! { "Helv" => font } },
        },
        content,
    )
}

/// Retour à la ligne approximatif (chasse moyenne Helvetica ≈ 0,5 em).
fn wrap(text: &str, width: f32, size: f32) -> Vec<String> {
    let max = ((width / (size * 0.5)).floor() as usize).max(1);
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > max {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        out.push(line);
    }
    out
}

fn helvetica(doc: &mut Document) -> ObjectId {
    doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding" })
}

fn on_state(doc: &Document, widget: &Dictionary) -> Option<Vec<u8>> {
    let ap = widget.get(b"AP").ok().and_then(|o| dict_of(doc, o))?;
    let n = ap.get(b"N").ok().and_then(|o| dict_of(doc, o))?;
    n.iter().map(|(k, _)| k.clone()).find(|k| k.as_slice() != b"Off")
}

const FF_MULTILINE: i64 = 1 << 12;
const FF_RADIO: i64 = 1 << 15;
const FF_PUSHBUTTON: i64 = 1 << 16;

/// Écrit les valeurs dans un document lopdf. Renvoie le nombre de champs modifiés.
pub(crate) fn apply_values(doc: &mut Document, values: &BTreeMap<String, PdfFieldValue>) -> usize {
    if values.is_empty() {
        return 0;
    }
    let fields = fields(doc);
    let mut font: Option<ObjectId> = None;
    let mut changed = 0;
    for (name, value) in values {
        let Some(f) = fields.get(name) else { continue };
        match (f.ft.as_slice(), value) {
            (b"Btn", _) if f.ff & FF_PUSHBUTTON != 0 => {}
            (b"Btn", v) => {
                let radio = f.ff & FF_RADIO != 0;
                let wanted: Option<Vec<u8>> = match v {
                    PdfFieldValue::Bool(false) => None,
                    PdfFieldValue::Bool(true) => f.widgets.iter().find_map(|w| doc.get_dictionary(*w).ok().and_then(|d| on_state(doc, d))),
                    PdfFieldValue::Text(t) if t.is_empty() || t == "Off" => None,
                    PdfFieldValue::Text(t) => Some(t.as_bytes().to_vec()),
                };
                let mut v_name = b"Off".to_vec();
                for w in &f.widgets {
                    let on = doc.get_dictionary(*w).ok().and_then(|d| on_state(doc, d));
                    let state = match (&wanted, on) {
                        (Some(want), Some(on)) if !radio || *want == on => {
                            v_name = on.clone();
                            on
                        }
                        _ => b"Off".to_vec(),
                    };
                    if let Ok(d) = doc.get_dictionary_mut(*w) {
                        d.set("AS", Object::Name(state));
                    }
                }
                if let Ok(d) = doc.get_dictionary_mut(f.id) {
                    d.set("V", Object::Name(v_name));
                }
                changed += 1;
            }
            (b"Tx" | b"Ch", v) => {
                let text = match v {
                    PdfFieldValue::Text(t) => t.clone(),
                    PdfFieldValue::Bool(b) => b.to_string(),
                };
                let fid = *font.get_or_insert_with(|| helvetica(doc));
                if let Ok(d) = doc.get_dictionary_mut(f.id) {
                    d.set("V", Object::String(crate::util::encode_pdf_text(&text), StringFormat::Literal));
                }
                for w in &f.widgets {
                    let Some(r) = doc.get_dictionary(*w).ok().and_then(|d| rect_of(doc, d)) else { continue };
                    let ap = text_appearance(&text, r[2] - r[0], r[3] - r[1], da_size(f.da.as_deref()), f.ff & FF_MULTILINE != 0 && f.ft == b"Tx", fid);
                    let ap_id = doc.add_object(ap);
                    if let Ok(d) = doc.get_dictionary_mut(*w) {
                        d.set("AP", dictionary! { "N" => ap_id });
                    }
                }
                changed += 1;
            }
            _ => {}
        }
    }
    if changed > 0 {
        if let Some(acro) = doc.catalog().ok().and_then(|c| c.get(b"AcroForm").ok()).and_then(|o| o.as_reference().ok()) {
            if let Ok(d) = doc.get_dictionary_mut(acro) {
                d.set("NeedAppearances", true);
            }
        } else if let Ok(c) = doc.catalog_mut() {
            if let Ok(d) = c.get_mut(b"AcroForm").and_then(Object::as_dict_mut) {
                d.set("NeedAppearances", true);
            }
        }
    }
    changed
}

/// PDF rempli avec les valeurs données (champs inconnus ignorés). Sans valeur, renvoie une
/// copie des octets.
pub fn fill(bytes: &[u8], values: &BTreeMap<String, PdfFieldValue>) -> Result<Vec<u8>, PdfError> {
    if values.is_empty() {
        return Ok(bytes.to_vec());
    }
    let mut doc = load(bytes, None)?;
    apply_values(&mut doc, values);
    save(&mut doc)
}

/// Dessine dans le contenu des pages l'apparence normale des annotations visibles (champs de
/// formulaire, surlignages, notes…) et les retire : la page autonome qui en résulte peut être
/// incorporée telle quelle (krilla n'incorpore que le flux de contenu). Les liens sont gardés
/// à part (ils sont recréés par l'export).
pub(crate) fn flatten_annotations(doc: &mut Document) -> usize {
    let pages: Vec<ObjectId> = doc.get_pages().values().copied().collect();
    let mut total = 0;
    for page_id in pages {
        let annots: Vec<ObjectId> = doc
            .get_dictionary(page_id)
            .ok()
            .and_then(|p| p.get(b"Annots").ok())
            .and_then(|a| deref(doc, a))
            .and_then(|a| a.as_array().ok())
            .map(|a| a.iter().filter_map(|o| o.as_reference().ok()).collect())
            .unwrap_or_default();
        let mut draws: Vec<(ObjectId, [f64; 6])> = Vec::new();
        for a in &annots {
            let Ok(d) = doc.get_dictionary(*a) else { continue };
            let sub = d.get(b"Subtype").ok().and_then(|o| o.as_name().ok()).unwrap_or(b"");
            if matches!(sub, b"Link" | b"Popup") {
                continue;
            }
            let flags = d.get(b"F").ok().and_then(|o| o.as_i64().ok()).unwrap_or(0);
            if flags & (2 | 32) != 0 {
                continue; // caché ou non affiché
            }
            let Some(rect) = rect_of(doc, d) else { continue };
            let Some(n) = d.get(b"AP").ok().and_then(|o| dict_of(doc, o)).and_then(|ap| ap.get(b"N").ok()) else { continue };
            // /N : flux directement, ou dictionnaire d'états choisi par /AS.
            let stream_id = match n {
                Object::Reference(r) => match doc.get_object(*r) {
                    Ok(Object::Stream(_)) => Some(*r),
                    Ok(Object::Dictionary(states)) => {
                        let as_ = d.get(b"AS").ok().and_then(|o| o.as_name().ok()).unwrap_or(b"Off");
                        states.get(as_).ok().and_then(|o| o.as_reference().ok())
                    }
                    _ => None,
                },
                Object::Dictionary(states) => {
                    let as_ = d.get(b"AS").ok().and_then(|o| o.as_name().ok()).unwrap_or(b"Off");
                    states.get(as_).ok().and_then(|o| o.as_reference().ok())
                }
                _ => None,
            };
            let Some(sid) = stream_id else { continue };
            let Ok(Object::Stream(s)) = doc.get_object(sid) else { continue };
            let bbox: Vec<f64> = s
                .dict
                .get(b"BBox")
                .ok()
                .and_then(|o| o.as_array().ok())
                .map(|a| a.iter().filter_map(|o| o.as_float().ok()).map(f64::from).collect())
                .unwrap_or_default();
            if bbox.len() != 4 {
                continue;
            }
            let m: Vec<f64> = s
                .dict
                .get(b"Matrix")
                .ok()
                .and_then(|o| o.as_array().ok())
                .map(|a| a.iter().filter_map(|o| o.as_float().ok()).map(f64::from).collect())
                .filter(|v: &Vec<f64>| v.len() == 6)
                .unwrap_or_else(|| vec![1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
            // Algorithme 8.1 (ISO 32000) : BBox transformée par Matrix → Rect.
            let m = crate::geom::Affine([m[0], m[1], m[2], m[3], m[4], m[5]]);
            let tb = m.map_rect(&crate::geom::RectF::new(bbox[0] as f32, bbox[1] as f32, bbox[2] as f32, bbox[3] as f32));
            if tb.width() <= 0.0 || tb.height() <= 0.0 {
                continue;
            }
            let sx = (rect[2] - rect[0]) as f64 / tb.width() as f64;
            let sy = (rect[3] - rect[1]) as f64 / tb.height() as f64;
            let a = [sx, 0.0, 0.0, sy, rect[0] as f64 - sx * tb.x0 as f64, rect[1] as f64 - sy * tb.y0 as f64];
            draws.push((sid, a));
        }
        if draws.is_empty() {
            continue;
        }
        // Les flux d'apparence deviennent des XObjects de forme.
        let mut content = b"Q\n".to_vec();
        let mut names = Vec::new();
        for (k, (sid, a)) in draws.iter().enumerate() {
            if let Ok(Object::Stream(s)) = doc.get_object_mut(*sid) {
                s.dict.set("Type", "XObject");
                s.dict.set("Subtype", "Form");
            }
            let name = format!("DowzeNoteAP{k}");
            content.extend_from_slice(format!("q {} {} {} {} {} {} cm /{name} Do Q\n", a[0], a[1], a[2], a[3], a[4], a[5]).as_bytes());
            names.push((name, *sid));
        }
        total += draws.len();
        wrap_and_append(doc, page_id, content, &names);
        // Les annotations dessinées sortent de /Annots (les liens restent).
        let keep: Vec<Object> = annots
            .iter()
            .filter(|a| doc.get_dictionary(**a).ok().and_then(|d| d.get(b"Subtype").ok()).and_then(|o| o.as_name().ok()) == Some(b"Link"))
            .map(|a| Object::Reference(*a))
            .collect();
        if let Ok(p) = doc.get_dictionary_mut(page_id) {
            p.set("Annots", keep);
        }
    }
    if total > 0 {
        if let Ok(c) = doc.catalog_mut() {
            c.remove(b"AcroForm");
        }
    }
    total
}

/// Entoure le contenu existant de `q … Q` et ajoute `content` (qui commence par `Q`), avec les
/// XObjects nommés dans les ressources propres de la page.
fn wrap_and_append(doc: &mut Document, page_id: ObjectId, content: Vec<u8>, xobjects: &[(String, ObjectId)]) {
    // Ressources propres (copie des ressources héritées si besoin).
    let resources: Dictionary = {
        let page = doc.get_dictionary(page_id).ok();
        let own = page.and_then(|p| p.get(b"Resources").ok()).and_then(|r| dict_of(doc, r)).cloned();
        own.or_else(|| {
            // Héritage par /Parent.
            let mut cur = page.and_then(|p| p.get(b"Parent").ok()).and_then(|o| o.as_reference().ok());
            for _ in 0..32 {
                let d = doc.get_dictionary(cur?).ok()?;
                if let Some(r) = d.get(b"Resources").ok().and_then(|r| dict_of(doc, r)) {
                    return Some(r.clone());
                }
                cur = d.get(b"Parent").ok().and_then(|o| o.as_reference().ok());
            }
            None
        })
        .unwrap_or_default()
    };
    let mut resources = resources;
    let mut xo = resources.get(b"XObject").ok().and_then(|o| dict_of(doc, o)).cloned().unwrap_or_default();
    for (n, id) in xobjects {
        xo.set(n.as_bytes().to_vec(), Object::Reference(*id));
    }
    resources.set("XObject", xo);
    let q = doc.add_object(Stream::new(Dictionary::new(), b"q\n".to_vec()));
    let tail = doc.add_object(Stream::new(Dictionary::new(), content));
    let mut contents: Vec<Object> = vec![Object::Reference(q)];
    let old = doc.get_dictionary(page_id).ok().and_then(|p| p.get(b"Contents").ok()).cloned();
    match old.as_ref().and_then(|o| deref(doc, o)).cloned() {
        Some(Object::Array(a)) => contents.extend(a),
        Some(Object::Stream(_)) => contents.push(old.expect("présent")),
        _ => {}
    }
    contents.push(Object::Reference(tail));
    if let Ok(p) = doc.get_dictionary_mut(page_id) {
        p.set("Resources", resources);
        p.set("Contents", contents);
    }
}

/// PDF prêt à incorporer à l'export : valeurs écrites puis annotations aplaties.
pub fn prepare_for_embedding(bytes: &[u8], values: &BTreeMap<String, PdfFieldValue>) -> Result<Vec<u8>, PdfError> {
    let mut doc = load(bytes, None)?;
    apply_values(&mut doc, values);
    let n = flatten_annotations(&mut doc);
    if n == 0 && values.is_empty() {
        return Ok(bytes.to_vec());
    }
    save(&mut doc)
}
