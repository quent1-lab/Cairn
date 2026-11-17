//! FRD-a — le bilan de chaleur d'un corps nu, heure par heure (**non branché**).
//!
//! Le modèle à deux compartiments de Gagge (Gagge, Fobelets & Berglund 1986 ;
//! ASHRAE 55-2020, constantes de la mise en œuvre de référence
//! `pythermalcomfort`), réduit au corps nu, plus ce que ce modèle de confort
//! ne sait pas du grand froid (`docs/domaines/humain/corps/SOURCES.md`, § Froid) :
//!
//! - **le frisson tenable est plafonné** : Gagge frissonne sans fatigue,
//!   indéfiniment ; le réel tient 2,5-3,5 × le métabolisme de repos 90-120 min,
//!   ~1,8 × sur 24 h (Haman et al. 2017) ;
//! - **pas de frisson en sommeil profond** (Haskell 1981) ;
//! - **plus de frisson sous ~31 °C centraux** (Haman et al. 2017) ;
//! - **la marche est un vent** : vitesse relative de l'air au moins celle du pas.
//!
//! Le noyau produit (activité + frisson), cède à la peau par conduction des
//! tissus et par le sang ; la peau cède à l'air par convection et rayonnement,
//! et un peu par diffusion de vapeur ; la respiration perd au noyau. Pas de
//! vêtement (FRD-b), pas de feu (FRD-feu) : `extra_insulation` et `radiant`
//! sont les portes qu'ils prendront.

/// Consignes de Gagge : peau et noyau à la neutralité (°C).
pub const SKIN_NEUTRAL_C: f64 = 33.7;
pub const CORE_NEUTRAL_C: f64 = 36.8;
/// Débit sanguin cutané à la neutralité (L/(m²·h)).
const SKIN_FLOW_NEUTRAL: f64 = 6.3;
/// 1 met (W/m²).
pub const MET_W_M2: f64 = 58.2;
/// Sous ce noyau, le frisson s'éteint (Haman et al. 2017 : ~31 °C).
pub const SHIVER_OFF_CORE_C: f64 = 31.0;
/// Frisson tenable en sus du métabolisme de base, en multiples de celui-ci.
/// Fourchette sourcée +1,5 à +2,5 (2,5-3,5 × tenus 90-120 min) ; au-delà de
/// deux heures, rien n'est mesuré. Milieu de la fourchette.
pub const SHIVER_MAX_BMR: f64 = 2.0;

/// L'état thermique d'un corps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thermal {
    /// Température du noyau (°C).
    pub core: f64,
    /// Température moyenne de la peau (°C).
    pub skin: f64,
    /// Débit sanguin cutané (L/(m²·h)).
    pub skin_flow: f64,
}

impl Default for Thermal {
    fn default() -> Self {
        Self { core: CORE_NEUTRAL_C, skin: SKIN_NEUTRAL_C, skin_flow: SKIN_FLOW_NEUTRAL }
    }
}

/// Ce que le corps vit pendant l'heure.
#[derive(Debug, Clone, Copy)]
pub struct Exposure {
    /// Air (°C) ; le rayonnement des parois est pris à la même température.
    pub air_c: f64,
    /// Vent (m/s).
    pub wind_ms: f64,
    /// Vitesse de marche (m/s), 0 à l'arrêt : un vent relatif.
    pub walk_ms: f64,
    /// Production de l'activité, frisson exclu (W/m²).
    pub activity_w_m2: f64,
    /// Métabolisme de base de ce corps (W/m²), l'unité du frisson.
    pub bmr_w_m2: f64,
    /// Sommeil profond : pas de frisson.
    pub asleep: bool,
    /// Isolation ajoutée entre peau et air (m²·K/W) : vêtement, abri (FRD-b).
    pub extra_insulation: f64,
    /// Chaleur rayonnée reçue d'un feu (W/m² de peau) (FRD-feu).
    pub radiant_w_m2: f64,
}

/// Le corps de l'heure : masse (kg) et surface (m²).
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub mass_kg: f64,
    pub area_m2: f64,
}

/// Bilan de l'heure, pour la faim et l'observation.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HourBalance {
    /// Frisson moyen de l'heure (W/m²).
    pub shiver_w_m2: f64,
    /// Perte sèche moyenne de la peau (W/m²).
    pub dry_loss_w_m2: f64,
}

/// Pression de vapeur saturante (kPa) — forme de Gagge.
fn p_sat_kpa(t: f64) -> f64 {
    (18.6686 - 4030.183 / (t + 235.0)).exp() / 7.500615 // torr → kPa
}

