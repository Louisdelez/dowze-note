//! Analyse de ce qui demande l'ouverture de Dowze Note : ligne de commande du premier lancement,
//! arguments transmis par un second lancement ([`crate::instance`]), fichiers et URL
//! ouverts par l'OS ([`crate::macos::install_open_handler`]).
//!
//! Liens profonds (spec 46 §4.9) : `dowze-note://note/<id>[/<endroit>]`, hôte insensible à la
//! casse, `<id>` = UUID ou UUID « compact » de 16 à 22 caractères (`~0-9A-Za-z_`). Toute autre
//! URL `dowze-note://…` ramène simplement la fenêtre au premier plan ([`LaunchItem::Url`]).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::identity::OPENED_AT_LOGIN_ARG;

/// Origine d'une [`LaunchRequest`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaunchSource {
    /// Ligne de commande de ce processus.
    CommandLine,
    /// Arguments transmis par un second lancement.
    SecondInstance,
    /// Fichier ou URL ouverts par l'OS (Apple Events sous macOS).
    OsOpen,
}

/// Demande d'ouverture. Vide (aucun élément) = ramener Dowze Note au premier plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchRequest {
    /// Notes, URL et fichiers à ouvrir, dans l'ordre.
    pub items: Vec<LaunchItem>,
    /// Lancé par l'OS à l'ouverture de session ([`OPENED_AT_LOGIN_ARG`]) : démarrer sans
    /// fenêtre.
    pub opened_at_login: bool,
    /// Origine.
    pub source: LaunchSource,
}

impl LaunchRequest {
    /// Rien à ouvrir : seulement activer l'app.
    pub fn is_activation_only(&self) -> bool {
        self.items.is_empty()
    }
}

/// Élément à ouvrir.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaunchItem {
    /// `dowze-note://note/<id>[/<endroit>]`.
    Note(NoteLink),
    /// Autre URL du schéma de Dowze Note (activer l'app).
    Url(String),
    /// Fichier (chemin absolu si le répertoire courant de l'émetteur est connu).
    File(OpenFile),
}

/// Lien vers une note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteLink {
    /// UUID (minuscules) ou UUID compact (tel quel).
    pub id: String,
    /// Suite du chemin après l'id (endroit dans la note), sans `/` initial.
    pub rest: Option<String>,
}

/// Fichier à ouvrir.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenFile {
    /// Chemin.
    pub path: PathBuf,
    /// Type déduit de l'extension.
    pub kind: FileKind,
}

/// Type de fichier reconnu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FileKind {
    /// Note `.ntb`.
    Ntb,
    /// Document PDF.
    Pdf,
    /// Autre (l'app décide : import d'image, refus…).
    Other,
}

impl FileKind {
    /// Type d'après l'extension (insensible à la casse).
    pub fn from_path(path: &Path) -> FileKind {
        match path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
            Some("ntb") => FileKind::Ntb,
            Some("pdf") => FileKind::Pdf,
            _ => FileKind::Other,
        }
    }
}

/// Analyse des arguments **sans** `argv[0]`. Les options (`-x`, `--x`) sont ignorées sauf
/// [`OPENED_AT_LOGIN_ARG`] ; `-psn_…` (anciens lancements Finder) aussi. Les chemins relatifs
/// sont résolus par rapport à `cwd`.
pub fn parse_args<I, S>(args: I, cwd: Option<&Path>, scheme: &str, source: LaunchSource) -> LaunchRequest
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut req = LaunchRequest { items: Vec::new(), opened_at_login: false, source };
    let mut options_done = false;
    for arg in args {
        let arg = arg.as_ref();
        if arg.is_empty() {
            continue;
        }
        if !options_done && arg.starts_with('-') {
            if arg == "--" {
                options_done = true;
            } else if arg == OPENED_AT_LOGIN_ARG {
                req.opened_at_login = true;
            }
            continue;
        }
        if let Some(item) = parse_url(arg, scheme) {
            req.items.push(item);
        } else if looks_like_url(arg) {
            log::info!("dowze-note-sys: URL ignorée (schéma inconnu) : {arg}");
        } else {
            let mut path = PathBuf::from(arg);
            if path.is_relative() {
                if let Some(cwd) = cwd {
                    path = cwd.join(path);
                }
            }
            req.items.push(LaunchItem::File(OpenFile { kind: FileKind::from_path(&path), path }));
        }
    }
    req
}

