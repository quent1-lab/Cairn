//! J2-b2 — les taches de biome et de forêt sur le globe (`docs/domaines/monde/chantiers/J2-b2.md`).
//!
//! Le globe d'une seed échantillonné sur une grille de 6 × M × M cellules (le centre de chaque cellule ; M = 480 donne
//! une cellule de 1 km au centre d'une face) ; une tache est une composante 4-connexe de cellules de terre de même
//! classe, à travers les arêtes du cube (`Globe::neighbor`). Deux familles de classes :
//! - chaque biome de `Biome::classify` ;
//! - `forêt` contre `ouvert` : les trois biomes à arbres (forêt tempérée, forêt tropicale, taïga) réunis, comme une
//!   carte de couvert forestier ; le reste des terres est `ouvert`.
//!
//! Par seed et par classe : nombre de taches, aire médiane, **aire vue d'un point** (médiane pondérée par l'aire : la
//! tache où tombe un point au hasard de la classe), plus grande tache, part des terres, part des taches d'une seule
//! cellule. Aires vraies de la sphère (`Globe::tile_area`), en km².
//!
//! `cargo run --release -p cairn-worldgen --example globe_taches -- [seeds a,b,c] [M]`

use cairn_core::globe::Globe;
use cairn_core::WorldSeed;
use cairn_worldgen::{Biome, WorldGen};
use std::collections::BTreeMap;

const G: Globe = Globe::CAIRN;

fn weighted_median(areas: &mut [f64]) -> f64 {
    areas.sort_by(|a, b| a.total_cmp(b));
    let total: f64 = areas.iter().sum();
    let mut acc = 0.0;
    for &a in areas.iter() {
        acc += a;
        if acc >= total / 2.0 {
            return a;
        }
    }
    f64::NAN
}

fn is_forest(b: Biome) -> bool {
    matches!(b, Biome::TemperateForest | Biome::TropicalForest | Biome::Taiga)
}

/// Les taches d'une grille de classes (0 = mer) : par classe, la liste (aire en km², nombre de cellules).
fn patches(class: &[u8], area: &[f64], m: i64, k: i64) -> BTreeMap<u8, Vec<(f64, u64)>> {
    let n = G.n;
    let idx = |f: i64, i: i64, j: i64| ((f * m + j) * m + i) as usize;
    // Voisin d'une cellule dans une direction, à travers les arêtes (même construction que `globe_formes`).
    let voisin = |f: i64, i: i64, j: i64, di: i64, dj: i64| -> usize {
        let (i2, j2) = (i + di, j + dj);
        if (0..m).contains(&i2) && (0..m).contains(&j2) {
            return idx(f, i2, j2);
        }
        let u = if di > 0 { n - 1 } else if di < 0 { 0 } else { i * k + k / 2 };
        let v = if dj > 0 { n - 1 } else if dj < 0 { 0 } else { j * k + k / 2 };
        let t = G.neighbor((f * G.pitch() + u, v), di, dj).expect("voisin d'arête");
        let f2 = t.0.div_euclid(G.pitch());
        let (u2, v2) = (t.0.rem_euclid(G.pitch()), t.1);
        idx(f2, (u2 / k).min(m - 1), (v2 / k).min(m - 1))
    };
    let mut seen = vec![false; class.len()];
    let mut out: BTreeMap<u8, Vec<(f64, u64)>> = BTreeMap::new();
    for f in 0..6 {
        for j in 0..m {
            for i in 0..m {
                let s = idx(f, i, j);
                let c = class[s];
                if c == 0 || seen[s] {
                    continue;
                }
                seen[s] = true;
                let mut stack = vec![(f, i, j)];
                let (mut a, mut cells) = (0.0, 0u64);
                while let Some((f, i, j)) = stack.pop() {
                    a += area[idx(f, i, j)];
                    cells += 1;
                    for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let q = voisin(f, i, j, di, dj);
                        if class[q] == c && !seen[q] {
                            seen[q] = true;
                            let q = q as i64;
                            stack.push((q / (m * m), q % m, (q / m) % m));
                        }
                    }
                }
                out.entry(c).or_default().push((a, cells));
            }
        }
    }
    out
}

