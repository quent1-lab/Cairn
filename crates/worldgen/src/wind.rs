//! Couche 3 du pipeline : le vent dominant.
//!
//! Circulation planétaire simplifiée, fonction de la seule latitude λ
//! (0 = équateur, 1 = pôle). L'enveloppe unique `-sin(3πλ)` reproduit les
//! trois régimes terrestres et leurs zones de calme :
//!
//! - λ ≈ 1/6 : **alizés** — vers l'ouest, convergeant vers l'équateur ;
//! - λ ≈ 1/2 : **vents d'ouest** — vers l'est, divergeant vers le pôle ;
//! - λ ≈ 5/6 : **vents polaires** — vers l'ouest, vers l'équateur ;
//! - λ = 0, 1/3, 2/3, 1 : **calmes** (pot au noir, latitudes des chevaux).
//!
//! Les calmes ne sont pas décoratifs : là où l'air ne circule pas,
//! l'humidité océanique n'est pas advectée vers les terres — les ceintures
//! désertiques subtropicales en découleront toutes seules.

use cairn_core::Portable;

use std::f64::consts::{FRAC_PI_2, PI};

use cairn_core::globe::{Globe, Pos};

use crate::latitude::Latitude;

pub struct WindConfig {
    /// Période de latitude. Doit coïncider avec
    /// `TemperatureConfig::planet_period` — les deux valent
    /// [`crate::DEFAULT_PLANET_PERIOD`] par défaut.
    pub planet_period: f64,
    /// Amplitude de la composante est-ouest (magnitude max ≈ 1).
    pub zonal_strength: f64,
    /// Amplitude de la composante nord-sud.
    pub meridional_strength: f64,
    /// Le vent stationnaire du globe (VLO, [`crate::stationary_wind`]) : la part du vent qui varie avec la longitude,
    /// tirée des terres et des mers ; en service sur le globe, lu par la grille d'humidité. Sans effet sur le plan.
    pub stationary: bool,
    /// Son lissage des terres en longitude, ±degrés (mesuré sur la Terre de 10 à 20°).
    pub land_smoothing_deg: f64,
    /// Son frottement linéaire, par jour (fourchette 1/2 à 2).
    pub friction_per_day: f64,
    /// Sa loi A(|φ|), hPa par unité de part de terres, par bande de 5° (celle du lissage choisi).
    pub pressure_law: [f64; 18],
    /// Réglage d'instrument (VLO) : l'étalon de vitesse de SEC compte le vent stationnaire (vrai par défaut) ; faux,
    /// il garde la moyenne du seul vent zonal (pour séparer les deux effets dans les mesures).
    pub stationary_in_scale: bool,
}

impl Default for WindConfig {
    fn default() -> Self {
        Self {
            planet_period: crate::DEFAULT_PLANET_PERIOD,
            zonal_strength: 1.0,
            meridional_strength: 0.5,
            stationary: true,
            land_smoothing_deg: 20.0,
            friction_per_day: 1.0,
            pressure_law: crate::stationary_wind::PRESSURE_LAW_L20,
            stationary_in_scale: true,
        }
    }
}

pub struct WindField {
    latitude: Latitude,
    cfg: WindConfig,
}

impl WindField {
    pub fn new(cfg: WindConfig) -> Self {
        Self {
            latitude: Latitude::new(cfg.planet_period),
            cfg,
        }
    }

    /// La configuration.
    pub fn config(&self) -> &WindConfig {
        &self.cfg
    }

    /// Vent dominant (vx, vy) en tuiles par pas d'advection, magnitude ≲ 1.
    ///
    /// `x` est ignoré pour l'instant : la circulation est purement zonale.
    /// Il fait partie de la signature parce que les raffinements prévus
    /// (déviation par le relief, moussons) dépendront de la position.
    pub fn wind(&self, x: i64, y: i64) -> (f64, f64) {
        let _ = x;
        let lambda = self.latitude.fraction(y);
        let envelope = -(3.0 * PI * lambda).sin_p();
        // Même enveloppe pour les deux composantes : dans chaque régime,
        // flux zonal et flux méridien s'inversent ensemble.
        let vx = envelope * self.cfg.zonal_strength;
        let vy = envelope * self.cfg.meridional_strength * self.latitude.pole_direction(y);
        (vx, vy)
    }

