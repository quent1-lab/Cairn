//! **L12 — le brai de bouleau.** L'écorce de bouleau chauffée donne un brai sans récipient (Kozowyk
//! et al. 2017, lu en partie ; `SOURCES.md`, passe 2 ; fait **F3**) : ≈ 1,0 g pour 100 g d'écorce en
//! monticule de cendres (2,4 g en fosse, 9,6 g sur structure surélevée), l'écorce restant vers 450 °C
//! ou moins. En tube scellé, un brai utilisable n'apparaît qu'à 350 et 400 °C, sur 250 à 500 °C testés
//! (seconde main).
//!
//! La loi rend la masse de brai d'une chauffe directe (le monticule de cendres, sans structure : la
//! version 1 n'a ni fosse ni structure) : 1,0 g pour 100 g d'écorce dans la fenêtre 350-400 °C, en
//! rampe de 300 à 350 °C et de 400 à 450 °C (les points voisins ne donnent rien d'utilisable ; la forme
//! exacte entre deux points n'est pas mesurée). Elle ne sert aucun besoin de la version 1 (« lier »
//! n'a pas de loi) ; elle est rapportée.

/// Rendement en brai d'une chauffe sans structure, g pour 100 g d'écorce (monticule de cendres).
pub const RENDEMENT_MONTICULE: f64 = 1.0;

/// La masse de brai (g) que donnent `ecorce_g` grammes d'écorce chauffés à `chauffe_max_c`.
pub fn brai_g(ecorce_g: f64, chauffe_max_c: f64) -> f64 {
    let montee = ((chauffe_max_c - 300.0) / 50.0).clamp(0.0, 1.0);
    let descente = ((450.0 - chauffe_max_c) / 50.0).clamp(0.0, 1.0);
    ecorce_g * RENDEMENT_MONTICULE / 100.0 * montee.min(descente)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f3_le_brai_vient_sans_recipient_dans_sa_fenetre() {
        assert!((brai_g(100.0, 375.0) - 1.0).abs() < 1e-12);
        assert_eq!(brai_g(100.0, 250.0), 0.0);
        assert_eq!(brai_g(100.0, 500.0), 0.0);
        assert!((brai_g(100.0, 325.0) - 0.5).abs() < 1e-12);
        assert!((brai_g(100.0, 425.0) - 0.5).abs() < 1e-12);
    }
}
