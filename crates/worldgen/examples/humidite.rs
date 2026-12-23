//! HUM-0 — l'humidité, lue à deux échelles (`docs/domaines/monde/chantiers/HUM-0.md`).
//!
//! - `marches` : des transects de tuiles consécutives (plan et globe), l'humidité à chaque tuile ; par transect, le
//!   plus grand saut d'une tuile à la voisine, le nombre de sauts au-dessus de 10⁻⁴ par km, et la part de la variation
//!   totale portée par ces sauts. Une humidité continue à l'échelle de la tuile n'a aucun saut de 10⁻⁴ (sa pente
//!   naturelle est d'environ 1 sur 256 km, soit 10⁻⁵ par tuile).
//! - `bandes` : l'humidité des terres par bande de latitude (globe : 6 × M × M points, bandes de 5° ; plan : bandes
//!   de λ = 1/18, une fenêtre de 4 000 km de l'équateur au pôle), avec la part des terres sous 0,25 (le seuil du désert
//!   chaud de `Biome::classify`) et la part en désert (chaud ou froid) de la classification.
//!
//! `cargo run --release -p cairn-worldgen --example humidite -- marches [seeds a..b] [longueur] [transects]`
//! `cargo run --release -p cairn-worldgen --example humidite -- bandes [seeds a..b] [M]`
//! `cargo run --release -p cairn-worldgen --example humidite -- convergence [seeds]` (64, 128, 256 pas)
//! `cargo run --release -p cairn-worldgen --example humidite -- cibles [seeds]` (transects ciblés)
//! `cargo run --release -p cairn-worldgen --example humidite -- points [seeds] [M]` (comparaison point à point)
//! `cargo run --release -p cairn-worldgen --example humidite -- remontee [seeds] [plan|globe] [M] [ρ]` (HUM-1 :
//!   longueur de la remontée jusqu'à la pleine mer, humidité, forêt et désert des terres à 64, 256, 2 048, 4 096 pas)
//! `cargo run --release -p cairn-worldgen --example humidite -- plafond [seeds] [plan|globe] [M]` (HUM-1b : écart au
//!   plafond de 4 096 pas et coût, pour des plafonds de 64 à 2 048)
//! `cargo run --release -p cairn-worldgen --example humidite -- pieds [seeds] [M]` (HUM-1, débat 1 : la porte du calme)
//! `cargo run --release -p cairn-worldgen --example humidite -- nettete [seeds] [M]` (HUM-2a : netteté des bords, le long
//!   du vent et en travers)
//! `cargo run --release -p cairn-worldgen --example humidite -- ombres [seeds] [M]` (SEC : rapport d'assèchement des
//!   chaînes sur le globe, et des plaines de même longueur)
//! `cargo run --release -p cairn-worldgen --example humidite -- plaines [seeds] [M]` (OMB : h des terres plates selon
//!   la distance à la mer et selon le trajet au vent sur terre)
//! `cargo run --release -p cairn-worldgen --example humidite -- profil plan|globe <seed> <x0> <y0> <longueur> <pas> [x|y]`
//! `cargo run --release -p cairn-worldgen --example humidite -- serie plan|globe <seed> <x0> <y0> <longueur> [x|y]`

use cairn_core::Portable;
use cairn_core::globe::Globe;
use cairn_core::scale::km_to_tiles;
use cairn_core::WorldSeed;
use cairn_worldgen::{Biome, WorldGen, WorldGenConfig};

const G: Globe = Globe::CAIRN;

/// Le monde du globe de la seed, avec les variantes du mélange (HUM-2a) lues dans l'environnement : `HUM_R` (le
/// rapport de l'étalement à la largeur d'une bande, 0 = la croix de HUM-0a), `HUM_REMONTEE` (présent :
/// la remontée par requête au lieu de la grille), `HUM_STEPS` (son plafond) et `HUM_LAMBDA` (SEC : la longueur de
/// recyclage de la Terre, en km ; 0 : la pluie de base du plan) ; `HUM_SUB` (SUB-2 : la descente au pic, hPa/j) ;
/// `HUM_OMB` (OMB : 0 éteint le mélange qui paie le relief).
fn globe_w(seed: u64) -> WorldGen {
    let mut cfg = WorldGenConfig::default();
    if let Ok(r) = std::env::var("HUM_R") {
        cfg.humidity.eddy_ratio = r.parse().unwrap();
    }
    cfg.humidity.grid = std::env::var("HUM_REMONTEE").is_err();
    if let Ok(l) = std::env::var("HUM_LAMBDA") {
        cfg.humidity.recycling_length_km = l.parse().unwrap();
    }
    // SUB-2 : la descente au pic de la ceinture subtropicale, en hPa/j (0 : sans subsidence).
    if let Ok(o) = std::env::var("HUM_SUB") {
        cfg.humidity.subsidence_omega_peak = o.parse().unwrap();
    }
    // OMB : le mélange qui paie le relief (0 : éteint, la grille de SUB).
    if let Ok(o) = std::env::var("HUM_OMB") {
        cfg.humidity.eddy_pays_relief = o != "0";
    }
    // OMB, instrument : le nombre de tronçons d'un saut, et la pluie des sauts dans p (0 : non comptée).
    if let Ok(n) = std::env::var("HUM_OMB_TRONCONS") {
        cfg.humidity.eddy_jump_pieces = n.parse().unwrap();
    }
    if let Ok(o) = std::env::var("HUM_OMB_PLUIE") {
        cfg.humidity.eddy_jump_rain = o != "0";
    }
    if let Ok(n) = std::env::var("HUM_STEPS") {
        cfg.humidity.steps = n.parse().unwrap();
    }
    WorldGen::globe_with_config(WorldSeed(seed), G, cfg)
}
const SAUT: f64 = 1e-4;

/// Un générateur congruentiel pour placer les transects (hors simulation).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn seeds(arg: Option<&String>) -> Vec<u64> {
    match arg {
        Some(s) if s.contains("..") => {
            let (a, b) = s.split_once("..").unwrap();
            (a.parse().unwrap()..b.parse().unwrap()).collect()
        }
        Some(s) => s.split(',').map(|x| x.parse().unwrap()).collect(),
        None => vec![42, 7, 1337, 2024],
    }
}

/// Statistiques d'un transect : (plus grand saut, sauts > SAUT, somme des sauts > SAUT, variation totale, sauts isolés).
///
/// Un saut **isolé** dépasse SAUT et dix fois la médiane des écarts de ses 20 voisins (10 de chaque côté) : une marche,
/// et non une pente raide (sur une pente, les écarts voisins sont du même ordre). Ajouté après la première mesure
/// (HUM-0a, P1 : les dépassements restants étaient des pentes lisses).
fn stats(h: &[f64]) -> (f64, usize, f64, f64, usize) {
    let d: Vec<f64> = h.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    let mut max = 0.0f64;
    let mut n = 0;
    let mut s_saut = 0.0;
    let mut tot = 0.0;
    let mut isoles = 0;
    for (i, &x) in d.iter().enumerate() {
        max = max.max(x);
        tot += x;
        if x > SAUT {
            n += 1;
            s_saut += x;
            let mut v: Vec<f64> = (i.saturating_sub(10)..(i + 11).min(d.len())).filter(|&j| j != i).map(|j| d[j]).collect();
            v.sort_by(|a, b| a.total_cmp(b));
            if x > 10.0 * v[v.len() / 2] {
                isoles += 1;
            }
        }
    }
    (max, n, s_saut, tot, isoles)
}

