//! MINI, maquette : incruste une mini-carte dans une capture isométrique de
//! `iso_preview`, en deux orientations, pour la revue d'entrée.
//! A : nord en haut (comme la vue de dessus), la zone vue est un losange.
//! B : tournée comme la vue isométrique, la zone vue est un rectangle.
//!
//! Usage : `mini_maquette [png iso] [x] [y] [tw] [facteur d'étendue]`
//! (le PNG vient de `iso_preview` au même point et à la même tuile)
//! → `out/mini_a.png`, `out/mini_b.png`

use cairn_client::palette::Layer;
use cairn_client::render::render_to_buffer;
use cairn_core::WorldSeed;
use cairn_worldgen::WorldGen;

const SIDE: usize = 220;
const ACCENT: [u8; 3] = [231, 169, 75];

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let png = a.first().cloned().unwrap_or("out/iso_42_16_x1_e0.png".into());
    let arg = |i: usize, d: f64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (cx, cy, tw, fac) = (arg(1, 749_860.0), arg(2, 1_049_860.0), arg(3, 16.0), arg(4, 6.0));
    let base = image::open(&png).expect("png iso").to_rgba8();
    let (w, h) = (base.width() as f64, base.height() as f64);
    let (hw, hh) = (tw / 2.0, tw / 4.0);
    // Empreinte de l'écran au sol (relief ignoré : il est plat ici).
    let foot = |sx: f64, sy: f64| {
        let (u, v) = ((sx - w / 2.0) / hw, (sy - h / 2.0) / hh);
        (cx + (u + v) / 2.0, cy + (v - u) / 2.0)
    };
    let corners = [foot(0.0, 0.0), foot(w, 0.0), foot(w, h), foot(0.0, h)];
    let span = corners.iter().map(|c| (c.0 - cx).abs().max((c.1 - cy).abs())).fold(0.0, f64::max) * 2.0;
    let extent = span * fac; // côté de la mini-carte, en tuiles
    // Le monde de la simulation (humidité complète), comme la vue isométrique :
    // la configuration « rapide » de la vue de dessus classe autrement.
    let wg = WorldGen::new(WorldSeed(42));
    // Carte de dessus plus large que nécessaire (la variante B la tourne).
    let big = SIDE * 2;
    let scale = big as f64 / (extent * 2.4);
    let top = render_to_buffer(&wg, &mut cairn_client::humid::HumidityGrid::new(), cx, cy, scale, Layer::Biome, big, big);
    let at = |x: f64, y: f64| -> [u8; 3] {
        let px = ((x - cx) * scale + big as f64 / 2.0) as i64;
        let py = ((y - cy) * scale + big as f64 / 2.0) as i64;
        if px < 0 || py < 0 || px >= big as i64 || py >= big as i64 {
            return [18, 21, 28];
        }
        let o = (py as usize * big + px as usize) * 4;
        [top[o], top[o + 1], top[o + 2]]
    };
    println!("vue : {:.0} m de large au sol ; mini-carte : {:.1} km de côté", span * 2.0, extent * 2.0 / 1000.0);

    for (name, rotated) in [("a", false), ("b", true)] {
        let mut img = base.clone();
        let (ox, oy) = (w as u32 - SIDE as u32 - 16, h as u32 - SIDE as u32 - 16);
        // Monde → pixel de la mini-carte.
        let to_mini = |x: f64, y: f64| -> (f64, f64) {
            let (dx, dy) = (x - cx, y - cy);
            let (u, v) = if rotated { ((dx - dy) / 2f64.sqrt(), (dx + dy) / 2f64.sqrt() / 2.0) } else { (dx, dy) };
            (u / extent * SIDE as f64 + SIDE as f64 / 2.0, v / extent * SIDE as f64 + SIDE as f64 / 2.0)
        };
        for j in 0..SIDE {
            for i in 0..SIDE {
                let (u, v) = ((i as f64 - SIDE as f64 / 2.0) / SIDE as f64 * extent, (j as f64 - SIDE as f64 / 2.0) / SIDE as f64 * extent);
                let (dx, dy) = if rotated {
                    // Inverse de u = (dx − dy)/√2, v = (dx + dy)/(2√2).
                    let (p, q) = (u * 2f64.sqrt(), v * 2.0 * 2f64.sqrt());
                    ((p + q) / 2.0, (q - p) / 2.0)
                } else {
                    (u, v)
                };
                let c = at(cx + dx, cy + dy);
                img.put_pixel(ox + i as u32, oy + j as u32, image::Rgba([c[0], c[1], c[2], 255]));
            }
        }
        // Bord de la mini-carte et cadre de la zone vue.
        for k in 0..SIDE as u32 {
            for (x, y) in [(ox + k, oy), (ox + k, oy + SIDE as u32 - 1), (ox, oy + k), (ox + SIDE as u32 - 1, oy + k)] {
                img.put_pixel(x, y, image::Rgba([44, 52, 66, 255]));
            }
        }
        for e in 0..4 {
            let (p, q) = (to_mini(corners[e].0, corners[e].1), to_mini(corners[(e + 1) % 4].0, corners[(e + 1) % 4].1));
            let n = 400;
            for t in 0..=n {
                let f = t as f64 / n as f64;
                let (x, y) = (p.0 + (q.0 - p.0) * f, p.1 + (q.1 - p.1) * f);
                for (ddx, ddy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (xx, yy) = (x as i64 + ddx, y as i64 + ddy);
                    if xx >= 0 && yy >= 0 && xx < SIDE as i64 && yy < SIDE as i64 {
                        img.put_pixel(ox + xx as u32, oy + yy as u32, image::Rgba([ACCENT[0], ACCENT[1], ACCENT[2], 255]));
                    }
                }
            }
        }
        let path = format!("out/mini_{name}.png");
        img.save(&path).expect("png");
        println!("{path}");
    }
}
