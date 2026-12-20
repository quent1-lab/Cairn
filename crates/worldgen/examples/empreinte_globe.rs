//! L'empreinte de l'humidité et de la pluie du globe (PLU) : un hachage des bits de `humidity` et `precipitation` sur
//! une grille de tuiles du globe. Deux commits qui rendent la même empreinte ont la même grille d'humidité.
//!
//! `cargo run --release -p cairn-worldgen --example empreinte_globe -- [seeds séparées par des virgules]`

use cairn_core::globe::Globe;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::WorldGen;
use std::f64::consts::PI;

const G: Globe = Globe::CAIRN;

fn main() {
    let seeds: Vec<u64> = std::env::args()
        .nth(1)
        .map(|s| s.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|| vec![42, 7]);
    for seed in seeds {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut mot = |x: u64| {
            for b in x.to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x100_0000_01b3);
            }
        };
        for i in 0..180 {
            for k in 0..360 {
                let lat = PI / 2.0 - (i as f64 + 0.5) / 180.0 * PI;
                let lon = -PI + (k as f64 + 0.5) / 360.0 * 2.0 * PI;
                let ((sa, ca), (so, co)) = (lat.sin_cos_p(), lon.sin_cos_p());
                let (x, y) = G.tile_of(G.from_sphere([ca * co, ca * so, sa]));
                mot(w.humidity(x, y).to_bits());
                mot(w.precipitation(x, y).to_bits());
            }
        }
        println!("seed {seed} : {h:016x}");
    }
}
