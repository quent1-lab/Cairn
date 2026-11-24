//! Pas 2 : l'exécution des tâches (J0, découpe de `Sim::step`).

use cairn_core::Portable;

use super::*;

impl Sim {
    pub(super) fn pas_execution(&mut self, time: SimTime, photo: &Photo) -> Vec<Kill> {
        let Photo { herds, packs, humans, .. } = photo;
        // n'entame pas le gibier pendant que les autres délibèrent dessus.
        // `path_budget` borne le nombre d'A* lancés ce tick (agents bloqués
        // par l'eau). `clan_stock` est une copie de travail des réserves —
        // dépôts (chasse) et retraits (`EatFromStock`) s'y accumulent au fil
        // des agents, reportée sur `self.clans` une fois la boucle finie.
        let mut kills: Vec<Kill> = Vec::new();
        let mut path_budget = PathBudget::new(PATH_REQUESTS_PER_TICK);
        let mut clan_stock: BTreeMap<ClanId, f32> =
            self.clans.iter().map(|c| (c.id, c.stock)).collect();
        // Copie de travail des structures : `Build` y pousse la structure
        // achevée (financée par `clan_stock`), reportée sur `self` en fin de
        // boucle. Clairsemé — quelques éléments par clan, clone négligeable.
        let mut structures = self.structures.clone();
        let mut engagements: Vec<Engagement> = Vec::new();
        let mut clashes: Vec<Clash> = Vec::new();
        let mut shares: Vec<Share> = Vec::new();
        for (
            _,
            (id, pos, phys, traits, demo, behavior, mem, agent_skills, membership, carrying, prestige, wound, ledger),
        ) in self.agents.query_mut::<(
            &AgentId,
            &mut Position,
            &mut Physiology,
            &Traits,
            &Demographics,
            &mut Behavior,
            &mut Memory,
            &mut Skills,
            &ClanMembership,
            &mut Carrying,
            &mut Prestige,
            &Wound,
            &mut crate::yields::Yields,
        )>() {
            ledger.forget_hour();
            if demo.is_infant(time.tick) {
                continue;
            }
            // L'heure se compte à l'activité qu'on mène en l'entamant (MAR-6).
            let pursuit = behavior.task.and_then(|t| crate::yields::Pursuit::of(t.kind));
            // La capacité de travail porte l'âge (un enfant cueille mal) **et**
            // la plaie (un blessé peine à tout — §3.1) : c'est là que
            // « improductif » se paie. Le savoir-faire, lui, vit dans `Skills`.
            let before = (pos.x, pos.y);
            let kcal_before = ledger.kcal;
            let sight = crate::climate::sight(self.climate.light(pos.tile().1, time));
            let work = demography::work_capacity(demo.age_years(time.tick))
                * (1.0 - WOUND_WORK_PENALTY * wound.0);
            let outcome = execute(
                &mut crate::vue::Geste::new(&mut self.world),
                &mut self.routes,
                &mut path_budget,
                *id,
                pos,
                phys,
                behavior,
                &herds,
                &packs,
                &humans,
                work,
                traits,
                agent_skills,
                membership.0,
                &mut clan_stock,
                carrying,
                prestige,
                &mut structures,
                &mut engagements,
                &mut clashes,
                &mut shares,
                ledger,
                time.tick,
                sight,
                &self.clan_relations,
            );
            // Ce que l'heure a coûté de plus que le repos au camp : la marche,
            // la cueillette ou l'approche, selon ce qu'on a fait.
            if let Some(p) = pursuit {
                let body = crate::energy::Body::of(demo.age_years(time.tick), demo.sex);
                let extra = crate::energy::activity_factor(behavior.activity)
                    - crate::energy::activity_factor(Activity::Idle);
                ledger.spend_hour(p, f64::from(extra * body.bmr_day / 24.0));
            }
            // La viande portée se gâte comme une réserve sans technique.
            if carrying.0 > 0.0 {
                carrying.0 *= (-1.0 / (FRESH_KEEP_DAYS * TICKS_PER_DAY as f64)).exp_p() as f32;
            }
            // Une piste croisée en marchant (CHA-2) : un adulte qui la remarque —
            // il faut y voir — la suit jusqu'à où le troupeau est passé en
            // dernier ; c'est ce qui fait retrouver le gibier au matin.
            if behavior.activity == Activity::Walking
                && demo.is_adult(time.tick)
                && sight >= fauna::TRAIL_SIGHT
                && let Some((spot, at)) =
                    fauna::crossed_trail(&self.herd_trails, before, (pos.x, pos.y), fauna::TRAIL_READ_TILES)
                && mem.game.is_none_or(|(_, seen)| seen < at)
            {
                mem.game = Some(((spot.0.floor() as i64, spot.1.floor() as i64), at));
            }
            // Où que la tâche l'ait mené, l'agent note où il a mis les pieds.
            mem.note_visit(pos.tile());
            // MEM-1 : et ce que le lieu a été pour lui cette heure.
            let gained = [0, 1].map(|i| ledger.kcal[i] - kcal_before[i]);
            mem.live_hour(
                (pos.x, pos.y),
                time.tick,
                pursuit,
                gained,
                (sight >= fauna::TRAIL_SIGHT).then(|| self.world.tile(pos.tile().0, pos.tile().1).biomass),
                behavior.activity == Activity::Drinking,
                behavior.activity == Activity::Sleeping,
            );
            if behavior.activity == Activity::Sleeping {
                mem.lodge = Some(pos.tile()); // le gîte d'où partira la sortie de demain
            }
            if let Some(kill) = outcome {
                kills.push(kill);
            }
        }
        // Dénouement des affrontements du tick : les meutes encaissent la somme
        // des coups, leur riposte se partage en plaies (mortelles à 1).
        combat::resolve(self, &engagements);
        // Puis les raids inter-clans : coups mutuels, butin, morts par violence.
        combat::observe_clashes(self, &clashes);
        combat::resolve_clashes(self, &clashes);
        // Puis les parts de viande offertes autour des prises.
        resolve_shares(self, &shares);
        self.hunted_head += kills.iter().map(|k| k.head).sum::<f32>();
        self.last_walks = std::mem::take(&mut path_budget.walks);
        self.path_calls += u64::from(PATH_REQUESTS_PER_TICK - path_budget.left);
        self.path_denied += u64::from(path_budget.denied);
        structures.sort_by_key(|s| (s.clan.0, s.kind));
        self.structures = structures;
        // Report des dépôts/retraits de la boucle, et une heure de
        // pourrissement : la réserve se gâte (`FRESH_KEEP_DAYS`), moins vite
        // à l'abri d'un grenier. On
        // efface aussi le désir déjà satisfait ce tick, pour ne pas faire
        // marcher inutilement d'autres membres vers un chantier déjà achevé
        // (le prochain `structures::plan` de minuit le referait de toute
        // façon, mais autant couper court tout de suite).
        // Part des membres de chaque clan qui savent conserver.
        let mut preserving: BTreeMap<ClanId, (u32, u32)> = BTreeMap::new();
        let preservation = self.tech_tree.id_of("preservation");
        for (_, (membership, knowledge)) in self.agents.query::<(&ClanMembership, &Knowledge)>().iter() {
            if let Some(clan_id) = membership.0 {
                let e = preserving.entry(clan_id).or_insert((0, 0));
                e.1 += 1;
                if preservation.is_some_and(|t| knowledge.has(t)) {
                    e.0 += 1;
                }
            }
        }
        for clan in &mut self.clans {
            if let Some(&stock) = clan_stock.get(&clan.id) {
                let (knowers, members) = preserving.get(&clan.id).copied().unwrap_or((0, 0));
                let share = f64::from(knowers) / f64::from(members.max(1));
                let keep_days = (FRESH_KEEP_DAYS + (PRESERVED_KEEP_DAYS - FRESH_KEEP_DAYS) * share)
                    * f64::from(structures::granary_keep_factor(clan.id, &self.structures));
                let keep = (-1.0 / (keep_days * cairn_core::TICKS_PER_DAY as f64)).exp_p();
                clan.stock = (f64::from(stock.max(0.0)) * keep) as f32;
            }
            if let Some(kind) = clan.desired
                && self.structures.iter().any(|s| s.clan == clan.id && s.kind == kind)
            {
                clan.desired = None;
            }
        }
        kills
    }
}

