//! L'empreinte du générateur plan (J2-a2, critère 2) : un hachage des bits de l'altitude, de la température, de
//! l'humidité, du biome, de la roche et du gisement sur une grille du plan. Deux commits qui rendent la même empreinte
//! génèrent le même monde plan sur cette grille.
//!
//! `cargo run --release -p cairn-worldgen --example empreinte_monde -- [seeds séparées par des virgules]`

use cairn_core::WorldSeed;
use cairn_core::scale::km_to_tiles;
use cairn_worldgen::WorldGen;

/// FNV-1a sur 64 bits.
struct Fnv(u64);

impl Fnv {
    fn mot(&mut self, x: u64) {
        for b in x.to_le_bytes() {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x100_0000_01b3);
        }
    }
}

fn main() {
    let seeds: Vec<u64> = std::env::args()
        .nth(1)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![42, 7, 1337, 2024]);
    // 120 × 120 points au pas de 37 km (grille large : continents, bandes de climat), plus 40 × 40 points serrés au
    // pas de 3 tuiles (le détail du relief), autour du point de départ des scènes (y = 2 100 km).
    let grand = km_to_tiles(37.0) as i64;
    let base_y = km_to_tiles(2100.0) as i64;
    for seed in seeds {
        let w = WorldGen::new(WorldSeed(seed));
        let mut h = Fnv(0xcbf2_9ce4_8422_2325);
        let points = (0..120 * 120)
            .map(|i| ((i % 120 - 60) * grand, (i / 120 - 60) * grand))
            .chain((0..40 * 40).map(|i| (i % 40 * 3 + 12_345, base_y + i / 40 * 3)));
        for (x, y) in points {
            let e = w.elevation(x, y);
            h.mot(e.to_bits());
            h.mot(w.mean_temperature(x, y, e).to_bits());
            h.mot(w.humidity(x, y).to_bits());
            h.mot(w.biome(x, y) as u64);
            h.mot(w.rock_type(x, y) as u64);
            h.mot(w.deposit(x, y, e) as u64);
        }
        println!("seed {seed} : empreinte {:016x}", h.0);
    }
}
