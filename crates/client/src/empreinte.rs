//! REJ : l'empreinte de ce que le client rejoue, pour comparer le WASM au
//! natif au bit près (`docs/ARCHITECTURE.md` §9).
//!
//! Le client régénère le terrain depuis la seed et rejoue la marche de
//! l'humain suivi ; le serveur fait les mêmes calculs en natif. Le même code
//! calcule ici une empreinte FNV-1a des bits de chaque grandeur, en natif
//! (exemple `empreinte`) et en WASM sous node (export `empreinte_rapport`,
//! feature `empreinte`) : deux rapports égaux disent que les deux machines
//! rejouent le même monde. Le témoin (bibliothèque standard contre façade
//! `Portable`) montre que l'instrument voit bien deux machines.

use cairn_core::{Portable, SimTime, WorldSeed};
use cairn_protocol::TrailTick;
use cairn_sim::climate::{Climate, sun_elevation_deg};
use cairn_sim::tile::baseline_biomass;
use cairn_sim::TaskKind;
use cairn_worldgen::{Biome, WorldGen};

use crate::humid::{HumidityGrid, SIM_STEP};
use crate::loupe::{Hour, hour_path};

/// FNV-1a 64 bits, octet par octet.
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    fn u8(&mut self, b: u8) {
        self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    fn u64(&mut self, v: u64) {
        v.to_le_bytes().iter().for_each(|&b| self.u8(b));
    }
    fn f64(&mut self, v: f64) {
        self.u64(v.to_bits());
    }
}

/// Seeds du terrain.
pub const SEEDS: [u64; 4] = [42, 1, 2, 3];

/// Période de la planète, en tuiles (le globe fini).
const PLANET: i64 = cairn_worldgen::DEFAULT_PLANET_PERIOD as i64;

/// Le centre des mesures locales : le premier point à terre d'une grille au
/// pas de 50 000 tuiles (100 km) sur toute la planète.
fn land_center(wg: &WorldGen) -> (i64, i64) {
    for j in 0..PLANET / 50_000 {
        for i in 0..PLANET / 50_000 {
            let (x, y) = (i * 50_000, j * 50_000);
            if wg.elevation(x, y) > 0.0 {
                return (x, y);
            }
        }
    }
    (0, 0)
}

/// Les points du terrain : toute la planète (128 × 128, pas de 62,5 km),
/// une grille locale (128 × 128, pas de 37 tuiles) et un bloc dense
/// (64 × 64) autour d'un point à terre.
fn terrain_points(wg: &WorldGen) -> Vec<(i64, i64)> {
    let mut pts = Vec::new();
    let pas = PLANET / 128;
    for j in 0..128 {
        for i in 0..128 {
            pts.push((i * pas, j * pas));
        }
    }
    let (cx, cy) = land_center(wg);
    for j in 0..128 {
        for i in 0..128 {
            pts.push((cx + (i - 64) * 37, cy + (j - 64) * 37));
        }
    }
    for j in 0..64 {
        for i in 0..64 {
            pts.push((cx + i, cy + j));
        }
    }
    pts
}

