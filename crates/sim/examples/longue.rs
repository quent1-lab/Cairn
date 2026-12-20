//! Banc **long, sans horizon** : la scène du banc `acceptation`, lancée jusqu'à
//! ce qu'elle cale. Il sert trois fois à la fois : valider les chantiers faits
//! dans la durée, voir venir les suivants, suivre le débit et la mémoire.
//!
//! Lecture seule : rien de ce qu'il relève ne touche la trajectoire.
//!
//! Une ligne CSV par jour de jeu, vidée à chaque ligne (un arrêt brutal ne perd
//! rien), et un résumé lisible par année sur la sortie standard.
//!
//! Arrêts (aucun ne dépend de la simulation, seulement de la machine) :
//! - **débit** sous `STOP_TPS` sur les 30 derniers jours de jeu — à 1 tps, une
//!   année prend 2,4 h : la dérive est alors acquise, rien de plus à apprendre ;
//! - **mémoire** au-delà de `STOP_RSS_KB` (la machine a 2,9 Go, deux runs) ;
//! - **extinction** de la population ;
//! - **horizon** en années, s'il est donné (5ᵉ argument).
//!
//! Usage : `cargo run --release -p cairn-sim --example longue -- [seed] [tempere|froid] [jour_de_départ] [out.csv] [années]`

use cairn_core::DAYS_PER_YEAR;
use cairn_core::Portable;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io::Write;

use cairn_core::{TICKS_PER_DAY, WorldSeed, km_to_tiles, tiles_to_km};
use cairn_sim::exposure::{Exposure, Exposures};
use cairn_sim::fauna::Herd;
use cairn_sim::social::BOND_THRESHOLD;
use cairn_sim::tech::TechEventKind;
use cairn_sim::{Activity, AgentId, Behavior, ClanEventKind, ClanMembership, DeathCause, Demographics, Physiology, Position, Sim, scenario};

const STOP_TPS: f64 = 1.0;
/// Plafond mémoire par défaut (deux runs sur la machine) ; un argument le relève
/// pour une run seule.
const STOP_RSS_KB: u64 = 1_400_000;
const WINDOW_DAYS: usize = 30;
/// Côté des mailles qui comptent l'aire occupée par la faune (comme `derive`).
const ZONE_KM: f64 = 2.0;

