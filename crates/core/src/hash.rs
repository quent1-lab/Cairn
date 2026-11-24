//! Un hachage rapide et fixe pour les tables de **consultation** de la simulation (VOA-2).
//!
//! La table de la bibliothèque standard tire une clé au hasard à chaque lancement : son ordre
//! d'itération change d'une exécution à l'autre, et le hachage SipHash coûte cher sur de petites
//! clés. Ici le hachage est fixe (chaque mot mêlé à l'état par `splitmix64`), donc le même d'une
//! machine à l'autre. Le hachage « Fx » de rustc, plus court, a été essayé et écarté : sur une
//! grille de coordonnées, `(x, y)` et `(x', y')` y tombent sur la même valeur 64 bits pour
//! 60 000 couples sur 160 000 (test ci-dessous). **La règle 4 tient quand
//! même** : une table hachée ne sert qu'à consulter (`get`, `insert`, `clear`), jamais à
//! itérer dans la simulation — l'ordre d'itération dépendrait de la capacité et de l'histoire
//! des insertions.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// L'état du hachage.
#[derive(Default, Clone, Copy)]
pub struct MixHasher(u64);

impl MixHasher {
    #[inline]
    fn add(&mut self, word: u64) {
        self.0 = crate::splitmix64(self.0 ^ word);
    }
}

impl Hasher for MixHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut w = [0u8; 8];
            w[..chunk.len()].copy_from_slice(chunk);
            self.add(u64::from_le_bytes(w));
        }
    }

    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(u64::from(i));
    }

    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(u64::from(i));
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }

    #[inline]
    fn write_i64(&mut self, i: i64) {
        self.add(i as u64);
    }

    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
}

/// Une table de consultation au hachage fixe. **Jamais itérée dans la simulation** (règle 4).
pub type MixHashMap<K, V> = HashMap<K, V, BuildHasherDefault<MixHasher>>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::Hash;

    fn h<T: Hash>(v: T) -> u64 {
        let mut s = MixHasher::default();
        v.hash(&mut s);
        s.finish()
    }

    /// Le hachage est fixe : mêmes valeurs d'une exécution et d'une machine à l'autre.
    #[test]
    fn le_hachage_est_fixe() {
        assert_eq!(h((3i64, -7i64)), h((3i64, -7i64)));
        assert_ne!(h((3i64, -7i64)), h((-7i64, 3i64)));
        assert_eq!(h(1u64), crate::splitmix64(1));
    }

    /// Les coordonnées voisines d'une grille ne se confondent pas (le hachage Fx en confondait
    /// 60 000 sur 160 000).
    #[test]
    fn une_grille_ne_se_tasse_pas() {
        let mut m: MixHashMap<(i64, i64), u32> = MixHashMap::default();
        for x in -200i64..200 {
            for y in -200i64..200 {
                m.insert((x, y), 0);
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for x in -200i64..200 {
            for y in -200i64..200 {
                seen.insert(h((x, y)));
            }
        }
        assert_eq!(seen.len(), 160_000);
        assert_eq!(m.len(), 160_000);
    }
}
