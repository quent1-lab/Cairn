//! J2-a2, contre-lecture — la forme des terres du globe (`docs/domaines/monde/chantiers/J2-a2.md`, « Débat », V1-V4).
//!
//! - `terres` : par seed, le globe sur une grille grossière de 6 × M × M cellules (centre de cellule) ; les terres
//!   d'un seul tenant (4-voisinage, à travers les arêtes par `Globe::neighbor`) de plus de 10 000 km² ; part de la plus
//!   grande dans les terres ; part de terres. Une ligne par seed, puis l'histogramme de la part de terres.
//! - `fenetres` : la part de terres de fenêtres carrées de 611 km de côté (la corde du globe), bruit 2D (`get`) et 3D
//!   sur le plan z = 0 (`get3`), même combinaison que l'altitude ; part des fenêtres hors de [10 %, 60 %].
//! - `echelles` (J2-b1) : le balayage de l'échelle des continents, 7 longueurs d'onde de 3 000 à 250 km ;
//!   variante `base`, `sans_relief` ou `une_octave` (diagnostic).
//! - `roches` : parts des trois roches, plan contre globe, uniformes en aire.
//!
//! `cargo run --release -p cairn-worldgen --example globe_formes -- terres [seeds a..b] [M]`
//! `cargo run --release -p cairn-worldgen --example globe_formes -- fenetres|roches [seeds]`

use cairn_core::globe::Globe;
use cairn_core::scale::km_to_tiles;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::{AltitudeConfig, AltitudeField, Point, RockType, WorldGen};

const G: Globe = Globe::CAIRN;

/// Les terres du globe d'une seed : (part de terres, aires des terres d'un seul tenant en km², décroissantes).
fn terres(seed: u64, m: i64) -> (f64, Vec<f64>) {
    terres_de(&WorldGen::globe(WorldSeed(seed), G), m)
}

/// Les terres d'un globe déjà construit (J2-b1 : le champ d'altitude y est remplacé).
fn terres_de(w: &WorldGen, m: i64) -> (f64, Vec<f64>) {
    let g = w.globe_geometry().expect("un globe");
    let n = g.n;
    let k = n / m; // côté d'une cellule en tuiles de grille
    let idx = |f: i64, i: i64, j: i64| ((f * m + j) * m + i) as usize;
    let mut terre = vec![false; (6 * m * m) as usize];
    let mut aire = vec![0.0; (6 * m * m) as usize];
    let mut aire_tot = 0.0;
    let mut aire_terre = 0.0;
    for f in 0..6 {
        for j in 0..m {
            for i in 0..m {
                let t = (f * g.pitch() + i * k + k / 2, j * k + k / 2);
                // Aire de la cellule : aire de sa tuile centrale × k², en km².
                let a = g.tile_area(t) * (k * k) as f64 / 1.0e6;
                let e = w.elevation(t.0, t.1);
                terre[idx(f, i, j)] = e > 0.0;
                aire[idx(f, i, j)] = a;
                aire_tot += a;
                if e > 0.0 {
                    aire_terre += a;
                }
            }
        }
    }
    // Voisin d'une cellule dans une direction, à travers les arêtes.
    let voisin = |f: i64, i: i64, j: i64, di: i64, dj: i64| -> usize {
        let (i2, j2) = (i + di, j + dj);
        if (0..m).contains(&i2) && (0..m).contains(&j2) {
            return idx(f, i2, j2);
        }
        // La tuile du bord, au milieu de la rangée de la cellule, et sa voisine sur l'autre face.
        let u = if di > 0 { n - 1 } else if di < 0 { 0 } else { i * k + k / 2 };
        let v = if dj > 0 { n - 1 } else if dj < 0 { 0 } else { j * k + k / 2 };
        let t = g.neighbor((f * g.pitch() + u, v), di, dj).expect("voisin d'arête");
        let f2 = t.0.div_euclid(g.pitch());
        let (u2, v2) = (t.0.rem_euclid(g.pitch()), t.1);
        idx(f2, (u2 / k).min(m - 1), (v2 / k).min(m - 1))
    };
    let mut vu = vec![false; terre.len()];
    let mut aires = Vec::new();
    for f in 0..6 {
        for j in 0..m {
            for i in 0..m {
                let s = idx(f, i, j);
                if !terre[s] || vu[s] {
                    continue;
                }
                vu[s] = true;
                let mut pile = vec![(f, i, j)];
                let mut a = 0.0;
                while let Some((f, i, j)) = pile.pop() {
                    a += aire[idx(f, i, j)];
                    for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let q = voisin(f, i, j, di, dj);
                        if terre[q] && !vu[q] {
                            vu[q] = true;
                            let q = q as i64;
                            pile.push((q / (m * m), q % m, (q / m) % m));
                        }
                    }
                }
                aires.push(a);
            }
        }
    }
    aires.sort_by(|a, b| b.total_cmp(a));
    (aire_terre / aire_tot, aires)
}

