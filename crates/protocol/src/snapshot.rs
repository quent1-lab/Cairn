//! L'état du monde tel qu'un observateur le reçoit.
//!
//! Deux régimes cohabitent ici, et les confondre coûterait cher :
//!
//! - **Ce qui se dessine** est filtré par la région ([`Region`]) : agents,
//!   faune, structures, feux, météo, lieux sacrés. Un observateur du nord ne
//!   paie pas les agents du sud — c'est tout l'intérêt de l'abonnement
//!   (BRIEF §8.5), et la raison pour laquelle trois clients ne coûtent pas
//!   trois mondes.
//! - **Ce qui se résume** est global et **pré-agrégé** ([`WorldStatus`]) :
//!   pyramide des âges, morts par cause, compétences moyennes. Ces chiffres
//!   parlent de *l'humanité*, pas d'une fenêtre ; les calculer au serveur
//!   coûte une passe qu'on faisait de toute façon, et évite d'envoyer une
//!   ligne par habitant pour en afficher un histogramme.
//!
//! Ce qui n'est **pas** ici : le terrain (fonction pure de la seed, le client
//! le régénère) et le détail d'un être (requête à la demande, §7.2).

use serde::{Deserialize, Serialize};

use cairn_sim::{
    Activity, Age, Creed, DeathCause, Sex, Sim, Species, StructureKind, TechId, WeatherKind,
};

/// La fenêtre à laquelle un client s'abonne, en tuiles. Rectangle demi-ouvert
/// aux bornes hautes n'a aucune importance ici : à l'échelle où une tuile fait
/// 2 m, une entité au pixel près de la bordure n'existe pas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Region {
    pub min_x: i64,
    pub min_y: i64,
    pub max_x: i64,
    pub max_y: i64,
}

impl Region {
    /// La région qui ne filtre rien. Sert au rendu natif (`client_render`), qui
    /// n'a pas de viewport à respecter, et aux tests.
    pub fn everything() -> Self {
        Self { min_x: i64::MIN, min_y: i64::MIN, max_x: i64::MAX, max_y: i64::MAX }
    }

    /// Une fenêtre centrée, exprimée en tuiles.
    pub fn around(center: (f64, f64), half_width: i64, half_height: i64) -> Self {
        let (cx, cy) = (center.0 as i64, center.1 as i64);
        Self {
            min_x: cx.saturating_sub(half_width),
            min_y: cy.saturating_sub(half_height),
            max_x: cx.saturating_add(half_width),
            max_y: cy.saturating_add(half_height),
        }
    }

    pub fn contains(&self, x: f64, y: f64) -> bool {
        // Les coordonnées de simulation sont des `f64` sur un monde `i64` : on
        // compare en flottant pour ne pas perdre la fraction de tuile.
        x >= self.min_x as f64 && x <= self.max_x as f64
            && y >= self.min_y as f64 && y <= self.max_y as f64
    }

    /// Un disque touche la région : son centre est à moins de `radius` du
    /// rectangle (une averse dont le centre est hors de la fenêtre peut la couvrir).
    pub fn touches_disk(&self, x: f64, y: f64, radius: f64) -> bool {
        let dx = (self.min_x as f64 - x).max(0.0).max(x - self.max_x as f64);
        let dy = (self.min_y as f64 - y).max(0.0).max(y - self.max_y as f64);
        dx * dx + dy * dy <= radius * radius
    }
}

