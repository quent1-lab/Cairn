//! Assemblage du pipeline : chaque couche s'appuie sur les précédentes
//! (BRIEF §2.2). `WorldGen` détient toutes les couches et expose les
//! requêtes point à point.

use cairn_core::WorldSeed;
use cairn_core::Portable;
use cairn_core::globe::Globe;
use std::f64::consts::FRAC_PI_2;

use crate::altitude::{AltitudeConfig, AltitudeField};
use crate::biomes::Biome;
use crate::fbm::Point;
use crate::geology::{Deposit, Geology, GeologyConfig, RockType};
use crate::humidity::{self, HumidityConfig};
use crate::humidity_grid::{HumidityGrid, RainCycle};
use crate::snow::{SnowConfig, SnowSeason, SnowWeather};
use crate::season::SeasonGrid;
use crate::stationary_wind::{StationaryWind, EARTH_MEAN_ZONAL_WIND};
use std::sync::{Arc, OnceLock};
use crate::temperature::{TemperatureConfig, TemperatureField};
use crate::wind::{WindConfig, WindField};

#[derive(Default)]
pub struct WorldGenConfig {
    pub altitude: AltitudeConfig,
    pub temperature: TemperatureConfig,
    pub wind: WindConfig,
    pub humidity: HumidityConfig,
    pub geology: GeologyConfig,
    /// Le manteau neigeux du globe (NEI-b2).
    pub snow: SnowConfig,
}

/// **Les terres d'un monde de développement** (AGR-1c, CADRAGE §31) : un
/// rectangle de tuiles `[x0, x1) × [y0, y1)` hors duquel il n'y a que la
/// mer. La mer est un **bord**, pas un climat : l'humidité lit l'altitude
/// brute et ne la voit pas ; l'intérieur garde son terrain au bit près.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Land {
    pub x0: i64,
    pub y0: i64,
    pub x1: i64,
    pub y1: i64,
}

impl Land {
    pub fn contains(&self, x: i64, y: i64) -> bool {
        (self.x0..self.x1).contains(&x) && (self.y0..self.y1).contains(&y)
    }
}

/// L'élévation de la mer hors des terres : une mer profonde (océan, pas
/// côte : `Biome::classify` met la côte au-dessus de −0,08).
pub const SEA_ELEVATION: f64 = -0.5;

pub struct WorldGen {
    pub altitude: AltitudeField,
    pub temperature: TemperatureField,
    pub wind: WindField,
    pub geology: Geology,
    humidity_cfg: HumidityConfig,
    seed: WorldSeed,
    /// Les terres, s'il y a un bord (monde de développement) ; sans lui, le
    /// plan est infini.
    land: Option<Land>,
    /// Le globe, si le monde en est un (J2-a2) : `(x, y)` est alors une tuile de son atlas.
    globe: Option<Globe>,
    /// Le centre du globe dans l'espace du bruit, tiré de la seed ([`Point::globe_centre`]).
    centre: [f64; 3],
    /// La grille d'humidité du globe (HUM-2a) et le cycle de la pluie de ses moments (PLU-c), calculés à la première
    /// requête si `humidity_cfg.grid`.
    humidity_grid: OnceLock<(HumidityGrid, RainCycle)>,
    /// Le vent stationnaire du globe (VLO), calculé à la première demande.
    stationary_wind: OnceLock<StationaryWind>,
    /// La part de terres du globe pour la saison (J2-c2), calculée à la première demande.
    season_grid: OnceLock<Arc<SeasonGrid>>,
    /// La pluie en mm par jour par unité d'indice (NEI-b2a), calculée à la première demande.
    rain_mm_factor: OnceLock<f64>,
    /// Les réglages du manteau neigeux et sa météo tirée (NEI-b2), tirée à la première demande.
    snow_cfg: SnowConfig,
    snow_weather: OnceLock<SnowWeather>,
    /// Rechargé d'un paquet (PAQ, [`crate::climate_pack`]) : les grilles du climat ne se calculent jamais ; celle qui
    /// manque au paquet fait paniquer sa première lecture.
    climate_frozen: bool,
}

impl WorldGen {
    pub fn new(seed: WorldSeed) -> Self {
        Self::with_config(seed, WorldGenConfig::default())
    }

    pub fn with_config(seed: WorldSeed, cfg: WorldGenConfig) -> Self {
        Self {
            altitude: AltitudeField::with_config(seed, cfg.altitude),
            temperature: TemperatureField::with_config(seed, cfg.temperature),
            wind: WindField::new(cfg.wind),
            geology: Geology::with_config(seed, cfg.geology),
            humidity_cfg: cfg.humidity,
            seed,
            land: None,
            globe: None,
            centre: [0.0; 3],
            humidity_grid: OnceLock::new(),
            stationary_wind: OnceLock::new(),
            season_grid: OnceLock::new(),
            rain_mm_factor: OnceLock::new(),
            snow_cfg: cfg.snow,
            snow_weather: OnceLock::new(),
            climate_frozen: false,
        }
    }

    /// **Un monde sur le globe** (J2-a2, `docs/domaines/monde/chantiers/J2-a2.md`) : les mêmes requêtes en tuiles,
    /// `(x, y)` étant une tuile de l'atlas de `globe` ; chaque tuile s'évalue au point de la sphère de son centre, le
    /// bruit en 3D à la même fréquence en 1/tuiles que le plan, la latitude vraie (`λ` = |latitude| / 90°), le vent et
    /// l'humidité sur la sphère. Hors des six faces, la mer profonde de l'équateur.
    ///
    /// L'échelle des continents y est exprimée en rayons ([`crate::altitude::GLOBE_CONTINENT_WAVELENGTH_RADII`], J2-b1) ;
    /// les autres échelles sont celles du plan.
    pub fn globe(seed: WorldSeed, globe: Globe) -> Self {
        Self::globe_with_config(seed, globe, WorldGenConfig::default())
    }

