//! Bruit de grain du crayon, déterministe et identique au shader WGSL de `nb-render`.
//!
//! Bruit de valeur à deux octaves sur une grille de pas `cell` (pt), ancré dans le repère de la
//! page et décalé par la graine du trait (`backingPencilSeed`). Toute modification doit être
//! répercutée dans `nb-render/src/shaders/ink.wgsl` (fonction `grain`).

/// Hachage entier 32 bits (PCG simplifié) → [0, 1).
#[inline]
pub fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841) ^ seed.wrapping_mul(0xcb1ab31f);
    h = h.wrapping_mul(747796405).wrapping_add(2891336453);
    h = ((h >> ((h >> 28) + 4)) ^ h).wrapping_mul(277803737);
    h = (h >> 22) ^ h;
    (h >> 8) as f32 / 16777216.0
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let fx = x - xi;
    let fy = y - yi;
    let (xi, yi) = (xi as i32, yi as i32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (ux, uy) = (s(fx), s(fy));
    let a = hash2(xi, yi, seed);
    let b = hash2(xi + 1, yi, seed);
    let c = hash2(xi, yi + 1, seed);
    let d = hash2(xi + 1, yi + 1, seed);
    let ab = a + (b - a) * ux;
    let cd = c + (d - c) * ux;
    ab + (cd - ab) * uy
}

/// Grain 0..1 au point de page (x, y) pour une taille de grain `cell` (pt).
pub fn grain(x: f32, y: f32, cell: f32, seed: u32) -> f32 {
    let n1 = value_noise(x / cell, y / cell, seed);
    let n2 = value_noise(x / (cell * 0.43), y / (cell * 0.43), seed ^ 0x9e37_79b9);
    n1 * 0.65 + n2 * 0.35
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deterministic_and_bounded() {
        let mut sum = 0.0;
        for i in 0..1000 {
            let v = grain(i as f32 * 0.37, i as f32 * 0.11, 0.4, 42);
            assert!((0.0..=1.0).contains(&v));
            assert_eq!(v, grain(i as f32 * 0.37, i as f32 * 0.11, 0.4, 42));
            sum += v;
        }
        let mean = sum / 1000.0;
        assert!((mean - 0.5).abs() < 0.08, "{mean}");
        assert_ne!(grain(1.3, 2.7, 0.4, 1), grain(1.3, 2.7, 0.4, 2));
    }
}
