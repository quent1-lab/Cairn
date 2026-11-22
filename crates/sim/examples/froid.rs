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
//! **Mode ombre** (modèle à couches `layers`, conduites nocturnes) : pour chaque humain
//! (enfants compris), six corps à couches avancent sur ce qu'il vit heure par heure
//! (air, activité, marche, posture, ciel, sol, soleil, abri), sans rien rendre à la
//! simulation : plafond du frisson {0,8 ; 1,5} × conduite en dormant {abri ; abri +
//! serrés 0,15 ; abri + serrés 0,30}, milieu doux (nébulosité 0,51, sol sec), 1 sous
//! la pluie. Contrefactuel : l'ombre s'abrite (et se serre) chaque fois que l'humain
//! dort. Air calme. Grandeur : la rectale. Sortie en plus : `<préfixe>.passages.csv`.
//! Trace : `FROID_TRACE="id,ombre,jour_début,jour_fin"`.

use std::collections::BTreeMap;
use std::io::Write;

use cairn_core::{SimTime, TICKS_PER_DAY, TICKS_PER_YEAR};
use cairn_sim::tech::TechEventKind;
use cairn_sim::social::ClanMembership;
use cairn_sim::structures::StructureKind;
use cairn_sim::circadian::{Skeldon, outdoor_lux};
use cairn_sim::layers::Layers;
use cairn_sim::thermal::{Exposure, Frame, Surroundings, body_area_m2, clear_sky_emissivity_swinbank, clear_sky_solar_w_m2, sky_temp_c};
use cairn_sim::{Activity, AgentId, Behavior, Physiology, Position, Wound, energy, scenario, structures, weather};

/// Les états d'ombre (conduites nocturnes, plafond de ce qu'elles peuvent) : plafond
/// du frisson × conduite en dormant {abri ; abri + serrés 0,15 ; abri + serrés 0,30},
/// milieu doux (nébulosité 0,51, 1 sous la pluie ; sol sec). Contrefactuel : l'ombre
/// fait la conduite chaque fois que l'humain dort.
const CAPS: [f64; 2] = [0.8, 1.5];
const HUDDLE: [f64; 3] = [0.0, 0.15, 0.30];
const CLOUD: f64 = 0.51;
const EFFUSIVITY: f64 = 600.0;
const N: usize = 6;

fn params(k: usize) -> (f64, f64) {
    (CAPS[k / 3], HUDDLE[k % 3])
}

fn label(k: usize) -> String {
    let (cap, h) = params(k);
    format!("{cap}_abri_serres{h}")
}

