//! Les constructions de la vue isométrique (ISO-S) : huttes, hutte du chef,
//! grenier, palissade, et l'autel (un cairn de pierres). Dessin, pas
//! simulation : la simulation dit qu'une construction existe, à qui, où, et
//! si elle est abandonnée ; sa forme et ses dimensions sont des choix de
//! dessin à l'échelle réelle (1 tuile = 2 m), non simulés.
//!
//! Les volumes sont tramés en tranches horizontales du sol vers le haut, chaque
//! tranche étant une ellipse 2:1 (la projection isométrique d'un cercle) :
//! les tranches hautes recouvrent les basses, ce qui suffit pour un dôme ou un
//! cône vu d'en haut. DOM-free, testable nativement.

use cairn_sim::StructureKind;

use crate::decor::Sprite;
use crate::iso::{px_per_m_across, px_per_m_up};

/// Ce qu'on bâtit : une construction simulée, ou l'autel d'un geste divin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Building {
    Structure(StructureKind),
    Shrine,
}

/// Décalage au sol (tuiles) par type : un clan bâtit chaque type au même
/// endroit, son foyer ; on les écarte pour qu'ils ne s'empilent pas. Dessin.
pub fn spread(b: Building) -> (f64, f64) {
    match b {
        Building::Structure(StructureKind::Hut) => (-3.0, 0.0),
        Building::Structure(StructureKind::Granary) => (0.0, -3.0),
        Building::Structure(StructureKind::Palisade) => (3.0, 3.0),
        Building::Structure(StructureKind::ChiefHut) => (0.0, 0.0),
        Building::Shrine => (0.0, 0.0),
    }
}

const OUTLINE: [u8; 4] = [34, 24, 20, 230];

struct Raster {
    w: usize,
    h: usize,
    px: Vec<u8>,
    /// Origine (pied du centre de l'emprise) en pixels.
    ox: f64,
    oy: f64,
    /// Pixels par mètre, en travers et en hauteur.
    mw: f64,
    mh: f64,
}

