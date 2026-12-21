//! J2-e : exporte un vrai globe pour la maquette des vues (`docs/domaines/interface/chantiers/J2-e.md`) : le globe
//! entier, puis deux régions emboîtées autour d'un lieu varié (côte, relief, plusieurs biomes).
//!
//! `cargo run --release -p cairn-client --example globe_export -- [seed] [dossier] [largeur du globe]`
//!
//! Fichiers (petit-boutistes), chacun f32 altitude (m), puis u8 biome, puis u8 couvert des houppiers, ligne par ligne :
//! - `globe.bin` : projection équirectangulaire (nord en haut, longitude de −180° à 180°) ;
//! - `region.bin` (96 km, 1 sommet tous les 128 m) et `pres.bin` (8 km, tous les 8 m) : plan tangent au lieu, nord en
//!   haut, est à droite, distances vraies le long des grands cercles.
//!
//! `meta.json` décrit le tout.

use cairn_client::decor::canopy_cover;
use cairn_client::iso::ELEVATION_M;
use cairn_core::globe::Globe;
use cairn_core::scale::km_to_tiles;
use cairn_core::{Portable, WorldSeed};
use cairn_worldgen::{Biome, WorldGen};
use std::f64::consts::PI;
use std::io::Write;
use std::time::Instant;

type Sommet = (f32, u8, u8);

fn lire(wg: &WorldGen, (x, y): (i64, i64)) -> Sommet {
    let e = wg.elevation(x, y);
    let t = wg.mean_temperature(x, y, e);
    let b = Biome::classify(wg.biome_elevation(e), t, wg.precipitation(x, y));
    let couvert = if e > 0.0 { (canopy_cover(x as f64, y as f64, b) * 255.0).round() as u8 } else { 0 };
    ((e * ELEVATION_M) as f32, b as u8, couvert)
}

/// Une grille lue sur deux fils (la VM a deux cœurs), rendue dans l'ordre des lignes.
fn grille(wg: &WorldGen, l: usize, h: usize, tuile: &(dyn Fn(usize, usize) -> (i64, i64) + Sync)) -> Vec<Sommet> {
    let lignes = |j0: usize, j1: usize| -> Vec<Sommet> {
        (j0..j1).flat_map(|j| (0..l).map(move |i| (i, j))).map(|(i, j)| lire(wg, tuile(i, j))).collect()
    };
    std::thread::scope(|s| {
        let bas = s.spawn(|| lignes(h / 2, h));
        let mut haut = lignes(0, h / 2);
        haut.extend(bas.join().expect("fil du bas"));
        haut
    })
}

fn ecrire(chemin: &str, g: &[Sommet]) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(chemin).expect(chemin));
    for s in g {
        f.write_all(&s.0.to_le_bytes()).unwrap();
    }
    f.write_all(&g.iter().map(|s| s.1).collect::<Vec<_>>()).unwrap();
    f.write_all(&g.iter().map(|s| s.2).collect::<Vec<_>>()).unwrap();
}

/// Le lieu le plus varié des latitudes 25-55° : dans une fenêtre de ≈ 30 km, le nombre de biomes de terre (chacun
/// ≥ 5 %) et l'amplitude du relief, avec une côte. Un choix de cadrage pour la maquette, rien du monde n'en dépend.
fn lieu(g: &[Sommet], l: usize, h: usize) -> (f64, f64) {
    let r = l / 128;
    let (mut mieux, mut ou) = (f64::NEG_INFINITY, (0.7, 0.0));
    for j in (r..h - r).step_by(r / 2) {
        let lat = PI * (0.5 - (j as f64 + 0.5) / h as f64);
        if !(25.0..55.0).contains(&lat.to_degrees().abs()) {
            continue;
        }
        for i in (0..l).step_by(r / 2) {
            if g[j * l + i].0 <= 0.0 {
                continue;
            }
            let (mut compte, mut terre, mut max, mut n) = ([0usize; 12], 0usize, 0.0f32, 0usize);
            for dj in 0..=2 * r {
                for di in 0..=2 * r {
                    let s = g[(j + dj - r) * l + (i + di + l - r) % l];
                    n += 1;
                    max = max.max(s.0);
                    if s.0 > 0.0 {
                        terre += 1;
                        compte[s.1 as usize] += 1;
                    }
                }
            }
            let part = terre as f64 / n as f64;
            if !(0.55..0.9).contains(&part) {
                continue;
            }
            let biomes = compte.iter().filter(|&&c| c * 20 >= n).count() as f64;
            let note = biomes + f64::from(max) / 1500.0;
            if note > mieux {
                (mieux, ou) = (note, (lat, 2.0 * PI * ((i as f64 + 0.5) / l as f64) - PI));
            }
        }
    }
    ou
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = a.first().and_then(|s| s.parse().ok()).unwrap_or(1_845_444_836);
    let out = a.get(1).cloned().unwrap_or_else(|| "out/j2e".into());
    let l: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2048);
    let h = l / 2;
    std::fs::create_dir_all(&out).unwrap();
    let g = Globe::CAIRN;
    let wg = WorldGen::globe(WorldSeed(seed), g);

    let t = Instant::now();
    wg.humidity_grid_globe(&g);
    let grilles_s = t.elapsed().as_secs_f64();

    let sphere = |lat: f64, lon: f64| {
        let ((sa, ca), (so, co)) = (lat.sin_cos_p(), lon.sin_cos_p());
        g.from_sphere([ca * co, ca * so, sa])
    };
    let t = Instant::now();
    let globe = grille(&wg, l, h, &|i, j| {
        g.tile_of(sphere(PI * (0.5 - (j as f64 + 0.5) / h as f64), 2.0 * PI * ((i as f64 + 0.5) / l as f64) - PI))
    });
    let globe_s = t.elapsed().as_secs_f64();
    ecrire(&format!("{out}/globe.bin"), &globe);

    let (lat, lon) = lieu(&globe, l, h);
    let c = sphere(lat, lon);
    let nord = g.north(c);
    let est = (-nord.1, nord.0);
    let mut regions = String::new();
    for (nom, km, n) in [("region", 96.0, 751usize), ("pres", 8.0, 1001)] {
        let t = Instant::now();
        let pas = km_to_tiles(km) / (n - 1) as f64;
        let demi = (n - 1) as f64 / 2.0;
        let v = grille(&wg, n, n, &|i, j| {
            let (e, no) = ((i as f64 - demi) * pas, (demi - j as f64) * pas);
            g.tile_of(g.advance(c, (est.0 * e + nord.0 * no, est.1 * e + nord.1 * no)).0)
        });
        ecrire(&format!("{out}/{nom}.bin"), &v);
        let (min, max) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), s| (a.min(s.0), b.max(s.0)));
        println!("{nom} : {n} × {n}, altitude {min:.0} à {max:.0} m, {:.1} s", t.elapsed().as_secs_f64());
        regions += &format!(",\"{nom}\":{{\"km\":{km},\"n\":{n}}}");
    }
    std::fs::write(
        format!("{out}/meta.json"),
        format!(
            "{{\"seed\":{seed},\"rayon_km\":305.6,\"globe\":{{\"l\":{l},\"h\":{h}}},\"lat\":{:.4},\"lon\":{:.4}{regions}}}",
            lat.to_degrees(),
            lon.to_degrees()
        ),
    )
    .unwrap();
    println!(
        "seed {seed} : grilles {grilles_s:.1} s, globe {l} × {h} {globe_s:.1} s ; lieu {:.1}° de latitude, {:.1}° de longitude",
        lat.to_degrees(),
        lon.to_degrees()
    );
}
