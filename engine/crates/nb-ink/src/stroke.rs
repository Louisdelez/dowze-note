//! Construction d'un trait à partir des échantillons : filtrage, modèles de largeur et
//! d'opacité par plume, prédiction, maintien → ligne droite, effilement final.

use crate::constants::InkConstants;
use crate::filter::{LowPass, OneEuro2};
use crate::geom::{lerp, smoothstep, vec2, Rect, Vec2};
use crate::sample::InputSample;
use crate::tool::{Brush, PenKind, StrokeStyle};
use core::f32::consts::FRAC_PI_2;

/// Point de la ligne centrale d'un trait, avec ses attributs.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StrokePoint {
    pub pos: Vec2,
    /// Largeur totale à ce point (pt).
    pub width: f32,
    /// Pression (force) 0..1 conservée pour restyler le trait plus tard.
    pub force: f32,
    /// Altitude (rad), azimut (rad).
    pub altitude: f32,
    pub azimuth: f32,
    /// Opacité 0..1 (crayon : pression → opacité).
    pub opacity: f32,
    /// Horodatage (ms) ; 0 pour un trait décodé.
    pub t: f64,
}

impl StrokePoint {
    pub fn new(pos: Vec2, width: f32) -> Self {
        Self { pos, width, force: 1.0, altitude: FRAC_PI_2, azimuth: 0.0, opacity: 1.0, t: 0.0 }
    }
    /// Interpolation linéaire de tous les attributs.
    pub fn lerp(&self, o: &StrokePoint, t: f32) -> StrokePoint {
        StrokePoint {
            pos: self.pos.lerp(o.pos, t),
            width: lerp(self.width, o.width, t),
            force: lerp(self.force, o.force, t),
            altitude: lerp(self.altitude, o.altitude, t),
            azimuth: lerp_angle(self.azimuth, o.azimuth, t),
            opacity: lerp(self.opacity, o.opacity, t),
            t: self.t + (o.t - self.t) * t as f64,
        }
    }
}

fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    let mut d = (b - a) % core::f32::consts::TAU;
    if d > core::f32::consts::PI {
        d -= core::f32::consts::TAU;
    } else if d < -core::f32::consts::PI {
        d += core::f32::consts::TAU;
    }
    (a + d * t).rem_euclid(core::f32::consts::TAU)
}

/// Trait terminé : pinceau + ligne centrale attribuée.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub brush: Brush,
    pub points: Vec<StrokePoint>,
}

impl Stroke {
    pub fn new(brush: Brush, points: Vec<StrokePoint>) -> Self {
        Self { brush, points }
    }
    /// Boîte englobante, épaisseur comprise.
    pub fn bounds(&self) -> Rect {
        points_bounds(&self.points)
    }
    /// Longueur de la ligne centrale.
    pub fn length(&self) -> f32 {
        self.points.windows(2).map(|w| w[0].pos.distance(w[1].pos)).sum()
    }
    /// Change la largeur nominale en gardant les variations relatives (restyle après tracé).
    pub fn set_width(&mut self, width: f32) {
        let k = width / self.brush.width.max(1e-6);
        for p in &mut self.points {
            p.width *= k;
        }
        self.brush.width = width;
    }
}

/// Boîte englobante d'une suite de points (demi-largeur incluse).
pub fn points_bounds(points: &[StrokePoint]) -> Rect {
    let mut r = Rect::EMPTY;
    for p in points {
        r.include_circle(p.pos, p.width * 0.5 + 0.5);
    }
    r
}

/// Lissage du multiplicateur de largeur [O] (pipeline-traits §3.3) : une valeur sur deux est
/// retenue, sa variation est bornée à ×r … ×1/r par rapport à la précédente retenue, et on
/// renvoie la moyenne des `n` dernières valeurs retenues.
#[derive(Clone, Copy, Debug)]
pub struct WidthSmoother {
    ring: [f32; 16],
    len: usize,
    head: usize,
    cap: usize,
    ratio: f32,
    count: u32,
}

