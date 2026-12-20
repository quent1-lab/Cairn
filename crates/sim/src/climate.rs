//! La température **instantanée** : la moyenne annuelle du worldgen, modulée
//! par la saison et l'heure (BRIEF §2.5). C'est la couche temporelle du
//! climat — pure fonction de (tuile, y, tick), déterministe.
//!
//! - **Saison** : décalage `-ℓ · A · cos(2π·phase)` où ℓ est la latitude
//!   signée. À phase 0 (solstice d'hiver « nord »), les bandes ℓ > 0 sont en
//!   hiver pendant que les bandes ℓ < 0 sont en été — hémisphères opposés,
//!   continuité assurée aux pôles comme aux équateurs.
//! - **Jour/nuit** : sinusoïde de pic à 15 h, creux à 3 h, dont l'amplitude
//!   croît quand l'air est sec — la vapeur d'eau amortit le refroidissement
//!   nocturne, d'où les nuits glaciales du désert.
//!
//! La pression climatique est le principal moteur exogène du jeu : c'est
//! cette température-là (pas la moyenne annuelle) que la physiologie subit
//! et qui gèle la croissance végétale l'hiver.

use cairn_core::Portable;

use cairn_core::{DAYS_PER_YEAR, SimTime, TICKS_PER_DAY, WorldSeed};
use cairn_worldgen::latitude::Latitude;

use crate::tile::Tile;

/// Amplitude saisonnière au pôle (± °C autour de la moyenne annuelle).
/// L'amplitude réelle croît linéairement avec |latitude| : nulle à
/// l'équateur (pas de saisons), maximale au pôle.
pub const SEASONAL_AMPLITUDE_C: f64 = 18.0;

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

#[derive(Clone, Copy)]
pub struct Climate {
    latitude: Latitude,
    seed: WorldSeed,
    anomaly_scale: f64,
}

impl Climate {
    /// Construit le climat depuis la latitude **du worldgen** — la même
    /// géométrie que la couche de température moyenne, pas une copie locale
    /// qui pourrait diverger.
    pub fn new(latitude: Latitude, seed: WorldSeed) -> Self {
        Self { latitude, seed, anomaly_scale: ANOMALY_SCALE }
    }

    /// Le même climat avec une autre échelle d'anomalie (tests, instruments).
    pub fn with_anomaly_scale(mut self, scale: f64) -> Self {
        self.anomaly_scale = scale;
        self
    }

    /// Écart-type (°C) de l'anomalie du jour à la latitude de `y`, à la phase
    /// de l'année de `time` : proportionnel à la demi-amplitude saisonnière
    /// locale (nul à l'équateur), plus fort l'hiver que l'été.
    pub fn anomaly_sigma(&self, y: i64, time: SimTime) -> f64 {
        let l = self.latitude.signed_fraction(y);
        // +1 au cœur de l'hiver local, −1 au cœur de l'été.
        let winterness = l.signum() * (std::f64::consts::TAU * time.year_phase()).cos_p();
        let mid = 0.5 * (ANOMALY_WINTER_PER_AMPLITUDE + ANOMALY_SUMMER_PER_AMPLITUDE);
        let half = 0.5 * (ANOMALY_WINTER_PER_AMPLITUDE - ANOMALY_SUMMER_PER_AMPLITUDE);
        self.anomaly_scale * l.abs() * SEASONAL_AMPLITUDE_C * (mid + half * winterness)
    }

    /// L'anomalie du jour (°C) en (x, y) : l'écart à la saison moyenne
    /// (`crate::anomaly`). `day` compte les jours depuis l'origine ; la phase
    /// de l'année en est tirée.
    pub fn anomaly(&self, x: f64, y: i64, day: i64) -> f64 {
        let time = SimTime {
            tick: day.rem_euclid(DAYS_PER_YEAR as i64) as u64 * TICKS_PER_DAY + TICKS_PER_DAY / 2,
        };
        self.anomaly_sigma(y, time) * crate::anomaly::unit(self.seed, x, y as f64, day)
    }

    /// Décalage saisonnier en °C au jour donné, à la latitude de `y`.
    pub fn seasonal_offset(&self, y: i64, time: SimTime) -> f64 {
        let l = self.latitude.signed_fraction(y);
        -l * SEASONAL_AMPLITUDE_C * (std::f64::consts::TAU * time.year_phase()).cos_p()
    }

