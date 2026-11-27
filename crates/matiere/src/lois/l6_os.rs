//! **L6 — briser un os pour la moelle.** Le juge de B3 se compte en coups : un humérus de cerf
//! s'ouvre en 1 à 4 coups (moyenne 2 ; 73 coups pour 36 os), un radius en 2 à 15 (moyenne 6 ; 226
//! pour 38), percuteur de 0,61-0,70 kg, os décharnés sur enclume, opérateurs entraînés (Pickering et
//! Egeland 2006, lu ; `SOURCES.md`, passe 8).
//!
//! **Hypothèse de pont** (registre, L6) : le coup de bris de Pickering vaut le coup de taille de
//! Dapena 2006, soit 21,5 à 28,3 J (L3 avec 0,61-0,70 kg à 8,3-9,0 m/s). Un coup compte en
//! proportion de son énergie (Σ E / e_ref), **sans plafond** (règle 10 : un coup assez fort brise un
//! os d'un seul impact) ; un coup au-dessus de 28,3 J sort du domaine du pont et le dit (relecture de
//! la session sim). En v1, L3 borne un coup à la main vers 28 J : les deux lectures concordent. Trois contrôles
//! indirects donnent le même ordre : fémur de porc en flexion lente, ½ F δ ≈ 16 J ; col du fémur
//! humain en chute, 11 à 39 J.

/// Énergie d'un coup de bris de référence, J (bas et haut du pont).
pub const ENERGIE_COUP_REF_J: (f64, f64) = (21.5, 28.3);

/// Le juge de B3 : le nombre de coups de référence qui ouvre un os, (bas, moyenne, haut).
pub const COUPS_HUMERUS: (f64, f64, f64) = (1.0, 2.0, 4.0);
pub const COUPS_RADIUS: (f64, f64, f64) = (2.0, 6.0, 15.0);

/// Ce que fait une suite de coups à un os.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bris {
    /// Le nombre de coups de référence équivalent.
    pub equivalents: f64,
    pub cede: bool,
    /// Un coup au moins dépasse la borne haute du pont.
    pub hors_domaine: bool,
}

/// Une suite de coups d'énergies données (J), pour un coup de référence de `e_ref` J, sur un os dont
/// le juge est `requis` coups de référence.
pub fn bris(energies_j: &[f64], e_ref: f64, requis: f64) -> Bris {
    let equivalents: f64 = energies_j.iter().map(|e| e / e_ref).sum();
    Bris { equivalents, cede: equivalents >= requis, hors_domaine: energies_j.iter().any(|e| *e > ENERGIE_COUP_REF_J.1) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lois::l3_coup::energie;

    #[test]
    fn pickering_un_humerus_s_ouvre_en_deux_coups_moyens() {
        // Coups au percuteur de Pickering (0,61 à 0,70 kg) à la vitesse de Dapena : l'humérus moyen
        // s'ouvre au deuxième, pas au premier ; le radius moyen au sixième.
        for (m, v) in [(0.611, 8.3), (0.698, 9.0)] {
            let e = energie(m, v);
            assert!((ENERGIE_COUP_REF_J.0 - 0.5..=ENERGIE_COUP_REF_J.1 + 0.5).contains(&e), "{e} J");
            assert!(!bris(&[e], e, COUPS_HUMERUS.1).cede && bris(&[e, e], e, COUPS_HUMERUS.1).cede);
            assert!(!bris(&[e; 5], e, COUPS_RADIUS.1).cede && bris(&[e; 6], e, COUPS_RADIUS.1).cede);
            assert!(!bris(&[e; 6], e, COUPS_RADIUS.1).hors_domaine);
        }
    }

    #[test]
    fn un_coup_faible_ne_compte_qu_en_proportion() {
        let e_ref = 25.0;
        assert!((bris(&[2.5; 10], e_ref, 1.0).equivalents - 1.0).abs() < 1e-12);
        assert!(!bris(&[12.0, 12.0, 12.0], e_ref, 2.0).cede && bris(&[12.5; 4], e_ref, 2.0).cede);
    }

    #[test]
    fn un_coup_deux_fois_plus_fort_compte_pour_deux_et_sort_du_domaine() {
        let e_ref = 25.0;
        let b = bris(&[2.0 * e_ref], e_ref, COUPS_HUMERUS.1);
        assert!((b.equivalents - 2.0).abs() < 1e-12 && b.cede && b.hors_domaine, "{b:?}");
    }

    #[test]
    fn les_controles_indirects_sont_du_meme_ordre() {
        // Le coup de référence (21,5-28,3 J) tombe dans l'énergie de rupture du col du fémur (11-39 J)
        // et vaut 1 à 2 fois l'énergie de flexion lente d'un fémur de porc (≈ 16 J).
        for e in [ENERGIE_COUP_REF_J.0, ENERGIE_COUP_REF_J.1] {
            assert!((11.0..=39.0).contains(&e));
            assert!((1.0..=2.0).contains(&(e / 16.0)));
        }
    }
}
