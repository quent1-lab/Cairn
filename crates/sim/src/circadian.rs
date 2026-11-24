//! SOM-a — l'horloge circadienne et la pression de sommeil (**non branché**).
//!
//! Le modèle à deux processus (Borbély 1982 ; Daan, Beersma & Borbély 1984,
//! constantes via Skeldon et al. 2014) : une **pression de sommeil** S qui monte
//! à l'éveil et descend en dormant, et une **horloge** dont la phase module les
//! seuils d'endormissement et de réveil. L'horloge n'est pas calée sur une heure :
//! elle tourne à sa période propre (24,18 h, Czeisler et al. 1999) et la lumière
//! reçue les yeux ouverts la décale, selon une courbe de réponse dont le pivot est
//! le minimum de température centrale (Khalsa et al. 2003). Sources :
//! `docs/domaines/humain/corps/SOURCES.md`, « Horloge circadienne » et « Horaire du
//! sommeil » ; chantier `SOM.md`.

use cairn_core::Portable;

use std::f64::consts::TAU;
use cairn_core::SimTime;

/// Période propre de l'horloge humaine (h) : Czeisler et al. 1999.
pub const INTRINSIC_PERIOD_H: f64 = 24.18;
/// Décalage de phase par heure de pleine lumière au sommet de la courbe de
/// réponse (h/h) : Khalsa et al. 2003, 5,02 h crête à creux pour 6,7 h de
/// lumière vive, avec une courbe sinusoïdale (forme choisie) : 2,51 / 5,87.
pub const PRC_GAIN: f64 = 0.43;
/// Constantes de temps de la pression de sommeil (h) : montée à l'éveil,
/// descente en dormant (Daan, Beersma & Borbély 1984).
pub const TAU_WAKE_H: f64 = 18.2;
pub const TAU_SLEEP_H: f64 = 4.2;
/// Seuil bas moyen (réveil) et amplitude circadienne des seuils (Daan 1984).
pub const H_LOW: f64 = 0.17;
pub const CIRCADIAN_AMPLITUDE: f64 = 0.10;
/// Seuil haut moyen (endormissement) : 0,35 à 0,85 selon les ajustements de
/// Daan 1984 ; milieu de la plage.
pub const H_HIGH: f64 = 0.60;

/// L'horloge : la phase ψ, en heures depuis le minimum de température centrale
/// (0 ≤ ψ < 24).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clock {
    pub psi: f64,
}

impl Clock {
    /// Une heure : la phase avance de 24/τ, plus le décalage dû à la lumière
    /// reçue (`light`, 0 à 1, les yeux ouverts) : après le minimum (ψ < 12), la
    /// lumière avance l'horloge ; avant (ψ > 12), elle la retarde.
    pub fn hour(&mut self, light: f64) {
        let shift = PRC_GAIN * light.clamp(0.0, 1.0) * (TAU * self.psi / 24.0).sin_p();
        self.psi = (self.psi + 24.0 / INTRINSIC_PERIOD_H + shift).rem_euclid(24.0);
    }

    /// Le processus C, de −1 (au minimum de température : on dort le plus
    /// facilement, on se réveille le plus difficilement) à +1 douze heures plus tard.
    pub fn c(&self) -> f64 {
        -(TAU * self.psi / 24.0).cos_p()
    }
}

/// La pression de sommeil S (0 à 1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pressure {
    pub s: f64,
}

impl Pressure {
    /// Une heure, éveillé ou endormi.
    pub fn hour(&mut self, asleep: bool) {
        if asleep {
            self.s *= (-1.0 / TAU_SLEEP_H).exp_p();
        } else {
            self.s = 1.0 - (1.0 - self.s) * (-1.0 / TAU_WAKE_H).exp_p();
        }
    }

    /// On s'endort quand S atteint le seuil haut modulé par l'horloge.
    pub fn falls_asleep(&self, clock: &Clock, h_high: f64) -> bool {
        self.s >= h_high + CIRCADIAN_AMPLITUDE * clock.c()
    }

