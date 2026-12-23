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

use cairn_core::Portable;
use cairn_core::globe::Globe;
use cairn_core::WorldSeed;
use cairn_worldgen::{Biome, WorldGen};
use std::collections::BTreeMap;

const G: Globe = Globe::CAIRN;

#[path = "commun/forme.rs"]
mod forme;

/// Le globe d'une seed, à la forme demandée par l'environnement (PLT, `commun/forme.rs`) ; sans variable, le globe en
/// service.
fn monde(seed: u64) -> WorldGen {
    let mut cfg = cairn_worldgen::WorldGenConfig::default();
    forme::appliquer(&mut cfg);
    WorldGen::globe_with_config(WorldSeed(seed), G, cfg)
}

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
        let w = monde(seed);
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
                    let s = (gx * gx + gy * gy).sqrt().atan2_p(1.0).to_degrees();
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
        let w = monde(seed);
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
                                            loc[l].0 += ((e2 - e) * ALT_M).powi_p(2);
                                            loc[l].1 += 1;
                                        }
                                    }
                                    if v + d < G.n {
                                        let e2 = w.elevation(x, v + d);
                                        if e2 > 0.0 {
                                            loc[l].0 += ((e2 - e) * ALT_M).powi_p(2);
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
            println!("{seed},{:.0},{},{:.2},{:.2}", LAGS_M[l], tot[l].1, gs[l], (gs[l] / LAGS_M[l]).atan2_p(1.0).to_degrees());
        }
        let hs: Vec<String> = (1..6).map(|l| format!("{:.0}-{:.0} m : {:.3}", LAGS_M[l - 1], LAGS_M[l], (gs[l] / gs[l - 1]).ln_p() / (LAGS_M[l] / LAGS_M[l - 1]).ln_p())).collect();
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
        let w = monde(seed);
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
                                a.0 += ((e2 - e) * ALT_M).powi_p(2);
                                a.1 += ((c1 - c0) * ALT_M).powi_p(2);
                                for k in 0..nk {
                                    a.2[k] += ((m1 * o1[k] - m0 * o0[k]) * ALT_M / norm).powi_p(2);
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

/// Mode `spectre` (REL-c2, `docs/domaines/monde/chantiers/REL-c2.md`) : la contribution de chaque terme de l'altitude
/// des terres du globe à son variogramme. Sur terre, e = B + q Q + w r_S, avec B = k (c + a' A r_L) + m_P P (la
/// continentalité et les deux grandes octaves ramenées, le plateau), Q = m_R a' A (le massif par unité de niveau de
/// base), w = a' A (m_R + k (1 − m_R)) (le poids du relief fin) et r_S = Σ_{k ≥ 2} a_k o_k / norme. Sur le réseau et
/// aux lags de `rugosite`, paires de terre : γ² mesuré, G_B, G_BQ = moyenne de ΔB ΔQ, G_Q, et G_k = la moyenne des
/// carrés de Δ(w o_k / norme) (octave k à amplitude unité). Si les termes sont indépendants,
/// γ² ≈ G_B + 2 q G_BQ + q² G_Q + Σ a_k² G_k (colonne `gamma2_modele`). Par seed : V_k = moyenne de (o_k / norme)² sur
/// les terres, sd(r_S) et son quantile 0,1 % (le niveau de base) ; second compteur : B + q Q + w r_S contre la somme
/// des termes de `vertical_terms` (l'altitude non écrêtée).
fn mode_spectre(seeds: &[u64]) {
    const ALT_M: f64 = 4_000.0;
    const LAGS_M: [f64; 6] = [93.0, 278.0, 928.0, 3061.0, 10297.0, 30891.0];
    let mut cfg = cairn_worldgen::WorldGenConfig::default();
    forme::appliquer(&mut cfg);
    let vs = cfg.altitude.vertical.unwrap_or(cairn_worldgen::altitude::GLOBE_VERTICAL);
    let q = vs.base_level;
    let nl = vs.large_octaves;
    let amps: Vec<f64> = cfg.altitude.relief_amplitudes.unwrap_or(&cairn_worldgen::altitude::GLOBE_RELIEF_AMPLITUDES).to_vec();
    let norm = cairn_worldgen::Fbm::default_norm(10);
    let nk = amps.len();
    let step = 1000i64;
    println!("# spectre : q = {q}, octaves ramenées {nl}, amplitudes {:?}", amps.iter().map(|a| format!("{a:.4}")).collect::<Vec<_>>());
    println!(
        "seed,lag_m,paires,gamma2_mesure,gamma2_modele,G_B,G_BQ,G_Q,{},gamma2_non_ecrete",
        (nl..nk).map(|k| format!("G_{k}")).collect::<Vec<_>>().join(",")
    );
    let mut fin = Vec::new();
    for &seed in seeds {
        let w = monde(seed);
        let kr = 305.6 / cairn_worldgen::altitude::EARTH_RADIUS_KM;
        // (B, Q, w, valeurs des octaves) d'un point de terre ; second compteur.
        let mut ecart_max = 0.0f64;
        let mut parts = |x: i64, y: i64| -> Option<(f64, f64, f64, Vec<f64>)> {
            let (terms, _) = w.vertical_terms(x, y)?;
            let (c, aa, o) = w.relief_parts(x, y)?;
            let m_r = terms[2] / (aa * q);
            let r_l: f64 = (0..nl).map(|k| amps[k] * o[k]).sum::<f64>() / norm;
            let r_s: f64 = (nl..nk).map(|k| amps[k] * o[k]).sum::<f64>() / norm;
            let b = kr * (c + aa * r_l) + terms[1];
            let qq = m_r * aa;
            let ww = aa * (m_r + kr * (1.0 - m_r));
            let e = b + q * qq + ww * r_s;
            ecart_max = ecart_max.max((e - terms.iter().sum::<f64>()).abs());
            Some((b, qq, ww, o))
        };
        let mut acc = vec![(0.0f64, 0.0f64, 0.0f64, 0.0f64, vec![0.0f64; nk], 0u64); 6];
        // γ² de l'altitude non écrêtée (B + q Q + w r_S) : sépare l'écrêtage à 4 000 m de la non-additivité.
        let mut brut = [0.0f64; 6];
        let (mut vk, mut rs, mut n_land) = (vec![0.0f64; nk], Vec::new(), 0u64);
        for f in 0..6 {
            let mut v = step / 2;
            while v < G.n {
                let mut u = step / 2;
                while u < G.n {
                    let x = f * G.pitch() + u;
                    if w.elevation(x, v) > 0.0 {
                        if let Some((b0, q0, w0, o0)) = parts(x, v) {
                            n_land += 1;
                            for k in nl..nk {
                                vk[k] += (o0[k] / norm).powi_p(2);
                            }
                            rs.push((nl..nk).map(|k| amps[k] * o0[k]).sum::<f64>() / norm);
                            let e0 = w.elevation(x, v);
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
                                    let Some((b1, q1, w1, o1)) = parts(x2, v2) else { continue };
                                    let a = &mut acc[l];
                                    a.0 += ((e2 - e0) * ALT_M).powi_p(2);
                                    let (db, dq) = ((b1 - b0) * ALT_M, (q1 - q0) * ALT_M);
                                    let rs = |o: &[f64]| (nl..nk).map(|k| amps[k] * o[k]).sum::<f64>() / norm;
                                    brut[l] += ((b1 + q * q1 + w1 * rs(&o1) - b0 - q * q0 - w0 * rs(&o0)) * ALT_M).powi_p(2);
                                    a.1 += db * db;
                                    a.2 += db * dq;
                                    a.3 += dq * dq;
                                    for k in nl..nk {
                                        a.4[k] += ((w1 * o1[k] - w0 * o0[k]) * ALT_M / norm).powi_p(2);
                                    }
                                    a.5 += 1;
                                }
                            }
                        }
                    }
                    u += step;
                }
                v += step;
            }
        }
        for (l, a) in acc.iter().enumerate() {
            let n = a.5.max(1) as f64;
            let gk: Vec<f64> = (nl..nk).map(|k| a.4[k] / n).collect();
            let model = a.1 / n + 2.0 * q * a.2 / n + q * q * a.3 / n
                + gk.iter().zip(&amps[nl..]).map(|(g, a)| g * a * a).sum::<f64>();
            println!(
                "{seed},{:.0},{},{:.2},{:.2},{:.2},{:.4},{:.4},{},{:.2}",
                LAGS_M[l],
                a.5,
                a.0 / n,
                model,
                a.1 / n,
                a.2 / n,
                a.3 / n,
                gk.iter().map(|g| format!("{g:.4}")).collect::<Vec<_>>().join(","),
                brut[l] / n
            );
        }
        rs.sort_by(|a, b| a.total_cmp(b));
        let mean = rs.iter().sum::<f64>() / rs.len() as f64;
        let sd = (rs.iter().map(|r| (r - mean).powi_p(2)).sum::<f64>() / rs.len() as f64).sqrt();
        let q001 = -rs[(rs.len() as f64 * 0.001) as usize];
        fin.push(format!(
            "{seed},{n_land},{ecart_max:.2e},{sd:.5},{q001:.4},{:.3},{}",
            q001 / sd,
            (nl..nk).map(|k| format!("{:.6}", vk[k] / n_land as f64)).collect::<Vec<_>>().join(",")
        ));
    }
    println!("seed,points_terre,ecart_max_second_compteur,sd_rS,quantile_0.1pct_rS,z,{}", (nl..nk).map(|k| format!("V_{k}")).collect::<Vec<_>>().join(","));
    for l in fin {
        println!("{l}");
    }
}

