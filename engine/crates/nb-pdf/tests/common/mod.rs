//! PDF de test **produits par notre propre code** (krilla + lopdf) : aucun PDF tiers dans le dépôt.
#![allow(dead_code)]

use std::path::PathBuf;

use krilla::action::{Action, LinkAction};
use krilla::annotation::{Annotation, LinkAnnotation, Target};
use krilla::color::rgb;
use krilla::destination::{Destination, XyzDestination};
use krilla::geom::{PathBuilder, Point, Rect};
use krilla::image::Image;
use krilla::num::NormalizedF32;
use krilla::outline::{Outline, OutlineNode};
use krilla::page::PageSettings;
use krilla::paint::{Fill, Stroke};
use krilla::text::{Font, TextDirection};
use krilla::Document;
use lopdf::{dictionary, Object, Stream};

pub fn font_bytes() -> Vec<u8> {
    std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fonts/Tuffy.ttf"))
        .expect("police de test")
}

pub fn font() -> Font {
    Font::new(font_bytes().into(), 0).expect("police")
}

pub fn fill(r: u8, g: u8, b: u8) -> Fill {
    Fill {
        paint: rgb::Color::new(r, g, b).into(),
        opacity: NormalizedF32::ONE,
        rule: Default::default(),
    }
}

pub fn rect_path(x: f32, y: f32, w: f32, h: f32) -> krilla::geom::Path {
    let mut pb = PathBuilder::new();
    pb.push_rect(Rect::from_xywh(x, y, w, h).unwrap());
    pb.finish().unwrap()
}

pub fn circle_path(cx: f32, cy: f32, r: f32) -> krilla::geom::Path {
    let k = 0.552_284_8 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(cx + r, cy);
    pb.cubic_to(cx + r, cy + k, cx + k, cy + r, cx, cy + r);
    pb.cubic_to(cx - k, cy + r, cx - r, cy + k, cx - r, cy);
    pb.cubic_to(cx - r, cy - k, cx - k, cy - r, cx, cy - r);
    pb.cubic_to(cx + k, cy - r, cx + r, cy - k, cx + r, cy);
    pb.close();
    pb.finish().unwrap()
}

/// PNG RGBA de `w × h` : dégradé et damier (pour les images).
pub fn gradient_png(w: u32, h: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let check = ((x / 8) + (y / 8)) % 2 == 0;
            data.extend_from_slice(&[
                (x * 255 / w.max(1)) as u8,
                (y * 255 / h.max(1)) as u8,
                if check { 200 } else { 60 },
                255,
            ]);
        }
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&data).unwrap();
    }
    out
}

fn text(
    surface: &mut krilla::surface::Surface<'_>,
    font: &Font,
    x: f32,
    y: f32,
    size: f32,
    s: &str,
) {
    surface.draw_text(
        Point::from_xy(x, y),
        font.clone(),
        size,
        s,
        false,
        TextDirection::Auto,
    );
}

