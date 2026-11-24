//! P11 M1 — la taille du globe (`docs/domaines/monde/chantiers/GLOBE.md`).
//!
//! Pour plusieurs périodes de latitude (π·R, R = 150, 300, 600 km, et le défaut), des transects
//! nord-sud de l'équateur au pôle : pente de la température annuelle, bruit local, largeur des
//! bandes de biome sur les terres.
//!
//! `cargo run --release -p cairn-worldgen --example globe -- [seeds séparées par des virgules]`

use cairn_core::Portable;

use cairn_core::WorldSeed;
use cairn_core::scale::{km_to_tiles, tiles_to_km};
use cairn_worldgen::{Biome, TemperatureConfig, WindConfig, WorldGen, WorldGenConfig};
use std::collections::BTreeMap;

/// Transects nord-sud : nombre et écart (km), pour toucher assez de terres (continents ~3 000 km).
const TRANSECTS: i64 = 40;
const TRANSECT_GAP_KM: f64 = 100.0;

fn quartiles(v: &mut [f64]) -> (f64, f64, f64) {
    if v.is_empty() {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let q = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    (q(0.25), q(0.5), q(0.75))
}

fn main() {
    let seeds: Vec<u64> = std::env::args()
        .nth(1)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![42, 7, 1337, 2024]);
    let radii: [(&str, f64); 4] = [("R150", 150.0), ("R300", 300.0), ("R600", 600.0), ("défaut", f64::NAN)];
    println!("rayon,seed,pente_c_par_km,pente_mer_c_par_km,sigma_residu_c,d_etoile_km,terres_pct,bandes,biome,q1_km,mediane_km,q3_km");
    for (label, r_km) in radii {
        let period = if r_km.is_nan() { cairn_worldgen::DEFAULT_PLANET_PERIOD } else { km_to_tiles(std::f64::consts::PI * r_km).round() };
        let half = (period / 2.0) as i64;
        let step_km = if r_km.is_nan() { 2.0 } else { 1.0 };
        let step = km_to_tiles(step_km) as i64;
        for &seed in &seeds {
            let cfg = WorldGenConfig {
                temperature: TemperatureConfig { planet_period: period, ..TemperatureConfig::default() },
                wind: WindConfig { planet_period: period, ..WindConfig::default() },
                ..WorldGenConfig::default()
            };
            let wg = WorldGen::with_config(WorldSeed(seed), cfg);
            let flat = TemperatureConfig { planet_period: period, ..TemperatureConfig::default() };
            let (mut n, mut sy, mut st, mut syy, mut syt, mut st0, mut syt0) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
            let mut samples: Vec<(f64, f64)> = Vec::new();
            let mut runs: BTreeMap<String, Vec<f64>> = BTreeMap::new();
            let mut land = 0u64;
            for k in 0..TRANSECTS {
                let x = k * km_to_tiles(TRANSECT_GAP_KM) as i64;
                let mut current: Option<(Biome, f64)> = None;
                let mut y = 0i64;
                while y <= half {
                    let e = wg.elevation(x, y);
                    let t = wg.mean_temperature(x, y, e);
                    let lambda = y as f64 / half as f64;
                    let t0 = flat.equator_temp_c - (flat.equator_temp_c - flat.pole_temp_c) * lambda * lambda;
                    let ykm = tiles_to_km(y as f64);
                    n += 1.0;
                    sy += ykm;
                    st += t;
                    syy += ykm * ykm;
                    syt += ykm * t;
                    st0 += t0;
                    syt0 += ykm * t0;
                    samples.push((ykm, t));
                    let biome = if e > 0.0 { Some(Biome::classify(e, t, wg.humidity(x, y))) } else { None };
                    match (biome, current) {
                        (Some(b), Some((c, len))) if b == c => current = Some((c, len + step_km)),
                        (b, cur) => {
                            if let Some((c, len)) = cur {
                                runs.entry(format!("{c:?}")).or_default().push(len);
                            }
                            current = b.map(|b| (b, step_km));
                        }
                    }
                    if e > 0.0 {
                        land += 1;
                    }
                    y += step;
                }
                if let Some((c, len)) = current {
                    runs.entry(format!("{c:?}")).or_default().push(len);
                }
            }
            let den = n * syy - sy * sy;
            let slope = (n * syt - sy * st) / den;
            let slope0 = (n * syt0 - sy * st0) / den;
            let intercept = (st - slope * sy) / n;
            let var = samples.iter().map(|&(y, t)| (t - intercept - slope * y).powi_p(2)).sum::<f64>() / n;
            let sigma = var.sqrt();
            let mut all: Vec<f64> = runs.values().flatten().copied().collect();
            let total_runs = all.len();
            let (q1, q2, q3) = quartiles(&mut all);
            let head = format!(
                "{label},{seed},{slope:.4},{slope0:.4},{sigma:.2},{:.1},{:.0},{total_runs}",
                sigma / slope.abs(),
                100.0 * land as f64 / n
            );
            println!("{head},toutes,{q1:.0},{q2:.0},{q3:.0}");
            for (b, v) in runs.iter_mut() {
                let (q1, q2, q3) = quartiles(v);
                println!("{head},{b},{q1:.0},{q2:.0},{q3:.0}");
            }
        }
    }
}
