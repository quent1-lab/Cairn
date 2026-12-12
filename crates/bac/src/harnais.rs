//! Le harnais des runs de J1 (`J1-code.md`, pas 8) : le point central de la v1, les graines, le
//! modèle et ses témoins, en parallèle par graine ; une ligne de journal par run ; le rapport des
//! critères (`J1.md` §3.1) ; les fiches du classeur, tirées et anonymisées.
//!
//! Chaque graine est une unité de travail : la run du modèle d'abord (elle donne le calendrier), puis
//! ses témoins. Les unités se répartissent sur des fils ; une run ne dépend que de sa graine, donc
//! l'ordre d'exécution ne change aucun bit.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use cairn_core::splitmix64;
use cairn_matiere::Materiau;
use cairn_matiere::gestes::{Reglages, Surchauffe, TALON_DEFAVORABLE, TALON_FAVORABLE};

use crate::milieux::Milieu;
use crate::run::{Constantes, Mode, Sortie, run};

/// Le point central de la v1 (`J1-code.md` §3 ; `J1-nuls.md` v2.2).
pub fn centre(jours: u64) -> (Reglages, Constantes) {
    let geo = |a: f64, b: f64| (a * b).sqrt();
    let reglages = Reglages {
        talon: TALON_FAVORABLE,
        rayon_eclat_um: geo(1.0, 5.0),
        emousse_um: geo(5.0, 20.0),
        surchauffe: Surchauffe::Bord,
        e_ref_os_j: geo(21.5, 28.3),
        exposant_talon: 2.5,
    };
    let constantes = Constantes {
        humains: 25,
        jours,
        heures_libres_par_jour: geo(2.6, 4.3),
        cout_essai_h: 1.0,
        gain_a_priori: 0.1,
        confiance: [1.0, 0.5, 0.25],
        seuil_confiance: 0.5,
        p_voir: 0.2,
        fidelite_recit: 0.5,
        aire_km2: 210.0,
        efficacite_allumage: 1.0,
        coups_os: (2.0, 6.0),
        rayon_bord_galet_mm: geo(0.5, 2.0),
        pa_pa: 750.0,
        // v2a, pas B : Marlowe 2005, médiane 5,5 et moyenne 7,4 départs par an ; part emportée libre,
        // centre 0,25 entre les bouts 0 et 0,5 (relecture de la session sim, `J1-v2.md` §4).
        departs_par_an: geo(5.5, 7.4),
        part_emportee: 0.25,
        // v2a, pas D : paramètre de cognition, libre, bouts ×0,5 et ×2.
        confiance_chaine: 0.5,
        coup_vise: None,
        seance: None,
        cout_lu: None,
    };
    (reglages, constantes)
}

/// Un point du plan : son nom et ses réglages.
#[derive(Debug, Clone)]
pub struct Point {
    pub nom: &'static str,
    pub reglages: Reglages,
    pub constantes: Constantes,
    /// Les témoins tournent-ils à ce point ? (Les bouts discrets : le modèle seul.)
    pub temoins: bool,
}

/// Le centre, puis les deux bouts discrets (talon défavorable, silex gâté), un facteur à la fois.
pub fn points(jours: u64) -> Vec<Point> {
    let (r, c) = centre(jours);
    vec![
        Point { nom: "centre", reglages: r, constantes: c.clone(), temoins: true },
        Point { nom: "talon défavorable", reglages: Reglages { talon: TALON_DEFAVORABLE, ..r }, constantes: c.clone(), temoins: false },
        Point { nom: "silex gâté", reglages: Reglages { surchauffe: Surchauffe::Gate, ..r }, constantes: c.clone(), temoins: false },
        Point { nom: "rien emporté", reglages: r, constantes: Constantes { part_emportee: 0.0, ..c.clone() }, temoins: false },
        Point { nom: "moitié emportée", reglages: r, constantes: Constantes { part_emportee: 0.5, ..c.clone() }, temoins: false },
        Point { nom: "chaîne ×0,5", reglages: r, constantes: Constantes { confiance_chaine: 0.25, ..c.clone() }, temoins: false },
        Point { nom: "chaîne ×2", reglages: r, constantes: Constantes { confiance_chaine: 1.0, ..c }, temoins: false },
    ]
}

/// La graine n°k d'un milieu.
pub fn graine(milieu: usize, k: usize) -> u64 {
    splitmix64(0x4A31_0000 + (milieu as u64) * 1000 + k as u64)
}

/// Une run faite : où, quoi, ce qu'elle rend, combien de temps elle a pris.
#[derive(Debug, Clone)]
pub struct Ligne {
    pub point: &'static str,
    pub milieu: &'static str,
    pub graine: u64,
    pub mode: Mode,
    pub sortie: Sortie,
    pub duree_s: f64,
}

/// Les témoins d'une graine : 20 N-H, 20 N-H restreints, 20 gloutons, une physique neutre.
pub fn temoins() -> Vec<Mode> {
    let mut v: Vec<Mode> = (0..20).map(Mode::Hasard).collect();
    v.extend((0..20).map(Mode::HasardRestreint));
    v.extend((0..20).map(Mode::Glouton));
    v.push(Mode::Neutre);
    v
}

