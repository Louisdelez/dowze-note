//! Polices : collection fontique (polices embarquées, enregistrées à l'exécution, système),
//! piles de familles et repli.
//!
//! Deux modes, choisis à la compilation :
//!
//! * **`embedded-fonts`** (défaut, natif) : Inter (texte), JetBrains Mono (code), Noto Sans
//!   Arabic et Hebrew (RTL), Libertinus Math (formules) sont inclus dans le binaire. Toutes
//!   sous licence SIL OFL 1.1 ; les licences sont dans `fonts/`.
//! * **sans `embedded-fonts`** (Web) : seule une police de repli minimale (`DowzeNoteFallback`,
//!   Inter instancié, ASCII + Latin-1, ≈ 15 Ko gzip) est incluse. La coquille charge les
//!   **paquets** ([`FontPack`], fichiers de `fonts/web/`) et les enregistre avec
//!   [`register_pack_font`] ; le texte mis en page avant leur arrivée utilise le repli, puis
//!   chaque [`TextEngine`](crate::TextEngine) se resynchronise et vide ses caches au passage
//!   suivant. [`fonts_generation`] change à chaque enregistrement : la coquille s'en sert pour
//!   redessiner (nb-app : tuiles de `nb-render` invalidées).
//!
//! L'enregistrement est **global au processus** (au module wasm) : tous les moteurs — texte,
//! étiquettes de graphes (`label`), export PDF — voient les polices enregistrées.
//! Polices système (`system-fonts`, sauf wasm) : fontique interroge CoreText, DirectWrite ou
//! fontconfig (CJK, émojis, polices installées). Sur le Web, CJK et émojis s'enregistrent avec
//! [`register_fallback_font`].

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use parley::fontique::{Blob, Collection, CollectionOptions, FallbackKey, FamilyId, FontInfoOverride, GenericFamily, Script, SourceCache};
use parley::{FontContext, FontData, LayoutContext};

use crate::style::MONO_FONT_FAMILY;

/// Brosse portée par les glyphes parley : indice dans la table des styles du paragraphe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SpanBrush(pub u32);

/// Police embarquée.
#[derive(Clone, Copy, Debug)]
pub struct BundledFont {
    /// Nom de fichier.
    pub file: &'static str,
    /// Famille sous laquelle l'enregistrer (`None` = nom interne de la police).
    pub family: Option<&'static str>,
    /// Données.
    pub data: &'static [u8],
}

/// Polices embarquées (vide sans la fonctionnalité `embedded-fonts`).
pub fn bundled_fonts() -> &'static [BundledFont] {
    #[cfg(feature = "embedded-fonts")]
    {
        const FONTS: &[BundledFont] = &[
            BundledFont { file: "InterVariable.ttf", family: Some("Inter"), data: include_bytes!("../fonts/InterVariable.ttf") },
            BundledFont { file: "InterVariable-Italic.ttf", family: Some("Inter"), data: include_bytes!("../fonts/InterVariable-Italic.ttf") },
            BundledFont { file: "JetBrainsMono.ttf", family: None, data: include_bytes!("../fonts/JetBrainsMono.ttf") },
            BundledFont { file: "JetBrainsMono-Italic.ttf", family: None, data: include_bytes!("../fonts/JetBrainsMono-Italic.ttf") },
            BundledFont { file: "NotoSansArabic.ttf", family: None, data: include_bytes!("../fonts/NotoSansArabic.ttf") },
            BundledFont { file: "NotoSansHebrew.ttf", family: None, data: include_bytes!("../fonts/NotoSansHebrew.ttf") },
        ];
        FONTS
    }
    #[cfg(not(feature = "embedded-fonts"))]
    {
        &[]
    }
}

/// Police mathématique embarquée (Libertinus Math, OFL).
#[cfg(all(feature = "embedded-fonts", feature = "math"))]
pub(crate) const MATH_FONT: &[u8] = include_bytes!("../fonts/LibertinusMath-Regular.otf");

/// Famille de la police de repli minimale (mode sans polices embarquées).
pub const FALLBACK_FAMILY: &str = "Dowze Note Fallback";

#[cfg(not(feature = "embedded-fonts"))]
const FALLBACK_FONT: &[u8] = include_bytes!("../fonts/web/DowzeNoteFallback.ttf");

// ---------------------------------------------------------------- paquets

