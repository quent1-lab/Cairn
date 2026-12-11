//! La physique des gestes (`J1-code.md` §2 bis) : la seule fonction que le modèle et les témoins
//! appellent pour savoir ce que fait un essai. Elle applique les lois du registre aux objets, et
//! rapporte les lois sorties de leur domaine.
//!
//! - **frapper** (un objet tenu, une cible posée et immobile, domaine de L2) : sur une roche à talon,
//!   l'énergie du coup (L3, vitesse tirée) contre celle que demande l'éclat (L1, registre 1.3 : Li 2025 ;
//!   ténacité après chauffe par L10 ; la force de L2 n'est plus que rapportée) : si elle suffit, un éclat naît (arête et pointe au rayon d'un tranchant neuf),
//!   le bloc perd sa masse et son talon suivant est retiré dans la même distribution. Conséquence
//!   écrite (relecture de la session sim) : **un bloc ne s'épuise que par sa masse**, jamais par une
//!   géométrie devenue mauvaise. Sur un os long, le coup s'ajoute à L6.
//!   **Le coup visé** (J1 v2b, pas V, `physique_visee`) : le tailleur choisit l'énergie qu'il vise ;
//!   le coup réel la suit avec une dispersion (lognormale de moyenne 1), sa vitesse plafonnée à celle
//!   d'un coup d'expert (L3) ; un coup qui détache peut écraser le talon (L13), et le rognon n'a plus
//!   de talon. Sans visée (`physique`), la vitesse reste tirée dans L3, comme en v1.
//! - **chauffer** (s'il y a un feu à portée) : la température atteinte est tirée dans 100-900 °C
//!   (Kozowyk 2017 en haut) et entre dans l'état ; L10, L11, L12 la lisent.
//! - **frotter, lier, mouiller ou sécher** : aucun effet en v1 (registre §3).

use cairn_core::Portable;

use crate::lois::{l1_eclat, l10_chauffe_silex, l13_ecrasement, l2_choc, l3_coup, l6_os};
use crate::objet::{Arete, Forme, ObjId, Objet, Pointe, Talon};
use crate::propriete::{Materiau, PropId};

/// Les gestes de G. Les variantes ne portent pas de sens pour le modèle : ce sont des suites de
/// primitives (`crate::Primitive`) ; les noms français ne servent qu'à l'affichage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Geste {
    Frapper,
    Frotter,
    Chauffer,
    Humidifier,
    Lier,
}

impl Geste {
    pub const TOUS: [Geste; 5] = [Geste::Frapper, Geste::Frotter, Geste::Chauffer, Geste::Humidifier, Geste::Lier];

    /// Combien d'objets le geste prend.
    pub fn arite(self) -> usize {
        match self {
            Geste::Frapper | Geste::Lier | Geste::Frotter => 2,
            Geste::Chauffer | Geste::Humidifier => 1,
        }
    }
}

/// Ce que fait la surchauffe du silex au-delà de 350 °C, pris aux deux bouts (relecture de la
/// session sim) : la valeur du bord de L10, ou un silex gâté qui ne donne plus d'éclat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surchauffe {
    Bord,
    Gate,
}

/// Les bornes du talon d'un rognon, tiré par bloc (`J1-nuls.md` §4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoutTalon {
    pub pd_mm: (f64, f64),
    pub epa_deg: (f64, f64),
}

pub const TALON_FAVORABLE: BoutTalon = BoutTalon { pd_mm: (3.0, 8.0), epa_deg: (65.0, 80.0) };
pub const TALON_DEFAVORABLE: BoutTalon = BoutTalon { pd_mm: (10.0, 25.0), epa_deg: (80.0, 110.0) };

/// Les réglages de la physique : les formes brutes et les grandeurs non sourcées, à leurs bouts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reglages {
    pub talon: BoutTalon,
    pub rayon_eclat_um: f64,
    pub emousse_um: f64,
    pub surchauffe: Surchauffe,
    /// Le coup de référence de L6, J (un bout de `l6_os::ENERGIE_COUP_REF_J`).
    pub e_ref_os_j: f64,
    /// L'exposant du talon dans l'énergie requise d'un éclat (L1, un bout de `EXPOSANT_TALON`).
    pub exposant_talon: f64,
}