    /// On se réveille quand S retombe au seuil bas modulé par l'horloge.
    pub fn wakes(&self, clock: &Clock) -> bool {
        self.s <= H_LOW + CIRCADIAN_AMPLITUDE * clock.c()
    }
}

/// L'oscillateur de Kronauer-Forger (Forger, Jewett & Kronauer 1999, constantes
/// du code ouvert du laboratoire, `SOURCES.md`) : x suit la température centrale
/// (son minimum marque le minimum de température), xc lui est complémentaire, n
/// est la part des photorécepteurs utilisés.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Forger {
    pub x: f64,
    pub xc: f64,
    pub n: f64,
}

/// Constantes de Forger 1999.
const F_TAUX: f64 = 24.2;
const F_MU: f64 = 0.23;
const F_G: f64 = 33.75;
const F_ALPHA0: f64 = 0.05;
const F_BETA: f64 = 0.0075;
const F_P: f64 = 0.5;
const F_I0: f64 = 9500.0;
const F_K: f64 = 0.55;
/// Du minimum de température au début de la mélatonine (h).
pub const CBT_TO_DLMO_H: f64 = 7.0;

impl Default for Forger {
    /// L'état à minuit d'un horaire 16 h de jour, 8 h de nuit (code du laboratoire).
    fn default() -> Self {
        Self { x: -0.0843259, xc: -1.09607546, n: 0.45584306 }
    }
}

impl Forger {
    fn derive(s: [f64; 3], lux: f64) -> [f64; 3] {
        let [x, xc, n] = s;
        let alpha = F_ALPHA0 * (lux.max(0.0) / F_I0).powf_p(F_P);
        let b = F_G * (1.0 - n) * alpha * (1.0 - 0.4 * x) * (1.0 - 0.4 * xc);
        let mu_term = F_MU * (xc - 4.0 / 3.0 * xc.powi_p(3));
        let taux_term = (24.0 / (0.99669 * F_TAUX)).powi_p(2) + F_K * b;
        [
            std::f64::consts::PI / 12.0 * (xc + b),
            std::f64::consts::PI / 12.0 * (mu_term - x * taux_term),
            60.0 * (alpha * (1.0 - n) - F_BETA * n),
        ]
    }

    /// Une heure sous `lux` (Runge-Kutta d'ordre 4, pas de 3 min).
    pub fn hour(&mut self, lux: f64) {
        let h = 0.05;
        let mut s = [self.x, self.xc, self.n];
        for _ in 0..20 {
            let k1 = Self::derive(s, lux);
            let at = |k: [f64; 3], f: f64| [s[0] + f * k[0], s[1] + f * k[1], s[2] + f * k[2]];
            let k2 = Self::derive(at(k1, h / 2.0), lux);
            let k3 = Self::derive(at(k2, h / 2.0), lux);
            let k4 = Self::derive(at(k3, h), lux);
            for i in 0..3 {
                s[i] += h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
            }
        }
        [self.x, self.xc, self.n] = s;
    }

    /// Le processus C pour les seuils de Borbély : x, borné à ±1.
    pub fn c(&self) -> f64 {
        self.x.clamp(-1.0, 1.0)
    }
}

/// Éclairement extérieur (lux) selon la hauteur du soleil, par ciel clair : **choix**
/// borné par la physique (SOM.md, étape 2b). Le jour : le direct de `thermal`
/// (1353·0,7^(AM^0,678) W/m²) projeté à l'horizontale, + 20 % de diffus, × 110 lm/W,
/// et au moins ~400 lux tant que le soleil est levé ; le crépuscule : de ~400 lux au
/// coucher à ~3 lux à −6°, en exponentielle ; la nuit, 0.
pub fn outdoor_lux(elevation_deg: f64) -> f64 {
    if elevation_deg > 0.0 {
        let sin_h = elevation_deg.to_radians().sin_p();
        let direct = 1353.0 * 0.7f64.powf_p((1.0 / sin_h).powf_p(0.678));
        (direct * sin_h * 1.2 * 110.0).max(400.0)
    } else if elevation_deg > -6.0 {
        400.0 * (3.0f64 / 400.0).powf_p(-elevation_deg / 6.0)
    } else {
        0.0
    }
}

