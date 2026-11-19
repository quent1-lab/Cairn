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

use std::f64::consts::TAU;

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
        let shift = PRC_GAIN * light.clamp(0.0, 1.0) * (TAU * self.psi / 24.0).sin();
        self.psi = (self.psi + 24.0 / INTRINSIC_PERIOD_H + shift).rem_euclid(24.0);
    }

    /// Le processus C, de −1 (au minimum de température : on dort le plus
    /// facilement, on se réveille le plus difficilement) à +1 douze heures plus tard.
    pub fn c(&self) -> f64 {
        -(TAU * self.psi / 24.0).cos()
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
            self.s *= (-1.0 / TAU_SLEEP_H).exp();
        } else {
            self.s = 1.0 - (1.0 - self.s) * (-1.0 / TAU_WAKE_H).exp();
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
    #[ignore]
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
    #[ignore]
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
}
