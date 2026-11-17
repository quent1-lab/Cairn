//! FRD-0 — observation du froid humain, sans rien changer à la simulation.
//!
//! Par jour : population, part des heures-adultes sous la porte de l'idée
//! (`froid < INSIGHT_MAX_COLD`), part transie (`froid ≥ 1`), part à l'abri,
//! pression de froid moyenne des clans, ressenti minimal de l'air au foyer,
//! feu connu. À chaque mort : cause, âge, l'état de l'heure d'avant (froid,
//! faim, soif, santé, plaie) et l'usure cumulée par cause (`worn`).
//!
//! `cargo run --release -p cairn-sim --example froid -- [seed] [tempere|froid] [jour] [années] [anomalie] [feu 0|1] [préfixe]`
//!
//! Sorties : `<préfixe>.jours.csv`, `<préfixe>.morts.csv`, `<préfixe>.techs.csv`.

use std::collections::BTreeMap;
use std::io::Write;

use cairn_core::{SimTime, TICKS_PER_DAY, TICKS_PER_YEAR};
use cairn_sim::tech::TechEventKind;
use cairn_sim::{Activity, AgentId, Behavior, Physiology, Wound, scenario};

/// La porte de l'idée sur le froid (`tech.rs`, `INSIGHT_MAX_COLD`, privée) :
/// recopiée ici pour l'observer, à garder égale.
const INSIGHT_MAX_COLD: f32 = 0.4;

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let cold = args.next().is_some_and(|s| s == "froid");
    let start_day: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(135);
    let years: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let anomaly: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let grant_fire = args.next().is_some_and(|s| s == "1");
    let scene = if cold { "froid" } else { "tempere" };
    let prefix = args.next().unwrap_or_else(|| format!("out/frd/{scene}_{seed}"));

    let (mut sim, home, placed) = scenario::reference(seed, cold, start_day);
    sim.climate = sim.climate.with_anomaly_scale(anomaly);
    if grant_fire {
        scenario::grant_techs(&mut sim, &["fire_mastery"]);
    }
    let fire = sim.tech_tree.id_of("fire_mastery").expect("le feu est dans l'arbre");
    let home_tile = sim.world.tile(home.0, home.1);
    println!(
        "# FRD-0 {scene} {seed} · départ j{start_day} · {years} an(s) · anomalie ×{anomaly} · feu donné {grant_fire} · {placed} humains · T foyer {:.1} °C",
        home_tile.temperature
    );

    let mut days = std::fs::File::create(format!("{prefix}.jours.csv")).expect("jours");
    writeln!(days, "jour,pop,adultes_h,sous_porte_h,transis_h,abri_h,pression_froid_moy,clans,air_min_foyer,feu_connu").unwrap();
    let mut deaths = std::fs::File::create(format!("{prefix}.morts.csv")).expect("morts");
    writeln!(deaths, "jour,age,cause,froid,faim,soif,sante,plaie,activite,usure_soif,usure_faim,usure_froid,usure_maladie").unwrap();

    // L'état de l'heure d'avant, par humain : (froid, faim, soif, santé, plaie, activité, usure).
    let mut prev: BTreeMap<u64, (f32, f32, f32, f32, f32, Activity, [f32; 4])> = BTreeMap::new();
    let mut born: BTreeMap<u64, i64> = BTreeMap::new();
    let mut seen_deaths = 0usize;
    let mut seen_births = 0usize;
    for (_, (id, d)) in sim.agents.query::<(&AgentId, &cairn_sim::Demographics)>().iter() {
        born.insert(id.0, d.born_tick);
    }
    let total = years * 360;
    for day in 1..=total {
        let (mut adult_h, mut gate_h, mut numb_h, mut shelter_h) = (0u64, 0u64, 0u64, 0u64);
        let mut air_min = f64::MAX;
        for _ in 0..TICKS_PER_DAY {
            sim.step();
            let tick = sim.time.tick;
            air_min = air_min.min(sim.climate.instant(&home_tile, home.0, home.1, SimTime { tick }));
            for d in &sim.deaths[seen_deaths..] {
                let age = born.get(&d.agent.0).map_or(f64::NAN, |&b| (d.tick as i64 - b) as f64 / TICKS_PER_YEAR as f64);
                if let Some((c, h, t, s, w, a, worn)) = prev.get(&d.agent.0) {
                    writeln!(
                        deaths,
                        "{day},{age:.1},{:?},{c:.2},{h:.2},{t:.2},{s:.3},{w:.2},{a:?},{:.3},{:.3},{:.3},{:.3}",
                        d.cause, worn[0], worn[1], worn[2], worn[3]
                    )
                    .unwrap();
                }
            }
            seen_deaths = sim.deaths.len();
            for b in &sim.births[seen_births..] {
                born.insert(b.child.0, b.tick as i64);
            }
            seen_births = sim.births.len();
            prev.clear();
            for (_, (id, phys, behavior, demo, wound)) in sim
                .agents
                .query::<(&AgentId, &Physiology, &Behavior, &cairn_sim::Demographics, &Wound)>()
                .iter()
            {
                prev.insert(id.0, (phys.cold, phys.hunger, phys.thirst, phys.health, wound.0, behavior.activity, phys.worn));
                if demo.is_adult(tick) {
                    adult_h += 1;
                    gate_h += u64::from(phys.cold < INSIGHT_MAX_COLD);
                    numb_h += u64::from(phys.cold >= 1.0);
                    shelter_h += u64::from(behavior.activity == Activity::Sheltering);
                }
            }
        }
        let pop = sim.agents.query::<&AgentId>().iter().count();
        let clans: Vec<f32> = sim.clan_pressure.values().map(|p| p.cold).collect();
        let pressure = if clans.is_empty() { f32::NAN } else { clans.iter().sum::<f32>() / clans.len() as f32 };
        writeln!(
            days,
            "{day},{pop},{adult_h},{gate_h},{numb_h},{shelter_h},{pressure:.3},{},{air_min:.1},{}",
            clans.len(),
            u8::from(sim.known_techs.contains(&fire))
        )
        .unwrap();
        if pop == 0 {
            println!("# éteinte au jour {day}");
            break;
        }
    }
    let mut techs = std::fs::File::create(format!("{prefix}.techs.csv")).expect("techs");
    writeln!(techs, "jour,evenement,tech").unwrap();
    for e in &sim.tech_events {
        let kind = match e.kind {
            TechEventKind::Discovered => "decouverte",
            TechEventKind::Forgotten => "oubli",
        };
        let start = start_day * TICKS_PER_DAY;
        writeln!(techs, "{},{kind},{}", e.tick.saturating_sub(start) / TICKS_PER_DAY, sim.tech_tree.get(e.tech).name).unwrap();
    }
    println!("# fini : pop {}", sim.agents.query::<&AgentId>().iter().count());
}
