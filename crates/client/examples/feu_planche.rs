//! ISO-S, maquette : flammes (trois hauteurs, trois images) et fumée, à trois
//! tailles de tuile, avec un homme et un arbre pour l'échelle, puis un petit
//! incendie posé sur l'herbe. → `out/isos_feu.png`.
//!
//! Usage : `feu_planche [zoom]`

use cairn_client::decor::{DecorKind, Sprite, sprite};
use cairn_client::figures::{Facing, Look, Pose, human};
use cairn_client::meteo::{FLAME_FRAMES, flame, flame_points, smoke};

struct Sheet {
    w: usize,
    h: usize,
    px: Vec<[u8; 3]>,
}

impl Sheet {
    fn blit(&mut self, s: &Sprite, x: f64, y: f64, alpha: f64) {
        let (x0, y0) = ((x - s.ax).round() as i64, (y - s.ay).round() as i64);
        for j in 0..s.h {
            for i in 0..s.w {
                let p = &s.rgba[(j * s.w + i) * 4..(j * s.w + i) * 4 + 4];
                let (px, py) = (x0 + i as i64, y0 + j as i64);
                if p[3] == 0 || px < 0 || py < 0 || px >= self.w as i64 || py >= self.h as i64 {
                    continue;
                }
                let d = &mut self.px[py as usize * self.w + px as usize];
                let a = f64::from(p[3]) / 255.0 * alpha;
                for k in 0..3 {
                    d[k] = (f64::from(d[k]) * (1.0 - a) + f64::from(p[k]) * a) as u8;
                }
            }
        }
    }
}

fn main() {
    let zoom: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(2);
    let (w, h) = (1100, 520);
    let mut sh = Sheet { w, h, px: vec![[96, 124, 70]; w * h] };
    let man = Look::new(false, 30.0, 1, None);
    let fr = Facing { right: true, front: true };
    let mut y = 0.0;
    for (tw, row_h) in [(64.0, 200.0), (32.0, 110.0), (16.0, 70.0)] {
        y += row_h * 0.8;
        let mut x = 20.0;
        let tree = sprite(DecorKind::Broadleaf, 1, tw);
        sh.blit(&tree, x + tree.w as f64 / 2.0, y, 1.0);
        x += tree.w as f64 + 8.0;
        let m = human(&man, Pose::Idle, 0, fr, tw);
        sh.blit(&m, x + m.ax, y, 1.0);
        x += m.w as f64 + 10.0;
        for v in 0..3u8 {
            for f in 0..FLAME_FRAMES {
                let s = flame(v, f, tw);
                sh.blit(&s, x + s.ax, y, 1.0);
                x += s.w as f64 + 4.0;
            }
            x += 8.0;
        }
        for (i, size) in [4.0, 7.0, 10.0].iter().enumerate() {
            let s = smoke(*size, i as u64, tw);
            sh.blit(&s, x + s.ax, y - s.ay - 4.0, 0.75);
            x += s.w as f64 + 6.0;
        }
        y += row_h * 0.2;
    }
    // Un incendie de 12 tuiles de rayon à 16 px de tuile, en isométrique.
    {
        let tw = 16.0;
        let (ox, oy) = (820.0, 360.0);
        let proj = |x: f64, y: f64| (ox + (x - y) * tw / 2.0, oy + (x + y) * tw / 4.0);
        let r = 12.0;
        for j in -20..20 {
            for i in -20..20 {
                let (x, y) = (i as f64, j as f64);
                if x.hypot(y) <= r {
                    let (sx, sy) = proj(x, y);
                    for dy in -2..2i64 {
                        for dx in -4..4i64 {
                            let (px, py) = ((sx as i64 + dx) as usize, (sy as i64 + dy) as usize);
                            if px < w && py < h {
                                let d = &mut sh.px[py * w + px];
                                *d = [(d[0] as f64 * 0.5) as u8 + 14, (d[1] as f64 * 0.5) as u8 + 11, (d[2] as f64 * 0.5) as u8 + 9];
                            }
                        }
                    }
                }
            }
        }
        let mut pts = flame_points((0.0, 0.0), r);
        pts.sort_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
        for (i, (x, y, v)) in pts.iter().enumerate() {
            let (sx, sy) = proj(*x, *y);
            sh.blit(&flame(*v, (i % 3) as u8, tw), sx, sy, 1.0);
        }
        for (i, p) in [0.1, 0.4, 0.7].iter().enumerate() {
            let (sx, sy) = proj(4.0 - 8.0 * i as f64, 2.0);
            let s = smoke(4.0 + 6.0 * p, i as u64, tw);
            sh.blit(&s, sx + p * 30.0, sy - 20.0 - p * 120.0, 0.75 * (1.0 - p));
        }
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
    img.save("out/isos_feu.png").expect("png");
    println!("out/isos_feu.png");
}