/// Mode `rang` (REL-c2) : la corrélation de rang (Spearman) entre l'altitude moyenne et la rugosité, entre fenêtres de
/// terre, la seule validation du relief hors de son ajustement. Sur la Terre (`scripts/rel/rugosite_carte.py`) : cellules
/// de 1° (≈ 111 km), γ à 9,3 km, ρ = 0,58 ; ramené au globe comme les zones de rugosité (REL-b) : fenêtres de 5,3 km,
/// γ à 928 m. Chaque fenêtre : 10 × 10 points (pas de 530 m), paires à + 928 m sur les deux axes, toutes deux de
/// terre ; gardée si au moins la moitié de ses points sont de la terre. Rend aussi la dispersion de la rugosité entre
/// fenêtres, p90 / p10 de γ (Terre 24-28 entre cellules de 1°, REL-b ; c'est la statistique du test
/// `la_rugosite_du_globe_varie_comme_sur_la_terre`, sur toutes les fenêtres et 4 seeds).
fn mode_rang(seeds: &[u64]) {
    const ALT_M: f64 = 4_000.0;
    let win = 2650i64; // 5,3 km
    let pas = win / 10;
    let d = 464i64; // 928 m
    println!("seed,fenetres,rho_altitude_rugosite,altitude_mediane_m,gamma_928_median_m,gamma_p10,gamma_p90,dispersion_p90_p10");
    for &seed in seeds {
        let w = monde(seed);
        let mut alt = Vec::new();
        let mut gam = Vec::new();
        for f in 0..6 {
            let mut wv = 0;
            while wv + win <= G.n {
                let mut wu = 0;
                while wu + win <= G.n {
                    let (mut s_e, mut n_e, mut s_g, mut n_g) = (0.0, 0u32, 0.0, 0u32);
                    for j in 0..10 {
                        for i in 0..10 {
                            let (u, v) = (wu + pas / 2 + i * pas, wv + pas / 2 + j * pas);
                            let x = f * G.pitch() + u;
                            let e = w.elevation(x, v);
                            if e <= 0.0 {
                                continue;
                            }
                            s_e += e * ALT_M;
                            n_e += 1;
                            for (x2, v2) in [(x + d, v), (x, v + d)] {
                                if x2 - f * G.pitch() >= G.n || v2 >= G.n {
                                    continue;
                                }
                                let e2 = w.elevation(x2, v2);
                                if e2 > 0.0 {
                                    s_g += ((e2 - e) * ALT_M).powi_p(2);
                                    n_g += 1;
                                }
                            }
                        }
                    }
                    if n_e >= 50 && n_g > 0 {
                        alt.push(s_e / n_e as f64);
                        gam.push((s_g / n_g as f64).sqrt());
                    }
                    wu += win;
                }
                wv += win;
            }
        }
        let rangs = |v: &[f64]| -> Vec<f64> {
            let mut o: Vec<usize> = (0..v.len()).collect();
            o.sort_by(|&a, &b| v[a].total_cmp(&v[b]));
            let mut r = vec![0.0; v.len()];
            for (i, &k) in o.iter().enumerate() {
                r[k] = i as f64;
            }
            r
        };
        let (ra, rg) = (rangs(&alt), rangs(&gam));
        let n = ra.len() as f64;
        let m = (n - 1.0) / 2.0;
        let cov: f64 = ra.iter().zip(&rg).map(|(a, b)| (a - m) * (b - m)).sum();
        let var: f64 = ra.iter().map(|a| (a - m).powi_p(2)).sum();
        let med = |v: &[f64]| {
            let mut s = v.to_vec();
            s.sort_by(|a, b| a.total_cmp(b));
            s[s.len() / 2]
        };
        let mut gs = gam.clone();
        gs.sort_by(|a, b| a.total_cmp(b));
        let qg = |p: f64| gs[((gs.len() - 1) as f64 * p) as usize];
        println!(
            "{seed},{},{:.3},{:.0},{:.1},{:.1},{:.1},{:.1}",
            alt.len(),
            cov / var,
            med(&alt),
            med(&gam),
            qg(0.1),
            qg(0.9),
            qg(0.9) / qg(0.1)
        );
    }
}