impl WidthSmoother {
    pub fn new(c: &InkConstants) -> Self {
        Self { ring: [0.0; 16], len: 0, head: 0, cap: (c.width_average_len as usize).clamp(1, 16), ratio: c.width_change_ratio.clamp(0.01, 1.0), count: 0 }
    }
    pub fn push(&mut self, v: f32) -> f32 {
        self.count += 1;
        if self.count % 2 == 1 || self.len == 0 {
            let v = if self.len > 0 {
                let last = self.ring[(self.head + self.cap - 1) % self.cap];
                v.clamp(last * self.ratio, last / self.ratio)
            } else {
                v
            };
            self.ring[self.head] = v;
            self.head = (self.head + 1) % self.cap;
            self.len = (self.len + 1).min(self.cap);
        }
        self.average()
    }
    pub fn average(&self) -> f32 {
        if self.len == 0 {
            return 1.0;
        }
        let mut sum = 0.0;
        for k in 0..self.len {
            sum += self.ring[(self.head + self.cap - 1 - k) % self.cap];
        }
        sum / self.len as f32
    }
}

/// Mode de prédiction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prediction {
    /// Aucune prédiction.
    Off,
    /// Échantillons prédits par la plateforme (iOS `predictedTouches`, web `getPredictedEvents`) ;
    /// si la plateforme n'en donne pas, extrapolation interne.
    Auto,
    /// Extrapolation interne seulement.
    Internal,
}

/// Construit un trait au fil des échantillons.
///
/// * [`StrokeBuilder::add`] : échantillon réel (fusionné ou non) ; filtré puis ajouté.
/// * [`StrokeBuilder::set_predicted`] : remplace la queue prédite (jamais conservée).
/// * [`StrokeBuilder::update_hold`] : à appeler à chaque image ; redresse en ligne droite après maintien.
/// * [`StrokeBuilder::finish`] : rattrape la position réelle de levée et applique l'effilement final.
#[derive(Clone, Debug)]
pub struct StrokeBuilder {
    brush: Brush,
    c: InkConstants,
    filter: OneEuro2,
    pressure: LowPass,
    points: Vec<StrokePoint>,
    predicted: Vec<StrokePoint>,
    last_raw: InputSample,
    arc_len: f32,
    speed: f32,
    smoother: WidthSmoother,
    has_pressure: bool,
    prediction: Prediction,
    platform_predicts: bool,
    hold_anchor: (Vec2, f64),
    last_kept: Vec2,
    /// Plus petit indice de point dont la géométrie a changé depuis `take_dirty`.
    dirty_from: Option<usize>,
    straightened: bool,
    first: StrokePoint,
}

impl StrokeBuilder {
    pub fn begin(mut brush: Brush, c: &InkConstants, s: &InputSample) -> Self {
        // Plume calligraphique : l'angle suit le roulis du stylet, figé au début du trait.
        if let (Some(nib), Some(roll)) = (brush.nib.as_mut(), s.roll) {
            if nib.follow_roll {
                nib.angle += roll;
            }
        }
        if let Some(nib) = brush.nib.as_mut() {
            nib.follow_roll = false;
        }
        let mut b = Self {
            brush,
            c: *c,
            filter: OneEuro2::for_level(brush.stabilization, c),
            pressure: LowPass::new(c.pressure_cutoff_hz),
            points: Vec::with_capacity(256),
            predicted: Vec::new(),
            last_raw: *s,
            arc_len: 0.0,
            speed: 0.0,
            smoother: WidthSmoother::new(c),
            has_pressure: s.pressure.is_some(),
            prediction: Prediction::Auto,
            platform_predicts: false,
            hold_anchor: (s.pos(), s.t),
            last_kept: s.pos(),
            dirty_from: None,
            straightened: false,
            first: StrokePoint::default(),
        };
        let mut lp = b.pressure;
        let (mut p, _, _) = b.make_point(s, s.pos(), &mut lp, None, 0.0, 0.0);
        b.pressure = lp;
        p.width = b.brush.width * b.smoother.push(p.width / b.brush.width.max(1e-6));
        b.first = p;
        b.points.push(p);
        b
    }

