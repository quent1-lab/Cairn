//! E3D : exporte une région du vrai monde pour l'essai de vue 3D
//! (`docs/domaines/interface/chantiers/E3D.md`) : altitudes et biomes sur une
//! grille, décor du client (arbres, buissons, rochers), et un terrain lointain.
//!
//! `cargo run --release -p cairn-client --example e3d_export [seed] [cx] [cy] [dossier]`
//!
//! Fichiers (petit-boutistes) : `pres.bin` et `loin.bin` = f32 altitude (m) puis
//! u8 biome, par sommet, ligne par ligne ; `decor.bin` = par objet u16 x·16,
//! u16 y·16 (en tuiles depuis le coin de la région), u8 sorte, u8 variante ;
//! `meta.json` décrit le tout.

use cairn_client::decor::{decor_at, DecorKind};
use cairn_client::humid::HumidityGrid;
use cairn_client::iso::ELEVATION_M;
use cairn_core::WorldSeed;
use cairn_worldgen::{Biome, WorldGen};
use std::io::Write;

/// Une grille de `n` × `n` sommets espacés de `step` tuiles, coin en (x0, y0).
fn grille(wg: &WorldGen, hum: &mut HumidityGrid, x0: i64, y0: i64, n: i64, step: i64) -> (Vec<f32>, Vec<u8>) {
    let mut alt = Vec::with_capacity((n * n) as usize);
    let mut bio = Vec::with_capacity((n * n) as usize);
    for j in 0..n {
        for i in 0..n {
            let (x, y) = (x0 + i * step, y0 + j * step);
            let e = wg.elevation(x, y);
            let t = wg.mean_temperature(x, y, e);
            let b = Biome::classify(e, t, hum.at(wg, 64, x, y));
            alt.push((e * ELEVATION_M) as f32);
            bio.push(b as u8);
        }
    }
    (alt, bio)
}

fn ecrit(chemin: &str, alt: &[f32], bio: &[u8]) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(chemin).expect(chemin));
    for a in alt {
        f.write_all(&a.to_le_bytes()).unwrap();
    }
    f.write_all(bio).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = a.first().and_then(|s| s.parse().ok()).unwrap_or(42);
    let cx: i64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(749_860);
    let cy: i64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1_049_860);
    let out = a.get(3).cloned().unwrap_or_else(|| "out/e3d".into());
    std::fs::create_dir_all(&out).unwrap();
    let wg = WorldGen::new(WorldSeed(seed));
    let mut hum = HumidityGrid::new();

    // Région proche : 2 048 tuiles (≈ 4,1 km), un sommet toutes les 2 tuiles (4 m).
    let (n_tuiles, pas) = (2048i64, 2i64);
    let n = n_tuiles / pas + 1;
    let (x0, y0) = (cx - n_tuiles / 2, cy - n_tuiles / 2);
    let t = std::time::Instant::now();
    let (alt, bio) = grille(&wg, &mut hum, x0, y0, n, pas);
    ecrit(&format!("{out}/pres.bin"), &alt, &bio);

    // Terrain lointain : 16 000 tuiles (32 km), un sommet toutes les 32 tuiles (64 m).
    let (nl_tuiles, pasl) = (16_000i64, 32i64);
    let nl = nl_tuiles / pasl + 1;
    let (xl, yl) = (cx - nl_tuiles / 2, cy - nl_tuiles / 2);
    let (altl, biol) = grille(&wg, &mut hum, xl, yl, nl, pasl);
    ecrit(&format!("{out}/loin.bin"), &altl, &biol);

    // Décor : chaque tuile de la région, biome et altitude du sommet le plus proche.
    let mut decor = std::io::BufWriter::new(std::fs::File::create(format!("{out}/decor.bin")).unwrap());
    let mut compte = [0u64; 7];
    for ty in 0..n_tuiles {
        for tx in 0..n_tuiles {
            let k = ((ty + pas / 2) / pas * n + (tx + pas / 2) / pas) as usize;
            let biome = biome_de(bio[k]);
            let e = f64::from(alt[k]) / ELEVATION_M;
            let Some(d) = decor_at(x0 + tx, y0 + ty, biome, e) else { continue };
            let sorte = d.kind as u8;
            if matches!(d.kind, DecorKind::Grass | DecorKind::DryGrass) {
                continue;
            }
            compte[sorte as usize] += 1;
            let (qx, qy) = (((d.x - x0 as f64) * 16.0) as u16, ((d.y - y0 as f64) * 16.0) as u16);
            decor.write_all(&qx.to_le_bytes()).unwrap();
            decor.write_all(&qy.to_le_bytes()).unwrap();
            decor.write_all(&[sorte, d.variant]).unwrap();
        }
    }
    decor.flush().unwrap();
    let total: u64 = compte.iter().sum();
    let meta = format!(
        "{{\"seed\":{seed},\"tuile_m\":2,\"pres\":{{\"x0\":{x0},\"y0\":{y0},\"n\":{n},\"pas\":{pas}}},\"loin\":{{\"x0\":{xl},\"y0\":{yl},\"n\":{nl},\"pas\":{pasl}}},\"decor\":{total},\"sortes\":[\"feuillu\",\"conifere\",\"tropical\",\"buisson\",\"herbe\",\"herbe_seche\",\"rocher\"],\"biomes\":[\"ocean\",\"cote\",\"glacier\",\"toundra\",\"taiga\",\"desert_froid\",\"steppe\",\"prairie\",\"foret_temperee\",\"desert_chaud\",\"savane\",\"foret_tropicale\"]}}"
    );
    std::fs::write(format!("{out}/meta.json"), meta).unwrap();
    println!(
        "région {n}×{n} sommets, lointain {nl}×{nl} ; décor {total} (feuillus {}, conifères {}, tropicaux {}, buissons {}, rochers {}) ; {:.1} s",
        compte[0], compte[1], compte[2], compte[3], compte[6],
        t.elapsed().as_secs_f64()
    );
}

fn biome_de(b: u8) -> Biome {
    use Biome::*;
    [Ocean, Coast, Glacier, Tundra, Taiga, ColdDesert, Steppe, Grassland, TemperateForest, HotDesert, Savanna, TropicalForest][b as usize]
}