/// Une empreinte par couche que lit le client, pour une seed.
pub fn terrain(seed: u64) -> Vec<(&'static str, u64)> {
    let wg = WorldGen::new(WorldSeed(seed));
    let mut humid = HumidityGrid::new();
    let names = ["altitude", "temperature", "humidite", "biome", "biome_grille", "roche", "gisement", "biomasse"];
    let mut h: Vec<Fnv> = names.iter().map(|_| Fnv::new()).collect();
    // Le régime mesuré : points à terre, biomes vus.
    let (mut terre, mut biomes) = (0u64, std::collections::BTreeSet::new());
    for (x, y) in terrain_points(&wg) {
        let e = wg.elevation(x, y);
        terre += u64::from(e > 0.0);
        let t = wg.mean_temperature(x, y, e);
        let hu = humid.at(&wg, SIM_STEP, x, y);
        let bg = Biome::classify(e, t, hu);
        biomes.insert(bg);
        h[0].f64(e);
        h[1].f64(t);
        h[2].f64(hu);
        h[3].u8(wg.biome(x, y) as u8);
        h[4].u8(bg as u8);
        h[5].u8(wg.rock_type(x, y) as u8);
        h[6].u8(wg.deposit(x, y, e) as u8);
        h[7].u8(baseline_biomass(bg));
    }
    // La lumière : hauteur du soleil, 24 heures à 12 dates, sur 32 latitudes.
    let climate = Climate::new(&wg);
    let (cx, cy) = cairn_sim::scenario::reference_seed_point();
    let mut soleil = Fnv::new();
    for k in 0..32 {
        let lat = climate.latitude_deg(cx, cy + (k - 16) * 20_000);
        for d in 0..12 {
            for hr in 0..24 {
                soleil.f64(sun_elevation_deg(lat, SimTime { tick: (d * 30 * 24 + hr) as u64 }));
            }
        }
    }
    let mut out: Vec<(&'static str, u64)> = names.iter().zip(h).map(|(n, f)| (*n, f.0)).collect();
    out.push(("soleil", soleil.0));
    out.push(("points_a_terre", terre));
    out.push(("biomes_vus", biomes.len() as u64));
    out
}

/// Départs à terre autour du foyer de référence.
fn land_starts(wg: &WorldGen, n: usize) -> Vec<(f64, f64)> {
    let (cx, cy) = cairn_sim::scenario::reference_seed_point();
    let mut out = Vec::new();
    'grille: for j in 0..200i64 {
        for i in 0..200i64 {
            let (x, y) = (cx + (i - 100) * 311, cy + (j - 100) * 293);
            if wg.elevation(x, y) > 0.0 {
                out.push((x as f64 + 0.5, y as f64 + 0.5));
                if out.len() == n {
                    break 'grille;
                }
            }
        }
    }
    out
}

/// Empreintes de la marche (`walk_hour`) et de la loupe (`hour_path`),
/// seed 42 : 64 départs × 8 directions, sans puis avec une étape.
pub fn marche() -> Vec<(&'static str, u64)> {
    let wg = WorldGen::new(WorldSeed(42));
    let (mut fm, mut fl) = (Fnv::new(), Fnv::new());
    let mut kinds = [0u64; 3];
    let dirs: [(i64, i64); 8] = [(3_000, 0), (2_100, 2_100), (0, 3_000), (-2_100, 2_100), (-3_000, 0), (-2_100, -2_100), (0, -3_000), (2_100, -2_100)];
    for p in land_starts(&wg, 64) {
        for d in dirs {
            let target = (p.0 as i64 + d.0, p.1 as i64 + d.1);
            // Une étape : un crochet à mi-chemin, de côté.
            let step = vec![(p.0 as i64 + d.0 / 2 - d.1 / 5, p.1 as i64 + d.1 / 2 + d.0 / 5)];
            for steps in [Vec::new(), step] {
                let end = cairn_sim::walk_hour(&wg, p, target, &steps);
                fm.f64(end.0);
                fm.f64(end.1);
                let a = TrailTick { tick: 10, x: p.0, y: p.1, task: Some(TaskKind::Wander), target: None, steps: Vec::new() };
                // Le tick suivant à la position rejouée, puis à 5 et à 20 tuiles.
                for off in [0.0, 5.0, 20.0] {
                    let b = TrailTick { tick: 11, x: end.0 + off, y: end.1, task: Some(TaskKind::Wander), target: Some(target), steps: steps.clone() };
                    let (kind, path) = hour_path(&wg, &a, &b);
                    let k = match kind {
                        Hour::Replayed => 0u8,
                        Hour::Drawn => 1,
                        Hour::Differ => 2,
                    };
                    kinds[k as usize] += 1;
                    fl.u8(k);
                    fl.u64(path.len() as u64);
                    for q in path {
                        fl.f64(q.0);
                        fl.f64(q.1);
                    }
                }
            }
        }
    }
    vec![("walk_hour", fm.0), ("hour_path", fl.0), ("rejouees", kinds[0]), ("dessinees", kinds[1]), ("ecarts", kinds[2])]
}