    pub fn brush(&self) -> &Brush {
        &self.brush
    }
    pub fn set_prediction(&mut self, p: Prediction) {
        self.prediction = p;
        if p == Prediction::Off {
            self.predicted.clear();
        }
    }
    /// Points stables (filtrés).
    pub fn points(&self) -> &[StrokePoint] {
        &self.points
    }
    /// Queue prédite courante (remplacée à chaque événement).
    pub fn predicted(&self) -> &[StrokePoint] {
        &self.predicted
    }
    /// Points à dessiner : stables + prédits.
    pub fn preview_points(&self) -> Vec<StrokePoint> {
        let mut v = Vec::with_capacity(self.points.len() + self.predicted.len());
        v.extend_from_slice(&self.points);
        v.extend_from_slice(&self.predicted);
        v
    }
    pub fn is_straightened(&self) -> bool {
        self.straightened
    }
    pub fn last_time(&self) -> f64 {
        self.last_raw.t
    }

    /// Calcule un point attribué. `prev` = point précédent, `arc`/`speed` = état courant.
    /// Renvoie le point, la nouvelle abscisse curviligne et la nouvelle vitesse lissée.
    fn make_point(&self, s: &InputSample, pos: Vec2, pressure: &mut LowPass, prev: Option<StrokePoint>, arc: f32, speed: f32) -> (StrokePoint, f32, f32) {
        let c = &self.c;
        let raw_p = s.pressure.unwrap_or(c.nominal_pressure).max(0.0);
        let p = pressure.filter(raw_p, s.t);
        let altitude = s.altitude.unwrap_or(FRAC_PI_2);
        let azimuth = s.azimuth.unwrap_or(0.0);
        let mut arc = arc;
        let mut speed = speed;
        if let Some(l) = prev {
            let d = l.pos.distance(pos);
            arc += d;
            let dt = ((s.t - l.t) as f32).max(1.0);
            speed = lerp(speed, d / dt * 1000.0, 0.35);
        }
        let model_p = if self.has_pressure { Some(p.min(1.0)) } else { None };
        let (width, opacity) = width_model(&self.brush, c, model_p, speed, altitude, arc);
        let force = if self.has_pressure { p } else { c.default_force };
        (StrokePoint { pos, width, force, altitude, azimuth, opacity, t: s.t }, arc, speed)
    }

    /// Ajoute un échantillon réel et renvoie l'indice du point créé (`None` s'il est filtré :
    /// doublon, trop proche, prédit, hors d'ordre, trait redressé). Sert à relier les
    /// corrections de propriétés estimées (iPadOS) au bon point.
    pub fn add_indexed(&mut self, s: &InputSample) -> Option<usize> {
        let before = self.points.len();
        let straight = self.straightened;
        self.add(s);
        (!straight && self.points.len() == before + 1).then_some(before)
    }

    /// Corrige force, altitude et azimut d'un point déjà ajouté (propriétés estimées mises à jour
    /// plus tard) ; largeur et opacité sont recalculées. Marque la fenêtre à re-tesseller
    /// ([`StrokeBuilder::take_dirty`]). Renvoie `false` si l'indice n'existe pas.
    pub fn update_sample(&mut self, index: usize, force: Option<f32>, altitude: Option<f32>, azimuth: Option<f32>) -> bool {
        if !refine_point(&mut self.points, index, &self.brush, &self.c, force, altitude, azimuth) {
            return false;
        }
        if force.is_some() {
            self.has_pressure = true;
        }
        let from = index.saturating_sub(2);
        self.dirty_from = Some(self.dirty_from.map_or(from, |d| d.min(from)));
        true
    }