/// Fichier d'un paquet (chemin relatif au dossier `fonts/` de nb-text).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackFile {
    /// Chemin relatif à `engine/crates/nb-text/fonts/`.
    pub path: &'static str,
    /// Italique.
    pub italic: bool,
}

/// Paquet de polices chargeable à la demande (Web).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FontPack {
    /// Inter, latin de base + Latin-1 + Latin étendu A/B + ponctuation (requis : à charger
    /// avant tout).
    Latin,
    /// Inter, reste de la couverture : grec, cyrillique, vietnamien, symboles, flèches.
    Extended,
    /// JetBrains Mono (latin) : blocs de code, code en ligne.
    Mono,
    /// Noto Sans Arabic.
    Arabic,
    /// Noto Sans Hebrew.
    Hebrew,
    /// Libertinus Math (formules, fonctionnalité `math`).
    Math,
}

impl FontPack {
    /// Tous les paquets, dans l'ordre de chargement conseillé.
    pub const ALL: [FontPack; 6] = [FontPack::Latin, FontPack::Mono, FontPack::Extended, FontPack::Arabic, FontPack::Hebrew, FontPack::Math];

    /// Identifiant (manifeste, API de la coquille).
    pub fn id(self) -> &'static str {
        match self {
            FontPack::Latin => "latin",
            FontPack::Extended => "extended",
            FontPack::Mono => "mono",
            FontPack::Arabic => "arabic",
            FontPack::Hebrew => "hebrew",
            FontPack::Math => "math",
        }
    }

    /// Paquet d'un identifiant.
    pub fn from_id(id: &str) -> Option<FontPack> {
        FontPack::ALL.into_iter().find(|p| p.id() == id)
    }

    /// Famille sous laquelle les polices du paquet sont enregistrées.
    pub fn family(self) -> &'static str {
        match self {
            FontPack::Latin => "Inter",
            FontPack::Extended => "Inter Extended",
            FontPack::Mono => MONO_FONT_FAMILY,
            FontPack::Arabic => "Noto Sans Arabic",
            FontPack::Hebrew => "Noto Sans Hebrew",
            FontPack::Math => "Libertinus Math",
        }
    }

    /// Fichiers du paquet.
    pub fn files(self) -> &'static [PackFile] {
        match self {
            FontPack::Latin => &[PackFile { path: "web/Inter-Latin.ttf", italic: false }, PackFile { path: "web/Inter-Latin-Italic.ttf", italic: true }],
            FontPack::Extended => &[PackFile { path: "web/Inter-Extended.ttf", italic: false }, PackFile { path: "web/Inter-Extended-Italic.ttf", italic: true }],
            FontPack::Mono => &[PackFile { path: "web/JetBrainsMono-Latin.ttf", italic: false }, PackFile { path: "web/JetBrainsMono-Latin-Italic.ttf", italic: true }],
            FontPack::Arabic => &[PackFile { path: "NotoSansArabic.ttf", italic: false }],
            FontPack::Hebrew => &[PackFile { path: "NotoSansHebrew.ttf", italic: false }],
            FontPack::Math => &[PackFile { path: "LibertinusMath-Regular.otf", italic: false }],
        }
    }

    /// Écritures ISO 15924 pour lesquelles le paquet sert de repli.
    pub fn scripts(self) -> &'static [&'static str] {
        match self {
            FontPack::Latin => &["Latn", "Zyyy", "Zinh"],
            FontPack::Extended => &["Latn", "Grek", "Cyrl", "Zyyy", "Zinh"],
            FontPack::Mono => &[],
            FontPack::Arabic => &["Arab"],
            FontPack::Hebrew => &["Hebr"],
            FontPack::Math => &[],
        }
    }

    /// Paquet qui couvre un caractère (`None` : aucun paquet, repli système ou
    /// [`register_fallback_font`] — CJK, émojis, thaï, devanagari…).
    pub fn for_char(c: char) -> Option<FontPack> {
        let u = c as u32;
        let latin = matches!(u, 0x0000..=0x024F | 0x2000..=0x206F | 0x20AC | 0x03C0 | 0x2190..=0x2193 | 0x2212 | 0x221A | 0x221E | 0x2260 | 0x2264 | 0x2265 | 0xFB01 | 0xFB02 | 0xFEFF | 0xFFFD);
        if latin {
            return Some(FontPack::Latin);
        }
        match u {
            0x0590..=0x05FF | 0xFB1D..=0xFB4F => Some(FontPack::Hebrew),
            0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFE => Some(FontPack::Arabic),
            0x0250..=0x052F | 0x1C80..=0x1C8F | 0x1D00..=0x1DFF | 0x1E00..=0x1FFF | 0x2070..=0x218F | 0x2194..=0x23FF | 0x2460..=0x25FF
            | 0x2C60..=0x2C7F | 0x2DE0..=0x2DFF | 0xA640..=0xA69F | 0xA720..=0xA7FF => Some(FontPack::Extended),
            _ => None,
        }
    }
}

