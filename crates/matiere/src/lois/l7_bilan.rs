//! **L7 — le bilan thermique du corps** (B4, garder la chaleur). Le corps est au chaud si ce qu'il
//! produit couvre ce qu'il perd :
//! - production M, W/m² : 65 au repos à 165 en travail moyen (ISO 8996:1989, seconde main) ;
//! - perte sèche à travers la couverture et la couche d'air : (T_peau − T_air) / (R_couv + R_air),
//!   avec la **température cutanée de confort** T_peau = 35,7 − 0,0275 M (Doherty et Arens, seconde
//!   main) et R_air = 0,72 clo = 0,112 m²·K/W en air calme (ASHRAE Fundamentals 2017, ch. 9,
//!   tableau 7, lu en partie ; 1 clo = 0,155 m²·K/W) ;
//! - pertes respiratoires et diffusion cutanée (ISO 7730, formules de seconde main), W/m² :
//!   1,7·10⁻⁵ M (5 867 − p_a) + 0,0014 M (34 − T_air) + 3,05·10⁻³ (5 733 − 6,99 M − p_a), p_a la
//!   pression de vapeur de l'air (Pa) ;
//! - un gain rayonné, W/m² de corps (le feu, L8), donné tel quel.
//!
//! B4 juge donc le **confort** (la peau à sa température de confort), pas la survie : dans le froid,
//! le vrai corps resserre ses vaisseaux et perd moins ; la loi est du côté prudent.
//! **Domaine** : air calme (< 0,2 m/s), froid à neutre. Le vent n'est pas dans la version 1 ; la
//! sueur (quatrième terme de Fanger, 0,42 (M − 58,15)) est omise volontairement : elle ne joue pas dans
//! le froid, et la loi ne vaut pas au chaud.

/// Isolation de la couche d'air autour du corps, en air calme, m²·K/W.
pub const R_AIR: f64 = 0.72 * 0.155;

/// Le bilan, en W par m² de corps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bilan {
    pub production: f64,
    pub perte_seche: f64,
    pub pertes_insensibles: f64,
    pub gain_rayonne: f64,
    /// production − pertes + gain ; ≥ 0 : le corps est au chaud.
    pub solde: f64,
}

/// Le bilan d'un corps produisant `m_w_m2`, dans un air à `t_air_c` et de pression de vapeur
/// `pa_pa`, sous une couverture d'isolation `r_couverture`, recevant `gain_rayonne_w_m2`.
pub fn bilan(m_w_m2: f64, t_air_c: f64, pa_pa: f64, r_couverture: f64, gain_rayonne_w_m2: f64) -> Bilan {
    let t_peau = 35.7 - 0.0275 * m_w_m2;
    let perte_seche = (t_peau - t_air_c) / (r_couverture + R_AIR);
    let pertes_insensibles = 1.7e-5 * m_w_m2 * (5867.0 - pa_pa)
        + 0.0014 * m_w_m2 * (34.0 - t_air_c)
        + 3.05e-3 * (5733.0 - 6.99 * m_w_m2 - pa_pa);
    Bilan {
        production: m_w_m2,
        perte_seche,
        pertes_insensibles,
        gain_rayonne: gain_rayonne_w_m2,
        solde: m_w_m2 - perte_seche - pertes_insensibles + gain_rayonne_w_m2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La température d'air où le solde s'annule, par dichotomie.
    fn temperature_critique(m: f64, r: f64) -> f64 {
        let (mut bas, mut haut) = (-80.0, 40.0);
        for _ in 0..60 {
            let mid = (bas + haut) / 2.0;
            if bilan(m, mid, 0.0, r, 0.0).solde >= 0.0 { haut = mid } else { bas = mid }
        }
        haut
    }

    #[test]
    fn la_temperature_critique_du_corps_nu_est_le_second_compteur() {
        // Stolwijk et Hardy 1966 (seconde main) : un humain nu au repos est au chaud jusqu'à ≈ 28 °C
        // (zone neutre 28-32 °C). La loi, de lignée Fanger et ASHRAE, doit tomber à quelques degrés.
        let t = temperature_critique(65.0, 0.0);
        assert!((27.0..=31.0).contains(&t), "{t} °C");
    }

    #[test]
    fn le_repos_au_valeurs_du_registre() {
        // Registre : respiration et diffusion ≈ 25 W/m² au repos, 36 au travail moyen (air sec, 10 °C).
        assert!((bilan(65.0, 10.0, 0.0, 0.0, 0.0).pertes_insensibles - 24.8).abs() < 0.5);
        assert!((bilan(165.0, 10.0, 0.0, 0.0, 0.0).pertes_insensibles - 36.0).abs() < 0.5);
    }

    #[test]
    fn la_couverture_et_le_travail_abaissent_la_temperature_critique() {
        let nu = temperature_critique(65.0, 0.0);
        let peau = temperature_critique(65.0, 0.35);
        let renne = temperature_critique(65.0, 1.0);
        let renne_travail = temperature_critique(165.0, 1.0);
        assert!(nu > peau && peau > renne && renne > renne_travail, "{nu} {peau} {renne} {renne_travail}");
        // Un gain rayonné compte comme une production.
        let b = bilan(65.0, 0.0, 0.0, 0.35, 50.0);
        assert!((b.solde - bilan(65.0, 0.0, 0.0, 0.35, 0.0).solde - 50.0).abs() < 1e-9);
    }
}
