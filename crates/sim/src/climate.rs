//! La température **instantanée** : la moyenne annuelle du worldgen, modulée
//! par la saison et l'heure (BRIEF §2.5). C'est la couche temporelle du
//! climat — pure fonction de (tuile, tick), déterministe.
//!
//! - **Le lieu** ([`Local`], J2-c3) : la latitude en degrés et la saison de la
//!   tuile, tirées de la géométrie du monde. Sur le plan, la latitude signée ℓ
//!   du worldgen (onde triangulaire en y) : 90 ℓ degrés, une demi-amplitude de
//!   ℓ × 18 °C, sans retard. Sur le globe, la latitude vraie du centre de la
//!   tuile et la saison de la Terre selon la part de terres en amont du vent
//!   (`cairn_worldgen::season`, J2-c2 : demi-amplitude A1 et retard du maximum).
//! - **Saison** : décalage `-A · cos(2π·(phase − retard))`, A signée par
//!   l'hémisphère. À phase 0 (solstice d'hiver « nord »), le nord est en hiver
//!   pendant que le sud est en été — hémisphères opposés, continuité assurée
//!   aux pôles comme aux équateurs.
//! - **Jour/nuit** : sinusoïde de pic à 15 h, creux à 3 h, dont l'amplitude
//!   croît quand l'air est sec — la vapeur d'eau amortit le refroidissement
//!   nocturne, d'où les nuits glaciales du désert.
//!
//! La pression climatique est le principal moteur exogène du jeu : c'est
//! cette température-là (pas la moyenne annuelle) que la physiologie subit
//! et qui gèle la croissance végétale l'hiver.

use cairn_core::Portable;

use std::sync::Arc;

use cairn_core::globe::Globe;
use cairn_core::{DAYS_PER_YEAR, SimTime, TICKS_PER_DAY, WorldSeed};
use cairn_worldgen::WorldGen;
use cairn_worldgen::latitude::Latitude;
use cairn_worldgen::season::SeasonGrid;

use crate::tile::Tile;

/// Amplitude saisonnière au pôle **du plan** (± °C autour de la moyenne
/// annuelle). L'amplitude y croît linéairement avec |latitude| : nulle à
/// l'équateur (pas de saisons), maximale au pôle. Le globe lit la saison de la
/// Terre (`cairn_worldgen::season`).
pub const SEASONAL_AMPLITUDE_C: f64 = 18.0;

/// L'année tropique de la Terre, en jours : le retard de la saison, mesuré en
/// jours de la Terre (J2-c2), se convertit en part d'année, qui ne dépend pas
/// de la longueur de l'année du jeu.
pub const TROPICAL_YEAR_DAYS: f64 = 365.2422;

/// Amplitude jour/nuit en air saturé (± °C)…
pub const DIURNAL_HUMID_C: f64 = 2.0;
/// …et supplément en air parfaitement sec (les déserts oscillent à ±10 °C).
pub const DIURNAL_DRY_BONUS_C: f64 = 8.0;

/// Seuil de croissance végétale : en dessous de la température **du jour**
/// (sans cycle diurne), la biomasse ne pousse pas — l'hiver suspend la
/// repousse, et c'est lui qui rend l'automne nourricier et février cruel.
pub const GROWTH_THRESHOLD_C: f64 = 5.0;

/// La pousse du jour selon sa température (POU-1, forme de ModVege, Jouven et
/// al. 2006 ; `docs/domaines/flore/chantiers/POU.md`) : nulle sous le seuil
/// ([`GROWTH_THRESHOLD_C`], gardé à 5 °C ; ModVege : 4), croissante jusqu'à
/// 10 °C, pleine jusqu'à 20 °C, décroissante jusqu'à s'annuler à 40 °C
/// (ModVege : 35 à 40).
pub const GROWTH_FULL_C: f64 = 10.0;
pub const GROWTH_PLATEAU_END_C: f64 = 20.0;
pub const GROWTH_MAX_C: f64 = 40.0;

/// Écart-type de l'anomalie **du jour** au cœur de l'hiver, en part de la
/// demi-amplitude saisonnière locale (ANO) : 0,43 à 0,52 sur cinq stations au
/// jour (Angleterre centrale 1901-2000 ; Varsovie, Helsinki, Rheinfelden,
/// Moscou 1960-2020 ; `docs/domaines/monde/SOURCES.md`). Milieu.
pub const ANOMALY_WINTER_PER_AMPLITUDE: f64 = 0.475;
/// …et au cœur de l'été : 0,24 à 0,36 sur les mêmes stations. Milieu.
pub const ANOMALY_SUMMER_PER_AMPLITUDE: f64 = 0.30;
/// Échelle de l'anomalie sur le monde. **0 sur `main` depuis le 2026-11-16**
/// (décision de l'utilisateur) : avec l'anomalie réelle, le froid humain du
/// modèle (sans vêtement) tue la scène froide en un an ; ANO est garée jusqu'au
/// chantier du froid humain (`docs/domaines/monde/chantiers/ANO.md` §15-16).
/// 0 reproduit le monde sans anomalie au bit près ; les tests l'allument par
/// [`Climate::with_anomaly_scale`].
pub const ANOMALY_SCALE: f64 = 0.0;

/// Le climat d'un lieu (J2-c3) : ce que la simulation lit de la géométrie du
/// monde pour une tuile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Local {
    /// Latitude en degrés : 0 sur un équateur, ±90 sur un pôle.
    pub lat_deg: f64,
    /// Demi-amplitude de la saison (°C), du signe de l'hémisphère : positive
    /// au nord, où la phase 0 est l'hiver.
    pub signed_amplitude_c: f64,
    /// Retard du maximum de la température sur le solstice d'été local, en
    /// part d'année (0 sur le plan).
    pub lag: f64,
    /// La saison est-elle assez ample pour qu'on la nomme ([`Climate::season`]) ?
    pub seasonal: bool,
}

impl Local {
    /// Phase de l'année du lieu : 0 au cœur de son hiver, 0,5 au cœur de son
    /// été (le retard compris), dans [0, 1).
    fn season_phase(&self, time: SimTime) -> f64 {
        // Les hémisphères sont en opposition : le demi-tour d'année au sud.
        let mut p = time.year_phase() - self.lag + if self.signed_amplitude_c < 0.0 { 0.5 } else { 0.0 };
        p -= p.floor();
        p
    }
}

/// La géométrie dont le climat tire ses lieux.
#[derive(Clone)]
enum Geometry {
    /// Le plan : la latitude signée du worldgen, fonction de y seul.
    Plane(Latitude),
    /// Le globe : sa géométrie et la grille de sa saison (J2-c2).
    Globe(Globe, Arc<SeasonGrid>),
}

#[derive(Clone)]
pub struct Climate {
    geometry: Geometry,
    seed: WorldSeed,
    anomaly_scale: f64,
}