    /// Premier indice de point à re-tesseller depuis le dernier appel (fenêtre de la courbe :
    /// deux points avant le point corrigé, car chaque segment dépend de ses voisins).
    pub fn take_dirty(&mut self) -> Option<usize> {
        self.dirty_from.take()
    }

    /// Ajoute un échantillon réel. Les échantillons prédits sont ignorés ici (voir `set_predicted`).
    pub fn add(&mut self, s: &InputSample) {
        if s.is_predicted() {
            return;
        }
        if s.t < self.last_raw.t {
            return; // hors d'ordre
        }
        // Maintien : l'ancre bouge dès qu'on sort de la tolérance.
        if s.pos().distance(self.hold_anchor.0) > self.c.hold_tolerance {
            self.hold_anchor = (s.pos(), s.t);
        }
        self.last_raw = *s;
        self.predicted.clear();
        if self.straightened {
            self.straight_to(s.pos());
            return;
        }
        let last = *self.points.last().expect("au moins un point");
        // Filtre de référence : même position, ou moins de `_minTimeDiff` d'écart.
        if s.pos() == self.last_kept || s.t - last.t < self.c.min_time_diff_ms as f64 {
            return;
        }
        self.last_kept = s.pos();
        let pos = self.filter.filter(s.pos(), s.t);
        if pos.distance(last.pos) <= self.c.min_sample_spacing.max(1e-5) {
            return;
        }
        let mut lp = self.pressure;
        let (mut pt, arc, speed) = self.make_point(s, pos, &mut lp, Some(last), self.arc_len, self.speed);
        self.pressure = lp;
        self.arc_len = arc;
        self.speed = speed;
        pt.width = self.brush.width * self.smoother.push(pt.width / self.brush.width.max(1e-6));
        self.points.push(pt);
        if self.prediction == Prediction::Internal || (self.prediction == Prediction::Auto && !self.platform_predicts) {
            self.predict_internal();
        }
    }

    /// Ajoute une suite d'échantillons (fusionnés puis prédits) issue d'un même événement.
    pub fn add_event(&mut self, coalesced: &[InputSample], predicted: &[InputSample]) {
        for s in coalesced {
            self.add(s);
        }
        if !predicted.is_empty() {
            self.set_predicted(predicted);
        }
    }

    /// Remplace la queue prédite par des échantillons fournis par la plateforme.
    pub fn set_predicted(&mut self, samples: &[InputSample]) {
        if self.prediction == Prediction::Off || self.straightened {
            return;
        }
        self.platform_predicts = true;
        if self.prediction == Prediction::Internal {
            return;
        }
        self.predicted.clear();
        let mut f = self.filter;
        let mut lp = self.pressure;
        let max_d = self.max_predict_distance();
        let mut prev = self.points.last().copied();
        let base = prev.map(|p| p.pos).unwrap_or_default();
        let (mut arc, mut speed) = (self.arc_len, self.speed);
        let mut out = Vec::with_capacity(samples.len());
        let mut sm = self.smoother;
        for s in samples {
            let pos = f.filter(s.pos(), s.t);
            if pos.distance(base) > max_d {
                break;
            }
            let (mut pt, a, v) = self.make_point(s, pos, &mut lp, prev, arc, speed);
            pt.width = self.brush.width * sm.push(pt.width / self.brush.width.max(1e-6));
            arc = a;
            speed = v;
            prev = Some(pt);
            out.push(pt);
        }
        self.predicted = out;
    }

    fn max_predict_distance(&self) -> f32 {
        self.c.predict_max_width_factor * self.brush.width + 2.0
    }