fn mode_terres(seeds: Vec<u64>, m: i64) {
    println!("régime : globe CAIRN, grille 6 × {m} × {m} cellules ({:.1} km de côté nominal), terres ≥ 10 000 km²", 480.0 / m as f64);
    println!("seed,terres_pct,n_terres,plus_grande_part_pct,aires_km2");
    let mut parts = Vec::new();
    let (mut domine, mut total) = (0, 0);
    for seed in seeds {
        let (p, aires) = terres(seed, m);
        let grandes: Vec<f64> = aires.iter().copied().filter(|&a| a >= 10_000.0).collect();
        let somme: f64 = aires.iter().sum();
        let part_max = if somme > 0.0 { aires[0] / somme } else { 0.0 };
        println!(
            "{seed},{:.1},{},{:.0},{}",
            p * 100.0,
            grandes.len(),
            part_max * 100.0,
            grandes.iter().take(6).map(|a| format!("{a:.0}")).collect::<Vec<_>>().join(" ")
        );
        parts.push(p);
        total += 1;
        if part_max >= 0.8 {
            domine += 1;
        }
    }
    println!("plus grande terre ≥ 80 % des terres : {domine}/{total}");
    let mut h = [0usize; 10];
    for p in &parts {
        h[((p * 10.0) as usize).min(9)] += 1;
    }
    for (b, c) in h.iter().enumerate() {
        println!("terres {:>3}-{:>3} % : {c}", b * 10, b * 10 + 10);
    }
    let sous10 = parts.iter().filter(|&&p| p < 0.10).count();
    let sur60 = parts.iter().filter(|&&p| p > 0.60).count();
    println!("sous 10 % : {sous10}/{total} ; au-dessus de 60 % : {sur60}/{total}");
}

fn mode_fenetres(seeds: Vec<u64>) {
    let cote = km_to_tiles(611.0);
    let pas = km_to_tiles(611.0 / 30.0);
    println!("régime : fenêtres de 611 km (30 × 30 points), 400 fenêtres par seed sur un carré de 12 220 km");
    for seed in seeds {
        let a = AltitudeField::new(WorldSeed(seed));
        let (mut hors2, mut hors3) = (0, 0);
        for fy in 0..20 {
            for fx in 0..20 {
                let (mut t2, mut t3) = (0, 0);
                for j in 0..30 {
                    for i in 0..30 {
                        let (x, y) = (fx as f64 * cote + i as f64 * pas, fy as f64 * cote + j as f64 * pas);
                        if a.elevation_at(Point::Plane(x, y)) > 0.0 {
                            t2 += 1;
                        }
                        if a.elevation_at(Point::Sphere([x, y, 0.0])) > 0.0 {
                            t3 += 1;
                        }
                    }
                }
                for (t, hors) in [(t2, &mut hors2), (t3, &mut hors3)] {
                    if !(0.10..=0.60).contains(&(t as f64 / 900.0)) {
                        *hors += 1;
                    }
                }
            }
        }
        println!("seed {seed} : hors de [10 %, 60 %] : 2D {:.0} %, 3D (z = 0) {:.0} %", hors2 as f64 / 4.0, hors3 as f64 / 4.0);
    }
}

