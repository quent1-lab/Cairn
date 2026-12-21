//! J2-a2 — la carte du globe (`docs/domaines/monde/chantiers/J2-a2.md`).
//!
//! Deux images par seed, chacune en quatre couches (altitude, température, humidité, biomes) :
//! - `out/globe_<seed>_eqr.png` : projection équirectangulaire (longitude en x, de −180° à 180° ; latitude en y, du
//!   pôle nord en haut au pôle sud en bas) ;
//! - `out/globe_<seed>_faces.png` : les six faces du cube-sphère, chacune dans le sens de sa grille (u vers la
//!   droite, v vers le bas ; faces 0 à 2 en haut, 3 à 5 en bas), telles que l'atlas les adresse.
//!
//! Pas d'hydrologie : elle travaille sur une région rectangulaire et n'est pas portée sur le globe (J2-a2, décision 5).
//!
//! `cargo run --release -p cairn-worldgen --example globe_png -- [seeds] [largeur de la projection en pixels]`

use cairn_core::globe::Globe;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::{Biome, WorldGen, WorldGenConfig};
use image::{Rgb, RgbImage};
use rayon::prelude::*;
use std::f64::consts::PI;
use std::time::Instant;

#[path = "commun/palette.rs"]
mod palette;
#[path = "commun/forme.rs"]
mod forme;
use palette::{HYPSO_STOPS, MOISTURE_STOPS, THERMAL_STOPS, biome_color, darken_if, gradient};

/// Les quatre couleurs d'une tuile : altitude, température, humidité, biome.
fn couleurs(w: &WorldGen, t: (i64, i64)) -> [Rgb<u8>; 4] {
    let e = w.elevation(t.0, t.1);
    let temp = w.mean_temperature(t.0, t.1, e);
    let h = w.humidity(t.0, t.1);
    let mer = e <= 0.0;
    [
        // La mer ramenée (REL-c) se montre à sa profondeur de la Terre.
        gradient(HYPSO_STOPS, w.biome_elevation(e)),
        darken_if(mer, gradient(THERMAL_STOPS, temp)),
        darken_if(mer, gradient(MOISTURE_STOPS, h)),
        // Les biomes lisent la pluie (SUB-1) ; la couche d'humidité montre l'eau de l'air.
        Rgb(biome_color(Biome::classify(w.biome_elevation(e), temp, w.precipitation(t.0, t.1)))),
    ]
}