/// Rayon dans lequel on accourt à une prise pour en avoir sa part : la
/// portée de la voix et du regard autour d'un dépeçage, ~500 m.
pub(super) const SHARE_RADIUS_TILES: f64 = cairn_core::km_to_tiles(0.5);

/// Une part de viande offerte par un chasseur autour de sa prise, à
/// distribuer après la boucle d'exécution (on ne touche pas à la faim des
/// autres pendant qu'on itère sur eux).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Share {
    pub(crate) giver: AgentId,
    pub(crate) pos: (f64, f64),
    pub(crate) amount: f32,
}

/// Distribue les parts : les plus affamés d'abord, chacun mange au plus sa
/// faim. Ce que personne n'a mangé revient au chasseur, qui le porte — on
/// n'offre pas pour jeter.
pub(super) fn resolve_shares(sim: &mut Sim, shares: &[Share]) {
    for share in shares {
        let r2 = SHARE_RADIUS_TILES * SHARE_RADIUS_TILES;
        let mut near: Vec<(f32, AgentId, hecs::Entity)> = sim
            .agents
            .query::<(&AgentId, &Position, &Physiology)>()
            .iter()
            .filter(|(_, (id, p, ph))| {
                **id != share.giver
                    && ph.hunger > 0.0
                    && (p.x - share.pos.0).powi_p(2) + (p.y - share.pos.1).powi_p(2) <= r2
            })
            .map(|(e, (id, _, ph))| (ph.hunger, *id, e))
            .collect();
        near.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.0.cmp(&b.1.0)));
        let mut left = share.amount;
        for (_, _, entity) in near {
            if left <= 0.0 {
                break;
            }
            if let Ok(ph) = sim.agents.query_one_mut::<&mut Physiology>(entity) {
                let eaten = ph.eat_points(left);
                left -= eaten;
                crate::food_stats::fed(crate::food_stats::Source::Shared, eaten);
            }
        }
        if left > 0.0 {
            let giver = sim
                .agents
                .query_mut::<(&AgentId, &mut Carrying)>()
                .into_iter()
                .find(|(_, (id, _))| **id == share.giver)
                .map(|(_, (_, carrying))| carrying);
            match giver {
                Some(carrying) => {
                    carrying.0 += left;
                    crate::food_stats::fed(crate::food_stats::Source::HuntCarried, left);
                }
                None => crate::food_stats::fed(crate::food_stats::Source::HuntWasted, left),
            }
        }
    }
}

/// Chance, pour un chasseur moyen, de tuer dans l'heure quand il est à portée.
/// Un chasseur hadza abat un gros animal une fois par ~29 jours de chasse
/// (1-3 % des jours, arc seul) ; les Ju/'hoansi rapportent de la viande sur
/// moins de 27 % des jours, petit gibier compris. 2 % par heure à portée donne
/// ~11 % sur six heures de poursuite : le milieu de cette fourchette.
pub(super) const HUNT_SUCCESS_PER_HOUR: f32 = 0.02;