fn mode_roches(seeds: Vec<u64>) {
    let n_pts = 100_000usize;
    let or = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    let pas = km_to_tiles(20.0) as i64;
    println!("régime : plan 600 × 600 points au pas de 20 km ; globe {n_pts} points uniformes en aire ; parts sédimentaire / métamorphique / ignée");
    for seed in seeds {
        let parts = |v: &[RockType]| {
            let c = |r: RockType| v.iter().filter(|&&x| x == r).count() as f64 / v.len() as f64 * 100.0;
            (c(RockType::Sedimentary), c(RockType::Metamorphic), c(RockType::Igneous))
        };
        let w = WorldGen::new(WorldSeed(seed));
        let plan: Vec<RockType> = (0..360_000i64).map(|i| w.rock_type((i % 600 - 300) * pas, (i / 600 - 300) * pas)).collect();
        let wg = WorldGen::globe(WorldSeed(seed), G);
        let globe: Vec<RockType> = (0..n_pts)
            .map(|k| {
                let z = 1.0 - 2.0 * (k as f64 + 0.5) / n_pts as f64;
                let r = (1.0 - z * z).sqrt();
                let (s, c) = (or * k as f64).sin_cos_p();
                let t = G.tile_of(G.from_sphere([r * c, r * s, z]));
                wg.rock_type(t.0, t.1)
            })
            .collect();
        let (p, g) = (parts(&plan), parts(&globe));
        println!(
            "seed {seed} : plan {:.1} / {:.1} / {:.1} ; globe {:.1} / {:.1} / {:.1} ; ignée globe / plan {:.2}",
            p.0, p.1, p.2, g.0, g.1, g.2, g.2 / p.2
        );
    }
}

/// V5 : la part de terres du globe, centre de la sphère à l'origine du bruit ou décalé de plusieurs mailles des
/// continents (hors de tout sommet du réseau, pour toutes les octaves).
fn mode_centre(seeds: Vec<u64>) {
    let n_pts = 50_000usize;
    let or = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    let l = km_to_tiles(3000.0);
    let decalage = [7.31 * l, -4.17 * l, 11.53 * l];
    println!("régime : globe CAIRN, {n_pts} points uniformes en aire ; décalage du centre (7,31 ; −4,17 ; 11,53) mailles de 3 000 km");
    let mut parts = [Vec::new(), Vec::new()];
    for seed in seeds {
        let a = AltitudeField::new(WorldSeed(seed));
        let mut t = [0usize; 2];
        for k in 0..n_pts {
            let z = 1.0 - 2.0 * (k as f64 + 0.5) / n_pts as f64;
            let r = (1.0 - z * z).sqrt();
            let (s, c) = (or * k as f64).sin_cos_p();
            let p = [r * c * G.radius, r * s * G.radius, z * G.radius];
            if a.elevation_at(Point::Sphere(p)) > 0.0 {
                t[0] += 1;
            }
            let q = [p[0] + decalage[0], p[1] + decalage[1], p[2] + decalage[2]];
            if a.elevation_at(Point::Sphere(q)) > 0.0 {
                t[1] += 1;
            }
        }
        let (p0, p1) = (t[0] as f64 / n_pts as f64, t[1] as f64 / n_pts as f64);
        println!("seed {seed} : origine {:.1} %, décalé {:.1} %", p0 * 100.0, p1 * 100.0);
        parts[0].push(p0);
        parts[1].push(p1);
    }
    for (nom, v) in [("origine", &parts[0]), ("décalé", &parts[1])] {
        let hors = v.iter().filter(|&&p| !(0.10..=0.60).contains(&p)).count();
        let sur40 = v.iter().filter(|&&p| p > 0.40).count();
        let sur60 = v.iter().filter(|&&p| p > 0.60).count();
        println!("{nom} : hors de [10 %, 60 %] {hors}/{} ; > 40 % : {sur40} ; > 60 % : {sur60}", v.len());
    }
}

/// La part de terres par bande de latitude de 15°, cumulée sur toutes les seeds (points uniformes en aire) : le
/// générateur ne lit pas la latitude pour l'altitude, la part doit être la même partout, au bruit près.
fn mode_latitudes(seeds: Vec<u64>) {
    let n_pts = 20_000usize;
    let or = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    let mut terre = [0usize; 12];
    let mut tout = [0usize; 12];
    let mut seeds_pole = [0usize; 2];
    let ns = seeds.len();
    for seed in seeds {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let mut pole = [false; 2];
        for k in 0..n_pts {
            let z = 1.0 - 2.0 * (k as f64 + 0.5) / n_pts as f64;
            let r = (1.0 - z * z).sqrt();
            let (s, c) = (or * k as f64).sin_cos_p();
            let pos = G.from_sphere([r * c, r * s, z]);
            let t = G.tile_of(pos);
            let lat = G.lat_lon(pos).0.to_degrees();
            let b = (((lat + 90.0) / 15.0) as usize).min(11);
            tout[b] += 1;
            if w.elevation(t.0, t.1) > 0.0 {
                terre[b] += 1;
                if lat > 75.0 { pole[0] = true; }
                if lat < -75.0 { pole[1] = true; }
            }
        }
        for h in 0..2 { if pole[h] { seeds_pole[h] += 1; } }
    }
    println!("régime : globe CAIRN, {ns} seeds, {n_pts} points uniformes en aire par seed");
    for b in (0..12).rev() {
        println!("latitude {:+4} à {:+4}° : terres {:.1} %", b as i32 * 15 - 90, b as i32 * 15 - 75, 100.0 * terre[b] as f64 / tout[b] as f64);
    }
    println!("seeds avec des terres au-delà de 75° : nord {}/{ns}, sud {}/{ns}", seeds_pole[0], seeds_pole[1]);
}

