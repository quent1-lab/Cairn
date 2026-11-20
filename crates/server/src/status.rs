//! L'état du monde lisible par l'accueil du site (`GET /api/status`), et celui
//! des bancs longs de la machine de bancs (`GET /api/bancs`).
//!
//! Rien ici ne touche à la simulation : le fil de simulation **lit** le `Sim`
//! toutes les [`STATUS_EVERY_S`] secondes et dépose un texte JSON tout fait ;
//! les connexions ne font que le recopier. Le JSON est écrit à la main : une
//! poignée de champs plats, pas de quoi justifier une dépendance (règle 2).

use std::fmt::Write as _;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cairn_core::TICKS_PER_DAY;
use cairn_protocol::{Region, WorldSnapshot};
use cairn_sim::Sim;

/// Cadence de rafraîchissement de l'état, en secondes réelles.
pub const STATUS_EVERY_S: f64 = 2.0;
/// Longueur de la courbe de population : un point par jour de jeu.
const CURVE_CAP: usize = 365;
/// Faits de Chronique servis à la vue du monde, les plus récents d'abord.
const CHRONICLE_TAIL: usize = 30;
/// Fenêtre de mesure de la cadence réelle, en secondes.
const RATE_WINDOW_S: f64 = 10.0;

/// Échappe une chaîne pour un littéral JSON.
pub fn json_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Écrit un nombre JSON, ou `null` s'il n'est pas fini : `NaN` n'est pas du
/// JSON, et une grandeur simulée qui déraille ne doit pas casser la page.
pub fn json_num(out: &mut String, v: f64, decimals: usize) {
    if v.is_finite() {
        let _ = write!(out, "{v:.decimals$}");
    } else {
        out.push_str("null");
    }
}

/// Ce que le fil de simulation tient pour composer l'état : la courbe de
/// population et la mesure de cadence. Il en est le seul propriétaire.
pub struct StatusBuilder {
    seed: u64,
    cold: bool,
    target_tps: f64,
    started: Instant,
    curve: Vec<u32>,
    last_day: Option<u64>,
    rate_mark: (Instant, u64),
    rate: f64,
}

impl StatusBuilder {
    pub fn new(seed: u64, cold: bool, target_tps: f64, tick: u64) -> Self {
        Self {
            seed,
            cold,
            target_tps,
            started: Instant::now(),
            curve: Vec::new(),
            last_day: None,
            rate_mark: (Instant::now(), tick),
            rate: 0.0,
        }
    }

    /// Note un point de courbe par jour de jeu passé (appelé à chaque pas).
    pub fn observe(&mut self, sim: &Sim) {
        let day = sim.time.tick / TICKS_PER_DAY;
        if self.last_day != Some(day) {
            self.last_day = Some(day);
            if self.curve.len() == CURVE_CAP {
                self.curve.remove(0);
            }
            self.curve.push(sim.population() as u32);
        }
    }