    /// Le globe avec une configuration donnée (bancs) ; la fréquence des continents est toujours celle du globe
    /// ([`crate::altitude::GLOBE_CONTINENT_WAVELENGTH_RADII`]), quelle que soit celle de `cfg`.
    pub fn globe_with_config(seed: WorldSeed, globe: Globe, mut cfg: WorldGenConfig) -> Self {
        cfg.altitude.continent_frequency = 1.0 / (crate::altitude::GLOBE_CONTINENT_WAVELENGTH_RADII * globe.radius);
        cfg.altitude.relief_amplitudes.get_or_insert(&crate::altitude::GLOBE_RELIEF_AMPLITUDES);
        cfg.altitude.relief_zones.get_or_insert(crate::altitude::GLOBE_RELIEF_ZONES);
        cfg.altitude.vertical.get_or_insert(crate::altitude::GLOBE_VERTICAL);
        cfg.temperature.zonal_table.get_or_insert(&crate::temperature::EARTH_SEA_LEVEL_C);
        let base = Self::with_config(seed, cfg);
        Self {
            globe: Some(globe),
            centre: Point::globe_centre(seed.derive(crate::salt::GLOBE_CENTRE)),
            altitude: base.altitude.with_zones(seed, globe.radius),
            ..base
        }
    }

    /// **Le paquet du climat** de ce globe (PAQ, [`crate::climate_pack`]) : les grilles de la pluie (toujours) et de la
    /// saison (si `season`), calculées ici si ce n'est déjà fait (≈ 30 s), avec l'en-tête et les points témoins. `None`
    /// sur le plan. Seul le réglage par défaut du globe se recharge ([`WorldGen::globe_from_pack`]).
    pub fn climate_pack(&self, season: bool) -> Option<Vec<u8>> {
        use crate::climate_pack::{CLIMATE_VERSION, FORMAT, HAS_RAIN, HAS_SEASON, MAGIC, Writer};
        let g = self.globe?;
        let (grid, cycle) = self.humidity_cycle_globe(&g);
        let mut w = Writer::default();
        w.0.extend_from_slice(MAGIC);
        w.u32(FORMAT);
        w.u32(CLIMATE_VERSION);
        w.u64(self.seed.0);
        w.f64(g.radius);
        w.u64(g.n as u64);
        w.u8(HAS_RAIN | if season { HAS_SEASON } else { 0 });
        let witnesses = self.climate_witnesses(&g);
        w.len(witnesses.len());
        for (x, y, e, t) in witnesses {
            w.u64(x as u64);
            w.u64(y as u64);
            w.f64(e);
            w.f64(t);
        }
        grid.write(&mut w);
        cycle.write(&mut w);
        if season {
            self.season_grid_cell(&g).write(&mut w);
        }
        Some(w.0)
    }

    /// **Le globe rechargé d'un paquet de climat** (PAQ) : [`WorldGen::globe`] avec les grilles du paquet, qui ne se
    /// recalculent jamais. Refusé si le paquet est abîmé, d'une autre version, d'une autre seed ou d'un autre globe, ou
    /// si un point témoin (élévation, température moyenne) ne redonne pas ses bits. Une grille absente du paquet (la
    /// saison) fait paniquer sa première lecture.
    pub fn globe_from_pack(seed: WorldSeed, globe: Globe, bytes: &[u8]) -> Result<Self, crate::climate_pack::PackError> {
        use crate::climate_pack::{CLIMATE_VERSION, FORMAT, HAS_RAIN, HAS_SEASON, PackError, Reader};
        let mut r = Reader::new(bytes);
        r.magic()?;
        match r.u32()? {
            FORMAT => {}
            v => return Err(PackError::Format(v)),
        }
        match r.u32()? {
            CLIMATE_VERSION => {}
            v => return Err(PackError::ClimateVersion(v)),
        }
        match r.u64()? {
            s if s == seed.0 => {}
            s => return Err(PackError::Seed(s)),
        }
        if r.f64()?.to_bits() != globe.radius.to_bits() || r.u64()? != globe.n as u64 {
            return Err(PackError::Globe);
        }
        let has = r.u8()?;
        if has & HAS_RAIN == 0 {
            return Err(PackError::MissingRain);
        }
        let mut wg = Self::globe(seed, globe);
        wg.climate_frozen = true;
        let n = r.len()?;
        for _ in 0..n {
            let (x, y) = (r.u64()? as i64, r.u64()? as i64);
            let (e, t) = (r.f64()?, r.f64()?);
            let e_now = wg.elevation(x, y);
            if e_now.to_bits() != e.to_bits() || wg.mean_temperature(x, y, e_now).to_bits() != t.to_bits() {
                return Err(PackError::Witness { x, y });
            }
        }
        let grid = crate::humidity_grid::HumidityGrid::read(&mut r)?;
        let cycle = RainCycle::read(&mut r)?;
        let _ = wg.humidity_grid.set((grid, cycle));
        if has & HAS_SEASON != 0 {
            let _ = wg.season_grid.set(Arc::new(SeasonGrid::read(&mut r)?));
        }
        r.done()?;
        Ok(wg)
    }

    /// Les tuiles témoins d'un paquet : 16 points répartis sur les six faces, avec leur élévation et leur température
    /// moyenne.
    fn climate_witnesses(&self, g: &Globe) -> Vec<(i64, i64, f64, f64)> {
        let n = g.n as f64;
        (0..16)
            .map(|k| {
                let (u, v) = ((0.13 + 0.29 * k as f64) % 1.0, (0.71 + 0.37 * k as f64) % 1.0);
                let p = g.atlas(k % 6, u * n, v * n);
                let (x, y) = (p.0.floor() as i64, p.1.floor() as i64);
                let e = self.elevation(x, y);
                (x, y, e, self.mean_temperature(x, y, e))
            })
            .collect()
    }

