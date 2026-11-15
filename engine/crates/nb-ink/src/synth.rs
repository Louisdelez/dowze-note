//! Traits synthétiques déterministes (tests, images de référence, page de stress, rejeu).
//!
//! Faute de tablette, on simule un stylet à 240 Hz : positions, pression, inclinaison et
//! horodatages réalistes.

use crate::geom::{vec2, Vec2};
use crate::sample::{InputSample, PointerKind};
use core::f32::consts::{FRAC_PI_2, PI, TAU};

/// Générateur pseudo-aléatoire simple (xorshift32).
#[derive(Clone, Debug)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// Uniforme dans [0, 1).
    pub fn f(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / 16777216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// Période d'échantillonnage simulée (Apple Pencil : 240 Hz).
pub const PEN_DT_MS: f64 = 1000.0 / 240.0;

/// Échantillonne une courbe paramétrique `f(u)` (u ∈ [0,1]) à vitesse ~constante `speed` (pt/s).
pub fn sample_curve(
    f: impl Fn(f32) -> Vec2,
    pressure: impl Fn(f32) -> f32,
    speed: f32,
    t0: f64,
    tilt: Option<(f32, f32)>,
) -> Vec<InputSample> {
    // Longueur approximative.
    let n = 400;
    let mut len = 0.0;
    let mut prev = f(0.0);
    for i in 1..=n {
        let p = f(i as f32 / n as f32);
        len += p.distance(prev);
        prev = p;
    }
    let duration_ms = (len / speed * 1000.0).max(PEN_DT_MS as f32);
    let count = ((duration_ms as f64 / PEN_DT_MS).ceil() as usize).max(1);
    (0..=count)
        .map(|i| {
            // Accélération / décélération douce (profil en cloche).
            let lin = i as f32 / count as f32;
            let u = lin - (TAU * lin).sin() / TAU * 0.6;
            let p = f(u);
            let mut s = InputSample {
                x: p.x,
                y: p.y,
                t: t0 + i as f64 * PEN_DT_MS,
                pressure: Some(pressure(u).clamp(0.0, 1.0)),
                kind: PointerKind::Pen,
                ..Default::default()
            };
            if let Some((alt, az)) = tilt {
                s.altitude = Some(alt);
                s.azimuth = Some(az);
            }
            s
        })
        .collect()
}

/// Mot cursif (boucles « eeee/llll ») commençant en `origin`, hauteur `h`.
pub fn cursive_word(origin: Vec2, h: f32, loops: usize, rng: &mut Rng, t0: f64) -> Vec<InputSample> {
    let phases: Vec<f32> = (0..loops).map(|_| rng.range(0.7, 1.3)).collect();
    let tall: Vec<bool> = (0..loops).map(|_| rng.f() < 0.3).collect();
    let speed = rng.range(90.0, 160.0);
    let p0 = rng.range(0.0, PI);
    let f = move |u: f32| {
        // Départ et arrivée sur la ligne de base (t = π), boucles en haut (t = 0 mod 2π).
        let t = PI + u * loops as f32 * TAU;
        let k = (((t - PI) / TAU) as usize).min(loops - 1);
        let hh = h * phases[k] * if tall[k] { 1.9 } else { 1.0 };
        let x = origin.x + h * ((t - PI) * 0.11 - 0.32 * t.sin());
        let y = origin.y - hh * 0.5 * (1.0 + t.cos());
        vec2(x, y)
    };
    let pr = move |u: f32| 0.45 + 0.3 * (u * 9.0 + p0).sin() * (u * PI).sin();
    sample_curve(f, pr, speed, t0, None)
}

/// Spirale d'Archimède (test de courbure).
pub fn spiral(center: Vec2, r_max: f32, turns: f32, t0: f64) -> Vec<InputSample> {
    sample_curve(
        |u| {
            let a = u * turns * TAU;
            let r = r_max * u;
            center + vec2(a.cos(), a.sin()) * r
        },
        |u| 0.25 + 0.6 * u,
        180.0,
        t0,
        None,
    )
}

/// Vague horizontale avec pression croissante puis décroissante.
pub fn wave(start: Vec2, length: f32, amp: f32, t0: f64) -> Vec<InputSample> {
    sample_curve(|u| start + vec2(u * length, (u * TAU * 2.0).sin() * amp), |u| 0.1 + 0.85 * (u * PI).sin(), 220.0, t0, None)
}

/// Hachures de crayon couché (inclinaison basse).
pub fn shading(start: Vec2, w: f32, h: f32, n: usize, t0: f64) -> Vec<Vec<InputSample>> {
    (0..n)
        .map(|i| {
            let x = start.x + i as f32 * (w / n as f32);
            sample_curve(
                |u| vec2(x + u * h * 0.35, start.y + u * h),
                |u| 0.35 + 0.4 * (u * PI).sin(),
                260.0,
                t0 + i as f64 * 300.0,
                Some((0.35, FRAC_PI_2 * 0.5)),
            )
        })
        .collect()
}

/// Une boucle calligraphique en « 8 ».
pub fn figure_eight(center: Vec2, size: f32, t0: f64) -> Vec<InputSample> {
    sample_curve(|u| {
        let a = u * TAU;
        center + vec2(a.sin() * size, (2.0 * a).sin() * size * 0.5)
    }, |_| 0.55, 150.0, t0, None)
}

/// Page de stress : `count` petits traits manuscrits répartis sur les lignes d'une page.
/// Chaque trait est une courte boucle de 12 à 40 échantillons.
pub fn stress_page(count: usize, page_w: f32, page_h: f32, margin: f32, seed: u32) -> Vec<Vec<InputSample>> {
    let mut rng = Rng::new(seed);
    let line_h = 24.0;
    let lines = ((page_h - 2.0 * margin) / line_h).floor().max(1.0) as usize;
    let per_line = count.div_ceil(lines);
    let step = (page_w - 2.0 * margin) / per_line as f32;
    let mut out = Vec::with_capacity(count);
    let mut t = 0.0;
    for i in 0..count {
        let line = i / per_line;
        let col = i % per_line;
        let base = vec2(margin + col as f32 * step, margin + (line as f32 + 1.0) * line_h - 6.0);
        let h = rng.range(5.0, 11.0);
        let w = rng.range(4.0, 9.0);
        let loops = rng.range(0.6, 1.6);
        let ph = rng.range(0.0, TAU);
        let f = move |u: f32| {
            let a = u * loops * TAU + ph;
            base + vec2(u * w + a.sin() * w * 0.3, -h * 0.5 * (1.0 - a.cos()))
        };
        let pr = move |u: f32| 0.35 + 0.35 * (u * PI).sin();
        let speed = rng.range(120.0, 220.0);
        out.push(sample_curve(f, pr, speed, t, None));
        t += 250.0;
    }
    out
}
