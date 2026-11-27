//! **L10 — chauffer le silex.** La ténacité du silex baisse après chauffe (Nickel et Schmidt 2022,
//! tableau 1 ; Schmidt et al. 2019 ; lus, `SOURCES.md`, passes 2 et 11) : silex VC-12-05, K_Ic 1,77
//! (110 °C, l'état non chauffé) ; 1,77 (150) ; 1,71 (200) ; 1,32 (250) ; 1,36 (300) ; 0,89 MPa·m^½
//! (350). La force de détachement de L1 suit K_Ic (Griffith) : un silex chauffé se taille plus
//! facilement (fait **F2**).
//!
//! La loi rend la ténacité après chauffe en **proportion** de la ténacité non chauffée, interpolée
//! entre les points mesurés. **Domaine** : 110-350 °C, et une roche dont la ténacité non chauffée
//! tombe dans celle des silex et silcrètes mesurés (1,2-1,85). Hors domaine, la loi garde la valeur du
//! bord (sous 110 °C, la roche n'a pas changé ; au-delà de 350 °C, rien n'est mesuré ici) et le dit.

/// Les points mesurés sur le silex VC-12-05 : (température °C, K_Ic MPa·m^½). Le premier est l'état
/// non chauffé ; la remontée à 300 °C est dans la mesure, gardée telle quelle.
const POINTS: [(f64, f64); 6] = [(110.0, 1.77), (150.0, 1.77), (200.0, 1.71), (250.0, 1.32), (300.0, 1.36), (350.0, 0.89)];

/// La ténacité d'une roche de ténacité non chauffée `kic` (MPa·m^½) après une chauffe à
/// `chauffe_max_c`, et si l'on sort du domaine mesuré.
pub fn kic_apres_chauffe(kic: f64, chauffe_max_c: f64) -> (f64, bool) {
    let (premier, dernier) = (POINTS[0], POINTS[POINTS.len() - 1]);
    let hors_t = chauffe_max_c < premier.0 || chauffe_max_c > dernier.0;
    let hors_roche = !(1.2..=1.85).contains(&kic);
    let t = chauffe_max_c.clamp(premier.0, dernier.0);
    let mut k = dernier.1;
    for w in POINTS.windows(2) {
        let ((t0, k0), (t1, k1)) = (w[0], w[1]);
        if t <= t1 {
            k = k0 + (k1 - k0) * (t - t0) / (t1 - t0);
            break;
        }
    }
    (kic * k / premier.1, hors_t || hors_roche)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lois::l1_eclat::eclat;

    #[test]
    fn f2_le_silex_chauffe_se_taille_plus_facilement() {
        // F2 : 1,77 → 1,32 à 250 °C → 0,89 à 350 °C.
        assert!((kic_apres_chauffe(1.77, 250.0).0 - 1.32).abs() < 1e-9);
        assert!((kic_apres_chauffe(1.77, 350.0).0 - 0.89).abs() < 1e-9);
        assert_eq!(kic_apres_chauffe(1.77, 20.0), (1.77, true));
        // La force de détachement de L1 baisse d'autant, à masse égale.
        let (k, _) = kic_apres_chauffe(1.77, 350.0);
        let (cru, cuit) = (eclat(5.0, 70.0, 1.77), eclat(5.0, 70.0, k));
        assert_eq!(cru.masse_g.to_bits(), cuit.masse_g.to_bits());
        assert!((cuit.force_n / cru.force_n - 0.89 / 1.77).abs() < 1e-9);
    }

    #[test]
    fn entre_deux_points_la_loi_est_continue() {
        let (a, _) = kic_apres_chauffe(1.77, 225.0);
        assert!((a - (1.71 + 1.32) / 2.0).abs() < 1e-9);
        let (bord, hors_bord) = kic_apres_chauffe(1.77, 350.0);
        let (dela, hors_dela) = kic_apres_chauffe(1.77, 351.0);
        assert!(!hors_bord && hors_dela && bord == dela);
    }

    #[test]
    fn une_roche_hors_de_la_tenacite_mesuree_le_dit() {
        assert!(kic_apres_chauffe(5.0, 250.0).1, "l'os (K_Ic 2,8-12,6) n'est pas dans le domaine");
        assert!(!kic_apres_chauffe(1.5, 250.0).1);
    }
}
