//! Pas 3 ter : les rencontres toutes les 4 h (J0, découpe de `Sim::step`).

use super::*;

impl Sim {
    pub(super) fn pas_rencontres(&mut self, time: SimTime) {
        if time.tick.is_multiple_of(4) {
            memory::exchange_knowledge(self);
            social::encounter(self);
            // Diffusion culturelle (Phase 5) : une tech passe d'un agent à un
            // voisin à portée, quel que soit son clan — même passe de
            // rencontre que les liens sociaux et l'échange de sources.
            tech::diffuse(self);
            // Et la croyance se transmet dans la même passe de rencontre que les
            // savoirs — pour la même raison : on convainc un voisin, parfois.
            crate::faith::preach(self);
        }
    }
}