fn marches(seeds: &[u64], len: i64, k: usize) {
    println!("# marches : transects de {len} tuiles ({:.1} km), {k} par seed et par monde, seuil {SAUT:e}", len as f64 * 2e-3);
    println!("monde\tseed\tt\tlat_ou_y\th_moy\tmax_saut\tsauts\tsauts_par_km\tpart_sauts\tisoles");
    let mut bilan = Vec::new();
    for &seed in seeds {
        for monde in ["plan", "globe"] {
            let w = if monde == "plan" { WorldGen::new(WorldSeed(seed)) } else { globe_w(seed) };
            let mut rng = Lcg(seed ^ 0x5eed_0000);
            let mut pire = 0.0f64;
            let mut part = 0.0;
            for t in 0..k {
                // Transect le long de x (vertical un sur deux : le long de y).
                let le_long_de_x = t % 2 == 0;
                let (x0, y0, lieu) = if monde == "plan" {
                    let x0 = (rng.next() * km_to_tiles(4000.0)) as i64;
                    let y0 = (rng.next() * km_to_tiles(4000.0)) as i64; // de l'équateur au pôle
                    (x0, y0, format!("{:.0}km({x0},{y0})", y0 as f64 * 2e-3))
                } else {
                    let f = (rng.next() * 6.0) as i64;
                    let i = (rng.next() * (G.n - len) as f64) as i64;
                    let j = (rng.next() * (G.n - len) as f64) as i64;
                    let (lat, _) = G.lat_lon((f as f64 * G.pitch() as f64 + i as f64 + 0.5, j as f64 + 0.5));
                    (f * G.pitch() + i, j, format!("{:.1}°({},{j})", lat.to_degrees(), f * G.pitch() + i))
                };
                let h: Vec<f64> = (0..len)
                    .map(|s| if le_long_de_x { w.humidity(x0 + s, y0) } else { w.humidity(x0, y0 + s) })
                    .collect();
                let (max, n, s_saut, tot, isoles) = stats(&h);
                let moy = h.iter().sum::<f64>() / h.len() as f64;
                let p = if tot > 0.0 { s_saut / tot } else { 0.0 };
                pire = pire.max(max);
                part += p;
                println!(
                    "{monde}\t{seed}\t{t}\t{lieu}\t{moy:.3}\t{max:.2e}\t{n}\t{:.1}\t{p:.2}\t{isoles}",
                    n as f64 / (len as f64 * 2e-3)
                );
            }
            bilan.push(format!("{monde}\t{seed}\tpire saut {pire:.2e}\tpart moyenne des sauts {:.2}", part / k as f64));
        }
    }
    println!("# bilan");
    for l in bilan {
        println!("{l}");
    }
}

fn est_desert(b: Biome) -> bool {
    matches!(b, Biome::HotDesert | Biome::ColdDesert)
}

fn bandes(seeds: &[u64], m: i64) {
    const NB: usize = 18;
    const LARGEUR: usize = 90 / NB;
    println!("# bandes : humidité des terres par bande de latitude ; globe 6 × {m} × {m} points, plan 96 × 96 points");
    println!("monde\tseed\tbande\tpoints_terre\th_moy\tpart_h<0.25\tpart_desert\tpart_foret");
    let mut cumul = [[(0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64); NB]; 2];
    for &seed in seeds {
        for (mi, monde) in ["plan", "globe"].iter().enumerate() {
            let w = if *monde == "plan" { WorldGen::new(WorldSeed(seed)) } else { globe_w(seed) };
            // (points, somme h, sous 0,25, déserts) par bande.
            let mut acc = [(0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64); NB];
            let mut point = |x: i64, y: i64, lambda: f64, poids: f64| {
                let e = w.elevation(x, y);
                if e <= 0.0 {
                    return;
                }
                let h = w.humidity(x, y);
                let t = w.mean_temperature(x, y, e);
                let b = ((lambda * NB as f64) as usize).min(NB - 1);
                acc[b].0 += poids;
                acc[b].1 += poids * h;
                if h < 0.25 {
                    acc[b].2 += poids;
                }
                let biome = Biome::classify(e, t, h);
                if est_desert(biome) {
                    acc[b].3 += poids;
                }
                if matches!(biome, Biome::TropicalForest | Biome::TemperateForest) {
                    acc[b].4 += poids;
                }
            };
            if *monde == "plan" {
                let n = 96;
                for j in 0..n {
                    for i in 0..n {
                        let x = (i as f64 + 0.5) * km_to_tiles(8000.0) / n as f64;
                        let y = (j as f64 + 0.5) * km_to_tiles(4000.0) / n as f64;
                        point(x as i64, y as i64, (j as f64 + 0.5) / n as f64, 1.0);
                    }
                }
            } else {
                let k = G.n / m;
                for f in 0..6 {
                    for j in 0..m {
                        for i in 0..m {
                            let t = (f * G.pitch() + i * k + k / 2, j * k + k / 2);
                            let (lat, _) = G.lat_lon((t.0 as f64 + 0.5, t.1 as f64 + 0.5));
                            point(t.0, t.1, lat.abs() / std::f64::consts::FRAC_PI_2, G.tile_area(t));
                        }
                    }
                }
            }
            for (b, a) in acc.iter().enumerate() {
                let c = &mut cumul[mi][b];
                c.0 += a.0;
                c.1 += a.1;
                c.2 += a.2;
                c.3 += a.3;
                c.4 += a.4;
                if a.0 > 0.0 {
                    println!(
                        "{monde}\t{seed}\t{}-{}°\t{:.0}\t{:.3}\t{:.2}\t{:.2}\t{:.2}",
                        b * LARGEUR,
                        (b + 1) * LARGEUR,
                        a.0,
                        a.1 / a.0,
                        a.2 / a.0,
                        a.3 / a.0,
                        a.4 / a.0
                    );
                }
            }
        }
    }
    println!("# toutes seeds (bande en degrés de latitude vraie ou en λ × 90 sur le plan)");
    println!("monde\tbande\th_moy\tpart_h<0.25\tpart_desert\tpart_foret");
    for (mi, monde) in ["plan", "globe"].iter().enumerate() {
        for (b, c) in cumul[mi].iter().enumerate() {
            if c.0 > 0.0 {
                println!("{monde}\t{}-{}°\t{:.3}\t{:.2}\t{:.2}\t{:.2}", b * LARGEUR, (b + 1) * LARGEUR, c.1 / c.0, c.2 / c.0, c.3 / c.0, c.4 / c.0);
            }
        }
    }
}

/// Les points de terre de la grille de `bandes` (globe), un par ligne : monde, seed, indice, humidité, biome ; pour
/// comparer deux versions du code point à point (`scripts/hum/compare.py`).
fn points(seeds: &[u64], m: i64) {
    for &seed in seeds {
        for monde in ["plan", "globe"] {
            if std::env::var("HUM_GLOBE_SEUL").is_ok() && monde == "plan" {
                continue;
            }
            let w = if monde == "plan" { WorldGen::new(WorldSeed(seed)) } else { globe_w(seed) };
            let mut pts = Vec::new();
            if monde == "plan" {
                let n = 96;
                for j in 0..n {
                    for i in 0..n {
                        let x = (i as f64 + 0.5) * km_to_tiles(8000.0) / n as f64;
                        let y = (j as f64 + 0.5) * km_to_tiles(4000.0) / n as f64;
                        pts.push((x as i64, y as i64));
                    }
                }
            } else {
                let k = G.n / m;
                for f in 0..6 {
                    for j in 0..m {
                        for i in 0..m {
                            pts.push((f * G.pitch() + i * k + k / 2, j * k + k / 2));
                        }
                    }
                }
            }
            for (idx, &(x, y)) in pts.iter().enumerate() {
                let e = w.elevation(x, y);
                if e > 0.0 {
                    let h = w.humidity(x, y);
                    let b = Biome::classify(e, w.mean_temperature(x, y, e), h);
                    println!("{monde}\t{seed}\t{idx}\t{h:.6}\t{}", b.name());
                }
            }
        }
    }
}

