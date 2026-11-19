//! FON-2 : ce que coûte au mode local la configuration d'humidité du serveur
//! (natif, cette machine) : construction de la scène (`find_home`,
//! `populate`) et 48 ticks, configuration « rapide » contre « serveur ».
//!
//! Usage : `cout_local [seed] [ticks]`

use std::time::Instant;

use cairn_core::WorldSeed;
use cairn_core::scale::km_to_tiles;
use cairn_sim::Sim;
use cairn_worldgen::{HumidityConfig, WorldGenConfig};

fn main() {
    let mut a = std::env::args().skip(1);
    let seed: u64 = a.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let ticks: u32 = a.next().and_then(|s| s.parse().ok()).unwrap_or(48);
    let rapide = WorldGenConfig { humidity: HumidityConfig { steps: 32, lateral_samples: 0, ..HumidityConfig::default() }, ..WorldGenConfig::default() };
    for (name, cfg) in [("rapide", rapide), ("serveur", WorldGenConfig::default())] {
        let t0 = Instant::now();
        let mut sim = Sim::with_config(WorldSeed(seed), 2048, cfg);
        let seed_point = (km_to_tiles(1500.0) as i64, km_to_tiles(2100.0) as i64);
        let home = cairn_sim::scenario::find_home(&mut sim, seed_point);
        cairn_sim::scenario::populate(&mut sim, home, 40, 2);
        let build = t0.elapsed().as_secs_f64() * 1000.0;
        let h0 = sim.world.humidity_computed;
        let mut per = Vec::new();
        let mut win = (0.0, sim.world.humidity_computed);
        for i in 0..ticks {
            let t = Instant::now();
            sim.step();
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            per.push(ms);
            win.0 += ms;
            // Par fenêtre de 48 ticks (deux jours) : le coût baisse-t-il
            // quand le pays autour est déjà vu ?
            if (i + 1) % 48 == 0 {
                println!("  {name} ticks {}-{} : {:.1} ms/tick, {} humidités/tick", i - 47, i, win.0 / 48.0, (sim.world.humidity_computed - win.1) / 48);
                win = (0.0, sim.world.humidity_computed);
            }
        }
        per.sort_by(f64::total_cmp);
        let mean = per.iter().sum::<f64>() / per.len() as f64;
        let hum = sim.world.humidity_computed - h0;
        println!("{name:8} seed {seed} : construction {build:.0} ms, foyer {home:?}, tick moyen {mean:.1} ms, médiane {:.1}, max {:.1} ({ticks} ticks) ; humidités calculées pendant les ticks {hum}, {} humains", per[per.len() / 2], per[per.len() - 1], sim.population());
    }
}