const CAUSES: [DeathCause; 8] = [
    DeathCause::Starvation,
    DeathCause::Dehydration,
    DeathCause::Hypothermia,
    DeathCause::OldAge,
    DeathCause::Predation,
    DeathCause::Disease,
    DeathCause::Lightning,
    DeathCause::Violence,
];

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let cold = args.next().is_some_and(|s| s == "froid");
    let start_day: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(135);
    let scene = if cold { "froid" } else { "tempere" };
    let out = args.next().unwrap_or_else(|| format!("out/longue_{scene}_{seed}.csv"));
    let horizon_days: Option<u64> =
        args.next().and_then(|s| s.parse::<u64>().ok()).filter(|&y| y > 0).map(|y| y * DAYS_PER_YEAR);
    // Diagnostic (profil court) : un horizon en jours, prioritaire.
    let horizon_days = std::env::var("HORIZON_JOURS").ok().and_then(|v| v.parse::<u64>().ok()).or(horizon_days);
    // Options (2026-10-18, demande de l'utilisateur : deux foyers de départ plus
    // ou moins proches, plus d'humains) : agents par foyer, distance du second
    // foyer en km (0 : un seul), plafond mémoire en Mo.
    let agents_arg: Option<usize> = args.next().and_then(|s| s.parse().ok()).filter(|&n| n > 0);
    let second_km: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let stop_rss_kb: u64 = args.next().and_then(|s| s.parse::<u64>().ok()).map_or(STOP_RSS_KB, |mo| mo * 1000);

    // Même scène que `acceptation`.
    let n_agents = agents_arg.unwrap_or(scenario::reference_agents(cold));
    let mut sim = Sim::new(WorldSeed(seed), scenario::REFERENCE_CAPACITY);
    // Diagnostic de coût (CHA-5) : le rayon du bord de la faune, en km.
    if let Some(km) = std::env::var("FAUNE_KM").ok().and_then(|v| v.parse::<f64>().ok()) {
        sim.fauna_reach = km_to_tiles(km);
        println!("# bord de la faune : {km} km (FAUNE_KM)");
    }
    scenario::start_on_day(&mut sim, start_day);
    let home = scenario::reference_home(&mut sim, cold, scenario::reference_seed_point());
    let mut homes = vec![home];
    if second_km > 0.0 {
        let point = (home.0 + km_to_tiles(second_km) as i64, home.1);
        let second = scenario::reference_home(&mut sim, cold, point);
        homes.push(second);
    }
    // Le domaine fini de la scène (AGR-1b), centré sur le premier foyer, posé
    // après la recherche des foyers (sinon le second se cherche sur l'île).
    sim.set_domain(home);
    if let Some(&second) = homes.get(1)
        && !sim.world.worldgen().land().is_some_and(|l| l.contains(second.0, second.1))
    {
        panic!("second foyer hors du domaine (au-delà de 100 km du premier) : il serait en mer");
    }
    // L'origine de chacun : 0 et 1 les deux foyers, 2 un enfant de parents
    // d'origines différentes (la rencontre des foyers, 2026-10-18).
    let mut origin: BTreeMap<u64, u8> = BTreeMap::new();
    for (k, &home) in homes.iter().enumerate() {
        scenario::populate(&mut sim, home, n_agents, 2);
        for (_, id) in sim.agents.query::<&AgentId>().iter() {
            origin.entry(id.0).or_insert(k as u8);
        }
    }
    if homes.len() == 2 {
        let d = ((homes[0].0 - homes[1].0) as f64).hypot_p((homes[0].1 - homes[1].1) as f64);
        println!("# deux foyers à {:.1} km l'un de l'autre", tiles_to_km(d));
    }

    let mut bord = Bord::new(&sim, &out);
    let mut csv = std::fs::File::create(&out).expect("fichier CSV");
    // MAR-6d : chaque levée du camp, pour lire la forme du chemin (déplacement
    // quadratique, rayon de giration, retours à un camp ancien).
    let mut camps_log = std::fs::File::create(format!("{out}.camps.csv")).expect("journal des camps");
    writeln!(camps_log, "tick,clan,de_x_km,de_y_km,vers_x_km,vers_y_km,lieu_travaille,attendu,trajet").unwrap();
    // MAR-6d (contre-lecture) : chaque nuit jugée, et les règles concurrentes.
    let mut nights_log = std::fs::File::create(format!("{out}.nuits.csv")).expect("journal des nuits");
    writeln!(nights_log, "tick,clan,parti,ici,ici_saison,ici_rayon,connus,meilleur,second,meilleur_h,meilleur_chasse,meilleur_travaille,alt_saison,alt_rayon,alt_hors_chasse,alt_travailles,alt_marge").unwrap();
    // CHA-5 : le bilan quotidien du gibier, et ce qu'en porte le pays autour
    // des humains (fourrage produit et demandé dans le périmètre de la faune).
    let mut fauna_log = std::fs::File::create(format!("{out}.faune.csv")).expect("bilan de la faune");
    // Trace horaire de chaque humain sur une fenêtre de jours (`CAIRN_TRACE=a-b`,
    // jours du CSV quotidien) : ce que le cerveau voit — source connue, source
    // ouverte (non mise de côté), sources mises de côté, marche bloquée, camp.
    // Observation seule (L50-H, extinction de tempéré 1337).
    let trace_window: Option<(u64, u64)> = std::env::var("CAIRN_TRACE").ok().and_then(|s| {
        let (a, b) = s.split_once('-')?;
        Some((a.parse().ok()?, b.parse().ok()?))
    });
    let mut trace_log = trace_window.map(|_| {
        let mut f = std::fs::File::create(format!("{out}.trace.csv")).expect("trace horaire");
        writeln!(f, "tick,jour,id,age,clan,x,y,activite,tache,cible_km,soif,faim,sante,km_source_connue,km_source_ouverte,mises_de_cote,bloque_sur,km_camp,stock_clan").unwrap();
        f
    });
    writeln!(fauna_log, "jour,tetes,troupeaux,predateurs,meutes,croit,predation,chasse,ote,dissous,abandonnes,immigres,predateurs_immigres,mailles_perimetre,production_kg,demande_kg,satiete,tetes_4km5,tetes_10km,endormis,reveilles,tetes_dormantes,champ_cree,champ_croit").unwrap();
    let mut abandon_log = std::fs::File::create(format!("{out}.abandons.csv")).expect("journal des abandons");
    writeln!(abandon_log, "tick,ne,origine,tetes,humain_km,humain_en_clan,foyer_km").unwrap();
    let mut seen_nights = 0usize;
    let mut camp_prev: BTreeMap<u64, (f64, f64)> = BTreeMap::new();
    let causes_head: Vec<String> = CAUSES.iter().map(|c| format!("morts_{c:?}")).collect();
    writeln!(
        csv,
        "jour,an,pop,naissances,morts,{},clans,en_clan,taille_med,taille_max,clans_formes,clans_dissous,clans_absorbes,liens_med,tension_max,paires_tendues,faim_moy,faim_p90,expo_feu,expo_cuivre,techs_vivantes,decouvertes,oublis,troupeaux,tetes,meutes,predateurs,mailles_faune,chunks,tps_jour,tps_30j,rss_mo,morts_nourrissons,morts_enfants,age_med_deces_10a,age_med_vivants,disp_med_km,disp_max_km,tailles_clans,chasse_tetes,marche_h_adulte,noir_dormi,troupeaux_10km,foyers_km_jour,foyer_depart_km,inter_clans_km,huttes_chef,pop_A,pop_B,pop_mixte,morts_A,morts_B,morts_violence_A,morts_violence_B,morts_maladie_A,morts_maladie_B,dist_AB_km,contacts_AB_100m,liens_AB,clans_mixtes,naissances_mixtes,contagions_AB,levees,levees_memoire,levees_retour,foyer_max_km,kcal_cueillette_j,kcal_chasse_j,stock_clans,faim_moy_adultes,sources_bande,sources_bande_max_km,anciens_camps_candidats,f_age,f_enceintes,f_allaitantes,f_sante,f_faim,f_soif,f_sans_homme,f_eligibles",
        causes_head.join(",")
    )
    .unwrap();
    println!("# longue — seed {seed}, scène {scene}, départ jour {start_day}, {n_agents} agents par foyer ; CSV {out}");
    println!("# arrêt : débit < {STOP_TPS} tps sur {WINDOW_DAYS} j, mémoire > {} Mo, ou extinction", stop_rss_kb / 1000);

    let started = std::time::Instant::now();
    let mut window: VecDeque<f64> = VecDeque::new(); // secondes par jour de jeu
    let (mut formed, mut dissolved, mut merged) = (0usize, 0usize, 0usize);
    let mut seen_events = 0usize;
    // Âge au décès : date de naissance des vivants de la veille.
    let mut born: BTreeMap<u64, i64> = BTreeMap::new();
    let mut seen_deaths = 0usize;
    let (mut dead_infants, mut dead_children) = (0usize, 0usize);
    let mut death_ages: VecDeque<(u64, f64)> = VecDeque::new(); // (jour, âge) sur 10 ans
    let mut day = 0u64;
    // [jour, âge, km à la source connue la plus proche, km à la vraie source la
    // plus proche (rayon de 16 chunks, ~2 km), km au camp, jours depuis la dernière
    // levée, en marche] à l'heure d'avant chaque mort de soif.
    let mut parched: BTreeMap<u64, ([f64; 7], String)> = BTreeMap::new();
    let mut thirst_log: Vec<([f64; 7], String)> = Vec::new();
    // Heure de la dernière gorgée de chacun.
    let mut last_drink: BTreeMap<u64, u64> = BTreeMap::new();
    let mut seen_thirst = 0usize;
    // La rencontre des foyers : morts par origine (toutes, violence, maladie),
    // naissances mixtes, contagions d'une origine à l'autre (infections
    // nouvelles du jour dont le malade source est de l'autre origine).
    let mut deaths_by_origin = [[0usize; 3]; 3];
    let mut mixed_births = 0usize;
    let mut cross_contagions = 0usize;
    let mut seen_births = 0usize;
    let mut infected_yesterday: BTreeSet<(u64, usize)> = BTreeSet::new();
    let (mut seen_moves, mut moves_back, mut max_from_start) = (0usize, 0usize, 0.0f64);
    let mut old_camps: BTreeSet<(u64, (i64, i64))> = BTreeSet::new();
    // Kcal acquises cumulées de chacun la veille (par humain : un mort ne doit
    // pas faire baisser la somme du jour).
    let mut kcal_prev: BTreeMap<u64, [f64; 2]> = BTreeMap::new();
    // Le point de référence du jour : le camp du plus grand clan, ou le centre
    // de la population sans clan (troupeaux proches, latitude de la nuit).
    let mut ref_point: (f64, f64) = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
    let reason = loop {
        let t0 = std::time::Instant::now();
        // La chasse, la marche et la nuit (CHA, MAR) : relevées heure par heure.
        let hunted_before = sim.hunted_head;
        let (mut adult_h, mut walk_h, mut dark_h, mut dark_sleep_h) = (0u64, 0u64, 0u64, 0u64);
        for _ in 0..TICKS_PER_DAY {
            sim.step();
            // La soif des bandes mobiles (2026-10-23) : à chaque mort de soif,
            // l'état de l'heure d'avant (relevé pour les seuls très assoiffés).
            for d in &sim.deaths[seen_thirst..] {
                if matches!(d.cause, DeathCause::Dehydration | DeathCause::Starvation | DeathCause::Hypothermia)
                    && let Some(snap) = parched.get(&d.agent.0)
                {
                    let mut snap = snap.clone();
                    snap.1 = format!("{:?},{}", d.cause, snap.1);
                    thirst_log.push(snap);
                }
            }
            seen_thirst = sim.deaths.len();
            let tick = sim.time.tick;
            for (_, (id, b)) in sim.agents.query::<(&AgentId, &Behavior)>().iter() {
                if b.activity == Activity::Drinking {
                    last_drink.insert(id.0, tick);
                }
            }
            // Ce que fait chacun (pour le porteur d'un petit).
            let doing: BTreeMap<u64, (Activity, f32, f32)> = sim
                .agents
                .query::<(&AgentId, &Behavior, &Physiology)>()
                .iter()
                .map(|(_, (id, b, p))| (id.0, (b.activity, p.thirst, p.cold)))
                .collect();
            let camp_of: BTreeMap<u64, ((f64, f64), u64)> = sim
                .clans
                .iter()
                .map(|c| {
                    let last = sim.camp_moves.iter().rev().find(|m| m.clan == c.id.0).map_or(c.founded_tick, |m| m.tick);
                    (c.id.0, (c.home, last))
                })
                .collect();
            if let (Some((a, b)), Some(f)) = (trace_window, trace_log.as_mut())
                && (a..=b).contains(&(day + 1))
            {
                let stock_of: BTreeMap<u64, f32> = sim.clans.iter().map(|c| (c.id.0, c.stock)).collect();
                for (_, (id, pos, p, mem, demo, m, b)) in sim
                    .agents
                    .query::<(&AgentId, &Position, &Physiology, &cairn_sim::Memory, &Demographics, &ClanMembership, &Behavior)>()
                    .iter()
                {
                    let here = (pos.x, pos.y);
                    let km = |s: Option<(i64, i64)>| s.map_or(f64::NAN, |s| tiles_to_km((s.0 as f64 - pos.x).hypot_p(s.1 as f64 - pos.y)));
                    let blocked = mem.blocked.iter().filter(|(_, until)| tick < *until).count();
                    let clan = m.0.map(|c| c.0);
                    let camp_km = clan.and_then(|c| camp_of.get(&c)).map_or(f64::NAN, |(h, _)| tiles_to_km((h.0 - pos.x).hypot_p(h.1 - pos.y)));
                    let stock = clan.and_then(|c| stock_of.get(&c)).copied().unwrap_or(f32::NAN);
                    writeln!(
                        f,
                        "{tick},{},{},{:.2},{},{:.0},{:.0},{:?},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{blocked},{},{camp_km:.2},{stock:.2}",
                        day + 1,
                        id.0,
                        demo.age_years(tick),
                        clan.map_or("-".to_string(), |c| c.to_string()),
                        pos.x,
                        pos.y,
                        b.activity,
                        b.task.map_or("-".to_string(), |t| format!("{:?}", t.kind)),
                        km(b.task.map(|t| t.target)),
                        p.thirst,
                        p.hunger,
                        p.health,
                        km(mem.nearest_known_spring(here)),
                        km(mem.nearest_open_spring(here, tick)),
                        b.stuck_on.map_or(f64::NAN, |s| km(Some(s))),
                    )
                    .unwrap();
                }
            }
            type View = (u64, (f64, f64), Option<(i64, i64)>, f64, Option<u64>, Activity, String);
            let views: Vec<View> = sim
                .agents
                .query::<(&AgentId, &Position, &Physiology, &cairn_sim::Memory, &Demographics, &ClanMembership, &Behavior, &cairn_sim::demography::Kinship)>()
                .iter()
                .filter(|(_, (_, _, p, _, _, _, _, _))| p.health < 0.2)
                .map(|(_, (id, pos, p, mem, demo, m, b, kin))| {
                    let carrier = sim.fosters.get(&id.0).copied().or(kin.mother).filter(|_| demo.is_infant(tick));
                    let carried = carrier.map_or("-".to_string(), |c| {
                        doing.get(&c.0).map_or("mort".to_string(), |(a, t, cold)| format!("{a:?}/soif{t:.2}/froid{cold:.2}"))
                    });
                    let since_drink = last_drink.get(&id.0).map_or(f64::NAN, |&t| (tick - t) as f64);
                    let extra = format!(
                        "{:?},{},{:.2},{:.2},{:.2},{:.2},{since_drink:.0},{carried}",
                        b.activity,
                        b.task.map_or("-".to_string(), |t| format!("{:?}", t.kind)),
                        p.thirst,
                        p.hunger,
                        p.cold,
                        p.health
                    );
                    (id.0, (pos.x, pos.y), mem.nearest_known_spring((pos.x, pos.y)), demo.age_years(tick), m.0.map(|c| c.0), b.activity, extra)
                })
                .collect();
            parched.clear();
            let herds_at: Vec<(f64, f64)> = if views.is_empty() {
                Vec::new()
            } else {
                sim.fauna.query::<(&Herd, &Position)>().iter().map(|(_, (_, p))| (p.x, p.y)).collect()
            };
            let stock_of: BTreeMap<u64, f32> = sim.clans.iter().map(|c| (c.id.0, c.stock)).collect();
            for (id, pos, known, age, clan, act, extra) in views {
                // Ce qui ouvre ou ferme l'accès à la réserve (`brain`, « puiser dans
                // le stock ») : réserve du clan, troupeau à portée de vue (~2 km),
                // fourrage de la tuile.
                let herd_km = herds_at.iter().map(|h| tiles_to_km((h.0 - pos.0).hypot_p(h.1 - pos.1))).fold(f64::INFINITY, f64::min);
                let stock = clan.and_then(|c| stock_of.get(&c)).copied().unwrap_or(f32::NAN);
                let forage = sim.world.tile(pos.0 as i64, pos.1 as i64).biomass;
                let extra = format!("{extra},{stock:.2},{herd_km:.2},{forage}");
                let real = sim.world.nearest_spring((pos.0 as i64, pos.1 as i64), 16);
                let km = |s: Option<(i64, i64)>| s.map_or(f64::NAN, |s| tiles_to_km((s.0 as f64 - pos.0).hypot_p(s.1 as f64 - pos.1)));
                let (camp_km, since_days) = clan.and_then(|c| camp_of.get(&c)).map_or((f64::NAN, f64::NAN), |(h, last)| {
                    (tiles_to_km((h.0 - pos.0).hypot_p(h.1 - pos.1)), tick.saturating_sub(*last) as f64 / TICKS_PER_DAY as f64)
                });
                parched.insert(id, ([tick as f64 / TICKS_PER_DAY as f64, age, km(known), km(real), camp_km, since_days, f64::from(act == Activity::Walking)], extra));
            }
            // La nuit à la latitude du camp courant (pas du point de départ :
            // une bande mobile peut s'en éloigner de centaines de km).
            let dark = sim.climate.light(ref_point.0 as i64, ref_point.1 as i64, sim.time) == 0.0;
            for (_, (demo, behavior)) in sim.agents.query::<(&Demographics, &Behavior)>().iter() {
                if !demo.is_adult(sim.time.tick) {
                    continue;
                }
                adult_h += 1;
                walk_h += u64::from(behavior.activity == Activity::Walking);
                if dark {
                    dark_h += 1;
                    dark_sleep_h += u64::from(behavior.activity == Activity::Sleeping);
                }
            }
        }
        let hunted_day = sim.hunted_head - hunted_before;
        let walk_per_adult = walk_h as f64 / (adult_h as f64 / TICKS_PER_DAY as f64).max(1e-9);
        let dark_slept = dark_sleep_h as f64 / dark_h.max(1) as f64;
        day += 1;
        bord.day(&sim);
        if day % DAYS_PER_YEAR == 0 {
            bord.year(&sim, day / DAYS_PER_YEAR, day, DAYS_PER_YEAR);
        }
        let secs = t0.elapsed().as_secs_f64();
        window.push_back(secs);
        if window.len() > WINDOW_DAYS {
            window.pop_front();
        }
        let tps_day = TICKS_PER_DAY as f64 / secs.max(1e-9);
        let tps_win = (window.len() as f64 * TICKS_PER_DAY as f64) / window.iter().sum::<f64>().max(1e-9);
        let rss_kb = rss_kb();

        for e in &sim.clan_events[seen_events..] {
            match e.kind {
                ClanEventKind::Formed => formed += 1,
                ClanEventKind::Dissolved => dissolved += 1,
                ClanEventKind::Merged { .. } => merged += 1,
            }
        }
        seen_events = sim.clan_events.len();

        for b in &sim.births[seen_births..] {
            let (m, f) = (origin.get(&b.mother.0).copied(), origin.get(&b.father.0).copied());
            let o = match (m, f) {
                (Some(m), Some(f)) if m == f => m,
                (Some(m), None) => m,
                _ => 2,
            };
            mixed_births += usize::from(o == 2);
            origin.insert(b.child.0, o);
        }
        seen_births = sim.births.len();
        for d in &sim.deaths[seen_deaths..] {
            if let Some(&o) = origin.get(&d.agent.0) {
                deaths_by_origin[o as usize][0] += 1;
                deaths_by_origin[o as usize][1] += usize::from(d.cause == DeathCause::Violence);
                deaths_by_origin[o as usize][2] += usize::from(d.cause == DeathCause::Disease);
            }
            if let Some(&b) = born.get(&d.agent.0) {
                let age = (d.tick as i64 - b) as f64 / (360.0 * TICKS_PER_DAY as f64);
                dead_infants += usize::from(age < 3.0);
                dead_children += usize::from(age < 15.0);
                death_ages.push_back((day, age));
            }
        }
        seen_deaths = sim.deaths.len();
        while death_ages.front().is_some_and(|(d, _)| *d + 3600 < day) {
            death_ages.pop_front();
        }
        let mut ages_dead: Vec<f64> = death_ages.iter().map(|(_, a)| *a).collect();
        ages_dead.sort_by(f64::total_cmp);
        born = sim.agents.query::<(&AgentId, &Demographics)>().iter().map(|(_, (id, d))| (id.0, d.born_tick)).collect();
        let mut ages_alive: Vec<f64> =
            sim.agents.query::<&Demographics>().iter().map(|(_, d)| d.age_years(sim.time.tick)).collect();
        ages_alive.sort_by(f64::total_cmp);
        let pts: Vec<(f64, f64)> = sim.agents.query::<&Position>().iter().map(|(_, p)| (p.x, p.y)).collect();
        let n = pts.len().max(1) as f64;
        let c = (pts.iter().map(|p| p.0).sum::<f64>() / n, pts.iter().map(|p| p.1).sum::<f64>() / n);
        let mut dist: Vec<f64> = pts.iter().map(|p| cairn_core::tiles_to_km((p.0 - c.0).hypot_p(p.1 - c.1))).collect();
        dist.sort_by(f64::total_cmp);
        let med = |v: &[f64]| v.get(v.len() / 2).copied().unwrap_or(0.0);

        let pop = sim.population();
        let mut by_cause: BTreeMap<String, usize> = BTreeMap::new();
        for d in &sim.deaths {
            *by_cause.entry(format!("{:?}", d.cause)).or_default() += 1;
        }
        let causes: Vec<String> =
            CAUSES.iter().map(|c| by_cause.get(&format!("{c:?}")).copied().unwrap_or(0).to_string()).collect();

        let mut sizes: Vec<usize> = sim.clans.iter().map(|c| c.members.len()).collect();
        sizes.sort_unstable();
        // Vraie médiane (moyenne des deux du milieu quand le nombre est pair).
        let size_med = match sizes.len() {
            0 => 0.0,
            n if n % 2 == 1 => sizes[n / 2] as f64,
            n => (sizes[n / 2 - 1] + sizes[n / 2]) as f64 / 2.0,
        };
        let sizes_str: Vec<String> = sizes.iter().map(|x| x.to_string()).collect();
        let in_clan = sim.agents.query::<&ClanMembership>().iter().filter(|(_, m)| m.0.is_some()).count();
        let mut degree: BTreeMap<u64, usize> = BTreeMap::new();
        for (&(a, b), &w) in &sim.social.bonds {
            if w >= BOND_THRESHOLD {
                *degree.entry(a).or_default() += 1;
                *degree.entry(b).or_default() += 1;
            }
        }
        let mut links: Vec<usize> = sim
            .clans
            .iter()
            .flat_map(|c| c.members.iter().map(|m| degree.get(&m.0).copied().unwrap_or(0)))
            .collect();
        links.sort_unstable();
        let (mut tension_max, mut tense) = (0.0f32, 0usize);
        for i in 0..sim.clans.len() {
            for j in (i + 1)..sim.clans.len() {
                let t = sim.clan_relations.tension_between(sim.clans[i].id, sim.clans[j].id);
                tension_max = tension_max.max(t);
                tense += usize::from(t >= 0.4);
            }
        }
        let mut hunger: Vec<f32> = sim.agents.query::<&Physiology>().iter().map(|(_, p)| p.hunger).collect();
        hunger.sort_by(f32::total_cmp);
        let hunger_mean = hunger.iter().sum::<f32>() / hunger.len().max(1) as f32;
        let hunger_p90 = hunger.get(hunger.len() * 9 / 10).copied().unwrap_or(0.0);
        let (mut fire, mut copper) = (0usize, 0usize);
        for (_, e) in sim.agents.query::<&Exposures>().iter() {
            fire += usize::from(e.has(Exposure::Fire));
            copper += usize::from(e.has(Exposure::Copper));
        }
        let (mut disc, mut forgot) = (0usize, 0usize);
        for e in &sim.tech_events {
            match e.kind {
                TechEventKind::Discovered => disc += 1,
                TechEventKind::Forgotten => forgot += 1,
            }
        }
        let (heads, predators, herds, packs) = sim.fauna_census();
        let near_herds = sim
            .fauna
            .query::<(&Herd, &Position)>()
            .iter()
            .filter(|(_, (h, p))| h.anchor.is_none() && (p.x - ref_point.0).hypot_p(p.y - ref_point.1) < km_to_tiles(10.0))
            .count();
        let side = km_to_tiles(ZONE_KM);
        let zones: BTreeSet<(i64, i64)> = sim
            .fauna
            .query::<(&Herd, &Position)>()
            .iter()
            .map(|(_, (_, p))| ((p.x / side).floor() as i64, (p.y / side).floor() as i64))
            .collect();

        {
            let flows = std::mem::take(&mut sim.fauna_flows);
            bord.flows(&flows);
            if day % 30 == 0 {
                let trail_pts: usize = sim.herd_trails.iter().map(|(_, t)| t.len()).sum();
                let mut m = [0usize; 5];
                for (_, mem) in sim.agents.query::<&cairn_sim::Memory>().iter() {
                    m[0] += mem.springs.len();
                    m[1] += mem.spring_seen.len();
                    m[2] += mem.known.len();
                    m[3] += mem.places.len();
                    m[4] += mem.blocked.len();
                }
                let rs = sim.rangeland.debug_lens();
                eprintln!("MEM2 jour {day} memoires {m:?} paturages {rs:?} chronique {} morts {} naissances {} nuits {} levees {}", sim.chronicle.len(), sim.deaths.len(), sim.births.len(), sim.camp_nights.len(), sim.camp_moves.len());
                eprintln!("MEM jour {day} {} rss {} monde {:?} faune {} pistes {}/{} champ {:?} paturages {}", tas::resume(), rss_kb / 1000, sim.world.cache_lens(), sim.fauna.len(), sim.herd_trails.len(), trail_pts, sim.fauna_field.len(), sim.rangeland.len());
            }
            for a in std::mem::take(&mut sim.abandons) {
                writeln!(
                    abandon_log,
                    "{},{},{},{:.1},{:.2},{},{:.2}",
                    a.tick,
                    a.born,
                    a.origin,
                    a.population,
                    tiles_to_km(a.nearest_human),
                    u8::from(a.nearest_in_clan),
                    tiles_to_km(a.nearest_home)
                )
                .unwrap();
            }
            let humans: Vec<(f64, f64)> = sim.agents.query::<&Position>().iter().map(|(_, p)| (p.x, p.y)).collect();
            let r = sim.fauna_reach;
            let side = cairn_sim::fauna::RANGE_ZONE_TILES;
            let mut perimeter: BTreeSet<(i64, i64)> = BTreeSet::new();
            for h in &humans {
                let (z0, z1) = (((h.0 - r) / side).floor() as i64, ((h.0 + r) / side).floor() as i64);
                let (w0, w1) = (((h.1 - r) / side).floor() as i64, ((h.1 + r) / side).floor() as i64);
                for zx in z0..=z1 {
                    for zy in w0..=w1 {
                        let c = ((zx as f64 + 0.5) * side, (zy as f64 + 0.5) * side);
                        if (c.0 - h.0).hypot_p(c.1 - h.1) <= r {
                            perimeter.insert((zx, zy));
                        }
                    }
                }
            }
            let production: f64 = perimeter.iter().map(|&z| f64::from(sim.rangeland.production(sim.world.worldgen(), z))).sum();
            let (mut demand, mut sat, mut weight, mut near45, mut near10) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for (_, (h, p)) in sim.fauna.query::<(&Herd, &Position)>().iter() {
                let pop = f64::from(h.population);
                if perimeter.contains(&cairn_sim::fauna::range_zone((p.x, p.y))) {
                    demand += pop * f64::from(h.species.daily_ration_kg());
                }
                sat += pop * f64::from(h.satiation);
                weight += pop;
                let d = (p.x - ref_point.0).hypot_p(p.y - ref_point.1);
                if d < km_to_tiles(4.5) {
                    near45 += pop;
                }
                if d < km_to_tiles(10.0) {
                    near10 += pop;
                }
            }
            writeln!(
                fauna_log,
                "{day},{heads:.1},{herds},{predators:.1},{packs},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.1},{:.1},{},{production:.0},{demand:.0},{:.3},{near45:.0},{near10:.0},{:.2},{:.2},{:.1},{:.1},{:.2}",
                flows.growth,
                flows.predation,
                flows.hunted,
                flows.taken,
                flows.dissolved,
                flows.abandoned,
                flows.immigrated,
                flows.predators_immigrated,
                perimeter.len(),
                if weight > 0.0 { sat / weight } else { 0.0 },
                flows.slept,
                flows.woke,
                sim.fauna_field.dormant_heads(),
                sim.fauna_field.flows.created,
                sim.fauna_field.flows.grown,
            )
            .unwrap();
        }

        // MAR-6b : le chemin des foyers de clan depuis hier (km, somme sur les
        // clans), la distance médiane des foyers au point de départ, la plus
        // petite distance entre deux foyers, et les huttes du chef debout.
        let mut camp_step_km = 0.0;
        for c in &sim.clans {
            if let Some(p) = camp_prev.get(&c.id.0) {
                camp_step_km += tiles_to_km((p.0 - c.home.0).hypot_p(p.1 - c.home.1));
            }
        }
        camp_prev = sim.clans.iter().map(|c| (c.id.0, c.home)).collect();
        let mut from_start: Vec<f64> = sim
            .clans
            .iter()
            .map(|c| tiles_to_km((c.home.0 - home.0 as f64).hypot_p(c.home.1 - home.1 as f64)))
            .collect();
        from_start.sort_by(f64::total_cmp);
        let mut inter = f64::NAN;
        for i in 0..sim.clans.len() {
            for j in (i + 1)..sim.clans.len() {
                let (a, b) = (sim.clans[i].home, sim.clans[j].home);
                let d = tiles_to_km((a.0 - b.0).hypot_p(a.1 - b.1));
                if inter.is_nan() || d < inter {
                    inter = d;
                }
            }
        }
        let chief_huts = sim.structures.iter().filter(|s| s.kind == cairn_sim::StructureKind::ChiefHut).count();

        // La rencontre des foyers.
        let people: Vec<(u64, u8, (f64, f64))> = sim
            .agents
            .query::<(&AgentId, &Position)>()
            .iter()
            .map(|(_, (id, p))| (id.0, origin.get(&id.0).copied().unwrap_or(2), (p.x, p.y)))
            .collect();
        let mut pop_by = [0usize; 3];
        let mut centre = [(0.0, 0.0); 2];
        for (_, o, p) in &people {
            pop_by[*o as usize] += 1;
            if *o < 2 {
                centre[*o as usize].0 += p.0;
                centre[*o as usize].1 += p.1;
            }
        }
        let dist_ab = if pop_by[0] > 0 && pop_by[1] > 0 {
            let a = (centre[0].0 / pop_by[0] as f64, centre[0].1 / pop_by[0] as f64);
            let b = (centre[1].0 / pop_by[1] as f64, centre[1].1 / pop_by[1] as f64);
            tiles_to_km((a.0 - b.0).hypot_p(a.1 - b.1))
        } else {
            f64::NAN
        };
        let r100 = km_to_tiles(0.1);
        let mut contacts_ab = 0usize;
        for (i, (_, oa, pa)) in people.iter().enumerate() {
            for (_, ob, pb) in &people[i + 1..] {
                if (*oa, *ob) != (0, 1) && (*oa, *ob) != (1, 0) {
                    continue;
                }
                contacts_ab += usize::from((pa.0 - pb.0).hypot_p(pa.1 - pb.1) <= r100);
            }
        }
        let origin_of = |id: u64| origin.get(&id).copied().unwrap_or(2);
        let links_ab = sim
            .social
            .bonds
            .iter()
            .filter(|&(&(a, b), &w)| {
                w >= BOND_THRESHOLD && {
                    let (oa, ob) = (origin_of(a), origin_of(b));
                    oa != ob && oa < 2 && ob < 2
                }
            })
            .count();
        let mixed_clans = sim
            .clans
            .iter()
            .filter(|c| {
                let o: BTreeSet<u8> = c.members.iter().map(|m| origin_of(m.0)).collect();
                o.contains(&0) && o.contains(&1) || o.contains(&2) && o.len() > 1
            })
            .count();
        let mut infected_today = BTreeSet::new();
        for (_, (id, ill)) in sim.agents.query::<(&AgentId, &cairn_sim::Illness)>().iter() {
            for (route, inf) in ill.active.iter().enumerate() {
                let Some(inf) = inf else { continue };
                infected_today.insert((id.0, route));
                if !infected_yesterday.contains(&(id.0, route))
                    && let Some(src) = inf.source
                    && origin_of(src.0) != origin_of(id.0)
                {
                    cross_contagions += 1;
                }
            }
        }
        infected_yesterday = infected_today;
        // La faim d'hiver (2026-10-23) : kcal acquises du jour par activité
        // (toute la population), réserve des clans, faim moyenne des adultes.
        let kcal_now: BTreeMap<u64, [f64; 2]> = sim
            .agents
            .query::<(&AgentId, &cairn_sim::yields::Yields)>()
            .iter()
            .map(|(_, (id, y))| (id.0, [y.kcal[0], y.kcal[1]]))
            .collect();
        let (mut gather_day, mut hunt_day) = (0.0f64, 0.0f64);
        for (id, k) in &kcal_now {
            let before = kcal_prev.get(id).copied().unwrap_or([0.0; 2]);
            gather_day += k[0] - before[0];
            hunt_day += k[1] - before[1];
        }
        kcal_prev = kcal_now;
        ref_point = sim.clans.iter().max_by_key(|c| (c.members.len(), std::cmp::Reverse(c.id.0))).map_or(c, |cl| cl.home);
        let stock_total: f32 = sim.clans.iter().map(|c| c.stock).sum();
        let (hs, hn) = sim
            .agents
            .query::<(&Demographics, &Physiology)>()
            .iter()
            .filter(|(_, (d, _))| d.is_adult(sim.time.tick))
            .fold((0.0f32, 0u32), |a, (_, (_, p))| (a.0 + p.hunger, a.1 + 1));
        let hunger_adults = hs / hn.max(1) as f32;
        // MAR-6b + MEM-3 : levées vers un lieu de 2 km qui a déjà été un camp
        // du même clan ; plus grande distance d'un foyer au départ.
        for m in &sim.camp_moves[seen_moves..] {
            old_camps.insert((m.clan, cairn_sim::memory::place_of(m.from)));
            moves_back += usize::from(old_camps.contains(&(m.clan, cairn_sim::memory::place_of(m.to))));
            old_camps.insert((m.clan, cairn_sim::memory::place_of(m.to)));
        }
        for m in &sim.camp_moves[seen_moves..] {
            writeln!(
                camps_log,
                "{},{},{:.3},{:.3},{:.3},{:.3},{},{:.1},{:.3}",
                m.tick,
                m.clan,
                tiles_to_km(m.from.0),
                tiles_to_km(m.from.1),
                tiles_to_km(m.to.0),
                tiles_to_km(m.to.1),
                u8::from(m.chosen_known),
                m.remembered,
                m.day
            )
            .unwrap();
        }
        seen_moves = sim.camp_moves.len();
        for n in &sim.camp_nights[seen_nights..] {
            writeln!(
                nights_log,
                "{},{},{},{:.1},{:.1},{:.1},{},{:.1},{:.1},{:.1},{:.3},{},{},{},{},{},{}",
                n.tick, n.clan, u8::from(n.moved), n.here, n.here_long, n.here_radius, n.known, n.best, n.second,
                n.best_h, n.best_hunt, u8::from(n.best_worked), u8::from(n.alt_long), u8::from(n.alt_radius),
                u8::from(n.alt_nohunt), u8::from(n.alt_worked), u8::from(n.alt_margin)
            )
            .unwrap();
        }
        seen_nights = sim.camp_nights.len();
        // MAR-6d : ce que sait la bande la plus nombreuse de ses sources — combien,
        // jusqu'où, et combien de ses anciens camps restent candidats (une source
        // connue dans le lieu de 2 km d'un camp quitté).
        let (band_springs, band_springs_max_km, old_candidates) = match sim
            .clans
            .iter()
            .max_by_key(|c| (c.members.len(), std::cmp::Reverse(c.id.0)))
        {
            Some(big) => {
                let mut springs: BTreeSet<(i64, i64)> = BTreeSet::new();
                for (_, (membership, mem)) in sim.agents.query::<(&ClanMembership, &cairn_sim::Memory)>().iter() {
                    if membership.0 == Some(big.id) {
                        springs.extend(mem.springs.iter().copied());
                    }
                }
                let at = |s: &(i64, i64)| (s.0 as f64 + 0.5, s.1 as f64 + 0.5);
                let far = springs
                    .iter()
                    .map(|s| tiles_to_km((at(s).0 - big.home.0).hypot_p(at(s).1 - big.home.1)))
                    .fold(0.0f64, f64::max);
                let here = cairn_sim::memory::place_of(big.home);
                let spring_places: BTreeSet<(i64, i64)> = springs.iter().map(|s| cairn_sim::memory::place_of(at(s))).collect();
                let candidates = old_camps
                    .iter()
                    .filter(|(clan, place)| *clan == big.id.0 && *place != here && spring_places.contains(place))
                    .count();
                (springs.len(), far, candidates)
            }
            None => (0, 0.0, 0),
        };
        // MAR-6d : la natalité, porte par porte (les gardes de
        // `demography::daily`, relues sans rien écrire) — pour chaque femme en
        // âge de concevoir, la première porte qui la retient ce jour.
        let natal = {
            use cairn_sim::demography::{FEMALE_FERTILE_YEARS, Kinship, MALE_FERTILE_YEARS, MATE_RADIUS_TILES};
            let tick = sim.time.tick;
            let mut nursing: BTreeSet<u64> = BTreeSet::new();
            let mut males: Vec<(f64, f64)> = Vec::new();
            for (_, (demo, kin, pos, phys)) in sim.agents.query::<(&Demographics, &Kinship, &Position, &Physiology)>().iter() {
                if demo.is_infant(tick) && let Some(m) = kin.mother {
                    nursing.insert(m.0);
                }
                if demo.sex == cairn_sim::Sex::Male && MALE_FERTILE_YEARS.contains(&demo.age_years(tick)) && phys.health > 0.3 {
                    males.push((pos.x, pos.y));
                }
            }
            let mut n = [0u32; 8];
            for (_, (id, demo, pos, phys)) in sim.agents.query::<(&AgentId, &Demographics, &Position, &Physiology)>().iter() {
                if demo.sex != cairn_sim::Sex::Female || !FEMALE_FERTILE_YEARS.contains(&demo.age_years(tick)) {
                    continue;
                }
                n[0] += 1;
                let gate = if demo.pregnancy.is_some() { 1 }
                    else if nursing.contains(&id.0) { 2 }
                    else if phys.health <= 0.6 { 3 }
                    else if phys.hunger >= 0.85 { 4 }
                    else if phys.thirst >= 0.9 { 5 }
                    else if !males.iter().any(|m| (pos.x - m.0).powi_p(2) + (pos.y - m.1).powi_p(2) <= MATE_RADIUS_TILES * MATE_RADIUS_TILES) { 6 }
                    else { 7 };
                n[gate] += 1;
            }
            n
        };
        for c in &sim.clans {
            max_from_start = max_from_start.max(tiles_to_km((c.home.0 - home.0 as f64).hypot_p(c.home.1 - home.1 as f64)));
        }
        writeln!(
            csv,
            "{day},{:.3},{pop},{},{},{},{},{in_clan},{},{},{formed},{dissolved},{merged},{},{tension_max:.3},{tense},{hunger_mean:.3},{hunger_p90:.3},{fire},{copper},{},{disc},{forgot},{herds},{heads:.0},{packs},{predators:.0},{},{},{tps_day:.1},{tps_win:.1},{},{dead_infants},{dead_children},{:.1},{:.1},{:.2},{:.2},{},{hunted_day:.2},{walk_per_adult:.2},{dark_slept:.3},{near_herds},{camp_step_km:.3},{:.2},{inter:.2},{chief_huts},{},{},{},{},{},{},{},{},{},{dist_ab:.2},{contacts_ab},{links_ab},{mixed_clans},{mixed_births},{cross_contagions},{},{},{moves_back},{max_from_start:.2},{gather_day:.0},{hunt_day:.0},{stock_total:.1},{hunger_adults:.3},{band_springs},{band_springs_max_km:.2},{old_candidates},{},{},{},{},{},{},{},{}",
            day as f64 / 360.0,
            sim.births.len(),
            sim.deaths.len(),
            causes.join(","),
            sim.clans.len(),
            size_med,
            sizes.last().copied().unwrap_or(0),
            links.get(links.len() / 2).copied().unwrap_or(0),
            sim.known_techs.len(),
            zones.len(),
            sim.world.loaded(),
            rss_kb / 1000,
            med(&ages_dead),
            med(&ages_alive),
            med(&dist),
            dist.last().copied().unwrap_or(0.0),
            sizes_str.join(";"),
            from_start.get(from_start.len() / 2).copied().unwrap_or(f64::NAN),
            pop_by[0],
            pop_by[1],
            pop_by[2],
            deaths_by_origin[0][0],
            deaths_by_origin[1][0],
            deaths_by_origin[0][1],
            deaths_by_origin[1][1],
            deaths_by_origin[0][2],
            deaths_by_origin[1][2],
            sim.camp_moves.len(),
            sim.camp_moves.iter().filter(|m| m.chosen_known).count(),
            natal[0], natal[1], natal[2], natal[3], natal[4], natal[5], natal[6], natal[7],
        )
        .unwrap();
        csv.flush().unwrap();

        if day % DAYS_PER_YEAR == 0 {
            let techs: Vec<String> =
                sim.known_techs.iter().map(|t| sim.tech_tree.get(*t).name.clone()).collect();
            println!(
                "an {:>3} · {:>5.1} h · pop {pop} (nés {}, morts {}) · clans {} (méd. {}) · techs {:?} · faune {herds} trp / {heads:.0} têtes, {packs} meutes · tps 30 j {tps_win:.1} · {} Mo",
                day / DAYS_PER_YEAR,
                started.elapsed().as_secs_f64() / 3600.0,
                sim.births.len(),
                sim.deaths.len(),
                sim.clans.len(),
                sizes.get(sizes.len() / 2).copied().unwrap_or(0),
                techs,
                rss_kb / 1000,
            );
            if homes.len() == 2 {
                println!(
                    "       foyers : A {} · B {} · mixtes {} · écart {dist_ab:.1} km · contacts à 100 m {contacts_ab} · liens A-B {links_ab} · clans mixtes {mixed_clans} · contagions A↔B {cross_contagions} · violence A {} / B {}",
                    pop_by[0], pop_by[1], pop_by[2], deaths_by_origin[0][1], deaths_by_origin[1][1],
                );
            }
        }
        // P9 (session web) : profil par phase tous les `LONGUE_PROFIL_JOURS` jours, remis à zéro.
        #[cfg(feature = "profile")]
        if let Some(n) = std::env::var("LONGUE_PROFIL_JOURS").ok().and_then(|v| v.parse::<u64>().ok())
            && n > 0
            && day % n == 0
        {
            println!("PROFIL jours {}-{day} · pop {pop}", day.saturating_sub(n));
            print!("{}", sim.prof.report());
            sim.prof = Default::default();
        }
        if pop == 0 {
            break "extinction de la population";
        }
        if window.len() == WINDOW_DAYS && tps_win < STOP_TPS {
            break "débit sous le seuil";
        }
        if rss_kb > stop_rss_kb {
            break "mémoire au-delà du seuil";
        }
        if horizon_days.is_some_and(|h| day >= h) {
            break "horizon atteint";
        }
    };
    if day % DAYS_PER_YEAR != 0 {
        bord.year(&sim, day / DAYS_PER_YEAR + 1, day, day % DAYS_PER_YEAR);
    }
    println!(
        "ARRÊT au jour {day} (an {:.2}) après {:.1} h : {reason}",
        day as f64 / 360.0,
        started.elapsed().as_secs_f64() / 3600.0
    );
    // Où passe le temps, par phase (sous la feature `profile`).
    #[cfg(feature = "profile")]
    {
        print!("{}", sim.prof.report());
        // Dans la phase des troupeaux : fuite, pâture, broutage, satiété (ms),
        // et les chunks qu'ils font régénérer.
        let h: Vec<u64> = cairn_sim::fauna::HERD_PROF.iter().map(|a| a.load(std::sync::atomic::Ordering::Relaxed) / 1_000_000).collect();
        println!("troupeaux (ms) : fuite {} · pâture {} · broutage {} · satiété {} ; chunks régénérés par eux {:?}", h[0], h[1], h[2], h[3], sim.prof.counts.get("4d regen"));
    }
    let mut log = std::fs::File::create(format!("{out}.morts.csv")).expect("journal des morts lentes");
    writeln!(log, "jour,age,km_source_connue,km_source_reelle,km_camp,jours_depuis_levee,en_marche,cause,activite,tache,soif,faim,froid,sante,h_depuis_gorgee,porteur,stock_clan,km_troupeau,fourrage_tuile").unwrap();
    for (r, extra) in &thirst_log {
        writeln!(log, "{:.2},{:.2},{:.2},{:.2},{:.2},{:.1},{},{extra}", r[0], r[1], r[2], r[3], r[4], r[5], r[6]).unwrap();
    }
}