/// L'approche de `hunter`, à portée au tick `tick`, tue-t-elle ? Tirage
/// déterministe (seed, tick, chasseur), chance `HUNT_SUCCESS_PER_HOUR` que la
/// compétence double au mieux.
/// De nuit, l'approche se fait à l'aveugle : la chance suit la vue (MAR-2).
pub(super) fn hunt_succeeds(seed: WorldSeed, tick: u64, hunter: AgentId, skill: f32, sight: f32) -> bool {
    let mut rng = Pcg32::new(seed.derive(crate::salt::HUNT) ^ cairn_core::splitmix64(tick), hunter.0);
    rng.next_f32() < HUNT_SUCCESS_PER_HOUR * (0.5 + skill) * sight
}

/// Portée d'une mise à mort : le chasseur doit être à ~200 m du troupeau.
pub(super) const HUNT_REACH_TILES: f64 = cairn_core::km_to_tiles(0.2);
/// Têtes prélevées par chasse réussie.
pub(super) const HUNT_YIELD_HEAD: f32 = 1.0;
/// Ce qu'une bête de `species` retire de faim, en points : son énergie
/// comestible (`Species::edible_kcal`). Un cerf vaut ~14 points, un mois de
/// nourriture pour une personne : bien plus qu'un chasseur n'en mange, d'où
/// le surplus rapporté au clan.
pub(super) fn meat_hunger(species: fauna::Species) -> f32 {
    (f64::from(species.edible_kcal()) / KCAL_PER_HUNGER) as f32
}

