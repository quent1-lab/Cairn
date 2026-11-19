//! FON : coût d'une évaluation d'humidité, configuration de la simulation
//! (complète) et configuration « rapide » de la vue de dessus, et écart
//! entre les deux. Usage : `humidite_cout [n]`

use std::time::Instant;

use cairn_core::WorldSeed;
use cairn_worldgen::{Biome, HumidityConfig, WorldGen, WorldGenConfig};

fn main() {
    let n: i64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(400);
    let full = WorldGen::new(WorldSeed(42));
    let fast = WorldGen::with_config(WorldSeed(42), WorldGenConfig { humidity: HumidityConfig { steps: 32, lateral_samples: 0, ..HumidityConfig::default() }, ..WorldGenConfig::default() });
    let pts: Vec<(i64, i64)> = (0..n).map(|i| (749_860 + (i % 20) * 5_000 - 50_000, 1_049_860 + (i / 20) * 5_000 - 50_000)).collect();
    let t = Instant::now();
    let hf: Vec<f64> = pts.iter().map(|&(x, y)| full.humidity(x, y)).collect();
    let tf = t.elapsed().as_secs_f64() * 1e3 / n as f64;
    let t = Instant::now();
    let hr: Vec<f64> = pts.iter().map(|&(x, y)| fast.humidity(x, y)).collect();
    let tr = t.elapsed().as_secs_f64() * 1e3 / n as f64;
    let mut diff_biome = 0;
    let mut dh = 0.0f64;
    for (k, &(x, y)) in pts.iter().enumerate() {
        let e = full.elevation(x, y);
        let t = full.mean_temperature(x, y, e);
        if Biome::classify(e, t, hf[k]) != Biome::classify(e, t, hr[k]) {
            diff_biome += 1;
        }
        dh = dh.max((hf[k] - hr[k]).abs());
    }
    println!("{n} points sur 100 × 100 km : complète {tf:.3} ms/éval ; rapide {tr:.3} ms/éval ; biome différent en {:.1} % des points ; écart d'humidité max {dh:.2}", diff_biome as f64 * 100.0 / n as f64);
}
