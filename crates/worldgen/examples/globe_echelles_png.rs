//! J2-b1 — planche des globes selon l'échelle des continents (`docs/domaines/monde/chantiers/J2-b1.md`).
//!
//! `out/j2b1_planche.png` : une ligne par longueur d'onde des continents (3 000, 700, 350, 250 km), une colonne par
//! seed (42, 7, 1337, 2024) ; chaque case est la projection équirectangulaire de l'altitude seule (longitude en x de
//! −180° à 180°, latitude en y du pôle nord au pôle sud). Seule la fréquence des continents change (observation : le
//! champ d'altitude du `WorldGen` du globe est remplacé).
//!
//! `cargo run --release -p cairn-worldgen --example globe_echelles_png -- [largeur d'une case en pixels]`

use cairn_core::globe::Globe;
use cairn_core::scale::km_to_tiles;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::{AltitudeConfig, AltitudeField, WorldGen};
use image::{Rgb, RgbImage};
use rayon::prelude::*;
use std::f64::consts::PI;

#[path = "commun/palette.rs"]
#[allow(dead_code)]
mod palette;
use palette::{HYPSO_STOPS, gradient};

fn main() {
    let largeur: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(360);
    let (lw, lh) = (largeur, largeur / 2);
    let g = Globe::CAIRN;
    let lambdas = [3000.0, 700.0, 350.0, 250.0];
    let seeds = [42u64, 7, 1337, 2024];
    let marge = 6;
    let mut img = RgbImage::from_pixel(
        seeds.len() as u32 * (lw + marge) - marge,
        lambdas.len() as u32 * (lh + marge) - marge,
        Rgb([16, 16, 20]),
    );
    for (li, &lambda) in lambdas.iter().enumerate() {
        for (si, &seed) in seeds.iter().enumerate() {
            let mut w = WorldGen::globe(WorldSeed(seed), g);
            let cfg = AltitudeConfig { continent_frequency: 1.0 / km_to_tiles(lambda), ..AltitudeConfig::default() };
            w.altitude = AltitudeField::with_config(WorldSeed(seed), cfg);
            let lignes: Vec<Vec<Rgb<u8>>> = (0..lh)
                .into_par_iter()
                .map(|py| {
                    (0..lw)
                        .map(|px| {
                            let lon = -PI + (px as f64 + 0.5) / lw as f64 * 2.0 * PI;
                            let lat = PI / 2.0 - (py as f64 + 0.5) / lh as f64 * PI;
                            let ((sa, ca), (so, co)) = (lat.sin_cos_p(), lon.sin_cos_p());
                            let t = g.tile_of(g.from_sphere([ca * co, ca * so, sa]));
                            gradient(HYPSO_STOPS, w.elevation(t.0, t.1))
                        })
                        .collect()
                })
                .collect();
            let (ox, oy) = (si as u32 * (lw + marge), li as u32 * (lh + marge));
            for (py, ligne) in lignes.iter().enumerate() {
                for (px, c) in ligne.iter().enumerate() {
                    img.put_pixel(ox + px as u32, oy + py as u32, *c);
                }
            }
        }
    }
    std::fs::create_dir_all("out").expect("dossier out");
    img.save("out/j2b1_planche.png").expect("écriture PNG");
    println!("out/j2b1_planche.png : lignes λ = {lambdas:?} km, colonnes seeds {seeds:?}");
}
