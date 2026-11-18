//! L'arbre des techniques pour la documentation (`GET /api/techniques`) : ce
//! que l'arbre déclare (lu dans le `TechTree` chargé par la simulation, donc
//! jamais recopié), et ce que **ce monde-ci** en a fait (découvertes et oublis
//! tirés de la Chronique, clans qui la portent aujourd'hui).
//!
//! Les libellés français des matières, pressions et compétences sont écrits ici
//! par `match` exhaustifs : une variante ajoutée côté simulation casse la
//! compilation du serveur, et la documentation se met à jour.

use std::fmt::Write as _;

use cairn_protocol::ClanSummary;
use cairn_sim::Sim;
use cairn_sim::chronicle::EventKind;
use cairn_sim::exposure::Exposure;
use cairn_sim::names;
use cairn_sim::tech::{EnvCond, TechPressure, TechSkill};
use cairn_core::{DAYS_PER_YEAR, TICKS_PER_DAY};

use crate::status::json_str;

fn matiere(e: Exposure) -> &'static str {
    match e {
        Exposure::Flint => "silex",
        Exposure::Clay => "argile",
        Exposure::Obsidian => "obsidienne",
        Exposure::Copper => "cuivre",
        Exposure::Tin => "étain",
        Exposure::Gold => "or",
        Exposure::Iron => "fer",
        Exposure::Wood => "bois",
        Exposure::WildGrasses => "graminées sauvages",
        Exposure::Fire => "feu",
    }
}

fn acces(c: EnvCond) -> &'static str {
    match c {
        EnvCond::FreshWater => "eau douce à moins de 2 km",
        EnvCond::Forest => "une forêt sous les pieds",
    }
}

fn pression(p: TechPressure) -> &'static str {
    match p {
        TechPressure::Famine => "la faim",
        TechPressure::Cold => "le froid",
        TechPressure::Threat => "la menace d'un voisin",
        TechPressure::Crowding => "le nombre",
    }
}

fn competence(s: TechSkill) -> &'static str {
    match s {
        TechSkill::Foraging => "la cueillette",
        TechSkill::Hunting => "la chasse",
        TechSkill::Oratory => "la parole",
    }
}

fn liste(o: &mut String, items: impl Iterator<Item = String>) {
    o.push('[');
    for (i, s) in items.enumerate() {
        if i > 0 {
            o.push(',');
        }
        json_str(o, &s);
    }
    o.push(']');
}

/// Date de jeu lisible d'un tick : « an 3, jour 212 ».
fn date(tick: u64) -> String {
    let jour = tick / TICKS_PER_DAY;
    format!("an {}, jour {}", jour / DAYS_PER_YEAR, jour % DAYS_PER_YEAR)
}

/// Compose le JSON de l'arbre et de son histoire dans ce monde.
pub fn build(sim: &Sim, clans: &[ClanSummary]) -> String {
    let seed = sim.world.seed();
    let mut o = String::with_capacity(4096);
    o.push_str("{\"techniques\":[");
    for (i, t) in sim.tech_tree.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o.push_str("{\"id\":");
        json_str(&mut o, &t.name);
        o.push_str(",\"nom\":");
        json_str(&mut o, &t.label);
        o.push_str(",\"age\":");
        match t.age {
            Some(a) => json_str(&mut o, a.label()),
            None => o.push_str("null"),
        }
        o.push_str(",\"prealables\":");
        liste(&mut o, t.prereq_techs.iter().map(|p| sim.tech_tree.get(*p).name.clone()));
        o.push_str(",\"vu_tous\":");
        liste(&mut o, t.prereq_exposure.iter().map(|e| matiere(*e).to_string()));
        o.push_str(",\"vu_un_de\":");
        liste(&mut o, t.prereq_exposure_any.iter().map(|e| matiere(*e).to_string()));
        o.push_str(",\"acces\":");
        liste(&mut o, t.prereq_environment.iter().map(|c| acces(*c).to_string()));
        o.push_str(",\"pressions\":");
        liste(&mut o, t.pressure.iter().map(|p| pression(*p).to_string()));
        o.push_str(",\"competence\":");
        match t.skill {
            Some(s) => json_str(&mut o, competence(s)),
            None => o.push_str("null"),
        }

        // Ce monde-ci : la Chronique dit qui l'a trouvée et quand on l'a perdue.
        o.push_str(",\"decouvertes\":[");
        let mut n = 0;
        let mut oublis = Vec::new();
        for e in &sim.chronicle {
            match e.kind {
                EventKind::TechDiscovered { tech, agent, sex, clan } if tech == t.id => {
                    if n > 0 {
                        o.push(',');
                    }
                    n += 1;
                    o.push_str("{\"quand\":");
                    json_str(&mut o, &date(e.tick));
                    o.push_str(",\"qui\":");
                    json_str(&mut o, &names::agent_name(seed, agent, sex));
                    o.push_str(",\"clan\":");
                    match clan {
                        Some(c) => json_str(&mut o, &names::clan_name(seed, c)),
                        None => o.push_str("null"),
                    }
                    o.push('}');
                }
                EventKind::TechForgotten { tech } if tech == t.id => oublis.push(date(e.tick)),
                _ => {}
            }
        }
        o.push_str("],\"oublis\":");
        liste(&mut o, oublis.into_iter());
        o.push_str(",\"portee_par\":");
        liste(&mut o, clans.iter().filter(|c| c.corpus.contains(&t.id)).map(|c| c.name.clone()));
        let _ = write!(o, "}}");
    }
    o.push_str("]}");
    o
}