/// Avance la tâche courante d'un agent : marche vers la cible (en contournant
/// l'eau si besoin), puis agit. `work` est la capacité de travail liée à
/// l'âge ; les compétences (`agent_skills`) modulent le rendement des gestes
/// **et se forgent en les faisant**. Renvoie une prise si l'agent a abattu du
/// gibier ce tick.
#[allow(clippy::too_many_arguments)]
pub(super) fn execute(
    world: &mut crate::vue::Geste<'_>,
    routes: &mut BTreeMap<u64, Route>,
    path_budget: &mut PathBudget,
    id: AgentId,
    pos: &mut Position,
    phys: &mut Physiology,
    behavior: &mut Behavior,
    herds: &[HerdView],
    packs: &[PackView],
    humans: &[HumanView],
    work: f32,
    traits: &Traits,
    agent_skills: &mut Skills,
    clan: Option<ClanId>,
    clan_stock: &mut BTreeMap<ClanId, f32>,
    carrying: &mut Carrying,
    prestige: &mut Prestige,
    structures: &mut Vec<Structure>,
    engagements: &mut Vec<Engagement>,
    clashes: &mut Vec<Clash>,
    shares: &mut Vec<Share>,
    ledger: &mut crate::yields::Yields,
    tick: u64,
    sight: f32,
    relations: &social::ClanRelations,
) -> Option<Kill> {
    // Manger ce qu'on porte quand la faim revient : la viande d'une prise est
    // sur le dos, pas au foyer — ni trajet ni tâche pour y mordre.
    if phys.hunger > EAT_CARRIED_HUNGER && carrying.0 > 0.0 {
        let eaten = phys.eat_points(carrying.0);
        carrying.0 -= eaten;
        crate::food_stats::fed(crate::food_stats::Source::Carried, eaten);
    }
    let task = match behavior.task {
        Some(task) => task,
        None => {
            behavior.activity = Activity::Idle;
            return None;
        }
    };
    path_budget.kind = Some(task.kind); // P10 : la tâche de la marche relevée

    // La chasse est le seul cas où la cible **bouge** : on ne vise pas une
    // tuile mais une bête. On ré-évalue donc le troupeau à chaque tick, et
    // c'est ce qui fait que le chasseur *suit* le gibier au lieu de courir
    // vers l'herbe où il broutait il y a quatre heures.
    if task.kind == TaskKind::Hunt {
        crate::food_stats::event(crate::food_stats::Event::HuntHours, 1);
        let Some(prey) = closest_herd(pos, herds) else {
            behavior.task = None; // le troupeau est mort ou hors de vue
            behavior.activity = Activity::Idle;
            return None;
        };
        let target = (prey.pos.0.floor() as i64, prey.pos.1.floor() as i64);
        if pos.distance_tiles(target) > HUNT_REACH_TILES {
            behavior.activity = Activity::Walking;
            if advance(world.worldgen(), routes, path_budget, id, pos, target) == Move::Stuck {
                behavior.task = None;
            }
            return None;
        }
        behavior.activity = Activity::Hunting;
        // À portée ne veut pas dire tué : la bête flaire, détale, la flèche
        // manque. Chaque heure d'approche a sa chance, que le savoir-faire
        // double ou divise (`HUNT_SUCCESS_PER_HOUR`). Manquée, la chasse
        // continue : la tâche reste, on suit toujours le troupeau.
        crate::food_stats::event(crate::food_stats::Event::HuntReachHours, 1);
        if !hunt_succeeds(world.seed(), tick, id, agent_skills.hunting, sight) {
            return None;
        }
        // Un bon chasseur tire tout de sa bête (dépeçage, rien de perdu), un
        // novice en gâche un quart — et chaque mise à mort forge le geste bien
        // plus qu'une heure d'affût.
        let nutrition = meat_hunger(prey.species) * (0.75 + 0.25 * agent_skills.hunting);
        ledger.gain(crate::yields::Pursuit::Hunt, f64::from(nutrition) * KCAL_PER_HUNGER);
        skills::practice(
            &mut agent_skills.hunting,
            skills::hunt_cap(traits),
            skills::KILL_PRACTICE_BOOST,
        );
        // Une bête tuée n'est pas une portion calibrée : ce qui dépasse la
        // faim du moment ne rejoint pas le stock du clan sur-le-champ (voir
        // le commentaire de module de `social`) — il faut d'abord le
        // rapporter au foyer (`Carrying`, `TaskKind::BringSurplusHome`),
        // sans quoi la viande se téléporterait depuis le lieu de la chasse.
        let eaten = phys.eat_points(nutrition);
        let mut surplus = nutrition - eaten;
        crate::food_stats::fed(crate::food_stats::Source::HuntEaten, eaten);
        crate::food_stats::event(crate::food_stats::Event::Kills, 1);
        // Partager la prise avec ceux qui ont faim autour : ni une règle, ni un
        // devoir de clan — une disposition. La part offerte suit la
        // sociabilité héritée ; ce qui n'est pas offert est rapporté au clan
        // ou laissé sur place, comme avant.
        let offered = surplus * traits.sociability;
        if offered > 0.0 {
            shares.push(Share { giver: id, pos: (pos.x, pos.y), amount: offered });
            surplus -= offered;
        }
        // Ce qu'il n'offre pas, il le garde — clan ou pas : rapporté au foyer
        // s'il en a un, mangé plus tard sinon (voir le haut de `execute`).
        if surplus > 0.0 {
            carrying.0 += surplus;
            crate::food_stats::fed(crate::food_stats::Source::HuntCarried, surplus);
        }
        behavior.task = None;
        return Some(Kill { herd: prey.entity, head: HUNT_YIELD_HEAD });
    }

    // Affronter une meute : comme la chasse, la cible **bouge** (on ré-évalue la
    // meute la plus proche) ; mais l'issue ne se règle pas ici. Au contact, on
    // enregistre une passe d'armes — le combat se dénoue **en groupe** après
    // l'exécution (`combat::resolve`), pour que la meute encaisse la somme des
    // coups et que sa riposte se partage entre les assaillants.
    if task.kind == TaskKind::HuntPredator {
        let Some(prey) = closest_pack(pos, packs) else {
            behavior.task = None; // meute morte ou hors de vue
            behavior.activity = Activity::Idle;
            return None;
        };
        let target = (prey.pos.0.floor() as i64, prey.pos.1.floor() as i64);
        if pos.distance_tiles(target) > HUNT_REACH_TILES {
            behavior.activity = Activity::Walking;
            if advance(world.worldgen(), routes, path_budget, id, pos, target) == Move::Stuck {
                behavior.task = None;
            }
            return None;
        }
        behavior.activity = Activity::Fighting;
        // Le coup porté ∝ force × compétence de combat × capacité de travail
        // (un blessé frappe moins fort — `work` porte déjà la plaie). La riposte
        // est atténuée par force + combat. Le geste se forge dans `resolve`.
        let power = combat::ATTACK_POWER * traits.strength * (0.5 + agent_skills.combat) * work;
        let defense = 0.3 * traits.strength + 0.4 * agent_skills.combat;
        engagements.push(Engagement { attacker: id, pack: prey.entity, power, defense });
        behavior.task = None; // une passe d'armes, puis on redélibère
        return None;
    }

    // Garder le cheptel (domestication) : comme la chasse, la cible bouge un
    // peu (le troupeau apprivoisé, quoique ancré). On prélève durablement sur
    // lui et l'on verse au **stock commun** (le cheptel nourrit le clan, pas
    // le seul éleveur) — bien moins que sa croissance, pour qu'il se refasse.
    if task.kind == TaskKind::Herd {
        let Some(cheptel) = closest_tame_herd(pos, herds) else {
            behavior.task = None; // plus de cheptel apprivoisé en vue
            behavior.activity = Activity::Idle;
            return None;
        };
        let target = (cheptel.pos.0.floor() as i64, cheptel.pos.1.floor() as i64);
        if pos.distance_tiles(target) > HUNT_REACH_TILES {
            behavior.activity = Activity::Walking;
            if advance(world.worldgen(), routes, path_budget, id, pos, target) == Move::Stuck {
                behavior.task = None;
            }
            return None;
        }
        behavior.activity = Activity::Farming; // même geste pastoral que le champ
        skills::practice(&mut agent_skills.foraging, skills::forage_cap(traits), 1.0);
        if let Some(clan_id) = clan {
            let meat = HERD_HARVEST_HEAD * meat_hunger(cheptel.species);
            *clan_stock.entry(clan_id).or_insert(0.0) += meat;
            crate::food_stats::fed(crate::food_stats::Source::Herd, meat);
        }
        behavior.task = None;
        return Some(Kill { herd: cheptel.entity, head: HERD_HARVEST_HEAD });
    }

    // Razzier un rival : comme la chasse, la cible bouge (un humain d'un clan
    // rival) — on ré-évalue le plus proche à chaque tick. Au contact, on
    // enregistre une passe d'armes, dénouée **en groupe** après l'exécution
    // (`combat::resolve_clashes`) : la cible encaisse la somme des assauts et
    // riposte. La tension se re-teste ici : le plus proche humain d'un autre
    // clan n'est pas forcément du clan en tension (un troisième clan peut être
    // plus près, D13).
    if task.kind == TaskKind::Raid {
        let Some(my_clan) = clan else {
            behavior.task = None;
            return None;
        };
        let sight2 = cairn_core::km_to_tiles(1.5).powi_p(2);
        let mut target: Option<(AgentId, (f64, f64))> = None;
        let mut best = sight2;
        for h in humans {
            let Some(their_clan) = h.clan else { continue };
            if h.id == id
                || their_clan == my_clan
                || relations.tension_between(my_clan, their_clan) < brain::RAID_TENSION_THRESHOLD
            {
                continue;
            }
            let d2 = (pos.x - h.pos.0).powi_p(2) + (pos.y - h.pos.1).powi_p(2);
            if d2 <= best {
                best = d2;
                target = Some((h.id, h.pos));
            }
        }
        let Some((tid, tpos)) = target else {
            behavior.task = None; // plus de rival en vue
            behavior.activity = Activity::Idle;
            return None;
        };
        let tt = (tpos.0.floor() as i64, tpos.1.floor() as i64);
        if pos.distance_tiles(tt) > HUNT_REACH_TILES {
            behavior.activity = Activity::Walking;
            if advance(world.worldgen(), routes, path_budget, id, pos, tt) == Move::Stuck {
                behavior.task = None;
            }
            return None;
        }
        behavior.activity = Activity::Fighting;
        clashes.push(Clash { attacker: id, target: tid, defense: false });
        behavior.task = None; // une passe d'armes, puis on redélibère
        return None;
    }

    // Une piste ne se lit pas dans le noir (CHA-2b) : la nuit tombée, le
    // pisteur s'arrête ; le souvenir du troupeau reste pour le matin.
    if task.kind == TaskKind::Track && sight < fauna::TRAIL_SIGHT {
        behavior.activity = Activity::Idle;
        behavior.task = None;
        return None;
    }

    // Phase trajet : la cible est trop loin, on marche (budget d'une heure).
    if pos.distance_tiles(task.target) > ARRIVAL_TILES {
        behavior.activity = Activity::Walking;
        if advance(world.worldgen(), routes, path_budget, id, pos, task.target) == Move::Stuck {
            behavior.task = None; // vraiment cerné : on re-délibérera
            behavior.stuck_on = Some(task.target);
        }
        return None;
    }

    // Phase action : sur place. Les actions ciblées (boire, fourrager)
    // s'appliquent à la tuile **cible** : « arrivé » signifie à moins de
    // 1,5 tuile d'elle, pas forcément dessus.
    match task.kind {
        TaskKind::Drink => {
            behavior.activity = Activity::Drinking;
            if world.tile(task.target.0, task.target.1).has_fresh_water() {
                phys.thirst = 0.0;
            }
            behavior.task = None;
        }
        TaskKind::Forage => {
            behavior.activity = Activity::Eating;
            // Le rendement d'une heure de cueillette : l'âge (capacité) et
            // le savoir-faire, qui se forge à chaque heure pratiquée.
            // De nuit, on ne trouve presque rien à tâtons (MAR-2).
            let bite = EAT_HUNGER_PER_TICK * work * (0.6 + 0.8 * agent_skills.foraging) * sight;
            skills::practice(&mut agent_skills.foraging, skills::forage_cap(traits), 1.0);
            // D10 : on ne mange que ce que la maille offre de comestible. La
            // tuile, elle, est toujours foulée et entamée comme avant — c'est
            // l'impact de la cueillette sur la flore, un autre chantier.
            // PROTOTYPE : un champ cultivé devrait nourrir depuis sa tuile ; non
            // traité ici (aucune agriculture en un an de fondateurs, et une
            // averse met aussi la biomasse au-dessus de la capacité).
            let tile = world.tile_mut(task.target.0, task.target.1);
            let cultivated = false;
            // Un membre de clan ne cueille pas que pour sa faim : ce qui dépasse
            // son appétit, il le garde pour les siens, jusqu'à une charge
            // portable (`PLANT_LOAD_KG`), et le rapporte au stock comme la
            // viande (`Carrying`, `BringSurplusHome`). Les femmes hadza
            // rapportent au camp les trois quarts de ce qu'elles déterrent.
            let room = if clan.is_some() {
                (PLANT_LOAD_KG / energy::KG_PER_MEAT_POINT - carrying.0).max(0.0)
            } else {
                0.0
            };
            let wanted = ((phys.appetite_points() + room).min(bite) / NUTRITION_PER_BIOMASS).ceil() as u8;
            let taken = wanted.min(tile.biomass);
            tile.biomass -= taken;
            let want_kcal = f64::from(f32::from(taken) * NUTRITION_PER_BIOMASS) * KCAL_PER_HUNGER;
            let got_kcal = if cultivated {
                want_kcal
            } else {
                world.gather((pos.x, pos.y), tick, want_kcal)
            };
            let got = (got_kcal / KCAL_PER_HUNGER) as f32;
            let eaten = phys.eat_points(got);
            if clan.is_some() && got > eaten {
                carrying.0 += got - eaten;
            }
            ledger.gain(crate::yields::Pursuit::Gather, got_kcal);
            crate::food_stats::fed(crate::food_stats::Source::Forage, eaten);
            crate::food_stats::event(crate::food_stats::Event::BiomassTaken, u64::from(taken));
            crate::food_stats::event(crate::food_stats::Event::ForageHours, 1);
            crate::food_stats::event(
                crate::food_stats::Event::ForageShort,
                u64::from(taken < wanted || got_kcal < want_kcal),
            );
            let bare = world.tile(task.target.0, task.target.1).biomass == 0;
            let loaded = clan.is_none() || carrying.0 * energy::KG_PER_MEAT_POINT >= PLANT_LOAD_KG;
            if (phys.hunger <= 0.05 && loaded) || bare || got_kcal < want_kcal {
                behavior.task = None; // rassasié et chargé, ou tuile épuisée
            }
        }
        TaskKind::Cultivate => {
            behavior.activity = Activity::Farming;
            // Semer/sarcler : le travail agricole ÉLÈVE la biomasse de la tuile
            // au-dessus de ce que la nature y met — un champ rend plus qu'une
            // prairie sauvage. La récolte, elle, reste la cueillette ordinaire
            // (biomasse plus riche → meilleur rendement). Le sol se fatigue un
            // peu (§2.4) ; sans entretien, l'écologie ramène le champ en friche.
            skills::practice(&mut agent_skills.foraging, skills::forage_cap(traits), 1.0);
            let tile = world.tile_mut(task.target.0, task.target.1);
            let gain = (CULTIVATE_GAIN * work * f32::from(tile.soil_fertility) / 255.0) as u8;
            tile.biomass = tile.biomass.saturating_add(gain).min(CULTIVATED_CEILING);
            tile.soil_fertility = tile.soil_fertility.saturating_sub(CULTIVATE_FERTILITY_COST);
            behavior.task = None; // un tour d'entretien, puis on redélibère
        }
        TaskKind::EatFromStock => {
            behavior.activity = Activity::Eating;
            // Conservation stricte : ce que l'agent gagne, le stock le perd,
            // au même montant — pas de nourriture créée ni perdue au passage.
            if let Some(clan_id) = clan
                && let Some(stock) = clan_stock.get_mut(&clan_id)
            {
                let taken = phys.eat_points(*stock);
                *stock -= taken;
                crate::food_stats::fed(crate::food_stats::Source::Stock, taken);
            }
            behavior.task = None; // un puisage, puis on redélibère
        }
        TaskKind::BringSurplusHome => {
            behavior.activity = Activity::Idle;
            // Symétrique du puisage : ce que l'agent portait, le stock le
            // gagne, au même montant.
            if let Some(clan_id) = clan {
                *clan_stock.entry(clan_id).or_insert(0.0) += carrying.0;
            }
            // Prestige : ce qui a nourri le clan reste acquis à celui qui
            // l'a rapporté, à vie (voir `agent::Prestige`) — pas seulement
            // le montant déposé ce tick, tout ce qui a jamais été rapporté.
            prestige.0 += carrying.0;
            carrying.0 = 0.0;
            behavior.task = None;
        }
        TaskKind::Build(kind) => {
            behavior.activity = Activity::Idle;
            // Financé par le stock commun ; un seul exemplaire par clan et
            // par type. Le premier arrivé bâtit ; si la structure existe déjà
            // ou que le stock est retombé sous le coût entre-temps, no-op —
            // l'agent re-délibérera au prochain tick.
            if let Some(clan_id) = clan {
                let already =
                    structures.iter().any(|s| s.clan == clan_id && s.kind == kind);
                let stock = clan_stock.get(&clan_id).copied().unwrap_or(0.0);
                if !already && stock >= kind.cost() {
                    *clan_stock.entry(clan_id).or_insert(0.0) -= kind.cost();
                    structures.push(Structure {
                        kind,
                        clan: clan_id,
                        pos: (task.target.0 as f64 + 0.5, task.target.1 as f64 + 0.5),
                        built_tick: tick,
                        abandoned_since: None,
                    });
                }
            }
            behavior.task = None;
        }
        TaskKind::Sleep => {
            behavior.activity = Activity::Sleeping;
            // On dort jusqu'à récupération — sauf urgence qui réveille. Un adulte
            // récupère quand sa pression de sommeil passe le seuil de réveil de
            // Skeldon (SOM-2c) ; un enfant, quand sa fatigue est retombée.
            let rested = if phys.circadian { phys.clock.sleepiness() <= 0.0 } else { phys.fatigue <= 0.02 };
            if rested || phys.thirst > 0.95 || phys.cold > 0.95 {
                behavior.task = None;
            }
        }
        TaskKind::Shelter => {
            behavior.activity = Activity::Sheltering;
            if phys.cold <= 0.05 {
                behavior.task = None;
            }
        }
        TaskKind::Wander
        | TaskKind::Follow
        | TaskKind::Socialize
        | TaskKind::Explore
        | TaskKind::Track
        | TaskKind::SeekGame
        | TaskKind::ReturnToClan
        // Le pèlerinage n'a d'effet que d'avoir eu lieu : on est venu, on est là.
        // Ce que ça produit — des peuples qui convergent et se disputent le lieu —
        // tombe de la géométrie, pas d'un effet écrit ici.
        | TaskKind::Pilgrimage
        | TaskKind::Expedition => {
            behavior.activity = Activity::Idle;
            behavior.task = None; // arrivé — on re-délibérera aussitôt
        }
        TaskKind::Hunt => unreachable!("la chasse est traitée avant, sa cible bouge"),
        TaskKind::HuntPredator => {
            unreachable!("l'affrontement d'une meute est traité avant, sa cible bouge")
        }
        TaskKind::Herd => unreachable!("la garde du cheptel est traitée avant, sa cible bouge"),
        TaskKind::Raid => unreachable!("le raid est traité avant, sa cible (un rival) bouge"),
    }
    None
}

