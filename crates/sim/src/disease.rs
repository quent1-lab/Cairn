//! La maladie : un hôte contre un pathogène (chantier de la mortalité de fond,
//! 2026-10-05).
//!
//! Le principe, décidé avec l'utilisateur : **chaque élément de la vie qui
//! peut rendre malade porte un risque, qui tue ou non**. Aucun taux de
//! mortalité n'est écrit ici. Une infection naît d'une exposition (boire à
//! une eau souillée, dormir près d'un malade) ; elle a une **virulence**
//! tirée à l'infection ; l'hôte la combat avec une **clairance** qui dépend de
//! son état. Si la virulence l'emporte, la gravité monte et ronge la santé
//! jusqu'à la mort ; sinon elle décroît et l'hôte guérit, plus aguerri.
//!
//! Ce qui en émerge, sans être écrit : la mortalité infantile (immunité
//! immature, aucun épisode vécu), la protection du lait maternel (l'orphelin
//! meurt plus), la synergie malnutrition-infection (l'affamé se défend mal),
//! la souillure des eaux autour des camps (plus on est nombreux près d'une
//! source, plus on y tombe malade).
//!
//! Trois voies, parce qu'elles n'ont ni les mêmes sources ni les mêmes
//! remèdes futurs : **digestive** (eau, contact), **respiratoire** (portage
//! réveillé par le froid, contagion), **plaie** (infection d'une blessure). Les remèdes, l'hygiène,
//! l'immunisation viendront des techniques (vision de l'utilisateur) : ils
//! agiront sur l'exposition, l'immunité ou la clairance — jamais sur une
//! létalité, qui n'existe pas comme paramètre.
//!
//! Vieillesse : pas d'immunosénescence ici, la loi de Gompertz de
//! `demography` la contient déjà.

use cairn_core::Portable;

use cairn_core::{Pcg32, TICKS_PER_DAY, km_to_tiles, splitmix64};

use std::collections::{BTreeMap, BTreeSet};

use crate::agent::{AgentId, Position};
use crate::demography::Kinship;
use crate::salt;
use crate::sim::Sim;

/// Les voies d'infection : indices des tableaux de [`Illness`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Gut = 0,
    Lung = 1,
    Wound = 2,
}

pub const ROUTES: usize = 3;

/// Gravité d'une infection à son début.
const ONSET_SEVERITY: f32 = 0.1;
/// Sous cette gravité, l'infection est vaincue.
const CURED_SEVERITY: f32 = 0.01;
/// Atteinte de la santé par heure à gravité pleine : la mort en ~2 jours,
/// l'ordre de la déshydratation d'une diarrhée grave.
pub const DISEASE_DAMAGE: f32 = 1.0 / 48.0;
/// Clairance d'un hôte pleinement défendu, par jour (gravité ÷ e chaque jour
/// net de la virulence).
const CLEARANCE_PER_DAY: f32 = 1.0;
/// Virulence par jour : log-normale de médiane `VIRULENCE_MEDIAN` et d'écart
/// logarithmique `VIRULENCE_SIGMA`. Choix (ordre de grandeur) : un épisode
/// chez un adulte aguerri et nourri tue de l'ordre d'une fois sur mille
/// (P(r > 1) ≈ 0,2 %) — la virulence est une propriété de la nature, la
/// mortalité par âge en découle.
const VIRULENCE_MEDIAN: f32 = 0.165;
const VIRULENCE_SIGMA: f32 = 0.6;
/// Après guérison, la voie est fermée à une réinfection (convalescence,
/// immunité de court terme).
const IMMUNE_DAYS: u64 = 30;
/// Épisodes déjà vécus par un fondateur adulte : il a un passé.
const FOUNDER_EPISODES: u8 = 10;

