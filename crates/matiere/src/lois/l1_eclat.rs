//! **L1 — détacher un éclat.** Sources : Dibble et Rezek 2009 ; Li et al. 2022 et leur CSV (504
//! éclats), ajusté par la session web (`SOURCES.md` de la technique, passes 8-9) ; Dogandžić et al.
//! 2020 (lu).
//!
//! - **Masse** : ln m[g] = −4,8527 + 2,0076 ln PD[mm] + 0,049 201 EPA[°] (cœurs de verre, percuteur d'acier,
//!   n = 286, écart ×1,8). Elle est la même pour toute roche : verre, basalte, silex et obsidienne
//!   suivent la même relation (Dogandžić 2020) ; les 15 éclats de silex du CSV tombent à ×1,34, dans
//!   l'écart.
//! - **Force de détachement** : ln F[lbf] = 4,5408 + 0,602 734 ln m pour le verre (n = 258). Pour une autre
//!   roche, elle suit sa ténacité (L10, Griffith : la contrainte de rupture est proportionnelle à
//!   K_Ic) : F = F_verre × K_Ic / K_ref, où K_ref = 1,77 / 1,8 ≈ 0,98 MPa·m^½ vient de deux chiffres
//!   sourcés (le silex, K_Ic 1,77, demande ×1,8 la force du verre dans le CSV).
//! - **La vitesse ne compte pas** (0,01 à 10 000 in/min, Dibble et Rezek 2009 §3.4).
//!   Le ×1,8 ne repose que sur les 14 éclats de silex du CSV qui ont une force ; la ténacité du verre
//!   que la loi suppose ainsi (≈ 0,98) n'est pas sourcée et ne sert pas de second compteur.
//! - **Domaine** : PD 1,5-19 mm, EPA 55-95°, éclats de 0,1 à 59 g. Hors domaine, l'équation se
//!   prolonge ; l'éclat le dit.

use cairn_core::Portable;

/// Un livre-force en newtons.
const N_PAR_LBF: f64 = 4.448_22;
/// Ténacité de référence du verre de l'ajustement de force, MPa·m^½ (voir l'en-tête).
pub const KIC_REF: f64 = 1.77 / 1.8;

/// Ce que donne un talon : la masse de l'éclat, la force qu'il demande, et s'il est hors du domaine
/// où la loi a été mesurée.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eclat {
    pub masse_g: f64,
    pub force_n: f64,
    pub hors_domaine: bool,
}

/// L'éclat que donne un talon d'épaisseur `pd_mm` et d'angle extérieur `epa_deg`, sur une roche de
/// ténacité `kic` (MPa·m^½).
pub fn eclat(pd_mm: f64, epa_deg: f64, kic: f64) -> Eclat {
    let ln_m = -4.8527 + 2.0076 * pd_mm.ln_p() + 0.049_201 * epa_deg;
    let ln_f_lbf_verre = 4.5408 + 0.602_734 * ln_m;
    let masse_g = ln_m.exp_p();
    let hors_domaine =
        !(1.5..=19.0).contains(&pd_mm) || !(55.0..=95.0).contains(&epa_deg) || !(0.1..=59.0).contains(&masse_g);
    Eclat { masse_g, force_n: ln_f_lbf_verre.exp_p() * N_PAR_LBF * kic / KIC_REF, hors_domaine }
}

/// **Le critère de réussite** (registre 1.3, 2026-11-27) : ce qui limite un coup n'est pas sa force de
/// pointe mais son **énergie**. Li et al. 2025, figure 8 (lue au pixel) : bille d'acier de 133 g à
/// 4,81 m/s (1,54 J) sur du verre, coup droit : éclats à 4,7 et 6,6 mm de talon, aucun à 7,4, 8,5 et
/// 11,1 mm (un cône de Hertz seulement). Ancrage : 1,54 J détachent au plus un talon de 6,6 mm.
/// L'énergie requise croît avec le talon en PD^k, k non mesuré, pris aux deux bouts (2 : la surface de
/// la fissure ; 3 : le volume de l'éclat), et avec la roche comme l'énergie de rupture de Griffith,
/// G = K_Ic² / E', donc en (K_Ic / K_ref)², cohérent avec la force de [`eclat`] (relecture de la session
/// sim). L'écart des modules (silex 74,8 GPa, verre non sourcé) est négligé (≈ 7 %). Coup droit
/// seulement : un coup oblique détache des talons plus épais (16 mm et plus à 20-40°, même figure) ;
/// c'est le bout difficile, à l'inverse des biais de L7 et L10.
pub const ANCRAGE_ENERGIE_J: f64 = 1.54;
pub const ANCRAGE_TALON_MM: f64 = 6.6;
pub const EXPOSANT_TALON: (f64, f64) = (2.0, 3.0);