fn report(seed: u64, family: &str, name: &str, v: &[(f64, u64)], land: f64) {
    let mut areas: Vec<f64> = v.iter().map(|p| p.0).collect();
    let total: f64 = areas.iter().sum();
    let max = areas.iter().copied().fold(0.0, f64::max);
    let mut s = areas.clone();
    s.sort_by(|a, b| a.total_cmp(b));
    let med = s[s.len() / 2];
    let wm = weighted_median(&mut areas);
    let singles = v.iter().filter(|p| p.1 == 1).count();
    println!(
        "{seed},{family},{name},{},{med:.1},{wm:.0},{max:.0},{:.1},{:.1}",
        v.len(),
        100.0 * total / land.max(1e-9),
        100.0 * singles as f64 / v.len() as f64
    );
}

/// Mode `pentes` : la distribution des pentes des terres à la base `base_m` (différences centrées sur les deux axes
/// de la face), sur une grille régulière de points ; par classe d'altitude. Sert à savoir si l'exposition des versants
/// peut jouer (J2-b2).
fn mode_pentes(seeds: &[u64], base_m: f64) {
    const ALT_M: f64 = 4_000.0; // `TemperatureConfig::max_elevation_m`
    let m = 400i64;
    let k = G.n / m;
    let d = (base_m / 2.0 / 2.0).round().max(1.0) as i64; // demi-base en tuiles de 2 m
    println!("# pentes à la base {base_m} m, grille 6 x {m} x {m}");
    println!("seed,classe,points,p10_deg,p50_deg,p90_deg,p99_deg,part_sup_5deg_pct");
    for &seed in seeds {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let mut by: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
        let (mut tous, mut terre, mut ecretes) = (0u64, 0u64, 0u64);
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (u, v) = (i * k + k / 2, j * k + k / 2);
                    let x = f * G.pitch() + u;
                    let e = w.elevation(x, v);
                    tous += 1;
                    if e > 0.0 {
                        terre += 1;
                        if e >= 1.0 {
                            ecretes += 1;
                        }
                    }
                    if e <= 0.0 || u < d || v < d || u + d >= G.n || v + d >= G.n {
                        continue;
                    }
                    let gx = (w.elevation(x + d, v) - w.elevation(x - d, v)) * ALT_M / base_m;
                    let gy = (w.elevation(x, v + d) - w.elevation(x, v - d)) * ALT_M / base_m;
                    let s = (gx * gx + gy * gy).sqrt().atan().to_degrees();
                    let alt = e * ALT_M;
                    let c = if alt < 300.0 { "a_plaine<300m" } else if alt < 1000.0 { "b_collines300-1000m" } else { "c_montagne>1000m" };
                    by.entry(c).or_default().push(s);
                    by.entry("toutes").or_default().push(s);
                }
            }
        }
        println!("# {seed} : terres {:.2} % du globe, écrêtées à 4 000 m {:.3} % des terres", 100.0 * terre as f64 / tous as f64, 100.0 * ecretes as f64 / terre.max(1) as f64);
        for (c, mut v) in by {
            v.sort_by(|a, b| a.total_cmp(b));
            let q = |p: f64| v[((v.len() - 1) as f64 * p) as usize];
            let sup5 = v.iter().filter(|&&s| s > 5.0).count() as f64 / v.len() as f64;
            println!("{seed},{c},{},{:.2},{:.2},{:.2},{:.2},{:.1}", v.len(), q(0.1), q(0.5), q(0.9), q(0.99), 100.0 * sup5);
        }
    }
}

