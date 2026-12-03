// Shaders de Dowze Note : encre (contours tessellés), papier analytique, composition des tuiles.
// Toutes les couleurs sortent en alpha prémultiplié.

struct Globals {
    // clip = pos * xform.xy + xform.zw
    xform: vec4<f32>,
    // x : pixels par pt, y : temps (ms), z : taille du grain du crayon (pt), w : libre
    misc: vec4<f32>,
    // rectangle de page (pt) : x0, y0, x1, y1
    page: vec4<f32>,
    paper_bg: vec4<f32>,
    paper_line: vec4<f32>,
    // x : motif (0 aucun, 1 lignes, 2 grille, 3 points), y : espacement, z : épaisseur de ligne, w : rayon des points
    paper: vec4<f32>,
    // marges : haut, droite, bas, gauche
    margins: vec4<f32>,
    // x : motif jusqu'aux bords (bleeds), y : motif centré, z/w : alpha min/max du grain du crayon
    flags: vec4<f32>,
    // x : tableau blanc (grille de points adaptative)
    extra: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;

struct InkIn {
    @location(0) pos: vec2<f32>,
    @location(1) z: f32,
    @location(2) color: vec4<f32>,
    @location(3) opacity: f32,
    @location(4) kind: u32,
};

struct InkOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) page_pos: vec2<f32>,
    @location(2) opacity: f32,
    @location(3) @interpolate(flat) kind: u32,
};

@vertex
fn vs_ink(v: InkIn) -> InkOut {
    var o: InkOut;
    o.clip = vec4<f32>(v.pos * g.xform.xy + g.xform.zw, v.z, 1.0);
    o.color = v.color;
    o.page_pos = v.pos;
    o.opacity = v.opacity;
    o.kind = v.kind;
    return o;
}

// --- Grain du crayon : copie conforme de nb_ink::noise ---
fn hash2(x: i32, y: i32, seed: u32) -> f32 {
    var h: u32 = (bitcast<u32>(x) * 0x8da6b343u) ^ (bitcast<u32>(y) * 0xd8163841u) ^ (seed * 0xcb1ab31fu);
    h = h * 747796405u + 2891336453u;
    h = ((h >> ((h >> 28u) + 4u)) ^ h) * 277803737u;
    h = (h >> 22u) ^ h;
    return f32(h >> 8u) / 16777216.0;
}

fn value_noise(p: vec2<f32>, seed: u32) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let xi = i32(i.x);
    let yi = i32(i.y);
    let a = hash2(xi, yi, seed);
    let b = hash2(xi + 1, yi, seed);
    let c = hash2(xi, yi + 1, seed);
    let d = hash2(xi + 1, yi + 1, seed);
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn grain(p: vec2<f32>, cell: f32, seed: u32) -> f32 {
    let n1 = value_noise(p / cell, seed);
    let n2 = value_noise(p / (cell * 0.43), seed ^ 0x9e3779b9u);
    return n1 * 0.65 + n2 * 0.35;
}