/// Mémoire résidente du processus, en ko (`/proc/self/status`, Linux).

// Observation de la mémoire (CHA-5) : octets et blocs vivants par classe de
// taille (puissances de deux), comptés à l'allocation et à la libération.
mod tas {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
    pub static BYTES: [AtomicI64; 40] = [const { AtomicI64::new(0) }; 40];
    pub static COUNT: [AtomicI64; 40] = [const { AtomicI64::new(0) }; 40];
    fn class(n: usize) -> usize { (usize::BITS - n.max(1).leading_zeros()) as usize }
    pub struct Compte;
    unsafe impl GlobalAlloc for Compte {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            let c = class(l.size());
            BYTES[c].fetch_add(l.size() as i64, Relaxed);
            COUNT[c].fetch_add(1, Relaxed);
            unsafe { System.alloc(l) }
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            let c = class(l.size());
            BYTES[c].fetch_sub(l.size() as i64, Relaxed);
            COUNT[c].fetch_sub(1, Relaxed);
            unsafe { System.dealloc(p, l) }
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
            let (a, b) = (class(l.size()), class(n));
            BYTES[a].fetch_sub(l.size() as i64, Relaxed);
            COUNT[a].fetch_sub(1, Relaxed);
            BYTES[b].fetch_add(n as i64, Relaxed);
            COUNT[b].fetch_add(1, Relaxed);
            unsafe { System.realloc(p, l, n) }
        }
    }
    /// Les classes qui pèsent plus de 10 Mo : (taille max, Mo, blocs).
    pub fn resume() -> String {
        let mut s = String::new();
        let mut total = 0i64;
        for c in 0..40 {
            let b = BYTES[c].load(Relaxed);
            total += b;
            if b > 10_000_000 {
                s += &format!(" ≤{}:{}Mo/{}", 1u64 << c, b / 1_000_000, COUNT[c].load(Relaxed));
            }
        }
        format!("tas {} Mo{s}", total / 1_000_000)
    }
}
#[global_allocator]
static TAS: tas::Compte = tas::Compte;

