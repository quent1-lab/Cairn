//! Pas 5 : l'écologie quotidienne (J0, découpe de `Sim::step`).

use super::*;

impl Sim {
    pub(super) fn pas_ecologie(&mut self, time: SimTime) {
        if time.tick.is_multiple_of(TICKS_PER_DAY) {
            let eco_humans: Vec<(f64, f64)> =
                self.agents.query::<&Position>().iter().map(|(_, p)| (p.x, p.y)).collect();
            ecology::daily_regrowth(
                &mut self.world,
                &self.climate,
                time,
                &self.weather,
                &eco_humans,
                self.fauna_lod_period,
            );
        }
    }
}
