//! Le vent stationnaire du globe : la part du vent qui varie avec la longitude (VLO,
//! `docs/domaines/monde/chantiers/VLO.md`).
//!
//! Sur la Terre, le vent de surface moyen sur l'année varie avec la longitude autant que sa moyenne zonale : des
//! hautes pressions sur les océans subtropicaux (le vent vers l'équateur le long des côtes ouest des continents, vers
//! le pôle le long des côtes est), des basses sur les océans subpolaires. Elles suivent les terres et les mers.
//!
//! Le mécanisme, mesuré sur la Terre (NCEP-NCAR, `scripts/vlo/loi.py`) :
//! 1. **la pression stationnaire** p* = A(|φ|) · terres*, terres* étant la part de terres lissée sur ±L° de longitude
//!    et ±5° de latitude, moins sa moyenne de rangée ; A, une table par bande de 5° de latitude (hPa par unité de part
//!    de terres) : négative à 15-40° (les océans plus hauts), positive à 45-75° (les océans plus bas) ;
//! 2. **le vent qui en découle** par l'équilibre de Coriolis, de la pression et d'un frottement linéaire r :
//!    f k × v + r v = −∇p / ρ, soit v = −(r G − f k × G) / (r² + f²), G = ∇p / ρ ; à l'équateur (f = 0), le vent
//!    descend la pente de pression ;
//! 3. calculé comme sur une Terre qui aurait les terres du globe (rayon et rotation de la Terre : l'équivalence
//!    d'échelle garde les angles et les durées), puis ramené à l'unité du modèle par le rapport des moyennes du vent
//!    zonal (celle du modèle, celle de la Terre, [`EARTH_MEAN_ZONAL_WIND`]).
//!
//! Il s'ajoute au vent zonal ([`crate::wind::WindField::east_poleward`]) ; sa moyenne de rangée est nulle. Grille en
//! latitude et longitude de [`crate::humidity_grid::CELL_DEG`], la même que celle de l'humidité.

use cairn_core::Portable;
use std::f64::consts::{FRAC_PI_2, PI};

use crate::humidity_grid::CELL_DEG;
use crate::wind::WindConfig;

/// La moyenne sur la sphère, pondérée par la surface, de la magnitude du vent zonal moyen de la Terre (ū, v̄ de chaque
/// rangée), en m/s : NCEP-NCAR Reanalysis 1, niveau σ = 0,995, moyenne annuelle 1991-2020 (VLO, mesure 2). Le vent
/// total y fait 3,68 m/s.
pub const EARTH_MEAN_ZONAL_WIND: f64 = 2.90;

/// La loi A(|φ|) en hPa par unité de part de terres, par bande de 5° (centres à 2,5°, 7,5°, …, 87,5°), terres lissées
/// sur ±20° de longitude : la régression de la pression au niveau de la mer (moins sa moyenne de rangée) sur terres*,
/// hémisphère Nord, moyenne annuelle (`out/vlo/loi_L20_r1.txt`). Le Sud la confirme à 15-40° à 1,5 hPa près.
pub const PRESSURE_LAW_L20: [f64; 18] =
    [1.45, 1.20, -1.17, -4.25, -6.24, -7.27, -5.51, -1.72, 1.54, 5.60, 9.36, 11.12, 10.62, 9.48, 7.39, 2.53, 4.21, -0.36];

/// La même loi, terres lissées sur ±10° de longitude (`out/vlo/loi_L10_r1.txt`) : le bas de la fourchette de L.
pub const PRESSURE_LAW_L10: [f64; 18] =
    [0.89, 0.86, -1.15, -3.88, -5.64, -6.61, -5.07, -1.64, 1.33, 4.90, 8.25, 10.19, 9.79, 8.31, 6.32, 2.89, 4.06, -0.22];

const EARTH_RADIUS_M: f64 = 6.371e6;
const EARTH_OMEGA: f64 = 7.292e-5;
const AIR_DENSITY: f64 = 1.2;
/// Le lissage en latitude de terres*, ±5° : celui de la mesure.
const LAT_SMOOTHING_DEG: f64 = 5.0;

