//! La vue isométrique (ISO-0) : le terrain en losanges 2:1, relief lissé par
//! les coins des tuiles, ombre selon la pente — **sans dépendance au DOM**,
//! comme `render.rs`, pour être cuit et mesuré nativement.
//!
//! Le terrain est cuit **par blocs** de tuiles dans des tampons RGBA que le
//! client garde en cache ; seules les entités sont redessinées à chaque image.
//! Tout dérive du worldgen (fonction pure de la seed) : un bloc se recuit à
//! l'identique.
//!
//! Repère : une tuile (x, y) du monde a pour coin haut, à l'écran,
//! `X = (x − y)·tw/2`, `Y = (x + y)·tw/4 − z`, où `tw` est la largeur d'une tuile
//! en pixels et `z` la hauteur du sol en pixels.

use cairn_worldgen::WorldGen;

use crate::palette;

/// Altitude normalisée 1 = 4 000 m (`worldgen::temperature`, `max_elevation_m`).
pub const ELEVATION_M: f64 = 4_000.0;
/// Côté physique d'une tuile, en mètres.
const TILE_M: f64 = cairn_core::scale::TILE_METERS;

/// Paramètres d'une cuisson : largeur d'une tuile en pixels et exagération
/// verticale (1 = relief vrai).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Iso {
    pub tw: f64,
    pub exag: f64,
}

impl Iso {
    pub fn hw(self) -> f64 {
        self.tw / 2.0
    }
    pub fn hh(self) -> f64 {
        self.tw / 4.0
    }
    /// Pixels par mètre de hauteur du relief (exagération comprise).
    pub fn px_per_m(self) -> f64 {
        px_per_m_up(self.tw) * self.exag
    }
    /// Hauteur du sol en pixels pour une altitude normalisée (la mer est plate).
    pub fn z(self, elevation: f64) -> f64 {
        elevation.max(0.0) * ELEVATION_M * self.px_per_m()
    }
    /// Coordonnées « iso globales » (avant la caméra) d'un point du monde.
    pub fn project(self, x: f64, y: f64, z: f64) -> (f64, f64) {
        ((x - y) * self.hw(), (x + y) * self.hh() - z)
    }
    /// Côté d'un bloc, en tuiles : assez de tuiles pour que le bloc fasse
    /// ~256 px de large (au moins 16 tuiles, au plus 1 024 au loin).
    pub fn block_tiles(self) -> i64 {
        let n = (256.0 / self.tw).clamp(16.0, 1024.0);
        1i64 << (n.log2().round() as u32)
    }
    /// Tuiles par point de cuisson, de côté (ISO-3) : au loin, un point par
    /// tuile ferait moins d'un pixel et des millions de points par écran ; on
    /// en prend un pour s × s tuiles, de sorte qu'il fasse ~4 px de large
    /// (~4 px² : un point de 2 px n'en couvre qu'un, mesuré).
    pub fn step(self) -> i64 {
        let s = (4.0 / self.tw).max(1.0);
        1i64 << (s.log2().round() as u32)
    }
}

/// Le 2:1 est la vue d'une caméra à 30° au-dessus de l'horizon, tournée de
/// 45°. Une tuile de 2 m fait `tw` px sur sa diagonale (2√2 m), d'où
/// tw / 2√2 px par mètre parallèle à l'écran, et cos 30° de cela par mètre
/// de hauteur. (ECH : l'ancien tw / 4 dessinait arbres et humains 18 % trop
/// courts et 29 % trop étroits.)
pub fn px_per_m_across(tw: f64) -> f64 {
    tw / (TILE_M * std::f64::consts::SQRT_2)
}

/// Pixels par mètre de hauteur, pour une tuile de `tw` px.
pub fn px_per_m_up(tw: f64) -> f64 {
    px_per_m_across(tw) * (3f64.sqrt() / 2.0)
}

/// Un bloc cuit : son image et la position de son coin haut-gauche dans le
/// repère iso global.
pub struct Block {
    /// Le décor posé sur les tuiles du bloc (dessiné à part, trié avec les
    /// entités, pour ne pas être coupé aux bords du bloc).
    pub decor: Vec<crate::decor::Decor>,
    pub rgba: Vec<u8>,
    pub w: usize,
    pub h: usize,
    pub ox: f64,
    pub oy: f64,
}

