//! PLU — la saison des pluies du globe (`docs/domaines/monde/chantiers/PLU.md`), la lecture de `scripts/plu/terre.py`.
//!
//! La pluie p ([`HumidityGrid::precipitation_at`]) des moments de l'année de HUM-2b (c = + 0,87, 0, − 0,87, c = 1 l'été
//! du Nord), sur les terres (|lat| < 70°, mailles de 0,75°) ; p(c) = p0 + b c + d c², l'interpolation par les 3 moments,
//! donne les 12 mois (c = cos 2π(m + ½) / 12, p bornée à 0). Par maille : r1 et r2 (amplitudes relatives des
//! harmoniques annuelle et semi-annuelle), SI (Walsh et Lawler 1981), le nombre de mois sous la moitié de la moyenne,
//! et si le maximum tombe dans le semestre froid local. Sur la sortie standard (CSV), par seed, hémisphère et bande de
//! 5° : médianes pondérées par l'aire, quartiles de SI, part à 3 mois secs ou plus, part à pluie d'hiver ; puis r1 et
//! la part à maximum d'hiver de l'humidité h seule, et la part des terres où p(c) passe sous 0 un mois au moins.
//! `out/plu/r1_<seed>.png` : r1 sur la projection équirectangulaire (0 en violet, 1,4 en rouge ; la mer sombre).
//! Puis, par seed (ligne `biomes`) : les parts des terres (|lat| < 70°, pondérées par l'aire) en désert et en forêt,
//! le biome lu sur la pluie annuelle (la moyenne des 3 moments, celle de la grille en service à l'arrondi près), et
//! les mêmes parts sur 15-35° de |latitude|.
//! Variantes : `HUM_SUB` (ω_pic, hPa/j ; SUB-2), `HUM_ASC` (la pente de l'ascendance, par hPa/j ; PLU-b) ; le suffixe
//! `PLU_SUFFIXE` s'ajoute au nom des images.
//!
//! `cargo run --release -p cairn-worldgen --example globe_pluie -- [seeds a,b,c]`

use cairn_core::globe::Globe;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::{Biome, WorldGen, WorldGenConfig};
use image::{Rgb, RgbImage};
use rayon::prelude::*;
use std::f64::consts::PI;
use std::time::Instant;

#[path = "commun/palette.rs"]
#[allow(dead_code)]
mod palette;
use palette::{THERMAL_STOPS, darken_if, gradient};

const G: Globe = Globe::CAIRN;
const PAS_DEG: f64 = 0.75;

struct Maille {
    lat_deg: f64,
    desert: bool,
    foret: bool,
    p0: f64,
    r1: f64,
    r2: f64,
    si: f64,
    secs: usize,
    hiver: bool,
    /// La même lecture sur l'humidité h seule (contre-lecture de PLU, point 2) : r1 et pluie d'hiver.
    r1_h: f64,
    hiver_h: bool,
    /// Un mois au moins où le polynôme des moments passe sous 0 (borné ; contre-lecture, point 6).
    borne: bool,
}

fn wq(v: &mut [(f64, f64)], q: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total: f64 = v.iter().map(|x| x.1).sum();
    let mut acc = 0.0;
    for &(x, w) in v.iter() {
        acc += w;
        if acc >= q * total {
            return x;
        }
    }
    v[v.len() - 1].0
}

