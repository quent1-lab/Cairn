//! Pas 2 : l'exécution des tâches (J0, découpe de `Sim::step`).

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
                &mut self.world,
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
                carrying.0 *= (-1.0 / (FRESH_KEEP_DAYS * TICKS_PER_DAY as f64)).exp() as f32;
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
                let keep = (-1.0 / (keep_days * cairn_core::TICKS_PER_DAY as f64)).exp();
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
