//! Le point le plus haut dans un rayon donné (ISO-0) : où regarder une montagne.
//! Usage : `sommet [seed] [x] [y] [rayon_km]`
use cairn_core::WorldSeed;
use cairn_worldgen::WorldGen;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize, d: f64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let wg = WorldGen::new(WorldSeed(arg(0, 42.0) as u64));
    let (cx, cy) = (arg(1, 749_860.0) as i64, arg(2, 1_049_860.0) as i64);
    let r = (arg(3, 300.0) * 500.0) as i64;
    let pas = (r / 300).max(1) as usize;
    let (mut best, mut at) = (f64::NEG_INFINITY, (cx, cy));
    for j in (-r..=r).step_by(pas) {
        for i in (-r..=r).step_by(pas) {
            let e = wg.elevation(cx + i, cy + j);
            if e > best {
                best = e;
                at = (cx + i, cy + j);
            }
        }
    }
    // Affinage autour du meilleur point.
    let (mut b2, mut at2) = (best, at);
    for j in (-(pas as i64)..=pas as i64).step_by(4) {
        for i in (-(pas as i64)..=pas as i64).step_by(4) {
            let e = wg.elevation(at.0 + i, at.1 + j);
            if e > b2 {
                b2 = e;
                at2 = (at.0 + i, at.1 + j);
            }
        }
    }
    let km = ((at2.0 - cx) as f64).hypot((at2.1 - cy) as f64) / 500.0;
    println!("sommet : ({}, {}) · {:.0} m · à {km:.0} km", at2.0, at2.1, b2 * 4000.0);
}
