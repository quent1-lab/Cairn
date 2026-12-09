//! Banc **nature sans humains** (chantier CAP, étape 2) : ce que les seules
//! règles de la faune produisent dans un biome, sans bande, sans immigration,
//! sans bord ni abandon (`allow_fauna_immigration = false`, aucun agent).
//!
//! Scène : un carré de 12 km (6 × 6 mailles de pâturage) choisi pour que le
//! biome visé y couvre au moins 75 % des centres de maille, le plus près du
//! point de référence ; `SITE_HEADS` têtes tous les 1,5 km sur
//! toute tuile praticable portant de l'herbe (toundra comprise, contrairement à
//! `scenario::populate`) ; quatre meutes à 4 km du centre, posées une seule
//! fois. Le monde reste ouvert : les troupeaux peuvent sortir du carré.
//!
//! Deux compteurs (règle 5) : la densité dans le carré de recensement, et la
//! charge de ses mailles (demande ÷ production, 1 à l'équilibre du fourrage).
//! Plus la densité sur les mailles occupées, où qu'elles soient.
//!
//! Lecture seule : rien de ce qu'il relève ne touche la trajectoire.
//!
//! Usage : `cargo run --release -p cairn-sim --example cap_nature -- [seeds] [biomes] [années] [out.csv] [côté en mailles] [boite] [sansloups] [deux]`
//! (« echange » : l'espèce de l'autre biome sur chaque site ; « deux » : cerfs et aurochs posés en alternance d'un site à l'autre, quel que soit
//! le biome — HAB, contre-lecture de l'étape 2, point 4 : une boîte d'un seul biome)
//! (seeds et biomes séparés par des virgules ; biomes parmi
//! foret,taiga,toundra,prairie,steppe,savane ; « foret+prairie » : un carré
//! où chacun des deux couvre au moins un quart des centres de maille et les
//! deux ensemble les trois quarts, pour mêler cerfs et aurochs — LOU (a)).

use cairn_core::Portable;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use cairn_core::{TICKS_PER_DAY, WorldSeed, km_to_tiles};
use cairn_sim::fauna::{self, Herd, Pack};
use cairn_sim::{Position, Sim, scenario};
use cairn_worldgen::Biome;

/// Mailles de pâturage par côté du carré de recensement (par défaut ; le
/// 5ᵉ argument le change).
const SIDE_ZONES: i64 = 6;
/// Pas d'échantillonnage, en jours : la croissance du modèle se compte en
/// semaines (doublement en 69 jours au plus).
const SAMPLE_DAYS: u64 = 5;
const START_DAY: u64 = 135;

/// Énergie reçue par l'herbivore `i` (kg de bon fourrage) : Σ kilos × valeur
/// du régime relevé (HAB (b)) ; premier des deux compteurs.
fn energy_kg(sim: &Sim, i: usize) -> f64 {
    let v = fauna::HERBIVORES[i].forage_value();
    (0..2).map(|o| (0..2).map(|t| sim.rangeland.diet[o][i][t] * f64::from(v[t])).sum::<f64>()).sum()
}

fn biome_of(name: &str) -> Biome {
    match name {
        "foret" => Biome::TemperateForest,
        "taiga" => Biome::Taiga,
        "toundra" => Biome::Tundra,
        "prairie" => Biome::Grassland,
        "steppe" => Biome::Steppe,
        "savane" => Biome::Savanna,
        _ => panic!("biome inconnu : {name}"),
    }
}

