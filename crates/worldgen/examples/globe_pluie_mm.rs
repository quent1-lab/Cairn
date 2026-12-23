//! NEI-a — la pluie du globe en part de l'eau de l'air (`docs/domaines/monde/chantiers/NEI.md`), la matière de
//! `scripts/nei/pluie_mm.py`, qui la porte en mm/jour avec l'eau de l'air de la mer de la Terre et la durée du pas.
//!
//! Sur les terres (|lat| < 70°, mailles de 0,75°, centres de la grille d'humidité) : la pluie annuelle p
//! ([`WorldGen::precipitation`], l'indice de la grille en service) et l'humidité h. Sur la sortie standard (CSV) :
//! `seed,lat,poids,p,h,v,b,bh,mm` (poids = cos lat, l'aire de la maille ; v, EAU-a : la magnitude du vent total de l'année,
//! zonal et stationnaire, en unités du modèle ; b, EAU-b : le biome en service, 1 désert, 2 forêt, 0 autre ; bh, EAU-c :
//! le même, reclassé sur p = h, la pluie d'une terre plate ; mm, NEI-b2a : la pluie en mm/jour du générateur,
//! [`WorldGen::precipitation_mm`]) ; en tête de chaque seed, une ligne de commentaire
//! `# seed <s> base_rainout <b> residence_steps <n> vbar <v̄>` : la part de l'eau de l'air que la terre fait tomber par
//! pas (`base_rainout` × p), le nombre de pas par temps de résidence de la vapeur (Δt = τ / n) et l'étalon de vitesse
//! de SEC (la magnitude moyenne du vent total sur la sphère).
//!
//! Variantes (EAU-c) : `HUM_ORO` (la pluie du relief, `orographic_rainout`), `HUM_LAMBDA` (λρ, km),
//! `HUM_LAMBDA_VITESSE` (la vitesse où λρ est mesurée, m/s ; 0 : au v̄ de la sphère, comme SEC).
//!
//! `cargo run --release -p cairn-worldgen --example globe_pluie_mm -- [seeds a,b,c]`

use cairn_core::globe::Globe;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::{Biome, WorldGen, WorldGenConfig};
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
    println!("seed,lat,poids,p,h,v,b,bh,mm");
    for seed in seeds {
        let mut c = WorldGenConfig::default();
        let var = |k: &str| std::env::var(k).ok().map(|v| v.parse::<f64>().unwrap());
        if let Some(o) = var("HUM_ORO") {
            c.humidity.orographic_rainout = o;
        }
        if let Some(l) = var("HUM_LAMBDA") {
            c.humidity.recycling_length_km = l;
        }
        if let Some(u) = var("HUM_LAMBDA_VITESSE") {
            c.humidity.recycling_speed = u;
        }
        let w = WorldGen::globe_with_config(WorldSeed(seed), G, c);
        let cfg = w.globe_humidity_cfg(&G);
        let t0 = Instant::now();
        let _ = w.humidity_grid_globe(&G);
        eprintln!("seed {seed} : grille en {:.1} s", t0.elapsed().as_secs_f64());
        let stat = w.stationary_wind_globe(&G);
        let vbar = stat.mean_total_magnitude(&|l| w.wind.east_poleward(l));
        println!("# seed {seed} base_rainout {} residence_steps {} vbar {vbar}", cfg.base_rainout, cfg.eddy_residence_steps);
        let (nlon, nlat) = ((360.0 / PAS_DEG) as usize, (180.0 / PAS_DEG) as usize);
        let lignes: Vec<String> = (0..nlat)
            .into_par_iter()
            .flat_map_iter(|i| {
                let w = &w;
                let stat = stat;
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
                    // Le vent total de l'année (EAU-a) : zonal (vers l'est, vers le pôle) et stationnaire (vers l'est, vers le nord).
                    let (e0, p0) = w.wind.east_poleward(lat.abs() / (PI / 2.0));
                    let (es, ns) = stat.at(lat, lon);
                    let v = (e0 + es).hypot_p(if lat < 0.0 { -p0 } else { p0 } + ns);
                    let classe = |b: Biome| match b {
                        Biome::HotDesert | Biome::ColdDesert => 1,
                        Biome::TropicalForest | Biome::TemperateForest => 2,
                        _ => 0,
                    };
                    let b = classe(w.biome(x, y));
                    // EAU-c : le biome d'une terre plate de même eau (p = h, sans le relief ni le mouvement vertical).
                    let e = w.elevation(x, y);
                    let h = w.humidity(x, y);
                    let bh = classe(Biome::classify(w.biome_elevation(e), w.mean_temperature(x, y, e), h));
                    let mm = w.precipitation_mm(x, y).expect("le globe à grille");
                    Some(format!("{seed},{:.3},{:.5},{:.6},{h:.6},{v:.5},{b},{bh},{mm:.6}", lat.to_degrees(), ca, w.precipitation(x, y)))
                })
            })
            .collect();
        for l in lignes {
            println!("{l}");
        }
    }
}