/// Mode `bruit` (REL-b) : l'écart type et la corrélation d'un bruit fractal 3D sur la sphère du globe, pour choisir
/// le champ des zones de rugosité. Arguments : longueur d'onde de la première octave (km), nombre d'octaves. Corrélation
/// entre deux points à 5,3, 10,7, 21, 43 et 85 km (les distances de la Terre, 1° à 16°, × R / R_Terre).
/// Avec `bloc_km` > 0 (PLT, contre-lecture), chaque valeur est la moyenne du bruit sur un bloc de `bloc_km` de côté
/// (5 × 5 points), comme les cellules de 1° de la Terre (≈ 5,3 km ramenés) auxquelles on le compare.
fn mode_bruit(wl_km: f64, octaves: usize, gain: f64, bloc_km: f64) {
    use cairn_core::scale::km_to_tiles;
    use cairn_worldgen::{Fbm, Point};
    let r = G.radius;
    let mut rng = cairn_core::Pcg32::new(12345, 7);
    let dists_km = [5.3, 10.7, 21.0, 43.0, 85.0, 170.0, 340.0, 680.0];
    let mut sums = vec![(0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0u64); dists_km.len()];
    let (mut s1, mut s2, mut n0) = (0.0, 0.0, 0u64);
    for seed in 0..8u64 {
        let amps: Vec<f64> = (0..octaves).map(|k| gain.powi_p(k as i32)).collect();
        let f = Fbm::with_spectrum(seed * 7919 + 3, 1.0 / km_to_tiles(wl_km), &amps, amps.iter().sum());
        let c = Point::globe_centre(seed);
        let at0 = |d: [f64; 3]| f.at(Point::Sphere([c[0] + d[0] * r, c[1] + d[1] * r, c[2] + d[2] * r]));
        for _ in 0..20_000 {
            // un point uniforme sur la sphère et une direction tangente
            let z = 2.0 * (rng.next_u32() as f64 / u32::MAX as f64) - 1.0;
            let phi = std::f64::consts::TAU * (rng.next_u32() as f64 / u32::MAX as f64);
            let s = (1.0 - z * z).sqrt();
            let p = [s * phi.cos_p(), s * phi.sin_p(), z];
            let a = std::f64::consts::TAU * (rng.next_u32() as f64 / u32::MAX as f64);
            let e = [-phi.sin_p(), phi.cos_p(), 0.0];
            let nn = [-z * phi.cos_p(), -z * phi.sin_p(), s];
            let t = [a.cos_p() * e[0] + a.sin_p() * nn[0], a.cos_p() * e[1] + a.sin_p() * nn[1], a.cos_p() * e[2] + a.sin_p() * nn[2]];
            // La moyenne sur un bloc centré en d (repère tangent e, nn du point de départ : les distances sont courtes).
            let at = |d: [f64; 3]| {
                if bloc_km <= 0.0 {
                    return at0(d);
                }
                let h = km_to_tiles(bloc_km) / r;
                let mut acc = 0.0;
                for i in 0..5 {
                    for j in 0..5 {
                        let (a1, a2) = ((i as f64 - 2.0) / 5.0 * h, (j as f64 - 2.0) / 5.0 * h);
                        acc += at0([d[0] + a1 * e[0] + a2 * nn[0], d[1] + a1 * e[1] + a2 * nn[1], d[2] + a1 * e[2] + a2 * nn[2]]);
                    }
                }
                acc / 25.0
            };
            let v0 = at(p);
            s1 += v0;
            s2 += v0 * v0;
            n0 += 1;
            for (i, &dk) in dists_km.iter().enumerate() {
                let th = km_to_tiles(dk) / r;
                let q = [p[0] * th.cos_p() + t[0] * th.sin_p(), p[1] * th.cos_p() + t[1] * th.sin_p(), p[2] * th.cos_p() + t[2] * th.sin_p()];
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
    println!("# bruit {wl_km} km, {octaves} octaves, gain {gain}, blocs de {bloc_km} km : moyenne {m:.4}, écart type {:.4}", (s2 / n0 as f64 - m * m).sqrt());
    for (i, w) in sums.iter().enumerate() {
        let n = w.5 as f64;
        let (ma, mb) = (w.0 / n, w.1 / n);
        let cov = w.2 / n - ma * mb;
        let corr = cov / ((w.3 / n - ma * ma).sqrt() * (w.4 / n - mb * mb).sqrt());
        println!("{} km : corrélation {corr:.3}", dists_km[i]);
    }
}

/// Mode `verif` (REL, contre-lecture) : sur une grille de 6 × 200 × 200 points de terre du globe, par seed :
/// - le champ des zones A (amplitude / masque) : moyenne de A², p50, p99 et aplatissement de ln A (V3) ;
/// - la pente à 900 m de la seule continentalité, dans les plaines (< 300 m) et partout (V1) ;
/// - la part de forêt par décile de A (V8).
fn mode_verif(seeds: &[u64]) {
    const ALT_M: f64 = 4_000.0;
    let m = 200i64;
    let k = G.n / m;
    let d = 225i64; // ± 450 m : base de 900 m
    println!("# verif, grille 6 x {m} x {m}");
    for &seed in seeds {
        let w = monde(seed);
        let (mut a2, mut n) = (0.0, 0u64);
        let mut lna = Vec::new();
        let (mut pc_plaine, mut pc_tout) = (Vec::new(), Vec::new());
        let mut par_a: Vec<(f64, bool)> = Vec::new();
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (u, v) = (i * k + k / 2, j * k + k / 2);
                    let x = f * G.pitch() + u;
                    let e = w.elevation(x, v);
                    if e <= 0.0 || u < d || v < d || u + d >= G.n || v + d >= G.n {
                        continue;
                    }
                    let (c, amp, _) = w.relief_parts(x, v).expect("globe");
                    let t = ((c / 0.4).clamp(0.0, 1.0)).powi_p(2) * (3.0 - 2.0 * (c / 0.4).clamp(0.0, 1.0));
                    let a = amp / (0.1 + 0.5 * t);
                    a2 += a * a;
                    n += 1;
                    lna.push(a.ln_p());
                    let cx = |x: i64, v: i64| w.relief_parts(x, v).expect("globe").0;
                    let gx = (cx(x + d, v) - cx(x - d, v)) * ALT_M / 900.0;
                    let gy = (cx(x, v + d) - cx(x, v - d)) * ALT_M / 900.0;
                    let s = (gx * gx + gy * gy).sqrt().atan2_p(1.0).to_degrees();
                    pc_tout.push(s);
                    if e * ALT_M < 300.0 {
                        pc_plaine.push(s);
                    }
                    let b = w.biome(x, v);
                    par_a.push((a, matches!(b, Biome::TemperateForest | Biome::TropicalForest | Biome::Taiga)));
                }
            }
        }
        let q = |v: &mut Vec<f64>, p: f64| {
            v.sort_by(|a, b| a.total_cmp(b));
            v[((v.len() - 1) as f64 * p) as usize]
        };
        let mu = lna.iter().sum::<f64>() / lna.len() as f64;
        let var = lna.iter().map(|x| (x - mu).powi_p(2)).sum::<f64>() / lna.len() as f64;
        let kurt = lna.iter().map(|x| (x - mu).powi_p(4)).sum::<f64>() / lna.len() as f64 / (var * var);
        println!(
            "{seed} : E[A²] {:.3} ; ln A : moyenne {mu:.3}, écart type {:.3}, p1 {:.2}, p50 {:.2}, p99 {:.2}, aplatissement {kurt:.2} (gaussien 3)",
            a2 / n as f64,
            var.sqrt(),
            q(&mut lna, 0.01),
            q(&mut lna, 0.5),
            q(&mut lna, 0.99)
        );
        println!(
            "{seed} : pente de la seule continentalité à 900 m : plaines médiane {:.2}° (p90 {:.2}°), toutes terres médiane {:.2}°",
            q(&mut pc_plaine, 0.5),
            q(&mut pc_plaine, 0.9),
            q(&mut pc_tout, 0.5)
        );
        par_a.sort_by(|a, b| a.0.total_cmp(&b.0));
        let dec: Vec<String> = (0..10)
            .map(|i| {
                let s = &par_a[i * par_a.len() / 10..(i + 1) * par_a.len() / 10];
                format!("{:.0}", 100.0 * s.iter().filter(|p| p.1).count() as f64 / s.len() as f64)
            })
            .collect();
        println!("{seed} : forêt % par décile de A (du plus lisse au plus rugueux) : {}", dec.join(" "));
    }
}