/// Les transects ciblés (HUM-0, contre-lecture, point 5) : là où le vent s'annule ou change de sens (plan : équateur,
/// λ = 1/3, 2/3, pôle ; globe : 0°, 30°, 60°, pôle) et à travers les coutures du globe. Chaque transect fait 4 000
/// tuiles (8 km) centrées sur la cible ; sur le globe, il avance tuile à tuile par `Globe::advance`, qui garde la
/// direction à travers les arêtes.
fn cibles(seeds: &[u64]) {
    const L: i64 = 4000;
    println!("# cibles : transects de {L} tuiles centrés sur la cible ; saut isolé : > {SAUT:e} et > 10 × la médiane des 20 voisins");
    println!("monde\tseed\tcible\tdepart\tmax_ecart\tecarts>1e-4\tisoles");
    let mut total = std::collections::BTreeMap::<String, (usize, usize, f64)>::new();
    for &seed in seeds {
        let mut rng = Lcg(seed ^ 0xc1b1e5);
        let plan = WorldGen::new(WorldSeed(seed));
        let periode = km_to_tiles(8000.0) as i64; // un cycle équateur, pôle, équateur
        for (nom, yc) in [("plan_0", 0), ("plan_1/3", periode / 6), ("plan_2/3", periode / 3), ("plan_pole", periode / 2)] {
            for _ in 0..6 {
                let x = (rng.next() * km_to_tiles(4000.0)) as i64;
                let h: Vec<f64> = (0..L).map(|s| plan.humidity(x, yc - L / 2 + s)).collect();
                let (max, n, _, _, iso) = stats(&h);
                println!("plan\t{seed}\t{nom}\t({x},{})\t{max:.2e}\t{n}\t{iso}", yc - L / 2);
                let e = total.entry(nom.to_string()).or_default();
                e.0 += 1;
                e.1 += iso;
                e.2 = e.2.max(max);
            }
        }
        let w = globe_w(seed);
        // Une ligne de L tuiles qui passe par `centre` (position de l'atlas), dans la direction `d` de la grille.
        let ligne = |centre: (f64, f64), d: (f64, f64)| -> Vec<(i64, i64)> {
            let (mut p, mut s) = G.advance(centre, (-d.0 * (L / 2) as f64, -d.1 * (L / 2) as f64));
            // Le pas du retour pointe vers l'arrière : on repart dans l'autre sens, pas de une tuile.
            let norme = (s.0 * s.0 + s.1 * s.1).sqrt();
            s = (-s.0 / norme, -s.1 / norme);
            let mut v = Vec::with_capacity(L as usize);
            for _ in 0..L {
                v.push(G.tile_of(p));
                let (q, s2) = G.advance(p, s);
                p = q;
                s = s2;
            }
            v
        };
        let mut cas: Vec<(String, (f64, f64), (f64, f64))> = Vec::new();
        for lat in [0.0f64, 30.0, 60.0] {
            for _ in 0..3 {
                let lon = (rng.next() * 360.0 - 180.0).to_radians();
                let la = lat.to_radians();
                let c = G.from_sphere([la.cos_p() * lon.cos_p(), la.cos_p() * lon.sin_p(), la.sin_p()]);
                // La direction du nord en ce point : la ligne coupe la latitude cible.
                cas.push((format!("globe_{lat:.0}"), c, G.north(c)));
            }
        }
        for z in [1.0f64, -1.0] {
            let c = G.from_sphere([1e-9, 0.0, z]);
            cas.push(("globe_pole".to_string(), c, (1.0, 0.0)));
            cas.push(("globe_pole".to_string(), c, (0.0, 1.0)));
        }
        for f in 0..6i64 {
            for _ in 0..2 {
                let j = 2000.0 + rng.next() * (G.n - 4000) as f64;
                // Le milieu de l'arête droite et de l'arête basse de la face f.
                cas.push(("globe_couture".to_string(), ((f * G.pitch() + G.n) as f64 - 0.5, j), (1.0, 0.0)));
                cas.push(("globe_couture".to_string(), ((f * G.pitch()) as f64 + j, G.n as f64 - 0.5), (0.0, 1.0)));
            }
        }
        for (nom, c, d) in cas {
            let t = ligne(c, d);
            let h: Vec<f64> = t.iter().map(|&(x, y)| w.humidity(x, y)).collect();
            let (max, n, _, _, iso) = stats(&h);
            println!("globe\t{seed}\t{nom}\t{:?}\t{max:.2e}\t{n}\t{iso}", t[0]);
            let e = total.entry(nom).or_default();
            e.0 += 1;
            e.1 += iso;
            e.2 = e.2.max(max);
        }
    }
    println!("# bilan par cible : transects, sauts isolés, plus grand écart");
    for (k, (n, iso, max)) in total {
        println!("{k}\t{n}\t{iso}\t{max:.2e}");
    }
}

/// La convergence de l'humidité avec la longueur de la remontée (HUM-0, contre-lecture, point 1) : au plan, les
/// terres d'une grille de 64 × 64 points (8 000 × 4 000 km), avec 64, 128 et 256 pas de 4 km ; humidité moyenne, part
/// sous 0,55 (seuil de la forêt tropicale) et part en forêt, par seed. Observation seule.
fn convergence(seeds: &[u64]) {
    use cairn_worldgen::{HumidityConfig, WorldGenConfig};
    println!("# convergence : plan, grille 64 × 64, terres seules");
    println!("seed\tpas\tpoints\th_moy\tpart_h<0.55\tpart_foret\th_min");
    for &seed in seeds {
        for steps in [64usize, 128, 256] {
            let cfg = WorldGenConfig { humidity: HumidityConfig { steps, grid: false, ..HumidityConfig::default() }, ..WorldGenConfig::default() };
            let w = WorldGen::with_config(WorldSeed(seed), cfg);
            let (mut n, mut sh, mut sous, mut foret, mut hmin) = (0.0, 0.0, 0.0, 0.0, 1.0f64);
            for j in 0..64 {
                for i in 0..64 {
                    let x = ((i as f64 + 0.5) * km_to_tiles(8000.0) / 64.0) as i64;
                    let y = ((j as f64 + 0.5) * km_to_tiles(4000.0) / 64.0) as i64;
                    let e = w.elevation(x, y);
                    if e <= 0.0 {
                        continue;
                    }
                    let h = w.humidity(x, y);
                    n += 1.0;
                    sh += h;
                    hmin = hmin.min(h);
                    if h < 0.55 {
                        sous += 1.0;
                    }
                    if matches!(Biome::classify(e, w.mean_temperature(x, y, e), h), Biome::TropicalForest | Biome::TemperateForest) {
                        foret += 1.0;
                    }
                }
            }
            println!("{seed}\t{steps}\t{n}\t{:.3}\t{:.2}\t{:.2}\t{hmin:.3}", sh / n, sous / n, foret / n);
        }
    }
}

