//! Le paquet du climat du globe (PAQ, `crate::climate_pack`) : pour chaque seed, le globe calculé, son paquet écrit,
//! puis rechargé ; `biome`, l'humidité, la pluie (de l'année, de la saison) et la saison comparés au bit près sur des tuiles des six
//! faces ; puis les refus (autre seed, témoin abîmé, paquet tronqué, grille de la saison absente).
//!
//! `cargo run --release -p cairn-worldgen --example paquet_climat -- [seeds séparées par des virgules] [tuiles]`

use cairn_core::globe::Globe;
use cairn_core::{Pcg32, WorldSeed};
use cairn_worldgen::WorldGen;
use cairn_worldgen::climate_pack::PackError;
use std::time::Instant;

const G: Globe = Globe::CAIRN;

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds: Vec<u64> =
        args.next().map(|s| s.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or_else(|| vec![42, 7, 1337, 1845444836]);
    let tiles: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(200_000);
    let mut fails = 0;
    for seed in seeds {
        let t = Instant::now();
        let built = WorldGen::globe(WorldSeed(seed), G);
        let pack = built.climate_pack(true).expect("un globe");
        let t_build = t.elapsed().as_secs_f64();
        let t = Instant::now();
        let loaded = WorldGen::globe_from_pack(WorldSeed(seed), G, &pack).expect("paquet relu");
        let t_load = t.elapsed().as_secs_f64();
        let mut rng = Pcg32::new(seed, 9);
        let n = G.n as f64;
        let mut diff = 0usize;
        for _ in 0..tiles {
            let p = G.atlas((rng.next_f64() * 6.0) as usize % 6, rng.next_f64() * n, rng.next_f64() * n);
            let (x, y) = (p.0.floor() as i64, p.1.floor() as i64);
            let c = rng.next_f64() * 2.0 - 1.0;
            let a = (built.biome(x, y), built.humidity(x, y).to_bits(), built.precipitation(x, y).to_bits(), built.seasonal_precipitation(x, y, c).map(f64::to_bits), built.seasonal_cycle(x, y).map(|(s, l)| (s.to_bits(), l.to_bits())));
            let b = (loaded.biome(x, y), loaded.humidity(x, y).to_bits(), loaded.precipitation(x, y).to_bits(), loaded.seasonal_precipitation(x, y, c).map(f64::to_bits), loaded.seasonal_cycle(x, y).map(|(s, l)| (s.to_bits(), l.to_bits())));
            diff += usize::from(a != b);
        }
        // Les refus.
        let other = WorldGen::globe_from_pack(WorldSeed(seed + 1), G, &pack).err();
        let mut broken = pack.clone();
        broken[8 + 4 + 4 + 8 + 8 + 8 + 1 + 8 + 16] ^= 1; // l'élévation du premier témoin
        let witness = WorldGen::globe_from_pack(WorldSeed(seed), G, &broken).err();
        let short = WorldGen::globe_from_pack(WorldSeed(seed), G, &pack[..pack.len() - 3]).err();
        let rain_only = WorldGen::globe_from_pack(WorldSeed(seed), G, &built.climate_pack(false).expect("un globe")).expect("paquet sans saison");
        let q = G.atlas(0, n / 2.0, n / 2.0);
        let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| rain_only.seasonal_cycle(q.0 as i64, q.1 as i64))).is_err();
        let ok = diff == 0
            && other == Some(PackError::Seed(seed))
            && matches!(witness, Some(PackError::Witness { .. }))
            && short == Some(PackError::Truncated)
            && refused;
        fails += usize::from(!ok);
        println!(
            "seed {seed} : paquet {:.1} Mo, calcul {t_build:.1} s, relecture {t_load:.3} s ; {diff} tuiles sur {tiles} diffèrent ; refus : autre seed {other:?}, témoin {witness:?}, tronqué {short:?}, saison absente {} — {}",
            pack.len() as f64 / 1e6,
            if refused { "panique" } else { "RECALCULÉE" },
            if ok { "ok" } else { "ÉCHEC" }
        );
    }
    std::process::exit(i32::from(fails > 0));
}
