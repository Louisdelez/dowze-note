//! Simplification Douglas-Peucker avec contrôle des attributs (largeur, opacité).

use crate::geom::point_segment_distance;
use crate::stroke::StrokePoint;

/// Simplifie en gardant chaque point retiré à moins de `tol` (pt) du segment conservé et sa
/// largeur à moins de `width_tol` (fraction) de l'interpolation linéaire.
pub fn simplify(points: &[StrokePoint], tol: f32, width_tol: f32) -> Vec<StrokePoint> {
    let n = points.len();
    if n < 3 {
        return points.to_vec();
    }
    let mut keep = vec![false; n];
    keep[0] = true;
    keep[n - 1] = true;
    let mut stack = vec![(0usize, n - 1)];
    while let Some((a, b)) = stack.pop() {
        if b <= a + 1 {
            continue;
        }
        let pa = points[a];
        let pb = points[b];
        let mut worst = 0.0;
        let mut idx = 0;
        for (i, p) in points.iter().enumerate().take(b).skip(a + 1) {
            let (d, t) = point_segment_distance(p.pos, pa.pos, pb.pos);
            let w = pa.width + (pb.width - pa.width) * t;
            let o = pa.opacity + (pb.opacity - pa.opacity) * t;
            let e = (d / tol.max(1e-6))
                .max((p.width - w).abs() / (width_tol * p.width).max(0.005))
                .max((p.opacity - o).abs() / 0.02);
            if e > worst {
                worst = e;
                idx = i;
            }
        }
        if worst > 1.0 {
            keep[idx] = true;
            stack.push((a, idx));
            stack.push((idx, b));
        }
    }
    points.iter().zip(keep).filter_map(|(p, k)| k.then_some(*p)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::vec2;

    #[test]
    fn collinear_collapses() {
        let pts: Vec<_> = (0..100).map(|i| StrokePoint::new(vec2(i as f32, 0.0), 2.0)).collect();
        assert_eq!(simplify(&pts, 0.05, 0.05).len(), 2);
        let mut pts2 = pts.clone();
        pts2[50].width = 4.0;
        assert!(simplify(&pts2, 0.05, 0.05).len() >= 3);
    }
}
