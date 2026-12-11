//! Le banc de la v1 de J1 (`J1-code.md`, pas 8) : le centre (modèle et témoins) et les deux bouts
//! discrets (modèle seul), sur les trois milieux provisoires.
//!
//! Usage : cargo run --release -p cairn-bac --example banc_j1 -- [fils] [graines par milieu] [jours] [centre|tout]
//! Sorties (hors git) : out/j1/journal/<machine>.jsonl (une ligne par run), out/j1/rapport.txt,
//! out/j1/fiches.md et out/j1/fiches_cle.csv (la clé de l'aveugle, à ne pas montrer aux classeurs).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use cairn_bac::atteignable::Besoin;
use cairn_bac::harnais::{Ligne, executer, mediane, points, rapport_c1b};
use cairn_bac::milieux::provisoires;
use cairn_bac::run::Mode;
use cairn_core::splitmix64;
use cairn_journal::{Enregistrement, Valeur, ajouter};
use cairn_matiere::catalogue::{Noms, depart};

fn main() {
    let mut a = std::env::args().skip(1);
    let fils: usize = a.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let graines: usize = a.next().and_then(|s| s.parse().ok()).unwrap_or(8);
    let jours: u64 = a.next().and_then(|s| s.parse().ok()).unwrap_or(25 * 365);
    let tout = a.next().as_deref() != Some("centre");
    let machine = std::fs::read_to_string("/etc/hostname").map(|s| s.trim().to_string()).unwrap_or_else(|_| "inconnue".into());
    let commit = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let mats = depart();
    let noms = Noms::depart();
    let milieux: Vec<_> = provisoires().into_iter().filter(|m| m.nom != "tout").collect();
    std::fs::create_dir_all("out/j1/journal").expect("out/j1");
    let fichier = std::path::PathBuf::from(format!("out/j1/journal/{machine}.jsonl"));
    let mut rapport = String::new();
    let _ = writeln!(rapport, "banc J1 v1 · commit {commit} · machine {machine} · {graines} graines × {} milieux · {jours} jours · {fils} fils", milieux.len());
    let mut centre: Vec<Ligne> = Vec::new();
    for point in points(jours).into_iter().filter(|p| tout || p.nom == "centre") {
        let t = std::time::Instant::now();
        let lignes = executer(&point, &milieux, &mats, graines, fils);
        for l in &lignes {
            let e = Enregistrement::new("run_j1", &machine)
                .avec("commit", Valeur::Texte(commit.clone()))
                .avec("point", Valeur::Texte(l.point.into()))
                .avec("milieu", Valeur::Texte(l.milieu.into()))
                .avec("graine", Valeur::Texte(format!("{:016x}", l.graine)))
                .avec("mode", Valeur::Texte(format!("{:?}", l.mode)))
                .avec("essais", Valeur::Entier(l.sortie.essais as i64))
                .avec("aire", Valeur::Nombre(l.sortie.aire))
                .avec("decouvertes", Valeur::Entier(l.sortie.decouvertes.len() as i64))
                .avec("premier_essai", Valeur::Entier(l.sortie.decouvertes.first().map_or(-1, |d| d.essai_bande as i64)))
                .avec("heures_essai_par_jour", Valeur::Nombre(l.sortie.heures_essai_par_jour))
                .avec("jours_feu", Valeur::Entier(l.sortie.jours_feu as i64))
                // J1 v2a : les éclats gardés (toutes roches) et les départs du camp.
                .avec("eclats_gardes", Valeur::Entier(l.sortie.taille.values().map(|t| t.gardes as i64).sum()))
                .avec("departs", Valeur::Entier(l.sortie.departs as i64))
                // Pas D : les essais faits sur un ouvrage, les objets gardés après chauffer puis tailler.
                .avec("chaines", Valeur::Entier(l.sortie.chaines as i64))
                .avec("chauffe_puis_taille", Valeur::Entier(l.sortie.chauffe_puis_taille as i64))
                .avec("duree_s", Valeur::Nombre(l.duree_s));
            ajouter(&fichier, &e).expect("journal");
        }
        let _ = writeln!(rapport, "\n== point {} ({:.0} s)", point.nom, t.elapsed().as_secs_f64());
        // Ce que rend chaque famille de runs.
        let mut familles: BTreeMap<&str, Vec<&Ligne>> = BTreeMap::new();
        for l in &lignes {
            let f = match l.mode {
                Mode::Modele => "modèle",
                Mode::Hasard(_) => "N-H",
                Mode::HasardRestreint(_) => "N-H restreint",
                Mode::Glouton(_) => "N-G",
                Mode::Neutre => "N-0",
            };
            familles.entry(f).or_default().push(l);
        }
        for (f, ls) in &familles {
            let n = ls.len() as f64;
            let avec = ls.iter().filter(|l| !l.sortie.decouvertes.is_empty()).count();
            let premier = mediane(ls.iter().filter_map(|l| l.sortie.decouvertes.first().map(|d| d.essai_bande as f64)).collect());
            let _ = writeln!(
                rapport,
                "  {f} : {} runs ; au moins une découverte {avec}/{} (C1) ; S moyen {:.2} ; premier essai réussi (médiane) {premier:.0} ; heures d'essai par jour {:.3} ; essais {:.0} ; durée {:.1} s",
                ls.len(),
                ls.len(),
                ls.iter().map(|l| l.sortie.decouvertes.len() as f64).sum::<f64>() / n,
                ls.iter().map(|l| l.sortie.heures_essai_par_jour).sum::<f64>() / n,
                ls.iter().map(|l| l.sortie.essais as f64).sum::<f64>() / n,
                ls.iter().map(|l| l.duree_s).sum::<f64>() / n,
            );
        }
        let mut hors: BTreeMap<&str, u64> = BTreeMap::new();
        for l in &lignes {
            for (k, v) in &l.sortie.hors_domaine {
                *hors.entry(k).or_insert(0) += v;
            }
        }
        let _ = writeln!(rapport, "  essais hors domaine : {hors:?}");
        if point.temoins {
            rapport.push_str(&rapport_c1b(&lignes));
            centre = lignes;
        }
    }
    // Les fiches du classeur : tirage stratifié (autant du modèle que de chaque nul), anonymisé.
    let source = |m: Mode| match m {
        Mode::Modele => Some("modèle"),
        Mode::Hasard(_) => Some("N-H"),
        Mode::Glouton(_) => Some("N-G"),
        _ => None,
    };
    let mut par_source: BTreeMap<&str, Vec<(String, &Ligne, usize)>> = BTreeMap::new();
    for l in &centre {
        if let Some(s) = source(l.mode) {
            for (k, d) in l.sortie.decouvertes.iter().enumerate() {
                let mats: Vec<&str> = d.matieres.iter().map(|m| noms.nom(*m)).collect();
                // Une chauffe au-delà de l'air ambiant (20 °C) se rapporte : la moitié scellée la lit.
                let chauffe = if d.chauffe_max_c > 20.0 { format!("{:.0} °C", d.chauffe_max_c) } else { "—".into() };
                let fiche = format!("{} | {:?} | {} | {chauffe} | {:.2}", nom_besoin(d.besoin), d.geste, mats.join(" + "), d.valeur);
                par_source.entry(s).or_default().push((fiche, l, k));
            }
        }
    }
    let n = par_source.values().map(Vec::len).min().unwrap_or(0);
    let mut tirees: Vec<(u64, String, String)> = Vec::new();
    for (s, v) in &par_source {
        let mut v: Vec<_> = v.iter().map(|(f, l, k)| (splitmix64(l.graine ^ (*k as u64) ^ s.len() as u64), f.clone(), format!("{s},{},{:016x},{:?},{k}", l.milieu, l.graine, l.mode))).collect();
        v.sort();
        tirees.extend(v.into_iter().take(n));
    }
    tirees.sort_by_key(|(h, _, _)| splitmix64(*h));
    let mut fiches = String::from("# Fiches de J1 v1 (anonymisées : ni run, ni graine, ni milieu, ni source)\n\n| fiche | besoin | geste | matériaux | chauffe maximale | performance (1 = la pratique sourcée) |\n|---|---|---|---|---|---|\n");
    let mut cle = String::from("fiche,source,milieu,graine,mode,rang\n");
    for (i, (_, f, c)) in tirees.iter().enumerate() {
        let _ = writeln!(fiches, "| F{:03} | {f} |", i + 1);
        let _ = writeln!(cle, "F{:03},{c}", i + 1);
    }
    std::fs::write("out/j1/fiches.md", fiches).expect("fiches");
    std::fs::write("out/j1/fiches_cle.csv", cle).expect("clé");
    let _ = writeln!(rapport, "\nfiches tirées : {} ({} par source)", tirees.len(), n);
    std::fs::write("out/j1/rapport.txt", &rapport).expect("rapport");
    print!("{rapport}");
}

fn nom_besoin(b: Besoin) -> &'static str {
    match b {
        Besoin::Couper => "couper une peau",
        Besoin::Percer => "percer une peau",
        Besoin::BriserOs => "briser un os",
        Besoin::Chaleur => "garder la chaleur",
    }
}