/// `scheme:` suivi de quelque chose, avec un schéma RFC 3986 d'au moins 2 caractères (pour ne
/// pas confondre `C:\…` avec une URL).
fn looks_like_url(s: &str) -> bool {
    match s.find(':') {
        Some(i) if i >= 2 => {
            let scheme = &s[..i];
            scheme.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
        }
        _ => false,
    }
}

/// URL du schéma de Dowze Note ou `file://`. `None` pour toute autre URL ou un simple chemin.
pub fn parse_url(url: &str, scheme: &str) -> Option<LaunchItem> {
    if let Some(rest) = strip_prefix_ci(url, "file://") {
        return file_url_to_path(rest).map(|path| LaunchItem::File(OpenFile { kind: FileKind::from_path(&path), path }));
    }
    let after_scheme = strip_prefix_ci(url, scheme)?.strip_prefix(':')?;
    Some(match parse_note_link_after_scheme(after_scheme) {
        Some(link) => LaunchItem::Note(link),
        None => LaunchItem::Url(url.to_string()),
    })
}

/// `dowze-note://note/<id>[/…]` → [`NoteLink`].
pub fn parse_note_link(url: &str, scheme: &str) -> Option<NoteLink> {
    parse_note_link_after_scheme(strip_prefix_ci(url, scheme)?.strip_prefix(':')?)
}

fn parse_note_link_after_scheme(s: &str) -> Option<NoteLink> {
    let s = s.strip_prefix("//")?;
    let s = s.split(['?', '#']).next().unwrap_or("");
    let (host, path) = s.split_once('/')?;
    if !host.eq_ignore_ascii_case("note") {
        return None;
    }
    let (id, rest) = match path.split_once('/') {
        Some((id, rest)) => (id, Some(rest)),
        None => (path, None),
    };
    let id = percent_decode(id)?;
    let id = if is_uuid(&id) {
        id.to_ascii_lowercase()
    } else if is_compact_id(&id) {
        id
    } else {
        return None;
    };
    let rest = rest.map(|r| r.trim_matches('/')).filter(|r| !r.is_empty()).map(str::to_string);
    Some(NoteLink { id, rest })
}

fn is_uuid(s: &str) -> bool {
    s.len() == 36
        && s.char_indices().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        })
}

fn is_compact_id(s: &str) -> bool {
    (16..=22).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '~' || c == '_')
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    (s.len() >= prefix.len() && s.is_char_boundary(prefix.len()) && s[..prefix.len()].eq_ignore_ascii_case(prefix))
        .then(|| &s[prefix.len()..])
}

/// Partie après `file://` → chemin local (hôte vide ou `localhost` seulement).
fn file_url_to_path(rest: &str) -> Option<PathBuf> {
    let i = rest.find('/')?;
    let (host, path) = (&rest[..i], &rest[i..]);
    if !(host.is_empty() || host.eq_ignore_ascii_case("localhost")) {
        return None;
    }
    let path = path.split(['?', '#']).next().unwrap_or("");
    let decoded = percent_decode(path)?;
    // file:///C:/dossier → C:/dossier
    let b = decoded.as_bytes();
    let decoded = if b.len() >= 3 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' {
        decoded[1..].to_string()
    } else {
        decoded
    };
    Some(PathBuf::from(decoded))
}