/// Le troupeau le plus proche de l'agent, sans borne de distance : le
/// chasseur a déjà décidé de chasser, il ne perd pas sa proie de vue au
/// premier pas. La borne de perception est appliquée à la **délibération**
/// ([`brain::decide`]), pas ici.
pub(super) fn closest_herd(pos: &Position, herds: &[HerdView]) -> Option<HerdView> {
    let mut best: Option<(f64, HerdView)> = None;
    for h in herds {
        let d2 = (pos.x - h.pos.0).powi_p(2) + (pos.y - h.pos.1).powi_p(2);
        if best.is_none_or(|(bd, _)| d2 < bd) {
            best = Some((d2, *h));
        }
    }
    best.map(|(_, h)| h)
}

/// La meute la plus proche **dans un rayon de vue** (~2 km) — au-delà, on ne la
/// poursuit pas à travers la carte (sinon un défenseur courrait sans fin après
/// une meute lointaine). Départage déterministe : distance, puis ordre de
/// l'instantané.
pub(super) fn closest_pack(pos: &Position, packs: &[PackView]) -> Option<PackView> {
    let sight2 = cairn_core::km_to_tiles(2.0).powi_p(2);
    let mut best: Option<(f64, PackView)> = None;
    for p in packs {
        let d2 = (pos.x - p.pos.0).powi_p(2) + (pos.y - p.pos.1).powi_p(2);
        if d2 <= sight2 && best.is_none_or(|(bd, _)| d2 < bd) {
            best = Some((d2, *p));
        }
    }
    best.map(|(_, p)| p)
}

