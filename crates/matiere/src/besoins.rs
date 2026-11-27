//! Les juges des besoins (B1-B4, `J1-registre.md` §1) : ce qu'un objet vaut pour un besoin se mesure
//! par **sa conséquence pour le corps**, jamais par une note posée sur l'objet (`ARCHITECTURE.md` §1,
//! règle 10). Chaque mesure est une grandeur sans dimension où **plus vaut mieux**, et **1 est le
//! seuil où le besoin est servi** : une découverte est un gain d'au moins une fraction de Weber sur
//! cette mesure (`J1.md` §3.1).
//!
//! - **B1 couper** et **B2 percer** : la marge de force, F_main / F_amorce (L4, L5), sur la peau de
//!   la cible, par l'arête (B1) ou la pointe (B2). Un objet sans arête (sans pointe) vaut 0.
//! - **B3 briser un os** : E / E_ref (L3, L6) : le coup de référence de Pickering, qui ouvre un
//!   humérus moyen en 2 coups comme dans la pratique, vaut 1 ; un percuteur plus léger demande plus
//!   de coups.
//! - **B4 garder la chaleur** : ce que le corps produit et reçoit, sur ce qu'il perd, (M + gain) /
//!   pertes (L7), au repos, dans l'air du milieu ; la couverture par son isolation, le feu par le
//!   flux reçu (L8) multiplié par le **facteur d'exposition** du corps.
//!
//! **La pratique sourcée vaut 1** (relecture de la session sim) : une mesure dont la pratique réelle
//! reste sous 1 dirait le besoin jamais servi. Tenu par les quatre juges : la lame d'1 µm (B1, B2,
//! Ní Annaidh), le coup de Pickering (B3), la fourrure à 0 °C (B4).

use crate::lois::{l3_coup, l4_amorce, l6_os, l7_bilan};
use crate::objet::Objet;
use crate::propriete::{Materiau, PropId};

/// Part de la surface d'un corps tournée vers un feu (le flux de L8 est celui de la face exposée) :
/// non sourcée, prise aux deux bouts, 0,25 et 0,5 (une face entière ; relecture de la session sim).
pub const FACTEUR_EXPOSITION_FEU: (f64, f64) = (0.25, 0.5);

/// Une mesure de besoin, et si une loi qu'elle appelle est sortie de son domaine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mesure {
    pub valeur: f64,
    pub hors_domaine: bool,
}

/// B1 : la marge de force d'une arête sur la peau `cible`, pour une main de force `force_main_n`.
pub fn couper(objet: &Objet, cible: &Materiau, force_main_n: f64, emousse_um: f64) -> Mesure {
    marge(objet.forme.arete.map(|a| a.rayon_um), cible, force_main_n, emousse_um)
}

/// B2 : la marge de force d'une pointe sur la peau `cible`.
pub fn percer(objet: &Objet, cible: &Materiau, force_main_n: f64, emousse_um: f64) -> Mesure {
    marge(objet.forme.pointe.map(|p| p.rayon_um), cible, force_main_n, emousse_um)
}

/// La marge de force d'un tranchant de rayon donné (aucun : 0) sur une peau `cible`. Une cible sans
/// épaisseur ni travail de rupture au catalogue ne se juge pas : 0.
fn marge(rayon_um: Option<f64>, cible: &Materiau, force_main_n: f64, emousse_um: f64) -> Mesure {
    let (Some(r), Some(t), Some(j)) = (rayon_um, cible.get(PropId::Epaisseur), cible.get(PropId::TravailRupture)) else {
        return Mesure { valeur: 0.0, hors_domaine: false };
    };
    let a = l4_amorce::amorce(r, emousse_um, t.centre, j.centre);
    Mesure { valeur: force_main_n / a.force_n, hors_domaine: a.hors_domaine }
}

/// B3 : le coup de cet objet tenu à `vitesse_m_s`, rapporté au coup de référence qui ouvre un humérus
/// moyen en 2 coups (Pickering) : 1 pour la pratique sourcée.
pub fn briser_os(objet: &Objet, vitesse_m_s: f64, e_ref_j: f64) -> Mesure {
    let e = l3_coup::energie(objet.masse(), vitesse_m_s);
    Mesure { valeur: e / e_ref_j, hors_domaine: e > l6_os::ENERGIE_COUP_REF_J.1 }
}

/// B4 : (production + gain) / pertes d'un corps au repos dans un air à `t_air_c`, sous une
/// couverture d'isolation `r_couverture`, à `distance_feu_m` d'un feu de `puissance_feu_w` (0 sans feu).
pub fn garder_chaleur(
    t_air_c: f64,
    pa_pa: f64,
    r_couverture: f64,
    puissance_feu_w: f64,
    part_rayonnee: f64,
    distance_feu_m: f64,
    exposition: f64,
) -> Mesure {
    /// Production d'un corps au repos, W/m² (ISO 8996, L7).
    const REPOS: f64 = 65.0;
    let (flux, hors_domaine) = if puissance_feu_w > 0.0 {
        crate::lois::l8_feu::flux_recu(puissance_feu_w, part_rayonnee, distance_feu_m)
    } else {
        (0.0, false)
    };
    let b = l7_bilan::bilan(REPOS, t_air_c, pa_pa, r_couverture, flux * exposition);
    Mesure { valeur: (b.production + b.gain_rayonne) / (b.perte_seche + b.pertes_insensibles), hors_domaine }
}

