//! J2-e, e0 : le coût d'un point du globe en natif, et l'empreinte à comparer au WASM (`globe_cout.sh`).
//!
//! `cargo run --release -p cairn-client --example globe_cout -- [points] [seeds…]`

use cairn_client::empreinte::globe_points;
use std::time::Instant;

fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let n = a.first().copied().unwrap_or(200_000) as u32;
    for &seed in if a.len() > 1 { &a[1..] } else { &[42, 7, 1337, 1_845_444_836][..] } {
        let t = Instant::now();
        let h = globe_points(seed, n);
        eprintln!("natif seed {seed} : {:.2} us par point", t.elapsed().as_secs_f64() * 1e6 / f64::from(n));
        println!("{seed} {h:016x}");
    }
}