/// HUM-1, témoin (observation seule) : pour les terres d'une grille (plan : 64 × 64 points sur 8 000 × 4 000 km, comme
/// `convergence` ; globe : M × M points par face), le nombre de pas du trajet central de la remontée avant d'atteindre
/// la pleine mer (altitude sous −`COAST_THICKNESS` / 2, où l'air du modèle est exactement à 1), plafonné à 4 096 ; et
/// l'humidité, la forêt et le désert à 64, 256, 2 048 et 4 096 pas. Le trajet reproduit celui de `humidity::advect` (et `advect_globe`).
fn remontee(seeds: &[u64], monde: &str, m: i64, rho: Option<f64>) {
    use cairn_worldgen::humidity::COAST_THICKNESS;
    use cairn_worldgen::{HumidityConfig, WindConfig, WindField, WorldGenConfig};
    const PLAFOND: usize = 4096;
    let wind = WindField::new(WindConfig::default());
    let pas = HumidityConfig::default().step_tiles;
    let pleine_mer = -COAST_THICKNESS / 2.0;
    const PAS: [usize; 4] = [64, 256, 2048, 4096];
    let rho = rho.unwrap_or(HumidityConfig::default().land_recycling);
    println!("# remontee : {monde}, terres seules, land_recycling {rho} ; pas jusqu'à la pleine mer (plafond {PLAFOND}), humidité à {PAS:?} pas");
    println!("# colonnes par fenêtre : h moyen, part en forêt, part en désert (chaud ou froid) ; écarts > 0,01 entre fenêtres ; part des déserts (4096) parmi les points jamais à la mer");
    println!("seed\tpoints\tpas_med\tpas_p90\tpart_plafond\th[64,256,2048,4096]\tforet[..]\tdesert[..]\t|h2048-h256|>.01\t|h4096-h2048|>.01\tdeserts_sans_mer");
    for &seed in seeds {
        let mondes: Vec<WorldGen> = PAS
            .iter()
            .map(|&steps| {
                let cfg = WorldGenConfig { humidity: HumidityConfig { steps, land_recycling: rho, grid: false, ..HumidityConfig::default() }, ..WorldGenConfig::default() };
                if monde == "plan" { WorldGen::with_config(WorldSeed(seed), cfg) } else { WorldGen::globe_with_config(WorldSeed(seed), G, cfg) }
            })
            .collect();
        let w = &mondes[0];
        let mut lieux = Vec::new();
        if monde == "plan" {
            for j in 0..64 {
                for i in 0..64 {
                    lieux.push((((i as f64 + 0.5) * km_to_tiles(8000.0) / 64.0) as i64, ((j as f64 + 0.5) * km_to_tiles(4000.0) / 64.0) as i64));
                }
            }
        } else {
            for f in 0..6 {
                for j in 0..m {
                    for i in 0..m {
                        lieux.push((f * G.pitch() + ((i as f64 + 0.5) * G.n as f64 / m as f64) as i64, ((j as f64 + 0.5) * G.n as f64 / m as f64) as i64));
                    }
                }
            }
        }
        let (mut longueurs, mut h, mut foret, mut desert, mut ecart) = (Vec::new(), [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 2]);
        let (mut deserts, mut deserts_sans_mer) = (0.0, 0.0);
        for (x, y) in lieux {
            let e = w.elevation(x, y);
            if e <= 0.0 {
                continue;
            }
            // Le trajet central, pas à pas, jusqu'à la pleine mer.
            let mut n = PLAFOND;
            if monde == "plan" {
                let (mut px, mut py) = (x as f64, y as f64);
                for k in 1..=PLAFOND {
                    let (vx, vy) = wind.wind(px.round() as i64, py.round() as i64);
                    px -= vx * pas;
                    py -= vy * pas;
                    if w.elevation(px.round() as i64, py.round() as i64) <= pleine_mer {
                        n = k;
                        break;
                    }
                }
            } else {
                let mut p = (x as f64 + 0.5, y as f64 + 0.5);
                for k in 1..=PLAFOND {
                    let (vx, vy) = wind.wind_globe(&G, p);
                    p = G.advance(p, (-vx * pas, -vy * pas)).0;
                    let (tx, ty) = G.tile_of(p);
                    if w.elevation(tx, ty) <= pleine_mer {
                        n = k;
                        break;
                    }
                }
            }
            longueurs.push(n);
            let t = w.mean_temperature(x, y, e);
            let hs: Vec<f64> = mondes.iter().map(|w| w.humidity(x, y)).collect();
            for k in 0..4 {
                h[k] += hs[k];
                let b = Biome::classify(e, t, hs[k]);
                if matches!(b, Biome::TropicalForest | Biome::TemperateForest) {
                    foret[k] += 1.0;
                }
                if est_desert(b) {
                    desert[k] += 1.0;
                    if k == 3 {
                        deserts += 1.0;
                        if n == PLAFOND {
                            deserts_sans_mer += 1.0;
                        }
                    }
                }
            }
            if (hs[2] - hs[1]).abs() > 0.01 {
                ecart[0] += 1.0;
            }
            if (hs[3] - hs[2]).abs() > 0.01 {
                ecart[1] += 1.0;
            }
        }
        longueurs.sort();
        let nb = longueurs.len() as f64;
        let q = |f: f64| longueurs[((nb - 1.0) * f) as usize];
        let plafond = longueurs.iter().filter(|&&n| n == PLAFOND).count() as f64 / nb;
        let f = |v: [f64; 4], p: usize| v.iter().map(|x| format!("{:.p$}", x / nb)).collect::<Vec<_>>().join("/");
        println!(
            "{seed}\t{nb}\t{}\t{}\t{plafond:.2}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}",
            q(0.5), q(0.9), f(h, 3), f(foret, 2), f(desert, 2), ecart[0] / nb, ecart[1] / nb,
            if deserts > 0.0 { deserts_sans_mer / deserts } else { f64::NAN }
        );
    }
}