    /// Extrapolation interne (vitesse filtrée × horizon), quand la plateforme ne prédit pas.
    fn predict_internal(&mut self) {
        self.predicted.clear();
        let n = self.points.len();
        if n < 3 {
            return;
        }
        let v = self.filter.velocity(); // pt/s
        let last = self.points[n - 1];
        let mut d = v * (self.c.predict_ms / 1000.0);
        let max_d = self.max_predict_distance();
        let len = d.length();
        if len < 0.05 {
            return;
        }
        if len > max_d {
            d = d * (max_d / len);
        }
        // Deux points : mi-chemin et bout, mêmes attributs que le dernier point.
        for k in [0.5f32, 1.0] {
            let mut p = last;
            p.pos = last.pos + d * k;
            p.t = last.t + (self.c.predict_ms * k) as f64;
            self.predicted.push(p);
        }
    }

    /// Le stylet est-il immobile depuis au moins `hold_ms` (sans redressement) ? Sert à la
    /// reconnaissance de formes « tracer puis maintenir ».
    pub fn held(&self, now_ms: f64) -> bool {
        !self.straightened && now_ms - self.hold_anchor.1 >= self.c.hold_ms as f64 && self.arc_len > 4.0 * self.c.hold_tolerance
    }

    /// À appeler à chaque image : redresse le trait si le stylet est resté immobile assez longtemps.
    /// Renvoie `true` au moment où le trait est redressé.
    pub fn update_hold(&mut self, now_ms: f64) -> bool {
        if !self.brush.straighten_on_hold || self.straightened {
            return false;
        }
        let held = now_ms - self.hold_anchor.1 >= self.c.hold_ms as f64;
        let long_enough = self.arc_len > 4.0 * self.c.hold_tolerance;
        if held && long_enough {
            self.straightened = true;
            self.predicted.clear();
            self.straight_to(self.last_raw.pos());
            return true;
        }
        false
    }

    fn straight_to(&mut self, end: Vec2) {
        let a = self.first;
        let len = a.pos.distance(end);
        let n = ((len / 4.0).ceil() as usize).clamp(1, 512);
        let mean_w = self.points.iter().map(|p| p.width).sum::<f32>() / self.points.len() as f32;
        let mean_o = self.points.iter().map(|p| p.opacity).sum::<f32>() / self.points.len() as f32;
        let mut b = *self.points.last().unwrap();
        b.pos = end;
        self.points.clear();
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let mut p = a.lerp(&b, t);
            p.width = mean_w;
            p.opacity = mean_o;
            self.points.push(p);
        }
        self.arc_len = len;
    }

    /// Termine le trait : rattrape la dernière position réelle et applique l'effilement final.
    pub fn finish(mut self) -> Stroke {
        self.predicted.clear();
        if self.points.len() == 1 && self.last_raw.pos().distance(self.points[0].pos) <= self.c.min_sample_spacing {
            // Tapotement : un point de la largeur pleine (sans effilement de départ).
            let p = &mut self.points[0];
            let pr = self.has_pressure.then_some(p.force.min(1.0));
            let (w, _) = width_model(&self.brush, &self.c, pr, 0.0, p.altitude, 1e9);
            p.width = w;
            return Stroke { brush: self.brush, points: self.points };
        }
        if !self.straightened {
            let raw = self.last_raw.pos();
            let last = *self.points.last().unwrap();
            if raw.distance(last.pos) > self.c.min_sample_spacing {
                // Rattrapage en quelques points pour ne pas créer de coude.
                let steps = ((raw.distance(last.pos) / 1.0).ceil() as usize).clamp(1, 8);
                for i in 1..=steps {
                    let mut p = last;
                    p.pos = last.pos.lerp(raw, i as f32 / steps as f32);
                    self.points.push(p);
                }
            }
            apply_end_taper(&mut self.points, &self.brush, &self.c, self.speed);
        }
        Stroke { brush: self.brush, points: self.points }
    }
}

