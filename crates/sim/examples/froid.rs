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
//! **Mode ombre** (FRD-o, puis ombres complètes) : le bilan de chaleur `thermal`
//! avance, pour chaque humain (enfants compris), sur ce qu'il vit heure par heure
//! (air, activité, marche, posture, ciel, sol, soleil, abri), sans rien rendre à
//! la simulation. Douze états (n4, 2e passage) : plafond du frisson {0,8 ; 1,5}
//! × frisson gardé en dormant {0,5 ; plein} × rendormissement {sensation ≥ −2 ;
//! ≥ −1 ; noyau ≥ 36 °C}, réveil sous −2, dans un milieu dur (ciel clair, 1 sous
//! la pluie ; sol humide). Qui dort
//! est couché (vue du ciel 0,6, contact 0,175) ; réveillée par le froid, l'ombre est
//! au repos (`Idle`), debout ou accroupie, et se rendort quand sa sensation repasse
//! au-dessus du seuil. S'abriter et la hutte du clan remplacent le ciel par des
//! parois à l'air ; la forêt reste à ciel ouvert.
//! Sorties en plus : `<préfixe>.passages.csv`, `<préfixe>.sensation.csv` (heures
//! par ancienne jauge × sensation de Gagge).

use std::collections::BTreeMap;
use std::io::Write;

use cairn_core::{SimTime, TICKS_PER_DAY, TICKS_PER_YEAR};
use cairn_sim::tech::TechEventKind;
use cairn_sim::social::ClanMembership;
use cairn_sim::structures::StructureKind;
use cairn_sim::thermal::{Exposure, Frame, Surroundings, Thermal, body_area_m2, clear_sky_emissivity_swinbank, clear_sky_solar_w_m2, sky_temp_c};
use cairn_sim::{Activity, AgentId, Behavior, Physiology, Position, Wound, energy, scenario, structures, weather};

/// Les états d'ombre (n4) : plafond du frisson × frisson gardé en dormant ×
/// seuil de sensation qui réveille. Milieu dur pour toutes : ciel clair (1 sous
/// la pluie), sol humide.
const CAPS: [f64; 2] = [0.8, 1.5];
const SLEEP_SHIVER: [f64; 2] = [0.5, 1.0];
/// Réveil quand la sensation passe sous −2.
const WAKE: f64 = -2.0;
/// Se rendormir : la sensation revenue au-dessus d'un seuil, ou le noyau revenu à 36 °C.
#[derive(Clone, Copy)]
enum Resleep {
    Sensation(f64),
    Core(f64),
}
const RESLEEP: [Resleep; 3] = [Resleep::Sensation(-2.0), Resleep::Sensation(-1.0), Resleep::Core(36.0)];
const CLOUD: f64 = 0.0;
const EFFUSIVITY: f64 = 2500.0;
const N: usize = 12;

fn params(k: usize) -> (f64, f64, Resleep) {
    (CAPS[k / 6], SLEEP_SHIVER[(k / 3) % 2], RESLEEP[k % 3])
}

fn label(k: usize) -> String {
    let (cap, ss, r) = params(k);
    let r = match r {
        Resleep::Sensation(t) => format!("s{t}"),
        Resleep::Core(c) => format!("n{c}"),
    };
    format!("{cap}_fd{ss}_{r}")
}