/// L'énergie (J) d'un coup droit qui détache un éclat d'un talon `pd_mm` sur une roche de ténacité
/// `kic`, pour l'exposant `k`.
pub fn energie_requise_j(pd_mm: f64, kic: f64, k: f64) -> f64 {
    let roche = kic / KIC_REF;
    ANCRAGE_ENERGIE_J * (pd_mm / ANCRAGE_TALON_MM).powf_p(k) * roche * roche
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIC_SILEX: f64 = 1.77;

    #[test]
    fn li_2025_le_coup_de_1_54_joule_sur_du_verre() {
        // Figure 8 : éclats à 4,7 et 6,6 mm, aucun à 7,4, 8,5 et 11,1 mm, aux deux bouts de k.
        for k in [EXPOSANT_TALON.0, EXPOSANT_TALON.1] {
            for pd in [4.7, 6.6] {
                assert!(ANCRAGE_ENERGIE_J >= energie_requise_j(pd, KIC_REF, k) - 1e-12, "k {k}, {pd} mm");
            }
            for pd in [7.4, 8.5, 11.1] {
                assert!(ANCRAGE_ENERGIE_J < energie_requise_j(pd, KIC_REF, k), "k {k}, {pd} mm");
            }
        }
    }

    #[test]
    fn le_silex_demande_trois_fois_l_energie_du_verre() {
        for k in [2.0, 3.0] {
            let r = energie_requise_j(5.0, KIC_SILEX, k) / energie_requise_j(5.0, KIC_REF, k);
            assert!((r - (1.77 / KIC_REF) * (1.77 / KIC_REF)).abs() < 1e-9 && (r - 3.24).abs() < 0.01, "{r}");
        }
    }

    #[test]
    fn l_ajustement_est_bien_recopie() {
        // Valeurs de l'ajustement (SOURCES.md, passe 8) : PD 3, 5, 8 mm à EPA 65° → 1,7, 4,8, 12 g ;
        // pour le verre, 0,58, 1,1, 1,9 kN.
        for (pd, m_attendue, f_attendue) in [(3.0, 1.73, 581.0), (5.0, 4.84, 1079.0), (8.0, 12.43, 1905.0)] {
            let e = eclat(pd, 65.0, KIC_REF);
            assert!((e.masse_g / m_attendue - 1.0).abs() < 0.01, "PD {pd} : {} g", e.masse_g);
            assert!((e.force_n / f_attendue - 1.0).abs() < 0.01, "PD {pd} : {} N", e.force_n);
            assert!(!e.hors_domaine);
        }
    }

    #[test]
    fn f6_un_eclat_de_verre_demande_de_l_ordre_de_deux_kilonewtons() {
        // F6 (Dibble et Rezek 2009 §3.3) : un pic de 451,2 lbf (2,0 kN) pour un éclat de verre. Dans
        // le domaine de la loi, des éclats de 5 à 20 g demandent entre 1 et 4 kN.
        for pd in [5.0, 6.0, 8.0, 10.0] {
            let e = eclat(pd, 65.0, KIC_REF);
            if (5.0..=20.0).contains(&e.masse_g) {
                assert!((1000.0..=4000.0).contains(&e.force_n), "{} g : {} N", e.masse_g, e.force_n);
            }
        }
    }

    #[test]
    fn le_silex_demande_plus_de_force_pour_la_meme_masse() {
        let v = eclat(5.0, 70.0, KIC_REF);
        let s = eclat(5.0, 70.0, KIC_SILEX);
        assert_eq!(v.masse_g.to_bits(), s.masse_g.to_bits(), "même masse pour toute roche (Dogandžić 2020)");
        assert!((s.force_n / v.force_n - 1.8).abs() < 1e-9);
    }

    #[test]
    fn la_masse_croit_avec_le_talon_et_l_angle() {
        assert!(eclat(6.0, 70.0, KIC_SILEX).masse_g > eclat(5.0, 70.0, KIC_SILEX).masse_g);
        assert!(eclat(5.0, 75.0, KIC_SILEX).masse_g > eclat(5.0, 70.0, KIC_SILEX).masse_g);
    }

    #[test]
    fn hors_domaine_la_loi_se_prolonge_et_le_dit() {
        let dedans = eclat(5.0, 95.0, KIC_SILEX);
        let dehors = eclat(5.0, 95.5, KIC_SILEX);
        assert!(!dedans.hors_domaine && dehors.hors_domaine);
        // Continue au bord : pas de saut (C9).
        assert!((dehors.masse_g / dedans.masse_g - 1.0).abs() < 0.06);
        assert!(eclat(5.0, 54.0, KIC_SILEX).hors_domaine);
        assert!(eclat(1.4, 70.0, KIC_SILEX).hors_domaine);
        // Dans le domaine de PD et d'EPA, mais au-delà de 59 g : hors domaine aussi.
        let lourd = eclat(19.0, 95.0, KIC_SILEX);
        assert!(lourd.masse_g > 59.0 && lourd.hors_domaine, "{} g", lourd.masse_g);
        assert!(!eclat(10.0, 70.0, KIC_SILEX).hors_domaine);
    }
}