/// Ce dont dépend l'écrasement du talon (L13), pris aux deux formes (`J1-v2b.md` §4.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ecrasement {
    /// L'énergie totale du coup (la mesure de Nonaka 2010).
    Totale,
    /// L'excès sur l'énergie que demande ce talon, plus celle du talon de référence.
    Exces,
}

/// Le coup visé (J1 v2b, pas V) : l'énergie que le tailleur vise, lue dans ce qu'il croit, jamais
/// dans la loi ; la dispersion d'un coup à l'autre (coefficient de variation, Nonaka 2010 : 0,37 à
/// 0,53) ; la forme de l'écrasement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Visee {
    pub energie_j: f64,
    pub cv: f64,
    pub ecrasement: Ecrasement,
}

/// L'énergie requise du talon de référence de la forme « excès » : talon central du bout favorable
/// (5,5 mm), silex, k = 2,5 ; les deux formes coïncident sur ce talon (`J1-v2b.md` §4.6).
pub const REQUIS_REFERENCE_J: f64 = 3.16;

/// Ce que rapporte un coup visé, pour le relevé et pour la mémoire du tailleur.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Coup {
    /// L'énergie du coup porté, J.
    pub energie_j: f64,
    /// La vitesse voulue dépassait celle d'un coup d'expert : le coup est plafonné.
    pub plafonne: bool,
    /// Le talon a été écrasé.
    pub ecrase: bool,
}

/// Le résultat d'un essai.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Resultat {
    /// Les objets nés de l'essai (un éclat).
    pub nouveaux: Vec<Objet>,
    /// Les opérandes tels qu'ils sont après l'essai (même identité).
    pub apres: Vec<Objet>,
    /// Un os vient de s'ouvrir.
    pub os_ouvert: bool,
    /// Les lois sorties de leur domaine pendant l'essai.
    pub hors_domaine: Vec<&'static str>,
    /// Le coup visé sur une roche à talon (pas V), s'il y en a eu un.
    pub coup: Option<Coup>,
}

/// Un nombre dans [a, b] tiré par `u` (dans [0, 1)).
fn tire(u: &mut dyn FnMut() -> f64, (a, b): (f64, f64)) -> f64 {
    a + u() * (b - a)
}

/// Un talon tiré dans le bout donné.
pub fn tirer_talon(bout: BoutTalon, u: &mut dyn FnMut() -> f64) -> Talon {
    let epaisseur_mm = tire(u, bout.pd_mm);
    Talon { epaisseur_mm, angle_exterieur_deg: tire(u, bout.epa_deg) }
}

/// Rayon d'une sphère de cette masse et de cette masse volumique, mm.
pub fn rayon_sphere_mm(masse_kg: f64, masse_volumique: f64) -> f64 {
    (3.0 * masse_kg / (4.0 * std::f64::consts::PI * masse_volumique)).powf_p(1.0 / 3.0) * 1000.0
}

fn propriete(materiaux: &[Materiau], objet: &Objet, p: PropId) -> Option<f64> {
    let (id, _) = objet.parts.first()?;
    materiaux.iter().find(|m| m.id == *id)?.get(p).map(|g| g.centre)
}

/// Ce que fait le geste `geste` aux `operandes` (le premier est l'objet tenu). `feu` : un feu est à
/// portée. `u` rend les tirages de la physique (indexés par l'appelant). `prochain_id` numérote les
/// objets qui naissent.
pub fn physique(
    geste: Geste,
    operandes: &[Objet],
    materiaux: &[Materiau],
    reglages: &Reglages,
    feu: bool,
    u: &mut dyn FnMut() -> f64,
    prochain_id: &mut u64,
) -> Resultat {
    physique_visee(geste, operandes, materiaux, reglages, feu, None, u, prochain_id)
}

/// La physique d'un essai dont le coup est visé (pas V) ; `visee` ne compte que pour frapper une
/// roche à talon.
#[allow(clippy::too_many_arguments)]
pub fn physique_visee(
    geste: Geste,
    operandes: &[Objet],
    materiaux: &[Materiau],
    reglages: &Reglages,
    feu: bool,
    visee: Option<&Visee>,
    u: &mut dyn FnMut() -> f64,
    prochain_id: &mut u64,
) -> Resultat {
    let mut res = Resultat { apres: operandes.to_vec(), ..Resultat::default() };
    match geste {
        Geste::Frapper => frapper(&mut res, materiaux, reglages, visee, u, prochain_id),
        Geste::Chauffer if feu => {
            let t = tire(u, (100.0, 900.0));
            let e = &mut res.apres[0].etat;
            e.chauffe_max_c = e.chauffe_max_c.max(t);
        }
        Geste::Chauffer | Geste::Frotter | Geste::Humidifier | Geste::Lier => {}
    }
    res
}

