//! **La saison de neige du globe** (NEI-b2, `docs/domaines/monde/chantiers/NEI.md`) : combien de jours la neige tient
//! au sol et quelle hauteur elle atteint, statistique de climat d'un lieu, que liront la faune (accès au fourrage :
//! creusement sous 20 cm, accès bloqué au-delà de 50 cm) et les humains quand la simulation vivra sur le globe (J2-d).
//!
//! **Le manteau par degré-jour** : chaque jour, la pluie tombe en neige si l'air est sous `rain_snow_c` (1 °C, le seuil
//! moyen de 50 % de neige de l'hémisphère Nord, Jennings et al. 2018) ; la neige fond de `melt_mm_per_c_day` (3 mm
//! d'eau par °C au-dessus de 0, fourchette 2-6) ; la hauteur est l'eau du manteau sur `density` (0,25, la densité de
//! départ de Sturm et al. 2010, 0,22-0,26). Nourri par la météo vraie de 145 stations de GHCN-Daily (Amérique du Nord,
//! Europe, 1991-2020), il rend la durée à 1 cm à 10 jours près et la hauteur maximale à × 0,7 (B1).
//!
//! **La météo du jour est tirée** : sur une climatologie (chaque jour d'hiver gèle, ni redoux ni pluie froide), le
//! même manteau garde la neige un à deux mois de trop et deux à trois fois trop haute (B2) ; en espérance (la loi
//! normale du jour sans tirage), il fond trop (B5 : les jours doux tombent souvent sur un sol nu, où ils ne fondent
//! rien). Ici, l'air du jour est la sinusoïde du lieu (moyenne, demi-amplitude A1) plus une anomalie **AR(1)**
//! d'autocorrélation 0,80 à un jour et d'écart-type A1 × 0,30 au cœur de l'été, A1 × 0,47 au cœur de l'hiver (ANO et
//! les 145 stations : 0,46 en décembre-février) ; la pluie de l'année tombe chaque jour, la même. Sur 30 années
//! tirées, chacune partie d'un sol nu au jour le plus chaud : les médianes des années. Aux stations (B6s) : durée
//! + 15 jours et hauteur × 1,1 dans le froid continental (au moins 120 jours sous 0 °C), **+ 25 à + 38 jours** dans
//! les hivers doux et l'entre-deux, faute du lien entre la pluie et l'air du jour (la pluie des hivers doux vient avec
//! l'air doux de la mer ; `NEI-c` au registre).
//!
//! **Une seule suite d'anomalies réduites pour tout le globe**, tirée de la graine du monde : chaque lieu la porte à
//! son σ ; le champ est une fonction lisse de la moyenne, de A1 et de la pluie (une suite par lieu ferait des taches
//! de tirage). La corrélation de la météo entre lieux ne change pas une médiane par lieu.
//!
//! Limites : la neige qui ne fond jamais (glaciers) n'est comptée que sur une année ; la mer (glace de mer) n'en a pas.

use cairn_core::{Pcg32, Portable, WorldSeed};

/// Le sel de la graine de la météo tirée de la neige.
const SNOW_SALT: u64 = 0x4E45_4947_4521; // « NEIGE! »

/// Les jours d'une année de la neige.
pub const YEAR_DAYS: usize = 365;

/// Les réglages du manteau ; défauts : NEI-b1 (`docs/domaines/monde/chantiers/NEI.md`, `SOURCES.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnowConfig {
    /// Sous cette température de l'air du jour (°C), la pluie tombe en neige (Jennings et al. 2018 : 1,0 °C).
    pub rain_snow_c: f64,
    /// Fonte par degré-jour, mm d'eau par °C au-dessus de 0 et par jour (2 à 6 dans la littérature ; 3).
    pub melt_mm_per_c_day: f64,
    /// Densité du manteau (eau / hauteur ; Sturm et al. 2010, au départ : 0,22-0,26).
    pub density: f64,
    /// Écart-type de l'anomalie du jour en part de A1, au cœur de l'été et de l'hiver (ANO : 0,24-0,36 et 0,43-0,52).
    pub sigma_summer: f64,
    pub sigma_winter: f64,
    /// Autocorrélation de l'anomalie d'un jour au suivant (ANO : 0,80-0,82).
    pub autocorrelation: f64,
    /// Le nombre d'années tirées.
    pub years: usize,
}

