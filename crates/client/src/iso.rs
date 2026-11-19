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

use cairn_worldgen::{Biome, WorldGen};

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
    /// Côté d'un bloc, en tuiles : assez de tuiles pour que le bloc fasse au
    /// moins ~256 px de large, au plus 128 tuiles.
    pub fn block_tiles(self) -> i64 {
        let n = (256.0 / self.tw).max(16.0).min(128.0);
        1i64 << (n.log2().round() as u32)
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

/// Cuit le bloc (bx, by) : tuiles `[bx·n, (bx+1)·n) × [by·n, (by+1)·n)`.
pub fn bake_block(wg: &WorldGen, iso: Iso, bx: i64, by: i64) -> Block {
    let n = iso.block_tiles();
    let (x0, y0) = (bx * n, by * n);
    let nu = n as usize;

    // Hauteurs aux coins (n+1)² : c'est elles qui lissent les pentes.
    let mut elev = vec![0f64; (nu + 1) * (nu + 1)];
    for j in 0..=nu {
        for i in 0..=nu {
            elev[j * (nu + 1) + i] = wg.elevation(x0 + i as i64, y0 + j as i64);
        }
    }
    let zc = |i: usize, j: usize| iso.z(elev[j * (nu + 1) + i]);
    let (mut zmin, mut zmax) = (f64::INFINITY, f64::NEG_INFINITY);
    for e in &elev {
        let z = iso.z(*e);
        zmin = zmin.min(z);
        zmax = zmax.max(z);
    }
    // Le haut du bloc tombe sur un pixel entier : sinon chaque bloc est
    // dessiné décalé d'une fraction différente et les jointures se voient.
    let zmax = zmax.ceil();

    // Humidité aux quatre coins du bloc, interpolée : elle est lisse et chère.
    let hum = [
        wg.humidity(x0, y0),
        wg.humidity(x0 + n, y0),
        wg.humidity(x0, y0 + n),
        wg.humidity(x0 + n, y0 + n),
    ];
    let humidity_at = |i: f64, j: f64| {
        let (u, v) = (i / n as f64, j / n as f64);
        let top = hum[0] + (hum[1] - hum[0]) * u;
        let bot = hum[2] + (hum[3] - hum[2]) * u;
        top + (bot - top) * v
    };

    // Image : largeur 2n·hw ; hauteur 2n·hh plus l'étendue du relief.
    let (hw, hh) = (iso.hw(), iso.hh());
    let w = (2.0 * n as f64 * hw).ceil() as usize + 2;
    let h = (2.0 * n as f64 * hh + (zmax - zmin)).ceil() as usize + 2;
    let mut rgba = vec![0u8; w * h * 4];
    let mut decor = Vec::new();
    // Coin haut du bloc (tuile x0, y0) au milieu du bord haut de l'image.
    let px = |i: f64, j: f64, z: f64| ((i - j) * hw + n as f64 * hw + 1.0, (i + j) * hh + (zmax - z) + 1.0);

    // Lumière venue du haut-gauche de l'écran, dans le repère du monde (x vers
    // le bas-droite, y vers le bas-gauche, z vers le haut).
    let light = normalize([-0.45, -0.65, 1.0]);
    let flat = light[2];
    let unit_m = TILE_M; // un pas de tuile, en mètres
    let zm = |e: f64| e.max(0.0) * ELEVATION_M * iso.exag; // hauteur en mètres exagérés

    // Peintre : les tuiles du fond d'abord (i + j croissant).
    for s in 0..(2 * nu - 1) {
        for i in s.saturating_sub(nu - 1)..=s.min(nu - 1) {
            let j = s - i;
            let (e_a, e_b, e_c, e_d) = (
                elev[j * (nu + 1) + i],
                elev[j * (nu + 1) + i + 1],
                elev[(j + 1) * (nu + 1) + i + 1],
                elev[(j + 1) * (nu + 1) + i],
            );
            let e_mid = (e_a + e_b + e_c + e_d) / 4.0;
            let (wx, wy) = (x0 + i as i64, y0 + j as i64);
            // La couleur de terre de la tuile (biome) et son décor.
            let all_land = e_a.min(e_b).min(e_c).min(e_d) > 0.0;
            let all_water = e_a.max(e_b).max(e_c).max(e_d) <= 0.0;
            let land = if all_water {
                [0, 0, 0]
            } else {
                let em = e_mid.max(1e-4);
                let t = wg.mean_temperature(wx, wy, em);
                let biome = Biome::classify(em, t, humidity_at(i as f64 + 0.5, j as f64 + 0.5));
                if all_land && let Some(d) = crate::decor::decor_at(wx, wy, biome, e_mid) {
                    decor.push(d);
                }
                palette::biome_color(biome)
            };
            // Une légère variation par tuile, tirée de sa position.
            let hsh = (wx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (wy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
            let jitter_land = if crate::ech::on(crate::ech::SOL) {
                let (fx, fy) = (wx as f64, wy as f64);
                0.93 + 0.14 * (0.7 * crate::ech::smooth_noise(fx, fy, 12.0, 0x501) + 0.3 * crate::ech::smooth_noise(fx, fy, 4.0, 0x502))
            } else {
                0.95 + 0.1 * ((hsh >> 40) & 0xFF) as f64 / 255.0
            };
            // Les deux triangles de la tuile, coupés le long de sa diagonale
            // verticale à l'écran (A en haut, C en bas). L'eau et la rive se
            // décident par triangle : le trait de côte suit la demi-tuile.
            let a = px(i as f64, j as f64, zc(i, j));
            let b = px(i as f64 + 1.0, j as f64, zc(i + 1, j));
            let c = px(i as f64 + 1.0, j as f64 + 1.0, zc(i + 1, j + 1));
            let d = px(i as f64, j as f64 + 1.0, zc(i, j + 1));
            for (p, q, r, ep, eq, er, side) in [(a, b, c, e_a, e_b, e_c, 0), (a, c, d, e_a, e_c, e_d, 1)] {
                let e_tri = (ep + eq + er) / 3.0;
                let water = e_tri <= 0.0;
                let (base, jitter) = if water {
                    (if e_tri < -0.05 { [38, 70, 112] } else { [58, 104, 150] }, 1.0)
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
    let (ox, oy) = iso.project(x0 as f64, y0 as f64, zmax);
    Block { decor, rgba, w, h, ox: ox - n as f64 * hw - 1.0, oy: oy - 1.0 }
}

/// Remplit un triangle (centres de pixels), avec la trame de Bayer.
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
    use super::*;
    use cairn_core::WorldSeed;

    #[test]
    fn un_bloc_se_cuit_a_l_identique() {
        let wg = WorldGen::new(WorldSeed(42));
        let iso = Iso { tw: 16.0, exag: 1.0 };
        let a = bake_block(&wg, iso, 47_000, 65_000);
        let b = bake_block(&wg, iso, 47_000, 65_000);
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
            let blk = bake_block(&wg, iso, bx, by);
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
                    let blk = bake_block(&wg, iso, bx, by);
                    assert_eq!((blk.ox.fract(), blk.oy.fract()), (0.0, 0.0), "bloc ({bx}, {by}), tuile {tw}, exag {exag} : origine ({}, {})", blk.ox, blk.oy);
                }
            }
        }
    }
}