/// Le modèle veille-sommeil couplé à l'horloge de Skeldon et al. 2023 (PLoS Comput
/// Biol ; code ouvert du laboratoire de Forger, `SOURCES.md`), pris tel quel :
/// l'horloge de Kronauer (x, xc, n), la pression de sommeil H, et le drive
/// circadien de l'éveil C, polynôme de x et xc ajusté sur des données réelles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skeldon {
    pub x: f64,
    pub xc: f64,
    pub n: f64,
    pub h: f64,
    pub asleep: bool,
    /// Période propre de l'horloge (h) : 24,2 dans Skeldon ; propre à chaque humain
    /// dans le monde (Duffy 2011 : 24,15 ± 0,2 h ; SOM-2).
    pub tau: f64,
}

mod sk {
    pub const MU: f64 = 17.78;
    pub const CHI: f64 = 45.0;
    pub const H0: f64 = 13.0;
    pub const DELTA: f64 = 1.0;
    pub const CA: f64 = 1.72;
    pub const TAUC: f64 = 24.2;
    pub const F: f64 = 0.99669;
    pub const G: f64 = 19.9;
    pub const P: f64 = 0.6;
    pub const K: f64 = 0.55;
    pub const B: f64 = 0.4;
    pub const GAMMA: f64 = 0.23;
    pub const ALPHA0: f64 = 0.16;
    pub const BETA: f64 = 0.013;
    pub const I0: f64 = 9500.0;
    pub const C20: f64 = 0.7896;
    pub const A21: f64 = -0.3912;
    pub const A22: f64 = 0.7583;
    pub const B21: f64 = -0.4442;
    pub const B22: f64 = 0.0250;
    pub const B23: f64 = -0.9647;
}

impl Default for Skeldon {
    /// L'état à minuit d'un horaire 16 h de jour, 8 h de nuit, éveillé (code du laboratoire).
    fn default() -> Self {
        Self { x: 0.23995682, xc: -1.1547196, n: 0.50529415, h: 12.83846474, asleep: false, tau: sk::TAUC }
    }
}

impl Skeldon {
    fn derive(&self, s: [f64; 4], lux: f64) -> [f64; 4] {
        let [x, xc, n, h] = s;
        let awake = if self.asleep { 0.0 } else { 1.0 };
        let light = awake * lux.max(0.0);
        let alpha = sk::ALPHA0 * (light / sk::I0).powf_p(sk::P);
        let b = sk::G * (1.0 - n) * alpha * (1.0 - sk::B * x) * (1.0 - sk::B * xc);
        let kappa = 24.0 / std::f64::consts::TAU;
        [
            (xc + b) / kappa,
            (sk::GAMMA * (xc - 4.0 / 3.0 * xc.powi_p(3)) - x * ((24.0 / (sk::F * self.tau)).powi_p(2) + sk::K * b)) / kappa,
            60.0 * (alpha * (1.0 - n) - sk::BETA * n),
            (-h + awake * sk::MU) / sk::CHI,
        ]
    }

    /// Le drive circadien de l'éveil.
    pub fn c(&self) -> f64 {
        let (x, xc) = (self.x, self.xc);
        sk::C20 + sk::A21 * xc + sk::A22 * x + sk::B21 * xc * xc + sk::B22 * xc * x + sk::B23 * x * x
    }

    /// Une heure sous `lux` (reçus seulement éveillé) : Runge-Kutta 4, pas de 3 min ;
    /// l'état veille-sommeil bascule aux seuils, vérifiés à chaque pas.
    pub fn hour(&mut self, lux: f64) {
        self.integrate(lux, true);
    }

