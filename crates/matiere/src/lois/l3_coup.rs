//! **L3 — l'énergie d'un coup.** E = ½ m v², m la masse de l'objet tenu (`Objet::masse`). Vitesse
//! d'un percuteur tenu à la main : 4,3 m/s (tailleur intermédiaire, Bril, cité par Li 2025) à
//! 9,0 m/s (tailleur expérimenté, Dapena 2006). Sources lues (`SOURCES.md`, passes 8-9).

/// Vitesse d'un coup porté à la main, m/s : bas et haut de la fourchette sourcée.
pub const VITESSE_COUP_MIN: f64 = 4.28;
pub const VITESSE_COUP_MAX: f64 = 9.0;

/// Énergie cinétique d'un objet de masse `masse_kg` lancé à `vitesse_m_s`, J.
pub fn energie(masse_kg: f64, vitesse_m_s: f64) -> f64 {
    0.5 * masse_kg * vitesse_m_s * vitesse_m_s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_coup_de_taille_de_dapena() {
        // Dapena 2006 : percuteur de 0,625 kg, 8,3 à 9,0 m/s, énergie publiée 21,5 à 25,3 J.
        let (bas, haut) = (energie(0.625, 8.3), energie(0.625, 9.0));
        assert!((bas - 21.5).abs() < 0.1, "{bas}");
        assert!((haut - 25.3).abs() < 0.1, "{haut}");
    }
}