/// Un humain tel qu'il se **dessine** : de quoi le placer, le colorer et le
/// désigner. Rien de plus — sa physiologie, ses savoirs et sa lignée
/// n'arrivent que si on clique dessus.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AgentDot {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub sex: Sex,
    /// En années. Le client en tire la taille du carré (un enfant est plus
    /// petit) sans avoir à connaître les seuils d'âge de la simulation.
    pub age_years: f32,
    pub activity: Activity,
    pub clan: Option<u64>,
    /// La mère d'un nourrisson de moins d'un an (le client le dessine porté par elle) ;
    /// `None` au-delà, ou sans mère connue.
    pub mother: Option<u64>,
    /// P1 : la tuile que vise sa tâche (`None` : pas de tâche). Avec les étapes de
    /// l'heure (`WorldSnapshot::routes`), le client rejoue la marche par
    /// `cairn_sim::walk_hour`.
    pub target: Option<(i64, i64)>,
    /// La tâche poursuit une cible mobile (gibier, meute, cheptel, rival) : la marche
    /// vise la bête du moment, pas `target` ; le client ne la rejoue pas.
    pub chasing: bool,
}

/// P1 : les étapes A* qu'un humain suivra dans l'heure à venir (celles qui tiennent
/// dans une heure de marche, plus la suivante). Absent : il va en ligne droite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteDot {
    pub id: u64,
    pub steps: Vec<(i64, i64)>,
}

/// P10 : la marche d'un humain pendant le dernier pas (l'heure écoulée) : le client la
/// rejoue au bit près par `cairn_sim::walk_hour(start, target, steps)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WalkDot {
    pub id: u64,
    pub start: (f64, f64),
    pub target: (i64, i64),
    pub steps: Vec<(i64, i64)>,
    pub task: Option<cairn_sim::TaskKind>,
}

/// Les étapes d'un trajet qui tiennent dans une heure de marche depuis `pos`, plus la suivante.
pub fn hour_steps(pos: (f64, f64), steps: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let mut out = Vec::new();
    let mut at = pos;
    let mut walked = 0.0;
    for &s in steps {
        out.push(s);
        let c = (s.0 as f64 + 0.5, s.1 as f64 + 0.5);
        walked += ((c.0 - at.0).powi(2) + (c.1 - at.1).powi(2)).sqrt();
        at = c;
        if walked > cairn_sim::agent::WALK_TILES_PER_TICK {
            break;
        }
    }
    out
}

/// Troupeau ou meute : l'entité de simulation est le **groupe**, pas la bête
/// (choix de la Phase 2), et c'est ce que le fil transporte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FaunaRole {
    Herd,
    Pack,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FaunaDot {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub role: FaunaRole,
    pub species: Species,
    pub population: f32,
    /// Le troupeau fuit (`HerdState::Fleeing`) : le client fait galoper les bêtes.
    /// Toujours faux pour une meute.
    pub fleeing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StructureDot {
    pub kind: StructureKind,
    pub clan: u64,
    pub x: f64,
    pub y: f64,
    /// Un bâtiment que plus aucun clan ne revendique tombe en ruine ; le client
    /// le grise plutôt que de le faire disparaître d'un coup.
    pub abandoned: bool,
}

/// Une cellule météo ou un incendie : deux disques qui s'affichent pareil, et
/// dont l'un dit où le sol peut encore prendre feu.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WeatherDot {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    /// `None` = un incendie. Un feu n'est pas une météo, mais il se dessine
    /// dans la même couche et se filtre par la même région.
    pub kind: Option<WeatherKind>,
}

/// Ce qu'un peuple montre de lui à distance. Les clans sont peu nombreux et
/// tiennent en quelques centaines d'octets : ils ne sont **pas** filtrés par
/// région — on veut pouvoir lire les tensions d'un peuple qu'on ne regarde pas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClanSummary {
    pub id: u64,
    /// Le nom est calculé au serveur (`cairn_sim::names`, fonction pure de la
    /// seed) : le client pourrait le refaire, mais l'envoyer garantit que les
    /// deux disent le même mot.
    pub name: String,
    pub home_x: f64,
    pub home_y: f64,
    pub members: usize,
    pub stock: f32,
    pub chief: u64,
    pub chief_name: String,
    pub founded_tick: u64,
    pub age: Age,
    pub desired: Option<StructureKind>,
    /// Les techs encore portées par au moins un membre vivant. Un savoir que
    /// plus personne ne porte quitte cette liste de lui-même — l'oubli du §5.4
    /// se voit ici sans qu'on ait rien à effacer.
    pub corpus: Vec<TechId>,
    /// Ce que ce peuple croit de vous, si tant est qu'il croie quelque chose.
    pub creed: Creed,
    pub believers: usize,
    pub fervor: f32,
}

