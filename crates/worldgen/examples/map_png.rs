//! Rend une région du monde en PNG, une image par couche du pipeline :
//! altitude (hypsométrique), température (thermique), humidité (aridité),
//! biomes (avec rivières et lacs superposés).
//!
//! Usage : cargo run --release -p cairn-worldgen --example map_png -- [seed] [tuiles/pixel]
//! Le second argument zoome (1 tuile = 2 m) :
//!   ~8      → village (~16 km de côté)
//!   ~256    → région  (~500 km)
//!   ~4096   → monde   (~8000 km, pôle à pôle) — défaut
//! Sortie : out/map_<seed>_{alt,temp,hum,bio}.png

use std::collections::BTreeMap;
use std::time::Instant;

use cairn_core::WorldSeed;
use cairn_core::scale::km_to_tiles;
use cairn_worldgen::{
    Biome, Deposit, FREEZE_STILL_C, Hydrology, HydrologyConfig, Region, RockType, Water, WorldGen,
};
use rayon::prelude::*;

#[path = "commun/palette.rs"]
mod palette;
use palette::{HYPSO_STOPS, MOISTURE_STOPS, THERMAL_STOPS, biome_color, darken_if, gradient};

/// Glace de surface sur eau courante/lac gelé, et banquise (mer gelée).
const ICE: [u8; 3] = [206, 222, 236];
const SEA_ICE: [u8; 3] = [176, 198, 220];

/// Côté de l'image en pixels.
const SIZE: u32 = 1024;
/// Échelle par défaut : 1 pixel = N tuiles. À 4096 (× 1024 px × 2 m/tuile),
/// la carte couvre ~8000 km, soit un cycle de latitude complet — vue monde.
const DEFAULT_TILES_PER_PX: i64 = 4096;