fn rss_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS"))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        })
        .unwrap_or(0)
}

/// La run au bord (AGR, pré-mortem de la run longue au bord, 2026-11-24) : ce
/// que fait le bord de l'île, relevé chaque jour et écrit chaque année dans
/// `<out>.bord.csv`, et l'état de chaque maille du domaine chaque année dans
/// `<out>.domaine.csv` (le témoin du feu naturel, FNA). Observation seule :
/// lit le champ, le pâturage, les clans, les troupeaux et les feux.
struct Bord {
    land: cairn_worldgen::Land,
    domain: cairn_sim::field::Domain,
    year_log: std::fs::File,
    dom_log: std::fs::File,
    // Les camps : plus petite distance au bord, nuits de clan, nuits à moins de 10 km.
    camp_min_km: f64,
    clan_nights: u64,
    clan_nights_10: u64,
    // Troupeaux sauvages vivants à moins de 2 km du bord, sommés sur les jours.
    herds_edge: u64,
    herds_all: u64,
    // Les sommeils : mailles passées de vivantes à dormantes, par maille.
    live_prev: BTreeSet<(i64, i64)>,
    sleeps: BTreeMap<(i64, i64), u32>,
    live_outside_max: usize,
    // Extinctions dans une maille restée dormante : espèces de la veille (masque).
    species_prev: BTreeMap<(i64, i64), u32>,
    extinctions: u64,
    // Immigration de meutes : tirages, refus en mer, sur un sol infranchissable, près d'une meute.
    pack: [f64; 4],
    // Le fourrage sur pied de chaque maille : plus petit et plus grand de l'année.
    stock_range: BTreeMap<(i64, i64), (f32, f32)>,
    // Les feux : vus la veille (position, plus grand rayon), départs, km² brûlés.
    fires: BTreeMap<(u64, u64), f64>,
    fire_starts: u64,
    burned_km2: f64,
}

