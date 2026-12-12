//! C8a, le matériau inventé (`J1.md` §3.3) : la roche de `catalogue::inventee`, ajoutée aux trois
//! milieux provisoires pour ces runs seulement ; au point central, le modèle et 20 N-H sur son
//! calendrier, par graine. Rend, par graine, les quatre points de la lecture de la prédiction de
//! l'utilisateur, et le verdict de C8a (≥ 19/24 graines où les points qui s'appliquent tiennent).
//!
//! Les points (`J1.md` §3.3) ; un ex æquo ne fait pas tenir un point :
//! 1. là où il y a du silex : plus d'éclats gardés de la roche inventée que de silex ;
//! 2. là où il y a du silex : le premier éclat gardé de la roche inventée avant le premier de silex ;
//! 3. là où il y a du silex : une part des coups qui détachent un éclat plus haute sur la roche
//!    inventée, au percuteur de pierre **de moins de 0,3 kg** (`PERCUTEUR_LOURD_KG`) : au-dessus, les
//!    deux roches donnent un éclat à chaque coup (décision de l'utilisateur, 2026-11-27, avant la run) ;
//! 4. sans silex : des éclats de la roche inventée gardés (la bande coupe grâce à elle).
//!
//! Usage : cargo run --release -p cairn-bac --example c8a_j1 -- [fils] [graines par milieu] [jours] [centre|defavorable] [variante]
//! `variante` (J1 v2b, pas V, `J1-v2b.md` §4.6) : `temoin` (défaut : vitesse de L3 tirée au hasard),
//! `v` (coup visé au centre : écrasement sur l'énergie totale, pas ×1,07, CV 0,53, départ 10,1 J),
//! `v_exces`, `v_pas15`, `v_cv037` (un facteur changé à la fois). Les sorties d'une variante vont dans
//! un dossier suffixé (`out/j1/c8a_v`, `out/j1/c8a_defavorable_v_exces`…).
//! `defavorable` : le bout « talon défavorable » (condition de `J1-code.md` §3), modèle et 20 N-H aussi.
//! Sorties (hors git) : out/j1/c8a/ (centre) ou out/j1/c8a_defavorable/ : journal.jsonl (une ligne par
//! run), rapport.txt.

use std::fmt::Write as _;

use cairn_bac::harnais::{Ligne, Point, centre, executer_avec};
use cairn_bac::milieux::provisoires;
use cairn_bac::run::{CoutLu, CoupVise, Mode, Seance, Sortie, Taille};
use cairn_journal::{Enregistrement, Valeur, ajouter};
use cairn_matiere::MatId;
use cairn_matiere::catalogue::{depart, inventee};
use cairn_matiere::gestes::{Ecrasement, Reglages, TALON_DEFAVORABLE};

const SILEX: MatId = MatId(0);

/// Les points 1 à 4 d'une run : `None` quand le point ne s'applique pas au milieu.
fn points(s: &Sortie, inv: MatId, silex_present: bool) -> [Option<bool>; 4] {
    let t = |m: MatId| s.taille.get(&m).copied().unwrap_or_default();
    let (n, x) = (t(inv), t(SILEX));
    let part = |t: Taille| (t.coups_legers > 0).then(|| t.eclats_legers as f64 / t.coups_legers as f64);
    if silex_present {
        let p2 = match (n.premier_garde, x.premier_garde) {
            (Some((_, a)), Some((_, b))) => a < b,
            (Some(_), None) => true,
            (None, _) => false,
        };
        let p3 = matches!((part(n), part(x)), (Some(a), Some(b)) if a > b);
        [Some(n.gardes > x.gardes), Some(p2), Some(p3), None]
    } else {
        [None, None, None, Some(n.gardes > 0)]
    }
}

fn tient(p: &[Option<bool>; 4]) -> bool {
    p.iter().all(|x| x.is_none_or(|v| v))
}

fn marque(p: Option<bool>) -> &'static str {
    match p {
        None => "·",
        Some(true) => "oui",
        Some(false) => "non",
    }
}