    /// Le globe, si le monde en est un.
    pub fn globe_geometry(&self) -> Option<Globe> {
        self.globe
    }

    /// Sur le globe, le point de la sphère de la tuile et sa fraction de latitude ; `None` hors des faces. Ne pas
    /// appeler sur le plan.
    fn on_globe(&self, globe: &Globe, x: i64, y: i64) -> Option<(Point, f64)> {
        let p = Point::on_globe(globe, self.centre, x, y)?;
        let (lat, _) = globe.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
        Some((p, lat.abs() / FRAC_PI_2))
    }

    /// Sur le globe, les morceaux de l'altitude de la tuile (instrument de REL-a2, [`AltitudeField::parts_at`]) ;
    /// `None` sur le plan ou hors des faces.
    pub fn relief_parts(&self, x: i64, y: i64) -> Option<(f64, f64, Vec<f64>)> {
        let g = self.globe?;
        let (p, _) = self.on_globe(&g, x, y)?;
        Some(self.altitude.parts_at(p))
    }

    /// Sur le globe, le plateau de la tuile (instrument de REL-c, [`AltitudeField::plateau_parts`]).
    pub fn plateau_parts(&self, x: i64, y: i64) -> Option<(f64, f64, f64)> {
        let g = self.globe?;
        let (p, _) = self.on_globe(&g, x, y)?;
        self.altitude.plateau_parts(p)
    }

    /// Sur le globe, les termes de l'altitude des terres de la tuile (instrument de PLT,
    /// [`AltitudeField::vertical_terms`]).
    pub fn vertical_terms(&self, x: i64, y: i64) -> Option<([f64; 4], f64)> {
        let g = self.globe?;
        let (p, _) = self.on_globe(&g, x, y)?;
        self.altitude.vertical_terms(p)
    }

    /// La seed du monde. Les consommateurs (chunks, simulation) en dérivent
    /// leurs propres flux aléatoires via `WorldSeed::derive`.
    pub fn seed(&self) -> WorldSeed {
        self.seed
    }

    /// Pose les terres (AGR-1c) : hors d'elles, la mer.
    pub fn set_land(&mut self, land: Land) {
        self.land = Some(land);
    }

    /// Les terres, s'il y a un bord.
    pub fn land(&self) -> Option<Land> {
        self.land
    }

    /// Élévation normalisée : [-1, 0) océan, (0, 1] terres. Hors des terres
    /// d'un monde de développement, la mer ([`SEA_ELEVATION`]).
    pub fn elevation(&self, x: i64, y: i64) -> f64 {
        if let Some(land) = self.land
            && !land.contains(x, y)
        {
            return SEA_ELEVATION;
        }
        if let Some(g) = &self.globe {
            return match Point::on_globe(g, self.centre, x, y) {
                Some(p) => self.altitude.elevation_at(p),
                None => SEA_ELEVATION,
            };
        }
        self.altitude.elevation(x, y)
    }

    /// Température moyenne annuelle en °C. `elevation` est fournie par
    /// l'appelant pour ne pas la recalculer.
    pub fn mean_temperature(&self, x: i64, y: i64, elevation: f64) -> f64 {
        if let Some(g) = &self.globe {
            let (p, lambda) = self.on_globe(g, x, y).unwrap_or((Point::Sphere([0.0; 3]), 0.0));
            return self.temperature.mean_temperature_at(lambda, p, elevation);
        }
        self.temperature.mean_temperature(x, y, elevation)
    }

    /// Humidité de l'air en (x, y), dans [0, 1]. Coûteux (remontée au
    /// vent) : voir [`crate::humidity`].
    pub fn humidity(&self, x: i64, y: i64) -> f64 {
        if let Some(g) = &self.globe {
            if self.on_globe(g, x, y).is_none() {
                return 1.0; // la mer
            }
            if self.humidity_cfg.grid {
                let (lat, lon) = g.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
                return self.humidity_grid_globe(g).at(lat, lon);
            }
            return humidity::humidity_globe(&self.altitude, &self.wind, &self.humidity_cfg, g, self.centre, x, y);
        }
        humidity::humidity(&self.altitude, &self.wind, &self.humidity_cfg, x, y)
    }

    /// **La pluie** en (x, y), à l'échelle de l'humidité (SUB-1, `docs/domaines/monde/chantiers/SUB.md`) : ce que lisent
    /// les biomes. Sur le globe à grille, l'indice de pluie de la grille (h × l'indice du pas : égal à h sur terre plate,
    /// au-dessus sur une pente au vent) ; ailleurs (le plan, témoin de T0 jusqu'à J2-d ; la remontée du globe),
    /// l'humidité.
    pub fn precipitation(&self, x: i64, y: i64) -> f64 {
        if let Some(g) = &self.globe {
            if self.humidity_cfg.grid && self.on_globe(g, x, y).is_some() {
                let (lat, lon) = g.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
                return self.humidity_grid_globe(g).precipitation_at(lat, lon);
            }
        }
        self.humidity(x, y)
    }

    /// La grille d'humidité du globe (HUM-2a), calculée à la première demande.
    pub fn humidity_grid_globe(&self, g: &Globe) -> &HumidityGrid {
        &self.humidity_cycle_globe(g).0
    }

    /// La grille d'humidité du globe et le cycle de la pluie (PLU-c), calculés ensemble à la première demande.
    fn humidity_cycle_globe(&self, g: &Globe) -> &(HumidityGrid, RainCycle) {
        self.humidity_grid.get_or_init(|| {
            assert!(!self.climate_frozen, "globe rechargé d'un paquet de climat sans la grille de la pluie : elle ne se recalcule pas");
            let stationary = self.wind.config().stationary.then(|| self.stationary_wind_globe(g));
            HumidityGrid::build_with_cycle(&self.altitude, &self.wind, stationary, &self.globe_humidity_cfg(g), g, self.centre)
        })
    }

