//! Pas 4a à 4d : meutes, prises, menaces, troupeaux (J0, découpe de `Sim::step`).

use cairn_core::Portable;

use super::*;

impl Sim {
    pub(super) fn pas_meutes(&mut self, time: SimTime, photo: &Photo) -> MeutesIssue {
        let herds = &photo.herds;
        let fauna_seed = self.fauna_seed();
        let (pred_kills, dead_packs, pack_fissions) =
            fauna::update_packs(
                &mut self.fauna,
                &self.world,
                &herds,
                &mut self.fauna_stats,
                &mut self.fauna_flows.hunt,
                &mut self.rangeland,
                &self.climate,
                time,
                fauna_seed,
                &mut self.pack_marks,
                self.pack_mark_days,
                &mut self.pack_contacts,
                self.pack_adult_death,
                self.pack_hunger_border,
                self.pack_response.as_mut(),
                self.pack_counts.then_some((&mut self.fauna_field, self.pack_count_flight)),
            );
        // Observation (LOU (c)) : la taille des groupes sauvages selon le
        // couvert, une fois par jour, sur le sol déjà lu par les troupeaux.
        if let Some(r) = self.pack_response.as_mut()
            && time.tick.is_multiple_of(TICKS_PER_DAY)
        {
            for h in herds.iter().filter(|h| h.tameness <= 0.0) {
                let ground = self.world.ground(h.pos.0.floor() as i64, h.pos.1.floor() as i64).biome;
                let cover = fauna::sight_tiles(ground).is_finite();
                let g = r.groups.entry(((h.species as usize).min(3) as u8, u8::from(cover))).or_default();
                g[0] += f64::from(h.population);
                g[1] += 1.0;
            }
        }
        (pred_kills, dead_packs, pack_fissions)
    }

    pub(super) fn pas_prises(&mut self, mut kills: Vec<Kill>, meutes: MeutesIssue) {
        let (pred_kills, dead_packs, pack_fissions) = meutes;
        self.fauna_flows.hunted += kills.iter().map(|k| f64::from(k.head)).sum::<f64>();
        self.fauna_flows.predation += pred_kills.iter().map(|k| f64::from(k.head)).sum::<f64>();
        let heads_before = self.fauna_census().0;
        kills.extend(pred_kills);
        fauna::apply_kills(&mut self.fauna, &kills);
        self.fauna_flows.taken += f64::from(heads_before - self.fauna_census().0);
        for entity in dead_packs {
            let _ = self.fauna.despawn(entity);
        }
        // Les meutes filles naissent après coup : `update_packs` emprunte
        // l'ECS, et `spawn_pack_species` y écrit (même patron que la fission
        // des troupeaux).
        // Les dispersants (CAP 3.3) partent avec les réserves de leur meute,
        // et voyagent jusqu'à une terre libre (CADRAGE §46.2).
        // Un départ n'est pas une rencontre (LOU, pré-mortem du 2026-12-06) :
        // nés sur la place de leur meute, les dispersants sont au contact de
        // celle-ci et de leurs frères partis avec eux ; ces paires comptent
        // comme déjà au contact (`pack_contacts`), et la lutte attend qu'elles
        // se séparent puis se retrouvent.
        let mut born: Vec<(u64, u64)> = Vec::new();
        for f in pack_fissions {
            let id = self.spawn_pack_species(f.pos.0, f.pos.1, f.population, f.species);
            for &(natal, sib) in &born {
                if natal == f.natal {
                    self.pack_contacts.insert((sib.min(id.0), sib.max(id.0)));
                }
            }
            self.pack_contacts.insert((f.natal.min(id.0), f.natal.max(id.0)));
            born.push((f.natal, id.0));
            for (_, (fid, p)) in self.fauna.query_mut::<(&FaunaId, &mut Pack)>() {
                if *fid == id {
                    p.condition = f.condition;
                    p.seeking = true;
                    p.heading = f.heading;
                    p.origin = Some(f.pos);
                    p.natal = Some(f.natal);
                }
            }
        }
        // La boîte d'un banc (LOU (c2b)) : des dispersants qui en sortent la
        // quittent pour de bon, au lieu de chercher un pays sur un habitat que
        // le banc invente.
        // Fermée (CADRAGE §47.3), son bord est une côte : le dispersant y est
        // ramené et repart vers l'intérieur, comme sur l'île d'où personne ne part.
        if let (Some((c, r)), true) = (self.fauna_box, self.fauna_box_closed) {
            for (_, (p, pos)) in self.fauna.query_mut::<(&mut Pack, &mut Position)>() {
                let (dx, dy) = cairn_core::geo::delta(c, pos.xy());
                let d = dx.hypot_p(dy);
                if p.seeking && d > r {
                    (pos.x, pos.y) = cairn_core::geo::offset(c, (dx / d * r, dy / d * r));
                    p.heading = (-dy).atan2_p(-dx) as f32;
                }
            }
        } else if let Some((c, r)) = self.fauna_box {
            let year = self.time.tick / TICKS_PER_DAY / cairn_core::DAYS_PER_YEAR;
            let gone: Vec<(hecs::Entity, u64, f32)> = self
                .fauna
                .query::<(&FaunaId, &Pack, &Position)>()
                .iter()
                .filter(|(_, (_, p, pos))| p.seeking && cairn_core::geo::distance(c, pos.xy()) > r)
                .map(|(e, (id, p, _))| (e, id.0, p.population))
                .collect();
            for (e, id, n) in gone {
                self.fauna_flows.predators_emigrated += f64::from(n);
                if let Some(r) = self.pack_response.as_mut() {
                    r.numerical.entry((id, year)).or_default().emigrated += f64::from(n);
                }
                let _ = self.fauna.despawn(e);
            }
        }
        // L'île (LOU, §53.3) : la côte renvoie le dispersant vers l'intérieur.
        if self.pack_coast_turn
            && let Some(d) = self.fauna_field.domain()
        {
            let t = fauna::RANGE_ZONE_TILES;
            let half = d.side as f64 * t / 2.0;
            let look = cairn_core::km_to_tiles(1.0);
            let wg = self.world.worldgen();
            for (_, (p, pos)) in self.fauna.query_mut::<(&mut Pack, &Position)>() {
                if !p.seeking {
                    continue;
                }
                // Le centre du carré de la meute : le domaine sur le plan, sa
                // face sur le globe (J2-d, géométrie plane dans l'atlas).
                let m = d.square_min(fauna::range_zone(pos.xy()));
                let c = (m.0 as f64 * t + half, m.1 as f64 * t + half);
                let h = f64::from(p.heading);
                let ahead = cairn_core::geo::tile_of(cairn_core::geo::offset(pos.xy(), (h.cos_p() * look, h.sin_p() * look)));
                if wg.elevation(ahead.0, ahead.1) <= 0.0 {
                    let (hx, hy) = cairn_core::geo::delta(pos.xy(), c);
                    p.heading = hy.atan2_p(hx) as f32;
                }
            }
        }
    }