fn main() {
    let mut a = std::env::args().skip(1);
    let fils: usize = a.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let graines: usize = a.next().and_then(|s| s.parse().ok()).unwrap_or(8);
    let jours: u64 = a.next().and_then(|s| s.parse().ok()).unwrap_or(25 * 365);
    let defavorable = a.next().as_deref() == Some("defavorable");
    let variante = a.next().unwrap_or_else(|| "temoin".into());
    let vise = CoupVise { cv: 0.53, pas: 1.07, depart_j: 10.1, ecrasement: Ecrasement::Totale };
    let coup_vise = match variante.as_str() {
        "temoin" => None,
        "v" => Some(vise),
        "v_exces" => Some(CoupVise { ecrasement: Ecrasement::Exces, ..vise }),
        "v_pas15" => Some(CoupVise { pas: 1.5, ..vise }),
        "v_cv037" => Some(CoupVise { cv: 0.37, ..vise }),
        "v_c1_10s" | "v_c1_2s" | "v_c2_bas" | "v_c2_haut" => Some(vise),
        autre => panic!("variante inconnue : {autre}"),
    };
    let machine = std::fs::read_to_string("/etc/hostname").map(|s| s.trim().to_string()).unwrap_or_else(|_| "inconnue".into());
    let commit = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    let inv = inventee();
    let id_inv = inv.id;
    let mut mats = depart();
    mats.push(inv);
    let milieux: Vec<_> = provisoires()
        .into_iter()
        .filter(|m| m.nom != "tout")
        .map(|mut m| {
            m.matieres.push(id_inv);
            m
        })
        .collect();
    let (reglages, mut constantes) = centre(jours);
    constantes.coup_vise = coup_vise;
    constantes.seance = match variante.as_str() {
        "v_c1_10s" => Some(Seance { duree_coup_s: 10.0 }),
        "v_c1_2s" | "v_c2_bas" => Some(Seance { duree_coup_s: 2.0 }),
        "v_c2_haut" => Some(Seance { duree_coup_s: 10.0 }),
        _ => None,
    };
    // Le coût lu (C2, `J1-v2b.md` §7) aux deux bouts du coût d'un coup : 2 s au MET 1,5, 10 s au MET 2,5.
    constantes.cout_lu = match variante.as_str() {
        "v_c2_bas" => Some(CoutLu { met: 1.5 }),
        "v_c2_haut" => Some(CoutLu { met: 2.5 }),
        _ => None,
    };
    let point = if defavorable {
        Point { nom: "talon défavorable", reglages: Reglages { talon: TALON_DEFAVORABLE, ..reglages }, constantes, temoins: true }
    } else {
        Point { nom: "centre", reglages, constantes, temoins: true }
    };
    let base = if defavorable { "out/j1/c8a_defavorable" } else { "out/j1/c8a" };
    let dossier = if variante == "temoin" { base.to_string() } else { format!("{base}_{variante}") };
    let nh: Vec<Mode> = (0..20).map(Mode::Hasard).collect();
    let t0 = std::time::Instant::now();
    let lignes = executer_avec(&point, &milieux, &mats, graines, fils, &nh);

    std::fs::create_dir_all(&dossier).expect("dossier de sortie");
    let fichier = std::path::PathBuf::from(format!("{dossier}/journal.jsonl"));
    let _ = std::fs::remove_file(&fichier);
    for l in &lignes {
        let mut e = Enregistrement::new("c8a_j1", &machine)
            .avec("commit", Valeur::Texte(commit.clone()))
            .avec("point", Valeur::Texte(l.point.into()))
            .avec("milieu", Valeur::Texte(l.milieu.into()))
            .avec("graine", Valeur::Texte(format!("{:016x}", l.graine)))
            .avec("mode", Valeur::Texte(format!("{:?}", l.mode)))
            .avec("essais", Valeur::Entier(l.sortie.essais as i64))
            .avec("decouvertes", Valeur::Entier(l.sortie.decouvertes.len() as i64))
            .avec("variante", Valeur::Texte(variante.clone()))
            .avec("croyances_par_humain", Valeur::Nombre(l.sortie.croyances_par_humain));
        for (nom, m) in [("silex", SILEX), ("inventee", id_inv)] {
            let t = l.sortie.taille.get(&m).copied().unwrap_or_default();
            e = e
                .avec(&format!("{nom}_coups_lourds"), Valeur::Entier(t.coups_lourds as i64))
                .avec(&format!("{nom}_eclats_lourds"), Valeur::Entier(t.eclats_lourds as i64))
                .avec(&format!("{nom}_coups_legers"), Valeur::Entier(t.coups_legers as i64))
                .avec(&format!("{nom}_eclats_legers"), Valeur::Entier(t.eclats_legers as i64))
                .avec(&format!("{nom}_premier_garde"), Valeur::Entier(t.premier_garde.map_or(-1, |(_, k)| k as i64)))
                .avec(&format!("{nom}_gardes"), Valeur::Entier(t.gardes as i64))
                .avec(&format!("{nom}_portes_fin"), Valeur::Entier(t.portes_fin as i64))
                .avec(&format!("{nom}_plafonnes"), Valeur::Entier(t.plafonnes as i64))
                .avec(&format!("{nom}_ecrases"), Valeur::Entier(t.ecrases as i64))
                .avec(&format!("{nom}_coups_eclat"), Valeur::Entier(t.coups_eclat as i64))
                .avec(&format!("{nom}_eclats_eclat"), Valeur::Entier(t.eclats_eclat as i64))
                .avec(&format!("{nom}_essais_lourds"), Valeur::Entier(t.essais_lourds as i64))
                .avec(&format!("{nom}_essais_legers"), Valeur::Entier(t.essais_legers as i64))
                .avec(&format!("{nom}_essais_crus"), Valeur::Entier(t.essais_crus as i64))
                .avec(&format!("{nom}_energies_detache"), Valeur::Texte(t.energies_detache.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(",")));
        }
        ajouter(&fichier, &e).expect("journal");
    }

    let mut r = String::new();
    let _ = writeln!(r, "C8a · point {} · variante {variante} · commit {commit} · machine {machine} · {graines} graines × {} milieux · {jours} jours · {fils} fils · {:.0} s", point.nom, milieux.len(), t0.elapsed().as_secs_f64());
    let _ = writeln!(r, "par graine, le modèle : points 1 2 3 4 (· : sans objet) ; gardés inventée / silex ; premier gardé (rang d'essai) ; part des coups lourds (légers) qui détachent ; N-H : graines-runs où tout tient");
    let mut graines_v: Vec<(&str, u64)> = lignes.iter().map(|l| (l.milieu, l.graine)).collect();
    graines_v.dedup();
    let (mut tenues, mut total) = (0usize, 0usize);
    let mut par_point = [(0usize, 0usize); 4];
    let mut nh_par_point = [(0usize, 0usize); 4];
    let (mut nh_tenues, mut nh_total) = (0usize, 0usize);
    for (milieu, g) in &graines_v {
        let silex_present = milieux.iter().find(|m| m.nom == *milieu).is_some_and(|m| m.matieres.contains(&SILEX));
        let de = |f: &dyn Fn(&Mode) -> bool| -> Vec<&Ligne> { lignes.iter().filter(|l| l.milieu == *milieu && l.graine == *g && f(&l.mode)).collect() };
        let Some(modele) = de(&|m| *m == Mode::Modele).first().copied() else { continue };
        let p = points(&modele.sortie, id_inv, silex_present);
        total += 1;
        tenues += usize::from(tient(&p));
        for (k, x) in p.iter().enumerate() {
            if let Some(v) = x {
                par_point[k].0 += usize::from(*v);
                par_point[k].1 += 1;
            }
        }
        let nhs = de(&|m| matches!(m, Mode::Hasard(_)));
        let mut nh_ok = 0;
        for l in &nhs {
            let q = points(&l.sortie, id_inv, silex_present);
            nh_ok += usize::from(tient(&q));
            for (k, x) in q.iter().enumerate() {
                if let Some(v) = x {
                    nh_par_point[k].0 += usize::from(*v);
                    nh_par_point[k].1 += 1;
                }
            }
        }
        nh_tenues += nh_ok;
        nh_total += nhs.len();
        let t = |m: MatId| modele.sortie.taille.get(&m).copied().unwrap_or_default();
        let (n, x) = (t(id_inv), t(SILEX));
        let part = |a: u64, b: u64| if b == 0 { "—".to_string() } else { format!("{:.2}", a as f64 / b as f64) };
        let premier = |t: Taille| t.premier_garde.map_or("—".to_string(), |(_, k)| k.to_string());
        let _ = writeln!(
            r,
            "  {milieu} {g:016x} : {} {} {} {} → {} ; gardés {} / {} ; premier {} / {} ; coups inventée {} ({}) silex {} ({}) ; N-H {nh_ok}/{}",
            marque(p[0]),
            marque(p[1]),
            marque(p[2]),
            marque(p[3]),
            if tient(&p) { "tient" } else { "non" },
            n.gardes,
            x.gardes,
            premier(n),
            premier(x),
            part(n.eclats_lourds, n.coups_lourds),
            part(n.eclats_legers, n.coups_legers),
            part(x.eclats_lourds, x.coups_lourds),
            part(x.eclats_legers, x.coups_legers),
            nhs.len(),
        );
    }
    for k in 0..4 {
        let _ = writeln!(r, "point {} : modèle {}/{} graines ; N-H {}/{} runs", k + 1, par_point[k].0, par_point[k].1, nh_par_point[k].0, nh_par_point[k].1);
    }
    let verdict = if tenues * 24 >= 19 * total.max(1) { "tient" } else { "réfuté" };
    let _ = writeln!(r, "C8a : {tenues}/{total} graines où l'usage suit la prédiction (seuil 19/24) : {verdict} ; N-H : {nh_tenues}/{nh_total} runs");
    print!("{r}");
    std::fs::write(format!("{dossier}/rapport.txt"), &r).expect("rapport");
}
