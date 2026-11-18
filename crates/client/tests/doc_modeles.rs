//! La documentation publique (`site/doc/modeles.json`) ne doit pas dériver du
//! code : chaque fichier qu'elle cite existe, chaque fonction citée y est
//! définie, chaque lien relie deux modèles déclarés, et chaque module de la
//! simulation est rattaché à un modèle. Quand la session sim ajoute ou renomme
//! un module, ce test casse et dit lequel : la doc se met à jour.
//!
//! Lecture du JSON à la main (quelques motifs `"clé": [...]`), sans dépendance.

use std::path::{Path, PathBuf};

fn racine() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn doc() -> String {
    std::fs::read_to_string(racine().join("crates/client/site/doc/modeles.json")).expect("modeles.json")
}

/// Les chaînes de toutes les listes `"clé": [ "a", "b" ]` du texte.
fn listes(texte: &str, cle: &str) -> Vec<String> {
    let motif = format!("\"{cle}\": [");
    let mut out = Vec::new();
    let mut reste = texte;
    while let Some(i) = reste.find(&motif) {
        reste = &reste[i + motif.len()..];
        let fin = reste.find(']').expect("liste fermée");
        out.extend(reste[..fin].split(',').map(|s| s.trim().trim_matches('"').to_string()).filter(|s| !s.is_empty()));
        reste = &reste[fin..];
    }
    out
}

/// Les valeurs de tous les champs `"clé": "valeur"`.
fn valeurs(texte: &str, cle: &str) -> Vec<String> {
    let motif = format!("\"{cle}\": \"");
    texte
        .match_indices(&motif)
        .map(|(i, _)| {
            let s = &texte[i + motif.len()..];
            s[..s.find('"').expect("chaîne fermée")].to_string()
        })
        .collect()
}

#[test]
fn les_fichiers_cites_existent() {
    for f in listes(&doc(), "fichiers") {
        assert!(racine().join(&f).is_file(), "la doc cite {f}, absent du dépôt");
    }
}

#[test]
fn les_fonctions_citees_sont_definies() {
    for f in listes(&doc(), "fonctions") {
        let (module, nom) = f.split_once("::").expect("module::fonction");
        let src = std::fs::read_to_string(racine().join(format!("crates/sim/src/{module}.rs")))
            .unwrap_or_else(|_| panic!("module {module} introuvable ({f})"));
        assert!(src.contains(&format!("fn {nom}(")) || src.contains(&format!("fn {nom}<")), "la doc cite {f}, non défini");
    }
}

#[test]
fn les_liens_relient_des_modeles_declares() {
    let d = doc();
    let ids = valeurs(&d, "id");
    for cle in ["de", "vers"] {
        for v in valeurs(&d, cle) {
            // `@modèle` : un modèle voisin, vu depuis l'intérieur d'un autre.
            let v = v.trim_start_matches('@').to_string();
            assert!(ids.contains(&v), "lien vers un modèle inconnu : {v}");
        }
    }
}

#[test]
fn les_constantes_citees_ont_leur_valeur() {
    let d = doc();
    let codes = valeurs(&d, "code");
    let vals = valeurs(&d, "valeur");
    assert_eq!(codes.len(), vals.len(), "chaque constante a sa valeur");
    for (code, val) in codes.iter().zip(&vals) {
        let (module, nom) = code.split_once("::").expect("module::CONSTANTE");
        let src = std::fs::read_to_string(racine().join(format!("crates/sim/src/{module}.rs"))).expect("module");
        let decl = src
            .lines()
            .find(|l| l.contains(&format!("const {nom}:")))
            .unwrap_or_else(|| panic!("la doc cite {code}, absente"));
        let valeur_code = decl.split_once('=').expect("=").1.trim().trim_end_matches(';').trim();
        assert_eq!(valeur_code, val, "{code} vaut {valeur_code} dans le code, {val} dans la doc");
    }
}

#[test]
fn chaque_module_de_la_simulation_a_son_modele() {
    // Ce qui n'est pas un modèle du monde : la racine du crate, la scène des
    // bancs, l'instrumentation.
    const HORS_DOC: [&str; 3] = ["lib.rs", "scenario.rs", "food_stats.rs"];
    let cites = listes(&doc(), "fichiers");
    let mut oublis = Vec::new();
    for e in std::fs::read_dir(racine().join("crates/sim/src")).expect("crates/sim/src") {
        let nom = e.expect("entrée").file_name().to_string_lossy().into_owned();
        if !nom.ends_with(".rs") || HORS_DOC.contains(&nom.as_str()) {
            continue;
        }
        if !cites.iter().any(|f| f == &format!("crates/sim/src/{nom}")) {
            oublis.push(nom);
        }
    }
    oublis.sort();
    assert!(oublis.is_empty(), "modules de la simulation absents de la documentation : {oublis:?}");
}
