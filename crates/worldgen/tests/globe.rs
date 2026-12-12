//! J2-a2 : le générateur sur le globe (`docs/domaines/monde/chantiers/J2-a2.md`, « Critères » 1, 3 et 4).

use cairn_core::{Portable, WorldSeed};
use cairn_core::globe::Globe;
use cairn_worldgen::WorldGen;
use std::f64::consts::PI;

const G: Globe = Globe::CAIRN;
const SEEDS: [u64; 4] = [42, 7, 1337, 2024];

/// La tuile `(u, v)` de la face `f`.
fn tuile(f: i64, u: i64, v: i64) -> (i64, i64) {
    (f * G.pitch() + u, v)
}

/// La position du point de latitude et longitude données (degrés).
fn point(lat: f64, lon: f64) -> (f64, f64) {
    let (la, lo) = (lat.to_radians(), lon.to_radians());
    G.from_sphere([la.cos_p() * lo.cos_p(), la.cos_p() * lo.sin_p(), la.sin_p()])
}

/// Critère 1 : deux générateurs du même globe et de la même seed rendent les mêmes bits, en des tuiles des six faces,
/// au centre, sur les arêtes et aux coins.
#[test]
fn le_globe_est_une_fonction_pure_de_la_seed() {
    let n = G.n;
    let a = WorldGen::globe(WorldSeed(42), G);
    let b = WorldGen::globe(WorldSeed(42), G);
    for f in 0..6 {
        for (u, v) in [(n / 2, n / 2), (0, 0), (n - 1, n - 1), (0, n / 3), (n - 1, 2 * n / 3), (n / 5, 0)] {
            let (x, y) = tuile(f, u, v);
            let (ea, eb) = (a.elevation(x, y), b.elevation(x, y));
            assert_eq!(ea.to_bits(), eb.to_bits());
            assert_eq!(a.mean_temperature(x, y, ea).to_bits(), b.mean_temperature(x, y, eb).to_bits());
            assert_eq!(a.humidity(x, y).to_bits(), b.humidity(x, y).to_bits());
            assert_eq!(a.biome(x, y), b.biome(x, y));
            assert_eq!(a.rock_type(x, y), b.rock_type(x, y));
        }
    }
}

/// Une paire de tuiles voisines.
type Paire = ((i64, i64), (i64, i64));

/// Les paires de tuiles voisines à comparer : `(couture, intérieur)`, chacune une paire de tuiles. Sur chaque arête
/// de chaque face, en trois points : la tuile du bord et sa voisine de l'autre face (couture), la tuile du bord et
/// sa voisine vers l'intérieur (intérieur). À chaque coin de face : la tuile du coin et ses voisines des autres faces
/// (couture), et ses voisines de sa face (intérieur).
fn paires() -> (Vec<Paire>, Vec<Paire>) {
    let n = G.n;
    let (mut couture, mut interieur) = (Vec::new(), Vec::new());
    let face = |t: (i64, i64)| t.0.div_euclid(G.pitch());
    for f in 0..6 {
        for k in [n / 5, n / 2, 4 * n / 5] {
            // (u, v) du bord, pas vers l'extérieur.
            for ((u, v), (du, dv)) in [((n - 1, k), (1, 0)), ((0, k), (-1, 0)), ((k, 0), (0, -1)), ((k, n - 1), (0, 1))] {
                let t = tuile(f, u, v);
                let dehors = G.neighbor(t, du, dv).expect("voisin d'arête");
                assert_ne!(face(dehors), f);
                couture.push((t, dehors));
                interieur.push((t, tuile(f, u - du, v - dv)));
            }
        }
        for (u, v) in [(0, 0), (n - 1, 0), (0, n - 1), (n - 1, n - 1)] {
            let t = tuile(f, u, v);
            for du in -1..=1 {
                for dv in -1..=1 {
                    if (du, dv) == (0, 0) {
                        continue;
                    }
                    if let Some(w) = G.neighbor(t, du, dv) {
                        if face(w) == f { interieur.push((t, w)) } else { couture.push((t, w)) }
                    }
                }
            }
        }
    }
    (couture, interieur)
}

