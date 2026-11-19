//! ISO-2, maquette : planche des personnages (humains et bêtes) à trois
//! tailles de tuile, sur un sol d'herbe, avec un arbre et un buisson pour
//! l'échelle. → `out/iso2_planche.png` (agrandie ×`zoom`, sans lissage).
//!
//! Usage : `figures_planche [zoom]`

use cairn_client::decor::{DecorKind, Sprite, sprite};
use cairn_client::figures::{BeastPose, Facing, Look, Pose, beast, human};
use cairn_sim::fauna::Species;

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
                let (X, Y) = (x0 + i as i64, y0 + j as i64);
                if p[3] == 0 || X < 0 || Y < 0 || X >= self.w as i64 || Y >= self.h as i64 {
                    continue;
                }
                let d = &mut self.px[Y as usize * self.w + X as usize];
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
    let (w, h) = (1200, 560);
    let mut sh = Sheet { w, h, px: vec![[96, 124, 70]; w * h] };
    // Bandes de sol plus claires pour séparer les tailles.
    for y in 0..h {
        for x in 0..w {
            if (y / 4 + x / 4) % 2 == 0 {
                sh.px[y * w + x] = [100, 128, 72];
            }
        }
    }
    let fr = Facing { right: true, front: true };
    let looks = [
        ("homme", Look::new(false, 30.0, 1, None)),
        ("femme", Look::new(true, 28.0, 2, None)),
        ("ancien", Look::new(false, 62.0, 3, None)),
        ("enfant 10 ans", Look::new(true, 10.0, 4, None)),
        ("enfant 4 ans", Look::new(false, 4.0, 5, None)),
        ("clan", Look::new(false, 25.0, 6, Some([214, 70, 60]))),
        ("clan", Look::new(true, 25.0, 8, Some([70, 140, 220]))),
    ];
    let poses = [Pose::Idle, Pose::Walk, Pose::Run, Pose::Eat, Pose::Drink, Pose::Farm, Pose::Shelter, Pose::Sleep, Pose::Fight];
    let species = [Species::Deer, Species::Aurochs, Species::Gazelle, Species::Reindeer, Species::Wolf, Species::CaveLion];
    let mut y = 0.0;
    for (tw, row_h, step) in [(64.0, 230.0, 46.0), (32.0, 150.0, 26.0), (16.0, 110.0, 16.0)] {
        y += row_h * 0.45;
        let mut x = 20.0;
        // Arbre et buisson pour l'échelle.
        let tree = sprite(DecorKind::Broadleaf, 1, tw);
        sh.blit(&tree, x + tree.w as f64 / 2.0, y);
        x += tree.w as f64 + step * 0.5;
        // Les apparences, debout de face.
        for (_, l) in &looks {
            sh.blit(&human(l, Pose::Idle, 0, fr, tw), x, y);
            x += step * 0.7;
        }
        x += step * 0.4;
        // Les poses d'un homme (image 0), puis la marche en 4 images.
        for p in poses {
            let s = human(&looks[0].1, p, 0, fr, tw);
            sh.blit(&s, x + s.w as f64 / 2.0 - s.ax, y);
            x += (s.w as f64).max(step * 0.6) + step * 0.15;
        }
        x += step * 0.3;
        for f in 0..4 {
            sh.blit(&human(&looks[1].1, Pose::Walk, f, fr, tw), x, y);
            x += step * 0.6;
        }
        // Rangée du dessous : quatre directions, puis les bêtes.
        let y2 = y + row_h * 0.5;
        let mut x = 20.0;
        for (right, front) in [(true, true), (false, true), (true, false), (false, false)] {
            sh.blit(&human(&looks[0].1, Pose::Walk, 0, Facing { right, front }, tw), x, y2);
            x += step * 0.7;
        }
        x += step * 0.5;
        for sp in species {
            for (pose, v) in [(BeastPose::Stand, 0), (BeastPose::Graze, 1), (BeastPose::Run, 0)] {
                let s = beast(sp, v, pose, 0, true, tw);
                sh.blit(&s, x + s.ax, y2);
                x += s.w as f64 * 0.75 + 4.0;
            }
            x += step * 0.3;
        }
        y = y2 + row_h * 0.12;
    }
    // Gros plan des poses à 64 px de tuile (×4), dont une mère qui porte.
    {
        let (pw, ph) = (520usize, 70usize);
        let mut ps = Sheet { w: pw, h: ph, px: vec![[96, 124, 70]; pw * ph] };
        let mut x = 14.0;
        let mut mum = looks[1].1;
        mum.carrying = true;
        for (l, p) in [(&looks[0].1, Pose::Eat), (&looks[0].1, Pose::Drink), (&looks[0].1, Pose::Farm), (&mum, Pose::Idle), (&mum, Pose::Walk), (&looks[0].1, Pose::Shelter), (&looks[0].1, Pose::Sleep)] {
            for f in 0..p.frames().min(2) {
                let s = human(l, p, f, fr, 64.0);
                ps.blit(&s, x + s.ax, 62.0);
                x += s.w as f64 + 6.0;
            }
        }
        let z = 4;
        let mut img = image::RgbImage::new((pw * z) as u32, (ph * z) as u32);
        for (i, p) in ps.px.iter().enumerate() {
            for dy in 0..z {
                for dx in 0..z {
                    img.put_pixel(((i % pw) * z + dx) as u32, ((i / pw) * z + dy) as u32, image::Rgb(*p));
                }
            }
        }
        std::fs::create_dir_all("out").ok();
        img.save("out/iso2_poses.png").expect("png");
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
    img.save("out/iso2_planche.png").expect("png");
    println!("out/iso2_planche.png");
}
