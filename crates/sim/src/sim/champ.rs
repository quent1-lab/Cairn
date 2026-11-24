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

    pub(super) fn pas_champ(&mut self, time: SimTime, photo: &Photo) {
        let humans = &photo.humans;
        let seed = self.world.seed();
        if time.tick.is_multiple_of(TICKS_PER_DAY) && self.allow_fauna_immigration {
            let human_positions: Vec<(f64, f64)> = humans.iter().map(|h| h.pos).collect();
            if !human_positions.is_empty() {
                self.field_pass(&human_positions, seed, time);
            }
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
            if let Some((x, y)) = fauna::daily_predator_immigration(
                &herd_positions,
                &pack_positions,
                &mut self.world,
                seed,
                time,
            ) {
                self.spawn_pack(x, y, fauna::PACK_START);
                self.fauna_flows.predators_immigrated += f64::from(fauna::PACK_START);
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
            let stock = self.rangeland.take_stock(self.world.worldgen(), &self.climate, z, today);
            self.fauna_field.sleep(z, &herds, stock, today);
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
            let d = self.fauna_field.wake(self.world.worldgen(), &self.climate, &mut self.rangeland, seed, z, today);
            self.rangeland.put_stock(z, d.stock, d.day);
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
        }
    }
}
