//! Les fonctions mathématiques du monde, **les mêmes bits sur toute machine**.
//!
//! Les fonctions transcendantes de la plateforme (`f64::exp`, `f64::hypot`…) viennent de la
//! bibliothèque mathématique du système (glibc sous Linux) ; elles ne sont pas correctement
//! arrondies, et deux versions ou deux processeurs rendent parfois une unité de différence au
//! dernier chiffre. Mesuré en DET (`docs/domaines/serveur/chantiers/DET.md`) : la VM (x86_64,
//! glibc 2.39) et la Pi (aarch64, glibc 2.41) diffèrent sur toutes les fonctions transcendantes
//! `f64` et sur `tan`, `atan2`, `asin`, `acos` en `f32` ; une seule de ces unités, sur la distance
//! d'une bande à son camp, suffit à faire diverger les humains en quelques jours.
//!
//! La crate `libm` (Rust pur, portage de musl, celle qu'utilise la bibliothèque standard pour
//! WebAssembly) fait le même calcul partout : elle rend les mêmes bits sur les deux machines.
//! Sa version est **épinglée** (`=0.2.16`) : une montée peut changer des bits, donc le monde.
//!
//! `powi` passe aussi par ici : la bibliothèque standard ne garantit pas sa précision d'une
//! plateforme à l'autre (le compilateur la déroule, la replie avec le `pow` de la machine qui
//! compile, ou appelle sa propre routine) ; [`puissance_entiere`] écrit l'ordre des
//! multiplications. `sqrt` reste celle de la plateforme : elle est exacte (IEEE 754) partout.
//!
//! Les méthodes portent un suffixe `_p` (« portable ») : une méthode de trait ne peut pas porter
//! le nom d'une méthode propre de `f64`, celle-ci gagnerait. Les méthodes de la plateforme sont
//! interdites dans `core`, `worldgen` et `sim` par clippy (`clippy.toml` de chaque crate) ; une
//! nouvelle crate de la simulation copie ce fichier et la section `[lints.clippy]`.
//!
//! **Features de mesure** (jamais pour un monde que l'on montre) :
//! - `math-glibc` : la façade rend les fonctions de la plateforme, donc l'ancien monde au bit près
//!   (pour vérifier que le passage par la façade n'a rien changé d'autre) ;
//! - `math-double-glibc`, `math-double-libm` : en plus, chaque appel calcule une seconde fois, par
//!   la plateforme ou par `libm`, un résultat jeté. Avec `math-glibc`, la trajectoire reste celle
//!   de l'ancien monde : l'écart de temps entre les deux est le coût de `libm` contre la
//!   plateforme, à trajectoire égale.

// La façade appelle les méthodes de la plateforme sous les features de mesure.
#![allow(clippy::disallowed_methods)]

#[cfg(any(feature = "math-double-glibc", feature = "math-double-libm"))]
use std::hint::black_box;

/// Feature `math-compte` (mesure seulement) : chaque appel est compté par fonction et par lieu
/// d'appel (fichier, ligne), pour savoir où le monde passe son temps en fonctions transcendantes.
#[cfg(feature = "math-compte")]
pub mod compte {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    static COMPTES: Mutex<BTreeMap<(&'static str, &'static str, u32), u64>> =
        Mutex::new(BTreeMap::new());

    #[track_caller]
    pub(super) fn un(fonction: &'static str) {
        let lieu = std::panic::Location::caller();
        let mut c = COMPTES.lock().unwrap();
        *c.entry((fonction, lieu.file(), lieu.line())).or_insert(0) += 1;
    }

    /// Remet les compteurs à zéro (fin de la mise en route d'un banc).
    pub fn remettre() {
        COMPTES.lock().unwrap().clear();
    }

    /// Les comptes, du plus fréquent au moins fréquent : (fonction, fichier, ligne, appels).
    pub fn releve() -> Vec<(&'static str, &'static str, u32, u64)> {
        let mut v: Vec<_> = COMPTES.lock().unwrap().iter().map(|(&(f, fi, l), &n)| (f, fi, l, n)).collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.3));
        v
    }
}