/// La lecture d'une maille à partir de la pluie de ses 3 moments, rangés par c décroissant (+, 0, −).
fn lire(lat_deg: f64, p: [f64; 3], c: [f64; 3]) -> Maille {
    // p(c) = a + b c + d c², par les trois points.
    let (cp, cm) = (c[0], c[2]);
    let d = ((p[0] - p[1]) / cp - (p[2] - p[1]) / cm) / (cp - cm);
    let b = (p[0] - p[1]) / cp - d * cp;
    let a = p[1];
    let mois: Vec<f64> = (0..12)
        .map(|m| {
            let x = (2.0 * PI * (m as f64 + 0.5) / 12.0).cos_p();
            a + b * x + d * x * x
        })
        .collect();
    let borne = mois.iter().any(|&v| v < 0.0);
    let mois: Vec<f64> = mois.iter().map(|v| v.max(0.0)).collect();
    let th = |m: usize| 2.0 * PI * (m as f64 + 0.5) / 12.0;
    let moy = mois.iter().sum::<f64>() / 12.0;
    let harm = |k: f64| {
        let (mut s, mut cc) = (0.0, 0.0);
        for (m, v) in mois.iter().enumerate() {
            s += v * (k * th(m)).sin_p();
            cc += v * (k * th(m)).cos_p();
        }
        (2.0 * s / 12.0, 2.0 * cc / 12.0)
    };
    let (s1, c1) = harm(1.0);
    let (s2, c2) = harm(2.0);
    let total = 12.0 * moy;
    let si = mois.iter().map(|v| (v - total / 12.0).abs()).sum::<f64>() / total;
    let secs = mois.iter().filter(|&&v| v < moy / 2.0).count();
    // t = 0 au maximum du Nord : le maximum de l'harmonique annuelle tombe près de t = 0 (c1 > 0) ou de t = ½.
    let ete_nord = c1 > 0.0;
    let hiver = if lat_deg > 0.0 { !ete_nord } else { ete_nord };
    Maille { lat_deg, desert: false, foret: false, r1_h: 0.0, hiver_h: false, borne, p0: moy, r1: s1.hypot_p(c1) / moy, r2: s2.hypot_p(c2) / moy, si, secs, hiver }
}