impl Raster {
    fn new(half_w_m: f64, height_m: f64, depth_m: f64, tw: f64) -> Raster {
        let (mw, mh) = (px_per_m_across(tw), px_per_m_up(tw));
        let w = (2.0 * half_w_m * mw).ceil() as usize + 4;
        // Au-dessus du pied : la hauteur ; en dessous : la moitié avant de
        // l'emprise (ellipse 2:1).
        // (le haut d'un dôme dépasse sa hauteur de la demi-profondeur de sa
        // tranche haute : on garde la marge de toute l'emprise).
        let up = (height_m * mh + half_w_m * mw * 0.5).ceil() + 2.0;
        let down = (depth_m * mw * 0.5).ceil() + 2.0;
        let h = (up + down) as usize;
        Raster { w, h, px: vec![0; w * h * 4], ox: w as f64 / 2.0, oy: up, mw, mh }
    }
    fn put(&mut self, x: i64, y: i64, c: [u8; 3], a: u8) {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return;
        }
        let o = (y as usize * self.w + x as usize) * 4;
        if a < 255 && self.px[o + 3] == 255 {
            return; // une ombre ne recouvre pas le corps
        }
        self.px[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], a]);
    }
    /// Ombre portée au sol : ellipse translucide un peu plus large que
    /// l'emprise, décalée vers la droite (lumière venant de la gauche).
    fn shadow(&mut self, r: f64) {
        let (rx, ry) = ((r * 1.15 * self.mw).max(1.0), (r * 1.15 * self.mw * 0.5).max(0.5));
        let cx = self.ox + r * 0.25 * self.mw;
        for y in (self.oy - ry).floor() as i64..=(self.oy + ry).ceil() as i64 {
            for x in (cx - rx).floor() as i64..=(cx + rx).ceil() as i64 {
                let (u, v) = ((x as f64 + 0.5 - cx) / rx, (y as f64 + 0.5 - self.oy) / ry);
                if u * u + v * v <= 1.0 {
                    self.put(x, y, [0, 0, 0], 70);
                }
            }
        }
    }
    /// Volume de révolution centré sur `(cx, cy)` m (au sol, en travers et en
    /// profondeur), de rayon `radius(h)` à la hauteur h, de `h0` à `h1` m,
    /// coloré par `paint(u, v, h)` (u de −1 gauche à 1 droite, v de −1 arrière
    /// à 1 avant, sur la tranche).
    fn revolve(&mut self, c: (f64, f64), h0: f64, h1: f64, radius: impl Fn(f64) -> f64, paint: impl Fn(f64, f64, f64) -> [u8; 3]) {
        // Une tranche par demi-pixel de hauteur.
        let steps = (((h1 - h0) * self.mh * 2.0).ceil() as usize).max(1);
        for s in 0..=steps {
            let hgt = h0 + (h1 - h0) * s as f64 / steps as f64;
            let r = radius(hgt);
            if r <= 0.0 {
                continue;
            }
            let (rx, ry) = ((r * self.mw).max(0.5), (r * self.mw * 0.5).max(0.5));
            let (px, py) = (self.ox + c.0 * self.mw, self.oy + c.1 * self.mw * 0.5 - hgt * self.mh);
            for y in (py - ry - 1.0).floor() as i64..=(py + ry + 1.0).ceil() as i64 {
                for x in (px - rx - 1.0).floor() as i64..=(px + rx + 1.0).ceil() as i64 {
                    let (u, v) = ((x as f64 + 0.5 - px) / rx, (y as f64 + 0.5 - py) / ry);
                    if u * u + v * v <= 1.0 {
                        self.put(x, y, paint(u, v, hgt), 255);
                    }
                }
            }
        }
    }
    /// Poteau vertical de `r` m de rayon, du sol à `top` m, au point au sol `c`.
    fn post(&mut self, c: (f64, f64), top: f64, r: f64, col: [u8; 3]) {
        let (px, py) = (self.ox + c.0 * self.mw, self.oy + c.1 * self.mw * 0.5);
        let half = (r * self.mw).max(0.5);
        for y in (py - top * self.mh).round() as i64..=py.round() as i64 {
            for x in (px - half).round() as i64..=(px + half).round() as i64 - 1 {
                let left = (x as f64) < px - half * 0.2;
                self.put(x, y, if left { lighten(col, 1.15) } else { col }, 255);
            }
            if half < 1.0 {
                self.put(px.round() as i64, y, col, 255);
            }
        }
    }
    /// Liseré sombre d'un pixel autour de ce qui est peint (hors ombre).
    fn outline(&mut self) {
        let solid = |r: &Raster, x: i64, y: i64| x >= 0 && y >= 0 && x < r.w as i64 && y < r.h as i64 && r.px[(y as usize * r.w + x as usize) * 4 + 3] == 255;
        let mut edge = Vec::new();
        for y in 0..self.h as i64 {
            for x in 0..self.w as i64 {
                if !solid(self, x, y) && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| solid(self, x + dx, y + dy)) {
                    edge.push((x, y));
                }
            }
        }
        for (x, y) in edge {
            let o = (y as usize * self.w + x as usize) * 4;
            self.px[o..o + 4].copy_from_slice(&OUTLINE);
        }
    }
    fn sprite(self) -> Sprite {
        Sprite { rgba: self.px, w: self.w, h: self.h, ax: self.ox, ay: self.oy }
    }
}

fn lighten(c: [u8; 3], k: f64) -> [u8; 3] {
    c.map(|v| (f64::from(v) * k).clamp(0.0, 255.0) as u8)
}

/// Une ruine : couleurs éteintes et grisées.
fn ruin(c: [u8; 3]) -> [u8; 3] {
    let g = (u32::from(c[0]) + u32::from(c[1]) + u32::from(c[2])) as f64 / 3.0;
    c.map(|v| ((f64::from(v) * 0.35 + g * 0.65) * 0.8) as u8)
}

/// Éclairage d'un point de tranche : clair à gauche, sombre à droite, un peu
/// plus clair vers le haut.
fn shade(base: [u8; 3], u: f64, v: f64, up: f64) -> [u8; 3] {
    let k = 1.0 - 0.28 * u + 0.08 * v + 0.12 * up;
    lighten(base, k)
}

fn hash(a: i64, b: i64) -> u64 {
    let mut h = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^ (h >> 33)
}

const THATCH: [u8; 3] = [168, 128, 76];
const HIDE: [u8; 3] = [150, 104, 70];
const WOOD: [u8; 3] = [112, 80, 52];
const STONE: [u8; 3] = [124, 120, 112];
const DOOR: [u8; 3] = [40, 28, 22];

