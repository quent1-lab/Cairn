//! **L8 — le feu chauffe.** Un feu de bois a une puissance Q = débit de bois × pouvoir calorifique.
//! Mesure : feu à trois pierres, 0,60 ± 0,18 MJ/min consommés, bois à 16,9 MJ/kg (Robinson, lu ;
//! `SOURCES.md`, passe 9), soit 10 ± 3 kW et ≈ 2,1 kg de bois par heure. Une part χ de la puissance
//! part en rayonnement, 0,12 à 0,30 selon le combustible (Tihay, Tewarson, seconde main ; passe 10).
//! Vue d'assez loin, la flamme est une source ponctuelle : le flux reçu à r mètres vaut
//! q = χ Q / (4 π r²).
//!
//! Un feu dure tant qu'il a du bois : la masse de bois divisée par le débit. L'entretenir, c'est y
//! remettre du bois ; le transporter n'a pas de loi en version 1 (`J1-registre.md` §2 bis).
//! **Domaine** : r ≥ 1 m (en deçà, la flamme n'est plus un point) ; hors domaine, la loi se prolonge
//! et le dit.

/// Débit de bois d'un feu de cuisine à trois pierres, kg/h (bas, centre, haut) : (0,60 ± 0,18) MJ/min
/// ÷ 16,9 MJ/kg × 60.
pub const DEBIT_BOIS_KG_H: (f64, f64, f64) = (0.42 * 60.0 / 16.9, 0.60 * 60.0 / 16.9, 0.78 * 60.0 / 16.9);
/// Part rayonnée de la puissance d'un feu de végétation (bas, haut).
pub const PART_RAYONNEE: (f64, f64) = (0.124, 0.298);

/// La puissance d'un feu, W.
pub fn puissance_w(debit_kg_h: f64, pouvoir_mj_kg: f64) -> f64 {
    debit_kg_h * pouvoir_mj_kg * 1e6 / 3600.0
}

/// Le flux rayonné reçu à `distance_m` d'un feu de puissance `puissance_w`, W/m², et si la distance
/// est hors du domaine de la source ponctuelle.
pub fn flux_recu(puissance_w: f64, part_rayonnee: f64, distance_m: f64) -> (f64, bool) {
    let q = part_rayonnee * puissance_w / (4.0 * std::f64::consts::PI * distance_m * distance_m);
    (q, distance_m < 1.0)
}

/// La durée d'un feu nourri de `bois_kg`, heures.
pub fn duree_h(bois_kg: f64, debit_kg_h: f64) -> f64 {
    bois_kg / debit_kg_h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_feu_a_trois_pierres_fait_dix_kilowatts() {
        let q = puissance_w(DEBIT_BOIS_KG_H.1, 16.9);
        assert!((q - 10_000.0).abs() < 1.0, "{q} W");
        assert!((DEBIT_BOIS_KG_H.1 - 2.13).abs() < 0.01);
        assert!((puissance_w(DEBIT_BOIS_KG_H.0, 16.9) - 7_000.0).abs() < 1.0);
    }

    #[test]
    fn le_flux_du_registre_a_un_et_deux_metres() {
        // Registre, B4 : un feu de 10 kW donne 95-240 W/m² à 1 m, 24-60 W/m² à 2 m.
        let (bas1, _) = flux_recu(10_000.0, PART_RAYONNEE.0, 1.0);
        let (haut1, _) = flux_recu(10_000.0, PART_RAYONNEE.1, 1.0);
        let (bas2, _) = flux_recu(10_000.0, PART_RAYONNEE.0, 2.0);
        let (haut2, hors2) = flux_recu(10_000.0, PART_RAYONNEE.1, 2.0);
        assert!((bas1 - 98.7).abs() < 1.0 && (haut1 - 237.1).abs() < 1.0, "{bas1} {haut1}");
        assert!((bas2 - 24.7).abs() < 0.5 && (haut2 - 59.3).abs() < 0.5 && !hors2, "{bas2} {haut2}");
    }

    #[test]
    fn trop_pres_la_flamme_n_est_plus_un_point() {
        let (q, hors) = flux_recu(10_000.0, 0.2, 0.5);
        assert!(hors && q > flux_recu(10_000.0, 0.2, 1.0).0);
    }

    #[test]
    fn un_feu_dure_tant_qu_il_a_du_bois() {
        assert!((duree_h(5.0, DEBIT_BOIS_KG_H.1) - 5.0 / (36.0 / 16.9)).abs() < 1e-12);
        assert!(duree_h(10.0, 2.0) > duree_h(5.0, 2.0));
    }
}