/// Document de 3 pages : texte, formes, image, liens, plan à deux niveaux ; la page 2 est en
/// paysage avec `/Rotate 90` et une CropBox plus petite que la MediaBox (posées par lopdf).
pub fn sample_pdf() -> Vec<u8> {
    let font = font();
    let mut doc = Document::new();
    // Page 1 — Letter.
    {
        let mut page = doc.start_page_with(PageSettings::from_wh(612.0, 792.0).unwrap());
        let mut s = page.surface();
        s.set_fill(Some(fill(20, 20, 20)));
        text(&mut s, &font, 72.0, 100.0, 28.0, "Dowze Note: page un");
        text(
            &mut s,
            &font,
            72.0,
            140.0,
            14.0,
            "Bonjour le monde, ceci est un essai.",
        );
        text(
            &mut s,
            &font,
            72.0,
            160.0,
            14.0,
            "Deuxieme ligne de texte pour la recherche.",
        );
        s.set_fill(Some(fill(220, 40, 40)));
        s.draw_path(&rect_path(72.0, 200.0, 200.0, 120.0));
        s.set_fill(Some(fill(40, 90, 220)));
        s.draw_path(&circle_path(420.0, 260.0, 60.0));
        s.set_fill(None);
        s.set_stroke(Some(Stroke {
            paint: rgb::Color::new(0, 140, 60).into(),
            width: 6.0,
            ..Default::default()
        }));
        let mut pb = PathBuilder::new();
        pb.move_to(72.0, 380.0);
        pb.cubic_to(200.0, 300.0, 350.0, 460.0, 540.0, 380.0);
        s.draw_path(&pb.finish().unwrap());
        s.set_stroke(None);
        let img = Image::from_png(gradient_png(64, 48).into(), true).unwrap();
        s.push_transform(&krilla::geom::Transform::from_translate(72.0, 450.0));
        s.draw_image(img, krilla::geom::Size::from_wh(256.0, 192.0).unwrap());
        s.pop();
        s.set_fill(Some(fill(0, 0, 200)));
        text(&mut s, &font, 72.0, 700.0, 14.0, "Lien vers la page trois");
        text(&mut s, &font, 340.0, 700.0, 14.0, "Lien externe");
        s.finish();
        page.add_annotation(Annotation::new_link(
            LinkAnnotation::new(
                Rect::from_xywh(72.0, 686.0, 160.0, 18.0).unwrap(),
                Target::Destination(Destination::Xyz(XyzDestination::new(
                    2,
                    Point::from_xy(0.0, 100.0),
                ))),
            ),
            None,
        ));
        page.add_annotation(Annotation::new_link(
            LinkAnnotation::new(
                Rect::from_xywh(340.0, 686.0, 100.0, 18.0).unwrap(),
                Target::Action(Action::Link(LinkAction::new(
                    "https://example.org/dowze-note".into(),
                ))),
            ),
            None,
        ));
        page.finish();
    }
    // Page 2 — paysage A4 (tournée et recadrée ensuite).
    {
        let mut page = doc.start_page_with(PageSettings::from_wh(842.0, 595.0).unwrap());
        let mut s = page.surface();
        s.set_fill(Some(fill(250, 240, 200)));
        s.draw_path(&rect_path(0.0, 0.0, 842.0, 595.0));
        s.set_fill(Some(fill(20, 20, 20)));
        text(&mut s, &font, 100.0, 120.0, 32.0, "Page deux paysage");
        s.set_fill(Some(fill(120, 0, 160)));
        s.draw_path(&rect_path(100.0, 200.0, 300.0, 200.0));
        s.finish();
        page.finish();
    }
    // Page 3.
    {
        let mut page = doc.start_page_with(PageSettings::from_wh(612.0, 792.0).unwrap());
        let mut s = page.surface();
        s.set_fill(Some(fill(20, 20, 20)));
        text(&mut s, &font, 72.0, 120.0, 24.0, "Destination du lien");
        s.finish();
        page.finish();
    }
    let mut outline = Outline::new();
    let mut ch1 = OutlineNode::new(
        "Chapitre 1".into(),
        XyzDestination::new(0, Point::from_xy(0.0, 80.0)),
    )
    .with_open(true);
    ch1.push_child(OutlineNode::new(
        "Section 1.1".into(),
        XyzDestination::new(0, Point::from_xy(0.0, 190.0)),
    ));
    let mut ch2 = OutlineNode::new(
        "Chapitre 2 — paysage".into(),
        XyzDestination::new(1, Point::from_xy(0.0, 0.0)),
    );
    ch2.push_child(OutlineNode::new(
        "Annexe".into(),
        XyzDestination::new(2, Point::from_xy(0.0, 0.0)),
    ));
    outline.push_child(ch1);
    outline.push_child(ch2);
    doc.set_outline(outline);
    let bytes = doc.finish().unwrap();

    // Rotation et CropBox de la page 2 avec lopdf.
    let mut d = lopdf::Document::load_mem(&bytes).unwrap();
    let p2 = *d.get_pages().get(&2).unwrap();
    let page = d.get_object_mut(p2).unwrap().as_dict_mut().unwrap();
    page.set("Rotate", 90);
    page.set(
        "CropBox",
        vec![20.into(), 15.into(), 822.into(), 580.into()],
    );
    let mut out = Vec::new();
    d.save_to(&mut out).unwrap();
    out
}

/// `n` pages Letter : un titre, quelques lignes et formes par page.
pub fn big_pdf(n: usize) -> Vec<u8> {
    let font = font();
    let mut doc = Document::new();
    for i in 0..n {
        let mut page = doc.start_page_with(PageSettings::from_wh(612.0, 792.0).unwrap());
        let mut s = page.surface();
        s.set_fill(Some(fill(10, 10, 10)));
        text(&mut s, &font, 72.0, 90.0, 24.0, &format!("Page {}", i + 1));
        for l in 0..20 {
            text(
                &mut s,
                &font,
                72.0,
                130.0 + l as f32 * 18.0,
                12.0,
                "Le vif renard brun saute par-dessus le chien paresseux.",
            );
        }
        s.set_fill(Some(fill(((i * 37) % 255) as u8, 120, 200)));
        s.draw_path(&rect_path(72.0, 560.0, 468.0, 160.0));
        s.finish();
        page.finish();
    }
    doc.finish().unwrap()
}

