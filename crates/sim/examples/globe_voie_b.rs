//! Banc **la nature du globe en voie B** (J2-d1, `docs/domaines/monde/chantiers/J2-d.md`) : le coût d'une année de
//! jeu sur le globe entier, sans humains, tout le gibier dans les comptes des mailles des six faces, les meutes
//! chassant dans les comptes. La copie de `ile_voie_b` (LOU) sur `WorldGen::globe`, géométrie plane dans l'atlas (un
//! bord de face est une côte).
//!
//! Meutes au jour 0 posées selon les proies, comme sur l'île : une par `km2_par_meute` km² de mailles à gibier,
//! réparties entre les blocs de 7 × 7 mailles au prorata des têtes du bloc ; `0` : sans meutes (le plancher).
//!
//! Avec la feature `profile` : une ligne par jour avec le temps du jour et ses postes (rejeu des mailles avec et sans
//! gibier, meutes, champ, troupeaux), les appels du climat ; avec `geo-compte`, les appels de la géométrie. Sur la
//! sortie standard : construction (générateur, mailles) à part, un résumé par an, le pic de mémoire. Lecture seule.
//!
//! Usage : `cargo run --release -p cairn-sim --features profile --example globe_voie_b -- [seed] [jours]
//! [km2_par_meute] [out.csv] [periode] [fils]`
//!
//! `periode` (défaut 0 = aucune) : tous les `periode` jours et au dernier, une **empreinte** exacte du globe (J2-d2) sur la
//! sortie standard, hors du temps mesuré : mailles (jour, fourrage, troupeaux, groupes), meutes et places, contacts et
//! marques, bilans. Deux binaires qui font vivre le même monde donnent les mêmes empreintes, au bit près.
//! `fils` (défaut 1) : les fils du rejeu quotidien ; les colonnes du rejeu sont alors sommées sur les fils, le temps
//! écoulé se lit dans `ms_field`.

use std::io::Write;

use cairn_core::globe::Globe;
use cairn_core::{TICKS_PER_DAY, WorldSeed, km_to_tiles};
use cairn_sim::fauna::{self, Pack, Species};
use cairn_sim::{Sim, scenario};
use cairn_worldgen::WorldGen;

/// Côté d'un bloc, en mailles (7 × 7 × 4 km² = 196 km²), comme sur l'île.
const BLOCK: i64 = 7;

fn peak_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmHWM")).and_then(|l| l.split_whitespace().nth(1)?.parse().ok()))
        .unwrap_or(0)
}

/// Les temps cumulés (ms) des phases que lit la ligne du jour, et les appels du climat.
#[cfg(feature = "profile")]
fn postes(sim: &Sim) -> [f64; 7] {
    let ms = |name: &str| sim.prof.rows.get(name).map_or(0.0, |r| r.0 as f64 / 1e6);
    let rc = sim.fauna_field.replay_cost;
    [
        rc[0].0 as f64 / 1e6,
        rc[1].0 as f64 / 1e6,
        ms("4a meutes"),
        ms("4b immigration"),
        ms("4d troupeaux"),
        sim.prof.rows.values().map(|r| r.0 as f64 / 1e6).sum(),
        climate_calls() as f64,
    ]
}
#[cfg(all(feature = "profile", feature = "geo-compte"))]
fn climate_calls() -> u64 {
    cairn_sim::climate::local_calls()
}
#[cfg(all(feature = "profile", not(feature = "geo-compte")))]
fn climate_calls() -> u64 {
    0
}
#[cfg(not(feature = "profile"))]
fn postes(_: &Sim) -> [f64; 7] {
    [0.0; 7]
}

#[cfg(feature = "geo-compte")]
fn geo() -> [u64; 10] {
    cairn_core::geo::compte::releve()
}
#[cfg(not(feature = "geo-compte"))]
fn geo() -> [u64; 10] {
    [0; 10]
}

/// FNV-1a 64 de l'écriture `Debug` (au bit près pour un flottant fini), comme `temoin_j0`.
struct Fnv(u64);
impl std::fmt::Write for Fnv {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for b in s.bytes() {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        Ok(())
    }
}
impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    fn eat<T: std::fmt::Debug>(&mut self, v: &T) {
        use std::fmt::Write;
        write!(self, "{v:?}|").unwrap();
    }
}

