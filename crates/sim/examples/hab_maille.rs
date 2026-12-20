//! Intégrateur **à une maille** de HAB (b) (pré-mortem, points 2, 3 et 5,
//! `docs/domaines/faune/chantiers/HAB.md`) : cerfs et aurochs dans une maille
//! de forêt, une de prairie et un mélange des deux (moitié de chaque pousse),
//! sans déplacement, sans prédateurs, aux quatre coins des fourchettes de
//! CADRAGE §38 (valeur du fourrage le moins adapté 0,45 / 0,75 ; part d'herbe de
//! la forêt 0,2 / 0,5). Le partage est celui de la simulation
//! (`share_forage_with`), la démographie aussi (`herd_life_tick`) ; seule la
//! pousse par type se recompose ici, la même loi pour l'herbe et le brout.
//!
//! Lecture seule, sans effet sur la simulation. Sortie : une ligne par maille,
//! coin et an (têtes, régime), puis la satiété moyenne par mois des dix
//! dernières années.
//!
//! Usage : `cargo run --release -p cairn-sim --example hab_maille -- [seed] [années] [avant-hiv1c]`
//! (« avant-hiv1c » : la demande à la ration entière toute l'année, comme avant HIV-1c ;
//! par défaut, la demande suit l'appétit du jour, comme la simulation.)

use cairn_core::{DAYS_PER_YEAR, TICKS_PER_DAY, WorldSeed};
use cairn_sim::fauna::{self, Forage, Herd, Species, GRASS, BROWSE};
use cairn_sim::{Sim, scenario};
use cairn_worldgen::Biome;

const START_DAY: u64 = 135;

/// Une maille dont au moins 15 des 16 échantillons sont du biome voulu, la plus
/// proche du point de référence.
fn find_zone(sim: &mut Sim, biome: Biome) -> (i64, i64) {
    let origin = scenario::reference_seed_point();
    let z0 = fauna::range_zone((origin.0 as f64, origin.1 as f64));
    for r in 0..400i64 {
        for dx in -r..=r {
            for dy in [-r, r] {
                let z = (z0.0 + dx, z0.1 + dy);
                let b = sim.rangeland.zone_biomes(sim.world.worldgen(), z);
                if b.iter().filter(|&&x| x == biome).count() >= 15 {
                    return z;
                }
            }
        }
    }
    panic!("aucune maille de {biome:?}");
}