/// L'humanité en chiffres, à l'échelle du monde entier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldStatus {
    pub tick: u64,
    pub faith: f32,
    pub population: usize,
    pub females: usize,
    pub males: usize,
    pub children: usize,
    pub births: usize,
    pub deaths: usize,
    /// Ventilation des morts, dans l'ordre de déclaration de [`DeathCause`].
    /// Le contre-champ de la Chronique : un bilan de raid ne veut rien dire
    /// s'il ne correspond pas à des morts enregistrées.
    pub deaths_by_cause: Vec<(DeathCause, u32)>,
    /// Effectifs par tranche de dix ans, de 0-9 à 80+.
    pub age_pyramid: Vec<u32>,
    pub herbivores: f32,
    pub predators: f32,
    pub herds: usize,
    pub packs: usize,
    /// Ce que l'humanité sait encore faire — l'union de tous les corpus.
    pub known_techs: Vec<TechId>,
    /// Longueur du journal : le client sait s'il a du retard à rattraper.
    pub chronicle_len: usize,
    pub mean_foraging: f32,
    pub mean_hunting: f32,
}

/// Tout ce qu'un observateur reçoit d'un tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub status: WorldStatus,
    /// La fenêtre effectivement servie — le client vérifie qu'on lui répond
    /// bien sur ce qu'il a demandé.
    pub region: Region,
    pub agents: Vec<AgentDot>,
    /// P1 : les étapes de l'heure des humains de la fenêtre qui suivent un trajet A*.
    pub routes: Vec<RouteDot>,
    /// P10 : les marches de l'heure écoulée des humains de la fenêtre.
    pub walks: Vec<WalkDot>,
    pub fauna: Vec<FaunaDot>,
    pub structures: Vec<StructureDot>,
    pub weather: Vec<WeatherDot>,
    pub shrines: Vec<(f64, f64)>,
    pub clans: Vec<ClanSummary>,
    /// Tension entre deux peuples, clé ordonnée. Ce qui monte ici finit en
    /// affrontement : c'est la donnée la plus prédictive du panneau.
    pub tensions: Vec<(u64, u64, f32)>,
}

/// Nombre de tranches de la pyramide des âges (0-9 … 80+).
const AGE_BUCKETS: usize = 9;

