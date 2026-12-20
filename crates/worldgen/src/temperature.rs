//! Couche 2 du pipeline : la température moyenne annuelle.
//!
//! Trois contributions (BRIEF §2.2) :
//! - la **latitude** : gradient équateur → pôles ;
//! - l'**altitude** : refroidissement adiabatique, ~6,5 °C perdus par km ;
//! - une **perturbation** basse fréquence pour que les isothermes ne soient
//!   pas des droites parfaites.
//!
//! Le monde étant infini, la latitude est **périodique** : y = 0 est un
//! équateur, y = ±période/2 des pôles, puis les bandes climatiques se
//! répètent. Le monde reste ainsi infini dans les deux axes, sans « bord ».

use cairn_core::WorldSeed;
use cairn_core::scale::km_to_tiles;

use crate::fbm::{Fbm, Point};
use crate::latitude::Latitude;
use crate::salt;

pub struct TemperatureConfig {
    /// Température moyenne au niveau de la mer à l'équateur.
    pub equator_temp_c: f64,
    /// Température moyenne au niveau de la mer aux pôles.
    pub pole_temp_c: f64,
    /// Période du cycle équateur → pôle → équateur, en tuiles.
    pub planet_period: f64,
    /// Altitude réelle (en mètres) correspondant à une élévation de 1.0.
    pub max_elevation_m: f64,
    /// Gradient adiabatique : °C perdus par kilomètre d'altitude.
    pub lapse_rate_c_per_km: f64,
    /// Amplitude de la perturbation climatique locale.
    pub noise_amplitude_c: f64,
    pub noise_frequency: f64,
    pub noise_octaves: usize,
    /// La loi zonale au niveau de la mer : `None`, la parabole du plan (`equator_temp_c`, `pole_temp_c`) ; sur le
    /// globe, [`EARTH_SEA_LEVEL_C`] (J2-c1).
    pub zonal_table: Option<&'static [f64; 18]>,
}

/// La température moyenne annuelle de la Terre au niveau de la mer (°C), par bande de 5° de |latitude| (centres
/// 2,5°, 7,5°, …, 87,5°) : NCEP-NCAR R1, air à sigma 0,995, climatologie 1991-2020, ramenée au niveau de la mer à
/// 6,5 °C/km, terre et mer ensemble pondérées par l'aire, bande vraie (rangées de nœuds de 2,5° en trapèze) ; moyenne
/// des deux hémisphères sous 60° ; au-delà, le Nord seul sans le Groenland (les calottes, à 2-3 km sous une
/// inversion, ne se ramènent pas ainsi). `scripts/j2c/terre.py` ; `docs/domaines/monde/chantiers/J2-c1.md`.
pub const EARTH_SEA_LEVEL_C: [f64; 18] = [
    26.53, 26.74, 26.53, 25.80, 24.43, 22.38, 19.71, 16.47, 12.57, 8.48, 5.15, 2.13, -0.36, -4.25, -8.04, -11.01,
    -14.03, -15.56,
];

/// La table zonale lue à `lat_deg` (0 à 90) : interpolée linéairement entre les centres des bandes, constante en
/// deçà du premier et au-delà du dernier.
pub fn zonal_from_table(table: &[f64; 18], lat_deg: f64) -> f64 {
    let pos = ((lat_deg - 2.5) / 5.0).clamp(0.0, 17.0);
    let i = (pos as usize).min(16);
    let t = pos - i as f64;
    table[i] + (table[i + 1] - table[i]) * t
}

impl Default for TemperatureConfig {
    fn default() -> Self {
        Self {
            equator_temp_c: 30.0,
            pole_temp_c: -25.0,
            planet_period: crate::DEFAULT_PLANET_PERIOD,
            max_elevation_m: 4_000.0,
            lapse_rate_c_per_km: 6.5,
            noise_amplitude_c: 3.0,
            // Perturbation régionale ~250 km : brise les isothermes sans
            // gommer les bandes de latitude.
            noise_frequency: 1.0 / km_to_tiles(250.0),
            noise_octaves: 2,
            zonal_table: None,
        }
    }
}

pub struct TemperatureField {
    variation: Fbm,
    latitude: Latitude,
    cfg: TemperatureConfig,
}

impl TemperatureField {
    pub fn new(seed: WorldSeed) -> Self {
        Self::with_config(seed, TemperatureConfig::default())
    }