/// Pousse et perte d'un jour pour une maille, par type, à la part d'herbe `g`
/// (la loi est la même pour les deux, `Rangeland::grow_day`) : (part gardée,
/// pousse totale du jour).
fn day_law(sim: &mut Sim, zone: (i64, i64), day: u64) -> (f32, f32) {
    let (wg, climate) = (sim.world.worldgen(), &sim.climate);
    let g0 = sim.rangeland.grow_day(wg, climate, zone, [0.0; 2], day);
    let g1 = sim.rangeland.grow_day(wg, climate, zone, [1.0e6, 0.0], day);
    ((g1[GRASS] - g0[GRASS]) / 1.0e6, g0[GRASS] + g0[BROWSE])
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().map_or(42, |s| s.parse().unwrap());
    let years: u64 = args.next().map_or(30, |s| s.parse().unwrap());
    let hiv1c = !args.next().is_some_and(|s| s == "avant-hiv1c");
    let mut sim = Sim::new(WorldSeed(seed), 256);
    let forest = find_zone(&mut sim, Biome::TemperateForest);
    let prairie = find_zone(&mut sim, Biome::Grassland);
    eprintln!("forêt {forest:?}, prairie {prairie:?}");
    let days = years * DAYS_PER_YEAR;
    // La loi de chaque jour, lue une fois par maille (pure du monde).
    let law = |sim: &mut Sim, z| (START_DAY..START_DAY + days).map(|d| day_law(sim, z, d)).collect::<Vec<_>>();
    let (law_f, law_p) = (law(&mut sim, forest), law(&mut sim, prairie));
    let wg = sim.world.worldgen();
    let init_f: f32 = sim.rangeland.initial_stock(wg, &sim.climate, forest, START_DAY).iter().sum();
    let init_p: f32 = sim.rangeland.initial_stock(wg, &sim.climate, prairie, START_DAY).iter().sum();
    let y_of = |z: (i64, i64)| ((z.1 as f64 + 0.5) * fauna::RANGE_ZONE_TILES) as i64;
    let x_of = |z: (i64, i64)| ((z.0 as f64 + 0.5) * fauna::RANGE_ZONE_TILES) as i64;

    println!("maille,a,g_foret,an,cerfs,aurochs,cerfs_herbe,aurochs_herbe");
    let mut months_out = Vec::new();
    for &a in &[0.45f32, 0.75] {
        for &gf in &[0.2f32, 0.5] {
            // (nom, parts (forêt, prairie) de la pousse, maille de la saison)
            for (name, wf, wp, zs) in [("foret", 1.0f32, 0.0f32, forest), ("prairie", 0.0, 1.0, prairie), ("mixte", 0.5, 0.5, forest)] {
                let g = wf * gf + wp * 0.85;
                let values: [Forage; 4] = [[a, 1.0], [1.0, a], [1.0, a], [a, 1.0]];
                let start = wf * init_f + wp * init_p;
                let mut stock: Forage = [g * start, (1.0 - g) * start];
                let heads = fauna::SITE_HEADS / 2.25 * 4.0;
                let mut herds = [Herd::new(heads, Species::Deer), Herd::new(heads, Species::Aurochs)];
                let mut eaten = [[0.0f64; 2]; 2];
                let mut sat_month = [[0.0f64; 12]; 2];
                let mut n_month = [[0.0f64; 12]; 2];
                for k in 0..days as usize {
                    let day = START_DAY + k as u64;
                    let (kf, tf) = law_f[k];
                    let (kp, tp) = law_p[k];
                    // La perte suit la saison de la maille (forêt ou prairie,
                    // proches : même seed, même région) ; la pousse se mêle.
                    let keep = if wf >= wp { kf } else { kp };
                    let grow = wf * tf + wp * tp;
                    stock = [stock[GRASS] * keep + g * grow, stock[BROWSE] * keep + (1.0 - g) * grow];
                    let wgn = sim.world.worldgen();
                    let spring = sim.rangeland.spring(wgn, &sim.climate, zs, day);
                    let pd = fauna::photo_day(&sim.climate, x_of(zs), y_of(zs), day);
                    for t in 0..TICKS_PER_DAY {
                        let mut want = [0.0f32; 4];
                        for (i, h) in herds.iter().enumerate() {
                            if h.population > 0.0 {
                                let a = if hiv1c { h.species.appetite_at(pd) } else { 1.0 };
                                want[i] = h.forage_heads() * h.species.daily_ration_kg() * a / TICKS_PER_DAY as f32;
                            }
                        }
                        let (sat, kg) = fauna::share_forage_with(&mut stock, &want, &values, fauna::PANSE_RATION);
                        let sp = match spring {
                            fauna::Spring::Continuous => fauna::Spring::Continuous,
                            fauna::Spring::GreenUp if t == 0 => fauna::Spring::GreenUp,
                            _ => fauna::Spring::None,
                        };
                        for (i, h) in herds.iter_mut().enumerate() {
                            if h.population <= 0.0 {
                                continue;
                            }
                            eaten[i][GRASS] += f64::from(kg[i][GRASS]);
                            eaten[i][BROWSE] += f64::from(kg[i][BROWSE]);
                            if day >= START_DAY + days - 3600 {
                                let m = (day % DAYS_PER_YEAR * 12 / DAYS_PER_YEAR) as usize;
                                sat_month[i][m] += f64::from(sat[i] * h.population);
                                n_month[i][m] += f64::from(h.population);
                            }
                            let food = if hiv1c { sat[i] * h.species.appetite_at(pd) } else { sat[i] };
                            fauna::herd_life_tick(h, food, sp, pd);
                            if h.population < fauna::HERD_MIN {
                                h.population = 0.0;
                            }
                        }
                    }
                    if (k as u64 + 1) % DAYS_PER_YEAR == 0 {
                        let share = |e: [f64; 2]| if e[0] + e[1] > 0.0 { e[0] / (e[0] + e[1]) } else { f64::NAN };
                        println!(
                            "{name},{a},{gf},{},{:.1},{:.1},{:.3},{:.3}",
                            (k as u64 + 1) / DAYS_PER_YEAR,
                            herds[0].population,
                            herds[1].population,
                            share(eaten[0]),
                            share(eaten[1])
                        );
                        eaten = [[0.0; 2]; 2];
                    }
                }
                for i in 0..2 {
                    let m: Vec<String> =
                        (0..12).map(|k| if n_month[i][k] > 0.0 { format!("{:.2}", sat_month[i][k] / n_month[i][k]) } else { "-".into() }).collect();
                    months_out.push(format!("{name},{a},{gf},{},{}", ["cerf", "aurochs"][i], m.join(",")));
                }
            }
        }
    }
    println!("# satiété par mois (mois 0 = cœur de l'hiver au nord), dix dernières années");
    println!("maille,a,g_foret,espece,m0,m1,m2,m3,m4,m5,m6,m7,m8,m9,m10,m11");
    for l in months_out {
        println!("{l}");
    }
}
