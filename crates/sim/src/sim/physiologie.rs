//! Pas 3 : physiologie et morts (J0, découpe de `Sim::step`).

use super::*;

impl Sim {
    pub(super) fn pas_physiologie(&mut self, time: SimTime) {
        // retirer une entité pendant qu'on itère dessus), on retire après.
        // Instantané des huttes : un membre à portée d'une hutte de son clan
        // gagne une chaleur passive (voir `structures`), sans s'arrêter pour
        // s'abriter — c'est ce qui rend un foyer fixe survivable au froid.
        let huts: Vec<(f64, f64, ClanId)> = self
            .structures
            .iter()
            .filter(|s| s.kind == StructureKind::Hut)
            .map(|s| (s.pos.0, s.pos.1, s.clan))
            .collect();
        let disease_seed = self.world.seed().derive(crate::salt::DISEASE) ^ splitmix64(time.tick);
        // Les nourrissons portés : leur masse alourdit la marche de qui les
        // porte (la mère, ou celle qui l'a recueilli).
        let mut carried_kg: BTreeMap<u64, f32> = BTreeMap::new();
        for (_, (id, demo, kin)) in self.agents.query::<(&AgentId, &Demographics, &Kinship)>().iter() {
            if demo.is_infant(time.tick)
                && let Some(carer) = self.fosters.get(&id.0).copied().or(kin.mother)
            {
                *carried_kg.entry(carer.0).or_insert(0.0) +=
                    energy::body_mass_kg(demo.age_years(time.tick), demo.sex);
            }
        }
        // Ombres thermiques (observation seule) : le foyer du clan de qui connaît le feu (FRD-feu-1).
        let hearths: BTreeMap<u64, (u64, (f64, f64))> = if self.heat_shadows.is_empty() {
            BTreeMap::new()
        } else {
            let homes: BTreeMap<ClanId, (f64, f64)> = self.clans.iter().map(|c| (c.id, c.home)).collect();
            let fire = self.tech_tree.id_of("fire_mastery");
            self.agents
                .query::<(&AgentId, &ClanMembership, &Knowledge)>()
                .iter()
                .filter_map(|(_, (id, m, k))| {
                    let clan = m.0?;
                    let home = *homes.get(&clan)?;
                    (fire.is_some_and(|f| k.has(f))).then_some((id.0, (clan.0, home)))
                })
                .collect()
        };
        let mut dead = Vec::new();
        let mut sheltered = 0u64;
        for (entity, (id, pos, phys, traits, demo, behavior, membership, exposures, wound, illness, carrying)) in
            self.agents.query_mut::<(
                &AgentId,
                &Position,
                &mut Physiology,
                &Traits,
                &Demographics,
                &Behavior,
                &ClanMembership,
                &mut Exposures,
                &mut Wound,
                &mut Illness,
                &Carrying,
            )>()
        {
            let (x, y) = pos.tile();
            let tile = self.world.tile(x, y);
            // L'agent voit ce qui l'entoure : on enregistre le gisement et la
            // matière de la tuile qu'on vient de lire pour la physiologie —
            // aucune lecture de tuile supplémentaire (voir `exposure`).
            exposures.note_tile(&tile);
            let mut felt = self.climate.instant(&tile, x, y, time);
            if matches!(
                tile.biome,
                cairn_worldgen::Biome::TemperateForest
                    | cairn_worldgen::Biome::TropicalForest
                    | cairn_worldgen::Biome::Taiga
            ) {
                felt += FOREST_BONUS_C;
            }
            if behavior.activity == Activity::Sheltering {
                felt += SHELTER_BONUS_C;
                sheltered += 1;
            }
            felt += structures::hut_warmth((pos.x, pos.y), membership.0, &huts);
            // La dépense de l'heure : le corps, ce qu'il fait, ce qu'il porte,
            // le froid, la fièvre, la grossesse (voir `energy`).
            let age = demo.age_years(time.tick);
            let body = energy::Body::of(age, demo.sex);
            phys.scale = body.scale();
            phys.reserve_target = body.reserve_target(age, demo.sex);
            let load_kg = carried_kg.get(&id.0).copied().unwrap_or(0.0) + carrying.0 * energy::KG_PER_MEAT_POINT;
            let fever = illness.active.iter().flatten().map(|i| i.severity).fold(0.0f32, f32::max);
            let mut kcal = body.hourly_kcal(behavior.activity, felt, load_kg, fever);
            if let Some(pregnancy) = demo.pregnancy {
                let days_left = pregnancy.due_tick.saturating_sub(time.tick) as f64 / TICKS_PER_DAY as f64;
                kcal += energy::pregnancy_kcal_day(demography::GESTATION_DAYS as f64 - days_left) / 24.0;
            }
            phys.drift(felt, behavior.activity, traits.endurance, kcal);
            // SOM-2 : l'horloge avance sous la lumière reçue — celle du ciel, atténuée
            // sous les arbres ou sous un toit — ; l'activité dit si l'on dort.
            phys.circadian = age >= 12.0;
            let shaded = matches!(
                tile.biome,
                cairn_worldgen::Biome::TemperateForest | cairn_worldgen::Biome::TropicalForest | cairn_worldgen::Biome::Taiga
            ) || behavior.activity == Activity::Sheltering
                || structures::hut_warmth((pos.x, pos.y), membership.0, &huts) > 0.0;
            let sky = crate::circadian::outdoor_lux(self.climate.sun_elevation_deg(x, y, time));
            phys.clock.hour_forced(if shaded { sky * self.shade_light } else { sky }, behavior.activity == Activity::Sleeping);
            if !self.heat_shadows.is_empty() {
                let elevation = self.climate.sun_elevation_deg(x, y, time);
                let roofed = behavior.activity == Activity::Sheltering
                    || structures::hut_warmth((pos.x, pos.y), membership.0, &huts) > 0.0;
                let lived = crate::heat_shadow::Lived {
                    air_c: self.climate.instant(&tile, x, y, time),
                    wind_ms: 0.1,
                    rain: crate::weather::shift_at((pos.x, pos.y), &self.weather) > 0.0,
                    sun_elevation_deg: elevation,
                    roofed,
                    activity: behavior.activity,
                    mass_kg: f64::from(body.mass_kg),
                    bmr_day: f64::from(body.bmr_day),
                    adult: demo.is_adult(time.tick),
                    hearth: hearths.get(&id.0).map(|&(clan, home)| (clan, pos.distance_tiles((home.0.floor() as i64, home.1.floor() as i64)))),
                };
                let climate = &self.climate;
                let future = |k: u64| {
                    let t = SimTime { tick: time.tick + k };
                    (climate.instant(&tile, x, y, t), climate.sun_elevation_deg(x, y, t))
                };
                for shadow in self.heat_shadows.iter_mut() {
                    shadow.hour(id.0, time.tick, lived, &future);
                }
            }
            // La plaie se referme lentement, quoi qu'il arrive (§3.1) — elle
            // handicape le temps de guérir, et peut s'infecter (plus bas).
            wound.0 = (wound.0 - WOUND_HEAL_PER_TICK).max(0.0);
            // La maladie : boire à une eau souillée, avoir froid, être blessé peuvent
            // infecter ; toute
            // infection en cours ronge la santé selon la lutte de l'heure.
            if behavior.activity == Activity::Drinking {
                let risk = self.water_soil.drink((pos.x, pos.y), time.tick);
                let mut rng = Pcg32::new(disease_seed, id.0);
                if rng.next_f64() < risk {
                    illness.infect(disease::Route::Gut, time.tick, &mut rng);
                }
            }
            {
                let mut rng = Pcg32::new(disease_seed ^ disease::Route::Lung as u64, id.0);
                if rng.next_f64() < disease::lung_onset_risk(phys.cold) {
                    illness.infect(disease::Route::Lung, time.tick, &mut rng);
                }
            }
            if wound.0 > 0.0 {
                let mut rng = Pcg32::new(disease_seed ^ disease::Route::Wound as u64, id.0);
                if rng.next_f64() < disease::wound_infection_risk(wound.0) {
                    illness.infect(disease::Route::Wound, time.tick, &mut rng);
                }
            }
            let defense = disease::defense(age, illness.milk, phys.hunger, phys.cold);
            illness.nursed = illness.milk;
            illness.milk = false;
            let sick = illness.course(defense, time.tick);
            if sick > 0.0 {
                // La cause retenue reste la plus mordante de l'heure.
                if sick > phys.need_bite() {
                    phys.last_damage = Some(DeathCause::Disease);
                }
                phys.health = (phys.health - sick).max(0.0);
                phys.wear_disease(sick);
            }
            if phys.is_dead() {
                let cause = phys.cause_of_death();
                // Le sexe part avec le corps : on le note ici, sans quoi la
                // Chronique ne saurait plus nommer le défunt (voir `chronicle`).
                dead.push((entity, *id, cause, (x, y), demo.sex));
            }
        }
        self.shelter_ticks += sheltered;
        for (entity, agent, cause, pos, sex) in dead {
            // Le despawn est hors itération : l'emprunt de la requête est
            // rendu, l'ordre de retrait suit l'ordre de collecte.
            let _ = self.agents.despawn(entity);
            self.routes.remove(&agent.0); // pas de trajet fantôme d'un mort
            self.expeditions.remove(&agent.0); // une expédition meurt avec son envoyé
            // Une mort ordinaire est une statistique ; la mort de celui qui
            // menait un clan est une succession — et donc un fait de Chronique.
            if let Some(clan) = self.clans.iter().find(|c| c.chief == agent).map(|c| c.id) {
                self.record(pos, EventKind::ChiefFallen { clan, agent, sex, cause });
            }
            self.deaths.push(DeathRecord { tick: time.tick, agent, cause, pos });
        }

        for shadow in self.heat_shadows.iter_mut() {
            shadow.end_hour(time.tick);
        }
    }
}
