//! VLO — le vent qui varie avec la longitude, lu sur le globe (`docs/domaines/monde/chantiers/VLO.md`).
//!
//! - `loi [seeds]` : le vent stationnaire sur les terres de chaque seed, par bande de 5° de |latitude| (v compté vers
//!   le pôle) : part de terres, σ(u*), σ(v*) en m/s (unités du modèle / `unit`), corrélation de v* à la pente vers
//!   l'est de terres* ; puis la magnitude moyenne du vent total sur celle du vent zonal (Terre : 3,68 / 2,90 = 1,27).
//!   Le même calcul que `scripts/vlo/terre.py` sur la Terre : les deux se comparent.
//! - `bandes [seeds]` : sur les terres (|lat| < 70°, mailles de 0,75°, pondérées par la surface), la part de la
//!   variance de la pluie p et de l'humidité h expliquée par la latitude (moyennes de bandes de 1°) : 1 = des bandes
//!   droites ; p moyen et part sous 0,25 ; puis, par groupe de latitudes, p moyen des côtes ouest (la mer à 1,5° à
//!   l'ouest) et des côtes est (la mer à 1,5° à l'est). La **cohérence d'orientation** des contours de h sur les
//!   terres de 10-60° (tenseur de structure de ∇h par bande de 5° de chaque hémisphère : 1 si tous les contours d'une
//!   bande sont parallèles, les bandes droites ; 0 sans direction ; moyenne des bandes pondérée par leurs points). Coût de construction du vent et de la grille.
//!
//! Variantes par l'environnement : `VLO` (1 : le vent stationnaire en service ; 0 : éteint), `VLO_L` (10 ou 20 : le
//! lissage et sa loi), `VLO_R` (le frottement, par jour), `VLO_ETALON` (0 : l'étalon de vitesse de SEC garde le seul
//! vent zonal).
//!
//! `cargo run --release -p cairn-worldgen --example vent -- loi|bandes [seeds, 42,7,1337,2024]`

use std::time::Instant;

use cairn_core::globe::Globe;
use cairn_core::WorldSeed;
use cairn_worldgen::stationary_wind::{StationaryWind, PRESSURE_LAW_L10, PRESSURE_LAW_L20};
use cairn_worldgen::{WorldGen, WorldGenConfig};

const G: Globe = Globe::CAIRN;

fn world(seed: u64) -> WorldGen {
    let mut cfg = WorldGenConfig::default();
    if let Ok(v) = std::env::var("VLO") {
        cfg.wind.stationary = v != "0";
    }
    if let Ok(l) = std::env::var("VLO_L") {
        let l: f64 = l.parse().expect("VLO_L");
        cfg.wind.land_smoothing_deg = l;
        cfg.wind.pressure_law = if l < 15.0 { PRESSURE_LAW_L10 } else { PRESSURE_LAW_L20 };
    }
    if let Ok(e) = std::env::var("VLO_ETALON") {
        cfg.wind.stationary_in_scale = e != "0";
    }
    if let Ok(r) = std::env::var("VLO_R") {
        cfg.wind.friction_per_day = r.parse().expect("VLO_R");
    }
    WorldGen::globe_with_config(WorldSeed(seed), G, cfg)
}

fn seeds(a: Option<&String>) -> Vec<u64> {
    a.map(|s| s.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![42, 7, 1337, 2024])
}

/// Corrélation pondérée.
fn corr(w: &[f64], x: &[f64], y: &[f64]) -> f64 {
    let sw: f64 = w.iter().sum();
    let mx = w.iter().zip(x).map(|(a, b)| a * b).sum::<f64>() / sw;
    let my = w.iter().zip(y).map(|(a, b)| a * b).sum::<f64>() / sw;
    let (mut c, mut vx, mut vy) = (0.0, 0.0, 0.0);
    for k in 0..w.len() {
        c += w[k] * (x[k] - mx) * (y[k] - my);
        vx += w[k] * (x[k] - mx).powi(2);
        vy += w[k] * (y[k] - my).powi(2);
    }
    c / (vx * vy).sqrt()
}