/// Mode `rugosite` (REL) : le variogramme du relief, comme `scripts/rel/rugosite_terre.py` sur la Terre. Fenêtres de
/// 120 km (4 × 4 par face, l'analogue des tuiles de 1°) ; dans chaque fenêtre, un réseau de points espacés de 2 km ;
/// γ(L) = racine de la moyenne des carrés des écarts d'altitude entre deux points de terre distants de L sur les deux
/// axes de la face. Sortie : γ mis en commun, H entre lags, distribution entre fenêtres de γ à 3 et 10 km.
fn mode_rugosite(seeds: &[u64]) {
    const ALT_M: f64 = 4_000.0; // `TemperatureConfig::max_elevation_m`
    const LAGS_M: [f64; 6] = [93.0, 278.0, 928.0, 3061.0, 10297.0, 30891.0];
    let win = G.n / 4;
    let step = 1000i64; // 2 km
    println!("# rugosité, fenêtres de 120 km, réseau de 2 km");
    for &seed in seeds {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let mut tot = [(0.0f64, 0u64); 6];
        let mut wins: Vec<(u64, f64, f64)> = Vec::new(); // (paires à 10 km, γ 3 km, γ 10 km)
        for f in 0..6 {
            for wj in 0..4 {
                for wi in 0..4 {
                    let mut loc = [(0.0f64, 0u64); 6];
                    let mut v = wj * win + step / 2;
                    while v < (wj + 1) * win {
                        let mut u = wi * win + step / 2;
                        while u < (wi + 1) * win {
                            let x = f * G.pitch() + u;
                            let e = w.elevation(x, v);
                            if e > 0.0 {
                                for (l, &lm) in LAGS_M.iter().enumerate() {
                                    let d = (lm / 2.0).round() as i64;
                                    if u + d < G.n {
                                        let e2 = w.elevation(x + d, v);
                                        if e2 > 0.0 {
                                            loc[l].0 += ((e2 - e) * ALT_M).powi(2);
                                            loc[l].1 += 1;
                                        }
                                    }
                                    if v + d < G.n {
                                        let e2 = w.elevation(x, v + d);
                                        if e2 > 0.0 {
                                            loc[l].0 += ((e2 - e) * ALT_M).powi(2);
                                            loc[l].1 += 1;
                                        }
                                    }
                                }
                            }
                            u += step;
                        }
                        v += step;
                    }
                    for l in 0..6 {
                        tot[l].0 += loc[l].0;
                        tot[l].1 += loc[l].1;
                    }
                    if loc[4].1 > 0 {
                        let g = |l: usize| (loc[l].0 / loc[l].1 as f64).sqrt();
                        wins.push((loc[4].1, g(3), g(4)));
                    }
                }
            }
        }
        println!("seed,lag_m,paires,gamma_m,pente_moyenne_deg_equiv");
        let gs: Vec<f64> = tot.iter().map(|t| (t.0 / t.1.max(1) as f64).sqrt()).collect();
        for l in 0..6 {
            println!("{seed},{:.0},{},{:.2},{:.2}", LAGS_M[l], tot[l].1, gs[l], (gs[l] / LAGS_M[l]).atan().to_degrees());
        }
        let hs: Vec<String> = (1..6).map(|l| format!("{:.0}-{:.0} m : {:.3}", LAGS_M[l - 1], LAGS_M[l], (gs[l] / gs[l - 1]).ln() / (LAGS_M[l] / LAGS_M[l - 1]).ln())).collect();
        println!("# {seed} H : {}", hs.join(" ; "));
        for (i, lab) in [(1usize, "3 km"), (2, "10 km")] {
            let mut v: Vec<(f64, f64)> = wins.iter().map(|p| (if i == 1 { p.1 } else { p.2 }, p.0 as f64)).collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            let tw: f64 = v.iter().map(|p| p.1).sum();
            let q = |x: f64| {
                let mut acc = 0.0;
                for p in &v {
                    acc += p.1;
                    if acc >= x * tw {
                        return p.0;
                    }
                }
                f64::NAN
            };
            println!("# {seed} γ à {lab} entre fenêtres ({} fenêtres) : p10 {:.0} m, p25 {:.0}, p50 {:.0}, p75 {:.0}, p90 {:.0}", v.len(), q(0.1), q(0.25), q(0.5), q(0.75), q(0.9));
        }
    }
}