    /// Le cycle de la pluie du globe (PLU-c) : voir [`RainCycle`].
    pub fn rain_cycle_globe(&self, g: &Globe) -> &RainCycle {
        &self.humidity_cycle_globe(g).1
    }

    /// **La pluie de la saison** en (x, y) sur le globe (PLU-c, `docs/domaines/monde/chantiers/PLU.md`) : l'indice de
    /// pluie au facteur de saison `c` = cos 2πt (c = 1 quand les ceintures du vent sont au plus au nord), à l'échelle de
    /// [`WorldGen::precipitation`], dont il est la moyenne sur l'année ([`RainCycle`]). `None` sur le plan, hors des
    /// faces et sans la grille (sa pluie n'a pas de saison).
    pub fn seasonal_precipitation(&self, x: i64, y: i64, c: f64) -> Option<f64> {
        let g = self.globe.as_ref()?;
        if !self.humidity_cfg.grid {
            return None;
        }
        self.on_globe(g, x, y)?;
        let (lat, lon) = g.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
        Some(self.rain_cycle_globe(g).at(lat, lon, c))
    }

    /// **La pluie de l'année en mm par jour** en (x, y) sur le globe (NEI-b2a, `docs/domaines/monde/chantiers/NEI.md`) :
    /// l'indice de pluie ([`WorldGen::precipitation`]) × l'eau de l'air de la mer de la Terre à cette latitude
    /// ([`humidity::sea_precipitable_water_mm`]) × la part qu'en fait tomber un pas, rapportée à sa durée
    /// ([`humidity::rain_mm_per_day_per_index`]). `None` sur le plan, hors des faces et sans la grille. Lue par rien
    /// avant J2-d, sinon par la saison de neige.
    pub fn precipitation_mm(&self, x: i64, y: i64) -> Option<f64> {
        let g = self.globe.as_ref()?;
        if !self.humidity_cfg.grid {
            return None;
        }
        self.on_globe(g, x, y)?;
        let (lat, _) = g.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
        let k = *self.rain_mm_factor.get_or_init(|| humidity::rain_mm_per_day_per_index(&self.globe_humidity_cfg(g)));
        Some(self.precipitation(x, y) * humidity::sea_precipitable_water_mm(lat.to_degrees()) * k)
    }

    /// **La saison de neige** de la tuile (x, y) sur le globe (NEI-b2, `docs/domaines/monde/chantiers/NEI.md`) : le
    /// manteau par degré-jour sur la météo tirée du monde ([`crate::snow`]), nourri par l'air moyen de la tuile à son
    /// altitude, la demi-amplitude de sa saison ([`WorldGen::seasonal_cycle`]) et sa pluie en mm
    /// ([`WorldGen::precipitation_mm`]). `None` sur le plan, hors des faces, sans la grille et en mer. ≈ 0,5 ms par appel
    /// (mesuré sur la VM, NEI-b2) ; lue par rien avant J2-d.
    pub fn snow_season(&self, x: i64, y: i64) -> Option<SnowSeason> {
        let e = self.elevation(x, y);
        if e <= 0.0 {
            return None;
        }
        let (a1, _) = self.seasonal_cycle(x, y)?;
        let rain = self.precipitation_mm(x, y)?;
        let weather = self.snow_weather.get_or_init(|| SnowWeather::new(self.seed, self.snow_cfg));
        Some(weather.season(self.mean_temperature(x, y, e), a1, rain))
    }

    /// Les grilles d'humidité de chaque moment de l'année (PLU, instrument), avec leur facteur de saison c : celles dont
    /// [`WorldGen::humidity_grid_globe`] est la moyenne. Recalculées à chaque appel.
    pub fn humidity_season_grids_globe(&self, g: &Globe) -> Vec<(f64, HumidityGrid)> {
        let stationary = self.wind.config().stationary.then(|| self.stationary_wind_globe(g));
        HumidityGrid::build_seasons(&self.altitude, &self.wind, stationary, &self.globe_humidity_cfg(g), g, self.centre)
    }

    /// L'altitude du globe `g` au point (latitude, longitude), en radians (instrument ; la grille d'humidité et le vent
    /// stationnaire la lisent ainsi).
    pub fn globe_elevation_at(&self, g: &Globe, lat: f64, lon: f64) -> f64 {
        let ((sa, ca), (so, co)) = (lat.sin_cos_p(), lon.sin_cos_p());
        humidity::elevation_globe(&self.altitude, g, self.centre, g.from_sphere([ca * co, ca * so, sa]))
    }

    /// Le vent stationnaire du globe `g` (VLO), calculé à la première demande à la configuration du vent, qu'il soit en
    /// service ou non (`WindConfig::stationary`).
    pub fn stationary_wind_globe(&self, g: &Globe) -> &StationaryWind {
        self.stationary_wind.get_or_init(|| {
            let elevation = |lat: f64, lon: f64| self.globe_elevation_at(g, lat, lon);
            StationaryWind::build(&elevation, self.wind.config(), self.wind.mean_magnitude() / EARTH_MEAN_ZONAL_WIND)
        })
    }

    /// La grille de la continentalité du globe `g` (J2-c2 : la part de terres en amont du vent), calculée à la première
    /// demande.
    pub fn season_grid_globe(&self, g: &Globe) -> &SeasonGrid {
        self.season_grid_cell(g)
    }

    /// La grille de la continentalité du globe `g`, partagée : la simulation la garde dans son climat (J2-c3).
    pub fn season_grid_shared(&self, g: &Globe) -> Arc<SeasonGrid> {
        Arc::clone(self.season_grid_cell(g))
    }

