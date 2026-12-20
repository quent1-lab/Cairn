//! L'**anomalie de température** (chantier ANO, BRIEF §2.5) : l'écart du jour
//! à la saison moyenne, qui fait qu'un hiver n'est jamais le même que le
//! précédent.
//!
//! Champ sans unité, centré réduit, **pur** de (seed, position, jour) comme la
//! saison : pas d'état, lisible partout sans avoir simulé le passé. Le climat
//! ([`crate::climate::Climate`]) le multiplie par un écart-type en °C.
//!
//! - **Temps** : deux bruits rouges, d'après les séries réelles
//!   (Angleterre centrale au jour, 1901-2000 ; `docs/domaines/monde/SOURCES.md`) :
//!   une composante rapide (le temps qu'il fait, τ ≈ 3,5 j) qui porte ~93 % de
//!   la variance, et une lente (le mois doux ou dur, τ ≈ 45 j). Presque aucune
//!   mémoire d'une année à l'autre, comme dans le réel.
//! - **Espace** : un tirage par nœud d'une grille de 1 600 km, interpolé : la
//!   corrélation tombe à 0,5 vers 1 200 km (Hansen & Lebedeff 1987 ; nos
//!   séries : 1 000-1 400 km). Deux clans voisins vivent la même année.

use cairn_core::Portable;

use std::cell::RefCell;
use std::collections::HashMap;

use cairn_core::{Pcg32, WorldSeed, km_to_tiles, splitmix64};

/// Pas de la grille des nœuds. Avec l'interpolation bilinéaire normalisée, la
/// corrélation vaut 0,5 à ~0,75 pas (mesuré par le test), soit ~1 200 km.
pub const NODE_SPACING_TILES: f64 = km_to_tiles(1600.0);
/// Mémoire de la composante rapide (jours) : autocorrélation du jour réelle
/// 0,80 à 1 j, 0,27 à 5 j.
pub const FAST_TAU_DAYS: f64 = 3.5;
/// Mémoire de la composante lente (jours) : autocorrélation mensuelle réelle
/// 0,22-0,37 à 1 mois, traîne du jour 0,03-0,05 jusqu'à 60 j.
pub const SLOW_TAU_DAYS: f64 = 45.0;
/// Part de la variance portée par la composante lente (fourchette 0,05-0,10).
pub const SLOW_SHARE: f64 = 0.07;

/// Jours passés pris en compte pour la rapide : ρ^25 ≈ 8·10⁻⁴.
const FAST_MEMORY_DAYS: i64 = 25;
/// La lente est tirée tous les 5 jours puis interpolée (τ ≫ 5 j).
const SLOW_STEP_DAYS: i64 = 5;
/// Pas passés pris en compte pour la lente : 300 j, ρ^60 ≈ 1,3·10⁻³.
const SLOW_MEMORY_STEPS: i64 = 60;
/// Au-delà, le cache est vidé (les valeurs sont pures : vider ne change rien).
const CACHE_MAX: usize = 1 << 16;

const FAST: u64 = 1;
const SLOW: u64 = 2;

thread_local! {
    static CACHE: RefCell<HashMap<(u64, i64, i64, i64), f64>> = RefCell::new(HashMap::new());
}

/// Un tirage gaussien centré réduit (Box-Muller).
fn gauss(rng: &mut Pcg32) -> f64 {
    let u1 = rng.next_f64().max(1e-12);
    let u2 = rng.next_f64();
    (-2.0 * u1.ln_p()).sqrt() * (std::f64::consts::TAU * u2).cos_p()
}

fn node_base(base: u64, ix: i64, iy: i64, comp: u64) -> u64 {
    splitmix64(base ^ splitmix64(ix as u64 ^ splitmix64(iy as u64 ^ splitmix64(comp))))
}

/// Bruit rouge stationnaire (AR(1) de pas 1, variance 1), noyau tronqué.
fn red(seed: u64, index: i64, rho: f64, memory: i64) -> f64 {
    let scale = (1.0 - rho * rho).sqrt();
    let mut sum = 0.0;
    let mut weight = scale;
    for k in 0..=memory {
        let mut rng = Pcg32::new(seed, (index - k) as u64);
        sum += weight * gauss(&mut rng);
        weight *= rho;
    }
    sum
}

