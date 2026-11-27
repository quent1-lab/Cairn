//! **L9 — le feu naturel.** Les départs de feu par an sur une aire valent la densité de foudre ×
//! l'aire × l'efficacité d'allumage du couvert (Palouse, Fire Ecology 2019, lu ; `SOURCES.md`,
//! passe 8) : 0,94 impact/km²/an ; 0,3 (cultures), 1,1 (arbustes), 2,4 (forêt) feux pour 1 000
//! impacts. Prairie et steppe : non mesurées, la fourchette entière aux deux bouts (Tasmanie 2,4 et
//! Catalogne ≈ 1, seconde main, y tombent). C'est une loi de la nature, pas un taux posé.

/// Densité de foudre nuage-sol de la Palouse, impacts/km²/an (1992-2015).
pub const DENSITE_FOUDRE_PALOUSE: f64 = 0.94;
/// Efficacité d'allumage, feux pour 1 000 impacts : bas (cultures) et haut (forêt) de la Palouse.
pub const EFFICACITE_ALLUMAGE: (f64, f64) = (0.3, 2.4);

/// Les départs de feu attendus par an sur `aire_km2`.
pub fn departs_par_an(aire_km2: f64, densite_km2_an: f64, efficacite_pour_1000: f64) -> f64 {
    aire_km2 * densite_km2_an * efficacite_pour_1000 / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_palouse_retrouve_ses_feux() {
        // 0,93 feu par 1 000 km² et par an, toutes végétations : une efficacité moyenne de ≈ 1,0.
        let f = departs_par_an(1000.0, DENSITE_FOUDRE_PALOUSE, 0.93 / 0.94);
        assert!((f - 0.93).abs() < 1e-9);
    }

    #[test]
    fn l_aire_d_une_bande_aux_deux_bouts() {
        // Débat des seuils, second tour, point 5 : sur 210 km², 0,06 à 0,47 départ par an.
        let bas = departs_par_an(210.0, DENSITE_FOUDRE_PALOUSE, EFFICACITE_ALLUMAGE.0);
        let haut = departs_par_an(210.0, DENSITE_FOUDRE_PALOUSE, EFFICACITE_ALLUMAGE.1);
        assert!((bas - 0.059).abs() < 0.001 && (haut - 0.474).abs() < 0.001, "{bas} {haut}");
    }
}
