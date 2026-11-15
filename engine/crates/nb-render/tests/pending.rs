//! Régression : `pending_tiles` doit compter toute tuile visible à redessiner (après annulation,
//! rétablissement, suppression, compactage, changement de LOD, fond de page attendu), et une
//! coquille qui rend « jusqu'à pending_tiles() == 0 » doit obtenir exactement l'image d'un rendu
//! complet. Ignoré sans GPU.

use nb_ink::{build_stroke, synth, Brush, InkConstants, Rect, Stroke};
use nb_render::offscreen::{image_diff, Offscreen};
use nb_render::{stroke_mesh, wgpu, BackgroundTile, Camera, Flair, LiveScene, Page, PageBackgroundProvider, Renderer, RgbaImage};
use std::cell::RefCell;
use std::collections::HashMap;

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    samples: u32,
}

fn gpu() -> Option<Gpu> {
    let (_i, adapter, device, queue) = nb_render::gpu::headless().ok()?;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let samples = nb_render::pick_sample_count(&adapter, format);
    Some(Gpu { device, queue, format, samples })
}

fn camera() -> Camera {
    Camera { origin: nb_ink::vec2(0.0, 0.0), zoom: 1.0, size_px: (612, 792) }
}

fn renderer(g: &Gpu, c: &InkConstants) -> Renderer {
    Renderer::new(&g.device, &g.queue, g.format, g.samples, Page::letter(c, Flair::Lines), c)
}

fn add(r: &mut Renderer, id: u64, s: &Stroke, c: &InkConstants) {
    let m = stroke_mesh(s, c);
    r.add_stroke(id, s.brush.layer(), m.bounds.unwrap(), &m.mesh);
}

/// Rend comme une coquille : une image, puis d'autres tant que `pending_tiles` > 0.
fn settle(r: &mut Renderer, off: &Offscreen, g: &Gpu) -> (usize, Vec<u8>) {
    let cam = camera();
    let mut frames = 0;
    loop {
        r.render(off.view(), &cam, &LiveScene::default(), 0.0);
        frames += 1;
        if r.pending_tiles(&cam) == 0 || frames > 500 {
            break;
        }
    }
    assert!(frames <= 500, "pending_tiles ne revient jamais à 0");
    (frames, off.read_rgba(&g.device, &g.queue))
}

fn reference(g: &Gpu, c: &InkConstants, strokes: &[(u64, &Stroke)], lod_scale: f32) -> Vec<u8> {
    let mut r = renderer(g, c);
    r.opts.lod_scale = lod_scale;
    for (id, s) in strokes {
        add(&mut r, *id, s, c);
    }
    let off = Offscreen::new(&g.device, g.format, camera().size_px);
    off.render(&mut r, &camera(), &LiveScene::default(), 0.0);
    off.read_rgba(&g.device, &g.queue)
}

fn same(a: &[u8], b: &[u8], what: &str) {
    let (bad, max) = image_diff(a, b, 8);
    assert!(bad < 0.001, "{what} : {:.3} % de pixels différents (écart max {max})", bad * 100.0);
}

