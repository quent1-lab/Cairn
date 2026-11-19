//! FON-2 : rugosité de l'humidité à l'échelle du kilomètre, configuration
//! « rapide » (ancien mode local) contre configuration du serveur. Grille de
//! 80 × 80 points au pas de 1 km autour du peuple (seed 42) : écart moyen
//! entre voisins, et écart au 99ᵉ centile (les arêtes des stries).
//!
//! Usage : `stries [seed]`

use cairn_core::WorldSeed;
use cairn_core::scale::km_to_tiles;
use cairn_worldgen::{HumidityConfig, WorldGen, WorldGenConfig};

fn main() {
    let seed: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(42);
    let rapide = WorldGenConfig { humidity: HumidityConfig { steps: 32, lateral_samples: 0, ..HumidityConfig::default() }, ..WorldGenConfig::default() };
    let (cx, cy) = (km_to_tiles(1500.0), km_to_tiles(2100.0));
    let n = 80i64;
    let step = km_to_tiles(1.0);
    for (name, cfg) in [("rapide", rapide), ("serveur", WorldGenConfig::default())] {
        let wg = WorldGen::with_config(WorldSeed(seed), cfg);
        let mut h = vec![0.0f64; (n * n) as usize];
        for j in 0..n {
            for i in 0..n {
                let (x, y) = ((cx + (i - n / 2) as f64 * step) as i64, (cy + (j - n / 2) as f64 * step) as i64);
                h[(j * n + i) as usize] = wg.humidity(x, y);
            }
        }
        let mut d = Vec::new();
        for j in 0..n - 1 {
            for i in 0..n - 1 {
                let a = h[(j * n + i) as usize];
                d.push((h[(j * n + i + 1) as usize] - a).abs());
                d.push((h[((j + 1) * n + i) as usize] - a).abs());
            }
        }
        d.sort_by(f64::total_cmp);
        let mean = d.iter().sum::<f64>() / d.len() as f64;
        println!("{name:8} seed {seed} : écart moyen entre voisins à 1 km {mean:.4}, 99e centile {:.4}, max {:.4}", d[d.len() * 99 / 100], d[d.len() - 1]);
    }
}
