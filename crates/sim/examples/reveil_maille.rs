//! Banc **le réveil d'une maille** (J2-d1, `docs/domaines/monde/chantiers/J2-d.md`) : ce que coûte l'arrivée d'une bande
//! dans la nature en voie B, sur le globe et sur le plan (l'île, témoin).
//!
//! Une bande est posée à midi au centre d'une maille à gibier tirée au hasard ; au premier tick du lendemain,
//! `field_pass` réveille les mailles à portée (`Sim::field_wake`, sans l'immigration des prédateurs). Le réveil est
//! chronométré à la source (feature `profile`) : le compte (rejeu jusqu'à la veille) puis la pose des troupeaux
//! (tirage d'une place sur la terre, tuiles lues au générateur). Ensuite, `jours` jours de vie : le pas des troupeaux
//! éveillés, celui des humains, les chunks générés. La bande est retirée avant le site suivant (ses mailles
//! s'endorment à l'arrivée de la suivante). Une ligne par site et par jour. Lecture seule.
//!
//! Usage : `cargo run --release -p cairn-sim --features profile --example reveil_maille -- [globe|plan] [seed]
//! [sites] [jours] [out.csv]`

use std::io::Write;

use cairn_core::globe::Globe;
use cairn_core::{Pcg32, TICKS_PER_DAY, WorldSeed};
use cairn_sim::fauna::Herd;
use cairn_sim::{Sim, scenario};
use cairn_worldgen::WorldGen;

const BAND: usize = 25;

/// Temps cumulé d'une phase (ms) et nombre de fois où elle a tourné.
fn phase(sim: &Sim, names: &[&str]) -> (f64, u64) {
    names.iter().filter_map(|n| sim.prof.rows.get(n)).fold((0.0, 0), |a, r| (a.0 + r.0 as f64 / 1e6, a.1 + r.1))
}

fn releve(sim: &Sim) -> [f64; 7] {
    let compte = phase(sim, &["j2d reveil compte"]);
    let pose = phase(sim, &["j2d reveil pose"]);
    let herds = phase(sim, &["4d troupeaux"]);
    let humans = phase(sim, &["0 instantanes", "1 deliberation", "2 execution", "2t expeditions", "2b nourrissons", "3 physiologie", "3t echanges"]);
    let ecology = phase(sim, &["5 ecologie"]);
    [compte.1 as f64, compte.0, pose.0, herds.0, humans.0, ecology.0, sim.world.generated as f64]
}

fn main() {
    let mut args = std::env::args().skip(1);
    let globe = args.next().is_none_or(|s| s != "plan");
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let sites: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(20);
    let days: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(3);
    let out = args.next().unwrap_or_else(|| format!("out/reveil_{seed}.csv"));

    let mut sim = if globe {
        Sim::with_worldgen(WorldGen::globe(WorldSeed(seed), Globe::CAIRN), scenario::REFERENCE_CAPACITY)
    } else {
        Sim::new(WorldSeed(seed), scenario::REFERENCE_CAPACITY)
    };
    scenario::start_on_day(&mut sim, 135);
    if globe {
        sim.set_domain_globe();
    } else {
        let home = scenario::reference_home(&mut sim, false, scenario::reference_seed_point());
        sim.set_domain(home);
    }
    sim.allow_fauna_immigration = false;
    sim.fauna_counts_replay = true;
    sim.pack_counts = true;
    sim.pack_count_flight = true;
    sim.count_spread = true;
    sim.pack_coast_turn = true;
    sim.field_wake = true;
    // Le vieillissement du jour 0 au jour 135 se fait avant la première bande.
    for _ in 0..TICKS_PER_DAY {
        sim.step();
    }

    let game: Vec<(i64, i64)> =
        sim.fauna_field.dormant_zones().filter(|(_, d)| d.herds.iter().any(|h| h.population > 0.0)).map(|(&z, _)| z).collect();
    println!("{} seed {seed} : {} mailles à gibier", if globe { "globe" } else { "plan" }, game.len());
    let mut rng = Pcg32::new(seed ^ 0x6a32_6431, 0);
    let mut f = std::io::BufWriter::new(std::fs::File::create(&out).expect("sortie"));
    writeln!(f, "site,zx,zy,day,ms_day,live,herds,humans,woken,ms_count,ms_place,ms_herds,ms_humans,ms_ecology,chunks").unwrap();
    let mut done = 0usize;
    while done < sites {
        let z = game[(rng.next_u32() as usize) % game.len()];
        let c = cairn_sim::field::zone_center(z);
        let at = (c.0.floor() as i64, c.1.floor() as i64);
        if !sim.world.peek_tile(at.0, at.1).is_walkable() {
            continue;
        }
        for _ in 0..TICKS_PER_DAY / 2 {
            sim.step();
        }
        if scenario::drop_band(&mut sim, at, BAND, 0) < BAND {
            sim.agents.clear();
            for _ in 0..TICKS_PER_DAY / 2 {
                sim.step();
            }
            continue;
        }
        for _ in 0..TICKS_PER_DAY / 2 {
            sim.step();
        }
        for day in 0..days {
            let before = releve(&sim);
            let t = std::time::Instant::now();
            for _ in 0..TICKS_PER_DAY {
                sim.step();
            }
            let ms_day = t.elapsed().as_secs_f64() * 1e3;
            let d: Vec<f64> = releve(&sim).iter().zip(before).map(|(a, b)| a - b).collect();
            writeln!(
                f,
                "{done},{},{},{day},{ms_day:.1},{},{},{},{:.0},{:.3},{:.3},{:.1},{:.1},{:.1},{:.0}",
                z.0,
                z.1,
                sim.fauna_field.live_zones().count(),
                sim.fauna.query::<&Herd>().iter().count(),
                sim.agents.len(),
                d[0],
                d[1],
                d[2],
                d[3],
                d[4],
                d[5],
                d[6]
            )
            .unwrap();
            f.flush().unwrap();
        }
        sim.agents.clear();
        done += 1;
    }
    println!("{}", sim.prof.report());
}
