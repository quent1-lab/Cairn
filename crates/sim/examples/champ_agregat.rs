//! Banc **pur** de CHA-5, étape A0 : une maille dormante peut-elle porter un
//! seul troupeau agrégé (par espèce) à la place des groupes qu'elle reçoit ?
//! Compare, dans une maille réelle, N groupes hétérogènes qui partagent le
//! fourrage de la maille à leur agrégat (la règle de fusion de `Sim::step`),
//! chacun sur sa propre copie du fourrage. Sans espace, prédateur ni humain.
//!
//! Usage : `cargo run --release -p cairn-sim --example champ_agregat -- [années] [seeds]`

use cairn_core::{SimTime, TICKS_PER_DAY, WorldSeed};
use cairn_core::rng::Pcg32;
use cairn_sim::fauna::{self, Herd, Rangeland, Species, Spring};
use cairn_sim::{Sim, scenario};
use cairn_worldgen::Biome;

const ZONE_KM2: f32 = 4.0;
const GROUPS: usize = 12;

fn find_zone(sim: &Sim, biome: Biome) -> Option<(i64, i64)> {
    let origin = scenario::reference_seed_point();
    let z0 = fauna::range_zone((origin.0 as f64, origin.1 as f64));
    let side = fauna::RANGE_ZONE_TILES;
    for r in 0..120i64 {
        for dx in -r..=r {
            for dy in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let z = (z0.0 + dx, z0.1 + dy);
                let all = (0..4).all(|k| {
                    let x = (z.0 as f64 + 0.25 + 0.5 * (k % 2) as f64) * side;
                    let y = (z.1 as f64 + 0.25 + 0.5 * (k / 2) as f64) * side;
                    sim.world.worldgen().biome(x as i64, y as i64) == biome
                });
                if all {
                    return Some(z);
                }
            }
        }
    }
    None
}

/// La fusion de `Sim::step` : réserves à proportion des têtes, jeunes et
/// naissances à venir additionnés.
fn merge(into: &mut Herd, o: &Herd) {
    let total = into.population + o.population;
    if total > 0.0 {
        into.condition = (into.condition * into.population + o.condition * o.population) / total;
    }
    into.young += o.young;
    into.subadults += o.subadults;
    into.bearing += o.bearing;
    into.pregnant += o.pregnant;
    into.since_rut = into.since_rut.min(o.since_rut);
    into.bearing_ticks = into.bearing_ticks.max(o.bearing_ticks);
    into.since_birth_season = into.since_birth_season.min(o.since_birth_season);
    into.population = total;
}

fn spring_at(range: &mut Rangeland, sim: &Sim, zone: (i64, i64), tick: u64) -> Spring {
    let s = range.spring(sim.world.worldgen(), &sim.climate, zone, tick / TICKS_PER_DAY);
    if tick % TICKS_PER_DAY == 0 || s == Spring::Continuous { s } else { Spring::None }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let years: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(2);
    let seeds: Vec<u64> = args
        .next()
        .unwrap_or_else(|| "1,2,3,4".into())
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect();
    let cases = [("forêt", Biome::TemperateForest, Species::Deer), ("taïga", Biome::Taiga, Species::Reindeer)];
    println!("# champ_agregat — {years} ans, {GROUPS} groupes contre leur agrégat");
    for (name, biome, species) in cases {
        // Le premier monde (seeds de référence) qui porte une maille entière du biome.
        let Some((sim, zone)) = [42u64, 7, 1337, 2024].iter().find_map(|&w| {
            let sim = Sim::new(WorldSeed(w), 64);
            find_zone(&sim, biome).map(|z| (sim, z))
        }) else {
            println!("{name} : aucune maille");
            continue;
        };
        let ration = species.daily_ration_kg();
        let capacity = Rangeland::default().production(sim.world.worldgen(), zone) * 365.0 / 360.0 / ration;
        for (regime, heads) in [("11/km²", 11.0 * ZONE_KM2), ("1,5×cap", 1.5 * capacity)] {
            for &s in &seeds {
                let mut rng = Pcg32::new(s, 0);
                let w: Vec<f32> = (0..GROUPS).map(|_| 0.3 + rng.next_f32()).collect();
                let wsum: f32 = w.iter().sum();
                let mut groups: Vec<Herd> = w
                    .iter()
                    .map(|&wi| {
                        let mut h = Herd::new(heads * wi / wsum, species);
                        h.condition = 0.3 + 0.7 * rng.next_f32();
                        h.young = h.population * 0.4 * rng.next_f32();
                        h
                    })
                    .collect();
                let mut agg = Herd::new(0.0, species);
                agg.condition = 0.0;
                for g in &groups {
                    merge(&mut agg, g);
                }
                let (mut r_ind, mut r_agg) = (Rangeland::default(), Rangeland::default());
                let mut worst = 0.0f32;
                for tick in 0..years * 360 * TICKS_PER_DAY {
                    let t = SimTime { tick };
                    let (wg, cl) = (sim.world.worldgen(), &sim.climate);
                    let demand: f32 = groups.iter().map(|g| g.population * ration).sum();
                    let food = r_ind.graze(wg, cl, zone, t, demand);
                    let sp = spring_at(&mut r_ind, &sim, zone, tick);
                    let pd = fauna::photo_day(&sim.climate, ((zone.1 as f64 + 0.5) * fauna::RANGE_ZONE_TILES) as i64, tick / TICKS_PER_DAY);
                    for g in groups.iter_mut() {
                        let _ = fauna::herd_life_tick(g, food, sp, pd);
                        if g.population < fauna::HERD_MIN && g.population > 0.0 {
                            if rng.next_f32() < g.population / fauna::HERD_MIN {
                                let k = fauna::HERD_MIN / g.population;
                                g.young *= k;
                                g.subadults *= k;
                                g.bearing *= k;
                                g.pregnant *= k;
                                g.population = fauna::HERD_MIN;
                            } else {
                                g.population = 0.0;
                            }
                        }
                    }
                    groups.retain(|g| g.population >= fauna::HERD_MIN);
                    let food_a = r_agg.graze(wg, cl, zone, t, agg.population * ration);
                    let sp_a = spring_at(&mut r_agg, &sim, zone, tick);
                    let _ = fauna::herd_life_tick(&mut agg, food_a, sp_a, pd);
                    if tick % (30 * TICKS_PER_DAY) == 0 {
                        let sum: f32 = groups.iter().map(|g| g.population).sum();
                        worst = worst.max(((agg.population - sum) / sum.max(1e-6)).abs());
                        if std::env::var("TRACE").is_ok_and(|v| v == name) && regime != "11/km²" && s == seeds[0] {
                            let cmin = groups.iter().map(|g| g.condition).fold(1.0f32, f32::min);
                            let cmax = groups.iter().map(|g| g.condition).fold(0.0f32, f32::max);
                            println!("  j{} somme {sum:.1} ({} gr., réserves {cmin:.3}-{cmax:.3}) agrégat {:.1} (réserves {:.3})", tick / TICKS_PER_DAY, groups.len(), agg.population, agg.condition);
                        }
                    }
                }
                let sum: f32 = groups.iter().map(|g| g.population).sum();
                println!(
                    "{name} {regime} seed {s} : départ {heads:.0} têtes ; à {years} ans somme {sum:.1} ({} groupes), agrégat {:.1}, écart {:+.2} % (pire relevé mensuel {:.2} %)",
                    groups.len(),
                    agg.population,
                    100.0 * (agg.population - sum) / sum.max(1e-6),
                    100.0 * worst
                );
            }
        }
    }
}