fn ap_stream(d: &mut lopdf::Document, w: f32, h: f32, content: &str) -> lopdf::ObjectId {
    d.add_object(Stream::new(
        dictionary! { "Type" => "XObject", "Subtype" => "Form", "BBox" => vec![0.into(), 0.into(), w.into(), h.into()], "Resources" => dictionary! {} },
        content.as_bytes().to_vec(),
    ))
}

/// Formulaire : champ texte `nom`, case `accord`, radios `choix` (A, B), liste déroulante `pays`.
/// Valeurs initiales : nom = « Ada », accord décochée, choix = B, pays = Belgique.
pub fn form_pdf() -> Vec<u8> {
    let font = font();
    let mut doc = Document::new();
    {
        let mut page = doc.start_page_with(PageSettings::from_wh(612.0, 792.0).unwrap());
        let mut s = page.surface();
        s.set_fill(Some(fill(0, 0, 0)));
        text(&mut s, &font, 72.0, 90.0, 14.0, "Nom :");
        text(&mut s, &font, 72.0, 150.0, 14.0, "Accord :");
        text(&mut s, &font, 72.0, 210.0, 14.0, "Choix A / B :");
        text(&mut s, &font, 72.0, 270.0, 14.0, "Pays :");
        s.finish();
        page.finish();
    }
    let bytes = doc.finish().unwrap();
    let mut d = lopdf::Document::load_mem(&bytes).unwrap();
    let page_id = *d.get_pages().get(&1).unwrap();
    // y en espace utilisateur (bas de page = 0).
    let tx = d.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx", "T" => Object::string_literal("nom"),
        "Rect" => vec![180.into(), 690.into(), 420.into(), 712.into()], "P" => page_id, "F" => 4,
        "DA" => Object::string_literal("/Helv 12 Tf 0 g"), "V" => Object::string_literal("Ada"),
        "MK" => dictionary! { "BC" => vec![0.into()] },
    });
    let on = ap_stream(
        &mut d,
        16.0,
        16.0,
        "q 0 0 0 rg 3 3 10 10 re f Q 0 0 0 RG 0.5 0.5 15 15 re S",
    );
    let off = ap_stream(&mut d, 16.0, 16.0, "0 0 0 RG 0.5 0.5 15 15 re S");
    let cb = d.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "FT" => "Btn", "T" => Object::string_literal("accord"),
        "Rect" => vec![180.into(), 632.into(), 196.into(), 648.into()], "P" => page_id, "F" => 4,
        "V" => "Off", "AS" => "Off",
        "AP" => dictionary! { "N" => dictionary! { "Oui" => on, "Off" => off } },
    });
    let ron = ap_stream(
        &mut d,
        16.0,
        16.0,
        "q 0 0 0 rg 8 8 m 13 8 l 13 13 l 3 13 l 3 3 l 13 3 l h f Q 0 0 0 RG 0.5 0.5 15 15 re S",
    );
    let roff = ap_stream(&mut d, 16.0, 16.0, "0 0 0 RG 0.5 0.5 15 15 re S");
    let radio = d.new_object_id();
    let ra = d.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "Parent" => radio, "P" => page_id, "F" => 4,
        "Rect" => vec![200.into(), 572.into(), 216.into(), 588.into()], "AS" => "Off",
        "AP" => dictionary! { "N" => dictionary! { "A" => ron, "Off" => roff } },
    });
    let ron2 = ap_stream(
        &mut d,
        16.0,
        16.0,
        "q 0 0 0 rg 3 3 10 10 re f Q 0 0 0 RG 0.5 0.5 15 15 re S",
    );
    let roff2 = ap_stream(&mut d, 16.0, 16.0, "0 0 0 RG 0.5 0.5 15 15 re S");
    let rb = d.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "Parent" => radio, "P" => page_id, "F" => 4,
        "Rect" => vec![240.into(), 572.into(), 256.into(), 588.into()], "AS" => "B",
        "AP" => dictionary! { "N" => dictionary! { "B" => ron2, "Off" => roff2 } },
    });
    d.objects.insert(
        radio,
        Object::Dictionary(dictionary! {
            "FT" => "Btn", "Ff" => (1i64 << 15) | (1i64 << 14), "T" => Object::string_literal("choix"), "V" => "B",
            "Kids" => vec![ra.into(), rb.into()],
        }),
    );
    let ch = d.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "FT" => "Ch", "Ff" => 1i64 << 17, "T" => Object::string_literal("pays"),
        "Rect" => vec![180.into(), 512.into(), 360.into(), 532.into()], "P" => page_id, "F" => 4,
        "Opt" => vec![Object::string_literal("France"), Object::string_literal("Belgique"), Object::string_literal("Suisse")],
        "V" => Object::string_literal("Belgique"), "DA" => Object::string_literal("/Helv 12 Tf 0 g"),
    });
    let helv = d.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding" });
    let acro = d.add_object(dictionary! {
        "Fields" => vec![tx.into(), cb.into(), radio.into(), ch.into()],
        "DA" => Object::string_literal("/Helv 0 Tf 0 g"),
        "DR" => dictionary! { "Font" => dictionary! { "Helv" => helv } },
    });
    d.get_object_mut(page_id)
        .unwrap()
        .as_dict_mut()
        .unwrap()
        .set(
            "Annots",
            vec![tx.into(), cb.into(), ra.into(), rb.into(), ch.into()],
        );
    let root = d.trailer.get(b"Root").unwrap().as_reference().unwrap();
    d.get_object_mut(root)
        .unwrap()
        .as_dict_mut()
        .unwrap()
        .set("AcroForm", acro);
    let mut out = Vec::new();
    d.save_to(&mut out).unwrap();
    out
}