/// Sous cette latitude (degrés), pas de vent stationnaire ; au-dessus de [`EQUATOR_FULL_DEG`], tout ; linéaire entre
/// les deux (VLO, décision de l'utilisateur au point de cap du 2026-12-17). La loi est mesurée de 15 à 65° ; à 0-10°,
/// elle ne rend pas le vent de la Terre (r(u) = −0,54, σ double à 0-5°) : à f → 0, le vent descend la pente de pression
/// et vide les terres de l'équateur de l'air de mer ; l'écart en longitude de la Terre y tient aux mers (Walker).
pub const EQUATOR_NONE_DEG: f64 = 5.0;
/// Voir [`EQUATOR_NONE_DEG`].
pub const EQUATOR_FULL_DEG: f64 = 15.0;

/// Le poids du vent stationnaire à |φ| (degrés) : 0 sous [`EQUATOR_NONE_DEG`], 1 au-dessus de [`EQUATOR_FULL_DEG`].
pub fn equator_weight(abs_lat_deg: f64) -> f64 {
    ((abs_lat_deg - EQUATOR_NONE_DEG) / (EQUATOR_FULL_DEG - EQUATOR_NONE_DEG)).clamp(0.0, 1.0)
}

/// A(|φ|), |φ| en degrés : interpolation linéaire entre les centres des bandes, constante au-delà des centres extrêmes.
pub fn pressure_law(table: &[f64; 18], abs_lat_deg: f64) -> f64 {
    let x = (abs_lat_deg - 2.5) / 5.0;
    if x <= 0.0 {
        return table[0];
    }
    if x >= 17.0 {
        return table[17];
    }
    let k = x.floor() as usize;
    let t = x - k as f64;
    table[k] * (1.0 - t) + table[k + 1] * t
}

/// Le vent stationnaire du globe, sur la grille en latitude et longitude.
pub struct StationaryWind {
    nlon: usize,
    nlat: usize,
    /// Vers l'est, vers le nord, en unités du vent du modèle.
    east: Vec<f64>,
    north: Vec<f64>,
    /// terres* (instrument).
    pub land_star: Vec<f64>,
    /// La pression stationnaire, hPa (instrument).
    pub pressure: Vec<f64>,
    /// Unités du modèle par m/s.
    pub unit: f64,
}

impl StationaryWind {
    /// Le centre de la maille (i, j), en radians : la convention de la grille d'humidité.
    pub fn centre(i: usize, j: usize) -> (f64, f64) {
        let cell = CELL_DEG.to_radians();
        (-FRAC_PI_2 + (j as f64 + 0.5) * cell, -PI + (i as f64 + 0.5) * cell)
    }

    pub fn dims(&self) -> (usize, usize) {
        (self.nlon, self.nlat)
    }