/// Le témoin : 100 000 entrées par fonction, par la bibliothèque standard
/// (`std_…`, propre à chaque machine) et par la façade (`p_…`, la même partout).
#[allow(clippy::type_complexity)]
pub fn temoin() -> Vec<(String, u64)> {
    let mut s: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = move || {
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    let input: Vec<(f64, f64)> = (0..100_000).map(|_| (next(), next())).collect();
    let funcs: [(&str, fn(f64, f64) -> f64, fn(f64, f64) -> f64); 9] = [
        ("sin", |x, _| (x * 200.0 - 100.0).sin(), |x, _| (x * 200.0 - 100.0).sin_p()),
        ("cos", |x, _| (x * 200.0 - 100.0).cos(), |x, _| (x * 200.0 - 100.0).cos_p()),
        ("tan", |x, _| (x * 200.0 - 100.0).tan(), |x, _| (x * 200.0 - 100.0).tan_p()),
        ("asin", |x, _| (x * 2.0 - 1.0).asin(), |x, _| (x * 2.0 - 1.0).asin_p()),
        ("exp", |x, _| (x * 80.0 - 40.0).exp(), |x, _| (x * 80.0 - 40.0).exp_p()),
        ("ln", |x, _| (x * 1e6).ln(), |x, _| (x * 1e6).ln_p()),
        ("powf", |x, y| (x * 10.0).powf(y * 10.0 - 5.0), |x, y| (x * 10.0).powf_p(y * 10.0 - 5.0)),
        ("atan2", |x, y| (x - 0.5).atan2(y - 0.5), |x, y| (x - 0.5).atan2_p(y - 0.5)),
        ("hypot", |x, y| (x * 1e3).hypot(y * 1e3), |x, y| (x * 1e3).hypot_p(y * 1e3)),
    ];
    let mut out = Vec::new();
    for (name, std_f, p_f) in funcs {
        let (mut a, mut b) = (Fnv::new(), Fnv::new());
        for &(x, y) in &input {
            a.f64(std_f(x, y));
            b.f64(p_f(x, y));
        }
        out.push((format!("std_{name}"), a.0));
        out.push((format!("p_{name}"), b.0));
    }
    out
}

/// Le rapport complet, une ligne par empreinte : `groupe clé valeur`.
pub fn rapport() -> String {
    let mut s = String::new();
    for seed in SEEDS {
        for (k, v) in terrain(seed) {
            s += &format!("terrain{seed} {k} {v:016x}\n");
        }
    }
    for (k, v) in marche() {
        s += &format!("marche {k} {v:016x}\n");
    }
    for (k, v) in temoin() {
        s += &format!("temoin {k} {v:016x}\n");
    }
    s
}

#[cfg(feature = "empreinte")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn empreinte_rapport() -> String {
    rapport()
}

/// J2-e, e0 : l'altitude et la température de `n` points répartis sur le globe (spirale de Fibonacci), en une
/// empreinte des bits (FNV-1a). L'appelant chronomètre ; la même valeur en natif et en WASM dit le même terrain.
/// La pluie n'y est pas : elle demande la grille de climat (≈ 30 s), que le client recevra toute faite.
pub fn globe_points(seed: u64, n: u32) -> u64 {
    use cairn_core::Portable;
    let g = cairn_core::globe::Globe::CAIRN;
    let wg = cairn_worldgen::WorldGen::globe(cairn_core::WorldSeed(seed), g);
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for i in 0..n {
        let z = 1.0 - (2.0 * f64::from(i) + 1.0) / f64::from(n);
        let r = (1.0 - z * z).sqrt();
        let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos_p();
        let (x, y) = g.tile_of(g.from_sphere([r * c, r * s, z]));
        let e = wg.elevation(x, y);
        for bits in [e.to_bits(), wg.mean_temperature(x, y, e).to_bits()] {
            h = (h ^ bits).wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

#[cfg(feature = "empreinte")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn globe_points_wasm(seed: u32, n: u32) -> String {
    format!("{:016x}", globe_points(u64::from(seed), n))
}