/// Valeur centrée réduite d'un nœud un jour donné.
fn node_value(base: u64, ix: i64, iy: i64, day: i64) -> f64 {
    let key = (base, ix, iy, day);
    if let Some(v) = CACHE.with(|c| c.borrow().get(&key).copied()) {
        return v;
    }
    let fast_rho = (-1.0 / FAST_TAU_DAYS).exp_p();
    let fast = red(node_base(base, ix, iy, FAST), day, fast_rho, FAST_MEMORY_DAYS);
    let slow_rho = (-(SLOW_STEP_DAYS as f64) / SLOW_TAU_DAYS).exp_p();
    let k0 = day.div_euclid(SLOW_STEP_DAYS);
    let f = day.rem_euclid(SLOW_STEP_DAYS) as f64 / SLOW_STEP_DAYS as f64;
    let sb = node_base(base, ix, iy, SLOW);
    let (a, b) = (red(sb, k0, slow_rho, SLOW_MEMORY_STEPS), red(sb, k0 + 1, slow_rho, SLOW_MEMORY_STEPS));
    // L'interpolation linéaire entre deux pas corrélés réduit la variance :
    // on la rend à 1, exactement.
    let var = (1.0 - f) * (1.0 - f) + f * f + 2.0 * f * (1.0 - f) * slow_rho;
    let slow = ((1.0 - f) * a + f * b) / var.sqrt();
    let v = (1.0 - SLOW_SHARE).sqrt() * fast + SLOW_SHARE.sqrt() * slow;
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= CACHE_MAX {
            c.clear();
        }
        c.insert(key, v);
    });
    v
}

/// L'anomalie centrée réduite au point (x, y) le jour `day` (jours depuis
/// l'origine du monde ; négatif permis : le temps qu'il faisait avant).
pub fn unit(seed: WorldSeed, x: f64, y: f64, day: i64) -> f64 {
    let base = seed.derive(crate::salt::ANOMALY);
    let (gx, gy) = (x / NODE_SPACING_TILES, y / NODE_SPACING_TILES);
    let (ix, iy) = (gx.floor() as i64, gy.floor() as i64);
    let (fx, fy) = (gx - gx.floor(), gy - gy.floor());
    let w = [(1.0 - fx) * (1.0 - fy), fx * (1.0 - fy), (1.0 - fx) * fy, fx * fy];
    let n = [(ix, iy), (ix + 1, iy), (ix, iy + 1), (ix + 1, iy + 1)];
    let mut sum = 0.0;
    let mut norm = 0.0;
    for (w, (nx, ny)) in w.iter().zip(n) {
        if *w > 0.0 {
            sum += w * node_value(base, nx, ny, day);
        }
        norm += w * w;
    }
    // Normaliser par √Σw² garde la variance à 1 partout (sinon le milieu
    // d'une maille varierait moitié moins que ses coins).
    sum / norm.sqrt()
}

/// Rayon de la Terre (km) : l'équivalence d'échelle du globe (SEC) ramène les
/// longueurs de la Terre × R / R_Terre.
pub const EARTH_RADIUS_KM: f64 = 6371.0;

/// Sur le globe, le pas du réseau des nœuds, en rayons : celui du plan ramené
/// par l'équivalence d'échelle (1 600 km sur la Terre ; ≈ 77 km au rayon de
/// Cairn). Chantier ANO-g.
pub const SPHERE_NODE_SPACING_RADII: f64 = 1600.0 / EARTH_RADIUS_KM;

/// Étiquette des nœuds du réseau 3D, pour qu'ils ne retombent pas sur ceux du plan.
const SPHERE: u64 = 3;