    /// Le vent stationnaire des terres données par `elevation(latitude, longitude)` (radians ; terre au-dessus de 0),
    /// à la configuration `cfg`, en unités du modèle : `unit` unités par m/s.
    pub fn build(elevation: &dyn Fn(f64, f64) -> f64, cfg: &WindConfig, unit: f64) -> Self {
        let (nlon, nlat) = ((360.0 / CELL_DEG).round() as usize, (180.0 / CELL_DEG).round() as usize);
        let mut land = vec![0.0; nlon * nlat];
        for j in 0..nlat {
            for i in 0..nlon {
                let (lat, lon) = Self::centre(i, j);
                land[j * nlon + i] = if elevation(lat, lon) > 0.0 { 1.0 } else { 0.0 };
            }
        }
        // Lissage en longitude (périodique), puis en latitude (rangées hors de la grille ignorées).
        let kl = (cfg.land_smoothing_deg / CELL_DEG).round() as isize;
        let mut lon_s = vec![0.0; nlon * nlat];
        for j in 0..nlat {
            let row = &land[j * nlon..(j + 1) * nlon];
            for i in 0..nlon {
                let mut s = 0.0;
                for d in -kl..=kl {
                    s += row[(i as isize + d).rem_euclid(nlon as isize) as usize];
                }
                lon_s[j * nlon + i] = s / (2 * kl + 1) as f64;
            }
        }
        let kj = (LAT_SMOOTHING_DEG / CELL_DEG).round() as isize;
        let mut land_star = vec![0.0; nlon * nlat];
        for j in 0..nlat {
            let rows: Vec<usize> = (-kj..=kj).map(|d| j as isize + d).filter(|&r| r >= 0 && r < nlat as isize).map(|r| r as usize).collect();
            for i in 0..nlon {
                land_star[j * nlon + i] = rows.iter().map(|&r| lon_s[r * nlon + i]).sum::<f64>() / rows.len() as f64;
            }
            let mean = land_star[j * nlon..(j + 1) * nlon].iter().sum::<f64>() / nlon as f64;
            for v in &mut land_star[j * nlon..(j + 1) * nlon] {
                *v -= mean;
            }
        }
        let pressure: Vec<f64> = (0..nlon * nlat)
            .map(|k| {
                let (lat, _) = Self::centre(0, k / nlon);
                pressure_law(&cfg.pressure_law, lat.abs().to_degrees()) * land_star[k]
            })
            .collect();
        // Le vent, en m/s, puis en unités du modèle.
        let cell = CELL_DEG.to_radians();
        let r = cfg.friction_per_day / 86_400.0;
        let (mut east, mut north) = (vec![0.0; nlon * nlat], vec![0.0; nlon * nlat]);
        for j in 0..nlat {
            let (lat, _) = Self::centre(0, j);
            let (s, c) = lat.sin_cos_p();
            let f = 2.0 * EARTH_OMEGA * s;
            let weight = equator_weight(lat.abs().to_degrees()) * unit;
            let (jm, jp) = (j.saturating_sub(1), (j + 1).min(nlat - 1));
            for i in 0..nlon {
                let (im, ip) = ((i + nlon - 1) % nlon, (i + 1) % nlon);
                // ∇p / ρ, Pa → N/kg (hPa × 100).
                let gx = 100.0 * (pressure[j * nlon + ip] - pressure[j * nlon + im]) / (2.0 * cell * EARTH_RADIUS_M * c) / AIR_DENSITY;
                let gy = 100.0 * (pressure[jp * nlon + i] - pressure[jm * nlon + i]) / ((jp - jm) as f64 * cell * EARTH_RADIUS_M) / AIR_DENSITY;
                let den = r * r + f * f;
                east[j * nlon + i] = -(r * gx + f * gy) / den * weight;
                north[j * nlon + i] = -(r * gy - f * gx) / den * weight;
            }
        }
        Self { nlon, nlat, east, north, land_star, pressure, unit }
    }

    /// Le vent stationnaire au point (latitude, longitude), en radians : (vers l'est, vers le nord), unités du modèle,
    /// interpolation bilinéaire (périodique en longitude, bornée aux dernières rangées vers les pôles).
    pub fn at(&self, lat: f64, lon: f64) -> (f64, f64) {
        let cell = CELL_DEG.to_radians();
        let fj = ((lat + FRAC_PI_2) / cell - 0.5).clamp(0.0, (self.nlat - 1) as f64);
        let fi = (lon + PI) / cell - 0.5;
        let i0f = fi.floor();
        let a = fi - i0f;
        let i0 = i0f.rem_euclid(self.nlon as f64) as usize;
        let i1 = (i0 + 1) % self.nlon;
        let j0 = (fj.floor() as usize).min(self.nlat - 2);
        let b = fj - j0 as f64;
        let mix = |v: &[f64]| {
            let n = self.nlon;
            v[j0 * n + i0] * (1.0 - a) * (1.0 - b) + v[j0 * n + i1] * a * (1.0 - b) + v[(j0 + 1) * n + i0] * (1.0 - a) * b + v[(j0 + 1) * n + i1] * a * b
        };
        (mix(&self.east), mix(&self.north))
    }

    /// Le vent stationnaire de la maille (i, j) : (vers l'est, vers le nord).
    pub fn cell(&self, i: usize, j: usize) -> (f64, f64) {
        (self.east[j * self.nlon + i], self.north[j * self.nlon + i])
    }