/// Hutte en dôme de `d` m de diamètre et `h` m de haut, porte à l'avant,
/// bande de peinture `band` (couleur du clan) à mi-hauteur.
fn hut(d: f64, h: f64, cover: [u8; 3], band: Option<[u8; 3]>, abandoned: bool, tw: f64) -> Sprite {
    let r0 = d / 2.0;
    let mut ra = Raster::new(r0 * 1.2, h, d * 1.2, tw);
    ra.shadow(r0);
    let col = |c: [u8; 3]| if abandoned { ruin(c) } else { c };
    let mw = ra.mw;
    ra.revolve(
        (0.0, 0.0),
        0.0,
        h,
        // Dôme : r = r0·√(1 − (h/H)²), un peu aplati au sommet.
        |z| r0 * (1.0 - (z / h).powi(2)).max(0.0).sqrt(),
        |u, v, z| {
            // Porte : à l'avant, au bas du dôme, sur le bord de la tranche.
            if v > 0.6 && u.abs() < 0.22 && z < h * 0.55 {
                return DOOR;
            }
            // Ruine : des trous dans la couverture.
            if abandoned && z > h * 0.4 && hash((u * 8.0) as i64, (z * 6.0) as i64) % 5 == 0 {
                return DOOR;
            }
            if let Some(b) = band
                && (z - h * 0.45).abs() < h * 0.06
            {
                return col(shade(b, u, v, 0.0));
            }
            // Rangs de chaume ou de peaux, tous les ~25 cm (si l'échelle le
            // permet).
            let row = if mw >= 4.0 && ((z / 0.25).fract() < 0.18) { 0.88 } else { 1.0 };
            col(shade(lighten(cover, row), u, v, z / h))
        },
    );
    ra.outline();
    ra.sprite()
}

/// Grenier sur pilotis : quatre poteaux, une plateforme à 1 m, une réserve
/// en cône à toit de chaume.
fn granary(abandoned: bool, tw: f64) -> Sprite {
    let mut ra = Raster::new(1.6, 3.0, 3.2, tw);
    ra.shadow(1.3);
    let col = |c: [u8; 3]| if abandoned { ruin(c) } else { c };
    // Poteaux arrière d'abord, puis le corps, puis les poteaux avant.
    // Quatre poteaux aux coins d'un carré tourné de 45° à l'écran : arrière
    // et côtés derrière le corps, avant devant.
    for c in [(0.0, -0.9), (-0.9, 0.0), (0.9, 0.0)] {
        ra.post(c, 1.0, 0.07, col(WOOD));
    }
    ra.revolve((0.0, 0.0), 0.9, 1.05, |_| 1.15, |u, v, _| col(shade(WOOD, u, v, 0.0)));
    ra.revolve((0.0, 0.0), 1.05, 1.9, |_| 0.85, |u, v, z| col(shade(HIDE, u, v, (z - 1.0) / 2.0)));
    ra.revolve((0.0, 0.0), 1.9, 3.0, |z| 1.2 * (3.0 - z) / 1.1, |u, v, z| {
        if abandoned && hash((u * 6.0) as i64, (z * 8.0) as i64) % 4 == 0 {
            return DOOR;
        }
        col(shade(THATCH, u, v, (z - 1.9) / 1.1))
    });
    ra.post((0.0, 0.9), 1.0, 0.07, col(WOOD));
    ra.outline();
    ra.sprite()
}

/// Palissade : une rangée de pieux de 1,8 m sur 8 m, en travers de l'écran
/// (le long d'un axe isométrique).
fn palisade(abandoned: bool, tw: f64) -> Sprite {
    let mut ra = Raster::new(4.6, 2.0, 1.0, tw);
    let col = |c: [u8; 3]| if abandoned { ruin(c) } else { c };
    let n = 21;
    for i in 0..n {
        let t = i as f64 / (n - 1) as f64 - 0.5;
        let x = t * 8.0;
        // Pieux de hauteur un peu inégale ; une ruine en a perdu.
        let hh = 1.65 + 0.2 * ((hash(i, 7) % 100) as f64 / 100.0);
        if abandoned && hash(i, 3) % 3 == 0 {
            continue;
        }
        ra.post((x, 0.0), if abandoned { hh * 0.7 } else { hh }, 0.09, col(WOOD));
        // Pointe.
        let (px, py) = (ra.ox + x * ra.mw, ra.oy - hh * ra.mh);
        ra.put(px.round() as i64, py.round() as i64 - 1, col(lighten(WOOD, 1.2)), 255);
    }
    ra.outline();
    ra.sprite()
}

