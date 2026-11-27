//! La run de comparaison entre machines de J1 (`J1-code.md`, pas 9) : la première graine de la forêt
//! provisoire, 365 jours, au point central, le modèle puis N-H(0) sur son calendrier. Elle écrit
//! out/j1/comparaison/<machine>.jsonl, **sans durée** : deux machines qui rejouent les mêmes bits
//! écrivent le même fichier au champ `machine` près (comparer après l'avoir ôté, `J1-code.md` §2).
//!
//! Usage : cargo run --release -p cairn-bac --example comparaison_j1

use cairn_bac::harnais::{centre, graine};
use cairn_bac::milieux::provisoires;
use cairn_bac::run::{Mode, Sortie, run};
use cairn_core::splitmix64;
use cairn_journal::{Enregistrement, Valeur, ajouter};
use cairn_matiere::catalogue::depart;

/// Une empreinte de tout ce qu'une run rend, à l'ordre près.
fn empreinte(s: &Sortie) -> u64 {
    let mut h = splitmix64(s.essais) ^ s.aire.to_bits();
    for d in &s.decouvertes {
        h = splitmix64(h ^ d.essai_bande ^ d.valeur.to_bits() ^ d.chauffe_max_c.to_bits() ^ d.jour.rotate_left(17));
    }
    for (k, v) in &s.calendrier.iter().enumerate().filter(|(_, v)| **v > 0).collect::<Vec<_>>() {
        h = splitmix64(h ^ (*k as u64) ^ (u64::from(**v) << 40));
    }
    for (k, v) in &s.hors_domaine {
        h = splitmix64(h ^ (k.len() as u64) ^ v);
    }
    splitmix64(h ^ s.croyances_par_humain.to_bits() ^ s.heures_essai_par_jour.to_bits())
}

fn main() {
    let machine = std::fs::read_to_string("/etc/hostname").map(|s| s.trim().to_string()).unwrap_or_else(|_| "inconnue".into());
    let mats = depart();
    let foret = &provisoires()[0];
    let (reglages, constantes) = centre(365);
    let g = graine(0, 0);
    let modele = run(g, foret, &mats, &reglages, &constantes, Mode::Modele, None);
    let nh = run(g, foret, &mats, &reglages, &constantes, Mode::Hasard(0), Some(&modele.calendrier));
    std::fs::create_dir_all("out/j1/comparaison").expect("out/j1/comparaison");
    let fichier = std::path::PathBuf::from(format!("out/j1/comparaison/{machine}.jsonl"));
    let _ = std::fs::remove_file(&fichier);
    for (mode, s) in [("Modele", &modele), ("Hasard(0)", &nh)] {
        let e = Enregistrement::new("comparaison_j1", &machine)
            .avec("graine", Valeur::Texte(format!("{g:016x}")))
            .avec("mode", Valeur::Texte(mode.into()))
            .avec("essais", Valeur::Entier(s.essais as i64))
            .avec("aire", Valeur::Nombre(s.aire))
            .avec("decouvertes", Valeur::Entier(s.decouvertes.len() as i64))
            .avec("empreinte", Valeur::Texte(format!("{:016x}", empreinte(s))));
        ajouter(&fichier, &e).expect("journal");
        println!("{mode} : essais {}, aire {}, découvertes {}, empreinte {:016x}", s.essais, s.aire, s.decouvertes.len(), empreinte(s));
    }
    println!("{}", fichier.display());
}
