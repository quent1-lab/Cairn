//! Le suivi privé (`/suivi/`, chantier SUI) : la feuille de route, les
//! questions qui attendent l'utilisateur, le journal, les pages de J0 et J1.
//!
//! **Un fait, un endroit** (décision de l'utilisateur, 2026-11-26) : rien n'est
//! recopié pour cette page. Chaque requête relit les fichiers où le fait vit
//! déjà :
//! - la documentation **telle qu'intégrée dans `main`** (`git show main:…`),
//!   pas l'arbre de travail d'une session : le plan (`docs/PLAN.md` §1), les
//!   registres (`docs/domaines/*/CHANTIERS.md`), les historiques
//!   (`docs/domaines/*/HISTORIQUE.md`), J0 et J1 ;
//! - les sorties brutes des bancs, hors git (`out/j0/cout`, `out/j0/t0`).
//!
//! Le serveur ne fait que découper : les lignes partent telles qu'écrites, la
//! page les met en forme. Une ligne qu'il ne sait pas lire est rendue telle
//! quelle (`illisibles`), jamais cachée.
//!
//! Réglages : `CAIRN_DEPOT` (un dossier du dépôt git ; défaut : le dossier
//! courant) et `CAIRN_SORTIES` (le dossier `out` où les bancs écrivent ;
//! défaut : `~/Cairn/out`).

use std::fmt::Write as _;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use crate::status::{json_num, json_str};

/// Les signes d'état des registres (`dossiers` : ✔ fait · ▶ en cours · ○ à
/// faire · ? en attente d'une décision ; ⏸ garé).
const SIGNES: [char; 5] = ['✔', '▶', '○', '?', '⏸'];

pub struct Source {
    depot: PathBuf,
    sorties: PathBuf,
    /// Le dernier JSON composé et sa clé (commit de `main`, dates des sorties).
    cache: Mutex<Option<(String, String)>>,
}

impl Source {
    pub fn from_env() -> Self {
        let depot = std::env::var_os("CAIRN_DEPOT").map(PathBuf::from).unwrap_or_else(|| ".".into());
        let sorties = std::env::var_os("CAIRN_SORTIES").map(PathBuf::from).unwrap_or_else(|| {
            let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
            home.join("Cairn/out")
        });
        Source { depot, sorties, cache: Mutex::new(None) }
    }

    /// Le JSON de `/api/suivi`. Recomposé seulement quand `main` ou les sorties
    /// des bancs ont bougé : une page ouverte ne relance pas trente `git show`.
    pub fn json(&self) -> String {
        let main = git(&self.depot, &["log", "-1", "--format=%h%x09%cI", "main"]).unwrap_or_default();
        let key = format!("{}|{}|{}", main.trim(), mtime(&self.sorties.join("j0/cout")), mtime(&self.sorties.join("j0/t0")));
        let mut cache = self.cache.lock().expect("cache du suivi");
        if let Some((k, body)) = cache.as_ref()
            && *k == key
        {
            return body.clone();
        }
        let body = self.compose(main.trim());
        *cache = Some((key, body.clone()));
        body
    }

