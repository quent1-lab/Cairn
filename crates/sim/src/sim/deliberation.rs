//! Pas 1 : la délibération (J0, découpe de `Sim::step`).

use super::*;

impl Sim {
    pub(super) fn pas_deliberation(&mut self, time: SimTime, photo: &Photo) {
        let Photo { herds, packs, humans, clan_views, agriculture, shrines } = photo;
        // ticks (tick + i) % période == 0, ou dès qu'il n'a plus de tâche.
        // Les nourrissons ne délibèrent pas : ils sont portés.
        for (_, (id, pos, phys, traits, demo, kin, membership, carrying, knowledge, faith, behavior, mem, wound, yields)) in self
            .agents
            .query_mut::<(
                &AgentId,
                &Position,
                &Physiology,
                &Traits,
                &Demographics,
                &Kinship,
                &ClanMembership,
                &Carrying,
                &Knowledge,
                &crate::faith::Faith,
                &mut Behavior,
                &mut Memory,
                &Wound,
                &crate::yields::Yields,
            )>()
        {
            if demo.is_infant(time.tick) {
                continue;
            }
            // Une marche qui a buté apprend : la cible est mise de côté (seules
            // les sources sont concernées pour l'instant, voir `brain`).
            if let Some(stuck) = behavior.stuck_on.take()
                && mem.springs.contains(&stuck)
            {
                mem.block(stuck, time.tick + crate::memory::BLOCKED_SPRING_TICKS);
            }
            // Un dormeur ne délibère pas (SOM-0) : son sommeil finit à la récupération
            // ou sur une urgence qui réveille (`TaskKind::Sleep`), qui rendent la main.
            let asleep = behavior.task.is_some_and(|t| t.kind == TaskKind::Sleep);
            let due = behavior.task.is_none()
                || (!asleep && (time.tick.wrapping_add(id.0)) % DELIBERATION_PERIOD == 0);
            if due {
                // Un envoyé en expédition file vers son étape (aller/retour),
                // hors délibération normale — c'est ce qui le fait résister au
                // rappel du clan. Sauf si un besoin vital presse : alors il
                // délibère comme les autres pour survivre, puis reprend la route
                // au prochain passage.
                let expedition_wp = self.expeditions.get(&id.0).and_then(|exp| {
                    let distress = phys.thirst > 0.7
                        || phys.hunger > 0.7
                        || phys.cold > 0.5
                        || phys.drowsiness() > 0.8;
                    (!distress).then(|| commerce::waypoint(exp))
                });
                if let Some(target) = expedition_wp {
                    behavior.task = Some(crate::agent::Task { kind: TaskKind::Expedition, target });
                } else {
                    let current = behavior.task.map(|t| t.kind);
                    let ctx = AgentCtx {
                        id: *id,
                        pos,
                        phys,
                        traits,
                        demo,
                        kin,
                        clan: membership.0,
                        carrying: carrying.0,
                        knows_agriculture: agriculture.is_some_and(|a| knowledge.has(a)),
                        fervor: faith.fervor,
                        wound: wound.0,
                        light: self.climate.light(pos.tile().0, pos.tile().1, time),
                        cover_sight: crate::fauna::sight_tiles(self.world.tile(pos.tile().0, pos.tile().1).biome),
                        daylight_left_h: self.climate.daylight_left_hours(pos.tile().0, pos.tile().1, time),
                        returns: yields.weights(),
                    };
                    behavior.task = brain::decide(
                        &mut crate::vue::Terrain::new(&mut self.world),
                        time,
                        ctx,
                        mem,
                        current,
                        &herds,
                        &packs,
                        &humans,
                        &clan_views,
                        &self.clan_relations,
                        &shrines,
                    );
                }
            }
        }
    }
}