/// Chiffre un PDF (RC4 128 bits) avec un mot de passe utilisateur.
pub fn encrypt(bytes: &[u8], user_password: &str) -> Vec<u8> {
    let mut d = lopdf::Document::load_mem(bytes).unwrap();
    let state = lopdf::EncryptionState::try_from(lopdf::EncryptionVersion::V2 {
        document: &d,
        owner_password: "proprietaire",
        user_password,
        key_length: 128,
        permissions: lopdf::Permissions::all(),
    })
    .unwrap();
    d.encrypt(&state).unwrap();
    let mut out = Vec::new();
    d.save_to(&mut out).unwrap();
    out
}

/// Dossier des images de référence.
pub fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("golden")
}

/// Compare une image à sa référence `golden/<name>.png` (créée si absente ou si
/// `NB_PDF_UPDATE_GOLDEN=1`). Renvoie la part de pixels qui diffèrent de plus de `tol`.
pub fn check_golden(name: &str, bmp: &nb_pdf::Bitmap, tol: u8, max_ratio: f32) {
    let path = golden_dir().join(format!("{name}.png"));
    let update = std::env::var("NB_PDF_UPDATE_GOLDEN").is_ok_and(|v| v == "1");
    if update || !path.exists() {
        std::fs::create_dir_all(golden_dir()).unwrap();
        std::fs::write(&path, bmp.to_png().unwrap()).unwrap();
        return;
    }
    let reference = nb_pdf::Bitmap::from_png(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        (reference.width, reference.height),
        (bmp.width, bmp.height),
        "taille de {name}"
    );
    let ratio = diff_ratio(&reference, bmp, tol);
    assert!(
        ratio <= max_ratio,
        "{name} : {:.3} % de pixels différents (> {:.3} %)",
        ratio * 100.0,
        max_ratio * 100.0
    );
}

/// Part de pixels dont un canal diffère de plus de `tol`.
pub fn diff_ratio(a: &nb_pdf::Bitmap, b: &nb_pdf::Bitmap, tol: u8) -> f32 {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let n = (a.width * a.height) as usize;
    let bad = a
        .data
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.data.as_chunks::<4>().0.iter())
        .filter(|(p, q)| p.iter().zip(q.iter()).any(|(x, y)| x.abs_diff(*y) > tol))
        .count();
    bad as f32 / n.max(1) as f32
}

/// Moyenne de couleur d'une zone (pixels prémultipliés).
pub fn mean_rgb(b: &nb_pdf::Bitmap, x0: u32, y0: u32, x1: u32, y1: u32) -> [f32; 3] {
    let mut acc = [0f64; 3];
    let mut n = 0f64;
    for y in y0..y1.min(b.height) {
        for x in x0..x1.min(b.width) {
            let p = b.pixel(x, y);
            for k in 0..3 {
                acc[k] += p[k] as f64;
            }
            n += 1.0;
        }
    }
    [
        (acc[0] / n) as f32,
        (acc[1] / n) as f32,
        (acc[2] / n) as f32,
    ]
}