fn loi(seeds: &[u64]) {
    println!("seed |lat|  terres σu*(m/s) σv*(m/s) r(v*,pente)");
    for &seed in seeds {
        let w = world(seed);
        let sw = w.stationary_wind_globe(&G);
        let (nlon, nlat) = sw.dims();
        let unit = sw.unit;
        for a in (0..90).step_by(5) {
            let (mut ws, mut us, mut vs, mut slope, mut land) = (vec![], vec![], vec![], vec![], 0.0);
            for j in 0..nlat {
                let (lat, _) = StationaryWind::centre(0, j);
                let d = lat.abs().to_degrees();
                if d < a as f64 || d >= (a + 5) as f64 {
                    continue;
                }
                for i in 0..nlon {
                    let (_, lon) = StationaryWind::centre(i, j);
                    let (e, n) = sw.cell(i, j);
                    let wt = lat.cos();
                    ws.push(wt);
                    us.push(e / unit);
                    vs.push(if lat < 0.0 { -n } else { n } / unit);
                    let (ip, im) = ((i + 1) % nlon, (i + nlon - 1) % nlon);
                    slope.push(sw.land_star[j * nlon + ip] - sw.land_star[j * nlon + im]);
                    if w.globe_elevation_at(&G, lat, lon) > 0.0 {
                        land += wt;
                    }
                }
            }
            let sw_: f64 = ws.iter().sum();
            let sd = |v: &[f64]| (ws.iter().zip(v).map(|(a, b)| a * b * b).sum::<f64>() / sw_).sqrt();
            println!("{seed:5} {a:2}-{:<2} {:5.2} {:6.2} {:6.2} {:7.2}", a + 5, land / sw_, sd(&us), sd(&vs), corr(&ws, &vs, &slope));
        }
        let ratio = sw.mean_total_magnitude(&|l| w.wind.east_poleward(l)) / w.wind.mean_magnitude();
        println!("{seed:5} vent total / vent zonal (magnitude moyenne) : {ratio:.3}");
    }
}

