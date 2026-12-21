//! NEI-b2 — la saison de neige du globe (`docs/domaines/monde/chantiers/NEI.md`), la matière de
//! `scripts/nei/neige_globe.py`, qui la juge contre les stations de GHCN-Daily (`scripts/nei/ghcn_manteau.py`).
//!
//! Sur les terres (|lat| < 70°, mailles de 0,75°, centres de la grille d'humidité) : sur la sortie standard (CSV),
//! `seed,lat,poids,alt_m,t,a1,p_mm,n0,d1,hmax,d20,d50` (poids = cos lat ; alt_m : l'altitude que lit la température,
//! élévation × `max_elevation_m` ; t : l'air moyen à cette altitude, °C ; a1 : la demi-amplitude de la saison, °C ;
//! p_mm : la pluie de l'année, mm/jour ; n0 : jours sous 0 °C sur la sinusoïde ; d1, hmax, d20, d50 :
//! [`WorldGen::snow_season`], jours à 1 cm, hauteur maximale en cm, jours à 20 et à 50 cm).
//!
//! Variantes (règle 11-B, les deux bouts) : `NEI_DDF` (fonte, mm/°C/jour), `NEI_TS` (seuil pluie-neige, °C),
//! `NEI_RHO` (densité).
//!
//! `cargo run --release -p cairn-worldgen --example globe_neige -- [seeds a,b,c]`

use cairn_core::globe::Globe;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::{WorldGen, WorldGenConfig};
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
    println!("seed,lat,poids,alt_m,t,a1,p_mm,n0,d1,hmax,d20,d50");
    for seed in seeds {
        let mut c = WorldGenConfig::default();
        let var = |k: &str| std::env::var(k).ok().map(|v| v.parse::<f64>().unwrap());
        if let Some(v) = var("NEI_DDF") {
            c.snow.melt_mm_per_c_day = v;
        }
        if let Some(v) = var("NEI_TS") {
            c.snow.rain_snow_c = v;
        }
        if let Some(v) = var("NEI_RHO") {
            c.snow.density = v;
        }
        let max_m = c.temperature.max_elevation_m;
        let w = WorldGen::globe_with_config(WorldSeed(seed), G, c);
        let t0 = Instant::now();
        let _ = w.humidity_grid_globe(&G);
        let _ = w.season_grid_globe(&G);
        eprintln!("seed {seed} : grilles en {:.1} s", t0.elapsed().as_secs_f64());
        let t1 = Instant::now();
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
                    let s = w.snow_season(x, y)?;
                    let e = w.elevation(x, y);
                    let t = w.mean_temperature(x, y, e);
                    let (a1, _) = w.seasonal_cycle(x, y)?;
                    let p = w.precipitation_mm(x, y)?;
                    // Jours sous 0 °C sur la sinusoïde (le second compteur de la loi des stations).
                    let n0 = (0..365).filter(|d| t + a1 * (2.0 * PI * *d as f64 / 365.0).cos_p() < 0.0).count();
                    Some(format!(
                        "{seed},{:.3},{ca:.5},{:.0},{t:.3},{a1:.3},{p:.4},{n0},{},{:.2},{},{}",
                        lat.to_degrees(),
                        e * max_m,
                        s.days_1cm,
                        s.max_depth_cm,
                        s.days_20cm,
                        s.days_50cm
                    ))
                })
            })
            .collect();
        eprintln!("seed {seed} : {} mailles de terre en {:.1} s", lignes.len(), t1.elapsed().as_secs_f64());
        for l in lignes {
            println!("{l}");
        }
    }
}