/// Mode `mers` (REL, cartes) : les eaux sous le niveau de la mer du globe en composantes 4-connexes (grille de
/// 6 × M × M) ; la plus grande est l'océan, les autres des « mers intérieures » (des creux du relief sous 0 m, classés
/// océan ou côte par `Biome::classify`). Argument `sigma` : l'écart type des zones de rugosité (0 : REL-a2).
fn mode_mers(seeds: &[u64], m: i64, sigma: Option<f64>) {
    let k = G.n / m;
    let idx = |f: i64, i: i64, j: i64| ((f * m + j) * m + i) as usize;
    println!("# mers intérieures, grille 6 x {m} x {m}, sigma {:?}", sigma);
    for &seed in seeds {
        let mut cfg = cairn_worldgen::WorldGenConfig::default();
        if let Some(s) = sigma {
            cfg.altitude.relief_zones = Some(cairn_worldgen::altitude::ReliefZones { sigma: s.abs(), ..cairn_worldgen::altitude::GLOBE_RELIEF_ZONES });
        }
        // sigma négatif : le témoin d'avant REL (10 octaves de gain 0,5, sans zones), au bit près.
        static TEMOIN: [f64; 10] = [1.0, 0.5, 0.25, 0.125, 0.0625, 0.03125, 0.015625, 0.0078125, 0.00390625, 0.001953125];
        if sigma.is_some_and(|s| s < 0.0 || (s == 0.0 && s.is_sign_negative())) {
            cfg.altitude.relief_amplitudes = Some(&TEMOIN);
        }
        let w = WorldGen::globe_with_config(WorldSeed(seed), G, cfg);
        let cells = (6 * m * m) as usize;
        let mut sea = vec![0u8; cells];
        let mut area = vec![0.0; cells];
        let mut land = 0.0;
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let t = (f * G.pitch() + i * k + k / 2, j * k + k / 2);
                    let s = idx(f, i, j);
                    area[s] = G.tile_area(t) * (k * k) as f64 / 1.0e6;
                    if w.elevation(t.0, t.1) <= 0.0 {
                        sea[s] = 1;
                    } else {
                        land += area[s];
                    }
                }
            }
        }
        let mut comps: Vec<f64> = patches(&sea, &area, m, k).remove(&1).unwrap_or_default().iter().map(|p| p.0).collect();
        comps.sort_by(|a, b| b.total_cmp(a));
        let inner: f64 = comps.iter().skip(1).sum();
        let big = comps.iter().skip(1).filter(|&&a| a >= 10.0).count();
        println!(
            "{seed} : terres {land:.0} km² ; mers intérieures {} (dont {big} de 10 km² ou plus), {inner:.0} km², {:.2} % des terres",
            comps.len().saturating_sub(1),
            100.0 * inner / land
        );
    }
}

/// Mode `plateaux` (REL-c, étape 1b) : sur les terres, la hauteur pleine du plateau P (quantiles, là où la rampe vaut
/// 1), la part des terres selon la rampe, la corrélation de P en fonction de la distance de grand cercle (paires tirées
/// au hasard) et la pente due à P dans la bande de rampe (base 900 m).
fn mode_plateaux(seeds: &[u64], m: i64) {
    let k_cell = G.n / m;
    let mut rng = cairn_core::Pcg32::new(77, 3);
    println!("# REL-c plateaux, grille 6 x {m} x {m}");
    for &seed in seeds {
        let w = monde(seed);
        let mut pts: Vec<([f64; 3], f64)> = Vec::new();
        let (mut pleins, mut rampe_pentes) = (Vec::new(), Vec::new());
        let (mut n_terre, mut n_plein) = (0u64, 0u64);
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let t = (f * G.pitch() + i * k_cell + k_cell / 2, j * k_cell + k_cell / 2);
                    let Some((pm, _d, mp)) = w.plateau_parts(t.0, t.1) else { continue };
                    n_terre += 1;
                    let (lat, lon) = G.lat_lon((t.0 as f64 + 0.5, t.1 as f64 + 0.5));
                    pts.push(([lat.cos_p() * lon.cos_p(), lat.cos_p() * lon.sin_p(), lat.sin_p()], pm));
                    if mp >= 1.0 {
                        n_plein += 1;
                        pleins.push(pm);
                    } else if mp > 0.0 && i * k_cell + k_cell / 2 + 450 < G.n && j * k_cell + k_cell / 2 + 450 < G.n {
                        let g = |x: i64, y: i64| w.plateau_parts(x, y).map(|(pm, _, mp)| pm * mp).unwrap_or(0.0);
                        let a = g(t.0, t.1);
                        let (b, c) = (g(t.0 + 450, t.1), g(t.0, t.1 + 450));
                        rampe_pentes.push((((b - a).powi_p(2) + (c - a).powi_p(2)).sqrt() / 900.0).atan2_p(1.0).to_degrees());
                    }
                }
            }
        }
        pleins.sort_by(|a, b| a.total_cmp(b));
        rampe_pentes.sort_by(|a, b| a.total_cmp(b));
        let q = |v: &Vec<f64>, x: f64| if v.is_empty() { f64::NAN } else { v[((v.len() - 1) as f64 * x) as usize] };
        println!(
            "{seed} : rampe pleine sur {:.1} % des terres ; P plein p1 / p10 / p50 / p90 / p99 = {:.0} / {:.0} / {:.0} / {:.0} / {:.0} m ; pente due à P dans la rampe : médiane {:.2}°, moyenne {:.2}°",
            100.0 * n_plein as f64 / n_terre as f64,
            q(&pleins, 0.01), q(&pleins, 0.1), q(&pleins, 0.5), q(&pleins, 0.9), q(&pleins, 0.99),
            q(&rampe_pentes, 0.5),
            rampe_pentes.iter().sum::<f64>() / rampe_pentes.len().max(1) as f64,
        );
        let bins = [10.0, 21.0, 43.0, 85.0, 170.0, 340.0, 680.0];
        let mut acc = vec![(Vec::new(), Vec::new()); bins.len()];
        let r_km = cairn_core::scale::tiles_to_km(G.radius);
        for _ in 0..400_000 {
            let a = &pts[(rng.next_u32() as usize) % pts.len()];
            let b = &pts[(rng.next_u32() as usize) % pts.len()];
            let dot = (a.0[0] * b.0[0] + a.0[1] * b.0[1] + a.0[2] * b.0[2]).clamp(-1.0, 1.0);
            let dk = r_km * dot.acos_p();
            for (i, &bk) in bins.iter().enumerate() {
                if (dk - bk).abs() <= 0.25 * bk {
                    acc[i].0.push(a.1);
                    acc[i].1.push(b.1);
                }
            }
        }
        let corr = |x: &Vec<f64>, y: &Vec<f64>| {
            let n = x.len() as f64;
            let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
            let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
            for (a, b) in x.iter().zip(y) {
                sxy += (a - mx) * (b - my);
                sxx += (a - mx).powi_p(2);
                syy += (b - my).powi_p(2);
            }
            sxy / (sxx * syy).sqrt()
        };
        let line: Vec<String> = bins.iter().zip(&acc).map(|(b, (x, y))| format!("{b} km : {:.2} ({})", corr(x, y), x.len())).collect();
        println!("{seed} : corrélation de P (paires) : {}", line.join(" ; "));
    }
}

