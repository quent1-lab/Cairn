//! Couche 1 du pipeline : l'altitude.
//!
//! Deux champs de bruit indépendants se combinent :
//! - la **continentalité** (très basse fréquence) décide océan ou terre ;
//! - le **relief** (fréquence moyenne, 6 octaves) sculpte le détail, mais ne
//!   s'exprime pleinement qu'à l'intérieur des terres — les côtes restent
//!   des plaines, les chaînes de montagnes sont continentales.

use cairn_core::WorldSeed;
use cairn_core::scale::km_to_tiles;

use crate::fbm::{Fbm, Point};
use crate::salt;

/// Paramètres de forme du terrain, regroupés pour pouvoir itérer visuellement
/// sans chercher des constantes éparpillées.
pub struct AltitudeConfig {
    pub continent_octaves: usize,
    /// Fréquence de la continentalité : ~1/taille d'un continent en tuiles.
    pub continent_frequency: f64,
    pub relief_octaves: usize,
    pub relief_frequency: f64,
    /// Décalage du niveau de la mer : plus il est haut, plus l'océan couvre.
    pub sea_bias: f64,
    /// Amplitude du relief partout (fonds marins, plaines côtières).
    pub relief_base: f64,
    /// Amplitude supplémentaire du relief à l'intérieur des terres.
    pub relief_mountain: f64,
    /// Le spectre du relief (REL-a2) : l'amplitude de chaque octave, à la place du gain 0,5 ; `None` sur le plan
    /// (inchangé). Le globe prend [`GLOBE_RELIEF_AMPLITUDES`].
    pub relief_amplitudes: Option<&'static [f64]>,
    /// Les zones de rugosité (REL-b) : un champ log-normal qui multiplie l'amplitude du relief ; `None` sur le plan.
    /// Le globe prend [`GLOBE_RELIEF_ZONES`].
    pub relief_zones: Option<ReliefZones>,
    /// L'échelle verticale (REL-c) : la marche continent-mer et les grandes ondes ramenées, le massif porté par le niveau
    /// de base ; `None` sur le plan. Le globe prend [`GLOBE_VERTICAL`].
    pub vertical: Option<VerticalScale>,
}

/// L'échelle verticale du globe (REL-c, `docs/domaines/monde/chantiers/REL-c.md`). Une hauteur portée par une longueur
/// ramenée × R / R_Terre l'est aussi : la marche entre continent et mer (c) et les octaves du relief au-dessus de
/// l'échelle mesurée (150 et 75 km, soit 3 100 et 1 550 km sur la Terre) sont multipliées par k = R / R_Terre ; la mer
/// entière aussi (décision de l'utilisateur). Les massifs gardent une hauteur réelle (décision de l'utilisateur) : sur
/// terre, le relief fin (octaves de 37 km à 73 m, ajustées sur la Terre à longueur égale) repose sur un massif de
/// hauteur `base_level` × son amplitude, de sorte que ses vallées les plus creuses touchent au plus la mer (une vallée
/// ne s'incise pas sous son niveau de base) ; massif et relief s'éteignent vers la côte sur `coast_width` de
/// continentalité, et la côte reste le contour des continents (décision de l'utilisateur).
#[derive(Clone, Copy, Debug)]
pub struct VerticalScale {
    /// Le nombre d'octaves du relief ramenées avec la continentalité.
    pub large_octaves: usize,
    /// Le niveau de base : la profondeur des vallées les plus creuses du relief fin, en unités du relief fin
    /// (− quantile 0,1 % mesuré sur les terres, `globe_taches niveau`).
    pub base_level: f64,
    /// La largeur, en continentalité, sur laquelle massif et relief fin naissent depuis la côte.
    pub coast_width: f64,
}

/// **L'échelle verticale du globe** (REL-c) : 2 octaves ramenées ; niveau de base 0,366 (− quantile 0,1 % du relief fin
/// sur les terres : 0,364-0,368 sur 4 seeds, `out/relc/sonde2.csv`) ; largeur 0,4 (celle du masque des montagnes en
/// place, choix non sourcé). Le rayon de la Terre : 6 371 km.
pub const GLOBE_VERTICAL: VerticalScale = VerticalScale { large_octaves: 2, base_level: 0.366, coast_width: 0.4 };

