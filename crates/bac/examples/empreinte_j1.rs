//! L'empreinte d'une run de J1 : la sortie complète du modèle et d'un témoin au hasard (N-H, au
//! calendrier du modèle), au point central, pour comparer deux commits au bit près (`cmp`).
//!
//! Usage : cargo run --release -p cairn-bac --example empreinte_j1 -- <graine> <milieu 0-2> <part emportée> <jours> > empreinte.txt

use cairn_bac::harnais::centre;
use cairn_bac::milieux::provisoires;
use cairn_bac::run::{Constantes, Mode, run};
use cairn_matiere::catalogue::depart;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize, defaut: &str| a.get(i).cloned().unwrap_or_else(|| defaut.to_string());
    let graine: u64 = arg(0, "42").parse().expect("graine");
    let milieu: usize = arg(1, "0").parse().expect("milieu");
    let part_emportee: f64 = arg(2, "0.25").parse().expect("part emportée");
    let jours: u64 = arg(3, "3650").parse().expect("jours");
    let mats = depart();
    let m = &provisoires()[milieu];
    let (reglages, c) = centre(jours);
    let c = Constantes { part_emportee, ..c };
    let modele = run(graine, m, &mats, &reglages, &c, Mode::Modele, None);
    let hasard = run(graine, m, &mats, &reglages, &c, Mode::Hasard(0), Some(&modele.calendrier));
    println!("{modele:?}");
    println!("{hasard:?}");
}