    fn season_grid_cell(&self, g: &Globe) -> &Arc<SeasonGrid> {
        self.season_grid.get_or_init(|| {
            assert!(!self.climate_frozen, "globe rechargé d'un paquet de climat sans la grille de la saison : elle ne se recalcule pas");
            // Le vent annuel du modèle : zonal, plus le vent stationnaire s'il est en service (VLO) ; sans la migration
            // des saisons (HUM-2b). Sa direction seule compte.
            let stationary = self.wind.config().stationary.then(|| self.stationary_wind_globe(g));
            let wind = |lat: f64, lon: f64| {
                let (e, p) = self.wind.east_poleward(lat.abs() / FRAC_PI_2);
                let n = if lat < 0.0 { -p } else { p };
                let (se, sn) = stationary.map_or((0.0, 0.0), |s| s.at(lat, lon));
                (e + se, n + sn)
            };
            Arc::new(SeasonGrid::build(&|lat: f64, lon: f64| self.globe_elevation_at(g, lat, lon), &wind))
        })
    }

    /// **La saison** de la tuile (x, y) sur le globe (J2-c2, `docs/domaines/monde/chantiers/J2-c2.md`) : la
    /// demi-amplitude du cycle annuel de la température (°C) et le retard de son maximum sur le solstice d'été local
    /// (jours), selon la latitude et la part de terres en amont du vent ([`crate::season`]). `None` sur le plan (sa saison
    /// reste celle de la simulation, ± 18 °C × la fraction de latitude, témoin de T0 jusqu'à J2-d) et hors des faces.
    pub fn seasonal_cycle(&self, x: i64, y: i64) -> Option<(f64, f64)> {
        let g = self.globe.as_ref()?;
        self.on_globe(g, x, y)?;
        let (lat, lon) = g.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
        Some(self.season_grid_globe(g).cycle_at(lat, lon))
    }

    /// La configuration de l'humidité sur le globe `g` : la pluie de base ramenée à la taille de la planète par
    /// l'équivalence d'échelle ([`humidity::globe_config`], SEC).
    pub fn globe_humidity_cfg(&self, g: &Globe) -> HumidityConfig {
        // L'étalon de vitesse : la magnitude moyenne du vent qui porte l'air, le vent stationnaire compris (VLO).
        let mean_wind = if self.wind.config().stationary && self.wind.config().stationary_in_scale {
            self.stationary_wind_globe(g).mean_total_magnitude(&|l| self.wind.east_poleward(l))
        } else {
            self.wind.mean_magnitude()
        };
        humidity::globe_config(&self.humidity_cfg, g, mean_wind)
    }

    /// Instrument (HUM-2a) : l'humidité de la tuile `(x, y)` du globe par `n` trajets au hasard du schéma de la grille
    /// ([`crate::humidity_grid::random_walks`]), le second compteur de la grille.
    pub fn humidity_walks(&self, x: i64, y: i64, n: usize) -> f64 {
        let g = self.globe.expect("un globe");
        let (lat, lon) = g.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
        crate::humidity_grid::random_walks(&self.altitude, &self.wind, &self.globe_humidity_cfg(&g), &g, self.centre, lat, lon, n)
    }

    /// Biome en (x, y) — évalue tout le pipeline. Si l'appelant a déjà
    /// élévation, température et pluie ([`WorldGen::precipitation`]), utiliser [`Biome::classify`] sur
    /// [`WorldGen::biome_elevation`].
    pub fn biome(&self, x: i64, y: i64) -> Biome {
        let e = self.elevation(x, y);
        let t = self.mean_temperature(x, y, e);
        Biome::classify(self.biome_elevation(e), t, self.precipitation(x, y))
    }

    /// L'élévation que lit [`Biome::classify`] (REL-c) : sur le globe, la mer est ramenée × k = R / R_Terre ; sa
    /// profondeur se reporte à la Terre (÷ k) pour départager côte et océan (seuil de − 0,08, soit 320 m sur la
    /// Terre). Les terres et le plan sont inchangés.
    pub fn biome_elevation(&self, e: f64) -> f64 {
        match self.altitude.vertical_ratio() {
            Some(k) if e < 0.0 => (e / k).max(-1.0),
            _ => e,
        }
    }

    /// Type de roche en (x, y).
    pub fn rock_type(&self, x: i64, y: i64) -> RockType {
        if let Some(g) = &self.globe {
            return self.geology.rock_type_at(Point::on_globe(g, self.centre, x, y).unwrap_or(Point::Sphere([0.0; 3])));
        }
        self.geology.rock_type(x, y)
    }

