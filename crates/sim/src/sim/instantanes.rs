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

    /// Instantané des troupeaux, dans l'ordre d'itération de `hecs`.
    pub fn herd_views(&self) -> Vec<HerdView> {
        self.fauna
            .query::<(&Herd, &Position)>()
            .iter()
            .map(|(entity, (herd, pos))| HerdView {
                entity,
                pos: (pos.x, pos.y),
                population: herd.population,
                species: herd.species,
                tameness: herd.tameness,
            })
            .collect()
    }

    /// Instantané des meutes, dans l'ordre d'itération de `hecs` (déterministe)
    /// — ce que lisent les humains pour décider d'affronter un prédateur.
    pub fn pack_views(&self) -> Vec<PackView> {
        self.fauna
            .query::<(&Pack, &Position)>()
            .iter()
            .map(|(entity, (pack, pos))| PackView {
                entity,
                pos: (pos.x, pos.y),
                population: pack.population,
                species: pack.species,
            })
            .collect()
    }

    /// Instantané de la population humaine, **trié par identifiant** (les
    /// consommateurs le fouillent par recherche binaire — retrouver un
    /// parent, un partenaire).
    pub fn human_views(&self) -> Vec<HumanView> {
        let mut views: Vec<HumanView> = self
            .agents
            .query::<(&AgentId, &Position, &Demographics, &ClanMembership)>()
            .iter()
            .map(|(_, (id, pos, demo, membership))| HumanView {
                id: *id,
                pos: (pos.x, pos.y),
                sex: demo.sex,
                adult: demo.is_adult(self.time.tick),
                clan: membership.0,
            })
            .collect();
        views.sort_unstable_by_key(|h| h.id.0);
        views
    }
}