/// HUM-1b : le plafond de la remontée. Pour les terres des grilles de `remontee`, l'humidité avec un plafond de 64,
/// 256, 512, 1 024 et 2 048 pas contre celle de 4 096 pas (la référence : l'arrêt après 57 pas de pleine mer est
/// exact à 10⁻⁴ près, et au-delà de 2 048 pas de terre l'air venu de la mer pèse moins de 10⁻³) ; part des terres
/// à plus de 0,01, plus grand écart, temps moyen d'une requête (µs). La moyenne à 4 096 se compare à `remontee`
/// au code de HUM-1a (deux compteurs).
fn plafond(seeds: &[u64], monde: &str, m: i64) {
    use cairn_worldgen::{HumidityConfig, WorldGenConfig};
    use std::time::Instant;
    const PAS: [usize; 6] = [64, 256, 512, 1024, 2048, 4096];
    println!("# plafond : {monde}, terres seules ; écart à 4096 pas");
    println!("seed\tpoints\th4096\tplafond\tpart>0.01\tmax\tus_par_requete");
    for &seed in seeds {
        let mondes: Vec<WorldGen> = PAS
            .iter()
            .map(|&steps| {
                let cfg = WorldGenConfig { humidity: HumidityConfig { steps, grid: false, ..HumidityConfig::default() }, ..WorldGenConfig::default() };
                if monde == "plan" { WorldGen::with_config(WorldSeed(seed), cfg) } else { WorldGen::globe_with_config(WorldSeed(seed), G, cfg) }
            })
            .collect();
        let w = &mondes[0];
        let mut lieux = Vec::new();
        if monde == "plan" {
            for j in 0..64 {
                for i in 0..64 {
                    lieux.push((((i as f64 + 0.5) * km_to_tiles(8000.0) / 64.0) as i64, ((j as f64 + 0.5) * km_to_tiles(4000.0) / 64.0) as i64));
                }
            }
        } else {
            for f in 0..6 {
                for j in 0..m {
                    for i in 0..m {
                        lieux.push((f * G.pitch() + ((i as f64 + 0.5) * G.n as f64 / m as f64) as i64, ((j as f64 + 0.5) * G.n as f64 / m as f64) as i64));
                    }
                }
            }
        }
        lieux.retain(|&(x, y)| w.elevation(x, y) > 0.0);
        let mut h = Vec::new();
        let mut temps = Vec::new();
        for w in &mondes {
            let t = Instant::now();
            h.push(lieux.iter().map(|&(x, y)| w.humidity(x, y)).collect::<Vec<f64>>());
            temps.push(t.elapsed().as_secs_f64() * 1e6 / lieux.len() as f64);
        }
        let nb = lieux.len() as f64;
        let reference = &h[PAS.len() - 1];
        let moy = reference.iter().sum::<f64>() / nb;
        for (k, &steps) in PAS.iter().enumerate() {
            let d: Vec<f64> = h[k].iter().zip(reference).map(|(a, b)| (a - b).abs()).collect();
            let part = d.iter().filter(|&&x| x > 0.01).count() as f64 / nb;
            let max = d.iter().cloned().fold(0.0, f64::max);
            println!("{seed}\t{nb}\t{moy:.3}\t{steps}\t{part:.3}\t{max:.3}\t{:.0}", temps[k]);
        }
    }
}

/// HUM-1, débat point 1 : la porte du calme. Terres du globe (M × M points par face), par bande de 5° de latitude vraie :
/// nombre de points, humidité moyenne, part sous 0,02 (l'air sans mer), part au-dessus de 0,98, part entre 0,02 et 0,25,
/// part en désert. Un climat continu a peu de points aux deux bouts ; une porte du calme met les terres de 30° à 0 ou 1.
fn pieds(seeds: &[u64], m: i64) {
    println!("# pieds : globe, terres seules, M = {m}, bandes de 5° ; le désert lu sur la pluie (SUB-1)");
    println!("seed\tbande\tpoints\th_moy\tpart<0.02\tpart>0.98\tpart_0.02-0.25\tpart_desert");
    for &seed in seeds {
        let w = globe_w(seed);
        let mut bandes = vec![(0.0, 0.0, 0.0, 0.0, 0.0, 0.0); 18];
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (x, y) = (f * G.pitch() + ((i as f64 + 0.5) * G.n as f64 / m as f64) as i64, ((j as f64 + 0.5) * G.n as f64 / m as f64) as i64);
                    let e = w.elevation(x, y);
                    if e <= 0.0 {
                        continue;
                    }
                    let (lat, _) = G.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
                    let k = ((lat.to_degrees().abs() / 5.0) as usize).min(17);
                    let h = w.humidity(x, y);
                    let b = &mut bandes[k];
                    b.0 += 1.0;
                    b.1 += h;
                    b.2 += (h < 0.02) as u8 as f64;
                    b.3 += (h > 0.98) as u8 as f64;
                    b.4 += (h >= 0.02 && h < 0.25) as u8 as f64;
                    b.5 += est_desert(Biome::classify(e, w.mean_temperature(x, y, e), w.precipitation(x, y))) as u8 as f64;
                }
            }
        }
        for (k, b) in bandes.iter().enumerate() {
            if b.0 > 0.0 {
                println!("{seed}\t{}-{}\t{}\t{:.3}\t{:.2}\t{:.2}\t{:.2}\t{:.2}", 5 * k, 5 * k + 5, b.0, b.1 / b.0, b.2 / b.0, b.3 / b.0, b.4 / b.0, b.5 / b.0);
            }
        }
    }
}

/// SUB-1 : ce que change la lecture de la pluie par les biomes (globe, terres seules, M × M points par face). Les deux
/// compteurs sur les mêmes points : le biome lu sur h (avant SUB-1) et sur p ([`WorldGen::precipitation`]). Par seed :
/// points de terre, part où p = h au bit près, part où p > 1,01 h, p / h moyen et 90ᵉ centile là où p > 1,01 h, part
/// de désert et de forêt selon h puis selon p.
fn pluie(seeds: &[u64], m: i64) {
    println!("# pluie : globe, terres seules, M = {m}");
    println!("seed	points	p=h	p>1.01h	p/h_moy>	p/h_p90>	desert_h	desert_p	foret_h	foret_p");
    let foret = |b: Biome| matches!(b, Biome::TropicalForest | Biome::TemperateForest);
    for &seed in seeds {
        let w = globe_w(seed);
        let (mut n, mut egal, mut plus, mut dh, mut dp, mut fh, mut fp) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        let mut rapports = Vec::new();
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (x, y) = (f * G.pitch() + ((i as f64 + 0.5) * G.n as f64 / m as f64) as i64, ((j as f64 + 0.5) * G.n as f64 / m as f64) as i64);
                    let e = w.elevation(x, y);
                    if e <= 0.0 {
                        continue;
                    }
                    let t = w.mean_temperature(x, y, e);
                    let (h, p) = (w.humidity(x, y), w.precipitation(x, y));
                    let (bh, bp) = (Biome::classify(e, t, h), Biome::classify(e, t, p));
                    n += 1.0;
                    egal += (p.to_bits() == h.to_bits()) as u8 as f64;
                    if p > 1.01 * h {
                        plus += 1.0;
                        rapports.push(p / h);
                    }
                    dh += est_desert(bh) as u8 as f64;
                    dp += est_desert(bp) as u8 as f64;
                    fh += foret(bh) as u8 as f64;
                    fp += foret(bp) as u8 as f64;
                }
            }
        }
        rapports.sort_by(|a, b| a.total_cmp(b));
        let moy = rapports.iter().sum::<f64>() / rapports.len().max(1) as f64;
        let p90 = rapports.get(((rapports.len() as f64 - 1.0) * 0.9) as usize).copied().unwrap_or(f64::NAN);
        println!(
            "{seed}\t{n}\t{:.3}\t{:.3}\t{moy:.2}\t{p90:.2}\t{:.3}\t{:.3}\t{:.3}\t{:.3}",
            egal / n, plus / n, dh / n, dp / n, fh / n, fp / n
        );
    }
}