fn ink_color(i: InkOut) -> vec4<f32> {
    let mode = i.kind & 0xffu;
    let seed = i.kind >> 8u;
    var rgb = i.color.rgb;
    var a = i.color.a * i.opacity;
    if (mode == 1u) {
        // Crayon : alpha du grain entre ALPHA_MIN et ALPHA_MAX selon un bruit de valeur
        // (constantes-rendu §5.1), l'alpha de la couleur étant ignoré ; la pression (opacité du
        // sommet, modèle iPad provisoire) module l'ensemble. Le grain est ancré dans la page et
        // décalé par la graine du trait (hypothèse iPad : `backingPencilSeed`).
        let cell = g.misc.z;
        let fill = clamp(i.opacity, 0.0, 1.0);
        let n = grain(i.page_pos, cell, seed);
        let lo = g.flags.z;
        let hi = g.flags.w;
        // Plus d'appui : plus de grains « remplis » (seuil qui descend).
        let t = 1.0 - fill;
        let cov = smoothstep(t - 0.35, t + 0.35, n);
        let textured = mix(lo, hi, cov);
        // Grain plus fin qu'un pixel : on revient à la couverture moyenne (anti-crénelage).
        let px = cell * g.misc.x;
        let k = smoothstep(0.5, 1.6, px);
        a = mix(mix(lo, hi, fill), textured, k) * (0.55 + 0.45 * fill);
    } else if (mode == 2u) {
        // Ruban d'étude : 9 motifs procéduraux (motif = bits 8..15), révélé = bit 16.
        let pattern = (i.kind >> 8u) & 0xffu;
        let revealed = ((i.kind >> 16u) & 1u) == 1u;
        let p = i.page_pos;
        var m = 0.0;
        if (pattern == 1u) {
            m = step(0.5, fract((p.x + p.y) / 6.0));
        } else if (pattern == 2u) {
            m = 1.0 - smoothstep(1.2, 1.7, length(fract(p / 6.0) * 6.0 - vec2<f32>(3.0)));
        } else if (pattern == 3u) {
            let c = floor(p / 5.0);
            m = f32((i32(c.x) + i32(c.y)) & 1);
        } else if (pattern == 4u) {
            m = 1.0 - smoothstep(0.4, 0.9, abs(fract(p.y / 6.0 + 0.25 * sin(p.x / 3.0)) - 0.5) * 6.0);
        } else if (pattern == 5u) {
            m = 1.0 - smoothstep(0.4, 0.9, abs(fract(p.y / 6.0 + abs(fract(p.x / 6.0) - 0.5)) - 0.5) * 6.0);
        } else if (pattern == 6u) {
            // « Étoiles » : croix à quatre branches.
            let q = abs(fract(p / 8.0) * 8.0 - vec2<f32>(4.0));
            m = 1.0 - smoothstep(0.5, 1.0, min(q.x * 0.35 + q.y, q.y * 0.35 + q.x) - 1.2);
        } else if (pattern == 7u) {
            // « Cœurs » : deux lobes et une pointe.
            let q = fract(p / 9.0) * 9.0 - vec2<f32>(4.5, 4.0);
            let lobes = min(length(q - vec2<f32>(-1.1, -0.6)), length(q - vec2<f32>(1.1, -0.6)));
            let tip = abs(q.x) + max(q.y, 0.0) * 0.9;
            m = 1.0 - smoothstep(1.3, 1.7, min(lobes, tip - 0.6));
        } else if (pattern == 8u) {
            // « Fleurs » : cinq pétales autour d'un cœur.
            let q = fract(p / 10.0) * 10.0 - vec2<f32>(5.0);
            let ang = atan2(q.y, q.x);
            let r = length(q);
            m = 1.0 - smoothstep(0.0, 0.4, r - (1.6 + 1.0 * cos(5.0 * ang)));
        }
        rgb = mix(rgb, vec3<f32>(1.0), 0.38 * m);
        if (revealed) {
            a = a * 0.18;
        }
    }
    return vec4<f32>(rgb * a, a);
}

@fragment
fn fs_ink(i: InkOut) -> @location(0) vec4<f32> {
    return ink_color(i);
}

// Mélange « multiplier » (surligneur en direct : reste sous l'encre noire).
// Pipeline : couleur = src × dst.
@fragment
fn fs_ink_multiply(i: InkOut) -> @location(0) vec4<f32> {
    let c = ink_color(i);
    return vec4<f32>(vec3<f32>(1.0) - vec3<f32>(c.a) + c.rgb, 1.0);
}

// --- Papier analytique ---
struct PaperOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) page_pos: vec2<f32>,
};

@vertex
fn vs_paper(@builtin(vertex_index) vi: u32) -> PaperOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0)
    );
    let c = corners[vi];
    let p = mix(g.page.xy, g.page.zw, c);
    var o: PaperOut;
    o.clip = vec4<f32>(p * g.xform.xy + g.xform.zw, 0.0, 1.0);
    o.page_pos = p;
    return o;
}

