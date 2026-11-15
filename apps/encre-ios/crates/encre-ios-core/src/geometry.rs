//! Géométrie en points UIKit (f64, comme `CGFloat` sur les cibles 64 bits).

/// Point.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Taille.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Size {
    pub w: f64,
    pub h: f64,
}

/// Rectangle (origine en haut à gauche).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Marges (zone sûre, contenu).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Insets {
    pub top: f64,
    pub left: f64,
    pub bottom: f64,
    pub right: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }
    pub fn dist(self, o: Point) -> f64 {
        ((self.x - o.x).powi(2) + (self.y - o.y).powi(2)).sqrt()
    }
    pub fn len(self) -> f64 {
        self.x.hypot(self.y)
    }
    /// Barycentre (origine si la liste est vide).
    pub fn centroid(points: &[Point]) -> Point {
        if points.is_empty() {
            return Point::default();
        }
        let n = points.len() as f64;
        let (sx, sy) = points.iter().fold((0.0, 0.0), |(x, y), p| (x + p.x, y + p.y));
        Point::new(sx / n, sy / n)
    }
}

impl std::ops::Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point::new(self.x - o.x, self.y - o.y)
    }
}

impl std::ops::Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point::new(self.x + o.x, self.y + o.y)
    }
}

impl Size {
    pub const fn new(w: f64, h: f64) -> Self {
        Size { w, h }
    }
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Rect { x, y, w, h }
    }
    pub fn of_size(s: Size) -> Self {
        Rect::new(0.0, 0.0, s.w, s.h)
    }
    pub fn max_x(&self) -> f64 {
        self.x + self.w
    }
    pub fn max_y(&self) -> f64 {
        self.y + self.h
    }
    pub fn center(&self) -> Point {
        Point::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.y >= self.y && p.x <= self.max_x() && p.y <= self.max_y()
    }
    /// Rectangle réduit par des marges.
    pub fn inset(&self, i: Insets) -> Rect {
        Rect::new(self.x + i.left, self.y + i.top, (self.w - i.left - i.right).max(0.0), (self.h - i.top - i.bottom).max(0.0))
    }
    /// Déplace `self` pour qu'il tienne dans `bounds` (sans le redimensionner s'il tient).
    pub fn clamped_into(&self, bounds: &Rect) -> Rect {
        let x = self.x.min(bounds.max_x() - self.w).max(bounds.x);
        let y = self.y.min(bounds.max_y() - self.h).max(bounds.y);
        Rect::new(x, y, self.w, self.h)
    }
}

impl Insets {
    pub const fn new(top: f64, left: f64, bottom: f64, right: f64) -> Self {
        Insets { top, left, bottom, right }
    }
    pub const fn all(v: f64) -> Self {
        Insets { top: v, left: v, bottom: v, right: v }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_helpers() {
        let r = Rect::new(10.0, 10.0, 100.0, 50.0);
        assert_eq!(r.center(), Point::new(60.0, 35.0));
        assert!(r.contains(Point::new(110.0, 60.0)));
        assert!(!r.contains(Point::new(111.0, 60.0)));
        let b = Rect::new(0.0, 0.0, 80.0, 80.0);
        let c = Rect::new(50.0, -5.0, 40.0, 20.0).clamped_into(&b);
        assert_eq!(c, Rect::new(40.0, 0.0, 40.0, 20.0));
        assert_eq!(r.inset(Insets::all(5.0)), Rect::new(15.0, 15.0, 90.0, 40.0));
        assert_eq!(Point::centroid(&[Point::new(0.0, 0.0), Point::new(2.0, 4.0)]), Point::new(1.0, 2.0));
    }
}