    /// Une heure dont l'état veille-sommeil est **imposé** (l'activité de la
    /// simulation, SOM-2) : Skeldon ne bascule pas seul, il donne H et ses seuils.
    pub fn hour_forced(&mut self, lux: f64, asleep: bool) {
        self.asleep = asleep;
        self.integrate(lux, false);
    }

    /// La somnolence : la position de H dans la bande de Skeldon, 0 au seuil de
    /// réveil, 1 au seuil d'endormissement (Δ = 1). Négative le jour (−0,6 à −1,3),
    /// au-dessus de 1 en dormant.
    pub fn sleepiness(&self) -> f64 {
        (self.h - (sk::H0 - 0.5 * sk::DELTA + sk::CA * self.c())) / sk::DELTA
    }

    /// L'état d'un humain qui a vécu `days` jours sous la lumière naturelle de sa
    /// latitude jusqu'au tick `until`, en dormant quand Skeldon le dit (calage d'un
    /// fondateur ; SOM-2).
    pub fn settled(lat_deg: f64, until: u64, days: u64, tau: f64) -> Self {
        let mut m = Self { tau, ..Self::default() };
        let start = until.saturating_sub(days * cairn_core::TICKS_PER_DAY);
        // L'état du laboratoire est celui de minuit : on part d'un minuit.
        let start = start - start % cairn_core::TICKS_PER_DAY;
        for t in start..until {
            m.hour(outdoor_lux(crate::climate::sun_elevation_deg(lat_deg, SimTime { tick: t })));
        }
        m
    }

    fn integrate(&mut self, lux: f64, switching: bool) {
        let dt = 0.05;
        for _ in 0..20 {
            let s = [self.x, self.xc, self.n, self.h];
            let k1 = self.derive(s, lux);
            let at = |k: [f64; 4], f: f64| [s[0] + f * k[0], s[1] + f * k[1], s[2] + f * k[2], s[3] + f * k[3]];
            let k2 = self.derive(at(k1, dt / 2.0), lux);
            let k3 = self.derive(at(k2, dt / 2.0), lux);
            let k4 = self.derive(at(k3, dt), lux);
            if switching {
                let c = self.c();
                if self.asleep {
                    if self.h <= sk::H0 - 0.5 * sk::DELTA + sk::CA * c {
                        self.asleep = false;
                    }
                } else if self.h >= sk::H0 + 0.5 * sk::DELTA + sk::CA * c {
                    self.asleep = true;
                }
            }
            let mut n = s;
            for i in 0..4 {
                n[i] += dt / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
            }
            [self.x, self.xc, self.n, self.h] = n;
        }
    }
}

/// La période propre de l'horloge d'un humain (h) : tirée de la seed et de son
/// identifiant, selon le sexe (Duffy 2011 : femmes 24,09 ± 0,2 h, hommes 24,19 ± 0,2 h).
pub fn own_period(seed: cairn_core::WorldSeed, id: u64, female: bool) -> f64 {
    let mut rng = cairn_core::Pcg32::new(seed.derive(crate::salt::CLOCK), id);
    let u1 = rng.next_f64().max(1e-12);
    let u2 = rng.next_f64();
    let z = (-2.0 * u1.ln_p()).sqrt() * (TAU * u2).cos_p();
    (if female { 24.09 } else { 24.19 }) + 0.2 * z
}

/// Le modèle d'horloge à deux populations de Hannay, Booth & Forger 2019 (code
/// ouvert du laboratoire, `SOURCES.md`) : une population ventrale qui reçoit la
/// lumière et une dorsale qui ne la reçoit pas, couplées. Lecture seulement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoPop {
    pub rv: f64,
    pub rd: f64,
    pub psiv: f64,
    pub psid: f64,
    pub n: f64,
}