/// Coin (en mailles) d'un carré où le biome couvre ≥ 75 % des centres de
/// maille, le plus près du point de référence (balayage par anneaux de 4 km).
fn find_square(sim: &Sim, biomes: &[Biome], side_zones: i64) -> Option<(i64, i64)> {
    let side = fauna::RANGE_ZONE_TILES;
    let origin = scenario::reference_seed_point();
    let z0 = fauna::range_zone((origin.0 as f64, origin.1 as f64));
    for ring in 0..200i64 {
        let r = ring * 2; // 2 mailles = 4 km
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let corner = (z0.0 + dx, z0.1 + dy);
                let mut hits = vec![0i64; biomes.len()];
                for j in 0..side_zones {
                    for i in 0..side_zones {
                        let x = (corner.0 + i) as f64 * side + side / 2.0;
                        let y = (corner.1 + j) as f64 * side + side / 2.0;
                        let b = sim.world.worldgen().biome(x as i64, y as i64);
                        if let Some(k) = biomes.iter().position(|&c| c == b) {
                            hits[k] += 1;
                        }
                    }
                }
                let all = side_zones * side_zones;
                let each = biomes.len() == 1 || hits.iter().all(|&h| h * 4 >= all);
                if each && hits.iter().sum::<i64>() * 4 >= all * 3 {
                    return Some(corner);
                }
            }
        }
    }
    None
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds: Vec<u64> = args
        .next()
        .unwrap_or_else(|| "42".into())
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect();
    let biomes: Vec<String> = args
        .next()
        .unwrap_or_else(|| "foret,taiga,toundra,prairie,steppe,savane".into())
        .split(',')
        .map(String::from)
        .collect();
    let years: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(3);
    let out = args.next().unwrap_or_else(|| "out/cap/cap_nature.csv".into());
    // Grande scène (contre-lecture de CAP 3.3) : côté du carré en mailles, et
    // une boîte d'aire égale au carré dont la faune ne sort pas ; une meute
    // par ~200 km² (un territoire réel) au lieu de quatre meutes à 4 km.
    let side_zones: i64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(SIDE_ZONES);
    let boxed = args.next().is_some_and(|s| s == "boite");
    // Témoin sans prédateurs (7ᵉ argument « sansloups »).
    let wolves = !args.next().is_some_and(|s| s == "sansloups");
    // Les deux espèces en alternance (8ᵉ argument « deux »).
    // ou « echange » : chaque site reçoit l'espèce de l'**autre** biome (cerfs en
    // prairie, aurochs en forêt ; HAB, critère du CADRAGE §37.3).
    let placement = args.next();
    let both = placement.as_deref() == Some("deux");
    let swap = placement.as_deref() == Some("echange");
    if let Some(dir) = std::path::Path::new(&out).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let mut csv = std::fs::File::create(&out).unwrap();
    writeln!(
        csv,
        "seed,biome,day,season,heads,herds,predators,packs,sq_heads,sq_density,sq_load,sq_satiation,\
         occ_zones,occ_density,growth,predation,dissolved,pack_condition,pack_meat_days,pack_young,pack_share,pack_local,\
         hungry,roaming,held,acq_fresh,acq_winded,attacks,kills,young,subadults,condition,matured,primiparous,greenup_heads,greenup_c,skipped_heads,\
         adults_died,adults_starved,young_died,young_starved,sq_forage,deer_heads,deer_condition,deer_satiation,deer_f_lt24,deer_f_lt47,deer_f_lt59,deer_f_lt71,\
         deer_c_lt20,deer_c_lt50,deer_c_lt80,lowc_off,lowc_bare,highc_off,highc_bare,mid_sat_off,\
         mothers,nursing_c,others_c,mothers_lowsat,nursing_c_lowsat,others_c_lowsat,\
         rut_mothers,rut_mothers_c,rut_calves,rut_others,rut_others_c,conceived_mothers,conceived_others,mothers_starved,sq_load_eff,\
         aurochs_heads,lions,att_deer,att_aurochs,att_gazelle,att_reindeer,kill_deer,kill_aurochs,kill_gazelle,kill_reindeer,\
         deer_off,aurochs_off,deer_mix,aurochs_mix,deer_off_ground,aurochs_off_ground,\
         deer_shared,aurochs_shared,deer_sat_home,deer_sat_off,aur_sat_home,aur_sat_off,\
         deer_kg_grass_open,deer_kg_browse_open,aurochs_kg_grass_open,aurochs_kg_browse_open,\
         deer_kg_grass_wood,deer_kg_browse_wood,aurochs_kg_grass_wood,aurochs_kg_browse_wood,\
         deer_energy_kg,deer_energy_herds,aurochs_energy_kg,aurochs_energy_herds,mailles_marquees,pk_c_lt20,pk_c_lt50,pk_sortie,repas,repas_dehors"
    )
    .unwrap();

    for &seed in &seeds {
        for name in &biomes {
            let biome: Vec<Biome> = name.split('+').map(biome_of).collect();
            let mut sim = Sim::new(WorldSeed(seed), scenario::REFERENCE_CAPACITY);
            scenario::start_on_day(&mut sim, START_DAY);
            sim.allow_fauna_immigration = false;
            // Runs jumelles (CADRAGE §45) : `CAIRN_FAUNE=<n>` tire la faune
            // autrement dans le même monde (0 ou absent : le tirage de toujours).
            // Posé avant tout placement : l'espèce des meutes en dépend.
            sim.fauna_draw = std::env::var("CAIRN_FAUNE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            let Some(corner) = find_square(&sim, &biome, side_zones) else {
                println!("seed {seed} {name} : aucun carré trouvé");
                continue;
            };
            let side = fauna::RANGE_ZONE_TILES;
            let x0 = corner.0 as f64 * side;
            let y0 = corner.1 as f64 * side;
            let span = side_zones as f64 * side;
            let center = (x0 + span / 2.0, y0 + span / 2.0);

            // Placement : `SITE_HEADS` têtes tous les 1,5 km, en groupes (GRP-1a).
            let pas = km_to_tiles(1.5);
            let mut site = 0usize;
            let mut gy = y0 + pas / 2.0;
            while gy < y0 + span {
                let mut gx = x0 + pas / 2.0;
                while gx < x0 + span {
                    let tile = sim.world.tile(gx as i64, gy as i64);
                    if tile.is_walkable() && tile.biomass > 0 {
                        if both {
                            let sp = if site % 2 == 0 { fauna::Species::Deer } else { fauna::Species::Aurochs };
                            let mut left = fauna::SITE_HEADS;
                            let mut k = 0.0f64;
                            while left > 0.0 {
                                let a = k * 2.399_963;
                                sim.spawn_herd_species(gx + a.cos_p() * 25.0 * k.min(1.0), gy + a.sin_p() * 25.0 * k.min(1.0), left.min(fauna::HERD_START), sp);
                                left -= fauna::HERD_START;
                                k += 1.0;
                            }
                            site += 1;
                        } else if swap {
                            let sp = if fauna::Species::Deer.habitat_factor(tile.biome) >= 1.0 {
                                fauna::Species::Aurochs
                            } else {
                                fauna::Species::Deer
                            };
                            let mut left = fauna::SITE_HEADS;
                            let mut k = 0.0f64;
                            while left > 0.0 {
                                let a = k * 2.399_963;
                                sim.spawn_herd_species(gx + a.cos_p() * 25.0 * k.min(1.0), gy + a.sin_p() * 25.0 * k.min(1.0), left.min(fauna::HERD_START), sp);
                                left -= fauna::HERD_START;
                                k += 1.0;
                            }
                        } else {
                            sim.spawn_heads(gx, gy, fauna::SITE_HEADS);
                        }
                    }
                    gx += pas;
                }
                gy += pas;
            }
            if boxed {
                // Disque d'aire égale au carré.
                sim.fauna_box = Some((center, span / std::f64::consts::PI.sqrt()));
            }
            // Mailles du disque (ou du carré) et leur biome (HAB, contre-lecture
            // de LOU (a), points 3-4) : 8 × 8 tuiles par maille ; une maille est
            // **mixte** si l'habitat du cerf et celui de l'aurochs y couvrent
            // chacun au moins un huitième des tuiles.
            let radius = span / std::f64::consts::PI.sqrt();
            let in_scene = |q: (f64, f64)| {
                if boxed {
                    (q.0 - center.0).powi(2) + (q.1 - center.1).powi(2) <= radius * radius
                } else {
                    q.0 >= x0 && q.0 < x0 + span && q.1 >= y0 && q.1 < y0 + span
                }
            };
            let mut mixed: BTreeSet<(i64, i64)> = BTreeSet::new();
            let mut by_biome: BTreeMap<String, usize> = BTreeMap::new();
            let (mut deer_zones, mut aurochs_zones, mut scene_zones) = (0usize, 0usize, 0usize);
            let zr = (radius / side).ceil() as i64 + 1;
            let zc = fauna::range_zone(center);
            for zy in zc.1 - zr..=zc.1 + zr {
                for zx in zc.0 - zr..=zc.0 + zr {
                    let mid = (zx as f64 * side + side / 2.0, zy as f64 * side + side / 2.0);
                    if !in_scene(mid) {
                        continue;
                    }
                    scene_zones += 1;
                    *by_biome.entry(format!("{:?}", sim.world.worldgen().biome(mid.0 as i64, mid.1 as i64))).or_insert(0) += 1;
                    let (mut d, mut a) = (0, 0);
                    for j in 0..8 {
                        for i in 0..8 {
                            let b = sim.world.worldgen().biome(
                                (zx as f64 * side + (i as f64 + 0.5) * side / 8.0) as i64,
                                (zy as f64 * side + (j as f64 + 0.5) * side / 8.0) as i64,
                            );
                            d += (fauna::Species::Deer.habitat_factor(b) >= 1.0) as i32;
                            a += (fauna::Species::Aurochs.habitat_factor(b) >= 1.0) as i32;
                        }
                    }
                    deer_zones += (d * 2 > 64) as usize;
                    aurochs_zones += (a * 2 > 64) as usize;
                    if d >= 8 && a >= 8 {
                        mixed.insert((zx, zy));
                    }
                }
            }
            // Deux cartes de biomes dans le modèle (HAB) : `worldgen.biome` (humidité
            // au point ; fourrage et habitat des mailles, `zone_biomes`) et le sol
            // d'un troupeau, `world.ground` (tuile de base au centre du chunk de
            // 128 m, humidité interpolée des coins ; habitat d'un troupeau vivant).
            // Part des points (8 × 8 par maille) où elles diffèrent, et sens.
            let mut ecarts: BTreeMap<String, usize> = BTreeMap::new();
            let mut points = 0usize;
            for zy in zc.1 - zr..=zc.1 + zr {
                for zx in zc.0 - zr..=zc.0 + zr {
                    let mid = (zx as f64 * side + side / 2.0, zy as f64 * side + side / 2.0);
                    if !in_scene(mid) {
                        continue;
                    }
                    for j in 0..8 {
                        for i in 0..8 {
                            let x = (zx as f64 * side + (i as f64 + 0.5) * side / 8.0) as i64;
                            let y = (zy as f64 * side + (j as f64 + 0.5) * side / 8.0) as i64;
                            let a = sim.world.worldgen().biome(x, y);
                            let b = sim.world.ground(x, y).biome;
                            points += 1;
                            if a != b {
                                *ecarts.entry(format!("{a:?}→{b:?}")).or_insert(0) += 1;
                            }
                        }
                    }
                }
            }
            println!(
                "seed {seed} {name} : cartes de biomes (worldgen → sol des troupeaux) différentes sur {} points de {points} : {ecarts:?}",
                ecarts.values().sum::<usize>()
            );
            println!(
                "seed {seed} {name} : {scene_zones} mailles dans la scène, centres {by_biome:?} ; \
                 majorité de tuiles d'habitat cerf {deer_zones}, aurochs {aurochs_zones} ; mixtes {}",
                mixed.len()
            );
            if !wolves {
                // Témoin : aucune meute.
            } else if side_zones == SIDE_ZONES && !boxed {
                for i in 0..4i64 {
                    let angle = i as f64 * 1.57;
                    let (x, y) = (center.0 + angle.cos_p() * km_to_tiles(4.0), center.1 + angle.sin_p() * km_to_tiles(4.0));
                    if sim.world.tile(x as i64, y as i64).is_walkable() {
                        sim.spawn_pack(x, y, fauna::PACK_START);
                    }
                }
            } else {
                // Une meute par ~200 km², en spirale de tournesol dans le carré.
                let km2 = (side_zones * side_zones * 4) as f64;
                let n = (km2 / 200.0).round().max(1.0) as usize;
                for k in 0..n {
                    let r = 0.45 * span * ((k as f64 + 0.5) / n as f64).sqrt();
                    let a = k as f64 * 2.399_963;
                    let (x, y) = (center.0 + a.cos_p() * r, center.1 + a.sin_p() * r);
                    if sim.world.tile(x as i64, y as i64).is_walkable() {
                        sim.spawn_pack(x, y, fauna::PACK_START);
                    }
                }
            }
            // Production des mailles du carré (kg/jour) : pure du worldgen.
            let zones: Vec<(i64, i64)> = (0..side_zones)
                .flat_map(|j| (0..side_zones).map(move |i| (corner.0 + i, corner.1 + j)))
                .collect();
            let production: f32 = zones.iter().map(|&z| sim.rangeland.production(sim.world.worldgen(), z)).sum();
            let in_square = |p: (f64, f64)| p.0 >= x0 && p.0 < x0 + span && p.1 >= y0 && p.1 < y0 + span;
            let area_km2 = (side_zones * side_zones * 4) as f32;
            let started = std::time::Instant::now();
            let mut year_rows: Vec<(f32, f32, f32)> = Vec::new();
            sim.fauna_flows = Default::default();
            // La durée d'une marque de meute (LOU (c3)) : `CAIRN_MARQUE_JOURS`
            // (défaut `fauna::PACK_MARK_DAYS`), pour tourner aux deux bouts.
            if let Some(d) = std::env::var("CAIRN_MARQUE_JOURS").ok().and_then(|v| v.parse().ok()) {
                sim.pack_mark_days = d;
            }
            // La mortalité de fond des loups adultes (LOU, fond sans l'homme moderne) :
            // `CAIRN_FOND` (défaut `fauna::WOLF_ADULT_DEATH`), pour tourner aux deux bouts.
            if let Some(f) = std::env::var("CAIRN_FOND").ok().and_then(|v| v.parse().ok()) {
                sim.pack_adult_death = f;
            }
            // Les morts des loups (CADRAGE §48.1) : `CAIRN_MORTS_ENTIERES=0` garde le
            // modèle d'avant (fractions de loup), pour un témoin.
            sim.pack_whole_deaths = !std::env::var("CAIRN_MORTS_ENTIERES").is_ok_and(|v| v == "0");
            // Les solitaires (CADRAGE §47.1, §48.2) : `CAIRN_SOLITAIRES=0` garde les
            // dispersants en groupe, pour un témoin.
            sim.pack_solitaires = !std::env::var("CAIRN_SOLITAIRES").is_ok_and(|v| v == "0");
            // La faim passe la frontière (CADRAGE §49.3) : `CAIRN_FRONTIERE=<niveau>` (0 : mur).
            if let Some(f) = std::env::var("CAIRN_FRONTIERE").ok().and_then(|v| v.parse::<f32>().ok()) {
                sim.pack_hunger_border = f;
            }
            // La boîte fermée (LOU, CADRAGE §47.3) : `CAIRN_BOITE_FERMEE=1`, son bord est une
            // côte et les dispersants n'en émigrent plus.
            sim.fauna_box_closed = std::env::var("CAIRN_BOITE_FERMEE").is_ok_and(|v| v == "1");
            // La voie B (LOU, CADRAGE §51) : `CAIRN_VOIE_B=1` verse chaque troupeau dans le
            // compte de sa maille, et les meutes chassent dans les comptes, avec la fuite ;
            // `CAIRN_VOIE_B=seule` : la rencontre seule de §42 (contre-épreuve).
            if let Ok(v) = std::env::var("CAIRN_VOIE_B")
                && (v == "1" || v == "seule")
            {
                sim.fauna_to_counts();
                sim.pack_count_flight = v == "1";
                // Le passage entre comptes (§52) : `CAIRN_PASSAGE=0` l'éteint (témoin de B0, a94a807).
                sim.count_spread = !std::env::var("CAIRN_PASSAGE").is_ok_and(|v| v == "0");
            }
            // L'instrument des meutes (LOU (c)) : `CAIRN_REPONSE=<préfixe>` l'allume et écrit
            // `<préfixe>_<seed>_<biomes>.csv` : `#f` (réponse fonctionnelle, par an du banc),
            // `#g` (taille des groupes, par an du banc), `#n` (réponse numérique, par meute et par
            // an du calendrier, en fin de run). Observation seule.
            // Rencontres entre meutes et loups tués, cumulés sur l'an du banc (LOU (c5)).
            let mut strife_year = (0u64, 0u64);
            let mut reponse = std::env::var("CAIRN_REPONSE").ok().map(|base| {
                sim.pack_response = Some(Default::default());
                let path = format!("{base}_{seed}_{name}.csv");
                if let Some(dir) = std::path::Path::new(&path).parent() {
                    std::fs::create_dir_all(dir).unwrap();
                }
                let mut f = std::fs::File::create(&path).unwrap();
                writeln!(
                    f,
                    "#f,an,vue,classe,affame,tenue,trouvee,att_cerf,att_aur,att_gaz,att_ren,pris_cerf,pris_aur,pris_gaz,pris_ren,\
                     g_cerf,g_aur,g_gaz,g_ren,t_cerf,t_aur,t_gaz,t_ren,disque,percus,un_disque,un_percu\n\
                     #g,an,espece,couvert,tetes,groupes\n\
                     #l,an,rencontres_meutes,morts_lutte\n\
                     #n,meute,an,espece,loups_jours,prises,viande_kg,nes,morts_fond,morts_faim,dispersants,debut,fin,morts_lutte,jours_route,installes,emigres,km_installation,route_fond,route_faim,route_lutte,route_perdus,rejoints,absorbe\n\
                     #v,meute,an,espece,jours,mailles_an,mailles_90j,proies_km2,partagees"
                )
                .unwrap();
                f
            });

            // Le domaine vital simulé (CADRAGE §49.2, pré-mortem point 1) : les
            // mailles de 4 km² où chaque meute fixée se trouve en fin de jour (un
            // relevé par jour, comme un collier VHF), par an et par 90 jours, et
            // les proies de ces mailles. Observation seule.
            let mut dv: BTreeMap<(u64, u64), (u8, BTreeSet<(i64, i64)>, u32)> = BTreeMap::new();
            let mut dv90: BTreeMap<(u64, u64), BTreeSet<(i64, i64)>> = BTreeMap::new();
            let mut prey_year: BTreeMap<(u64, (i64, i64)), f64> = BTreeMap::new();
            for day in 0..years * 360 {
                for _ in 0..TICKS_PER_DAY {
                    sim.step();
                }
                if let (Some(f), true) = (reponse.as_mut(), (day + 1) % 360 == 0) {
                    let r = sim.pack_response.as_mut().unwrap();
                    let year = (day + 1) / 360;
                    for (&(view, class), row) in &r.functional {
                        let cells: Vec<String> = row.iter().map(|v| format!("{v}")).collect();
                        writeln!(f, "#f,{year},{view},{class},{}", cells.join(",")).unwrap();
                    }
                    for (&(sp, cover), g) in &r.groups {
                        writeln!(f, "#g,{year},{sp},{cover},{},{}", g[0], g[1]).unwrap();
                    }
                    writeln!(f, "#l,{year},{},{}", strife_year.0, strife_year.1).unwrap();
                    strife_year = (0, 0);
                    r.functional.clear();
                    r.groups.clear();
                }
                // Profil des phases (feature `profile`), tous les 30 jours.
                #[cfg(feature = "profile")]
                if (day + 1) % 30 == 0 {
                    let h: Vec<u64> = fauna::HERD_PROF.iter().map(|a| a.load(std::sync::atomic::Ordering::Relaxed) / 1_000_000).collect();
                    eprintln!("jour {} :\n{}troupeaux (ms) : menace {} pâture {} - {} demande {} ; chunks générés {}", day + 1, sim.prof.report(), h[0], h[1], h[2], h[3], sim.world.generated);
                }
                if (day + 1) % SAMPLE_DAYS != 0 {
                    continue;
                }
                let mut heads = 0.0f32;
                let mut herds = 0usize;
                let mut sq_heads = 0.0f32;
                let mut sq_demand = 0.0f32;
                let mut sq_sat = 0.0f32;
                // Structure d'âge et réserves (CHA-5 B1, observation seule).
                let (mut all_young, mut all_sub, mut all_cond) = (0.0f32, 0.0f32, 0.0f32);
                // Le cerf seul (HIV-0) : la taïga mêle renne et cerf.
                // Part d'entretien m du bilan d'énergie de HIV-1a : têtes de cerf dont
                // la nourriture est sous chaque valeur de m (0,24 ; 0,47 ; 0,59 ; 0,71).
                let (mut deer, mut deer_cond, mut deer_sat) = (0.0f32, 0.0f32, 0.0f32);
                // Aurochs (LOU (a) : la boîte mêle cerfs et aurochs).
                let mut aurochs = 0.0f32;
                // HAB : têtes hors de l'habitat de leur espèce (biome de la tuile
                // où est le troupeau) et têtes dans une maille mixte.
                let (mut deer_off, mut aurochs_off, mut deer_mix, mut aurochs_mix) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                // Le même, sur le sol que lit le modèle (`world.ground`).
                let (mut deer_off_g, mut aurochs_off_g) = (0.0f32, 0.0f32);
                // Satiété par espèce chez elle et hors de chez elle, et têtes de
                // chaque maille par espèce (HAB, contre-lecture, points 1-3).
                let mut sat = [[0.0f32; 2]; 2];
                let mut zone_heads: BTreeMap<(i64, i64), [f32; 2]> = BTreeMap::new();
                let mut deer_below = [0.0f32; 4];
                // Condition par troupeau (HIV, observation) : têtes de cerf sous 0,2,
                // 0,5 et 0,8 de réserves ; et, chez les troupeaux maigres (< 0,5) et
                // gras (≥ 0,8), leur temps récent hors habitat et sur maille rase.
                let mut deer_c_below = [0.0f32; 3];
                let (mut low, mut low_off, mut low_bare) = (0.0f32, 0.0f32, 0.0f32);
                let (mut high, mut high_off, mut high_bare) = (0.0f32, 0.0f32, 0.0f32);
                // Têtes de cerf dont la satiété est entre 0,59 et 0,71 : leur temps
                // récent hors habitat dit si c'est le facteur d'habitat (0,6) ou la maille.
                let (mut mid, mut mid_off) = (0.0f32, 0.0f32);
                let mut sq_demand_eff = 0.0f32;
                let (mut mothers, mut nursing_c, mut others, mut others_c) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                let (mut mothers_ls, mut nursing_c_ls, mut others_ls, mut others_c_ls) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
                let mut occ: BTreeMap<(i64, i64), f32> = BTreeMap::new();
                for (_, (h, p)) in sim.fauna.query::<(&Herd, &Position)>().iter() {
                    heads += h.population;
                    herds += 1;
                    all_young += h.young;
                    all_sub += h.subadults;
                    all_cond += h.mean_condition() * h.population;
                    let off = h.species.habitat_factor(sim.world.worldgen().biome(p.x.floor() as i64, p.y.floor() as i64)) < 1.0;
                    let mix = mixed.contains(&fauna::range_zone((p.x, p.y)));
                    let off_g = h.species.habitat_factor(sim.world.ground(p.x.floor() as i64, p.y.floor() as i64).biome) < 1.0;
                    let sp = match h.species {
                        fauna::Species::Deer => Some(0),
                        fauna::Species::Aurochs => Some(1),
                        _ => None,
                    };
                    if let Some(i) = sp {
                        sat[i][off_g as usize] += h.satiation.min(1.0) * h.population;
                        zone_heads.entry(fauna::range_zone((p.x, p.y))).or_insert([0.0; 2])[i] += h.population;
                    }
                    if h.species == fauna::Species::Aurochs {
                        aurochs += h.population;
                        aurochs_off += h.population * off as u8 as f32;
                        aurochs_mix += h.population * mix as u8 as f32;
                        aurochs_off_g += h.population * off_g as u8 as f32;
                    }
                    if h.species == fauna::Species::Deer {
                        deer_off += h.population * off as u8 as f32;
                        deer_mix += h.population * mix as u8 as f32;
                        deer_off_g += h.population * off_g as u8 as f32;
                    }
                    if h.species == fauna::Species::Deer {
                        deer += h.population;
                        deer_cond += h.mean_condition() * h.population;
                        // REP-2 : les deux réserves, et sur les troupeaux qui
                        // trouvent moins de 90 % de leur ration.
                        let rest = h.population - h.mothers;
                        mothers += h.mothers;
                        nursing_c += h.nursing_condition * h.mothers;
                        others += rest;
                        others_c += h.condition * rest;
                        if h.satiation < 0.9 {
                            mothers_ls += h.mothers;
                            nursing_c_ls += h.nursing_condition * h.mothers;
                            others_ls += rest;
                            others_c_ls += h.condition * rest;
                        }
                        deer_sat += h.satiation.min(1.0) * h.population;
                        for (k, m) in [0.24f32, 0.47, 0.59, 0.71].into_iter().enumerate() {
                            if h.satiation < m {
                                deer_below[k] += h.population;
                            }
                        }
                        for (k, c) in [0.2f32, 0.5, 0.8].into_iter().enumerate() {
                            if h.mean_condition() < c {
                                deer_c_below[k] += h.population;
                            }
                        }
                        if (0.59..0.71).contains(&h.satiation) {
                            mid += h.population;
                            mid_off += h.obs_off_habitat * h.population;
                        }
                        if h.mean_condition() < 0.5 {
                            low += h.population;
                            low_off += h.obs_off_habitat * h.population;
                            low_bare += h.obs_bare * h.population;
                        } else if h.mean_condition() >= 0.8 {
                            high += h.population;
                            high_off += h.obs_off_habitat * h.population;
                            high_bare += h.obs_bare * h.population;
                        }
                    }
                    *occ.entry(fauna::range_zone((p.x, p.y))).or_insert(0.0) += h.population;
                    if in_square((p.x, p.y)) {
                        sq_heads += h.population;
                        sq_demand += h.population * h.species.daily_ration_kg();
                        sq_demand_eff += h.forage_heads() * h.species.daily_ration_kg();
                        sq_sat += h.population * h.satiation.min(1.0);
                    }
                }
                // La voie B : les têtes des comptes (ni réserves ni satiété par troupeau).
                for (&z, d) in sim.fauna_field.dormant_zones() {
                    for h in &d.herds {
                        heads += h.population;
                        let i = match h.species {
                            fauna::Species::Deer => 0,
                            fauna::Species::Aurochs => 1,
                            _ => continue,
                        };
                        if i == 0 {
                            deer += h.population;
                        } else {
                            aurochs += h.population;
                        }
                        zone_heads.entry(z).or_insert([0.0; 2])[i] += h.population;
                        *occ.entry(z).or_insert(0.0) += h.population;
                        if in_square(cairn_sim::field::zone_center(z)) {
                            sq_heads += h.population;
                            sq_demand += h.population * h.species.daily_ration_kg();
                        }
                    }
                }
                // Têtes de chaque espèce dans une maille où l'autre a des têtes.
                let (mut deer_shared, mut aurochs_shared) = (0.0f32, 0.0f32);
                for z in zone_heads.values() {
                    if z[0] > 0.0 && z[1] > 0.0 {
                        deer_shared += z[0];
                        aurochs_shared += z[1];
                    }
                }
                let mean_sat = |i: usize, off: usize, n: f32| if n > 0.0 { sat[i][off] / n } else { f32::NAN };
                let deer_sat_home = mean_sat(0, 0, deer - deer_off_g);
                let deer_sat_off = mean_sat(0, 1, deer_off_g);
                let aur_sat_home = mean_sat(1, 0, aurochs - aurochs_off_g);
                let aur_sat_off = mean_sat(1, 1, aurochs_off_g);
                let (mut predators, mut packs) = (0.0f32, 0usize);
                let (mut p_cond, mut p_meat, mut p_young) = (0.0f32, 0.0f32, 0.0f32);
                let mut lions = 0.0f32;
                for (_, p) in sim.fauna.query::<&Pack>().iter() {
                    if p.species == fauna::Species::CaveLion {
                        lions += p.population;
                    }
                    predators += p.population;
                    packs += 1;
                    p_cond += p.condition * p.population;
                    p_meat += p.meat;
                    p_young += p.young;
                }
                // Part des loups qui mangent (territoire, C3) et loups à 8 km, vus
                // de chaque meute, moyennés à proportion des loups (contre-lecture 3.3).
                let packs_pos: Vec<((f64, f64), f32)> =
                    sim.fauna.query::<(&Pack, &Position)>().iter().map(|(_, (p, q))| ((q.x, q.y), p.population)).collect();
                let r2 = fauna::PREDATOR_TERRITORY_TILES * fauna::PREDATOR_TERRITORY_TILES;
                let (mut share_w, mut local_w) = (0.0f32, 0.0f32);
                for &(p0, n0) in &packs_pos {
                    let local: f32 = packs_pos
                        .iter()
                        .filter(|(p, _)| (p.0 - p0.0).powi_p(2) + (p.1 - p0.1).powi_p(2) <= r2)
                        .map(|(_, n)| n)
                        .sum();
                    share_w += n0;
                    local_w += local * n0;
                }
                let pack_share = if predators > 0.0 { share_w / predators } else { 0.0 };
                let pack_local = if predators > 0.0 { local_w / predators } else { 0.0 };
                // Réserves moyennes des loups, viande en jours de ration, louveteaux (CAP 3.3).
                let pack_condition = if predators > 0.0 { p_cond / predators } else { 0.0 };
                let pack_meat_days = if predators > 0.0 { p_meat / (predators * fauna::WOLF_RATION_KG_DAY) } else { 0.0 };
                let season = sim
                    .climate
                    .season(center.1 as i64, sim.time)
                    .map_or("-".to_string(), |s| format!("{s:?}"));
                let sq_density = sq_heads / area_km2;
                let sq_load = sq_demand / production.max(1e-6);
                let sq_satiation = if sq_heads > 0.0 { sq_sat / sq_heads } else { 0.0 };
                // Fourrage sur pied moyen du carré, kg/km² (HIV-0) : lu sans
                // rien écrire ; sans humains, le champ ne s'endort pas, toutes
                // les mailles du carré sont vivantes.
                let sq_forage = zones
                    .iter()
                    .map(|&z| sim.rangeland.peek_stock(sim.world.worldgen(), &sim.climate, z, sim.time).iter().sum::<f32>())
                    .sum::<f32>()
                    / area_km2;
                let occ_density = if occ.is_empty() { 0.0 } else { heads / (occ.len() as f32 * 4.0) };
                let f = sim.fauna_flows;
                // Le territoire (CADRAGE §49.2) : mailles de 4 km² marquées de frais ;
                // réserves et sorties des meutes fixées (§49.3, pré-mortem point 3).
                let today = sim.time.tick / TICKS_PER_DAY;
                let fresh = sim.pack_marks.values().filter(|&&(_, d)| today < d + sim.pack_mark_days).count();
                let (mut settled, mut c20, mut c50, mut out) = (0u32, 0u32, 0u32, 0u32);
                let (year, quarter) = (day as u64 / 360, day as u64 / 90);
                for (z, &h) in &occ {
                    *prey_year.entry((year, *z)).or_insert(0.0) += f64::from(h);
                }
                for (_, (id, p, pos)) in sim.fauna.query::<(&fauna::FaunaId, &Pack, &Position)>().iter() {
                    if p.seeking {
                        continue;
                    }
                    settled += 1;
                    c20 += u32::from(p.condition < 0.2);
                    c50 += u32::from(p.condition < 0.5);
                    out += u32::from(p.foray > 0);
                    let z = fauna::range_zone((pos.x, pos.y));
                    let e = dv.entry((id.0, year)).or_insert_with(|| (p.species as u8, BTreeSet::new(), 0));
                    e.1.insert(z);
                    e.2 += 1;
                    dv90.entry((id.0, quarter)).or_default().insert(z);
                }
                let share = |n: u32| if settled > 0 { n as f32 / settled as f32 } else { 0.0 };
                writeln!(
                    csv,
                    "{seed},{name},{},{season},{heads:.0},{herds},{predators:.1},{packs},{sq_heads:.0},{sq_density:.2},\
                     {sq_load:.3},{sq_satiation:.3},{},{occ_density:.2},{:.1},{:.1},{:.1},{pack_condition:.3},{pack_meat_days:.2},{p_young:.2},{pack_share:.3},{pack_local:.1},{},{},{},{},{},{},{},{:.1},{:.1},{:.3},{:.2},{:.2},{:.1},{:.3},{:.1},{:.3},{:.3},{:.3},{:.3},{sq_forage:.0},{deer:.0},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.1},{:.3},{:.3},{:.1},{:.3},{:.3},{:.1},{:.3},{:.1},{:.1},{:.3},{:.2},{:.2},{:.3},{:.3},{aurochs:.0},{lions:.1},{},{},{},{},{},{},{},{},{deer_off:.0},{aurochs_off:.0},{deer_mix:.0},{aurochs_mix:.0},{deer_off_g:.0},{aurochs_off_g:.0},{deer_shared:.0},{aurochs_shared:.0},{deer_sat_home:.3},{deer_sat_off:.3},{aur_sat_home:.3},{aur_sat_off:.3},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{},{:.4},{:.4},{:.4},{},{}",
                    day + 1,
                    occ.len(),
                    f.growth,
                    f.predation,
                    f.dissolved,
                    f.hunt.hungry,
                    f.hunt.roaming,
                    f.hunt.held,
                    f.hunt.acquired_fresh,
                    f.hunt.acquired_winded,
                    f.hunt.attacks,
                    f.hunt.kills,
                    all_young,
                    all_sub,
                    if heads > 0.0 { all_cond / heads } else { 0.0 },
                    f.life.matured,
                    f.life.primiparous,
                    f.life.greenup_heads,
                    if f.life.greenup_heads > 0.0 { f.life.greenup_condition / f.life.greenup_heads } else { f32::NAN },
                    f.life.skipped_heads,
                    f.life.adults_died,
                    f.life.adults_starved,
                    f.life.young_died,
                    f.life.young_starved,
                    if deer > 0.0 { deer_cond / deer } else { f32::NAN },
                    if deer > 0.0 { deer_sat / deer } else { f32::NAN },
                    deer_below[0] / deer.max(1e-6),
                    deer_below[1] / deer.max(1e-6),
                    deer_below[2] / deer.max(1e-6),
                    deer_below[3] / deer.max(1e-6),
                    deer_c_below[0] / deer.max(1e-6),
                    deer_c_below[1] / deer.max(1e-6),
                    deer_c_below[2] / deer.max(1e-6),
                    if low > 0.0 { low_off / low } else { f32::NAN },
                    if low > 0.0 { low_bare / low } else { f32::NAN },
                    if high > 0.0 { high_off / high } else { f32::NAN },
                    if high > 0.0 { high_bare / high } else { f32::NAN },
                    if mid > 0.0 { mid_off / mid } else { f32::NAN },
                    mothers,
                    if mothers > 0.0 { nursing_c / mothers } else { f32::NAN },
                    if others > 0.0 { others_c / others } else { f32::NAN },
                    mothers_ls,
                    if mothers_ls > 0.0 { nursing_c_ls / mothers_ls } else { f32::NAN },
                    if others_ls > 0.0 { others_c_ls / others_ls } else { f32::NAN },
                    f.life.rut_mothers,
                    if f.life.rut_mothers > 0.0 { f.life.rut_mothers_c / f.life.rut_mothers } else { f32::NAN },
                    f.life.rut_calves,
                    f.life.rut_others,
                    if f.life.rut_others > 0.0 { f.life.rut_others_c / f.life.rut_others } else { f32::NAN },
                    f.life.conceived_mothers,
                    f.life.conceived_others,
                    f.life.mothers_starved,
                    sq_demand_eff / production.max(1e-6),
                    f.hunt.attacks_by[0],
                    f.hunt.attacks_by[1],
                    f.hunt.attacks_by[2],
                    f.hunt.attacks_by[3],
                    f.hunt.kills_by[0],
                    f.hunt.kills_by[1],
                    f.hunt.kills_by[2],
                    f.hunt.kills_by[3],
                    sim.rangeland.diet[0][0][0],
                    sim.rangeland.diet[0][0][1],
                    sim.rangeland.diet[0][1][0],
                    sim.rangeland.diet[0][1][1],
                    sim.rangeland.diet[1][0][0],
                    sim.rangeland.diet[1][0][1],
                    sim.rangeland.diet[1][1][0],
                    sim.rangeland.diet[1][1][1],
                    energy_kg(&sim, 0),
                    sim.rangeland.fed[0],
                    energy_kg(&sim, 1),
                    sim.rangeland.fed[1],
                    fresh,
                    share(c20),
                    share(c50),
                    share(out),
                    f.hunt.meals,
                    f.hunt.meals_abroad
                )
                .unwrap();
                csv.flush().unwrap();
                strife_year.0 += sim.fauna_flows.hunt.strife_meetings;
                strife_year.1 += sim.fauna_flows.hunt.strife_deaths;
                sim.fauna_flows = Default::default();
                year_rows.push((sq_density, sq_load, predators));
                if (day + 1) % 360 == 0 {
                    let mut d: Vec<f32> = year_rows.iter().map(|r| r.0).collect();
                    d.sort_by(f32::total_cmp);
                    let load_med = {
                        let mut l: Vec<f32> = year_rows.iter().map(|r| r.1).collect();
                        l.sort_by(f32::total_cmp);
                        l[l.len() / 2]
                    };
                    println!(
                        "seed {seed} {name} an {} : carré min {:.1} méd {:.1} têtes/km², charge méd {load_med:.2}, \
                         occupé {occ_density:.1} /km² sur {} mailles, prédateurs {predators:.0}, {herds} troupeaux, {:.0} s",
                        (day + 1) / 360,
                        d[0],
                        d[d.len() / 2],
                        occ.len(),
                        started.elapsed().as_secs_f64()
                    );
                    year_rows.clear();
                }
            }
            if let Some(f) = reponse.as_mut() {
                let mut visits: BTreeMap<(u64, (i64, i64)), u32> = BTreeMap::new();
                for (&(_, year), (_, zs, _)) in &dv {
                    for z in zs {
                        *visits.entry((year, *z)).or_insert(0) += 1;
                    }
                }
                for (&(id, year), (sp, zs, days)) in &dv {
                    let q: Vec<usize> = (year * 4..year * 4 + 4).filter_map(|q| dv90.get(&(id, q)).map(|z| z.len())).collect();
                    let m90 = if q.is_empty() { 0.0 } else { q.iter().sum::<usize>() as f64 / q.len() as f64 };
                    let prey: f64 = zs.iter().map(|z| prey_year.get(&(year, *z)).copied().unwrap_or(0.0) / 360.0).sum::<f64>() / (4.0 * zs.len() as f64);
                    let shared = zs.iter().filter(|z| visits[&(year, **z)] > 1).count();
                    writeln!(f, "#v,{id},{year},{sp},{days},{},{m90:.1},{prey:.2},{shared}", zs.len()).unwrap();
                }
                for (&(id, year), y) in &sim.pack_response.as_ref().unwrap().numerical {
                    writeln!(
                        f,
                        "#n,{id},{year},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        y.species, y.wolf_days, y.kills, y.meat_kg, y.born, y.died_background, y.died_starved,
                        y.dispersers, y.first, y.last, y.died_strife, y.seeking_days, y.settled, y.emigrated, y.settled_km,
                        y.road_background, y.road_starved, y.road_strife, y.road_lost, y.joined, y.absorbed
                    )
                    .unwrap();
                }
            }
        }
    }
}