/// Mode `niveau` (REL-c, sonde 2) : sur les terres (c > 0), la distribution du relief fin r_S (octaves 2 à 11) et du
/// relief large r_L (octaves 0 et 1), sommes divisées par la norme, et de l'amplitude du relief ; pour situer le niveau
/// de base (les vallées du relief fin ne descendent pas sous la mer).
fn mode_niveau(seeds: &[u64], m: i64) {
    let k_cell = G.n / m;
    let amps = cairn_worldgen::altitude::GLOBE_RELIEF_AMPLITUDES;
    let norm = cairn_worldgen::fbm::Fbm::default_norm(10);
    println!("# REL-c sonde 2, grille 6 x {m} x {m}, terres c > 0 ; quantiles");
    println!("seed,grandeur,q0.0001,q0.001,q0.01,q0.1,q0.5,q0.9,q0.99,q0.999");
    for &seed in seeds {
        let w = monde(seed);
        let (mut rs, mut rl, mut am, mut amrs, mut cs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let t = (f * G.pitch() + i * k_cell + k_cell / 2, j * k_cell + k_cell / 2);
                    let Some((c, amp, o)) = w.relief_parts(t.0, t.1) else { continue };
                    if c <= 0.0 {
                        continue;
                    }
                    let s: f64 = o.iter().zip(amps.iter()).skip(2).map(|(o, a)| o * a).sum::<f64>() / norm;
                    let l: f64 = o.iter().zip(amps.iter()).take(2).map(|(o, a)| o * a).sum::<f64>() / norm;
                    rs.push(s);
                    rl.push(l);
                    cs.push(c);
                    am.push(amp);
                    amrs.push(amp * s * 4000.0);
                }
            }
        }
        let part = |x: f64| cs.iter().filter(|&&c| c >= x).count() as f64 / cs.len() as f64;
        println!("# {seed} : part des terres où c ≥ 0,1 / 0,2 / 0,4 / 0,6 : {:.3} / {:.3} / {:.3} / {:.3}", part(0.1), part(0.2), part(0.4), part(0.6));
        for (nom, v) in [("r_S", &mut rs), ("r_L", &mut rl), ("amp", &mut am), ("amp_r_S_m", &mut amrs), ("c", &mut cs)] {
            v.sort_by(|a, b| a.total_cmp(b));
            let q = |x: f64| v[((v.len() - 1) as f64 * x) as usize];
            println!("{seed},{nom},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4}", q(0.0001), q(0.001), q(0.01), q(0.1), q(0.5), q(0.9), q(0.99), q(0.999));
        }
    }
}

/// Mode `verticale` (REL-c, sonde) : la continentalité ramenée d'un facteur k, le relief inchangé (e_k = e − (1 − k) c,
/// sans écrêtage) ; par k, la part de terres, le nombre de terres et de mers intérieures, l'hypsométrie (mètres).
fn mode_verticale(seeds: &[u64], m: i64, ks: &[f64]) {
    const ALT_M: f64 = 4_000.0;
    let k_cell = G.n / m;
    let idx = |f: i64, i: i64, j: i64| ((f * m + j) * m + i) as usize;
    println!("# REL-c sonde, grille 6 x {m} x {m} ; e_k = e - (1 - k) c");
    println!("seed,k,terres_pct_globe,terres_km2,terres_n,terres_10km2_n,plus_grande_terre_pct,mers_int_n,mers_int_pct_terres,alt_p10,alt_p50,alt_p90,alt_p99,prof_p50,prof_p90");
    for &seed in seeds {
        let w = monde(seed);
        let cells = (6 * m * m) as usize;
        let mut e1 = vec![0.0; cells];
        let mut c = vec![0.0; cells];
        let mut area = vec![0.0; cells];
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let t = (f * G.pitch() + i * k_cell + k_cell / 2, j * k_cell + k_cell / 2);
                    let s = idx(f, i, j);
                    area[s] = G.tile_area(t) * (k_cell * k_cell) as f64 / 1.0e6;
                    e1[s] = w.elevation(t.0, t.1);
                    c[s] = w.relief_parts(t.0, t.1).map(|p| p.0).unwrap_or(-1.0);
                }
            }
        }
        let total: f64 = area.iter().sum();
        for &k in ks {
            let e: Vec<f64> = e1.iter().zip(&c).map(|(e, c)| e - (1.0 - k) * c).collect();
            let sea: Vec<u8> = e.iter().map(|&x| if x <= 0.0 { 1 } else { 2 }).collect();
            let mut p = patches(&sea, &area, m, k_cell);
            let mut seas: Vec<f64> = p.remove(&1).unwrap_or_default().iter().map(|x| x.0).collect();
            let mut lands: Vec<f64> = p.remove(&2).unwrap_or_default().iter().map(|x| x.0).collect();
            seas.sort_by(|a, b| b.total_cmp(a));
            lands.sort_by(|a, b| b.total_cmp(a));
            let land: f64 = lands.iter().sum();
            let inner: f64 = seas.iter().skip(1).sum();
            let q = |v: &mut Vec<(f64, f64)>, x: f64| -> f64 {
                let tot: f64 = v.iter().map(|p| p.1).sum();
                let mut acc = 0.0;
                for &(h, a) in v.iter() {
                    acc += a;
                    if acc >= x * tot {
                        return h;
                    }
                }
                f64::NAN
            };
            let mut alt: Vec<(f64, f64)> = e.iter().zip(&area).filter(|p| *p.0 > 0.0).map(|(e, a)| (e * ALT_M, *a)).collect();
            let mut prof: Vec<(f64, f64)> = e.iter().zip(&area).filter(|p| *p.0 <= 0.0).map(|(e, a)| (-e * ALT_M, *a)).collect();
            alt.sort_by(|a, b| a.0.total_cmp(&b.0));
            prof.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!(
                "{seed},{k},{:.2},{land:.0},{},{},{:.1},{},{:.2},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0}",
                100.0 * land / total,
                lands.len(),
                lands.iter().filter(|&&a| a >= 10.0).count(),
                100.0 * lands.first().copied().unwrap_or(0.0) / land.max(1e-9),
                seas.len().saturating_sub(1),
                100.0 * inner / land.max(1e-9),
                q(&mut alt, 0.1), q(&mut alt, 0.5), q(&mut alt, 0.9), q(&mut alt, 0.99),
                q(&mut prof, 0.5), q(&mut prof, 0.9),
            );
        }
    }
}