/// Écriture (ISO 15924) d'un caractère qu'aucun paquet ne couvre : la coquille Web charge alors
/// une police de repli (ex. Noto Sans CJK pour `Hani`, une police d'émojis pour `Zsye`).
pub fn external_script_of(c: char) -> Option<&'static str> {
    let u = c as u32;
    Some(match u {
        0x3040..=0x309F => "Hira",
        0x30A0..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F => "Kana",
        0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF => "Hang",
        0x2E80..=0x2FDF | 0x3000..=0x303F | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFF65 | 0x20000..=0x3FFFF => "Hani",
        0x0E00..=0x0E7F => "Thai",
        0x0900..=0x097F => "Deva",
        0x0980..=0x09FF => "Beng",
        0x0B80..=0x0BFF => "Taml",
        0x10A0..=0x10FF => "Geor",
        0x0530..=0x058F => "Armn",
        0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0xFE0F => "Zsye",
        _ => return None,
    })
}

// ------------------------------------------------- registre global (exécution)

#[derive(Clone)]
struct RegisteredFont {
    data: Blob<u8>,
    family: Option<String>,
    scripts: Vec<Script>,
}

struct Registry {
    fonts: Vec<RegisteredFont>,
    generation: u64,
    packs: Vec<FontPack>,
    pack_data: Vec<(FontPack, Blob<u8>)>,
}

static REGISTRY: Mutex<Registry> = Mutex::new(Registry { fonts: Vec::new(), generation: 0, packs: Vec::new(), pack_data: Vec::new() });

fn registry() -> std::sync::MutexGuard<'static, Registry> {
    REGISTRY.lock().unwrap_or_else(|e| e.into_inner())
}

/// Résultat d'un enregistrement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontRegistration {
    /// Familles lues dans le fichier (vide si le fichier n'est pas une police lisible).
    pub families: Vec<String>,
    /// Nouvelle génération (inchangée si rien n'a été enregistré).
    pub generation: u64,
}

impl FontRegistration {
    /// Vrai si la police a été acceptée.
    pub fn ok(&self) -> bool {
        !self.families.is_empty()
    }
}

/// Noms de famille d'un fichier TTF/OTF/TTC (vide s'il est illisible).
fn family_names_of(data: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let n = swash::FontDataRef::new(data).map_or(0, |d| d.len());
    for i in 0..n {
        let Some(f) = swash::FontRef::from_index(data, i) else { continue };
        if let Some(name) = f.localized_strings().find_by_id(swash::StringId::Family, None) {
            let s: String = name.chars().collect();
            if !out.contains(&s) {
                out.push(s);
            }
        }
    }
    out
}

fn register_impl(data: Vec<u8>, family: Option<String>, scripts: &[&str], pack: Option<FontPack>) -> FontRegistration {
    let mut families = family_names_of(&data);
    let mut reg = registry();
    if families.is_empty() {
        return FontRegistration { families, generation: reg.generation };
    }
    if let Some(f) = &family {
        families = vec![f.clone()];
    }
    let blob = Blob::from(data);
    let scripts = scripts.iter().filter_map(|s| Script::parse(s).ok()).collect();
    reg.fonts.push(RegisteredFont { data: blob.clone(), family, scripts });
    if let Some(p) = pack {
        if !reg.packs.contains(&p) {
            reg.packs.push(p);
        }
        reg.pack_data.push((p, blob));
    }
    reg.generation += 1;
    FontRegistration { families, generation: reg.generation }
}

/// Enregistre une police (TTF/OTF/TTC) pour tous les moteurs du processus, sous le nom de
/// famille du fichier (« Inter Variable » est rattaché à « Inter »).
pub fn register_font(data: Vec<u8>) -> FontRegistration {
    let family = family_names_of(&data).first().filter(|f| f.as_str() == "Inter Variable").map(|_| "Inter".to_owned());
    register_impl(data, family, &[], None)
}

