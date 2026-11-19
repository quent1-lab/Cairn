//! Trouve les frontières de biome les plus proches d'un point, dans huit
//! directions (pour les regarder en isométrique).
//! Usage : `frontiere [seed] [x] [y] [portée km]`

use cairn_core::WorldSeed;
use cairn_worldgen::WorldGen;

fn main() {
    let a: Vec<f64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let g = |i: usize, d: f64| a.get(i).copied().unwrap_or(d);
    let (seed, x0, y0, km) = (g(0, 42.0) as u64, g(1, 749_860.0), g(2, 1_049_860.0), g(3, 40.0));
    let wg = WorldGen::new(WorldSeed(seed));
    let b0 = wg.biome(x0 as i64, y0 as i64);
    for k in 0..8 {
        let ang = k as f64 * std::f64::consts::FRAC_PI_4;
        let (dx, dy) = (ang.cos(), ang.sin());
        let mut prev = b0;
        for r in (0..(km * 500.0) as i64).step_by(4) {
            let (x, y) = ((x0 + dx * r as f64) as i64, (y0 + dy * r as f64) as i64);
            let b = wg.biome(x, y);
            if b != prev {
                println!("direction {k} : {prev:?} → {b:?} à {:.1} km ({x}, {y})", r as f64 / 500.0);
                break;
            }
            prev = b;
        }
    }
}
