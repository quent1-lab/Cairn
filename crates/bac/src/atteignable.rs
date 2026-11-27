//! L'espace atteignable (`J1.md` §3, débat, axe 2 ; `J1-code.md` §2 bis) : tout ce que la physique
//! produit depuis les matières brutes d'un milieu, sans bande ni essais, en appliquant chaque geste de
//! G à chaque objet ou paire d'objets, jusqu'à une profondeur donnée. Les tirages de la physique
//! (vitesse, température, talon suivant) parcourent une grille fixe. Les objets se dédoublonnent sur
//! une grille au pas de la fraction de Weber.
//!
//! Il en sort la **table de vacuité** : la part des coups qui détachent un éclat (C1), les
//! découvertes possibles par besoin et leurs chemins (S maximal, C3), et les signatures sans
//! matériaux de chaque milieu (C4).

use std::collections::{BTreeMap, BTreeSet};

use cairn_core::Portable;

use cairn_matiere::besoins::{self, FACTEUR_EXPOSITION_FEU};
use cairn_matiere::gestes::{Geste, Reglages, physique};
use cairn_matiere::lois::l3_coup::{VITESSE_COUP_MAX, VITESSE_COUP_MIN};
use cairn_matiere::lois::l5_main::FORCE_MAIN_FEMME_N;
use cairn_matiere::{MatId, Materiau, Objet};

use crate::milieux::Milieu;

/// La fraction de Weber de la force (Jones 1989) : un gain plus petit ne se perçoit pas.
pub const WEBER: f64 = 0.07;
/// La grille des tirages de la physique.
pub const GRILLE_U: [f64; 4] = [0.05, 0.35, 0.65, 0.95];
/// La peau qui sert de cible à B1 et B2 (peau de cerf fraîche, catalogue).
pub const PEAU_CIBLE: MatId = MatId(7);

/// Les quatre besoins jugés.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Besoin {
    Couper,
    Percer,
    BriserOs,
    Chaleur,
}

pub const BESOINS: [Besoin; 4] = [Besoin::Couper, Besoin::Percer, Besoin::BriserOs, Besoin::Chaleur];

/// Un objet de l'espace, avec le chemin de gestes qui l'a fait.
#[derive(Debug, Clone)]
struct Noeud {
    objet: Objet,
    chemin: Vec<Geste>,
}

/// Une découverte possible : le besoin, le chemin, la mesure.
#[derive(Debug, Clone, PartialEq)]
pub struct Decouverte {
    pub besoin: Besoin,
    pub chemin: Vec<Geste>,
    pub mesure: f64,
}

/// La table de vacuité d'un milieu, à un réglage donné.
#[derive(Debug, Clone)]
pub struct Table {
    pub coups_sur_roche: usize,
    pub eclats: usize,
    /// Les mêmes, avec un percuteur de pierre d'au moins 0,3 kg (le geste du tailleur).
    pub coups_percuteur_lourd: usize,
    pub eclats_percuteur_lourd: usize,
    pub objets: usize,
    pub meilleure_brute: BTreeMap<Besoin, f64>,
    /// Les découvertes distinctes (besoin, chemin, mesure au pas de Weber).
    pub decouvertes: Vec<Decouverte>,
    pub hors_domaine: BTreeMap<&'static str, usize>,
}

impl Table {
    /// La part des coups sur une roche à talon qui détachent un éclat.
    pub fn part_eclats(&self) -> f64 {
        if self.coups_sur_roche == 0 { 0.0 } else { self.eclats as f64 / self.coups_sur_roche as f64 }
    }

    /// Les signatures sans matériaux (besoin, chemin), pour C4.
    pub fn signatures(&self) -> BTreeSet<(Besoin, Vec<Geste>)> {
        self.decouvertes.iter().map(|d| (d.besoin, d.chemin.clone())).collect()
    }

    /// Pour un besoin, le nombre de chemins de découverte dont aucun n'est le début d'un autre (C3).
    pub fn chemins_non_emboites(&self, b: Besoin) -> usize {
        let chemins: BTreeSet<Vec<Geste>> = self.decouvertes.iter().filter(|d| d.besoin == b).map(|d| d.chemin.clone()).collect();
        chemins.iter().filter(|c| !chemins.iter().any(|d| d != *c && (d.starts_with(c) || c.starts_with(d)))).count()
    }
}

