//! **L11 — la chauffe change l'ocre.** La goethite (ocre jaune) devient hématite (rouge) entre 250
//! et 350 °C (doi:10.1007/s10973-010-0756-2, seconde main ; `SOURCES.md`, passe 2 ; fait **F5**). La
//! loi rend la part transformée, de 0 à la borne basse à 1 à la borne haute de la transformation du
//! matériau, en rampe : un seuil physique sourcé, sans saut (C9). Elle ne sert aucun besoin de la
//! version 1 (débat des seuils, second tour, point 6) ; elle est rapportée.

/// La part de la matière transformée après une chauffe à `chauffe_max_c`, pour une transformation
/// entre `bas_c` et `haut_c`.
pub fn part_transformee(chauffe_max_c: f64, bas_c: f64, haut_c: f64) -> f64 {
    ((chauffe_max_c - bas_c) / (haut_c - bas_c)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f5_l_ocre_jaune_rougit_entre_250_et_350() {
        assert_eq!(part_transformee(200.0, 250.0, 350.0), 0.0);
        assert_eq!(part_transformee(400.0, 250.0, 350.0), 1.0);
        assert!((part_transformee(300.0, 250.0, 350.0) - 0.5).abs() < 1e-12);
        // Pas de saut au bord.
        assert!(part_transformee(250.5, 250.0, 350.0) < 0.01);
    }
}