    fn compose(&self, main: &str) -> String {
        let (hash, date) = main.split_once('\t').unwrap_or(("", ""));
        let mut out = String::from("{\"main\":{\"commit\":");
        json_str(&mut out, hash);
        out.push_str(",\"date\":");
        json_str(&mut out, date);
        out.push('}');
        let mut illisibles: Vec<(String, String)> = Vec::new();

        // Feuille de route : le tableau de `docs/PLAN.md` §1.
        let plan = show(&self.depot, "docs/PLAN.md").unwrap_or_default();
        out.push_str(",\"route\":");
        rows_json(&mut out, &table_after(&plan, "## 1."));

        // Registres et historiques, domaine par domaine.
        let fichiers = git(&self.depot, &["ls-tree", "-r", "--name-only", "main", "docs/domaines"]).unwrap_or_default();
        let mut registre = String::from("[");
        let mut journal = String::from("[");
        for f in fichiers.lines() {
            // Le domaine, sous-domaine compris (`humain/corps`).
            let Some(dom) = f.strip_prefix("docs/domaines/").and_then(|r| r.rsplit_once('/')).map(|(d, _)| d) else {
                continue;
            };
            if dom.contains("chantiers") {
                continue;
            }
            if f.ends_with("/CHANTIERS.md") {
                for e in registry(&show(&self.depot, f).unwrap_or_default()) {
                    sep(&mut registre);
                    registre.push_str("{\"domaine\":");
                    json_str(&mut registre, dom);
                    registre.push_str(",\"code\":");
                    json_str(&mut registre, &e.code);
                    registre.push_str(",\"etat\":");
                    json_str(&mut registre, &e.etat.to_string());
                    registre.push_str(",\"texte\":");
                    json_str(&mut registre, &e.texte);
                    registre.push('}');
                }
            } else if f.ends_with("/HISTORIQUE.md") {
                let (evs, bad) = history(&show(&self.depot, f).unwrap_or_default());
                for (date, texte) in evs {
                    sep(&mut journal);
                    journal.push_str("{\"date\":");
                    json_str(&mut journal, &date);
                    journal.push_str(",\"domaine\":");
                    json_str(&mut journal, dom);
                    journal.push_str(",\"texte\":");
                    json_str(&mut journal, &texte);
                    journal.push('}');
                }
                illisibles.extend(bad.into_iter().map(|l| (f.to_string(), l)));
            }
        }
        out.push_str(",\"registre\":");
        out.push_str(&registre);
        out.push_str("],\"journal\":");
        out.push_str(&journal);
        out.push(']');

        // J0 : les verdicts de T0 écrits dans le chantier, et les sorties des bancs.
        let j0 = show(&self.depot, "docs/domaines/performance/chantiers/J0.md").unwrap_or_default();
        out.push_str(",\"j0\":{\"t0_verdicts\":[");
        let mut first = true;
        for (titre, ligne) in t0_verdicts(&j0) {
            if !std::mem::take(&mut first) {
                out.push(',');
            }
            out.push_str("{\"titre\":");
            json_str(&mut out, &titre);
            out.push_str(",\"ligne\":");
            json_str(&mut out, &ligne);
            out.push('}');
        }
        out.push_str("],\"t0\":");
        self.t0_json(&mut out);
        out.push_str(",\"cout\":");
        self.cost_json(&mut out, &mut illisibles);
        out.push('}');

        // J1 : l'état des préalables (§1) et les critères (§3), tels qu'écrits.
        let j1 = show(&self.depot, "docs/domaines/technique/chantiers/J1.md").unwrap_or_default();
        out.push_str(",\"j1\":{\"prealables\":");
        rows_json(&mut out, &table_after(&j1, "## 1."));
        out.push_str(",\"criteres\":");
        rows_json(&mut out, &table_with_header(&j1, "| # | Grandeur"));
        out.push('}');

        out.push_str(",\"illisibles\":[");
        for (i, (f, l)) in illisibles.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("{\"fichier\":");
            json_str(&mut out, f);
            out.push_str(",\"ligne\":");
            json_str(&mut out, l);
            out.push('}');
        }
        out.push_str("]}");
        out
    }

    /// Les empreintes de référence de T0 : un fichier par scène et graine.
    fn t0_json(&self, out: &mut String) {
        out.push('[');
        let mut first = true;
        for (name, text) in read_dir_sorted(&self.sorties.join("j0/t0"), "csv") {
            let mut lines = text.lines();
            let head: Vec<&str> = lines.next().unwrap_or_default().split(',').collect();
            let rows: Vec<&str> = lines.filter(|l| !l.trim().is_empty()).collect();
            let last: Vec<&str> = rows.last().map(|l| l.split(',').collect()).unwrap_or_default();
            let col = |n: &str| head.iter().position(|h| *h == n).and_then(|i| last.get(i)).copied().unwrap_or("");
            if !std::mem::take(&mut first) {
                out.push(',');
            }
            out.push_str("{\"fichier\":");
            json_str(out, &name);
            let _ = write!(out, ",\"jours\":{}", rows.len());
            for k in ["n_humains", "n_faune", "chunks"] {
                let _ = write!(out, ",\"{k}\":");
                json_str(out, col(k));
            }
            out.push('}');
        }
        out.push(']');
    }

    /// Les mesures de coût de J0 (`<mesure>_<jour>_<graine>_<humains>.txt`).
    fn cost_json(&self, out: &mut String, illisibles: &mut Vec<(String, String)>) {
        out.push('[');
        let mut first = true;
        for (name, text) in read_dir_sorted(&self.sorties.join("j0/cout"), "txt") {
            let Some(c) = cost_file(&name, &text) else {
                illisibles.push((format!("out/j0/cout/{name}"), text.lines().next().unwrap_or_default().to_string()));
                continue;
            };
            if !std::mem::take(&mut first) {
                out.push(',');
            }
            out.push_str("{\"mesure\":");
            json_str(out, &c.mesure);
            let _ = write!(out, ",\"graine\":{},\"humains\":{},\"ms_pas\":", c.graine, c.humains);
            json_num(out, c.ms_pas, 3);
            out.push_str(",\"phases\":[");
            for (i, (p, ms, m)) in c.phases.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push('[');
                json_str(out, p);
                out.push(',');
                json_num(out, *ms, 3);
                out.push(',');
                json_str(out, m);
                out.push(']');
            }
            out.push_str("],\"tete\":");
            json_str(out, &c.tete);
            out.push_str(",\"unitaire\":");
            json_str(out, &c.unitaire);
            out.push('}');
        }
        out.push(']');
    }
}