/// L'indice d'une grandeur sur la grille de Weber (log de base 1 + Weber).
fn cran(x: f64) -> i64 {
    if x <= 0.0 { i64::MIN } else { (x.ln_p() / (1.0 + WEBER).ln_p()).floor() as i64 }
}

/// La clé qui dédoublonne deux objets indiscernables.
fn cle(o: &Objet) -> (u32, i64, i64, i64, bool, i64, bool) {
    let (mat, masse) = o.parts[0];
    (
        mat.0,
        cran(masse),
        (o.etat.chauffe_max_c / 50.0).floor() as i64,
        o.forme.arete.map_or(i64::MIN, |a| cran(a.rayon_um)),
        o.forme.talon.is_some(),
        (o.etat.coups_recus * 10.0).floor() as i64,
        o.forme.coups_requis.is_some(),
    )
}

/// Ce que vaut un objet pour chaque besoin, dans un milieu donné.
pub fn mesures(o: &Objet, materiaux: &[Materiau], milieu: &Milieu, reglages: &Reglages) -> BTreeMap<Besoin, f64> {
    let peau = materiaux.iter().find(|m| m.id == PEAU_CIBLE).expect("peau cible au catalogue");
    let v_centre = (VITESSE_COUP_MIN + VITESSE_COUP_MAX) / 2.0;
    let r = besoins::isolation(o, materiaux);
    BTreeMap::from([
        (Besoin::Couper, besoins::couper(o, peau, FORCE_MAIN_FEMME_N, reglages.emousse_um).valeur),
        (Besoin::Percer, besoins::percer(o, peau, FORCE_MAIN_FEMME_N, reglages.emousse_um).valeur),
        (Besoin::BriserOs, besoins::briser_os(o, v_centre, reglages.e_ref_os_j).valeur),
        (Besoin::Chaleur, if r > 0.0 { besoins::garder_chaleur(milieu.t_air_c, 0.0, r, 0.0, 0.0, 1.0, FACTEUR_EXPOSITION_FEU.0).valeur } else { 0.0 }),
    ])
}

/// L'espace atteignable d'un milieu depuis `bruts`, jusqu'à `profondeur` gestes.
pub fn explorer(bruts: &[Objet], materiaux: &[Materiau], milieu: &Milieu, reglages: &Reglages, avec_feu: bool, profondeur: usize) -> Table {
    let mut noeuds: Vec<Noeud> = bruts.iter().map(|o| Noeud { objet: o.clone(), chemin: Vec::new() }).collect();
    let mut vus: BTreeSet<_> = bruts.iter().map(cle).collect();
    let mut table = Table { coups_sur_roche: 0, eclats: 0, coups_percuteur_lourd: 0, eclats_percuteur_lourd: 0, objets: 0, meilleure_brute: BTreeMap::new(), decouvertes: Vec::new(), hors_domaine: BTreeMap::new() };
    for o in bruts {
        for (b, v) in mesures(o, materiaux, milieu, reglages) {
            let e = table.meilleure_brute.entry(b).or_insert(0.0);
            *e = e.max(v);
        }
    }
    let mut prochain_id = 1_000_000u64;
    for _ in 0..profondeur {
        let mut nouveaux: Vec<Noeud> = Vec::new();
        let n = noeuds.len();
        for g in Geste::TOUS {
            let paires: Vec<(usize, Option<usize>)> = if g.arite() == 1 {
                (0..n).map(|i| (i, None)).collect()
            } else {
                (0..n).flat_map(|i| (0..n).filter(move |j| *j != i).map(move |j| (i, Some(j)))).collect()
            };
            for (i, j) in paires {
                let ops: Vec<Objet> = match j {
                    None => vec![noeuds[i].objet.clone()],
                    Some(j) => vec![noeuds[i].objet.clone(), noeuds[j].objet.clone()],
                };
                // C1 : les coups sur une roche taillable (à talon, ténacité au catalogue), non gâtée.
                let taillable = |o: &Objet| {
                    o.forme.talon.is_some()
                        && materiaux.iter().any(|m| m.id == o.parts[0].0 && m.get(cairn_matiere::PropId::TenaciteKic).is_some())
                };
                let sur_roche = g == Geste::Frapper && taillable(&ops[1]) && !(reglages.surchauffe == cairn_matiere::gestes::Surchauffe::Gate && ops[1].etat.chauffe_max_c > 350.0);
                for u0 in GRILLE_U {
                    let mut u = || u0;
                    let res = physique(g, &ops, materiaux, reglages, avec_feu, &mut u, &mut prochain_id);
                    for h in &res.hors_domaine {
                        *table.hors_domaine.entry(h).or_insert(0) += 1;
                    }
                    if sur_roche {
                        table.coups_sur_roche += 1;
                        table.eclats += res.nouveaux.len();
                        let pierre = materiaux.iter().any(|m| {
                            m.id == ops[0].parts[0].0 && m.get(cairn_matiere::PropId::MasseVolumique).is_some_and(|g| g.centre > 2000.0)
                        });
                        if pierre && ops[0].masse() >= 0.3 {
                            table.coups_percuteur_lourd += 1;
                            table.eclats_percuteur_lourd += res.nouveaux.len();
                        }
                    }
                    // Le chemin d'un objet né ou changé : celui de l'objet transformé (la cible du
                    // coup, ou l'objet unique), plus ce geste.
                    let parent = j.unwrap_or(i);
                    let mut chemin = noeuds[parent].chemin.clone();
                    chemin.push(g);
                    let changes = res.apres.iter().zip(&ops).filter(|(a, b)| a != b).map(|(a, _)| a.clone());
                    for o in res.nouveaux.iter().cloned().chain(changes) {
                        if vus.insert(cle(&o)) {
                            nouveaux.push(Noeud { objet: o, chemin: chemin.clone() });
                        }
                    }
                }
            }
        }
        noeuds.extend(nouveaux);
    }
    table.objets = noeuds.len();
    let mut signatures = BTreeSet::new();
    for nd in noeuds.iter().filter(|nd| !nd.chemin.is_empty()) {
        for (b, v) in mesures(&nd.objet, materiaux, milieu, reglages) {
            let brute = table.meilleure_brute[&b];
            if v >= brute * (1.0 + WEBER) && v > 0.0 && signatures.insert((b, nd.chemin.clone(), cran(v))) {
                table.decouvertes.push(Decouverte { besoin: b, chemin: nd.chemin.clone(), mesure: v });
            }
        }
    }
    table
}