impl Thermal {
    /// Une heure, en soixante pas d'une minute. `shiver_max_bmr` : le plafond
    /// du frisson (en sus du BMR) — un paramètre pour tester les deux bouts.
    pub fn hour(&mut self, e: &Exposure, body: Frame, shiver_max_bmr: f64) -> HourBalance {
        const SBC: f64 = 5.6697e-8;
        // Vent relatif : la marche en est un (pythermalcomfort, ISO 7933).
        let v = e.wind_ms.max(e.walk_ms).max(0.1);
        let met = e.activity_w_m2 / MET_W_M2;
        let mut h_c = 3.0f64.max(8.600001 * v.powf(0.53));
        if met > 0.85 {
            h_c = h_c.max(5.66 * (met - 0.85).powf(0.39));
        }
        // Humidité : moitié de la saturation (le monde ne la simule pas).
        let p_air = 0.5 * p_sat_kpa(e.air_c);
        let mut out = HourBalance::default();
        let mut m = e.activity_w_m2;
        let mut e_skin = 0.1 * met;
        for _ in 0..60 {
            let alpha = 0.0417737 + 0.7451833 / (self.skin_flow + 0.585417);
            let h_r = 4.0 * 0.95 * SBC * ((self.skin + e.air_c) / 2.0 + 273.15).powi(3) * 0.73;
            let r_air = 1.0 / (h_r + h_c);
            let dry = (self.skin - e.air_c) / (r_air + e.extra_insulation) - e.radiant_w_m2;
            // Respiration : latente (vapeur, kPa → torr dans la forme de Gagge) et sensible.
            let res = 0.0023 * m * (44.0 - p_air * 7.500615) + 0.0014 * m * (34.0 - e.air_c);
            let core_to_skin = (self.core - self.skin) * (5.28 + 1.163 * self.skin_flow);
            let s_core = m - core_to_skin - res;
            let s_skin = core_to_skin - dry - e_skin;
            // Capacités (Wh/K) : 0,97 Wh/(kg·K).
            let c_skin = 0.97 * alpha * body.mass_kg;
            let c_core = 0.97 * (1.0 - alpha) * body.mass_kg;
            self.skin += s_skin * body.area_m2 / (c_skin * 60.0);
            self.core += s_core * body.area_m2 / (c_core * 60.0);
            // Signaux de régulation.
            let cold_skin = (SKIN_NEUTRAL_C - self.skin).max(0.0);
            let warm_skin = (self.skin - SKIN_NEUTRAL_C).max(0.0);
            let cold_core = (CORE_NEUTRAL_C - self.core).max(0.0);
            let warm_core = (self.core - CORE_NEUTRAL_C).max(0.0);
            let body_mean = alpha * self.skin + (1.0 - alpha) * self.core;
            let neutral_mean = 0.1 * SKIN_NEUTRAL_C + 0.9 * CORE_NEUTRAL_C;
            let warm_body = (body_mean - neutral_mean).max(0.0);
            self.skin_flow = ((SKIN_FLOW_NEUTRAL + 120.0 * warm_core) / (1.0 + 0.5 * cold_skin)).clamp(0.5, 90.0);
            // Évaporation : sueur de régulation (bornée par ce que l'air prend) + diffusion.
            let r_evap = 1.0 / (2.2 * h_c);
            let e_max = ((p_sat_kpa(self.skin) - p_air) * 7.500615 / r_evap).max(0.0);
            let sweat = (0.68 * 170.0 * warm_body * (warm_skin / 10.7).exp()).min(0.68 * 500.0);
            let w_max = 0.38 * v.powf(-0.29);
            let wet = (0.06 + 0.94 * if e_max > 0.0 { sweat / e_max } else { 1.0 }).min(w_max);
            e_skin = if e_max > 0.0 { (wet * e_max).max(0.06 * e_max) } else { 0.0 };
            // Frisson : la loi de Gagge, plafonnée, éteinte en sommeil profond et sous 31 °C.
            let shiver = if e.asleep || self.core < SHIVER_OFF_CORE_C {
                0.0
            } else {
                (19.4 * cold_skin * cold_core).min(shiver_max_bmr * e.bmr_w_m2)
            };
            m = e.activity_w_m2 + shiver;
            out.shiver_w_m2 += shiver / 60.0;
            out.dry_loss_w_m2 += dry / 60.0;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: Frame = Frame { mass_kg: 70.0, area_m2: 1.8 };
    /// BMR d'un adulte de 70 kg : ~0,8 met.
    const BMR: f64 = 0.8 * MET_W_M2;
    /// Les deux bouts de la fourchette sourcée du frisson tenable.
    const ENDS: [f64; 2] = [1.5, 2.5];

    fn rest(air_c: f64) -> Exposure {
        Exposure {
            air_c,
            wind_ms: 0.1,
            walk_ms: 0.0,
            activity_w_m2: MET_W_M2,
            bmr_w_m2: BMR,
            asleep: false,
            extra_insulation: 0.0,
            radiant_w_m2: 0.0,
        }
    }

    /// Heures jusqu'à ce que le noyau passe sous `stop` (None : pas en `max_h`).
    fn hours_to(e: Exposure, stop: f64, cap: f64, max_h: u32) -> Option<u32> {
        let mut t = Thermal::default();
        (1..=max_h).find(|_| {
            t.hour(&e, BODY, cap);
            t.core < stop
        })
    }

    #[test]
    fn a_la_neutralite_le_corps_nu_ne_derive_pas() {
        // Neutralité d'un corps nu au repos : ~28 °C (26-32, sources).
        for cap in ENDS {
            let mut t = Thermal::default();
            let mut shiver = 0.0;
            for _ in 0..24 {
                shiver += t.hour(&rest(29.0), BODY, cap).shiver_w_m2;
            }
            assert!((t.core - CORE_NEUTRAL_C).abs() < 0.3, "noyau {:.2}", t.core);
            assert!(shiver < 1.0, "pas de frisson à 29 °C ({shiver:.1})");
        }
    }

    #[test]
    fn a_7_5_degres_le_frisson_de_24_h_est_celui_mesure() {
        // Haman et al. 2017 : 24 h à 7,5 °C, ~1,8 × le métabolisme de repos.
        for cap in ENDS {
            let mut t = Thermal::default();
            let mut last = HourBalance::default();
            for _ in 0..24 {
                last = t.hour(&rest(7.5), BODY, cap);
            }
            let ratio = (MET_W_M2 + last.shiver_w_m2) / MET_W_M2;
            assert!((1.4..=2.4).contains(&ratio), "métabolisme / repos {ratio:.2}");
            assert!(t.core > 35.5, "le froid modéré se tient : noyau {:.2}", t.core);
        }
    }

    #[test]
    fn huit_heures_a_3_degres_coutent_moins_de_deux_degres() {
        // Hammel et al. 1959 : témoins à peine couverts, 8 h à ~3 °C, rectale −0,8 °C.
        for cap in ENDS {
            let mut t = Thermal::default();
            for _ in 0..8 {
                t.hour(&rest(3.0), BODY, cap);
            }
            let drop = CORE_NEUTRAL_C - t.core;
            assert!(drop < 2.0, "chute {drop:.2} °C (plafond {cap})");
        }
    }

    #[test]
    fn a_moins_20_un_corps_nu_au_repos_tient_des_heures_pas_des_jours() {
        // Tikuisis 1995 : 2,5 h jusqu'à 30 °C centraux, prédiction dite spéculative.
        // L'ordre de grandeur : entre la moitié et six fois. Le modèle d'avant FRD
        // tuait en 36 h.
        for cap in ENDS {
            let h = hours_to(rest(-20.0), 30.0, cap, 48).expect("le noyau doit tomber sous 30 °C");
            assert!((1..=15).contains(&h), "{h} h (plafond {cap})");
        }
    }

    #[test]
    fn sans_plafond_gagge_ne_refroidit_jamais() {
        // Le témoin du plafond : le frisson de Gagge, illimité, tient −20 °C deux
        // jours (ce que le test précédent refuse).
        assert_eq!(hours_to(rest(-20.0), 30.0, 100.0, 48), None);
    }

    #[test]
    fn la_marche_rechauffe_et_le_sommeil_expose() {
        for cap in ENDS {
            let walk = Exposure { activity_w_m2: 2.4 * MET_W_M2, walk_ms: 1.2, ..rest(-5.0) };
            assert_eq!(hours_to(walk, 35.0, cap, 8), None, "en marche, −5 °C se tient 8 h");
            let asleep = Exposure { activity_w_m2: BMR, asleep: true, ..rest(0.0) };
            let awake = rest(0.0);
            let (hs, ha) = (hours_to(asleep, 35.0, cap, 24), hours_to(awake, 35.0, cap, 24));
            assert!(hs.is_some_and(|s| ha.is_none_or(|a| s < a)), "dormir nu à 0 °C refroidit plus vite ({hs:?} contre {ha:?})");
        }
    }

    #[test]
    fn le_vent_refroidit() {
        let calm = hours_to(rest(-10.0), 35.0, 2.0, 24);
        let windy = hours_to(Exposure { wind_ms: 5.0, ..rest(-10.0) }, 35.0, 2.0, 24);
        assert!(windy.is_some_and(|w| calm.is_none_or(|c| w < c)), "{windy:?} contre {calm:?}");
    }
}
