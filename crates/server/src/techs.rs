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
use cairn_sim::exposure::{Exposure, Exposures};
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

/// Ce qu'un adulte d'un clan réunit aujourd'hui pour inventer (TEC, « à
/// portée ») : ses savoirs, ce qu'il a vu, et l'accès à l'eau douce et à la
/// forêt là où il se tient.
struct Pret {
    clan: u64,
    knowledge: Vec<cairn_sim::tech::TechId>,
    exposures: Exposures,
    water: bool,
    forest: bool,
}

/// Rayon d'accès à l'eau douce, comme `tech::ENV_ACCESS_TILES` (2 km).
const ACCESS_TILES: f64 = cairn_core::scale::km_to_tiles(2.0);

/// Les adultes de chaque clan et ce qu'ils réunissent. L'accès se juge sur
/// le sol de la maille de 128 m (`World::ground`, sans effet sur la
/// trajectoire) et sur les sources connues : la simulation, elle, lit la
/// tuile exacte au moment de l'idée ; c'est donc une approximation d'affichage.
fn prets(sim: &mut Sim) -> Vec<Pret> {
    use cairn_sim::{AgentId, ClanMembership, Demographics, Knowledge, Memory, Position};
    let tick = sim.time.tick;
    let mut raw = Vec::new();
    for (_, (_, pos, demo, m, e, mem, k)) in sim
        .agents
        .query::<(&AgentId, &Position, &Demographics, &ClanMembership, &Exposures, &Memory, &Knowledge)>()
        .iter()
    {
        let Some(clan) = m.0 else { continue };
        if !demo.is_adult(tick) {
            continue;
        }
        let spring = mem.nearest_known_spring((pos.x, pos.y)).is_some_and(|s| {
            (s.0 as f64 + 0.5 - pos.x).hypot(s.1 as f64 + 0.5 - pos.y) <= ACCESS_TILES
        });
        raw.push((clan.0, k.iter().collect::<Vec<_>>(), *e, (pos.x, pos.y), spring));
    }
    raw.into_iter()
        .map(|(clan, knowledge, exposures, (x, y), spring)| {
            let g = sim.world.ground(x.floor() as i64, y.floor() as i64);
            Pret {
                clan,
                knowledge,
                exposures,
                water: spring || g.has_fresh_water(),
                forest: EnvCond::Forest.met(&g),
            }
        })
        .collect()
}