/// `/suivi/` ne répond qu'à la machine elle-même et au réseau Tailscale
/// (décision de l'utilisateur, 2026-11-26) : 127.0.0.0/8, ::1, 100.64.0.0/10
/// et fd7a:115c:a1e0::/48.
pub fn private_peer(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback() || (v4.octets()[0] == 100 && (v4.octets()[1] & 0xc0) == 64),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return private_peer(IpAddr::V4(v4));
            }
            let s = v6.segments();
            v6.is_loopback() || (s[0] == 0xfd7a && s[1] == 0x115c && s[2] == 0xa1e0)
        }
    }
}

/// Une ligne de registre : code, signe d'état, texte brut.
#[derive(Debug, PartialEq)]
pub struct Entry {
    pub code: String,
    pub etat: char,
    pub texte: String,
}

/// Les lignes d'un `CHANTIERS.md` qui portent un état. Deux formes coexistent
/// selon les domaines : la liste (`- ▶ **SUI** texte`) et le tableau
/// (`| CHA | ✔ texte | fichier |`). Le reste (titres, prose) n'est pas un état.
pub fn registry(text: &str) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let mut in_item = false;
    for line in text.lines() {
        let l = line.trim();
        // La suite d'une puce, en retrait, appartient à la puce.
        if in_item && line.starts_with(' ') && !l.is_empty() && !l.starts_with("- ") {
            let last = out.last_mut().expect("puce ouverte");
            last.texte.push(' ');
            last.texte.push_str(l);
            continue;
        }
        in_item = false;
        if let Some(rest) = l.strip_prefix("- ") {
            let rest = rest.trim_start();
            let Some(etat) = rest.chars().next().filter(|c| SIGNES.contains(c)) else { continue };
            let body = rest[etat.len_utf8()..].trim_start();
            let code = body.strip_prefix("**").and_then(|b| b.split_once("**")).map(|(c, _)| c.to_string()).unwrap_or_default();
            out.push(Entry { code, etat, texte: body.to_string() });
            in_item = true;
        } else if l.starts_with('|') {
            let cells: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
            if cells.len() < 2 {
                continue;
            }
            let Some(etat) = cells[1].chars().next().filter(|c| SIGNES.contains(c)) else { continue };
            out.push(Entry { code: cells[0].trim_matches('*').to_string(), etat, texte: cells[1][etat.len_utf8()..].trim().to_string() });
        }
    }
    out
}

/// Les entrées d'un `HISTORIQUE.md` : `- AAAA-MM-JJ… : texte` (ou `—`), les
/// lignes en retrait suivantes jointes à l'entrée. Rend aussi les puces qui
/// ne commencent pas par une date, pour qu'elles se voient telles quelles.
pub fn history(text: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut evs: Vec<(String, String)> = Vec::new();
    let mut bad = Vec::new();
    let mut in_entry = false;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("- ") {
            in_entry = false;
            // Certains domaines mettent la tête de l'entrée en gras : `- **2026-10-17 — titre.** suite`.
            let bold = rest.starts_with("**") && is_date(&rest[2..]);
            let rest = if bold { &rest[2..] } else { rest };
            if is_date(rest) {
                // La date va jusqu'au premier blanc : « 2026-11-08/09 » reste entière.
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                let date = rest[..end].trim_end_matches(':').to_string();
                let mut body = rest[end..].trim_start();
                for s in ["—", ":", "–", "-"] {
                    if let Some(b) = body.strip_prefix(s) {
                        body = b.trim_start();
                        break;
                    }
                }
                let body = if bold { body.replacen("**", "", 1) } else { body.to_string() };
                evs.push((date, body));
                in_entry = true;
            } else {
                bad.push(line.to_string());
            }
        } else if in_entry && line.starts_with(' ') && !line.trim().is_empty() {
            let last = evs.last_mut().expect("entrée ouverte");
            last.1.push(' ');
            last.1.push_str(line.trim());
        } else {
            in_entry = false;
        }
    }
    (evs, bad)
}

fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 10
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
}

/// Les cellules du premier tableau qui suit un titre commençant par `heading`
/// (ligne d'en-tête comprise, séparateur `|---|` ôté).
pub fn table_after(text: &str, heading: &str) -> Vec<Vec<String>> {
    let mut lines = text.lines().skip_while(|l| !l.starts_with(heading));
    lines.next();
    let lines = lines.take_while(|l| !l.starts_with("## "));
    table_rows(lines.skip_while(|l| !l.trim_start().starts_with('|')))
}

/// Le tableau dont l'en-tête commence par `header`.
pub fn table_with_header(text: &str, header: &str) -> Vec<Vec<String>> {
    table_rows(text.lines().skip_while(|l| !l.trim_start().starts_with(header)))
}

fn table_rows<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<Vec<String>> {
    lines
        .map(str::trim)
        .take_while(|l| l.starts_with('|'))
        .filter(|l| !l.trim_matches(|c| c == '|' || c == '-' || c == ':' || c == ' ').is_empty())
        .map(|l| l.trim_matches('|').split('|').map(|c| c.trim().to_string()).collect())
        .collect()
}

/// Les phrases du chantier J0 qui donnent un verdict de T0 (« T0 … 9/9
/// identiques »), avec le titre de leur étape. La page en tire le n/m.
pub fn t0_verdicts(text: &str) -> Vec<(String, String)> {
    let mut titre = String::new();
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(t) = line.strip_prefix("## ").or_else(|| line.strip_prefix("### ")) {
            titre = t.trim().to_string();
        } else if line.contains("T0") && line.contains("identique") {
            out.push((titre.clone(), line.trim().to_string()));
        }
    }
    out
}

/// Une sortie du banc de coût de J0.
#[derive(Debug, PartialEq)]
pub struct Cost {
    pub mesure: String,
    pub graine: u64,
    pub humains: u32,
    pub ms_pas: f64,
    pub phases: Vec<(String, f64, String)>,
    pub tete: String,
    pub unitaire: String,
}

/// Lit `<mesure>_<jour>_<graine>_<humains>.txt` : la ligne « ms par pas
/// (horloge) », puis `phase,ms_par_pas,modele`. `None` si la forme change.
pub fn cost_file(name: &str, text: &str) -> Option<Cost> {
    let stem = name.strip_suffix(".txt")?;
    let parts: Vec<&str> = stem.split('_').collect();
    let [mesure, _jour, graine, humains] = parts[..] else { return None };
    let ms_pas = text.lines().find_map(|l| l.strip_prefix("ms par pas (horloge) :"))?.trim().parse().ok()?;
    let mut phases = Vec::new();
    let mut in_table = false;
    for l in text.lines() {
        if l.starts_with("phase,") {
            in_table = true;
            continue;
        }
        if in_table {
            let c: Vec<&str> = l.split(',').collect();
            match c[..] {
                [p, ms, m] if ms.parse::<f64>().is_ok() => phases.push((p.to_string(), ms.parse().ok()?, m.to_string())),
                _ => in_table = false,
            }
        }
    }
    if phases.is_empty() {
        return None;
    }
    Some(Cost {
        mesure: mesure.to_string(),
        graine: graine.parse().ok()?,
        humains: humains.parse().ok()?,
        ms_pas,
        phases,
        tete: text.lines().next().unwrap_or_default().trim_start_matches("# ").to_string(),
        unitaire: text.lines().find_map(|l| l.strip_prefix("unitaire :")).unwrap_or_default().trim().to_string(),
    })
}

fn rows_json(out: &mut String, rows: &[Vec<String>]) {
    out.push('[');
    for (i, r) in rows.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('[');
        for (j, c) in r.iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            json_str(out, c);
        }
        out.push(']');
    }
    out.push(']');
}

fn sep(s: &mut String) {
    if !s.ends_with('[') {
        s.push(',');
    }
}

fn git(depot: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(depot).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn show(depot: &Path, path: &str) -> Option<String> {
    git(depot, &["show", &format!("main:{path}")])
}

fn mtime(p: &Path) -> u64 {
    p.metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs())
}