// Couverture d'une ligne d'épaisseur w_px à la distance d_px (les lignes plus fines qu'un
// pixel gardent leur intensité moyenne).
fn line_cov(d_px: f32, w_px: f32) -> f32 {
    let ww = max(w_px, 1.0);
    return clamp(0.5 + ww * 0.5 - d_px, 0.0, 1.0) * (w_px / ww);
}

@fragment
fn fs_paper(i: PaperOut) -> @location(0) vec4<f32> {
    let px = g.misc.x;
    let s = g.paper.y;
    let flair = u32(g.paper.x + 0.5);
    let p = i.page_pos;
    var inner_min = g.page.xy + vec2<f32>(g.margins.w, g.margins.x);
    var inner_max = g.page.zw - vec2<f32>(g.margins.y, g.margins.z);
    if (g.flags.x > 0.5) {
        inner_min = g.page.xy;
        inner_max = g.page.zw;
    }
    var origin = g.page.xy;
    if (g.flags.y > 0.5) {
        let size = g.page.zw - g.page.xy;
        origin = g.page.xy + (size - floor(size / s) * s) * 0.5;
    }
    var cov = 0.0;
    if (g.extra.x > 0.5) {
        // Tableau blanc : grille de points de pas 24, ×4 tant que le pas à l'écran < 16 px ;
        // la grille fine apparaît en douceur (constantes-rendu §11.3).
        var step = 24.0;
        for (var i = 0; i < 8; i = i + 1) {
            if (step * px >= 16.0) { break; }
            step = step * 4.0;
        }
        let fine = smoothstep(0.0, 1.0, (step * px - 16.0) / 12.0);
        let r = max(1.0, g.paper.w * px);
        let dc = length(abs(fract(p / (step * 4.0) + 0.5) - 0.5) * step * 4.0 * px);
        let df = length(abs(fract(p / step + 0.5) - 0.5) * step * px);
        cov = max(clamp(r + 0.5 - dc, 0.0, 1.0), clamp(r + 0.5 - df, 0.0, 1.0) * fine);
        let cw = mix(g.paper_bg.rgb, g.paper_line.rgb, cov * g.paper_line.a);
        return vec4<f32>(cw, 1.0);
    }
    let q = (p - origin) / s;
    let dist = abs(fract(q + 0.5) - 0.5) * s * px; // distance (px) à la ligne la plus proche, par axe
    let inside = all(p >= inner_min) && all(p <= inner_max);
    if (inside) {
        let w = g.paper.z * px;
        if (flair == 1u) {
            cov = line_cov(dist.y, w);
        } else if (flair == 2u) {
            cov = max(line_cov(dist.x, w), line_cov(dist.y, w));
        } else if (flair == 3u) {
            let r = g.paper.w * px;
            let d = length(dist);
            let rr = max(r, 0.7);
            cov = clamp(rr + 0.5 - d, 0.0, 1.0) * min(1.0, (r * r) / (rr * rr));
        }
    }
    let c = mix(g.paper_bg.rgb, g.paper_line.rgb, cov * g.paper_line.a);
    return vec4<f32>(c, 1.0);
}

// --- Composition des tuiles ---
struct TileIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
};

struct TileOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@group(1) @binding(0) var tile_tex: texture_2d<f32>;
@group(1) @binding(1) var tile_smp: sampler;

@vertex
fn vs_tile(v: TileIn) -> TileOut {
    var o: TileOut;
    o.clip = vec4<f32>(v.pos * g.xform.xy + g.xform.zw, 0.0, 1.0);
    o.uv = v.uv;
    return o;
}

@fragment
fn fs_tile(i: TileOut) -> @location(0) vec4<f32> {
    return textureSample(tile_tex, tile_smp, i.uv);
}
