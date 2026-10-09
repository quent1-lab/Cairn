//! Ce que rapporte chaque façon de se nourrir (MAR-6) : le registre, par
//! humain, des heures passées à chaque activité de subsistance et des kcal
//! qu'elle a acquises.
//!
//! Une activité se compte **trajets compris** : l'heure de marche vers la
//! tuile à cueillir ou vers le troupeau fait partie de ce que coûte la
//! cueillette ou la chasse. La chasse réunit la quête, la piste et
//! l'approche : une prise est le fruit de toute la chaîne. Les kcal sont
//! celles **acquises** (la bête entière, partagée ou non ; la cueillette
//! mangée), pas celles mangées par l'acquéreur.
//!
//! MAR-6a : ce registre nourrit aussi un **rendement appris**. Chacun garde
//! son expérience récente (heures, kcal nettes du coût de l'effort), qui
//! s'efface avec le temps, et ce qu'il **voit faire** autour de lui : la
//! moyenne glissante de l'expérience récente des proches qu'il côtoie
//! (`memory::exchange_knowledge`). Son estimation pèse les deux à égalité,
//! heure pour heure : un enfant, qui n'a rien fait, juge sur ce qu'il voit ;
//! un adulte affine par ce qu'il fait. Aucune moyenne n'est connue de tous,
//! aucune valeur n'est donnée d'avance (décision de l'utilisateur,
//! 2026-10-10) : sans assez d'heures pour juger, l'activité n'est ni
//! préférée ni écartée.

use crate::agent::TaskKind;

/// Demi-vie de l'expérience (jours) : ce qu'une activité rapportait il y a un
/// mois compte moitié moins — le pays, la saison et le gibier changent. Choix
/// de forme, non sourcé ; sa sensibilité se mesure au banc.
pub const MEMORY_HALF_LIFE_DAYS: f64 = 30.0;
/// En deçà de ces heures d'expérience (la sienne et celle qu'on a vue), on ne
/// juge pas encore une activité : deux jours de travail. Choix, non sourcé.
pub const EVIDENCE_HOURS: f32 = 48.0;
/// Pas d'observation à chaque échange (toutes les 4 h) : ce qu'on voit faire
/// rejoint l'expérience des proches en une journée environ.
pub const SEEN_STEP: f32 = 1.0 / 6.0;
/// Demi-vie de l'expérience « récente » (jours) : ce que rend le pays où l'on
/// vit. Ordre de grandeur des séjours batek (8,2 j par camp, 3 à 24 ;
/// Venkataraman et al. 2017). Choix ; sa sensibilité se mesure au banc.
pub const RECENT_HALF_LIFE_DAYS: f64 = 4.0;
/// Heures récentes sous lesquelles on ne juge pas le pays : une journée.
pub const RECENT_EVIDENCE_HOURS: f32 = 24.0;

/// Les activités de subsistance dont on compte le rendement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pursuit {
    Gather = 0,
    Hunt = 1,
}

pub const PURSUITS: usize = 2;

impl Pursuit {
    /// L'activité de subsistance que sert une tâche, s'il y en a une.
    pub fn of(kind: TaskKind) -> Option<Self> {
        match kind {
            TaskKind::Forage => Some(Self::Gather),
            TaskKind::SeekGame | TaskKind::Track | TaskKind::Hunt => Some(Self::Hunt),
            _ => None,
        }
    }
}

/// Une expérience qui s'efface : heures et kcal nettes, par activité.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Experience {
    pub h: [f32; PURSUITS],
    pub net: [f32; PURSUITS],
}

impl Experience {
    fn fade(&mut self, keep: f32) {
        for p in 0..PURSUITS {
            self.h[p] *= keep;
            self.net[p] *= keep;
        }
    }

    fn glide(&mut self, toward: &Experience) {
        for p in 0..PURSUITS {
            self.h[p] += SEEN_STEP * (toward.h[p] - self.h[p]);
            self.net[p] += SEEN_STEP * (toward.net[p] - self.net[p]);
        }
    }

    /// La somme de plusieurs expériences (pour en faire la moyenne).
    pub fn add(&mut self, other: &Experience) {
        for p in 0..PURSUITS {
            self.h[p] += other.h[p];
            self.net[p] += other.net[p];
        }
    }

