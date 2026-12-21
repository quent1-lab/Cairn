//! La saison du globe selon la latitude et la continentalité (J2-c2, `docs/domaines/monde/chantiers/J2-c2.md`).
//!
//! Le cycle annuel de la température de l'air est, hors des tropiques, une sinusoïde (l'harmonique annuelle porte
//! 97-100 % de la variance des mois sur la Terre) : une demi-amplitude A1 et un retard du maximum sur le solstice
//! d'été local. Sur la Terre, l'une et l'autre suivent **la part de terres sur laquelle l'air a passé** : l'air venu
//! d'un continent suit sa surface, qui ne garde pas la chaleur (A1 grand, retard d'un mois) ; celui venu de la mer suit
//! l'eau, qui la garde (A1 petit, retard de deux mois). À 40-45° : ± 3 °C au large, ± 15 °C au cœur d'un continent ;
//! 63 jours de retard contre 27. Les côtes ouest des latitudes moyennes, sous le vent d'ouest, sont maritimes (Brest),
//! les côtes est continentales (Vladivostok).
//!
//! La continentalité c : la part de terres le long de la trajectoire remontée dans le vent moyen annuel de surface,
//! pondérée par exp(− s / L), s la distance parcourue, L = 2 000 km (pas de 50 km, jusqu'à 4 L). Mesurée sur la
//! Terre, elle rend les côtes ouest et est à 0,3 et 0,8 °C près, quand la part de terres d'un disque de 1 000 km les
//! manque de − 2,2 et + 4,3 °C (même écart moyen sur les terres ; contre-lecture de J2-c2, point 4).
//!
//! La loi, mesurée sur la Terre (`scripts/j2c/saison.py`, section 12 ; NCEP-NCAR R1 1991-2020, air à σ = 0,995 ; les
//! terres confirmées par les stations de GHCN-CAMS à 0,5 °C et 2 jours près) : par bande de 5° de |latitude|,
//! A1 = a(φ) + b(φ) c et retard = a'(φ) + b'(φ) c, les deux hémisphères ajustés ensemble (décision de l'utilisateur),
//! sans les calottes (Antarctique, Groenland), comme la moyenne de J2-c1. À part de terres égale, les mers du Nord ont
//! une saison deux fois plus ample que l'océan Austral, que c ne voit pas : la loi commune laisse ≈ + 1,7 °C sur les
//! mers du Nord loin des terres, ± 1 à 1,6 aux c intermédiaires, rien sur les terres du Nord à c > 0,75. Une seule
//! inertie ne rend pas A1 et retard ensemble (la mer amortit plus que son retard ne le dit) : deux lois.
//!
//! Sur le globe, l'équivalence d'échelle garde les angles (SEC) : les longueurs de la Terre s'y lisent en angle
//! (L = 2 000 km : 18,0° d'arc). La trajectoire remonte le vent du modèle sur la grille en latitude et longitude de
//! [`crate::humidity_grid::CELL_DEG`] (sa direction seule, lue à la maille la plus proche, comme le script).

use cairn_core::Portable;
use std::f64::consts::{FRAC_PI_2, PI};

use crate::humidity_grid::CELL_DEG;
use crate::temperature::zonal_from_table;

/// Le rayon de la Terre, km : celui de la mesure.
pub const EARTH_RADIUS_KM: f64 = 6371.0;
/// La longueur de pondération de la trajectoire sur la Terre, km (mesurée : 2 000 km, seule sans biais de côte ;
/// 1 000 km laisse − 1,2 et + 0,7 °C).
pub const UPWIND_LENGTH_KM: f64 = 2000.0;
/// Le pas de la trajectoire sur la Terre, km (celui de la mesure).
pub const UPWIND_STEP_KM: f64 = 50.0;

/// a(φ) : la demi-amplitude A1 sans terres en amont (c = 0), °C, par bande de 5° (centres 2,5°, …, 87,5°). Au-delà
/// de 65°, la mer de la Terre est sous la glace une partie de l'année et suit la terre.
pub const A1_SEA_C: [f64; 18] =
    [0.80, 1.01, 1.40, 1.95, 2.58, 3.40, 3.72, 3.48, 2.87, 2.14, 1.70, 2.07, 4.27, 8.30, 13.15, 14.53, 16.26, 17.27];
/// b(φ) : ce que A1 gagne de c = 0 à c = 1, °C.
pub const A1_LAND_C: [f64; 18] =
    [-0.23, 0.73, 1.69, 4.22, 6.77, 7.10, 8.27, 10.13, 12.59, 14.67, 15.45, 15.27, 13.24, 8.47, 1.22, -0.18, -1.21, -4.85];
