//! J2-c2 — la saison du globe selon la continentalité (`docs/domaines/monde/chantiers/J2-c2.md`).
//!
//! Par seed, sur la projection équirectangulaire (longitude en x, latitude en y, pôle nord en haut) :
//! - `out/j2c2/saisons_<seed>.png` : quatre couches, 2 × 2 : l'hiver d'avant (la moyenne annuelle moins
//!   18 °C × |latitude| / 90°, la saison de la simulation), l'hiver du champ (moyenne − A1) ; en dessous l'été d'avant
//!   et l'été du champ (moyenne + A1) ; la mer assombrie ;
//! - `out/j2c2/champ_<seed>.png` : deux couches côte à côte, A1 (°C, sur l'échelle thermique : A1 × 2 − 30, 0 en violet, 15 en bleu clair, 20 en vert) et le
//!   retard (jours, de 0 en violet à 70 en rouge, sur la même échelle).
//! Sur la sortie standard, par bande de 5° de |latitude|, terres puis mers, médianes pondérées par l'aire : A1,
//! retard, hiver d'avant, hiver du champ, et la part de terres c (CSV).
//!
//! `cargo run --release -p cairn-worldgen --example globe_saisons -- [seeds a,b,c] [largeur en pixels]`

use cairn_core::globe::Globe;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::WorldGen;
use image::{Rgb, RgbImage};
use rayon::prelude::*;
use std::f64::consts::PI;
use std::time::Instant;

#[path = "commun/palette.rs"]
#[allow(dead_code)]
mod palette;
use palette::{THERMAL_STOPS, darken_if, gradient};

const G: Globe = Globe::CAIRN;
/// La saison de la simulation (`cairn_sim::climate`, `SEASONAL_AMPLITUDE_C`) : ± 18 °C × la fraction de latitude.
const OLD_AMPLITUDE_C: f64 = 18.0;

struct Pixel {
    lat_deg: f64,
    sea: bool,
    mean: f64,
    a1: f64,
    lag: f64,
    c: f64,
}

fn wmedian(v: &mut [(f64, f64)]) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total: f64 = v.iter().map(|x| x.1).sum();
    let mut acc = 0.0;
    for &(x, w) in v.iter() {
        acc += w;
        if acc >= 0.5 * total {
            return x;
        }
    }
    v[v.len() - 1].0
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds: Vec<u64> = args
        .next()
        .map(|s| s.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|| vec![42, 7, 1337, 2024]);
    let largeur: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1024);
    std::fs::create_dir_all("out/j2c2").unwrap();
    println!("seed,bande,surface,part_aire,c_med,A1_med,retard_med,hiver_avant_med,hiver_champ_med,ete_avant_med,ete_champ_med");
    for seed in seeds {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let t0 = Instant::now();
        w.season_grid_globe(&G);
        eprintln!("seed {seed} : grille de la saison {:.2} s", t0.elapsed().as_secs_f64());
        let (lw, lh) = (largeur, largeur / 2);
        let t0 = Instant::now();
        let pixels: Vec<Pixel> = (0..lh)
            .into_par_iter()
            .flat_map_iter(|py| {
                let w = &w;
                (0..lw).map(move |px| {
                    let lon = -PI + (px as f64 + 0.5) / lw as f64 * 2.0 * PI;
                    let lat = PI / 2.0 - (py as f64 + 0.5) / lh as f64 * PI;
                    let ((sa, ca), (so, co)) = (lat.sin_cos_p(), lon.sin_cos_p());
                    let (x, y) = G.tile_of(G.from_sphere([ca * co, ca * so, sa]));
                    let e = w.elevation(x, y);
                    let (a1, lag) = w.seasonal_cycle(x, y).unwrap_or((f64::NAN, f64::NAN));
                    let c = w.season_grid_globe(&G).continentality_at(lat, lon);
                    Pixel { lat_deg: lat.to_degrees(), sea: e <= 0.0, mean: w.mean_temperature(x, y, e), a1, lag, c }
                })
            })
            .collect();
        eprintln!("seed {seed} : échantillonnage {:.0} s", t0.elapsed().as_secs_f64());

        // Les cartes.
        let marge = 8;
        let fond = Rgb([16, 16, 20]);
        let mut img = RgbImage::from_pixel(2 * lw + marge, 2 * lh + marge, fond);
        let mut champ = RgbImage::from_pixel(2 * lw + marge, lh, fond);
        for (k, p) in pixels.iter().enumerate() {
            let (px, py) = (k as u32 % lw, k as u32 / lw);
            let old = OLD_AMPLITUDE_C * p.lat_deg.abs() / 90.0;
            let couches = [p.mean - old, p.mean - p.a1, p.mean + old, p.mean + p.a1];
            for (n, t) in couches.iter().enumerate() {
                let (ox, oy) = ((n as u32 % 2) * (lw + marge), (n as u32 / 2) * (lh + marge));
                img.put_pixel(ox + px, oy + py, darken_if(p.sea, gradient(THERMAL_STOPS, *t)));
            }
            champ.put_pixel(px, py, darken_if(p.sea, gradient(THERMAL_STOPS, p.a1 * 2.0 - 30.0)));
            champ.put_pixel(lw + marge + px, py, darken_if(p.sea, gradient(THERMAL_STOPS, p.lag - 30.0)));
        }
        img.save(format!("out/j2c2/saisons_{seed}.png")).unwrap();
        champ.save(format!("out/j2c2/champ_{seed}.png")).unwrap();

        // Les médianes par bande.
        for b in 0..18 {
            for (nom, mer) in [("terre", false), ("mer", true)] {
                let sel: Vec<&Pixel> =
                    pixels.iter().filter(|p| p.sea == mer && ((p.lat_deg.abs() / 5.0) as usize).min(17) == b).collect();
                let aire_bande: f64 = pixels
                    .iter()
                    .filter(|p| ((p.lat_deg.abs() / 5.0) as usize).min(17) == b)
                    .map(|p| p.lat_deg.to_radians().cos_p())
                    .sum();
                let col = |f: &dyn Fn(&Pixel) -> f64| {
                    let mut v: Vec<(f64, f64)> = sel.iter().map(|p| (f(p), p.lat_deg.to_radians().cos_p())).collect();
                    wmedian(&mut v)
                };
                let aire: f64 = sel.iter().map(|p| p.lat_deg.to_radians().cos_p()).sum();
                let old = |p: &Pixel| OLD_AMPLITUDE_C * p.lat_deg.abs() / 90.0;
                println!(
                    "{seed},{}-{},{nom},{:.3},{:.2},{:.2},{:.1},{:.2},{:.2},{:.2},{:.2}",
                    5 * b,
                    5 * b + 5,
                    aire / aire_bande,
                    col(&|p| p.c),
                    col(&|p| p.a1),
                    col(&|p| p.lag),
                    col(&|p| p.mean - old(p)),
                    col(&|p| p.mean - p.a1),
                    col(&|p| p.mean + old(p)),
                    col(&|p| p.mean + p.a1),
                );
            }
        }
    }
}