/// J2-b1 — le balayage de l'échelle des continents (`docs/domaines/monde/chantiers/J2-b1.md`) : pour chaque longueur
/// d'onde, le champ d'altitude du globe est remplacé par un champ dont seule la fréquence des continents change ; par
/// seed, part de terres, terres d'au moins 1 % et 0,1 % de la surface, part de la plus grande dans les terres.
fn mode_echelles(seeds: Vec<u64>, m: i64, variante: &str) {
    let surface = 4.0 * std::f64::consts::PI * (G.radius * 2.0e-3).powi_p(2);
    let ns = seeds.len();
    println!("régime : globe CAIRN (R = {:.1} km, surface {surface:.0} km²), {ns} seeds, grille 6 × {m} × {m}, variante {variante}", G.radius * 2.0e-3);
    println!("lambda_km,k_rayons,seed,terres_pct,n_1pct,n_01pct,plus_grande_pct");
    let mut resume = Vec::new();
    for lambda in [3000.0, 1500.0, 1000.0, 700.0, 500.0, 350.0, 250.0] {
        let (mut parts, mut n1, mut n01, mut grande) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for &seed in &seeds {
            let mut w = WorldGen::globe(WorldSeed(seed), G);
            let mut cfg = AltitudeConfig { continent_frequency: 1.0 / km_to_tiles(lambda), ..AltitudeConfig::default() };
            // Diagnostic de J2-b1 : une couche retirée à la fois.
            match variante {
                "base" => {}
                "sans_relief" => {
                    cfg.relief_base = 0.0;
                    cfg.relief_mountain = 0.0;
                }
                "une_octave" => cfg.continent_octaves = 1,
                // Contre-lecture : une octave à part de terres égale (`sea_bias` d'observation) ; un spectre large, la
                // 1ʳᵉ octave à 3λ et 5 octaves (3λ, 1,5λ, 0,75λ, 0,375λ, 0,19λ).
                "une_octave_b" => {
                    cfg.continent_octaves = 1;
                    cfg.sea_bias = 0.15;
                }
                "large" => {
                    cfg.continent_octaves = 5;
                    cfg.continent_frequency /= 3.0;
                }
                autre => panic!("variante inconnue : {autre}"),
            }
            w.altitude = AltitudeField::with_config(WorldSeed(seed), cfg);
            let (p, aires) = terres_de(&w, m);
            let somme: f64 = aires.iter().sum();
            let a = aires.iter().filter(|&&a| a >= 0.01 * surface).count();
            let b = aires.iter().filter(|&&a| a >= 0.001 * surface).count();
            let g = if somme > 0.0 { 100.0 * aires[0] / somme } else { 0.0 };
            println!("{lambda},{:.2},{seed},{:.1},{a},{b},{g:.0}", lambda / (G.radius * 2.0e-3), p * 100.0);
            parts.push(p * 100.0);
            n1.push(a as f64);
            n01.push(b as f64);
            grande.push(g);
        }
        resume.push((lambda, parts, n1, n01, grande));
    }
    let q = |v: &[f64], f: f64| {
        let mut v = v.to_vec();
        v.sort_by(|a, b| a.total_cmp(b));
        v[((v.len() - 1) as f64 * f).round() as usize]
    };
    println!("\nlambda_km | terres % moy (p10-p90) | terres ≥ 1 % méd (p10-p90) | ≥ 0,1 % méd (p10-p90) | plus grande % méd (p10-p90) | seeds à ≥ 2 terres ≥ 1 %");
    for (lambda, parts, n1, n01, grande) in resume {
        let moy = parts.iter().sum::<f64>() / parts.len() as f64;
        let deux = n1.iter().filter(|&&n| n >= 2.0).count();
        println!(
            "{lambda:>5} | {moy:.1} ({:.1}-{:.1}) | {} ({}-{}) | {} ({}-{}) | {:.0} ({:.0}-{:.0}) | {deux}/{ns}",
            q(&parts, 0.1), q(&parts, 0.9),
            q(&n1, 0.5), q(&n1, 0.1), q(&n1, 0.9),
            q(&n01, 0.5), q(&n01, 0.1), q(&n01, 0.9),
            q(&grande, 0.5), q(&grande, 0.1), q(&grande, 0.9),
        );
    }
}