/// Corrige un point (trait en cours ou validé) avec des propriétés définitives : la largeur et
/// l'opacité sont multipliées par le rapport « modèle avec nouvelles valeurs / modèle avec
/// anciennes valeurs » à vitesse et abscisse égales, ce qui conserve lissage et effilements.
#[allow(clippy::too_many_arguments)]
pub fn refine_point(points: &mut [StrokePoint], index: usize, brush: &Brush, c: &InkConstants, force: Option<f32>, altitude: Option<f32>, azimuth: Option<f32>) -> bool {
    if index >= points.len() {
        return false;
    }
    let arc: f32 = points[..=index].windows(2).map(|w| w[0].pos.distance(w[1].pos)).sum();
    let (a, b) = (index.saturating_sub(1), (index + 1).min(points.len() - 1));
    let dt = ((points[b].t - points[a].t) as f32).max(1.0);
    let speed = if b > a { points[a].pos.distance(points[b].pos) / dt * 1000.0 } else { 0.0 };
    let p = points[index];
    let old = width_model(brush, c, Some(p.force.min(1.0)), speed, p.altitude, arc);
    let nf = force.unwrap_or(p.force);
    let na = altitude.unwrap_or(p.altitude);
    let new = width_model(brush, c, Some(nf.min(1.0)), speed, na, arc);
    let q = &mut points[index];
    if old.0 > 1e-6 {
        q.width *= new.0 / old.0;
    }
    if old.1 > 1e-6 {
        q.opacity = (q.opacity * new.1 / old.1).clamp(0.0, 1.0);
    }
    q.force = nf;
    q.altitude = na;
    if let Some(az) = azimuth {
        q.azimuth = az;
    }
    true
}

/// Modèle de largeur et d'opacité d'une plume pour une pression (`None` = appareil sans
/// pression), une vitesse (pt/s), une altitude (rad) et une abscisse curviligne (pt).
///
/// * bille / tirets / points / surligneur à largeur fixe : loi vitesse → largeur du Desktop [O] ;
/// * stylo-plume, crayon, calligraphie, surligneur à pression : modèles iPad provisoires [iPad].
pub fn width_model(b: &Brush, c: &InkConstants, pressure: Option<f32>, speed: f32, altitude: f32, arc: f32) -> (f32, f32) {
    let w = b.width;
    let p = pressure.unwrap_or(c.nominal_pressure).clamp(0.0, 1.0);
    let web_law = || if c.velocity_law_fixed_width >= 0.5 { w * c.velocity_multiplier(w, speed / 1000.0) } else { w };
    match b.kind() {
        PenKind::Fountain => {
            let f = if pressure.is_some() {
                c.fountain_min_ratio + (c.fountain_max_ratio - c.fountain_min_ratio) * p.powf(c.fountain_pressure_gamma)
            } else {
                1.0
            };
            let v = 1.0 - c.fountain_velocity_thinning * smoothstep(0.0, c.fountain_velocity_ref, speed);
            (w * f * v * start_taper(c, w, arc), 1.0)
        }
        PenKind::Pencil => {
            let tilt = (1.0 - altitude / FRAC_PI_2).clamp(0.0, 1.0);
            let tilt_w = 1.0 + (c.pencil_tilt_width_max - 1.0) * tilt.powf(1.5);
            let width = w * tilt_w * (0.8 + 0.4 * p);
            let opacity = lerp(c.pencil_opacity_min, c.pencil_opacity_max, p.powf(0.8));
            // Couché, la mine dépose moins : opacité réduite pour l'ombrage.
            (width, opacity * (1.0 - 0.45 * tilt))
        }
        PenKind::Calligraphy => (w * (0.8 + 0.4 * p), 1.0),
        PenKind::Highlighter if b.style == StrokeStyle::VariableWidth && pressure.is_some() => {
            (w * (c.fountain_min_ratio + (1.0 - c.fountain_min_ratio) * p * 2.0).min(1.3), 1.0)
        }
        PenKind::Ballpoint | PenKind::Highlighter => (web_law(), 1.0),
        _ => (w, 1.0),
    }
}