/// Enregistre un fichier d'un paquet ([`FontPack::files`]) : famille et écritures de repli du
/// paquet. Appeler une fois par fichier (romain puis italique).
pub fn register_pack_font(pack: FontPack, data: Vec<u8>) -> FontRegistration {
    register_impl(data, Some(pack.family().to_owned()), pack.scripts(), Some(pack))
}

/// Enregistre une police de repli pour des écritures ISO 15924 (Web : `["Hani", "Hira",
/// "Kana"]` pour une police CJK, `["Zsye"]` pour les émojis). Elle est aussi ajoutée en fin de
/// toutes les piles génériques.
pub fn register_fallback_font(data: Vec<u8>, scripts: &[&str]) -> FontRegistration {
    register_impl(data, None, scripts, None)
}

/// Génération des polices : change à chaque enregistrement (redessiner, recalculer).
pub fn fonts_generation() -> u64 {
    registry().generation
}

/// Vrai si les polices sont incluses dans le binaire.
pub const fn embedded_fonts() -> bool {
    cfg!(feature = "embedded-fonts")
}

/// Vrai si le paquet est disponible (embarqué ou enregistré).
pub fn pack_ready(pack: FontPack) -> bool {
    if embedded_fonts() && (pack != FontPack::Math || cfg!(feature = "math")) {
        return true;
    }
    registry().packs.contains(&pack)
}

/// Vrai quand le texte peut s'afficher avec ses vraies métriques : paquet `latin` disponible.
/// À tester avant un export PDF (sinon les glyphes seraient ceux du repli minimal).
pub fn fonts_ready() -> bool {
    pack_ready(FontPack::Latin)
}

/// Paquets nécessaires à un texte et pas encore chargés (à demander à la coquille). `code` :
/// le texte contient du code (ajoute `mono`).
pub fn missing_packs(text: &str, code: bool) -> Vec<FontPack> {
    let mut need: Vec<FontPack> = Vec::new();
    if !text.is_empty() {
        need.push(FontPack::Latin);
    }
    if code {
        need.push(FontPack::Mono);
    }
    for c in text.chars() {
        if let Some(p) = FontPack::for_char(c) {
            if !need.contains(&p) {
                need.push(p);
            }
        }
    }
    need.sort();
    need.retain(|p| !pack_ready(*p));
    need
}

/// Écritures d'un texte qu'aucun paquet ne couvre (voir [`external_script_of`]).
pub fn external_scripts(text: &str) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = Vec::new();
    for c in text.chars() {
        if let Some(s) = external_script_of(c) {
            if !v.contains(&s) {
                v.push(s);
            }
        }
    }
    v
}

/// Données d'un paquet enregistré (premier fichier romain) — police mathématique de Typst.
#[cfg_attr(any(feature = "embedded-fonts", not(feature = "math")), allow(dead_code))]
pub(crate) fn pack_font_data(pack: FontPack) -> Option<Blob<u8>> {
    registry().pack_data.iter().find(|(p, _)| *p == pack).map(|(_, b)| b.clone())
}

/// Manifeste JSON des paquets du Web : identifiant, famille, fichiers (chemins relatifs à
/// `engine/crates/nb-text/fonts/`), écritures, requis.
pub fn web_pack_manifest() -> String {
    let packs: Vec<serde_json::Value> = FontPack::ALL
        .iter()
        .map(|p| {
            serde_json::json!({
                "id": p.id(),
                "family": p.family(),
                "required": *p == FontPack::Latin,
                "files": p.files().iter().map(|f| serde_json::json!({ "path": f.path, "italic": f.italic })).collect::<Vec<_>>(),
                "scripts": p.scripts(),
            })
        })
        .collect();
    serde_json::to_string_pretty(&serde_json::json!({ "fallback": "web/DowzeNoteFallback.ttf (inclus dans le module)", "packs": packs })).unwrap_or_default()
}

// ------------------------------------------------------------------ base

/// Options de construction.
#[derive(Clone, Copy, Debug)]
pub struct FontOptions {
    /// Charger les polices du système (repli CJK / émojis, polices installées).
    pub system_fonts: bool,
    /// Enregistrer les polices incluses dans le binaire (embarquées, ou le repli minimal sans
    /// `embedded-fonts`).
    pub bundled_fonts: bool,
}