fn main() {
    let seed: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(42);
    let tiles_per_px: i64 = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .filter(|&t| t > 0)
        .unwrap_or(DEFAULT_TILES_PER_PX);
    // Centre de la vue en km (args 3 et 4) : par défaut l'origine. Permet
    // d'inspecter un continent précis ou un pôle sans être coincé sur (0, 0).
    let center_x = km_to_tiles(arg_f64(3).unwrap_or(0.0)) as i64;
    let center_y = km_to_tiles(arg_f64(4).unwrap_or(0.0)) as i64;

    let world = WorldGen::new(WorldSeed(seed));
    let half = (SIZE as i64 * tiles_per_px) / 2;
    let to_tile_x = |px: u32| center_x + i64::from(px) * tiles_per_px - half;
    let to_tile_y = |py: u32| center_y + i64::from(py) * tiles_per_px - half;
    let start = Instant::now();

    // Calcul parallèle par rangées ; `map` préserve l'ordre, le résultat
    // est donc identique au calcul séquentiel — déterminisme conservé.
    let rows: Vec<Vec<(f64, f64, f64)>> = (0..SIZE)
        .into_par_iter()
        .map(|py| {
            (0..SIZE)
                .map(|px| {
                    let (x, y) = (to_tile_x(px), to_tile_y(py));
                    let e = world.elevation(x, y);
                    let t = world.mean_temperature(x, y, e);
                    let h = world.humidity(x, y);
                    (e, t, h)
                })
                .collect()
        })
        .collect();

    let elapsed = start.elapsed();

    // Hydrologie sur la fenêtre rendue, une macro-cellule par pixel. Bornée
    // par construction : les rivières venues de hors-champ n'existent pas
    // (limite assumée du calcul en fenêtre, levée plus tard au chunking).
    let region = Region {
        origin_x: center_x - half,
        origin_y: center_y - half,
        width: SIZE as usize,
        height: SIZE as usize,
        tiles_per_cell: tiles_per_px,
    };
    let hydro_cfg = HydrologyConfig::default();
    let river_threshold = hydro_cfg.river_threshold;
    let hydro = Hydrology::compute(region, &hydro_cfg, |x, y| world.elevation(x, y));

    let mut img_alt = image::RgbImage::new(SIZE, SIZE);
    let mut img_temp = image::RgbImage::new(SIZE, SIZE);
    let mut img_hum = image::RgbImage::new(SIZE, SIZE);
    let mut img_bio = image::RgbImage::new(SIZE, SIZE);
    let mut img_geo = image::RgbImage::new(SIZE, SIZE);
    let mut img_dep = image::RgbImage::new(SIZE, SIZE);
    let mut land_px: u64 = 0;
    let mut biome_counts: BTreeMap<Biome, u64> = BTreeMap::new();
    let mut deposit_counts: BTreeMap<Deposit, u64> = BTreeMap::new();

    for (py, row) in rows.iter().enumerate() {
        for (px, &(e, t, h)) in row.iter().enumerate() {
            let (px, py) = (px as u32, py as u32);
            let (tx, ty) = (to_tile_x(px), to_tile_y(py));
            if e > 0.0 {
                land_px += 1;
            }
            let biome = Biome::classify(e, t, h);
            *biome_counts.entry(biome).or_insert(0) += 1;

            // L'hydrologie prime sur le biome climatique : une rivière ou un
            // lac recouvre la couleur de terrain. La surface gelée (dérivée de
            // la température) recouvre à son tour l'eau liquide.
            let water = hydro.water_at(tx, ty);
            let ocean = matches!(biome, Biome::Ocean | Biome::Coast);
            let bio_rgb = match water {
                Water::River if water.frozen(t) => ICE,
                Water::River => [48, 96, 176],
                Water::Lake if water.frozen(t) => ICE,
                Water::Lake => [40, 82, 150],
                // La mer/côte : gel via le seuil « eau stagnante ».
                _ if ocean && t < FREEZE_STILL_C => SEA_ICE,
                _ => biome_color(biome),
            };

            // Géologie : roche en fond, gisement en surimpression. En mer,
            // fond sombre.
            let deposit = if e > 0.0 {
                let d = world.deposit(tx, ty, e);
                *deposit_counts.entry(d).or_insert(0) += 1;
                d
            } else {
                Deposit::None
            };
            let geo_rgb = if e <= 0.0 {
                [20, 32, 52]
            } else {
                match deposit {
                    Deposit::None => rock_color(world.rock_type(tx, ty)),
                    d => deposit_color(d),
                }
            };
            // Overlay dépôts-seuls : fond neutre, gisements vifs — cuivre et
            // étain doivent former des amas distincts et éloignés.
            let dep_rgb = if e <= 0.0 {
                [16, 22, 30]
            } else {
                match deposit {
                    Deposit::None => [46, 48, 52],
                    d => deposit_color(d),
                }
            };

            img_alt.put_pixel(px, py, gradient(HYPSO_STOPS, e));
            // Océans assombris sur les cartes dérivées : le trait de côte
            // reste lisible sans masquer le champ affiché.
            img_temp.put_pixel(px, py, darken_if(e <= 0.0, gradient(THERMAL_STOPS, t)));
            img_hum.put_pixel(px, py, darken_if(e <= 0.0, gradient(MOISTURE_STOPS, h)));
            img_bio.put_pixel(px, py, image::Rgb(bio_rgb));
            img_geo.put_pixel(px, py, image::Rgb(geo_rgb));
            img_dep.put_pixel(px, py, image::Rgb(dep_rgb));
        }
    }

    // Élargissement des rivières selon le débit : le D8 concentre le flux en
    // une ligne d'une cellule. Un fleuve (forte accumulation) mérite d'être
    // plus large qu'un ruisseau — on dilate les cellules-rivières d'un rayon
    // croissant avec l'accumulation. L'état gelé suit la température locale.
    for py in 0..SIZE {
        for px in 0..SIZE {
            let (tx, ty) = (to_tile_x(px), to_tile_y(py));
            if hydro.water_at(tx, ty) != Water::River {
                continue;
            }
            let extra = river_extra_width(hydro.accumulation_at(tx, ty), river_threshold);
            if extra == 0 {
                continue;
            }
            for dy in -extra..=extra {
                for dx in -extra..=extra {
                    let (nx, ny) = (px as i64 + dx, py as i64 + dy);
                    if nx < 0 || ny < 0 || nx >= SIZE as i64 || ny >= SIZE as i64 {
                        continue;
                    }
                    let (nx, ny) = (nx as u32, ny as u32);
                    let t = rows[ny as usize][nx as usize].1;
                    let color = if Water::River.frozen(t) { ICE } else { [48, 96, 176] };
                    img_bio.put_pixel(nx, ny, image::Rgb(color));
                }
            }
        }
    }

    std::fs::create_dir_all("out").expect("création du dossier out/");
    for (img, layer) in [
        (&img_alt, "alt"),
        (&img_temp, "temp"),
        (&img_hum, "hum"),
        (&img_bio, "bio"),
        (&img_geo, "geo"),
        (&img_dep, "dep"),
    ] {
        img.save(format!("out/map_{seed}_{layer}.png"))
            .expect("écriture du PNG");
    }

    // Montage : toutes les couches d'un même continent dans une image, pour
    // comparer les étages du pipeline d'un coup d'œil. La 6ᵉ case est
    // l'overlay dépôts-seuls (amas cuivre/étain).
    save_montage(seed, &[&img_alt, &img_temp, &img_hum, &img_bio, &img_geo, &img_dep]);

    let land_pct = 100.0 * land_px as f64 / (u64::from(SIZE) * u64::from(SIZE)) as f64;
    println!(
        "out/map_{seed}_{{alt,temp,hum,bio,geo,dep}}.png — terres émergées : {land_pct:.1} % — calcul : {elapsed:.2?}"
    );

    // Répartition des biomes terrestres, en % des terres émergées.
    let mut land_biomes: Vec<(Biome, u64)> = biome_counts
        .into_iter()
        .filter(|(b, _)| !matches!(b, Biome::Ocean | Biome::Coast))
        .collect();
    land_biomes.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    for (biome, n) in land_biomes {
        println!("  {:>5.1} %  {}", 100.0 * n as f64 / land_px as f64, biome.name());
    }

    // Gisements, en % des tuiles de terre.
    println!("  gisements (% des terres) :");
    let mut deposits: Vec<(Deposit, u64)> = deposit_counts
        .into_iter()
        .filter(|(d, _)| !matches!(d, Deposit::None))
        .collect();
    deposits.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    for (deposit, n) in deposits {
        println!("    {:>5.2} %  {}", 100.0 * n as f64 / land_px as f64, deposit.name());
    }
}

