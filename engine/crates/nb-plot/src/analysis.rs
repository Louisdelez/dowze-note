//! Échantillonnage adaptatif et points remarquables (racines, extremums, intersections,
//! asymptotes verticales).

/// Point d'une polyligne échantillonnée, ou coupure (`None`) : asymptote, saut, hors domaine.
pub type Sample = Option<(f64, f64)>;

/// Repère écran pour l'échantillonnage : (x, y) données → pixels/points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
    /// Taille de la zone de tracé (pt).
    pub width: f64,
    pub height: f64,
}

impl View {
    pub fn sx(&self, x: f64) -> f64 {
        (x - self.x0) / (self.x1 - self.x0) * self.width
    }
    pub fn sy(&self, y: f64) -> f64 {
        // y vers le bas.
        (self.y1 - y) / (self.y1 - self.y0) * self.height
    }
}

/// Réglages de l'échantillonnage.
#[derive(Clone, Copy, Debug)]
pub struct SampleOptions {
    /// Intervalles initiaux réguliers.
    pub initial: usize,
    /// Profondeur maximale de subdivision.
    pub max_depth: u32,
    /// Écart toléré entre le milieu et la corde (pt).
    pub tolerance: f64,
    /// Nombre maximal d'évaluations (garde-fou pour sin(1/x)…).
    pub budget: usize,
    /// La fonction a des sauts (floor, mod…) : couper au lieu de relier.
    pub steps: bool,
}

impl Default for SampleOptions {
    fn default() -> Self {
        SampleOptions { initial: 96, max_depth: 14, tolerance: 0.15, budget: 40_000, steps: false }
    }
}

struct Sampler<'a, F: Fn(f64) -> f64> {
    f: &'a F,
    view: View,
    opt: SampleOptions,
    evals: usize,
    out: Vec<Sample>,
}

fn finite(v: f64) -> bool {
    v.is_finite()
}

impl<F: Fn(f64) -> f64> Sampler<'_, F> {
    fn eval(&mut self, x: f64) -> f64 {
        self.evals += 1;
        (self.f)(x)
    }

    fn push(&mut self, p: Sample) {
        match (p, self.out.last()) {
            (None, Some(None)) | (None, None) => {}
            (Some(q), Some(Some(last))) if *last == q => {}
            _ => self.out.push(p),
        }
    }

    fn subdivide(&mut self, a: f64, fa: f64, b: f64, fb: f64, depth: u32) {
        let m = 0.5 * (a + b);
        let can_split = depth < self.opt.max_depth && self.evals < self.opt.budget;
        let (ok_a, ok_b) = (finite(fa), finite(fb));
        if !ok_a || !ok_b {
            if ok_a == ok_b {
                // Deux bords hors domaine : un morceau défini peut se cacher au milieu.
                if can_split && depth < 6 {
                    let fm = self.eval(m);
                    self.subdivide(a, fa, m, fm, depth + 1);
                    self.subdivide(m, fm, b, fb, depth + 1);
                } else {
                    self.push(None);
                }
                return;
            }
            // Bord du domaine (sqrt, ln) ou pôle (1/x = ±inf) : on resserre.
            if can_split {
                let fm = self.eval(m);
                self.subdivide(a, fa, m, fm, depth + 1);
                self.subdivide(m, fm, b, fb, depth + 1);
            } else {
                if ok_a {
                    self.push(Some((a, fa)));
                }
                // Infini signé : la courbe file vers le bord de la vue.
                let inf = if ok_a { fb } else { fa };
                if inf.is_infinite() {
                    let x = if ok_a { a } else { b };
                    let y = if inf > 0.0 { self.view.y1 + (self.view.y1 - self.view.y0) * 4.0 } else { self.view.y0 - (self.view.y1 - self.view.y0) * 4.0 };
                    if ok_a {
                        self.push(Some((x, y)));
                        self.push(None);
                    } else {
                        self.push(None);
                        self.push(Some((x, y)));
                    }
                } else {
                    self.push(None);
                }
                if ok_b {
                    self.push(Some((b, fb)));
                }
            }
            return;
        }
        let fm = self.eval(m);
        let v = self.view;
        let (pa, pb) = ((v.sx(a), v.sy(fa)), (v.sx(b), v.sy(fb)));
        let dev = if finite(fm) {
            let pm = (v.sx(m), v.sy(fm));
            // Écart vertical du milieu à la corde (en pt) — robuste pour les grandes pentes.
            let mid = 0.5 * (pa.1 + pb.1);
            (pm.1 - mid).abs()
        } else {
            f64::INFINITY
        };
        // Morceau entièrement hors de la vue et loin : pas besoin de détail.
        let h = v.height;
        let off = (pa.1 < -h && pb.1 < -h && finite(fm) && v.sy(fm) < -h) || (pa.1 > 2.0 * h && pb.1 > 2.0 * h && finite(fm) && v.sy(fm) > 2.0 * h);
        if dev > self.opt.tolerance && can_split && !off {
            self.subdivide(a, fa, m, fm, depth + 1);
            self.subdivide(m, fm, b, fb, depth + 1);
            return;
        }
        // Garde d'asymptote / de saut : à la profondeur maximale, une corde qui traverse plus
        // que la vue (ou un saut d'une fonction en escalier) n'est pas tracée.
        let jump = (pb.1 - pa.1).abs();
        let width = (pb.0 - pa.0).abs().max(1e-9);
        let blowup = jump > 2.0 * h && (fa.signum() != fb.signum() || jump / width > 1e4);
        let step = self.opt.steps && jump > 2.0 && dev > self.opt.tolerance;
        if !can_split && (blowup || step) {
            self.push(Some((a, fa)));
            self.push(None);
            self.push(Some((b, fb)));
            return;
        }
        self.push(Some((a, fa)));
        if finite(fm) && dev > self.opt.tolerance {
            self.push(Some((m, fm)));
        }
        self.push(Some((b, fb)));
    }
}