/// J2-b1, contre-lecture (point 4) : le générateur du globe (échelle des continents en rayons) à d'autres rayons,
/// R/2, R et 2R ; terres d'au moins 1 % et 0,1 % de la surface, plus grande terre, part de terres. La grille garde des
/// cellules de 4 km (m proportionnel au rayon).
fn mode_rayons(seeds: Vec<u64>) {
    let ns = seeds.len();
    println!("rayon_km,terres % moy | ≥ 1 % méd (p10-p90) | ≥ 0,1 % méd (p10-p90) | plus grande % méd | seeds à ≥ 2 terres ≥ 1 %");
    for f in [0.5, 1.0, 2.0] {
        let g = Globe { n: (G.n as f64 * f) as i64, radius: G.radius * f };
        let m = (120.0 * f) as i64;
        let surface = 4.0 * std::f64::consts::PI * (g.radius * 2.0e-3).powi_p(2);
        let (mut parts, mut n1, mut n01, mut grande) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for &seed in &seeds {
            let (p, aires) = terres_de(&WorldGen::globe(WorldSeed(seed), g), m);
            let somme: f64 = aires.iter().sum();
            parts.push(p * 100.0);
            n1.push(aires.iter().filter(|&&a| a >= 0.01 * surface).count() as f64);
            n01.push(aires.iter().filter(|&&a| a >= 0.001 * surface).count() as f64);
            grande.push(if somme > 0.0 { 100.0 * aires[0] / somme } else { 0.0 });
        }
        let q = |v: &[f64], f: f64| {
            let mut v = v.to_vec();
            v.sort_by(|a, b| a.total_cmp(b));
            v[((v.len() - 1) as f64 * f).round() as usize]
        };
        let deux = n1.iter().filter(|&&n| n >= 2.0).count();
        println!(
            "{:.1},{:.1} | {} ({}-{}) | {} ({}-{}) | {:.0} | {deux}/{ns}",
            g.radius * 2.0e-3,
            parts.iter().sum::<f64>() / ns as f64,
            q(&n1, 0.5), q(&n1, 0.1), q(&n1, 0.9),
            q(&n01, 0.5), q(&n01, 0.1), q(&n01, 0.9),
            q(&grande, 0.5),
        );
    }
}

fn seeds_de(s: Option<String>, defaut: Vec<u64>) -> Vec<u64> {
    match s {
        Some(s) if s.contains("..") => {
            let (a, b) = s.split_once("..").unwrap();
            (a.parse().unwrap()..b.parse().unwrap()).collect()
        }
        Some(s) => s.split(',').filter_map(|x| x.parse().ok()).collect(),
        None => defaut,
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "terres".into());
    let quatre = vec![42, 7, 1337, 2024];
    match mode.as_str() {
        "terres" => {
            let seeds = seeds_de(args.next(), quatre);
            let m = args.next().and_then(|s| s.parse().ok()).unwrap_or(100);
            mode_terres(seeds, m);
        }
        "fenetres" => mode_fenetres(seeds_de(args.next(), quatre)),
        "roches" => mode_roches(seeds_de(args.next(), quatre)),
        "latitudes" => mode_latitudes(seeds_de(args.next(), (0..200).collect())),
        "echelles" => {
            let seeds = seeds_de(args.next(), (0..40).collect());
            let m = args.next().and_then(|s| s.parse().ok()).unwrap_or(120);
            let variante = args.next().unwrap_or_else(|| "base".into());
            mode_echelles(seeds, m, &variante);
        }
        "rayons" => mode_rayons(seeds_de(args.next(), (0..40).collect())),
        "centre" => mode_centre(seeds_de(args.next(), (0..40).collect())),
        autre => panic!("mode inconnu : {autre}"),
    }
}
