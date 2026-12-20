//! J2-c2, deux compteurs (contre-lecture, point 6) : la continentalité de `SeasonGrid::from_land` sur les terres et le
//! vent de la Terre, contre celle que `scripts/j2c/saison.py` calcule sur la même grille de 0,75°.
//!
//! Entrées (écrites par `saison.py <NCEP> <GHCN> <dossier>`) : `masque_075.txt` (une rangée par ligne, du sud au nord,
//! 0 ou 1 par maille), `vent_075.txt` (vers l'est, vers le nord, une maille par ligne, même ordre),
//! `amont_ref_075.txt` (la part de référence). Sortie : écart absolu médian, p99, maximum.
//!
//! `cargo run --release -p cairn-worldgen --example saison_terre -- out/j2c/deux_compteurs`

use cairn_worldgen::season::SeasonGrid;

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "out/j2c/deux_compteurs".into());
    let lire = |nom: &str| std::fs::read_to_string(format!("{dir}/{nom}")).expect(nom);
    let masque = lire("masque_075.txt");
    let lignes: Vec<&str> = masque.lines().collect();
    let (nlat, nlon) = (lignes.len(), lignes[0].len());
    let land: Vec<f64> = lignes.iter().flat_map(|l| l.bytes().map(|b| if b == b'1' { 1.0 } else { 0.0 })).collect();
    let winds: Vec<(f64, f64)> = lire("vent_075.txt")
        .lines()
        .map(|l| {
            let mut it = l.split_whitespace().map(|x| x.parse::<f64>().unwrap());
            (it.next().unwrap(), it.next().unwrap())
        })
        .collect();
    let reference: Vec<f64> =
        lire("amont_ref_075.txt").lines().flat_map(|l| l.split_whitespace().map(|x| x.parse::<f64>().unwrap()).collect::<Vec<_>>()).collect();
    assert_eq!(land.len(), nlon * nlat);
    assert_eq!(winds.len(), land.len());
    assert_eq!(reference.len(), land.len());
    let g = SeasonGrid::from_land(&land, &winds, nlon, nlat);
    let mut d: Vec<f64> = g.share.iter().zip(&reference).map(|(a, b)| (a - b).abs()).collect();
    d.sort_by(f64::total_cmp);
    let n = d.len();
    let differents = d.iter().filter(|&&x| x > 1e-5).count();
    println!(
        "{nlon} × {nlat} mailles : écart absolu médian {:.2e}, p99 {:.2e}, max {:.2e} ; mailles à plus de 1e-5 : {differents} ({:.3} %)",
        d[n / 2],
        d[n * 99 / 100],
        d[n - 1],
        100.0 * differents as f64 / n as f64
    );
}