/// Le rayon moyen de la Terre, en km (REL-c : le rapport k = R / R_Terre).
pub const EARTH_RADIUS_KM: f64 = 6_371.0;

/// Les zones de rugosité du relief (REL-b, `docs/domaines/monde/chantiers/REL.md`) : A = exp(σ × n / écart_type − σ²),
/// n un bruit fractal de gain 2^(−1/2) ; A multiplie le relief, sa moyenne des carrés vaut ≈ 1 (le variogramme mis en
/// commun gardé), sa médiane e^(−σ²) : des plaines lisses, des zones rugueuses.
#[derive(Clone, Copy, Debug)]
pub struct ReliefZones {
    /// Longueur d'onde de la première octave, en rayons du globe.
    pub wavelength_radii: f64,
    pub octaves: usize,
    /// Écart type du log de A.
    pub sigma: f64,
    /// Écart type du bruit n (mesuré, `globe_taches bruit`).
    pub noise_std: f64,
}

/// **Les zones de rugosité du globe** (REL-b) : sur la Terre (ETOPO 2022 1′, `scripts/rel/rugosite_carte.py`), le log de
/// la rugosité varie entre cellules de 1° avec p90 / p10 = 28 (σ = 1,30), dont le masque de la continentalité porte
/// σ = 0,59 à l'échelle ramenée (fenêtres de 5 km) : σ = √(1,30² − 0,59²) = 1,16 ; sa corrélation est exponentielle,
/// de longueur ≈ 580 km, ramenée à l'échelle du globe (décision de l'utilisateur) ≈ 28 km au rayon de Cairn, que rend
/// un bruit de gain 2^(−1/2), première onde de 120 km (0,393 rayon), 7 octaves (écart type mesuré 0,1268).
pub const GLOBE_RELIEF_ZONES: ReliefZones =
    ReliefZones { wavelength_radii: 120.0 / 305.6, octaves: 7, sigma: 1.16, noise_std: 0.1268 };

impl Default for AltitudeConfig {
    fn default() -> Self {
        Self {
            // Continentalité : ~3000 km de longueur d'onde. 3 octaves + le
            // sea_bias donnent la connexité mesurée (example analyze) : un
            // continent principal par seed (médiane 24 % des terres, pire cas
            // 12 %), sans basculer vers la Pangée.
            continent_octaves: 3,
            continent_frequency: 1.0 / km_to_tiles(3000.0),
            // Relief : de ~150 km (massifs) à ~300 m (détail visible au zoom
            // village). 10 octaves pour couvrir tout ce spectre — c'est ce
            // qui remplit le vide entre continents et sol local maintenant
            // qu'on affiche jusqu'à l'échelle humaine.
            relief_octaves: 10,
            relief_frequency: 1.0 / km_to_tiles(150.0),
            sea_bias: 0.1,
            relief_base: 0.1,
            relief_mountain: 0.5,
            relief_amplitudes: None,
            relief_zones: None,
            vertical: None,
        }
    }
}

/// **L'échelle des continents sur le globe**, en rayons (J2-b1, décision de l'utilisateur du 2026-12-12,
/// `docs/domaines/monde/chantiers/J2-b1.md`) : 350 km au rayon de Cairn (305,6 km). Les 3 000 km du plan dépassent le
/// tour du globe (1 920 km) et faisaient des globes tout ou rien, à une seule terre ; à 350 km, plusieurs terres de
/// tailles mêlées séparées par des mers, la plus grande portant la moitié des terres environ (Terre : 57 %). En rayons,
/// la géographie garde sa forme quand le rayon change (monde de développement). Un choix de forme, pas une grandeur
/// physique ; les autres échelles (relief, température, roches) restent absolues.
pub const GLOBE_CONTINENT_WAVELENGTH_RADII: f64 = 350.0 / 305.6;