/// Le 90ᵉ centile des écarts du champ entre les tuiles de chaque paire. Pas la moyenne : l'humidité a des fronts
/// (seuil de la pluie orographique, côte), des sauts de 10⁻³ qu'une paire sur cent environ enjambe, à la couture comme
/// ailleurs ; une moyenne sur quelques centaines de paires en dépend (J2-a2, journal, 2026-12-12). Un défaut de couture
/// touche toutes les paires d'une arête.
fn q90_ecart(w: &WorldGen, paires: &[Paire], champ: &dyn Fn(&WorldGen, (i64, i64)) -> f64) -> f64 {
    let mut v: Vec<f64> = paires.iter().map(|&(a, b)| (champ(w, a) - champ(w, b)).abs()).collect();
    v.sort_by(|a, b| a.total_cmp(b));
    v[(v.len() - 1) * 9 / 10]
}

/// Critère 3 : aux coutures (12 arêtes, 8 coins), l'écart d'altitude et l'écart d'humidité entre tuiles voisines ont
/// le même ordre qu'à l'intérieur d'une face : 90ᵉ centile aux coutures ≤ 3 × celui de l'intérieur + 10⁻⁶, sur 4 seeds.
#[test]
fn le_globe_n_a_pas_de_couture() {
    let (couture, interieur) = paires();
    for seed in SEEDS {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let alt = |w: &WorldGen, t: (i64, i64)| w.elevation(t.0, t.1);
        let hum = |w: &WorldGen, t: (i64, i64)| w.humidity(t.0, t.1);
        for (nom, champ) in [("altitude", &alt as &dyn Fn(&WorldGen, (i64, i64)) -> f64), ("humidité", &hum)] {
            let (c, i) = (q90_ecart(&w, &couture, champ), q90_ecart(&w, &interieur, champ));
            println!("seed {seed}, {nom} : q90 coutures {c:.3e}, intérieur {i:.3e}");
            assert!(c <= 3.0 * i + 1e-6, "seed {seed}, {nom} : coutures {c:.3e}, intérieur {i:.3e}");
        }
    }
}

/// Critère 4 : le vent est vrai sur toutes les faces. Le sens se lit sans passer par `north` : on avance d'un pas dans
/// le sens du vent et l'on regarde la latitude et la longitude d'arrivée.
#[test]
fn le_vent_suit_l_est_et_le_pole_sur_toutes_les_faces() {
    let w = WorldGen::globe(WorldSeed(42), G);
    let wind = &w.wind;
    // (latitude, longitude, vers l'est ?, vers le pôle ?) : alizés à 15°, vents d'ouest à 45°, vents polaires à 75°.
    let mut cas = Vec::new();
    for lon in [0.0, 30.0, 100.0, 200.0, 290.0] {
        cas.push((15.0, lon, false, false));
        cas.push((-15.0, lon, false, false));
        cas.push((45.0, lon, true, true));
        cas.push((-45.0, lon, true, true));
        cas.push((75.0, lon, false, false));
        cas.push((-75.0, lon, false, false));
    }
    for (lat, lon, est, pole) in cas {
        let p = point(lat, lon);
        let (vx, vy) = wind.wind_globe(&G, p);
        let (q, _) = G.advance(p, (vx * 100.0, vy * 100.0));
        let ((la0, lo0), (la1, lo1)) = (G.lat_lon(p), G.lat_lon(q));
        let dlon = (lo1 - lo0 + 3.0 * PI).rem_euclid(2.0 * PI) - PI;
        let vers_pole = la1.abs() > la0.abs();
        let face = G.face_of(p).0;
        assert_eq!(dlon > 0.0, est, "({lat}, {lon}), face {face} : Δlon {dlon:.2e}");
        assert_eq!(vers_pole, pole, "({lat}, {lon}), face {face} : lat {la0:.6} → {la1:.6}");
    }
}