fn frapper(res: &mut Resultat, materiaux: &[Materiau], reglages: &Reglages, visee: Option<&Visee>, u: &mut dyn FnMut() -> f64, prochain_id: &mut u64) {
    let masse_tenu = res.apres[0].masse();
    // Sur une roche à talon, un coup visé : l'énergie suit la visée, avec sa dispersion, et la vitesse
    // ne dépasse pas celle d'un coup d'expert. Ailleurs (un os, ou sans visée), la vitesse de L3.
    let vise = visee.filter(|_| res.apres[1].forme.talon.is_some());
    let mut plafonne = false;
    let v = match vise {
        Some(vi) => {
            let e = vi.energie_j * lognormale(vi.cv, u);
            let voulue = (2.0 * e / masse_tenu).sqrt();
            plafonne = voulue > l3_coup::VITESSE_COUP_MAX;
            voulue.min(l3_coup::VITESSE_COUP_MAX)
        }
        None => tire(u, (l3_coup::VITESSE_COUP_MIN, l3_coup::VITESSE_COUP_MAX)),
    };
    // Un os long : le coup s'ajoute à L6.
    if let Some(requis) = res.apres[1].forme.coups_requis {
        let e = l3_coup::energie(masse_tenu, v);
        if e > l6_os::ENERGIE_COUP_REF_J.1 {
            res.hors_domaine.push("L6");
        }
        let os = &mut res.apres[1];
        os.etat.coups_recus += e / reglages.e_ref_os_j;
        if os.etat.coups_recus >= requis {
            os.forme.coups_requis = None;
            res.os_ouvert = true;
        }
        return;
    }
    // Une roche à talon, dont le registre donne la ténacité et les modules.
    let (tenu, cible) = (&res.apres[0], &res.apres[1]);
    let (Some(talon), Some(kic), Some(e_cible), Some(e_tenu), Some(rho)) = (
        cible.forme.talon,
        propriete(materiaux, cible, PropId::TenaciteKic),
        propriete(materiaux, cible, PropId::ModuleYoung),
        propriete(materiaux, tenu, PropId::ModuleYoung),
        propriete(materiaux, cible, PropId::MasseVolumique),
    ) else {
        return;
    };
    let chauffe = cible.etat.chauffe_max_c;
    if reglages.surchauffe == Surchauffe::Gate && chauffe > 350.0 {
        return; // un silex gâté ne donne plus d'éclat (un bout du plan)
    }
    let mut hors = Vec::new();
    let kic_effectif = if chauffe > 110.0 {
        let (k, h) = l10_chauffe_silex::kic_apres_chauffe(kic, chauffe);
        if h {
            hors.push("L10");
        }
        k
    } else {
        kic
    };
    let eclat = l1_eclat::eclat(talon.epaisseur_mm, talon.angle_exterieur_deg, kic_effectif);
    let choc = l2_choc::choc(masse_tenu, v, tenu.forme.rayon_contact_mm, e_tenu, e_cible);
    if cible.masse() < masse_tenu {
        hors.push("L2"); // une cible plus légère que le percuteur n'est pas immobile
    }
    let masse_eclat = eclat.masse_g / 1000.0;
    // Registre 1.3 : l'énergie du coup (L3), pas sa force de pointe, décide (Li 2025, fig. 8). La force
    // de L2 reste rapportée et sert au domaine.
    let _force_rapportee = (choc.force_max_n, eclat.force_n);
    let requise = l1_eclat::energie_requise_j(talon.epaisseur_mm, kic_effectif, reglages.exposant_talon);
    let energie = l3_coup::energie(masse_tenu, v);
    if vise.is_some() {
        res.coup = Some(Coup { energie_j: energie, plafonne, ecrase: false });
    }
    if energie < requise || masse_eclat >= cible.masse() {
        res.hors_domaine.extend(hors);
        return;
    }
    if eclat.hors_domaine {
        hors.push("L1");
    }
    let (mat, _) = cible.parts[0];
    let rayon = rayon_sphere_mm(masse_eclat, rho);
    let tranchant = reglages.rayon_eclat_um;
    res.nouveaux.push(Objet {
        id: ObjId(*prochain_id),
        parts: vec![(mat, masse_eclat)],
        forme: Forme {
            rayon_contact_mm: rayon,
            longueur_mm: 2.0 * rayon,
            coups_requis: None,
            // L'angle de l'arête n'est lu par aucune loi de la v1.
            arete: Some(Arete { angle_deg: 0.0, longueur_mm: 2.0 * rayon, rayon_um: tranchant }),
            pointe: Some(Pointe { rayon_um: tranchant }),
            talon: None,
        },
        etat: cible.etat,
        usure: 0.0,
    });
    *prochain_id += 1;
    // L13 : un coup visé qui détache peut écraser le talon ; l'éclat naît quand même (Nonaka les
    // compte comme éclats), et le rognon n'a plus de talon.
    let ecrase = match vise {
        Some(vi) => {
            let e = match vi.ecrasement {
                Ecrasement::Totale => energie,
                Ecrasement::Exces => energie - requise + REQUIS_REFERENCE_J,
            };
            let (p, h) = l13_ecrasement::chance(e, kic);
            if h {
                hors.push("L13");
            }
            u() < p
        }
        None => false,
    };
    if let Some(c) = res.coup.as_mut() {
        c.ecrase = ecrase;
    }
    let nouveau_talon = if ecrase { None } else { Some(tirer_talon(reglages.talon, u)) };
    let bloc = &mut res.apres[1];
    bloc.parts[0].1 -= masse_eclat;
    bloc.forme.talon = nouveau_talon;
    res.hors_domaine.extend(hors);
}

