//! Pas 4 bis : le champ de gibier et l'immigration des meutes (J0, découpe de `Sim::step`).

use cairn_core::Portable;

use super::*;

impl Sim {
    /// Pose le domaine fini de la scène (AGR-1b, CADRAGE §31) : le carré de
    /// `field::DOMAIN_SIDE_ZONES` mailles centré sur la maille de `center`
    /// (tuiles), toutes nées au jour 0 ; au-delà, la mer (AGR-1c).
    pub fn set_domain(&mut self, center: (i64, i64)) {
        self.set_domain_sized(center, crate::field::DOMAIN_SIDE_ZONES);
    }

    /// Comme [`set_domain`](Self::set_domain), avec un côté de `side` mailles
    /// (tests).
    pub fn set_domain_sized(&mut self, center: (i64, i64), side: i64) {
        let zone = fauna::range_zone((center.0 as f64, center.1 as f64));
        let domain = crate::field::Domain::around(zone, side);
        // Hors du domaine, la mer (AGR-1c) : posée avant que le champ lise le sol.
        // Un pâturage ou une maille lus avant garderaient la terre en mer.
        assert!(
            self.rangeland.is_untouched() && self.fauna_field.is_empty(),
            "le domaine se pose avant toute lecture du pâturage ou du champ"
        );
        let t = fauna::RANGE_ZONE_TILES as i64;
        self.world.set_land(cairn_worldgen::Land {
            x0: domain.min.0 * t,
            y0: domain.min.1 * t,
            x1: (domain.min.0 + domain.side) * t,
            y1: (domain.min.1 + domain.side) * t,
        });
        let seed = self.world.seed();
        self.fauna_field.set_domain(self.world.worldgen(), &self.climate, &mut self.rangeland, seed, domain);
    }

    /// Le domaine du globe entier (J2-d) : les mailles des six faces ; la
    /// bande vide de l'atlas est déjà la mer du générateur (aucune terre à
    /// poser). Le générateur doit être un globe.
    pub fn set_domain_globe(&mut self) {
        let g = self.world.worldgen().globe_geometry().expect("le domaine du globe veut un générateur du globe");
        assert!(
            self.rangeland.is_untouched() && self.fauna_field.is_empty(),
            "le domaine se pose avant toute lecture du pâturage ou du champ"
        );
        let seed = self.world.seed();
        let domain = crate::field::Domain::globe(&g);
        self.fauna_field.set_domain(self.world.worldgen(), &self.climate, &mut self.rangeland, seed, domain);
    }

    /// Le banc de la voie B (LOU, CADRAGE §51) : chaque troupeau sauvage est
    /// versé dans le compte de sa maille au soir de la veille, avec le
    /// fourrage de la maille ; un troupeau est un groupe. Ensuite, les comptes
    /// vivent chaque jour (`fauna_counts_replay`) et les meutes y chassent
    /// (`pack_counts`). À appeler au premier tick d'un jour, scène posée.
    pub fn fauna_to_counts(&mut self) {
        let through = (self.time.tick / TICKS_PER_DAY).saturating_sub(1);
        let mut by_zone: BTreeMap<(i64, i64), Vec<(hecs::Entity, Herd)>> = BTreeMap::new();
        for (e, (h, p)) in self.fauna.query::<(&Herd, &Position)>().iter() {
            if h.anchor.is_none() && h.tameness <= 0.0 {
                by_zone.entry(fauna::range_zone((p.x, p.y))).or_default().push((e, *h));
            }
        }
        for (z, list) in by_zone {
            let herds: Vec<Herd> = list.iter().map(|(_, h)| *h).collect();
            for (e, _) in list {
                let _ = self.fauna.despawn(e);
            }
            let stock = self.rangeland.take_stock(self.world.worldgen(), &self.climate, z, through);
            self.fauna_field.sleep(z, &herds, stock, through);
        }
        self.fauna_counts_replay = true;
        self.pack_counts = true;
        self.count_spread = true;
    }

    /// La passe du champ, au premier tick du jour, **avant** que les troupeaux
    /// vivent ce tick (`pas_troupeaux`) : une maille qui s'endort ou reçoit un
    /// égaré est datée du soir de la veille, jusqu'où ses troupeaux ont vécu,
    /// et une maille réveillée rend des troupeaux qui vivent le tick entier
    /// (pré-mortem de la run au bord, AGR, point 4 : passée après, la passe
    /// sautait 23 ticks sur 24 à chaque sommeil et à chaque dépôt).
    pub(super) fn pas_relais(&mut self, time: SimTime, photo: &Photo) {
        if time.tick.is_multiple_of(TICKS_PER_DAY) && (self.allow_fauna_immigration || self.field_wake) {
            let human_positions: Vec<(f64, f64)> = photo.humans.iter().map(|h| h.pos).collect();
            if !human_positions.is_empty() {
                self.field_pass(&human_positions, self.world.seed(), time);
            }
        }
    }