    /// Vent dominant à la fraction de latitude `lambda`, en composantes **(vers l'est, vers le pôle de
    /// l'hémisphère)** : les mêmes formules que [`WindField::wind`], dans le repère géographique (J2-a2).
    pub fn east_poleward(&self, lambda: f64) -> (f64, f64) {
        let envelope = -(3.0 * PI * lambda).sin_p();
        (envelope * self.cfg.zonal_strength, envelope * self.cfg.meridional_strength)
    }

    /// La magnitude du vent moyennée sur la sphère, pondérée par la surface (cos de la latitude) : 0,715 au réglage
    /// par défaut. L'étalon de vitesse de l'équivalence d'échelle du globe ([`crate::humidity::globe_config`], SEC).
    /// Intégrale par la règle du point milieu sur 9 000 bandes de latitude (déterministe).
    pub fn mean_magnitude(&self) -> f64 {
        const N: usize = 9000;
        let (mut sum, mut weight) = (0.0, 0.0);
        for k in 0..N {
            let lambda = (k as f64 + 0.5) / N as f64;
            let w = (lambda * FRAC_PI_2).cos_p();
            let (e, p) = self.east_poleward(lambda);
            sum += w * e.hypot_p(p);
            weight += w;
        }
        sum / weight
    }

    /// Vent dominant au point `pos` du globe, dans le **repère de la grille** en ce point (celui de
    /// [`Globe::delta`] et [`Globe::advance`]) : la composante zonale suit l'est local, la méridienne le pôle de
    /// l'hémisphère (J2-a2, pré-mortem point 2 : un vent laissé dans le repère de la grille tournerait d'une face à
    /// l'autre). `λ` = |latitude| / 90°.
    pub fn wind_globe(&self, globe: &Globe, pos: Pos) -> (f64, f64) {
        let (lat, _) = globe.lat_lon(pos);
        let (east, poleward) = self.east_poleward(lat.abs() / FRAC_PI_2);
        // Le nord local dans le repère de la grille ; l'est en est la rotation d'un quart de tour (même orientation
        // sur les six faces : sur une face équatoriale, nord (0, −1), est (1, 0)).
        let (nx, ny) = globe.north(pos);
        let (ex, ey) = (-ny, nx);
        let s = if lat < 0.0 { -1.0 } else { 1.0 };
        (east * ex + poleward * s * nx, east * ey + poleward * s * ny)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field() -> WindField {
        WindField::new(WindConfig::default())
    }

    /// y correspondant à une fraction de latitude donnée (pôle vers +y).
    fn y_at(lambda: f64) -> i64 {
        (lambda * WindConfig::default().planet_period / 2.0) as i64
    }

    #[test]
    fn alizes_vers_l_ouest_et_l_equateur() {
        let (vx, vy) = field().wind(0, y_at(1.0 / 6.0));
        assert!(vx < -0.9, "vx = {vx}");
        assert!(vy < 0.0, "vy = {vy}"); // l'équateur est vers -y ici
        // Hémisphère miroir : la composante méridienne s'inverse.
        let (vx_s, vy_s) = field().wind(0, -y_at(1.0 / 6.0));
        assert!(vx_s < -0.9);
        assert!(vy_s > 0.0);
    }

    #[test]
    fn vents_d_ouest_vers_l_est_et_le_pole() {
        let (vx, vy) = field().wind(0, y_at(0.5));
        assert!(vx > 0.9, "vx = {vx}");
        assert!(vy > 0.0, "vy = {vy}");
    }

    #[test]
    fn calmes_a_l_equateur_et_aux_latitudes_des_chevaux() {
        for lambda in [0.0, 1.0 / 3.0, 2.0 / 3.0] {
            let (vx, vy) = field().wind(0, y_at(lambda));
            let magnitude = (vx * vx + vy * vy).sqrt();
            assert!(magnitude < 0.05, "λ = {lambda} : magnitude {magnitude}");
        }
    }
}