    /// Gisement en (x, y). `elevation` est fournie par l'appelant.
    pub fn deposit(&self, x: i64, y: i64, elevation: f64) -> Deposit {
        if let Some(g) = &self.globe {
            return self.geology.deposit_at(Point::on_globe(g, self.centre, x, y).unwrap_or(Point::Sphere([0.0; 3])), elevation);
        }
        self.geology.deposit(x, y, elevation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les sommets du globe ne sont plus écrêtés à 4 000 m (décision de l'utilisateur, 2026-12-22) : sur la seed 42, la
    /// plus montagneuse des quatre, des points de la grille passent 1 et aucun ne vaut 1 pile (le plateau de l'écrêtage
    /// en mettait 0,27 % des terres).
    #[test]
    fn les_sommets_du_globe_passent_4000_m() {
        let g = Globe::CAIRN;
        let w = WorldGen::globe(WorldSeed(42), g);
        let (m, mut above, mut flat, mut land) = (200, 0, 0, 0);
        for f in 0..6 {
            for j in 0..m {
                for i in 0..m {
                    let e = w.elevation(f * g.pitch() + i * (g.n / m) + g.n / (2 * m), j * (g.n / m) + g.n / (2 * m));
                    land += usize::from(e > 0.0);
                    above += usize::from(e > 1.0);
                    flat += usize::from(e == 1.0);
                }
            }
        }
        assert!(land > 10_000, "{land} points de terre : le test ne dit rien");
        assert!(above > 0 && flat == 0, "{above} points au-dessus de 4 000 m, {flat} pile à 4 000 m");
    }

    /// La limite douce des sommets : l'identité sous 4 000 m, sans cassure de pente, croissante, jamais au-dessus du
    /// plus haut sommet de la Terre.
    #[test]
    fn la_limite_des_sommets_est_douce_et_bornee() {
        use crate::altitude::{EARTH_SUMMIT, summit_limit};
        assert_eq!(summit_limit(0.7).to_bits(), 0.7f64.to_bits());
        let slope = (summit_limit(1.0 + 1e-6) - 1.0) / 1e-6;
        assert!((slope - 1.0).abs() < 1e-3, "pente {slope} au départ");
        let mut prev = 1.0;
        for k in 1..=400 {
            let v = summit_limit(1.0 + k as f64 * 0.05);
            assert!(v > prev && v < EARTH_SUMMIT, "{v} pour {}", 1.0 + k as f64 * 0.05);
            prev = v;
        }
        assert!(EARTH_SUMMIT - summit_limit(8.0) < 0.01, "la limite n'est pas approchée");
    }

    /// AGR-1c : hors des terres, la mer ; dedans, le terrain au bit près du
    /// plan infini, humidité comprise (la mer est un bord, pas un climat).
    #[test]
    fn hors_des_terres_la_mer_dedans_le_meme_terrain() {
        let plain = WorldGen::new(WorldSeed(42));
        let mut island = WorldGen::new(WorldSeed(42));
        let land = Land { x0: 750_000, y0: 1_050_000, x1: 760_000, y1: 1_060_000 };
        island.set_land(land);
        let mut dry_outside = 0;
        for k in 0..40i64 {
            // Un point dedans, un point dehors à 500 tuiles du bord.
            let (xi, yi) = (land.x0 + k * 250, land.y0 + (k * 97) % 10_000);
            assert_eq!(island.elevation(xi, yi).to_bits(), plain.elevation(xi, yi).to_bits());
            assert_eq!(island.biome(xi, yi), plain.biome(xi, yi));
            assert_eq!(island.humidity(xi, yi).to_bits(), plain.humidity(xi, yi).to_bits());
            let (xo, yo) = (land.x1 + 500, land.y0 + k * 250);
            if island.elevation(xo, yo) > 0.0 || island.biome(xo, yo) != Biome::Ocean {
                dry_outside += 1;
            }
        }
        assert_eq!(dry_outside, 0, "{dry_outside} points hors des terres ne sont pas la mer");
    }

    /// NEI-b2 : le plan n'a ni pluie en mm ni saison de neige (sa saison reste celle de la simulation, témoin de T0
    /// jusqu'à J2-d) ; rien de ce qu'il rend ne change.
    #[test]
    fn le_plan_n_a_pas_de_saison_de_neige() {
        let w = WorldGen::new(WorldSeed(42));
        for k in 0..20i64 {
            let (x, y) = (750_000 + k * 3_001, 1_050_000 + k * 1_777);
            assert_eq!(w.precipitation_mm(x, y), None);
            assert_eq!(w.snow_season(x, y), None);
        }
    }

    #[test]
    fn humidite_deterministe_et_bornee() {
        let a = WorldGen::new(WorldSeed(42));
        let b = WorldGen::new(WorldSeed(42));
        for i in 0..50i64 {
            let (x, y) = (i * 331, i * 173 - 4000);
            let h = a.humidity(x, y);
            assert!((0.0..=1.0).contains(&h));
            assert_eq!(h.to_bits(), b.humidity(x, y).to_bits());
        }
    }

    #[test]
    fn l_ocean_est_plus_humide_que_l_interieur_des_terres() {
        let world = WorldGen::new(WorldSeed(42));
        let (mut ocean, mut inland) = (Vec::new(), Vec::new());
        // Balayage à l'échelle continentale : le pas de ~40 km sur 60×60
        // points couvre ~2400 km, assez pour que l'intérieur profond dépasse
        // la portée d'advection (~160 km) et soit réellement sec.
        let step = cairn_core::scale::km_to_tiles(40.0) as i64;
        let half = 30 * step;
        for i in 0..60i64 {
            for j in 0..60i64 {
                let (x, y) = (i * step - half, j * step - half);
                let e = world.elevation(x, y);
                let h = world.humidity(x, y);
                if e <= 0.0 {
                    ocean.push(h);
                } else if e > 0.15 {
                    inland.push(h);
                }
            }
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let (m_ocean, m_inland) = (mean(&ocean), mean(&inland));
        assert!(
            m_ocean > m_inland + 0.1,
            "océan {m_ocean:.2}, terres hautes {m_inland:.2}"
        );
    }

    /// REL-a (`docs/domaines/monde/chantiers/REL.md`) : sur la Terre, le relief garde du détail sous le kilomètre ;
    /// la rugosité à 928 m vaut le tiers de celle à 10 km (γ 77 contre 236 m, Copernicus GLO-90, 150 tuiles). Un
    /// relief de gain 0,5 (H = 1) n'en garde que le dixième. Le test vise ce rapport, mesuré sur les terres du globe.
    #[test]
    fn le_relief_du_globe_garde_du_detail_sous_le_kilometre() {
        let g = Globe::CAIRN;
        let w = WorldGen::globe(WorldSeed(42), g);
        // γ(L) : racine de la moyenne des carrés des écarts d'altitude entre deux points de terre distants de L.
        let gamma = |lag_m: f64| {
            let d = (lag_m / 2.0).round() as i64;
            let (mut s, mut n) = (0.0, 0u32);
            let pas = 2_011; // ≈ 4 km, premier, pour ne pas retomber sur les mêmes phases du bruit
            for f in 0..6 {
                let mut v = pas / 2;
                while v + d < g.n {
                    let mut u = pas / 2;
                    while u + d < g.n {
                        let x = f * g.pitch() + u;
                        let (a, b, c) = (w.elevation(x, v), w.elevation(x + d, v), w.elevation(x, v + d));
                        if a > 0.0 && b > 0.0 && c > 0.0 {
                            s += (b - a).powi_p(2) + (c - a).powi_p(2);
                            n += 2;
                        }
                        u += pas * 3;
                    }
                    v += pas * 3;
                }
            }
            assert!(n > 2_000, "trop peu de paires de terre : {n}");
            (s / n as f64).sqrt()
        };
        let rapport = gamma(928.0) / gamma(10_297.0);
        assert!(rapport > 0.2, "rapport des rugosités à 928 m et 10,3 km : {rapport:.3} (Terre 0,33)");
    }

    /// J2-c1 (`docs/domaines/monde/chantiers/J2-c1.md`) : la température moyenne du globe au niveau de la mer suit la
    /// Terre (NCEP R1 1991-2020, moyenne zonale terre et mer, `scripts/j2c/terre.py`) à 1 °C près
    /// par bande de 5° ; l'ancienne loi (30 − 55 λ²) avait + 3,5 °C à l'équateur et + 4 à + 5 °C de 40° à 65°. Le
    /// bruit local (± 3 °C à 250 km) est de moyenne nulle sur une bande.
    #[test]
    fn la_temperature_du_globe_suit_celle_de_la_terre() {
        let g = Globe::CAIRN;
        let w = WorldGen::globe(WorldSeed(42), g);
        // (centre de la bande en degrés, T0 de la Terre en °C)
        let terre = [(2.5, 26.53), (22.5, 24.43), (42.5, 12.57), (52.5, 5.15), (62.5, -0.36), (77.5, -11.01)];
        let mut somme = [(0.0f64, 0.0f64); 18];
        let pas = 2_011i64;
        for f in 0..6 {
            let mut v = pas / 2;
            while v < g.n {
                let mut u = pas / 2;
                while u < g.n {
                    let (x, y) = (f * g.pitch() + u, v);
                    let (lat, _) = g.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
                    let b = ((lat.abs().to_degrees() / 5.0) as usize).min(17);
                    let a = g.tile_area((x, y));
                    somme[b].0 += a * w.mean_temperature(x, y, 0.0);
                    somme[b].1 += a;
                    u += pas;
                }
                v += pas;
            }
        }
        for (centre, t) in terre {
            let (s, a) = somme[(centre / 5.0) as usize];
            let m = s / a;
            assert!((m - t).abs() < 1.0, "bande de {centre}° : {m:.2} °C au niveau de la mer, Terre {t} °C");
        }
    }

    /// REL-c (`docs/domaines/monde/chantiers/REL-c.md`) : la mer du globe, ramenée × R / R_Terre, a moins de 190 m de
    /// fond ; lue telle quelle, toute la mer passait sous le seuil de la côte (320 m). Le test vise la part d'océan
    /// dans la mer : sur la Terre ramenée, la côte (plateau continental) est l'exception.
    #[test]
    fn la_mer_du_globe_garde_ses_oceans() {
        let g = Globe::CAIRN;
        let w = WorldGen::globe(WorldSeed(42), g);
        let pas = 4_021i64;
        let (mut mer, mut ocean) = (0u32, 0u32);
        for f in 0..6 {
            let mut v = pas / 2;
            while v < g.n {
                let mut u = pas / 2;
                while u < g.n {
                    let (x, y) = (f * g.pitch() + u, v);
                    let e = w.elevation(x, y);
                    if e <= 0.0 {
                        mer += 1;
                        if Biome::classify(w.biome_elevation(e), 0.0, 0.0) == Biome::Ocean {
                            ocean += 1;
                        }
                    }
                    u += pas;
                }
                v += pas;
            }
        }
        assert!(mer > 500, "trop peu de points de mer : {mer}");
        let part = ocean as f64 / mer as f64;
        assert!(part > 0.5, "part d'océan dans la mer du globe : {part:.2}");
    }

    /// REL-c, étape 1b (`docs/domaines/monde/chantiers/REL-c.md`) : les terres gardent des hauteurs de la Terre
    /// (altitude médiane des terres intérieures 455 m, cellules de 1°, ETOPO) bien que la marche continent-mer soit
    /// ramenée ; sans les plateaux, la médiane tombait à 37-146 m. Le test vise la médiane des terres : 200 à 700 m.
    #[test]
    fn les_terres_du_globe_ont_des_hauteurs_de_la_terre() {
        let g = Globe::CAIRN;
        let w = WorldGen::globe(WorldSeed(42), g);
        let pas = 2_011i64;
        let mut alt = Vec::new();
        for f in 0..6 {
            let mut v = pas / 2;
            while v < g.n {
                let mut u = pas / 2;
                while u < g.n {
                    let e = w.elevation(f * g.pitch() + u, v);
                    if e > 0.0 {
                        alt.push(e * 4_000.0);
                    }
                    u += pas;
                }
                v += pas;
            }
        }
        assert!(alt.len() > 1_000, "trop peu de points de terre : {}", alt.len());
        alt.sort_by(|a, b| a.total_cmp(b));
        let mediane = alt[alt.len() / 2];
        assert!((200.0..700.0).contains(&mediane), "altitude médiane des terres : {mediane:.0} m (Terre 455 m)");
    }

    /// La pente médiane à 900 m des plaines (points sous 300 m) du globe d'une seed, sur une grille de points espacés
    /// de ≈ 4 km (différences d'un côté sur les deux axes de la face).
    fn pente_mediane_des_plaines(seed: u64) -> f64 {
        let g = Globe::CAIRN;
        let w = WorldGen::globe(WorldSeed(seed), g);
        let d = 450i64; // 900 m
        let pas = 2_011i64;
        let mut pentes = Vec::new();
        for f in 0..6 {
            let mut v = pas / 2;
            while v + d < g.n {
                let mut u = pas / 2;
                while u + d < g.n {
                    let x = f * g.pitch() + u;
                    let a = w.elevation(x, v);
                    if a > 0.0 && a * 4_000.0 < 300.0 {
                        let (b, c) = (w.elevation(x + d, v), w.elevation(x, v + d));
                        let grad = ((b - a).powi_p(2) + (c - a).powi_p(2)).sqrt() * 4_000.0 / 900.0;
                        pentes.push(grad.atan2_p(1.0).to_degrees());
                    }
                    u += pas;
                }
                v += pas;
            }
        }
        assert!(pentes.len() > 1_000, "trop peu de points de plaine : {}", pentes.len());
        pentes.sort_by(|a, b| a.total_cmp(b));
        pentes[pentes.len() / 2]
    }

    /// REL-c (`docs/domaines/monde/chantiers/REL-c.md`) : sur la Terre, les plaines (points sous 300 m) ont une pente
    /// médiane de 0,58° à une base de 900 m (Copernicus GLO-90, `scripts/rel/terre.py`) ; avant REL-c, la marche
    /// continent-mer de 4 000 m portée sur 350 km leur en donnait 1,21-1,30°. Le test vise cette pente : médiane sous 1°.
    /// Faux par construction depuis l'étape 1b (décision de l'utilisateur, 2026-12-18 : les hauteurs priment) : une
    /// hauteur réelle sur une longueur ramenée raidit les pentes ; PLT en a retiré la moitié (plaines 1,02-1,07°) ; le
    /// reste tient à la rampe depuis la côte et, à l'intérieur, au relief fin superposé aux plateaux (`REL-c2`,
    /// `docs/domaines/monde/chantiers/PLT.md`). Gardé comme mesure de l'écart.
    #[test]
    #[ignore = "faux par construction depuis REL-c 1b (décision de l'utilisateur : les hauteurs priment ; PLT : 1,02-1,07°)"]
    fn les_plaines_du_globe_ont_la_pente_de_la_terre() {
        let mediane = pente_mediane_des_plaines(42);
        assert!(mediane < 1.0, "pente médiane des plaines à 900 m : {mediane:.2}° (Terre 0,58°)");
    }

    /// PLT (`docs/domaines/monde/chantiers/PLT.md`) : les plateaux et les zones de rugosité n'ont pas d'octaves sous
    /// 15-24 km (choix de Claude entre deux bouts mesurés), échelles où le relief fin, ajusté sur la Terre, porte déjà
    /// sa pente ; avec elles, les plaines du globe montaient à 1,50-1,61° à 900 m (Terre 0,58°), sans elles 1,02-1,07°,
    /// à hauteurs égales. Le test vise cette pente : médiane sous 1,2° (il garde le retour aux octaves fines, il ne
    /// départage pas 4 et 5 octaves).
    #[test]
    fn les_plaines_du_globe_n_ont_pas_la_pente_des_octaves_fines() {
        let mediane = pente_mediane_des_plaines(42);
        assert!(mediane < 1.2, "pente médiane des plaines à 900 m : {mediane:.2}° (PLT 1,02-1,07°, Terre 0,58°)");
    }

    /// REL-b (`docs/domaines/monde/chantiers/REL.md`) : sur la Terre, la rugosité varie d'un lieu à l'autre d'un
    /// facteur 24 à 28 entre le dixième le plus lisse et le dixième le plus rugueux (γ entre cellules de 1°, Copernicus
    /// et ETOPO) ; des plaines presque lisses et des montagnes. Au rayon de Cairn, la cellule de 1° devient une fenêtre
    /// de ≈ 5 km. Le test vise ce rapport : γ à 928 m dans des fenêtres de 5 km des terres du globe, p90 / p10.
    /// Faux de REL-c 1b à PLT (les octaves fines des plateaux et des zones donnaient une pente de fond aux fenêtres
    /// lisses : p90 / p10 = 9,3) ; 13,3 depuis PLT (`docs/domaines/monde/chantiers/PLT.md`).
    #[test]
    fn la_rugosite_du_globe_varie_comme_sur_la_terre() {
        let g = Globe::CAIRN;
        let w = WorldGen::globe(WorldSeed(42), g);
        let (cote, pas, lag) = (2_500i64, 250i64, 464i64); // 5 km, 500 m, 928 m
        let mut gammas = Vec::new();
        let saut = g.n / 18; // ≈ 27 km entre fenêtres
        for f in 0..6 {
            for wj in 0..17 {
                for wi in 0..17 {
                    let (u0, v0) = (saut / 2 + wi * saut, saut / 2 + wj * saut);
                    let (mut s, mut n) = (0.0, 0u32);
                    for j in 0..cote / pas {
                        for i in 0..cote / pas {
                            let x = f * g.pitch() + u0 + i * pas;
                            let (a, b) = (w.elevation(x, v0 + j * pas), w.elevation(x + lag, v0 + j * pas));
                            if a > 0.0 && b > 0.0 {
                                s += (b - a).powi_p(2);
                                n += 1;
                            }
                        }
                    }
                    if n >= 80 {
                        gammas.push((s / n as f64).sqrt());
                    }
                }
            }
        }
        assert!(gammas.len() > 200, "trop peu de fenêtres de terre : {}", gammas.len());
        gammas.sort_by(|a, b| a.total_cmp(b));
        let q = |p: f64| gammas[((gammas.len() - 1) as f64 * p) as usize];
        let rapport = q(0.9) / q(0.1);
        assert!(rapport > 10.0, "rugosité p90 / p10 entre fenêtres de 5 km : {rapport:.1} (Terre 24-28)");
    }
}
