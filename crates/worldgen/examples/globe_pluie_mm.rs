//! NEI-a — la pluie du globe en part de l'eau de l'air (`docs/domaines/monde/chantiers/NEI.md`), la matière de
//! `scripts/nei/pluie_mm.py`, qui la porte en mm/jour avec l'eau de l'air de la mer de la Terre et la durée du pas.
//!
//! Sur les terres (|lat| < 70°, mailles de 0,75°, centres de la grille d'humidité) : la pluie annuelle p
//! ([`WorldGen::precipitation`], l'indice de la grille en service) et l'humidité h. Sur la sortie standard (CSV) :
//! `seed,lat,poids,p,h` (poids = cos lat, l'aire de la maille) ; en tête de chaque seed, une ligne de commentaire
//! `# seed <s> base_rainout <b> residence_steps <n>` : la part de l'eau de l'air que la terre fait tomber par pas
//! (`base_rainout` × p) et le nombre de pas par temps de résidence de la vapeur (Δt = τ / n).
//!
//! `cargo run --release -p cairn-worldgen --example globe_pluie_mm -- [seeds a,b,c]`

use cairn_core::globe::Globe;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::WorldGen;
use rayon::prelude::*;
use std::f64::consts::PI;
use std::time::Instant;

const G: Globe = Globe::CAIRN;
const PAS_DEG: f64 = 0.75;

fn main() {
    let seeds: Vec<u64> = std::env::args()
        .nth(1)
        .map(|s| s.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|| vec![42, 7, 1337, 2024]);
    println!("seed,lat,poids,p,h");
    for seed in seeds {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let cfg = w.globe_humidity_cfg(&G);
        let t0 = Instant::now();
        let _ = w.humidity_grid_globe(&G);
        eprintln!("seed {seed} : grille en {:.1} s", t0.elapsed().as_secs_f64());
        println!("# seed {seed} base_rainout {} residence_steps {}", cfg.base_rainout, cfg.eddy_residence_steps);
        let (nlon, nlat) = ((360.0 / PAS_DEG) as usize, (180.0 / PAS_DEG) as usize);
        let lignes: Vec<String> = (0..nlat)
            .into_par_iter()
            .flat_map_iter(|i| {
                let w = &w;
                (0..nlon).filter_map(move |k| {
                    let lat = PI / 2.0 - (i as f64 + 0.5) * PAS_DEG.to_radians();
                    if lat.abs() >= 70f64.to_radians() {
                        return None;
                    }
                    let lon = -PI + (k as f64 + 0.5) * PAS_DEG.to_radians();
                    let ((sa, ca), (so, co)) = (lat.sin_cos_p(), lon.sin_cos_p());
                    let (x, y) = G.tile_of(G.from_sphere([ca * co, ca * so, sa]));
                    if w.elevation(x, y) <= 0.0 {
                        return None;
                    }
                    Some(format!("{seed},{:.3},{:.5},{:.6},{:.6}", lat.to_degrees(), ca, w.precipitation(x, y), w.humidity(x, y)))
                })
            })
            .collect();
        for l in lignes {
            println!("{l}");
        }
    }
}