/// L'autel : un cairn de pierres empilées, ~1,3 m.
fn shrine(tw: f64) -> Sprite {
    let mut ra = Raster::new(0.9, 1.4, 1.8, tw);
    ra.shadow(0.7);
    let stones = [(0.0, 0.0, 0.75, 0.35), (0.05, 0.35, 0.55, 0.3), (-0.04, 0.65, 0.4, 0.27), (0.02, 0.92, 0.26, 0.22), (0.0, 1.14, 0.15, 0.16)];
    for (i, &(dx, z0, r, hh)) in stones.iter().enumerate() {
        let tone = 0.9 + 0.1 * ((hash(i as i64, 1) % 3) as f64);
        ra.revolve((dx, 0.0), z0, z0 + hh, |z| r * (1.0 - ((z - z0 - hh / 2.0) / (hh / 2.0)).powi(2) * 0.5).max(0.1), |u, v, z| {
            // Joint sombre au bas de chaque pierre.
            let joint = if (z - z0) < hh * 0.18 { 0.7 } else { 1.0 };
            shade(lighten(STONE, tone * joint), u, v, (z - z0) / hh)
        });
    }
    ra.outline();
    ra.sprite()
}

/// Le sprite d'une construction pour une tuile de `tw` px ; `clan` colore la
/// bande de la hutte du chef.
pub fn building(b: Building, abandoned: bool, clan: Option<[u8; 3]>, tw: f64) -> Sprite {
    match b {
        Building::Structure(StructureKind::Hut) => hut(4.0, 2.2, HIDE, None, abandoned, tw),
        Building::Structure(StructureKind::ChiefHut) => hut(6.0, 3.0, THATCH, clan.or(Some([196, 70, 50])), abandoned, tw),
        Building::Structure(StructureKind::Granary) => granary(abandoned, tw),
        Building::Structure(StructureKind::Palisade) => palisade(abandoned, tw),
        Building::Shrine => shrine(tw),
    }
}

/// Rayon de l'emprise au sol dessinée, en mètres (palissade : sa profondeur).
pub fn radius_m(b: Building) -> f64 {
    match b {
        Building::Structure(StructureKind::Hut) => 2.0,
        Building::Structure(StructureKind::ChiefHut) => 3.0,
        Building::Structure(StructureKind::Granary) => 1.2,
        Building::Structure(StructureKind::Palisade) => 0.1,
        Building::Shrine => 0.75,
    }
}

/// Hauteur réelle dessinée, en mètres (pour les tests et le tri).
pub fn height_m(b: Building) -> f64 {
    match b {
        Building::Structure(StructureKind::Hut) => 2.2,
        Building::Structure(StructureKind::ChiefHut) => 3.0,
        Building::Structure(StructureKind::Granary) => 3.0,
        Building::Structure(StructureKind::Palisade) => 1.85,
        Building::Shrine => 1.3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Building; 5] = [
        Building::Structure(StructureKind::Hut),
        Building::Structure(StructureKind::ChiefHut),
        Building::Structure(StructureKind::Granary),
        Building::Structure(StructureKind::Palisade),
        Building::Shrine,
    ];

    /// Rangée la plus haute peinte (corps), au-dessus du pied, en pixels.
    fn painted_height(s: &Sprite) -> f64 {
        let top = (0..s.h).find(|&y| (0..s.w).any(|x| s.rgba[(y * s.w + x) * 4 + 3] == 255)).unwrap();
        s.ay - top as f64
    }

    #[test]
    fn chaque_construction_est_peinte_a_toutes_les_tailles() {
        for b in ALL {
            for tw in [4.0, 16.0, 64.0] {
                for ab in [false, true] {
                    let s = building(b, ab, Some([200, 60, 60]), tw);
                    assert!(s.rgba.chunks(4).any(|p| p[3] == 255), "{b:?} à {tw} px vide");
                }
            }
        }
    }

    #[test]
    fn une_construction_a_sa_hauteur_reelle() {
        // À 64 px de tuile : le sommet peint est au moins à la hauteur × pixels
        // par mètre, et au plus à cela plus la demi-profondeur de l'emprise (vu
        // d'en haut, le dos d'un dôme dépasse son sommet), à 3 px près.
        for b in ALL {
            let s = building(b, false, None, 64.0);
            let lo = height_m(b) * px_per_m_up(64.0);
            let hi = lo + radius_m(b) * px_per_m_across(64.0) * 0.5;
            let got = painted_height(&s);
            assert!(got >= lo - 3.0 && got <= hi + 3.0, "{b:?} : {got:.1} px peints, {lo:.1} à {hi:.1} attendus");
        }
    }

    #[test]
    fn la_hutte_du_chef_depasse_la_hutte_et_l_autel_est_plus_bas() {
        let h = |b| painted_height(&building(b, false, None, 64.0));
        assert!(h(Building::Structure(StructureKind::ChiefHut)) > h(Building::Structure(StructureKind::Hut)));
        assert!(h(Building::Shrine) < h(Building::Structure(StructureKind::Hut)));
    }
}
