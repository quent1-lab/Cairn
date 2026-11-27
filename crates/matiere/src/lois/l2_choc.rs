//! **L2 — le coup donne une force (choc de Hertz).** Une sphère (le percuteur) de masse m, de rayon
//! de contact R, frappe un plan à la vitesse v. Loi de contact de Hertz (Johnson 1985, par
//! Wikipédia « Contact mechanics », lu) : F(δ) = (4/3) E* √R δ^(3/2), avec
//! 1/E* = (1−ν₁²)/E₁ + (1−ν₂²)/E₂. Toute l'énergie du coup (L3) passe dans l'enfoncement :
//! ½ m v² = (8/15) E* √R δ_max^(5/2), d'où δ_max = (15 m v² / 16 E* √R)^(2/5) et
//! F_max = (4/3) E* √R δ_max^(3/2) (dérivé dans le registre).
//!
//! Le coefficient de Poisson des roches siliceuses n'est pas sourcé : (1 − ν²) est pris à 1 (erreur
//! < 4 % pour ν ≤ 0,2, `J1-registre.md`). Le contact élastique s'arrête à la rupture : F_max n'est
//! atteinte que si rien ne casse avant. Domaine : cible immobile (nucléus calé) ; une cible légère ou
//! tenue, ou deux surfaces courbes, sortent du domaine (registre, L2).

use cairn_core::Portable;

/// Ce que donne un choc : la force de contact la plus haute et l'enfoncement, si rien ne casse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choc {
    pub force_max_n: f64,
    pub enfoncement_mm: f64,
}

/// Le choc d'un percuteur de `masse_kg` et de rayon `rayon_mm` (module `e1_gpa`), lancé à
/// `vitesse_m_s` sur un bloc de module `e2_gpa`.
pub fn choc(masse_kg: f64, vitesse_m_s: f64, rayon_mm: f64, e1_gpa: f64, e2_gpa: f64) -> Choc {
    let e_star = 1.0 / (1.0 / (e1_gpa * 1e9) + 1.0 / (e2_gpa * 1e9));
    let racine_r = (rayon_mm / 1000.0).sqrt();
    let d_max = (15.0 * masse_kg * vitesse_m_s * vitesse_m_s / (16.0 * e_star * racine_r)).powf_p(0.4);
    Choc { force_max_n: 4.0 / 3.0 * e_star * racine_r * d_max * d_max.sqrt(), enfoncement_mm: d_max * 1000.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUARTZITE: f64 = 70.0;
    const SILEX: f64 = 74.8;

    #[test]
    fn l_ordre_de_grandeur_du_registre() {
        // Registre, L2 en ordre de grandeur : 0,625 kg, R ≈ 39 mm, quartzite sur silex :
        // ≈ 2 kN à 0,3 m/s, 8,5 kN à 1 m/s, 49 kN à 4,3 m/s, 110 kN à 8,5 m/s.
        for (v, kn) in [(0.3, 2.0), (1.0, 8.5), (4.3, 48.7), (8.5, 110.3)] {
            let c = choc(0.625, v, 39.0, QUARTZITE, SILEX);
            assert!((c.force_max_n / 1000.0 / kn - 1.0).abs() < 0.02, "{v} m/s : {} kN", c.force_max_n / 1000.0);
        }
    }

    #[test]
    fn toute_l_energie_du_coup_passe_dans_l_enfoncement() {
        // Le travail de la force de Hertz jusqu'à δ_max, intégré pas à pas, rend ½ m v².
        let (m, v, r, e1, e2) = (0.4, 6.0, 30.0, QUARTZITE, SILEX);
        let c = choc(m, v, r, e1, e2);
        let e_star = 1.0 / (1.0 / (e1 * 1e9) + 1.0 / (e2 * 1e9));
        let r_m = r / 1000.0;
        let d_max = c.enfoncement_mm / 1000.0;
        let n = 100_000;
        let mut travail = 0.0;
        for i in 0..n {
            let d = (i as f64 + 0.5) / n as f64 * d_max;
            travail += 4.0 / 3.0 * e_star * r_m.sqrt() * (d * d.sqrt()) * d_max / n as f64;
        }
        assert!((travail / (0.5 * m * v * v) - 1.0).abs() < 1e-4, "{travail}");
    }

    #[test]
    fn une_pierre_tendre_reduit_la_force() {
        let dur = choc(0.6, 5.0, 35.0, QUARTZITE, SILEX);
        let tendre = choc(0.6, 5.0, 35.0, 5.0, SILEX);
        assert!(tendre.force_max_n < dur.force_max_n && tendre.enfoncement_mm > dur.enfoncement_mm);
    }
}
