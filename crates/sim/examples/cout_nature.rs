//! P12 M3 — le coût de la nature éveillée, sans humains (`docs/domaines/performance/chantiers/COUT.md`).
//!
//! Un carré de `côté` km autour du foyer tempéré de la scène de référence : `SITE_HEADS` têtes tous les
//! 1,5 km sur toute tuile praticable portant de l'herbe (comme `cap_nature`), une meute par ~200 km²,
//! une boîte d'aire égale dont la faune ne sort pas, aucune immigration, aucun humain (le champ ne
//! s'endort donc jamais : toute la faune du carré reste éveillée). Après une mise en route, le profil
//! par phase (feature `profile`) est relevé, regroupé par modèle et ramené au km² de terre peuplée
//! (sites posés × 2,25 km²) et au km² chargé (chunks résidents).
//!
//! Lecture seule : rien de ce qu'il relève ne touche la trajectoire.
//!
//! `cargo run --release -p cairn-sim --features profile --example cout_nature -- [seed] [côté km] [jours de mise en route] [jours mesurés] [jour de départ] [km² par meute]`

use cairn_core::Portable;

use cairn_core::{TICKS_PER_DAY, WorldSeed, km_to_tiles};
use cairn_sim::fauna::{self, Herd, Pack};
use cairn_sim::{Sim, scenario};

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let side_km: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(10.0);
    let warm_days: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(10);
    let days: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(20);
    let start_day: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(135);
    // km² par meute (M3 : 200 ; L50 à l'équilibre en forêt : 50 à 65).
    let km2_per_pack: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(200.0);

    let mut sim = Sim::new(WorldSeed(seed), scenario::REFERENCE_CAPACITY);
    scenario::start_on_day(&mut sim, start_day);
    sim.allow_fauna_immigration = false;
    let home = scenario::reference_home(&mut sim, false, scenario::reference_seed_point());
    let span = km_to_tiles(side_km);
    let (x0, y0) = (home.0 as f64 - span / 2.0, home.1 as f64 - span / 2.0);
    let center = (home.0 as f64, home.1 as f64);

    let pas = km_to_tiles(1.5);
    let mut sites = 0usize;
    let mut gy = y0 + pas / 2.0;
    while gy < y0 + span {
        let mut gx = x0 + pas / 2.0;
        while gx < x0 + span {
            let tile = sim.world.tile(gx as i64, gy as i64);
            if tile.is_walkable() && tile.biomass > 0 {
                sim.spawn_heads(gx, gy, fauna::SITE_HEADS);
                sites += 1;
            }
            gx += pas;
        }
        gy += pas;
    }
    sim.fauna_box = Some((center, span / std::f64::consts::PI.sqrt()));
    let n_packs = (side_km * side_km / km2_per_pack).round().max(1.0) as usize;
    for k in 0..n_packs {
        let r = 0.45 * span * ((k as f64 + 0.5) / n_packs as f64).sqrt();
        let a = k as f64 * 2.399_963;
        let (x, y) = (center.0 + a.cos_p() * r, center.1 + a.sin_p() * r);
        if sim.world.tile(x as i64, y as i64).is_walkable() {
            sim.spawn_pack(x, y, fauna::PACK_START);
        }
    }
    let land_km2 = sites as f64 * 2.25;

    let t_warm = std::time::Instant::now();
    for _ in 0..warm_days * TICKS_PER_DAY {
        sim.step();
    }
    let warm_s = t_warm.elapsed().as_secs_f64();
    #[cfg(feature = "profile")]
    {
        sim.prof = Default::default();
        for a in fauna::HERD_PROF.iter().chain(fauna::HERD_DETAIL.iter()) {
            a.store(0, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let evicted0 = sim.world.evicted;
    let (mut wall_ns, mut beast_h, mut herd_h, mut chunk_h) = (0u128, 0f64, 0f64, 0f64);
    // VOA, contre-lecture point 1 : la part des troupeaux-heures sans meute à moins de R
    // (2, 5, 10, 15 km) — ceux qu'une cadence pourrait endormir. Observation seule.
    const QUIET_KM: [f64; 4] = [2.0, 5.0, 10.0, 15.0];
    let mut quiet = [0f64; 4];
    let ticks = days * TICKS_PER_DAY;
    for _ in 0..ticks {
        let t0 = std::time::Instant::now();
        sim.step();
        wall_ns += t0.elapsed().as_nanos();
        let mut herds = 0.0;
        let packs: Vec<(f64, f64)> =
            sim.fauna.query::<(&Pack, &cairn_sim::Position)>().iter().map(|(_, (_, p))| (p.x, p.y)).collect();
        for (_, (h, p)) in sim.fauna.query::<(&Herd, &cairn_sim::Position)>().iter() {
            beast_h += f64::from(h.population);
            herds += 1.0;
            let d2 = packs.iter().map(|q| (q.0 - p.x) * (q.0 - p.x) + (q.1 - p.y) * (q.1 - p.y)).fold(f64::INFINITY, f64::min);
            for (k, r) in QUIET_KM.iter().enumerate() {
                if d2 > km_to_tiles(*r) * km_to_tiles(*r) {
                    quiet[k] += 1.0;
                }
            }
        }
        for (_, p) in sim.fauna.query::<&Pack>().iter() {
            beast_h += f64::from(p.population);
        }
        herd_h += herds;
        chunk_h += sim.world.loaded() as f64;
    }
    let n = ticks as f64;
    let km2_per_chunk = (64.0 * cairn_core::scale::TILE_METERS / 1000.0).powi_p(2);
    let ms = wall_ns as f64 / n / 1e6;
    println!(
        "# P12 M3 · seed {seed} · carré {side_km} km · jour {start_day} · sites {sites} ({land_km2:.0} km² de terre peuplée) · meutes {n_packs} · mise en route {warm_days} j ({warm_s:.0} s) · mesure {days} j · moyennes : bêtes {:.0} ({:.0} troupeaux), chunks {:.0} ({:.0} km²) · évictions {}",
        beast_h / n,
        herd_h / n,
        chunk_h / n,
        chunk_h / n * km2_per_chunk,
        sim.world.evicted - evicted0
    );
    println!("ms par pas (horloge) : {ms:.2} · µs par km²-heure de terre peuplée : {:.1}", ms * 1000.0 / land_km2.max(1e-9));
    println!(
        "troupeaux-heures sans meute à moins de 2 / 5 / 10 / 15 km : {:.1} / {:.1} / {:.1} / {:.1} %",
        quiet[0] / herd_h.max(1e-9) * 100.0,
        quiet[1] / herd_h.max(1e-9) * 100.0,
        quiet[2] / herd_h.max(1e-9) * 100.0,
        quiet[3] / herd_h.max(1e-9) * 100.0
    );
    #[cfg(feature = "profile")]
    {
        let model = |name: &str| -> &'static str {
            match name {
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
            let v = *nanos as f64 / n / 1e6;
            // Le détail de la phase des troupeaux (« 4d.x ») est déjà dans
            // « 4d troupeaux » : affiché, pas additionné.
            if name.starts_with("4d.") {
                println!("{name},{v:.3},detail");
                continue;
            }
            timed += v;
            *by.entry(model(name)).or_insert(0.0) += v;
            println!("{name},{v:.3},{}", model(name));
        }
        *by.entry("reste").or_insert(0.0) += ms - timed;
        let per = |m: &str| by.get(m).copied().unwrap_or(0.0);
        println!(
            "modele,ms_par_pas ; faune {:.2} · flore-sol-climat {:.2} · feu {:.3} · reste {:.2}",
            per("faune"),
            per("flore-sol-climat"),
            per("feu"),
            per("reste")
        );
        println!(
            "unitaire : {:.2} µs par bête-heure ({:.1} µs par troupeau-heure) · {:.1} µs par km²-heure de terre peuplée · {:.1} µs par km²-heure chargé (flore-sol-climat)",
            per("faune") * 1000.0 / (beast_h / n).max(1e-9),
            per("faune") * 1000.0 / (herd_h / n).max(1e-9),
            ms * 1000.0 / land_km2.max(1e-9),
            per("flore-sol-climat") * 1000.0 / (chunk_h / n * km2_per_chunk).max(1e-9)
        );
        // Le tour d'un troupeau (`update_herds`), en ns par troupeau-heure.
        let per_herd = |a: &std::sync::atomic::AtomicU64| a.load(std::sync::atomic::Ordering::Relaxed) as f64 / herd_h.max(1e-9);
        let p = fauna::HERD_PROF.each_ref().map(per_herd);
        let d = fauna::HERD_DETAIL.each_ref().map(per_herd);
        println!(
            "troupeau-heure (ns) : menace {:.0} · choix de pâture {:.0} · broutage {:.0} · demande et satiété {:.0} · pays {:.0} · marche {:.0} (dont saison {:.0}) · vie {:.0} · domaine vital {:.0}",
            p[0], p[1], p[2], p[3], d[0], d[1], d[4], d[2], d[3]
        );
    }
}