/// Échantillonne `f` sur `[view.x0, view.x1]` en s'adaptant à la courbure (en pt écran).
pub fn sample<F: Fn(f64) -> f64>(f: &F, view: View, opt: SampleOptions) -> Vec<Sample> {
    let mut s = Sampler { f, view, opt, evals: 0, out: Vec::new() };
    let n = opt.initial.max(2);
    let xs: Vec<f64> = (0..=n).map(|i| view.x0 + (view.x1 - view.x0) * i as f64 / n as f64).collect();
    let ys: Vec<f64> = xs.iter().map(|&x| s.eval(x)).collect();
    for i in 0..n {
        s.subdivide(xs[i], ys[i], xs[i + 1], ys[i + 1], 0);
    }
    while matches!(s.out.last(), Some(None)) {
        s.out.pop();
    }
    s.out
}

/// Bissection sur un changement de signe.
fn bisect<F: Fn(f64) -> f64>(f: &F, mut a: f64, mut fa: f64, mut b: f64) -> f64 {
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if m == a || m == b {
            break;
        }
        let fm = f(m);
        if fm == 0.0 {
            return m;
        }
        if (fm < 0.0) == (fa < 0.0) {
            a = m;
            fa = fm;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

/// Minimum local par la section dorée.
fn golden_min<F: Fn(f64) -> f64>(f: &F, mut a: f64, mut b: f64) -> f64 {
    let g = 0.5 * (5f64.sqrt() - 1.0);
    let mut c = b - g * (b - a);
    let mut d = a + g * (b - a);
    let (mut fc, mut fd) = (f(c), f(d));
    for _ in 0..120 {
        if (b - a).abs() < 1e-13 * (1.0 + a.abs()) {
            break;
        }
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - g * (b - a);
            fc = f(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + g * (b - a);
            fd = f(d);
        }
    }
    0.5 * (a + b)
}

/// Échelle typique de |f| sur l'intervalle (médiane des valeurs finies), pour les seuils.
fn scale<F: Fn(f64) -> f64>(f: &F, x0: f64, x1: f64) -> f64 {
    let mut v: Vec<f64> = (0..=200).map(|i| f(x0 + (x1 - x0) * i as f64 / 200.0).abs()).filter(|v| v.is_finite()).collect();
    if v.is_empty() {
        return 1.0;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2].max(1e-3)
}

fn dedup(mut xs: Vec<f64>, tol: f64) -> Vec<f64> {
    xs.sort_by(|a, b| a.total_cmp(b));
    let mut out: Vec<f64> = Vec::new();
    for x in xs {
        if out.last().is_none_or(|l| (x - l).abs() > tol) {
            out.push(x);
        }
    }
    out
}

/// Racines de `f` dans `[x0, x1]` (changements de signe affinés ; racines doubles par minimum
/// de |f|). Les changements de signe sur un pôle (tan, 1/x) sont écartés.
pub fn roots<F: Fn(f64) -> f64>(f: &F, x0: f64, x1: f64) -> Vec<f64> {
    let n = 4000;
    let dx = (x1 - x0) / n as f64;
    let sc = scale(f, x0, x1);
    let eps = 1e-7 * sc.max(1.0);
    let mut out = Vec::new();
    let xs: Vec<f64> = (0..=n).map(|i| x0 + dx * i as f64).collect();
    let ys: Vec<f64> = xs.iter().map(|&x| f(x)).collect();
    for i in 0..n {
        let (a, b, fa, fb) = (xs[i], xs[i + 1], ys[i], ys[i + 1]);
        if !fa.is_finite() || !fb.is_finite() {
            continue;
        }
        if fa == 0.0 {
            out.push(a);
            continue;
        }
        if (fa < 0.0) != (fb < 0.0) && fb != 0.0 {
            let r = bisect(f, a, fa, b);
            if f(r).abs() <= eps.max(1e-9 * (fa.abs().min(fb.abs()))) || f(r).abs() < 1e-6 * sc {
                out.push(r);
            }
        }
    }
    if ys[n] == 0.0 {
        out.push(xs[n]);
    }
    // Racines doubles (x² au point 0) : minimum local de |f| proche de 0 sans changement de signe.
    for i in 1..n {
        let (l, m, r) = (ys[i - 1].abs(), ys[i].abs(), ys[i + 1].abs());
        if l.is_finite() && m.is_finite() && r.is_finite() && m <= l && m <= r && m < 1e-2 * sc && (ys[i - 1] < 0.0) == (ys[i + 1] < 0.0) {
            let x = golden_min(&|x: f64| f(x).abs(), xs[i - 1], xs[i + 1]);
            if f(x).abs() < 1e-9 * sc.max(1.0) {
                out.push(x);
            }
        }
    }
    dedup(out, (x1 - x0) * 1e-6)
}

/// Extremum local.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Extremum {
    pub x: f64,
    pub y: f64,
    pub max: bool,
}

/// Minimums et maximums locaux de `f` dans `]x0, x1[` (pas aux bornes, pas sur les pôles).
pub fn extrema<F: Fn(f64) -> f64>(f: &F, x0: f64, x1: f64) -> Vec<Extremum> {
    let n = 4000;
    let dx = (x1 - x0) / n as f64;
    let sc = scale(f, x0, x1);
    let xs: Vec<f64> = (0..=n).map(|i| x0 + dx * i as f64).collect();
    let ys: Vec<f64> = xs.iter().map(|&x| f(x)).collect();
    let mut out: Vec<Extremum> = Vec::new();
    for i in 1..n {
        let (l, m, r) = (ys[i - 1], ys[i], ys[i + 1]);
        if !(l.is_finite() && m.is_finite() && r.is_finite()) {
            continue;
        }
        let is_max = m > l && m >= r;
        let is_min = m < l && m <= r;
        if !(is_max || is_min) {
            continue;
        }
        let x = if is_max { golden_min(&|x: f64| -f(x), xs[i - 1], xs[i + 1]) } else { golden_min(f, xs[i - 1], xs[i + 1]) };
        let y = f(x);
        // Pôle (|f| énorme) ou saut : pas un extremum lisse.
        if !y.is_finite() || y.abs() > 1e6 * sc {
            continue;
        }
        // Plateau d'une fonction en escalier : écart trop petit face au pas.
        if (m - l).abs() < 1e-12 && (m - r).abs() < 1e-12 {
            continue;
        }
        if out.last().is_some_and(|e| (e.x - x).abs() < dx * 2.0) {
            continue;
        }
        out.push(Extremum { x, y, max: is_max });
    }
    out
}

/// Intersections de `f` et `g` : racines de `f − g`.
pub fn intersections<F: Fn(f64) -> f64, G: Fn(f64) -> f64>(f: &F, g: &G, x0: f64, x1: f64) -> Vec<(f64, f64)> {
    let h = |x: f64| f(x) - g(x);
    roots(&h, x0, x1).into_iter().map(|x| (x, 0.5 * (f(x) + g(x)))).filter(|(_, y)| y.is_finite()).collect()
}

/// Asymptotes verticales dans `[x0, x1]` : |f| qui explose (pôle simple ou double) ou valeur
/// infinie.
pub fn vertical_asymptotes<F: Fn(f64) -> f64>(f: &F, x0: f64, x1: f64) -> Vec<f64> {
    let n = 4000;
    let dx = (x1 - x0) / n as f64;
    let sc = scale(f, x0, x1);
    let xs: Vec<f64> = (0..=n).map(|i| x0 + dx * i as f64).collect();
    let ys: Vec<f64> = xs.iter().map(|&x| f(x)).collect();
    let mut out = Vec::new();
    for i in 0..n {
        let (fa, fb) = (ys[i], ys[i + 1]);
        if fa.is_infinite() {
            out.push(xs[i]);
            continue;
        }
        if !fa.is_finite() || !fb.is_finite() {
            continue;
        }
        // Candidat : grande valeur près de l'intervalle ; on resserre par maximum de |f|.
        let big = fa.abs().max(fb.abs());
        if big < 20.0 * sc {
            continue;
        }
        let x = golden_min(&|x: f64| -f(x).abs().min(1e300), xs[i], xs[i + 1]);
        let v = f(x).abs();
        if v.is_infinite() || v > 1e7 * sc {
            // Vrai pôle : |f| croît sans borne en s'en approchant (et pas une simple pente forte).
            let near = f(x + 1e-9 * (1.0 + x.abs())).abs().max(f(x - 1e-9 * (1.0 + x.abs())).abs());
            if near > 1e6 * sc || near.is_infinite() || near.is_nan() {
                out.push(x);
            }
        }
    }
    dedup(out, dx * 1.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-7
    }

    #[test]
    fn root_finding() {
        let r = roots(&|x: f64| x * x - 2.0, -10.0, 10.0);
        assert_eq!(r.len(), 2);
        assert!(close(r[0], -2f64.sqrt()) && close(r[1], 2f64.sqrt()));
        // Racine double.
        let r = roots(&|x: f64| (x - 1.0) * (x - 1.0), -10.0, 10.0);
        assert_eq!(r.len(), 1, "{r:?}");
        assert!((r[0] - 1.0).abs() < 1e-4);
        // tan : racines à kπ, pas aux pôles.
        let r = roots(&|x: f64| x.tan(), -4.0, 4.0);
        assert_eq!(r.len(), 3, "{r:?}");
        // 1/x : aucune racine.
        assert!(roots(&|x: f64| 1.0 / x, -5.0, 5.0).is_empty());
    }

    #[test]
    fn extrema_and_intersections() {
        let e = extrema(&|x: f64| x * x * x - 3.0 * x, -5.0, 5.0);
        assert_eq!(e.len(), 2);
        assert!(close(e[0].x, -1.0) && e[0].max && close(e[0].y, 2.0));
        assert!(close(e[1].x, 1.0) && !e[1].max);
        let i = intersections(&|x: f64| x * x, &|x: f64| 2.0 * x + 3.0, -10.0, 10.0);
        assert_eq!(i.len(), 2);
        assert!(close(i[0].0, -1.0) && close(i[1].0, 3.0) && close(i[1].1, 9.0));
        // Aucun extremum pour 1/x malgré le pôle.
        assert!(extrema(&|x: f64| 1.0 / x, -5.0, 5.0).is_empty());
    }

    #[test]
    fn asymptotes() {
        let a = vertical_asymptotes(&|x: f64| 1.0 / (x - 1.0), -5.0, 5.0);
        assert_eq!(a.len(), 1, "{a:?}");
        assert!((a[0] - 1.0).abs() < 1e-3);
        let a = vertical_asymptotes(&|x: f64| 1.0 / (x * x), -5.0, 5.0);
        assert_eq!(a.len(), 1, "{a:?}");
        let a = vertical_asymptotes(&|x: f64| x.tan(), -4.0, 4.0);
        assert_eq!(a.len(), 2, "{a:?}");
        assert!(vertical_asymptotes(&|x: f64| x * x, -5.0, 5.0).is_empty());
        assert!(vertical_asymptotes(&|x: f64| x.exp(), -5.0, 5.0).is_empty());
    }

    #[test]
    fn sampling_breaks_on_poles() {
        let view = View { x0: -5.0, x1: 5.0, y0: -5.0, y1: 5.0, width: 400.0, height: 400.0 };
        let s = sample(&|x: f64| 1.0 / x, view, SampleOptions::default());
        // Deux branches séparées par une coupure.
        let breaks = s.iter().filter(|p| p.is_none()).count();
        assert!(breaks >= 1, "{breaks}");
        // Aucun segment ne relie y très négatif à y très positif.
        for w in s.windows(2) {
            if let (Some(a), Some(b)) = (w[0], w[1]) {
                assert!(!(a.0 < 0.0 && b.0 > 0.0), "branche reliée à travers le pôle : {a:?} {b:?}");
            }
        }
        // Courbure : plus de points près de 0 qu'au loin.
        let near = s.iter().flatten().filter(|p| p.0.abs() < 1.0).count();
        let far = s.iter().flatten().filter(|p| p.0.abs() > 4.0).count();
        assert!(near > far, "{near} vs {far}");
    }

    #[test]
    fn sampling_domain_edge() {
        let view = View { x0: -5.0, x1: 5.0, y0: -1.0, y1: 3.0, width: 400.0, height: 400.0 };
        let s = sample(&|x: f64| if x < 0.0 { f64::NAN } else { x.sqrt() }, view, SampleOptions::default());
        let first = s.iter().flatten().next().copied().unwrap_or((9.0, 9.0));
        assert!(first.0.abs() < 1e-3, "bord du domaine : {first:?}");
    }

    #[test]
    fn sampling_budget() {
        let view = View { x0: -1.0, x1: 1.0, y0: -1.0, y1: 1.0, width: 400.0, height: 400.0 };
        let s = sample(&|x: f64| (1.0 / x).sin(), view, SampleOptions::default());
        assert!(s.len() < 200_000);
    }
}
