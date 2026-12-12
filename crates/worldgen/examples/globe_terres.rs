//! J2-a2 — la part de terres et la distribution des altitudes, plan contre globe
//! (`docs/domaines/monde/chantiers/J2-a2.md`, « Prédictions » P1 à P3).
//!
//! Par seed : le plan sur un carré de 12 000 km au pas de 20 km (part de terres, écart type et déciles de l'altitude) ;
//! ses fenêtres carrées de l'aire du globe (1 083 km de côté), et la part d'entre elles hors de [10 %, 60 %] de
//! terres ; le globe (`Globe::CAIRN`) échantillonné uniformément en aire (points de Fibonacci sur la sphère).
//!
//! `cargo run --release -p cairn-worldgen --example globe_terres -- [seeds] [points sur le globe]`

use cairn_core::globe::Globe;
use cairn_core::scale::km_to_tiles;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::{Fbm, WorldGen};

const COTE_KM: f64 = 12_000.0;
const PAS_KM: f64 = 20.0;

fn resume(v: &mut [f64]) -> (f64, f64, [f64; 9]) {
    let n = v.len() as f64;
    let terres = v.iter().filter(|&&e| e > 0.0).count() as f64 / n;
    let m = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|e| (e - m) * (e - m)).sum::<f64>() / n).sqrt();
    v.sort_by(|a, b| a.total_cmp(b));
    let mut d = [0.0; 9];
    for (k, q) in d.iter_mut().enumerate() {
        *q = v[((v.len() - 1) as f64 * (k + 1) as f64 / 10.0) as usize];
    }
    (terres, sd, d)
}

fn deciles(d: &[f64; 9]) -> String {
    d.iter().map(|q| format!("{q:+.3}")).collect::<Vec<_>>().join(" ")
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds: Vec<u64> = args
        .next()
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![42, 7, 1337, 2024]);
    let points: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(200_000);
    let g = Globe::CAIRN;
    let aire_globe_km2 = 4.0 * std::f64::consts::PI * 305.6 * 305.6;
    let fenetre_km = aire_globe_km2.sqrt();
    let n = (COTE_KM / PAS_KM) as i64;
    let pas = km_to_tiles(PAS_KM) as i64;
    let par_fenetre = (fenetre_km / PAS_KM).round() as i64;
    println!(
        "régime : plan {COTE_KM} km au pas de {PAS_KM} km ({} points), fenêtres de {fenetre_km:.0} km ({par_fenetre} × {par_fenetre} points) ; globe rayon 305,6 km, {points} points uniformes en aire",
        n * n
    );
    // La distribution du bruit lui-même, sans échelle : le champ des continents (3 octaves) en des points éloignés de
    // plusieurs longueurs d'onde, en 2D et en 3D.
    {
        let f = Fbm::new(1, 3, 1.0 / km_to_tiles(3000.0));
        let l = km_to_tiles(3000.0);
        let (mut v2, mut v3) = (Vec::new(), Vec::new());
        for k in 0..100_000u64 {
            let h = |s: u64| (cairn_core::splitmix64(k * 7 + s) >> 11) as f64 / (1u64 << 53) as f64 * 1000.0 * l;
            v2.push(f.get(h(1), h(2)));
            v3.push(f.get3([h(3), h(4), h(5)]));
        }
        let sd = |v: &[f64]| {
            let m = v.iter().sum::<f64>() / v.len() as f64;
            (v.iter().map(|e| (e - m) * (e - m)).sum::<f64>() / v.len() as f64).sqrt()
        };
        let part = |v: &[f64]| v.iter().filter(|&&c| c > 0.1).count() as f64 / v.len() as f64 * 100.0;
        println!(
            "bruit des continents seul : écart type 2D {:.3}, 3D {:.3} ; part au-dessus du niveau de la mer (0,1) : 2D {:.1} %, 3D {:.1} %",
            sd(&v2), sd(&v3), part(&v2), part(&v3)
        );
    }
    for seed in seeds {
        // Le plan.
        let w = WorldGen::new(WorldSeed(seed));
        let grille: Vec<f64> = (0..n * n).map(|i| w.elevation((i % n - n / 2) * pas, (i / n - n / 2) * pas)).collect();
        let (mut fen, mut hors) = (0, 0);
        let mut parts = Vec::new();
        for fy in 0..n / par_fenetre {
            for fx in 0..n / par_fenetre {
                let mut t = 0;
                for j in 0..par_fenetre {
                    for i in 0..par_fenetre {
                        if grille[((fy * par_fenetre + j) * n + fx * par_fenetre + i) as usize] > 0.0 {
                            t += 1;
                        }
                    }
                }
                let p = t as f64 / (par_fenetre * par_fenetre) as f64;
                parts.push(p);
                fen += 1;
                if !(0.10..=0.60).contains(&p) {
                    hors += 1;
                }
            }
        }
        let (tp, sdp, dp) = resume(&mut grille.clone());
        // Le globe : points de Fibonacci, uniformes en aire.
        let wg = WorldGen::globe(WorldSeed(seed), g);
        let or = std::f64::consts::PI * (3.0 - 5f64.sqrt());
        let mut sphere: Vec<f64> = (0..points)
            .map(|k| {
                let z = 1.0 - 2.0 * (k as f64 + 0.5) / points as f64;
                let r = (1.0 - z * z).sqrt();
                let (s, c) = (or * k as f64).sin_cos_p();
                let t = g.tile_of(g.from_sphere([r * c, r * s, z]));
                wg.elevation(t.0, t.1)
            })
            .collect();
        let (tg, sdg, dg) = resume(&mut sphere);
        println!("seed {seed}");
        println!("  plan   : terres {:5.1} %, écart type {sdp:.3}, déciles {}", tp * 100.0, deciles(&dp));
        println!("  globe  : terres {:5.1} %, écart type {sdg:.3}, déciles {}", tg * 100.0, deciles(&dg));
        println!(
            "  rapport des écarts types globe / plan {:.2} ; fenêtres du plan hors de [10 %, 60 %] : {hors}/{fen} ({:.0} %)",
            sdg / sdp,
            100.0 * hors as f64 / fen as f64
        );
    }
}