/// Feature `geo-compte` (J2-d) : les appels de [`Climate::local`], cumulés ; sur
/// le globe, chacun calcule la latitude et le cycle de saison de sa tuile.
#[cfg(feature = "geo-compte")]
static LOCAL_CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Les appels de [`Climate::local`] depuis le début du processus (feature `geo-compte`).
#[cfg(feature = "geo-compte")]
pub fn local_calls() -> u64 {
    LOCAL_CALLS.load(std::sync::atomic::Ordering::Relaxed)
}

impl Climate {
    /// Construit le climat depuis **le worldgen** — la même géométrie que la
    /// couche de température moyenne, pas une copie locale qui pourrait
    /// diverger. Sur le globe, calcule sa grille de saison à la première
    /// demande (quelques secondes).
    pub fn new(worldgen: &WorldGen) -> Self {
        let geometry = match worldgen.globe_geometry() {
            Some(g) => Geometry::Globe(g, worldgen.season_grid_shared(&g)),
            None => Geometry::Plane(worldgen.temperature.latitude()),
        };
        Self { geometry, seed: worldgen.seed(), anomaly_scale: ANOMALY_SCALE }
    }

    /// Le même climat avec une autre échelle d'anomalie (tests, instruments).
    pub fn with_anomaly_scale(mut self, scale: f64) -> Self {
        self.anomaly_scale = scale;
        self
    }

    /// Le climat du lieu de la tuile (x, y). Sur le plan, x ne compte pas. Sur
    /// le globe, le centre de la tuile ; hors des faces, la latitude que donne
    /// l'atlas (la simulation n'y va pas).
    pub fn local(&self, x: i64, y: i64) -> Local {
        #[cfg(feature = "geo-compte")]
        LOCAL_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        match &self.geometry {
            Geometry::Plane(latitude) => {
                let l = latitude.signed_fraction(y);
                Local {
                    lat_deg: 90.0 * l,
                    signed_amplitude_c: l * SEASONAL_AMPLITUDE_C,
                    lag: 0.0,
                    // Écrit en latitude, comme avant J2-c3, pour garder les bits.
                    seasonal: l.abs() >= SEASONLESS_LATITUDE,
                }
            }
            Geometry::Globe(globe, grid) => {
                let (lat, lon) = globe.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
                let (a1, lag_days) = grid.cycle_at(lat, lon);
                Local {
                    lat_deg: lat.to_degrees(),
                    signed_amplitude_c: if lat < 0.0 { -a1 } else { a1 },
                    lag: lag_days / TROPICAL_YEAR_DAYS,
                    // La saison se nomme selon la latitude, comme sur le plan (13,5°) : une
                    // île maritime à 50° a ± 2 °C d'amplitude, mais des jours de 8 à 16 h.
                    seasonal: lat.abs() >= SEASONLESS_LATITUDE * std::f64::consts::FRAC_PI_2,
                }
            }
        }
    }

    /// Écart-type (°C) de l'anomalie du jour en (x, y), à la phase de l'année
    /// de `time` : proportionnel à la demi-amplitude saisonnière locale (nul à
    /// l'équateur), plus fort l'hiver que l'été.
    pub fn anomaly_sigma(&self, x: i64, y: i64, time: SimTime) -> f64 {
        Self::anomaly_sigma_at(self.anomaly_scale, &self.local(x, y), time)
    }

    fn anomaly_sigma_at(scale: f64, local: &Local, time: SimTime) -> f64 {
        let s = local.signed_amplitude_c;
        // +1 au cœur de l'hiver local, −1 au cœur de l'été.
        let winterness = s.signum() * (std::f64::consts::TAU * (time.year_phase() - local.lag)).cos_p();
        let mid = 0.5 * (ANOMALY_WINTER_PER_AMPLITUDE + ANOMALY_SUMMER_PER_AMPLITUDE);
        let half = 0.5 * (ANOMALY_WINTER_PER_AMPLITUDE - ANOMALY_SUMMER_PER_AMPLITUDE);
        scale * s.abs() * (mid + half * winterness)
    }

    /// L'anomalie du jour (°C) en (x, y) : l'écart à la saison moyenne
    /// (`crate::anomaly`). `day` compte les jours depuis l'origine ; la phase
    /// de l'année en est tirée.
    pub fn anomaly(&self, x: i64, y: i64, day: i64) -> f64 {
        self.anomaly_at(&self.local(x, y), x, y, day)
    }

    fn anomaly_at(&self, local: &Local, x: i64, y: i64, day: i64) -> f64 {
        let time = SimTime {
            tick: day.rem_euclid(DAYS_PER_YEAR as i64) as u64 * TICKS_PER_DAY + TICKS_PER_DAY / 2,
        };
        Self::anomaly_sigma_at(self.anomaly_scale, local, time) * self.anomaly_unit(x, y, day)
    }

    /// L'anomalie centrée réduite du jour à la tuile (x, y), avant l'écart-type
    /// local (`crate::anomaly`).
    /// Sur le globe, le champ se lit au point de la sphère du centre de la tuile
    /// (ANO-g) ; sur le plan, aux coordonnées de la tuile.
    pub fn anomaly_unit(&self, x: i64, y: i64, day: i64) -> f64 {
        match &self.geometry {
            Geometry::Plane(_) => crate::anomaly::unit(self.seed, x as f64, y as f64, day),
            Geometry::Globe(globe, _) => {
                crate::anomaly::unit_on_sphere(self.seed, globe.to_sphere((x as f64 + 0.5, y as f64 + 0.5)), day)
            }
        }
    }

    /// Décalage saisonnier en °C en (x, y) à l'instant donné.
    pub fn seasonal_offset(&self, x: i64, y: i64, time: SimTime) -> f64 {
        Self::seasonal_offset_at(&self.local(x, y), time)
    }

    /// Décalage saisonnier en °C d'un lieu déjà lu.
    pub fn seasonal_offset_at(local: &Local, time: SimTime) -> f64 {
        -local.signed_amplitude_c * (std::f64::consts::TAU * (time.year_phase() - local.lag)).cos_p()
    }

    /// Température moyenne **du jour** en (x, y) : moyenne de la tuile,
    /// saison, et l'anomalie du jour (ANO) ; cycle diurne exclu. C'est elle
    /// que consulte l'écologie.
    pub fn daily_mean(&self, tile: &Tile, x: i64, y: i64, time: SimTime) -> f64 {
        let day = (time.tick / TICKS_PER_DAY) as i64;
        let local = self.local(x, y);
        tile.temperature as f64 + Self::seasonal_offset_at(&local, time) + self.anomaly_at(&local, x, y, day)
    }

    /// Température de l'air ressentie sur la tuile à cette heure précise.
    /// C'est elle que subit la physiologie.
    pub fn instant(&self, tile: &Tile, x: i64, y: i64, time: SimTime) -> f64 {
        let dryness = 1.0 - tile.humidity as f64 / 255.0;
        let amplitude = DIURNAL_HUMID_C + DIURNAL_DRY_BONUS_C * dryness;
        let hour = time.hour_of_day() as f64;
        let diurnal = amplitude * (std::f64::consts::TAU * (hour - 15.0) / 24.0).cos_p();
        self.daily_mean(tile, x, y, time) + diurnal
    }

