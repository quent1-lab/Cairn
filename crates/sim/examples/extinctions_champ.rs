//! AGR — les extinctions dans le domaine de la nature agrégée, sans humains.
//!
//! Le domaine fini de la scène de référence (même foyer, mêmes 10 000 mailles) rejoué jour par
//! jour depuis sa création au soir du jour 0, sans aucun humain : chaque jour, le nombre de
//! troupeaux dormants, le plus petit effectif d'un troupeau, et les couples (maille, espèce)
//! présents au jour 0 qui ont disparu. Un compteur indépendant de la colonne `domaine` du témoin
//! T0 : s'il n'y a aucune extinction, la colonne n'a rien à voir ; s'il y en a et que la colonne
//! ne bouge pas entre deux codes qui les traitent différemment, elle est aveugle.
//!
//! `cargo run --release -p cairn-sim --example extinctions_champ -- [seed] [tempere|froid] [jours]`

use cairn_sim::{Sim, scenario};
use std::collections::BTreeSet;

fn present(sim: &Sim) -> (BTreeSet<((i64, i64), String)>, f32) {
    let mut set = BTreeSet::new();
    let mut min = f32::INFINITY;
    for (z, d) in sim.fauna_field.dormant_zones() {
        for h in &d.herds {
            set.insert((*z, format!("{:?}", h.species)));
            min = min.min(h.population);
        }
    }
    (set, min)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let cold = args.next().is_some_and(|s| s == "froid");
    let days: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(225);

    let mut sim = Sim::new(cairn_core::WorldSeed(seed), scenario::REFERENCE_CAPACITY);
    let home = scenario::reference_home(&mut sim, cold, scenario::reference_seed_point());
    sim.set_domain(home);
    let (start, min0) = present(&sim);
    println!("jour,troupeaux,disparus,effectif_min");
    println!("0,{},0,{min0}", start.len());
    let s = sim.world.seed();
    for day in 1..=days {
        sim.fauna_field.replay_domain(sim.world.worldgen(), &sim.climate, &mut sim.rangeland, s, day);
        let (now, min) = present(&sim);
        let gone = start.difference(&now).count();
        if day % 15 == 0 || day == days || gone > 0 && day < 15 {
            println!("{day},{},{gone},{min}", now.len());
        }
    }
}