fn read_dir_sorted(dir: &Path, ext: &str) -> Vec<(String, String)> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<(String, String)> = rd
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == ext))
        .filter_map(|e| Some((e.file_name().to_str()?.to_string(), std::fs::read_to_string(e.path()).ok()?)))
        .collect();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registre_liste_et_tableau() {
        let t = "# Chantiers\n\nCodes : A, B\n\n- ▶ **SUI** le suivi — [x](x.md)\n- ? **PERF-MAR6d** (problème vu) : débit\n  plancher 19,3\n\
                 | Code | Registre | Fichier |\n|---|---|---|\n| CHA | ✔ CHA-1a fidélité | f.md |\n| PLU | ○ la pluie | p.md |\n- sans état\n";
        let e = registry(t);
        assert_eq!(e.len(), 4);
        assert_eq!(e[0], Entry { code: "SUI".into(), etat: '▶', texte: "**SUI** le suivi — [x](x.md)".into() });
        assert_eq!((e[1].code.as_str(), e[1].etat, e[1].texte.as_str()), ("PERF-MAR6d", '?', "**PERF-MAR6d** (problème vu) : débit plancher 19,3"));
        assert_eq!((e[2].code.as_str(), e[2].etat, e[2].texte.as_str()), ("CHA", '✔', "CHA-1a fidélité"));
        assert_eq!((e[3].code.as_str(), e[3].etat), ("PLU", '○'));
    }

    #[test]
    fn historique_jointure_et_lignes_illisibles() {
        let t = "# Historique\n\nJournal daté.\n- 2026-11-07 : VEN-3a.\n- 2026-11-08/09 : **CHA-5 clos**. Champ\n  et coût ×2,9.\n\
                 - 2026-11-25 — J1, passe 8.\n- sans date\n- **2026-10-17 — MAR-6c reportée.** Après MOR-4.\n";
        let (evs, bad) = history(t);
        assert_eq!(evs.len(), 4);
        assert_eq!(evs[3], ("2026-10-17".into(), "MAR-6c reportée. Après MOR-4.".into()));
        assert_eq!(evs[0], ("2026-11-07".into(), "VEN-3a.".into()));
        assert_eq!(evs[1], ("2026-11-08/09".into(), "**CHA-5 clos**. Champ et coût ×2,9.".into()));
        assert_eq!(evs[2].1, "J1, passe 8.");
        assert_eq!(bad, vec!["- sans date".to_string()]);
    }

    #[test]
    fn tableau_apres_un_titre() {
        let t = "## 1. L'ordre\n\n| Étape | Qui |\n|---|---|\n| **J0** ✔ (2026-11-24) | sim |\n| **J1** | web |\n\nTexte.\n## 2. Autre\n| x | y |\n";
        let r = table_after(t, "## 1.");
        assert_eq!(r, vec![vec!["Étape", "Qui"], vec!["**J0** ✔ (2026-11-24)", "sim"], vec!["**J1**", "web"]]);
    }

    #[test]
    fn verdicts_de_t0() {
        let t = "## Étape 0\nT0 figé.\n### Étape 1 — types\n**T0 (Pi) : 9 empreintes sur 9 identiques.**\n";
        assert_eq!(t0_verdicts(t), vec![("Étape 1 — types".into(), "**T0 (Pi) : 9 empreintes sur 9 identiques.**".into())]);
    }

    #[test]
    fn sortie_du_banc_de_cout() {
        let t = "# P11 M2 · seed 42 · humains posés 160\nms par pas (horloge) : 166.9\nphase,ms_par_pas,modele\n\
                 0 instantanes,0.222,humains\n4d troupeaux,40.913,faune\nmodele,ms_par_pas ; humains 117.31\nunitaire : 733.2 µs par humain-heure\n";
        let c = cost_file("m2b_135_42_160.txt", t).expect("lisible");
        assert_eq!((c.mesure.as_str(), c.graine, c.humains, c.ms_pas), ("m2b", 42, 160, 166.9));
        assert_eq!(c.phases, vec![("0 instantanes".into(), 0.222, "humains".into()), ("4d troupeaux".into(), 40.913, "faune".into())]);
        assert_eq!(c.unitaire, "733.2 µs par humain-heure");
        assert!(cost_file("autre.txt", t).is_none());
    }

    #[test]
    fn seules_la_machine_et_tailscale_voient_le_suivi() {
        let ok = ["127.0.0.1", "::1", "100.81.241.91", "100.64.0.1", "100.127.255.254", "::ffff:100.81.241.91", "fd7a:115c:a1e0::1"];
        let non = ["100.63.255.255", "100.128.0.1", "192.168.1.10", "172.30.30.207", "8.8.8.8", "fd7a:115c:a1e1::1", "::ffff:8.8.8.8"];
        for a in ok {
            assert!(private_peer(a.parse().unwrap()), "{a}");
        }
        for a in non {
            assert!(!private_peer(a.parse().unwrap()), "{a}");
        }
    }
}
