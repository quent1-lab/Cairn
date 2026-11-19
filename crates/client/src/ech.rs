//! ECH : variantes d'échelle de la vue isométrique, à comparer en captures
//! (`?ech=<bits>` dans le navigateur, `CAIRN_ECH=<bits>` pour `iso_preview`).
//! **Provisoire** : une fois la variante choisie, ses valeurs deviennent les
//! constantes et ce module disparaît.
//!
//! Bits : 1 herbe, rochers et buissons à leur taille réelle ; 2 projection
//! vraie (hauteurs et largeurs à l'échelle de la caméra à 30°) ; 4 sol sans
//! grille de 2 m (taches de quelques dizaines de mètres) ; 8 décor en
//! bosquets et trouées (même densité moyenne).

use std::sync::atomic::{AtomicU8, Ordering};

pub const HERBE: u8 = 1;
pub const PROJ: u8 = 2;
pub const SOL: u8 = 4;
pub const BOSQUETS: u8 = 8;

static BITS: AtomicU8 = AtomicU8::new(0);

pub fn set(bits: u8) {
    BITS.store(bits, Ordering::Relaxed);
}

pub fn on(bit: u8) -> bool {
    BITS.load(Ordering::Relaxed) & bit != 0
}

/// Pixels par mètre de hauteur, pour une tuile de `tw` px.
pub fn px_per_m_up(tw: f64) -> f64 {
    // Caméra à 30° : une hauteur vaut cos 30° × l'échelle horizontale
    // (tw / 2√2 par mètre) = 0,306 tw ; l'ancien choix était tw / 4.
    if on(PROJ) { tw * 0.306 } else { tw / 4.0 }
}

/// Pixels par mètre de largeur à l'écran (parallèle à l'écran).
pub fn px_per_m_across(tw: f64) -> f64 {
    if on(PROJ) { tw * 0.354 } else { tw / 4.0 }
}

/// Bruit de valeur lissé, entre 0 et 1, de maille `cell` tuiles : fixe dans
/// le monde (hachage des nœuds), interpolé en douceur.
pub fn smooth_noise(x: f64, y: f64, cell: f64, salt: u64) -> f64 {
    let (fx, fy) = (x / cell, y / cell);
    let (ix, iy) = (fx.floor() as i64, fy.floor() as i64);
    let (tx, ty) = (fx - ix as f64, fy - iy as f64);
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let n = |i: i64, j: i64| {
        let mut h = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ salt;
        h ^= h >> 33;
        h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
        h ^= h >> 33;
        (h & 0xFFFF) as f64 / 65535.0
    };
    let (a, b, c, d) = (n(ix, iy), n(ix + 1, iy), n(ix, iy + 1), n(ix + 1, iy + 1));
    let top = a + (b - a) * s(tx);
    let bot = c + (d - c) * s(tx);
    top + (bot - top) * s(ty)
}