/// Premier passage de la rectale sous 32 °C : (jour, heure du jour, air, activité,
/// abri, plus longue suite de sommeil jusque-là, suite de sommeil en cours,
/// rectale maximale des 24 h d'avant, heures depuis la dernière rectale ≥ 35 °C).
type Passage = (u64, u64, f64, Activity, &'static str, u32, u32, f64, u32);

/// Sous cette rectale, l'ombre est morte : on cesse de la suivre.
const SHADOW_DEATH_C: f64 = 24.0;

/// L'ombre d'un humain : quatre corps à couches, leur rectale minimale, leurs
/// heures sous 35 et 32 °C ; et, aux mêmes heures, l'ancien froid.
struct Shadow {
    th: Vec<Layers>,
    min: [f64; N],
    h35: [u32; N],
    h32: [u32; N],
    first: [Option<Passage>; N],
    dead: [bool; N],
    last24: [[f64; 24]; N],
    since35: [u32; N],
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
    let home_biome = sim.world.peek_tile(home.0, home.1).biome;
    // SOM-2 : part de lumière sous les arbres et sous un toit (FROID_OMBRE_LUMIERE, défaut 0,03).
    if let Some(v) = std::env::var("FROID_OMBRE_LUMIERE").ok().and_then(|v| v.parse().ok()) {
        sim.shade_light = v;
    }
    sim.climate = sim.climate.with_anomaly_scale(anomaly);
    // FB-2 : le foyer et la conduite au feu, FROID_FB2="flux:saturation" (saturation 0 : foyer sans conduite).
    let fb2: Option<(f64, f64)> = std::env::var("FROID_FB2").ok().and_then(|v| {
        let (w, s) = v.split_once(':')?;
        Some((w.parse().ok()?, s.parse().ok()?))
    });
    if let Some((w, sat)) = fb2 {
        sim.hearth_w_m2 = Some(w);
        sim.fire_conduct = (sat > 0.0).then_some(sat);
    }
    // FB-2 : par trimestre, heures-adultes, heures à sensation saturée, heures en tâche « au feu ».
    let mut fb2_h: BTreeMap<u8, [u64; 3]> = BTreeMap::new();
    if grant_fire {
        scenario::grant_techs(&mut sim, &["fire_mastery"]);
    }
    // SOM-1 : l'ombre thermique de la simulation, FROID_OMBRE_SIM="plafond,secours 0|1,lectures 0|1".
    let sim_shadow: Option<(f64, bool, bool)> = std::env::var("FROID_OMBRE_SIM").ok().and_then(|v| {
        let p: Vec<&str> = v.split(',').collect();
        (p.len() == 3).then(|| (p[0].parse().unwrap_or(1.5), p[1] == "1", p[2] == "1"))
    });
    if let Some((cap, rescue, readings)) = sim_shadow {
        sim.heat_shadows.push(cairn_sim::heat_shadow::HeatShadow::new(cairn_sim::heat_shadow::ShadowConfig {
            shiver_cap: cap,
            rescue_at_dusk: rescue,
            night_readings: readings,
            freeze_dead: true,
            fire: None,
        }));
    }
    // FRD-feu-1 : bras d'ombre appariés dans la même run, FROID_FEU_BRAS="w:portée,…" (w en W/m²
    // absorbés, 0 = témoin sans feu ; portée en tuiles autour du foyer ; suffixes : « e » le feu
    // chauffe aussi qui est éveillé à portée la nuit, « r » une heure au feu au réveil, « s » dormir
    // au feu, « j » l'éveillé de nuit reste au feu à 0,5 m jusqu'au jour, « n » ombre non secourue, « v » corps vivant qui ne se fige pas).
    // Plafond 1,5, secourue sauf « n ».
    let arms: Vec<(f64, f64, String)> = std::env::var("FROID_FEU_BRAS")
        .ok()
        .map(|v| {
            v.split(',')
                .filter_map(|a| {
                    let (w, r) = a.split_once(':')?;
                    let digits: String = r.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
                    let flags: String = r[digits.len()..].to_string();
                    Some((w.parse().ok()?, digits.parse().ok()?, flags))
                })
                .collect()
        })
        .unwrap_or_default();
    assert!(arms.is_empty() || sim_shadow.is_none(), "FROID_FEU_BRAS et FROID_OMBRE_SIM s'excluent");
    for (w, reach, flags) in &arms {
        let (w, reach) = (*w, *reach);
        sim.heat_shadows.push(cairn_sim::heat_shadow::HeatShadow::new(cairn_sim::heat_shadow::ShadowConfig {
            shiver_cap: 1.5,
            rescue_at_dusk: !flags.contains('n'),
            night_readings: false,
            // « v » : le corps vivant (FB-2) ne se fige pas sous 24 °C.
            freeze_dead: !flags.contains('v'),
            fire: (w > 0.0).then_some(cairn_sim::heat_shadow::ShadowFire {
                w_m2: w,
                reach_tiles: reach,
                awake: flags.contains('e'),
                warm_after_wake: flags.contains('r'),
                sleep_at_fire: flags.contains('s'),
                stay_at_fire_night: flags.contains('j'),
            }),
        }));
    }
    let mut feu = Feu::default();
    // FB-1 : l'ombre du bois (FROID_BOIS=1), observation seule.
    let mut bois = std::env::var("FROID_BOIS").is_ok().then(|| {
        let mut f = std::fs::File::create(format!("{prefix}.bois.csv")).expect("bois");
        writeln!(f, "jour,trimestre,clan,membres,feux,nuit_h,air_minuit,foret_ha_1500m,bout,kg,brule_t,rayon_m,portage_h_par_membre,dist_foret_m").unwrap();
        (Bois::default(), f)
    });
    // Ombre de la simulation : par humain, (heures suivies, adulte, premier passage sous 32 °C :
    // jour, heure, air, activité) ; fermeture du bilan (Σ |net − stock|, Σ |stock|).
    let mut sim_bodies: BTreeMap<u64, (u32, bool, Option<(u64, u64, f64, Activity)>)> = BTreeMap::new();
    let (mut closure_err, mut closure_abs) = (0.0f64, 0.0f64);
    let mut nuit_sim = sim_shadow.map(|_| {
        let mut f = std::fs::File::create(format!("{prefix}.nuit_sim.csv")).expect("nuit_sim");
        writeln!(f, "jour,trimestre,heure,id,rectale0,air,couche,abri,couche_fin,leve_fin,couche_min,leve_min,couche_kj,leve_kj,couche_prod,leve_prod,aube_h,aube_couche_fin,aube_leve_fin,aube_couche_min,aube_leve_min").unwrap();
        f
    });
    let fire = sim.tech_tree.id_of("fire_mastery").expect("le feu est dans l'arbre");
    let home_tile = sim.world.tile(home.0, home.1);
    println!(
        "# FRD-0 {scene} {seed} · départ j{start_day} · {years} an(s) · anomalie ×{anomaly} · feu donné {grant_fire} · {placed} humains · T foyer {:.1} °C · latitude {:.1}° · biome du foyer {home_biome:?}",
        home_tile.temperature,
        sim.climate.latitude_deg(home.1)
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
    // Activité des adultes par heure du jour et par trimestre (emploi du temps).
    let mut schedule: BTreeMap<(u8, u64, String), u64> = BTreeMap::new();
    let no_shadow = std::env::var("FROID_SANS_OMBRE").is_ok();
    // Réveils : (trimestre, heure, cause, durée du sommeil) ; marches nocturnes : (trimestre, activité, tâche).
    let mut wakes: BTreeMap<(u8, u64, &'static str, u64), u64> = BTreeMap::new();
    let mut night_tasks: BTreeMap<(u8, String, String), u64> = BTreeMap::new();
    let mut asleep_since: BTreeMap<u64, u64> = BTreeMap::new();
    let mut onsets: BTreeMap<(u8, u64, i64), u64> = BTreeMap::new();
    let mut kids: BTreeMap<(u8, u64, bool), u64> = BTreeMap::new();
    // Faim de froid 42 : kcal acquises (cueillette, chasse…) par heure d'horloge et par trimestre,
    // tous âges ; et, par jour, kcal acquises, réserves et faim moyennes des adultes.
    let mut kcal_h: BTreeMap<(u8, u64), f64> = BTreeMap::new();
    // Fiches (faim de froid 42) : par humain, l'état de l'heure, les heures d'abri cumulées et
    // les réserves au jour 200 du banc ; écrites à la mort, et pour les vivants à la fin.
    type Fiche = (String, bool, Option<u64>, f64, [f64; 2], [f64; 2], f32, f32, u64);
    let mut fiches: BTreeMap<u64, Fiche> = BTreeMap::new();
    let mut abri: BTreeMap<u64, u32> = BTreeMap::new();
    let mut res200: BTreeMap<u64, f32> = BTreeMap::new();
    let mut ff = std::fs::File::create(format!("{prefix}.fiches.csv")).expect("fiches");
    writeln!(ff, "id,etat,jour,cause,sexe,enceinte,clan,dist_camp,kcal_cueillette,kcal_chasse,h_cueillette,h_chasse,reserves,reserves_j200,abri_h,age").unwrap();
    let mut alim = std::fs::File::create(format!("{prefix}.alim.csv")).expect("alim");
    writeln!(alim, "jour,cueillette,chasse_mangee,chasse_portee,chasse_perdue,stock,cheptel,lait,part_recue,portee_mangee,h_cueillette,h_cueillette_manquee,prises").unwrap();
    let mut last_kcal: BTreeMap<u64, f64> = BTreeMap::new();
    let mut food = std::fs::File::create(format!("{prefix}.vivres.csv")).expect("vivres");
    let mut clanf = std::fs::File::create(format!("{prefix}.clans.csv")).expect("clans");
    writeln!(clanf, "jour,clan,membres,camp_x,camp_y,kcal_cueillette,kcal_chasse,h_cueillette,h_chasse,stock,h_dort,h_abri,h_oisif,h_boit,h_cueille,h_marche,h_chasse_act,h_cultive,h_combat").unwrap();
    let mut clan_last: BTreeMap<u64, ([f64; 2], [f64; 2])> = BTreeMap::new();
    let mut clan_acts: BTreeMap<u64, [u32; 9]> = BTreeMap::new();
    writeln!(food, "jour,kcal_acquises,reserves_moy,faim_moy,stock_clans").unwrap();
    let mut day_kcal = 0.0f64;
    // SOM, Skeldon en ombre : l'horloge et la pression de chaque adulte, sous la lumière
    // extérieure de sa position, avec ses propres bascules (vigilance prédite) ; on les
    // confronte à l'activité de la simulation, après 30 jours de calage.
    let mut sk: BTreeMap<u64, Skeldon> = BTreeMap::new();
    let mut sk_sched: BTreeMap<(u8, u64, bool, bool), u64> = BTreeMap::new();
    let total = years * 360;
    for day in 1..=total {
        let (mut adult_h, mut gate_h, mut numb_h, mut shelter_h) = (0u64, 0u64, 0u64, 0u64);
        let mut air_min = f64::MAX;
        for _ in 0..TICKS_PER_DAY {
            sim.step();
            let tick = sim.time.tick;
            air_min = air_min.min(sim.climate.instant(&home_tile, home.0, home.1, SimTime { tick }));
            for d in &sim.deaths[seen_deaths..] {
                if let Some(f) = fiches.remove(&d.agent.0) {
                    writeln!(
                        ff,
                        "{},mort,{day},{:?},{},{},{},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{},{}",
                        d.agent.0, d.cause, f.0, u8::from(f.1), f.2.map_or(-1, |c| c as i64), f.3, f.4[0], f.4[1], f.5[0], f.5[1], f.6,
                        res200.get(&d.agent.0).copied().unwrap_or(f32::NAN), abri.get(&d.agent.0).copied().unwrap_or(0), f.8
                    )
                    .unwrap();
                }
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
            {
                let homes: BTreeMap<u64, (f64, f64)> = sim.clans.iter().map(|c| (c.id.0, c.home)).collect();
                let bench_day = (tick / TICKS_PER_DAY).saturating_sub(start_day);
                for (_, (id, y, pos, phys, demo, m, b)) in sim
                    .agents
                    .query::<(&AgentId, &cairn_sim::yields::Yields, &Position, &Physiology, &cairn_sim::Demographics, &ClanMembership, &Behavior)>()
                    .iter()
                {
                    let clan = m.0.map(|c| c.0);
                    let dist = clan.and_then(|c| homes.get(&c)).map_or(f64::NAN, |h| ((pos.x - h.0).powi(2) + (pos.y - h.1).powi(2)).sqrt() * 2.0);
                    fiches.insert(
                        id.0,
                        (format!("{:?}", demo.sex), demo.pregnancy.is_some(), clan, dist, y.kcal, y.hours, phys.reserves_kcal, phys.hunger, (demo.age_years(tick)) as u64),
                    );
                    if b.activity == Activity::Sheltering {
                        *abri.entry(id.0).or_insert(0) += 1;
                    }
                    if let Some(c) = m.0 {
                        let k = match b.activity {
                            Activity::Sleeping => 0,
                            Activity::Sheltering => 1,
                            Activity::Idle => 2,
                            Activity::Drinking => 3,
                            Activity::Eating => 4,
                            Activity::Walking => 5,
                            Activity::Hunting => 6,
                            Activity::Farming => 7,
                            Activity::Fighting => 8,
                        };
                        clan_acts.entry(c.0).or_insert([0; 9])[k] += 1;
                    }
                    if bench_day == 200 && tick % TICKS_PER_DAY == 0 {
                        res200.insert(id.0, phys.reserves_kcal);
                    }
                }
            }
            {
                let quarter = ((tick / TICKS_PER_DAY) % 360 / 90) as u8;
                for (_, (id, y)) in sim.agents.query::<(&AgentId, &cairn_sim::yields::Yields)>().iter() {
                    let total: f64 = y.kcal.iter().sum();
                    let prev = last_kcal.insert(id.0, total).unwrap_or(total);
                    let gain = (total - prev).max(0.0);
                    *kcal_h.entry((quarter, tick % TICKS_PER_DAY)).or_insert(0.0) += gain;
                    day_kcal += gain;
                }
            }
            if !arms.is_empty() {
                for (a, shadow) in sim.heat_shadows.iter_mut().enumerate() {
                    let hours: Vec<_> = shadow.hours.drain(..).collect();
                    feu.hour(a, &hours);
                }
            }
            if let Some(shadow) = sim.heat_shadows.first_mut().filter(|_| sim_shadow.is_some()) {
                let d = (tick / TICKS_PER_DAY).saturating_sub(start_day);
                for h in shadow.hours.drain(..) {
                    let e = sim_bodies.entry(h.agent).or_insert((0, h.adult, None));
                    e.0 += 1;
                    e.1 = h.adult;
                    if h.rectal < 32.0 && e.2.is_none() {
                        e.2 = Some(((h.tick / TICKS_PER_DAY).saturating_sub(start_day), h.tick % TICKS_PER_DAY, h.air_c, h.activity));
                    }
                    closure_err += (h.net_kj - h.heat_kj).abs();
                    closure_abs += h.heat_kj.abs();
                }
                if let Some(f) = nuit_sim.as_mut() {
                    for r in shadow.readings.drain(..) {
                        let q = (r.tick / TICKS_PER_DAY) % 360 / 90;
                        let (ah, a) = match r.dawn {
                            Some((l, u)) => (l.hours, format!("{:.2},{:.2},{:.2},{:.2}", l.rectal_end, u.rectal_end, l.rectal_min, u.rectal_min)),
                            None => (0, ",,,".to_string()),
                        };
                        writeln!(
                            f,
                            "{d},{q},{},{},{:.2},{:.1},{},{},{:.2},{:.2},{:.2},{:.2},{:.0},{:.0},{:.0},{:.0},{ah},{a}",
                            r.tick % TICKS_PER_DAY, r.agent, r.rectal0, r.air_c, u8::from(r.lying), u8::from(r.roofed),
                            r.lie.rectal_end, r.rise.rectal_end, r.lie.rectal_min, r.rise.rectal_min,
                            r.lie.heat_kj, r.rise.heat_kj, r.lie.production_kj, r.rise.production_kj
                        )
                        .unwrap();
                    }
                }
            }
            {
                let quarter = ((tick / TICKS_PER_DAY) % 360 / 90) as u8;
                let hour = tick % TICKS_PER_DAY;
                for (_, (id, behavior, demo, phys, pos)) in sim.agents.query::<(&AgentId, &Behavior, &cairn_sim::Demographics, &Physiology, &Position)>().iter() {
                    if !demo.is_adult(tick) {
                        // SOM-2 : le sommeil des enfants (moins de 12 ans), par heure.
                        if demo.age_years(tick) < 12.0 {
                            *kids.entry((quarter, hour, behavior.activity == Activity::Sleeping)).or_insert(0) += 1;
                        }
                        continue;
                    }
                    *schedule.entry((quarter, hour, format!("{:?}", behavior.activity))).or_insert(0) += 1;
                    let sleeping = behavior.activity == Activity::Sleeping;
                    if tick / TICKS_PER_DAY >= start_day {
                        let m = sk.entry(id.0).or_default();
                        let elevation = sim.climate.sun_elevation_deg(pos.tile().1, SimTime { tick });
                        m.hour(outdoor_lux(elevation));
                        if (tick / TICKS_PER_DAY).saturating_sub(start_day) >= 30 {
                            *sk_sched.entry((quarter, hour, m.asleep, sleeping)).or_insert(0) += 1;
                        }
                    }
                    match (sleeping, asleep_since.get(&id.0).copied()) {
                        (true, None) => {
                            asleep_since.insert(id.0, tick);
                            // SOM-2 : la somnolence à l'endormissement (dixièmes ; adultes à horloge).
                            if phys.circadian {
                                let b = (phys.clock.sleepiness() * 10.0).floor() as i64;
                                *onsets.entry((quarter, hour, b)).or_insert(0) += 1;
                            }
                        }
                        (false, Some(t0)) => {
                            asleep_since.remove(&id.0);
                            // La fin du sommeil (`sim.rs`, `TaskKind::Sleep`) : fatigue ≤ 0,02, soif > 0,95, froid > 0,95.
                            let cause = if phys.circadian && phys.clock.sleepiness() <= 0.0 {
                                "horloge"
                            } else if phys.thirst > 0.95 {
                                "soif"
                            } else if phys.cold > 0.95 {
                                "froid"
                            } else if phys.fatigue <= 0.1 {
                                "fatigue"
                            } else {
                                "autre"
                            };
                            *wakes.entry((quarter, hour, cause, tick - t0)).or_insert(0) += 1;
                        }
                        _ => {}
                    }
                    if !sleeping && hour <= 6 {
                        let task = behavior.task.map_or("aucune".to_string(), |t| format!("{:?}", t.kind));
                        *night_tasks.entry((quarter, format!("{:?}", behavior.activity), task)).or_insert(0) += 1;
                    }
                }
            }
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
                .filter(|_| !no_shadow)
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
                let basal_w = f64::from(body.bmr_day) * 1.163 / 24.0;
                let frame = Frame { mass_kg: mass, area_m2: area };
                let sh = shadows.entry(id.0).or_insert_with(|| Shadow {
                    th: (0..N).map(|_| Layers::neutral(frame, basal_w)).collect(),
                    min: [f64::MAX; N],
                    h35: [0; N],
                    h32: [0; N],
                    first: [None; N],
                    dead: [false; N],
                    last24: [[37.0; 24]; N],
                    since35: [0; N],
                    old_max: 0.0,
                    old_numb: 0,
                    sleep_run: 0,
                    sleep_max: 0,
                    hours: 0,
                    forest_h: 0,
                    mass,
                    age0: age,
                });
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
                let slot = (tick % 24) as usize;
                for k in 0..N {
                    if sh.dead[k] {
                        continue;
                    }
                    let (cap, huddle) = params(k);
                    let cloud = if rain { 1.0 } else { CLOUD };
                    let mut around = Surroundings {
                        sky_view: if sleeping { 0.6 } else { 0.5 },
                        sky_c: sky_temp_c(air, clear_sky_emissivity_swinbank(air), cloud),
                        contact: if sleeping { 0.175 } else { 0.0 },
                        ground_effusivity: EFFUSIVITY,
                        solar_w_m2: clear_sky_solar_w_m2(elevation, 0.7, 0.2) * (1.0 - cloud),
                        ..Surroundings::air(air)
                    };
                    if roofed || sleeping {
                        around = around.sheltered(air);
                        around.solar_w_m2 = 0.0;
                    }
                    if sleeping {
                        around.huddle = huddle;
                    }
                    let e = Exposure { air_c: air, wind_ms: 0.1, walk_ms, activity_w_m2, extra_insulation: 0.0, radiant_w_m2: 0.0, around, shiver_scale: 1.0 };
                    sh.th[k].hour(&e, frame, basal_w, cap);
                    let core = sh.th[k].rectal();
                    let before24 = sh.last24[k].iter().copied().fold(f64::MIN, f64::max);
                    sh.last24[k][slot] = core;
                    sh.since35[k] = if core >= 35.0 { 0 } else { sh.since35[k] + 1 };
                    sh.dead[k] = core < SHADOW_DEATH_C;
                    sh.min[k] = sh.min[k].min(core);
                    sh.h35[k] += u32::from(core < 35.0);
                    sh.h32[k] += u32::from(core < 32.0);
                    if core < 32.0 && sh.first[k].is_none() {
                        let day = (tick / TICKS_PER_DAY).saturating_sub(start_day);
                        sh.first[k] = Some((day, tick % TICKS_PER_DAY, air, behavior.activity, shelter_kind, sh.sleep_max, sh.sleep_run, before24, sh.since35[k]));
                    }
                    if let Some((tid, tk, d0, d1)) = trace {
                        let day = (tick / TICKS_PER_DAY).saturating_sub(start_day);
                        if tid == id.0 && tk == k && (d0..=d1).contains(&day) {
                            println!(
                                "TRACE j{day} h{} {:?} {shelter_kind} air {air:.1} ciel {:.1} soleil {:.0} act {activity_w_m2:.0} rectale {core:.2} peau {:.1} sol_s {:.0}",
                                tick % TICKS_PER_DAY, behavior.activity, e.around.sky_c, e.around.solar_w_m2, sh.th[k].mean_skin(), sh.th[k].lying_s
                            );
                        }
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
                if fb2.is_some() && demo.is_adult(tick) {
                    let q = ((tick / TICKS_PER_DAY) % 360 / 90) as u8;
                    let e = fb2_h.entry(q).or_insert([0; 3]);
                    e[0] += 1;
                    e[1] += u64::from(phys.chill >= 0.999);
                    e[2] += u64::from(behavior.task.is_some_and(|t| t.kind == cairn_sim::TaskKind::StayAtFire));
                }
                if demo.is_adult(tick) {
                    adult_h += 1;
                    gate_h += u64::from(phys.cold < INSIGHT_MAX_COLD);
                    numb_h += u64::from(phys.cold >= 1.0);
                    shelter_h += u64::from(behavior.activity == Activity::Sheltering);
                }
            }
        }
        if let Some((b, f)) = bois.as_mut() {
            b.day(&mut sim, day, f);
        }
        let pop = sim.agents.query::<&AgentId>().iter().count();
        {
            let tick = sim.time.tick;
            let (mut n, mut res, mut hun) = (0f64, 0f64, 0f64);
            for (_, (phys, demo)) in sim.agents.query::<(&Physiology, &cairn_sim::Demographics)>().iter() {
                if demo.is_adult(tick) {
                    n += 1.0;
                    res += f64::from(phys.reserves_kcal);
                    hun += f64::from(phys.hunger);
                }
            }
            let stock: f32 = sim.clans.iter().map(|c| c.stock).sum();
            writeln!(food, "{day},{day_kcal:.0},{:.0},{:.3},{stock:.0}", res / n.max(1.0), hun / n.max(1.0)).unwrap();
            // FHC : par clan et par jour, les gains de cueillette et de chasse (kcal, heures) de ses
            // membres **du jour**, par différence de chaque agent avec la veille (un membre qui meurt ou
            // part n'emporte pas son passé) ; et les heures par activité (`acts`, cumulées dans la journée).
            let mut per: BTreeMap<u64, ([f64; 2], [f64; 2])> = BTreeMap::new();
            for (_, (id, y, m)) in sim.agents.query::<(&AgentId, &cairn_sim::yields::Yields, &ClanMembership)>().iter() {
                let now = (y.kcal, y.hours);
                let before = clan_last.insert(id.0, now).unwrap_or(now);
                if let Some(c) = m.0 {
                    let e = per.entry(c.0).or_insert(([0.0; 2], [0.0; 2]));
                    for k in 0..2 {
                        e.0[k] += (now.0[k] - before.0[k]).max(0.0);
                        e.1[k] += (now.1[k] - before.1[k]).max(0.0);
                    }
                }
            }
            for c in &sim.clans {
                let (k, h) = per.get(&c.id.0).copied().unwrap_or(([0.0; 2], [0.0; 2]));
                let a = clan_acts.get(&c.id.0).copied().unwrap_or([0; 9]);
                let acts: Vec<String> = a.iter().map(|n| n.to_string()).collect();
                writeln!(clanf, "{day},{},{},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{}", c.id.0, c.members.len(), c.home.0, c.home.1, k[0], k[1], h[0], h[1], c.stock, acts.join(",")).unwrap();
            }
            clan_acts.clear();
            #[cfg(feature = "food-stats")]
            let (fed, ev) = cairn_sim::food_stats::take();
            #[cfg(not(feature = "food-stats"))]
            let (fed, ev) = ([0.0f64; 9], [0u64; 6]);
            writeln!(
                alim,
                "{day},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{},{},{}",
                fed[0], fed[1], fed[2], fed[3], fed[4], fed[5], fed[6], fed[7], fed[8], ev[1], ev[2], ev[3]
            )
            .unwrap();
            day_kcal = 0.0;
        }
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
    writeln!(ombre, "id,age0,enfant,masse,heures,foret_h,ancien_froid_max,ancien_transis_h,{}", cols.join(",")).unwrap();
    for (id, sh) in &shadows {
        let vals: Vec<String> = (0..N).map(|k| format!("{:.2},{},{}", sh.min[k], sh.h35[k], sh.h32[k])).collect();
        writeln!(ombre, "{id},{:.1},{},{:.1},{},{},{:.2},{},{}", sh.age0, u8::from(sh.age0 < 12.0), sh.mass, sh.hours, sh.forest_h, sh.old_max, sh.old_numb, vals.join(",")).unwrap();
    }
    let mut first = std::fs::File::create(format!("{prefix}.passages.csv")).expect("passages");
    writeln!(first, "id,enfant,ombre,jour,heure,air,activite,abri,sommeil_max_avant,sommeil_en_cours,rectale_max_24h,heures_depuis_35").unwrap();
    for (id, sh) in &shadows {
        for (k, f) in sh.first.iter().enumerate() {
            if let Some((d, h, air, act, kind, smax, srun, max24, since35)) = f {
                writeln!(first, "{id},{},{},{d},{h},{air:.1},{act:?},{kind},{smax},{srun},{max24:.2},{since35}", u8::from(sh.age0 < 12.0), label(k)).unwrap();
            }
        }
    }
    let mut sched = std::fs::File::create(format!("{prefix}.horaire.csv")).expect("horaire");
    writeln!(sched, "trimestre,heure,activite,heures").unwrap();
    for ((q, h, a), n) in &schedule {
        writeln!(sched, "{q},{h},{a},{n}").unwrap();
    }
    let mut skf = std::fs::File::create(format!("{prefix}.skeldon.csv")).expect("skeldon");
    writeln!(skf, "trimestre,heure,skeldon_dort,sim_dort,heures").unwrap();
    for ((q, h, a, b), n) in &sk_sched {
        writeln!(skf, "{q},{h},{},{},{n}", u8::from(*a), u8::from(*b)).unwrap();
    }
    let mut wf = std::fs::File::create(format!("{prefix}.reveils.csv")).expect("reveils");
    writeln!(wf, "trimestre,heure,cause,duree_sommeil,n").unwrap();
    for ((q, h, c, d), n) in &wakes {
        writeln!(wf, "{q},{h},{c},{d},{n}").unwrap();
    }
    for (id, f) in &fiches {
        writeln!(
            ff,
            "{id},vivant,,,{},{},{},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{},{}",
            f.0, u8::from(f.1), f.2.map_or(-1, |c| c as i64), f.3, f.4[0], f.4[1], f.5[0], f.5[1], f.6,
            res200.get(id).copied().unwrap_or(f32::NAN), abri.get(id).copied().unwrap_or(0), f.8
        )
        .unwrap();
    }
    let mut khf = std::fs::File::create(format!("{prefix}.kcal_heure.csv")).expect("kcal_heure");
    writeln!(khf, "trimestre,heure,kcal").unwrap();
    for ((q, h), k) in &kcal_h {
        writeln!(khf, "{q},{h},{k:.0}").unwrap();
    }
    let mut kf = std::fs::File::create(format!("{prefix}.enfants.csv")).expect("enfants");
    writeln!(kf, "trimestre,heure,dort,heures").unwrap();
    for ((q, h, a), n) in &kids {
        writeln!(kf, "{q},{h},{},{n}", u8::from(*a)).unwrap();
    }
    let mut of = std::fs::File::create(format!("{prefix}.endormissement.csv")).expect("endormissement");
    writeln!(of, "trimestre,heure,somnolence_dixiemes,n").unwrap();
    for ((q, h, b), n) in &onsets {
        writeln!(of, "{q},{h},{b},{n}").unwrap();
    }
    let mut nf = std::fs::File::create(format!("{prefix}.nuit.csv")).expect("nuit");
    writeln!(nf, "trimestre,activite,tache,heures").unwrap();
    for ((q, a, t), n) in &night_tasks {
        writeln!(nf, "{q},{a},{t},{n}").unwrap();
    }
    if sim_shadow.is_some() {
        let mut f = std::fs::File::create(format!("{prefix}.sim_passages.csv")).expect("sim_passages");
        writeln!(f, "id,adulte,heures,jour,heure,air,activite").unwrap();
        for (id, (hours, adult, first)) in &sim_bodies {
            match first {
                Some((d, h, air, act)) => writeln!(f, "{id},{},{hours},{d},{h},{air:.1},{act:?}", u8::from(*adult)).unwrap(),
                None => writeln!(f, "{id},{},{hours},,,,", u8::from(*adult)).unwrap(),
            }
        }
        println!("# ombre de la simulation : fermeture du bilan {:.3} % ({closure_err:.0} kJ sur {closure_abs:.0})", 100.0 * closure_err / closure_abs.max(1.0));
    }
    if fb2.is_some() {
        let mut f = std::fs::File::create(format!("{prefix}.fb2.csv")).expect("fb2");
        writeln!(f, "trimestre,heures_adultes,heures_froid_sature,heures_au_feu_tache").unwrap();
        for (q, h) in &fb2_h {
            writeln!(f, "{q},{},{},{}", h[0], h[1], h[2]).unwrap();
        }
    }
    if !arms.is_empty() {
        feu.write(&format!("{prefix}.feu.csv"), &arms);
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

/// FRD-feu-1 : les relevés des bras d'ombre (adultes et enfants à part ; hiver = trimestres 0 et 3).
/// Une nuit va d'un crépuscule (le secours de l'ombre) au suivant.
#[derive(Default)]
struct Feu {
    /// Compteurs libres : (bras, trimestre, adulte, mesure) → nombre.
    extra: BTreeMap<(usize, u8, bool, String), u64>,
    /// Dernier réveil de chaque corps, par bras (tick).
    woke: BTreeMap<(usize, u64), u64>,
    /// Dernière heure de chaque corps, par bras : (activité, rectale, peau, jambes, au feu).
    last: BTreeMap<(usize, u64), (Activity, f64, f64, f64, bool)>,
    /// (bras, humain, tick du crépuscule) → nuit.
    nights: BTreeMap<(usize, u64, u64), Night>,
    /// Réveils des corps vivants (rectale ≥ 30 °C) : (bras, trimestre, adulte, au feu) → (rectale, peau, jambes).
    wakes: BTreeMap<(usize, u8, bool, bool), Vec<(f64, f64, f64)>>,
    /// (bras, trimestre, adulte) → heures : sommeil, sommeil au feu, abri, abri au feu, éveillé la nuit au feu.
    hours: BTreeMap<(usize, u8, bool), [u64; 5]>,
    /// Sommeil des adultes selon la distance au foyer (bras 0) : (trimestre, tranche) → heures.
    dist: BTreeMap<(u8, &'static str), u64>,
    /// (bras, trimestre) → (Σ chauffés par foyer-heure, foyers-heures chauffés).
    per_fire: BTreeMap<(usize, u8), (u64, u64)>,
}

#[derive(Default)]
struct Night {
    quarter: u8,
    adult: bool,
    /// Premier passage sous 32 °C : (heure du jour, heures depuis le crépuscule, activité, au feu, tranche,
    /// heures depuis le réveil).
    passage: Option<(u64, u32, Activity, bool, &'static str, &'static str)>,
    /// Rectale au premier réveil de la nuit (corps vivant).
    wake_rectal: Option<f64>,
    died: bool,
}

fn bucket(hearth: Option<(u64, f64)>) -> &'static str {
    match hearth {
        None => "sans_foyer",
        Some((_, d)) if d < 10.0 => "0-10",
        Some((_, d)) if d < 30.0 => "10-30",
        Some((_, d)) if d < 60.0 => "30-60",
        Some((_, d)) if d < 120.0 => "60-120",
        Some((_, d)) if d < 250.0 => "120-250",
        _ => "250+",
    }
}

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

impl Feu {
    fn hour(&mut self, arm: usize, hours: &[cairn_sim::heat_shadow::HourRecord]) {
        let mut fires: BTreeMap<u64, u64> = BTreeMap::new();
        let mut q_now = 0u8;
        for h in hours {
            let q = ((h.tick / TICKS_PER_DAY) % 360 / 90) as u8;
            q_now = q;
            let sleeping = h.activity == Activity::Sleeping;
            let sheltering = h.activity == Activity::Sheltering;
            // Relevé de domaine : heures où la rectale baisse de plus que la validation (Giesbrecht, 1,1 °C).
            if h.hourly_drop > 1.1 {
                *self.extra.entry((arm, q, h.adult, "h_chute_hors_domaine".to_string())).or_insert(0) += 1;
            }
            *self.extra.entry((arm, q, h.adult, "h_vecues".to_string())).or_insert(0) += 1;
            let e = self.hours.entry((arm, q, h.adult)).or_insert([0; 5]);
            e[0] += u64::from(sleeping);
            e[1] += u64::from(sleeping && h.at_fire);
            e[2] += u64::from(sheltering);
            e[3] += u64::from(sheltering && h.at_fire);
            e[4] += u64::from(!sleeping && !sheltering && h.at_fire);
            if arm == 0 && h.adult && sleeping {
                *self.dist.entry((q, bucket(h.hearth))).or_insert(0) += 1;
            }
            if h.at_fire && let Some((clan, _)) = h.hearth {
                *fires.entry(clan).or_insert(0) += 1;
            }
            let dusk = h.tick - u64::from(h.since_dusk);
            let n = self.nights.entry((arm, h.agent, dusk)).or_insert(Night { quarter: q, adult: h.adult, ..Night::default() });
            n.died |= h.died;
            if let Some(&(prev, ..)) = self.last.get(&(arm, h.agent))
                && prev == Activity::Sleeping
                && !sleeping
            {
                self.woke.insert((arm, h.agent), h.tick);
            }
            if h.rectal < 32.0 && n.passage.is_none() {
                let since_wake = if sleeping {
                    "endormi"
                } else {
                    match self.woke.get(&(arm, h.agent)).map(|&t| h.tick - t) {
                        None => "sans_reveil",
                        Some(0) => "reveil_0h",
                        Some(1..=2) => "reveil_1-2h",
                        Some(3..=5) => "reveil_3-5h",
                        Some(_) => "reveil_6h+",
                    }
                };
                n.passage = Some((h.tick % TICKS_PER_DAY, h.since_dusk, h.activity, h.at_fire, bucket(h.hearth), since_wake));
                let air = match h.air_c {
                    a if a < -10.0 => "air_-10",
                    a if a < -5.0 => "air_-10_-5",
                    a if a < 0.0 => "air_-5_0",
                    a if a < 5.0 => "air_0_5",
                    a if a < 10.0 => "air_5_10",
                    _ => "air_10+",
                };
                *self.extra.entry((arm, q, h.adult, format!("passage_{air}"))).or_insert(0) += 1;
                let drop = match h.hourly_drop {
                    d if d < 1.1 => "chute_moins_1.1",
                    d if d < 2.0 => "chute_1.1_2",
                    d if d < 3.0 => "chute_2_3",
                    _ => "chute_3+",
                };
                *self.extra.entry((arm, q, h.adult, format!("passage_{drop}"))).or_insert(0) += 1;
            }
            if let Some(&(prev, r, sk, legs, fire)) = self.last.get(&(arm, h.agent))
                && prev == Activity::Sleeping
                && !sleeping
                && h.since_dusk > 0
                && r >= 30.0
            {
                self.wakes.entry((arm, q, h.adult, fire)).or_default().push((r, sk, legs));
                n.wake_rectal.get_or_insert(r);
            }
            self.last.insert((arm, h.agent), (h.activity, h.rectal, h.mean_skin, h.legs_core, h.at_fire));
        }
        let pf = self.per_fire.entry((arm, q_now)).or_insert((0, 0));
        for n in fires.values() {
            pf.0 += n;
            pf.1 += 1;
        }
    }

    fn write(&mut self, path: &str, arms: &[(f64, f64, String)]) {
        let mut f = std::fs::File::create(path).expect("feu");
        writeln!(f, "bras,w,portee,trimestre,adulte,mesure,valeur").unwrap();
        let label = |a: usize| format!("{a},{},{}{}", arms[a].0, arms[a].1, arms[a].2);
        for (&(a, q, adult, fire), v) in &mut self.wakes {
            let n = v.len();
            let mut r: Vec<f64> = v.iter().map(|x| x.0).collect();
            let mut sk: Vec<f64> = v.iter().map(|x| x.1).collect();
            let mut lg: Vec<f64> = v.iter().map(|x| x.2).collect();
            let l = label(a);
            let ad = u8::from(adult);
            let k = if fire { "feu" } else { "loin" };
            writeln!(f, "{l},{q},{ad},reveils_{k},{n}").unwrap();
            writeln!(f, "{l},{q},{ad},rectale_reveil_{k}_med,{:.2}", median(&mut r)).unwrap();
            writeln!(f, "{l},{q},{ad},peau_reveil_{k}_med,{:.2}", median(&mut sk)).unwrap();
            writeln!(f, "{l},{q},{ad},jambes_reveil_{k}_med,{:.2}", median(&mut lg)).unwrap();
        }
        let mut sums: BTreeMap<(usize, u8, bool, String), f64> = BTreeMap::new();
        let mut wake_by: BTreeMap<(usize, u8, bool, bool), Vec<f64>> = BTreeMap::new();
        for (&(a, _, _), n) in &self.nights {
            let key = |k: &str| (a, n.quarter, n.adult, k.to_string());
            *sums.entry(key("nuits")).or_insert(0.0) += 1.0;
            *sums.entry(key("morts")).or_insert(0.0) += f64::from(u8::from(n.died));
            if let Some((hod, since, act, at_fire, b, since_wake)) = n.passage {
                *sums.entry(key(&format!("passage_depuis_{since_wake}_{act:?}"))).or_insert(0.0) += 1.0;
                *sums.entry(key("nuits_passage")).or_insert(0.0) += 1.0;
                *sums.entry(key(&format!("passage_{act:?}_feu{}_{b}", u8::from(at_fire)))).or_insert(0.0) += 1.0;
                *sums.entry(key(&format!("passage_heure_{hod:02}"))).or_insert(0.0) += 1.0;
                *sums.entry(key(&format!("passage_depuis_crepuscule_{:02}", since.min(30)))).or_insert(0.0) += 1.0;
            }
            if let Some(r) = n.wake_rectal {
                wake_by.entry((a, n.quarter, n.adult, n.passage.is_some())).or_default().push(r);
            }
        }
        for ((a, q, adult, k), v) in sums {
            writeln!(f, "{},{q},{},{k},{v}", label(a), u8::from(adult)).unwrap();
        }
        for ((a, q, adult, passed), mut v) in wake_by {
            let k = if passed { "avec_passage" } else { "sans_passage" };
            writeln!(f, "{},{q},{},rectale_reveil_nuits_{k}_med,{:.2}", label(a), u8::from(adult), median(&mut v)).unwrap();
            writeln!(f, "{},{q},{},nuits_{k}_avec_reveil,{}", label(a), u8::from(adult), v.len()).unwrap();
        }
        for ((a, q, adult, k), n) in &self.extra {
            writeln!(f, "{},{q},{},{k},{n}", label(*a), u8::from(*adult)).unwrap();
        }
        for (&(a, q, adult), h) in &self.hours {
            let l = label(a);
            let ad = u8::from(adult);
            for (k, v) in ["h_sommeil", "h_sommeil_feu", "h_abri", "h_abri_feu", "h_eveil_feu"].iter().zip(h) {
                writeln!(f, "{l},{q},{ad},{k},{v}").unwrap();
            }
        }
        for (&(q, b), n) in &self.dist {
            writeln!(f, "{},{q},1,sommeil_dist_{b},{n}", label(0)).unwrap();
        }
        for (&(a, q), &(s, n)) in &self.per_fire {
            writeln!(f, "{},{q},,chauffes_par_foyer_heure,{:.2}", label(a), s as f64 / n.max(1) as f64).unwrap();
        }
    }
}

/// FB-1 : l'ombre du bois de feu (FRD.md, « FB-1 »). Par clan, chaque nuit sous +5 °C au camp, des feux
/// (un pour 3,5 membres) brûlent toute la nuit ; le bois se prend au plus près ; le rayon épuisé est
/// celui du disque dont le stock égale le bois brûlé depuis que le camp est là.
#[derive(Default)]
struct Bois {
    /// Par clan : (tuile du camp, surfaces de forêt par anneau de 25 m (ha : tempérée ou tropicale,
    /// taïga, savane), bois brûlé depuis l'arrivée au camp par bout (t)).
    camps: BTreeMap<u64, ((i64, i64), Vec<[f64; 3]>, [f64; 2])>,
    /// Distance à la forêt la plus proche (m, jusqu'à 10 km), par camp arrondi à 100 tuiles.
    nearest: BTreeMap<(i64, i64), f64>,
}

/// Anneaux de 25 m (12,5 tuiles) jusqu'à 1,5 km ; une tuile sur 8 × 8 lue.
const RING_TILES: f64 = 12.5;
const RINGS: usize = 60;
const SAMPLE: i64 = 8;
/// Bouts (bas, haut) : bois brûlé par feu (kg/h), stock (t/ha : tempérée, taïga, savane), part ramassable.
const BOIS_ENDS: [(f64, [f64; 3], f64); 2] = [(2.3, [7.0, 27.0, 3.9], 0.2), (0.46, [50.0, 55.0, 3.9], 1.0)];
const LOAD_KG: f64 = 20.0;
const PICK_H: f64 = 0.25;

impl Bois {
    fn profile(sim: &mut cairn_sim::Sim, camp: (i64, i64)) -> Vec<[f64; 3]> {
        use cairn_worldgen::Biome;
        let mut rings = vec![[0.0; 3]; RINGS];
        let r_max = (RING_TILES * RINGS as f64) as i64;
        let ha = (SAMPLE * SAMPLE) as f64 * cairn_core::scale::TILE_METERS * cairn_core::scale::TILE_METERS / 10_000.0;
        let mut dy = -r_max;
        while dy <= r_max {
            let mut dx = -r_max;
            while dx <= r_max {
                let d = ((dx * dx + dy * dy) as f64).sqrt();
                let k = (d / RING_TILES) as usize;
                if k < RINGS {
                    let t = sim.world.peek_tile(camp.0 + dx, camp.1 + dy);
                    let c = match t.biome {
                        Biome::TemperateForest | Biome::TropicalForest => Some(0),
                        Biome::Taiga => Some(1),
                        Biome::Savanna => Some(2),
                        _ => None,
                    };
                    if let Some(c) = c {
                        rings[k][c] += ha;
                    }
                }
                dx += SAMPLE;
            }
            dy += SAMPLE;
        }
        rings
    }

    /// Forêt la plus proche : anneaux de 50 m (25 tuiles), une tuile tous les 25 m sur l'anneau, jusqu'à 10 km.
    fn nearest_forest_m(sim: &mut cairn_sim::Sim, camp: (i64, i64)) -> f64 {
        use cairn_worldgen::Biome;
        let step = 25.0;
        let mut r = 0.0;
        while r <= 5000.0 {
            let n = ((std::f64::consts::TAU * r / step).ceil() as usize).max(1);
            for i in 0..n {
                let a = std::f64::consts::TAU * i as f64 / n as f64;
                let (x, y) = (camp.0 + (r * a.cos()) as i64, camp.1 + (r * a.sin()) as i64);
                if matches!(sim.world.peek_tile(x, y).biome, Biome::TemperateForest | Biome::TropicalForest | Biome::Taiga | Biome::Savanna) {
                    return r * cairn_core::scale::TILE_METERS;
                }
            }
            r += step;
        }
        f64::INFINITY
    }

    fn day(&mut self, sim: &mut cairn_sim::Sim, day: u64, f: &mut std::fs::File) {
        let tick = sim.time.tick;
        let quarter = (tick / TICKS_PER_DAY) % 360 / 90;
        let clans: Vec<(u64, (f64, f64), usize)> = sim.clans.iter().map(|c| (c.id.0, c.home, c.members.len())).collect();
        for (id, home, members) in clans {
            let camp = (home.0.floor() as i64, home.1.floor() as i64);
            let moved = self.camps.get(&id).is_none_or(|(c, _, _)| {
                let (dx, dy) = ((c.0 - camp.0) as f64, (c.1 - camp.1) as f64);
                (dx * dx + dy * dy).sqrt() > 50.0
            });
            if moved {
                let rings = Self::profile(sim, camp);
                self.camps.insert(id, (camp, rings, [0.0; 2]));
            }
            let key = (camp.0.div_euclid(100), camp.1.div_euclid(100));
            let dist = match self.nearest.get(&key) {
                Some(&d) => d,
                None => {
                    let d = Self::nearest_forest_m(sim, camp);
                    self.nearest.insert(key, d);
                    d
                }
            };
            let tile = sim.world.peek_tile(camp.0, camp.1);
            let air = sim.climate.instant(&tile, camp.0, camp.1, SimTime { tick });
            let night_h = (0..TICKS_PER_DAY).filter(|k| sim.climate.sun_elevation_deg(camp.1, SimTime { tick: tick + k }) < 0.0).count() as f64;
            let fires = (members as f64 / 3.5).ceil();
            let (_, rings, burnt) = self.camps.get_mut(&id).expect("inséré");
            let forest_ha: f64 = rings.iter().map(|r| r[0] + r[1] + r[2]).sum();
            for (e, &(m_dot, stock, part)) in BOIS_ENDS.iter().enumerate() {
                let kg = if air < 5.0 { fires * m_dot * night_h } else { 0.0 };
                burnt[e] += kg / 1000.0;
                // Rayon épuisé : le plus petit disque dont le stock couvre tout le bois brûlé.
                let mut cum = 0.0;
                let mut radius = None;
                for (k, r) in rings.iter().enumerate() {
                    cum += (r[0] * stock[0] + r[1] * stock[1] + r[2] * stock[2]) * part;
                    if cum >= burnt[e] {
                        radius = Some((k + 1) as f64 * RING_TILES * cairn_core::scale::TILE_METERS);
                        break;
                    }
                }
                let (radius_m, hours) = match radius {
                    Some(r) => (r, (kg / LOAD_KG) * (2.0 * r / 4000.0 + PICK_H) / members.max(1) as f64),
                    None => (f64::INFINITY, f64::INFINITY),
                };
                let bout = if e == 0 { "bas" } else { "haut" };
                writeln!(
                    f,
                    "{day},{quarter},{id},{members},{fires},{night_h},{air:.1},{forest_ha:.0},{bout},{kg:.0},{:.2},{radius_m:.0},{hours:.3},{dist:.0}",
                    burnt[e]
                )
                .unwrap();
            }
        }
    }
}
