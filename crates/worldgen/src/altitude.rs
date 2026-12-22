//! Couche 1 du pipeline : l'altitude.
//!
//! Deux champs de bruit indépendants se combinent :
//! - la **continentalité** (très basse fréquence) décide océan ou terre ;
//! - le **relief** (fréquence moyenne, 6 octaves) sculpte le détail, mais ne
//!   s'exprime pleinement qu'à l'intérieur des terres — les côtes restent
//!   des plaines, les chaînes de montagnes sont continentales.

use cairn_core::Portable;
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
    /// La largeur, en km de distance à la côte, sur laquelle le massif naît depuis la côte (une rampe courte, qui évite
    /// une marche ; étape 1b).
    pub relief_ramp_km: f64,
    /// Les plateaux (étape 1b).
    pub plateau: Plateau,
}

/// **Les plateaux** (REL-c, étape 1b, décision de l'utilisateur : une hauteur réelle des terres indépendante de la
/// rugosité). P = la hauteur d'un bruit fractal de la sphère (gain 2^(−1/2)), ramené à une gaussienne par son écart
/// type mesuré, portée sur les quantiles de l'altitude des terres lisses de la Terre ; il naît de la côte sur
/// `ramp_km` de distance.
#[derive(Clone, Copy, Debug)]
pub struct Plateau {
    /// Longueur d'onde de la première octave, en rayons du globe.
    pub wavelength_radii: f64,
    pub octaves: usize,
    /// Écart type du bruit (mesuré, `globe_taches bruit`).
    pub noise_std: f64,
    /// La largeur de la rampe depuis la côte, en km.
    pub ramp_km: f64,
}

/// **L'altitude des terres lisses de la Terre** (REL-c, `scripts/relc/plateaux_terre.py`) : cellules de 1° intérieures
/// du tercile le plus lisse (ETOPO 2022 1′), quantile et altitude moyenne en mètres.
pub const EARTH_SMOOTH_LAND_QUANTILES: [(f64, f64); 21] = [
    (0.01, 20.0), (0.05, 42.0), (0.10, 66.0), (0.15, 88.0), (0.20, 107.0), (0.25, 123.0), (0.30, 140.0),
    (0.35, 162.0), (0.40, 186.0), (0.45, 213.0), (0.50, 243.0), (0.55, 274.0), (0.60, 297.0), (0.65, 326.0),
    (0.70, 357.0), (0.75, 394.0), (0.80, 432.0), (0.85, 479.0), (0.90, 581.0), (0.95, 973.0), (0.99, 1185.0),
];

