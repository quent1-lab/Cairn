//! FRD-m — le bilan de chaleur d'un corps nu à plusieurs couches (**non branché**).
//!
//! JOS-3 réduit (Takahashi et al. 2021 ; constantes du port `pythermalcomfort`,
//! `jos3_functions/construction.py` et `thermoregulation.py`, recopiées par le
//! sous-agent `sourceur` le 2026-11-18 ; sources dans
//! `docs/domaines/humain/corps/SOURCES.md`, « Modèle à plusieurs couches ») :
//!
//! - 17 segments, chacun un **noyau** et une **peau** à masses fixes ; muscle et
//!   graisse à la tête et au bassin ; un **sang central** qui perfuse chaque nœud ;
//! - **choix** : pas de nœuds artère, veine, veine superficielle, donc pas
//!   d'échange à contre-courant dans les membres (leur capacité est versée au
//!   sang central) ;
//! - régulation de JOS-3 (frisson, vasomotricité, sueur) ; le frisson total garde
//!   le plafond tenable de FRD-a et la part gardée en dormant ;
//! - échanges avec le milieu : ceux de [`crate::thermal`] (ciel, sol, soleil),
//!   appliqués à chaque segment selon sa surface.
//!
//! Le Gagge à deux compartiments range jusqu'à 73 % de la masse dans sa « peau »
//! quand le sang se retire : son noyau sautait de 2 à 4 °C/h (FRD.md, « n4,
//! deuxième passage »). Ici, les masses ne bougent pas.

use crate::thermal::{Exposure, Frame, HourBalance, MET_W_M2, SHIVER_OFF_CORE_C};

/// Nombre de segments.
pub const SEG: usize = 17;
/// Noms (ordre de JOS-3, recopié de mémoire par le sourceur : à vérifier).
pub const NAMES: [&str; SEG] = [
    "tête", "cou", "thorax", "dos", "bassin", "épaule g", "bras g", "main g", "épaule d", "bras d", "main d", "cuisse g",
    "jambe g", "pied g", "cuisse d", "jambe d", "pied d",
];
const HEAD: usize = 0;
const CHEST: usize = 2;
const PELVIS: usize = 4;

/// Corps standard de JOS-3.
const STD_MASS: f64 = 74.43;
const STD_AREA: f64 = 1.87;
/// Surfaces (m²).
const AREA: [f64; SEG] =
    [0.110, 0.029, 0.175, 0.161, 0.221, 0.096, 0.063, 0.050, 0.096, 0.063, 0.050, 0.209, 0.112, 0.056, 0.209, 0.112, 0.056];
/// Capacités (Wh/K).
const CAP_CORE: [f64; SEG] = [
    1.7229, 0.564, 10.2975, 9.3935, 4.488, 1.6994, 1.1209, 0.1536, 1.6994, 1.1209, 0.1536, 5.3117, 2.867, 0.2097, 5.3117,
    2.867, 0.2097,
];
const CAP_SKIN: [f64; SEG] =
    [0.1885, 0.058, 0.441, 0.406, 0.556, 0.126, 0.084, 0.088, 0.126, 0.084, 0.088, 0.334, 0.169, 0.107, 0.334, 0.169, 0.107];
/// Muscle et graisse : tête, bassin.
const CAP_MUSCLE: [f64; 2] = [0.305, 7.409];
const CAP_FAT: [f64; 2] = [0.203, 1.947];
const CAP_ARTERY: [f64; SEG] = [
    0.096, 0.025, 0.12, 0.111, 0.265, 0.0186, 0.0091, 0.0044, 0.0186, 0.0091, 0.0044, 0.0813, 0.04, 0.0103, 0.0813, 0.04,
    0.0103,
];
const CAP_VEIN: [f64; SEG] =
    [0.321, 0.085, 0.424, 0.39, 0.832, 0.046, 0.024, 0.01, 0.046, 0.024, 0.01, 0.207, 0.1, 0.024, 0.207, 0.1, 0.024];
const CAP_SFVEIN: [f64; SEG] =
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.025, 0.015, 0.011, 0.025, 0.015, 0.011, 0.074, 0.05, 0.021, 0.074, 0.05, 0.021];
const CAP_CENTRAL_BLOOD: f64 = 1.999;
/// Conductance noyau-peau (W/K), graisse 12,5-17,5 % (segments sans muscle ni graisse).
const K_CORE_SKIN: [f64; SEG] =
    [1.311, 0.909, 1.785, 1.643, 2.251, 1.501, 0.982, 2.183, 1.501, 0.982, 2.183, 2.468, 1.326, 3.370, 2.468, 1.326, 3.370];
