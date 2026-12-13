//! Les foyers de la scène de référence (HUM-1, débat point 6) : pour chaque seed et chaque scène, le foyer que choisit
//! `scenario::reference_home`, son biome, son humidité et sa température moyenne, et le temps de la recherche. Sert à
//! dire si un changement du générateur déplace les scènes des bancs (une acceptation qui compare deux codes compare
//! alors deux lieux).
//!
//! `cargo run --release -p cairn-sim --example sites -- [seeds]`

use cairn_sim::{scenario, Sim};

fn main() {
    let seeds: Vec<u64> = std::env::args()
        .nth(1)
        .map(|s| s.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|| vec![42, 7, 1337, 2024]);
    println!("scene\tseed\tfoyer\tbiome\thumidite\ttemp_moy\tsecondes");
    for cold in [false, true] {
        for &seed in &seeds {
            let mut sim = Sim::new(cairn_core::WorldSeed(seed), scenario::REFERENCE_CAPACITY);
            let t = std::time::Instant::now();
            let home = scenario::reference_home(&mut sim, cold, scenario::reference_seed_point());
            let s = t.elapsed().as_secs_f64();
            let wg = sim.world.worldgen();
            let e = wg.elevation(home.0, home.1);
            println!(
                "{}\t{seed}\t{home:?}\t{}\t{:.3}\t{:.1}\t{s:.1}",
                if cold { "froid" } else { "tempéré" },
                wg.biome(home.0, home.1).name(),
                wg.humidity(home.0, home.1),
                wg.mean_temperature(home.0, home.1, e)
            );
        }
    }
}
