//! Montage de la voie B (LOU, CADRAGE §51.2) : une meute toujours affamée dans
//! une petite boîte d'un seul biome et d'une seule espèce, le gibier en
//! troupeaux discrets (modèle fin) ou en comptes (voie B), à la même densité de
//! départ. Il compare, sans 60 ans de dynamique couplée :
//! - la taille des groupes (têtes ÷ groupes dans la boîte, moyenne des jours
//!   10-30 : les groupes partent de 5 têtes) ;
//! - les proies trouvées par heure affamée (l'instrument `PackResponse`, même
//!   calcul des deux côtés).
//!
//! La meute ne mange jamais (estomac et carcasse remis à zéro chaque heure) :
//! elle chasse à chaque heure, et ses prises sont rares devant le gibier.
//!
//! Mode `lacher` (§52) : sans meute, dans une boîte de 12 km de rayon, le gibier
//! posé dans le disque central de 1 km ; chaque jour, la variance des positions
//! pondérée par les têtes (km²) : sa pente vaut 4 D, D le coefficient de
//! diffusion du gibier du modèle fin.
//!
//! Usage : `cargo run --release -p cairn-sim --example voie_b_montage -- <fin|compte|seule|lacher> <cerf|aurochs> <foret|prairie> <têtes/km²> [seed]`
//! Sortie (une ligne) : mode, espèce, biome, densité, taille des groupes,
//! heures affamées, trouvées par heure (toutes vues, puis découvert, couvert
//! venté, couvert calme).

use cairn_core::Portable;
use cairn_core::{TICKS_PER_DAY, WorldSeed, km_to_tiles};
use cairn_sim::fauna::{self, Herd, Pack, Species};
use cairn_sim::{Position, Sim, scenario};
use cairn_worldgen::Biome;

