//! P11 M2 — le coût d'un pas ventilé par modèle (`docs/domaines/performance/chantiers/COUT.md`).
//!
//! Scène de référence (`scenario::reference`), avec un nombre d'humains donné ; après une mise en
//! route, le profil par phase (feature `profile`) est relevé sur une fenêtre, regroupé par modèle
//! (humains, faune, flore-sol-climat, feu, reste) et ramené par humain-heure, bête-heure, km²-heure.
//!
//! P12 M2b : les humains se répartissent entre plusieurs foyers (6ᵉ argument), posés en grille à 20 km
//! les uns des autres autour du point de référence ; le 7ᵉ argument donne le jour de départ (135 : été ;
//! 285 : la mesure tombe en hiver).
//!
//! `cargo run --release -p cairn-sim --features profile --example cout -- [seed] [tempere|froid] [humains] [jours de mise en route] [jours mesurés] [foyers] [jour de départ]`

use cairn_core::Portable;

use cairn_core::TICKS_PER_DAY;
use cairn_sim::fauna::{Herd, Pack};
use cairn_sim::{AgentId, scenario};

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let cold = args.next().is_some_and(|s| s == "froid");
    let humans: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(40);
    let warm_days: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(30);
    let days: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60);
    let homes_n: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(1).max(1);
    let start_day: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(135);

    let mut sim = cairn_sim::Sim::new(cairn_core::WorldSeed(seed), scenario::REFERENCE_CAPACITY);
    scenario::start_on_day(&mut sim, start_day);
    // Foyers en grille, à 20 km les uns des autres ; les humains s'y répartissent à parts égales.
    let side = (homes_n as f64).sqrt().ceil() as usize;
    let spacing = cairn_core::km_to_tiles(20.0) as i64;
    let origin = scenario::reference_seed_point();
    let mut placed = 0;
    let mut homes = Vec::new();
    for k in 0..homes_n {
        let around = (origin.0 + (k % side) as i64 * spacing, origin.1 + (k / side) as i64 * spacing);
        let home = scenario::reference_home(&mut sim, cold, around);
        let share = humans / homes_n + usize::from(k < humans % homes_n);
        placed += scenario::populate(&mut sim, home, share, 2);
        homes.push(home);
    }
    for _ in 0..warm_days * TICKS_PER_DAY {
        sim.step();
    }
    #[cfg(feature = "profile")]
    {
        sim.prof = Default::default();
    }
    #[cfg(feature = "math-compte")]
    cairn_core::math::compte::remettre();
    let (mut wall_ns, mut human_h, mut beast_h, mut herd_h, mut chunk_h) = (0u128, 0f64, 0f64, 0f64, 0f64);
    let ticks = days * TICKS_PER_DAY;
    for _ in 0..ticks {
        let t0 = std::time::Instant::now();
        sim.step();
        wall_ns += t0.elapsed().as_nanos();
        human_h += sim.agents.query::<&AgentId>().iter().count() as f64;
        let mut herds = 0.0;
        for (_, h) in sim.fauna.query::<&Herd>().iter() {
            beast_h += f64::from(h.population);
            herds += 1.0;
        }
        for (_, p) in sim.fauna.query::<&Pack>().iter() {
            beast_h += f64::from(p.population);
        }
        herd_h += herds;
        chunk_h += sim.world.loaded() as f64;
    }
    let n = ticks as f64;
    // DET-2 : appels aux fonctions transcendantes par pas, par fonction et par lieu d'appel.
    #[cfg(feature = "math-compte")]
    {
        let releve = cairn_core::math::compte::releve();
        let total: u64 = releve.iter().map(|e| e.3).sum();
        println!("appels transcendants par pas : {:.0}", total as f64 / n);
        println!("fonction,lieu,appels_par_pas");
        for (f, fichier, ligne, k) in releve.iter().take(40) {
            println!("{f},{fichier}:{ligne},{:.0}", *k as f64 / n);
        }
    }
    let km2_per_chunk = (64.0 * cairn_core::scale::TILE_METERS / 1000.0).powi_p(2);
    println!(
        "# P11 M2 · seed {seed} · {} · jour {start_day} · foyers {homes_n} {homes:?} · humains posés {placed} · mise en route {warm_days} j · mesure {days} j · moyennes : humains {:.1}, bêtes {:.0} ({:.1} troupeaux), chunks {:.0} ({:.0} km²)",
        if cold { "froid" } else { "tempéré" },
        human_h / n,
        beast_h / n,
        herd_h / n,
        chunk_h / n,
        chunk_h / n * km2_per_chunk
    );
    println!("ms par pas (horloge) : {:.1}", wall_ns as f64 / n / 1e6);
    #[cfg(feature = "profile")]
    {
        let model = |name: &str| -> &'static str {
            match name {
                "1 deliberation" | "2 execution" | "2b nourrissons" | "2t expeditions" | "3 physiologie" | "3t echanges"
                | "d demographie" | "d social" | "d structures" | "d pression" | "d insight" | "d oubli" | "d foi"
                | "d commerce" | "0 instantanes" => "humains",
                "4a meutes" | "4b prises" | "4c menaces" | "4d troupeaux" | "4b immigration" => "faune",
                "5 ecologie" | "d meteo" => "flore-sol-climat",
                "d feu" => "feu",
                _ => "reste",
            }
        };
        let mut by: std::collections::BTreeMap<&str, f64> = std::collections::BTreeMap::new();
        let mut timed = 0.0;
        println!("phase,ms_par_pas,modele");
        for (name, (nanos, _)) in &sim.prof.rows {
            let ms = *nanos as f64 / n / 1e6;
            timed += ms;
            *by.entry(model(name)).or_insert(0.0) += ms;
            println!("{name},{ms:.3},{}", model(name));
        }
        *by.entry("reste").or_insert(0.0) += wall_ns as f64 / n / 1e6 - timed;
        let per = |m: &str| by.get(m).copied().unwrap_or(0.0);
        println!(
            "modele,ms_par_pas ; humains {:.2} · faune {:.2} · flore-sol-climat {:.2} · feu {:.3} · reste {:.2}",
            per("humains"), per("faune"), per("flore-sol-climat"), per("feu"), per("reste")
        );
        println!(
            "unitaire : {:.1} µs par humain-heure · {:.2} µs par bête-heure ({:.0} µs par troupeau-heure) · {:.2} µs par km²-heure chargé",
            per("humains") * 1000.0 / (human_h / n),
            per("faune") * 1000.0 / (beast_h / n),
            per("faune") * 1000.0 / (herd_h / n).max(1e-9),
            per("flore-sol-climat") * 1000.0 / (chunk_h / n * km2_per_chunk)
        );
    }
}