    pub fn divided(&self, k: f32) -> Experience {
        Experience { h: self.h.map(|x| x / k), net: self.net.map(|x| x / k) }
    }
}

/// Ce qu'un humain montre aux autres : son expérience sur un mois, et sur les
/// derniers jours.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Shown {
    pub long: Experience,
    pub recent: Experience,
}

/// Le registre d'un humain : heures passées, kcal acquises et kcal dépensées
/// au-delà du repos, par activité, depuis sa naissance (ou son arrivée pour un
/// fondateur).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Yields {
    pub hours: [f64; PURSUITS],
    pub kcal: [f64; PURSUITS],
    pub cost: [f64; PURSUITS],
    /// Son expérience, et ce qu'il a vu faire aux proches (demi-vie d'un mois).
    own: Experience,
    seen: Experience,
    /// Les mêmes sur les derniers jours (MAR-6b) : ce que rend le pays où l'on
    /// vit en ce moment.
    own_recent: Experience,
    seen_recent: Experience,
}

impl Yields {
    /// Une heure passée à cette activité, qui a coûté `extra_kcal` de plus que
    /// le repos.
    pub fn spend_hour(&mut self, p: Pursuit, extra_kcal: f64) {
        self.hours[p as usize] += 1.0;
        self.cost[p as usize] += extra_kcal;
        for e in [&mut self.own, &mut self.own_recent] {
            e.h[p as usize] += 1.0;
            e.net[p as usize] -= extra_kcal as f32;
        }
    }

    /// Des kcal acquises par cette activité.
    pub fn gain(&mut self, p: Pursuit, kcal: f64) {
        self.kcal[p as usize] += kcal.max(0.0);
        for e in [&mut self.own, &mut self.own_recent] {
            e.net[p as usize] += kcal.max(0.0) as f32;
        }
    }

    /// Une heure passe : l'expérience et le souvenir de ce qu'on a vu
    /// s'effacent d'autant.
    pub fn forget_hour(&mut self) {
        let keep = (-std::f64::consts::LN_2 / (MEMORY_HALF_LIFE_DAYS * 24.0)).exp() as f32;
        let keep_recent = (-std::f64::consts::LN_2 / (RECENT_HALF_LIFE_DAYS * 24.0)).exp() as f32;
        self.own.fade(keep);
        self.seen.fade(keep);
        self.own_recent.fade(keep_recent);
        self.seen_recent.fade(keep_recent);
    }

    /// L'expérience qu'on montre aux autres.
    pub fn shown(&self) -> Shown {
        Shown { long: self.own, recent: self.own_recent }
    }

    /// Ce qu'on a vu faire cette fois : l'expérience moyenne des proches
    /// côtoyés, vers laquelle on glisse d'un pas.
    pub fn observe(&mut self, mean: &Shown) {
        self.seen.glide(&mean.long);
        self.seen_recent.glide(&mean.recent);
    }

    /// Rendement net attendu d'une activité (kcal par heure), ou `None` sans
    /// assez d'heures pour en juger.
    pub fn expected(&self, p: Pursuit) -> Option<f32> {
        let i = p as usize;
        let h = self.own.h[i] + self.seen.h[i];
        (h >= EVIDENCE_HOURS).then(|| (self.own.net[i] + self.seen.net[i]) / h)
    }

    /// Le poids de chaque activité dans le choix, dans [0, 1] : son rendement
    /// net attendu rapporté au meilleur. On ne compare que ce qu'on sait
    /// juger : tant qu'une activité n'est pas jugée, rien n'est rabattu ; et
    /// si rien ne rapporte plus que l'effort, la comparaison ne dit rien.
    pub fn weights(&self) -> [f32; PURSUITS] {
        let e = [self.expected(Pursuit::Gather), self.expected(Pursuit::Hunt)];
        let mut w = [1.0; PURSUITS];
        if let [Some(g), Some(h)] = e {
            let best = g.max(h);
            if best > 0.0 {
                w = [(g / best).max(0.0), (h / best).max(0.0)];
            }
        }
        w
    }

