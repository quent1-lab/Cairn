//! Où passe le temps de cuisson d'un bloc isométrique (AFF-3) : chaque étape
//! de `iso::bake_block` chronométrée à part, sur les mêmes tuiles.
//!
//! Usage : `cout_cuisson [seed] [x] [y] [tw] [blocs]`

use std::hint::black_box;
use std::time::Instant;

use cairn_client::humid::{HumidityGrid, SIM_STEP};
use cairn_client::iso::{Iso, bake_block};
use cairn_client::{decor, palette};
use cairn_core::WorldSeed;
use cairn_worldgen::WorldGen;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize, d: f64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let wg = WorldGen::new(WorldSeed(arg(0, 42.0) as u64));
    let (cx, cy) = (arg(1, 761_943.0) as i64, arg(2, 1_053_991.0) as i64);
    let iso = Iso { tw: arg(3, 32.0), exag: 1.0 };
    let nb = arg(4, 40.0) as i64;
    let n = iso.block_tiles();
    let blocks: Vec<(i64, i64)> = (0..nb).map(|i| (cx / n + i % 8, cy / n + i / 8)).collect();
    let tiles = (nb * n * n) as f64;
    let mut grid = HumidityGrid::new();
    // Chauffe de la grille d'humidité (commune à tous les zooms).
    for &(bx, by) in &blocks {
        for j in 0..n {
            for i in 0..n {
                black_box(grid.at(&wg, SIM_STEP, bx * n + i, by * n + j));
            }
        }
    }
    let each = |name: &str, f: &mut dyn FnMut(i64, i64)| {
        let t = Instant::now();
        for &(bx, by) in &blocks {
            for j in 0..n {
                for i in 0..n {
                    f(bx * n + i, by * n + j);
                }
            }
        }
        let us = t.elapsed().as_secs_f64() * 1e6;
        println!("{name:<22} {:>7.3} µs/tuile  {:>6.2} ms/bloc", us / tiles, us / 1000.0 / nb as f64);
    };
    each("elevation", &mut |x, y| { black_box(wg.elevation(x, y)); });
    each("mean_temperature", &mut |x, y| { black_box(wg.mean_temperature(x, y, 0.3)); });
    each("humidité (grille)", &mut |x, y| { black_box(grid.at(&wg, SIM_STEP, x, y)); });
    each("display_biome", &mut |x, y| { black_box(palette::display_biome(x, y, 0.3, 12.0, 0.6)); });
    let biome = palette::display_biome(cx, cy, 0.3, 12.0, 0.6);
    each("decor_at", &mut |x, y| { black_box(decor::decor_at(x, y, biome, 0.3)); });
    each("smooth_noise ×2", &mut |x, y| {
        black_box(decor::smooth_noise(x as f64, y as f64, 12.0, 0x501) + decor::smooth_noise(x as f64, y as f64, 4.0, 0x502));
    });
    let t = Instant::now();
    for &(bx, by) in &blocks {
        black_box(bake_block(&wg, &mut grid, iso, bx, by));
    }
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    println!("{:<22} {:>7.3} µs/tuile  {:>6.2} ms/bloc  (tuile {} px, blocs de {} tuiles)", "bake_block entier", ms * 1000.0 / tiles, ms / nb as f64, iso.tw, n);
}
