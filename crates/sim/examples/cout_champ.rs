//! AGR-0 — le coût du champ de gibier par maille (`docs/domaines/faune/chantiers/AGR.md`).
//!
//! Un carré de `côté` km de mailles de 2 km autour du foyer tempéré de la scène de référence, toutes
//! dormantes (aucun humain, aucune maille vivante). Quatre mesures, sans rien changer au modèle :
//! 1. la **création** des mailles au jour 0 (le sol lu une fois, le compte de départ) ;
//! 2. le **rejeu quotidien** de toutes les mailles, jour après jour (ce que coûterait une nature
//!    agrégée vivante, CADRAGE §29), avec la distribution des temps par jour ;
//! 3. la **décomposition** du jour de rejeu : la pousse et la saison (cache du pâturage), la
//!    démographie par différence ; pour mémoire, le facteur d'habitat lu au monde (en cache depuis AGR-0c) ;
//! 4. le **réveil** d'une maille jamais vue, rejouée paresseusement de 0 à D jours (champ et pâturage
//!    neufs), pour D = 1, 30, 365, 3 650.
//! Plus, gratuit : les mailles avec gibier au jour 0 et au dernier jour (l'extinction sans retour,
//! pré-mortem point 5 ; sans loups, sans échanges entre mailles).
//!
//! Lecture seule : rien de ce qu'il relève ne touche la trajectoire.
//!
//! `cargo run --release -p cairn-sim --example cout_champ -- [seed] [côté km] [jours] [mailles réveillées] [tempere|froid]`

use std::time::Instant;

use cairn_core::{TICKS_PER_DAY, WorldSeed};
use cairn_sim::fauna::{self, Rangeland};
use cairn_sim::field::{self, FaunaField};
use cairn_sim::{Sim, scenario};

/// Mailles de 4 km² du globe visé (≈ 340 000 km², BRIEF : 300 km de rayon).
const GLOBE_ZONES: f64 = 85_000.0;

/// Pic de mémoire résidente du processus (`VmHWM`, ko ; 0 si illisible).
fn vm_hwm_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmHWM")).and_then(|l| l.split_whitespace().nth(1)?.parse().ok()))
        .unwrap_or(0)
}