/// HUM-2a, témoin : la netteté des bords d'humidité sur les terres du globe (M × M points par face). En chaque point où le
/// vent n'est pas calme (|v| > 0,1), l'écart d'humidité par 10 km le long du vent et en travers (différences centrées,
/// ±10 km par `Globe::advance`) ; par seed : médiane et 90ᵉ centile de chacun, rapport des médianes (travers / long :
/// une bande allongée dans le vent a un rapport bien au-dessus de 1), part des points dont le gradient total dépasse
/// 0,05, 0,1, 0,2 par 10 km (un passage complet de 0 à 1 sur moins de 200, 100, 50 km). Observation seule.
fn nettete(seeds: &[u64], m: i64) {
    let d = km_to_tiles(10.0);
    println!("# nettete : globe, terres seules, |v| > 0,1, M = {m}, écarts par 10 km");
    println!("seed	points	travers_med	travers_p90	long_med	long_p90	rapport_med	part>0.05	part>0.1	part>0.2");
    let q = |v: &mut Vec<f64>, p: f64| {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if v.is_empty() { f64::NAN } else { v[((v.len() - 1) as f64 * p) as usize] }
    };
    for &seed in seeds {
        let w = globe_w(seed);
        let h_at = |p: (f64, f64), dir: (f64, f64), s: f64| {
            let (q, _) = G.advance(p, (dir.0 * s, dir.1 * s));
            let t = G.tile_of(q);
            w.humidity(t.0, t.1)
        };
        let (mut tr, mut lo, mut tot) = (Vec::new(), Vec::new(), Vec::new());
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (x, y) = (f * G.pitch() + ((i as f64 + 0.5) * G.n as f64 / m as f64) as i64, ((j as f64 + 0.5) * G.n as f64 / m as f64) as i64);
                    if w.elevation(x, y) <= 0.0 {
                        continue;
                    }
                    let p = (x as f64 + 0.5, y as f64 + 0.5);
                    let (vx, vy) = w.wind.wind_globe(&G, p);
                    let n = (vx * vx + vy * vy).sqrt();
                    if n <= 0.1 {
                        continue;
                    }
                    let a = (vx / n, vy / n);
                    let c = (-a.1, a.0);
                    let gl = (h_at(p, a, d) - h_at(p, a, -d)).abs() / 2.0;
                    let gt = (h_at(p, c, d) - h_at(p, c, -d)).abs() / 2.0;
                    lo.push(gl);
                    tr.push(gt);
                    tot.push((gl * gl + gt * gt).sqrt());
                }
            }
        }
        let n = tot.len() as f64;
        let part = |s: f64| tot.iter().filter(|&&g| g > s).count() as f64 / n;
        let (p5, p10, p20) = (part(0.05), part(0.1), part(0.2));
        let (tm, t9, lm, l9) = (q(&mut tr, 0.5), q(&mut tr, 0.9), q(&mut lo, 0.5), q(&mut lo, 0.9));
        println!("{seed}\t{}\t{tm:.4}\t{t9:.4}\t{lm:.4}\t{l9:.4}\t{:.2}\t{p5:.3}\t{p10:.3}\t{p20:.3}", tot.len(), tm / lm);
    }
}

/// La distance à la mer (isotrope) d'un point du globe, en km : le premier anneau (pas de 8 km, jusqu'à 240 km)
/// dont l'une de 16 directions tombe en mer ; 248 au-delà. Instrument (OMB).
fn dist_mer(w: &WorldGen, p: (f64, f64)) -> f64 {
    for r in 1..=30 {
        let d = km_to_tiles(8.0 * r as f64);
        for k in 0..16 {
            let a = k as f64 * std::f64::consts::PI / 8.0;
            let t = G.tile_of(G.advance(p, (d * a.cos_p(), d * a.sin_p())).0);
            if w.elevation(t.0, t.1) <= 0.0 {
                return 8.0 * r as f64;
            }
        }
    }
    248.0
}

/// Le trajet au vent depuis `p` : `n` pas de 4 km (direction du vent normalisée) ; par pas, (altitude, tuile).
fn trajet_au_vent(w: &WorldGen, mut p: (f64, f64), n: usize) -> Vec<(f64, (i64, i64))> {
    let pas = km_to_tiles(4.0);
    let mut path = Vec::with_capacity(n);
    for _ in 0..n {
        let (vx, vy) = w.wind.wind_globe(&G, p);
        let m = (vx * vx + vy * vy).sqrt().max(1e-9);
        p = G.advance(p, (-vx / m * pas, -vy / m * pas)).0;
        let t = G.tile_of(p);
        path.push((w.elevation(t.0, t.1), t));
    }
    path
}

fn quantile(v: &mut Vec<f64>, p: f64) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    if v.is_empty() { f64::NAN } else { v[((v.len() - 1) as f64 * p) as usize] }
}