#[test]
fn pending_tiles_covers_every_invalidation() {
    let Some(g) = gpu() else { return };
    let c = InkConstants::default();
    let strokes: Vec<Stroke> = synth::stress_page(1200, 612.0, 792.0, 36.0, 11).iter().filter_map(|s| build_stroke(Brush::fountain(&c), &c, s)).collect();
    let all: Vec<(u64, &Stroke)> = strokes.iter().enumerate().map(|(i, s)| (i as u64 + 1, s)).collect();
    let mut r = renderer(&g, &c);
    r.opts.tile_budget = 1; // plusieurs images nécessaires : c'est là que la coquille s'arrêtait trop tôt
    let off = Offscreen::new(&g.device, g.format, camera().size_px);
    for (id, s) in &all {
        add(&mut r, *id, s, &c);
    }
    assert!(r.pending_tiles(&camera()) > 0, "tuiles jamais rendues");
    let (frames, img) = settle(&mut r, &off, &g);
    assert!(frames > 1);
    same(&img, &reference(&g, &c, &all, r.opts.lod_scale), "rendu initial");

    // Annulation / suppression : 150 traits retirés.
    for (id, _) in all.iter().take(150) {
        r.remove_stroke(*id);
    }
    assert!(r.pending_tiles(&camera()) > 0, "après annulation");
    let (_, img) = settle(&mut r, &off, &g);
    same(&img, &reference(&g, &c, &all[150..], r.opts.lod_scale), "après annulation");

    // Rétablissement : les traits reviennent par ajout incrémental dans les tuiles propres.
    for (id, s) in all.iter().take(150) {
        add(&mut r, *id, s, &c);
    }
    assert!(r.pending_tiles(&camera()) > 0, "après rétablissement (ajouts non composés)");
    let (_, img) = settle(&mut r, &off, &g);
    same(&img, &reference(&g, &c, &all, r.opts.lod_scale), "après rétablissement");

    // Changement de seuil LOD : toutes les tuiles sont à refaire.
    r.opts.lod_scale = 2.0;
    assert!(r.pending_tiles(&camera()) > 0, "après changement de LOD");
    let (_, img) = settle(&mut r, &off, &g);
    same(&img, &reference(&g, &c, &all, 2.0), "avec LOD");
    r.opts.lod_scale = 0.75;
    let (_, _) = settle(&mut r, &off, &g);

    // Suppressions massives → compactage des blocs GPU.
    let before = r.store_stats().compactions;
    for (id, _) in all.iter().filter(|(id, _)| id % 3 != 0) {
        r.remove_stroke(*id);
    }
    assert!(r.store_stats().compactions > before);
    assert!(r.pending_tiles(&camera()) > 0, "après suppression + compactage");
    let rest: Vec<(u64, &Stroke)> = all.iter().filter(|(id, _)| id % 3 == 0).copied().collect();
    let (_, img) = settle(&mut r, &off, &g);
    same(&img, &reference(&g, &c, &rest, 0.75), "après compactage");
    assert_eq!(r.pending_tiles(&camera()), 0);
}

/// Fournisseur par tuiles qui répond « en cours » trois fois avant de livrer (rendu dans un
/// worker, page PDF lente).
struct SlowTiles {
    asks: RefCell<HashMap<(usize, [i32; 4]), u32>>,
}

impl PageBackgroundProvider for SlowTiles {
    fn request_tile(&self, page: usize, rect: Rect, px_per_pt: f32) -> BackgroundTile {
        let key = (page, [rect.min.x as i32, rect.min.y as i32, rect.max.x as i32, rect.max.y as i32]);
        let mut asks = self.asks.borrow_mut();
        let n = asks.entry(key).or_insert(0);
        *n += 1;
        if *n <= 3 {
            return BackgroundTile::Pending;
        }
        let (w, h) = ((rect.width() * px_per_pt).ceil() as u32, (rect.height() * px_per_pt).ceil() as u32);
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for _ in 0..w * h {
            px.extend_from_slice(&[200, 30, 30, 255]);
        }
        BackgroundTile::Ready(RgbaImage { width: w, height: h, pixels: px })
    }
}

#[test]
fn progressive_page_backgrounds() {
    let Some(g) = gpu() else { return };
    let c = InkConstants::default();
    let mut r = renderer(&g, &c);
    r.set_background_provider(Some(Box::new(SlowTiles { asks: RefCell::new(HashMap::new()) })));
    let off = Offscreen::new(&g.device, g.format, camera().size_px);
    // Première image : aucune tuile de fond prête, rien ne bloque, tout est « en attente ».
    r.render(off.view(), &camera(), &LiveScene::default(), 0.0);
    assert!(r.pending_tiles(&camera()) > 0);
    let first = off.read_rgba(&g.device, &g.queue);
    let center = |img: &[u8]| {
        let i = ((396 * 612 + 306) * 4) as usize;
        [img[i], img[i + 1], img[i + 2]]
    };
    assert_ne!(center(&first), [200, 30, 30], "le fond ne doit pas encore être là");
    let (frames, img) = settle(&mut r, &off, &g);
    assert!(frames >= 3, "le fond arrive aux images suivantes");
    let px = center(&img);
    assert!(px[0] > 180 && px[1] < 60, "fond de page reçu : {px:?}");

    // Ancien fournisseur page entière : toujours pris en charge.
    struct Whole;
    impl PageBackgroundProvider for Whole {
        fn page_image(&self, _p: usize, s: f32) -> Option<RgbaImage> {
            let (w, h) = ((612.0 * s) as u32, (792.0 * s) as u32);
            Some(RgbaImage { width: w, height: h, pixels: [30u8, 30, 200, 255].repeat((w * h) as usize) })
        }
    }
    r.set_background_provider(Some(Box::new(Whole)));
    let (_, img) = settle(&mut r, &off, &g);
    let px = center(&img);
    assert!(px[2] > 180 && px[0] < 60, "fond page entière : {px:?}");
}