    pub(super) fn pas_champ(&mut self, time: SimTime) {
        let seed = self.world.seed();
        // Le banc de la voie B (la boîte en comptes, §51) : sans humains, les
        // comptes vivent jusqu'à la veille, chaque jour.
        if time.tick.is_multiple_of(TICKS_PER_DAY) && self.fauna_counts_replay {
            let today = time.tick / TICKS_PER_DAY;
            self.fauna_field.replay_all(self.world.worldgen(), &self.climate, &mut self.rangeland, seed, today.saturating_sub(1));
            if self.count_spread {
                self.fauna_field.spread_day(seed, today.saturating_sub(1));
            }
        }
        if time.tick.is_multiple_of(TICKS_PER_DAY) && self.allow_fauna_immigration {
            // Le domaine fini (AGR-1b) : chaque maille dormante vit jusqu'à la
            // veille, qu'un humain approche ou non (le réveil l'y aurait menée).
            let today = time.tick / TICKS_PER_DAY;
            self.fauna_field.replay_domain(
                self.world.worldgen(),
                &self.climate,
                &mut self.rangeland,
                seed,
                today.saturating_sub(1),
            );
            if self.count_spread {
                self.fauna_field.spread_day(seed, today.saturating_sub(1));
            }
            let herd_positions: Vec<(f64, f64)> = self
                .fauna
                .query::<(&Herd, &Position)>()
                .iter()
                .map(|(_, (_, pos))| (pos.x, pos.y))
                .collect();
            // Symétrique : sans réensemencement des meutes, une extinction de
            // prédateurs (boom-bust de Lotka-Volterra) est définitive et le
            // gibier explose sans frein (mesuré sur un run long — voir
            // `fauna`). Les prédateurs suivent leur proie : ancrés sur un
            // troupeau, pas sur un humain.
            let pack_positions: Vec<(f64, f64)> = self
                .fauna
                .query::<(&Pack, &Position)>()
                .iter()
                .map(|(_, (_, pos))| (pos.x, pos.y))
                .collect();
            // Le tirage puis sa validation (`daily_predator_immigration`), en
            // deux temps pour compter les refus (observation, AGR).
            if let Some((x, y)) = fauna::daily_predator_draw(&herd_positions, seed, time) {
                self.fauna_flows.pack_draws += 1.0;
                let (tx, ty) = (x.floor() as i64, y.floor() as i64);
                let tile = self.world.tile(tx, ty);
                if fauna::is_valid_pack_site((x, y), &tile, &pack_positions) {
                    self.spawn_pack(x, y, fauna::PACK_START);
                    self.fauna_flows.predators_immigrated += f64::from(fauna::PACK_START);
                } else if self.world.worldgen().land().is_some_and(|l| !l.contains(tx, ty)) {
                    self.fauna_flows.pack_refused_sea += 1.0;
                } else if !tile.is_walkable() {
                    self.fauna_flows.pack_refused_ground += 1.0;
                } else {
                    self.fauna_flows.pack_refused_pack += 1.0;
                }
            }
        }
    }