fn bandes(seeds: &[u64]) {
    println!("seed cohérence R²lat(p) R²lat(h) p_moy part_p<0,25 | côtes ouest / est (p moyen, n) : 10-25° | 25-40° | 40-60° | coût vent, grille (s)");
    for &seed in seeds {
        let w = world(seed);
        let t0 = Instant::now();
        let _ = w.stationary_wind_globe(&G);
        let t_wind = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let grid = w.humidity_grid_globe(&G);
        let t_grid = t1.elapsed().as_secs_f64();
        let cell = cairn_worldgen::humidity_grid::CELL_DEG;
        let (nlon, nlat) = ((360.0 / cell).round() as usize, (180.0 / cell).round() as usize);
        let is_land = |lat: f64, lon: f64| w.globe_elevation_at(&G, lat, lon) > 0.0;
        // (poids, bande de 1°, p, h)
        let mut pts: Vec<(f64, i32, f64, f64)> = Vec::new();
        let mut coasts = [[(0.0, 0usize); 2]; 3];
        let off = 2.0 * cell.to_radians();
        let dd = cell.to_radians();
        // Le tenseur de structure de ∇h par bande de 5° (signée) : (J11, J22, J12, points).
        let mut tensor: std::collections::BTreeMap<i32, (f64, f64, f64, usize)> = std::collections::BTreeMap::new();
        for j in 0..nlat {
            let (lat, _) = StationaryWind::centre(0, j);
            if lat.abs() >= 70f64.to_radians() {
                continue;
            }
            for i in 0..nlon {
                let (_, lon) = StationaryWind::centre(i, j);
                if !is_land(lat, lon) {
                    continue;
                }
                let (p, h) = (grid.precipitation_at(lat, lon), grid.at(lat, lon));
                pts.push((lat.cos(), lat.to_degrees().floor() as i32, p, h));
                let d = lat.abs().to_degrees();
                if (10.0..60.0).contains(&d) {
                    let gx = (grid.at(lat, lon + dd) - grid.at(lat, lon - dd)) / (2.0 * dd * lat.cos());
                    let gy = (grid.at(lat + dd, lon) - grid.at(lat - dd, lon)) / (2.0 * dd);
                    let e = tensor.entry((lat.to_degrees() / 5.0).floor() as i32).or_insert((0.0, 0.0, 0.0, 0));
                    e.0 += gx * gx;
                    e.1 += gy * gy;
                    e.2 += gx * gy;
                    e.3 += 1;
                }
                let g = if (10.0..25.0).contains(&d) { 0 } else if (25.0..40.0).contains(&d) { 1 } else if (40.0..60.0).contains(&d) { 2 } else { continue };
                let (sea_w, sea_e) = (!is_land(lat, lon - off), !is_land(lat, lon + off));
                if sea_w && !sea_e {
                    coasts[g][0].0 += p;
                    coasts[g][0].1 += 1;
                } else if sea_e && !sea_w {
                    coasts[g][1].0 += p;
                    coasts[g][1].1 += 1;
                }
            }
        }
        let r2 = |sel: &dyn Fn(&(f64, i32, f64, f64)) -> f64| {
            let sw: f64 = pts.iter().map(|q| q.0).sum();
            let mean = pts.iter().map(|q| q.0 * sel(q)).sum::<f64>() / sw;
            let mut band: std::collections::BTreeMap<i32, (f64, f64)> = std::collections::BTreeMap::new();
            for q in &pts {
                let e = band.entry(q.1).or_insert((0.0, 0.0));
                e.0 += q.0 * sel(q);
                e.1 += q.0;
            }
            let (mut tot, mut res) = (0.0, 0.0);
            for q in &pts {
                let (s, ww) = band[&q.1];
                tot += q.0 * (sel(q) - mean).powi(2);
                res += q.0 * (sel(q) - s / ww).powi(2);
            }
            1.0 - res / tot
        };
        // La cohérence d'orientation des contours de h (1 : tous parallèles dans la bande ; 0 : sans direction),
        // moyenne des bandes pondérée par leurs points.
        let (mut coh, mut nco) = (0.0, 0usize);
        for &(a, b, c, n) in tensor.values() {
            if a + b > 0.0 {
                coh += n as f64 * ((a - b).powi(2) + 4.0 * c * c).sqrt() / (a + b);
                nco += n;
            }
        }
        let coh = coh / nco as f64;
        let bands: Vec<String> = (0..7)
            .map(|b| {
                let sel: Vec<_> = pts.iter().filter(|q| ((q.1 as f64 + 0.5).abs() / 10.0).floor() as i32 == b).collect();
                let s: f64 = sel.iter().map(|q| q.0).sum();
                let d: f64 = sel.iter().filter(|q| q.2 < 0.25).map(|q| q.0).sum();
                format!("{:.2}", if s > 0.0 { d / s } else { f64::NAN })
            })
            .collect();
        let sw: f64 = pts.iter().map(|q| q.0).sum();
        let pm = pts.iter().map(|q| q.0 * q.2).sum::<f64>() / sw;
        let dry = pts.iter().filter(|q| q.2 < 0.25).map(|q| q.0).sum::<f64>() / sw;
        let c = |g: usize, k: usize| {
            let (s, n) = coasts[g][k];
            format!("{:.2} ({n})", if n > 0 { s / n as f64 } else { f64::NAN })
        };
        println!(
            "{seed:5} {coh:5.3} {:7.3} {:7.3} {pm:5.3} {dry:5.3} | {} / {} | {} / {} | {} / {} | {t_wind:.1}, {t_grid:.1}",
            r2(&|q| q.2),
            r2(&|q| q.3),
            c(0, 0),
            c(0, 1),
            c(1, 0),
            c(1, 1),
            c(2, 0),
            c(2, 1)
        );
        println!("{seed:5}   p < 0,25 par bande de 10° de |lat| (0-70°) : {}", bands.join(" "));
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let s = seeds(a.get(2));
    match a.get(1).map(String::as_str) {
        Some("loi") => loi(&s),
        Some("bandes") => bandes(&s),
        _ => eprintln!("usage : vent loi|bandes [seeds]"),
    }
}