    pub(super) fn pas_menaces(&mut self, photo: &Photo) -> Vec<(f64, f64)> {
        // Les meutes telles que sur la photo du début du tick, celle qu'elles
        // ont regardée pour chercher leur proie (LOU (c1)) : à portée égale, ni
        // le troupeau ni la meute n'a le premier regard. Avant, le troupeau
        // voyait la meute à sa place d'après son pas, qu'elle n'avait pas
        // encore regardée, et fuyait toujours le premier.
        let mut threats: Vec<(f64, f64)> = photo.packs.iter().map(|p| p.pos).collect();
        threats.extend(
            self.agents
                .query::<&Position>()
                .iter()
                .map(|(_, pos)| (pos.x, pos.y)),
        );
        threats
    }

    pub(super) fn pas_troupeaux(&mut self, time: SimTime, photo: &Photo, threats: &[(f64, f64)]) {
        let humans = &photo.humans;
        // Les chunks que les troupeaux font régénérer : le coût du store qu'ils
        // paient, à séparer de leur coût propre (chantier du coût d'un troupeau).
        #[cfg(feature = "profile")]
        let generated_before = self.world.generated;
        let seed = self.fauna_seed();
        // Le bord de la faune (D′) suit les humains : il n'existe que dans un
        // monde ouvert et habité.
        let fence_humans: Vec<(f64, f64)> = if self.allow_fauna_immigration {
            humans.iter().map(|h| h.pos).collect()
        } else {
            Vec::new()
        };
        let fence = (!fence_humans.is_empty()).then_some((fence_humans.as_slice(), self.fauna_reach));
        #[cfg(feature = "profile")]
        let t_sub = std::time::Instant::now();
        let heads_before = self.fauna_census().0;
        #[cfg(feature = "profile")]
        self.prof.add("4d.1 recensement", t_sub.elapsed());
        // Les positions humaines seules (pas les meutes) : c'est la présence
        // d'un observateur qui décide de la finesse, pas celle d'un prédateur.
        #[cfg(feature = "profile")]
        let t_sub_maj = std::time::Instant::now();
        let (dead_herds, fissions, life) = fauna::update_herds(
            &mut self.fauna,
            &mut self.world,
            &self.climate,
            time,
            seed,
            &threats,
            &mut self.fauna_stats,
            &mut self.rangeland,
            fence,
        );
        #[cfg(feature = "profile")]
        self.prof.add("4d.2 maj", t_sub_maj.elapsed());
        #[cfg(feature = "profile")]
        self.prof.count("4d regen", self.world.generated - generated_before);
        // Le bilan (CHA-5) : ce que la démographie a ajouté, fissions remises
        // (la mère a cédé la moitié, la fille naît plus bas) ; les restes des
        // troupeaux condamnés sortent avec eux.
        #[cfg(feature = "profile")]
        let t_sub = std::time::Instant::now();
        let born = self.fauna_census().0 + fissions.iter().map(|f| f.2.population).sum::<f32>() - heads_before;
        self.fauna_flows.growth += f64::from(born);
        self.fauna_flows.life.add(&life);
        for &entity in &dead_herds {
            if let Ok(h) = self.fauna.get::<&Herd>(entity) {
                self.fauna_flows.dissolved += f64::from(h.population);
            }
        }
        for entity in dead_herds {
            let _ = self.fauna.despawn(entity);
        }
        for (x, y, daughter) in fissions {
            self.spawn_herd_from(x, y, daughter);
        }
        // La boîte des bancs (CAP 3.3) : rien de sauvage n'en sort.
        if let Some((c, r)) = self.fauna_box {
            let clamp = |p: &mut Position| {
                let (dx, dy) = cairn_core::geo::delta(c, p.xy());
                let d = dx.hypot_p(dy);
                if d > r {
                    (p.x, p.y) = cairn_core::geo::offset(c, (dx / d * r, dy / d * r));
                }
            };
            for (_, (h, p)) in self.fauna.query_mut::<(&Herd, &mut Position)>() {
                if h.anchor.is_none() {
                    clamp(p);
                }
            }
            for (_, (_, p)) in self.fauna.query_mut::<(&Pack, &mut Position)>() {
                clamp(p);
            }
        }
        #[cfg(feature = "profile")]
        self.prof.add("4d.3 bilan, boite", t_sub.elapsed());
        #[cfg(feature = "profile")]
        let t_sub = std::time::Instant::now();
        // Les troupeaux laissent leur piste (CHA-2).
        fauna::lay_trails(&self.fauna, &mut self.herd_trails, time.tick);
        #[cfg(feature = "profile")]
        self.prof.add("4d.4 pistes", t_sub.elapsed());
        #[cfg(feature = "profile")]
        let t_sub = std::time::Instant::now();
        // La fusion, pendant de la scission (chantier de dérive, E ; GRP-1b) :
        // chaque heure, deux groupes sauvages de même espèce qui se voient se
        // rejoignent — voir `fauna::merge_plan`.
        {
            let views: Vec<(hecs::Entity, fauna::MergeView)> = self
                .fauna
                .query::<(&FaunaId, &Herd, &Position)>()
                .iter()
                .map(|(e, (id, h, p))| {
                    let wild = h.anchor.is_none() && h.tameness <= 0.0;
                    (e, (id.0, (p.x, p.y), h.population, h.species, wild))
                })
                .collect();
            let plan_input: Vec<fauna::MergeView> = views.iter().map(|(_, v)| *v).collect();
            for (absorber, absorbed) in fauna::merge_plan(&plan_input) {
                let gained = views[absorbed].1.2;
                let other = self.fauna.get::<&Herd>(views[absorbed].0).map(|h| *h).ok();
                if let (Ok(mut h), Some(o)) = (self.fauna.get::<&mut Herd>(views[absorber].0), other) {
                    // Les réserves se mêlent à proportion des têtes (CAP 3.1a,
                    // REP-2) ; classes et naissances à venir s'additionnent.
                    // L'effectif absorbé est celui de l'instantané du plan.
                    h.absorb(&Herd { population: gained, ..o });
                }
                let _ = self.fauna.despawn(views[absorbed].0);
            }
        }
        #[cfg(feature = "profile")]
        self.prof.add("4d.5 fusion", t_sub.elapsed());
        // Recensement de densité (M1-faune) : une fois par jour, après prises,
        // naissances et fissions — l'état que la veille comparera demain.
        #[cfg(feature = "fauna-stats")]
        if time.tick.is_multiple_of(TICKS_PER_DAY) {
            let census: Vec<fauna::CensusHerd> = self
                .fauna
                .query::<(&fauna::FaunaId, &Herd, &Position)>()
                .iter()
                .map(|(_, (id, h, pos))| {
                    let fleeing = h.state == fauna::HerdState::Fleeing;
                    (id.0, (pos.x, pos.y), h.population, h.satiation, fleeing)
                })
                .collect();
            self.fauna_stats.crowd_census(&census);
        }
    }
}