/// L'isolation d'un objet porté comme couverture : celle de sa matière, s'il en a une (la peau de
/// renne avec son pelage) ; 0 sinon.
pub fn isolation(objet: &Objet, materiaux: &[Materiau]) -> f64 {
    objet
        .parts
        .iter()
        .filter_map(|(id, _)| materiaux.iter().find(|m| m.id == *id)?.get(PropId::Isolation))
        .map(|g| g.centre)
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::depart;
    use crate::lois::l4_amorce::RAYON_EMOUSSE_UM;
    use crate::lois::l5_main::{FORCE_MAIN_FEMME_N, FORCE_MAIN_HOMME_N};
    use crate::lois::l8_feu::{DEBIT_BOIS_KG_H, PART_RAYONNEE, puissance_w};
    use crate::objet::{Arete, Etat, Forme, ObjId, Pointe};
    use crate::propriete::MatId;

    fn objet(mat: u32, masse: f64, arete: Option<f64>, pointe: Option<f64>) -> Objet {
        Objet {
            id: ObjId(1),
            parts: vec![(MatId(mat), masse)],
            forme: Forme {
                rayon_contact_mm: 35.0,
                longueur_mm: 60.0,
                coups_requis: None,
                arete: arete.map(|r| Arete { angle_deg: 40.0, longueur_mm: 30.0, rayon_um: r }),
                pointe: pointe.map(|r| Pointe { rayon_um: r }),
                talon: None,
            },
            etat: Etat { chauffe_max_c: 20.0, humidite: 0.0, coups_recus: 0.0 },
            usure: 0.0,
        }
    }

    #[test]
    fn un_eclat_coupe_et_un_galet_non() {
        let mats = depart();
        let peau = &mats[7];
        for e in [RAYON_EMOUSSE_UM.0, RAYON_EMOUSSE_UM.1] {
            let eclat = couper(&objet(0, 0.01, Some(1.0), None), peau, FORCE_MAIN_FEMME_N, e);
            let galet = couper(&objet(0, 0.5, Some(1000.0), None), peau, FORCE_MAIN_HOMME_N, e);
            assert!(eclat.valeur > 1.0 && !eclat.hors_domaine, "{eclat:?}");
            assert!(galet.valeur < 1.0 && galet.hors_domaine, "{galet:?}");
        }
        assert_eq!(couper(&objet(0, 0.5, None, None), peau, FORCE_MAIN_HOMME_N, 5.0).valeur, 0.0);
    }

    #[test]
    fn percer_lit_la_pointe_pas_l_arete() {
        let mats = depart();
        let o = objet(0, 0.01, Some(1.0), None);
        assert_eq!(percer(&o, &mats[7], FORCE_MAIN_FEMME_N, 5.0).valeur, 0.0);
        assert!(percer(&objet(0, 0.01, None, Some(1.0)), &mats[7], FORCE_MAIN_FEMME_N, 5.0).valeur > 1.0);
    }

    #[test]
    fn un_percuteur_plus_lourd_ouvre_plus_d_os() {
        let leger = briser_os(&objet(1, 0.2, None, None), 8.5, 25.0);
        let lourd = briser_os(&objet(1, 0.6, None, None), 8.5, 25.0);
        assert!(lourd.valeur > leger.valeur);
        // Le percuteur de Pickering (0,61 kg à la vitesse de Dapena) : la pratique sourcée vaut 1.
        let p = briser_os(&objet(1, 0.611, None, None), 8.3, l3_coup::energie(0.611, 8.3));
        assert!((p.valeur - 1.0).abs() < 1e-9 && !p.hors_domaine);
        assert!(leger.valeur < 1.0);
    }

    #[test]
    fn la_fourrure_et_le_feu_gardent_la_chaleur() {
        let mats = depart();
        let fourrure = isolation(&objet(8, 1.5, None, None), &mats);
        assert!((fourrure - 0.985).abs() < 1e-9, "centre de 0,93-1,04 : {fourrure}");
        assert_eq!(isolation(&objet(0, 0.5, None, None), &mats), 0.0);
        let nu = garder_chaleur(0.0, 0.0, 0.0, 0.0, 0.0, 1.0, FACTEUR_EXPOSITION_FEU.0);
        let couvert = garder_chaleur(0.0, 0.0, fourrure, 0.0, 0.0, 1.0, FACTEUR_EXPOSITION_FEU.0);
        let q = puissance_w(DEBIT_BOIS_KG_H.1, 16.9);
        let au_feu = garder_chaleur(0.0, 0.0, 0.0, q, PART_RAYONNEE.1, 1.0, FACTEUR_EXPOSITION_FEU.1);
        assert!(nu.valeur < 1.0 && couvert.valeur > 1.0, "{nu:?} {couvert:?}");
        assert!(au_feu.valeur > nu.valeur);
        assert!(garder_chaleur(0.0, 0.0, 0.0, q, 0.2, 0.5, 0.25).hors_domaine);
    }
}