/// Compte un appel sous `math-compte`, rien sinon.
macro_rules! compter {
    ($nom:ident) => {
        #[cfg(feature = "math-compte")]
        compte::un(stringify!($nom));
    };
}

/// Les fonctions transcendantes du monde, calculées par la crate `libm`.
pub trait Portable: Sized {
    /// `√(self² + autre²)` sans débordement intermédiaire.
    fn hypot_p(self, autre: Self) -> Self;
    fn sin_p(self) -> Self;
    fn cos_p(self) -> Self;
    /// Sinus et cosinus, comme `f64::sin_cos` : les deux fonctions séparées (choix figé, il fixe
    /// des bits du monde).
    fn sin_cos_p(self) -> (Self, Self);
    fn tan_p(self) -> Self;
    fn asin_p(self) -> Self;
    fn acos_p(self) -> Self;
    /// Angle de `(autre, self)` : `y.atan2_p(x)`, comme `f64::atan2`.
    fn atan2_p(self, autre: Self) -> Self;
    fn exp_p(self) -> Self;
    /// Logarithme népérien.
    fn ln_p(self) -> Self;
    /// Puissance réelle.
    fn powf_p(self, exposant: Self) -> Self;
    /// Puissance entière ([`puissance_entiere`]).
    fn powi_p(self, n: i32) -> Self;
}

/// Une fonction à un argument : `libm` par défaut, la plateforme sous `math-glibc`, et le calcul
/// jeté des features de mesure.
macro_rules! une {
    ($t:ty, $nom:ident, $plateforme:ident, $libm:path) => {
        #[inline]
        #[cfg_attr(feature = "math-compte", track_caller)]
        fn $nom(self) -> $t {
            compter!($nom);
            #[cfg(feature = "math-double-libm")]
            black_box($libm(black_box(self)));
            #[cfg(feature = "math-double-glibc")]
            black_box(<$t>::$plateforme(black_box(self)));
            #[cfg(feature = "math-glibc")]
            {
                <$t>::$plateforme(self)
            }
            #[cfg(not(feature = "math-glibc"))]
            {
                $libm(self)
            }
        }
    };
}

/// Une fonction à deux arguments, même règle.
macro_rules! deux {
    ($t:ty, $nom:ident, $plateforme:ident, $libm:path) => {
        #[inline]
        #[cfg_attr(feature = "math-compte", track_caller)]
        fn $nom(self, autre: $t) -> $t {
            compter!($nom);
            #[cfg(feature = "math-double-libm")]
            black_box($libm(black_box(self), black_box(autre)));
            #[cfg(feature = "math-double-glibc")]
            black_box(<$t>::$plateforme(black_box(self), black_box(autre)));
            #[cfg(feature = "math-glibc")]
            {
                <$t>::$plateforme(self, autre)
            }
            #[cfg(not(feature = "math-glibc"))]
            {
                $libm(self, autre)
            }
        }
    };
}

/// La puissance entière, mêmes règles ; la version portable est [`puissance_entiere`]. Le calcul
/// jeté garde l'exposant tel quel : presque tous les appels sont des carrés (`powi_p(2)`), que le
/// compilateur déroule en une multiplication ; cacher l'exposant derrière `black_box` forçait la
/// boucle et faisait mesurer un coût que le vrai binaire ne paie pas (DET-2, premier relevé).
macro_rules! puissance {
    ($t:ty) => {
        #[inline]
        #[cfg_attr(feature = "math-compte", track_caller)]
        fn powi_p(self, n: i32) -> $t {
            compter!(powi_p);
            #[cfg(feature = "math-double-libm")]
            black_box(puissance_entiere(black_box(self), n));
            #[cfg(feature = "math-double-glibc")]
            black_box(<$t>::powi(black_box(self), n));
            #[cfg(feature = "math-glibc")]
            {
                <$t>::powi(self, n)
            }
            #[cfg(not(feature = "math-glibc"))]
            {
                puissance_entiere(self, n)
            }
        }
    };
}

