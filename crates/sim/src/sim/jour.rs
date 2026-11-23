//! Pas 3 bis : l'idée de l'heure et les passes du jour (J0, découpe de `Sim::step`).

use super::*;

impl Sim {
    pub(super) fn pas_jour(&mut self, time: SimTime) {
        let _pa = phase();
        tech::insight(self);
        self.end("d insight", _pa);
        if time.tick.is_multiple_of(TICKS_PER_DAY) {
            let _pa = phase();
            demography::daily(self);
            disease::daily(self);
            let _pa = phase();
            self.end("d demographie", _pa);
            social::daily(self);
            self.end("d social", _pa);
            // La pression du jour (Phase 5) : besoin des clans et de leur
            // tension fraîche (posée par `social::daily`), lue plus tard par
            // le moteur d'insight. Mesure pure, ne déclenche rien encore.
            let _pa = phase();
            pressure::measure(self);
            self.end("d pression", _pa);
            // L'oubli (Phase 5) : constate quelles techs n'ont plus aucun
            // porteur vivant aujourd'hui (les morts du jour sont déjà passées,
            // étape 3) et les journalise — « l'humanité peut régresser ».
            let _pa = phase();
            tech::forget(self);
            self.end("d oubli", _pa);
            // Commerce (Phase 5) : un clan du cuivre sans étain dépêche un
            // envoyé le chercher au loin — la route qui, seule, mène au bronze.
            let _pa = phase();
            commerce::dispatch(self);
            self.end("d commerce", _pa);
            // Après que les clans du jour sont connus : réattribuer les
            // structures à qui contrôle leur tuile (et ruiner les abandonnées),
            // mesurer ce que chaque clan désire bâtir.
            structures::maintain(self, time.tick / TICKS_PER_DAY);
            let _pa = phase();
            structures::plan(self);
            self.end("d structures", _pa);
            // Puis lever le camp des bandes dont le pays rend moins que
            // l'habitude (MAR-6b) : c'est ce foyer que la délibération du
            // lendemain lira.
            crate::camp::daily(self);
            // Domestication (Phase 5) : les foyers étant fixés, apprivoiser (ou
            // refaroucher) les troupeaux domesticables selon la proximité d'un
            // clan et la protection contre les prédateurs — le cheptel émerge de
            // l'éleveur, sans tech ni règle « possède ce troupeau ».
            crate::pastoral::daily(self);
            // Les feux de forêt (Phase 5) : font vivre les foyers (brûlent le
            // fourrage, exposent au feu les agents proches) et tentent un
            // nouveau départ. Ambivalent : la biomasse détruite nourrit la
            // pression de famine de demain.
            // La météo (Phase 6) : averses et sécheresses passagères. **Avant** le
            // feu, qui lit son décalage d'humidité pour savoir si la brousse
            // peut s'enflammer — un sol détrempé ne prend pas.
            // La Foi (Phase 6) : la ferveur s'émousse, et ce qu'il en reste produit
            // la ressource du joueur. Cesser d'agir, c'est être oublié.
            let _pa = phase();
            crate::faith::daily(self);
            let _pa = phase();
            self.end("d foi", _pa);
            crate::weather::daily(self);
            let _pa = phase();
            self.end("d meteo", _pa);
            fire::daily(self);
            self.end("d feu", _pa);
        }
    }
}