/// **Le spectre du relief du globe** (REL-a2, `docs/domaines/monde/chantiers/REL.md`) : l'amplitude de chaque octave
/// du relief, de 150 km à 73 m (longueur d'onde 150 km / 2^k, 12 octaves), la somme divisée par la norme du champ de
/// 10 octaves de gain 0,5 du plan. Calculée (`scripts/rel/spectre.py`) pour que le variogramme des terres du globe
/// rende celui de la Terre (Copernicus GLO-90, 150 tuiles de 1°, `scripts/rel/rugosite_terre.py`) de 278 m à 31 km,
/// à partir de la contribution mesurée de chaque octave (`globe_taches octaves`) ; les octaves de 150 et 75 km, au-dessus
/// de l'échelle mesurée, gardent les amplitudes du plan (1 et 0,5). La Terre garde du relief de 3 à 40 km et a des
/// versants lisses sous le kilomètre ; le gain 0,5 du plan n'en gardait que le dixième à 1 km.
pub const GLOBE_RELIEF_AMPLITUDES: [f64; 12] =
    [1.0, 0.5, 0.40817, 0.43151, 0.45465, 0.3919, 0.26125, 0.1468, 0.076549, 0.039085, 0.019863, 0.010086];

pub struct AltitudeField {
    continents: Fbm,
    relief: Fbm,
    /// Le bruit des zones de rugosité et ses paramètres (REL-b), sur le globe.
    zones: Option<(Fbm, ReliefZones)>,
    /// L'échelle verticale et son rapport k = R / R_Terre (REL-c), sur le globe.
    vertical: Option<(VerticalScale, f64)>,
    cfg: AltitudeConfig,
}

impl AltitudeField {
    pub fn new(seed: WorldSeed) -> Self {
        Self::with_config(seed, AltitudeConfig::default())
    }

    pub fn with_config(seed: WorldSeed, cfg: AltitudeConfig) -> Self {
        Self {
            continents: Fbm::new(
                seed.derive(salt::CONTINENTS),
                cfg.continent_octaves,
                cfg.continent_frequency,
            ),
            relief: match cfg.relief_amplitudes {
                // Le spectre mesuré : la normalisation reste celle du champ de `relief_octaves` octaves de gain 0,5,
                // pour que les grandes octaves gardent leur amplitude.
                Some(a) => Fbm::with_spectrum(
                    seed.derive(salt::RELIEF),
                    cfg.relief_frequency,
                    a,
                    Fbm::default_norm(cfg.relief_octaves),
                ),
                None => Fbm::new(seed.derive(salt::RELIEF), cfg.relief_octaves, cfg.relief_frequency),
            },
            zones: None,
            vertical: None,
            cfg,
        }
    }

    /// Les zones de rugosité sur un globe de rayon `radius` tuiles (REL-b) ; appelé par `WorldGen::globe_with_config`.
    pub fn with_zones(mut self, seed: WorldSeed, radius: f64) -> Self {
        if let Some(z) = self.cfg.relief_zones {
            let amps: Vec<f64> = (0..z.octaves).map(|k| std::f64::consts::FRAC_1_SQRT_2.powi(k as i32)).collect();
            let norm: f64 = amps.iter().sum();
            let f = Fbm::with_spectrum(seed.derive(salt::RELIEF_ZONES), 1.0 / (z.wavelength_radii * radius), &amps, norm);
            self.zones = Some((f, z));
        }
        if let Some(v) = self.cfg.vertical {
            self.vertical = Some((v, cairn_core::scale::tiles_to_km(radius) / EARTH_RADIUS_KM));
        }
        self
    }

    /// Le multiplicateur des zones de rugosité en `p` (1 sans zones).
    fn zone_factor(&self, p: Point) -> f64 {
        match &self.zones {
            Some((f, z)) => (z.sigma * f.at(p) / z.noise_std - z.sigma * z.sigma).exp(),
            None => 1.0,
        }
    }

    /// Altitude normalisée en (x, y) : [-1, 0) océan, 0 niveau de la mer,
    /// (0, 1] terres émergées.
    pub fn elevation(&self, x: i64, y: i64) -> f64 {
        self.elevation_at(Point::Plane(x as f64, y as f64))
    }

    /// Altitude normalisée en un point du plan ou de la sphère (J2-a2) : la même combinaison des deux champs.
    pub fn elevation_at(&self, p: Point) -> f64 {
        let c = self.continents.at(p) - self.cfg.sea_bias;
        if let Some((v, k)) = self.vertical {
            return self.elevation_vertical(p, c, v, k);
        }
        let r = self.relief.at(p);
        let mountains = smoothstep(0.0, 0.4, c);
        let mut amp = self.cfg.relief_base + self.cfg.relief_mountain * mountains;
        if self.zones.is_some() {
            amp *= self.zone_factor(p);
        }
        let e = c + r * amp;
        e.clamp(-1.0, 1.0)
    }