/// Le **cheptel** (troupeau apprivoisé) le plus proche dans un rayon de vue —
/// pour l'éleveur qui va le garder (`TaskKind::Herd`). Ignore le gibier sauvage
/// (apprivoisement sous le seuil de domestication).
pub(super) fn closest_tame_herd(pos: &Position, herds: &[HerdView]) -> Option<HerdView> {
    let sight2 = cairn_core::km_to_tiles(2.0).powi_p(2);
    let mut best: Option<(f64, HerdView)> = None;
    for h in herds {
        if h.tameness < crate::pastoral::DOMESTICATED_THRESHOLD {
            continue;
        }
        let d2 = (pos.x - h.pos.0).powi_p(2) + (pos.y - h.pos.1).powi_p(2);
        if d2 <= sight2 && best.is_none_or(|(bd, _)| d2 < bd) {
            best = Some((d2, *h));
        }
    }
    best.map(|(_, h)| h)
}

/// Le budget d'A* d'un tick : ce qui reste, et les demandes refusées.
pub(crate) struct PathBudget {
    pub(crate) left: u32,
    pub(crate) denied: u32,
    /// P10 : les marches de ce pas (observation seule).
    pub(crate) walks: Vec<Walk>,
    /// La tâche de l'humain en cours d'exécution (pour le relevé de la marche).
    pub(crate) kind: Option<TaskKind>,
}