/// Fait tourner un point sur `graines` graines par milieu, sur `fils` fils.
/// Rend les lignes **triées** (milieu, graine, mode) : le journal s'écrit depuis elles, jamais dans
/// l'ordre où les fils finissent (relecture de la session sim : deux runs identiques donnent alors le
/// même fichier).
pub fn executer(point: &Point, milieux: &[Milieu], materiaux: &[Materiau], graines: usize, fils: usize) -> Vec<Ligne> {
    executer_avec(point, milieux, materiaux, graines, fils, &temoins())
}

/// [`executer`], avec la liste des témoins donnée (C8a : les 20 N-H seulement).
pub fn executer_avec(point: &Point, milieux: &[Milieu], materiaux: &[Materiau], graines: usize, fils: usize, temoins: &[Mode]) -> Vec<Ligne> {
    let unites: Vec<(usize, usize)> = (0..milieux.len()).flat_map(|m| (0..graines).map(move |k| (m, k))).collect();
    let suivante = AtomicUsize::new(0);
    let lignes = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..fils.max(1) {
            s.spawn(|| {
                loop {
                    let i = suivante.fetch_add(1, Ordering::Relaxed);
                    let Some(&(m, k)) = unites.get(i) else { break };
                    let milieu = &milieux[m];
                    let g = graine(m, k);
                    let t = Instant::now();
                    let modele = run(g, milieu, materiaux, &point.reglages, &point.constantes, Mode::Modele, None);
                    let mut faites = vec![Ligne { point: point.nom, milieu: milieu.nom, graine: g, mode: Mode::Modele, sortie: modele.clone(), duree_s: t.elapsed().as_secs_f64() }];
                    if point.temoins {
                        for &mode in temoins {
                            let t = Instant::now();
                            let sortie = run(g, milieu, materiaux, &point.reglages, &point.constantes, mode, Some(&modele.calendrier));
                            faites.push(Ligne { point: point.nom, milieu: milieu.nom, graine: g, mode, sortie, duree_s: t.elapsed().as_secs_f64() });
                        }
                    }
                    lignes.lock().expect("lignes").extend(faites);
                }
            });
        }
    });
    let mut v = lignes.into_inner().expect("lignes");
    // L'ordre d'achèvement dépend des fils ; le rapport, lui, se lit dans un ordre fixe.
    v.sort_by_key(|l| (l.milieu, l.graine, format!("{:?}", l.mode)));
    v
}

/// La médiane d'une liste.
pub fn mediane(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n == 0 { f64::NAN } else if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}

/// C1b sur un ensemble de lignes (un point) : pour chaque graine, le modèle contre la médiane des 20
/// N-H, en rapport d'aires ; puis la zone du verdict (`J1.md` §3.1). Rend le texte du rapport.
pub fn rapport_c1b(lignes: &[Ligne]) -> String {
    let mut out = String::new();
    let mut au_dessus = 0;
    let mut total = 0;
    let mut cvs = Vec::new();
    let mut graines: Vec<(&str, u64)> = lignes.iter().map(|l| (l.milieu, l.graine)).collect();
    graines.dedup();
    for (milieu, g) in &graines {
        let de = |f: &dyn Fn(&Mode) -> bool| -> Vec<f64> { lignes.iter().filter(|l| l.milieu == *milieu && l.graine == *g && f(&l.mode)).map(|l| l.sortie.aire).collect() };
        let modele = de(&|m| *m == Mode::Modele);
        let nh = de(&|m| matches!(m, Mode::Hasard(_)));
        if modele.is_empty() || nh.is_empty() {
            continue;
        }
        let med = mediane(nh.clone());
        let moyenne = nh.iter().sum::<f64>() / nh.len() as f64;
        let ecart = (nh.iter().map(|x| (x - moyenne) * (x - moyenne)).sum::<f64>() / nh.len() as f64).sqrt();
        if moyenne > 0.0 {
            cvs.push(ecart / moyenne);
        }
        let rapport = if med > 0.0 { modele[0] / med } else { f64::NAN };
        total += 1;
        // Un ex æquo compte contre le modèle.
        au_dessus += usize::from(modele[0] > med);
        out.push_str(&format!("  {milieu} graine {g:016x} : aire modèle {:.0}, médiane N-H {med:.0}, rapport {rapport:.5}\n", modele[0]));
    }
    let cv = mediane(cvs);
    let plus_petit = 1.0 + 1.1 * cv;
    let zone = if au_dessus * 24 >= 19 * total.max(1) {
        "tient"
    } else if au_dessus * 24 <= 5 * total.max(1) || plus_petit <= 1.5 {
        "manqué"
    } else {
        "non concluant"
    };
    out.push_str(&format!("C1b : {au_dessus}/{total} graines au-dessus de la médiane de N-H ; CV médian des aires de N-H {cv:.4} ; plus petit rapport détectable {plus_petit:.4} ; zone : {zone}\n"));
    out
}