/// L'anomalie centrée réduite au point `p` de la sphère unité le jour `day`
/// (globe, chantier ANO-g). Les nœuds forment un réseau cubique **en 3D** de pas
/// [`SPHERE_NODE_SPACING_RADII`], interpolé en trilinéaire et normalisé par
/// √Σw² comme sur le plan : le champ ne connaît pas les faces du cube, il n'a
/// pas de couture ; deux points proches de la sphère sont proches dans l'espace.
pub fn unit_on_sphere(seed: WorldSeed, p: [f64; 3], day: i64) -> f64 {
    let base = seed.derive(crate::salt::ANOMALY);
    let g = p.map(|c| c / SPHERE_NODE_SPACING_RADII);
    let i = g.map(|c| c.floor() as i64);
    let f = [g[0] - g[0].floor(), g[1] - g[1].floor(), g[2] - g[2].floor()];
    let mut sum = 0.0;
    let mut norm = 0.0;
    for corner in 0..8 {
        let mut w = 1.0;
        let mut n = i;
        for k in 0..3 {
            if corner >> k & 1 == 1 {
                w *= f[k];
                n[k] += 1;
            } else {
                w *= 1.0 - f[k];
            }
        }
        if w > 0.0 {
            // La troisième coordonnée entre dans la graine du nœud.
            let b = splitmix64(base ^ splitmix64(SPHERE ^ splitmix64(n[2] as u64)));
            sum += w * node_value(b, n[0], n[1], day);
        }
        norm += w * w;
    }
    sum / norm.sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::DAYS_PER_YEAR;

    fn corr(a: &[f64], b: &[f64]) -> f64 {
        let n = a.len() as f64;
        let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
        let cov: f64 = a.iter().zip(b).map(|(x, y)| (x - ma) * (y - mb)).sum();
        let va: f64 = a.iter().map(|x| (x - ma).powi_p(2)).sum();
        let vb: f64 = b.iter().map(|y| (y - mb).powi_p(2)).sum();
        cov / (va * vb).sqrt()
    }

    fn series(seed: u64, x: f64, y: f64, days: i64) -> Vec<f64> {
        (0..days).map(|d| unit(WorldSeed(seed), x, y, d)).collect()
    }

    #[test]
    fn centree_reduite() {
        let mut all = Vec::new();
        for s in 0..8 {
            all.extend(series(s, 1234.5 * s as f64, 777.0 * s as f64, 3600));
        }
        let n = all.len() as f64;
        let m = all.iter().sum::<f64>() / n;
        let sd = (all.iter().map(|v| (v - m).powi_p(2)).sum::<f64>() / n).sqrt();
        assert!(m.abs() < 0.08, "moyenne {m}");
        assert!((0.9..1.1).contains(&sd), "écart-type {sd}");
    }

    /// La forme réelle (Angleterre centrale, 1901-2000) : 0,80 · 0,27 · 0,13 ·
    /// 0,05 à 1, 5, 10, 30 jours ; 0 à un an.
    #[test]
    fn la_memoire_suit_le_reel() {
        let mut acs = [0.0; 5];
        let lags = [1usize, 5, 10, 30, DAYS_PER_YEAR as usize];
        let seeds = 8;
        for s in 0..seeds {
            let v = series(100 + s, 5000.0, 9000.0, 7200);
            for (i, &l) in lags.iter().enumerate() {
                acs[i] += corr(&v[..v.len() - l], &v[l..]) / seeds as f64;
            }
        }
        let want = [(0.70, 0.85), (0.18, 0.36), (0.06, 0.20), (0.0, 0.10), (-0.06, 0.06)];
        for ((ac, (lo, hi)), l) in acs.iter().zip(want).zip(lags) {
            assert!((lo..hi).contains(ac), "lag {l} j : {ac:.3} hors [{lo}, {hi}]");
        }
    }

    /// Corrélation 0,5 vers 1 000-1 400 km (Hansen & Lebedeff : 1 200 km).
    #[test]
    fn deux_lieux_a_1200_km_se_ressemblent_a_moitie() {
        let d = km_to_tiles(1200.0);
        let mut r = 0.0;
        let n = 24;
        for i in 0..n {
            let a = i as f64 * 0.7;
            let (x, y) = (i as f64 * 517_000.0, i as f64 * 311_000.0);
            let s1 = series(7, x, y, 720);
            let s2 = series(7, x + d * a.cos_p(), y + d * a.sin_p(), 720);
            r += corr(&s1, &s2) / n as f64;
        }
        assert!((0.35..0.65).contains(&r), "corrélation à 1 200 km : {r:.3}");
    }

    #[test]
    fn pure_et_continue() {
        let a = unit(WorldSeed(3), 10.0, 20.0, 400);
        CACHE.with(|c| c.borrow_mut().clear());
        assert_eq!(a.to_bits(), unit(WorldSeed(3), 10.0, 20.0, 400).to_bits());
        // Un pas d'une tuile ne change presque rien.
        let b = unit(WorldSeed(3), 11.0, 20.0, 400);
        assert!((a - b).abs() < 1e-3);
        // Le passé existe.
        assert!(unit(WorldSeed(3), 10.0, 20.0, -50).is_finite());
    }
}