/// a'(φ) : le retard du maximum sur le solstice d'été local sans terres en amont, jours. Sous 15°, l'harmonique
/// annuelle est faible (A1 de 1 à 3 °C) et la saison des pluies commande : le retard y pèse peu.
pub const LAG_SEA_DAYS: [f64; 18] = [
    35.93, 44.22, 56.74, 59.97, 59.71, 60.66, 61.79, 63.54, 63.18, 62.39, 61.32, 61.82, 55.38, 43.35, 37.07, 35.50, 32.30,
    30.38,
];
/// b'(φ) : ce que le retard gagne de c = 0 à c = 1, jours (négatif : le continent culmine plus tôt ; sous 15°, la
/// saison chaude des terres de la Terre précède les pluies).
pub const LAG_LAND_DAYS: [f64; 18] = [
    -112.40, -195.17, -150.67, -88.65, -67.09, -51.52, -40.89, -39.21, -36.21, -34.79, -33.57, -33.41, -26.67, -15.11,
    -7.31, -7.21, -7.87, -7.67,
];

/// La demi-amplitude A1 (°C) à |latitude| `abs_lat_deg` et continentalité `c` (0 à 1) ; jamais négative. Sous 2,5°
/// (le centre de la première bande), elle décroît jusqu'à 0 à l'équateur : le retard se compte du solstice d'été de
/// chaque hémisphère, les phases des deux côtés sont opposées, et l'interpolation de la sinusoïde (A cos, A sin) entre
/// − 2,5° et + 2,5° passe par 0 (contre-lecture de J2-c2, point 3 : sans cela, un saut de 2 A1 aux solstices).
pub fn amplitude(abs_lat_deg: f64, c: f64) -> f64 {
    let a = (zonal_from_table(&A1_SEA_C, abs_lat_deg) + zonal_from_table(&A1_LAND_C, abs_lat_deg) * c).max(0.0);
    a * (abs_lat_deg / 2.5).min(1.0)
}

/// Le retard (jours) du maximum de la température sur le solstice d'été local, à |latitude| `abs_lat_deg` et
/// continentalité `c`.
pub fn lag_days(abs_lat_deg: f64, c: f64) -> f64 {
    zonal_from_table(&LAG_SEA_DAYS, abs_lat_deg) + zonal_from_table(&LAG_LAND_DAYS, abs_lat_deg) * c
}

/// La continentalité du globe sur la grille en latitude et longitude.
pub struct SeasonGrid {
    nlon: usize,
    nlat: usize,
    /// c par maille, rangée par rangée du sud au nord.
    pub share: Vec<f64>,
}

impl SeasonGrid {
    /// Les octets de la grille (paquet du climat, [`crate::climate_pack`]).
    pub(crate) fn write(&self, w: &mut crate::climate_pack::Writer) {
        w.len(self.nlon);
        w.len(self.nlat);
        w.f64s(&self.share);
    }

    /// La grille relue de ses octets.
    pub(crate) fn read(r: &mut crate::climate_pack::Reader) -> Result<Self, crate::climate_pack::PackError> {
        let (nlon, nlat) = (r.len()?, r.len()?);
        let share = r.f64s()?;
        if share.len() != nlon * nlat {
            return Err(crate::climate_pack::PackError::Truncated);
        }
        Ok(Self { nlon, nlat, share })
    }

    /// Le centre de la maille (i, j), en radians : la convention de la grille d'humidité.
    pub fn centre(i: usize, j: usize) -> (f64, f64) {
        let cell = CELL_DEG.to_radians();
        (-FRAC_PI_2 + (j as f64 + 0.5) * cell, -PI + (i as f64 + 0.5) * cell)
    }

    pub fn dims(&self) -> (usize, usize) {
        ((360.0 / CELL_DEG).round() as usize, (180.0 / CELL_DEG).round() as usize)
    }

    /// La continentalité des terres données par `elevation(latitude, longitude)` (radians ; terre au-dessus de 0),
    /// sous le vent `wind(latitude, longitude)` = (vers l'est, vers le nord), unités quelconques (sa direction seule
    /// compte), l'un et l'autre lus au centre des mailles.
    pub fn build(elevation: &dyn Fn(f64, f64) -> f64, wind: &dyn Fn(f64, f64) -> (f64, f64)) -> Self {
        let (nlon, nlat) = ((360.0 / CELL_DEG).round() as usize, (180.0 / CELL_DEG).round() as usize);
        let mut land = vec![0.0; nlon * nlat];
        let mut winds = vec![(0.0, 0.0); nlon * nlat];
        for j in 0..nlat {
            for i in 0..nlon {
                let (lat, lon) = Self::centre(i, j);
                land[j * nlon + i] = if elevation(lat, lon) > 0.0 { 1.0 } else { 0.0 };
                winds[j * nlon + i] = wind(lat, lon);
            }
        }
        Self::from_land(&land, &winds, nlon, nlat)
    }