impl Bord {
    fn new(sim: &Sim, out: &str) -> Self {
        let land = sim.world.worldgen().land().expect("la scène de référence a un domaine");
        let domain = sim.fauna_field.domain().expect("domaine");
        let mut year_log = std::fs::File::create(format!("{out}.bord.csv")).expect("journal du bord");
        writeln!(
            year_log,
            "an,jour,camp_bord_min_km,nuits_clan,nuits_clan_10km,troupeaux_vivants_2km_moy,troupeaux_vivants_moy,sommeils,sommeils_max_maille,mailles_sommeil,vivantes_hors_domaine_max,extinctions_dormantes,meutes_tirages,meutes_refus_mer,meutes_refus_sol,meutes_refus_meute,feux_departs,feux_km2"
        )
        .unwrap();
        let mut dom_log = std::fs::File::create(format!("{out}.domaine.csv")).expect("état du domaine");
        writeln!(dom_log, "an,zx,zy,vivante,fourrage_kg,fourrage_min,fourrage_max,tetes").unwrap();
        println!(
            "# domaine : tuiles x [{}, {}) y [{}, {}) ; mailles {:?} côté {}",
            land.x0, land.x1, land.y0, land.y1, domain.min, domain.side
        );
        Bord {
            land,
            domain,
            year_log,
            dom_log,
            camp_min_km: f64::INFINITY,
            clan_nights: 0,
            clan_nights_10: 0,
            herds_edge: 0,
            herds_all: 0,
            live_prev: sim.fauna_field.live_zones().copied().collect(),
            sleeps: BTreeMap::new(),
            live_outside_max: 0,
            species_prev: BTreeMap::new(),
            extinctions: 0,
            pack: [0.0; 4],
            stock_range: BTreeMap::new(),
            fires: BTreeMap::new(),
            fire_starts: 0,
            burned_km2: 0.0,
        }
    }