fn taper_len(c: &InkConstants, w: f32, factor: f32) -> f32 {
    (factor * w).min(c.taper_max_len).max(0.5)
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

fn start_taper(c: &InkConstants, w: f32, arc: f32) -> f32 {
    let l = taper_len(c, w, c.taper_start_factor);
    // Le départ est moins effilé que la fin (pose du stylet).
    let min = lerp(c.taper_min_ratio, 1.0, 0.35);
    lerp(min, 1.0, ease_out(arc / l))
}

/// Effilement final (stylo-plume) proportionnel à la vitesse de levée.
fn apply_end_taper(points: &mut [StrokePoint], b: &Brush, c: &InkConstants, end_speed: f32) {
    if b.kind() != PenKind::Fountain || points.len() < 3 {
        return;
    }
    let amount = smoothstep(40.0, 500.0, end_speed);
    if amount <= 0.0 {
        return;
    }
    let l = taper_len(c, b.width, c.taper_end_factor);
    let min = lerp(1.0, c.taper_min_ratio, amount);
    let mut acc = 0.0;
    let n = points.len();
    for i in (0..n).rev() {
        if i + 1 < n {
            acc += points[i].pos.distance(points[i + 1].pos);
        }
        if acc >= l {
            break;
        }
        points[i].width *= lerp(min, 1.0, ease_out(acc / l));
    }
}

/// Utilitaire : construit un trait d'un bloc à partir d'échantillons (tests, rejeu, synthèse).
pub fn build_stroke(brush: Brush, c: &InkConstants, samples: &[InputSample]) -> Option<Stroke> {
    let (first, rest) = samples.split_first()?;
    let mut b = StrokeBuilder::begin(brush, c, first);
    b.set_prediction(Prediction::Off);
    for s in rest {
        b.add(s);
    }
    Some(b.finish())
}

/// Point d'un trait d'un seul échantillon (tapotement) : utile aux tests.
pub fn dot_stroke(brush: Brush, c: &InkConstants, at: Vec2) -> Stroke {
    build_stroke(brush, c, &[InputSample::new(at.x, at.y, 0.0)]).unwrap_or_else(|| Stroke::new(brush, vec![StrokePoint::new(vec2(at.x, at.y), brush.width)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_samples(n: usize, speed_pt_per_ms: f32, pressure: Option<f32>) -> Vec<InputSample> {
        (0..n)
            .map(|i| {
                let t = i as f64 * 8.0;
                InputSample { pressure, ..InputSample::new(10.0 + i as f32 * 8.0 * speed_pt_per_ms, 50.0, t) }
            })
            .collect()
    }

    #[test]
    fn ballpoint_is_fixed_width() {
        let c = InkConstants::default();
        let s = build_stroke(Brush::ballpoint(&c), &c, &line_samples(50, 0.3, Some(0.9))).unwrap();
        // Loi Desktop : à vitesse « réaliste » (ms), le multiplicateur vaut ~s(w) = 1,29 pour 2 pt.
        let expected = c.pen_width * c.velocity_multiplier(c.pen_width, 0.0);
        assert!((expected / c.pen_width - 1.2897).abs() < 1e-3);
        assert!(s.points.iter().all(|p| (p.width - expected).abs() / expected < 0.01), "{:?}", s.points[3].width);
        assert!(s.points.iter().all(|p| p.force == 0.9));
        let mouse = build_stroke(Brush::ballpoint(&c), &c, &line_samples(20, 0.3, None)).unwrap();
        assert!(mouse.points.iter().all(|p| p.force == 1.0));
    }

    #[test]
    fn fountain_pressure_and_taper() {
        let c = InkConstants::default();
        let light = build_stroke(Brush::fountain(&c), &c, &line_samples(60, 0.1, Some(0.15))).unwrap();
        let heavy = build_stroke(Brush::fountain(&c), &c, &line_samples(60, 0.1, Some(0.95))).unwrap();
        let mid = |s: &Stroke| s.points[s.points.len() / 2].width;
        assert!(mid(&heavy) > mid(&light) * 1.8, "{} vs {}", mid(&heavy), mid(&light));
        // Effilement de départ : premier point plus fin que le milieu.
        assert!(heavy.points[0].width < mid(&heavy) * 0.8);
        // Effilement de fin après un trait rapide.
        let fast = build_stroke(Brush::fountain(&c), &c, &line_samples(60, 1.0, Some(0.6))).unwrap();
        let last = fast.points.last().unwrap().width;
        assert!(last < mid(&fast) * 0.5, "fin {last} vs milieu {}", mid(&fast));
    }

    #[test]
    fn fountain_velocity_thins_with_mouse() {
        let c = InkConstants::default();
        let slow = build_stroke(Brush::fountain(&c), &c, &line_samples(60, 0.05, None)).unwrap();
        let fast = build_stroke(Brush::fountain(&c), &c, &line_samples(60, 1.5, None)).unwrap();
        let mid = |s: &Stroke| s.points[s.points.len() / 2].width;
        assert!(mid(&fast) < mid(&slow) * 0.85);
    }

    #[test]
    fn pencil_pressure_to_opacity_and_tilt_to_width() {
        let c = InkConstants::default();
        let b = Brush::pencil(&c, 7);
        let (w_up, o_light) = width_model(&b, &c, Some(0.1), 0.0, FRAC_PI_2, 20.0);
        let (_, o_heavy) = width_model(&b, &c, Some(0.9), 0.0, FRAC_PI_2, 20.0);
        let (w_flat, _) = width_model(&b, &c, Some(0.1), 0.0, 0.2, 20.0);
        assert!(o_heavy > o_light + 0.3);
        assert!(w_flat > w_up * 2.0);
    }

    #[test]
    fn smoother_matches_reference() {
        let c = InkConstants::default();
        let mut sm = WidthSmoother::new(&c);
        assert_eq!(sm.push(1.0), 1.0);
        // Valeur non retenue (une sur deux) : moyenne inchangée.
        assert_eq!(sm.push(5.0), 1.0);
        // Retenue mais bornée à ×1,25.
        assert!((sm.push(5.0) - (1.0 + 1.25) / 2.0).abs() < 1e-6);
    }

    #[test]
    fn prediction_is_replaced() {
        let c = InkConstants::default();
        let s = line_samples(10, 0.3, Some(0.5));
        let mut b = StrokeBuilder::begin(Brush::ballpoint(&c), &c, &s[0]);
        for x in &s[1..5] {
            b.add(x);
        }
        b.set_predicted(&[s[5].predicted(), s[6].predicted()]);
        assert_eq!(b.predicted().len(), 2);
        let stable = b.points().len();
        b.add(&s[5]);
        assert!(b.predicted().is_empty() || b.predicted()[0].pos.x > b.points().last().unwrap().pos.x);
        assert_eq!(b.points().len(), stable + 1);
    }

    #[test]
    fn hold_straightens() {
        let c = InkConstants::default();
        let mut b = StrokeBuilder::begin(Brush::highlighter(&c), &c, &InputSample::new(0.0, 0.0, 0.0));
        for i in 1..40 {
            let x = i as f32 * 3.0;
            b.add(&InputSample::new(x, (x * 0.2).sin() * 4.0, i as f64 * 8.0));
        }
        assert!(!b.update_hold(320.0));
        assert!(b.update_hold(320.0 + c.hold_ms as f64 + 1.0));
        let s = b.finish();
        let (a, z) = (s.points[0].pos, s.points.last().unwrap().pos);
        assert!(s.points.iter().all(|p| crate::geom::point_segment_distance(p.pos, a, z).0 < 0.01));
    }
}
