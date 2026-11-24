//! Vérification de la côte de l'île (AGR-1, CADRAGE §31.6) : le client voit-il
//! la mer là où la simulation en a ?
//!
//! Le chemin réel, sans navigateur : la scène du serveur
//! (`scenario::reference`, domaine de 200 km), son `Hello` encodé puis décodé
//! par le protocole, le monde du client refait par `cairn_client::world_of`.
//! Puis deux mesures :
//! - l'élévation du client contre celle de la simulation, au bit près, sur
//!   une croix de points qui traverse les quatre bords ;
//! - deux images (couche des biomes) : l'île entière, et le bord est de près.
//!
//! Usage : cargo run --release -p cairn-client --example cote -- [seed]
//! Sortie : out/cote/ile.png, out/cote/bord_est.png. Travail lourd (la scène
//! crée ses 10 000 mailles, environ une minute) : ~/CHARGE_LOURDE et nice.

use cairn_client::palette::Layer;
use cairn_client::{humid::HumidityGrid, render, world_of};
use cairn_protocol::{Hello, Land, PROTOCOL_VERSION, ServerMsg};

const W: usize = 900;
const H: usize = 900;

fn main() {
    let seed: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(42);
    let (sim, home, _) = cairn_sim::scenario::reference(seed, false, 135);
    let sim_wg = sim.world.worldgen();

    // Le Hello du serveur (`main.rs`, `web.rs`), sur le fil puis relu.
    let land = sim_wg.land().map(|l| Land { x0: l.x0, y0: l.y0, x1: l.x1, y1: l.y1 });
    let hello = ServerMsg::Hello(Hello { protocol: PROTOCOL_VERSION, seed, tick: sim.time.tick, land });
    let bytes = cairn_protocol::encode(&hello).expect("encodage");
    let ServerMsg::Hello(h) = cairn_protocol::decode::<ServerMsg>(&bytes).expect("décodage") else {
        panic!("pas un Hello");
    };
    let l = h.land.expect("la scène de référence a un bord");
    let client = world_of(&h);
    println!(
        "seed {seed}, foyer {home:?}, terres x [{}, {}) y [{}, {}) ({:.0} × {:.0} km)",
        l.x0,
        l.x1,
        l.y0,
        l.y1,
        cairn_core::scale::tiles_to_km((l.x1 - l.x0) as f64),
        cairn_core::scale::tiles_to_km((l.y1 - l.y0) as f64)
    );
    println!(
        "foyer → bord est {:.1} km, ouest {:.1} km, nord {:.1} km, sud {:.1} km",
        cairn_core::scale::tiles_to_km((l.x1 - home.0) as f64),
        cairn_core::scale::tiles_to_km((home.0 - l.x0) as f64),
        cairn_core::scale::tiles_to_km((home.1 - l.y0) as f64),
        cairn_core::scale::tiles_to_km((l.y1 - home.1) as f64)
    );

    // Une croix de points par le foyer, d'un bord à l'autre et 2 km au-delà,
    // plus les tuiles qui touchent chaque bord des deux côtés.
    let margin = 1000;
    let mut pts = Vec::new();
    for x in (l.x0 - margin..l.x1 + margin).step_by(7) {
        pts.push((x, home.1));
    }
    for y in (l.y0 - margin..l.y1 + margin).step_by(7) {
        pts.push((home.0, y));
    }
    for d in -2..2 {
        pts.extend([(l.x0 + d, home.1), (l.x1 + d, home.1), (home.0, l.y0 + d), (home.0, l.y1 + d)]);
    }
    let (mut differ, mut sea_out, mut out, mut sea_in) = (0, 0, 0, 0);
    for &(x, y) in &pts {
        let (a, b) = (sim_wg.elevation(x, y), client.elevation(x, y));
        differ += usize::from(a.to_bits() != b.to_bits());
        let inside = (l.x0..l.x1).contains(&x) && (l.y0..l.y1).contains(&y);
        if !inside {
            out += 1;
            sea_out += usize::from(b == cairn_worldgen::SEA_ELEVATION);
        } else {
            sea_in += usize::from(b == cairn_worldgen::SEA_ELEVATION);
        }
    }
    println!(
        "{} points : {differ} élévations client ≠ simulation ; hors des terres {sea_out}/{out} en mer ; dedans {sea_in} à l'élévation de la mer",
        pts.len()
    );
    // Le témoin : sans le bord, le client verrait de la terre au-delà.
    let bare = cairn_worldgen::WorldGen::new(cairn_core::WorldSeed(seed));
    let land_lost = pts
        .iter()
        .filter(|&&(x, y)| !((l.x0..l.x1).contains(&x) && (l.y0..l.y1).contains(&y)) && bare.elevation(x, y) > 0.0)
        .count();
    println!("témoin, client sans bord : {land_lost}/{out} points hors des terres peints en terre");

    let dir = std::path::Path::new("out/cote");
    std::fs::create_dir_all(dir).expect("out/cote");
    let save = |name: &str, cx: f64, cy: f64, scale: f64| {
        let buf = render::render_to_buffer(&client, &mut HumidityGrid::new(), cx, cy, scale, Layer::Biome, W, H);
        let img = image::RgbaImage::from_raw(W as u32, H as u32, buf).expect("buffer");
        let path = dir.join(name);
        img.save(&path).expect("png");
        println!("{}", path.display());
    };
    // L'île entière et sa mer : 260 km de côté.
    let span = (l.x1 - l.x0).max(l.y1 - l.y0) as f64 * 1.3;
    save("ile.png", (l.x0 + l.x1) as f64 / 2.0, (l.y0 + l.y1) as f64 / 2.0, W as f64 / span);
    // Le bord est de près : 20 km de côté, la côte au milieu.
    save("bord_est.png", l.x1 as f64, home.1 as f64, W as f64 / 10_000.0);
}
