//! Les tuiles de terrain du globe (J2-e, `docs/domaines/interface/chantiers/J2-e.md`) : ce que lit le moteur de
//! `/globe/`. Chaque face du cube-sphère est découpée en quatre à chaque niveau ; une tuile porte `COTE` mailles
//! de côté et un point de bordure de chaque côté, pour que les pentes se raccordent d'une tuile à l'autre.
//!
//! Une tuile (petit-boutiste) : f32 altitude minimale (m), f32 pas (m), puis `N × N` u16 (altitude = min + pas × q),
//! `N × N` u8 biome, `N × N` u8 couvert des houppiers. L'échelle propre à chaque tuile garde la précision de près.
//!
//! Sous la mer, le biome est celui qu'aurait la terre à cet endroit : la côte se lit dans l'altitude, et les couleurs
//! interpolées ne tirent pas la plage vers le bleu.

use crate::iso::ELEVATION_M;
use crate::objets::couvert;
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

/// Le dernier niveau lu à la tuile la plus proche : ses points sont à 470 m environ, la demi-tuile d'écart n'y compte pas.
const AU_PLUS_PROCHE: u32 = 3;

/// La tuile du monde (atlas) qui contient chaque point d'une tuile de terrain, et l'altitude normalisée du point.
///
/// Le monde ne donne l'altitude qu'au centre de ses tuiles de 2 m. Lue à la tuile la plus proche, la pente entre deux
/// points saute quand leur écart en tuiles change d'une unité, et une grille se dessine sur le relief de près. Elle
/// s'interpole donc entre les centres voisins. Les points d'une face suivent ses colonnes et ses lignes : un axe après
/// l'autre suffit. Sur une arête du cube, où un voisin manque, le point garde sa tuile, la même vue des deux faces.
fn altitudes(wg: &WorldGen, g: &Globe, face: usize, niveau: u32, i: u32, j: u32) -> Vec<((i64, i64), f64)> {
    let total = i64::from(1u32 << niveau) * COTE as i64;
    // Deux points de plus par côté : au plus fin, le voisin immédiat peut être dans la même tuile.
    let marge = if niveau <= AU_PLUS_PROCHE { 0 } else { 2 };
    let m = N + 2 * marge;
    let rang = |t: u32, p: usize| i64::from(t) * COTE as i64 + p as i64 - 1 - marge as i64;
    let mut lus = Vec::with_capacity(m * m);
    for q in 0..m {
        for p in 0..m {
            let (a, b) = (rang(i, p), rang(j, q));
            let dedans = (0..total).contains(&a) && (0..total).contains(&b);
            let (x, y) = if marge > 0 && dedans {
                (face as i64 * g.pitch() + a * g.n / total, b * g.n / total)
            } else {
                g.tile_of(g.from_sphere(direction(face, a as f64 / total as f64, b as f64 / total as f64)))
            };
            lus.push(((x, y), wg.elevation(x, y)));
        }
    }
    if marge == 0 {
        return lus;
    }
    // Pour chaque point d'un axe : les deux rangs dont les centres l'encadrent, et la part du second.
    let encadre = |t: u32| -> Vec<Option<(usize, usize, f64)>> {
        let tuile_de = |p: usize| Some(rang(t, p)).filter(|a| (0..total).contains(a)).map(|a| a * g.n / total);
        (marge..marge + N)
            .map(|p| {
                let place = rang(t, p) as f64 * g.n as f64 / total as f64 - 0.5;
                let ici = tuile_de(p)?;
                let vers_avant = place >= ici as f64;
                let (r, autre) = (1..=marge)
                    .map(|d| if vers_avant { p + d } else { p - d })
                    .find_map(|r| tuile_de(r).filter(|&c| c != ici).map(|c| (r, c)))?;
                Some((p, r, (place - ici as f64) / (autre - ici) as f64))
            })
            .collect()
    };
    let (cols, ligs) = (encadre(i), encadre(j));
    let mut out = Vec::with_capacity(N * N);
    for (q, l) in ligs.iter().enumerate() {
        for (p, c) in cols.iter().enumerate() {
            let (tuile, proche) = lus[(q + marge) * m + p + marge];
            let e = match (c, l) {
                (&Some((p0, p1, fp)), &Some((q0, q1, fq))) => {
                    let ligne = |q: usize| lus[q * m + p0].1 * (1.0 - fp) + lus[q * m + p1].1 * fp;
                    ligne(q0) * (1.0 - fq) + ligne(q1) * fq
                }
                _ => proche,
            };
            out.push((tuile, e));
        }
    }
    out
}

/// La tuile (i, j) du niveau `niveau` d'une face.
pub fn tuile(wg: &WorldGen, g: &Globe, face: usize, niveau: u32, i: u32, j: u32) -> Vec<u8> {
    let (mut alt, mut bio, mut can) = (Vec::with_capacity(N * N), Vec::with_capacity(N * N), Vec::with_capacity(N * N));
    for ((x, y), e) in altitudes(wg, g, face, niveau, i, j) {
        let terre = e.max(1e-6);
        let b = Biome::classify(wg.biome_elevation(terre), wg.mean_temperature(x, y, terre), wg.precipitation(x, y));
        alt.push((e * ELEVATION_M) as f32);
        bio.push(b as u8);
        can.push(if e > 0.0 { (couvert(g, g.to_sphere((x as f64 + 0.5, y as f64 + 0.5)), b) * 255.0).round() as u8 } else { 0 });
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

    /// Au plus fin, les points (1,83 m) sont plus serrés que les tuiles du monde (2 m) : deux points voisins tombent
    /// parfois dans la même tuile. La pente ne doit pas s'y annuler, sinon une grille se dessine sur le relief.
    #[test]
    fn la_pente_ne_s_annule_pas_entre_deux_points_d_une_meme_tuile() {
        let g = Globe::CAIRN;
        let wg = WorldGen::globe(cairn_core::WorldSeed(1_845_444_836), g);
        let (la, lo) = (0.80f64, -3.03f64);
        let (face, x, y) = g.face_of(g.from_sphere([la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin()]));
        for niveau in [9u32, 10, 11] {
            let k = f64::from(1u32 << niveau) / g.n as f64;
            let a = altitudes(&wg, &g, face, niveau, (x * k) as u32, (y * k) as u32);
            // La marche moyenne d'une colonne à la suivante : elle varie doucement avec le relief.
            let pas: Vec<f64> = (0..N - 1).map(|p| (0..N).map(|q| (a[q * N + p + 1].1 - a[q * N + p].1).abs()).sum()).collect();
            let pire = (1..N - 2).map(|p| pas[p] / (0.5 * (pas[p - 1] + pas[p + 1]))).fold(f64::MAX, f64::min);
            println!("niveau {niveau} : marche la plus faible, {pire:.2} de ses voisines");
            assert!(pire > 0.8, "niveau {niveau} : {pire:.2}");
        }
    }
}
