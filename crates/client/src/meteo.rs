//! Le feu et la météo de la vue isométrique (ISO-S) : flammes et fumée d'un
//! incendie, pluie et sécheresse d'une cellule météo. Dessin, pas simulation :
//! la simulation dit qu'un incendie ou une cellule existe, où, et sur quel
//! rayon ; la hauteur des flammes, leur nombre, la fumée et les gouttes sont des
//! choix de dessin. Les flammes sont posées par hachage sur une grille fixe dans
//! le monde : elles ne sautent pas quand le feu s'étend.
//!
//! DOM-free, testable nativement.

use crate::decor::Sprite;
use crate::iso::{px_per_m_across, px_per_m_up};

/// Images de l'animation d'une flamme.
pub const FLAME_FRAMES: u8 = 3;

fn hash(a: i64, b: i64, salt: u64) -> u64 {
    let mut h = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ salt;
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^ (h >> 33)
}

fn unit(h: u64, shift: u32) -> f64 {
    ((h >> shift) & 0xFFFF) as f64 / 65535.0
}

/// Hauteur d'une flamme dessinée, en mètres, par variante (0 à 2) : un feu de
/// sol et de broussailles, ordre de grandeur (non sourcé, dessin).
pub fn flame_height_m(variant: u8) -> f64 {
    [1.2, 1.8, 2.6][variant.min(2) as usize]
}

/// Les flammes d'un incendie de centre `c` et de rayon `r` (tuiles) : points
/// d'une grille fixe dans le monde, plus serrés sur le front (le bord du
/// disque) qu'au cœur, déjà en partie consumé. Au plus ~600 flammes.
pub fn flame_points(c: (f64, f64), r: f64) -> Vec<(f64, f64, u8)> {
    // Pas en puissance de deux : il ne change qu'aux doublements du rayon,
    // sinon toutes les flammes bougeraient à chaque pas du feu.
    let step = 2f64.powf((r / 12.0).max(2.0).log2().ceil());
    let (i0, i1) = (((c.0 - r) / step).floor() as i64, ((c.0 + r) / step).ceil() as i64);
    let (j0, j1) = (((c.1 - r) / step).floor() as i64, ((c.1 + r) / step).ceil() as i64);
    let mut out = Vec::new();
    for j in j0..=j1 {
        for i in i0..=i1 {
            let h = hash(i, j, 0xF1A3);
            let (x, y) = ((i as f64 + unit(h, 0)) * step, (j as f64 + unit(h, 16)) * step);
            let d = (x - c.0).hypot(y - c.1) / r.max(1e-6);
            if d > 1.0 {
                continue;
            }
            // Front : toujours ; cœur : une sur quatre.
            if d < 0.6 && unit(h, 32) > 0.25 {
                continue;
            }
            out.push((x, y, (h >> 48) as u8 % 3));
        }
    }
    out
}

