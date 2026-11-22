//! SOM-1 — la thermique en ombre (**observation seule** : rien ne la lit).
//!
//! Chaque humain porte un corps à couches ([`Layers`]) avancé d'une heure sur ce
//! qu'il vit : air, activité, marche, posture (couché s'il dort), ciel, soleil, sol,
//! abri (hutte ou `Sheltering`). Exposition des ombres à couches de FRD
//! (`docs/domaines/humain/corps/chantiers/FRD.md`, « Ombres à couches ») : air calme,
//! forêt à ciel ouvert, milieu doux (nébulosité 0,51, 1 sous la pluie ; sol sec).
//!
//! La nuit (soleil sous l'horizon), pour chaque adulte, le corps est copié et avancé
//! selon deux options — **rester couché** (repos couché, métabolisme du sommeil, à
//! l'abri s'il y est) et **se lever et marcher** (4 km/h, hors abri) — sur une heure,
//! et, à la troisième heure de nuit, jusqu'au lever du soleil. C'est le coût que le
//! cerveau pourra lire (SOM, étape 3) ; ici, on le mesure seulement.
//!
//! Ombre **secourue** (réglage) : à chaque coucher du soleil, le corps repart de
//! l'équilibre neutre, pour que les coûts de la nuit ne soient pas lus sur un corps
//! déjà hypotherme (pré-mortem de SOM-1, point 1).

use std::collections::BTreeMap;

use crate::agent::Activity;
use crate::energy;
use crate::layers::Layers;
use crate::thermal::{
    Exposure, Frame, Surroundings, body_area_m2, clear_sky_emissivity_swinbank, clear_sky_solar_w_m2, sky_temp_c,
};

/// Nébulosité du milieu doux (FRD, ombres à couches).
const CLOUD: f64 = 0.51;
/// Effusivité du sol sec (J m⁻² K⁻¹ s⁻½).
const EFFUSIVITY: f64 = 600.0;
/// Vitesse de marche (m/s).
const WALK_MS: f64 = 4.0 / 3.6;
/// Sous cette rectale, l'ombre est morte : on cesse de l'avancer.
pub const SHADOW_DEATH_C: f64 = 24.0;
/// Heure de nuit à laquelle on chiffre les options jusqu'à l'aube.
const DAWN_PROBE_NIGHT_HOUR: u32 = 3;
/// Borne de l'horizon « jusqu'à l'aube » (h) : au-delà, nuit polaire.
const DAWN_MAX_H: u64 = 20;

/// Réglage de l'ombre.
#[derive(Debug, Clone, Copy)]
pub struct ShadowConfig {
    /// Plafond du frisson (multiples du métabolisme de repos) : bouts 0,8 et 1,5.
    pub shiver_cap: f64,
    /// Le corps repart de l'équilibre neutre à chaque coucher du soleil.
    pub rescue_at_dusk: bool,
    /// Un corps sous `SHADOW_DEATH_C` se fige (ombre d'observation) ; `false` : sa physique
    /// continue (FB-2 : le corps lu par le cerveau d'un vivant ne se fige pas).
    pub freeze_dead: bool,
    /// Chiffrer les options de nuit (le plus coûteux).
    pub night_readings: bool,
    /// FRD-feu-1 : le feu du foyer chauffe qui dort ou s'abrite à portée.
    pub fire: Option<ShadowFire>,
}

/// Le feu d'une ombre (FRD-feu-1) : flux absorbé (W/m², moyenné sur la peau,
/// `thermal::campfire_w_m2`) et portée autour du foyer du clan (tuiles).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowFire {
    pub w_m2: f64,
    pub reach_tiles: f64,
    /// Le feu chauffe aussi qui est éveillé à portée, tant que le soleil est couché.
    pub awake: bool,
    /// FB-0, contrefactuel : au réveil, une heure assise au feu est insérée avant l'heure vécue.
    pub warm_after_wake: bool,
    /// FB-0, contrefactuel : au début du sommeil, l'ombre marche jusqu'au foyer (au plus
    /// `MAX_WALK_TO_FIRE_MIN`) puis dort au feu ; plus loin, elle dort sur place, sans feu.
    pub sleep_at_fire: bool,
    /// FB-0, contrefactuel : la nuit, qui ne dort pas reste assis au feu à 0,5 m (4 × le flux à 1 m)
    /// jusqu'au lever du soleil ; boire, manger, marcher sont reportés au jour.
    pub stay_at_fire_night: bool,
}

/// FB-0 : au-delà de cette marche, l'ombre ne rentre pas dormir au feu (min).
const MAX_WALK_TO_FIRE_MIN: f64 = 120.0;

/// Ce que vit un humain pendant l'heure (lu par la physiologie).
#[derive(Debug, Clone, Copy)]
pub struct Lived {
    pub air_c: f64,
    /// Vent (m/s). La simulation n'a pas de vitesse de vent : 0,1 (air calme, choix).
    pub wind_ms: f64,
    pub rain: bool,
    pub sun_elevation_deg: f64,
    /// Sous un toit : hutte du clan ou `Sheltering`.
    pub roofed: bool,
    pub activity: Activity,
    pub mass_kg: f64,
    pub bmr_day: f64,
    pub adult: bool,
    /// Le foyer de son clan s'il connaît le feu : (clan, distance en tuiles).
    pub hearth: Option<(u64, f64)>,
    /// FB-2 : chaleur reçue du foyer allumé de la simulation (W/m², moyennée sur la peau).
    pub fire_w_m2: f64,
}

