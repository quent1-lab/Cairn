//! La saison du globe selon la latitude et la continentalité (J2-c2, `docs/domaines/monde/chantiers/J2-c2.md`).
//!
//! Le cycle annuel de la température de l'air est, hors des tropiques, une sinusoïde (l'harmonique annuelle porte
//! 97-100 % de la variance des mois sur la Terre) : une demi-amplitude A1 et un retard du maximum sur le solstice
//! d'été local. Sur la Terre, l'une et l'autre suivent la **part de terres alentour** : l'air qui a passé sur un
//! continent suit sa surface, qui ne garde pas la chaleur (A1 grand, retard d'un mois) ; celui qui a passé sur la mer
//! suit l'eau, qui la garde (A1 petit, retard de deux mois). À 40-45° : ± 3 °C au large, ± 15 °C au cœur d'un
//! continent ; 63 jours de retard contre 25.
//!
//! La loi, mesurée sur la Terre (`scripts/j2c/saison.py`, NCEP-NCAR R1 1991-2020, air à σ = 0,995 ; ses terres
//! confirmées par les stations de GHCN-CAMS à 0,5 °C et 2 jours près) : par bande de 5° de |latitude|,
//! A1 = a(φ) + b(φ) c et retard = a'(φ) + b'(φ) c, c la part de terres dans un disque de 1 000 km, les deux
//! hémisphères ajustés ensemble (décision de l'utilisateur : à part de terres égale, les mers du Nord ont une saison
//! deux fois plus ample que l'océan Austral ; la loi commune laisse 1,4-2,2 °C d'écart sur les terres du Nord,
//! 0,3-0,7 au Sud). Une seule inertie ne rend pas les deux ensemble (la mer amortit plus que son retard ne le dit) :
//! deux lois.
//!
//! Sur le globe, l'équivalence d'échelle garde les angles (SEC) : le disque de 1 000 km de la Terre est un disque de
//! 8,99° d'arc. La part de terres se calcule sur la grille en latitude et longitude de
//! [`crate::humidity_grid::CELL_DEG`].

use cairn_core::Portable;
use std::f64::consts::{FRAC_PI_2, PI};

use crate::humidity_grid::CELL_DEG;
use crate::temperature::zonal_from_table;

/// Le rayon de la Terre, km : celui de la mesure.
pub const EARTH_RADIUS_KM: f64 = 6371.0;
/// Le rayon du disque de la continentalité sur la Terre, km (la mesure : la corrélation de A1 avec la part de terres
/// est la meilleure de 1 000 à 2 000 km au Nord, de 500 à 1 000 au Sud).
pub const CONTINENTALITY_RADIUS_KM: f64 = 1000.0;

/// a(φ) : la demi-amplitude A1 de la mer loin des terres (c = 0), °C, par bande de 5° (centres 2,5°, …, 87,5°).
/// Au-delà de 70°, la mer de la Terre est sous la glace une partie de l'année et suit la terre.
pub const A1_SEA_C: [f64; 18] =
    [0.76, 0.88, 1.22, 1.64, 2.20, 2.88, 3.29, 3.32, 3.05, 2.57, 2.27, 2.36, 4.28, 6.81, 9.66, 12.76, 15.69, 16.65];
/// b(φ) : ce que A1 gagne de la mer (c = 0) au continent (c = 1), °C.
pub const A1_LAND_C: [f64; 18] =
    [0.08, 0.88, 1.66, 3.50, 5.05, 6.34, 7.65, 9.54, 12.40, 14.57, 15.35, 15.83, 15.91, 14.11, 8.59, 3.56, -1.13, -2.35];
/// a'(φ) : le retard du maximum sur le solstice d'été local en mer loin des terres, jours. Sous 15°, l'harmonique
/// annuelle est faible (A1 de 1 à 3 °C) et la saison des pluies commande : le retard y pèse peu.
pub const LAG_SEA_DAYS: [f64; 18] = [
    47.47, 61.07, 68.82, 69.71, 67.11, 65.60, 65.21, 64.93, 63.38, 62.11, 60.82, 61.72, 55.05, 40.76, 39.90, 40.60, 34.04,
    31.57,
];
/// b'(φ) : ce que le retard gagne de la mer au continent, jours (négatif : le continent culmine plus tôt ; sous 15°,
/// la saison chaude des terres de la Terre précède les pluies).
pub const LAG_LAND_DAYS: [f64; 18] = [
    -98.37, -164.35, -130.53, -85.88, -62.98, -49.97, -42.47, -39.88, -38.49, -37.25, -35.93, -36.20, -31.46, -18.93,
    -27.26, -35.43, -26.76, -24.18,
];

