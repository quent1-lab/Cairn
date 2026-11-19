//! ECH : à quelle échelle le terrain varie-t-il ? Le long de transects de
//! 20 km en latitude tempérée, sur plusieurs seeds : longueur des plages de
//! même biome, variation d'altitude sur 100 m et sur 1 km, espacement des
//! sources (formule de densité du modèle). À comparer au réel : une lisière,
//! un bosquet, un ruisseau tous les quelques centaines de mètres.
//!
//! Usage : `echelle [seeds…]` (défaut 42 7 1234 99)

use cairn_core::WorldSeed;
use cairn_core::scale::TILE_METERS;
use cairn_worldgen::{Biome, WorldGen};

fn pct(v: &mut [f64], p: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * p).round() as usize]
}

fn main() {
    let seeds: Vec<u64> = {
        let a: Vec<u64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
        if a.is_empty() { vec![42, 7, 1234, 99] } else { a }
    };
    let len = 10_000i64; // 20 km
    println!("seed | transects | plage de biome (m) méd / p90 / max | changements par km | Δalt 100 m méd (m) | Δalt 1 km méd (m) | humidité méd | source tous les (m)");
    for seed in seeds {
        let wg = WorldGen::new(WorldSeed(seed));
        let (mut runs, mut d100, mut d1k, mut hum) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let (mut changes, mut land_tiles, mut n) = (0usize, 0usize, 0);
        // Transects : lignes est-ouest à quelques latitudes tempérées, départs
        // espacés de 150 km ; on ne garde que ceux entièrement sur terre.
        for row in 0..6i64 {
            for col in 0..12i64 {
                let (x0, y0) = (col * 75_000 + 3_000, 1_049_860 + row * 20_000 - 50_000);
                let elev: Vec<f64> = (0..len).map(|i| wg.elevation(x0 + i, y0)).collect();
                if elev.iter().any(|&e| e <= 0.0) {
                    continue;
                }
                let biomes: Vec<Biome> = (0..len).map(|i| wg.biome(x0 + i, y0)).collect();
                if !matches!(biomes[0], Biome::TemperateForest | Biome::Grassland | Biome::Taiga | Biome::Steppe) {
                    continue;
                }
                n += 1;
                land_tiles += len as usize;
                let mut start = 0;
                for i in 1..len as usize {
                    if biomes[i] != biomes[i - 1] {
                        runs.push((i - start) as f64 * TILE_METERS);
                        start = i;
                        changes += 1;
                    }
                }
                runs.push((len as usize - start) as f64 * TILE_METERS);
                let m = 4_000.0;
                for i in (0..len as usize - 500).step_by(50) {
                    d100.push((elev[i + 50] - elev[i]).abs() * m);
                    d1k.push((elev[i + 500] - elev[i]).abs() * m);
                }
                hum.push(wg.humidity(x0 + len / 2, y0));
            }
        }
        let med_h = pct(&mut hum, 0.5);
        // Densité du modèle : 1,6e-5 × h² sources par tuile.
        let spacing = 1.0 / (1.6e-5 * med_h * med_h).sqrt() * TILE_METERS;
        println!(
            "{seed} | {n} | {:.0} / {:.0} / {:.0} | {:.2} | {:.2} | {:.1} | {:.2} | {:.0}",
            pct(&mut runs.clone(), 0.5),
            pct(&mut runs.clone(), 0.9),
            pct(&mut runs, 1.0),
            changes as f64 / (land_tiles as f64 * TILE_METERS / 1000.0),
            pct(&mut d100, 0.5),
            pct(&mut d1k, 0.5),
            med_h,
            spacing
        );
    }
}
