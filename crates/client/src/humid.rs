//! L'humidité vue par le client (FON) : **une seule grille, fixe dans le
//! monde**, partagée par toutes les vues, pour que le biome affiché ne dépende
//! jamais du zoom. Avant, chaque vue interpolait l'humidité à sa façon (coins
//! des blocs isométriques de 16 à 1 024 tuiles, maillage de la vue de dessus),
//! et une même tuile changeait de biome d'un zoom à l'autre.
//!
//! Au pas de 64 tuiles, les nœuds sont les coins des chunks de la simulation
//! (`cairn_sim::chunk`, qui interpole de même) : le biome affiché est alors
//! exactement celui de la simulation. Au loin, la vue de dessus prend un pas
//! multiple de 64 pour borner le nombre d'évaluations (l'humidité est lisse à
//! l'échelle de 4 km).

use std::collections::BTreeMap;

use cairn_worldgen::WorldGen;

/// Le pas de la simulation : la taille d'un chunk.
pub const SIM_STEP: i64 = 64;
/// Au-delà, on vide le cache (≈ 10 Mo) : il se reremplit à la demande.
const MAX_NODES: usize = 400_000;

#[derive(Default)]
pub struct HumidityGrid {
    nodes: BTreeMap<(i64, i64, i64), f64>,
    /// Évaluations faites depuis la création (mesure du coût).
    pub evaluations: u64,
}

impl HumidityGrid {
    pub fn new() -> Self {
        Self::default()
    }

    fn node(&mut self, wg: &WorldGen, step: i64, i: i64, j: i64) -> f64 {
        if let Some(&h) = self.nodes.get(&(step, i, j)) {
            return h;
        }
        if self.nodes.len() >= MAX_NODES {
            self.nodes.clear();
        }
        let h = wg.humidity(i * step, j * step);
        self.evaluations += 1;
        self.nodes.insert((step, i, j), h);
        h
    }

    /// Humidité de la tuile (x, y), interpolée entre les nœuds de pas `step`
    /// (une puissance de deux, multiple de 64), comme la simulation interpole
    /// entre les coins de ses chunks.
    pub fn at(&mut self, wg: &WorldGen, step: i64, x: i64, y: i64) -> f64 {
        let (i, j) = (x.div_euclid(step), y.div_euclid(step));
        let (fx, fy) = (x.rem_euclid(step) as f64 / step as f64, y.rem_euclid(step) as f64 / step as f64);
        let (a, b) = (self.node(wg, step, i, j), self.node(wg, step, i + 1, j));
        let (c, d) = (self.node(wg, step, i, j + 1), self.node(wg, step, i + 1, j + 1));
        let top = a + (b - a) * fx;
        let bot = c + (d - c) * fx;
        top + (bot - top) * fy
    }
}

/// Le pas de grille pour une région de `w` × `h` tuiles : 64 (celui de la
/// simulation) tant que la région en compte au plus `max_nodes` nœuds, sinon
/// le plus petit multiple de 64 en puissance de deux qui tient le budget.
pub fn step_for(w: f64, h: f64, max_nodes: f64) -> i64 {
    let mut s = SIM_STEP;
    while (w / s as f64 + 2.0) * (h / s as f64 + 2.0) > max_nodes && s < (1 << 20) {
        s *= 2;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::WorldSeed;
    use cairn_sim::world::World;

    /// Au pas de 64, le biome qu'on en tire est celui des tuiles de la
    /// simulation (même interpolation, mêmes nœuds).
    #[test]
    fn au_pas_de_la_simulation_le_biome_est_celui_de_la_simulation() {
        let wg = WorldGen::new(WorldSeed(42));
        let mut world = World::new(WorldSeed(42), 64);
        let mut grid = HumidityGrid::new();
        let (x0, y0) = (749_860i64, 1_049_860i64);
        let mut seen = 0;
        for k in 0..400i64 {
            let (x, y) = (x0 + (k * 37) % 900 - 450, y0 + (k * 53) % 900 - 450);
            let e = wg.elevation(x, y);
            let t = wg.mean_temperature(x, y, e);
            let b = cairn_worldgen::Biome::classify(e, t, grid.at(&wg, SIM_STEP, x, y));
            assert_eq!(b, world.tile(x, y).biome, "tuile ({x}, {y})");
            seen += 1;
        }
        assert_eq!(seen, 400);
    }

    #[test]
    fn le_pas_suit_le_budget() {
        assert_eq!(step_for(1_000.0, 600.0, 2_500.0), 64);
        let s = step_for(100_000.0, 60_000.0, 2_500.0);
        assert!(s > 64 && (100_000.0 / s as f64 + 2.0) * (60_000.0 / s as f64 + 2.0) <= 2_500.0, "pas {s}");
    }
}