/// Décodage `%XX` (UTF-8). `None` si une séquence est invalide.
pub(crate) fn percent_decode(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = bytes.get(i + 1..i + 3)?;
            let hex = std::str::from_utf8(hex).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Encodage `%XX` de tout ce qui n'est pas non réservé (RFC 3986) ni dans `keep`.
pub(crate) fn percent_encode(s: &str, keep: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) || keep.as_bytes().contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const UUID: &str = "3F2504E0-4F89-41D3-9A0C-0305E82C3301";

    fn note(id: &str, rest: Option<&str>) -> LaunchItem {
        LaunchItem::Note(NoteLink { id: id.into(), rest: rest.map(Into::into) })
    }

    #[test]
    fn note_links() {
        let lower = UUID.to_ascii_lowercase();
        assert_eq!(parse_url(&format!("dowze-note://note/{UUID}"), "dowze-note"), Some(note(&lower, None)));
        assert_eq!(parse_url(&format!("DOWZE-NOTE://NoTe/{UUID}/page/3?x=1"), "dowze-note"), Some(note(&lower, Some("page/3"))));
        assert_eq!(parse_url(&format!("dowze-note://note/{UUID}/"), "dowze-note"), Some(note(&lower, None)));
        assert_eq!(parse_url("dowze-note://note/AbC~_0123456789xy", "dowze-note"), Some(note("AbC~_0123456789xy", None)));
        // trop court, caractère interdit, autre hôte → simple activation
        for url in ["dowze-note://note/abc", "dowze-note://note/abc!defghijklmnopq", "dowze-note://folder/x", "dowze-note://"] {
            assert_eq!(parse_url(url, "dowze-note"), Some(LaunchItem::Url(url.into())), "{url}");
        }
        assert_eq!(parse_url("https://example.com", "dowze-note"), None);
        assert_eq!(parse_url("encrex://note/x", "dowze-note"), None);
        assert!(parse_note_link(&format!("dowze-note://note/{UUID}#top"), "dowze-note").is_some());
    }

    #[test]
    fn file_urls() {
        let item = parse_url("file:///Users/moi/Mes%20notes/cours.NTB", "dowze-note").unwrap();
        assert_eq!(
            item,
            LaunchItem::File(OpenFile { path: "/Users/moi/Mes notes/cours.NTB".into(), kind: FileKind::Ntb })
        );
        let item = parse_url("file://localhost/C:/docs/a.pdf", "dowze-note").unwrap();
        assert_eq!(item, LaunchItem::File(OpenFile { path: "C:/docs/a.pdf".into(), kind: FileKind::Pdf }));
        assert_eq!(parse_url("file://serveur/partage/a.pdf", "dowze-note"), None);
        assert_eq!(parse_url("file:///bad%zz", "dowze-note"), None);
    }

    #[test]
    fn args() {
        let cwd = Path::new("/home/moi");
        let req = parse_args(
            ["--opened-at-login", "-psn_0_1234", "doc.pdf", "/abs/n.ntb", "dowze-note://note/0123456789abcdefgh", "mailto:x@y", "--", "-bizarre.png"],
            Some(cwd),
            "dowze-note",
            LaunchSource::CommandLine,
        );
        assert!(req.opened_at_login);
        assert_eq!(
            req.items,
            vec![
                LaunchItem::File(OpenFile { path: "/home/moi/doc.pdf".into(), kind: FileKind::Pdf }),
                LaunchItem::File(OpenFile { path: "/abs/n.ntb".into(), kind: FileKind::Ntb }),
                note("0123456789abcdefgh", None),
                LaunchItem::File(OpenFile { path: "/home/moi/-bizarre.png".into(), kind: FileKind::Other }),
            ]
        );
        let empty = parse_args(Vec::<String>::new(), None, "dowze-note", LaunchSource::SecondInstance);
        assert!(empty.is_activation_only() && !empty.opened_at_login);
    }

    #[test]
    fn windows_drive_paths_are_not_urls() {
        assert!(!looks_like_url(r"C:\Users\moi\a.ntb"));
        assert!(looks_like_url("mailto:x"));
        let req = parse_args([r"C:\Users\moi\a.ntb"], None, "dowze-note", LaunchSource::CommandLine);
        assert!(matches!(&req.items[0], LaunchItem::File(f) if f.kind == FileKind::Ntb));
    }

    #[test]
    fn percent_roundtrip() {
        let s = "a b|c%d/é";
        assert_eq!(percent_decode(&percent_encode(s, "")).unwrap(), s);
        assert_eq!(percent_encode("a/b c", "/"), "a/b%20c");
        assert_eq!(percent_decode("%4"), None);
    }
}
