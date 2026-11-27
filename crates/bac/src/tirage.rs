//! Les tirages indexés (`J1-nuls.md` §1) : aucun flux consommé dans l'ordre. Chaque nombre dépend de
//! la graine, de l'usage, de la run (pour les témoins), de l'humain, de son numéro d'essai et du rang
//! du tirage dans cet usage. La physique et l'observation d'un même essai tirent donc les mêmes nombres
//! dans le modèle et ses témoins.

use cairn_core::splitmix64;

/// L'usage d'un tirage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Usage {
    Choix,
    Physique,
    Observation,
    Transmission,
    Monde,
    Temps,
}

/// Un nombre dans [0, 1).
pub fn u(graine: u64, usage: Usage, run: u64, humain: u64, essai: u64, k: u64) -> f64 {
    let h = |x: u64, sel: u64| splitmix64(x.wrapping_add(sel.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    let x = splitmix64(
        graine ^ h(usage as u64, 1) ^ h(if usage == Usage::Choix { run } else { 0 }, 2) ^ h(humain, 3) ^ h(essai, 4) ^ h(k, 5),
    );
    (x >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

/// Un écart réduit approché (somme de 12 uniformes moins 6, Irwin-Hall) : pas de fonction
/// transcendante, donc les mêmes bits sur toute machine.
pub fn normal(mut tire: impl FnMut(u64) -> f64) -> f64 {
    (0..12).map(&mut tire).sum::<f64>() - 6.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_tirages_sont_indexes() {
        let a = u(42, Usage::Physique, 0, 3, 17, 0);
        assert_eq!(a.to_bits(), u(42, Usage::Physique, 0, 3, 17, 0).to_bits());
        assert_ne!(a, u(42, Usage::Physique, 0, 3, 17, 1));
        assert_ne!(a, u(42, Usage::Observation, 0, 3, 17, 0));
        assert!((0.0..1.0).contains(&a));
        // La run d'un témoin ne change que les tirages du choix.
        assert_eq!(u(42, Usage::Physique, 5, 3, 17, 0).to_bits(), a.to_bits());
        assert_ne!(u(42, Usage::Choix, 5, 3, 17, 0), u(42, Usage::Choix, 0, 3, 17, 0));
    }

    #[test]
    fn l_ecart_reduit_est_centre() {
        let n = 20_000u64;
        let m: f64 = (0..n).map(|i| normal(|k| u(7, Usage::Observation, 0, i, 0, k))).sum::<f64>() / n as f64;
        assert!(m.abs() < 0.03, "{m}");
    }
}