/// L'issue d'une option, sur son horizon.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Outcome {
    /// Variation du contenu de chaleur du corps (kJ ; négatif : perte).
    pub heat_kj: f64,
    /// Rectale minimale (pas de 10 min).
    pub rectal_min: f64,
    /// Rectale en fin d'horizon.
    pub rectal_end: f64,
    /// Production (kJ).
    pub production_kj: f64,
    /// Durée de l'horizon (h).
    pub hours: u32,
}

/// Une heure de nuit d'un adulte : l'état de départ et les deux options.
#[derive(Debug, Clone, Copy)]
pub struct NightReading {
    pub agent: u64,
    pub tick: u64,
    pub rectal0: f64,
    pub air_c: f64,
    /// Couché au départ (il dormait).
    pub lying: bool,
    pub roofed: bool,
    pub lie: Outcome,
    pub rise: Outcome,
    /// Les mêmes options jusqu'au lever du soleil (à la troisième heure de nuit).
    pub dawn: Option<(Outcome, Outcome)>,
}

/// L'heure d'un corps (pour les compteurs du banc).
#[derive(Debug, Clone, Copy)]
pub struct HourRecord {
    pub agent: u64,
    pub tick: u64,
    pub adult: bool,
    pub air_c: f64,
    pub activity: Activity,
    pub rectal: f64,
    /// Baisse de la rectale pendant l'heure vécue (°C ; FB-0 : relevé de domaine).
    pub hourly_drop: f64,
    /// Peau moyenne et noyau moyen des cuisses et des jambes en fin d'heure (FRD-feu-1).
    pub mean_skin: f64,
    pub legs_core: f64,
    /// Chauffé par le feu cette heure-ci ; le foyer et sa distance (copie de `Lived`).
    pub at_fire: bool,
    pub hearth: Option<(u64, f64)>,
    /// Heures depuis le dernier crépuscule (le secours), et mort de l'ombre à cette heure.
    pub since_dusk: u32,
    pub died: bool,
    /// Gain net intégré de l'heure (kJ), par le bilan des flux.
    pub net_kj: f64,
    /// Variation du contenu de chaleur (kJ), par les températures.
    pub heat_kj: f64,
}

#[derive(Debug, Clone)]
struct Body {
    layers: Layers,
    dead: bool,
    created_tick: u64,
    last_tick: u64,
    prev_elevation: f64,
    night_hours: u32,
    since_dusk: u32,
    /// Activité de l'heure d'avant, et si ce sommeil se passe au feu (FB-0).
    prev_activity: Activity,
    sleep_fire: bool,
    /// La marche jusqu'au foyer est faite cette nuit (FB-0 : une fois par nuit).
    walked_tonight: bool,
}

/// L'ombre thermique de toute la population.
#[derive(Debug, Clone)]
pub struct HeatShadow {
    pub config: ShadowConfig,
    bodies: BTreeMap<u64, Body>,
    neutral: BTreeMap<(u64, u64), Layers>,
    /// Lectures de nuit de la dernière heure (le banc les vide).
    pub readings: Vec<NightReading>,
    /// Heures des corps de la dernière heure (le banc les vide).
    pub hours: Vec<HourRecord>,
}

fn frame(lived: &Lived) -> (Frame, f64) {
    let area = body_area_m2(lived.mass_kg);
    (Frame { mass_kg: lived.mass_kg, area_m2: area }, lived.bmr_day * 1.163 / 24.0)
}

/// L'exposition d'une heure, telle que l'écrivent les ombres à couches de FRD.
pub fn exposure(lived: &Lived, activity: Activity, roofed: bool) -> Exposure {
    let (frame, _) = frame(lived);
    let sleeping = activity == Activity::Sleeping;
    let air = lived.air_c;
    let cloud = if lived.rain { 1.0 } else { CLOUD };
    let mut around = Surroundings {
        sky_view: if sleeping { 0.6 } else { 0.5 },
        sky_c: sky_temp_c(air, clear_sky_emissivity_swinbank(air), cloud),
        contact: if sleeping { 0.175 } else { 0.0 },
        ground_effusivity: EFFUSIVITY,
        solar_w_m2: clear_sky_solar_w_m2(lived.sun_elevation_deg, 0.7, 0.2) * (1.0 - cloud),
        ..Surroundings::air(air)
    };
    if roofed {
        around = around.sheltered(air);
        around.solar_w_m2 = 0.0;
    }
    // kcal/h → W : × 1,163.
    let activity_w_m2 = f64::from(energy::activity_factor(activity)) * lived.bmr_day / 24.0 * 1.163 / frame.area_m2;
    let walk_ms = if activity == Activity::Walking { WALK_MS } else { 0.0 };
    Exposure { air_c: air, wind_ms: lived.wind_ms, walk_ms, activity_w_m2, extra_insulation: 0.0, radiant_w_m2: 0.0, around, shiver_scale: 1.0 }
}

