//! J2-c — le climat du globe par bande de latitude (`docs/domaines/monde/chantiers/J2-c1.md`).
//!
//! Le globe d'une seed échantillonné sur une grille de 6 × M × M cellules (le centre de chaque cellule), aires vraies
//! de la sphère (`Globe::tile_area`). Par seed et par bande de 5° de |latitude| :
//! - part des terres dans la bande, part de la bande dans les terres du globe ;
//! - température moyenne annuelle des terres (altitude comprise) et température au niveau de la mer (le générateur
//!   évalué à l'élévation 0 : la loi zonale plus le bruit local), sur toute la bande ;
//! - parts des biomes dans les terres de la bande.
//! Puis, par seed, les parts des biomes dans toutes les terres.
//!
//! `cargo run --release -p cairn-worldgen --example globe_climat -- [seeds a,b,c] [M]`

use cairn_core::WorldSeed;
use cairn_core::globe::Globe;
use cairn_worldgen::{Biome, WorldGen};

const G: Globe = Globe::CAIRN;
const BANDES: usize = 18;

/// Les biomes de terre, dans l'ordre des colonnes.
const TERRES: [Biome; 10] = [
    Biome::Glacier,
    Biome::Tundra,
    Biome::Taiga,
    Biome::ColdDesert,
    Biome::Steppe,
    Biome::Grassland,
    Biome::TemperateForest,
    Biome::HotDesert,
    Biome::Savanna,
    Biome::TropicalForest,
];

fn colonne(b: Biome) -> Option<usize> {
    TERRES.iter().position(|&t| t == b)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seeds: Vec<u64> = args
        .first()
        .map(|s| s.split(',').map(|v| v.parse().expect("seed")).collect())
        .unwrap_or_else(|| vec![42, 7, 1337, 2024]);
    let m: i64 = args.get(1).map(|v| v.parse().expect("M")).unwrap_or(160);
    let k = G.n / m;
    let noms: Vec<&str> = TERRES.iter().map(|b| b.name()).collect();
    println!("# globe_climat : M = {m} ; bandes de 5° de |latitude| ; aires vraies ; parts en %");
    println!("seed,bande,terres_pct_bande,bande_pct_terres,T_terres,T_mer_niveau,{}", noms.join(","));
    for &seed in &seeds {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let mut aire = [0.0f64; BANDES];
        let mut terre = [0.0f64; BANDES];
        let mut t_terre = [0.0f64; BANDES];
        let mut t_niveau = [0.0f64; BANDES];
        let mut biomes = [[0.0f64; TERRES.len()]; BANDES];
        let mut autres = 0.0;
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let (x, y) = (f * G.pitch() + i * k + k / 2, j * k + k / 2);
                    let a = G.tile_area((x, y));
                    let (lat, _) = G.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
                    let b = ((lat.abs().to_degrees() / 5.0) as usize).min(BANDES - 1);
                    let e = w.elevation(x, y);
                    aire[b] += a;
                    t_niveau[b] += a * w.mean_temperature(x, y, 0.0);
                    if e > 0.0 {
                        terre[b] += a;
                        t_terre[b] += a * w.mean_temperature(x, y, e);
                        let t = w.mean_temperature(x, y, e);
                        let bio = Biome::classify(w.biome_elevation(e), t, w.precipitation(x, y));
                        match colonne(bio) {
                            Some(c) => biomes[b][c] += a,
                            None => autres += a,
                        }
                    }
                }
            }
        }
        let total_terre: f64 = terre.iter().sum();
        for b in 0..BANDES {
            let parts: Vec<String> =
                biomes[b].iter().map(|v| format!("{:.1}", 100.0 * v / terre[b].max(1e-9))).collect();
            println!(
                "{seed},{}-{},{:.1},{:.1},{:.2},{:.2},{}",
                5 * b,
                5 * b + 5,
                100.0 * terre[b] / aire[b],
                100.0 * terre[b] / total_terre,
                t_terre[b] / terre[b].max(1e-9),
                t_niveau[b] / aire[b],
                parts.join(",")
            );
        }
        let mut tot = [0.0f64; TERRES.len()];
        for row in &biomes {
            for (c, v) in row.iter().enumerate() {
                tot[c] += v;
            }
        }
        let parts: Vec<String> = tot.iter().map(|v| format!("{:.1}", 100.0 * v / total_terre)).collect();
        println!(
            "{seed},toutes,{:.1},100.0,,,{}",
            100.0 * total_terre / aire.iter().sum::<f64>(),
            parts.join(",")
        );
        if autres > 0.0 {
            eprintln!("seed {seed} : {:.2} % des terres hors des colonnes", 100.0 * autres / total_terre);
        }
    }
}
