//! Pas 4 bis : le champ de gibier et l'immigration des meutes (J0, découpe de `Sim::step`).

use super::*;

impl Sim {
    pub(super) fn pas_champ(&mut self, time: SimTime, photo: &Photo) {
        let humans = &photo.humans;
        let seed = self.world.seed();
        if time.tick.is_multiple_of(TICKS_PER_DAY) && self.allow_fauna_immigration {
            let human_positions: Vec<(f64, f64)> = humans.iter().map(|h| h.pos).collect();
            if !human_positions.is_empty() {
                self.field_pass(&human_positions, seed, time);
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
}