impl Portable for f64 {
    deux!(f64, hypot_p, hypot, libm::hypot);
    une!(f64, sin_p, sin, libm::sin);
    une!(f64, cos_p, cos, libm::cos);
    #[inline]
    #[cfg_attr(feature = "math-compte", track_caller)]
    fn sin_cos_p(self) -> (f64, f64) {
        (self.sin_p(), self.cos_p())
    }
    une!(f64, tan_p, tan, libm::tan);
    une!(f64, asin_p, asin, libm::asin);
    une!(f64, acos_p, acos, libm::acos);
    deux!(f64, atan2_p, atan2, libm::atan2);
    une!(f64, exp_p, exp, libm::exp);
    une!(f64, ln_p, ln, libm::log);
    deux!(f64, powf_p, powf, libm::pow);
    puissance!(f64);
}

impl Portable for f32 {
    deux!(f32, hypot_p, hypot, libm::hypotf);
    une!(f32, sin_p, sin, libm::sinf);
    une!(f32, cos_p, cos, libm::cosf);
    #[inline]
    #[cfg_attr(feature = "math-compte", track_caller)]
    fn sin_cos_p(self) -> (f32, f32) {
        (self.sin_p(), self.cos_p())
    }
    une!(f32, tan_p, tan, libm::tanf);
    une!(f32, asin_p, asin, libm::asinf);
    une!(f32, acos_p, acos, libm::acosf);
    deux!(f32, atan2_p, atan2, libm::atan2f);
    une!(f32, exp_p, exp, libm::expf);
    une!(f32, ln_p, ln, libm::logf);
    deux!(f32, powf_p, powf, libm::powf);
    puissance!(f32);
}

/// `x` à la puissance entière `n`, par carrés successifs : les bits de `n` lus du plus faible au
/// plus fort, le résultat multiplié par le carré courant quand le bit vaut 1, l'inverse pris à la
/// fin pour un `n` négatif. Que des multiplications et une division IEEE 754 dans un ordre écrit
/// ici : le même résultat sur toute machine, quel que soit ce que le compilateur fait de `powi`.
#[inline]
pub fn puissance_entiere<T>(x: T, n: i32) -> T
where
    T: Copy + std::ops::Mul<Output = T> + std::ops::Div<Output = T> + Un,
{
    let mut reste = n.unsigned_abs();
    let mut carre = x;
    let mut acc = T::UN;
    while reste > 0 {
        if reste & 1 == 1 {
            acc = acc * carre;
        }
        reste >>= 1;
        if reste > 0 {
            carre = carre * carre;
        }
    }
    if n < 0 { T::UN / acc } else { acc }
}

/// L'élément neutre de la multiplication, pour [`puissance_entiere`].
pub trait Un {
    const UN: Self;
}
impl Un for f64 {
    const UN: f64 = 1.0;
}
impl Un for f32 {
    const UN: f32 = 1.0;
}

#[cfg(test)]
mod tests {
    use super::{Portable, puissance_entiere};

    /// La façade appelle bien la fonction voulue : valeurs connues, à l'arrondi près.
    #[test]
    fn valeurs_connues() {
        assert_eq!(3.0f64.hypot_p(4.0), 5.0);
        assert_eq!(0.0f64.exp_p(), 1.0);
        assert!((1.0f64.exp_p().ln_p() - 1.0).abs() < 1e-15);
        assert!((std::f64::consts::FRAC_PI_2.sin_p() - 1.0).abs() < 1e-15);
        assert!((std::f64::consts::PI.cos_p() + 1.0).abs() < 1e-15);
        assert!((1.0f64.atan2_p(1.0) - std::f64::consts::FRAC_PI_4).abs() < 1e-15);
        assert!((2.0f64.powf_p(0.5) - std::f64::consts::SQRT_2).abs() < 1e-15);
        assert_eq!(3.0f32.hypot_p(4.0), 5.0);
        assert!((1.0f32.atan2_p(1.0) - std::f32::consts::FRAC_PI_4).abs() < 1e-6);
        let (s, c) = 0.5f64.sin_cos_p();
        assert_eq!((s, c), (0.5f64.sin_p(), 0.5f64.cos_p()));
    }