/// La demi-amplitude A1 (°C) à |latitude| `abs_lat_deg` et part de terres `c` (0 à 1) ; jamais négative.
pub fn amplitude(abs_lat_deg: f64, c: f64) -> f64 {
    (zonal_from_table(&A1_SEA_C, abs_lat_deg) + zonal_from_table(&A1_LAND_C, abs_lat_deg) * c).max(0.0)
}

/// Le retard (jours) du maximum de la température sur le solstice d'été local, à |latitude| `abs_lat_deg` et part de
/// terres `c`.
pub fn lag_days(abs_lat_deg: f64, c: f64) -> f64 {
    zonal_from_table(&LAG_SEA_DAYS, abs_lat_deg) + zonal_from_table(&LAG_LAND_DAYS, abs_lat_deg) * c
}

/// La part de terres du globe dans un disque de [`CONTINENTALITY_RADIUS_KM`] (ramené en angle), sur la grille en
/// latitude et longitude.
pub struct SeasonGrid {
    nlon: usize,
    nlat: usize,
    /// c par maille, rangée par rangée du sud au nord.
    pub share: Vec<f64>,
}

impl SeasonGrid {
    /// Le centre de la maille (i, j), en radians : la convention de la grille d'humidité.
    pub fn centre(i: usize, j: usize) -> (f64, f64) {
        let cell = CELL_DEG.to_radians();
        (-FRAC_PI_2 + (j as f64 + 0.5) * cell, -PI + (i as f64 + 0.5) * cell)
    }

    pub fn dims(&self) -> (usize, usize) {
        (self.nlon, self.nlat)
    }

    /// La grille des terres données par `elevation(latitude, longitude)` (radians ; terre au-dessus de 0).
    pub fn build(elevation: &dyn Fn(f64, f64) -> f64) -> Self {
        let (nlon, nlat) = ((360.0 / CELL_DEG).round() as usize, (180.0 / CELL_DEG).round() as usize);
        let mut land = vec![0.0; nlon * nlat];
        for j in 0..nlat {
            for i in 0..nlon {
                let (lat, lon) = Self::centre(i, j);
                land[j * nlon + i] = if elevation(lat, lon) > 0.0 { 1.0 } else { 0.0 };
            }
        }
        Self::from_land(&land, nlon, nlat)
    }

    /// La part de terres d'une grille de terres (1 ou 0 par maille) : chaque maille dont le centre est à moins du
    /// rayon compte, pondérée par son aire (cos φ).
    pub fn from_land(land: &[f64], nlon: usize, nlat: usize) -> Self {
        let cell = CELL_DEG.to_radians();
        let r = CONTINENTALITY_RADIUS_KM / EARTH_RADIUS_KM;
        let cos_r = r.cos_p();
        // Sommes cumulées par rangée (une maille de plus : prefix[i] = somme des i premières).
        let mut prefix = vec![0.0; (nlon + 1) * nlat];
        for j in 0..nlat {
            for i in 0..nlon {
                prefix[j * (nlon + 1) + i + 1] = prefix[j * (nlon + 1) + i] + land[j * nlon + i];
            }
        }
        // Somme des terres de la rangée j sur les mailles i − k ..= i + k (périodique), 2k + 1 ≤ nlon.
        let arc = |j: usize, i: usize, k: usize| -> f64 {
            let row = &prefix[j * (nlon + 1)..(j + 1) * (nlon + 1)];
            let total = row[nlon];
            if 2 * k + 1 >= nlon {
                return total;
            }
            let lo = (i + nlon - k) % nlon;
            let hi = (i + k) % nlon; // inclus
            if lo <= hi { row[hi + 1] - row[lo] } else { total - row[lo] + row[hi + 1] }
        };
        let kj = (r / cell).floor() as usize;
        let mut share = vec![0.0; nlon * nlat];
        for j in 0..nlat {
            let (phi1, _) = Self::centre(0, j);
            let (s1, c1) = phi1.sin_cos_p();
            // Pour chaque rangée voisine, la demi-largeur en mailles du disque (la même pour toute la rangée j).
            let rows: Vec<(usize, usize, f64)> = (j.saturating_sub(kj)..=(j + kj).min(nlat - 1))
                .filter_map(|j2| {
                    let (phi2, _) = Self::centre(0, j2);
                    let (s2, c2) = phi2.sin_cos_p();
                    let den = c1 * c2;
                    let x = if den > 0.0 { (cos_r - s1 * s2) / den } else { -1.0 };
                    if x > 1.0 {
                        return None; // rangée hors du disque
                    }
                    let dlon = x.max(-1.0).acos_p();
                    let k = ((dlon / cell).floor() as usize).min(nlon / 2);
                    Some((j2, k, c2))
                })
                .collect();
            for i in 0..nlon {
                let (mut num, mut den) = (0.0, 0.0);
                for &(j2, k, w) in &rows {
                    let n = (2 * k + 1).min(nlon) as f64;
                    num += w * arc(j2, i, k);
                    den += w * n;
                }
                share[j * nlon + i] = if den > 0.0 { num / den } else { 0.0 };
            }
        }
        Self { nlon, nlat, share }
    }

