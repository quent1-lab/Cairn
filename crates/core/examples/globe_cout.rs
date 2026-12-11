//! Le coût de la géométrie du globe par appel, contre le plan (J2-a1, `docs/domaines/monde/chantiers/J2-a1.md`,
//! « Le coût »). Paires tirées près les unes des autres (1 à 300 tuiles), sur toutes les faces, comme dans la
//! simulation. `cargo run --release -p cairn-core --example globe_cout [appels]`.

use cairn_core::globe::Globe;
use cairn_core::{Pcg32, Portable, geo};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let calls: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(2_000_000);
    let g = Globe::CAIRN;
    let n = g.n as f64;
    let mut rng = Pcg32::new(7, 1);
    let pairs: Vec<((f64, f64), (f64, f64))> = (0..4096)
        .map(|_| {
            let face = (rng.next_f64() * 6.0) as usize;
            let p = g.atlas(face, rng.next_f64() * n, rng.next_f64() * n);
            let (a, r) = (rng.next_f64() * std::f64::consts::TAU, 1.0 + rng.next_f64() * 299.0);
            let (q, _) = g.advance(p, (a.cos_p() * r, a.sin_p() * r));
            (p, q)
        })
        .collect();
    let time = |name: &str, f: &dyn Fn(usize) -> f64| {
        let t = Instant::now();
        let mut acc = 0.0;
        for i in 0..calls {
            acc += f(i);
        }
        let ns = t.elapsed().as_nanos() as f64 / calls as f64;
        println!("{name:<22} {ns:8.1} ns/appel   ({acc:.3e})");
        ns
    };
    println!("régime : {calls} appels, {} paires de 1 à 300 tuiles, six faces", pairs.len());
    let plan = time("delta plan", &|i| {
        let (p, q) = pairs[i & 4095];
        let d = geo::delta(black_box(p), black_box(q));
        d.0 + d.1
    });
    let sph = time("delta sphère", &|i| {
        let (p, q) = pairs[i & 4095];
        let d = g.delta(black_box(p), black_box(q));
        d.0 + d.1
    });
    time("distance sphère", &|i| {
        let (p, q) = pairs[i & 4095];
        g.distance(black_box(p), black_box(q))
    });
    time("offset plan", &|i| {
        let (p, _) = pairs[i & 4095];
        let r = geo::offset(black_box(p), black_box((0.6, -0.8)));
        r.0 + r.1
    });
    time("advance sphère", &|i| {
        let (p, _) = pairs[i & 4095];
        let (r, d) = g.advance(black_box(p), black_box((0.6, -0.8)));
        r.0 + d.0
    });
    time("to_sphere", &|i| {
        let (p, _) = pairs[i & 4095];
        g.to_sphere(black_box(p))[0]
    });
    println!("rapport delta sphère / plan : {:.0}", sph / plan);
}