    /// La puissance entière : exacte sur les cas exacts, inverse pour les négatifs, et proche
    /// de `powi` partout.
    #[test]
    fn puissance_entiere_juste() {
        assert_eq!(puissance_entiere(2.0f64, 10), 1024.0);
        assert_eq!(puissance_entiere(2.0f64, -2), 0.25);
        assert_eq!(puissance_entiere(7.5f64, 0), 1.0);
        assert_eq!(puissance_entiere(-3.0f32, 3), -27.0);
        for n in -20..=20 {
            for x in [0.3f64, 0.7, 0.999, 1.0001, 1.7, 12.5] {
                let (a, b) = (puissance_entiere(x, n), x.powi(n));
                assert!(((a - b) / b).abs() < 1e-14, "{x}^{n} : {a} contre {b}");
            }
        }
    }

    /// Les bits rendus par la façade, relevés sur la VM (x86_64) et vérifiés sur la Pi (aarch64) :
    /// ce test passe sur toute machine qui rejoue le monde au bit près. S'il échoue (montée de
    /// `libm`, autre chemin de calcul, autre cible), le monde change.
    #[test]
    #[cfg(not(feature = "math-glibc"))]
    fn bits_figes() {
        let cas: [(f64, u64); 14] = [
            (1.234_567f64.exp_p(), 0x400b_7ec0_328d_9ebe),
            (0.731f64.sin_p(), 0x3fe5_5d19_0883_2d68),
            (2.5f64.ln_p(), 0x3fed_5240_f0e0_e078),
            (1.7f64.powf_p(0.37), 0x3ff3_788d_1216_5aaa),
            (1234.5f64.hypot_p(2270.25), 0x40a4_3060_0708_966d),
            (0.937f64.powi_p(13), 0x3fdb_7748_a00f_3569),
            (0.731f64.cos_p(), 0x3fe7_d300_ae1a_f326),
            (0.731f64.sin_cos_p().0, 0x3fe5_5d19_0883_2d68),
            (0.731f64.sin_cos_p().1, 0x3fe7_d300_ae1a_f326),
            (0.731f64.tan_p(), 0x3fec_b1ee_2f1d_05fe),
            (0.371f64.asin_p(), 0x3fd8_5352_b9a6_9ed6),
            (0.371f64.acos_p(), 0x3ff3_0d26_a5da_8563),
            (0.37f64.atan2_p(-1.3), 0x4006_ea1a_f86a_22fc),
            (1.7f64.powi_p(-5), 0x3fb2_07ad_13f3_a938),
        ];
        for (i, (v, bits)) in cas.into_iter().enumerate() {
            assert_eq!(v.to_bits(), bits, "f64, cas {i} : {v} ({:#x})", v.to_bits());
        }
        let cas32: [(f32, u32); 12] = [
            (1.234_567f32.exp_p(), 0x405b_f602),
            (0.731f32.sin_p(), 0x3f2a_e8c8),
            (0.731f32.cos_p(), 0x3f3e_9805),
            (0.731f32.tan_p(), 0x3f65_8f72),
            (0.371f32.asin_p(), 0x3ec2_9a95),
            (0.371f32.acos_p(), 0x3f98_6935),
            (0.37f32.atan2_p(-1.3), 0x4037_50d8),
            (2.5f32.ln_p(), 0x3f6a_9208),
            (1.7f32.powf_p(0.37), 0x3f9b_c469),
            (1234.5f32.hypot_p(2270.25), 0x4521_8300),
            (0.937f32.powi_p(13), 0x3edb_ba41),
            ((-3.2f32 / 0.7).exp_p(), 0x3c29_7668),
        ];
        for (i, (v, bits)) in cas32.into_iter().enumerate() {
            assert_eq!(v.to_bits(), bits, "f32, cas {i} : {v} ({:#x})", v.to_bits());
        }
    }
}
