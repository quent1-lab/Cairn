//! **L4 — amorcer une coupe ou une perforation.** McCarthy, Hussey et Gilchrist 2007 et 2010 (lus,
//! `SOURCES.md`, passes 8-9) : l'énergie qu'il faut pour amorcer une coupe par enfoncement (mode I)
//! se rapporte au tranchant par l'indice d'acuité BSI = Eᵢ / (dᵢ · t · J), qui ne dépend pas du
//! matériau coupé. La force à l'amorce vaut alors ≈ 2 · BSI · t · J (tableau 1 de 2007, à 15 % près).
//!
//! - BSI d'un tranchant neuf ≈ 0,2 (rayon de pointe ≈ 1 µm), émoussé ≈ 0,5 ; la force d'amorce
//!   croît à peu près linéairement avec le rayon (2010). Le rayon de la lame émoussée n'est pas
//!   mesuré : il est pris de 5 à 20 µm, aux deux bouts ([`RAYON_EMOUSSE_UM`]). D'où
//!   BSI(r) = 0,2 + 0,3 (r − 1) / (r_émoussé − 1).
//! - **Domaine** : de 1 µm au rayon de l'émoussé. Au-delà, la même droite se prolonge (registre
//!   §2 bis) ; la force de la main (L5) borne alors ce qu'on peut couper. La loi sous-estime le
//!   tableau de 2007 de 5 et 12 %, toujours dans le même sens.
//! - La perforation est la même physique (l'amorce d'une fissure) : la force de perforation mesurée
//!   (Ní Annaidh, lame 8-18 N) est le **second compteur** de cette loi.
//! - Coupe par enfoncement seulement ; la coupe glissée, plus facile, n'est pas dans la loi : les
//!   forces d'ici sont un majorant.

/// L'amorce d'une coupe : la force qu'elle demande, et si le tranchant est hors du domaine mesuré.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Amorce {
    pub force_n: f64,
    pub hors_domaine: bool,
}

/// Rayon du tranchant émoussé de McCarthy 2007, µm : non mesuré, pris aux deux bouts de 5 à 20.
pub const RAYON_EMOUSSE_UM: (f64, f64) = (5.0, 20.0);

/// L'indice d'acuité d'un tranchant de rayon `rayon_um` (sans dimension), pour un émoussé de rayon
/// `emousse_um` (un bout de [`RAYON_EMOUSSE_UM`]).
pub fn bsi(rayon_um: f64, emousse_um: f64) -> f64 {
    0.2 + 0.3 * (rayon_um - 1.0) / (emousse_um - 1.0)
}

/// La force à l'amorce, N, pour un indice d'acuité, une épaisseur (mm) et un travail de rupture
/// (kJ/m², soit N/mm) de la matière coupée.
pub fn force(bsi: f64, epaisseur_mm: f64, travail_kj_m2: f64) -> f64 {
    2.0 * bsi * epaisseur_mm * travail_kj_m2
}

/// L'amorce d'une coupe dans une matière d'épaisseur et de travail de rupture donnés, par un
/// tranchant de rayon `rayon_um` (émoussé de référence : `emousse_um`).
pub fn amorce(rayon_um: f64, emousse_um: f64, epaisseur_mm: f64, travail_kj_m2: f64) -> Amorce {
    Amorce {
        force_n: force(bsi(rayon_um, emousse_um), epaisseur_mm, travail_kj_m2),
        hors_domaine: !(1.0..=emousse_um).contains(&rayon_um),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_tableau_de_mccarthy() {
        // McCarthy 2007, tableau 1, polyuréthane t = 2,25 mm, J = 3,67 kJ/m² : BSI moyen 0,217
        // (neuve), 0,514 (émoussée) ; force mesurée à l'amorce 3,79 N et 9,67 N.
        for (b, mesure) in [(0.217, 3.79), (0.514, 9.67)] {
            let f = force(b, 2.25, 3.67);
            assert!((f / mesure - 1.0).abs() < 0.15, "BSI {b} : {f} N contre {mesure}");
        }
    }

    #[test]
    fn l_acuite_suit_le_rayon() {
        for e in [RAYON_EMOUSSE_UM.0, RAYON_EMOUSSE_UM.1] {
            assert!((bsi(1.0, e) - 0.2).abs() < 1e-12);
            assert!((bsi(e, e) - 0.5).abs() < 1e-12);
            assert!(bsi(3.0, e) > bsi(2.0, e));
        }
    }

    #[test]
    fn b2_la_perforation_mesuree_est_le_second_compteur() {
        // Peau de cerf fraîche, t = 1,6 mm, J = 13 à 27 kJ/m² ; tranchant neuf (1 µm) : la loi donne
        // 8,3 à 17,3 N ; Ní Annaidh mesure 8 à 18 N à la lame.
        let (bas, haut) = (amorce(1.0, 5.0, 1.6, 13.0), amorce(1.0, 20.0, 1.6, 27.0));
        assert!((7.0..=9.0).contains(&bas.force_n) && (16.0..=19.0).contains(&haut.force_n), "{bas:?} {haut:?}");
        assert!(!bas.hors_domaine);
    }

    #[test]
    fn un_bord_de_galet_ne_coupe_pas_une_peau_a_la_main() {
        // Registre §2 bis : un bord d'un millimètre ne s'amorce dans aucune peau de la fourchette sous
        // la force de la main la plus forte (487 N, L5), aux deux bouts de l'émoussé ; un bord de
        // 50 µm s'amorce partout.
        const MAIN: f64 = 487.0;
        for e in [RAYON_EMOUSSE_UM.0, RAYON_EMOUSSE_UM.1] {
            for j in [13.0, 27.0] {
                let galet = amorce(1000.0, e, 1.6, j);
                assert!(galet.hors_domaine && galet.force_n > MAIN, "émoussé {e}, J {j} : {galet:?}");
                assert!(amorce(50.0, e, 1.6, j).force_n < MAIN);
            }
        }
    }

    #[test]
    fn la_droite_se_prolonge_sans_saut() {
        let dedans = amorce(5.0, 5.0, 1.6, 20.0);
        let dehors = amorce(5.01, 5.0, 1.6, 20.0);
        assert!(!dedans.hors_domaine && dehors.hors_domaine);
        assert!((dehors.force_n / dedans.force_n - 1.0).abs() < 0.01);
    }
}