impl WorldSnapshot {
    /// Extrait du monde ce qu'un observateur de cette région doit voir.
    ///
    /// Une seule passe sur les agents sert les deux régimes : elle agrège pour
    /// tout le monde (pyramide, sexes, compétences) **et** retient les points à
    /// dessiner pour cette fenêtre. Faire deux passes coûterait deux fois le
    /// prix du régime le plus cher, pour rien.
    pub fn from_sim(sim: &Sim, region: Region) -> Self {
        use cairn_sim::{AgentId, Behavior, Demographics, FaunaId, Herd, Pack, Position, Skills};

        let tick = sim.time.tick;
        let mut agents = Vec::new();
        let mut routes = Vec::new();
        let mut age_pyramid = vec![0u32; AGE_BUCKETS];
        let (mut females, mut males, mut children) = (0usize, 0usize, 0usize);
        let (mut sum_foraging, mut sum_hunting) = (0.0f32, 0.0f32);

        for (_, (id, pos, demo, behavior, membership, skills, kin)) in sim
            .agents
            .query::<(
                &AgentId,
                &Position,
                &Demographics,
                &Behavior,
                &cairn_sim::ClanMembership,
                &Skills,
                Option<&cairn_sim::Kinship>,
            )>()
            .iter()
        {
            let age_years = (tick as i64 - demo.born_tick) as f32
                / (cairn_core::TICKS_PER_DAY as f32 * cairn_core::DAYS_PER_YEAR as f32);

            match demo.sex {
                Sex::Female => females += 1,
                Sex::Male => males += 1,
            }
            if age_years < ADULT_AGE_YEARS {
                children += 1;
            }
            let bucket = ((age_years / 10.0) as usize).min(AGE_BUCKETS - 1);
            age_pyramid[bucket] += 1;
            sum_foraging += skills.foraging;
            sum_hunting += skills.hunting;

            if region.contains(pos.x, pos.y) {
                agents.push(AgentDot {
                    id: id.0,
                    x: pos.x,
                    y: pos.y,
                    sex: demo.sex,
                    age_years,
                    activity: behavior.activity,
                    clan: membership.0.map(|c| c.0),
                    mother: if age_years < 1.0 { kin.and_then(|k| k.mother).map(|m| m.0) } else { None },
                    target: behavior.task.map(|t| t.target),
                    chasing: behavior.task.is_some_and(|t| cairn_sim::chases_moving_target(t.kind)),
                });
                if let (Some(task), Some((goal, steps))) = (behavior.task, sim.route_steps(*id))
                    && goal == task.target
                {
                    routes.push(RouteDot { id: id.0, steps: hour_steps((pos.x, pos.y), steps) });
                }
            }
        }

        let walks = sim
            .last_walks
            .iter()
            .filter(|w| region.contains(w.start.0, w.start.1) || agents.iter().any(|a: &AgentDot| a.id == w.id))
            .map(|w| WalkDot { id: w.id, start: w.start, target: w.target, steps: w.steps.clone(), task: w.kind })
            .collect();
        let population = females + males;
        let inv = if population == 0 { 0.0 } else { 1.0 / population as f32 };

        let mut fauna = Vec::new();
        for (_, (id, herd, pos)) in sim.fauna.query::<(&FaunaId, &Herd, &Position)>().iter() {
            if region.contains(pos.x, pos.y) {
                fauna.push(FaunaDot {
                    id: id.0,
                    x: pos.x,
                    y: pos.y,
                    role: FaunaRole::Herd,
                    species: herd.species,
                    population: herd.population,
                    fleeing: herd.state == cairn_sim::HerdState::Fleeing,
                });
            }
        }
        for (_, (id, pack, pos)) in sim.fauna.query::<(&FaunaId, &Pack, &Position)>().iter() {
            if region.contains(pos.x, pos.y) {
                fauna.push(FaunaDot {
                    id: id.0,
                    x: pos.x,
                    y: pos.y,
                    role: FaunaRole::Pack,
                    species: pack.species,
                    population: pack.population,
                    fleeing: false,
                });
            }
        }

        let structures = sim
            .structures
            .iter()
            .filter(|s| region.contains(s.pos.0, s.pos.1))
            .map(|s| StructureDot {
                kind: s.kind,
                clan: s.clan.0,
                x: s.pos.0,
                y: s.pos.1,
                abandoned: s.abandoned_since.is_some(),
            })
            .collect();

        let weather = sim
            .weather
            .iter()
            .filter(|c| region.touches_disk(c.pos.0, c.pos.1, c.radius))
            .map(|c| WeatherDot { x: c.pos.0, y: c.pos.1, radius: c.radius, kind: Some(c.kind) })
            .chain(sim.fires.iter().filter(|f| region.touches_disk(f.pos.0, f.pos.1, f.radius)).map(|f| {
                WeatherDot { x: f.pos.0, y: f.pos.1, radius: f.radius, kind: None }
            }))
            .collect();

        let shrines = sim
            .shrines
            .iter()
            .filter(|s| region.contains(s.pos.0, s.pos.1))
            .map(|s| s.pos)
            .collect();

        let clans = sim
            .clans
            .iter()
            .map(|c| {
                let theology = sim.clan_theology(c.id);
                ClanSummary {
                    id: c.id.0,
                    name: sim.clan_name(c.id),
                    home_x: c.home.0,
                    home_y: c.home.1,
                    members: c.members.len(),
                    stock: c.stock,
                    chief: c.chief.0,
                    chief_name: sim.agent_name(c.chief).unwrap_or_default(),
                    founded_tick: c.founded_tick,
                    age: sim.clan_age(c.id),
                    desired: c.desired,
                    corpus: sim.clan_corpus(c.id).into_iter().collect(),
                    creed: theology.creed(),
                    believers: theology.believers,
                    fervor: theology.fervor,
                }
            })
            .collect::<Vec<_>>();

        let mut tensions = Vec::new();
        for i in 0..sim.clans.len() {
            for j in (i + 1)..sim.clans.len() {
                let (a, b) = (sim.clans[i].id, sim.clans[j].id);
                let t = sim.clan_relations.tension_between(a, b);
                if t > 0.0 {
                    tensions.push((a.0, b.0, t));
                }
            }
        }

        let mut deaths_by_cause: Vec<(DeathCause, u32)> = Vec::new();
        for d in &sim.deaths {
            match deaths_by_cause.iter_mut().find(|(c, _)| *c == d.cause) {
                Some((_, n)) => *n += 1,
                None => deaths_by_cause.push((d.cause, 1)),
            }
        }

        let (herbivores, predators, herds, packs) = sim.fauna_census();

        Self {
            status: WorldStatus {
                tick,
                faith: sim.faith,
                population,
                females,
                males,
                children,
                births: sim.births.len(),
                deaths: sim.deaths.len(),
                deaths_by_cause,
                age_pyramid,
                herbivores,
                predators,
                herds,
                packs,
                known_techs: sim.known_techs.iter().copied().collect(),
                chronicle_len: sim.chronicle.len(),
                mean_foraging: sum_foraging * inv,
                mean_hunting: sum_hunting * inv,
            },
            region,
            agents,
            routes,
            walks,
            fauna,
            structures,
            weather,
            shrines,
            clans,
            tensions,
        }
    }
}