    /// La magnitude moyenne, pondérée par la surface, du vent total (le vent zonal `zonal(λ)` = (vers l'est, vers le
    /// pôle) plus le vent stationnaire), sur les mailles de la grille : l'étalon de vitesse de l'équivalence
    /// d'échelle (SEC) quand le vent stationnaire est en service.
    pub fn mean_total_magnitude(&self, zonal: &dyn Fn(f64) -> (f64, f64)) -> f64 {
        let (mut sum, mut weight) = (0.0, 0.0);
        for j in 0..self.nlat {
            let (lat, _) = Self::centre(0, j);
            let w = lat.cos_p();
            let (e0, p0) = zonal(lat.abs() / FRAC_PI_2);
            let n0 = if lat < 0.0 { -p0 } else { p0 };
            for i in 0..self.nlon {
                let (e, n) = self.cell(i, j);
                sum += w * (e0 + e).hypot_p(n0 + n);
                weight += w;
            }
        }
        sum / weight
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> WindConfig {
        WindConfig::default()
    }

    /// Un océan entre deux continents, sur toute la ceinture de 0 à 60° de latitude. À 25-30°, la loi met la haute
    /// pression sur l'océan : le long de la côte ouest du continent de l'est (l'est de l'océan), le vent va vers
    /// l'équateur ; le long de la côte est du continent de l'ouest (l'ouest de l'océan), vers le pôle. Au Nord, à
    /// 55°, la basse pression sur l'océan renverse le sens.
    #[test]
    fn haute_pression_sur_l_ocean_subtropical() {
        // Terres de −180° à −60° et de 60° à 180° ; l'océan de −60° à 60°.
        let land = |_lat: f64, lon: f64| if lon.abs() > 60f64.to_radians() { 1.0 } else { -1.0 };
        let w = StationaryWind::build(&land, &cfg(), 1.0);
        let lat = 27.5f64.to_radians();
        let (_, n_west_coast) = w.at(lat, 50f64.to_radians()); // l'est de l'océan, le long de la côte ouest
        let (_, n_east_coast) = w.at(lat, (-50f64).to_radians()); // l'ouest de l'océan, le long de la côte est
        assert!(n_west_coast < -0.5, "vers l'équateur le long de la côte ouest : {n_west_coast} m/s");
        assert!(n_east_coast > 0.5, "vers le pôle le long de la côte est : {n_east_coast} m/s");
        // Sud : l'équateur est vers le nord.
        let (_, s_west_coast) = w.at(-lat, 50f64.to_radians());
        assert!(s_west_coast > 0.5, "Sud, vers l'équateur le long de la côte ouest : {s_west_coast} m/s");
        let (_, n55) = w.at(57.5f64.to_radians(), 50f64.to_radians());
        assert!(n55 > 0.5, "55° Nord, basse pression sur l'océan : vers le pôle le long de la côte ouest, {n55} m/s");
    }

    /// Sans terres (ou sans mer), aucun vent stationnaire.
    #[test]
    fn rien_sans_contraste() {
        for e in [-1.0, 1.0] {
            let w = StationaryWind::build(&|_, _| e, &cfg(), 1.0);
            let (a, b) = w.at(0.4, 1.0);
            assert_eq!((a, b), (0.0, 0.0));
        }
    }

    /// Un océan entre deux continents : sous 5° de latitude, aucun vent stationnaire ; le poids vaut 1/2 à 10°, 1 à
    /// 15°. Sans l'effacement, le vent y descend la pente de pression (plusieurs m/s à l'équateur).
    #[test]
    fn le_vent_stationnaire_s_efface_a_l_equateur() {
        let land = |_lat: f64, lon: f64| if lon.abs() > 60f64.to_radians() { 1.0 } else { -1.0 };
        let w = StationaryWind::build(&land, &cfg(), 1.0);
        let (nlon, nlat) = w.dims();
        let mut max_low: f64 = 0.0;
        for j in 0..nlat {
            let (lat, _) = StationaryWind::centre(0, j);
            if lat.abs().to_degrees() < EQUATOR_NONE_DEG {
                for i in 0..nlon {
                    let (e, n) = w.cell(i, j);
                    max_low = max_low.max(e.hypot_p(n));
                }
            }
        }
        assert_eq!(max_low, 0.0, "vent stationnaire sous 5° : {max_low} m/s");
        assert_eq!(equator_weight(10.0), 0.5);
        assert_eq!(equator_weight(15.0), 1.0);
        assert_eq!(equator_weight(4.0), 0.0);
    }

    #[test]
    fn loi_interpolee() {
        assert_eq!(pressure_law(&PRESSURE_LAW_L20, 0.0), 1.45);
        assert_eq!(pressure_law(&PRESSURE_LAW_L20, 27.5), -7.27);
        assert!((pressure_law(&PRESSURE_LAW_L20, 25.0) - (-6.24 - 7.27) / 2.0).abs() < 1e-12);
        assert_eq!(pressure_law(&PRESSURE_LAW_L20, 90.0), -0.36);
    }
}