/// Mode `composantes` (PLT, `docs/domaines/monde/chantiers/PLT.md`) : la pente à 900 m des terres décomposée en ses
/// termes [T_k, T_P, T_q, T_r] (`WorldGen::vertical_terms`), chacun seul et l'altitude privée de chacun, sur une grille de
/// 6 × 400 × 400 points (différences centrées, comme `pentes`) ; classes : plaines (< 300 m), plaines où m_P = 1,
/// toutes terres. Second compteur : la somme des termes contre `elevation`. Puis la distance vraie à la côte (la cellule
/// de mer la plus proche sur la grille 6 × 480 × 480, en grand cercle) contre d = c / |∇c|.
fn mode_composantes(seeds: &[u64]) {
    const ALT_M: f64 = 4_000.0;
    const BASE_M: f64 = 900.0;
    let m = 400i64;
    let k = G.n / m;
    let d = (BASE_M / 2.0 / 2.0).round() as i64;
    let noms = ["total_elev", "total_somme", "T_k", "T_P", "T_q", "T_r", "sans_T_k", "sans_T_P", "sans_T_q", "sans_T_r", "sans_T_P_T_q"];
    println!("# PLT composantes, pente à {BASE_M} m, grille 6 x {m} x {m} ; médianes en degrés");
    println!("seed,classe,points,{},moyenne_total,p90_total", noms.join(","));
    let r_km = cairn_core::scale::tiles_to_km(G.radius);
    let unit = |t: (i64, i64)| {
        let (lat, lon) = G.lat_lon((t.0 as f64 + 0.5, t.1 as f64 + 0.5));
        [lat.cos_p() * lon.cos_p(), lat.cos_p() * lon.sin_p(), lat.sin_p()]
    };
    for &seed in seeds {
        let w = monde(seed);
        let mut by: BTreeMap<&str, Vec<Vec<f64>>> = BTreeMap::new();
        let mut err_max = 0.0f64;
        let mut echant: Vec<((i64, i64), f64)> = Vec::new(); // (tuile, d estimée) pour la distance vraie
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (u, v) = (i * k + k / 2, j * k + k / 2);
                    let x = f * G.pitch() + u;
                    let e = w.elevation(x, v);
                    if e <= 0.0 || u < d || v < d || u + d >= G.n || v + d >= G.n {
                        continue;
                    }
                    // Hors du contour c = 0 (la frange côtière où e > 0), l'altitude n'est que le terme ramené T_k.
                    let (t0, mp) = w.vertical_terms(x, v).unwrap_or(([e, 0.0, 0.0, 0.0], 0.0));
                    if e < 1.0 {
                        err_max = err_max.max((t0.iter().sum::<f64>() - e).abs());
                    }
                    if (i + j) % 8 == 0 {
                        if let Some((_, dk, _)) = w.plateau_parts(x, v) {
                            echant.push(((x, v), dk));
                        }
                    }
                    let tt = |x: i64, y: i64| w.vertical_terms(x, y).map(|t| t.0).unwrap_or([w.elevation(x, y), 0.0, 0.0, 0.0]);
                    let (tx1, tx0, ty1, ty0) = (tt(x + d, v), tt(x - d, v), tt(x, v + d), tt(x, v - d));
                    let g = |a: [f64; 4], b: [f64; 4], w: [f64; 4]| -> f64 { (0..4).map(|q| w[q] * (a[q] - b[q])).sum::<f64>() * ALT_M / BASE_M };
                    let slope = |w: [f64; 4]| -> f64 { g(tx1, tx0, w).hypot_p(g(ty1, ty0, w)).atan2_p(1.0).to_degrees() };
                    let ex = (w.elevation(x + d, v) - w.elevation(x - d, v)) * ALT_M / BASE_M;
                    let ey = (w.elevation(x, v + d) - w.elevation(x, v - d)) * ALT_M / BASE_M;
                    let row = vec![
                        ex.hypot_p(ey).atan2_p(1.0).to_degrees(),
                        slope([1.0; 4]),
                        slope([1.0, 0.0, 0.0, 0.0]),
                        slope([0.0, 1.0, 0.0, 0.0]),
                        slope([0.0, 0.0, 1.0, 0.0]),
                        slope([0.0, 0.0, 0.0, 1.0]),
                        slope([0.0, 1.0, 1.0, 1.0]),
                        slope([1.0, 0.0, 1.0, 1.0]),
                        slope([1.0, 1.0, 0.0, 1.0]),
                        slope([1.0, 1.0, 1.0, 0.0]),
                        slope([1.0, 0.0, 0.0, 1.0]),
                    ];
                    if e * ALT_M < 300.0 {
                        by.entry("a_plaine<300m").or_default().push(row.clone());
                        if mp >= 1.0 {
                            by.entry("b_plaine_mP=1").or_default().push(row.clone());
                        } else {
                            by.entry("c_plaine_rampe").or_default().push(row.clone());
                        }
                    }
                    by.entry("toutes").or_default().push(row);
                }
            }
        }
        println!("# {seed} : écart max somme des termes - elevation (hors écrêtage) {err_max:.2e}");
        for (c, rows) in &by {
            let med: Vec<String> = (0..noms.len())
                .map(|q| {
                    let mut v: Vec<f64> = rows.iter().map(|r| r[q]).collect();
                    v.sort_by(|a, b| a.total_cmp(b));
                    format!("{:.2}", v[(v.len() - 1) / 2])
                })
                .collect();
            let mut t: Vec<f64> = rows.iter().map(|r| r[0]).collect();
            t.sort_by(|a, b| a.total_cmp(b));
            let moy = t.iter().sum::<f64>() / t.len() as f64;
            println!("{seed},{c},{},{},{moy:.2},{:.2}", rows.len(), med.join(","), t[(t.len() - 1) * 9 / 10]);
        }
        // La distance vraie à la côte : cellules de mer (e <= 0) voisines d'une terre sur la grille 6 x 480 x 480.
        let mc = 480i64;
        let kc = G.n / mc;
        let mut mer = vec![false; (6 * mc * mc) as usize];
        let id = |f: i64, i: i64, j: i64| ((f * mc + j) * mc + i) as usize;
        for f in 0..6 {
            for j in 0..mc {
                for i in 0..mc {
                    mer[id(f, i, j)] = w.elevation(f * G.pitch() + i * kc + kc / 2, j * kc + kc / 2) <= 0.0;
                }
            }
        }
        let b = 10.0 / r_km; // seau de 10 km
        let key = |p: [f64; 3]| ((p[0] / b).floor() as i64, (p[1] / b).floor() as i64, (p[2] / b).floor() as i64);
        let mut seaux: std::collections::HashMap<(i64, i64, i64), Vec<[f64; 3]>> = std::collections::HashMap::new();
        for f in 0..6 {
            for j in 0..mc {
                for i in 0..mc {
                    if !mer[id(f, i, j)] {
                        continue;
                    }
                    let cote = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(di, dj)| {
                        let (i2, j2) = (i + di, j + dj);
                        (0..mc).contains(&i2) && (0..mc).contains(&j2) && !mer[id(f, i2, j2)]
                    });
                    if cote {
                        let p = unit((f * G.pitch() + i * kc + kc / 2, j * kc + kc / 2));
                        seaux.entry(key(p)).or_default().push(p);
                    }
                }
            }
        }
        let bins = [(0.0, 2.0), (2.0, 6.0), (6.0, 12.0), (12.0, 25.0), (25.0, 1e9)];
        let mut par: Vec<Vec<f64>> = vec![Vec::new(); bins.len()];
        let mut tous = Vec::new();
        let mut dvraie_tous: Vec<(f64, f64)> = Vec::new();
        for &(t, dk) in &echant {
            let p = unit(t);
            let kp = key(p);
            let mut best = f64::INFINITY;
            for rr in 0..8i64 {
                for a in -rr..=rr {
                    for bb in -rr..=rr {
                        for c in -rr..=rr {
                            if a.abs().max(bb.abs()).max(c.abs()) != rr {
                                continue;
                            }
                            if let Some(v) = seaux.get(&(kp.0 + a, kp.1 + bb, kp.2 + c)) {
                                for q in v {
                                    let dot = (p[0] * q[0] + p[1] * q[1] + p[2] * q[2]).clamp(-1.0, 1.0);
                                    best = best.min(r_km * dot.acos_p());
                                }
                            }
                        }
                    }
                }
                if best <= rr as f64 * 10.0 {
                    break;
                }
            }
            if !best.is_finite() {
                continue;
            }
            dvraie_tous.push((best, dk));
            let ratio = best / dk.max(1e-6);
            tous.push(ratio);
            if let Some(ib) = bins.iter().position(|&(lo, hi)| dk >= lo && dk < hi) {
                par[ib].push(ratio);
            }
        }
        let q = |v: &mut Vec<f64>, x: f64| {
            v.sort_by(|a, b| a.total_cmp(b));
            if v.is_empty() { f64::NAN } else { v[((v.len() - 1) as f64 * x) as usize] }
        };
        let mut l = vec![format!("tous ({}) : {:.2} / {:.2} / {:.2}", tous.len(), q(&mut tous.clone(), 0.1), q(&mut tous.clone(), 0.5), q(&mut tous.clone(), 0.9))];
        for (ib, v) in par.iter_mut().enumerate() {
            l.push(format!("d {}-{} km ({}) : {:.2} / {:.2} / {:.2}", bins[ib].0, bins[ib].1.min(999.0), v.len(), q(&mut v.clone(), 0.1), q(&mut v.clone(), 0.5), q(&mut v.clone(), 0.9)));
        }
        println!("# {seed} distance vraie / d (p10 / p50 / p90), par d estimée : {}", l.join(" ; "));
        let rampe_vraie = dvraie_tous.iter().filter(|p| p.0 < 12.0).count() as f64 / dvraie_tous.len().max(1) as f64;
        let rampe_d = dvraie_tous.iter().filter(|p| p.1 < 12.0).count() as f64 / dvraie_tous.len().max(1) as f64;
        println!("# {seed} terres à moins de 12 km de la côte : vraie {:.1} %, estimée {:.1} %", 100.0 * rampe_vraie, 100.0 * rampe_d);
    }
}