/// Mode `octaves` (REL-a2) : la contribution de chaque morceau de l'altitude au variogramme des terres du globe. Sur
/// le réseau de `rugosite` (2 km) et aux mêmes lags, pour les paires dont les deux points sont de la terre (altitude
/// complète) : G_c(L) = moyenne des carrés des écarts de la continentalité, G_k(L) = la même chose pour l'octave k du
/// relief à amplitude unité (4 000 m × multiplicateur × octave_k / norme), et γ²(L) mesuré. Le relief vaut
/// Σ a_k × composante_k ; si les morceaux sont indépendants, γ² ≈ G_c + Σ a_k² G_k (contrôlé par la colonne
/// `gamma2_modele`, avec les amplitudes en service).
fn mode_octaves(seeds: &[u64]) {
    const ALT_M: f64 = 4_000.0;
    const LAGS_M: [f64; 6] = [93.0, 278.0, 928.0, 3061.0, 10297.0, 30891.0];
    let norm = cairn_worldgen::Fbm::default_norm(10);
    let amps: Vec<f64> = cairn_worldgen::altitude::GLOBE_RELIEF_AMPLITUDES.to_vec();
    let nk = amps.len();
    let step = 1000i64;
    println!("# octaves : amplitudes en service {:?}", amps.iter().map(|a| format!("{a:.4}")).collect::<Vec<_>>());
    println!("seed,lag_m,paires,gamma2_mesure,gamma2_modele,G_c,{}", (0..nk).map(|k| format!("G_{k}")).collect::<Vec<_>>().join(","));
    for &seed in seeds {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let mut acc = vec![(0.0f64, 0.0f64, vec![0.0f64; nk], 0u64); 6];
        for f in 0..6 {
            let mut v = step / 2;
            while v < G.n {
                let mut u = step / 2;
                while u < G.n {
                    let x = f * G.pitch() + u;
                    let e = w.elevation(x, v);
                    if e > 0.0 {
                        let (c0, m0, o0) = w.relief_parts(x, v).expect("globe");
                        for (l, &lm) in LAGS_M.iter().enumerate() {
                            let d = (lm / 2.0).round() as i64;
                            for (x2, v2) in [(x + d, v), (x, v + d)] {
                                if x2 - f * G.pitch() >= G.n || v2 >= G.n {
                                    continue;
                                }
                                let e2 = w.elevation(x2, v2);
                                if e2 <= 0.0 {
                                    continue;
                                }
                                let (c1, m1, o1) = w.relief_parts(x2, v2).expect("globe");
                                let a = &mut acc[l];
                                a.0 += ((e2 - e) * ALT_M).powi(2);
                                a.1 += ((c1 - c0) * ALT_M).powi(2);
                                for k in 0..nk {
                                    a.2[k] += ((m1 * o1[k] - m0 * o0[k]) * ALT_M / norm).powi(2);
                                }
                                a.3 += 1;
                            }
                        }
                    }
                    u += step;
                }
                v += step;
            }
        }
        for (l, a) in acc.iter().enumerate() {
            let n = a.3.max(1) as f64;
            let gk: Vec<f64> = a.2.iter().map(|s| s / n).collect();
            let model = a.1 / n + gk.iter().zip(&amps).map(|(g, a)| g * a * a).sum::<f64>();
            println!(
                "{seed},{:.0},{},{:.2},{:.2},{:.2},{}",
                LAGS_M[l],
                a.3,
                a.0 / n,
                model,
                a.1 / n,
                gk.iter().map(|g| format!("{g:.4}")).collect::<Vec<_>>().join(",")
            );
        }
    }
}