impl PathBudget {
    pub(crate) fn new(left: u32) -> Self {
        Self { left, denied: 0, walks: Vec::new(), kind: None }
    }
}

/// P10 : ce qu'un humain a marché pendant le dernier pas — position de départ, cible
/// effective (la bête du moment pour une poursuite), étapes A* suivies (vides : ligne
/// droite), tâche. Observation seule : `walk_hour(départ, cible, étapes)` redonne la
/// position d'arrivée, sauf si un A* a été lancé pendant ce pas après une ligne droite
/// bloquée (ses étapes sont alors celles du trajet nouveau, suivies depuis le départ).
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
    pub id: u64,
    pub start: (f64, f64),
    pub target: (i64, i64),
    pub steps: Vec<(i64, i64)>,
    pub kind: Option<TaskKind>,
}

/// Fait avancer l'agent vers `target` pour ce tick, en gérant l'évitement de
/// l'eau : ligne droite tant qu'elle passe, A* budgété (via une [`Route`]
/// persistante) dès qu'elle bute.
///
/// Le cas courant — terrain ouvert — ne touche jamais l'A* : on ne paie le
/// pathfinding que là où la géographie l'exige.
pub(super) fn advance(
    world: &cairn_worldgen::WorldGen,
    routes: &mut BTreeMap<u64, Route>,
    path_budget: &mut PathBudget,
    id: AgentId,
    pos: &mut Position,
    target: (i64, i64),
) -> Move {
    // P10 : relever la marche (départ, cible, étapes suivies), sans rien changer.
    let start = (pos.x, pos.y);
    let followed = routes.get(&id.0).filter(|r| r.goal == target).map(|r| r.waypoints[r.cursor.min(r.waypoints.len())..].to_vec());
    let outcome = advance_inner(world, routes, path_budget, id, pos, target);
    if (pos.x, pos.y) != start {
        let steps = followed
            .or_else(|| routes.get(&id.0).filter(|r| r.goal == target).map(|r| r.waypoints.clone()))
            .unwrap_or_default();
        path_budget.walks.push(Walk { id: id.0, start, target, steps, kind: path_budget.kind });
    }
    outcome
}

pub(super) fn advance_inner(
    world: &cairn_worldgen::WorldGen,
    routes: &mut BTreeMap<u64, Route>,
    path_budget: &mut PathBudget,
    id: AgentId,
    pos: &mut Position,
    target: (i64, i64),
) -> Move {
    // 1. Un trajet en cours vers cette même cible ? On le suit.
    if let Some(route) = routes.get_mut(&id.0) {
        if route.goal == target {
            let outcome = follow_route(world, route, pos, target);
            if outcome != Move::Stuck {
                return outcome;
            }
            routes.remove(&id.0); // trajet devenu inutile
            return Move::Stuck;
        }
        routes.remove(&id.0); // la cible a changé : trajet périmé
    }

    // 2. Ligne droite.
    match walk_line(world, pos, target) {
        Move::Stuck => {}
        moved => return moved,
    }

    // 3. Bloqué par l'eau : calculer un contournement, si le budget le permet.
    if path_budget.left == 0 {
        path_budget.denied += 1;
        return Move::Deferred; // pas ce tick — on retentera, la tâche est gardée
    }
    path_budget.left -= 1;
    let is_land = |x: i64, y: i64| world.elevation(x, y) > 0.0;
    match pathfind::astar(pos.tile(), target, is_land, pathfind::NODE_BUDGET) {
        Some(waypoints) if !waypoints.is_empty() => {
            let mut route = Route { goal: target, waypoints, cursor: 0 };
            let outcome = follow_route(world, &mut route, pos, target);
            routes.insert(id.0, route);
            outcome
        }
        _ => Move::Stuck, // vraiment cerné
    }
}

