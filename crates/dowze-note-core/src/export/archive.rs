//! Archive native `.dowzenote` : un zip contenant `note.json` (sans les données
//! binaires), `assets/<id>.<ext>` et `manifest.json`. Lisible sans Dowze Note :
//! les audios et images sont des fichiers standard.

use crate::model::{Asset, Library, Note};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;

#[derive(Debug, Serialize, Deserialize)]
struct Manifest {
    format: String,
    version: u32,
    note_id: String,
    title: String,
    assets: Vec<AssetEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct AssetEntry {
    id: String,
    mime: String,
    name: String,
    path: String,
    width: u32,
    height: u32,
}

pub fn ext_for_mime(mime: &str) -> &'static str {
    match mime {
        m if m.contains("png") => "png",
        m if m.contains("jpeg") || m.contains("jpg") => "jpg",
        m if m.contains("gif") => "gif",
        m if m.contains("webp") => "webp",
        m if m.contains("svg") => "svg",
        m if m.contains("pdf") => "pdf",
        m if m.contains("webm") => "webm",
        m if m.contains("ogg") => "ogg",
        m if m.contains("mp4") || m.contains("m4a") || m.contains("aac") => "m4a",
        m if m.contains("wav") => "wav",
        m if m.contains("mpeg") => "mp3",
        _ => "bin",
    }
}

fn write_note_into<W: Write + std::io::Seek>(zip: &mut zip::ZipWriter<W>, note: &Note, prefix: &str) -> Result<()> {
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut light = note.clone();
    let mut entries = Vec::new();
    for (id, a) in &note.assets {
        let path = format!("assets/{}.{}", id, ext_for_mime(&a.mime));
        // Les médias déjà compressés sont stockés tels quels.
        let o = if a.mime.starts_with("audio") || a.mime.contains("jpeg") || a.mime.contains("png") { stored } else { opts };
        zip.start_file(format!("{prefix}{path}"), o)?;
        zip.write_all(&a.bytes())?;
        entries.push(AssetEntry { id: id.clone(), mime: a.mime.clone(), name: a.name.clone(), path, width: a.width, height: a.height });
    }
    for a in light.assets.values_mut() {
        a.data_b64.clear();
    }
    zip.start_file(format!("{prefix}note.json"), opts)?;
    zip.write_all(serde_json::to_string_pretty(&light)?.as_bytes())?;
    let manifest = Manifest { format: "dowze-note-note".into(), version: 1, note_id: note.id.clone(), title: note.title.clone(), assets: entries };
    zip.start_file(format!("{prefix}manifest.json"), opts)?;
    zip.write_all(serde_json::to_string_pretty(&manifest)?.as_bytes())?;
    Ok(())
}

/// Écrit une note dans une archive `.dowzenote`.
pub fn write_archive(note: &Note) -> Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    write_note_into(&mut zip, note, "")?;
    Ok(zip.finish()?.into_inner())
}

/// Sauvegarde complète de la bibliothèque : `library.json` + un dossier par note.
pub fn write_library_archive(lib: &Library, notes: &[Note]) -> Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("library.json", opts)?;
    zip.write_all(serde_json::to_string_pretty(lib)?.as_bytes())?;
    for n in notes {
        write_note_into(&mut zip, n, &format!("notes/{}/", n.id))?;
    }
    Ok(zip.finish()?.into_inner())
}

fn read_note_from<R: Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>, prefix: &str) -> Result<Note> {
    let mut json = String::new();
    zip.by_name(&format!("{prefix}note.json"))?.read_to_string(&mut json)?;
    let mut note: Note = serde_json::from_str(&json)?;
    let mut manifest_s = String::new();
    let manifest: Option<Manifest> = match zip.by_name(&format!("{prefix}manifest.json")) {
        Ok(mut f) => {
            f.read_to_string(&mut manifest_s)?;
            serde_json::from_str(&manifest_s).ok()
        }
        Err(_) => None,
    };
    let paths: Vec<(String, String)> = match &manifest {
        Some(m) => m.assets.iter().map(|a| (a.id.clone(), a.path.clone())).collect(),
        None => note.assets.iter().map(|(id, a)| (id.clone(), format!("assets/{}.{}", id, ext_for_mime(&a.mime)))).collect(),
    };
    for (id, path) in paths {
        let mut buf = Vec::new();
        if let Ok(mut f) = zip.by_name(&format!("{prefix}{path}")) {
            f.read_to_end(&mut buf)?;
        }
        if let Some(a) = note.assets.get_mut(&id) {
            let fresh = Asset::from_bytes(a.mime.clone(), a.name.clone(), &buf);
            a.data_b64 = fresh.data_b64;
        }
    }
    Ok(note)
}

/// Lit une archive `.dowzenote` (une note) ou une sauvegarde de bibliothèque.
/// Renvoie la bibliothèque éventuelle et les notes contenues.
pub fn read_archive(bytes: &[u8]) -> Result<(Option<Library>, Vec<Note>)> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
    if zip.by_name("note.json").is_ok() {
        return Ok((None, vec![read_note_from(&mut zip, "")?]));
    }
    let mut lib_s = String::new();
    zip.by_name("library.json").map_err(|_| Error::Other("archive Dowze Note inconnue".into()))?.read_to_string(&mut lib_s)?;
    let lib: Library = serde_json::from_str(&lib_s)?;
    let mut prefixes: Vec<String> = zip
        .file_names()
        .filter(|n| n.starts_with("notes/") && n.ends_with("/note.json"))
        .map(|n| n.trim_end_matches("note.json").to_string())
        .collect();
    prefixes.sort();
    let mut notes = Vec::new();
    for p in prefixes {
        notes.push(read_note_from(&mut zip, &p)?);
    }
    Ok((Some(lib), notes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paper::Paper;

    #[test]
    fn roundtrip() {
        let mut n = Note::new("Cours", Paper::default(), 5);
        let a = Asset::from_bytes("audio/webm", "rec.webm", b"fake audio bytes");
        let id = n.add_asset(a);
        n.recordings.push(crate::model::Recording { id: "r".into(), asset: id.clone(), started: 0, duration_ms: 10, title: String::new(), transcript: vec![] });
        let bytes = write_archive(&n).unwrap();
        let (lib, notes) = read_archive(&bytes).unwrap();
        assert!(lib.is_none());
        assert_eq!(notes[0].assets[&id].bytes(), b"fake audio bytes");
        assert_eq!(notes[0], n);

        let mut l = Library::default();
        l.upsert_meta(n.meta());
        let bytes = write_library_archive(&l, &[n.clone()]).unwrap();
        let (lib, notes) = read_archive(&bytes).unwrap();
        assert_eq!(lib.unwrap().notes.len(), 1);
        assert_eq!(notes.len(), 1);
    }
}
