//! Banc **l'île en voie B** (LOU, CADRAGE §41.3, §51.3, §53) : la nature
//! seule, sans humains, sur le domaine fini de la scène de référence (200 km,
//! 10 000 mailles), tout le gibier dans les comptes, les meutes chassant dans
//! les comptes (la fuite, le passage entre comptes, la taille des groupes par
//! k et e).
//!
//! Meutes au jour 0 posées selon les proies (§41.3) : une par 200 km² de terre
//! en moyenne, réparties entre les blocs de 7 × 7 mailles (196 km²) au prorata
//! des têtes de gibier du bloc (plus forts restes, puis l'ordre des blocs),
//! chacune sur la maille la plus riche de son bloc ; l'espèce selon le biome,
//! comme dans le modèle fin (§41.2). Pas d'immigration (§42.2) ; la côte renvoie
//! les dispersants vers l'intérieur (§53.3).
//!
//! Une ligne CSV par jour : prédateurs (têtes et meutes), têtes par espèce,
//! mailles occupées ; sur la sortie standard, un résumé par an avec le temps
//! écoulé et le pic de mémoire. Lecture seule.
//!
//! Usage : `cargo run --release -p cairn-sim --example ile_voie_b -- [seed] [années] [out.csv]`

use std::io::Write;

use cairn_core::{TICKS_PER_DAY, km_to_tiles};
use cairn_sim::fauna::{self, Pack, Species};
use cairn_sim::{Sim, scenario};

/// Surface par meute posée au jour 0 (§41.3, comme dans les boîtes).
const KM2_PER_PACK: f64 = 200.0;
/// Côté d'un bloc, en mailles (7 × 7 × 4 km² = 196 km²).
const BLOCK: i64 = 7;

fn peak_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmHWM")).and_then(|l| l.split_whitespace().nth(1)?.parse().ok()))
        .unwrap_or(0)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let years: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60);
    let out = args.next().unwrap_or_else(|| format!("out/ile_{seed}.csv"));

    let mut sim = Sim::new(cairn_core::WorldSeed(seed), scenario::REFERENCE_CAPACITY);
    scenario::start_on_day(&mut sim, 135);
    let home = scenario::reference_home(&mut sim, false, scenario::reference_seed_point());
    sim.set_domain(home);
    sim.allow_fauna_immigration = false;
    sim.fauna_counts_replay = true;
    sim.pack_counts = true;
    sim.pack_count_flight = true;
    sim.count_spread = true;
    sim.pack_coast_turn = true;

    // Les meutes selon les proies (§41.3).
    let mut blocks: std::collections::BTreeMap<(i64, i64), (f64, (i64, i64), f64)> = Default::default();
    let mut land_km2 = 0.0f64;
    for (&z, d) in sim.fauna_field.dormant_zones() {
        land_km2 += f64::from(cairn_sim::field::ZONE_KM2);
        let heads: f64 = d.herds.iter().map(|h| f64::from(h.population)).sum();
        let b = blocks.entry((z.0.div_euclid(BLOCK), z.1.div_euclid(BLOCK))).or_insert((0.0, z, -1.0));
        b.0 += heads;
        if heads > b.2 {
            b.1 = z;
            b.2 = heads;
        }
    }
    let total: f64 = blocks.values().map(|b| b.0).sum();
    let n_packs = (land_km2 / KM2_PER_PACK).round() as usize;
    let mut share: Vec<((i64, i64), usize, f64)> = blocks
        .iter()
        .map(|(&k, b)| {
            let q = n_packs as f64 * b.0 / total.max(1.0);
            (k, q.floor() as usize, q - q.floor())
        })
        .collect();
    let mut left = n_packs - share.iter().map(|s| s.1).sum::<usize>();
    let mut order: Vec<usize> = (0..share.len()).collect();
    order.sort_by(|&a, &b| share[b].2.total_cmp(&share[a].2).then(a.cmp(&b)));
    for i in order {
        if left == 0 {
            break;
        }
        share[i].1 += 1;
        left -= 1;
    }
    let t = fauna::RANGE_ZONE_TILES;
    let mut posed = 0usize;
    for (k, n, _) in &share {
        let z = blocks[k].1;
        for i in 0..*n {
            // Plusieurs meutes d'un bloc : à 1 km l'une de l'autre dans sa maille la plus riche.
            let (x, y) = ((z.0 as f64 + 0.5) * t + i as f64 * km_to_tiles(1.0) * 0.3, (z.1 as f64 + 0.5) * t);
            sim.spawn_pack(x, y, fauna::PACK_START);
            posed += 1;
        }
    }
    let species_count = |sim: &Sim, sp: Species| sim.fauna.query::<&Pack>().iter().filter(|(_, p)| p.species == sp).count();
    println!(
        "île seed {seed} : {land_km2:.0} km² de terre, {} blocs, {posed} meutes posées ({} loups, {} lions), {:.0} têtes de gibier",
        blocks.len(),
        species_count(&sim, Species::Wolf),
        species_count(&sim, Species::CaveLion),
        total
    );

    let mut f = std::io::BufWriter::new(std::fs::File::create(&out).expect("sortie"));
    writeln!(f, "day,predators,packs,wolves,lions,deer_heads,aurochs_heads,gazelle_heads,reindeer_heads,occ_zones").unwrap();
    let start = std::time::Instant::now();
    for day in 0..years * cairn_core::DAYS_PER_YEAR {
        for _ in 0..TICKS_PER_DAY {
            sim.step();
        }
        let (mut pred, mut packs, mut wolves, mut lions) = (0.0f64, 0usize, 0.0f64, 0.0f64);
        for (_, p) in sim.fauna.query::<&Pack>().iter() {
            pred += f64::from(p.population);
            packs += 1;
            match p.species {
                Species::Wolf => wolves += f64::from(p.population),
                Species::CaveLion => lions += f64::from(p.population),
                _ => {}
            }
        }
        let mut heads = [0.0f64; 4];
        let mut occ = 0usize;
        for (_, d) in sim.fauna_field.dormant_zones() {
            let mut any = false;
            for h in &d.herds {
                let i = match h.species {
                    Species::Deer => 0,
                    Species::Aurochs => 1,
                    Species::Gazelle => 2,
                    Species::Reindeer => 3,
                    _ => continue,
                };
                heads[i] += f64::from(h.population);
                any |= h.population > 0.0;
            }
            occ += usize::from(any);
        }
        writeln!(
            f,
            "{day},{pred:.1},{packs},{wolves:.1},{lions:.1},{:.0},{:.0},{:.0},{:.0},{occ}",
            heads[0], heads[1], heads[2], heads[3]
        )
        .unwrap();
        if (day + 1) % cairn_core::DAYS_PER_YEAR == 0 {
            f.flush().unwrap();
            println!(
                "an {} : prédateurs {pred:.0} ({packs} meutes, loups {wolves:.0}, lions {lions:.0}), cerfs {:.0}, aurochs {:.0}, gazelles {:.0}, rennes {:.0}, {occ} mailles, {:.0} s, pic {} Mo",
                (day + 1) / cairn_core::DAYS_PER_YEAR,
                heads[0],
                heads[1],
                heads[2],
                heads[3],
                start.elapsed().as_secs_f64(),
                peak_kb() / 1024
            );
        }
    }
}