impl Default for FontOptions {
    fn default() -> Self {
        FontOptions { system_fonts: cfg!(feature = "system-fonts") && !cfg!(target_arch = "wasm32"), bundled_fonts: true }
    }
}

impl FontOptions {
    /// Uniquement les polices incluses et enregistrées : rendu identique sur toutes les
    /// machines (tests, étiquettes, export).
    pub fn deterministic() -> Self {
        FontOptions { system_fonts: false, bundled_fonts: true }
    }
}

/// Base de polices et contexte de mise en page partagés (un par application ou par fil).
pub struct FontSystem {
    pub(crate) font_cx: FontContext,
    pub(crate) layout_cx: LayoutContext<SpanBrush>,
    stacks: HashMap<String, Arc<str>>,
    options: FontOptions,
    /// Nombre de polices du registre global déjà appliquées.
    synced: usize,
    /// Familles de repli enregistrées par écriture (registre global).
    extra_fallbacks: Vec<(Script, FamilyId)>,
    appended: HashSet<([u8; 4], FamilyId)>,
}

impl std::fmt::Debug for FontSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FontSystem").field("options", &self.options).field("synced", &self.synced).finish_non_exhaustive()
    }
}

impl Default for FontSystem {
    fn default() -> Self {
        Self::new(FontOptions::default())
    }
}

impl FontSystem {
    /// Crée la base de polices (polices incluses + registre global).
    pub fn new(options: FontOptions) -> Self {
        let collection = Collection::new(CollectionOptions { shared: false, system_fonts: options.system_fonts });
        let mut fs = FontSystem {
            font_cx: FontContext { collection, source_cache: SourceCache::default() },
            layout_cx: LayoutContext::new(),
            stacks: HashMap::new(),
            options,
            synced: 0,
            extra_fallbacks: Vec::new(),
            appended: HashSet::new(),
        };
        if options.bundled_fonts {
            for f in bundled_fonts() {
                // Inter 4 se nomme « Inter Variable » : on l'enregistre sous « Inter ».
                let ov = f.family.map(|name| FontInfoOverride { family_name: Some(name), ..Default::default() });
                fs.font_cx.collection.register_fonts(Blob::new(Arc::new(f.data)), ov);
            }
            #[cfg(not(feature = "embedded-fonts"))]
            {
                let ov = FontInfoOverride { family_name: Some(FALLBACK_FAMILY), ..Default::default() };
                fs.font_cx.collection.register_fonts(Blob::new(Arc::new(FALLBACK_FONT)), Some(ov));
            }
        }
        fs.sync();
        fs.configure_fallbacks();
        fs
    }

    /// Options utilisées.
    pub fn options(&self) -> FontOptions {
        self.options
    }

    /// Applique les polices enregistrées depuis le dernier appel ([`register_pack_font`]…).
    /// Renvoie vrai si la base a changé (les mises en page en cache sont alors périmées).
    pub fn sync(&mut self) -> bool {
        let fresh: Vec<RegisteredFont> = {
            let reg = registry();
            if reg.fonts.len() <= self.synced {
                return false;
            }
            reg.fonts[self.synced..].to_vec()
        };
        self.synced += fresh.len();
        for f in fresh {
            let ov = f.family.as_deref().map(|name| FontInfoOverride { family_name: Some(name), ..Default::default() });
            let added = self.font_cx.collection.register_fonts(f.data, ov);
            for (id, _) in &added {
                for s in &f.scripts {
                    self.extra_fallbacks.push((*s, *id));
                }
                if f.family.is_none() && !f.scripts.is_empty() {
                    // Repli d'écriture (CJK, émojis) : aussi en fin des piles génériques.
                    self.extra_fallbacks.push((Script::from_bytes(*b"Zzzz"), *id));
                }
            }
        }
        self.stacks.clear();
        self.configure_fallbacks();
        true
    }

    fn add_fallback(&mut self, script: [u8; 4], id: FamilyId) {
        if self.appended.insert((script, id)) {
            self.font_cx.collection.append_fallbacks(FallbackKey::from(Script::from_bytes(script)), [id].into_iter());
        }
    }