    pub fn with_config(seed: WorldSeed, cfg: TemperatureConfig) -> Self {
        Self {
            variation: Fbm::new(
                seed.derive(salt::TEMPERATURE),
                cfg.noise_octaves,
                cfg.noise_frequency,
            ),
            latitude: Latitude::new(cfg.planet_period),
            cfg,
        }
    }

    /// La latitude dont dérive cette couche. Exposée pour que la simulation
    /// calcule les **saisons** avec exactement la même géométrie du monde —
    /// une deuxième `Latitude` construite ailleurs pourrait diverger de la
    /// période réelle.
    pub fn latitude(&self) -> Latitude {
        self.latitude
    }

    /// Température moyenne annuelle en °C au point (x, y).
    ///
    /// `elevation` est l'élévation normalisée fournie par
    /// [`AltitudeField::elevation`](crate::AltitudeField::elevation) : la
    /// couche température ne recalcule pas l'altitude, elle la consomme —
    /// c'est le contrat du pipeline.
    pub fn mean_temperature(&self, x: i64, y: i64, elevation: f64) -> f64 {
        self.mean_temperature_at(self.latitude.fraction(y), Point::Plane(x as f64, y as f64), elevation)
    }

    /// Température moyenne annuelle en °C à la fraction de latitude `lambda` (0 à l'équateur, 1 au pôle), le bruit
    /// local lu au point `p` du plan ou de la sphère (J2-a2 : sur le globe, `lambda` = |latitude| / 90°).
    pub fn mean_temperature_at(&self, lambda: f64, p: Point, elevation: f64) -> f64 {
        let cfg = &self.cfg;
        // Sur le globe, la Terre au niveau de la mer (J2-c1). Sur le plan, une
        // parabole en fraction de latitude (tropiques larges, chute rapide vers
        // les pôles ; un cosinus refroidissait trop les latitudes moyennes) ;
        // mesurée contre la Terre, elle est trop chaude de 2 à 5 °C de 40° à
        // 65° et de 3,5 °C à l'équateur (J2-c) ; gardée comme témoin de T0.
        let t_sea = match cfg.zonal_table {
            Some(table) => zonal_from_table(table, 90.0 * lambda),
            None => cfg.equator_temp_c - (cfg.equator_temp_c - cfg.pole_temp_c) * lambda * lambda,
        };
        // L'océan (élévation ≤ 0) reste à la température de surface.
        let alt_km = elevation.max(0.0) * cfg.max_elevation_m / 1000.0;
        let t = t_sea - alt_km * cfg.lapse_rate_c_per_km;
        t + self.variation.at(p) * cfg.noise_amplitude_c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministe() {
        let a = TemperatureField::new(WorldSeed(42));
        let b = TemperatureField::new(WorldSeed(42));
        for &(x, y, e) in &[(0, 0, 0.0), (5_000, -3_000, 0.5), (-40_000, 12_345, 1.0)] {
            assert_eq!(
                a.mean_temperature(x, y, e).to_bits(),
                b.mean_temperature(x, y, e).to_bits()
            );
        }
    }

    #[test]
    fn l_equateur_est_plus_chaud_que_les_poles() {
        let field = TemperatureField::new(WorldSeed(42));
        let pole_y = (TemperatureConfig::default().planet_period / 2.0) as i64;
        let equateur = field.mean_temperature(0, 0, 0.0);
        let pole = field.mean_temperature(0, pole_y, 0.0);
        // Écart théorique de 55 °C, le bruit (±3 °C) ne peut pas l'inverser.
        assert!(
            equateur - pole > 40.0,
            "équateur {equateur:.1} °C, pôle {pole:.1} °C"
        );
    }

    #[test]
    fn l_altitude_refroidit_au_taux_adiabatique() {
        let field = TemperatureField::new(WorldSeed(42));
        let cfg = TemperatureConfig::default();
        // Même (x, y) : la perturbation locale est identique et s'annule
        // dans la différence — il ne reste que l'effet adiabatique pur.
        let delta = field.mean_temperature(100, 200, 0.0) - field.mean_temperature(100, 200, 1.0);
        let attendu = cfg.max_elevation_m / 1000.0 * cfg.lapse_rate_c_per_km;
        assert!((delta - attendu).abs() < 1e-9, "delta {delta} ≠ {attendu}");
    }

    #[test]
    fn l_ocean_ignore_la_profondeur() {
        let field = TemperatureField::new(WorldSeed(42));
        let surface = field.mean_temperature(0, 0, 0.0);
        let abysse = field.mean_temperature(0, 0, -1.0);
        assert_eq!(surface.to_bits(), abysse.to_bits());
    }
}