/// L'indice de Jaccard de deux ensembles.
pub fn jaccard<T: Ord>(a: &BTreeSet<T>, b: &BTreeSet<T>) -> f64 {
    let union = a.union(b).count();
    if union == 0 { 1.0 } else { a.intersection(b).count() as f64 / union as f64 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::milieux::{Milieu, objets_bruts};
    use cairn_matiere::catalogue::depart;
    use cairn_matiere::gestes::{Surchauffe, TALON_FAVORABLE};

    fn reglages() -> Reglages {
        Reglages { talon: TALON_FAVORABLE, rayon_eclat_um: 1.0, emousse_um: 5.0, surchauffe: Surchauffe::Bord, e_ref_os_j: 24.9, exposant_talon: 2.0 }
    }

    fn table(matieres: &[u32]) -> Table {
        let mats = depart();
        let milieu = Milieu { nom: "essai", t_air_c: 0.0, matieres: matieres.iter().map(|i| MatId(*i)).collect() };
        let mut u = || 0.5;
        let bruts = objets_bruts(&milieu, &mats, TALON_FAVORABLE, 1.0, (2.0, 6.0), &mut u);
        explorer(&bruts, &mats, &milieu, &reglages(), true, 2)
    }

    #[test]
    fn le_silex_donne_un_eclat_qui_coupe_et_perce() {
        let t = table(&[0, 7]);
        assert!(t.eclats > 0 && t.part_eclats() > 0.0);
        let besoins: BTreeSet<Besoin> = t.decouvertes.iter().map(|d| d.besoin).collect();
        assert!(besoins.contains(&Besoin::Couper) && besoins.contains(&Besoin::Percer), "{:?}", t.decouvertes);
        assert!(t.decouvertes.iter().all(|d| d.chemin.contains(&Geste::Frapper)));
    }

    #[test]
    fn la_quartzite_seule_ne_decouvre_rien() {
        // Sans ténacité au catalogue, la quartzite ne donne pas d'éclat (registre, L1).
        let t = table(&[1, 7]);
        assert_eq!(t.eclats, 0);
        assert!(t.decouvertes.is_empty(), "{:?}", t.decouvertes);
    }

    #[test]
    fn jaccard_de_deux_ensembles() {
        let a: BTreeSet<u8> = [1, 2, 3].into();
        let b: BTreeSet<u8> = [2, 3, 4].into();
        assert!((jaccard(&a, &b) - 0.5).abs() < 1e-12);
    }
}