    fn configure_fallbacks(&mut self) {
        let c = &mut self.font_cx.collection;
        let inter = c.family_id("Inter");
        let inter_ext = c.family_id("Inter Extended");
        let fallback = c.family_id(FALLBACK_FAMILY);
        let mono = c.family_id(MONO_FONT_FAMILY);
        let arabic = c.family_id("Noto Sans Arabic");
        let hebrew = c.family_id("Noto Sans Hebrew");
        let generic_extra: Vec<FamilyId> =
            self.extra_fallbacks.iter().filter(|(s, _)| s.to_bytes() == *b"Zzzz").map(|(_, id)| *id).collect();
        let sans: Vec<FamilyId> = inter.into_iter().chain(inter_ext).chain(fallback).collect();
        if !sans.is_empty() {
            // Sans système (Web, tests), toutes les familles génériques retombent sur Inter.
            let generics: &[GenericFamily] = if self.options.system_fonts {
                &[GenericFamily::SansSerif, GenericFamily::SystemUi, GenericFamily::UiSansSerif]
            } else {
                &[
                    GenericFamily::SansSerif,
                    GenericFamily::SystemUi,
                    GenericFamily::UiSansSerif,
                    GenericFamily::Serif,
                    GenericFamily::Cursive,
                    GenericFamily::Fantasy,
                ]
            };
            for g in generics {
                let mut list = sans.clone();
                if !self.options.system_fonts {
                    list.extend(arabic);
                    list.extend(hebrew);
                    list.extend(generic_extra.iter().copied());
                }
                c.set_generic_families(*g, list.into_iter());
            }
        }
        let mut mono_list: Vec<FamilyId> = mono.into_iter().collect();
        if !self.options.system_fonts {
            mono_list.extend(sans.iter().copied());
        }
        if !mono_list.is_empty() {
            c.set_generic_families(GenericFamily::Monospace, mono_list.clone().into_iter());
            c.set_generic_families(GenericFamily::UiMonospace, mono_list.into_iter());
        }
        let arab: Vec<FamilyId> = arabic.into_iter().chain(self.extra_fallbacks.iter().filter(|(s, _)| s.to_bytes() == *b"Arab").map(|(_, id)| *id)).collect();
        if !arab.is_empty() {
            c.set_fallbacks(FallbackKey::from(Script::from_bytes(*b"Arab")), arab.into_iter());
        }
        let hebr: Vec<FamilyId> = hebrew.into_iter().chain(self.extra_fallbacks.iter().filter(|(s, _)| s.to_bytes() == *b"Hebr").map(|(_, id)| *id)).collect();
        if !hebr.is_empty() {
            c.set_fallbacks(FallbackKey::from(Script::from_bytes(*b"Hebr")), hebr.into_iter());
        }
        // Repli de base pour l'écriture latine et commune.
        for s in [*b"Latn", *b"Zyyy", *b"Zinh", *b"Grek", *b"Cyrl"] {
            for id in sans.clone() {
                self.add_fallback(s, id);
            }
        }
        // Replis d'écriture enregistrés (CJK, émojis…).
        for (s, id) in self.extra_fallbacks.clone() {
            let b = s.to_bytes();
            if b != *b"Zzzz" && b != *b"Arab" && b != *b"Hebr" {
                self.add_fallback(b, id);
            }
        }
    }

    /// Enregistre une police dans **cette** base seulement (TTF/OTF/TTC) ; renvoie les
    /// familles ajoutées. Pour tous les moteurs du processus, utiliser [`register_font`].
    pub fn register_font(&mut self, data: Vec<u8>) -> Vec<String> {
        let added = self.font_cx.collection.register_fonts(Blob::from(data), None);
        let ids: Vec<_> = added.iter().map(|(id, _)| *id).collect();
        let names = ids.iter().filter_map(|id| self.font_cx.collection.family_name(*id).map(str::to_owned)).collect();
        self.stacks.clear();
        names
    }

    /// Ajoute une famille de repli pour une écriture ISO 15924 (ex. `"Hani"`, `"Zsye"` pour les
    /// émojis) — utile sur le Web où il n'y a pas de repli système.
    pub fn add_script_fallback(&mut self, script: &str, family: &str) -> bool {
        let (Ok(script), Some(id)) = (Script::parse(script), self.font_cx.collection.family_id(family)) else {
            return false;
        };
        self.font_cx.collection.append_fallbacks(FallbackKey::from(script), [id].into_iter())
    }

    /// Familles connues (embarquées + système).
    pub fn family_names(&mut self) -> Vec<String> {
        let mut v: Vec<String> = self.font_cx.collection.family_names().map(str::to_owned).collect();
        v.sort();
        v.dedup();
        v
    }