fn main() {
    let seeds: Vec<u64> = std::env::args()
        .nth(1)
        .map(|s| s.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|| vec![42, 7, 1337, 2024]);
    std::fs::create_dir_all("out/plu").unwrap();
    println!("seed,hem,bande,n,P0,r1,r2,SI_q25,SI,SI_q75,sec3,hiver,r1_h,hiver_h,borne");
    for seed in seeds {
        let mut cfg = WorldGenConfig::default();
        if let Ok(o) = std::env::var("HUM_SUB") {
            cfg.humidity.subsidence_omega_peak = o.parse().unwrap();
        }
        if let Ok(a) = std::env::var("HUM_ASC") {
            cfg.humidity.ascent_slope = a.parse().unwrap();
        }
        let w = WorldGen::globe_with_config(WorldSeed(seed), G, cfg);
        let t0 = Instant::now();
        let grilles = w.humidity_season_grids_globe(&G);
        eprintln!("seed {seed} : {} grilles en {:.1} s", grilles.len(), t0.elapsed().as_secs_f64());
        assert_eq!(grilles.len(), 3, "la lecture suppose 3 moments de l'année");
        let c = [grilles[0].0, grilles[1].0, grilles[2].0];
        assert!(c[0] > c[1] && c[1] > c[2], "moments rangés par c décroissant");
        let (nlon, nlat) = ((360.0 / PAS_DEG) as usize, (180.0 / PAS_DEG) as usize);
        let cases: Vec<Option<Maille>> = (0..nlat)
            .into_par_iter()
            .flat_map_iter(|i| {
                let (w, grilles) = (&w, &grilles);
                (0..nlon).map(move |k| {
                    let lat = PI / 2.0 - (i as f64 + 0.5) * PAS_DEG.to_radians();
                    let lon = -PI + (k as f64 + 0.5) * PAS_DEG.to_radians();
                    let ((sa, ca), (so, co)) = (lat.sin_cos_p(), lon.sin_cos_p());
                    let (x, y) = G.tile_of(G.from_sphere([ca * co, ca * so, sa]));
                    if w.elevation(x, y) <= 0.0 {
                        return None;
                    }
                    let p = [0, 1, 2].map(|n| grilles[n].1.precipitation_at(lat, lon));
                    let e = w.elevation(x, y);
                    let b = Biome::classify(e, w.mean_temperature(x, y, e), (p[0] + p[1] + p[2]) / 3.0);
                    let mut m = lire(lat.to_degrees(), p, c);
                    let h = lire(lat.to_degrees(), [0, 1, 2].map(|n| grilles[n].1.at(lat, lon)), c);
                    (m.r1_h, m.hiver_h) = (h.r1, h.hiver);
                    m.desert = matches!(b, Biome::HotDesert | Biome::ColdDesert);
                    m.foret = matches!(b, Biome::TropicalForest | Biome::TemperateForest);
                    Some(m)
                })
            })
            .collect();

        let mut img = RgbImage::from_pixel(nlon as u32, nlat as u32, Rgb([16, 16, 20]));
        for (n, m) in cases.iter().enumerate() {
            let (px, py) = ((n % nlon) as u32, (n / nlon) as u32);
            let col = match m {
                Some(m) => gradient(THERMAL_STOPS, m.r1 / 1.4 * 60.0 - 30.0),
                None => darken_if(true, Rgb([60, 80, 120])),
            };
            img.put_pixel(px, py, col);
        }
        let suffixe = std::env::var("PLU_SUFFIXE").unwrap_or_default();
        img.save(format!("out/plu/r1_{seed}{suffixe}.png")).unwrap();
        let parts = |lo: f64, hi: f64| {
            let sel: Vec<&Maille> =
                cases.iter().flatten().filter(|m| m.lat_deg.abs() >= lo && m.lat_deg.abs() < hi).collect();
            let aire: f64 = sel.iter().map(|m| m.lat_deg.to_radians().cos_p()).sum();
            let part = |f: &dyn Fn(&Maille) -> bool| {
                sel.iter().filter(|m| f(m)).map(|m| m.lat_deg.to_radians().cos_p()).sum::<f64>() / aire
            };
            (part(&|m| m.desert), part(&|m| m.foret))
        };
        let ((dt, ft), (ds, fs)) = (parts(0.0, 70.0), parts(15.0, 35.0));
        eprintln!("biomes,{seed},desert_terres,{dt:.3},foret_terres,{ft:.3},desert_15-35,{ds:.3},foret_15-35,{fs:.3}");

        for (hem, nord) in [("N", true), ("S", false)] {
            for lo in (0..70).step_by(5) {
                let sel: Vec<&Maille> = cases
                    .iter()
                    .flatten()
                    .filter(|m| (m.lat_deg > 0.0) == nord && m.lat_deg.abs() >= lo as f64 && m.lat_deg.abs() < (lo + 5) as f64)
                    .collect();
                if sel.len() < 5 {
                    continue;
                }
                let poids = |m: &Maille| m.lat_deg.to_radians().cos_p();
                let col = |f: &dyn Fn(&Maille) -> f64, q: f64| {
                    let mut v: Vec<(f64, f64)> = sel.iter().map(|m| (f(m), poids(m))).collect();
                    wq(&mut v, q)
                };
                let aire: f64 = sel.iter().map(|m| poids(m)).sum();
                let part = |f: &dyn Fn(&Maille) -> bool| sel.iter().filter(|m| f(m)).map(|m| poids(m)).sum::<f64>() / aire;
                println!(
                    "{seed},{hem},{lo}-{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.2},{:.2},{:.3},{:.2},{:.3}",
                    lo + 5,
                    sel.len(),
                    col(&|m| m.p0, 0.5),
                    col(&|m| m.r1, 0.5),
                    col(&|m| m.r2, 0.5),
                    col(&|m| m.si, 0.25),
                    col(&|m| m.si, 0.5),
                    col(&|m| m.si, 0.75),
                    part(&|m| m.secs >= 3),
                    part(&|m| m.hiver),
                    col(&|m| m.r1_h, 0.5),
                    part(&|m| m.hiver_h),
                    part(&|m| m.borne),
                );
            }
        }
    }
}