    /// Distance au bord de l'île (km), Tchebychev au carré des terres.
    fn edge_km(&self, x: f64, y: f64) -> f64 {
        let l = &self.land;
        let d = (x - l.x0 as f64).min(l.x1 as f64 - x).min(y - l.y0 as f64).min(l.y1 as f64 - y);
        tiles_to_km(d)
    }

    fn flows(&mut self, f: &cairn_sim::fauna::FaunaFlows) {
        self.pack[0] += f.pack_draws;
        self.pack[1] += f.pack_refused_sea;
        self.pack[2] += f.pack_refused_ground;
        self.pack[3] += f.pack_refused_pack;
    }

    fn mask(herds: &[Herd]) -> u32 {
        herds.iter().filter(|h| h.population > 0.0).fold(0, |m, h| m | 1 << (h.species as u32))
    }

    fn day(&mut self, sim: &Sim) {
        for c in &sim.clans {
            let d = self.edge_km(c.home.0, c.home.1);
            self.camp_min_km = self.camp_min_km.min(d);
            self.clan_nights += 1;
            self.clan_nights_10 += u64::from(d < 10.0);
        }
        for (_, (h, p)) in sim.fauna.query::<(&Herd, &Position)>().iter() {
            if h.anchor.is_none() {
                self.herds_all += 1;
                self.herds_edge += u64::from(self.edge_km(p.x, p.y) < 2.0);
            }
        }
        let live: BTreeSet<(i64, i64)> = sim.fauna_field.live_zones().copied().collect();
        for z in self.live_prev.difference(&live) {
            *self.sleeps.entry(*z).or_default() += 1;
        }
        self.live_outside_max = self.live_outside_max.max(live.iter().filter(|&&z| !self.domain.contains(z)).count());
        self.live_prev = live;
        let mut species = BTreeMap::new();
        for (z, d) in sim.fauna_field.dormant_zones() {
            let m = Self::mask(&d.herds);
            if let Some(prev) = self.species_prev.get(z) {
                self.extinctions += u64::from((prev & !m).count_ones());
            }
            species.insert(*z, m);
            let kg = d.stock[0] + d.stock[1];
            let r = self.stock_range.entry(*z).or_insert((kg, kg));
            *r = (r.0.min(kg), r.1.max(kg));
        }
        self.species_prev = species;
        for (z, &(kg, _)) in sim.rangeland.stocks() {
            let kg = kg[0] + kg[1];
            let r = self.stock_range.entry(*z).or_insert((kg, kg));
            *r = (r.0.min(kg), r.1.max(kg));
        }
        let mut fires = BTreeMap::new();
        for f in &sim.fires {
            let key = (f.pos.0.to_bits(), f.pos.1.to_bits());
            let r = self.fires.get(&key).copied().unwrap_or_else(|| {
                self.fire_starts += 1;
                0.0
            });
            fires.insert(key, r.max(f.radius));
        }
        for (k, r) in &self.fires {
            if !fires.contains_key(k) {
                self.burned_km2 += std::f64::consts::PI * tiles_to_km(*r) * tiles_to_km(*r);
            }
        }
        self.fires = fires;
    }

