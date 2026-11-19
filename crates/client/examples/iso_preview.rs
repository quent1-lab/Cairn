//! Vue isométrique en PNG, sans navigateur (ISO-0) : assemble les blocs cuits
//! par `iso::bake_block` autour d'un point, et mesure le coût de cuisson.
//!
//! Usage : `iso_preview [seed] [x] [y] [tw] [exag] [largeur] [hauteur]`
//! → `out/iso_<seed>_<tw>_x<exag>.png`

use std::time::Instant;

use cairn_client::decor::{Decor, sprite};
use cairn_client::iso::{Iso, bake_block};
use cairn_core::WorldSeed;
use cairn_worldgen::WorldGen;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize, d: f64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let seed = arg(0, 42.0) as u64;
    let (cx, cy) = (arg(1, 749_860.0), arg(2, 1_049_860.0));
    let iso = Iso { tw: arg(3, 16.0), exag: arg(4, 1.0) };
    let (w, h) = (arg(5, 1440.0) as usize, arg(6, 900.0) as usize);

    let wg = WorldGen::new(WorldSeed(seed));
    let mut grid = cairn_client::humid::HumidityGrid::new();
    let n = iso.block_tiles();
    // La caméra regarde le sol au centre.
    let zc = iso.z(wg.elevation(cx as i64, cy as i64));
    let (gx, gy) = iso.project(cx, cy, zc);
    let (left, top) = (gx - w as f64 / 2.0, gy - h as f64 / 2.0);

    // Blocs à couvrir : on inverse la projection aux coins de l'écran, avec
    // une marge pour le relief.
    let (hw, hh) = (iso.hw(), iso.hh());
    let marge = 4;
    let inv = |sx: f64, sy: f64| {
        let (u, v) = (sx / hw, (sy + zc) / hh); // u = x − y, v = x + y
        ((u + v) / 2.0, (v - u) / 2.0)
    };
    let corners = [inv(left, top), inv(left + w as f64, top), inv(left, top + h as f64), inv(left + w as f64, top + h as f64)];
    let bx0 = (corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min) / n as f64).floor() as i64 - marge;
    let bx1 = (corners.iter().map(|c| c.0).fold(f64::NEG_INFINITY, f64::max) / n as f64).ceil() as i64 + marge;
    let by0 = (corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min) / n as f64).floor() as i64 - marge;
    let by1 = (corners.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max) / n as f64).ceil() as i64 + marge;

    let mut img = vec![0u8; w * h * 4];
    for p in img.chunks_mut(4) {
        p.copy_from_slice(&[18, 21, 28, 255]);
    }
    let (mut cuits, mut ms, mut octets) = (0usize, 0.0f64, 0usize);
    let mut decor: Vec<Decor> = Vec::new();
    // Peintre : blocs du fond d'abord.
    let mut blocs: Vec<(i64, i64)> = (bx0..=bx1).flat_map(|bx| (by0..=by1).map(move |by| (bx, by))).collect();
    blocs.sort_by_key(|&(bx, by)| (bx + by, bx));
    for (bx, by) in blocs {
        // Rejeter les blocs hors écran sans les cuire (boîte du losange plat).
        let (ox, oy) = iso.project((bx * n) as f64, (by * n) as f64, 0.0);
        let (sx, sy) = (ox - left, oy - top);
        if sx + n as f64 * hw < -50.0 || sx - n as f64 * hw > w as f64 + 50.0 {
            continue;
        }
        if sy - zc + 2.0 * n as f64 * hh < -400.0 || sy - zc - 4000.0 > h as f64 {
            continue;
        }
        let t = Instant::now();
        let blk = bake_block(&wg, &mut grid, iso, bx, by);
        ms += t.elapsed().as_secs_f64() * 1e3;
        cuits += 1;
        octets += blk.rgba.len();
        decor.extend(blk.decor.iter().copied());
        let (dx, dy) = ((blk.ox - left).round() as i64, (blk.oy - top).round() as i64);
        for yy in 0..blk.h {
            let ty = dy + yy as i64;
            if ty < 0 || ty >= h as i64 {
                continue;
            }
            for xx in 0..blk.w {
                let tx = dx + xx as i64;
                if tx < 0 || tx >= w as i64 {
                    continue;
                }
                let s = (yy * blk.w + xx) * 4;
                if blk.rgba[s + 3] == 0 {
                    continue;
                }
                let d = (ty as usize * w + tx as usize) * 4;
                img[d..d + 4].copy_from_slice(&blk.rgba[s..s + 4]);
            }
        }
    }
    // Le décor, trié par profondeur (x + y), posé sur le sol.
    decor.sort_by(|a, b| (a.x + a.y).total_cmp(&(b.x + b.y)));
    let mut sprites = std::collections::BTreeMap::new();
    for d in &decor {
        let sp = sprites.entry((d.kind, d.variant)).or_insert_with(|| sprite(d.kind, d.variant, iso.tw));
        let (gx2, gy2) = iso.project(d.x, d.y, iso.z(d.elevation));
        let (dx, dy) = ((gx2 - left - sp.ax).round() as i64, (gy2 - top - sp.ay).round() as i64);
        for yy in 0..sp.h {
            for xx in 0..sp.w {
                let s4 = (yy * sp.w + xx) * 4;
                if sp.rgba[s4 + 3] == 0 {
                    continue;
                }
                let (tx, ty) = (dx + xx as i64, dy + yy as i64);
                if tx < 0 || ty < 0 || tx >= w as i64 || ty >= h as i64 {
                    continue;
                }
                let d4 = (ty as usize * w + tx as usize) * 4;
                img[d4..d4 + 4].copy_from_slice(&sp.rgba[s4..s4 + 4]);
            }
        }
    }
    // Groupe témoin au centre (ECH) : un adulte de 1,7 m, un enfant de 1,1 m,
    // et une barre de 10 m posée au sol le long de x — l'étalon de l'œil.
    let mut put = |x: i64, y: i64, c: [u8; 3]| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            let d = (y as usize * w + x as usize) * 4;
            img[d..d + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    };
    let (sx0, sy0) = (w as f64 / 2.0, h as f64 / 2.0);
    drop(put);
    // Groupe témoin (ISO-2) : un campement et un troupeau de cerfs, avec les
    // vrais sprites, posés sur le sol (sans tri avec le décor).
    {
        use cairn_client::figures::{BeastPose, Facing, Look, Pose, beast, beast_offset, human};
        use cairn_sim::fauna::Species;
        let mut figs: Vec<(f64, f64, cairn_client::decor::Sprite)> = Vec::new();
        let f = |r: bool, fr: bool| Facing { right: r, front: fr };
        let camp = [
            (0.0, 0.0, Look::new(false, 30.0, 1, Some([214, 70, 60])), Pose::Idle, f(true, true)),
            (1.5, 0.5, Look::new(true, 27.0, 2, Some([214, 70, 60])), Pose::Eat, f(false, true)),
            (0.8, 1.6, Look::new(false, 6.0, 3, Some([214, 70, 60])), Pose::Walk, f(true, true)),
            (-1.2, 1.0, Look::new(true, 63.0, 4, Some([214, 70, 60])), Pose::Shelter, f(true, true)),
            (2.5, -1.0, Look::new(false, 40.0, 5, Some([214, 70, 60])), Pose::Sleep, f(true, true)),
            (-2.0, -1.5, Look::new(false, 22.0, 6, None), Pose::Run, f(false, false)),
        ];
        for (dx, dy, look, pose, fa) in camp {
            figs.push((cx + dx, cy + dy, human(&look, pose, 1, fa, iso.tw)));
        }
        for b in 0..12 {
            let (ox, oy, v) = beast_offset(77, b, 12);
            let pose = if v == 1 { BeastPose::Graze } else { BeastPose::Stand };
            figs.push((cx + 9.0 + ox, cy - 4.0 + oy, beast(Species::Deer, v, pose, 0, b % 3 != 0, iso.tw)));
        }
        figs.push((cx - 6.0, cy + 6.0, beast(Species::Aurochs, 0, BeastPose::Walk, 1, true, iso.tw)));
        figs.push((cx - 9.0, cy + 7.0, beast(Species::Wolf, 0, BeastPose::Run, 0, true, iso.tw)));
        figs.sort_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
        for (x, y, sp) in &figs {
            let (gx2, gy2) = iso.project(*x, *y, iso.z(wg.elevation(*x as i64, *y as i64)));
            let (dx, dy) = ((gx2 - left - sp.ax).round() as i64, (gy2 - top - sp.ay).round() as i64);
            for yy in 0..sp.h {
                for xx in 0..sp.w {
                    let s4 = (yy * sp.w + xx) * 4;
                    let al = f64::from(sp.rgba[s4 + 3]) / 255.0;
                    let (tx, ty) = (dx + xx as i64, dy + yy as i64);
                    if al == 0.0 || tx < 0 || ty < 0 || tx >= w as i64 || ty >= h as i64 {
                        continue;
                    }
                    let d4 = (ty as usize * w + tx as usize) * 4;
                    for c in 0..3 {
                        img[d4 + c] = (f64::from(img[d4 + c]) * (1.0 - al) + f64::from(sp.rgba[s4 + c]) * al) as u8;
                    }
                }
            }
        }
    }
    let mut put = |x: i64, y: i64, c: [u8; 3]| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            let d = (y as usize * w + x as usize) * 4;
            img[d..d + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    };
    // Barre : de (cx, cy) à (cx + 5, cy), soit 10 m, décalée d'une tuile vers l'avant.
    let (bx, by) = (iso.hw() * 1.0, iso.hh() * 1.0 + 4.0);
    let steps = (5.0 * iso.hw()).ceil() as i64;
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let (x, y) = (sx0 + bx + t * 5.0 * iso.hw(), sy0 + by + t * 5.0 * iso.hh());
        put(x as i64, y as i64, [240, 240, 240]);
        put(x as i64, y as i64 + 1, [20, 20, 20]);
    }
    std::fs::create_dir_all("out").ok();
    let path = format!("out/iso_{seed}_{}_x{}.png", iso.tw, iso.exag);
    image::save_buffer(&path, &img, w as u32, h as u32, image::ColorType::Rgba8).expect("png");
    println!(
        "{path} · tuile {} px, blocs de {} tuiles · {cuits} blocs cuits en {ms:.0} ms ({:.2} ms/bloc) · {:.1} Mo de blocs · {} éléments de décor",
        iso.tw,
        n,
        ms / cuits.max(1) as f64,
        octets as f64 / 1e6,
        decor.len()
    );
}
