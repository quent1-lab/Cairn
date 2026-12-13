//! J2-b1, contre-lecture (point 2) — quelle statistique pour le test des coutures du globe
//! (`docs/domaines/monde/chantiers/J2-b1.md`, « Débat »).
//!
//! Pour chaque arête du cube (12) et les coins, sur 4 seeds, altitude et humidité : les écarts entre tuiles voisines
//! de part et d'autre de la couture et vers l'intérieur, en N paires réparties le long de l'arête (N = 40, 80, 400).
//! Pour chaque statistique (médiane, 75ᵉ, 90ᵉ centile), le pire rapport coutures / intérieur sur les arêtes saines,
//! et le plus faible rapport quand un défaut partiel est injecté (écart de couture × 10 sur 30 % des paires, une sur
//! trois en partant de la première, ou toutes celles d'un tiers de l'arête).
//!
//! `cargo run --release -p cairn-worldgen --example coutures_stats`

use cairn_core::WorldSeed;
use cairn_core::globe::Globe;
use cairn_worldgen::WorldGen;

const G: Globe = Globe::CAIRN;
type Paire = ((i64, i64), (i64, i64));

fn tuile(f: i64, u: i64, v: i64) -> (i64, i64) {
    (f * G.pitch() + u, v)
}

/// Les arêtes (chacune vue de la face de plus petit numéro) : nom, paires de couture, paires d'intérieur.
fn aretes(npts: i64) -> Vec<(String, Vec<Paire>, Vec<Paire>)> {
    let n = G.n;
    let face = |t: (i64, i64)| t.0.div_euclid(G.pitch());
    let mut groupes = Vec::new();
    for f in 0..6 {
        for (nom, du, dv) in [("u = n", 1, 0), ("u = 0", -1, 0), ("v = 0", 0, -1), ("v = n", 0, 1)] {
            let (mut couture, mut interieur) = (Vec::new(), Vec::new());
            for q in 1..=npts {
                let k = q * n / (npts + 1);
                let (u, v) = match (du, dv) {
                    (1, 0) => (n - 1, k),
                    (-1, 0) => (0, k),
                    (0, -1) => (k, 0),
                    _ => (k, n - 1),
                };
                let t = tuile(f, u, v);
                let dehors = G.neighbor(t, du, dv).expect("voisin d'arête");
                couture.push((t, dehors));
                interieur.push((t, tuile(f, u - du, v - dv)));
            }
            if face(couture[0].1) > f {
                groupes.push((format!("face {f}, arête {nom}"), couture, interieur));
            }
        }
    }
    groupes
}

fn quantile(v: &[f64], q: f64) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f64 * q) as usize]
}

fn main() {
    let seeds = [42u64, 7, 1337, 2024];
    let stats = [("médiane", 0.5), ("75e", 0.75), ("90e", 0.9)];
    for npts in [40i64, 80, 400] {
        let groupes = aretes(npts);
        // (pire sain, plus faible injecté (une sur trois), plus faible injecté (un tiers d'arête)) par statistique.
        let mut res = [[0.0f64, f64::INFINITY, f64::INFINITY]; 3];
        let mut pire_ou = vec![String::new(); 3];
        for &seed in &seeds {
            let w = WorldGen::globe(WorldSeed(seed), G);
            for champ in ["altitude", "humidité"] {
                let val = |t: (i64, i64)| if champ == "altitude" { w.elevation(t.0, t.1) } else { w.humidity(t.0, t.1) };
                for (nom, couture, interieur) in &groupes {
                    let ec = |p: &[Paire]| p.iter().map(|&(a, b)| (val(a) - val(b)).abs()).collect::<Vec<f64>>();
                    let (c, i) = (ec(couture), ec(interieur));
                    let un_sur_trois: Vec<f64> = c.iter().enumerate().map(|(k, &x)| if k % 3 == 0 { x * 10.0 } else { x }).collect();
                    let tiers: Vec<f64> = c.iter().enumerate().map(|(k, &x)| if (k as i64) < npts * 3 / 10 { x * 10.0 } else { x }).collect();
                    for (s, &(_, q)) in stats.iter().enumerate() {
                        let qi = quantile(&i, q);
                        if qi <= 0.0 {
                            continue;
                        }
                        let r = quantile(&c, q) / qi;
                        if r > res[s][0] {
                            res[s][0] = r;
                            pire_ou[s] = format!("seed {seed}, {champ}, {nom}");
                        }
                        res[s][1] = res[s][1].min(quantile(&un_sur_trois, q) / qi);
                        res[s][2] = res[s][2].min(quantile(&tiers, q) / qi);
                    }
                }
            }
        }
        for (s, &(nom, _)) in stats.iter().enumerate() {
            println!(
                "{npts} paires, {nom} : pire arête saine {:.2} ({}) ; défaut 1 sur 3 : plus faible {:.2} ; défaut sur un tiers : plus faible {:.2}",
                res[s][0], pire_ou[s], res[s][1], res[s][2]
            );
        }
    }
    // Le coin de la seed 7 (médiane intérieure nulle en J2-b1) : les écarts d'humidité de chaque paire.
    let w = WorldGen::globe(WorldSeed(7), G);
    let n = G.n;
    let face = |t: (i64, i64)| t.0.div_euclid(G.pitch());
    let (mut c, mut i) = (Vec::new(), Vec::new());
    for f in 0..6 {
        for (u, v) in [(0, 0), (n - 1, 0), (0, n - 1), (n - 1, n - 1)] {
            let t = tuile(f, u, v);
            for du in -1..=1 {
                for dv in -1..=1 {
                    if (du, dv) == (0, 0) {
                        continue;
                    }
                    if let Some(o) = G.neighbor(t, du, dv) {
                        let e = (w.humidity(t.0, t.1) - w.humidity(o.0, o.1)).abs();
                        if face(o) == f { i.push(e) } else { c.push(e) }
                    }
                }
            }
        }
    }
    let nuls = |v: &[f64]| v.iter().filter(|&&x| x == 0.0).count();
    println!(
        "seed 7, coins, humidité : coutures {} paires ({} nulles), médiane {:.2e}, max {:.2e} ; intérieur {} paires ({} nulles), médiane {:.2e}, max {:.2e}",
        c.len(), nuls(&c), quantile(&c, 0.5), quantile(&c, 1.0), i.len(), nuls(&i), quantile(&i, 0.5), quantile(&i, 1.0)
    );
}