/// Les mailles ; les meutes avec leurs places, contacts et marques ; les bilans.
fn empreinte(sim: &Sim) -> [u64; 3] {
    let (mut zones, mut packs, mut flows) = (Fnv::new(), Fnv::new(), Fnv::new());
    for z in sim.fauna_field.dormant_zones() {
        zones.eat(&z);
    }
    let mut rows: std::collections::BTreeMap<u64, u64> = Default::default();
    for (_, (id, pos, pack)) in sim.fauna.query::<(&fauna::FaunaId, &cairn_sim::Position, &Pack)>().iter() {
        let mut h = Fnv::new();
        h.eat(&(pos, pack));
        rows.insert(id.0, h.0);
    }
    packs.eat(&rows);
    packs.eat(&sim.pack_contacts);
    let marks: std::collections::BTreeMap<_, _> = sim.pack_marks.iter().collect();
    packs.eat(&marks);
    flows.eat(&sim.fauna_field.flows);
    flows.eat(&sim.fauna_flows);
    [zones.0, packs.0, flows.0]
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let days: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(730);
    let km2_per_pack: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(200.0);
    let out = args.next().unwrap_or_else(|| format!("out/globe_voie_b_{seed}.csv"));

    let period: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);

    let threads: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);

    let t0 = std::time::Instant::now();
    let mut sim = Sim::with_worldgen(WorldGen::globe(WorldSeed(seed), Globe::CAIRN), scenario::REFERENCE_CAPACITY);
    scenario::start_on_day(&mut sim, 135);
    let t_gen = t0.elapsed().as_secs_f64();
    sim.set_domain_globe();
    let t_dom = t0.elapsed().as_secs_f64() - t_gen;
    sim.allow_fauna_immigration = false;
    sim.fauna_counts_replay = true;
    sim.fauna_field.threads = threads;
    sim.pack_counts = true;
    sim.pack_count_flight = true;
    sim.count_spread = true;
    sim.pack_coast_turn = true;

    // Les mailles : terre au centre (pour ramener à 350 000 km²), à gibier, sans gibier.
    let zone_km2 = f64::from(cairn_sim::field::ZONE_KM2);
    let t = fauna::RANGE_ZONE_TILES;
    let (mut land, mut game, mut empty) = (0usize, 0usize, 0usize);
    let mut blocks: std::collections::BTreeMap<(i64, i64), (f64, (i64, i64), f64)> = Default::default();
    for (&z, d) in sim.fauna_field.dormant_zones() {
        let c = cairn_sim::field::zone_center(z);
        land += usize::from(sim.world.worldgen().elevation(c.0.floor() as i64, c.1.floor() as i64) > 0.0);
        let heads: f64 = d.herds.iter().map(|h| f64::from(h.population)).sum();
        if heads <= 0.0 {
            empty += 1;
            continue;
        }
        game += 1;
        let b = blocks.entry((z.0.div_euclid(BLOCK), z.1.div_euclid(BLOCK))).or_insert((0.0, z, -1.0));
        b.0 += heads;
        if heads > b.2 {
            b.1 = z;
            b.2 = heads;
        }
    }
    let total: f64 = blocks.values().map(|b| b.0).sum();
    let game_km2 = game as f64 * zone_km2;
    let n_packs = if km2_per_pack > 0.0 { (game_km2 / km2_per_pack).round() as usize } else { 0 };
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
    for (k, n, _) in &share {
        let z = blocks[k].1;
        for i in 0..*n {
            let (x, y) = ((z.0 as f64 + 0.5) * t + i as f64 * km_to_tiles(1.0) * 0.3, (z.1 as f64 + 0.5) * t);
            sim.spawn_pack(x, y, fauna::PACK_START);
        }
    }
    let species_count = |sim: &Sim, sp: Species| sim.fauna.query::<&Pack>().iter().filter(|(_, p)| p.species == sp).count();
    println!(
        "globe seed {seed} : {} mailles, {land} de terre au centre ({:.0} km²), {game} à gibier ({game_km2:.0} km²), \
         {empty} sans gibier ; {n_packs} meutes posées ({} loups, {} lions), {total:.0} têtes ; construction : \
         générateur {t_gen:.1} s, mailles {t_dom:.1} s, pic {} Mo",
        game + empty,
        land as f64 * zone_km2,
        species_count(&sim, Species::Wolf),
        species_count(&sim, Species::CaveLion),
        peak_kb() / 1024
    );

    let mut f = std::io::BufWriter::new(std::fs::File::create(&out).expect("sortie"));
    writeln!(
        f,
        "day,ms_day,ms_replay_game,ms_replay_empty,ms_packs,ms_field,ms_herds,ms_phases,climate_calls,geo_calls,\
         predators,packs,wolves,lions,deer_heads,aurochs_heads,gazelle_heads,reindeer_heads,occ_zones,counts"
    )
    .unwrap();
    let start = std::time::Instant::now();
    let mut year_start = 0.0f64;
    let mut before = postes(&sim);
    let mut geo_before = geo();
    let geo_start = geo_before;
    #[cfg(feature = "profile")]
    let mut parts_start = [0u64; 3];
    for day in 0..days {
        #[cfg(feature = "profile")]
        if day == 1 {
            parts_start = cairn_sim::field::replay_parts::read();
        }
        let t_day = std::time::Instant::now();
        for _ in 0..TICKS_PER_DAY {
            sim.step();
        }
        let ms_day = t_day.elapsed().as_secs_f64() * 1e3;
        let now = postes(&sim);
        let d: Vec<f64> = now.iter().zip(before.iter()).map(|(a, b)| a - b).collect();
        before = now;
        let g = geo();
        let geo_day: u64 = g.iter().zip(geo_before.iter()).map(|(a, b)| a - b).sum();
        geo_before = g;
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
        let (mut occ, mut counts) = (0usize, 0usize);
        for (_, dz) in sim.fauna_field.dormant_zones() {
            let mut any = false;
            counts += dz.herds.len();
            for h in &dz.herds {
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
            "{day},{ms_day:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.0},{geo_day},{pred:.1},{packs},{wolves:.1},{lions:.1},{:.0},{:.0},{:.0},{:.0},{occ},{counts}",
            d[0], d[1], d[2], d[3], d[4], d[5], d[6], heads[0], heads[1], heads[2], heads[3]
        )
        .unwrap();
        if period > 0 && ((day + 1) % period == 0 || day + 1 == days) {
            let [z, p, b] = empreinte(&sim);
            println!("empreinte jour {} : mailles {z:016x} meutes {p:016x} bilans {b:016x}", day + 1);
        }
        if (day + 1) % cairn_core::DAYS_PER_YEAR == 0 || day + 1 == days {
            f.flush().unwrap();
            let el = start.elapsed().as_secs_f64();
            println!(
                "jour {} : {:.0} s (depuis le dernier relevé {:.0} s), prédateurs {pred:.0} ({packs} meutes, loups {wolves:.0}, lions {lions:.0}), \
                 cerfs {:.0}, aurochs {:.0}, gazelles {:.0}, rennes {:.0}, {occ} mailles occupées, pic {} Mo",
                day + 1,
                el,
                el - year_start,
                heads[0],
                heads[1],
                heads[2],
                heads[3],
                peak_kb() / 1024
            );
            year_start = el;
        }
    }
    if cfg!(feature = "geo-compte") {
        let g = geo();
        let names = ["delta", "distance", "distance2", "offset", "toward", "midpoint", "north", "delta_tiles", "distance2_tiles", "offset_tile"];
        let per_day: Vec<String> =
            names.iter().zip(g.iter().zip(geo_start.iter())).map(|(n, (a, b))| format!("{n} {:.0}", (a - b) as f64 / days as f64)).collect();
        println!("appels de geo par jour : {}", per_day.join(", "));
    }
    #[cfg(feature = "profile")]
    {
        let p = cairn_sim::field::replay_parts::read();
        let ms = |i: usize| (p[i] - parts_start[i]) as f64 / 1e6 / (days.max(2) - 1) as f64;
        println!(
            "rejeu, ms par jour (jours 1 et suivants) : fourrage {:.1}, saison et lumière {:.1}, heures des bêtes {:.1}",
            ms(0),
            ms(1),
            ms(2)
        );
        println!("{}", sim.prof.report());
    }
}
