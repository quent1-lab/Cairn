//! Fractal Brownian motion : superposition d'octaves de bruit Simplex.
//! Chaque octave double la fréquence (lacunarité) et divise l'amplitude
//! par deux (gain) — les basses fréquences dessinent les grandes formes,
//! les hautes ajoutent le détail.

use cairn_core::Pcg32;
use cairn_core::globe::Globe;
use noise::{NoiseFn, Simplex};

/// Où l'on échantillonne un champ : un point du plan (en tuiles), ou un point de la sphère du globe, `R · d` en tuiles
/// (`d` le point unitaire ; J2-a2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Point {
    Plane(f64, f64),
    Sphere([f64; 3]),
}

impl Point {
    /// Le point de l'espace du bruit où s'évalue la tuile `(x, y)` de l'atlas du globe : le centre de la tuile, sur la
    /// sphère de rayon `globe.radius` centrée en `centre` ; `None` hors des six faces (J2-a2).
    ///
    /// Le centre n'est jamais l'origine : `(0, 0, 0)` est un sommet du réseau du simplex, où le bruit de gradient vaut 0
    /// pour toutes les seeds ; à la fréquence des continents, une sphère centrée là en resterait à 0,1 maille, avec une
    /// continentalité presque nulle quelle que soit la seed (J2-a2, contre-lecture, V5).
    pub fn on_globe(globe: &Globe, centre: [f64; 3], x: i64, y: i64) -> Option<Point> {
        let milieu = (x as f64 + 0.5, y as f64 + 0.5);
        if !globe.is_on_globe(milieu) {
            return None;
        }
        let d = globe.to_sphere(milieu);
        let r = globe.radius;
        Some(Point::Sphere([centre[0] + d[0] * r, centre[1] + d[1] * r, centre[2] + d[2] * r]))
    }

    /// Le centre du globe dans l'espace du bruit, tiré de la seed : chaque coordonnée dans [10⁶, 10⁷) tuiles
    /// (2 000 à 20 000 km), une position quelconque par rapport au réseau de chaque octave.
    pub fn globe_centre(seed: u64) -> [f64; 3] {
        let mut h = seed;
        let mut tire = || {
            h = cairn_core::splitmix64(h);
            1.0e6 + (h >> 11) as f64 / (1u64 << 53) as f64 * 9.0e6
        };
        [tire(), tire(), tire()]
    }
}

pub struct Fbm {
    octaves: Vec<Simplex>,
    frequency: f64,
    lacunarity: f64,
    gain: f64,
    /// Un spectre mesuré (REL-a) : l'amplitude de chaque octave et la constante de normalisation, à la place de
    /// `gain` ; `None` pour le bruit fractal ordinaire (le calcul est alors inchangé au bit près).
    spectrum: Option<(Vec<f64>, f64)>,
}

impl Fbm {
    /// `frequency` est la fréquence de la première octave, en 1/tuiles :
    /// une fréquence de 1/2048 produit des motifs d'environ 2048 tuiles.
    pub fn new(seed: u64, octaves: usize, frequency: f64) -> Self {
        // Une seed distincte par octave, dérivée de façon déterministe :
        // sinon toutes les octaves échantillonnent le même motif à des
        // échelles différentes et l'auto-similarité se voit.
        let mut rng = Pcg32::new(seed, 0);
        let octaves = (0..octaves).map(|_| Simplex::new(rng.next_u32())).collect();
        Self {
            octaves,
            frequency,
            lacunarity: 2.0,
            gain: 0.5,
            spectrum: None,
        }
    }

    /// Un bruit fractal à **spectre donné** (REL-a2, `docs/domaines/monde/chantiers/REL.md`) : `amps[k]` est
    /// l'amplitude de l'octave k (amps.len() octaves, mêmes seeds d'octave que [`Fbm::new`] pour les premières) ; la
    /// somme est divisée par `norm` (et non par la somme des amplitudes : les grandes octaves gardent l'amplitude d'un
    /// champ de référence). La valeur peut sortir de [−1, 1].
    pub fn with_spectrum(seed: u64, frequency: f64, amps: &[f64], norm: f64) -> Self {
        let mut f = Self::new(seed, amps.len(), frequency);
        f.spectrum = Some((amps.to_vec(), norm));
        f
    }