    /// Compose le JSON de l'état.
    /// L'état, l'arbre des techniques et la fin de la Chronique, en JSON.
    pub fn build(&mut self, sim: &mut Sim) -> (String, String, String) {
        let now = Instant::now();
        let span = now.duration_since(self.rate_mark.0).as_secs_f64();
        if span >= RATE_WINDOW_S || self.rate == 0.0 && span > 0.5 {
            self.rate = (sim.time.tick - self.rate_mark.1) as f64 / span;
            self.rate_mark = (now, sim.time.tick);
        }
        // Une région vide : on veut les agrégats (statut, clans), aucun point.
        let nowhere = Region { min_x: 1, min_y: 1, max_x: 0, max_y: 0 };
        let snap = WorldSnapshot::from_sim(sim, nowhere);
        let st = &snap.status;

        let mut o = String::with_capacity(1024);
        let _ = write!(
            o,
            "{{\"seed\":{},\"scene\":\"{}\",\"tick\":{},\"an\":{},\"jour\":{},\"heure\":{},\
             \"depuis_s\":{},\"ticks_s\":{:.1},\"ticks_s_vise\":{},\"population\":{},\
             \"enfants\":{},\"naissances\":{},\"morts\":{}",
            self.seed,
            if self.cold { "froid" } else { "tempere" },
            st.tick,
            sim.time.year(),
            sim.time.day_of_year(),
            sim.time.hour_of_day(),
            now.duration_since(self.started).as_secs(),
            self.rate,
            self.target_tps,
            st.population,
            st.children,
            st.births,
            st.deaths,
        );
        o.push_str(",\"foi\":");
        json_num(&mut o, f64::from(st.faith), 1);
        o.push_str(",\"clans\":[");
        for (i, c) in snap.clans.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            o.push_str("{\"nom\":");
            json_str(&mut o, &c.name);
            let _ = write!(o, ",\"membres\":{},\"age\":", c.members);
            json_str(&mut o, c.age.label());
            o.push('}');
        }
        o.push_str("],\"techniques\":[");
        for (i, t) in st.known_techs.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            json_str(&mut o, &sim.tech_tree.get(*t).name);
        }
        o.push_str("],\"chronique\":");
        match sim.chronicle_tail(1).first() {
            Some(line) => json_str(&mut o, line),
            None => o.push_str("null"),
        }
        let _ = write!(o, ",\"chronique_n\":{},\"courbe\":[", st.chronicle_len);
        for (i, p) in self.curve.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "{p}");
        }
        o.push_str("]}");
        let mut chron = String::from("{\"lignes\":[");
        for (i, l) in sim.chronicle_tail(CHRONICLE_TAIL).iter().enumerate() {
            if i > 0 {
                chron.push(',');
            }
            json_str(&mut chron, l);
        }
        chron.push_str("]}");
        (o, crate::techs::build(sim, &snap.clans), chron)
    }
}

/// L'état des bancs longs, relu à intervalle sur la machine de bancs.
///
/// Les fichiers d'état sont écrits par la session sim (`~/cairn/out/etat/*.json`,
/// un objet JSON par run). On ne les interprète pas ici : on les relaie comme
/// une liste de **chaînes**, que la page parse une à une — un fichier mal formé
/// ne fait tomber que sa ligne.
pub struct Benches {
    pub json: Mutex<String>,
}

impl Benches {
    pub fn new() -> Self {
        Self { json: Mutex::new("{\"disponible\":false,\"runs\":[]}".into()) }
    }

    /// Boucle de relecture (fil à elle) : `ssh <hôte> cat …` toutes les
    /// `every`. Lecture seule ; si la machine ne répond pas, on le dit.
    pub fn poll(&self, host: &str, every: Duration) -> ! {
        loop {
            let out = std::process::Command::new("ssh")
                .args(["-o", "BatchMode=yes", "-o", "ConnectTimeout=5", "-o", "ServerAliveInterval=5", "-o", "ServerAliveCountMax=2", host])
                .arg("for f in ~/cairn/out/etat/*.json; do [ -f \"$f\" ] && tr -d '\\n' < \"$f\" && echo; done")
                .output();
            let mut o = String::new();
            match out {
                Ok(out) if out.status.success() => {
                    o.push_str("{\"disponible\":true,\"runs\":[");
                    let text = String::from_utf8_lossy(&out.stdout);
                    for (i, line) in text.lines().filter(|l| !l.trim().is_empty()).enumerate() {
                        if i > 0 {
                            o.push(',');
                        }
                        json_str(&mut o, line.trim());
                    }
                    o.push_str("]}");
                }
                _ => o.push_str("{\"disponible\":false,\"runs\":[]}"),
            }
            *self.json.lock().expect("bancs") = o;
            std::thread::sleep(every);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombre_non_fini_devient_null() {
        let mut o = String::new();
        json_num(&mut o, f64::NAN, 2);
        o.push(',');
        json_num(&mut o, f64::INFINITY, 2);
        o.push(',');
        json_num(&mut o, 0.125, 2);
        assert_eq!(o, "null,null,0.12");
    }

    #[test]
    fn echappe_guillemets_et_controles() {
        let mut o = String::new();
        json_str(&mut o, "a\"b\\c\nd\u{1}é");
        assert_eq!(o, "\"a\\\"b\\\\c\\nd\\u0001é\"");
    }
}