/// Seuil d'âge adulte, en années — le même que celui de la simulation
/// (`demography`). Répété ici pour que le client n'ait pas à le connaître :
/// il reçoit un âge, pas une règle.
const ADULT_AGE_YEARS: f32 = 14.0;

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::WorldSeed;
    use cairn_sim::{AgentId, Behavior};

    /// Une scène minuscule mais **réelle** : un vrai `Sim`, de vrais agents.
    fn scene() -> Sim {
        let mut sim = Sim::new(WorldSeed(42), 256);
        sim.allow_wildfires = false;
        sim.allow_weather = false;
        sim.allow_fauna_immigration = false;
        sim
    }

    #[test]
    fn la_region_filtre_ce_qui_se_dessine_mais_pas_ce_qui_se_resume() {
        let mut sim = scene();
        // Deux humains très loin l'un de l'autre : un dans la fenêtre, un hors.
        sim.spawn_agent(0.0, 0.0);
        sim.spawn_agent(100_000.0, 100_000.0);

        let window = Region::around((0.0, 0.0), 1_000, 1_000);
        let snap = WorldSnapshot::from_sim(&sim, window);

        // Ce qui se dessine est filtré…
        assert_eq!(snap.agents.len(), 1, "un seul agent est dans la fenêtre");
        // …ce qui se résume ne l'est pas : la population est celle du monde.
        assert_eq!(snap.status.population, 2, "l'humanité entière est comptée");
    }

    /// P8 : une averse ou un incendie dont le centre est hors de la fenêtre mais dont le
    /// disque la touche est envoyé ; un disque qui ne la touche pas ne l'est pas.
    #[test]
    fn une_cellule_dont_le_disque_touche_la_fenetre_est_envoyee() {
        let mut sim = scene();
        let window = Region::around((0.0, 0.0), 1_000, 1_000);
        let edge = window.max_x as f64;
        sim.weather.push(cairn_sim::weather::WeatherCell {
            pos: (edge + 500.0, 0.0),
            radius: 700.0,
            kind: cairn_sim::weather::WeatherKind::Rain,
            age_days: 0,
        });
        sim.weather.push(cairn_sim::weather::WeatherCell {
            pos: (edge + 900.0, 0.0),
            radius: 700.0,
            kind: cairn_sim::weather::WeatherKind::Rain,
            age_days: 0,
        });
        sim.fires.push(cairn_sim::fire::Fire { pos: (0.0, edge + 300.0), radius: 400.0, age_days: 0 });
        let snap = WorldSnapshot::from_sim(&sim, window);
        assert_eq!(snap.weather.len(), 2, "l'averse qui déborde et l'incendie, pas l'averse trop loin");
    }

    /// P8 : un nourrisson de moins d'un an porte l'identifiant de sa mère ; un enfant plus
    /// âgé, non.
    #[test]
    fn un_nourrisson_connait_sa_mere() {
        let mut sim = scene();
        let mother = sim.spawn_agent(0.0, 0.0);
        let baby = sim.spawn_agent(1.0, 0.0);
        let older = sim.spawn_agent(2.0, 0.0);
        let tick = sim.time.tick as i64;
        let year = (cairn_core::TICKS_PER_DAY * cairn_core::DAYS_PER_YEAR) as i64;
        for (_, (id, demo, kin)) in sim.agents.query_mut::<(&AgentId, &mut cairn_sim::Demographics, &mut cairn_sim::Kinship)>() {
            if *id == baby {
                demo.born_tick = tick - year / 2;
                kin.mother = Some(mother);
            } else if *id == older {
                demo.born_tick = tick - 2 * year;
                kin.mother = Some(mother);
            }
        }
        let snap = WorldSnapshot::from_sim(&sim, Region::everything());
        let get = |id: AgentId| snap.agents.iter().find(|a| a.id == id.0).expect("humain").mother;
        assert_eq!(get(baby), Some(mother.0), "le nourrisson de six mois connaît sa mère");
        assert_eq!(get(older), None, "l'enfant de deux ans n'est plus porté");
        assert_eq!(get(mother), None);
    }

    /// P1 : la cible de la tâche passe dans l'instantané ; les étapes d'un trajet sont
    /// coupées à une heure de marche, plus la suivante.
    #[test]
    fn la_cible_et_les_etapes_de_l_heure_sont_envoyees() {
        let mut sim = scene();
        let a = sim.spawn_agent(0.0, 0.0);
        for (_, (id, b)) in sim.agents.query_mut::<(&AgentId, &mut Behavior)>() {
            if *id == a {
                b.task = Some(cairn_sim::Task { kind: cairn_sim::TaskKind::Wander, target: (40, 0) });
            }
        }
        let snap = WorldSnapshot::from_sim(&sim, Region::everything());
        let dot = snap.agents.iter().find(|d| d.id == a.0).expect("humain");
        assert_eq!(dot.target, Some((40, 0)));
        assert!(!dot.chasing);
        // Étapes tous les 1 000 tuiles : une heure (2 000 tuiles) en couvre deux, plus la suivante.
        let steps: Vec<(i64, i64)> = (1..10).map(|k| (k * 1_000, 0)).collect();
        assert_eq!(hour_steps((0.5, 0.5), &steps), vec![(1_000, 0), (2_000, 0), (3_000, 0)]);
    }

    /// P10 : les marches du dernier pas passent dans l'instantané, filtrées par la fenêtre.
    #[test]
    fn les_marches_de_l_heure_ecoulee_sont_envoyees() {
        let mut sim = scene();
        sim.last_walks = vec![
            cairn_sim::Walk { id: 7, start: (10.0, 10.0), target: (500, 10), steps: vec![(200, 40)], kind: Some(cairn_sim::TaskKind::Wander) },
            cairn_sim::Walk { id: 8, start: (90_000.0, 0.0), target: (91_000, 0), steps: vec![], kind: None },
        ];
        let snap = WorldSnapshot::from_sim(&sim, Region::around((0.0, 0.0), 1_000, 1_000));
        assert_eq!(snap.walks.len(), 1, "seule la marche partie dans la fenêtre");
        let w = &snap.walks[0];
        assert_eq!((w.id, w.start, w.target, w.steps.clone()), (7, (10.0, 10.0), (500, 10), vec![(200, 40)]));
    }

    /// P8 : l'état de fuite d'un troupeau passe dans l'instantané.
    #[test]
    fn un_troupeau_en_fuite_est_marque() {
        let mut sim = scene();
        let calm = sim.spawn_herd(0.0, 0.0, 20.0);
        let fleeing = sim.spawn_herd(50.0, 0.0, 20.0);
        for (_, (id, herd)) in sim.fauna.query_mut::<(&cairn_sim::FaunaId, &mut cairn_sim::Herd)>() {
            herd.state = if *id == fleeing { cairn_sim::HerdState::Fleeing } else { cairn_sim::HerdState::Grazing };
        }
        let snap = WorldSnapshot::from_sim(&sim, Region::everything());
        let get = |id: cairn_sim::FaunaId| snap.fauna.iter().find(|f| f.id == id.0).expect("troupeau").fleeing;
        assert!(get(fleeing), "le troupeau en fuite est marqué");
        assert!(!get(calm), "le troupeau qui broute ne l'est pas");
    }

    #[test]
    fn la_region_totale_ne_filtre_rien() {
        let mut sim = scene();
        sim.spawn_agent(0.0, 0.0);
        sim.spawn_agent(100_000.0, 100_000.0);

        let snap = WorldSnapshot::from_sim(&sim, Region::everything());
        assert_eq!(snap.agents.len(), 2);
    }

    #[test]
    fn un_instantane_survit_a_l_aller_retour() {
        let mut sim = scene();
        for i in 0..8 {
            sim.spawn_agent(i as f64 * 3.0, 0.0);
        }
        sim.step();

        let snap = WorldSnapshot::from_sim(&sim, Region::everything());
        let bytes = crate::encode(&snap).expect("encodage");
        let back: WorldSnapshot = crate::decode(&bytes).expect("décodage");
        assert_eq!(snap, back, "le fil ne déforme rien");
    }

    /// Ce test ne vérifie pas une valeur, il **mesure** : combien pèse un
    /// instantané ? C'est le chiffre qui décidera si un delta est nécessaire
    /// (BRIEF §8.5, deltas à 5-10 Hz) — on ne l'écrira qu'une fois ce coût
    /// jugé trop lourd, pas avant (règle §0.3).
    #[test]
    fn le_poids_d_un_instantane_est_mesure() {
        let mut sim = scene();
        for i in 0..40 {
            sim.spawn_agent((i % 8) as f64 * 4.0, (i / 8) as f64 * 4.0);
        }
        sim.step();

        let snap = WorldSnapshot::from_sim(&sim, Region::everything());
        let bytes = crate::encode(&snap).expect("encodage");
        let per_agent = bytes.len() as f64 / snap.agents.len().max(1) as f64;
        println!(
            "instantané : {} octets pour {} agents ({:.0} o/agent)",
            bytes.len(),
            snap.agents.len(),
            per_agent
        );
        // Une borne large, qui ne casse que si quelqu'un met le monde entier
        // dans le flux — la mesure est le propos, pas le seuil.
        assert!(per_agent < 200.0, "un agent ne doit pas coûter un roman sur le fil");
    }
}