/// Digestive, par gorgée : souillure de fond (faune) et souillure laissée par
/// les humains qui boivent au même endroit (`WaterSoil`).
const WATER_BACKGROUND_P: f64 = 0.002;
/// Maille du point d'eau : on souille les abords de là où l'on boit.
pub const SOIL_CELL_TILES: f64 = km_to_tiles(0.1);
/// Décroissance de la souillure : T90 des bactéries fécales dans l'eau de
/// surface ~1-2 j à faible lumière, ~6 j en plein soleil (sources du domaine) ;
/// 2 j retenus, soit une constante de temps T90 / ln 10 ≈ 0,87 j.
const SOIL_T90_DAYS: f64 = 2.0;
/// Souillure déposée par gorgée. Dimensionnée pour garder l'ordre de grandeur
/// choisi au départ (une source de camp de trente personnes rend malade un
/// enfant quelques fois par an : 0,0002 par gorgée et par usager) : à
/// l'équilibre, un usager qui boit `g` gorgées par jour pèse g × dépôt × τ ;
/// g ≈ 2,2 gorgées par personne et par jour, mesuré (banc d'acceptation,
/// 1 an, 8 runs, ec20933).
const G_REF: f64 = 2.2;
const SOIL_PER_DRINK: f64 = 0.0002 / (G_REF * SOIL_T90_DAYS / std::f64::consts::LN_10);
/// Sous ce niveau, la souillure d'un point d'eau est oubliée (mémoire bornée).
const SOIL_FORGET: f64 = 1e-6;
/// Contagion de nuit : distance d'un dormeur à un malade, chance par nuit et
/// par malade **du foyer** (voie digestive : mains, nourriture partagée). Hors
/// du foyer, la chance suit le lien (MOR-5c1, voir [`daily`]).
const CONTACT_RADIUS_TILES: f64 = km_to_tiles(0.01);
const GUT_CONTACT_P: f64 = 0.05;
/// Respiratoire : la contagion par l'air porte plus loin dans le sommeil
/// partagé que les mains sales. MOR-5c2 : elle suit la charge du malade —
/// pleine au début des symptômes (`ONSET_SEVERITY`) et au-delà, elle retombe
/// avec la gravité quand il guérit (grippe : excrétion maximale aux jours 1-2,
/// contagieuse jusqu'à J4-6). La digestive ne la suit pas : norovirus et
/// Shigella s'excrètent des semaines, souvent plus après les symptômes.
const LUNG_CONTACT_P: f64 = 0.10;
/// Contact minimal de deux dormeurs proches sans lien (MOR-5c4) : l'air, le
/// sol, les objets partagés. Norovirus : attaque secondaire entre foyers
/// 0,2-0,6 % contre 7-84 % dans le foyer, un rapport de ~1/100 (Tsang et al.
/// 2018). Faute de mieux, la même part pour la voie respiratoire.
const STRANGER_CONTACT: f64 = 0.01;
/// Respiratoire, par heure : le portage (des germes que chacun héberge sans
/// mal) devient maladie, d'autant plus que le corps a froid. Choix : une fois
/// par an au chaud, cinq fois par an transi en permanence.
const LUNG_ONSET_P: f64 = 1.0 / (360.0 * 24.0);
const LUNG_COLD_FACTOR: f64 = 4.0;
/// Plaie, par heure et par unité de gravité de la plaie : une plaie ouverte
/// s'infecte. Choix (ordre de grandeur, ère sans antisepsie) : une plaie à
/// mi-gravité, refermée en une semaine, s.infecte environ une fois sur six.
const WOUND_INFECT_P: f64 = 0.004;

/// Une infection en cours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Infection {
    pub severity: f32,
    /// Croissance du pathogène, par jour.
    pub virulence: f32,
    /// Le malade qui l'a transmise (contagion de nuit) ; `None` : l'eau, le
    /// portage ou une plaie. Un relevé pour les bancs, sans effet sur la lutte.
    pub source: Option<AgentId>,
}

/// L'état infectieux d'un humain.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Illness {
    pub active: [Option<Infection>; ROUTES],
    /// Épisodes surmontés par voie : l'immunité acquise.
    pub episodes: [u8; ROUTES],
    /// Tick avant lequel la voie ne peut être réinfectée.
    pub immune_until: [u64; ROUTES],
    /// Allaité cette heure : les anticorps du lait (posé par
    /// `demography::nurse_infants`, consommé par la physiologie).
    pub milk: bool,
    /// Allaité à l'heure écoulée : `milk` gardé après sa consommation, un
    /// relevé pour les bancs.
    pub nursed: bool,
}

impl Illness {
    /// Un fondateur adulte, aguerri par sa vie d'avant.
    pub fn founder() -> Self {
        Self { episodes: [FOUNDER_EPISODES; ROUTES], ..Self::default() }
    }

    pub fn is_sick(&self, route: Route) -> bool {
        self.active[route as usize].is_some()
    }

    /// Une exposition a réussi : l'infection commence, sauf si la voie est
    /// déjà prise ou en convalescence. Renvoie vrai si elle commence.
    pub fn infect(&mut self, route: Route, tick: u64, rng: &mut Pcg32) -> bool {
        let r = route as usize;
        if self.active[r].is_some() || tick < self.immune_until[r] {
            return false;
        }
        let virulence = VIRULENCE_MEDIAN * (VIRULENCE_SIGMA * gaussian(rng)).exp_p();
        self.active[r] = Some(Infection { severity: ONSET_SEVERITY, virulence, source: None });
        true
    }