    /// Latitude en degrés de la tuile (x, y) : 0 sur un équateur, ±90 sur un
    /// pôle (sur le plan, la même géométrie triangulaire que les saisons).
    pub fn latitude_deg(&self, x: i64, y: i64) -> f64 {
        self.local(x, y).lat_deg
    }

    /// Hauteur du soleil (degrés) au milieu de l'heure en cours, en (x, y).
    pub fn sun_elevation_deg(&self, x: i64, y: i64, time: SimTime) -> f64 {
        sun_elevation_deg(self.latitude_deg(x, y), time)
    }

    /// La lumière du jour, 0 (nuit noire) à 1 (plein jour), en (x, y) : voir
    /// [`daylight`]. Sans la lune, qui viendra plus tard.
    pub fn light(&self, x: i64, y: i64, time: SimTime) -> f32 {
        daylight(self.sun_elevation_deg(x, y, time))
    }

    /// Heures de jour qui restent en (x, y) depuis l'heure en cours : tant que
    /// la lumière suffit à voir à moitié (MAR-4 : une sortie rentre avant la
    /// nuit). 24 si le soleil ne se couche pas.
    pub fn daylight_left_hours(&self, x: i64, y: i64, time: SimTime) -> f32 {
        let lat = self.latitude_deg(x, y);
        (0..24u64)
            .position(|h| daylight(sun_elevation_deg(lat, SimTime { tick: time.tick + h })) < 0.5)
            .map_or(24.0, |h| h as f32)
    }

    /// Le poids de pousse du jour `day` pour une maille de température moyenne
    /// `mean_temp` centrée en (x, y) (POU-1) : la lumière reçue
    /// ([`insolation`]) multipliée par la réponse à la température du jour,
    /// anomalie comprise ([`growth_response`]). La production d'un jour est la
    /// NPP annuelle × ce poids / [`Self::expected_annual_growth_weight`].
    pub fn growth_weight(&self, mean_temp: f64, x: i64, y: i64, day: i64) -> f64 {
        let local = self.local(x, y);
        let t = mean_temp + Self::seasonal_offset_at(&local, mid_day(day)) + self.anomaly_at(&local, x, y, day);
        insolation(local.lat_deg, mid_day(day)) * growth_response(t)
    }

    /// La température du jour `day` (sans cycle diurne) pour une maille de
    /// température moyenne `mean_temp` centrée en (x, y) : la saison et
    /// l'anomalie du jour. Celle que lit la pousse ([`Self::growth_weight`]) et
    /// la perte du fourrage sur pied (HER).
    pub fn day_temperature(&self, mean_temp: f64, x: i64, y: i64, day: i64) -> f64 {
        let local = self.local(x, y);
        mean_temp + Self::seasonal_offset_at(&local, mid_day(day)) + self.anomaly_at(&local, x, y, day)
    }

    /// Le poids de pousse du jour `day` en (x, y) quand sa température `t` est
    /// déjà connue ([`Self::day_temperature`]).
    pub fn growth_weight_at(&self, t: f64, x: i64, y: i64, day: i64) -> f64 {
        insolation(self.latitude_deg(x, y), mid_day(day)) * growth_response(t)
    }

    /// La somme des poids de pousse **attendue** sur une année (sous la loi de
    /// l'anomalie du jour) : la NPP mesurée est une moyenne sur des années
    /// réelles, la répartir ainsi la garde en moyenne. Sans anomalie (σ = 0),
    /// c'est la somme de l'année moyenne.
    pub fn expected_annual_growth_weight(&self, mean_temp: f64, x: i64, y: i64) -> f64 {
        let local = self.local(x, y);
        (0..DAYS_PER_YEAR as i64)
            .map(|d| {
                let time = mid_day(d);
                let m = mean_temp + Self::seasonal_offset_at(&local, time);
                insolation(local.lat_deg, time)
                    * expected_growth_response(m, Self::anomaly_sigma_at(self.anomaly_scale, &local, time))
            })
            .sum()
    }

    /// La végétation pousse-t-elle ce jour-là sur cette tuile ?
    pub fn grows(&self, tile: &Tile, x: i64, y: i64, time: SimTime) -> bool {
        self.daily_mean(tile, x, y, time) > GROWTH_THRESHOLD_C
    }

    /// La saison **locale** en (x, y). `None` là où l'amplitude saisonnière est
    /// trop faible pour qu'une saison veuille dire quoi que ce soit (près de
    /// l'équateur) — un an y est plat, et la Chronique s'abstient alors d'en
    /// parler plutôt que d'inventer un hiver tropical. Les quarts sont centrés
    /// sur le cœur de l'hiver et de l'été du lieu, retard compris.
    ///
    /// Purement descriptif : rien dans la simulation ne lit une `Season`
    /// (la physiologie et l'écologie lisent la **température**, pas une
    /// étiquette) — même discipline que `tech::Age`.
    pub fn season(&self, x: i64, y: i64, time: SimTime) -> Option<Season> {
        let local = self.local(x, y);
        if !local.seasonal {
            return None;
        }
        Some(match local.season_phase(time) {
            p if p < 0.125 || p >= 0.875 => Season::Winter,
            p if p < 0.375 => Season::Spring,
            p if p < 0.625 => Season::Summer,
            _ => Season::Autumn,
        })
    }
}

/// Inclinaison de l'axe du monde : la déclinaison du soleil oscille entre
/// ±23,44° sur l'année (celle de la Terre).
pub const AXIAL_TILT_DEG: f64 = 23.44;
/// Fin du crépuscule civil : soleil à 6° sous l'horizon. Au-delà, il fait nuit
/// pour l'œil (convention astronomique).
pub const CIVIL_TWILIGHT_DEG: f64 = -6.0;

/// Déclinaison du soleil (degrés) : −23,44° au solstice d'hiver « nord »
/// (phase 0, comme les saisons), +23,44° six mois plus tard.
pub fn declination_deg(time: SimTime) -> f64 {
    -AXIAL_TILT_DEG * (std::f64::consts::TAU * time.year_phase()).cos_p()
}

/// Midi du jour `day` (jours depuis l'origine, négatifs permis) : seule sa
/// phase dans l'année compte.
fn mid_day(day: i64) -> SimTime {
    SimTime { tick: day.rem_euclid(DAYS_PER_YEAR as i64) as u64 * TICKS_PER_DAY + TICKS_PER_DAY / 2 }
}

/// L'ensoleillement du jour hors atmosphère à la latitude `lat_deg`, en
/// unités relatives (1 ≈ l'équateur à l'équinoxe, π fois moins que la
/// formule complète) : ω₀ sin φ sin δ + cos φ cos δ sin ω₀, ω₀ l'angle horaire
/// du coucher (FAO-56, éq. 21). Nul dans la nuit polaire. De l'astronomie : la
/// pousse d'hiver est limitée par la lumière autant que par le froid (POU-1).
pub fn insolation(lat_deg: f64, time: SimTime) -> f64 {
    let (phi, delta) = (lat_deg.to_radians(), declination_deg(time).to_radians());
    let ws = (-phi.tan_p() * delta.tan_p()).clamp(-1.0, 1.0).acos_p();
    (ws * phi.sin_p() * delta.sin_p() + phi.cos_p() * delta.cos_p() * ws.sin_p()).max(0.0)
}