    /// La continentalité d'une grille de terres (1 ou 0 par maille) sous un vent par maille (vers l'est, vers le
    /// nord) : pour chaque maille, la moyenne des terres rencontrées en remontant le vent depuis son centre, pondérée
    /// par exp(− s / L), chaque pas lu à la maille la plus proche (l'algorithme de `scripts/j2c/saison.py`).
    pub fn from_land(land: &[f64], winds: &[(f64, f64)], nlon: usize, nlat: usize) -> Self {
        let cell = CELL_DEG.to_radians();
        let d = UPWIND_STEP_KM / EARTH_RADIUS_KM;
        let steps = (4.0 * UPWIND_LENGTH_KM / UPWIND_STEP_KM).floor() as usize;
        let weights: Vec<f64> = (0..=steps).map(|k| (-(k as f64) * UPWIND_STEP_KM / UPWIND_LENGTH_KM).exp_p()).collect();
        let den: f64 = weights.iter().sum();
        let nearest = |phi: f64, lam: f64| -> usize {
            let j = (((phi + FRAC_PI_2) / cell).floor().max(0.0) as usize).min(nlat - 1);
            let i = ((lam + PI) / cell).floor().rem_euclid(nlon as f64) as usize % nlon;
            j * nlon + i
        };
        let mut share = vec![0.0; nlon * nlat];
        for j in 0..nlat {
            for i in 0..nlon {
                let (mut phi, mut lam) = Self::centre(i, j);
                let mut num = 0.0;
                for &w in &weights {
                    let k = nearest(phi, lam);
                    num += w * land[k];
                    let (u, v) = winds[k];
                    let sp = u.hypot_p(v).max(1e-6);
                    phi -= v / sp * d;
                    lam -= u / sp * d / phi.cos_p().max(1e-3);
                    if phi > FRAC_PI_2 {
                        phi = PI - phi;
                        lam += PI;
                    } else if phi < -FRAC_PI_2 {
                        phi = -PI - phi;
                        lam += PI;
                    }
                }
                share[j * nlon + i] = num / den;
            }
        }
        Self { nlon, nlat, share }
    }

    /// La continentalité c au point (latitude, longitude), en radians : interpolation bilinéaire (périodique en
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

    /// Un globe dont l'hémisphère de longitude ouest (−180° à 0°) est terre, l'est mer, sous un vent d'ouest partout.
    fn moitie() -> SeasonGrid {
        SeasonGrid::build(&|_lat, lon| if lon < 0.0 { 1.0 } else { -1.0 }, &|_lat, _lon| (1.0, 0.0))
    }

    #[test]
    fn la_continentalite_va_de_la_mer_au_continent() {
        let g = moitie();
        let lat = 45f64.to_radians();
        // Au bord est de la terre, tout l'amont (8 000 km, 102° de longitude à 45°) est terre ; loin à l'est de la
        // terre, tout l'amont est mer.
        assert_eq!(g.continentality_at(lat, (-5f64).to_radians()), 1.0);
        assert_eq!(g.continentality_at(lat, 175f64.to_radians()), 0.0);
    }

    /// La grandeur visée (contre-lecture de J2-c2, point 4) : sous le vent d'ouest, la côte ouest d'un continent est
    /// maritime, sa côte est continentale. À 45°, la côte ouest (−175°, l'air vient de la mer) a A1 ≈ 6,6 °C ; le bord
    /// est (−5°) A1 = a + b ≈ 16,1 °C. Une part de terres dans un disque, symétrique, leur donnait la même valeur.
    #[test]
    fn la_cote_ouest_est_maritime_sous_le_vent_d_ouest() {
        let g = moitie();
        let lat = 45f64.to_radians();
        let (a_ouest, r_ouest) = g.cycle_at(lat, (-175f64).to_radians());
        let (a_est, r_est) = g.cycle_at(lat, (-5f64).to_radians());
        assert!((a_est - 16.14).abs() < 0.1, "A1 bord est {a_est}");
        assert!(a_est - a_ouest > 8.0, "A1 côte ouest {a_ouest}, bord est {a_est}");
        assert!(r_ouest - r_est > 20.0, "retard côte ouest {r_ouest}, bord est {r_est}");
    }

    #[test]
    fn la_saison_s_eteint_a_l_equateur() {
        // Les phases des deux hémisphères sont opposées : A1 passe par 0 à l'équateur, sans saut.
        assert_eq!(amplitude(0.0, 0.5), 0.0);
        assert!((amplitude(2.5, 0.5) - (0.80 - 0.23 * 0.5)).abs() < 1e-12);
    }
}