impl Default for TwoPop {
    /// État à minuit d'un horaire 16 h de jour, 8 h de nuit (code du laboratoire).
    fn default() -> Self {
        Self { rv: 0.82423745, rd: 0.82304996, psiv: 1.75233424, psid: 1.863457, n: 0.52318122 }
    }
}

impl TwoPop {
    fn derive(s: [f64; 5], lux: f64) -> [f64; 5] {
        let (tau_v, tau_d, kvv, kdd, kvd, kdv, gamma) = (24.25, 24.0, 0.05, 0.04, 0.05, 0.01, 0.024);
        let (a1, a2, bl, bl2, sigma, g, alpha0, delta, p, i0) =
            (0.440068, 0.159136, 0.06452, -1.38935, 0.0477375, 33.75, 0.05, 0.0075, 1.5, 9325.0);
        let [rv, rd, psiv, psid, n] = s;
        let lp = lux.max(0.0).powf_p(p);
        let alpha = alpha0 * lp / (lp + i0);
        let bhat = g * (1.0 - n) * alpha;
        let light_amp = a1 * 0.5 * bhat * (1.0 - rv.powi_p(4)) * (psiv + bl).cos_p()
            + a2 * 0.5 * bhat * rv * (1.0 - rv.powi_p(8)) * (2.0 * psiv + bl2).cos_p();
        let light_phase = sigma * bhat
            - a1 * bhat * 0.5 * (rv.powi_p(3) + 1.0 / rv) * (psiv + bl).sin_p()
            - a2 * bhat * 0.5 * (1.0 + rv.powi_p(8)) * (2.0 * psiv + bl2).sin_p();
        [
            -gamma * rv + kvv / 2.0 * rv * (1.0 - rv.powi_p(4)) + kdv / 2.0 * rd * (1.0 - rv.powi_p(4)) * (psid - psiv).cos_p() + light_amp,
            -gamma * rd + kdd / 2.0 * rd * (1.0 - rd.powi_p(4)) + kvd / 2.0 * rv * (1.0 - rd.powi_p(4)) * (psid - psiv).cos_p(),
            TAU / tau_v + kdv / 2.0 * rd * (rv.powi_p(3) + 1.0 / rv) * (psid - psiv).sin_p() + light_phase,
            TAU / tau_d - kvd / 2.0 * rv * (rd.powi_p(3) + 1.0 / rd) * (psid - psiv).sin_p(),
            60.0 * (alpha * (1.0 - n) - delta * n),
        ]
    }

    /// Une heure sous `lux` (Runge-Kutta 4, pas de 3 min).
    pub fn hour(&mut self, lux: f64) {
        let h = 0.05;
        let mut s = [self.rv, self.rd, self.psiv, self.psid, self.n];
        for _ in 0..20 {
            let k1 = Self::derive(s, lux);
            let at = |k: [f64; 5], f: f64| std::array::from_fn::<f64, 5, _>(|i| s[i] + f * k[i]);
            let k2 = Self::derive(at(k1, h / 2.0), lux);
            let k3 = Self::derive(at(k2, h / 2.0), lux);
            let k4 = Self::derive(at(k3, h), lux);
            for i in 0..5 {
                s[i] += h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
            }
        }
        [self.rv, self.rd, self.psiv, self.psid, self.n] = s;
    }

