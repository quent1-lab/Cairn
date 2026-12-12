//! Une run de J1, pour mesurer sa durée et lire sa sortie (`J1-code.md`, pas 6).
//!
//! Usage : cargo run --release -p cairn-bac --example une_run -- [graine] [jours] [modele|hasard|neutre] [part emportée]

use std::time::Instant;

use cairn_bac::milieux::provisoires;
use cairn_bac::run::{Constantes, Mode, run};
use cairn_matiere::catalogue::depart;
use cairn_matiere::gestes::{Reglages, Surchauffe, TALON_FAVORABLE};

fn main() {
    let mut a = std::env::args().skip(1);
    let graine: u64 = a.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let jours: u64 = a.next().and_then(|s| s.parse().ok()).unwrap_or(25 * 365);
    let mode = match a.next().as_deref() {
        Some("hasard") => Mode::Hasard(0),
        Some("neutre") => Mode::Neutre,
        _ => Mode::Modele,
    };
    let part_emportee: f64 = a.next().and_then(|s| s.parse().ok()).unwrap_or(0.25);
    let mats = depart();
    let foret = &provisoires()[0];
    let reglages = Reglages { talon: TALON_FAVORABLE, rayon_eclat_um: 1.0, emousse_um: 5.0, surchauffe: Surchauffe::Bord, e_ref_os_j: 24.9, exposant_talon: 2.0 };
    // Valeurs provisoires du point central (`J1-code.md` §3, à écrire avant toute run de mesure).
    let c = Constantes {
        humains: 25,
        jours,
        heures_libres_par_jour: 4.0,
        cout_essai_h: 1.0,
        gain_a_priori: 0.1,
        confiance: [1.0, 0.5, 0.25],
        seuil_confiance: 0.5,
        p_voir: 0.2,
        fidelite_recit: 0.5,
        aire_km2: 210.0,
        efficacite_allumage: 1.0,
        coups_os: (2.0, 6.0),
        rayon_bord_galet_mm: 1.0,
        pa_pa: 0.0,
        // v2a, pas B : le centre du plan (`harnais::centre`).
        departs_par_an: (5.5f64 * 7.4).sqrt(),
        part_emportee,
        confiance_chaine: 0.5,
        coup_vise: None,
        seance: None,
        cout_lu: None,
    };
    let t = Instant::now();
    let s = match mode {
        Mode::Modele => run(graine, foret, &mats, &reglages, &c, mode, None),
        _ => {
            let m = run(graine, foret, &mats, &reglages, &c, Mode::Modele, None);
            println!("(run du modèle pour le calendrier : {:.2} s)", t.elapsed().as_secs_f64());
            run(graine, foret, &mats, &reglages, &c, mode, Some(&m.calendrier))
        }
    };
    println!("{mode:?}, graine {graine}, {jours} jours, forêt provisoire : {:.2} s", t.elapsed().as_secs_f64());
    println!("essais {} ; heures d'essai par humain et par jour {:.2} ; jours de feu {}", s.essais, s.heures_essai_par_jour, s.jours_feu);
    println!("découvertes : {:?}", s.decouvertes);
    println!("aire {:.0} ; croyances par humain {:.0} ; hors domaine {:?}", s.aire, s.croyances_par_humain, s.hors_domaine);
    let ans = jours as f64 / 365.0;
    for (m, t) in &s.taille {
        println!("roche {} : éclats gardés {} ({:.2} par humain et par an) ; coups lourds {} / éclats {} ; légers {} / {}", m.0, t.gardes, t.gardes as f64 / (c.humains as f64 * ans), t.coups_lourds, t.eclats_lourds, t.coups_legers, t.eclats_legers);
    }
    println!("essais sur un ouvrage {} ; gardés après chauffer puis tailler {}", s.chaines, s.chauffe_puis_taille);
    println!("départs du camp {} ({:.1} par an), part emportée {part_emportee}", s.departs, s.departs as f64 / ans);
}
