//! Polices chargées à l'exécution (mode Web, sans `embedded-fonts`) :
//! `cargo test -p nb-text --no-default-features --features highlight,math --test runtime_fonts`.
//! Avec les polices embarquées, seule l'API est vérifiée.

use nb_text::fonts::{self, FontPack};
use nb_text::layout::{Flow, Overlay};
use nb_text::{DisplayItem, FieldLayout, FieldSnapshot, FontOptions, FontSystem, TextEngine};

fn pack_bytes(pack: FontPack) -> Vec<Vec<u8>> {
    pack.files()
        .iter()
        .map(|f| std::fs::read(format!("{}/fonts/{}", env!("CARGO_MANIFEST_DIR"), f.path)).unwrap())
        .collect()
}

fn fonts_used(l: &FieldLayout) -> Vec<nb_text::fonts::FontKey> {
    let mut v: Vec<_> = l
        .display
        .flattened()
        .into_iter()
        .filter_map(|i| if let DisplayItem::Glyphs(g) = i { Some(g.font_key) } else { None })
        .collect();
    v.sort();
    v.dedup();
    v
}

fn notdef_count(l: &FieldLayout) -> usize {
    l.display
        .flattened()
        .into_iter()
        .map(|i| if let DisplayItem::Glyphs(g) = i { g.glyphs.iter().filter(|gl| gl.id == 0).count() } else { 0 })
        .sum()
}

#[test]
fn runtime_registration() {
    let snap = FieldSnapshot::from_plain("Bonjour à tous — Привет");
    let mut eng = TextEngine::new(FontSystem::new(FontOptions::deterministic()));
    if fonts::embedded_fonts() {
        assert!(fonts::fonts_ready());
        assert!(fonts::missing_packs("Привет שלום", true).is_empty());
        return;
    }
    // 1. Avant les polices : repli minimal, le latin s'affiche, le cyrillique non.
    assert!(!fonts::fonts_ready());
    assert_eq!(fonts::missing_packs("Привет", false), vec![FontPack::Latin, FontPack::Extended]);
    let g0 = fonts::fonts_generation();
    let before = eng.layout(&snap, &Flow::new(400.0), &Overlay::default());
    assert!(before.display.glyph_count() > 10, "le repli minimal affiche le latin");
    let width_before = before.content_width;
    assert!(notdef_count(&before) >= 6, "cyrillique non couvert avant le paquet étendu");
    // Rien n'a été chargé : la seconde mise en page vient du cache.
    let _ = eng.layout(&snap, &Flow::new(400.0), &Overlay::default());
    assert_eq!(eng.stats.shaped, 0);

    // 2. Paquet latin : génération incrémentée, le moteur refaçonne.
    for b in pack_bytes(FontPack::Latin) {
        assert!(fonts::register_pack_font(FontPack::Latin, b).ok());
    }
    assert!(fonts::fonts_generation() > g0);
    assert!(fonts::fonts_ready());
    let after = eng.layout(&snap, &Flow::new(400.0), &Overlay::default());
    assert!(eng.stats.shaped > 0, "refaçonnage après l'enregistrement");
    assert_ne!(fonts_used(&before), fonts_used(&after));
    // Le repli est Inter instancié : mêmes chasses pour le latin, pas de saut de mise en page.
    assert!((after.content_width - width_before).abs() < 30.0);

    // 3. Paquet étendu : le cyrillique s'affiche.
    for b in pack_bytes(FontPack::Extended) {
        fonts::register_pack_font(FontPack::Extended, b);
    }
    let ext = eng.layout(&snap, &Flow::new(400.0), &Overlay::default());
    assert_eq!(notdef_count(&ext), 0);
    assert!(fonts::missing_packs("Привет", false).is_empty());

    // 4. Un moteur créé après coup voit les polices du registre global.
    let mut e2 = TextEngine::new(FontSystem::new(FontOptions::deterministic()));
    let l2 = e2.layout(&snap, &Flow::new(400.0), &Overlay::default());
    assert_eq!(fonts_used(&l2), fonts_used(&ext));

    // 5. Étiquettes de graphes : cache invalidé, π vient du paquet latin.
    let mut labels = nb_text::label::LabelShaper::new();
    assert!(!labels.outline("π", 9.0).contours.is_empty());

    // 6. Formules : police manquante, puis disponible.
    let mut m = nb_text::math::MathRenderer::new();
    let r = m.render("x^2", 12.0, nb_model::values::Color::BLACK);
    if cfg!(feature = "math") {
        assert_eq!(r.err(), Some(nb_text::math::MathError::FontMissing));
        for b in pack_bytes(FontPack::Math) {
            fonts::register_pack_font(FontPack::Math, b);
        }
        assert!(m.render("x^2", 12.0, nb_model::values::Color::BLACK).is_ok());
    }

    // 7. Fichier illisible refusé.
    let bad = fonts::register_font(vec![1, 2, 3]);
    assert!(!bad.ok());
}