impl Default for SnowConfig {
    fn default() -> Self {
        Self {
            rain_snow_c: 1.0,
            melt_mm_per_c_day: 3.0,
            density: 0.25,
            sigma_summer: 0.30,
            sigma_winter: 0.47,
            autocorrelation: 0.80,
            years: 30,
        }
    }
}

/// La saison de neige d'un lieu : médianes des années tirées.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnowSeason {
    /// Jours où la neige au sol fait au moins 1 cm.
    pub days_1cm: f64,
    /// Hauteur maximale de l'année (cm).
    pub max_depth_cm: f64,
    /// Jours à au moins 20 cm (le creusement devient coûteux) et à au moins 50 cm (l'accès au sol est bloqué).
    pub days_20cm: f64,
    pub days_50cm: f64,
}

/// La météo tirée de la neige, commune à tout le globe : l'anomalie réduite de chaque jour (moyenne 0, écart-type 1,
/// AR(1)), comptée depuis le jour le plus chaud, et le cosinus de la saison.
pub struct SnowWeather {
    cfg: SnowConfig,
    anomaly: Vec<f64>,
    cos_season: Vec<f64>,
}

impl SnowWeather {
    pub fn new(seed: WorldSeed, cfg: SnowConfig) -> Self {
        let mut rng = Pcg32::new(seed.derive(SNOW_SALT), 0);
        let r = cfg.autocorrelation;
        let innovation = (1.0 - r * r).sqrt();
        let mut a = rng.next_normal();
        let anomaly = (0..cfg.years * YEAR_DAYS)
            .map(|_| {
                a = r * a + innovation * rng.next_normal();
                a
            })
            .collect();
        let cos_season = (0..YEAR_DAYS)
            .map(|d| (std::f64::consts::TAU * d as f64 / YEAR_DAYS as f64).cos_p())
            .collect();
        Self { cfg, anomaly, cos_season }
    }

    pub fn config(&self) -> &SnowConfig {
        &self.cfg
    }

    /// La saison de neige d'un lieu dont l'air a la moyenne annuelle `mean_c`, la demi-amplitude `a1_c` (°C) et la
    /// pluie de l'année `rain_mm_day` (mm/jour).
    pub fn season(&self, mean_c: f64, a1_c: f64, rain_mm_day: f64) -> SnowSeason {
        let c = &self.cfg;
        let (s_mid, s_half) = ((c.sigma_summer + c.sigma_winter) / 2.0, (c.sigma_winter - c.sigma_summer) / 2.0);
        let mut stats = [Vec::with_capacity(c.years), Vec::new(), Vec::new(), Vec::new()];
        for year in self.anomaly.chunks_exact(YEAR_DAYS) {
            let (mut swe, mut max_swe) = (0.0f64, 0.0f64);
            let (mut d1, mut d20, mut d50) = (0u32, 0u32, 0u32);
            for (a, &cs) in year.iter().zip(&self.cos_season) {
                // Le jour 0 est le plus chaud : la saison en cos, σ au plus bas l'été, au plus haut l'hiver.
                let t = mean_c + a1_c * cs + a1_c * (s_mid - s_half * cs) * a;
                if t < c.rain_snow_c {
                    swe += rain_mm_day;
                }
                if t > 0.0 {
                    swe = (swe - c.melt_mm_per_c_day * t).max(0.0);
                }
                max_swe = max_swe.max(swe);
                let depth_cm = swe / c.density / 10.0;
                d1 += u32::from(depth_cm >= 1.0);
                d20 += u32::from(depth_cm >= 20.0);
                d50 += u32::from(depth_cm >= 50.0);
            }
            stats[0].push(d1 as f64);
            stats[1].push(max_swe / c.density / 10.0);
            stats[2].push(d20 as f64);
            stats[3].push(d50 as f64);
        }
        let [d1, h, d20, d50] = stats.map(median);
        SnowSeason { days_1cm: d1, max_depth_cm: h, days_20cm: d20, days_50cm: d50 }
    }
}