    /// Ce que rend le pays ces jours-ci au regard de ce qu'on en attend
    /// d'habitude (MAR-6b) : le rendement net des derniers jours, toutes
    /// activités de subsistance confondues, rapporté à celui du mois — la
    /// sienne et celle des proches. Sous 1, le pays s'épuise ; `None` sans
    /// assez d'heures, ou si l'habitude elle-même ne rapporte rien.
    pub fn local_ratio(&self) -> Option<f32> {
        let pooled = |a: &Experience, b: &Experience| {
            let h: f32 = a.h.iter().chain(b.h.iter()).sum();
            let n: f32 = a.net.iter().chain(b.net.iter()).sum();
            (h, n)
        };
        let (rh, rn) = pooled(&self.own_recent, &self.seen_recent);
        let (lh, ln) = pooled(&self.own, &self.seen);
        if rh < RECENT_EVIDENCE_HOURS || lh < EVIDENCE_HOURS || ln <= 0.0 {
            return None;
        }
        Some(((rn / rh) / (ln / lh)).max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_pays_qui_s_epuise_rend_moins_que_d_habitude() {
        let mut y = Yields::default();
        // Un mois à 500 kcal nettes par heure…
        for _ in 0..(30 * 24) {
            y.forget_hour();
            y.spend_hour(Pursuit::Gather, 0.0);
            y.gain(Pursuit::Gather, 500.0);
        }
        let habit = y.local_ratio().unwrap();
        assert!((habit - 1.0).abs() < 0.01, "{habit}");
        // … puis une semaine à 100.
        for _ in 0..(7 * 24) {
            y.forget_hour();
            y.spend_hour(Pursuit::Gather, 0.0);
            y.gain(Pursuit::Gather, 100.0);
        }
        let now = y.local_ratio().unwrap();
        assert!(now < 0.6, "le pays rend le cinquième de l'habitude, et l'on n'en voit que {now:.2}");
    }

    #[test]
    fn sans_assez_d_heures_on_ne_juge_pas() {
        let mut y = Yields::default();
        for _ in 0..10 {
            y.spend_hour(Pursuit::Hunt, 100.0);
        }
        y.spend_hour(Pursuit::Gather, 50.0);
        y.gain(Pursuit::Gather, 1_000.0);
        assert_eq!(y.expected(Pursuit::Hunt), None);
        assert_eq!(y.weights(), [1.0, 1.0]);
    }

    #[test]
    fn le_meilleur_rendement_net_pese_un_l_autre_au_prorata() {
        let mut y = Yields::default();
        for _ in 0..100 {
            y.spend_hour(Pursuit::Gather, 100.0);
            y.gain(Pursuit::Gather, 1_100.0); // 1 000 nettes par heure
            y.spend_hour(Pursuit::Hunt, 150.0);
            y.gain(Pursuit::Hunt, 400.0); // 250 nettes par heure
        }
        let w = y.weights();
        assert!((w[0] - 1.0).abs() < 1e-6);
        assert!((w[1] - 0.25).abs() < 1e-3, "{w:?}");
    }

    #[test]
    fn un_enfant_juge_sur_ce_qu_il_voit_faire() {
        let mut adult = Yields::default();
        for _ in 0..200 {
            adult.spend_hour(Pursuit::Gather, 0.0);
            adult.gain(Pursuit::Gather, 800.0);
            adult.spend_hour(Pursuit::Hunt, 0.0);
            adult.gain(Pursuit::Hunt, 200.0);
        }
        let mut child = Yields::default();
        let shown = adult.shown();
        for _ in 0..30 {
            child.observe(&shown);
        }
        let w = child.weights();
        assert!((w[1] - 0.25).abs() < 0.01, "{w:?}");
    }

    #[test]
    fn l_experience_s_efface_de_moitie_en_une_demi_vie() {
        let mut y = Yields::default();
        y.spend_hour(Pursuit::Hunt, 0.0);
        for _ in 0..(MEMORY_HALF_LIFE_DAYS as usize * 24) {
            y.forget_hour();
        }
        assert!((y.own.h[1] - 0.5).abs() < 1e-3);
        assert_eq!(y.hours[1], 1.0, "le registre, lui, ne s'efface pas");
    }
}