/// Premier passage sous 32 °C : (jour, heure du jour, air, activité, abri, plus longue
/// suite de sommeil jusque-là, suite de sommeil en cours, noyau maximal des 24 h
/// d'avant, heures depuis le dernier noyau ≥ 35 °C, heures de pluie des 24 h d'avant).
type Passage = (u64, u64, f64, Activity, &'static str, u32, u32, f64, u32, u32);

/// Sous ce noyau, Gagge n'a plus de sens : l'ombre est morte, on cesse de la suivre.
const SHADOW_DEATH_C: f64 = 24.0;

/// L'ombre d'un humain : huit corps, leur noyau minimal, leurs heures sous
/// 35 et 32 °C ; et, aux mêmes heures, l'ancien froid (max, heures transies).
#[derive(Default)]
struct Shadow {
    th: [Thermal; N],
    min: [f64; N],
    h35: [u32; N],
    h32: [u32; N],
    first: [Option<Passage>; N],
    dead: [bool; N],
    /// Noyau des 24 dernières heures (anneau) et heures depuis le dernier ≥ 35 °C.
    last24: [[f64; 24]; N],
    since35: [u32; N],
    rain24: [bool; 24],
    /// L'ombre réveillée par le froid alors que l'humain dort, depuis combien d'heures.
    awake: [bool; N],
    awake_run: [u32; N],
    /// Heures éveillées par le froid et jours suivis, par trimestre.
    wake_q: [[u32; 4]; N],
    days_q: [u32; 4],
    old_max: f32,
    old_numb: u32,
    sleep_run: u32,
    sleep_max: u32,
    hours: u32,
    forest_h: u32,
    mass: f64,
    age0: f64,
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
    // Trace d'un humain et d'une ombre, heure par heure : FROID_TRACE="id,ombre,jour_début,jour_fin".
    let trace: Option<(u64, usize, u64, u64)> = std::env::var("FROID_TRACE").ok().and_then(|v| {
        let p: Vec<u64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        (p.len() == 4).then(|| (p[0], p[1] as usize, p[2], p[3]))
    });
    // Heures par (enfant, ombre, dort, trimestre, ancienne jauge, sensation), noyau > 35 °C seulement.
    let mut sensation: BTreeMap<(bool, usize, bool, u8, u8, u8), u64> = BTreeMap::new();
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
            let huts: Vec<(f64, f64, cairn_sim::social::ClanId)> = sim
                .structures
                .iter()
                .filter(|s| s.kind == StructureKind::Hut)
                .map(|s| (s.pos.0, s.pos.1, s.clan))
                .collect();
            let time = SimTime { tick };
            for (_, (id, pos, behavior, demo, phys, membership)) in sim
                .agents
                .query::<(&AgentId, &Position, &Behavior, &cairn_sim::Demographics, &Physiology, &ClanMembership)>()
                .iter()
            {
                let (x, y) = pos.tile();
                let tile = sim.world.tile(x, y);
                let air = sim.climate.instant(&tile, x, y, time);
                let forest = matches!(
                    tile.biome,
                    cairn_worldgen::Biome::TemperateForest | cairn_worldgen::Biome::TropicalForest | cairn_worldgen::Biome::Taiga
                );
                let in_hut = structures::hut_warmth((pos.x, pos.y), membership.0, &huts) > 0.0;
                let roofed = behavior.activity == Activity::Sheltering || in_hut;
                let shelter_kind = if behavior.activity == Activity::Sheltering {
                    "abri"
                } else if in_hut {
                    "hutte"
                } else if forest {
                    "foret"
                } else {
                    "decouvert"
                };
                let sleeping = behavior.activity == Activity::Sleeping;
                let rain = weather::shift_at((pos.x, pos.y), &sim.weather) > 0.0;
                let elevation = sim.climate.sun_elevation_deg(y, time);
                let age = demo.age_years(tick);
                let body = energy::Body::of(age, demo.sex);
                let mass = f64::from(body.mass_kg);
                let area = body_area_m2(mass);
                // kcal/h → W : × 1,163.
                let activity_w_m2 = f64::from(energy::activity_factor(behavior.activity) * body.bmr_day) / 24.0 * 1.163 / area;
                let walk_ms = if behavior.activity == Activity::Walking { 4.0 / 3.6 } else { 0.0 };
                let sh = shadows.entry(id.0).or_insert_with(|| Shadow { min: [f64::MAX; N], last24: [[36.8; 24]; N], age0: age, ..Shadow::default() });
                sh.mass = mass;
                sh.hours += 1;
                sh.forest_h += u32::from(forest && !roofed);
                sh.old_max = sh.old_max.max(phys.cold);
                sh.old_numb += u32::from(phys.cold >= 1.0);
                if sleeping {
                    sh.sleep_run += 1;
                    sh.sleep_max = sh.sleep_max.max(sh.sleep_run);
                } else {
                    sh.sleep_run = 0;
                }
                let child = sh.age0 < 12.0;
                let slot = (tick % 24) as usize;
                sh.rain24[slot] = rain;
                let season = ((tick / TICKS_PER_DAY) % 360 / 90) as u8;
                if tick % TICKS_PER_DAY == 0 {
                    sh.days_q[season as usize] += 1;
                }
                let idle_w_m2 = f64::from(energy::activity_factor(Activity::Idle) * body.bmr_day) / 24.0 * 1.163 / area;
                let old_bin = if phys.cold < INSIGHT_MAX_COLD { 0u8 } else if phys.cold < 1.0 { 1 } else { 2 };
                for k in 0..N {
                    if sh.dead[k] {
                        continue;
                    }
                    let (cap, sleep_shiver, resleep) = params(k);
                    let cloud = if rain { 1.0 } else { CLOUD };
                    let lying = sleeping && !sh.awake[k];
                    let mut around = Surroundings {
                        sky_view: if lying { 0.6 } else { 0.5 },
                        sky_c: sky_temp_c(air, clear_sky_emissivity_swinbank(air), cloud),
                        contact: if lying { 0.175 } else { 0.0 },
                        ground_effusivity: EFFUSIVITY,
                        solar_w_m2: clear_sky_solar_w_m2(elevation, 0.7, 0.2) * (1.0 - cloud),
                        ..Surroundings::air(air)
                    };
                    if roofed {
                        around = around.sheltered(air);
                        around.solar_w_m2 = 0.0;
                    }
                    let (act_w, scale) = if lying {
                        (activity_w_m2, sleep_shiver)
                    } else if sleeping {
                        (idle_w_m2, 1.0)
                    } else {
                        (activity_w_m2, 1.0)
                    };
                    let e = Exposure { air_c: air, wind_ms: 0.1, walk_ms, activity_w_m2: act_w, extra_insulation: 0.0, radiant_w_m2: 0.0, around, shiver_scale: scale };
                    sh.th[k].hour(&e, Frame { mass_kg: mass, area_m2: area }, cap);
                    let core = sh.th[k].core;
                    let before24 = sh.last24[k].iter().copied().fold(f64::MIN, f64::max);
                    sh.last24[k][slot] = core;
                    sh.since35[k] = if core >= 35.0 { 0 } else { sh.since35[k] + 1 };
                    sh.dead[k] = core < SHADOW_DEATH_C;
                    sh.min[k] = sh.min[k].min(core);
                    sh.h35[k] += u32::from(core < 35.0);
                    sh.h32[k] += u32::from(core < 32.0);
                    if core < 32.0 && sh.first[k].is_none() {
                        let day = (tick / TICKS_PER_DAY).saturating_sub(start_day);
                        let rain24 = sh.rain24.iter().filter(|&&r| r).count() as u32;
                        let act = if sleeping && sh.awake[k] { Activity::Idle } else { behavior.activity };
                        sh.first[k] = Some((day, tick % TICKS_PER_DAY, air, act, shelter_kind, sh.sleep_max, sh.sleep_run, before24, sh.since35[k], rain24));
                    }
                    let tsens = sh.th[k].sensation(&e);
                    if let Some((tid, tk, d0, d1)) = trace {
                        let day = (tick / TICKS_PER_DAY).saturating_sub(start_day);
                        if tid == id.0 && tk == k && (d0..=d1).contains(&day) {
                            println!(
                                "TRACE j{day} h{} {:?} {shelter_kind} air {air:.1} ciel {:.1} soleil {:.0} act {act_w:.0} couché {lying} éveil-ombre {} noyau {core:.2} peau {:.1} TSENS {tsens:.2} sol_s {:.0}",
                                tick % TICKS_PER_DAY, behavior.activity, e.around.sky_c, e.around.solar_w_m2, sh.awake[k], sh.th[k].skin, sh.th[k].lying_s
                            );
                        }
                    }
                    // Le réveil par le froid : décidé sur la sensation de l'heure, vaut pour la suivante.
                    if sleeping {
                        if sh.awake[k] {
                            sh.wake_q[k][season as usize] += 1;
                            sh.awake_run[k] += 1;
                            let warm = match resleep {
                                Resleep::Sensation(t) => tsens >= t,
                                Resleep::Core(c) => core >= c,
                            };
                            if warm {
                                sh.awake[k] = false;
                            }
                        } else if tsens < WAKE {
                            sh.awake[k] = true;
                            sh.awake_run[k] = 0;
                        }
                    } else {
                        sh.awake[k] = false;
                    }
                    let t_bin = if tsens >= -1.0 { 0u8 } else if tsens >= -2.0 { 1 } else if tsens >= -3.0 { 2 } else { 3 };
                    if core > 35.0 {
                        *sensation.entry((child, k, sleeping, season, old_bin, t_bin)).or_insert(0u64) += 1;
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
    let cols: Vec<String> = (0..N).flat_map(|k| ["min", "h35", "h32"].map(|c| format!("{c}_{}", label(k)))).collect();
    let wcols: Vec<String> = (0..N).flat_map(|k| (0..4).map(move |q| format!("eveil_T{q}_{}", label(k)))).collect();
    writeln!(ombre, "id,age0,enfant,masse,heures,foret_h,ancien_froid_max,ancien_transis_h,jours_T0,jours_T1,jours_T2,jours_T3,{},{}", cols.join(","), wcols.join(",")).unwrap();
    for (id, sh) in &shadows {
        let vals: Vec<String> = (0..N).map(|k| format!("{:.2},{},{}", sh.min[k], sh.h35[k], sh.h32[k])).collect();
        let wake: Vec<String> = (0..N).flat_map(|k| sh.wake_q[k].iter().map(|v| v.to_string()).collect::<Vec<_>>()).collect();
        let d = sh.days_q;
        writeln!(ombre, "{id},{:.1},{},{:.1},{},{},{:.2},{},{},{},{},{},{},{}", sh.age0, u8::from(sh.age0 < 12.0), sh.mass, sh.hours, sh.forest_h, sh.old_max, sh.old_numb, d[0], d[1], d[2], d[3], vals.join(","), wake.join(",")).unwrap();
    }
    let mut first = std::fs::File::create(format!("{prefix}.passages.csv")).expect("passages");
    writeln!(first, "id,enfant,ombre,jour,heure,air,activite,abri,sommeil_max_avant,sommeil_en_cours,noyau_max_24h,heures_depuis_35,pluie_24h").unwrap();
    for (id, sh) in &shadows {
        for (k, f) in sh.first.iter().enumerate() {
            if let Some((d, h, air, act, kind, smax, srun, max24, since35, rain24)) = f {
                writeln!(first, "{id},{},{},{d},{h},{air:.1},{act:?},{kind},{smax},{srun},{max24:.2},{since35},{rain24}", u8::from(sh.age0 < 12.0), label(k)).unwrap();
            }
        }
    }
    let mut sens = std::fs::File::create(format!("{prefix}.sensation.csv")).expect("sensation");
    writeln!(sens, "enfant,ombre,dort,trimestre,ancienne_jauge,tsens,heures").unwrap();
    const OLD: [&str; 3] = ["sous_porte", "porte_a_1", "transi"];
    const TS: [&str; 4] = ["ge_m1", "m1_m2", "m2_m3", "lt_m3"];
    for ((child, k, sleeping, season, ob, tb), h) in &sensation {
        writeln!(sens, "{},{},{},{season},{},{},{h}", u8::from(*child), label(*k), u8::from(*sleeping), OLD[*ob as usize], TS[*tb as usize]).unwrap();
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