/// Un facteur lognormal de moyenne 1 et de coefficient de variation `cv` (Box-Muller, deux tirages).
fn lognormale(cv: f64, u: &mut dyn FnMut() -> f64) -> f64 {
    let s2 = (1.0 + cv * cv).ln_p();
    let (a, b) = (u().max(f64::MIN_POSITIVE), u());
    let z = (-2.0 * a.ln_p()).sqrt() * (2.0 * std::f64::consts::PI * b).cos_p();
    (z * s2.sqrt() - s2 / 2.0).exp_p()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::depart;
    use crate::objet::Etat;
    use crate::propriete::MatId;

    const SILEX: u32 = 0;
    const QUARTZITE: u32 = 1;
    const OS: u32 = 3;

    fn reglages(talon: BoutTalon, surchauffe: Surchauffe) -> Reglages {
        Reglages { talon, rayon_eclat_um: 1.0, emousse_um: 5.0, surchauffe, e_ref_os_j: 24.9, exposant_talon: 2.0 }
    }

    fn bloc(mat: u32, masse: f64, talon: Option<Talon>, chauffe: f64) -> Objet {
        Objet {
            id: ObjId(10),
            parts: vec![(MatId(mat), masse)],
            forme: Forme { rayon_contact_mm: 60.0, longueur_mm: 120.0, coups_requis: None, arete: None, pointe: None, talon },
            etat: Etat { chauffe_max_c: chauffe, humidite: 0.0, coups_recus: 0.0 },
            usure: 0.0,
        }
    }

    fn galet(masse: f64) -> Objet {
        let mats = depart();
        let rho = mats[QUARTZITE as usize].get(PropId::MasseVolumique).unwrap().centre;
        let mut g = bloc(QUARTZITE, masse, None, 20.0);
        g.id = ObjId(11);
        g.forme.rayon_contact_mm = rayon_sphere_mm(masse, rho);
        g
    }

    /// Des tirages fixes, rejoués en boucle.
    fn tirages(v: &[f64]) -> impl FnMut() -> f64 + '_ {
        let mut i = 0;
        move || {
            let x = v[i % v.len()];
            i += 1;
            x
        }
    }

    #[test]
    fn le_coup_vise_suit_l_energie_voulue() {
        // J1 v2b, pas V : talon de 5 mm, silex, k = 2 : il faut 2,86 J. Sans dispersion (CV 0), un coup
        // visé à 2 J ne détache pas, à 4 J si ; la vitesse de L3 tirée au hasard (≥ 5,5 J à 0,6 kg)
        // détacherait dans les deux cas.
        let mats = depart();
        let talon = Talon { epaisseur_mm: 5.0, angle_exterieur_deg: 70.0 };
        let r = reglages(TALON_FAVORABLE, Surchauffe::Bord);
        let frappe = |e: f64, masse: f64, tir: f64| {
            let vi = Visee { energie_j: e, cv: 0.0, ecrasement: Ecrasement::Totale };
            let mut id = 100;
            physique_visee(Geste::Frapper, &[galet(masse), bloc(SILEX, 1.0, Some(talon), 20.0)], &mats, &r, false, Some(&vi), &mut tirages(&[tir]), &mut id)
        };
        let faible = frappe(2.0, 0.6, 0.999);
        assert!(faible.nouveaux.is_empty(), "{faible:?}");
        assert!((faible.coup.unwrap().energie_j - 2.0).abs() < 1e-9);
        assert_eq!(frappe(4.0, 0.6, 0.999).nouveaux.len(), 1);
        // Un percuteur de 28 g plafonne à 9 m/s, soit 1,13 J, quoi qu'on vise.
        let leger = frappe(100.0, 0.028, 0.999).coup.unwrap();
        assert!(leger.plafonne && (leger.energie_j - 0.5 * 0.028 * 81.0).abs() < 1e-9);
    }

    #[test]
    fn un_coup_qui_detache_peut_ecraser_le_talon() {
        // L13 : tirage d'écrasement à 0, le talon est écrasé (le rognon n'en a plus) ; à 0,999, non.
        // L'éclat naît dans les deux cas.
        let mats = depart();
        let talon = Talon { epaisseur_mm: 5.0, angle_exterieur_deg: 70.0 };
        let r = reglages(TALON_FAVORABLE, Surchauffe::Bord);
        let vi = Visee { energie_j: 6.0, cv: 0.0, ecrasement: Ecrasement::Totale };
        let ops = [galet(0.6), bloc(SILEX, 1.0, Some(talon), 20.0)];
        let mut id = 100;
        let ecrase = physique_visee(Geste::Frapper, &ops, &mats, &r, false, Some(&vi), &mut tirages(&[0.0]), &mut id);
        assert_eq!(ecrase.nouveaux.len(), 1);
        assert!(ecrase.coup.unwrap().ecrase && ecrase.apres[1].forme.talon.is_none());
        let intact = physique_visee(Geste::Frapper, &ops, &mats, &r, false, Some(&vi), &mut tirages(&[0.999]), &mut id);
        assert!(!intact.coup.unwrap().ecrase && intact.apres[1].forme.talon.is_some());
    }

    #[test]
    fn frapper_un_rognon_de_silex_detache_un_eclat() {
        let mats = depart();
        let talon = Talon { epaisseur_mm: 5.0, angle_exterieur_deg: 70.0 };
        let r = reglages(TALON_FAVORABLE, Surchauffe::Bord);
        let mut id = 100;
        let res = physique(Geste::Frapper, &[galet(0.6), bloc(SILEX, 1.0, Some(talon), 20.0)], &mats, &r, false, &mut tirages(&[0.5]), &mut id);
        assert_eq!(res.nouveaux.len(), 1, "{res:?}");
        let e = &res.nouveaux[0];
        let attendu = l1_eclat::eclat(5.0, 70.0, 1.77).masse_g / 1000.0;
        assert!((e.masse() - attendu).abs() < 1e-12);
        assert_eq!(e.forme.arete.map(|a| a.rayon_um), Some(1.0));
        assert_eq!(e.forme.pointe.map(|p| p.rayon_um), Some(1.0));
        assert_eq!(e.id, ObjId(100));
        // Le bloc a perdu la masse de l'éclat et a un nouveau talon, tiré dans le bout.
        let b = &res.apres[1];
        assert!((b.masse() - (1.0 - attendu)).abs() < 1e-12);
        let t = b.forme.talon.unwrap();
        assert!((3.0..=8.0).contains(&t.epaisseur_mm) && (65.0..=80.0).contains(&t.angle_exterieur_deg));
    }

    #[test]
    fn une_roche_sans_tenacite_ne_donne_rien() {
        let mats = depart();
        let talon = Talon { epaisseur_mm: 5.0, angle_exterieur_deg: 70.0 };
        let mut id = 100;
        let r = reglages(TALON_FAVORABLE, Surchauffe::Bord);
        let res = physique(Geste::Frapper, &[galet(0.6), bloc(QUARTZITE, 1.0, Some(talon), 20.0)], &mats, &r, false, &mut tirages(&[0.5]), &mut id);
        assert!(res.nouveaux.is_empty());
    }

    #[test]
    fn la_surchauffe_aux_deux_bouts() {
        let mats = depart();
        let talon = Talon { epaisseur_mm: 5.0, angle_exterieur_deg: 70.0 };
        let mut id = 100;
        let ops = [galet(0.6), bloc(SILEX, 1.0, Some(talon), 600.0)];
        let bord = physique(Geste::Frapper, &ops, &mats, &reglages(TALON_FAVORABLE, Surchauffe::Bord), false, &mut tirages(&[0.5]), &mut id);
        let gate = physique(Geste::Frapper, &ops, &mats, &reglages(TALON_FAVORABLE, Surchauffe::Gate), false, &mut tirages(&[0.5]), &mut id);
        assert_eq!(bord.nouveaux.len(), 1);
        assert!(bord.hors_domaine.contains(&"L10"));
        assert!(gate.nouveaux.is_empty(), "un silex gâté ne donne plus d'éclat");
    }

    #[test]
    fn frapper_un_os_l_ouvre_au_juge() {
        let mats = depart();
        let mut os = bloc(OS, 0.4, None, 20.0);
        os.forme.coups_requis = Some(2.0);
        let r = reglages(TALON_FAVORABLE, Surchauffe::Bord);
        let mut id = 100;
        // Percuteur de Pickering à la vitesse haute de Dapena : un coup de référence par coup.
        let p = galet(0.698);
        let un = physique(Geste::Frapper, &[p.clone(), os.clone()], &mats, &r, false, &mut tirages(&[1.0]), &mut id);
        assert!(!un.os_ouvert && un.apres[1].etat.coups_recus > 0.9);
        let deux = physique(Geste::Frapper, &[p, un.apres[1].clone()], &mats, &r, false, &mut tirages(&[1.0]), &mut id);
        assert!(deux.os_ouvert && deux.apres[1].forme.coups_requis.is_none());
    }

    #[test]
    fn chauffer_demande_un_feu_et_marque_l_objet() {
        let mats = depart();
        let r = reglages(TALON_FAVORABLE, Surchauffe::Bord);
        let mut id = 100;
        let b = bloc(SILEX, 1.0, None, 20.0);
        let sans = physique(Geste::Chauffer, std::slice::from_ref(&b), &mats, &r, false, &mut tirages(&[0.5]), &mut id);
        assert_eq!(sans.apres[0].etat.chauffe_max_c, 20.0);
        let avec = physique(Geste::Chauffer, &[b], &mats, &r, true, &mut tirages(&[0.25]), &mut id);
        assert!((avec.apres[0].etat.chauffe_max_c - 300.0).abs() < 1e-9);
    }

    #[test]
    fn frotter_lier_humidifier_ne_font_rien() {
        let mats = depart();
        let r = reglages(TALON_FAVORABLE, Surchauffe::Bord);
        let mut id = 100;
        let ops = [galet(0.3), bloc(OS, 0.4, None, 20.0)];
        for g in [Geste::Frotter, Geste::Lier] {
            let res = physique(g, &ops, &mats, &r, true, &mut tirages(&[0.5]), &mut id);
            assert!(res.nouveaux.is_empty() && res.apres == ops.to_vec());
        }
        let h = physique(Geste::Humidifier, &ops[..1], &mats, &r, true, &mut tirages(&[0.5]), &mut id);
        assert_eq!(h.apres, ops[..1].to_vec());
    }

    #[test]
    fn une_sphere_de_quartzite_de_pickering() {
        // 698 g à 2 612 kg/m³ : rayon ≈ 40 mm (le registre prend 39 mm pour 625 g).
        assert!((rayon_sphere_mm(0.698, 2612.0) - 39.9).abs() < 0.2);
    }
}
