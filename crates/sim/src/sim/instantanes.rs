//! Pas 0 : les instantanés du début de tick (J0, découpe de `Sim::step`).

use super::*;

impl Sim {
    pub(super) fn pas_instantanes(&mut self) -> Photo {
        // *au début* du tick. Tout le monde délibère sur la même photo.
        // Le territoire de chaque clan (voir `social::detect_clans`) est
        // recalculé une fois par jour ; on n'en prend ici qu'une lecture.
        let herds = self.herd_views();
        let packs = self.pack_views();
        let humans = self.human_views();
        let clan_views: BTreeMap<ClanId, ClanView> = self
            .clans
            .iter()
            .map(|c| (c.id, ClanView { home: c.home, stock: c.stock, desired: c.desired, members: c.members.len(), heading: c.camp.heading.map(|h| h.0) }))
            .collect();

        // L'id de l'agriculture, résolu une seule fois : sert à déballer un
        // `knows_agriculture: bool` par agent pour la délibération (`brain`
        // reste ainsi découplé de l'arbre technologique).
        let agriculture = self.tech_tree.id_of("agriculture");

        // Les lieux sacrés, copiés avant la boucle : `query_mut` emprunte `self`
        // mutablement, et un sanctuaire est un point — le clone est négligeable.
        let shrines = self.shrines.clone();
        Photo { herds, packs, humans, clan_views, agriculture, shrines }
    }
}
