//! ISO-S, maquette : planche des constructions (hutte, hutte du chef, grenier,
//! palissade, autel), entières puis abandonnées, à trois tailles de tuile, avec
//! un homme, une femme et un arbre pour l'échelle. → `out/isos_batiments.png`.
//!
//! Usage : `batiments_planche [zoom]`

use cairn_client::buildings::{Building, building};
use cairn_client::decor::{DecorKind, Sprite, sprite};
use cairn_client::figures::{Facing, Look, Pose, human};
use cairn_sim::StructureKind;

struct Sheet {
    w: usize,
    h: usize,
    px: Vec<[u8; 3]>,
}

impl Sheet {
    fn blit(&mut self, s: &Sprite, x: f64, y: f64) {
        let (x0, y0) = ((x - s.ax).round() as i64, (y - s.ay).round() as i64);
        for j in 0..s.h {
            for i in 0..s.w {
                let p = &s.rgba[(j * s.w + i) * 4..(j * s.w + i) * 4 + 4];
                let (px, py) = (x0 + i as i64, y0 + j as i64);
                if p[3] == 0 || px < 0 || py < 0 || px >= self.w as i64 || py >= self.h as i64 {
                    continue;
                }
                let d = &mut self.px[py as usize * self.w + px as usize];
                let a = f64::from(p[3]) / 255.0;
                for k in 0..3 {
                    d[k] = (f64::from(d[k]) * (1.0 - a) + f64::from(p[k]) * a) as u8;
                }
            }
        }
    }
}

fn main() {
    let zoom: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(3);
    let (w, h) = (1500, 500);
    let mut sh = Sheet { w, h, px: vec![[96, 124, 70]; w * h] };
    for y in 0..h {
        for x in 0..w {
            if (y / 4 + x / 4) % 2 == 0 {
                sh.px[y * w + x] = [100, 128, 72];
            }
        }
    }
    let all = [
        Building::Structure(StructureKind::Hut),
        Building::Structure(StructureKind::ChiefHut),
        Building::Structure(StructureKind::Granary),
        Building::Structure(StructureKind::Palisade),
        Building::Shrine,
    ];
    let fr = Facing { right: true, front: true };
    let man = Look::new(false, 30.0, 1, None);
    let woman = Look::new(true, 28.0, 2, None);
    let clan = Some([70, 140, 220]);
    let mut y = 0.0;
    for (tw, row_h) in [(64.0, 250.0), (32.0, 130.0), (16.0, 80.0)] {
        y += row_h * 0.75;
        let mut x = 20.0;
        let tree = sprite(DecorKind::Broadleaf, 1, tw);
        sh.blit(&tree, x + tree.w as f64 / 2.0, y);
        x += tree.w as f64 + 10.0;
        for ab in [false, true] {
            for b in all {
                let s = building(b, ab, clan, tw);
                sh.blit(&s, x + s.ax, y);
                x += s.w as f64 + 4.0;
                if !ab && b == Building::Structure(StructureKind::Hut) {
                    let m = human(&man, Pose::Idle, 0, fr, tw);
                    sh.blit(&m, x + m.ax, y);
                    x += m.w as f64 + 2.0;
                    let f = human(&woman, Pose::Idle, 0, fr, tw);
                    sh.blit(&f, x + f.ax, y);
                    x += f.w as f64 + 6.0;
                }
            }
            x += 24.0;
        }
        y += row_h * 0.25;
    }
    let mut img = image::RgbImage::new((w * zoom) as u32, (h * zoom) as u32);
    for (i, p) in sh.px.iter().enumerate() {
        let (x, y) = (i % w, i / w);
        for dy in 0..zoom {
            for dx in 0..zoom {
                img.put_pixel((x * zoom + dx) as u32, (y * zoom + dy) as u32, image::Rgb(*p));
            }
        }
    }
    std::fs::create_dir_all("out").ok();
    img.save("out/isos_batiments.png").expect("png");
    println!("out/isos_batiments.png");
}