/// Rayon de la boîte : 4 km, ≈ 50 km².
const BOX_KM: f64 = 4.0;
const DAYS: u64 = 30;
const SKIP_DAYS: u64 = 10;

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().expect("fin|compte|seule");
    let species = match args.next().as_deref() {
        Some("cerf") => Species::Deer,
        Some("aurochs") => Species::Aurochs,
        s => panic!("espèce : {s:?}"),
    };
    let biome = match args.next().as_deref() {
        Some("foret") => Biome::TemperateForest,
        Some("prairie") => Biome::Grassland,
        s => panic!("biome : {s:?}"),
    };
    let per_km2: f64 = args.next().and_then(|v| v.parse().ok()).expect("têtes/km²");
    let seed: u64 = args.next().and_then(|v| v.parse().ok()).unwrap_or(42);

    let lacher = mode == "lacher";
    let box_km = if lacher { 12.0 } else { BOX_KM };
    let mut sim = Sim::new(WorldSeed(seed), 64);
    scenario::start_on_day(&mut sim, 135);
    sim.allow_fauna_immigration = false;
    // Le centre : la première tuile du biome visé dont le disque de la boîte
    // est à 90 % de ce biome, en spirale autour du point de référence.
    let origin = scenario::reference_seed_point();
    let r_tiles = km_to_tiles(box_km);
    let step = km_to_tiles(2.0) as i64;
    let mut center = None;
    'search: for ring in 0..400i64 {
        for dy in -ring..=ring {
            for dx in -ring..=ring {
                if dx.abs() != ring && dy.abs() != ring {
                    continue;
                }
                let c = ((origin.0 + dx * step) as f64, (origin.1 + dy * step) as f64);
                let (mut hit, mut all) = (0, 0);
                for j in -4..=4 {
                    for i in -4..=4 {
                        let (x, y) = (c.0 + i as f64 * r_tiles / 4.0, c.1 + j as f64 * r_tiles / 4.0);
                        if (x - c.0).hypot_p(y - c.1) > r_tiles {
                            continue;
                        }
                        all += 1;
                        hit += i32::from(sim.world.worldgen().biome(x as i64, y as i64) == biome);
                    }
                }
                if hit * 10 >= all * 9 {
                    center = Some(c);
                    break 'search;
                }
            }
        }
    }
    let center = center.expect("aucun disque de ce biome");
    sim.fauna_box = Some((center, r_tiles));
    sim.fauna_box_closed = true;

    // Le gibier : des groupes de 5 têtes, posés au hasard (tirage fixe) sur la
    // terre praticable du disque.
    let area = std::f64::consts::PI * BOX_KM * BOX_KM;
    let groups = ((per_km2 * area) / 5.0).round().max(1.0) as usize;
    let place_r = if lacher { km_to_tiles(1.0) } else { r_tiles };
    let mut rng = cairn_core::Pcg32::new(seed ^ 0xB0_0B, 7);
    let mut placed = 0;
    while placed < groups {
        let a = rng.next_f64() * std::f64::consts::TAU;
        let r = place_r * rng.next_f64().sqrt();
        let (x, y) = (center.0 + a.cos_p() * r, center.1 + a.sin_p() * r);
        if !sim.world.tile(x as i64, y as i64).is_walkable() {
            continue;
        }
        let id = sim.spawn_herd(x, y, 5.0);
        for (_, (fid, h)) in sim.fauna.query_mut::<(&fauna::FaunaId, &mut Herd)>() {
            if *fid == id {
                *h = Herd::new(5.0, species);
            }
        }
        placed += 1;
    }
    if lacher {
        for day in 0..120u64 {
            for _ in 0..TICKS_PER_DAY {
                sim.step();
            }
            let (mut w, mut sx, mut sy, mut sxx) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for (_, (h, pos)) in sim.fauna.query::<(&Herd, &Position)>().iter() {
                let (x, y) = ((pos.x - center.0) / km_to_tiles(1.0), (pos.y - center.1) / km_to_tiles(1.0));
                let n = f64::from(h.population);
                w += n;
                sx += n * x;
                sy += n * y;
                sxx += n * (x * x + y * y);
            }
            let var = sxx / w - (sx / w).powi_p(2) - (sy / w).powi_p(2);
            println!("lacher,{species:?},{biome:?},{per_km2},{},{var:.4},{w:.1}", day + 1);
        }
        return;
    }
    let pack = sim.spawn_pack(center.0, center.1, 5.0);
    for (_, (fid, p)) in sim.fauna.query_mut::<(&fauna::FaunaId, &mut Pack)>() {
        if *fid == pack {
            p.species = Species::Wolf;
        }
    }
    match mode.as_str() {
        "fin" => {}
        "compte" | "seule" => {
            sim.fauna_to_counts();
            sim.pack_count_flight = mode == "compte";
        }
        m => panic!("mode : {m}"),
    }
    sim.pack_response = Some(Default::default());

    let (mut size_sum, mut size_n) = (0.0f64, 0u32);
    // Second moment des tailles des troupeaux du modèle fin : k = E[n²] ÷ E[n]²,
    // ce que le compte, qui scinde à la taille moyenne, ne voit pas (LOU, B0).
    let (mut k_sum, mut k_n) = (0.0f64, 0u32);
    // Scission attendue du fin (sa loi, appliquée à chaque troupeau) et fusion
    // que le compte prédirait au même nombre de groupes (pose uniforme) ; le
    // nombre de troupeaux au début et à la fin de la lecture (LOU, B0).
    let (mut split_sum, mut merge_sum, mut herds_first, mut herds_last) = (0.0f64, 0.0f64, None, 0.0f64);
    let days: u64 = std::env::var("CAIRN_JOURS").ok().and_then(|v| v.parse().ok()).unwrap_or(DAYS);
    for day in 0..days {
        if day == SKIP_DAYS {
            sim.pack_response = Some(Default::default());
        }
        for _ in 0..TICKS_PER_DAY {
            sim.step();
            for (_, p) in sim.fauna.query_mut::<&mut Pack>() {
                p.stomach = 0.0;
                p.meat = 0.0;
                p.condition = 1.0;
            }
        }
        if day >= SKIP_DAYS {
            let (mut heads, mut n, mut sq, mut split) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for (_, (h, pos)) in sim.fauna.query::<(&Herd, &Position)>().iter() {
                if (pos.x - center.0).hypot_p(pos.y - center.1) <= r_tiles + 1.0 {
                    heads += f64::from(h.population);
                    n += 1.0;
                    sq += f64::from(h.population).powi_p(2);
                    if h.population >= 2.0 {
                        split += f64::from(fauna::HERD_SPLIT_PER_HEAD2) * f64::from(h.population).powi_p(2);
                    }
                }
            }
            if n > 0.0 {
                let r_km = fauna::GROUP_CONTACT_TILES / km_to_tiles(1.0);
                let per_cell = n / area * f64::from(cairn_sim::field::ZONE_KM2);
                split_sum += split / n;
                merge_sum += 0.5 * (1.0 - (-(per_cell - 1.0).max(0.0) * std::f64::consts::PI * r_km * r_km / f64::from(cairn_sim::field::ZONE_KM2)).exp_p());
                herds_first.get_or_insert(n);
                herds_last = n;
                k_sum += (sq / n) / (heads / n).powi_p(2);
                k_n += 1;
            }
            for (_, d) in sim.fauna_field.dormant_zones() {
                for (h, g) in d.herds.iter().zip(&d.groups) {
                    heads += f64::from(h.population);
                    n += f64::from(*g);
                }
            }
            if n > 0.0 {
                size_sum += heads / n;
                size_n += 1;
            }
        }
    }
    let r = sim.pack_response.as_ref().unwrap();
    let mut by_view = [[0.0f64; 2]; 3];
    for (&(view, _), row) in &r.functional {
        by_view[view as usize][0] += row[fauna::RESP_HUNGRY];
        by_view[view as usize][1] += row[fauna::RESP_FOUND];
    }
    let hungry: f64 = by_view.iter().map(|v| v[0]).sum();
    let found: f64 = by_view.iter().map(|v| v[1]).sum();
    let rate = |v: [f64; 2]| if v[0] > 0.0 { format!("{:.3}", v[1] / v[0]) } else { "-".into() };
    println!(
        "{mode},{species:?},{biome:?},{per_km2},{:.2},{hungry},{:.3},{},{},{},k={:.2},scission={:.4},fusion_uniforme={:.4},troupeaux={:.0}->{:.0}",
        size_sum / f64::from(size_n.max(1)),
        found / hungry.max(1.0),
        rate(by_view[0]),
        rate(by_view[1]),
        rate(by_view[2]),
        k_sum / f64::from(k_n.max(1)),
        split_sum / f64::from(k_n.max(1)),
        merge_sum / f64::from(k_n.max(1)),
        herds_first.unwrap_or(0.0),
        herds_last
    );
}
