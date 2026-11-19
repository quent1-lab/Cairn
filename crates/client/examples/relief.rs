//! Relief autour d'un point (ISO-0) : amplitude d'altitude sur des fenêtres de
//! 360 m et de 2 km, et le coin le plus pentu à moins de 40 km.
//! Usage : `relief [seed] [x] [y]`
use cairn_core::WorldSeed;
use cairn_worldgen::WorldGen;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize, d: f64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let wg = WorldGen::new(WorldSeed(arg(0, 42.0) as u64));
    let (cx, cy) = (arg(1, 749_860.0) as i64, arg(2, 1_049_860.0) as i64);
    let m = |x: i64, y: i64| wg.elevation(x, y).max(0.0) * 4000.0;
    let amp = |x: i64, y: i64, half: i64| {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        let step = (half / 20).max(1);
        for j in (-half..=half).step_by(step as usize) {
            for i in (-half..=half).step_by(step as usize) {
                let v = m(x + i, y + j);
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
        hi - lo
    };
    println!("ici : altitude {:.0} m · amplitude {:.1} m sur 360 m · {:.1} m sur 2 km", m(cx, cy), amp(cx, cy, 90), amp(cx, cy, 500));
    let (mut best, mut at) = (0.0, (cx, cy));
    let r = 20_000;
    for j in (-r..=r).step_by(1000) {
        for i in (-r..=r).step_by(1000) {
            let a2 = amp(cx + i, cy + j, 500);
            if a2 > best {
                best = a2;
                at = (cx + i, cy + j);
            }
        }
    }
    println!("le plus vallonné à moins de 40 km : ({}, {}) · altitude {:.0} m · {:.1} m sur 2 km · {:.1} m sur 360 m", at.0, at.1, m(at.0, at.1), best, amp(at.0, at.1, 90));
}