/// Avance une copie du corps (public pour les essais en fonction pure) sur des heures successives (air de chaque heure donné),
/// par pas de 10 min.
pub fn project(start: &Layers, lived: &Lived, activity: Activity, roofed: bool, airs: &[(f64, f64)], cap: f64) -> Outcome {
    let (frame, basal_w) = frame(lived);
    let mut b = start.clone();
    let h0 = b.heat_content_j(frame);
    let mut out = Outcome { rectal_min: b.rectal(), ..Outcome::default() };
    for &(air_c, elevation) in airs {
        let l = Lived { air_c, sun_elevation_deg: elevation, ..*lived };
        let e = exposure(&l, activity, roofed);
        for _ in 0..6 {
            let hb = b.minutes(&e, frame, basal_w, cap, 10);
            out.production_kj += hb.production_w * 600.0 / 1000.0;
            out.rectal_min = out.rectal_min.min(b.rectal());
        }
        out.hours += 1;
    }
    out.rectal_end = b.rectal();
    out.heat_kj = (b.heat_content_j(frame) - h0) / 1000.0;
    out
}

impl HeatShadow {
    pub fn new(config: ShadowConfig) -> Self {
        Self { config, bodies: BTreeMap::new(), neutral: BTreeMap::new(), readings: Vec::new(), hours: Vec::new() }
    }

    /// Le corps à l'équilibre neutre de cette masse et de ce métabolisme (mis en cache).
    fn neutral_of(&mut self, frame: Frame, basal_w: f64) -> Layers {
        self.neutral
            .entry((frame.mass_kg.to_bits(), basal_w.to_bits()))
            .or_insert_with(|| Layers::neutral(frame, basal_w))
            .clone()
    }

    /// Le corps d'un humain, s'il en a un.
    pub fn body(&self, agent: u64) -> Option<&Layers> {
        self.bodies.get(&agent).map(|b| &b.layers)
    }

    /// Une heure vécue par un humain. `future` donne, pour `k` heures plus tard, l'air
    /// au même endroit et l'élévation du soleil (pour l'horizon « jusqu'à l'aube »).
    pub fn hour(&mut self, agent: u64, tick: u64, lived: Lived, future: impl Fn(u64) -> (f64, f64)) {
        let (frame, basal_w) = frame(&lived);
        let cap = self.config.shiver_cap;
        if !self.bodies.contains_key(&agent) {
            let layers = self.neutral_of(frame, basal_w);
            self.bodies.insert(
                agent,
                Body {
                    layers,
                    dead: false,
                    created_tick: tick,
                    last_tick: tick,
                    prev_elevation: lived.sun_elevation_deg,
                    night_hours: 0,
                    since_dusk: 0,
                    prev_activity: lived.activity,
                    sleep_fire: false,
                    walked_tonight: false,
                },
            );
        }
        let night = lived.sun_elevation_deg < 0.0;
        let dusk = {
            let b = &self.bodies[&agent];
            b.prev_elevation >= 0.0 && night
        };
        if dusk && self.config.rescue_at_dusk {
            let layers = self.neutral_of(frame, basal_w);
            let b = self.bodies.get_mut(&agent).expect("créé plus haut");
            b.layers.t = layers.t;
            b.layers.set_core = layers.set_core;
            b.layers.set_skin = layers.set_skin;
            b.dead = false;
        }
        let b = self.bodies.get_mut(&agent).expect("créé plus haut");
        b.last_tick = tick;
        b.prev_elevation = lived.sun_elevation_deg;
        b.night_hours = if night { b.night_hours + 1 } else { 0 };
        b.since_dusk = if dusk { 0 } else { b.since_dusk + 1 };
        if dusk {
            b.walked_tonight = false;
        }
        if b.dead {
            return;
        }
        // Lecture de nuit, sur l'état du début de l'heure.
        if self.config.night_readings && night && lived.adult && tick >= b.created_tick + 24 {
            let lying = lived.activity == Activity::Sleeping;
            let one = [(lived.air_c, lived.sun_elevation_deg)];
            let lie = project(&b.layers, &lived, Activity::Sleeping, lived.roofed, &one, cap);
            let rise = project(&b.layers, &lived, Activity::Walking, false, &one, cap);
            let dawn = (b.night_hours == DAWN_PROBE_NIGHT_HOUR).then(|| {
                let mut airs = vec![(lived.air_c, lived.sun_elevation_deg)];
                for k in 1..DAWN_MAX_H {
                    let (air, elev) = future(k);
                    if elev >= 0.0 {
                        break;
                    }
                    airs.push((air, elev));
                }
                (
                    project(&b.layers, &lived, Activity::Sleeping, lived.roofed, &airs, cap),
                    project(&b.layers, &lived, Activity::Walking, false, &airs, cap),
                )
            });
            self.readings.push(NightReading {
                agent,
                tick,
                rectal0: b.layers.rectal(),
                air_c: lived.air_c,
                lying,
                roofed: lived.roofed,
                lie,
                rise,
                dawn,
            });
        }
        // L'heure vécue ; le feu du foyer chauffe qui dort ou s'abrite à portée (FRD-feu-1).
        let mut e = exposure(&lived, lived.activity, lived.roofed);
        let at_fire = match (self.config.fire, lived.hearth) {
            (Some(f), Some((_, d))) => {
                d <= f.reach_tiles
                    && (matches!(lived.activity, Activity::Sleeping | Activity::Sheltering) || (f.awake && night))
            }
            _ => false,
        };
        let mut at_fire = at_fire;
        if let (Some(f), Some((_, d))) = (self.config.fire, lived.hearth) {
            let sleeping = lived.activity == Activity::Sleeping;
            let was_sleeping = b.prev_activity == Activity::Sleeping;
            // Dormir au feu : au début du sommeil, marcher jusqu'au foyer s'il est à portée de marche.
            let goes_to_sleep = f.sleep_at_fire && sleeping && !was_sleeping;
            let sits_up = f.stay_at_fire_night && night && !sleeping;
            if (goes_to_sleep || sits_up) && !b.walked_tonight {
                let walk_min = d * cairn_core::scale::TILE_METERS / WALK_MS / 60.0;
                b.sleep_fire = walk_min <= MAX_WALK_TO_FIRE_MIN;
                b.walked_tonight = b.sleep_fire;
                if b.sleep_fire && d > f.reach_tiles {
                    let walk = exposure(&Lived { activity: Activity::Walking, roofed: false, ..lived }, Activity::Walking, false);
                    b.layers.minutes(&walk, frame, basal_w, cap, walk_min.ceil() as usize);
                }
            }
            if f.sleep_at_fire && sleeping && b.walked_tonight && b.sleep_fire {
                at_fire = true;
            }
            // Se réchauffer au réveil : une heure assise au feu, insérée avant l'heure vécue.
            if f.warm_after_wake && was_sleeping && !sleeping {
                let mut warm = exposure(&Lived { activity: Activity::Idle, roofed: false, ..lived }, Activity::Idle, false);
                warm.radiant_w_m2 = f.w_m2;
                b.layers.hour(&warm, frame, basal_w, cap);
            }
        }
        b.prev_activity = lived.activity;
        if at_fire {
            e.radiant_w_m2 = self.config.fire.map_or(0.0, |f| f.w_m2);
        }
        // Rester au feu jusqu'au jour : la nuit, qui ne dort pas est assis au foyer à 0,5 m (rejoint une fois par nuit).
        let mut activity = lived.activity;
        if let Some(f) = self.config.fire
            && f.stay_at_fire_night
            && night
            && lived.hearth.is_some()
            && lived.activity != Activity::Sleeping
            && b.walked_tonight
            && b.sleep_fire
        {
            activity = Activity::Idle;
            e = exposure(&Lived { activity, roofed: false, ..lived }, activity, false);
            e.radiant_w_m2 = 4.0 * f.w_m2;
            at_fire = true;
        }
        if lived.fire_w_m2 > 0.0 {
            e.radiant_w_m2 = e.radiant_w_m2.max(lived.fire_w_m2);
            at_fire = true;
        }
        let rectal_before = b.layers.rectal();
        let h0 = b.layers.heat_content_j(frame);
        let hb = b.layers.hour(&e, frame, basal_w, cap);
        let rectal = b.layers.rectal();
        let died = !b.dead && rectal < SHADOW_DEATH_C;
        b.dead = self.config.freeze_dead && rectal < SHADOW_DEATH_C;
        self.hours.push(HourRecord {
            agent,
            tick,
            adult: lived.adult,
            air_c: lived.air_c,
            activity,
            rectal,
            hourly_drop: rectal_before - rectal,
            mean_skin: b.layers.mean_skin(),
            legs_core: [11, 12, 14, 15].iter().map(|&i| b.layers.core(i)).sum::<f64>() / 4.0,
            at_fire,
            hearth: lived.hearth,
            since_dusk: b.since_dusk,
            died,
            net_kj: hb.net_w * 3.6,
            heat_kj: (b.layers.heat_content_j(frame) - h0) / 1000.0,
        });
    }

