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
//! Sorties : `<préfixe>.jours.csv`, `<préfixe>.morts.csv`, `<préfixe>.techs.csv`,
//! `<préfixe>.ombre.csv`.
//!
//! **Mode ombre** (FRD-o) : le bilan de chaleur `thermal` avance, pour chaque
//! adulte, sur ce qu'il vit heure par heure (air, activité, marche, abri,
//! vent), sans rien rendre à la simulation. Quatre états : plafond du frisson
//! {0,8 ; 1,5} × RMR, vent {calme ; 3 m/s dehors les jours non calmes} ;
//! l'abri (s'abriter, forêt, hutte du clan) ramène le vent à l'air calme.

use std::collections::BTreeMap;
use std::io::Write;

use cairn_core::{SimTime, TICKS_PER_DAY, TICKS_PER_YEAR};
use cairn_sim::tech::TechEventKind;
use cairn_sim::social::ClanMembership;
use cairn_sim::structures::StructureKind;
use cairn_sim::thermal::{Exposure, Frame, Surroundings, Thermal};
use cairn_sim::{Activity, AgentId, Behavior, Physiology, Position, Wound, energy, scenario, structures, weather};

/// Les états d'ombre : (plafond du frisson × RMR, vent dehors en m/s).
const SHADOWS: [(f64, f64); 4] = [(0.8, 0.1), (0.8, 3.0), (1.5, 0.1), (1.5, 3.0)];

/// L'ombre d'un adulte : quatre corps, leur noyau minimal, leurs heures sous
/// 35 et 32 °C ; et, aux mêmes heures, l'ancien froid (max, heures transies).
#[derive(Default)]
struct Shadow {
    th: [Thermal; 4],
    min: [f64; 4],
    h35: [u32; 4],
    h32: [u32; 4],
    old_max: f32,
    old_numb: u32,
    /// Premier passage sous 32 °C : (jour, heure du jour, air, activité, abri, plus longue
    /// suite de sommeil jusque-là, suite de sommeil en cours).
    first: [Option<(u64, u64, f64, Activity, &'static str, u32, u32)>; 4],
    sleep_run: u32,
    sleep_max: u32,
    hours: u32,
    mass: f64,
    age: f64,
}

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
    let mut shadows: BTreeMap<u64, Shadow> = BTreeMap::new();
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
            // — Mode ombre —
            let abs_day = tick / TICKS_PER_DAY;
            let calm_day = weather::wind_offset(sim.world.seed(), abs_day).1;
            let huts: Vec<(f64, f64, cairn_sim::social::ClanId)> = sim
                .structures
                .iter()
                .filter(|s| s.kind == StructureKind::Hut)
                .map(|s| (s.pos.0, s.pos.1, s.clan))
                .collect();
            for (_, (id, pos, behavior, demo, phys, membership)) in sim
                .agents
                .query::<(&AgentId, &Position, &Behavior, &cairn_sim::Demographics, &Physiology, &ClanMembership)>()
                .iter()
            {
                if !demo.is_adult(tick) {
                    continue;
                }
                let (x, y) = pos.tile();
                let tile = sim.world.tile(x, y);
                let air = sim.climate.instant(&tile, x, y, SimTime { tick });
                let forest = matches!(
                    tile.biome,
                    cairn_worldgen::Biome::TemperateForest | cairn_worldgen::Biome::TropicalForest | cairn_worldgen::Biome::Taiga
                );
                let in_hut = structures::hut_warmth((pos.x, pos.y), membership.0, &huts) > 0.0;
                let shelter_kind = if behavior.activity == Activity::Sheltering {
                    "abri"
                } else if in_hut {
                    "hutte"
                } else if forest {
                    "foret"
                } else {
                    "decouvert"
                };
                let sheltered = shelter_kind != "decouvert";
                let age = demo.age_years(tick);
                let body = energy::Body::of(age, demo.sex);
                let mass = f64::from(body.mass_kg);
                let area = 1.8 * (mass / 70.0).powf(2.0 / 3.0);
                // kcal/h → W : × 1,163.
                let activity_w_m2 = f64::from(energy::activity_factor(behavior.activity) * body.bmr_day) / 24.0 * 1.163 / area;
                let walk_ms = if behavior.activity == Activity::Walking { 4.0 / 3.6 } else { 0.0 };
                let sh = shadows.entry(id.0).or_insert_with(|| Shadow { min: [f64::MAX; 4], ..Shadow::default() });
                sh.mass = mass;
                sh.age = age;
                sh.hours += 1;
                sh.old_max = sh.old_max.max(phys.cold);
                sh.old_numb += u32::from(phys.cold >= 1.0);
                if behavior.activity == Activity::Sleeping {
                    sh.sleep_run += 1;
                    sh.sleep_max = sh.sleep_max.max(sh.sleep_run);
                } else {
                    sh.sleep_run = 0;
                }
                for (k, &(cap, wind)) in SHADOWS.iter().enumerate() {
                    let wind_ms = if sheltered || calm_day { 0.1 } else { wind };
                    let e = Exposure { air_c: air, wind_ms, walk_ms, activity_w_m2, extra_insulation: 0.0, radiant_w_m2: 0.0, around: Surroundings::air(air) };
                    sh.th[k].hour(&e, Frame { mass_kg: mass, area_m2: area }, cap);
                    let core = sh.th[k].core;
                    sh.min[k] = sh.min[k].min(core);
                    sh.h35[k] += u32::from(core < 35.0);
                    sh.h32[k] += u32::from(core < 32.0);
                    if core < 32.0 && sh.first[k].is_none() {
                        let day = (tick / TICKS_PER_DAY).saturating_sub(start_day);
                        sh.first[k] = Some((day, tick % TICKS_PER_DAY, air, behavior.activity, shelter_kind, sh.sleep_max, sh.sleep_run));
                    }
                }
            }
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
    let mut ombre = std::fs::File::create(format!("{prefix}.ombre.csv")).expect("ombre");
    writeln!(ombre, "id,age,masse,heures,ancien_froid_max,ancien_transis_h,min_08_calme,min_08_vent,min_15_calme,min_15_vent,h35_08_calme,h35_08_vent,h35_15_calme,h35_15_vent,h32_08_calme,h32_08_vent,h32_15_calme,h32_15_vent").unwrap();
    let mut first = std::fs::File::create(format!("{prefix}.passages.csv")).expect("passages");
    writeln!(first, "id,ombre,jour,heure,air,activite,abri,sommeil_max_avant,sommeil_en_cours").unwrap();
    for (id, sh) in &shadows {
        for (k, f) in sh.first.iter().enumerate() {
            if let Some((d, h, air, act, kind, smax, srun)) = f {
                let (cap, wind) = SHADOWS[k];
                writeln!(first, "{id},{cap}_{wind},{d},{h},{air:.1},{act:?},{kind},{smax},{srun}").unwrap();
            }
        }
    }
    for (id, sh) in &shadows {
        let f = |a: &[f64; 4]| a.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(",");
        let g = |a: &[u32; 4]| a.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",");
        writeln!(ombre, "{id},{:.1},{:.1},{},{:.2},{},{},{},{}", sh.age, sh.mass, sh.hours, sh.old_max, sh.old_numb, f(&sh.min), g(&sh.h35), g(&sh.h32)).unwrap();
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
