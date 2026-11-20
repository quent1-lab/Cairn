//! SPR, maquette : homme et femme, rangées 0 (dessin d'ISO-2), 1, 2, puis 2
//! avec la tête grossie ×1,35,
//! à 64 et 32 px de tuile. → `out/spr_planche.png` (agrandie ×4).
//!
//! Chaque rangée : homme, femme, de face ; puis de dos ; en marche ; ancien,
//! ancienne ; jeune de 15 ans ; couple d'un clan ; homme et femme côte à côte.

use cairn_client::decor::Sprite;
use cairn_client::figures::{Facing, Look, Pose, human_dim};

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
                let (xx, yy) = (x0 + i as i64, y0 + j as i64);
                if p[3] == 0 || xx < 0 || yy < 0 || xx >= self.w as i64 || yy >= self.h as i64 {
                    continue;
                }
                let d = &mut self.px[yy as usize * self.w + xx as usize];
                let a = f64::from(p[3]) / 255.0;
                for k in 0..3 {
                    d[k] = (f64::from(d[k]) * (1.0 - a) + f64::from(p[k]) * a) as u8;
                }
            }
        }
    }
}

fn main() {
    let (w, h) = (290, 262);
    let mut sh = Sheet { w, h, px: vec![[96, 124, 70]; w * h] };
    let fr = Facing { right: true, front: true };
    let back = Facing { right: false, front: false };
    let m = Look::new(false, 30.0, 1, None);
    let f = Look::new(true, 28.0, 2, None);
    let m2 = Look::new(false, 33.0, 3, None); // chevelure 2 : longue au premier dessin
    let row: Vec<(Look, Pose, u8, Facing)> = vec![
        (m, Pose::Idle, 0, fr),
        (f, Pose::Idle, 0, fr),
        (m2, Pose::Idle, 0, fr),
        (m, Pose::Idle, 0, back),
        (f, Pose::Idle, 0, back),
        (m, Pose::Walk, 0, fr),
        (f, Pose::Walk, 0, fr),
        (Look::new(false, 62.0, 4, None), Pose::Idle, 0, fr),
        (Look::new(true, 60.0, 5, None), Pose::Idle, 0, fr),
        (Look::new(false, 15.0, 6, None), Pose::Idle, 0, fr),
        (Look::new(true, 15.0, 7, None), Pose::Idle, 0, fr),
        (Look::new(false, 25.0, 8, Some([214, 70, 60])), Pose::Idle, 0, fr),
        (Look::new(true, 25.0, 9, Some([214, 70, 60])), Pose::Idle, 0, fr),
    ];
    let mut y = 4.0;
    for (tw, step) in [(64.0, 22.0), (32.0, 12.0)] {
        for (d, hk) in [(0.0, 1.0), (1.0, 1.0), (2.0, 1.0), (2.0, 1.35)] {
            y += if tw > 40.0 { 40.0 } else { 22.0 };
            let mut x = 10.0;
            for (l, p, fr_, fc) in &row {
                sh.blit(&human_dim(l, *p, *fr_, *fc, tw, d, hk), x, y);
                x += step;
            }
        }
        y += 6.0;
    }
    let z = 5;
    let mut img = image::RgbImage::new((w * z) as u32, (h * z) as u32);
    for (i, p) in sh.px.iter().enumerate() {
        for dy in 0..z {
            for dx in 0..z {
                img.put_pixel(((i % w) * z + dx) as u32, ((i / w) * z + dy) as u32, image::Rgb(*p));
            }
        }
    }
    std::fs::create_dir_all("out").ok();
    img.save("out/spr_planche.png").expect("png");
}