/// SEC, refait à OMB : les ombres des reliefs sur les terres du globe (M × M points par face ; le mélange
/// traverse-t-il les chaînes sans payer ?). En chaque point de terre P où le vent n'est pas calme (|v| > 0,1), on
/// remonte le vent par pas de 4 km sur 160 km. **Chaîne** : le plus haut point C des 120 premiers km domine P d'au
/// moins 0,25 (1 000 m), et W, 40 km au-delà de C, est lui aussi dominé par C d'au moins 0,25 ; DR = 1 − h(P) / h(W)
/// (réel : 30-50 % pour une chaîne de 2-3 km, `../SOURCES.md`). **Plaines** : aucune montée de plus de 0,02 sur les
/// 160 km au vent, tout le trajet sur terre ; DR(k) = 1 − h(P) / h(k pas au vent). **Excès** d'une chaîne : son DR
/// moins le DR médian des plaines à la même distance de P à W.
///
/// OMB (contre-lecture de SEC, point 6) : la ligne `tout` est celle de SEC ; les suivantes ne gardent que les chaînes
/// dont **tout le trajet de P à W est à terre**, puis celles dont P et W sont à au moins 20 et 40 km de toute mer
/// ([`dist_mer`]) ; puis, parmi les chaînes à terre, par vent en P (sous et au-dessus de 0,5) et par hauteur de la
/// chaîne (sous et au-dessus de 0,5, soit 2 000 m). Le globe de Cairn n'a presque aucune chaîne à 40 km de la mer. La colonne `pluie` : DR de la pluie p (SUB-1) au lieu de h. Les plaines :
/// leur DR à 80 km, toutes et par vent. Observation seule.
fn ombres(seeds: &[u64], m: i64) {
    println!("# ombres : globe, terres seules, |v| > 0,1, M = {m}, chaîne ≥ 0,25 (1 000 m), DR = 1 − h(P)/h(W)");
    println!("seed\tensemble\tchaines\tdist_med_km\tDR_med\texces_p25\texces_med\texces_p75\texces_pluie_med\thW_med");
    // Une chaîne : (indice de W, DR, DR de la pluie, h(W), |v| en P, hauteur, trajet à terre, d(P), d(W)).
    struct Ch { kw: usize, dr: f64, drp: f64, hw: f64, v: f64, haut: f64, terre: bool, dp: f64, dw: f64 }
    for &seed in seeds {
        let w = globe_w(seed);
        let mut chaines: Vec<Ch> = Vec::new();
        let mut plaines: Vec<Vec<f64>> = vec![Vec::new(); 40];
        let mut plaines_p: Vec<Vec<f64>> = vec![Vec::new(); 40];
        let (mut pl80_faible, mut pl80_fort) = (Vec::new(), Vec::new());
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (x, y) = (f * G.pitch() + ((i as f64 + 0.5) * G.n as f64 / m as f64) as i64, ((j as f64 + 0.5) * G.n as f64 / m as f64) as i64);
                    let e0 = w.elevation(x, y);
                    if e0 <= 0.0 {
                        continue;
                    }
                    let p = (x as f64 + 0.5, y as f64 + 0.5);
                    let (vx, vy) = w.wind.wind_globe(&G, p);
                    let v = (vx * vx + vy * vy).sqrt();
                    if v <= 0.1 {
                        continue;
                    }
                    let path = trajet_au_vent(&w, p, 40);
                    let (h0, p0) = (w.humidity(x, y), w.precipitation(x, y));
                    let (kc, ec) = path[..30].iter().enumerate().fold((0, f64::MIN), |a, (k, &(e, _))| if e > a.1 { (k, e) } else { a });
                    if ec - e0 >= 0.25 {
                        let kw = (kc + 10).min(39);
                        let (ew, tw) = path[kw];
                        if ec - ew >= 0.25 {
                            let (hw0, pw0) = (w.humidity(tw.0, tw.1), w.precipitation(tw.0, tw.1));
                            if hw0 > 1e-6 && pw0 > 1e-6 {
                                let terre = path[..=kw].iter().all(|&(e, _)| e > 0.0);
                                let (dp, dw) = if terre {
                                    (dist_mer(&w, p), dist_mer(&w, (tw.0 as f64 + 0.5, tw.1 as f64 + 0.5)))
                                } else {
                                    (0.0, 0.0)
                                };
                                chaines.push(Ch { kw, dr: 1.0 - h0 / hw0, drp: 1.0 - p0 / pw0, hw: hw0, v, haut: ec - e0, terre, dp, dw });
                            }
                        }
                        continue;
                    }
                    // Plaine : en remontant, une montée vers P est une descente du trajet remonté.
                    let mut prev = e0;
                    let mut plat = true;
                    for &(e, _) in path.iter() {
                        if prev - e > 0.02 || e <= 0.0 {
                            plat = false;
                            break;
                        }
                        prev = e;
                    }
                    if plat {
                        for (k, &(_, t)) in path.iter().enumerate() {
                            let (hk, pk) = (w.humidity(t.0, t.1), w.precipitation(t.0, t.1));
                            if hk > 1e-6 {
                                plaines[k].push(1.0 - h0 / hk);
                                if k == 19 {
                                    if v < 0.5 { pl80_faible.push(1.0 - h0 / hk) } else { pl80_fort.push(1.0 - h0 / hk) }
                                }
                            }
                            if pk > 1e-6 {
                                plaines_p[k].push(1.0 - p0 / pk);
                            }
                        }
                    }
                }
            }
        }
        let med: Vec<f64> = plaines.iter_mut().map(|v| quantile(v, 0.5)).collect();
        let med_p: Vec<f64> = plaines_p.iter_mut().map(|v| quantile(v, 0.5)).collect();
        let ligne = |nom: &str, sel: &dyn Fn(&Ch) -> bool| {
            let c: Vec<&Ch> = chaines.iter().filter(|c| sel(c)).collect();
            let mut dr: Vec<f64> = c.iter().map(|c| c.dr).collect();
            let mut ex: Vec<f64> = c.iter().map(|c| c.dr - med[c.kw]).collect();
            let mut exp: Vec<f64> = c.iter().map(|c| c.drp - med_p[c.kw]).collect();
            let mut dist: Vec<f64> = c.iter().map(|c| 4.0 * (c.kw + 1) as f64).collect();
            let mut hw: Vec<f64> = c.iter().map(|c| c.hw).collect();
            println!(
                "{seed}\t{nom}\t{}\t{:.0}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}",
                c.len(), quantile(&mut dist, 0.5), quantile(&mut dr, 0.5), quantile(&mut ex.clone(), 0.25),
                quantile(&mut ex, 0.5), quantile(&mut ex.clone(), 0.75), quantile(&mut exp, 0.5), quantile(&mut hw, 0.5)
            );
        };
        ligne("tout", &|_| true);
        ligne("terre", &|c| c.terre);
        ligne("terre_20km", &|c| c.terre && c.dp >= 20.0 && c.dw >= 20.0);
        ligne("terre_40km", &|c| c.terre && c.dp >= 40.0 && c.dw >= 40.0);
        ligne("terre_v<0.5", &|c| c.terre && c.v < 0.5);
        ligne("terre_v>=0.5", &|c| c.terre && c.v >= 0.5);
        ligne("terre_<2km", &|c| c.terre && c.haut < 0.5);
        ligne("terre_>=2km", &|c| c.terre && c.haut >= 0.5);
        let (n_f, n_o) = (pl80_faible.len(), pl80_fort.len());
        println!(
            "{seed}\tplaines_DR80\ttoutes {:.3} ({}) ; v<0.5 {:.3} ({n_f}) ; v>=0.5 {:.3} ({n_o}) ; pluie {:.3}",
            med[19], plaines[19].len(), quantile(&mut pl80_faible, 0.5), quantile(&mut pl80_fort, 0.5), med_p[19]
        );
    }
}

