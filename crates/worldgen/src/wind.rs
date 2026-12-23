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
    /// La saison des vents (HUM-2b, [`WindField::season_latitude`]) : l'amplitude de la migration des lignes de la
    /// circulation, en degrés, aux lignes de l'équateur, de 30° et de 60° (les pôles ne bougent pas). Mesurée sur la
    /// Terre (NCEP-NCAR R1 et GPCP, `scripts/hum2b/terre.py`) : 7,2-11,7 ; 3,3-4,5 ; 0,5-4,7 ; milieux par défaut.
    pub season_shift_deg: [f64; 3],
    /// Le nombre de moments de l'année dont la grille d'humidité du globe fait la moyenne (quadrature de
    /// Gauss-Tchebychev, [`WindField::season_nodes`]) ; 0 : pas de saison, le vent annuel seul.
    pub season_nodes: usize,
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
            season_shift_deg: [9.5, 3.9, 2.6],
            season_nodes: 3,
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

    /// Les facteurs de saison c dont la moyenne fait l'année (HUM-2b) : c(t) = cos 2πt, la moyenne sur t d'une fonction
    /// de c par la quadrature de Gauss-Tchebychev à n nœuds, c_k = cos((2k − 1)π / 2n), poids égaux (exacte pour un
    /// polynôme de degré 2n − 1 en c). Vide sans saison.
    pub fn season_nodes(&self) -> Vec<f64> {
        let n = self.cfg.season_nodes;
        (1..=n).map(|k| ((2 * k - 1) as f64 * PI / (2 * n) as f64).cos_p()).collect()
    }

    /// La latitude annuelle φ₀ (radians, signée) dont le point de latitude `lat` est l'image au moment de facteur de
    /// saison `c` (HUM-2b) : une ligne de latitude annuelle φ₀ est alors à φ₀ + c × s(|φ₀|), s linéaire par morceaux
    /// entre les lignes du modèle (0°, 30°, 60° : [`WindConfig::season_shift_deg`] ; 90° : 0), c = 1 au plus au nord.
    /// Le vent de ce moment en `lat` est le vent annuel de φ₀. `c` = 0 rend `lat` au bit près.
    pub fn season_latitude(&self, lat: f64, c: f64) -> f64 {
        if c == 0.0 {
            return lat;
        }
        let [se, sr, sp] = self.cfg.season_shift_deg;
        let knots = [-90.0, -60.0, -30.0, 0.0, 30.0, 60.0, 90.0];
        let shift = [0.0, sp, sr, se, sr, sp, 0.0];
        let image = |k: usize| knots[k] + c * shift[k];
        let d = lat.to_degrees();
        let mut k = 0;
        while k < 5 && d > image(k + 1) {
            k += 1;
        }
        let (a, b) = (image(k), image(k + 1));
        (knots[k] + (d - a) * (knots[k + 1] - knots[k]) / (b - a)).to_radians()
    }

    /// Le vent zonal au moment de facteur de saison `c` à la latitude `lat` (radians, signée), en composantes **(vers
    /// l'est, vers le nord)** (HUM-2b) : le vent annuel de la latitude φ₀ = [`WindField::season_latitude`], la
    /// composante méridienne orientée vers le pôle de l'hémisphère de φ₀ (entre l'équateur et la ligne de convergence
    /// d'été, l'air de l'autre hémisphère traverse l'équateur).
    pub fn east_north_season(&self, lat: f64, c: f64) -> (f64, f64) {
        let l0 = self.season_latitude(lat, c);
        let (east, poleward) = self.east_poleward(l0.abs() / FRAC_PI_2);
        (east, if l0 < 0.0 { -poleward } else { poleward })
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

    /// HUM-2b : au plus au nord de l'année (c = 1), chaque ligne de calme s'est déplacée de l'amplitude mesurée de sa
    /// ligne (s_E à l'équateur, s_R à 30°, s_P à 60°, des deux côtés) ; c = 0 rend le vent annuel au bit près.
    #[test]
    fn les_calmes_migrent_de_l_amplitude_de_leur_ligne() {
        let w = field();
        let [se, sr, sp] = w.config().season_shift_deg;
        for (annual, moved) in [(0.0, se), (30.0, 30.0 + sr), (-30.0, -30.0 + sr), (60.0, 60.0 + sp), (-60.0, -60.0 + sp)] {
            let l0 = w.season_latitude(f64::to_radians(moved), 1.0).to_degrees();
            assert!((l0 - annual).abs() < 1e-9, "ligne de {annual}° : image {moved}° renvoie {l0}°");
            let (e, n) = w.east_north_season(f64::to_radians(moved), 1.0);
            assert!(e.hypot_p(n) < 1e-9, "calme de {annual}° déplacé à {moved}° : vent {e}, {n}");
        }
        // Six mois plus tard, le miroir.
        let l0 = w.season_latitude(f64::to_radians(-se), -1.0);
        assert!(l0.abs() < 1e-12, "{l0}");
        for lat in [-1.2, -0.3, 0.0, 0.17, 0.9] {
            assert_eq!(w.season_latitude(lat, 0.0).to_bits(), f64::to_bits(lat));
        }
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