/// Compose le JSON de l'arbre et de son histoire dans ce monde.
pub fn build(sim: &mut Sim, clans: &[ClanSummary]) -> String {
    let prets = prets(sim);
    let sim = &*sim;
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
        o.push_str(",\"recit\":");
        json_str(&mut o, &sim.tech_tree.narrated(t.id));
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
                    let _ = write!(o, ",\"tick\":{},\"id_humain\":{},\"lieu\":[{},{}]", e.tick, agent.0, e.pos.0, e.pos.1);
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

        // À portée : pour chaque clan qui ne la porte pas, combien d'adultes
        // réunissent savoirs, matières et accès, la pression qui pousse, et ce
        // qui manque (au moins un membre, pour chaque condition).
        o.push_str(",\"a_portee\":[");
        let mut first = true;
        for c in clans.iter().filter(|c| !c.corpus.contains(&t.id)) {
            let membres: Vec<&Pret> = prets.iter().filter(|p| p.clan == c.id).collect();
            if membres.is_empty() {
                continue;
            }
            let sait = |p: &Pret, id| p.knowledge.contains(&id);
            let acces_ok = |p: &Pret, e: EnvCond| match e {
                EnvCond::FreshWater => p.water,
                EnvCond::Forest => p.forest,
            };
            let ouvert = |p: &Pret| {
                t.prereq_techs.iter().all(|&id| sait(p, id))
                    && t.prereq_exposure.iter().all(|&e| p.exposures.has(e))
                    && (t.prereq_exposure_any.is_empty() || t.prereq_exposure_any.iter().any(|&e| p.exposures.has(e)))
                    && t.prereq_environment.iter().all(|&e| acces_ok(p, e))
            };
            let prets_n = membres.iter().filter(|p| ouvert(p)).count();
            let pf = sim
                .clan_pressure
                .get(&cairn_sim::ClanId(c.id))
                .map_or(0.0, |cp| t.pressure.iter().map(|p| p.of(cp)).fold(0.0_f32, f32::max));
            let mut manque = Vec::new();
            for &id in &t.prereq_techs {
                if !membres.iter().any(|p| sait(p, id)) {
                    manque.push(format!("connaître {}", sim.tech_tree.narrated(id)));
                }
            }
            for &e in &t.prereq_exposure {
                if !membres.iter().any(|p| p.exposures.has(e)) {
                    manque.push(format!("avoir vu {}", matiere(e)));
                }
            }
            if !t.prereq_exposure_any.is_empty() && !membres.iter().any(|p| t.prereq_exposure_any.iter().any(|&e| p.exposures.has(e))) {
                manque.push(format!("avoir vu {}", t.prereq_exposure_any.iter().map(|e| matiere(*e)).collect::<Vec<_>>().join(" ou ")));
            }
            for &e in &t.prereq_environment {
                if !membres.iter().any(|p| acces_ok(p, e)) {
                    manque.push(acces(e).to_string());
                }
            }
            if pf <= 0.0 {
                manque.push(format!("une raison d'y penser ({})", t.pressure.iter().map(|p| pression(*p)).collect::<Vec<_>>().join(" ou ")));
            }
            if !first {
                o.push(',');
            }
            first = false;
            o.push_str("{\"clan\":");
            json_str(&mut o, &c.name);
            let _ = write!(o, ",\"adultes\":{},\"prets\":{},\"pression\":{:.2},\"manque\":", membres.len(), prets_n, pf);
            liste(&mut o, manque.into_iter());
            o.push('}');
        }
        o.push(']');
        let _ = write!(o, "}}");
    }
    o.push_str("]}");
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::WorldSeed;
    use cairn_protocol::{Region, WorldSnapshot};
    use cairn_sim::{Clan, ClanId, ClanMembership, ClanPressure};

    /// Un clan dont un adulte a vu le bois et le silex, sous le froid : le feu
    /// est « à portée » (un adulte prêt, pression non nulle, rien ne manque).
    /// Sans le bois, il manque « avoir vu bois ».
    fn scene(expo: &[Exposure]) -> String {
        let mut sim = Sim::new(WorldSeed(1), 64);
        let a = sim.spawn_agent(0.0, 0.0);
        for (_, (exp, m)) in sim.agents.query_mut::<(&mut Exposures, &mut ClanMembership)>() {
            for &e in expo {
                exp.expose(e);
            }
            m.0 = Some(ClanId(1));
        }
        sim.clans.push(Clan {
            id: ClanId(1),
            founded_tick: 0,
            members: [a].into_iter().collect(),
            home: (0.0, 0.0),
            stock: 0.0,
            chief: a,
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        sim.clan_pressure.insert(ClanId(1), ClanPressure { cold: 0.5, ..Default::default() });
        let snap = WorldSnapshot::from_sim(&sim, Region { min_x: 1, min_y: 1, max_x: 0, max_y: 0 });
        build(&mut sim, &snap.clans)
    }

    fn feu(json: &str) -> &str {
        let i = json.find("\"id\":\"fire_mastery\"").expect("feu");
        let j = json[i..].find("\"a_portee\":").expect("a_portee") + i;
        &json[j..j + json[j..].find(']').unwrap() + 1]
    }

    #[test]
    fn le_feu_est_a_portee_quand_tout_est_reuni() {
        let j = scene(&[Exposure::Wood, Exposure::Flint]);
        let f = feu(&j);
        assert!(f.contains("\"prets\":1") && f.contains("\"manque\":[]"), "{f}");
    }

    #[test]
    fn il_manque_ce_qu_on_n_a_pas_vu() {
        let j = scene(&[Exposure::Flint]);
        let f = feu(&j);
        assert!(f.contains("\"prets\":0") && f.contains("avoir vu bois"), "{f}");
    }
}
