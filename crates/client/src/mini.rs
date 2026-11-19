//! La mini-carte (MINI) : une vue de dessus des biomes autour de la zone
//! regardée, peinte **par morceaux** (quelques millisecondes par image) pour
//! ne jamais figer la vue : une peinture complète coûte ~110 ms en natif.
//! Elle lit le monde de la simulation (humidité complète), comme la vue
//! isométrique : la vue de dessus du client, en humidité « rapide », peut
//! classer autrement (désert au lieu de forêt au point du peuple, seed 42).
//!
//! Cœur sans DOM, testable nativement ; le dessin est dans `iso_view.rs`.

use cairn_worldgen::{Biome, WorldGen};

use crate::palette;

/// Côté de la mini-carte en points (agrandie ×2 à l'écran, au pixel près).
pub const SIDE: usize = 110;
/// Nœuds d'humidité sur un côté : l'humidité varie à l'échelle de 4 km et
/// coûte cher ; on l'interpole entre ces nœuds.
const HUM_NODES: usize = 7;

pub struct MiniMap {
    /// Centre et côté de la région peinte, en tuiles.
    pub cx: f64,
    pub cy: f64,
    pub extent: f64,
    pub rgba: Vec<u8>,
    hum: Vec<f64>,
    next_hum: usize,
    next_row: usize,
}

impl MiniMap {
    pub fn new(cx: f64, cy: f64, extent: f64) -> Self {
        Self { cx, cy, extent, rgba: vec![0; SIDE * SIDE * 4], hum: Vec::with_capacity(HUM_NODES * HUM_NODES), next_hum: 0, next_row: 0 }
    }

    pub fn done(&self) -> bool {
        self.next_row >= SIDE
    }

    /// Un point de la mini-carte (en points, flottants) vers le monde (tuiles).
    pub fn to_world(&self, px: f64, py: f64) -> (f64, f64) {
        let k = self.extent / SIDE as f64;
        (self.cx + (px - SIDE as f64 / 2.0) * k, self.cy + (py - SIDE as f64 / 2.0) * k)
    }

    /// L'inverse : le monde vers un point de la mini-carte.
    pub fn to_mini(&self, x: f64, y: f64) -> (f64, f64) {
        let k = SIDE as f64 / self.extent;
        ((x - self.cx) * k + SIDE as f64 / 2.0, (y - self.cy) * k + SIDE as f64 / 2.0)
    }

    fn humidity(&self, x: f64, y: f64) -> f64 {
        let n = HUM_NODES - 1;
        let (u, v) = (((x - self.cx) / self.extent + 0.5) * n as f64, ((y - self.cy) / self.extent + 0.5) * n as f64);
        let (i, j) = ((u.floor().max(0.0) as usize).min(n - 1), (v.floor().max(0.0) as usize).min(n - 1));
        let (tx, ty) = ((u - i as f64).clamp(0.0, 1.0), (v - j as f64).clamp(0.0, 1.0));
        let at = |a: usize, b: usize| self.hum[b * HUM_NODES + a];
        let top = at(i, j) + (at(i + 1, j) - at(i, j)) * tx;
        let bot = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * tx;
        top + (bot - top) * ty
    }

    /// Avance la peinture tant que `more()` le permet (budget de l'image) ;
    /// toujours au moins un pas, pour avancer même sous un budget épuisé.
    pub fn paint(&mut self, wg: &WorldGen, mut more: impl FnMut() -> bool) {
        let n = HUM_NODES - 1;
        loop {
            if self.next_hum < HUM_NODES * HUM_NODES {
                let (a, b) = (self.next_hum % HUM_NODES, self.next_hum / HUM_NODES);
                let x = self.cx + (a as f64 / n as f64 - 0.5) * self.extent;
                let y = self.cy + (b as f64 / n as f64 - 0.5) * self.extent;
                self.hum.push(wg.humidity(x as i64, y as i64));
                self.next_hum += 1;
            } else if self.next_row < SIDE {
                let j = self.next_row;
                for i in 0..SIDE {
                    let (x, y) = self.to_world(i as f64 + 0.5, j as f64 + 0.5);
                    let (xi, yi) = (x.floor() as i64, y.floor() as i64);
                    let e = wg.elevation(xi, yi);
                    let t = wg.mean_temperature(xi, yi, e);
                    let c = palette::biome_color(Biome::classify(e, t, self.humidity(x, y)));
                    let o = (j * SIDE + i) * 4;
                    self.rgba[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
                }
                self.next_row += 1;
            } else {
                return;
            }
            if !more() {
                return;
            }
        }
    }
}

/// Le point (px, py) est-il dans le quadrilatère convexe `q` (sens quelconque) ?
pub fn inside(q: &[(f64, f64); 4], px: f64, py: f64) -> bool {
    let mut sign = 0.0f64;
    for e in 0..4 {
        let (a, b) = (q[e], q[(e + 1) % 4]);
        let c = (b.0 - a.0) * (py - a.1) - (b.1 - a.1) * (px - a.0);
        if c != 0.0 {
            if sign != 0.0 && c.signum() != sign {
                return false;
            }
            sign = c.signum();
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::WorldSeed;

    /// La mini-carte montre le biome de la simulation, pas celui de la vue de
    /// dessus en humidité rapide : au point du peuple (seed 42), une forêt.
    #[test]
    fn la_mini_carte_montre_le_biome_de_la_simulation() {
        let wg = WorldGen::new(WorldSeed(42));
        let (cx, cy) = (749_860.0, 1_049_860.0);
        let mut m = MiniMap::new(cx, cy, 2_000.0);
        let mut steps = 0;
        while !m.done() {
            m.paint(&wg, || false);
            steps += 1;
        }
        // Un pas par nœud d'humidité puis un par ligne.
        assert_eq!(steps, HUM_NODES * HUM_NODES + SIDE);
        assert!(m.rgba.chunks(4).all(|p| p[3] == 255), "point non peint");
        let o = (SIDE / 2 * SIDE + SIDE / 2) * 4;
        let sim = wg.biome(cx as i64, cy as i64);
        assert_eq!(&m.rgba[o..o + 3], &palette::biome_color(sim)[..], "biome de la simulation : {sim:?}");
    }

    #[test]
    fn monde_et_mini_carte_s_inversent() {
        let m = MiniMap::new(1_000.0, -500.0, 4_000.0);
        let (px, py) = m.to_mini(1_234.5, -321.0);
        let (x, y) = m.to_world(px, py);
        assert!((x - 1_234.5).abs() < 1e-9 && (y + 321.0).abs() < 1e-9);
    }

    #[test]
    fn un_point_est_dans_le_losange() {
        let q = [(0.0, 5.0), (5.0, 0.0), (10.0, 5.0), (5.0, 10.0)];
        assert!(inside(&q, 5.0, 5.0));
        assert!(!inside(&q, 0.5, 0.5));
    }
}
