//! J2-e, e1 : prépare les tuiles d'un globe pour la page `/globe/` (`cairn_client::tuiles`).
//!
//! `cargo run --release -p cairn-client --example globe_tuiles -- [seed] [dossier] [niveau le plus fin] [commit]`
//! Sortie : `monde.json`, `climat.bin` (le paquet de climat, pour les fils de fond du navigateur) et
//! `<niveau>_<face>_<i>_<j>.bin`. `build.sh` recopie `out/globe/monde` dans le site.

use cairn_client::tuiles::{COTE, FACES, tuile};
use cairn_core::WorldSeed;
use cairn_core::globe::Globe;
use cairn_worldgen::WorldGen;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = a.first().and_then(|s| s.parse().ok()).unwrap_or(1_845_444_836);
    let out = a.get(1).cloned().unwrap_or_else(|| "out/globe/monde".into());
    let fin: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
    let commit = a.get(3).cloned().unwrap_or_default();
    std::fs::create_dir_all(&out).unwrap();
    let g = Globe::CAIRN;
    let wg = WorldGen::globe(WorldSeed(seed), g);
    let t = Instant::now();
    wg.humidity_grid_globe(&g);
    println!("grilles de climat : {:.1} s", t.elapsed().as_secs_f64());

    std::fs::write(format!("{out}/climat.bin"), wg.climate_pack(false).expect("le climat du globe")).unwrap();

    let mut liste = Vec::new();
    for l in 0..=fin {
        for f in 0..6usize {
            for j in 0..1u32 << l {
                liste.extend((0..1u32 << l).map(|i| (l, f, i, j)));
            }
        }
    }
    let t = Instant::now();
    let suivant = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                while let Some(&(l, f, i, j)) = liste.get(suivant.fetch_add(1, Ordering::Relaxed)) {
                    std::fs::write(format!("{out}/{l}_{f}_{i}_{j}.bin"), tuile(&wg, &g, f, l, i, j)).unwrap();
                }
            });
        }
    });
    std::fs::write(
        format!("{out}/monde.json"),
        format!("{{\"seed\":\"{seed}\",\"generateur\":\"{commit}\",\"rayon_km\":305.6,\"cote\":{COTE},\"fin\":{fin},\"faces\":{FACES:?}}}"),
    )
    .unwrap();
    println!("{} tuiles, {:.1} s", liste.len(), t.elapsed().as_secs_f64());
}