/// Le sprite d'une flamme, pour une tuile de `tw` px. Pied au sol, au centre.
pub fn flame(variant: u8, frame: u8, tw: f64) -> Sprite {
    let (mw, mh) = (px_per_m_across(tw), px_per_m_up(tw));
    let hm = flame_height_m(variant);
    let wm = hm * 0.45;
    let (w, h) = ((wm * mw).ceil().max(2.0) as usize + 2, (hm * mh * 1.1).ceil().max(3.0) as usize + 2);
    let mut px = vec![0u8; w * h * 4];
    let (fw, fh) = (w as f64, h as f64);
    let base = fh - 1.0;
    let tall = hm * mh;
    for y in 0..h {
        // t : 0 au pied, 1 à la pointe.
        let t = (base - y as f64) / tall.max(1.0);
        if !(0.0..=1.0).contains(&t) {
            continue;
        }
        // Silhouette en goutte qui ondule selon l'image.
        let wob = ((t * 7.0 + f64::from(frame) * 2.1 + f64::from(variant)).sin()) * 0.18 * t;
        let half = (fw / 2.0 - 1.0) * (std::f64::consts::PI * t.max(0.02)).sin().powf(0.6) * (1.0 - 0.55 * t);
        let cx = fw / 2.0 + wob * fw / 2.0;
        for x in 0..w {
            let dx = (x as f64 + 0.5 - cx) / half.max(0.5);
            if dx.abs() > 1.0 {
                continue;
            }
            // Cœur jaune clair au pied, orange, bord rouge, pointe rouge.
            let core = (1.0 - dx.abs()) * (1.0 - t);
            let c: [u8; 3] = if core > 0.55 {
                [255, 236, 140]
            } else if core > 0.25 {
                [252, 168, 52]
            } else if t < 0.85 {
                [222, 84, 34]
            } else {
                [170, 52, 30]
            };
            let o = (y * w + x) * 4;
            px[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    Sprite { rgba: px, w, h, ax: fw / 2.0, ay: base }
}

/// Un nuage de fumée de `size_m` mètres : cinq boules qui se chevauchent,
/// chacune éclairée d'en haut à gauche, translucide. Ancré en son centre.
pub fn smoke(size_m: f64, seed: u64, tw: f64) -> Sprite {
    let r = (size_m * px_per_m_across(tw) / 2.0).max(1.5);
    let n = (2.0 * r).ceil() as usize + 2;
    let mut px = vec![0u8; n * n * 4];
    let c = n as f64 / 2.0;
    // Boules : centre (en fraction de r) et rayon, tirés de la graine ; la
    // première au milieu, les autres autour, un peu plus haut.
    let balls: Vec<(f64, f64, f64)> = (0..5u64)
        .map(|i| {
            if i == 0 {
                return (0.0, 0.1, 0.55);
            }
            let h = hash(i as i64, seed as i64, 0x5E0C);
            let a = std::f64::consts::TAU * (i as f64 / 4.0 + unit(h, 0) * 0.2);
            (a.cos() * 0.42, a.sin() * 0.3 - 0.1, 0.32 + 0.14 * unit(h, 16))
        })
        .collect();
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((x as f64 + 0.5 - c) / r, (y as f64 + 0.5 - c) / r);
            // La boule la plus « devant » (la plus profonde dedans) donne la
            // teinte.
            let mut best: Option<(f64, f64, f64)> = None;
            for &(bx, by, br) in &balls {
                let (dx, dy) = ((u - bx) / br, (v - by) / br);
                let d = dx * dx + dy * dy;
                if d <= 1.0 && best.is_none_or(|b| d < b.0) {
                    best = Some((d, dx, dy));
                }
            }
            let Some((d, dx, dy)) = best else { continue };
            let rough = unit(hash(x as i64, y as i64, seed), 0);
            if d > 0.75 && rough < 0.45 {
                continue;
            }
            let light = -(dx + dy) * 0.5 * (1.0 - d).sqrt() + 0.5;
            let g = (100.0 + 70.0 * light.clamp(0.0, 1.0)) as u8;
            let o = (y * n + x) * 4;
            px[o..o + 4].copy_from_slice(&[g, g, g.saturating_add(6), 160]);
        }
    }
    Sprite { rgba: px, w: n, h: n, ax: c, ay: c }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_flammes_sont_fixes_dans_le_monde_et_dans_le_disque() {
        let (c, r) = ((1_000.0, -400.0), 30.0);
        let a = flame_points(c, r);
        assert_eq!(a, flame_points(c, r));
        assert!(!a.is_empty() && a.len() <= 600, "{} flammes", a.len());
        assert!(a.iter().all(|&(x, y, _)| (x - c.0).hypot(y - c.1) <= r + 1e-9));
        // Le feu s'étend : les flammes du front d'avant restent à leur place
        // (même grille, tant que le pas ne change pas).
        let b = flame_points(c, r + 3.0);
        let kept = a.iter().filter(|p| b.contains(p)).count();
        assert!(kept * 2 > a.len(), "{kept} sur {} gardées", a.len());
    }

    #[test]
    fn le_front_est_plus_dense_que_le_coeur() {
        let (c, r) = ((0.0, 0.0), 40.0);
        let pts = flame_points(c, r);
        let front = pts.iter().filter(|p| p.0.hypot(p.1) / r >= 0.6).count() as f64;
        let coeur = pts.iter().filter(|p| p.0.hypot(p.1) / r < 0.6).count() as f64;
        // Surfaces : couronne 0,64 πr², cœur 0,36 πr² ; densité front / cœur ≈ 4.
        let ratio = (front / 0.64) / (coeur / 0.36).max(1e-9);
        assert!(ratio > 2.5, "densité front / cœur {ratio:.2}");
    }

    #[test]
    fn une_flamme_a_sa_hauteur_reelle() {
        for v in 0..3u8 {
            let s = flame(v, 0, 64.0);
            let top = (0..s.h).find(|&y| (0..s.w).any(|x| s.rgba[(y * s.w + x) * 4 + 3] == 255)).unwrap();
            let got = s.ay - top as f64;
            let want = flame_height_m(v) * px_per_m_up(64.0);
            assert!((got - want).abs() <= 3.0, "variante {v} : {got:.1} px, {want:.1} attendus");
        }
    }
}