/// Une tâche qui poursuit une cible **mobile** : la marche de l'heure vise la bête ou
/// le rival du moment, pas `task.target` (P1 : le client ne la rejoue pas).
pub fn chases_moving_target(kind: TaskKind) -> bool {
    matches!(kind, TaskKind::Hunt | TaskKind::HuntPredator | TaskKind::Herd | TaskKind::Raid)
}

/// P1 (protocole de la session web) : la marche d'une heure, en fonction pure du
/// monde de base. `steps` : les étapes restantes du trajet A* (vide : ligne
/// droite). Rejoue exactement le pas de la simulation quand aucun contournement
/// n'est calculé pendant l'heure (un trajet nouveau, lui, n'est connu qu'après).
pub fn walk_hour(worldgen: &cairn_worldgen::WorldGen, pos: (f64, f64), target: (i64, i64), steps: &[(i64, i64)]) -> (f64, f64) {
    let mut p = Position { x: pos.0, y: pos.1 };
    if steps.is_empty() {
        walk_line(worldgen, &mut p, target);
    } else {
        let mut cursor = 0;
        follow_steps(worldgen, steps, &mut cursor, &mut p, target);
    }
    (p.x, p.y)
}

/// Suit un trajet A* : consomme les étapes déjà atteintes, marche vers la
/// prochaine (ou vers le but exact une fois le trajet épuisé) — et **enchaîne
/// les étapes dans la même heure** tant qu'il reste de la marche. Un trajet
/// s'arrêtait à chaque étape (32 à 45 m) en jetant le reste de l'heure :
/// contourner l'eau se faisait à ~45 m/h au lieu de 4 km/h.
pub(super) fn follow_route(world: &cairn_worldgen::WorldGen, route: &mut Route, pos: &mut Position, target: (i64, i64)) -> Move {
    follow_steps(world, &route.waypoints, &mut route.cursor, pos, target)
}

/// [`follow_route`] sur des étapes données (P1 : aussi rejoué hors de la simulation).
pub(super) fn follow_steps(
    world: &cairn_worldgen::WorldGen,
    waypoints: &[(i64, i64)],
    cursor: &mut usize,
    pos: &mut Position,
    target: (i64, i64),
) -> Move {
    let mut budget = WALK_TILES_PER_TICK;
    let mut moved = false;
    loop {
        while *cursor < waypoints.len() && pos.distance_tiles(waypoints[*cursor]) <= ARRIVAL_TILES {
            *cursor += 1;
        }
        let heading_to_goal = *cursor >= waypoints.len();
        let step_target = if heading_to_goal { target } else { waypoints[*cursor] };
        match walk_budgeted(world, pos, step_target, &mut budget) {
            Move::Arrived if heading_to_goal => return Move::Arrived,
            Move::Arrived => {
                *cursor += 1; // étape atteinte : on enchaîne sur la suivante
                moved = true;
                if budget <= 0.0 {
                    return Move::Moved;
                }
            }
            Move::Stuck if moved => return Move::Moved,
            other => return other,
        }
    }
}

/// Marche d'une heure vers `target` : jusqu'à [`WALK_TILES_PER_TICK`] tuiles,
/// par segments échantillonnés — on s'arrête net devant l'eau (l'océan ne se
/// traverse pas à pied).
///
/// La franchissabilité est sondée dans le **baseline** (élévation ≤ 0 = eau,
/// exactement le critère du drapeau WATER à la génération) : matérialiser un
/// chunk entier pour chaque point de passage écraserait le LRU — un agent
/// en errance traverse des dizaines de chunks par heure.
pub(super) fn walk_line(world: &cairn_worldgen::WorldGen, pos: &mut Position, target: (i64, i64)) -> Move {
    let mut budget = WALK_TILES_PER_TICK;
    walk_budgeted(world, pos, target, &mut budget)
}

/// [`walk_line`] sur ce qui reste de marche dans l'heure (`budget`, en
/// tuiles, décompté) : c'est ce qui laisse un trajet enchaîner ses étapes.
pub(super) fn walk_budgeted(world: &cairn_worldgen::WorldGen, pos: &mut Position, target: (i64, i64), budget: &mut f64) -> Move {
    let mut moved = false;
    while *budget > 0.0 {
        let dx = target.0 as f64 + 0.5 - pos.x;
        let dy = target.1 as f64 + 0.5 - pos.y;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist <= ARRIVAL_TILES {
            return Move::Arrived;
        }
        let step = WALK_SAMPLE_TILES.min(dist).min(*budget);
        let next = (pos.x + dx / dist * step, pos.y + dy / dist * step);
        if world.elevation(next.0.floor() as i64, next.1.floor() as i64) <= 0.0 {
            return if moved { Move::Moved } else { Move::Stuck };
        }
        pos.x = next.0;
        pos.y = next.1;
        *budget -= step;
        moved = true;
    }
    Move::Moved
}
