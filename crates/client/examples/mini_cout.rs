//! MINI : coût d'une peinture de la mini-carte (vue de dessus, monde de la
//! simulation, humidité complète) selon son étendue, en natif.
//! Usage : `mini_cout [côté px]` → une ligne par étendue.

use std::time::Instant;

use cairn_client::palette::Layer;
use cairn_client::render::{render_to_buffer, render_with_humidity_lattice};
use cairn_core::WorldSeed;
use cairn_worldgen::WorldGen;

fn main() {
    let side: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(220);
    let wg = WorldGen::new(WorldSeed(42));
    let (cx, cy) = (749_860.0, 1_049_860.0);
    for km in [1.0, 2.0, 4.0, 8.0, 16.0] {
        let extent = km * 500.0; // tuiles
        let t = Instant::now();
        let buf = render_to_buffer(&wg, cx + km * 37.0, cy, side as f64 / extent, Layer::Biome, side, side);
        let full = t.elapsed().as_secs_f64() * 1e3;
        // Maille d'humidité : ~6 nœuds sur le côté.
        let t = Instant::now();
        let lache = render_with_humidity_lattice(&wg, cx + km * 37.0, cy, side as f64 / extent, Layer::Biome, side, side, 48);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let diff = buf.chunks(4).zip(lache.chunks(4)).filter(|(a, b)| a != b).count();
        println!("{km:>4} km de côté, {side} px : maille 8 {full:.1} ms ; maille 48 {ms:.1} ms ; pixels différents {:.1} %", diff as f64 * 100.0 / (side * side) as f64);
    }
}