    /// La valeur brute de chaque octave en `p` (le simplex à la fréquence de l'octave, sans amplitude) : instrument de
    /// REL-a2, qui mesure la contribution de chaque octave au relief.
    pub fn octave_values(&self, p: Point) -> Vec<f64> {
        let mut freq = self.frequency;
        let mut out = Vec::with_capacity(self.octaves.len());
        for simplex in &self.octaves {
            out.push(match p {
                Point::Plane(x, y) => simplex.get([x * freq, y * freq]),
                Point::Sphere(q) => simplex.get([q[0] * freq, q[1] * freq, q[2] * freq]),
            });
            freq *= self.lacunarity;
        }
        out
    }

    /// La constante de normalisation de [`Fbm::new`] à `octaves` octaves (la somme des amplitudes, dans le même ordre).
    /// Le champ à spectre (REL-c) en deux sommes : les `n` premières octaves et les suivantes, chacune divisée par la
    /// norme ; leur somme vaut [`Fbm::at`] (à l'arrondi près). Sans spectre, toutes les octaves vont dans la première.
    pub fn split_at(&self, p: Point, n: usize) -> (f64, f64) {
        let Some((amps, norm)) = &self.spectrum else {
            return (self.at(p), 0.0);
        };
        let mut freq = self.frequency;
        let (mut large, mut fine) = (0.0, 0.0);
        for (k, (simplex, amp)) in self.octaves.iter().zip(amps).enumerate() {
            let v = match p {
                Point::Plane(x, y) => simplex.get([x * freq, y * freq]),
                Point::Sphere(q) => simplex.get([q[0] * freq, q[1] * freq, q[2] * freq]),
            } * amp;
            if k < n {
                large += v;
            } else {
                fine += v;
            }
            freq *= self.lacunarity;
        }
        (large / norm, fine / norm)
    }

    pub fn default_norm(octaves: usize) -> f64 {
        let (mut amp, mut norm) = (1.0, 0.0);
        for _ in 0..octaves {
            norm += amp;
            amp *= 0.5;
        }
        norm
    }

    /// Valeur du champ en un point du plan ou de la sphère, normalisée dans [-1, 1].
    pub fn at(&self, p: Point) -> f64 {
        match p {
            Point::Plane(x, y) => self.get(x, y),
            Point::Sphere(q) => self.get3(q),
        }
    }

    /// Valeur du champ au point 3D `q` (en tuiles), normalisée dans [-1, 1] : le globe (J2-a2) échantillonne le bruit
    /// au point de la sphère, à la même fréquence en 1/tuiles que le plan. Le simplex 3D n'a pas exactement la
    /// distribution du 2D (`J2.md`, « Débat », point 3).
    pub fn get3(&self, q: [f64; 3]) -> f64 {
        if let Some((amps, norm)) = &self.spectrum {
            let mut freq = self.frequency;
            let mut sum = 0.0;
            for (simplex, amp) in self.octaves.iter().zip(amps) {
                sum += simplex.get([q[0] * freq, q[1] * freq, q[2] * freq]) * amp;
                freq *= self.lacunarity;
            }
            return sum / norm;
        }
        let mut freq = self.frequency;
        let mut amp = 1.0;
        let mut sum = 0.0;
        let mut norm = 0.0;
        for simplex in &self.octaves {
            sum += simplex.get([q[0] * freq, q[1] * freq, q[2] * freq]) * amp;
            norm += amp;
            freq *= self.lacunarity;
            amp *= self.gain;
        }
        sum / norm
    }

    /// Valeur du champ en (x, y), normalisée dans [-1, 1].
    pub fn get(&self, x: f64, y: f64) -> f64 {
        if let Some((amps, norm)) = &self.spectrum {
            let mut freq = self.frequency;
            let mut sum = 0.0;
            for (simplex, amp) in self.octaves.iter().zip(amps) {
                sum += simplex.get([x * freq, y * freq]) * amp;
                freq *= self.lacunarity;
            }
            return sum / norm;
        }
        let mut freq = self.frequency;
        let mut amp = 1.0;
        let mut sum = 0.0;
        let mut norm = 0.0;
        for simplex in &self.octaves {
            sum += simplex.get([x * freq, y * freq]) * amp;
            norm += amp;
            freq *= self.lacunarity;
            amp *= self.gain;
        }
        sum / norm
    }
}