    /// Une heure de lutte. `defense` est l'immunité hors expérience (voir
    /// [`defense`]) ; l'expérience de chaque voie s'y ajoute. Renvoie
    /// l'atteinte à la santé de l'heure.
    pub fn course(&mut self, defense: f32, tick: u64) -> f32 {
        let mut damage = 0.0;
        for r in 0..ROUTES {
            let Some(inf) = self.active[r].as_mut() else { continue };
            let imm = defense * experience(self.episodes[r]);
            let net = (inf.virulence - CLEARANCE_PER_DAY * imm) / TICKS_PER_DAY as f32;
            inf.severity = (inf.severity * net.exp_p()).min(1.0);
            damage += inf.severity * DISEASE_DAMAGE;
            if inf.severity < CURED_SEVERITY {
                self.active[r] = None;
                self.episodes[r] = self.episodes[r].saturating_add(1);
                self.immune_until[r] = tick + IMMUNE_DAYS * TICKS_PER_DAY;
            }
        }
        damage
    }
}

/// Immunité acquise : un hôte naïf ne se défend qu'à 60 %, chaque épisode
/// surmonté comble 30 % de l'écart.
pub fn experience(episodes: u8) -> f32 {
    1.0 - 0.4 * 0.7f32.powi_p(i32::from(episodes))
}

/// La défense du corps, hors expérience : maturité (0,4 à la naissance, 1 à
/// 5 ans ; plancher 0,8 sous les anticorps du lait), nutrition, chaleur.
pub fn defense(age_years: f64, milk: bool, hunger: f32, cold: f32) -> f32 {
    let mut maturity = (0.4 + 0.6 * (age_years / 5.0).min(1.0)) as f32;
    if milk {
        maturity = maturity.max(0.8);
    }
    maturity * (1.0 - 0.5 * hunger) * (1.0 - 0.3 * cold)
}

/// La souillure des points d'eau par ceux qui y boivent (2026-10-18, décision
/// de l'utilisateur) : un **état** de chaque point d'eau, qui s'accumule à
/// chaque gorgée et s'efface avec la mort des germes, plutôt que le seul
/// nombre d'humains présents à l'instant. Une source quittée reste dangereuse
/// quelques jours ; une source neuve est propre. Coût : une entrée par maille
/// de 100 m où l'on a bu récemment, décrue calculée à la lecture.
#[derive(Debug, Clone, Default)]
pub struct WaterSoil {
    /// Maille → (souillure, tick de la dernière mise à jour).
    cells: BTreeMap<(i64, i64), (f64, u64)>,
}

impl WaterSoil {
    fn cell(pos: (f64, f64)) -> (i64, i64) {
        ((pos.0 / SOIL_CELL_TILES).floor() as i64, (pos.1 / SOIL_CELL_TILES).floor() as i64)
    }

    fn decayed(soil: f64, since: u64, tick: u64) -> f64 {
        let days = tick.saturating_sub(since) as f64 / TICKS_PER_DAY as f64;
        soil * (-days * std::f64::consts::LN_10 / SOIL_T90_DAYS).exp_p()
    }

    /// Une gorgée bue en `pos` : renvoie la probabilité qu'elle rende malade,
    /// puis y laisse la souillure de l'usager.
    pub fn drink(&mut self, pos: (f64, f64), tick: u64) -> f64 {
        let entry = self.cells.entry(Self::cell(pos)).or_insert((0.0, tick));
        let soil = Self::decayed(entry.0, entry.1, tick);
        *entry = (soil + SOIL_PER_DRINK, tick);
        WATER_BACKGROUND_P + soil
    }

    /// Le risque d'une gorgée en `pos`, sans boire.
    pub fn risk(&self, pos: (f64, f64), tick: u64) -> f64 {
        WATER_BACKGROUND_P + self.cells.get(&Self::cell(pos)).map_or(0.0, |&(s, t)| Self::decayed(s, t, tick))
    }

    /// Oublie les points d'eau redevenus propres.
    pub fn forget(&mut self, tick: u64) {
        self.cells.retain(|_, &mut (s, t)| Self::decayed(s, t, tick) > SOIL_FORGET);
    }
}