    /// L'altitude du globe à l'échelle verticale (REL-c, [`VerticalScale`]). En mer : k (c + a' A r), tout ramené. Sur
    /// terre : k (c + a' A (r_L + (1 − m) r_S)) + m a A (q + r_S), avec a' = 0,1 + 0,5 × montagnes l'amplitude d'avant,
    /// a = 0,6 l'amplitude de l'intérieur, m = smoothstep(0, largeur, c) ; continue à la côte (m = 0).
    fn elevation_vertical(&self, p: Point, c: f64, v: VerticalScale, k: f64) -> f64 {
        let a_zone = self.zone_factor(p);
        let (r_l, r_s) = self.relief.split_at(p, v.large_octaves);
        let e = if c <= 0.0 {
            k * (c + self.cfg.relief_base * a_zone * (r_l + r_s))
        } else {
            let a_old = (self.cfg.relief_base + self.cfg.relief_mountain * smoothstep(0.0, 0.4, c)) * a_zone;
            let m = smoothstep(0.0, v.coast_width, c);
            let a_in = (self.cfg.relief_base + self.cfg.relief_mountain) * a_zone;
            k * (c + a_old * (r_l + (1.0 - m) * r_s)) + m * a_in * (v.base_level + r_s)
        };
        e.clamp(-1.0, 1.0)
    }

    /// Les morceaux de l'altitude en `p` (instrument de REL-a2) : la continentalité (moins `sea_bias`), le multiplicateur
    /// du relief (0,1 + 0,5 × montagnes) et la valeur brute de chaque octave du relief ; l'altitude non écrêtée est
    /// `c + multiplicateur × Σ amplitude_k × octave_k / norme`.
    pub fn parts_at(&self, p: Point) -> (f64, f64, Vec<f64>) {
        let c = self.continents.at(p) - self.cfg.sea_bias;
        let mountains = smoothstep(0.0, 0.4, c);
        let amp = (self.cfg.relief_base + self.cfg.relief_mountain * mountains) * self.zone_factor(p);
        (c, amp, self.relief.octave_values(p))
    }
}

/// Interpolation lisse : 0 avant `edge0`, 1 après `edge1`, cubique entre.
fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meme_seed_meme_monde_bit_a_bit() {
        let a = AltitudeField::new(WorldSeed(42));
        let b = AltitudeField::new(WorldSeed(42));
        for &(x, y) in &[(0, 0), (1_000, -500), (123_456, -654_321), (-1 << 40, 1 << 40)] {
            // Comparaison des représentations binaires : l'égalité flottante
            // exacte est précisément ce que le déterminisme exige.
            assert_eq!(a.elevation(x, y).to_bits(), b.elevation(x, y).to_bits());
        }
    }

    #[test]
    fn seeds_differentes_mondes_differents() {
        let a = AltitudeField::new(WorldSeed(1));
        let b = AltitudeField::new(WorldSeed(2));
        let differe = (0..100).any(|i| a.elevation(i * 37, i * 91) != b.elevation(i * 37, i * 91));
        assert!(differe);
    }

    #[test]
    fn le_monde_contient_terre_et_mer() {
        // Pas de ~60 km : 100 échantillons couvrent ~6000 km, soit plusieurs
        // continents — sinon la fenêtre tiendrait dans une seule masse et le
        // ratio serait 0 % ou 100 %.
        let field = AltitudeField::new(WorldSeed(42));
        let step = km_to_tiles(60.0) as i64;
        let echantillons: Vec<f64> = (0..10_000)
            .map(|i| field.elevation((i % 100) * step, (i / 100) * step))
            .collect();
        let terre = echantillons.iter().filter(|&&e| e > 0.0).count();
        let ratio = terre as f64 / echantillons.len() as f64;
        assert!(
            (0.15..0.60).contains(&ratio),
            "ratio de terres émergées hors limites : {ratio}"
        );
    }
}