    /// La part de terres c au point (latitude, longitude), en radians : interpolation bilinéaire (périodique en
    /// longitude, bornée aux dernières rangées vers les pôles).
    pub fn continentality_at(&self, lat: f64, lon: f64) -> f64 {
        let cell = CELL_DEG.to_radians();
        let fj = ((lat + FRAC_PI_2) / cell - 0.5).clamp(0.0, (self.nlat - 1) as f64);
        let fi = (lon + PI) / cell - 0.5;
        let i0f = fi.floor();
        let a = fi - i0f;
        let i0 = i0f.rem_euclid(self.nlon as f64) as usize;
        let i1 = (i0 + 1) % self.nlon;
        let j0 = (fj.floor() as usize).min(self.nlat - 2);
        let b = fj - j0 as f64;
        let n = self.nlon;
        let v = &self.share;
        v[j0 * n + i0] * (1.0 - a) * (1.0 - b) + v[j0 * n + i1] * a * (1.0 - b) + v[(j0 + 1) * n + i0] * (1.0 - a) * b
            + v[(j0 + 1) * n + i1] * a * b
    }

    /// La saison au point (latitude, longitude), en radians : (A1 en °C, retard en jours sur le solstice d'été local).
    pub fn cycle_at(&self, lat: f64, lon: f64) -> (f64, f64) {
        let c = self.continentality_at(lat, lon);
        let abs_lat_deg = lat.abs().to_degrees();
        (amplitude(abs_lat_deg, c), lag_days(abs_lat_deg, c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un globe dont l'hémisphère de longitude ouest (−180° à 0°) est terre, l'est mer.
    fn moitie() -> SeasonGrid {
        SeasonGrid::build(&|_lat, lon| if lon < 0.0 { 1.0 } else { -1.0 })
    }

    #[test]
    fn la_part_de_terres_va_de_la_mer_au_continent() {
        let g = moitie();
        let lat = 45f64.to_radians();
        // Au cœur de chaque moitié, à plus de 9° d'arc de toute côte : 1 et 0 exactement.
        assert_eq!(g.continentality_at(lat, (-90f64).to_radians()), 1.0);
        assert_eq!(g.continentality_at(lat, 90f64.to_radians()), 0.0);
        // Sur la côte, la moitié du disque (à une maille près).
        let cote = g.continentality_at(lat, 0.0);
        assert!((cote - 0.5).abs() < 0.05, "côte {cote}");
    }

    /// La grandeur visée (J2-c2) : à 45°, le cœur d'un continent a la saison de la Terre au cœur d'un continent
    /// (A1 = a + b ≈ 16,3 °C, retard ≈ 25 jours), la mer loin des terres celle de la mer (2,8 °C, 63 jours). La saison
    /// d'avant (± 18 °C × |latitude| / 90°, au solstice) donnait 9 °C et 0 jour aux deux.
    #[test]
    fn la_saison_du_globe_suit_la_continentalite() {
        let g = moitie();
        let lat = 45f64.to_radians();
        let (a_terre, r_terre) = g.cycle_at(lat, (-90f64).to_radians());
        let (a_mer, r_mer) = g.cycle_at(lat, 90f64.to_radians());
        assert!((a_terre - 16.30).abs() < 0.1, "A1 terre {a_terre}");
        assert!((a_mer - 2.81).abs() < 0.1, "A1 mer {a_mer}");
        assert!((r_terre - 24.87).abs() < 0.5, "retard terre {r_terre}");
        assert!((r_mer - 62.75).abs() < 0.5, "retard mer {r_mer}");
    }
}
