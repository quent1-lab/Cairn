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

pub const BOSQUETS: u8 = 8;

static BITS: AtomicU8 = AtomicU8::new(0);

pub fn set(bits: u8) {
    BITS.store(bits, Ordering::Relaxed);
}

pub fn on(bit: u8) -> bool {
    BITS.load(Ordering::Relaxed) & bit != 0
}