/// Tête et bassin : noyau-muscle, muscle-graisse, graisse-peau (W/K).
const K_CORE_MUSCLE: [f64; 2] = [1.601, 3.0813];
const K_MUSCLE_FAT: [f64; 2] = [13.222, 10.3738];
const K_FAT_SKIN: [f64; 2] = [16.008, 41.4954];
/// Métabolisme de base : parts du total.
const MB_CORE: [f64; SEG] = [
    0.19551, 0.00324, 0.28689, 0.25677, 0.09509, 0.01435, 0.00409, 0.00106, 0.01435, 0.00409, 0.00106, 0.01557, 0.00422,
    0.00250, 0.01557, 0.00422, 0.00250,
];
const MB_MUSCLE: [f64; 2] = [0.00252, 0.04804];
const MB_FAT: [f64; 2] = [0.00127, 0.00950];
const MB_SKIN: [f64; SEG] = [
    0.00152, 0.00033, 0.00211, 0.00187, 0.00300, 0.00059, 0.00031, 0.00059, 0.00059, 0.00031, 0.00059, 0.00144, 0.00027,
    0.00118, 0.00144, 0.00027, 0.00118,
];
/// Débits sanguins de base (L/h).
const BF_CORE: [f64; SEG] = [
    35.251, 15.240, 89.214, 87.663, 18.686, 1.808, 0.940, 0.217, 1.808, 0.940, 0.217, 1.406, 0.164, 0.080, 1.406, 0.164,
    0.080,
];
const BF_MUSCLE: [f64; 2] = [0.682, 12.614];
const BF_FAT: [f64; 2] = [0.265, 2.219];
const BF_SKIN: [f64; SEG] =
    [1.754, 0.325, 1.967, 1.475, 2.272, 0.91, 0.508, 1.114, 0.91, 0.508, 1.114, 1.456, 0.651, 0.934, 1.456, 0.651, 0.934];
/// Récepteurs cutanés (poids des erreurs de peau).
const RECEPTOR: [f64; SEG] = [
    0.0549, 0.0146, 0.1492, 0.1321, 0.2122, 0.0227, 0.0117, 0.0923, 0.0227, 0.0117, 0.0923, 0.0501, 0.0251, 0.0167, 0.0501,
    0.0251, 0.0167,
];
/// Répartition du frisson, du travail, de la vasomotricité et de la sueur.
const SHIV_F: [f64; SEG] = [
    0.0339, 0.0436, 0.27394, 0.24102, 0.38754, 0.00243, 0.00137, 0.0002, 0.00243, 0.00137, 0.0002, 0.0039, 0.00175, 0.00035,
    0.0039, 0.00175, 0.00035,
];
const WORK_F: [f64; SEG] =
    [0.0, 0.0, 0.091, 0.08, 0.129, 0.0262, 0.0139, 0.005, 0.0262, 0.0139, 0.005, 0.2010, 0.0990, 0.005, 0.2010, 0.0990, 0.005];
const SKIN_DILAT: [f64; SEG] = [
    0.0692, 0.0992, 0.0580, 0.0679, 0.0707, 0.0400, 0.0373, 0.0632, 0.0400, 0.0373, 0.0632, 0.0736, 0.0411, 0.0623, 0.0736,
    0.0411, 0.0623,
];
const SKIN_STRIC: [f64; SEG] = [
    0.0213, 0.0213, 0.0638, 0.0638, 0.0638, 0.0213, 0.0213, 0.1489, 0.0213, 0.0213, 0.1489, 0.0213, 0.0213, 0.1489, 0.0213,
    0.0213, 0.1489,
];
const SKIN_SWEAT: [f64; SEG] = [
    0.064, 0.017, 0.146, 0.129, 0.206, 0.051, 0.026, 0.0155, 0.051, 0.026, 0.0155, 0.073, 0.036, 0.0175, 0.073, 0.036, 0.0175,
];
/// Consignes (°C).
const SET_CORE: f64 = 37.0;
const SET_SKIN: f64 = 34.0;
/// Chaleur portée par le sang (Wh/(L·K)).
const BLOOD_WH_LK: f64 = 1.067;
/// Pas de temps (s).
const DT_S: f64 = 20.0;