/// Rend une image de `largeur × hauteur` pixels en quatre couches disposées 2 × 2 ; `tuile(px, py)` donne la tuile
/// d'un pixel, `None` pour un pixel vide.
fn rendre(w: &WorldGen, largeur: u32, hauteur: u32, tuile: &(dyn Fn(u32, u32) -> Option<(i64, i64)> + Sync)) -> RgbImage {
    let lignes: Vec<Vec<[Rgb<u8>; 4]>> = (0..hauteur)
        .into_par_iter()
        .map(|py| {
            (0..largeur).map(|px| tuile(px, py).map_or([Rgb([16, 16, 20]); 4], |t| couleurs(w, t))).collect()
        })
        .collect();
    let marge = 8;
    let mut img = RgbImage::from_pixel(2 * largeur + marge, 2 * hauteur + marge, Rgb([16, 16, 20]));
    for (py, ligne) in lignes.iter().enumerate() {
        for (px, c) in ligne.iter().enumerate() {
            for (k, couleur) in c.iter().enumerate() {
                let (ox, oy) = ((k as u32 % 2) * (largeur + marge), (k as u32 / 2) * (hauteur + marge));
                img.put_pixel(ox + px as u32, oy + py as u32, *couleur);
            }
        }
    }
    img
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds: Vec<u64> = args
        .next()
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![42]);
    let largeur: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1024);
    let g = Globe::CAIRN;
    std::fs::create_dir_all("out").expect("dossier out");
    for seed in seeds {
        // Variantes du mélange (HUM-2a) : `HUM_R`, `HUM_REMONTEE` ; `GLOBE_PNG_SUFFIXE` s'ajoute au nom des images ;
        // `GLOBE_PNG_EQR_SEUL` saute les six faces.
        let mut cfg = WorldGenConfig::default();
        if let Ok(r) = std::env::var("HUM_R") {
            cfg.humidity.eddy_ratio = r.parse().unwrap();
        }
        cfg.humidity.grid = std::env::var("HUM_REMONTEE").is_err();
        if let Ok(l) = std::env::var("HUM_LAMBDA") {
            cfg.humidity.recycling_length_km = l.parse().unwrap();
        }
        // EAU-b2 : la vitesse à laquelle λρ est mesurée, en m/s (0 : λρ lue au v̄ de la sphère, comme SEC).
        if let Ok(u) = std::env::var("HUM_LAMBDA_VITESSE") {
            cfg.humidity.recycling_speed = u.parse().unwrap();
        }
        // SUB-2 : la descente au pic de la ceinture subtropicale, en hPa/j (0 : sans subsidence).
        if let Ok(o) = std::env::var("HUM_SUB") {
            cfg.humidity.subsidence_omega_peak = o.parse().unwrap();
        }
        // PLU-b : la pente de l'ascendance, par hPa/j (0 : éteinte).
        if let Ok(a) = std::env::var("HUM_ASC") {
            cfg.humidity.ascent_slope = a.parse().unwrap();
        }
        // OMB : le mélange qui paie le relief (0 : éteint).
        if let Ok(o) = std::env::var("HUM_OMB") {
            cfg.humidity.eddy_pays_relief = o != "0";
        }
        // OMB, instrument : le nombre de tronçons d'un saut, et la pluie des sauts dans p (0 : non comptée).
        if let Ok(n) = std::env::var("HUM_OMB_TRONCONS") {
            cfg.humidity.eddy_jump_pieces = n.parse().unwrap();
        }
        if let Ok(o) = std::env::var("HUM_OMB_PLUIE") {
            cfg.humidity.eddy_jump_rain = o != "0";
        }
        // VLO : le vent stationnaire du globe (0 : éteint).
        if let Ok(v) = std::env::var("VLO") {
            cfg.wind.stationary = v != "0";
        }
        // HUM-2b : le nombre de moments de l'année (0 : pas de saison) et les bouts de la fourchette (`bas`, `haut`).
        if let Ok(n) = std::env::var("SAI_N") {
            cfg.wind.season_nodes = n.parse().unwrap();
        }
        match std::env::var("SAI_BOUT").as_deref() {
            Ok("bas") => cfg.wind.season_shift_deg = [7.2, 3.3, 0.5],
            Ok("haut") => cfg.wind.season_shift_deg = [11.7, 4.5, 4.7],
            _ => {}
        }
        // PLT : la forme des plateaux et des zones de rugosité.
        forme::appliquer(&mut cfg);
        let suffixe = std::env::var("GLOBE_PNG_SUFFIXE").unwrap_or_default();
        let w = WorldGen::globe_with_config(WorldSeed(seed), g, cfg);
        let t0 = Instant::now();
        // Projection équirectangulaire.
        let (lw, lh) = (largeur, largeur / 2);
        let eqr = |px: u32, py: u32| {
            let lon = -PI + (px as f64 + 0.5) / lw as f64 * 2.0 * PI;
            let lat = PI / 2.0 - (py as f64 + 0.5) / lh as f64 * PI;
            let ((sa, ca), (so, co)) = (lat.sin_cos_p(), lon.sin_cos_p());
            Some(g.tile_of(g.from_sphere([ca * co, ca * so, sa])))
        };
        let chemin = format!("out/globe_{seed}{suffixe}_eqr.png");
        rendre(&w, lw, lh, &eqr).save(&chemin).expect("écriture PNG");
        println!("{chemin} ({:.0} s)", t0.elapsed().as_secs_f64());
        if std::env::var("GLOBE_PNG_EQR_SEUL").is_ok() {
            continue;
        }
        // Les six faces, 3 × 2, chacune de `largeur / 4` pixels de côté.
        let t0 = Instant::now();
        let s = largeur / 4;
        let ecart = 4;
        let faces = |px: u32, py: u32| {
            let (col, ligne) = (px / (s + ecart), py / (s + ecart));
            let (a, b) = (px % (s + ecart), py % (s + ecart));
            if a >= s || b >= s {
                return None;
            }
            let f = (ligne * 3 + col) as f64;
            let n = g.n as f64;
            let pos = g.atlas(f as usize, (a as f64 + 0.5) / s as f64 * n, (b as f64 + 0.5) / s as f64 * n);
            Some(g.tile_of(pos))
        };
        let chemin = format!("out/globe_{seed}{suffixe}_faces.png");
        rendre(&w, 3 * s + 2 * ecart, 2 * s + ecart, &faces).save(&chemin).expect("écriture PNG");
        println!("{chemin} ({:.0} s)", t0.elapsed().as_secs_f64());
    }
}