/// **L'échelle verticale du globe** (REL-c) : 2 octaves ramenées ; niveau de base 0,366 (− quantile 0,1 % du relief fin
/// sur les terres : 0,364-0,368 sur 4 seeds, `out/relc/sonde2.csv`) ; rampe du massif 2 km (choix) ; plateaux de
/// corrélation 45 km (930 km sur la Terre, ramenés), rampe 12 km (250 km sur la Terre, ramenés). **4 octaves** (PLT,
/// `docs/domaines/monde/chantiers/PLT.md`, mise en service décidée par l'utilisateur ; le nombre, choix de Claude
/// entre 4 et 5, non sourcé) : la dernière onde est de 24 km ; les octaves plus fines doublaient la pente que le relief
/// fin, ajusté sur toute l'altitude de la Terre, donne déjà aux plaines ; écart type du bruit à 4 octaves mesuré
/// 0,1479 (`globe_taches bruit 193 4 0.7071`).
pub const GLOBE_VERTICAL: VerticalScale = VerticalScale {
    large_octaves: 2,
    base_level: 0.366,
    relief_ramp_km: 2.0,
    plateau: Plateau { wavelength_radii: 193.0 / 305.6, octaves: 4, noise_std: 0.1479, ramp_km: 12.0 },
};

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
/// un bruit de gain 2^(−1/2), première onde de 120 km (0,393 rayon), **4 octaves** (PLT, décision de l'utilisateur : la
/// dernière onde est de 15 km, choix de Claude ; les octaves plus fines ajoutaient au massif une pente de 0,3-0,4° dans les
/// plaines ; 7 octaves jusqu'à PLT, écart type 0,1268), écart type mesuré 0,1498 (`globe_taches bruit 120 4 0.7071`).
pub const GLOBE_RELIEF_ZONES: ReliefZones =
    ReliefZones { wavelength_radii: 120.0 / 305.6, octaves: 4, sigma: 1.16, noise_std: 0.1498 };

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
    /// Le bruit des plateaux (REL-c, étape 1b).
    plateau: Option<Fbm>,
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
            plateau: None,
            cfg,
        }
    }

    /// Les zones de rugosité sur un globe de rayon `radius` tuiles (REL-b) ; appelé par `WorldGen::globe_with_config`.
    pub fn with_zones(mut self, seed: WorldSeed, radius: f64) -> Self {
        if let Some(z) = self.cfg.relief_zones {
            let amps: Vec<f64> = (0..z.octaves).map(|k| std::f64::consts::FRAC_1_SQRT_2.powi_p(k as i32)).collect();
            let norm: f64 = amps.iter().sum();
            let f = Fbm::with_spectrum(seed.derive(salt::RELIEF_ZONES), 1.0 / (z.wavelength_radii * radius), &amps, norm);
            self.zones = Some((f, z));
        }
        if let Some(v) = self.cfg.vertical {
            self.vertical = Some((v, cairn_core::scale::tiles_to_km(radius) / EARTH_RADIUS_KM));
            let pl = v.plateau;
            let amps: Vec<f64> = (0..pl.octaves).map(|k| std::f64::consts::FRAC_1_SQRT_2.powi_p(k as i32)).collect();
            let norm: f64 = amps.iter().sum();
            self.plateau =
                Some(Fbm::with_spectrum(seed.derive(salt::PLATEAU), 1.0 / (pl.wavelength_radii * radius), &amps, norm));
        }
        self
    }

    /// Le multiplicateur des zones de rugosité en `p` (1 sans zones).
    fn zone_factor(&self, p: Point) -> f64 {
        match &self.zones {
            Some((f, z)) => (z.sigma * f.at(p) / z.noise_std - z.sigma * z.sigma).exp_p(),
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

    /// L'altitude du globe à l'échelle verticale (REL-c, [`VerticalScale`]), **sans plateau aux sommets** : au-dessus de 1
    /// (4 000 m), la limite douce [`summit_limit`]. En mer : k (c + a' A r), tout ramené. Sur
    /// terre : k (c + a' A (r_L + (1 − m) r_S)) + m a A (q + r_S), avec a' = 0,1 + 0,5 × montagnes l'amplitude d'avant,
    /// a = 0,6 l'amplitude de l'intérieur, m = smoothstep(0, largeur, c) ; continue à la côte (m = 0).
    fn elevation_vertical(&self, p: Point, c: f64, v: VerticalScale, k: f64) -> f64 {
        let a_zone = self.zone_factor(p);
        let (r_l, r_s) = self.relief.split_at(p, v.large_octaves);
        let e = if c <= 0.0 {
            k * (c + self.cfg.relief_base * a_zone * (r_l + r_s))
        } else {
            let a_old = (self.cfg.relief_base + self.cfg.relief_mountain * smoothstep(0.0, 0.4, c)) * a_zone;
            let d = self.coast_distance_km(p, c);
            let m_r = smoothstep(0.0, v.relief_ramp_km, d);
            let m_p = smoothstep(0.0, v.plateau.ramp_km, d);
            k * (c + a_old * (r_l + (1.0 - m_r) * r_s))
                + m_p * self.plateau_height(p, v.plateau)
                + m_r * a_old * (v.base_level + r_s)
        };
        // Pas de plateau aux sommets (décision de l'utilisateur, 2026-12-22) : l'écrêtage à 1 (4 000 m) faisait des
        // plateaux plats bordés de falaises. Au-dessus de 1, l'altitude s'approche en douceur du plus haut sommet de la
        // Terre ([`summit_limit`]). Le fond reste borné à −1, comme sur le plan.
        summit_limit(e).max(-1.0)
    }

    /// La distance à la côte estimée en `p` (km) : c / |∇c|, le gradient de la continentalité pris par différences de
    /// 1 km sur les trois axes de l'espace (le bruit de la sphère est en 3D ; la composante radiale, du même ordre que
    /// les deux autres, majore |∇c| d'environ √(3/2) : la distance est un peu sous-estimée, à l'échelle de la rampe).
    fn coast_distance_km(&self, p: Point, c: f64) -> f64 {
        let Point::Sphere(q) = p else { return f64::INFINITY };
        const H: f64 = 500.0; // tuiles : 1 km
        let mut g2 = 0.0;
        for i in 0..3 {
            let mut q2 = q;
            q2[i] += H;
            let dc = self.continents.at(Point::Sphere(q2)) - self.cfg.sea_bias - c;
            g2 += dc * dc;
        }
        let grad_per_km = g2.sqrt() / cairn_core::scale::tiles_to_km(H);
        c / grad_per_km.max(1e-12)
    }

    /// La hauteur du plateau en `p`, en unités d'altitude (1 = 4 000 m) : le bruit ramené à une gaussienne, puis aux
    /// quantiles de la Terre (bornés à p1 et p99).
    fn plateau_height(&self, p: Point, pl: Plateau) -> f64 {
        let Some(f) = &self.plateau else { return 0.0 };
        let u = normal_cdf(f.at(p) / pl.noise_std);
        let t = &EARTH_SMOOTH_LAND_QUANTILES;
        let m = if u <= t[0].0 {
            t[0].1
        } else if u >= t[t.len() - 1].0 {
            t[t.len() - 1].1
        } else {
            let i = t.iter().position(|&(q, _)| q >= u).unwrap_or(t.len() - 1);
            let (q0, h0) = t[i - 1];
            let (q1, h1) = t[i];
            h0 + (h1 - h0) * (u - q0) / (q1 - q0)
        };
        m / 4_000.0
    }

    /// Le rapport k = R / R_Terre de l'échelle verticale (REL-c) ; `None` sans elle (le plan).
    pub fn vertical_ratio(&self) -> Option<f64> {
        self.vertical.map(|(_, k)| k)
    }

    /// Le plateau en `p` (instrument de REL-c) : sa hauteur pleine en mètres, la distance à la côte estimée (km) et la
    /// rampe m_P ; `None` hors de l'échelle verticale ou en mer.
    pub fn plateau_parts(&self, p: Point) -> Option<(f64, f64, f64)> {
        let (v, _) = self.vertical?;
        let c = self.continents.at(p) - self.cfg.sea_bias;
        if c <= 0.0 {
            return None;
        }
        let d = self.coast_distance_km(p, c);
        Some((self.plateau_height(p, v.plateau) * 4_000.0, d, smoothstep(0.0, v.plateau.ramp_km, d)))
    }

    /// Les termes de l'altitude des terres en `p` (instrument de PLT, `docs/domaines/monde/chantiers/PLT.md`) :
    /// [T_k, T_P, T_q, T_r] = [k (c + a' A (r_L + (1 − m_R) r_S)), m_P P, m_R a' A q, m_R a' A r_S], dont la somme est
    /// l'altitude non écrêtée de [`Self::elevation_vertical`], et la rampe m_P ; `None` hors de l'échelle verticale ou
    /// en mer.
    pub fn vertical_terms(&self, p: Point) -> Option<([f64; 4], f64)> {
        let (v, k) = self.vertical?;
        let c = self.continents.at(p) - self.cfg.sea_bias;
        if c <= 0.0 {
            return None;
        }
        let a_zone = self.zone_factor(p);
        let (r_l, r_s) = self.relief.split_at(p, v.large_octaves);
        let a_old = (self.cfg.relief_base + self.cfg.relief_mountain * smoothstep(0.0, 0.4, c)) * a_zone;
        let d = self.coast_distance_km(p, c);
        let m_r = smoothstep(0.0, v.relief_ramp_km, d);
        let m_p = smoothstep(0.0, v.plateau.ramp_km, d);
        Some((
            [
                k * (c + a_old * (r_l + (1.0 - m_r) * r_s)),
                m_p * self.plateau_height(p, v.plateau),
                m_r * a_old * v.base_level,
                m_r * a_old * r_s,
            ],
            m_p,
        ))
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

/// La fonction de répartition de la loi normale (Abramowitz et Stegun 7.1.26, erreur < 1,5 × 10⁻⁷).
fn normal_cdf(z: f64) -> f64 {
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * (-x * x).exp_p();
    let erf = if z < 0.0 { -y } else { y };
    0.5 * (1.0 + erf)
}

/// Interpolation lisse : 0 avant `edge0`, 1 après `edge1`, cubique entre.
fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}


/// Le plus haut sommet de la Terre, en unités d'altitude (1 = 4 000 m) : 8 848,86 m (Everest, mesure conjointe de la
/// Chine et du Népal, 2020 ; `docs/domaines/monde/SOURCES.md`).
pub const EARTH_SUMMIT: f64 = 8_848.86 / 4_000.0;

/// **La limite douce des sommets du globe** (2026-12-22, décision de l'utilisateur ; choix de Claude pour sa forme) :
/// sous 1 (4 000 m), l'altitude ne change pas ; au-dessus, 1 + (S − 1) th((e − 1) / (S − 1)), qui part avec la pente 1
/// (sans cassure) et ne dépasse jamais S = [`EARTH_SUMMIT`]. La limite physique de la hauteur d'une montagne n'est pas
/// connue mieux qu'à 10-44 km près (résistance des roches, Weisskopf 1975, lu de seconde main) : elle ne borne rien ici.
/// Comme les plateaux suivent les quantiles des terres de la Terre ([`EARTH_SMOOTH_LAND_QUANTILES`]), les sommets
/// suivent son plus haut point observé. Non sourcés : le départ à 4 000 m (l'ancien écrêtage) et la forme en th.
pub fn summit_limit(e: f64) -> f64 {
    if e <= 1.0 {
        return e;
    }
    let s = EARTH_SUMMIT - 1.0;
    // th x = 1 − 2 / (e^{2x} + 1), par la façade portable (x ≥ 0 : stable).
    1.0 + s * (1.0 - 2.0 / ((2.0 * (e - 1.0) / s).exp_p() + 1.0))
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
