//! **L13 — l'écrasement du talon.** Un coup qui détache un éclat peut écraser le talon (Nonaka, Bril
//! et Rein 2010, J Hum Evol 59:155, lu, `SOURCES.md` passe 17) : 22 tailleurs, nucléus de silex ;
//! régression logistique, chaque joule d'énergie à l'impact multiplie la cote d'écrasement par
//! **1,24** (p < 0,01). Talons écrasés : 19 % des éclats des experts (énergie moyenne 4,4 J), 7 % des
//! intermédiaires (6,5 J), 61 % des novices (10,1 J).
//!
//! L'ordonnée n'est pas publiée : elle se déduit du point des experts (19 % à 4,4 J), soit
//! ln(0,19/0,81) − 4,4 ln 1,24 ≈ −2,40. La loi donne alors 27 % à 6,5 J et 44 % à 10,1 J : l'ordre des
//! groupes est bon, le détail non.
//!
//! La source mesure l'énergie **totale** du coup, sur des talons dont l'épaisseur n'est pas connue. La
//! forme « excès sur le requis » (l'énergie au-delà de ce que demande ce talon, ramenée au talon
//! central) est une lecture, pas une mesure : les deux tournent au banc (décision de l'utilisateur,
//! 2026-12-11, `J1-v2b.md` §4.6). **Domaine** : le silex (K_Ic 1,68-1,86), 0 à 20 J (le haut des
//! moyennes et écarts mesurés) ; au-delà, la loi se prolonge et le dit.

use cairn_core::Portable;

/// La cote d'écrasement est multipliée par ce facteur à chaque joule (Nonaka 2010).
pub const COTE_PAR_JOULE: f64 = 1.24;
/// Le point d'ancrage : la part des talons écrasés des experts, à leur énergie moyenne (J).
pub const ANCRAGE: (f64, f64) = (4.4, 0.19);
/// Le haut de l'énergie mesurée, J.
pub const ENERGIE_MAX_J: f64 = 20.0;
/// La ténacité des silex mesurés, MPa·m^½ (le domaine de la source).
pub const KIC_SILEX: (f64, f64) = (1.68, 1.86);

/// La chance qu'un coup d'énergie `energie_j` (J) écrase le talon, et si l'on sort du domaine.
pub fn chance(energie_j: f64, kic: f64) -> (f64, bool) {
    let pente = COTE_PAR_JOULE.ln_p();
    let ordonnee = (ANCRAGE.1 / (1.0 - ANCRAGE.1)).ln_p() - pente * ANCRAGE.0;
    let z = ordonnee + pente * energie_j;
    let hors = !(0.0..=ENERGIE_MAX_J).contains(&energie_j) || !(KIC_SILEX.0..=KIC_SILEX.1).contains(&kic);
    (1.0 / (1.0 + (-z).exp_p()), hors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonaka_2010_les_experts_et_la_cote() {
        let (p, hors) = chance(4.4, 1.77);
        assert!((p - 0.19).abs() < 1e-9 && !hors);
        // Un joule de plus multiplie la cote par 1,24.
        let cote = |e: f64| { let p = chance(e, 1.77).0; p / (1.0 - p) };
        assert!((cote(6.0) / cote(5.0) - 1.24).abs() < 1e-9);
        // Hors du silex ou au-delà de 20 J, la loi le dit.
        assert!(chance(4.4, 1.0).1 && chance(25.0, 1.77).1);
    }
}
