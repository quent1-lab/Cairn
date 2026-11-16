//! ANO — ce que l'anomalie de température fait à la porte de pousse (5 °C) et
//! au reverdissement qui déclenche les naissances, au centre du carré forêt des
//! bancs (`cap_nature`, côté 16 mailles). Sans simulation : la température du
//! jour est une fonction pure.
//!
//! `cargo run --release -p cairn-sim --example ano_phenologie [seeds] [années]`

use cairn_core::{DAYS_PER_YEAR, SimTime, TICKS_PER_DAY, WorldSeed};
use cairn_sim::climate::{Climate, GROWTH_THRESHOLD_C};
use cairn_sim::fauna;
use cairn_sim::{Sim, scenario};
use cairn_worldgen::Biome;

const SIDE_ZONES: i64 = 16;
/// Même règle que `fauna` : une mise bas au plus tôt 300 j après la précédente.
const BIRTH_INTERVAL_DAYS: i64 = 300;

fn find_square(sim: &Sim, biome: Biome, side_zones: i64) -> Option<(i64, i64)> {
    let side = fauna::RANGE_ZONE_TILES;
    let origin = scenario::reference_seed_point();
    let z0 = fauna::range_zone((origin.0 as f64, origin.1 as f64));
    for ring in 0..200i64 {
        let r = ring * 2;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let corner = (z0.0 + dx, z0.1 + dy);
                let mut hit = 0;
                for j in 0..side_zones {
                    for i in 0..side_zones {
                        let x = (corner.0 + i) as f64 * side + side / 2.0;
                        let y = (corner.1 + j) as f64 * side + side / 2.0;
                        if sim.world.worldgen().biome(x as i64, y as i64) == biome {
                            hit += 1;
                        }
                    }
                }
                if hit * 4 >= side_zones * side_zones * 3 {
                    return Some(corner);
                }
            }
        }
    }
    None
}

fn mean_sd(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    (m, (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0).max(1.0)).sqrt())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds: Vec<u64> = args
        .next()
        .unwrap_or_else(|| "42,7,1337,2024".into())
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect();
    let years: i64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(30);
    let ypd = DAYS_PER_YEAR as i64;
    println!(
        "seed | T moy | demi-ampl | jours de pousse clim | reverdis. clim (j) | avec anomalie : pousse/an moy ± σ | \
         reverdis./an | naissance (jour de l'an) moy ± σ [min-max] | T hiver local σ / demi-ampl"
    );
    for &seed in &seeds {
        let sim = Sim::new(WorldSeed(seed), scenario::REFERENCE_CAPACITY);
        let wg = sim.world.worldgen();
        let climate = Climate::new(wg.temperature.latitude(), wg.seed());
        let corner = find_square(&sim, Biome::TemperateForest, SIDE_ZONES).expect("carré");
        let side = fauna::RANGE_ZONE_TILES;
        let cx = (corner.0 as f64 + SIDE_ZONES as f64 / 2.0) * side;
        let cy = (corner.1 as f64 + SIDE_ZONES as f64 / 2.0) * side;
        let (xi, yi) = (cx as i64, cy as i64);
        let mean = wg.mean_temperature(xi, yi, wg.elevation(xi, yi));
        let at = |d: i64| SimTime { tick: d.rem_euclid(ypd) as u64 * TICKS_PER_DAY + TICKS_PER_DAY / 2 };
        let season = |d: i64| climate.seasonal_offset(yi, at(d));
        let amp = (0..ypd).map(|d| season(d)).fold(f64::MIN, f64::max);
        let clim_grow = |d: i64| mean + season(d) > GROWTH_THRESHOLD_C;
        let clim_days = (0..ypd).filter(|&d| clim_grow(d)).count();
        let clim_greenup = (0..ypd).find(|&d| clim_grow(d) && !clim_grow(d - 1));
        // Le jour le plus froid de l'année locale.
        let coldest = (0..ypd).min_by(|&a, &b| season(a).total_cmp(&season(b))).unwrap();

        let grow = |d: i64| mean + season(d) + climate.anomaly(cx, yi, d) > GROWTH_THRESHOLD_C;
        let mut grow_days = Vec::new();
        let mut greenups = Vec::new();
        let mut births = Vec::new();
        let mut winters = Vec::new();
        let mut last_birth = clim_greenup.unwrap_or(0) - ypd; // une année « type » avant
        let mut prev = grow(-1);
        for y in 0..years {
            let (mut g, mut u) = (0, 0);
            for doy in 0..ypd {
                let d = y * ypd + doy;
                let now = grow(d);
                if now {
                    g += 1;
                }
                if now && !prev {
                    u += 1;
                    if d - last_birth >= BIRTH_INTERVAL_DAYS {
                        last_birth = d;
                        births.push(doy as f64);
                    }
                }
                prev = now;
            }
            grow_days.push(g as f64);
            greenups.push(u as f64);
            let w: f64 = (-45..45).map(|k| climate.anomaly(cx, yi, y * ypd + coldest + k)).sum::<f64>() / 90.0;
            winters.push(w);
        }
        let (gm, gs) = mean_sd(&grow_days);
        let (um, _) = mean_sd(&greenups);
        let (bm, bs) = mean_sd(&births);
        let bmin = births.iter().cloned().fold(f64::MAX, f64::min);
        let bmax = births.iter().cloned().fold(f64::MIN, f64::max);
        let (_, ws) = mean_sd(&winters);
        println!(
            "{seed} | {mean:.1} °C | {amp:.1} °C | {clim_days} | {:?} | {gm:.0} ± {gs:.1} | {um:.1} | {bm:.0} ± {bs:.0} [{bmin:.0}-{bmax:.0}] (n = {}) | {:.2}",
            clim_greenup,
            births.len(),
            ws / amp
        );
    }
}
