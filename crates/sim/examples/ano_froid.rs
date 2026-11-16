//! ANO — heures sous le seuil de froid au foyer des scènes d'acceptation,
//! sur l'année qui suit le départ (jour 135), avec et sans l'anomalie du jour.
//! Sans simulation : la température ressentie est une fonction pure.
//!
//! `cargo run --release -p cairn-sim --example ano_froid [seeds]`

use cairn_core::{SimTime, TICKS_PER_DAY, TICKS_PER_YEAR};
use cairn_sim::agent::COLD_THRESHOLD_C;
use cairn_sim::{Sim, scenario};

fn main() {
    let seeds: Vec<u64> = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "42,7,1337,2024".into())
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect();
    println!("scène | T moy | heures < {COLD_THRESHOLD_C} °C sans anomalie | avec | minimum sans | avec");
    for &seed in &seeds {
        for cold in [false, true] {
            let mut sim = Sim::new(cairn_core::WorldSeed(seed), scenario::REFERENCE_CAPACITY);
            let home = scenario::reference_home(&mut sim, cold, scenario::reference_seed_point());
            let tile = sim.world.tile(home.0, home.1);
            let start = 135 * TICKS_PER_DAY;
            let (mut h0, mut h1, mut m0, mut m1) = (0, 0, f64::MAX, f64::MAX);
            for tick in start..start + TICKS_PER_YEAR {
                let t = SimTime { tick };
                let with = sim.climate.instant(&tile, home.0, home.1, t);
                let without = with - sim.climate.anomaly(home.0 as f64, home.1, (tick / TICKS_PER_DAY) as i64);
                h0 += (without < COLD_THRESHOLD_C) as u32;
                h1 += (with < COLD_THRESHOLD_C) as u32;
                m0 = m0.min(without);
                m1 = m1.min(with);
            }
            println!(
                "{} {seed} | {:.1} °C | {h0} | {h1} | {m0:.1} | {m1:.1}",
                if cold { "froid" } else { "tempéré" },
                tile.temperature
            );
        }
    }
}