/// Fond de roche (teintes sourdes) pour la couche géologie.
fn rock_color(rock: RockType) -> [u8; 3] {
    match rock {
        RockType::Sedimentary => [150, 140, 116],
        RockType::Metamorphic => [116, 116, 132],
        RockType::Igneous => [96, 84, 84],
    }
}

/// Couleur vive d'un gisement, en surimpression sur la roche.
fn deposit_color(deposit: Deposit) -> [u8; 3] {
    match deposit {
        Deposit::None => [0, 0, 0],
        Deposit::Flint => [60, 60, 66],
        Deposit::Clay => [176, 122, 88],
        Deposit::Obsidian => [24, 20, 32],
        Deposit::Copper => [214, 128, 64],
        Deposit::Tin => [180, 200, 210],
        Deposit::Gold => [240, 208, 72],
        Deposit::Iron => [150, 80, 60],
    }
}


/// Argument de ligne de commande à la position `n`, parsé en f64.
fn arg_f64(n: usize) -> Option<f64> {
    std::env::args().nth(n).and_then(|s| s.parse().ok())
}

/// Rayon d'élargissement d'une rivière (en pixels) selon son débit accumulé,
/// exprimé en multiples du seuil de rivière. Ruisseau = 0 (1 px), grand
/// fleuve = jusqu'à 2 px de plus de chaque côté. Modéré : un élargissement
/// trop fort accentue la géométrie anguleuse du D8.
fn river_extra_width(accum: f32, threshold: f32) -> i64 {
    match accum / threshold {
        r if r >= 12.0 => 2,
        r if r >= 4.0 => 1,
        _ => 0,
    }
}

/// Assemble les couches en une seule image (grille 3×2), chacune réduite de
/// moitié, pour visualiser tout le pipeline d'un continent d'un coup.
fn save_montage(seed: u64, layers: &[&image::RgbImage]) {
    use image::imageops::{FilterType, overlay, resize};
    let (cw, ch) = (SIZE / 2, SIZE / 2);
    let (cols, rows) = (3u32, 2u32);
    let mut montage = image::RgbImage::from_pixel(cw * cols, ch * rows, image::Rgb([16, 16, 20]));
    for (i, layer) in layers.iter().enumerate() {
        let small = resize(*layer, cw, ch, FilterType::Nearest);
        let (col, row) = (i as u32 % cols, i as u32 / cols);
        overlay(&mut montage, &small, i64::from(col * cw), i64::from(row * ch));
    }
    montage
        .save(format!("out/map_{seed}_montage.png"))
        .expect("écriture du montage");
}