/// OMB, le témoin des plaines (critère de fin de SUB, reporté) : h des terres sans relief au vent, selon la distance à
/// la mer (isotrope, [`dist_mer`]) et selon le trajet au vent sur terre (pas de 4 km jusqu'à la mer, 400 km au plus).
/// Un point compte s'il est à terre, |v| > 0,1, et si aucun pas de son trajet au vent jusqu'à la mer (ou 400 km) ne
/// monte vers lui de plus de 0,01 (`orographic_threshold` : aucune pluie orographique sur le trajet). Tableau : h
/// médian (et nombre de points) par classe de trajet (lignes) et de distance à la mer (colonnes), pour |v| sous et
/// au-dessus de 0,5. Si h suit le vent, il baisse le long d'une ligne à distance fixe ; s'il suit la côte, le long
/// d'une colonne. Observation seule.
fn plaines(seeds: &[u64], m: i64) {
    const D: [f64; 5] = [20.0, 40.0, 80.0, 160.0, f64::INFINITY];
    const F: [f64; 5] = [40.0, 80.0, 160.0, 400.0, f64::INFINITY];
    let classe = |b: &[f64; 5], x: f64| b.iter().position(|&s| x < s).unwrap();
    println!("# plaines : globe, terres, |v| > 0,1, trajet au vent sans montée > 0,01, M = {m} ; h médian (n)");
    for &seed in seeds {
        let w = globe_w(seed);
        // [vent][trajet][distance] -> h
        let mut t: Vec<Vec<Vec<Vec<f64>>>> = vec![vec![vec![Vec::new(); 5]; 5]; 2];
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (x, y) = (f * G.pitch() + ((i as f64 + 0.5) * G.n as f64 / m as f64) as i64, ((j as f64 + 0.5) * G.n as f64 / m as f64) as i64);
                    let e0 = w.elevation(x, y);
                    if e0 <= 0.0 {
                        continue;
                    }
                    let p = (x as f64 + 0.5, y as f64 + 0.5);
                    let (vx, vy) = w.wind.wind_globe(&G, p);
                    let v = (vx * vx + vy * vy).sqrt();
                    if v <= 0.1 {
                        continue;
                    }
                    let path = trajet_au_vent(&w, p, 100);
                    let mut prev = e0;
                    let mut fetch = 400.0_f64 + 1.0;
                    let mut plat = true;
                    for (k, &(e, _)) in path.iter().enumerate() {
                        if e <= 0.0 {
                            fetch = 4.0 * (k + 1) as f64;
                            break;
                        }
                        if prev - e > 0.01 {
                            plat = false;
                            break;
                        }
                        prev = e;
                    }
                    if !plat {
                        continue;
                    }
                    let d = dist_mer(&w, p);
                    t[(v >= 0.5) as usize][classe(&F, fetch)][classe(&D, d)].push(w.humidity(x, y));
                }
            }
        }
        for (iv, nom) in ["v<0.5", "v>=0.5"].iter().enumerate() {
            println!("{seed}\t{nom}\ttrajet\\dist\t<20\t20-40\t40-80\t80-160\t>=160");
            for (k, lab) in ["<40", "40-80", "80-160", "160-400", ">=400"].iter().enumerate() {
                let cells: Vec<String> = t[iv][k]
                    .iter_mut()
                    .map(|c| if c.is_empty() { "-".into() } else { format!("{:.2} ({})", quantile(c, 0.5), c.len()) })
                    .collect();
                println!("{seed}\t{nom}\t{lab}\t{}", cells.join("\t"));
            }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let s = if matches!(a.get(1).map(String::as_str), Some("serie" | "profil")) { Vec::new() } else { seeds(a.get(2)) };
    match a.get(1).map(String::as_str) {
        Some("marches") => {
            let len = a.get(3).map(|x| x.parse().unwrap()).unwrap_or(5000);
            let k = a.get(4).map(|x| x.parse().unwrap()).unwrap_or(6);
            marches(&s, len, k);
        }
        Some("serie") => {
            // serie plan|globe seed x0 y0 len x|y : les sauts au-dessus de SAUT, position et taille.
            let v: Vec<i64> = a[3..7].iter().map(|x| x.parse().unwrap()).collect();
            let w = if a[2] == "plan" { WorldGen::new(WorldSeed(v[0] as u64)) } else { globe_w(v[0] as u64) };
            let le_long_de_x = a.get(7).map(|x| x == "x").unwrap_or(true);
            let pos = |s: i64| if le_long_de_x { (v[1] + s, v[2]) } else { (v[1], v[2] + s) };
            let h: Vec<f64> = (0..v[3]).map(|s| { let (x, y) = pos(s); w.humidity(x, y) }).collect();
            for (s, d) in h.windows(2).enumerate() {
                if (d[1] - d[0]).abs() > SAUT {
                    let (x, y) = pos(s as i64);
                    println!("{x}\t{y}\t{:+.2e}", d[1] - d[0]);
                }
            }
        }
        Some("profil") => {
            // profil plan|globe <seed> <x0> <y0> <longueur> <pas> [x|y] : l'humidité et l'altitude toutes les `pas` tuiles.
            let v: Vec<i64> = a[3..8].iter().map(|x| x.parse().unwrap()).collect();
            let w = if a[2] == "plan" { WorldGen::new(WorldSeed(v[0] as u64)) } else { globe_w(v[0] as u64) };
            let le_long_de_x = a.get(8).map(|x| x == "x").unwrap_or(true);
            for s in (0..v[3]).step_by(v[4] as usize) {
                let (x, y) = if le_long_de_x { (v[1] + s, v[2]) } else { (v[1], v[2] + s) };
                println!("{x}\t{y}\t{:.6}\t{:.5}", w.humidity(x, y), w.elevation(x, y));
            }
        }
        Some("couture") => {
            // couture <seed> <x> <y> <dx> <dy> : 12 tuiles de part et d'autre d'une arête, en avançant par
            // `Globe::advance` depuis le centre de la tuile (x, y) ; tuile, face, humidité, altitude.
            let v: Vec<f64> = a[2..7].iter().map(|x| x.parse().unwrap()).collect();
            let w = globe_w(v[0] as u64);
            let (mut p, mut d) = ((v[1] + 0.5, v[2] + 0.5), (v[3], v[4]));
            for _ in 0..24 {
                let t = G.tile_of(p);
                println!("{t:?}\tface {}\th {:.6}\te {:.6}", t.0.div_euclid(G.pitch()), w.humidity(t.0, t.1), w.elevation(t.0, t.1));
                let (q, d2) = G.advance(p, d);
                p = q;
                d = d2;
            }
        }
        Some("convergence") => convergence(&s),
        Some("cibles") => cibles(&s),
        Some("pluie") => pluie(&s, a.get(3).map(|x| x.parse().unwrap()).unwrap_or(24)),
        Some("pieds") => pieds(&s, a.get(3).map(|x| x.parse().unwrap()).unwrap_or(24)),
        Some("plafond") => plafond(&s, a.get(3).map(String::as_str).unwrap_or("plan"), a.get(4).map(|x| x.parse().unwrap()).unwrap_or(16)),
        Some("remontee") => remontee(
            &s,
            a.get(3).map(String::as_str).unwrap_or("plan"),
            a.get(4).map(|x| x.parse().unwrap()).unwrap_or(16),
            a.get(5).map(|x| x.parse().unwrap()),
        ),
        Some("points") => points(&s, a.get(3).map(|x| x.parse().unwrap()).unwrap_or(48)),
        Some("hasard") => {
            // hasard [seeds] [M] [n] : la grille contre n trajets au hasard du même schéma, aux terres de
            // M × M points par face : par seed, écart moyen, |écart| moyen, p99, max (HUM-2a, deux compteurs).
            let m: i64 = a.get(3).map(|x| x.parse().unwrap()).unwrap_or(8);
            let n: usize = a.get(4).map(|x| x.parse().unwrap()).unwrap_or(1024);
            println!("seed\tpoints\tdh_moy\t|dh|_moy\t|dh|_p99\t|dh|_max\th_grille_moy");
            for &seed in &s {
                let w = globe_w(seed);
                let mut d = Vec::new();
                let mut hg = 0.0;
                for f in 0..6 {
                    for j in 0..m {
                        for i in 0..m {
                            let (x, y) = (f * G.pitch() + ((i as f64 + 0.5) * G.n as f64 / m as f64) as i64, ((j as f64 + 0.5) * G.n as f64 / m as f64) as i64);
                            if w.elevation(x, y) <= 0.0 {
                                continue;
                            }
                            let g = w.humidity(x, y);
                            hg += g;
                            d.push(g - w.humidity_walks(x, y, n));
                        }
                    }
                }
                let k = d.len() as f64;
                let mut ab: Vec<f64> = d.iter().map(|x| x.abs()).collect();
                ab.sort_by(|a, b| a.partial_cmp(b).unwrap());
                println!("{seed}\t{}\t{:+.4}\t{:.4}\t{:.4}\t{:.4}\t{:.3}", d.len(), d.iter().sum::<f64>() / k, ab.iter().sum::<f64>() / k,
                    ab[((ab.len() - 1) as f64 * 0.99) as usize], ab[ab.len() - 1], hg / k);
            }
        }
        Some("grille") => {
            // grille [seeds] : construction de la grille d'humidité du globe (HUM-2a) : durée et balayages.
            for &seed in &s {
                let w = globe_w(seed);
                let t0 = std::time::Instant::now();
                let g = w.humidity_grid_globe(&G);
                println!("{seed}\t{:.2} s\t{} balayages", t0.elapsed().as_secs_f64(), g.sweeps);
            }
        }
        Some("nettete") => nettete(&s, a.get(3).map(|x| x.parse().unwrap()).unwrap_or(32)),
        Some("ombres") => ombres(&s, a.get(3).map(|x| x.parse().unwrap()).unwrap_or(32)),
        Some("plaines") => plaines(&s, a.get(3).map(|x| x.parse().unwrap()).unwrap_or(24)),
        Some("bandes") => bandes(&s, a.get(3).map(|x| x.parse().unwrap()).unwrap_or(48)),
        _ => eprintln!("usage : humidite marches|bandes [seeds] [...]"),
    }
}