    /// Écart de phase ventral − dorsal, en heures (−12 à 12).
    pub fn spread_h(&self) -> f64 {
        let d = (self.psiv - self.psid).rem_euclid(TAU);
        let d = if d > std::f64::consts::PI { d - TAU } else { d };
        d * 24.0 / TAU
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::climate::{daylight, sun_elevation_deg};
    use cairn_core::SimTime;

    /// Un humain seul, `days` jours depuis le jour `start_day` de l'année, à la
    /// latitude `lat` : (jour, heure d'endormissement, heure de réveil, coucher
    /// et lever du soleil), en heures du jour ; les heures de sommeil par jour.
    fn run(lat: f64, start_day: u64, days: u64, h_high: f64) -> Vec<(u64, f64, f64, f64, f64, f64)> {
        let mut clock = Clock { psi: 13.0 };
        let mut p = Pressure { s: 0.3 };
        let mut asleep = false;
        let mut out = Vec::new();
        let (mut onset, mut wake, mut slept) = (f64::NAN, f64::NAN, 0.0);
        for t in start_day * 24..(start_day + days) * 24 {
            let time = SimTime { tick: t };
            let light = f64::from(daylight(sun_elevation_deg(lat, time)));
            clock.hour(if asleep { 0.0 } else { light });
            p.hour(asleep);
            slept += f64::from(u8::from(asleep));
            let h = (t % 24) as f64;
            if asleep && p.wakes(&clock) {
                asleep = false;
                wake = h;
            } else if !asleep && p.falls_asleep(&clock, h_high) {
                asleep = true;
                onset = h;
            }
            if t % 24 == 23 {
                let day = t / 24;
                // Coucher et lever : la lumière passe sous ou au-dessus de 0,5.
                let hours: Vec<f32> = (0..24).map(|k| daylight(sun_elevation_deg(lat, SimTime { tick: day * 24 + k }))).collect();
                let sunrise = hours.iter().position(|&l| l >= 0.5).map_or(f64::NAN, |k| k as f64);
                let sunset = hours.iter().rposition(|&l| l >= 0.5).map_or(f64::NAN, |k| k as f64 + 1.0);
                out.push((day, onset, wake, sunset, sunrise, slept));
                slept = 0.0;
            }
        }
        out
    }

    /// Heure du minimum de température après 60 jours (lecture) :
    /// `cargo test --release -p cairn-sim --lib circadian::tests::minimum -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn minimum() {
        for lat in [20.0, 45.0, 60.0] {
            for (season, day) in [("hiver", 340u64), ("été", 160u64)] {
                let mut clock = Clock { psi: 13.0 };
                let mut p = Pressure { s: 0.3 };
                let mut asleep = false;
                let mut at = Vec::new();
                for t in (day - 60) * 24..day * 24 {
                    let light = f64::from(daylight(sun_elevation_deg(lat, SimTime { tick: t })));
                    let before = clock.psi;
                    clock.hour(if asleep { 0.0 } else { light });
                    p.hour(asleep);
                    if asleep && p.wakes(&clock) {
                        asleep = false;
                    } else if !asleep && p.falls_asleep(&clock, H_HIGH) {
                        asleep = true;
                    }
                    if clock.psi < before {
                        at.push(t % 24);
                    }
                }
                println!("{lat}° {season} : minimum de température vers {:?} h (5 derniers jours)", &at[at.len() - 5..]);
            }
        }
    }