/// La réponse de la pousse à la température du jour, 0 à 1 (forme trapèze :
/// voir [`GROWTH_FULL_C`]).
pub fn growth_response(t: f64) -> f64 {
    let up = (t - GROWTH_THRESHOLD_C) / (GROWTH_FULL_C - GROWTH_THRESHOLD_C);
    let down = (GROWTH_MAX_C - t) / (GROWTH_MAX_C - GROWTH_PLATEAU_END_C);
    up.min(1.0).min(down).max(0.0)
}

/// L'espérance de [`growth_response`] quand la température suit une loi
/// normale de moyenne `m` et d'écart-type `sigma` : le trapèze est une somme
/// de rampes, et E[(X − a)⁺] = σ φ(z) + (m − a) Φ(z), z = (m − a) / σ.
pub fn expected_growth_response(m: f64, sigma: f64) -> f64 {
    if sigma <= 0.0 {
        return growth_response(m);
    }
    let ramp = |a: f64| {
        let z = (m - a) / sigma;
        sigma * (-0.5 * z * z).exp_p() / (std::f64::consts::TAU).sqrt() + (m - a) * normal_cdf(z)
    };
    (ramp(GROWTH_THRESHOLD_C) - ramp(GROWTH_FULL_C)) / (GROWTH_FULL_C - GROWTH_THRESHOLD_C)
        - (ramp(GROWTH_PLATEAU_END_C) - ramp(GROWTH_MAX_C)) / (GROWTH_MAX_C - GROWTH_PLATEAU_END_C)
}