/// Mode `bruit` (REL-b) : l'écart type et la corrélation d'un bruit fractal 3D sur la sphère du globe, pour choisir
/// le champ des zones de rugosité. Arguments : longueur d'onde de la première octave (km), nombre d'octaves. Corrélation
/// entre deux points à 5,3, 10,7, 21, 43 et 85 km (les distances de la Terre, 1° à 16°, × R / R_Terre).
fn mode_bruit(wl_km: f64, octaves: usize, gain: f64) {
    use cairn_core::scale::km_to_tiles;
    use cairn_worldgen::{Fbm, Point};
    let r = G.radius;
    let mut rng = cairn_core::Pcg32::new(12345, 7);
    let dists_km = [5.3, 10.7, 21.0, 43.0, 85.0];
    let mut sums = vec![(0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0u64); dists_km.len()];
    let (mut s1, mut s2, mut n0) = (0.0, 0.0, 0u64);
    for seed in 0..8u64 {
        let amps: Vec<f64> = (0..octaves).map(|k| gain.powi(k as i32)).collect();
        let f = Fbm::with_spectrum(seed * 7919 + 3, 1.0 / km_to_tiles(wl_km), &amps, amps.iter().sum());
        let c = Point::globe_centre(seed);
        let at = |d: [f64; 3]| f.at(Point::Sphere([c[0] + d[0] * r, c[1] + d[1] * r, c[2] + d[2] * r]));
        for _ in 0..20_000 {
            // un point uniforme sur la sphère et une direction tangente
            let z = 2.0 * (rng.next_u32() as f64 / u32::MAX as f64) - 1.0;
            let phi = std::f64::consts::TAU * (rng.next_u32() as f64 / u32::MAX as f64);
            let s = (1.0 - z * z).sqrt();
            let p = [s * phi.cos(), s * phi.sin(), z];
            let a = std::f64::consts::TAU * (rng.next_u32() as f64 / u32::MAX as f64);
            let e = [-phi.sin(), phi.cos(), 0.0];
            let nn = [-z * phi.cos(), -z * phi.sin(), s];
            let t = [a.cos() * e[0] + a.sin() * nn[0], a.cos() * e[1] + a.sin() * nn[1], a.cos() * e[2] + a.sin() * nn[2]];
            let v0 = at(p);
            s1 += v0;
            s2 += v0 * v0;
            n0 += 1;
            for (i, &dk) in dists_km.iter().enumerate() {
                let th = km_to_tiles(dk) / r;
                let q = [p[0] * th.cos() + t[0] * th.sin(), p[1] * th.cos() + t[1] * th.sin(), p[2] * th.cos() + t[2] * th.sin()];
                let v1 = at(q);
                let w = &mut sums[i];
                w.0 += v0;
                w.1 += v1;
                w.2 += v0 * v1;
                w.3 += v0 * v0;
                w.4 += v1 * v1;
                w.5 += 1;
            }
        }
    }
    let m = s1 / n0 as f64;
    println!("# bruit {wl_km} km, {octaves} octaves, gain {gain} : moyenne {m:.4}, écart type {:.4}", (s2 / n0 as f64 - m * m).sqrt());
    for (i, w) in sums.iter().enumerate() {
        let n = w.5 as f64;
        let (ma, mb) = (w.0 / n, w.1 / n);
        let cov = w.2 / n - ma * mb;
        let corr = cov / ((w.3 / n - ma * ma).sqrt() * (w.4 / n - mb * mb).sqrt());
        println!("{} km : corrélation {corr:.3}", dists_km[i]);
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    if std::env::args().nth(1).as_deref() == Some("bruit") {
        args.next();
        let wl: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60.0);
        let oc: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(3);
        let gain: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0.5);
        return mode_bruit(wl, oc, gain);
    }
    if std::env::args().nth(1).as_deref() == Some("octaves") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        return mode_octaves(&seeds);
    }
    if std::env::args().nth(1).as_deref() == Some("rugosite") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        return mode_rugosite(&seeds);
    }
    if std::env::args().nth(1).as_deref() == Some("pentes") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        let base: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(100.0);
        return mode_pentes(&seeds, base);
    }
    let seeds: Vec<u64> = args
        .next()
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![42, 7, 1337, 2024]);
    let m: i64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(480);
    let k = G.n / m;
    let idx = |f: i64, i: i64, j: i64| ((f * m + j) * m + i) as usize;
    println!("# globe R = 305,6 km, grille 6 x {m} x {m}, cellule de {:.2} km au centre d'une face", k as f64 * 0.002);
    println!("seed,famille,classe,taches,aire_mediane_km2,aire_vue_d_un_point_km2,plus_grande_km2,part_terres_pct,taches_d_une_cellule_pct");
    for &seed in &seeds {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let cells = (6 * m * m) as usize;
        let mut biome = vec![0u8; cells];
        let mut forest = vec![0u8; cells];
        let mut area = vec![0.0; cells];
        let mut kinds: Vec<Biome> = Vec::new();
        let mut land = 0.0;
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let t = (f * G.pitch() + i * k + k / 2, j * k + k / 2);
                    let s = idx(f, i, j);
                    area[s] = G.tile_area(t) * (k * k) as f64 / 1.0e6;
                    let e = w.elevation(t.0, t.1);
                    if e <= 0.0 {
                        continue;
                    }
                    let b = Biome::classify(e, w.mean_temperature(t.0, t.1, e), w.precipitation(t.0, t.1));
                    let c = kinds.iter().position(|&x| x == b).unwrap_or_else(|| {
                        kinds.push(b);
                        kinds.len() - 1
                    });
                    biome[s] = c as u8 + 1;
                    forest[s] = if is_forest(b) { 1 } else { 2 };
                    land += area[s];
                }
            }
        }
        for (c, v) in patches(&biome, &area, m, k) {
            report(seed, "biome", kinds[c as usize - 1].name(), &v, land);
        }
        for (c, v) in patches(&forest, &area, m, k) {
            report(seed, "couvert", if c == 1 { "forêt" } else { "ouvert" }, &v, land);
        }
    }
}