    /// Lecture : `cargo test --release -p cairn-sim --lib circadian::tests::horaires -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn horaires() {
        for h_high in [0.35, 0.60, 0.85] {
            for lat in [20.0, 45.0, 60.0, 70.0] {
                for (season, day) in [("hiver", 340u64), ("été", 160u64)] {
                    let r = run(lat, day - 60, 70, h_high);
                    let last = &r[r.len() - 10..];
                    let onsets: Vec<f64> = last.iter().map(|x| x.1).collect();
                    let spread = onsets.iter().cloned().fold(f64::MIN, f64::max) - onsets.iter().cloned().fold(f64::MAX, f64::min);
                    let (_, onset, wake, sunset, sunrise, _) = last[9];
                    let slept: f64 = last.iter().map(|x| x.5).sum::<f64>() / 10.0;
                    let after_sunset = (onset - sunset).rem_euclid(24.0);
                    let vs_sunrise = ((wake - sunrise + 12.0).rem_euclid(24.0)) - 12.0;
                    println!(
                        "H⁺ {h_high} · {lat}° {season} · coucher du soleil {sunset} h, lever {sunrise} h · endormi {onset} h ({after_sunset:+.0} h après le coucher), réveil {wake} h ({vs_sunrise:+.0} h / lever) · sommeil {slept:.1} h · écart d'endormissement sur 10 j {spread:.0} h"
                    );
                }
            }
        }
    }

    /// Étape 2b, l'horloge de Forger (lecture) :
    /// `cargo test --release -p cairn-sim --lib circadian::tests::horaires_forger -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn horaires_forger() {
        for h_high in [0.35, 0.60, 0.85] {
            for lat in [20.0, 45.0, 60.0] {
                for (season, day) in [("hiver", 340u64), ("été", 160u64)] {
                    let mut clock = Forger::default();
                    let mut p = Pressure { s: 0.3 };
                    let mut asleep = false;
                    let (mut onset, mut wake) = (f64::NAN, f64::NAN);
                    let mut slept = 0.0;
                    let mut x_min = (f64::MAX, 0u64);
                    let mut last = Vec::new();
                    for t in (day - 60) * 24..(day + 10) * 24 {
                        let elev = sun_elevation_deg(lat, SimTime { tick: t });
                        clock.hour(if asleep { 0.0 } else { outdoor_lux(elev) });
                        p.hour(asleep);
                        let h = t % 24;
                        if clock.x < x_min.0 {
                            x_min = (clock.x, h);
                        }
                        let c = clock.c();
                        if asleep && p.s <= H_LOW + CIRCADIAN_AMPLITUDE * c {
                            asleep = false;
                            wake = h as f64;
                        } else if !asleep && p.s >= h_high + CIRCADIAN_AMPLITUDE * c {
                            asleep = true;
                            onset = h as f64;
                        }
                        slept += f64::from(u8::from(asleep));
                        if h == 23 {
                            if t / 24 >= day {
                                last.push((onset, wake, slept, x_min.1));
                            }
                            slept = 0.0;
                            x_min = (f64::MAX, 0);
                        }
                    }
                    let d = (day + 9) * 24;
                    let hours: Vec<f32> = (0..24).map(|k| daylight(sun_elevation_deg(lat, SimTime { tick: d + k }))).collect();
                    let sunrise = hours.iter().position(|&l| l >= 0.5).map_or(f64::NAN, |k| k as f64);
                    let sunset = hours.iter().rposition(|&l| l >= 0.5).map_or(f64::NAN, |k| k as f64 + 1.0);
                    let (onset, wake, _, cbt) = last[last.len() - 1];
                    let slept = last.iter().map(|x| x.2).sum::<f64>() / last.len() as f64;
                    let dlmo = (cbt as f64 - CBT_TO_DLMO_H).rem_euclid(24.0);
                    println!(
                        "H⁺ {h_high} · {lat}° {season} · soleil {sunset}-{sunrise} h · minimum de température {cbt} h, mélatonine {dlmo} h ({:+.0} / coucher) · endormi {onset} h ({:+.0}), réveil {wake} h ({:+.0} / lever) · sommeil {slept:.1} h",
                        ((dlmo - sunset + 12.0).rem_euclid(24.0)) - 12.0,
                        (onset - sunset).rem_euclid(24.0),
                        ((wake - sunrise + 12.0).rem_euclid(24.0)) - 12.0
                    );
                }
            }
        }
    }

    /// Étape 2c, le modèle couplé de Skeldon (lecture) :
    /// `cargo test --release -p cairn-sim --lib circadian::tests::horaires_skeldon -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn horaires_skeldon() {
        for lat in [0.0, 20.0, 45.0, 60.0] {
            for (season, day) in [("hiver", 340u64), ("été", 160u64)] {
                let mut m = Skeldon::default();
                let (mut onset, mut wake) = (f64::NAN, f64::NAN);
                let mut slept = 0.0;
                let mut x_min = (f64::MAX, 0u64);
                let mut last = Vec::new();
                for t in (day - 60) * 24..(day + 10) * 24 {
                    let before = m.asleep;
                    m.hour(outdoor_lux(sun_elevation_deg(lat, SimTime { tick: t })));
                    let h = t % 24;
                    if m.x < x_min.0 {
                        x_min = (m.x, h);
                    }
                    if m.asleep && !before {
                        onset = h as f64;
                    }
                    if !m.asleep && before {
                        wake = h as f64;
                    }
                    slept += f64::from(u8::from(m.asleep));
                    if h == 23 {
                        if t / 24 >= day {
                            last.push((onset, wake, slept, x_min.1));
                        }
                        slept = 0.0;
                        x_min = (f64::MAX, 0);
                    }
                }
                let d = (day + 9) * 24;
                let hours: Vec<f32> = (0..24).map(|k| daylight(sun_elevation_deg(lat, SimTime { tick: d + k }))).collect();
                let sunrise = hours.iter().position(|&l| l >= 0.5).map_or(f64::NAN, |k| k as f64);
                let sunset = hours.iter().rposition(|&l| l >= 0.5).map_or(f64::NAN, |k| k as f64 + 1.0);
                let (onset, wake, _, cbt) = last[last.len() - 1];
                let slept = last.iter().map(|x| x.2).sum::<f64>() / last.len() as f64;
                let dlmo = (cbt as f64 - CBT_TO_DLMO_H).rem_euclid(24.0);
                println!(
                    "{lat}° {season} · soleil {sunset}-{sunrise} h · minimum de température {cbt} h, mélatonine {dlmo} h ({:+.0} / coucher) · endormi {onset} h ({:+.0}), réveil {wake} h ({:+.0} / lever) · sommeil {slept:.1} h",
                    ((dlmo - sunset + 12.0).rem_euclid(24.0)) - 12.0,
                    (onset - sunset).rem_euclid(24.0),
                    ((wake - sunrise + 12.0).rem_euclid(24.0)) - 12.0
                );
            }
        }
    }

    /// Deux populations (lecture) :
    /// `cargo test --release -p cairn-sim --lib circadian::tests::deux_populations -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn deux_populations() {
        for lat in [20.0, 45.0, 60.0] {
            for (season, day) in [("hiver", 340u64), ("été", 160u64)] {
                let mut m = TwoPop::default();
                for t in (day - 90) * 24..day * 24 {
                    // Lumière reçue sans sommeil modélisé : éveillé le jour, yeux fermés la nuit (borne).
                    m.hour(outdoor_lux(sun_elevation_deg(lat, SimTime { tick: t })));
                }
                println!("{lat}° {season} : écart ventral − dorsal {:+.2} h, amplitudes Rv {:.3} Rd {:.3}", m.spread_h(), m.rv, m.rd);
            }
        }
    }

    /// SOM-2, pré-mortem point 1 : la somnolence s (position de H dans la bande de
    /// Skeldon) selon l'heure, Skeldon libre sous la lumière naturelle, 45°.
    #[test]
    #[ignore = "mesure"]
    fn somnolence_selon_l_heure() {
        for (season, day) in [("hiver", 340u64), ("été", 160u64)] {
            let mut m = Skeldon::default();
            for t in (day - 60) * 24..day * 24 {
                m.hour(outdoor_lux(sun_elevation_deg(45.0, SimTime { tick: t })));
            }
            let mut line = String::new();
            for t in day * 24..(day + 1) * 24 {
                m.hour(outdoor_lux(sun_elevation_deg(45.0, SimTime { tick: t })));
                let c = m.c();
                let wake = sk::H0 - 0.5 * sk::DELTA + sk::CA * c;
                let s = (m.h - wake) / sk::DELTA;
                line += &format!(" {}h:{:.1}{}", t % 24, s, if m.asleep { "z" } else { "" });
            }
            println!("{season} 45° · s (z = endormi) :{line}");
        }
    }
}