/// Probabilité horaire que le portage respiratoire devienne maladie.
pub fn lung_onset_risk(cold: f32) -> f64 {
    LUNG_ONSET_P * (1.0 + LUNG_COLD_FACTOR * f64::from(cold))
}

/// Probabilité horaire qu'une plaie de gravité `wound` s'infecte.
pub fn wound_infection_risk(wound: f32) -> f64 {
    WOUND_INFECT_P * f64::from(wound)
}

/// Écart normal centré réduit (Box-Muller).
fn gaussian(rng: &mut Pcg32) -> f32 {
    let u1 = rng.next_f64().max(f64::MIN_POSITIVE);
    let u2 = rng.next_f64();
    ((-2.0 * u1.ln_p()).sqrt() * (std::f64::consts::TAU * u2).cos_p()) as f32
}

/// La contagion de la nuit, à minuit : chaque dormeur sain s'expose aux
/// malades couchés près de lui, voie par voie (une plaie ne se transmet pas).
///
/// MOR-5c1 (2026-10-17) : la proximité du sommeil ne suffit pas, c'est le
/// **contact** qui transmet — mains, nourriture, enfant porté. Le foyer
/// (parents directs, et les deux parents d'un même enfant) y est exposé à
/// plein ; les autres dormeurs à proportion de leur lien (`SocialGraph`), un
/// inconnu au contact minimal de qui dort à côté (`STRANGER_CONTACT`). L'attaque secondaire réelle en foyer, 15-38 % par
/// épisode, est l'ordre de `GUT_CONTACT_P` et `LUNG_CONTACT_P` sur 3-4 nuits.
pub(crate) fn daily(sim: &mut Sim) {
    let tick = sim.time.tick;
    let seed = sim.world.seed();
    sim.water_soil.forget(tick);
    let kinship: BTreeMap<u64, Kinship> =
        sim.agents.query::<(&AgentId, &Kinship)>().iter().map(|(_, (id, k))| (id.0, *k)).collect();
    // Les couples : les deux parents connus d'un même enfant.
    let couples: BTreeSet<(u64, u64)> = kinship
        .values()
        .filter_map(|k| Some((k.mother?.0, k.father?.0)))
        .map(|(a, b)| (a.min(b), a.max(b)))
        .collect();
    let household = |a: AgentId, b: AgentId| -> bool {
        couples.contains(&(a.0.min(b.0), a.0.max(b.0)))
            || match (kinship.get(&a.0), kinship.get(&b.0)) {
                (Some(ka), Some(kb)) => crate::social::are_kin(a, ka, b, kb),
                _ => false,
            }
    };
    for (route, beta) in [(Route::Gut, GUT_CONTACT_P), (Route::Lung, LUNG_CONTACT_P)] {
        // (malade, position, part de la contagiosité pleine).
        let sick: Vec<(AgentId, f64, f64, f64)> = sim
            .agents
            .query::<(&AgentId, &Position, &Illness)>()
            .iter()
            .filter_map(|(_, (id, pos, ill))| {
                let inf = ill.active[route as usize]?;
                let load = match route {
                    Route::Lung => f64::from((inf.severity / ONSET_SEVERITY).min(1.0)),
                    _ => 1.0,
                };
                Some((*id, pos.x, pos.y, load))
            })
            .collect();
        if sick.is_empty() {
            continue;
        }
        let r2 = CONTACT_RADIUS_TILES * CONTACT_RADIUS_TILES;
        let stream = seed.derive(salt::CONTAGION) ^ splitmix64(tick) ^ route as u64;
        let social = &sim.social;
        for (_, (id, pos, ill)) in sim.agents.query_mut::<(&AgentId, &Position, &mut Illness)>() {
            if ill.is_sick(route) {
                continue;
            }
            let mut escape = 1.0;
            let mut exposures: Vec<(AgentId, f64)> = Vec::new();
            for &(s, x, y, load) in &sick {
                if (pos.x - x).powi_p(2) + (pos.y - y).powi_p(2) > r2 {
                    continue;
                }
                let contact = if household(*id, s) {
                    1.0
                } else {
                    f64::from(social.affinity(*id, s)).max(STRANGER_CONTACT)
                };
                escape *= 1.0 - beta * contact * load;
                exposures.push((s, beta * contact * load));
            }
            let p = 1.0 - escape;
            if p <= 0.0 {
                continue;
            }
            let mut rng = Pcg32::new(stream, id.0);
            if rng.next_f64() < p && ill.infect(route, tick, &mut rng) {
                // Le relevé de la source : un malade tiré selon sa part de
                // l'exposition (tirage après l'infection, sans effet sur elle).
                let total: f64 = exposures.iter().map(|e| e.1).sum();
                let mut pick = rng.next_f64() * total;
                let source = exposures.iter().find(|e| {
                    pick -= e.1;
                    pick <= 0.0
                });
                if let Some(inf) = ill.active[route as usize].as_mut() {
                    inf.source = source.or(exposures.last()).map(|e| e.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng(stream: u64) -> Pcg32 {
        Pcg32::new(7, stream)
    }

    /// Létalité d'un épisode, mesurée en rejouant la lutte seule (sans
    /// régénération ni besoins) jusqu'à guérison ou santé nulle.
    fn lethality(defense: f32, episodes: u8, trials: u64) -> f64 {
        let mut deaths = 0;
        for k in 0..trials {
            let mut ill = Illness { episodes: [episodes; ROUTES], ..Illness::default() };
            ill.infect(Route::Gut, 0, &mut rng(k));
            let mut health = 1.0f32;
            for t in 0..(120 * TICKS_PER_DAY) {
                health -= ill.course(defense, t);
                if health <= 0.0 {
                    deaths += 1;
                    break;
                }
                if !ill.is_sick(Route::Gut) {
                    break;
                }
            }
        }
        deaths as f64 / trials as f64
    }

    #[test]
    fn la_souillure_d_un_point_d_eau_s_accumule_et_s_efface() {
        // Trente usagers boivent dix jours au même endroit, puis partent.
        let mut soil = WaterSoil::default();
        let spring = (1000.0, 1000.0);
        let gulps = (30.0 * G_REF).round() as u64;
        let mut tick = 0;
        for _ in 0..10 {
            for k in 0..gulps {
                soil.drink(spring, tick + k * TICKS_PER_DAY / gulps);
            }
            tick += TICKS_PER_DAY;
        }
        let used = soil.risk(spring, tick) - WATER_BACKGROUND_P;
        assert!((0.0045..0.0075).contains(&used), "trente usagers : ~0,0002 chacun : {used}");
        let fresh = soil.risk((1000.0 + km_to_tiles(1.0), 1000.0), tick) - WATER_BACKGROUND_P;
        assert!(fresh == 0.0, "une source neuve est propre");
        let later = soil.risk(spring, tick + 10 * TICKS_PER_DAY) - WATER_BACKGROUND_P;
        assert!(later < 0.0001, "dix jours après le départ, presque propre : {later}");
        let soon = soil.risk(spring, tick + TICKS_PER_DAY) - WATER_BACKGROUND_P;
        assert!(soon > 0.25 * used, "le lendemain, encore souillée (T90 de 2 j : ~0,32) : {soon}");
        soil.forget(tick + 40 * TICKS_PER_DAY);
        assert!(soil.cells.is_empty(), "un point d'eau redevenu propre est oublié");
    }

    #[test]
    fn la_letalite_emerge_de_la_defense() {
        let adult = lethality(defense(30.0, false, 0.1, 0.0), FOUNDER_EPISODES, 4000);
        let fed_infant = lethality(defense(0.5, true, 0.1, 0.0), 0, 4000);
        let orphan = lethality(defense(0.5, false, 0.1, 0.0), 0, 4000);
        let starving_child = lethality(defense(6.0, false, 0.9, 0.0), 2, 4000);
        let fed_child = lethality(defense(6.0, false, 0.1, 0.0), 2, 4000);
        assert!(adult < 0.01, "un adulte aguerri survit presque toujours : {adult}");
        assert!(orphan > fed_infant, "le lait protège : {orphan} vs {fed_infant}");
        assert!(starving_child > 2.0 * fed_child, "la faim tue par l'infection : {starving_child} vs {fed_child}");
    }

    #[test]
    fn un_episode_surmonte_aguerrit_et_protege_un_temps() {
        let mut ill = Illness::default();
        let mut r = rng(1);
        // Une virulence faible : on force la guérison.
        assert!(ill.infect(Route::Gut, 0, &mut r));
        ill.active[0].as_mut().unwrap().virulence = 0.0;
        let mut t = 0;
        while ill.is_sick(Route::Gut) {
            ill.course(1.0, t);
            t += 1;
        }
        assert_eq!(ill.episodes[0], 1);
        assert!(!ill.infect(Route::Gut, t, &mut r), "convalescence : pas de réinfection immédiate");
        assert!(ill.infect(Route::Gut, t + IMMUNE_DAYS * TICKS_PER_DAY, &mut r));
        assert!(experience(1) > experience(0));
    }
}