    /// Vrai si la famille est disponible.
    pub fn has_family(&mut self, name: &str) -> bool {
        self.font_cx.collection.family_id(name).is_some()
    }

    /// Pile CSS d'une famille de la liste Desktop, avec des remplaçants métriquement proches
    /// (Liberation, Arimo, Carlito…) puis la famille générique.
    pub fn stack_for(&mut self, family: &str) -> Arc<str> {
        if let Some(s) = self.stacks.get(family) {
            return s.clone();
        }
        let s: Arc<str> = family_stack(family).into();
        self.stacks.insert(family.to_owned(), s.clone());
        s
    }
}

/// Pile CSS pour une famille (sans accès à la base).
pub fn family_stack(family: &str) -> String {
    let quoted = |f: &str| if f.contains(' ') { format!("\"{f}\"") } else { f.to_owned() };
    let tail = match family {
        "Arial" => "Helvetica, \"Liberation Sans\", Arimo, Inter, sans-serif",
        "Helvetica" => "\"Helvetica Neue\", Arial, \"Liberation Sans\", Inter, sans-serif",
        "Times New Roman" => "Times, \"Liberation Serif\", Tinos, serif",
        "Georgia" => "\"Times New Roman\", Times, serif",
        "Courier New" => "Courier, \"Liberation Mono\", Cousine, \"JetBrains Mono\", monospace",
        "Verdana" => "\"DejaVu Sans\", Inter, sans-serif",
        "Tahoma" => "Verdana, \"DejaVu Sans\", Inter, sans-serif",
        "Trebuchet MS" => "\"Lucida Grande\", Inter, sans-serif",
        "Comic Sans MS" => "\"Comic Neue\", \"Chalkboard SE\", cursive, sans-serif",
        "Calibri" => "Carlito, Inter, sans-serif",
        "JetBrains Mono" => "Menlo, Consolas, monospace",
        "Inter" => "sans-serif",
        _ => "Inter, sans-serif",
    };
    // Les polices d'émojis passent avant la famille générique : « ❤️ » (avec sélecteur de
    // variante) prend la forme couleur plutôt qu'un cœur noir d'une police de texte.
    let tail = tail.replace(
        "sans-serif",
        "\"Apple Color Emoji\", \"Segoe UI Emoji\", \"Noto Color Emoji\", sans-serif",
    );
    format!("{}, {tail}", quoted(family))
}

/// Identifiant stable d'une police dans les sorties (blob + indice dans la collection).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FontKey {
    /// Identifiant unique du blob.
    pub blob: u64,
    /// Indice de la police dans le fichier.
    pub index: u32,
}

impl FontKey {
    /// Clé d'une police parley.
    pub fn of(font: &FontData) -> Self {
        FontKey { blob: font.data.id(), index: font.index }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "embedded-fonts")]
    #[test]
    fn bundled_families_registered() {
        let mut fs = FontSystem::new(FontOptions::deterministic());
        for f in ["Inter", "JetBrains Mono", "Noto Sans Arabic", "Noto Sans Hebrew"] {
            assert!(fs.has_family(f), "{f} absente : {:?}", fs.family_names());
        }
        assert!(family_stack("Times New Roman").starts_with("\"Times New Roman\", Times"));
    }

    #[test]
    fn packs_cover_scripts() {
        assert_eq!(FontPack::for_char('é'), Some(FontPack::Latin));
        assert_eq!(FontPack::for_char('π'), Some(FontPack::Latin));
        assert_eq!(FontPack::for_char('Ж'), Some(FontPack::Extended));
        assert_eq!(FontPack::for_char('ש'), Some(FontPack::Hebrew));
        assert_eq!(FontPack::for_char('م'), Some(FontPack::Arabic));
        assert_eq!(FontPack::for_char('中'), None);
        assert_eq!(external_scripts("a中かな👍"), vec!["Hani", "Hira", "Zsye"]);
        for p in FontPack::ALL {
            assert_eq!(FontPack::from_id(p.id()), Some(p));
            for f in p.files() {
                let path = concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/").to_owned() + f.path;
                assert!(std::path::Path::new(&path).exists(), "{path}");
            }
        }
        assert!(web_pack_manifest().contains("\"latin\""));
        if embedded_fonts() {
            assert!(fonts_ready());
            assert!(missing_packs("Жш", true).is_empty());
        }
    }
}
