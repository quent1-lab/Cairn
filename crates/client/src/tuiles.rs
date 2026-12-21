//! Les tuiles de terrain du globe (J2-e, `docs/domaines/interface/chantiers/J2-e.md`) : ce que lit le moteur de
//! `/globe/`. Chaque face du cube-sphère est découpée en quatre à chaque niveau ; une tuile porte `COTE` mailles
//! de côté et un point de bordure de chaque côté, pour que les pentes se raccordent d'une tuile à l'autre.
//!
//! Une tuile (petit-boutiste) : f32 altitude minimale (m), f32 pas (m), puis `N × N` u16 (altitude = min + pas × q),
//! `N × N` u8 biome, `N × N` u8 couvert des houppiers. L'échelle propre à chaque tuile garde la précision de près.
//!
//! Sous la mer, le biome est celui qu'aurait la terre à cet endroit : la côte se lit dans l'altitude, et les couleurs
//! interpolées ne tirent pas la plage vers le bleu.

use crate::decor::canopy_cover;
use crate::iso::ELEVATION_M;
use cairn_core::Portable;
use cairn_core::globe::Globe;
use cairn_worldgen::{Biome, WorldGen};
use std::f64::consts::FRAC_PI_2;

/// Mailles par côté de tuile.
pub const COTE: usize = 128;
/// Points par côté, bordure comprise.
pub const N: usize = COTE + 3;
/// Octets d'une tuile.
pub const OCTETS: usize = 8 + N * N * 4;

/// Les faces (centre, axe des x, axe des y) : celles de `cairn_core::globe`, dont un test garde l'accord.
pub const FACES: [[[f64; 3]; 3]; 6] = [
    [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]],
    [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]],
    [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]],
    [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]],
    [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
    [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]],
];

/// La direction du point (u, v) d'une face, en parts de son côté ; hors de [0, 1], la face se prolonge.
pub fn direction(face: usize, u: f64, v: f64) -> [f64; 3] {
    let [c, eu, ev] = FACES[face];
    let (a, b) = (((u - 0.5) * FRAC_PI_2).tan_p(), ((v - 0.5) * FRAC_PI_2).tan_p());
    let d = [0, 1, 2].map(|k| c[k] + a * eu[k] + b * ev[k]);
    let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    d.map(|x| x / n)
}

/// La tuile (i, j) du niveau `niveau` d'une face.
pub fn tuile(wg: &WorldGen, g: &Globe, face: usize, niveau: u32, i: u32, j: u32) -> Vec<u8> {
    let cote = f64::from(1u32 << niveau) * COTE as f64;
    let (mut alt, mut bio, mut can) = (Vec::with_capacity(N * N), Vec::with_capacity(N * N), Vec::with_capacity(N * N));
    for q in 0..N {
        for p in 0..N {
            let u = (f64::from(i) * COTE as f64 + p as f64 - 1.0) / cote;
            let v = (f64::from(j) * COTE as f64 + q as f64 - 1.0) / cote;
            let (x, y) = g.tile_of(g.from_sphere(direction(face, u, v)));
            let e = wg.elevation(x, y);
            let terre = e.max(1e-6);
            let b = Biome::classify(wg.biome_elevation(terre), wg.mean_temperature(x, y, terre), wg.precipitation(x, y));
            alt.push((e * ELEVATION_M) as f32);
            bio.push(b as u8);
            can.push(if e > 0.0 { (canopy_cover(x as f64, y as f64, b) * 255.0).round() as u8 } else { 0 });
        }
    }
    let (min, max) = alt.iter().fold((f32::MAX, f32::MIN), |(a, b), &h| (a.min(h), b.max(h)));
    let pas = ((max - min) / 65535.0).max(1e-6);
    let mut out = Vec::with_capacity(OCTETS);
    out.extend(min.to_le_bytes());
    out.extend(pas.to_le_bytes());
    for h in alt {
        out.extend((((h - min) / pas).round() as u16).to_le_bytes());
    }
    out.extend(bio);
    out.extend(can);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_faces_sont_celles_du_globe() {
        let g = Globe::CAIRN;
        for face in 0..6 {
            for (u, v) in [(0.5, 0.5), (0.1, 0.8), (0.93, 0.02)] {
                let n = g.n as f64;
                let a = g.to_sphere(((face as i64 * g.pitch()) as f64 + u * n, v * n));
                let b = direction(face, u, v);
                assert!((0..3).all(|k| (a[k] - b[k]).abs() < 1e-9), "face {face} : {a:?} contre {b:?}");
            }
        }
    }

    /// Deux points qui coïncident sur l'arête commune de deux faces : la même direction.
    #[test]
    fn une_arete_se_raccorde() {
        for k in 0..=8 {
            let v = f64::from(k) / 8.0;
            let (a, b) = (direction(0, 1.0, v), direction(1, 0.0, v));
            assert!((0..3).all(|k| (a[k] - b[k]).abs() < 1e-12), "{a:?} contre {b:?}");
        }
    }
}