/// Mode `exposition` (J2-b2) : des fenêtres d'altitude de 512 × 512 points espacés de 45 tuiles (90 m), centrées sur
/// des points de terre tirés au hasard (|lat| ≤ 60°, la fenêtre dans une face, au moins 10 % de terre), écrites en
/// `f32` petit-boutiste (mètres, lignes = v, colonnes = u) dans `<dossier>/<seed>_<k>.f32`, avec un index
/// (`index.csv` : latitude, direction du nord en coordonnées de grille (u, v), pas vrais en mètres sur u et v). Les
/// taches d'exposition se comptent dans `scripts/j2b2/exposition.py`, le même code que pour la Terre.
fn mode_exposition(seeds: &[u64], par_seed: usize, dossier: &str) {
    const ALT_M: f64 = 4_000.0;
    const W: i64 = 512;
    const PAS: i64 = 45; // 90 m
    std::fs::create_dir_all(dossier).expect("dossier");
    let mut index = String::from("seed,k,fichier,lat_deg,nord_u,nord_v,pas_u_m,pas_v_m,terre_pct\n");
    let demi = W / 2 * PAS;
    for &seed in seeds {
        let w = monde(seed);
        // Tirage déterministe (splitmix64), propre au banc.
        let mut etat = seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut tirer = || {
            etat = etat.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = etat;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let (mut faites, mut essais) = (0usize, 0u64);
        while faites < par_seed && essais < 100_000 {
            essais += 1;
            let f = (tirer() % 6) as i64;
            let u0 = demi + PAS + (tirer() % (G.n - 2 * demi - 2 * PAS) as u64) as i64;
            let v0 = demi + PAS + (tirer() % (G.n - 2 * demi - 2 * PAS) as u64) as i64;
            let x0 = f * G.pitch() + u0;
            if w.elevation(x0, v0) <= 0.0 {
                continue;
            }
            let lat = |x: i64, v: i64| G.lat_lon((x as f64, v as f64)).0;
            let lat0 = lat(x0, v0).to_degrees();
            if lat0.abs() > 60.0 {
                continue;
            }
            let mut z = vec![0f32; (W * W) as usize];
            let mut terre = 0usize;
            for j in 0..W {
                for i in 0..W {
                    let e = w.elevation(x0 - demi + i * PAS, v0 - demi + j * PAS);
                    z[(j * W + i) as usize] = (e * ALT_M) as f32;
                    terre += (e > 0.0) as usize;
                }
            }
            let pct = 100.0 * terre as f64 / (W * W) as f64;
            if pct < 10.0 {
                continue;
            }
            // Le nord en coordonnées de grille : le gradient de la latitude, par différences centrées d'un pas.
            let pu = G.distance((x0 as f64 - PAS as f64, v0 as f64), (x0 as f64 + PAS as f64, v0 as f64)) / (2 * PAS) as f64;
            let pv = G.distance((x0 as f64, (v0 - PAS) as f64), (x0 as f64, (v0 + PAS) as f64)) / (2 * PAS) as f64;
            let du = (lat(x0 + PAS, v0) - lat(x0 - PAS, v0)) / (2.0 * PAS as f64 * pu);
            let dv = (lat(x0, v0 + PAS) - lat(x0, v0 - PAS)) / (2.0 * PAS as f64 * pv);
            let nn = (du * du + dv * dv).sqrt();
            let nom = format!("{seed}_{faites}.f32");
            let octets: Vec<u8> = z.iter().flat_map(|x| x.to_le_bytes()).collect();
            std::fs::write(format!("{dossier}/{nom}"), octets).expect("écriture");
            index.push_str(&format!(
                "{seed},{faites},{nom},{lat0:.3},{:.6},{:.6},{:.3},{:.3},{pct:.1}\n",
                du / nn,
                dv / nn,
                pu * PAS as f64 * 2.0,
                pv * PAS as f64 * 2.0
            ));
            faites += 1;
            eprintln!("# {seed} : fenêtre {faites}/{par_seed} ({essais} tirages)");
        }
    }
    std::fs::write(format!("{dossier}/index.csv"), index).expect("index");
}

/// Mode `ligne` (J2-b2) : la longueur L = 1 / |∇ ln p| de l'indice de pluie p sur la ligne de la forêt (p franchit 0,62
/// en climat tempéré, 4-19 °C ; 0,55 en climat chaud, ≥ 19 °C ; `Biome::classify`), sur une grille de 6 × M × M
/// cellules. Une cellule est sur la ligne si p et l'un de ses quatre voisins sont de part et d'autre du seuil, les deux
/// en terre et dans la même classe de température. Gradient par différences centrées sur les deux axes de la face, pas
/// vrais (`Globe::distance`). Un mécanisme qui déplace ln p de ±δ donne une transition large de ≈ 2δ × L.
fn mode_ligne(seeds: &[u64], m: i64) {
    let k = G.n / m;
    println!("# ligne de la forêt, grille 6 x {m} x {m} (cellule {:.2} km au centre d'une face)", k as f64 * 0.002);
    println!("seed,climat,cellules,L_p10_km,L_p50_km,L_p90_km");
    for &seed in seeds {
        let w = monde(seed);
        let cells = (6 * m * m) as usize;
        let idx = |f: i64, i: i64, j: i64| ((f * m + j) * m + i) as usize;
        let (mut p, mut zone) = (vec![f64::NAN; cells], vec![0u8; cells]);
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (x, v) = (f * G.pitch() + i * k + k / 2, j * k + k / 2);
                    let e = w.elevation(x, v);
                    if e <= 0.0 {
                        continue;
                    }
                    let t = w.mean_temperature(x, v, e);
                    let s = idx(f, i, j);
                    p[s] = w.precipitation(x, v);
                    zone[s] = if (4.0..19.0).contains(&t) { 1 } else if t >= 19.0 { 2 } else { 0 };
                }
            }
        }
        let mut l: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
        for f in 0..6 {
            for j in 1..m - 1 {
                for i in 1..m - 1 {
                    let s = idx(f, i, j);
                    let z = zone[s];
                    if z == 0 || p[s].is_nan() {
                        continue;
                    }
                    let seuil = if z == 1 { 0.62 } else { 0.55 };
                    let voisins = [idx(f, i + 1, j), idx(f, i - 1, j), idx(f, i, j + 1), idx(f, i, j - 1)];
                    if voisins.iter().any(|&q| p[q].is_nan() || zone[q] != z) {
                        continue;
                    }
                    if !voisins.iter().any(|&q| (p[q] >= seuil) != (p[s] >= seuil)) {
                        continue;
                    }
                    let c = |i: i64, j: i64| ((f * G.pitch() + i * k + k / 2) as f64, (j * k + k / 2) as f64);
                    let du = G.distance(c(i - 1, j), c(i + 1, j)) * 0.002; // km
                    let dv = G.distance(c(i, j - 1), c(i, j + 1)) * 0.002;
                    let gu = (p[voisins[0]].ln_p() - p[voisins[1]].ln_p()) / du;
                    let gv = (p[voisins[2]].ln_p() - p[voisins[3]].ln_p()) / dv;
                    l[z as usize - 1].push(1.0 / (gu * gu + gv * gv).sqrt());
                }
            }
        }
        for (z, mut v) in l.into_iter().enumerate() {
            if v.is_empty() {
                continue;
            }
            v.sort_by(|a, b| a.total_cmp(b));
            let q = |x: f64| v[((v.len() - 1) as f64 * x) as usize];
            println!("{seed},{},{},{:.1},{:.1},{:.1}", ["tempere_0.62", "chaud_0.55"][z], v.len(), q(0.1), q(0.5), q(0.9));
        }
    }
}

