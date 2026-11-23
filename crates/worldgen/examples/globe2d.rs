//! P12 M1b — les taches de biome en deux dimensions (`docs/domaines/monde/chantiers/GLOBE.md`).
//!
//! Témoin avant que les échelles d'humidité et de relief deviennent fonction du rayon : dans le
//! générateur actuel, une fenêtre de `largeur` km en x sur toute la demi-période en y (de
//! l'équateur au pôle) pour R = 300 km, et une fenêtre de même taille autour du point de référence
//! (y = 2 100 km) pour le défaut. Échantillon d'une tuile par km ; une tache est une composante
//! 4-connexe de points de terre de même biome. Rapporte, par biome : nombre de taches, aire
//! médiane, aire « vue d'un point » (médiane pondérée par l'aire : la taille de la tache où tombe
//! un point de terre au hasard), plus grande tache, part des terres.
//!
//! `cargo run --release -p cairn-worldgen --example globe2d -- [seeds] [largeur km]`

use cairn_core::WorldSeed;
use cairn_core::scale::km_to_tiles;
use cairn_worldgen::{Biome, TemperatureConfig, WindConfig, WorldGen, WorldGenConfig};
use std::collections::BTreeMap;

fn weighted_median(areas: &mut [f64]) -> f64 {
    areas.sort_by(|a, b| a.total_cmp(b));
    let total: f64 = areas.iter().sum();
    let mut acc = 0.0;
    for &a in areas.iter() {
        acc += a;
        if acc >= total / 2.0 {
            return a;
        }
    }
    f64::NAN
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds: Vec<u64> = args
        .next()
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![42, 7, 1337, 2024]);
    let width_km: i64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(2000);
    println!("monde,seed,biome,taches,aire_mediane_km2,aire_vue_d_un_point_km2,plus_grande_km2,part_terres_pct,terres_pct_fenetre");
    for (label, r_km) in [("R300", 300.0f64), ("défaut", f64::NAN)] {
        let period = if r_km.is_nan() { cairn_worldgen::DEFAULT_PLANET_PERIOD } else { km_to_tiles(std::f64::consts::PI * r_km).round() };
        let half_km = (period / 2.0 / km_to_tiles(1.0)).floor() as i64;
        // R300 : de l'équateur au pôle (471 km) ; défaut : la même hauteur autour de y = 2 100 km.
        let (y0_km, h_km) = if r_km.is_nan() { (2100 - 236, 471) } else { (0, half_km) };
        for &seed in &seeds {
            let cfg = WorldGenConfig {
                temperature: TemperatureConfig { planet_period: period, ..TemperatureConfig::default() },
                wind: WindConfig { planet_period: period, ..WindConfig::default() },
                ..WorldGenConfig::default()
            };
            let wg = WorldGen::with_config(WorldSeed(seed), cfg);
            let (w, h) = (width_km as usize, h_km as usize + 1);
            let step = km_to_tiles(1.0) as i64;
            // 0 = eau ; sinon 1 + indice du biome.
            let mut grid = vec![0u8; w * h];
            let mut kinds: Vec<Biome> = Vec::new();
            for j in 0..h {
                for i in 0..w {
                    let (x, y) = (i as i64 * step, (y0_km + j as i64) * step);
                    let e = wg.elevation(x, y);
                    if e > 0.0 {
                        let b = Biome::classify(e, wg.mean_temperature(x, y, e), wg.humidity(x, y));
                        let k = kinds.iter().position(|&c| c == b).unwrap_or_else(|| {
                            kinds.push(b);
                            kinds.len() - 1
                        });
                        grid[j * w + i] = k as u8 + 1;
                    }
                }
            }
            let land = grid.iter().filter(|&&c| c != 0).count() as f64;
            let mut seen = vec![false; w * h];
            let mut patches: BTreeMap<String, Vec<f64>> = BTreeMap::new();
            let mut stack = Vec::new();
            for start in 0..w * h {
                if grid[start] == 0 || seen[start] {
                    continue;
                }
                let c = grid[start];
                let mut size = 0u64;
                seen[start] = true;
                stack.push(start);
                while let Some(p) = stack.pop() {
                    size += 1;
                    let (i, j) = (p % w, p / w);
                    let mut push = |q: usize| {
                        if !seen[q] && grid[q] == c {
                            seen[q] = true;
                            stack.push(q);
                        }
                    };
                    if i > 0 {
                        push(p - 1);
                    }
                    if i + 1 < w {
                        push(p + 1);
                    }
                    if j > 0 {
                        push(p - w);
                    }
                    if j + 1 < h {
                        push(p + w);
                    }
                }
                let name = format!("{:?}", kinds[c as usize - 1]);
                patches.entry(name).or_default().push(size as f64);
                patches.entry("toutes".into()).or_default().push(size as f64);
            }
            let land_pct = 100.0 * land / (w * h) as f64;
            for (b, v) in patches.iter_mut() {
                let total: f64 = v.iter().sum();
                let max = v.iter().copied().fold(0.0, f64::max);
                let mut s = v.clone();
                s.sort_by(|a, b| a.total_cmp(b));
                let med = s[s.len() / 2];
                let wm = weighted_median(v);
                println!(
                    "{label},{seed},{b},{},{med:.0},{wm:.0},{max:.0},{:.1},{land_pct:.1}",
                    v.len(),
                    100.0 * total / land.max(1.0)
                );
            }
        }
    }
}