/// Fonction de répartition de la loi normale centrée réduite
/// (Abramowitz & Stegun 7.1.26, erreur < 1,5·10⁻⁷).
pub(crate) fn normal_cdf(z: f64) -> f64 {
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let poly = t * (0.254_829_592 + t * (-0.284_496_736 + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let erf = 1.0 - poly * (-x * x).exp_p();
    if z >= 0.0 { 0.5 * (1.0 + erf) } else { 0.5 * (1.0 - erf) }
}

/// Hauteur du soleil (degrés) à la latitude `lat_deg`, au milieu de l'heure en
/// cours, midi solaire à 12 h : sin h = sin φ sin δ + cos φ cos δ cos ω,
/// ω = 15° par heure depuis midi. La durée du jour en découle (cos ω₀ =
/// −tan φ tan δ) : nuits longues l'hiver et vers les pôles.
pub fn sun_elevation_deg(lat_deg: f64, time: SimTime) -> f64 {
    let (phi, delta) = (lat_deg.to_radians(), declination_deg(time).to_radians());
    let omega = (15.0 * (time.hour_of_day() as f64 + 0.5 - 12.0)).to_radians();
    (phi.sin_p() * delta.sin_p() + phi.cos_p() * delta.cos_p() * omega.cos_p()).asin_p().to_degrees()
}

/// La durée du jour (heures) à la latitude `lat_deg`, au jour de `time` : le
/// centre du soleil au-dessus de l'horizon, 2 ω₀ / 15° (cos ω₀ = − tan φ tan δ,
/// la formule de [`sun_elevation_deg`] et de [`insolation`]) ; 0 dans la nuit
/// polaire, 24 au soleil de minuit. Critère 4 de J2 (J2-c3) ; la simulation
/// vit l'heure entière ([`Climate::light`]).
pub fn day_length_hours(lat_deg: f64, time: SimTime) -> f64 {
    let (phi, delta) = (lat_deg.to_radians(), declination_deg(time).to_radians());
    2.0 * (-phi.tan_p() * delta.tan_p()).clamp(-1.0, 1.0).acos_p().to_degrees() / 15.0
}

/// Lumière pour l'œil selon la hauteur du soleil : nulle sous le crépuscule
/// civil (−6°), pleine à +6° (l'éclairement y dépasse déjà de loin ce qu'il
/// faut pour voir) ; linéaire entre les deux. Choix de forme.
pub fn daylight(elevation_deg: f64) -> f32 {
    ((elevation_deg - CIVIL_TWILIGHT_DEG) / (2.0 * -CIVIL_TWILIGHT_DEG)).clamp(0.0, 1.0) as f32
}

/// Vue de nuit sans lune, en part de la vue de jour : l'œil adapté à
/// l'obscurité ne reconnaît un objet qu'à partir de ~0,007 lux, quand une nuit
/// étoilée en donne ~0,001 (une nuit de lune 0,1-0,3) — de l'ordre de quelques
/// dizaines de mètres pour un gros animal. Ordre de grandeur, choix.
pub const NIGHT_SIGHT: f32 = 0.02;

/// Ce que l'on voit, en part de la vue de jour, selon la lumière : la portée à
/// laquelle on aperçoit du gibier, et le rendement de ce qui se fait à vue
/// (cueillir, approcher une bête, explorer).
pub fn sight(light: f32) -> f32 {
    NIGHT_SIGHT + (1.0 - NIGHT_SIGHT) * light.clamp(0.0, 1.0)
}

/// |Latitude| (en part de 90°) en deçà de laquelle on ne nomme pas de saison,
/// sur le plan comme sur le globe (13,5°) : sur le plan, l'amplitude y vaut
/// moins de ~3 °C sur l'année (voir [`SEASONAL_AMPLITUDE_C`]) ; sur le globe,
/// la mer garde ± 2 °C à 50° et les jours y vont pourtant de 8 à 16 h.
const SEASONLESS_LATITUDE: f64 = 0.15;

/// Les quatre saisons, pour dater un fait de la Chronique. Étiquette dérivée,
/// jamais une condition (voir [`Climate::season`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Autumn,
}

impl Season {
    pub fn label(self) -> &'static str {
        match self {
            Season::Winter => "hiver",
            Season::Spring => "printemps",
            Season::Summer => "été",
            Season::Autumn => "automne",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::{TICKS_PER_YEAR, WorldSeed};
    use cairn_worldgen::WorldGen;

    // ── Critère 4 de J2 (J2-c3) : l'astronomie de la simulation contre une
    // géométrie de l'orbite écrite à part. Planète sur une orbite circulaire,
    // axe incliné de 23,44°, soleil à la longitude écliptique L ; la direction
    // du soleil dans le repère de l'équateur est (cos L, sin L cos ε,
    // sin L sin ε) : déclinaison asin(sin ε sin L), quand la simulation la
    // prend linéaire en angle (−ε cos 2π phase). Le zénith du lieu tourne avec
    // la planète ; la hauteur du soleil est leur produit scalaire. Le soleil
    // est tenu fixe sur la journée, comme dans la simulation.

    /// Direction du soleil à la phase de l'année (L = −90° au solstice d'hiver
    /// du nord, phase 0).
    fn sun_vector(phase: f64) -> [f64; 3] {
        let eps = AXIAL_TILT_DEG.to_radians();
        let l = std::f64::consts::TAU * phase - std::f64::consts::FRAC_PI_2;
        [l.cos_p(), l.sin_p() * eps.cos_p(), l.sin_p() * eps.sin_p()]
    }

    /// Sinus de la hauteur du soleil à la latitude `lat_deg`, `h` heures après
    /// le midi solaire.
    fn sin_elevation_ref(lat_deg: f64, phase: f64, h: f64) -> f64 {
        let s = sun_vector(phase);
        let alpha = s[1].atan2_p(s[0]) + (15.0 * h).to_radians();
        let phi = lat_deg.to_radians();
        phi.cos_p() * alpha.cos_p() * s[0] + phi.cos_p() * alpha.sin_p() * s[1] + phi.sin_p() * s[2]
    }

    /// Durée du jour (h) et insolation (unités de [`insolation`]) de la
    /// géométrie, par intégration à la minute.
    fn day_ref(lat_deg: f64, phase: f64) -> (f64, f64) {
        let n = 24 * 60;
        let (mut up, mut sum) = (0usize, 0.0);
        for k in 0..n {
            let h = -12.0 + 24.0 * (k as f64 + 0.5) / n as f64;
            let e = sin_elevation_ref(lat_deg, phase, h);
            if e > 0.0 {
                up += 1;
                sum += e;
            }
        }
        // ½ ∫ max(0, sin h) dω sur le tour : 1 à l'équateur à l'équinoxe.
        (24.0 * up as f64 / n as f64, 0.5 * sum * std::f64::consts::TAU / n as f64)
    }

    fn latitudes() -> impl Iterator<Item = f64> {
        (0..180).map(|k| -89.5 + k as f64)
    }

    /// P3 : la hauteur du soleil, heure par heure, à toutes les latitudes et
    /// tous les jours : au plus 0,30° de la géométrie (prédit 0,20 à 0,25°,
    /// l'écart de la déclinaison linéaire).
    #[test]
    fn la_hauteur_du_soleil_suit_l_orbite() {
        let mut max = (0.0f64, 0.0, 0);
        for lat in latitudes() {
            for tick in 0..TICKS_PER_YEAR {
                let t = SimTime { tick };
                let h = t.hour_of_day() as f64 + 0.5 - 12.0;
                let r = sin_elevation_ref(lat, t.year_phase(), h).clamp(-1.0, 1.0).asin_p().to_degrees();
                let e = (sun_elevation_deg(lat, t) - r).abs();
                if e > max.0 {
                    max = (e, lat, tick);
                }
            }
        }
        println!("hauteur du soleil : écart max {:.3}° (latitude {}, tick {})", max.0, max.1, max.2);
        assert!(max.0 <= 0.30, "écart {:.3}° à {}°, tick {}", max.0, max.1, max.2);
    }

    /// La durée du jour et l'insolation de la simulation, avec celles de la
    /// géométrie intégrée à la minute, par latitude et par jour.
    struct DayStats {
        /// Durée du jour jusqu'à 70° : écart max (min), latitude, jour.
        length: (f64, f64, u64),
        /// Jours sans lever ou sans coucher du soleil : écart max par an et sa latitude.
        polar: (i64, f64),
        /// Insolation : écart max (unités de [`insolation`]), latitude, jour.
        insolation: (f64, f64, u64),
        /// Heures de jour vécues (milieu de l'heure au jour) : écart max (h), latitude, jour.
        hourly: (f64, f64, u64),
    }

    fn day_stats() -> DayStats {
        let mut st = DayStats { length: (0.0, 0.0, 0), polar: (0, 0.0), insolation: (0.0, 0.0, 0), hourly: (0.0, 0.0, 0) };
        for lat in latitudes() {
            let mut polar = 0i64;
            for day in 0..DAYS_PER_YEAR {
                let t = SimTime { tick: day * TICKS_PER_DAY + TICKS_PER_DAY / 2 };
                let (d_ref, i_ref) = day_ref(lat, t.year_phase());
                let d_sim = day_length_hours(lat, t);
                polar += i64::from(d_sim <= 0.0 || d_sim >= 24.0) - i64::from(d_ref <= 0.0 || d_ref >= 24.0);
                let e = (d_sim - d_ref).abs() * 60.0;
                if lat.abs() <= 70.0 && e > st.length.0 {
                    st.length = (e, lat, day);
                }
                let e = (insolation(lat, t) - i_ref).abs();
                if e > st.insolation.0 {
                    st.insolation = (e, lat, day);
                }
                let e = (day_hours(lat, day) as f64 - d_ref).abs();
                if e > st.hourly.0 {
                    st.hourly = (e, lat, day);
                }
            }
            if polar.abs() > st.polar.0 {
                st.polar = (polar.abs(), lat);
            }
        }
        println!("durée du jour (≤ 70°) : écart max {:.1} min (latitude {}, jour {})", st.length.0, st.length.1, st.length.2);
        println!("jours polaires : écart max {} jours par an (latitude {})", st.polar.0, st.polar.1);
        println!("insolation : écart max {:.4} (latitude {}, jour {})", st.insolation.0, st.insolation.1, st.insolation.2);
        println!("heures de jour vécues : écart max {:.2} h (latitude {}, jour {})", st.hourly.0, st.hourly.1, st.hourly.2);
        st
    }

    /// P5 : l'insolation du jour, à toutes les latitudes et tous les jours, à
    /// 1,5 % au plus de celle de l'équateur à l'équinoxe (mesuré : 1,36 %, au
    /// pôle ; la déclinaison linéaire).
    #[test]
    fn l_insolation_suit_l_orbite() {
        let st = day_stats();
        assert!(st.insolation.0 <= 0.015, "insolation : {:.4} à {}°, jour {}", st.insolation.0, st.insolation.1, st.insolation.2);
    }

    /// P4, le critère 4 de J2 : la durée du jour à 15 min près jusqu'à 70°, et
    /// au plus 3 jours polaires d'écart par an au-delà. **Rouge** tant que la
    /// déclinaison est linéaire en angle (J2-c3, mesuré : 38,6 min à 68,5°,
    /// 4 jours par an à 83,5° ; moins de 6 min jusqu'au cercle polaire) : la
    /// déclinaison vraie, asin(sin ε sin L), change T0 et vient avec les
    /// 365 jours au début de J2-d ; ce test est alors son test rouge.
    #[test]
    #[ignore = "rouge jusqu'à la déclinaison vraie (début de J2-d)"]
    fn la_duree_du_jour_suit_l_orbite() {
        let st = day_stats();
        assert!(st.length.0 <= 15.0, "durée du jour : {:.1} min à {}°, jour {}", st.length.0, st.length.1, st.length.2);
        assert!(st.polar.0 <= 3, "jours polaires : {} jours à {}°", st.polar.0, st.polar.1);
    }

    /// Une tuile de terre du globe vers 50° N, la plus continentale de son
    /// parallèle, et une tuile vers 45° S.
    fn globe_tiles(wg: &WorldGen) -> ((i64, i64), (i64, i64)) {
        let g = wg.globe_geometry().expect("un globe");
        let tile = |lat: f64, lon: f64| {
            let (la, lo) = (lat.to_radians(), lon.to_radians());
            g.tile_of(g.from_sphere([la.cos_p() * lo.cos_p(), la.cos_p() * lo.sin_p(), la.sin_p()]))
        };
        let nord = (0..360)
            .map(|k| tile(50.0, -180.0 + k as f64 + 0.5))
            .filter(|&(x, y)| wg.elevation(x, y) > 0.0 && wg.seasonal_cycle(x, y).is_some())
            .max_by(|a, b| wg.seasonal_cycle(a.0, a.1).unwrap().0.total_cmp(&wg.seasonal_cycle(b.0, b.1).unwrap().0))
            .expect("une terre à 50° N");
        let sud = (0..360)
            .map(|k| tile(-45.0, -180.0 + k as f64 + 0.5))
            .find(|&(x, y)| wg.seasonal_cycle(x, y).is_some())
            .expect("une tuile à 45° S");
        (nord, sud)
    }

    /// P6, la grandeur visée : sur le globe, la simulation lit la latitude
    /// vraie et la saison du générateur. Le jour le plus froid d'une terre
    /// continentale vers 50° N tombe `retard × 360 / 365,24` jours après la
    /// phase 0 (un jour près), sa demi-amplitude est A1 ; au sud, l'hiver est
    /// en opposition, retard compris.
    #[test]
    fn sur_le_globe_le_climat_lit_la_saison_de_la_tuile() {
        let wg = WorldGen::globe(WorldSeed(42), Globe::CAIRN);
        let climate = Climate::new(&wg);
        let g = wg.globe_geometry().unwrap();
        let (nord, sud) = globe_tiles(&wg);
        for (tile, winter_phase) in [(nord, 0.0), (sud, 0.5)] {
            let (x, y) = tile;
            let (a1, lag) = wg.seasonal_cycle(x, y).unwrap();
            let (lat, _) = g.lat_lon((x as f64 + 0.5, y as f64 + 0.5));
            assert_eq!(climate.latitude_deg(x, y), lat.to_degrees());
            let offsets: Vec<f64> = (0..DAYS_PER_YEAR as i64).map(|d| climate.seasonal_offset(x, y, mid_day(d))).collect();
            let (coldest, min) = offsets.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1)).map(|(d, &v)| (d as f64, v)).unwrap();
            let max = offsets.iter().copied().fold(f64::MIN, f64::max);
            let expected = ((winter_phase + lag / TROPICAL_YEAR_DAYS) * DAYS_PER_YEAR as f64 - 0.5).rem_euclid(DAYS_PER_YEAR as f64);
            let gap = (coldest - expected).abs().min(DAYS_PER_YEAR as f64 - (coldest - expected).abs());
            println!("tuile {tile:?}, latitude {:.2}° : A1 {a1:.2} °C, retard {lag:.1} j ; jour le plus froid {coldest} (attendu {expected:.1}), min {min:.2}, max {max:.2}", lat.to_degrees());
            assert!(gap <= 1.0, "jour le plus froid {coldest}, attendu {expected:.1}");
            assert!((max - a1).abs() < 0.01 && (min + a1).abs() < 0.01, "amplitude {min:.3} / {max:.3}, A1 {a1:.3}");
        }
        // Une mer à 50° N a moins de 2,7 °C d'amplitude (le seuil d'une saison
        // nommée tiré du plan, que J2-c3 posait d'abord sur le globe) : sa saison se
        // nomme pourtant, à la latitude (contre-lecture, point 7).
        let mer = (0..360)
            .map(|k| {
                let (la, lo) = (50f64.to_radians(), (-180.0 + k as f64 + 0.5f64).to_radians());
                g.tile_of(g.from_sphere([la.cos_p() * lo.cos_p(), la.cos_p() * lo.sin_p(), la.sin_p()]))
            })
            .filter(|&(x, y)| wg.elevation(x, y) < 0.0 && wg.seasonal_cycle(x, y).is_some())
            .min_by(|a, b| wg.seasonal_cycle(a.0, a.1).unwrap().0.total_cmp(&wg.seasonal_cycle(b.0, b.1).unwrap().0))
            .expect("une mer à 50° N");
        let (a1_mer, lag_mer) = wg.seasonal_cycle(mer.0, mer.1).unwrap();
        // Au cœur de son hiver (retard compris), c'est l'hiver.
        let coeur = SimTime { tick: (lag_mer / TROPICAL_YEAR_DAYS * DAYS_PER_YEAR as f64) as u64 * TICKS_PER_DAY };
        println!("mer {mer:?} : A1 {a1_mer:.2} °C, retard {lag_mer:.1} j, saison au cœur de l'hiver {:?}", climate.season(mer.0, mer.1, coeur));
        assert!(a1_mer < 2.7, "la mer la plus calme de 50° N a {a1_mer:.2} °C");
        assert_eq!(climate.season(mer.0, mer.1, coeur), Some(Season::Winter));
        // La terre continentale du nord culmine plus tôt que la mer, d'un mois au moins.
        let (_, lag_n) = wg.seasonal_cycle(nord.0, nord.1).unwrap();
        assert!(lag_n < 45.0 && wg.seasonal_cycle(nord.0, nord.1).unwrap().0 > 10.0, "pas une terre continentale : {lag_n:.1} j");
    }

    fn corr(a: &[f64], b: &[f64]) -> f64 {
        let n = a.len() as f64;
        let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
        let cov: f64 = a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum();
        let va: f64 = a.iter().map(|x| (x - ma).powi_p(2)).sum();
        let vb: f64 = b.iter().map(|y| (y - mb).powi_p(2)).sum();
        cov / (va * vb).sqrt()
    }

    /// ANO-g : sur le globe, l'anomalie du jour a la corrélation de la Terre
    /// ramenée par l'équivalence d'échelle (0,5 vers 1 200 km × R / R_Terre,
    /// ≈ 58 km), décorrèle à 4 fois cette distance, et ne saute pas aux
    /// coutures des faces.
    #[test]
    fn sur_le_globe_l_anomalie_a_l_echelle_de_la_terre_ramenee() {
        let wg = WorldGen::globe(WorldSeed(42), Globe::CAIRN);
        let climate = Climate::new(&wg);
        let g = wg.globe_geometry().unwrap();
        let arc = |km: f64| km / cairn_core::scale::tiles_to_km(g.radius);
        let unitv = |a: [f64; 3]| {
            let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
            [a[0] / n, a[1] / n, a[2] / n]
        };
        // Un point de la sphère tiré, et un point à l'arc `theta` dans une direction tirée.
        let pair = |i: u64, theta: f64| {
            let mut rng = cairn_core::Pcg32::new(91, i);
            let mut g3 = || 2.0 * rng.next_f64() - 1.0;
            let a = unitv([g3(), g3(), g3()]);
            let r = [g3(), g3(), g3()];
            let d = r[0] * a[0] + r[1] * a[1] + r[2] * a[2];
            let t = unitv([r[0] - d * a[0], r[1] - d * a[1], r[2] - d * a[2]]);
            let b = [0, 1, 2].map(|k| a[k] * theta.cos_p() + t[k] * theta.sin_p());
            (g.tile_of(g.from_sphere(a)), g.tile_of(g.from_sphere(b)))
        };
        let series = |(x, y): (i64, i64)| (0..720).map(|d| climate.anomaly_unit(x, y, d)).collect::<Vec<f64>>();
        let corr_at = |km: f64| {
            let n = 24;
            (0..n).map(|i| { let (a, b) = pair(i, arc(km)); corr(&series(a), &series(b)) }).sum::<f64>() / n as f64
        };
        let (r58, r230) = (corr_at(1200.0 * 305.6 / 6371.0), corr_at(4.0 * 1200.0 * 305.6 / 6371.0));
        // Les coutures : une tuile du bord de chaque face et sa voisine sur la face d'à côté.
        let n = g.n;
        let mut jumps = Vec::new();
        for f in 0..6 {
            for (u, v, du, dv) in [(n - 1, n / 3, 1, 0), (0, n / 2, -1, 0), (n / 4, n - 1, 0, 1), (2 * n / 3, 0, 0, -1)] {
                let a = (f * g.pitch() + u, v);
                let b = g.neighbor(a, du, dv).unwrap();
                for d in [0, 100, 200] {
                    jumps.push((climate.anomaly_unit(a.0, a.1, d) - climate.anomaly_unit(b.0, b.1, d)).abs());
                }
            }
        }
        let jump = jumps.iter().sum::<f64>() / jumps.len() as f64;
        // Centrée réduite sur la sphère.
        let all: Vec<f64> = (0..40).flat_map(|i| series(pair(1000 + i, 0.0).0)).collect();
        let m = all.iter().sum::<f64>() / all.len() as f64;
        let sd = (all.iter().map(|v| (v - m).powi_p(2)).sum::<f64>() / all.len() as f64).sqrt();
        println!("corrélation à 58 km {r58:.3}, à 230 km {r230:.3} ; saut moyen aux coutures {jump:.4} ; moyenne {m:.3}, écart-type {sd:.3}");
        assert!((0.35..0.65).contains(&r58), "corrélation à 58 km : {r58:.3}");
        assert!(r230 < 0.15, "corrélation à 230 km : {r230:.3}");
        assert!(jump < 1e-3, "saut moyen aux coutures : {jump:.4}");
        assert!(m.abs() < 0.08 && (0.9..1.1).contains(&sd), "moyenne {m:.3}, écart-type {sd:.3}");
    }

    /// Heures de jour (soleil au-dessus de l'horizon) d'un jour donné.
    fn day_hours(lat_deg: f64, day: u64) -> usize {
        (0..24).filter(|h| sun_elevation_deg(lat_deg, SimTime { tick: day * cairn_core::TICKS_PER_DAY + h }) > 0.0).count()
    }

    /// La durée du jour suit la latitude et la saison, comme sur Terre : 12 h
    /// toute l'année à l'équateur ; à 60°, ~6 h au solstice d'hiver et ~18 h
    /// au solstice d'été ; nuit polaire et soleil de minuit au-delà du cercle.
    #[test]
    fn la_duree_du_jour_suit_latitude_et_saison() {
        assert_eq!(day_hours(0.0, 0), 12);
        assert_eq!(day_hours(0.0, 180), 12);
        let (hiver, ete) = (day_hours(60.0, 0), day_hours(60.0, 180));
        assert!((5..=7).contains(&hiver), "60° en hiver : {hiver} h");
        assert!((17..=19).contains(&ete), "60° en été : {ete} h");
        assert_eq!(day_hours(80.0, 0), 0, "nuit polaire");
        assert_eq!(day_hours(80.0, 180), 24, "soleil de minuit");
        // Hémisphère opposé : saisons inversées.
        assert!(day_hours(-60.0, 0) > 15);
        assert_eq!(daylight(-10.0), 0.0);
        assert_eq!(daylight(10.0), 1.0);
    }

    fn setup() -> (Climate, Tile) {
        let wg = WorldGen::new(WorldSeed(42));
        let climate = Climate::new(&wg).with_anomaly_scale(1.0);
        let mut chunk = crate::Chunk::generate(crate::ChunkCoord { x: 0, y: 0 }, &wg);
        (climate, *chunk.tile(0, 0, &wg))
    }

    #[test]
    fn ete_plus_chaud_que_l_hiver_en_bande_nord() {
        let (climate, tile) = setup();
        // Mi-latitude de la bande « nord » : y = période/4.
        let y = (cairn_worldgen::DEFAULT_PLANET_PERIOD / 4.0) as i64;
        let hiver = climate.daily_mean(&tile, 0, y, SimTime { tick: 0 });
        let ete = climate.daily_mean(&tile, 0, y, SimTime { tick: TICKS_PER_YEAR / 2 });
        assert!(
            ete > hiver + 10.0,
            "été {ete:.1} °C vs hiver {hiver:.1} °C : saisons trop plates"
        );
    }

    /// ANO : l'hiver d'une année n'est pas celui de la suivante. Écart-type
    /// de la moyenne d'hiver (90 j) d'une année à l'autre, rapporté à la
    /// demi-amplitude saisonnière : réel 0,20 dans cinq régions d'Europe
    /// (1901-2000) ; l'été, 0,07-0,13. Sans anomalie, les deux valent 0.
    #[test]
    fn l_hiver_change_d_une_annee_a_l_autre() {
        let (climate, tile) = setup();
        let y = (cairn_worldgen::DEFAULT_PLANET_PERIOD / 4.0) as i64;
        let amp = 0.5 * SEASONAL_AMPLITUDE_C;
        let season_mean = |x: i64, year: u64, centre: u64| {
            (0..90u64)
                .map(|k| {
                    let day = year * DAYS_PER_YEAR + centre + 315 + k; // centre − 45 j
                    climate.daily_mean(&tile, x, y, SimTime { tick: day * cairn_core::TICKS_PER_DAY + 12 })
                })
                .sum::<f64>()
                / 90.0
        };
        let (mut w, mut s) = (Vec::new(), Vec::new());
        for site in 0..4i64 {
            let x = site * 3_000_000;
            let ws: Vec<f64> = (1..41).map(|yr| season_mean(x, yr, 0)).collect();
            let ss: Vec<f64> = (1..41).map(|yr| season_mean(x, yr, 180)).collect();
            let sd = |v: &[f64]| {
                let m = v.iter().sum::<f64>() / v.len() as f64;
                (v.iter().map(|a| (a - m).powi_p(2)).sum::<f64>() / (v.len() - 1) as f64).sqrt()
            };
            w.push(sd(&ws) / amp);
            s.push(sd(&ss) / amp);
        }
        let (w, s) = (w.iter().sum::<f64>() / 4.0, s.iter().sum::<f64>() / 4.0);
        assert!((0.12..0.28).contains(&w), "hiver : σ / demi-amplitude = {w:.3}");
        assert!((0.04..0.16).contains(&s), "été : σ / demi-amplitude = {s:.3}");
        assert!(w > s, "l'hiver doit varier plus que l'été");
    }

    /// POU-1 : un hiver doux pousse peu, faute de lumière et de chaleur. Lieu
    /// du carré forêt de la seed 42 (16,5 °C de moyenne, ℓ ≈ 0,53, hiver
    /// moyen ≈ 7 °C, jamais sous 5 °C) : la pousse de décembre-février,
    /// rapportée à celle de mai-juillet, reste sous 0,2. Réel (Irlande,
    /// hiver ≈ 6 °C) : 0,04 à 0,1 de la pousse de mai. Porte « tout ou rien »
    /// à 5 °C : 1.
    #[test]
    fn un_hiver_doux_pousse_peu() {
        let (climate, _) = setup();
        let y = (cairn_worldgen::DEFAULT_PLANET_PERIOD * 0.528 / 2.0) as i64;
        let mean = 16.5;
        let x = 0;
        let years = 20i64;
        let season = |from: i64, to: i64| -> f64 {
            (0..years)
                .map(|yr| (from..to).map(|d| climate.growth_weight(mean, x, y, yr * DAYS_PER_YEAR as i64 + d)).sum::<f64>())
                .sum()
        };
        // Phase 0 = cœur de l'hiver « nord » : décembre-février ≈ jours −45..45.
        let hiver = season(-45, 45);
        let ete = season(135, 225);
        let ratio = hiver / ete;
        println!("pousse d'hiver / pousse d'été = {ratio:.3}");
        assert!(ratio < 0.2, "pousse d'hiver / pousse d'été = {ratio:.3}");
        assert!(ratio > 0.0, "un hiver à 7 °C doit pousser un peu");
    }

    #[test]
    fn les_bandes_voisines_ont_des_saisons_opposees() {
        let (climate, _) = setup();
        let period = cairn_worldgen::DEFAULT_PLANET_PERIOD as i64;
        let t = SimTime { tick: 0 };
        let nord = climate.seasonal_offset(0, period / 4, t);
        let sud = climate.seasonal_offset(0, -period / 4, t);
        assert!(nord < -5.0, "bande nord en hiver à phase 0 (offset {nord:.1})");
        assert!(sud > 5.0, "bande sud en été à phase 0 (offset {sud:.1})");
    }

    #[test]
    fn l_apres_midi_est_plus_chaud_que_l_aube() {
        let (climate, tile) = setup();
        let aube = climate.instant(&tile, 0, 1000, SimTime { tick: 3 });
        let apres_midi = climate.instant(&tile, 0, 1000, SimTime { tick: 15 });
        assert!(apres_midi > aube + 2.0);
    }

    #[test]
    fn pas_d_ecart_saisonnier_a_l_equateur() {
        let (climate, _) = setup();
        assert_eq!(climate.seasonal_offset(0, 0, SimTime { tick: 0 }), 0.0);
    }

    /// La saison nommée suit la température : quand `seasonal_offset` est au
    /// plus bas, c'est l'hiver — et les deux hémisphères restent opposés.
    #[test]
    fn la_saison_nommee_suit_la_temperature() {
        let (climate, _) = setup();
        let period = cairn_worldgen::DEFAULT_PLANET_PERIOD as i64;
        let (nord, sud) = (period / 4, -period / 4);
        let t0 = SimTime { tick: 0 };
        assert_eq!(climate.season(0, nord, t0), Some(Season::Winter));
        assert_eq!(climate.season(0, sud, t0), Some(Season::Summer));
        let t_mi = SimTime { tick: TICKS_PER_YEAR / 2 };
        assert_eq!(climate.season(0, nord, t_mi), Some(Season::Summer));
        assert_eq!(climate.season(0, sud, t_mi), Some(Season::Winter));
        // Le quart d'année après le solstice d'hiver : le printemps du nord.
        assert_eq!(climate.season(0, nord, SimTime { tick: TICKS_PER_YEAR / 4 }), Some(Season::Spring));
        // À l'équateur, on ne nomme rien.
        assert_eq!(climate.season(0, 0, t0), None);
    }

    /// **Le banc `etincelle` doit connaître des jours sous zéro.** Il choisit
    /// son foyer entre 1 et 5 °C de moyenne annuelle « parce que c'est le froid
    /// qui pousse au feu » — mais le froid ne s'accumule qu'en dessous de
    /// `COLD_THRESHOLD_C = 0 °C` (`agent::Physiology::tick`). Si le ressenti ne
    /// croise jamais zéro à ce foyer, la prémisse du banc ne se déclenche
    /// jamais et sa validation ne prouve rien.
    ///
    /// Mesuré sur la run longue : le foyer *tempéré* de `chronicle` ne descend
    /// pas sous 2,96 °C en 7 616 jours, et le froid y vaut exactement 0,00 à
    /// tous les percentiles. D'où ce test sur le foyer *frais*.
    #[test]
    fn le_foyer_frais_d_etincelle_connait_le_gel() {
        use crate::scenario;
        use cairn_worldgen::Biome;
        let mut sim = crate::Sim::new(cairn_core::WorldSeed(42), 4096);
        let seed_point = (
            cairn_core::km_to_tiles(1500.0) as i64,
            cairn_core::km_to_tiles(2100.0) as i64,
        );
        let home = scenario::find_home_where(
            &mut sim,
            seed_point,
            1.0..=5.0,
            &[Biome::TemperateForest, Biome::Taiga, Biome::Grassland],
        )
        .expect("le banc etincelle doit trouver son foyer frais");
        let tile = sim.world.tile(home.0, home.1);
        let mut min = f64::INFINITY;
        let mut sous_zero = 0;
        for jour in 0..360u64 {
            let t = SimTime { tick: jour * cairn_core::TICKS_PER_DAY };
            let felt = sim.climate.instant(&tile, home.0, home.1, t);
            min = min.min(felt);
            if felt < crate::agent::COLD_THRESHOLD_C {
                sous_zero += 1;
            }
        }
        println!(
            "foyer etincelle ({}, {}) — ressenti minimal {min:.2} °C, {sous_zero} jours sous {} °C sur {DAYS_PER_YEAR}",
            home.0, home.1, crate::agent::COLD_THRESHOLD_C
        );
        assert!(
            sous_zero > 0,
            "le foyer « frais » ne gèle jamais (minimum {min:.2} °C) : le froid ne \
             s'accumulant qu'en dessous de {} °C, la prémisse du banc etincelle — \
             « c'est le froid qui pousse au feu » — ne se déclenche jamais",
            crate::agent::COLD_THRESHOLD_C
        );
    }
}