    /// Température moyenne **du jour** en (x, y) : moyenne de la tuile,
    /// saison, et l'anomalie du jour (ANO) ; cycle diurne exclu. C'est elle
    /// que consulte l'écologie.
    pub fn daily_mean(&self, tile: &Tile, x: i64, y: i64, time: SimTime) -> f64 {
        let day = (time.tick / TICKS_PER_DAY) as i64;
        tile.temperature as f64 + self.seasonal_offset(y, time) + self.anomaly(x as f64, y, day)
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

    /// Latitude en degrés à `y` : 0 sur un équateur, ±90 sur un pôle (la même
    /// géométrie triangulaire que les saisons).
    pub fn latitude_deg(&self, y: i64) -> f64 {
        90.0 * self.latitude.signed_fraction(y)
    }

    /// Hauteur du soleil (degrés) au milieu de l'heure en cours, à `y`.
    pub fn sun_elevation_deg(&self, y: i64, time: SimTime) -> f64 {
        sun_elevation_deg(self.latitude_deg(y), time)
    }

    /// La lumière du jour, 0 (nuit noire) à 1 (plein jour), à `y` : voir
    /// [`daylight`]. Sans la lune, qui viendra plus tard.
    pub fn light(&self, y: i64, time: SimTime) -> f32 {
        daylight(self.sun_elevation_deg(y, time))
    }

    /// Heures de jour qui restent à `y` depuis l'heure en cours : tant que la
    /// lumière suffit à voir à moitié (MAR-4 : une sortie rentre avant la nuit).
    /// 24 si le soleil ne se couche pas.
    pub fn daylight_left_hours(&self, y: i64, time: SimTime) -> f32 {
        (0..24u64)
            .position(|h| self.light(y, SimTime { tick: time.tick + h }) < 0.5)
            .map_or(24.0, |h| h as f32)
    }

    /// Le poids de pousse du jour `day` pour une maille de température moyenne
    /// `mean_temp` centrée en (x, y) (POU-1) : la lumière reçue
    /// ([`insolation`]) multipliée par la réponse à la température du jour,
    /// anomalie comprise ([`growth_response`]). La production d'un jour est la
    /// NPP annuelle × ce poids / [`Self::expected_annual_growth_weight`].
    pub fn growth_weight(&self, mean_temp: f64, x: i64, y: i64, day: i64) -> f64 {
        self.growth_weight_at(self.day_temperature(mean_temp, x, y, day), y, day)
    }

    /// La température du jour `day` (sans cycle diurne) pour une maille de
    /// température moyenne `mean_temp` centrée en (x, y) : la saison et
    /// l'anomalie du jour. Celle que lit la pousse ([`Self::growth_weight`]) et
    /// la perte du fourrage sur pied (HER).
    pub fn day_temperature(&self, mean_temp: f64, x: i64, y: i64, day: i64) -> f64 {
        mean_temp + self.seasonal_offset(y, mid_day(day)) + self.anomaly(x as f64, y, day)
    }

    /// Le poids de pousse du jour `day` à `y` quand sa température `t` est
    /// déjà connue ([`Self::day_temperature`]).
    pub fn growth_weight_at(&self, t: f64, y: i64, day: i64) -> f64 {
        insolation(self.latitude_deg(y), mid_day(day)) * growth_response(t)
    }

    /// La somme des poids de pousse **attendue** sur une année (sous la loi de
    /// l'anomalie du jour) : la NPP mesurée est une moyenne sur des années
    /// réelles, la répartir ainsi la garde en moyenne. Sans anomalie (σ = 0),
    /// c'est la somme de l'année moyenne.
    pub fn expected_annual_growth_weight(&self, mean_temp: f64, y: i64) -> f64 {
        (0..DAYS_PER_YEAR as i64)
            .map(|d| {
                let time = mid_day(d);
                let m = mean_temp + self.seasonal_offset(y, time);
                insolation(self.latitude_deg(y), time) * expected_growth_response(m, self.anomaly_sigma(y, time))
            })
            .sum()
    }

    /// La végétation pousse-t-elle ce jour-là sur cette tuile ?
    pub fn grows(&self, tile: &Tile, x: i64, y: i64, time: SimTime) -> bool {
        self.daily_mean(tile, x, y, time) > GROWTH_THRESHOLD_C
    }

    /// La saison **locale** à la latitude de `y`. `None` près de l'équateur,
    /// où l'amplitude saisonnière est trop faible pour qu'une saison veuille
    /// dire quoi que ce soit — un an y est plat, et la Chronique s'abstient
    /// alors d'en parler plutôt que d'inventer un hiver tropical.
    ///
    /// Purement descriptif : rien dans la simulation ne lit une `Season`
    /// (la physiologie et l'écologie lisent la **température**, pas une
    /// étiquette) — même discipline que `tech::Age`.
    pub fn season(&self, y: i64, time: SimTime) -> Option<Season> {
        let l = self.latitude.signed_fraction(y);
        if l.abs() < SEASONLESS_LATITUDE {
            return None;
        }
        // Phase locale : 0 = cœur de l'hiver *ici*. Les bandes australes
        // (ℓ < 0) sont en opposition de phase — même géométrie que
        // `seasonal_offset`, d'où le demi-tour d'année.
        let mut p = time.year_phase() + if l < 0.0 { 0.5 } else { 0.0 };
        p -= p.floor();
        Some(match p {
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

/// Latitude signée en deçà de laquelle on ne nomme pas de saison : l'amplitude
/// y vaut moins de ~3 °C sur l'année (voir [`SEASONAL_AMPLITUDE_C`]).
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
        let climate = Climate::new(wg.temperature.latitude(), wg.seed()).with_anomaly_scale(1.0);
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
        let nord = climate.seasonal_offset(period / 4, t);
        let sud = climate.seasonal_offset(-period / 4, t);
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
        assert_eq!(climate.seasonal_offset(0, SimTime { tick: 0 }), 0.0);
    }

    /// La saison nommée suit la température : quand `seasonal_offset` est au
    /// plus bas, c'est l'hiver — et les deux hémisphères restent opposés.
    #[test]
    fn la_saison_nommee_suit_la_temperature() {
        let (climate, _) = setup();
        let period = cairn_worldgen::DEFAULT_PLANET_PERIOD as i64;
        let (nord, sud) = (period / 4, -period / 4);
        let t0 = SimTime { tick: 0 };
        assert_eq!(climate.season(nord, t0), Some(Season::Winter));
        assert_eq!(climate.season(sud, t0), Some(Season::Summer));
        let t_mi = SimTime { tick: TICKS_PER_YEAR / 2 };
        assert_eq!(climate.season(nord, t_mi), Some(Season::Summer));
        assert_eq!(climate.season(sud, t_mi), Some(Season::Winter));
        // Le quart d'année après le solstice d'hiver : le printemps du nord.
        assert_eq!(climate.season(nord, SimTime { tick: TICKS_PER_YEAR / 4 }), Some(Season::Spring));
        // À l'équateur, on ne nomme rien.
        assert_eq!(climate.season(0, t0), None);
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