    /// La ligne de l'an `year` (jusqu'au jour `day`), l'état du domaine, puis
    /// la remise à zéro des cumuls de l'an.
    fn year(&mut self, sim: &Sim, year: u64, day: u64, days: u64) {
        let total: u32 = self.sleeps.values().sum();
        let max = self.sleeps.values().max().copied().unwrap_or(0);
        let per_day = |n: u64| n as f64 / days.max(1) as f64;
        writeln!(
            self.year_log,
            "{year},{day},{:.2},{},{},{:.2},{:.2},{total},{max},{},{},{},{},{},{},{},{},{:.4}",
            self.camp_min_km,
            self.clan_nights,
            self.clan_nights_10,
            per_day(self.herds_edge),
            per_day(self.herds_all),
            self.sleeps.len(),
            self.live_outside_max,
            self.extinctions,
            self.pack[0],
            self.pack[1],
            self.pack[2],
            self.pack[3],
            self.fire_starts,
            self.burned_km2,
        )
        .unwrap();
        self.year_log.flush().unwrap();
        // L'état de chaque maille : dormante (comptes du champ) ou vivante
        // (troupeaux sauvages, fourrage du pâturage).
        let mut live_heads: BTreeMap<(i64, i64), BTreeMap<String, f32>> = BTreeMap::new();
        for (_, (h, p)) in sim.fauna.query::<(&Herd, &Position)>().iter() {
            if h.anchor.is_none() {
                let z = cairn_sim::fauna::range_zone((p.x, p.y));
                *live_heads.entry(z).or_default().entry(format!("{:?}", h.species)).or_default() += h.population;
            }
        }
        let live_stock: BTreeMap<(i64, i64), f32> = sim.rangeland.stocks().map(|(z, &(kg, _))| (*z, kg[0] + kg[1])).collect();
        for z in self.domain.zones() {
            let (alive, kg, heads) = match sim.fauna_field.dormant(z) {
                Some(d) => {
                    let heads: Vec<String> = d.herds.iter().map(|h| format!("{:?}:{:.1}", h.species, h.population)).collect();
                    (0, Some(d.stock[0] + d.stock[1]), heads.join(";"))
                }
                None => {
                    let heads: Vec<String> = live_heads
                        .get(&z)
                        .map(|m| m.iter().map(|(s, n)| format!("{s}:{n:.1}")).collect())
                        .unwrap_or_default();
                    (1, live_stock.get(&z).copied(), heads.join(";"))
                }
            };
            let (lo, hi) = self.stock_range.get(&z).copied().unwrap_or((f32::NAN, f32::NAN));
            let kg = kg.map_or(String::new(), |k| format!("{k:.0}"));
            writeln!(self.dom_log, "{year},{},{},{alive},{kg},{lo:.0},{hi:.0},{heads}", z.0, z.1).unwrap();
        }
        self.dom_log.flush().unwrap();
        self.camp_min_km = f64::INFINITY;
        (self.clan_nights, self.clan_nights_10, self.herds_edge, self.herds_all) = (0, 0, 0, 0);
        self.sleeps.clear();
        self.live_outside_max = 0;
        self.extinctions = 0;
        self.pack = [0.0; 4];
        self.stock_range.clear();
        (self.fire_starts, self.burned_km2) = (0, 0.0);
    }
}