    /// Fin de l'heure : oublie les humains qui n'ont pas vécu cette heure (morts).
    pub fn end_hour(&mut self, tick: u64) {
        self.bodies.retain(|_, b| b.last_tick == tick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AgentId, Physiology, Position, scenario};
    use cairn_core::TICKS_PER_DAY;

    #[allow(clippy::type_complexity)]
    fn state(sim: &crate::sim::Sim) -> (Vec<(u64, u64, u64, u32, u32, u32)>, Vec<(u64, u64)>, Vec<(u64, u64)>) {
        let mut agents: Vec<_> = sim
            .agents
            .query::<(&AgentId, &Position, &Physiology)>()
            .iter()
            .map(|(_, (id, p, ph))| (id.0, p.x.to_bits(), p.y.to_bits(), ph.hunger.to_bits(), ph.health.to_bits(), ph.cold.to_bits()))
            .collect();
        agents.sort();
        let deaths = sim.deaths.iter().map(|d| (d.tick, d.agent.0)).collect();
        let births = sim.births.iter().map(|b| (b.tick, b.child.0)).collect();
        (agents, deaths, births)
    }

    /// P0 (SOM-1) : l'ombre n'est qu'une observation. Même scène, avec et sans ombre :
    /// mêmes humains au bit près, mêmes morts, mêmes naissances ; et l'ombre suit la
    /// population (elle oublie les morts, elle prend les nouveau-nés).
    /// `cargo test --release -p cairn-sim --lib heat_shadow::tests::l_ombre_ne_touche_a_rien -- --ignored`
    #[test]
    #[ignore = "30 jours de la scène froide (~1 min en release)"]
    fn l_ombre_ne_touche_a_rien() {
        let days = 30;
        let run = |shadow: bool| {
            let (mut sim, _, _) = scenario::reference(42, true, 135);
            // FRD-feu-1 : le feu donné aux deux runs, pour que le bras avec feu soit exercé.
            scenario::grant_techs(&mut sim, &["fire_mastery"]);
            if shadow {
                sim.heat_shadows.push(HeatShadow::new(ShadowConfig { shiver_cap: 1.5, rescue_at_dusk: true, night_readings: true, freeze_dead: true, fire: None }));
                let fire = Some(ShadowFire { w_m2: 26.0, reach_tiles: 250.0, awake: false, warm_after_wake: false, sleep_at_fire: false, stay_at_fire_night: false });
                sim.heat_shadows.push(HeatShadow::new(ShadowConfig { shiver_cap: 1.5, rescue_at_dusk: true, night_readings: false, freeze_dead: true, fire }));
            }
            let mut readings = 0usize;
            let mut heated = 0usize;
            for _ in 0..days * TICKS_PER_DAY {
                sim.step();
                for s in sim.heat_shadows.iter_mut() {
                    heated += s.hours.iter().filter(|h| h.at_fire).count();
                    readings += s.readings.len();
                    s.readings.clear();
                    s.hours.clear();
                }
            }
            (state(&sim), readings + 1_000_000 * heated, sim)
        };
        let (a, _, _) = run(false);
        let (b, counts, sim) = run(true);
        let (readings, heated) = (counts % 1_000_000, counts / 1_000_000);
        println!("heures chauffées par le feu {heated}");
        assert!(heated > 0, "le bras avec feu n'a chauffé personne");
        assert_eq!(a, b, "l'ombre a changé la simulation");
        println!("morts {} · naissances {} · lectures {readings}", a.1.len(), a.2.len());
        assert!(readings > 0, "aucune lecture de nuit");
        let shadow = sim.heat_shadows.first().expect("ombre");
        for (id, ..) in &b.0 {
            assert!(shadow.body(*id).is_some(), "humain {id} sans corps d'ombre");
        }
        assert_eq!(shadow.bodies.len(), b.0.len(), "l'ombre garde des morts");
    }

    fn adult(air_c: f64, wind_ms: f64) -> Lived {
        Lived {
            air_c,
            wind_ms,
            rain: false,
            sun_elevation_deg: -30.0,
            roofed: false,
            activity: Activity::Sleeping,
            mass_kg: 70.0,
            bmr_day: 1700.0,
            adult: true,
            hearth: None,
            fire_w_m2: 0.0,
        }
    }

    /// P2 (SOM-1), en fonction pure : rester couché contre se lever et marcher, une heure,
    /// depuis un corps couché à découvert depuis 4 h (départ chaud) ou refroidi jusqu'à
    /// 35 °C de rectale (départ froid), selon l'air et le vent, plafond 1,5.
    /// `cargo test --release -p cairn-sim --lib heat_shadow::tests::rester_couche_ou_se_lever -- --ignored --nocapture`
    #[test]
    #[ignore = "mesure (affiche le tableau de P2)"]
    fn rester_couche_ou_se_lever() {
        let cap = 1.5;
        for wind in [0.1, 2.0, 5.0] {
            for air in [15.0, 5.0, 0.0, -5.0, -15.0] {
                let lived = adult(air, wind);
                let frame = Frame { mass_kg: 70.0, area_m2: body_area_m2(70.0) };
                let basal = 1700.0 * 1.163 / 24.0;
                let neutral = Layers::neutral(frame, basal);
                // Départ chaud : 4 h couché à découvert dans cet air.
                let mut warm = neutral.clone();
                for _ in 0..4 {
                    warm.hour(&exposure(&lived, Activity::Sleeping, false), frame, basal, cap);
                }
                // Départ froid : couché à −10 °C jusqu'à 35 °C de rectale.
                let mut cold = neutral.clone();
                let cool = adult(-10.0, 0.1);
                let mut guard = 0;
                while cold.rectal() > 35.0 && guard < 24 * 6 {
                    cold.minutes(&exposure(&cool, Activity::Sleeping, false), frame, basal, cap, 10);
                    guard += 1;
                }
                for (label, start) in [("chaud", &warm), ("froid", &cold)] {
                    let one = [(air, -30.0)];
                    let lie = project(start, &lived, Activity::Sleeping, false, &one, cap);
                    let rise = project(start, &lived, Activity::Walking, false, &one, cap);
                    println!(
                        "vent {wind:>3} · air {air:>5} · {label} (rectale {:.2}) · couché {:>6.0} kJ, min {:.2}, fin {:.2} · marche {:>6.0} kJ, min {:.2}, fin {:.2} · écart {:>5.0} kJ · surcoût de production {:>4.0} kJ",
                        start.rectal(),
                        lie.heat_kj, lie.rectal_min, lie.rectal_end,
                        rise.heat_kj, rise.rectal_min, rise.rectal_end,
                        lie.heat_kj - rise.heat_kj,
                        rise.production_kj - lie.production_kj
                    );
                }
            }
        }
    }

    /// Diagnostic : marcher nu une heure depuis un corps neutre, selon l'air (air calme).
    /// Référence : à effort modéré, la rectale ne dépend pas de l'air entre ~5 et 30 °C
    /// (Nielsen 1938, « zone prescriptive »).
    #[test]
    #[ignore = "diagnostic"]
    fn marcher_nu_depuis_la_neutralite() {
        let frame = Frame { mass_kg: 70.0, area_m2: body_area_m2(70.0) };
        let basal = 1700.0 * 1.163 / 24.0;
        for air in [30.0, 25.0, 20.0, 15.0, 10.0, 5.0] {
            let lived = Lived { activity: Activity::Walking, ..adult(air, 0.1) };
            let mut b = Layers::neutral(frame, basal);
            let e = exposure(&lived, Activity::Walking, false);
            let mut line = String::new();
            for m in 0..6 {
                b.minutes(&e, frame, basal, 1.5, 10);
                line += &format!(" {}′ {:.2}", (m + 1) * 10, b.rectal());
            }
            let cores: Vec<String> = (0..crate::layers::SEG).map(|i| format!("{:.1}", b.core(i))).collect();
            let skins: Vec<String> = (0..crate::layers::SEG).map(|i| format!("{:.1}", b.skin(i))).collect();
            println!("air {air} : rectale{line}\n  noyaux {}\n  peaux  {}", cores.join(" "), skins.join(" "));
        }
    }

    /// Contre-lecture de P2 : départ commun (neutralité + 1 h couché à l'air de l'essai),
    /// trois options (couché, assis sur place, marche), horizons 1-8 h, trois corps ;
    /// rectale (bassin), noyau de la tête, sang central : minimum et fin d'horizon.
    /// `cargo test --release -p cairn-sim --lib heat_shadow::tests::couche_assis_marche -- --ignored --nocapture`
    #[test]
    #[ignore = "mesure"]
    fn couche_assis_marche() {
        let cap = 1.5;
        for mass in [50.0, 70.0, 85.0] {
            let bmr_day = 1700.0 * (mass / 70.0f64).powf(0.75);
            for air in [15.0, 5.0, 0.0, -5.0, -15.0] {
                let lived = Lived { mass_kg: mass, bmr_day, ..adult(air, 0.1) };
                let frame = Frame { mass_kg: mass, area_m2: body_area_m2(mass) };
                let basal = bmr_day * 1.163 / 24.0;
                let mut start = Layers::neutral(frame, basal);
                start.hour(&exposure(&lived, Activity::Sleeping, false), frame, basal, cap);
                for (label, act) in [("couché", Activity::Sleeping), ("assis", Activity::Idle), ("marche", Activity::Walking)] {
                    let e = exposure(&lived, act, false);
                    let mut b = start.clone();
                    let (mut r_min, mut h_min, mut c_min) = (b.rectal(), b.core(0), b.central_blood());
                    let mut line = String::new();
                    for step in 1..=48 {
                        b.minutes(&e, frame, basal, cap, 10);
                        r_min = r_min.min(b.rectal());
                        h_min = h_min.min(b.core(0));
                        c_min = c_min.min(b.central_blood());
                        if [6, 12, 24, 48].contains(&step) {
                            line += &format!(
                                " | {}h bassin {:.2}/{:.2} tête {:.2}/{:.2} sang {:.2}",
                                step / 6, r_min, b.rectal(), h_min, b.core(0), c_min
                            );
                        }
                    }
                    println!(
                        "{mass} kg · air {air:>4} · départ bassin {:.2} tête {:.2} · {label:<6}{line}",
                        start.rectal(),
                        start.core(0)
                    );
                }
            }
        }
    }

    /// Diagnostic : pourquoi assis refroidit tant plus que couché ? Un facteur à la fois,
    /// 2 h à +5 °C depuis la neutralité, 70 kg, plafond 1,5.
    #[test]
    #[ignore = "diagnostic"]
    fn couche_contre_assis_un_facteur() {
        let frame = Frame { mass_kg: 70.0, area_m2: body_area_m2(70.0) };
        let basal = 1700.0 * 1.163 / 24.0;
        let lived = adult(5.0, 0.1);
        let lie = exposure(&lived, Activity::Sleeping, false);
        let sit = exposure(&lived, Activity::Idle, false);
        let mut variants: Vec<(&str, Exposure)> = vec![("couché", lie), ("assis", sit)];
        variants.push(("assis, métabolisme du couché", Exposure { activity_w_m2: lie.activity_w_m2, ..sit }));
        variants.push(("couché, métabolisme de l'assis", Exposure { activity_w_m2: sit.activity_w_m2, ..lie }));
        variants.push(("couché sans contact", Exposure { around: Surroundings { contact: 0.0, ..lie.around }, ..lie }));
        variants.push(("assis, ciel du couché", Exposure { around: Surroundings { sky_view: 0.6, ..sit.around }, ..sit }));
        for (label, e) in variants {
            let mut b = Layers::neutral(frame, basal);
            let mut last = None;
            for _ in 0..2 {
                last = Some(b.hour(&e, frame, basal, 1.5));
            }
            let hb = last.expect("deux heures");
            println!(
                "{label:<32} rectale {:.2} tête {:.2} peau {:.1} · frisson {:.0} W/m² · sèche {:.0} · sol {:.0} · prod {:.0} W · net {:.0} W · act {:.0} W/m²",
                b.rectal(), b.core(0), b.mean_skin(), hb.shiver_w_m2, hb.dry_loss_w_m2, hb.contact_loss_w_m2, hb.production_w, hb.net_w, e.activity_w_m2
            );
        }
    }

    /// Contre-lecture de SOM-1, point 1 : à +10 °C sous le ciel nocturne, le Δ (couché − levé,
    /// rectale en fin d'heure) dépend-il de l'état de départ (neutre contre couché 3 h) ?
    #[test]
    #[ignore = "mesure"]
    fn delta_selon_le_depart() {
        let frame = Frame { mass_kg: 70.0, area_m2: body_area_m2(70.0) };
        let basal = 1700.0 * 1.163 / 24.0;
        for air in [6.0, 10.0, 14.0] {
            let lived = adult(air, 0.1);
            let neutral = Layers::neutral(frame, basal);
            let mut lain = neutral.clone();
            for _ in 0..3 {
                lain.hour(&exposure(&lived, Activity::Sleeping, false), frame, basal, 1.5);
            }
            for (label, start) in [("neutre", &neutral), ("couché 3 h", &lain)] {
                let one = [(air, -30.0)];
                let lie = project(start, &lived, Activity::Sleeping, false, &one, 1.5);
                let rise = project(start, &lived, Activity::Walking, false, &one, 1.5);
                println!("air {air} · départ {label} (rectale {:.2}) · Δ {:.2} · couché {:.2} · levé {:.2}", start.rectal(), lie.rectal_end - rise.rectal_end, lie.rectal_end, rise.rectal_end);
            }
        }
    }

    /// FRD-t : le transitoire du lever séparé en deux parts. Même départ (couché 3 h nu sous
    /// le ciel à l'air de l'essai), puis une heure de marche soit à 22 °C (part « afterdrop »,
    /// comparable à Giesbrecht), soit dans l'air de l'essai (le reste : part « air froid »).
    #[test]
    fn transitoire_decompose() {
        let frame = Frame { mass_kg: 70.0, area_m2: body_area_m2(70.0) };
        let basal = 1700.0 * 1.163 / 24.0;
        for air in [6.0, 10.0, 14.0] {
            let lived = adult(air, 0.1);
            let mut lain = Layers::neutral(frame, basal);
            for _ in 0..3 {
                lain.hour(&exposure(&lived, Activity::Sleeping, false), frame, basal, 1.5);
            }
            let r0 = lain.rectal();
            let warm = project(&lain, &lived, Activity::Walking, false, &[(22.0, -30.0)], 1.5);
            let cold = project(&lain, &lived, Activity::Walking, false, &[(air, -30.0)], 1.5);
            let lie = project(&lain, &lived, Activity::Sleeping, false, &[(air, -30.0)], 1.5);
            println!(
                "air {air} · rectale au lever {r0:.2} · peau moyenne {:.1} · marche 22 °C : min {:.2} (afterdrop {:.2}), fin {:.2} · marche {air} °C : fin {:.2} (part air froid {:.2}) · couché : fin {:.2}",
                lain.mean_skin(),
                warm.rectal_min,
                r0 - warm.rectal_min,
                warm.rectal_end,
                cold.rectal_end,
                warm.rectal_end - cold.rectal_end,
                lie.rectal_end
            );
        }
    }
    /// FRD-t, pré-mortem points 2 et 3 : les mêmes courbes comparées au même instant
    /// (départ neutre contre départ couché 3 h, marche dans l'air de l'essai), avec et sans
    /// le débit de sang que le travail et le frisson ajoutent au noyau des membres.
    #[test]
    fn transitoire_meme_instant_et_debit_des_membres() {
        let frame = Frame { mass_kg: 70.0, area_m2: body_area_m2(70.0) };
        let basal = 1700.0 * 1.163 / 24.0;
        for off in [false, true] {
            crate::layers::NO_LIMB_WORK_FLOW.with(|f| f.set(off));
            for air in [6.0, 10.0, 14.0] {
                let lived = adult(air, 0.1);
                let neutral = Layers::neutral(frame, basal);
                let mut lain = neutral.clone();
                for _ in 0..3 {
                    lain.hour(&exposure(&lived, Activity::Sleeping, false), frame, basal, 1.5);
                }
                let here = [(air, -30.0)];
                let from_n = project(&neutral, &lived, Activity::Walking, false, &here, 1.5);
                let from_l = project(&lain, &lived, Activity::Walking, false, &here, 1.5);
                let warm = project(&lain, &lived, Activity::Walking, false, &[(22.0, -30.0)], 1.5);
                println!(
                    "débit retiré {off} · air {air} · neutre {:.2} → fin {:.2} (Δ {:+.2}) · couché 3 h {:.2} → min {:.2}, fin {:.2} (Δ {:+.2}) · écart de départ à 1 h {:.2} · à 22 °C : min {:.2} (afterdrop {:.2}), fin {:.2}",
                    neutral.rectal(), from_n.rectal_end, from_n.rectal_end - neutral.rectal(),
                    lain.rectal(), from_l.rectal_min, from_l.rectal_end, from_l.rectal_end - lain.rectal(),
                    (from_n.rectal_end - neutral.rectal()) - (from_l.rectal_end - lain.rectal()),
                    warm.rectal_min, lain.rectal() - warm.rectal_min, warm.rectal_end
                );
            }
        }
        crate::layers::NO_LIMB_WORK_FLOW.with(|f| f.set(false));
    }
    /// FRD-feu-0 : le bois (kg/h) qui garde un dormeur nu à 36,5 °C de rectale après 10 h,
    /// selon l'air, la distance, un feu ou deux, aux deux bouts de PCI · χ · part projetée.
    #[test]
    #[ignore = "mesure"]
    fn feu_bois_pour_tenir_la_nuit() {
        let frame = Frame { mass_kg: 70.0, area_m2: body_area_m2(70.0) };
        let basal = 1700.0 * 1.163 / 24.0;
        let night = |air: f64, fire_w_m2: f64| {
            let lived = adult(air, 0.1);
            let mut e = exposure(&lived, Activity::Sleeping, false);
            e.radiant_w_m2 = fire_w_m2;
            let mut b = Layers::neutral(frame, basal);
            for _ in 0..10 {
                b.hour(&e, frame, basal, 1.5);
            }
            b.rectal()
        };
        for air in [0.0, 5.0] {
            println!("air {air} · sans feu : rectale {:.2}", night(air, 0.0));
            for (end, lhv, chi, fp) in [("bas", 13.0, 0.15, 0.2), ("haut", 16.0, 0.41, 0.3)] {
                for fires in [1.0, 2.0] {
                    for d in [0.5, 1.0, 1.5] {
                        let flux = |kg: f64| fires * crate::thermal::campfire_w_m2(kg, lhv, chi, d, fp);
                        let (mut lo, mut hi) = (0.0, 100.0);
                        if night(air, flux(hi)) < 36.5 {
                            println!("  bout {end} · {fires} feu(x) · {d} m : > 100 kg/h");
                            continue;
                        }
                        for _ in 0..30 {
                            let mid = 0.5 * (lo + hi);
                            if night(air, flux(mid)) >= 36.5 { hi = mid } else { lo = mid }
                        }
                        println!("  bout {end} · {fires} feu(x) · {d} m : {hi:.2} kg/h ({:.1} W/m² absorbés)", flux(hi));
                    }
                }
            }
        }
    }
    /// FRD-feu-1, contre-lecture point 6 : le flux absorbé (W/m²) qui garde un dormeur nu à
    /// 36,5 °C de rectale après 10 h et 14 h, de 0 à −15 °C.
    #[test]
    #[ignore = "mesure"]
    fn feu_flux_pour_tenir_la_nuit_froide() {
        let frame = Frame { mass_kg: 70.0, area_m2: body_area_m2(70.0) };
        let basal = 1700.0 * 1.163 / 24.0;
        for hours in [10, 14] {
            for air in [0.0, -5.0, -10.0, -15.0] {
                let night = |w: f64| {
                    let mut e = exposure(&adult(air, 0.1), Activity::Sleeping, false);
                    e.radiant_w_m2 = w;
                    let mut b = Layers::neutral(frame, basal);
                    for _ in 0..hours {
                        b.hour(&e, frame, basal, 1.5);
                    }
                    b.rectal()
                };
                let (mut lo, mut hi) = (0.0, 400.0);
                for _ in 0..25 {
                    let mid = 0.5 * (lo + hi);
                    if night(mid) >= 36.5 { hi = mid } else { lo = mid }
                }
                let kg = hi / crate::thermal::campfire_w_m2(1.0, 16.0, 0.41, 1.0, 0.3);
                println!("{hours} h · air {air} · sans feu {:.2} · flux {hi:.1} W/m² · bois au bout haut à 1 m {kg:.2} kg/h", night(0.0));
            }
        }
    }
    /// FRD-w : le bilan d'énergie du transitoire. Couché 3 h nu sous le ciel à 10 °C, puis
    /// marche : froid stocké dans les noyaux des membres au lever, et ce que le tronc
    /// (noyaux de la tête, du cou, du thorax, du dos, du bassin) perd pendant qu'ils se
    /// réchauffent.
    #[test]
    #[ignore = "mesure"]
    fn transitoire_bilan_d_energie() {
        let frame = Frame { mass_kg: 70.0, area_m2: body_area_m2(70.0) };
        let basal = 1700.0 * 1.163 / 24.0;
        const LIMBS: [usize; 12] = [5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
        const TRUNK: [usize; 5] = [0, 1, 2, 3, 4];
        for air in [6.0, 10.0, 14.0] {
            let lived = adult(air, 0.1);
            let neutral = Layers::neutral(frame, basal);
            let mut b = neutral.clone();
            for _ in 0..3 {
                b.hour(&exposure(&lived, Activity::Sleeping, false), frame, basal, 1.5);
            }
            let limb_def = (neutral.cores_heat_j(frame, &LIMBS) - b.cores_heat_j(frame, &LIMBS)) / 1000.0;
            let trunk_def = (neutral.cores_heat_j(frame, &TRUNK) - b.cores_heat_j(frame, &TRUNK)) / 1000.0;
            let (l0, t0, r0) = (b.cores_heat_j(frame, &LIMBS), b.cores_heat_j(frame, &TRUNK), b.rectal());
            println!(
                "air {air} · au lever : déficit des noyaux des membres {limb_def:.0} kJ, du tronc {trunk_def:.0} kJ · cuisse {:.1} jambe {:.1} bras {:.1} °C",
                b.core(11), b.core(12), b.core(6)
            );
            let e = exposure(&lived, Activity::Walking, false);
            for m in [10, 10, 10, 30] {
                b.minutes(&e, frame, basal, 1.5, m);
                println!(
                    "   marche : membres {:+.0} kJ, tronc {:+.0} kJ, rectale {:+.2} · cuisse {:.1} jambe {:.1}",
                    (b.cores_heat_j(frame, &LIMBS) - l0) / 1000.0,
                    (b.cores_heat_j(frame, &TRUNK) - t0) / 1000.0,
                    b.rectal() - r0,
                    b.core(11),
                    b.core(12)
                );
            }
        }
    }
}
