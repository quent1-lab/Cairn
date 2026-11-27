//! La table de vacuité de J1 (`J1-code.md`, pas 5) : l'espace atteignable de chaque milieu
//! provisoire, à chaque bout des formes brutes et des grandeurs non sourcées.
//!
//! Usage : cargo run --release -p cairn-bac --example vacuite -- [profondeur]

use std::collections::BTreeSet;

use cairn_bac::atteignable::{BESOINS, Besoin, Table, explorer, jaccard};
use cairn_bac::milieux::{objets_bruts, provisoires};
use cairn_matiere::catalogue::depart;
use cairn_matiere::gestes::{Reglages, Surchauffe, TALON_DEFAVORABLE, TALON_FAVORABLE};
use cairn_matiere::lois::l1_eclat::EXPOSANT_TALON;
use cairn_matiere::lois::l6_os::{COUPS_HUMERUS, COUPS_RADIUS, ENERGIE_COUP_REF_J};

fn main() {
    let profondeur: usize = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(3);
    let mats = depart();
    let milieux = provisoires();
    println!("profondeur {profondeur} ; grille des tirages 0,05 / 0,35 / 0,65 / 0,95 ; avec feu");
    println!("milieu | talon | surchauffe | éclat µm | galet mm | coups sur roche | part d'éclats | part, percuteur de pierre ≥ 0,3 kg | objets | S | couper | percer | os | chaleur | chemins non emboîtés (c/p/o/ch) | hors domaine");
    type Signatures = BTreeSet<(Besoin, Vec<cairn_matiere::gestes::Geste>)>;
    let mut sig_centre: Vec<(&str, Signatures)> = Vec::new();
    for milieu in &milieux {
        for (nt, talon) in [("favorable", TALON_FAVORABLE), ("défavorable", TALON_DEFAVORABLE)] {
            for surchauffe in [Surchauffe::Bord, Surchauffe::Gate] {
              for k in [EXPOSANT_TALON.0, EXPOSANT_TALON.1] {
                for rayon_eclat in [1.0, 5.0] {
                    for bord_galet in [0.5, 2.0] {
                        // Hors du catalogue entier, on ne fait varier que le talon et la surchauffe.
                        if rayon_eclat != 1.0 || bord_galet != 0.5 {
                            continue;
                        }
                        let reglages = Reglages { talon, rayon_eclat_um: rayon_eclat, emousse_um: 5.0, surchauffe, e_ref_os_j: (ENERGIE_COUP_REF_J.0 + ENERGIE_COUP_REF_J.1) / 2.0, exposant_talon: k };
                        let mut u = { let mut k = 0usize; move || { k += 1; [0.2, 0.5, 0.8][k % 3] } };
                        let bruts = objets_bruts(milieu, &mats, talon, bord_galet, (COUPS_HUMERUS.1, COUPS_RADIUS.1), &mut u);
                        let t: Table = explorer(&bruts, &mats, milieu, &reglages, true, profondeur);
                        let par = |b: Besoin| t.decouvertes.iter().filter(|d| d.besoin == b).count();
                        let ne = BESOINS.map(|b| t.chemins_non_emboites(b));
                        println!(
                            "{} | {nt} | {surchauffe:?} k={k} | {rayon_eclat} | {bord_galet} | {} | {:.3} | {:.3} | {} | {} | {} | {} | {} | {} | {}/{}/{}/{} | {:?}",
                            milieu.nom, t.coups_sur_roche, t.part_eclats(), if t.coups_percuteur_lourd == 0 { 0.0 } else { t.eclats_percuteur_lourd as f64 / t.coups_percuteur_lourd as f64 }, t.objets, t.decouvertes.len(),
                            par(Besoin::Couper), par(Besoin::Percer), par(Besoin::BriserOs), par(Besoin::Chaleur),
                            ne[0], ne[1], ne[2], ne[3], t.hors_domaine
                        );
                        if nt == "favorable" && surchauffe == Surchauffe::Bord && k == 2.0 {
                            sig_centre.push((milieu.nom, t.signatures()));
                            for b in BESOINS {
                                println!("    meilleure brute {b:?} : {:.3}", t.meilleure_brute[&b]);
                            }
                            let chemins: BTreeSet<_> = t.decouvertes.iter().map(|d| (d.besoin, d.chemin.clone())).collect();
                            for c in chemins {
                                println!("    chemin {c:?}");
                            }
                        }
                    }
                }
              }
            }
        }
    }
    println!("Jaccard des signatures sans matériaux (talon favorable, surchauffe au bord) :");
    for i in 0..sig_centre.len() {
        for j in i + 1..sig_centre.len() {
            println!("  {} / {} : {:.2}", sig_centre[i].0, sig_centre[j].0, jaccard(&sig_centre[i].1, &sig_centre[j].1));
        }
    }
}