    /// La passe quotidienne du champ de gibier (CHA-5, `crate::field`) :
    /// 1. les mailles vivantes dont le centre est au-delà de
    ///    `field::sleep_radius` de tout humain s'endorment, avec leurs troupeaux
    ///    sauvages et leur fourrage ;
    /// 2. un troupeau sauvage égaré dans une maille non vivante la réveille si
    ///    elle est en deçà de ce rayon, sinon il y est déposé ;
    /// 3. les mailles dont le centre est à moins de `field::wake_radius` d'un
    ///    humain se réveillent : leurs comptes redeviennent des troupeaux.
    /// Le cheptel ancré à un foyer n'est jamais endormi.
    fn field_pass(&mut self, humans: &[(f64, f64)], seed: WorldSeed, time: SimTime) {
        use crate::field::{sleep_radius, wake_radius, zone_center, zones_near};
        let today = time.tick / TICKS_PER_DAY;
        let sleep_r2 = sleep_radius(self.fauna_reach).powi_p(2);
        let mut wake = zones_near(humans, wake_radius(self.fauna_reach));
        let sleeping: BTreeSet<(i64, i64)> = self
            .fauna_field
            .live_zones()
            .filter(|&&z| fauna::nearest_human_d2(zone_center(z), humans) > sleep_r2)
            .copied()
            .collect();
        // Les troupeaux sauvages hors des mailles qui restent vivantes, par maille.
        let mut leaving: BTreeMap<(i64, i64), Vec<(hecs::Entity, Herd)>> = BTreeMap::new();
        for (e, (h, p)) in self.fauna.query::<(&Herd, &Position)>().iter() {
            if h.anchor.is_some() {
                continue;
            }
            let z = fauna::range_zone((p.x, p.y));
            if sleeping.contains(&z) || !self.fauna_field.is_live(z) {
                leaving.entry(z).or_default().push((e, *h));
            }
        }
        for &z in &sleeping {
            let herds: Vec<Herd> = leaving.remove(&z).unwrap_or_default().into_iter().map(|(e, h)| {
                let _ = self.fauna.despawn(e);
                h
            }).collect();
            self.fauna_flows.slept += herds.iter().map(|h| f64::from(h.population)).sum::<f64>();
            let stock = self.rangeland.take_stock(self.world.worldgen(), &self.climate, z, today.saturating_sub(1));
            self.fauna_field.sleep(z, &herds, stock, today.saturating_sub(1));
        }
        for (z, herds) in leaving {
            if fauna::nearest_human_d2(zone_center(z), humans) <= sleep_r2 {
                // L'égaré réveille sa maille : il y reste, elle le rejoint.
                wake.insert(z);
                continue;
            }
            for (e, h) in herds {
                let _ = self.fauna.despawn(e);
                self.fauna_flows.slept += f64::from(h.population);
                self.fauna_field.deposit(self.world.worldgen(), &self.climate, &mut self.rangeland, seed, z, &h, today);
            }
        }
        for z in wake {
            if self.fauna_field.is_live(z) {
                continue;
            }
            #[cfg(feature = "profile")]
            let (t0, chunks0) = (std::time::Instant::now(), self.world.generated);
            let d = self.fauna_field.wake(self.world.worldgen(), &self.climate, &mut self.rangeland, seed, z, today);
            self.rangeland.put_stock(z, d.stock, d.day);
            #[cfg(feature = "profile")]
            let t1 = std::time::Instant::now();
            let mut rng = Pcg32::new(seed.derive(salt::FIELD) ^ splitmix64(today), splitmix64(z.0 as u64) ^ z.1 as u64);
            for agg in &d.herds {
                self.fauna_flows.woke += f64::from(agg.population);
                for g in crate::field::split(agg) {
                    // Une place sur la terre ferme de la maille (au centre si elle n'en a pas).
                    let world = &mut self.world;
                    let at = crate::field::land_spot(z, &mut rng, |x, y| world.peek_tile(x, y).is_walkable())
                        .unwrap_or_else(|| zone_center(z));
                    self.spawn_herd_from(at.0, at.1, g);
                }
            }
            // J2-d : le réveil d'une maille, le compte rejoué jusqu'à la veille
            // puis les troupeaux posés (chunks lus compris).
            #[cfg(feature = "profile")]
            {
                self.prof.add("j2d reveil compte", t1 - t0);
                self.prof.add("j2d reveil pose", t1.elapsed());
                let n = self.world.generated - chunks0;
                self.prof.count("j2d reveil chunks", n);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pré-mortem de la run au bord (AGR, point 4) : la passe du champ tourne
    /// au premier tick du jour T ; une maille qui s'endort, ou qui reçoit un
    /// égaré, doit être datée du soir de **T − 1** : ses troupeaux n'ont vécu
    /// que jusque-là, et le rejeu du lendemain leur fait vivre le jour T. Datée
    /// du soir de T, elle saute un jour de démographie et de broutage à chaque
    /// sommeil et à chaque dépôt.
    #[test]
    fn une_maille_endormie_ou_un_egare_depose_ne_saute_pas_de_jour() {
        let (mut sim, home, _) = crate::scenario::reference_in(42, false, 135, 10);
        for _ in 0..TICKS_PER_DAY * 2 + TICKS_PER_DAY / 2 {
            sim.step();
        }
        while !(sim.time.tick + 1).is_multiple_of(TICKS_PER_DAY) {
            sim.step();
        }
        // Dernier tick du jour : les mailles vivantes qui portent du gibier
        // sauvage, et une maille du domaine qui dort, où l'on pose un égaré.
        let sleeping: BTreeSet<(i64, i64)> = sim
            .fauna
            .query::<(&Herd, &Position)>()
            .iter()
            .filter(|(_, (h, _))| h.anchor.is_none())
            .map(|(_, (_, p))| fauna::range_zone((p.x, p.y)))
            .filter(|&z| sim.fauna_field.is_live(z))
            .collect();
        assert!(!sleeping.is_empty(), "aucune maille vivante avec du gibier : le test ne verrait rien");
        let domain = sim.fauna_field.domain().expect("domaine");
        // Une maille qui dort : dans le domaine s'il en reste, sinon juste
        // au-delà (même chemin de dépôt ; 20 km de domaine sont vite tous
        // réveillés par les allées et venues).
        let stray = domain
            .zones()
            .chain((0..domain.side).map(|k| (domain.min.0 - 2, domain.min.1 + k)))
            .find(|&z| !sim.fauna_field.is_live(z))
            .expect("une maille dormante");
        let at = crate::field::zone_center(stray);
        sim.spawn_herd(at.0, at.1, 20.0);
        // Les humains partent au loin, hors du domaine : à minuit, leurs
        // mailles s'endorment et l'égaré est déposé.
        let far = (home.0 as f64 + 100_000.0, home.1 as f64);
        for (_, p) in sim.agents.query_mut::<&mut Position>() {
            (p.x, p.y) = far;
        }
        sim.step();
        let today = sim.time.tick / TICKS_PER_DAY;
        sim.step();
        for z in sleeping.iter().chain([&stray]) {
            let d = sim.fauna_field.dormant(*z).expect("maille endormie");
            assert_eq!(d.day, today - 1, "maille {z:?} datée du jour {}, jour T = {today}", d.day);
        }
    }
}