fn quantile(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    s[((s.len() - 1) as f64 * q).round() as usize]
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let side_km: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(100.0);
    let days: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(365);
    let wake_n: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(100);
    // Scène : le foyer tempéré de référence (défaut) ou le foyer froid (`froid`).
    let cold = args.next().is_some_and(|s| s == "froid");

    let mut sim = Sim::new(WorldSeed(seed), scenario::REFERENCE_CAPACITY);
    let home = scenario::reference_home(&mut sim, cold, scenario::reference_seed_point());
    let hz = fauna::range_zone((home.0 as f64, home.1 as f64));
    let n_side = (side_km / 2.0).round() as i64;
    let zones: Vec<(i64, i64)> = (0..n_side * n_side)
        .map(|k| (hz.0 - n_side / 2 + k % n_side, hz.1 - n_side / 2 + k / n_side))
        .collect();
    let ws = WorldSeed(seed);
    let wg = sim.world.worldgen();
    let climate = &sim.climate;

    // 1. Création (jour 0).
    let mut range = Rangeland::default();
    let mut champ = FaunaField::default();
    // Depuis AGR-1b, par le chemin de la simulation : le domaine fini (mêmes mailles que le carré).
    let t = Instant::now();
    champ.set_domain(wg, climate, &mut range, ws, field::Domain::around(hz, n_side));
    let create_ns = t.elapsed().as_nanos() as f64;
    let with_game = |c: &FaunaField| zones.iter().filter(|&&z| c.dormant(z).is_some_and(|d| !d.herds.is_empty())).count();
    let game0 = with_game(&champ);
    let heads = |c: &FaunaField| c.dormant_heads();
    let heads0 = heads(&champ);
    let n = zones.len() as f64;
    println!(
        "# AGR-0 · seed {seed} · {} · carré {side_km} km ({} mailles, {} avec gibier au jour 0, {heads0:.0} têtes) · {days} jours · réveil sur {wake_n} mailles",
        if cold { "froid" } else { "tempéré" },
        zones.len(),
        game0
    );
    println!("création : {:.1} µs par maille, {:.1} s en tout · pic résident {} ko", create_ns / n / 1e3, create_ns / 1e9, vm_hwm_kb());

    // 2. Rejeu quotidien de toutes les mailles.
    let mut per_day_ms = Vec::with_capacity(days as usize);
    for day in 1..=days {
        let t = Instant::now();
        champ.replay_domain(wg, climate, &mut range, ws, day);
        per_day_ms.push(t.elapsed().as_secs_f64() * 1e3);
        if day % if days > 3650 { 365 } else { 30 } == 0 || day == days {
            println!("jour {day} : {:.0} têtes, {} mailles avec gibier", heads(&champ), with_game(&champ));
        }
    }
    let mean_day = per_day_ms.iter().sum::<f64>() / per_day_ms.len() as f64;
    let per_zone_day_us = mean_day * 1e3 / n;
    let globe_day_ms = per_zone_day_us * GLOBE_ZONES / 1e3;
    println!(
        "rejeu quotidien : {per_zone_day_us:.2} µs par maille-jour · jour du carré : moyenne {mean_day:.1} ms, médiane {:.1}, p99 {:.1}, max {:.1}",
        quantile(&per_day_ms, 0.5),
        quantile(&per_day_ms, 0.99),
        quantile(&per_day_ms, 1.0)
    );
    // Contre-lecture d'AGR-0, point 3 : le jour 1 remplit le cache d'habitat ; la moyenne sans lui.
    if days > 1 {
        let rest = &per_day_ms[1..];
        let m = rest.iter().sum::<f64>() / rest.len() as f64;
        println!(
            "hors jour 1 : {:.2} µs par maille-jour, jour moyen {m:.1} ms · jour 1 {:.1} ms · pic résident {} ko",
            m * 1e3 / n,
            per_day_ms[0],
            vm_hwm_kb()
        );
    }
    println!(
        "ramené au globe ({GLOBE_ZONES:.0} mailles) : {globe_day_ms:.0} ms par jour simulé, {:.1} ms par pas si étalé sur {TICKS_PER_DAY} pas ; jour max {:.0} ms",
        globe_day_ms / TICKS_PER_DAY as f64,
        quantile(&per_day_ms, 1.0) * 1e3 / n * GLOBE_ZONES / 1e3
    );
    println!("mailles avec gibier : {game0} au jour 0, {} au jour {days}", with_game(&champ));

    // 3. Décomposition, sur les jours 1 à 30 (au plus `days`) : ce que le rejeu
    //    d'un jour paie hors démographie.
    let dec_days = days.min(30);
    let species: Vec<Vec<fauna::Species>> =
        zones.iter().map(|&z| champ.dormant(z).map(|d| d.herds.iter().map(|h| h.species).collect()).unwrap_or_default()).collect();
    let t = Instant::now();
    let mut sink = 0.0f32;
    for _ in 1..=dec_days {
        for (&z, sp) in zones.iter().zip(&species) {
            for &s in sp {
                let biomes = std::array::from_fn(|k| {
                    let (x, y) = fauna::zone_sample(z, k);
                    wg.biome(x, y)
                });
                sink += field::habitat(&biomes, s);
            }
        }
    }
    let hab_us = t.elapsed().as_secs_f64() * 1e6 / (n * dec_days as f64);
    let t = Instant::now();
    for day in 1..=dec_days {
        for &z in &zones {
            sink += range.grow_day(wg, climate, z, [1000.0, 0.0], day).iter().sum::<f32>();
            sink += range.spring(wg, climate, z, day) as u8 as f32;
            sink += fauna::photo_day(climate, ((z.0 as f64 + 0.5) * fauna::RANGE_ZONE_TILES) as i64, ((z.1 as f64 + 0.5) * fauna::RANGE_ZONE_TILES) as i64, day) as f32;
        }
    }
    let grow_us = t.elapsed().as_secs_f64() * 1e6 / (n * dec_days as f64);
    let rejeu_dec_us = per_day_ms[..dec_days as usize].iter().sum::<f64>() * 1e3 / (n * dec_days as f64);
    println!(
        "décomposition (jours 1-{dec_days}, µs par maille-jour) : rejeu {rejeu_dec_us:.2} · pousse et saison {grow_us:.2} · démographie et reste (différence) {:.2} · pour mémoire, habitat lu au monde sans cache {hab_us:.2} [{}]",
        rejeu_dec_us - grow_us,
        sink.is_finite()
    );

    // 4. Réveil d'une maille jamais vue, rejouée de 0 à D jours (champ et pâturage neufs).
    let game: Vec<(i64, i64)> =
        zones.iter().copied().filter(|&z| champ.dormant(z).is_some_and(|d| !d.herds.is_empty())).collect();
    let pick: Vec<(i64, i64)> = if game.is_empty() {
        Vec::new()
    } else {
        (0..wake_n.min(game.len())).map(|k| game[k * game.len() / wake_n.min(game.len())]).collect()
    };
    for d in [1u64, 30, 365, 3650] {
        let mut range = Rangeland::default();
        let mut champ = FaunaField::default();
        let mut ms = Vec::with_capacity(pick.len());
        for &z in &pick {
            let t = Instant::now();
            champ.replay_through(wg, climate, &mut range, ws, z, d);
            ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
        if ms.is_empty() {
            continue;
        }
        let mean = ms.iter().sum::<f64>() / ms.len() as f64;
        println!(
            "réveil après {d} jours : {mean:.3} ms par maille (médiane {:.3}, max {:.3}) · {:.2} µs par jour rejoué",
            quantile(&ms, 0.5),
            quantile(&ms, 1.0),
            mean * 1e3 / d as f64
        );
    }
}