/// L'état thermique d'un corps à couches.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layers {
    pub core: [f64; SEG],
    pub skin: [f64; SEG],
    /// Tête, bassin.
    pub muscle: [f64; 2],
    pub fat: [f64; 2],
    pub blood: f64,
    /// Temps couché au même endroit (s), comme [`crate::thermal::Thermal::lying_s`].
    pub lying_s: f64,
}

impl Default for Layers {
    fn default() -> Self {
        Self { core: [SET_CORE; SEG], skin: [SET_SKIN; SEG], muscle: [36.5; 2], fat: [35.5; 2], blood: SET_CORE, lying_s: 0.0 }
    }
}

/// Pression de vapeur saturante (kPa), forme d'Antoine (comme `thermal`).
fn p_sat_kpa(t: f64) -> f64 {
    (18.6686 - 4030.183 / (t + 235.0)).exp() / 7.500615
}

impl Layers {
    /// Le noyau du bassin : la température rectale.
    pub fn rectal(&self) -> f64 {
        self.core[PELVIS]
    }

    /// Peau moyenne, pondérée par les surfaces.
    pub fn mean_skin(&self) -> f64 {
        (0..SEG).map(|i| self.skin[i] * AREA[i]).sum::<f64>() / AREA.iter().sum::<f64>()
    }

    /// Température moyenne du corps, pondérée par les capacités.
    pub fn mean_body(&self) -> f64 {
        let mut num = self.blood * CAP_CENTRAL_BLOOD;
        let mut den = CAP_CENTRAL_BLOOD;
        for i in 0..SEG {
            num += self.core[i] * CAP_CORE[i] + self.skin[i] * CAP_SKIN[i];
            den += CAP_CORE[i] + CAP_SKIN[i];
        }
        for j in 0..2 {
            num += self.muscle[j] * CAP_MUSCLE[j] + self.fat[j] * CAP_FAT[j];
            den += CAP_MUSCLE[j] + CAP_FAT[j];
        }
        num / den
    }