/// Fournisseur par tuiles qui compte aussi les appels `page_image` (qui ne doivent jamais
/// arriver) ; l'aperçu (0,25 px/pt) est prêt tout de suite et vert, les tuiles rouges arrivent
/// après trois demandes.
/// (page, rectangle arrondi, échelle × 100).
type AskKey = (usize, [i32; 4], u32);

struct Counting {
    asks: RefCell<HashMap<AskKey, u32>>,
    whole_calls: std::rc::Rc<std::cell::Cell<u32>>,
}

impl PageBackgroundProvider for Counting {
    fn page_image(&self, _page: usize, _px: f32) -> Option<RgbaImage> {
        self.whole_calls.set(self.whole_calls.get() + 1);
        None
    }
    fn request_tile(&self, page: usize, rect: Rect, px: f32) -> BackgroundTile {
        let (w, h) = ((rect.width() * px).ceil() as u32, (rect.height() * px).ceil() as u32);
        let fill = |c: [u8; 4]| BackgroundTile::Ready(RgbaImage { width: w, height: h, pixels: c.repeat((w * h) as usize) });
        if px <= 0.25 {
            return fill([30, 200, 30, 255]);
        }
        let key = (page, [rect.min.x as i32, rect.min.y as i32, rect.max.x as i32, rect.max.y as i32], (px * 100.0) as u32);
        let mut asks = self.asks.borrow_mut();
        let n = asks.entry(key).or_insert(0);
        *n += 1;
        if *n <= 3 {
            BackgroundTile::Pending
        } else {
            fill([200, 30, 30, 255])
        }
    }
}

#[test]
fn tile_providers_never_get_whole_page_requests() {
    let Some(g) = gpu() else { return };
    let c = InkConstants::default();
    let center = |img: &[u8]| {
        let i = ((396 * 612 + 306) * 4) as usize;
        [img[i], img[i + 1], img[i + 2]]
    };
    for use_tiles in [true, false] {
        let mut r = renderer(&g, &c);
        r.opts.use_tiles = use_tiles;
        let calls = std::rc::Rc::new(std::cell::Cell::new(0));
        r.set_background_provider(Some(Box::new(Counting { asks: RefCell::new(HashMap::new()), whole_calls: calls.clone() })));
        let off = Offscreen::new(&g.device, g.format, camera().size_px);
        // 1re image : tuiles en attente, l'aperçu basse résolution (vert) sert de repère.
        r.render(off.view(), &camera(), &LiveScene::default(), 0.0);
        let first = off.read_rgba(&g.device, &g.queue);
        assert!(r.pending_tiles(&camera()) > 0, "use_tiles={use_tiles}");
        let px = center(&first);
        assert!(px[1] > 180 && px[0] < 60, "aperçu attendu (use_tiles={use_tiles}) : {px:?}");
        let (_, img) = settle(&mut r, &off, &g);
        let px = center(&img);
        assert!(px[0] > 180 && px[1] < 60, "tuiles reçues (use_tiles={use_tiles}) : {px:?}");
        assert_eq!(calls.get(), 0, "page_image ne doit jamais être appelée (use_tiles={use_tiles})");
    }
}

/// Repli page entière (fournisseur sans tuiles) : résolution plafonnée.
#[test]
fn whole_page_fallback_is_capped() {
    let Some(g) = gpu() else { return };
    let c = InkConstants::default();
    struct Whole(std::rc::Rc<std::cell::Cell<f32>>);
    impl PageBackgroundProvider for Whole {
        fn page_image(&self, _p: usize, s: f32) -> Option<RgbaImage> {
            self.0.set(self.0.get().max(s));
            let (w, h) = ((612.0 * s) as u32, (792.0 * s) as u32);
            Some(RgbaImage { width: w, height: h, pixels: [30u8, 30, 200, 255].repeat((w * h) as usize) })
        }
    }
    let max = std::rc::Rc::new(std::cell::Cell::new(0.0f32));
    let mut r = renderer(&g, &c);
    r.set_background_provider(Some(Box::new(Whole(max.clone()))));
    let cam = Camera { origin: nb_ink::vec2(200.0, 300.0), zoom: 6.0, size_px: (612, 792) };
    let off = Offscreen::new(&g.device, g.format, cam.size_px);
    for _ in 0..4 {
        r.render(off.view(), &cam, &LiveScene::default(), 0.0);
    }
    let img = off.read_rgba(&g.device, &g.queue);
    assert!(max.get() > 0.0 && max.get() <= r.opts.bg_whole_max_scale, "échelle demandée {}", max.get());
    assert!(img[2] > 150, "fond page entière dessiné");
}