/// Mode `sommets` (2026-12-22, l'écrêtage à 4 000 m) : les quantiles de l'altitude des terres (m), la plus haute, la
/// part des terres au-dessus de 3 000 et de 4 000 m, la part pile à 4 000 m (écrêtée), sur une grille 6 × m × m ; puis les
/// biomes des terres au-dessus de 3 000 m.
fn mode_sommets(seeds: &[u64], m: i64) {
    const ALT_M: f64 = 4_000.0;
    let k = G.n / m;
    println!("seed,points_terre,p50_m,p90_m,p99_m,p999_m,max_m,sup_3000_pct,sup_4000_pct,pile_4000_pct,biomes_sup_3000");
    for &seed in seeds {
        let w = monde(seed);
        let mut alt: Vec<f64> = Vec::new();
        let mut high: BTreeMap<String, u64> = BTreeMap::new();
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (x, y) = (f * G.pitch() + i * k + k / 2, j * k + k / 2);
                    let e = w.elevation(x, y);
                    if e > 0.0 {
                        alt.push(e * ALT_M);
                        if e * ALT_M > 3_000.0 {
                            *high.entry(format!("{:?}", w.biome(x, y))).or_default() += 1;
                        }
                    }
                }
            }
        }
        let n = alt.len();
        let pile = alt.iter().filter(|&&a| a == ALT_M).count();
        let (s3, s4) = (alt.iter().filter(|&&a| a > 3_000.0).count(), alt.iter().filter(|&&a| a > ALT_M).count());
        alt.sort_by(|a, b| a.total_cmp(b));
        let q = |p: f64| alt[((n - 1) as f64 * p) as usize];
        let pct = |c: usize| 100.0 * c as f64 / n.max(1) as f64;
        let biomes: Vec<String> = high.iter().map(|(b, c)| format!("{b} {c}")).collect();
        println!(
            "{seed},{n},{:.0},{:.0},{:.0},{:.0},{:.0},{:.3},{:.3},{:.3},{}",
            q(0.5), q(0.9), q(0.99), q(0.999), alt[n - 1], pct(s3), pct(s4), pct(pile), biomes.join(" ; ")
        );
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    if std::env::args().nth(1).as_deref() == Some("sommets") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 1845444836]);
        let m: i64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(400);
        return mode_sommets(&seeds, m);
    }
    if std::env::args().nth(1).as_deref() == Some("ligne") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        let m: i64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(480);
        return mode_ligne(&seeds, m);
    }
    if std::env::args().nth(1).as_deref() == Some("exposition") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        let par_seed: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(40);
        let dossier = args.next().unwrap_or_else(|| "out/j2b2/expo".to_string());
        return mode_exposition(&seeds, par_seed, &dossier);
    }
    if std::env::args().nth(1).as_deref() == Some("composantes") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        return mode_composantes(&seeds);
    }
    if std::env::args().nth(1).as_deref() == Some("plateaux") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        return mode_plateaux(&seeds, 240);
    }
    if std::env::args().nth(1).as_deref() == Some("niveau") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        return mode_niveau(&seeds, 240);
    }
    if std::env::args().nth(1).as_deref() == Some("verticale") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        let ks: Vec<f64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![1.0, 0.3, 0.1, 0.048]);
        return mode_verticale(&seeds, 480, &ks);
    }
    if std::env::args().nth(1).as_deref() == Some("mers") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        let sigma: Option<f64> = args.next().and_then(|s| s.parse().ok());
        return mode_mers(&seeds, 480, sigma);
    }
    if std::env::args().nth(1).as_deref() == Some("verif") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        return mode_verif(&seeds);
    }
    if std::env::args().nth(1).as_deref() == Some("bruit") {
        args.next();
        let wl: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60.0);
        let oc: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(3);
        let gain: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0.5);
        let bloc: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
        return mode_bruit(wl, oc, gain, bloc);
    }
    if std::env::args().nth(1).as_deref() == Some("rang") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        return mode_rang(&seeds);
    }
    if std::env::args().nth(1).as_deref() == Some("spectre") {
        args.next();
        let seeds: Vec<u64> = args.next().map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 2024]);
        return mode_spectre(&seeds);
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
        let w = monde(seed);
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