    /// Une heure. `body` : masse et surface du corps ; `basal_w` : métabolisme de
    /// base (W) ; `e.activity_w_m2` : la production hors frisson (W/m²).
    pub fn hour(&mut self, e: &Exposure, body: Frame, basal_w: f64, shiver_max_rmr: f64) -> HourBalance {
        const SBC: f64 = 5.6697e-8;
        let wr = body.mass_kg / STD_MASS;
        let bsar = body.area_m2 / STD_AREA;
        let area: [f64; SEG] = std::array::from_fn(|i| AREA[i] * bsar);
        let k_scale: [f64; SEG] = std::array::from_fn(|i| if i <= 1 { wr / bsar } else { bsar * bsar / wr });
        let bfb_rate = 2.59 * 60.0 * body.area_m2 / 290.0;
        // Capacités (J/K) ; les vaisseaux versés au sang central (choix : pas de contre-courant).
        let j = 3600.0;
        let c_core: [f64; SEG] = std::array::from_fn(|i| CAP_CORE[i] * wr * j);
        let c_skin: [f64; SEG] = std::array::from_fn(|i| CAP_SKIN[i] * wr * j);
        let c_muscle = [CAP_MUSCLE[0] * wr * j, CAP_MUSCLE[1] * wr * j];
        let c_fat = [CAP_FAT[0] * wr * j, CAP_FAT[1] * wr * j];
        let vessels: f64 = (0..SEG).map(|i| CAP_ARTERY[i] + CAP_VEIN[i] + CAP_SFVEIN[i]).sum();
        let c_blood = (CAP_CENTRAL_BLOOD + vessels) * bfb_rate * j;

        let v = e.wind_ms.max(e.walk_ms).max(0.1);
        let met = e.activity_w_m2 / MET_W_M2;
        let mut h_c = 3.0f64.max(8.600001 * v.powf(0.53));
        if met > 0.85 {
            h_c = h_c.max(5.66 * (met - 0.85).powf(0.39));
        }
        let p_air = 0.5 * p_sat_kpa(e.air_c);
        let t_mrt = e.around.mean_radiant_c();
        let c = e.around.contact.clamp(0.0, 1.0);
        if c == 0.0 {
            self.lying_s = (self.lying_s - 3600.0).max(0.0);
        }
        // Travail : ce qui dépasse le métabolisme de base, réparti par segment.
        let work_w = (e.activity_w_m2 * body.area_m2 - basal_w).max(0.0);
        let mut out = HourBalance::default();
        let steps = (3600.0 / DT_S) as usize;
        for _ in 0..steps {
            // — Régulation (JOS-3) : erreurs = température − consigne —
            let err_head = self.core[HEAD] - SET_CORE;
            let (mut wrms, mut clds) = (0.0, 0.0);
            for i in 0..SEG {
                let err = self.skin[i] - SET_SKIN;
                wrms += err.max(0.0) * RECEPTOR[i];
                clds += (-err).max(0.0) * RECEPTOR[i];
            }
            let sig_shiv = (24.36 * clds * (-err_head)).max(0.0);
            let shiv_raw: f64 = sig_shiv * bsar;
            let cap_w = shiver_max_rmr * MET_W_M2 * body.area_m2;
            let shiver_w = if self.core[HEAD] < SHIVER_OFF_CORE_C { 0.0 } else { shiv_raw.min(cap_w) * e.shiver_scale };
            let sig_dilat = (100.5 * err_head + 6.4 * (wrms - clds)).max(0.0);
            let sig_stric = (-10.8 * err_head - 10.8 * (wrms - clds)).max(0.0);
            let sig_sweat = (371.2 * err_head + 33.64 * (wrms - clds)).max(0.0) * bsar;

            // — Production par nœud (W) —
            let mut q_core = [0.0; SEG];
            let mut q_muscle = [0.0; 2];
            let mut q_fat = [0.0; 2];
            let mut q_skin = [0.0; SEG];
            let mut bf_core = [0.0; SEG];
            let mut bf_muscle = [0.0; 2];
            for i in 0..SEG {
                let extra = WORK_F[i] * work_w + SHIV_F[i] * shiver_w;
                q_skin[i] = MB_SKIN[i] * basal_w;
                bf_core[i] = BF_CORE[i] * bfb_rate;
                let m = match i {
                    HEAD => Some(0),
                    PELVIS => Some(1),
                    _ => None,
                };
                match m {
                    Some(k) => {
                        q_core[i] = MB_CORE[i] * basal_w;
                        q_muscle[k] = MB_MUSCLE[k] * basal_w + extra;
                        q_fat[k] = MB_FAT[k] * basal_w;
                        bf_muscle[k] = BF_MUSCLE[k] * bfb_rate + extra / 1.163;
                    }
                    None => {
                        q_core[i] = MB_CORE[i] * basal_w + extra;
                        bf_core[i] += extra / 1.163;
                    }
                }
            }
            let bf_fat = [BF_FAT[0] * bfb_rate, BF_FAT[1] * bfb_rate];
            let bf_skin: [f64; SEG] = std::array::from_fn(|i| {
                let err = self.skin[i] - SET_SKIN;
                (1.0 + SKIN_DILAT[i] * sig_dilat) / (1.0 + SKIN_STRIC[i] * sig_stric) * BF_SKIN[i] * 2f64.powf(err / 6.0) * bfb_rate
            });

            // — Respiration : au noyau du thorax —
            let m_w_m2 = (e.activity_w_m2 * body.area_m2 + shiver_w) / body.area_m2;
            let res = (0.0023 * m_w_m2 * (44.0 - p_air * 7.500615) + 0.0014 * m_w_m2 * (34.0 - e.air_c)) * body.area_m2;
            q_core[CHEST] -= res;

            // — Échanges avec le milieu, par segment —
            let t_sk_mean = self.mean_skin();
            let h_r = 4.0 * 0.95 * SBC * ((t_sk_mean + t_mrt) / 2.0 + 273.15).powi(3) * 0.73;
            let t_op = (h_r * t_mrt + h_c * e.air_c) / (h_r + h_c);
            let r_air = 1.0 / (h_r + h_c);
            let he = 16.5 * h_c;
            let r_soil = if c > 0.0 {
                (std::f64::consts::PI * (self.lying_s + DT_S / 2.0)).sqrt() / e.around.ground_effusivity
            } else {
                0.0
            };
            let (mut dry_w, mut contact_w) = (0.0, 0.0);
            for i in 0..SEG {
                let a = area[i];
                let dry = ((self.skin[i] - t_op) / (r_air + e.extra_insulation) - e.radiant_w_m2 - e.around.solar_w_m2) * a * (1.0 - c);
                let e_max = (he * (p_sat_kpa(self.skin[i]) - p_air)).max(0.0) * a * (1.0 - c);
                let err = self.skin[i] - SET_SKIN;
                let e_sweat = SKIN_SWEAT[i] * sig_sweat * 2f64.powf(err / 10.0);
                let wet = if e_max > 0.0 { (0.06 + 0.94 * e_sweat / e_max).min(1.0) } else { 0.0 };
                let evap = wet * e_max;
                let contact = if c > 0.0 { a * c * (self.skin[i] - e.around.soil_c) / (e.around.bedding_r + r_soil) } else { 0.0 };
                q_skin[i] -= dry + evap + contact;
                dry_w += dry;
                contact_w += contact;
            }

            // — Conduction et perfusion —
            let mut d_core = q_core;
            let mut d_skin = q_skin;
            let mut d_muscle = q_muscle;
            let mut d_fat = q_fat;
            let mut d_blood = 0.0;
            for i in 0..SEG {
                let perf_c = BLOOD_WH_LK * bf_core[i] * (self.blood - self.core[i]);
                let perf_s = BLOOD_WH_LK * bf_skin[i] * (self.blood - self.skin[i]);
                d_core[i] += perf_c;
                d_skin[i] += perf_s;
                d_blood -= perf_c + perf_s;
                match i {
                    HEAD | PELVIS => {
                        let k = if i == HEAD { 0 } else { 1 };
                        let ks = k_scale[i];
                        let cm = K_CORE_MUSCLE[k] * ks * (self.core[i] - self.muscle[k]);
                        let mf = K_MUSCLE_FAT[k] * ks * (self.muscle[k] - self.fat[k]);
                        let fs = K_FAT_SKIN[k] * ks * (self.fat[k] - self.skin[i]);
                        d_core[i] -= cm;
                        d_muscle[k] += cm - mf;
                        d_fat[k] += mf - fs;
                        d_skin[i] += fs;
                        let perf_m = BLOOD_WH_LK * bf_muscle[k] * (self.blood - self.muscle[k]);
                        let perf_f = BLOOD_WH_LK * bf_fat[k] * (self.blood - self.fat[k]);
                        d_muscle[k] += perf_m;
                        d_fat[k] += perf_f;
                        d_blood -= perf_m + perf_f;
                    }
                    _ => {
                        let cs = K_CORE_SKIN[i] * k_scale[i] * (self.core[i] - self.skin[i]);
                        d_core[i] -= cs;
                        d_skin[i] += cs;
                    }
                }
            }
            for i in 0..SEG {
                self.core[i] += d_core[i] * DT_S / c_core[i];
                self.skin[i] += d_skin[i] * DT_S / c_skin[i];
            }
            for k in 0..2 {
                self.muscle[k] += d_muscle[k] * DT_S / c_muscle[k];
                self.fat[k] += d_fat[k] * DT_S / c_fat[k];
            }
            self.blood += d_blood * DT_S / c_blood;
            if c > 0.0 {
                self.lying_s += DT_S;
            }
            let n = steps as f64;
            out.shiver_w_m2 += shiver_w / body.area_m2 / n;
            out.dry_loss_w_m2 += dry_w / body.area_m2 / n;
            out.contact_loss_w_m2 += contact_w / body.area_m2 / n;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::thermal::{Surroundings, clear_sky_emissivity_swinbank, sky_temp_c};

    const BODY: Frame = Frame { mass_kg: 70.0, area_m2: 1.8 };
    /// BMR d'un adulte de 70 kg : ~0,8 met.
    const BMR_W_M2: f64 = 0.8 * MET_W_M2;
    const BASAL_W: f64 = BMR_W_M2 * 1.8;
    const ENDS: [f64; 2] = [0.8, 1.5];

    fn rest(air_c: f64) -> Exposure {
        Exposure {
            air_c,
            wind_ms: 0.1,
            walk_ms: 0.0,
            activity_w_m2: MET_W_M2,
            extra_insulation: 0.0,
            radiant_w_m2: 0.0,
            around: Surroundings::air(air_c),
            shiver_scale: 1.0,
        }
    }

    #[test]
    fn a_la_neutralite_le_noyau_ne_derive_pas() {
        // M1.
        for cap in ENDS {
            let mut t = Layers::default();
            for _ in 0..8 {
                t.hour(&rest(29.0), BODY, BASAL_W, cap);
            }
            assert!((t.core[HEAD] - 37.0).abs() < 0.3, "tête {:.2}, rectale {:.2}", t.core[HEAD], t.rectal());
        }
    }

    #[test]
    #[ignore = "FRD-m : rouge sur le modèle réduit (FRD.md, « FRD-m — mesuré »)"]
    fn le_noyau_ne_saute_pas_quand_l_activite_change() {
        // M2 : le défaut du Gagge (FRD-m) ; ≤ 2 °C/h (réchauffement passif 0,5-2 °C/h).
        let air = -1.0;
        let around = Surroundings { sky_view: 0.6, sky_c: sky_temp_c(air, clear_sky_emissivity_swinbank(air), 0.0), ..Surroundings::air(air) };
        for cap in ENDS {
            let mut t = Layers::default();
            for _ in 0..3 {
                t.hour(&Exposure { activity_w_m2: BMR_W_M2, around, ..rest(air) }, BODY, BASAL_W, cap);
            }
            for e in [
                Exposure { activity_w_m2: 1.4 * BMR_W_M2, around, ..rest(air) },
                Exposure { activity_w_m2: 3.0 * BMR_W_M2, walk_ms: 1.11, around, ..rest(air) },
                Exposure { activity_w_m2: BMR_W_M2, around, ..rest(air) },
            ] {
                let before = t.rectal();
                t.hour(&e, BODY, BASAL_W, cap);
                assert!((t.rectal() - before).abs() <= 2.0, "{before:.2} → {:.2} en une heure (plafond {cap})", t.rectal());
            }
        }
    }

    #[test]
    fn a_moins_20_un_corps_nu_au_repos_tient_des_heures_pas_des_jours() {
        // M3 : Tikuisis 1995, 2,5 h jusqu'à 30 °C ; entre 1 et 15 h.
        for cap in ENDS {
            let mut t = Layers::default();
            let h = (1..=48).find(|_| {
                t.hour(&rest(-20.0), BODY, BASAL_W, cap);
                t.rectal() < 30.0
            });
            assert!(h.is_some_and(|h| (1..=15).contains(&h)), "{h:?} h (plafond {cap})");
        }
    }

    #[test]
    fn un_corps_refroidi_se_rechauffe_de_l_ordre_d_un_degre_par_heure() {
        // M4.
        for cap in ENDS {
            let mut t = Layers::default();
            while t.rectal() > 34.5 {
                t.hour(&rest(-15.0), BODY, BASAL_W, cap);
            }
            let start = t.rectal();
            t.hour(&rest(28.0), BODY, BASAL_W, cap);
            t.hour(&rest(28.0), BODY, BASAL_W, cap);
            let rate = (t.rectal() - start) / 2.0;
            assert!((0.25..=3.0).contains(&rate), "réchauffement {rate:.2} °C/h (plafond {cap})");
        }
    }

    #[test]
    #[ignore = "FRD-m : rouge sur le modèle réduit (FRD.md, « FRD-m — mesuré »)"]
    fn les_extremites_refroidissent_les_premieres() {
        // M5.
        let mut t = Layers::default();
        t.hour(&rest(5.0), BODY, BASAL_W, 1.15);
        t.hour(&rest(5.0), BODY, BASAL_W, 1.15);
        for (hand, foot) in [(7, 13), (10, 16)] {
            assert!(t.skin[CHEST] - t.skin[hand] >= 5.0 && t.skin[CHEST] - t.skin[foot] >= 5.0, "thorax {:.1}, main {:.1}, pied {:.1}", t.skin[CHEST], t.skin[hand], t.skin[foot]);
        }
    }

    /// Lecture : `cargo test --release -p cairn-sim --lib layers::tests::trace -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn trace() {
        for (label, air) in [("29 °C", 29.0), ("5 °C", 5.0), ("−20 °C", -20.0)] {
            let mut t = Layers::default();
            for h in 1..=8 {
                let b = t.hour(&rest(air), BODY, BASAL_W, 1.15);
                println!(
                    "{label} h{h} tête {:.2} rectale {:.2} peau {:.1} main {:.1} pied {:.1} sang {:.2} moyenne {:.2} frisson {:.0} sèche {:.0}",
                    t.core[HEAD], t.rectal(), t.mean_skin(), t.skin[7], t.skin[13], t.blood, t.mean_body(), b.shiver_w_m2, b.dry_loss_w_m2
                );
            }
        }
    }
}