/// La médiane (la moyenne des deux du milieu pour un nombre pair).
fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weather() -> SnowWeather {
        SnowWeather::new(WorldSeed(42), SnowConfig::default())
    }

    /// L'anomalie tirée a l'écart-type 1 et l'autocorrélation 0,80 à un jour, 0,33 à cinq (0,8⁵), à 0,05 près.
    #[test]
    fn la_meteo_tiree_a_la_variabilite_sourcee() {
        let a = &weather().anomaly;
        let n = a.len() as f64;
        let mean = a.iter().sum::<f64>() / n;
        let var = a.iter().map(|x| (x - mean).powi_p(2)).sum::<f64>() / n;
        let lag = |k: usize| a.windows(k + 1).map(|w| (w[0] - mean) * (w[k] - mean)).sum::<f64>() / (n * var);
        assert!((var.sqrt() - 1.0).abs() < 0.05, "σ {:.3}", var.sqrt());
        assert!((lag(1) - 0.80).abs() < 0.05, "r1 {:.3}", lag(1));
        assert!((lag(5) - 0.8f64.powi_p(5)).abs() < 0.05, "r5 {:.3}", lag(5));
    }

    /// Sans gel, pas de neige ; un hiver qui ne gèle presque jamais (moyenne 15 °C, A1 5 °C) n'en garde pas.
    #[test]
    fn sans_froid_pas_de_neige() {
        let s = weather().season(15.0, 5.0, 3.0);
        assert_eq!(s.days_1cm, 0.0);
        assert_eq!(s.max_depth_cm, 0.0);
    }

    /// Un froid continental (moyenne − 5 °C, A1 18 °C : 215 jours sous 0 °C sur la sinusoïde) avec 1 mm/jour : la
    /// neige tient de 195 à 245 jours (la loi des stations : jours de gel − 10, B6s y ajoute 15), et la hauteur
    /// maximale est l'eau de l'hiver sur la densité, à la fonte près : 40 à 90 cm (≈ 200 jours × 1 mm / 0,25 = 80).
    #[test]
    fn un_froid_continental_garde_la_neige_cinq_mois() {
        let s = weather().season(-5.0, 18.0, 1.0);
        assert!((195.0..=245.0).contains(&s.days_1cm), "{s:?}");
        assert!((40.0..=90.0).contains(&s.max_depth_cm), "{s:?}");
        assert!(s.days_20cm > 0.0 && s.days_20cm < s.days_1cm, "{s:?}");
    }

    /// La pluie fait la hauteur au premier ordre, la durée au second (NEI-a, point 7) : × 2 de pluie, la hauteur
    /// maximale × 1,6 à 2,2, la durée + 0 à + 30 jours.
    #[test]
    fn la_pluie_fait_la_hauteur_plus_que_la_duree() {
        let w = weather();
        let (a, b) = (w.season(-5.0, 18.0, 1.0), w.season(-5.0, 18.0, 2.0));
        let r = b.max_depth_cm / a.max_depth_cm;
        assert!((1.6..=2.2).contains(&r), "hauteur × {r:.2}");
        assert!((0.0..=30.0).contains(&(b.days_1cm - a.days_1cm)), "{a:?} {b:?}");
    }

    /// La même graine rend la même saison au bit près ; une autre graine, une autre météo.
    #[test]
    fn la_saison_suit_la_graine() {
        let (a, b) = (weather(), weather());
        assert_eq!(a.season(-3.0, 15.0, 1.5), b.season(-3.0, 15.0, 1.5));
        let c = SnowWeather::new(WorldSeed(7), SnowConfig::default());
        assert_ne!(a.anomaly[..10], c.anomaly[..10]);
    }
}