/// Matrice de Bayer 4×4 : la trame ordonnée, fixe dans le monde.
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/// En deçà de cette taille de tuile, le décor est cuit dans le bloc au lieu
/// d'être dessiné sprite par sprite à chaque image. Mesuré sur la machine de
/// référence (banc, 2026-11-19) : sprites à chaque image, 10 images/s à 8 px
/// (~80 000 arbres) et 33 à 16 px ; cuits, 59 à 4 px. Seul le palier de 32 px
/// garde des sprites (peu nombreux, et c'est là qu'un arbre peut cacher un
/// humain).
pub const DECOR_SPRITE_MIN_TW: f64 = 32.0;

/// Cuit le bloc (bx, by) : tuiles `[bx·n, (bx+1)·n) × [by·n, (by+1)·n)`, un
/// point de cuisson pour `step` × `step` tuiles.
pub fn bake_block(wg: &WorldGen, grid: &mut crate::humid::HumidityGrid, iso: Iso, bx: i64, by: i64) -> Block {
    let n = iso.block_tiles();
    let st = iso.step();
    let (x0, y0) = (bx * n, by * n);
    let m = (n / st) as usize; // points de cuisson par côté
    let cook_decor = iso.tw < DECOR_SPRITE_MIN_TW;

    // Hauteurs aux coins (m+1)² : c'est elles qui lissent les pentes.
    let mut elev = vec![0f64; (m + 1) * (m + 1)];
    for j in 0..=m {
        for i in 0..=m {
            elev[j * (m + 1) + i] = wg.elevation(x0 + i as i64 * st, y0 + j as i64 * st);
        }
    }
    let zc = |i: usize, j: usize| iso.z(elev[j * (m + 1) + i]);
    let (mut zmin, mut zmax) = (f64::INFINITY, f64::NEG_INFINITY);
    for e in &elev {
        let z = iso.z(*e);
        zmin = zmin.min(z);
        zmax = zmax.max(z);
    }
    // Le haut du bloc tombe sur un pixel entier : sinon chaque bloc est
    // dessiné décalé d'une fraction différente et les jointures se voient.
    let zmax = zmax.ceil();
    // Marge au-dessus pour le décor cuit (un conifère de 12 m dépasse du sol).
    let margin = if cook_decor { (14.0 * px_per_m_up(iso.tw)).ceil() + 2.0 } else { 0.0 };
    // Et de chaque côté : un houppier de ~9 m posé au coin gauche ou droit.
    let side = if cook_decor { (5.0 * px_per_m_across(iso.tw)).ceil() + 1.0 } else { 0.0 };

    // Image : largeur 2n·hw ; hauteur 2n·hh plus l'étendue du relief et la marge.
    let (hw, hh) = (iso.hw(), iso.hh());
    let w = (2.0 * n as f64 * hw + 2.0 * side).ceil() as usize + 2;
    let h = (2.0 * n as f64 * hh + (zmax - zmin) + margin).ceil() as usize + 2;
    let mut rgba = vec![0u8; w * h * 4];
    let mut decor = Vec::new();
    // Coin haut du bloc (tuile x0, y0) au milieu du bord haut de l'image ;
    // (i, j) en tuiles depuis ce coin.
    let px = |i: f64, j: f64, z: f64| ((i - j) * hw + n as f64 * hw + side + 1.0, (i + j) * hh + (zmax - z) + margin + 1.0);

    // Lumière venue du haut-gauche de l'écran, dans le repère du monde (x vers
    // le bas-droite, y vers le bas-gauche, z vers le haut).
    let light = normalize([-0.45, -0.65, 1.0]);
    let flat = light[2];
    let unit_m = TILE_M * st as f64; // un pas de cuisson, en mètres
    let zm = |e: f64| e.max(0.0) * ELEVATION_M * iso.exag; // hauteur en mètres exagérés

    // Peintre : les points du fond d'abord (i + j croissant).
    for s in 0..(2 * m - 1) {
        for i in s.saturating_sub(m - 1)..=s.min(m - 1) {
            let j = s - i;
            let (e_a, e_b, e_c, e_d) = (
                elev[j * (m + 1) + i],
                elev[j * (m + 1) + i + 1],
                elev[(j + 1) * (m + 1) + i + 1],
                elev[(j + 1) * (m + 1) + i],
            );
            let e_mid = (e_a + e_b + e_c + e_d) / 4.0;
            let (ti, tj) = (i as i64 * st, j as i64 * st); // en tuiles depuis le coin
            let (wx, wy) = (x0 + ti, y0 + tj);
            // La couleur de terre (biome) et le décor des tuiles du point.
            let all_land = e_a.min(e_b).min(e_c).min(e_d) > 0.0;
            let all_water = e_a.max(e_b).max(e_c).max(e_d) <= 0.0;
            let land = if all_water {
                [0, 0, 0]
            } else {
                let em = e_mid.max(1e-4);
                let t = wg.mean_temperature(wx, wy, em);
                // L'humidité de la grille commune, au pas de la simulation :
                // le même biome à tous les zooms, celui de la simulation (FON).
                let hum = grid.at(wg, crate::humid::SIM_STEP, wx + st / 2, wy + st / 2);
                let biome = palette::display_biome(wx + st / 2, wy + st / 2, em, t, hum);
                if all_land && st == 1 {
                    if let Some(d) = crate::decor::decor_at(wx, wy, biome, e_mid) {
                        decor.push(d);
                    }
                }
                let c = palette::biome_color(biome);
                // Au loin, un point couvre plusieurs tuiles : le décor y est
                // une tache de houppiers, tirée par point selon le couvert.
                if all_land && st > 1 {
                    let half = st as f64 / 2.0;
                    let cover = crate::decor::canopy_cover((wx as f64) + half, (wy as f64) + half, biome);
                    // Hachage bien mélangé : les points tombent sur des multiples
                    // de `st`, un simple produit dessinait des stries.
                    let mut hsh = (wx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (wy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
                    hsh ^= hsh >> 33;
                    hsh = hsh.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
                    hsh ^= hsh >> 33;
                    let r = ((hsh >> 24) & 0xFFFF) as f64 / 65535.0;
                    if r < cover {
                        // Houppier : sombre ou clair selon le tirage.
                        if (hsh >> 44) & 1 == 0 { [84, 136, 62] } else { [62, 112, 52] }
                    } else {
                        c
                    }
                } else {
                    c
                }
            };
            // Le sol varie par taches de quelques dizaines de mètres, pas par
            // tuile : une grille de 2 m donnait une fausse échelle (ECH).
            let (fx, fy) = (wx as f64, wy as f64);
            let jitter_land = 0.93 + 0.14 * (0.7 * crate::decor::smooth_noise(fx, fy, 12.0, 0x501) + 0.3 * crate::decor::smooth_noise(fx, fy, 4.0, 0x502));
            // Les deux triangles du point, coupés le long de sa diagonale
            // verticale à l'écran (A en haut, C en bas). L'eau et la rive se
            // décident par triangle : le trait de côte suit le demi-point.
            let (fi, fj, fs) = (ti as f64, tj as f64, st as f64);
            let a = px(fi, fj, zc(i, j));
            let b = px(fi + fs, fj, zc(i + 1, j));
            let c = px(fi + fs, fj + fs, zc(i + 1, j + 1));
            let d = px(fi, fj + fs, zc(i, j + 1));
            for (p, q, r, ep, eq, er, side) in [(a, b, c, e_a, e_b, e_c, 0), (a, c, d, e_a, e_c, e_d, 1)] {
                let e_tri = (ep + eq + er) / 3.0;
                let water = e_tri <= 0.0;
                let (base, jitter) = if water {
                    (water_color(-e_tri * ELEVATION_M), 1.0)
                } else if ep.min(eq).min(er) <= 0.0 {
                    ([190, 176, 128], 1.0) // la rive : sable ou vase
                } else {
                    (land, jitter_land)
                };
                let shade = if water {
                    1.0
                } else {
                    // Normale du triangle dans le monde (mètres).
                    let (pa, pb, pc) = match side {
                        0 => ([0.0, 0.0, zm(ep)], [unit_m, 0.0, zm(eq)], [unit_m, unit_m, zm(er)]),
                        _ => ([0.0, 0.0, zm(ep)], [unit_m, unit_m, zm(eq)], [0.0, unit_m, zm(er)]),
                    };
                    let u = sub(pb, pa);
                    let v = sub(pc, pa);
                    let mut nrm = normalize(cross(u, v));
                    if nrm[2] < 0.0 {
                        nrm = [-nrm[0], -nrm[1], -nrm[2]];
                    }
                    (dot(nrm, light) / flat).clamp(0.45, 1.35)
                };
                let col = [
                    (f64::from(base[0]) * shade * jitter).min(255.0),
                    (f64::from(base[1]) * shade * jitter).min(255.0),
                    (f64::from(base[2]) * shade * jitter).min(255.0),
                ];
                fill_triangle(&mut rgba, w, h, p, q, r, col);
            }
        }
    }

    // Au loin, le décor est cuit : des taches de quelques pixels, du fond vers
    // l'avant, posées sur le sol de leur tuile (ISO-3).
    if cook_decor {
        decor.sort_by(|p, q| (p.x + p.y).total_cmp(&(q.x + q.y)));
        let mut sprites: std::collections::BTreeMap<(crate::decor::DecorKind, u8), crate::decor::Sprite> = std::collections::BTreeMap::new();
        for d in &decor {
            let sp = sprites.entry((d.kind, d.variant)).or_insert_with(|| crate::decor::sprite(d.kind, d.variant, iso.tw));
            let (gx, gy) = px(d.x - x0 as f64, d.y - y0 as f64, iso.z(d.elevation));
            let (ox, oy) = ((gx - sp.ax).round() as i64, (gy - sp.ay).round() as i64);
            for yy in 0..sp.h {
                for xx in 0..sp.w {
                    let s4 = (yy * sp.w + xx) * 4;
                    if sp.rgba[s4 + 3] == 0 {
                        continue;
                    }
                    let (tx, ty) = (ox + xx as i64, oy + yy as i64);
                    if tx < 0 || ty < 0 || tx >= w as i64 || ty >= h as i64 {
                        continue;
                    }
                    let o = (ty as usize * w + tx as usize) * 4;
                    rgba[o..o + 4].copy_from_slice(&sp.rgba[s4..s4 + 4]);
                }
            }
        }
        decor.clear();
    }

    let (ox, oy) = iso.project(x0 as f64, y0 as f64, zmax);
    Block { decor, rgba, w, h, ox: ox - n as f64 * hw - side - 1.0, oy: oy - margin - 1.0 }
}

/// La couleur de l'eau selon sa profondeur en mètres : claire près du bord,
/// sombre au large (FON). Le fond se voit sur quelques mètres, puis la couleur
/// s'approche de celle de l'eau profonde sur ~30 m.
pub fn water_color(depth_m: f64) -> [u8; 3] {
    let (shallow, deep) = ([92, 150, 178], [26, 54, 102]);
    let t = (depth_m.max(0.0) / 30.0).sqrt().min(1.0);
    let mix = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * t).round() as u8;
    [mix(shallow[0], deep[0]), mix(shallow[1], deep[1]), mix(shallow[2], deep[2])]
}

fn fill_triangle(buf: &mut [u8], w: usize, h: usize, a: (f64, f64), b: (f64, f64), c: (f64, f64), col: [f64; 3]) {
    let min_x = a.0.min(b.0).min(c.0).floor().max(0.0) as usize;
    let max_x = (a.0.max(b.0).max(c.0).ceil() as usize).min(w.saturating_sub(1));
    let min_y = a.1.min(b.1).min(c.1).floor().max(0.0) as usize;
    let max_y = (a.1.max(b.1).max(c.1).ceil() as usize).min(h.saturating_sub(1));
    let area = edge(a, b, c);
    if area.abs() < 1e-9 {
        return;
    }
    // Distances signées aux trois bords, en pixels : on remplit jusqu'à un
    // demi-pixel au-delà, pour qu'aucun joint ne reste vide entre deux
    // triangles ou deux blocs (le peintre recouvre ensuite ce qui déborde).
    let sign = area.signum();
    let len = |p: (f64, f64), q: (f64, f64)| ((q.0 - p.0).hypot(q.1 - p.1)).max(1e-9);
    let (l0, l1, l2) = (len(b, c), len(c, a), len(a, b));
    let (min_x, min_y) = (min_x.saturating_sub(1), min_y.saturating_sub(1));
    let (max_x, max_y) = ((max_x + 1).min(w.saturating_sub(1)), (max_y + 1).min(h.saturating_sub(1)));
    // Les seize couleurs de la trame, une fois par triangle (AFF-3).
    let mut shades = [[0u8; 4]; 16];
    for (k, s) in shades.iter_mut().enumerate() {
        let t = (f64::from(BAYER[k]) / 16.0 - 0.5) * 8.0;
        *s = [(col[0] + t).clamp(0.0, 255.0) as u8, (col[1] + t).clamp(0.0, 255.0) as u8, (col[2] + t).clamp(0.0, 255.0) as u8, 255];
    }
    let edges = [(b, c, l0), (c, a, l1), (a, b, l2)];
    for y in min_y..=max_y {
        let py = y as f64 + 0.5;
        // Plage de la ligne où chaque bord peut laisser passer un pixel :
        // la distance au bord est affine en x ; bornes élargies d'un pixel,
        // le test exact ci-dessous tranche (même image qu'avant, au bit près).
        // À l'intérieur, à plus d'un pixel de chaque seuil, le test passe
        // sûrement : on remplit sans le refaire.
        let (mut lo, mut hi) = (min_x as f64, max_x as f64);
        let (mut in_lo, mut in_hi) = (f64::NEG_INFINITY, f64::INFINITY);
        for &(p, q, l) in &edges {
            // d(x) = sign · edge(p, q, (x + 0,5, py)) / l = c0 + s · (x + 0,5)
            let s = -sign * (q.1 - p.1) / l;
            let c0 = sign * ((q.0 - p.0) * (py - p.1) + (q.1 - p.1) * p.0) / l;
            if s > 1e-12 {
                let x = (-0.5 - c0) / s - 0.5;
                lo = lo.max(x - 1.0);
                in_lo = in_lo.max(x + 1.0);
            } else if s < -1e-12 {
                let x = (-0.5 - c0) / s - 0.5;
                hi = hi.min(x + 1.0);
                in_hi = in_hi.min(x - 1.0);
            } else if c0 < -0.5 + 1e-6 {
                // Bord horizontal tout près : pas d'intérieur sûr sur cette ligne.
                in_lo = f64::INFINITY;
            }
        }
        if !(lo <= hi) {
            continue;
        }
        let (x0, x1) = (lo.floor().max(min_x as f64) as usize, hi.ceil().min(max_x as f64) as usize);
        let row = &shades[(y & 3) * 4..(y & 3) * 4 + 4];
        for x in x0..=x1 {
            let xf = x as f64;
            if xf >= in_lo && xf <= in_hi {
                let o = (y * w + x) * 4;
                buf[o..o + 4].copy_from_slice(&row[x & 3]);
                continue;
            }
            let p = (xf + 0.5, py);
            let d0 = sign * edge(b, c, p) / l0;
            let d1 = sign * edge(c, a, p) / l1;
            let d2 = sign * edge(a, b, p) / l2;
            if d0 < -0.5 || d1 < -0.5 || d2 < -0.5 {
                continue;
            }
            let o = (y * w + x) * 4;
            buf[o..o + 4].copy_from_slice(&row[x & 3]);
        }
    }
}

fn edge(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn normalize(v: [f64; 3]) -> [f64; 3] {
    let l = dot(v, v).sqrt().max(1e-12);
    [v[0] / l, v[1] / l, v[2] / l]
}

#[cfg(test)]
mod tests {
    use super::{fill_triangle, BAYER, edge};

    /// AFF-3 : la version d'avant, gardée pour la comparaison au bit près.
    fn fill_triangle_ref(buf: &mut [u8], w: usize, h: usize, a: (f64, f64), b: (f64, f64), c: (f64, f64), col: [f64; 3]) {
        let min_x = a.0.min(b.0).min(c.0).floor().max(0.0) as usize;
        let max_x = (a.0.max(b.0).max(c.0).ceil() as usize).min(w.saturating_sub(1));
        let min_y = a.1.min(b.1).min(c.1).floor().max(0.0) as usize;
        let max_y = (a.1.max(b.1).max(c.1).ceil() as usize).min(h.saturating_sub(1));
        let area = edge(a, b, c);
        if area.abs() < 1e-9 {
            return;
        }
        // Distances signées aux trois bords, en pixels : on remplit jusqu'à un
        // demi-pixel au-delà, pour qu'aucun joint ne reste vide entre deux
        // triangles ou deux blocs (le peintre recouvre ensuite ce qui déborde).
        let sign = area.signum();
        let len = |p: (f64, f64), q: (f64, f64)| ((q.0 - p.0).hypot(q.1 - p.1)).max(1e-9);
        let (l0, l1, l2) = (len(b, c), len(c, a), len(a, b));
        let (min_x, min_y) = (min_x.saturating_sub(1), min_y.saturating_sub(1));
        let (max_x, max_y) = ((max_x + 1).min(w.saturating_sub(1)), (max_y + 1).min(h.saturating_sub(1)));
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let p = (x as f64 + 0.5, y as f64 + 0.5);
                let d0 = sign * edge(b, c, p) / l0;
                let d1 = sign * edge(c, a, p) / l1;
                let d2 = sign * edge(a, b, p) / l2;
                if d0 < -0.5 || d1 < -0.5 || d2 < -0.5 {
                    continue;
                }
                let t = (f64::from(BAYER[(y & 3) * 4 + (x & 3)]) / 16.0 - 0.5) * 8.0;
                let o = (y * w + x) * 4;
                buf[o] = (col[0] + t).clamp(0.0, 255.0) as u8;
                buf[o + 1] = (col[1] + t).clamp(0.0, 255.0) as u8;
                buf[o + 2] = (col[2] + t).clamp(0.0, 255.0) as u8;
                buf[o + 3] = 255;
            }
        }
    }

    /// AFF-3 : le remplissage plus rapide dessine exactement les mêmes pixels,
    /// de la même couleur, que l'ancien.
    #[test]
    fn le_remplissage_rapide_est_identique_au_bit_pres() {
        let (w, h) = (96usize, 80usize);
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        for case in 0..4000 {
            // Des triangles de tuile (32 × 16, 4 × 2) et quelconques, débordant parfois.
            let scale = [36.0, 4.0, 120.0][case % 3];
            let mut pt = || (rnd() * scale - scale * 0.2 + 10.0, rnd() * scale * 0.6 - scale * 0.1 + 8.0);
            let (a, b, c) = (pt(), pt(), pt());
            let col = [rnd() * 270.0, rnd() * 260.0, rnd() * 255.0];
            let (mut x, mut y) = (vec![7u8; w * h * 4], vec![7u8; w * h * 4]);
            fill_triangle_ref(&mut x, w, h, a, b, c, col);
            fill_triangle(&mut y, w, h, a, b, c, col);
            assert!(x == y, "triangle {case} : {a:?} {b:?} {c:?}");
        }
    }
    use super::*;
    use cairn_core::WorldSeed;

    #[test]
    fn un_bloc_se_cuit_a_l_identique() {
        let wg = WorldGen::new(WorldSeed(42));
        let iso = Iso { tw: 16.0, exag: 1.0 };
        let a = bake_block(&wg, &mut crate::humid::HumidityGrid::new(), iso, 47_000, 65_000);
        let b = bake_block(&wg, &mut crate::humid::HumidityGrid::new(), iso, 47_000, 65_000);
        assert_eq!((a.w, a.h, a.ox, a.oy), (b.w, b.h, b.ox, b.oy));
        assert!(a.rgba == b.rgba);
    }

    #[test]
    fn un_bloc_couvre_son_losange_sans_trou() {
        // Le centre de chaque tuile, projeté, doit être peint (alpha 255).
        let wg = WorldGen::new(WorldSeed(42));
        for exag in [1.0, 4.0] {
            let iso = Iso { tw: 16.0, exag };
            let n = iso.block_tiles();
            let (bx, by) = (47_000, 65_000);
            let blk = bake_block(&wg, &mut crate::humid::HumidityGrid::new(), iso, bx, by);
            for j in 0..n {
                for i in 0..n {
                    let (x, y) = ((bx * n + i) as f64 + 0.5, (by * n + j) as f64 + 0.5);
                    let e = wg.elevation(x.floor() as i64, y.floor() as i64);
                    let (gx, gy) = iso.project(x, y, iso.z(e));
                    let (px, py) = ((gx - blk.ox) as usize, (gy - blk.oy) as usize);
                    assert_eq!(blk.rgba[(py * blk.w + px) * 4 + 3], 255, "trou en ({i}, {j}), exag {exag}");
                }
            }
        }
    }

    /// Les blocs sont dessinés à une origine arrondie au pixel : si elle a une
    /// partie fractionnaire, chaque bloc glisse d'une fraction différente et
    /// les jointures se voient (retour de l'utilisateur, 2026-11-19).
    #[test]
    fn l_origine_d_un_bloc_tombe_sur_un_pixel_entier() {
        let wg = WorldGen::new(WorldSeed(42));
        for tw in [4.0, 8.0, 16.0, 32.0] {
            for exag in [1.0, 4.0] {
                let iso = Iso { tw, exag };
                for (bx, by) in [(47_000, 65_000), (47_001, 65_000), (46_870, 65_610), (2_000, 3_000)] {
                    let blk = bake_block(&wg, &mut crate::humid::HumidityGrid::new(), iso, bx, by);
                    assert_eq!((blk.ox.fract(), blk.oy.fract()), (0.0, 0.0), "bloc ({bx}, {by}), tuile {tw}, exag {exag} : origine ({}, {})", blk.ox, blk.oy);
                }
            }
        }
    }

    /// Au loin (ISO-3), un point de cuisson couvre plusieurs tuiles : le bloc
    /// reste couvert sans trou, et le nombre de points par bloc reste borné
    /// (c'est ce qui borne le coût d'un écran).
    #[test]
    fn au_loin_un_bloc_reste_couvert_et_borne() {
        let wg = WorldGen::new(WorldSeed(42));
        for tw in [0.25, 0.5, 1.0, 2.0, 4.0] {
            let iso = Iso { tw, exag: 1.0 };
            let (n, st) = (iso.block_tiles(), iso.step());
            assert!((n / st) <= 128, "tuile {tw} : {} points par côté", n / st);
            assert!(st as f64 * tw >= 4.0 - 1e-9 || st == 1, "tuile {tw} : point de {} px", st as f64 * tw);
            let (bx, by) = (749_860 / n, 1_049_860 / n);
            let blk = bake_block(&wg, &mut crate::humid::HumidityGrid::new(), iso, bx, by);
            assert_eq!((blk.ox.fract(), blk.oy.fract()), (0.0, 0.0), "tuile {tw}");
            // Le centre de chaque point de cuisson est peint.
            for j in (0..n).step_by(st as usize) {
                for i in (0..n).step_by(st as usize) {
                    let (x, y) = ((bx * n + i) as f64 + st as f64 / 2.0, (by * n + j) as f64 + st as f64 / 2.0);
                    let e = wg.elevation(x.floor() as i64, y.floor() as i64);
                    let (gx, gy) = iso.project(x, y, iso.z(e));
                    let (px, py) = ((gx - blk.ox) as usize, (gy - blk.oy) as usize);
                    assert_eq!(blk.rgba[(py * blk.w + px) * 4 + 3], 255, "trou en ({i}, {j}), tuile {tw}");
                }
            }
        }
    }

    /// L'eau s'assombrit avec la profondeur, sans palier (FON).
    #[test]
    fn l_eau_s_assombrit_avec_la_profondeur() {
        let lum = |c: [u8; 3]| u32::from(c[0]) + u32::from(c[1]) + u32::from(c[2]);
        let depths = [0.5, 2.0, 5.0, 10.0, 20.0];
        for w in depths.windows(2) {
            assert!(lum(water_color(w[0])) > lum(water_color(w[1])), "{} m pas plus clair que {} m", w[0], w[1]);
        }
        assert_eq!(water_color(30.0), water_color(300.0));
    }
}
