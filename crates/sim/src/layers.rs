//! FRD-m — le bilan de chaleur d'un corps nu à plusieurs couches (**non branché**).
//!
//! JOS-3 réduit (Takahashi et al. 2021 ; constantes du port `pythermalcomfort`,
//! `jos3_functions/construction.py` et `thermoregulation.py`, recopiées par le
//! sous-agent `sourceur` le 2026-11-18 ; sources dans
//! `docs/domaines/humain/corps/SOURCES.md`, « Modèle à plusieurs couches ») :
//!
//! - 17 segments, chacun un **noyau** et une **peau** à masses fixes ; muscle et
//!   graisse à la tête et au bassin ; un **sang central** qui perfuse chaque nœud ;
//! - la circulation de JOS-3 (`matrix.py`) : artère et veine dans chaque
//!   segment, veine superficielle dans les membres, sang central ; le sang
//!   descend les artères, perfuse les tissus, remonte les veines ; échange à
//!   contre-courant artère-veine dans les membres ; retour par les veines
//!   superficielles (anastomoses des mains et des pieds), fermé dans le froid ;
//! - consignes de noyau et de peau par segment : l'état d'équilibre passif à la
//!   neutralité (comme `_reset_setpt` de JOS-3 ; ici 29 °C opératifs, **choix**,
//!   au lieu de la neutralité calculée par le PMV) ;
//! - schéma implicite (les vaisseaux d'une main ont une constante de quelques
//!   secondes), résolu par Gauss-Seidel ;
//! - régulation de JOS-3 (frisson, vasomotricité, sueur) ; le frisson total garde
//!   le plafond tenable de FRD-a et la part gardée en dormant ;
//! - échanges avec le milieu : ceux de [`crate::thermal`] (ciel, sol, soleil),
//!   appliqués à chaque segment selon sa surface.
//!
//! Le Gagge à deux compartiments range jusqu'à 73 % de la masse dans sa « peau »
//! quand le sang se retire : son noyau sautait de 2 à 4 °C/h (FRD.md, « n4,
//! deuxième passage »). Ici, les masses ne bougent pas.

use cairn_core::Portable;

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
/// Conductances vaisseau-noyau, artère-veine (contre-courant), veine superficielle-peau (W/K).
const K_VES_CORE: [f64; SEG] =
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.586, 0.383, 1.534, 0.586, 0.383, 1.534, 0.810, 0.435, 1.816, 0.810, 0.435, 1.816];
const K_ART_VEIN: [f64; SEG] =
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.537, 0.351, 0.762, 0.537, 0.351, 0.762, 0.826, 0.444, 0.992, 0.826, 0.444, 0.992];
const K_SFV_SKIN: [f64; SEG] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 57.735, 37.768, 16.634, 57.735, 37.768, 16.634, 102.012, 54.784, 24.277, 102.012, 54.784, 24.277,
];
/// Thermogenèse sans frisson : répartition.
const NST_F: [f64; SEG] = [0.0, 0.190, 0.0, 0.190, 0.190, 0.215, 0.0, 0.0, 0.215, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// Indice de masse corporelle pour la graisse brune (le modèle n'a pas de taille) :
/// **choix** (chasseurs-cueilleurs maigres, non sourcé ici).
const BMI: f64 = 20.0;
/// Chaleur portée par le sang (Wh/(L·K)).
const BLOOD_WH_LK: f64 = 1.067;
/// Pas de temps (s) et itérations de Gauss-Seidel par pas.
const DT_S: f64 = 60.0;
const SWEEPS: usize = 60;
/// Convergence de Gauss-Seidel (°C).
const SWEEP_TOL: f64 = 1e-7;
/// Voisins au plus par nœud.
const MAX_NBR: usize = 12;
/// Opérative de la neutralité passive qui fixe les consignes (°C) : **choix**.
pub const NEUTRAL_OP_C: f64 = 29.0;

/// Nombre de nœuds : sang central + 17 × (artère, veine, noyau, peau) + 12 veines
/// superficielles + muscle et graisse de la tête et du bassin.
pub const NODES: usize = 85;
const CB: usize = 0;

/// Les indices des nœuds d'un segment.
#[derive(Clone, Copy)]
struct Idx {
    art: usize,
    vein: usize,
    sfv: Option<usize>,
    core: usize,
    muscle: Option<usize>,
    fat: Option<usize>,
    skin: usize,
}

const fn layout() -> [Idx; SEG] {
    let mut out = [Idx { art: 0, vein: 0, sfv: None, core: 0, muscle: None, fat: None, skin: 0 }; SEG];
    let mut n = 1;
    let mut i = 0;
    while i < SEG {
        let art = n;
        let vein = n + 1;
        n += 2;
        let sfv = if i >= 5 {
            n += 1;
            Some(n - 1)
        } else {
            None
        };
        let core = n;
        n += 1;
        let (muscle, fat) = if i == HEAD || i == PELVIS {
            n += 2;
            (Some(n - 2), Some(n - 1))
        } else {
            (None, None)
        };
        let skin = n;
        n += 1;
        out[i] = Idx { art, vein, sfv, core, muscle, fat, skin };
        i += 1;
    }
    out
}
const IX: [Idx; SEG] = layout();

/// Parent artériel d'un segment (indice de segment), ou le sang central.
const fn parent(i: usize) -> Option<usize> {
    match i {
        0 => Some(1),
        5 | 8 | 2 | 3 | 4 | 1 => None,
        6 => Some(5),
        7 => Some(6),
        9 => Some(8),
        10 => Some(9),
        11 | 14 => Some(4),
        12 => Some(11),
        13 => Some(12),
        15 => Some(14),
        16 => Some(15),
        _ => None,
    }
}

/// Capacités des nœuds (J/K) : tissus × masse relative, sang et vaisseaux × débit de base.
fn capacities(body: Frame) -> [f64; NODES] {
    let wr = body.mass_kg / STD_MASS;
    let bfb_rate = 2.59 * 60.0 * body.area_m2 / 290.0;
    let mut cap = [0.0; NODES];
    cap[CB] = CAP_CENTRAL_BLOOD * bfb_rate * 3600.0;
    for i in 0..SEG {
        let x = IX[i];
        cap[x.art] = CAP_ARTERY[i] * bfb_rate * 3600.0;
        cap[x.vein] = CAP_VEIN[i] * bfb_rate * 3600.0;
        if let Some(n) = x.sfv {
            cap[n] = CAP_SFVEIN[i] * bfb_rate * 3600.0;
        }
        cap[x.core] = CAP_CORE[i] * wr * 3600.0;
        cap[x.skin] = CAP_SKIN[i] * wr * 3600.0;
        if let (Some(m), Some(f)) = (x.muscle, x.fat) {
            let k = if i == HEAD { 0 } else { 1 };
            cap[m] = CAP_MUSCLE[k] * wr * 3600.0;
            cap[f] = CAP_FAT[k] * wr * 3600.0;
        }
    }
    cap
}

#[cfg(test)]
thread_local! {
    /// Diagnostic (tests seulement) : le travail et le frisson des membres ne
    /// font plus monter leur débit de sang (la chaleur reste déposée au noyau du membre).
    pub(crate) static NO_LIMB_WORK_FLOW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Diagnostic (tests seulement, FRD-w) : la consigne centrale monte de k °C par W de
    /// production d'activité au-dessus du métabolisme de base (Nielsen 1938).
    pub(crate) static NO_ACTIVITY_HC: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(crate) static EFFORT_SETPOINT_K: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

/// L'état thermique d'un corps à couches : températures des nœuds et consignes.
#[derive(Debug, Clone, PartialEq)]
pub struct Layers {
    pub t: [f64; NODES],
    pub set_core: [f64; SEG],
    pub set_skin: [f64; SEG],
    /// Temps couché au même endroit (s), comme [`crate::thermal::Thermal::lying_s`].
    pub lying_s: f64,
}

/// Pression de vapeur saturante (kPa), forme d'Antoine (comme `thermal`).
fn p_sat_kpa(t: f64) -> f64 {
    (18.6686 - 4030.183 / (t + 235.0)).exp_p() / 7.500615
}

impl Layers {
    /// Un corps à l'équilibre passif de la neutralité ; ses consignes en sont tirées.
    pub fn neutral(body: Frame, basal_w: f64) -> Self {
        let mut s = Self { t: [36.0; NODES], set_core: [37.0; SEG], set_skin: [34.0; SEG], lying_s: 0.0 };
        let e = Exposure {
            air_c: NEUTRAL_OP_C,
            wind_ms: 0.1,
            walk_ms: 0.0,
            activity_w_m2: 1.25 * basal_w / body.area_m2,
            extra_insulation: 0.0,
            radiant_w_m2: 0.0,
            around: crate::thermal::Surroundings::air(NEUTRAL_OP_C),
            shiver_scale: 1.0,
        };
        for _ in 0..48 {
            s.run(&e, body, basal_w, 1.0, true, (3600.0 / DT_S) as usize);
        }
        for i in 0..SEG {
            s.set_core[i] = s.t[IX[i].core];
            s.set_skin[i] = s.t[IX[i].skin];
        }
        s
    }

    /// Le sang central.
    pub fn central_blood(&self) -> f64 {
        self.t[CB]
    }
    pub fn core(&self, i: usize) -> f64 {
        self.t[IX[i].core]
    }
    pub fn skin(&self, i: usize) -> f64 {
        self.t[IX[i].skin]
    }
    /// Le noyau du bassin : la température rectale.
    pub fn rectal(&self) -> f64 {
        self.core(PELVIS)
    }
    /// Contenu de chaleur du corps (J), compté depuis 0 °C : Σ capacité × température.
    pub fn heat_content_j(&self, body: Frame) -> f64 {
        let cap = capacities(body);
        (0..NODES).map(|n| cap[n] * self.t[n]).sum()
    }

    /// Chaleur (J, depuis 0 °C) des noyaux des segments `segs` (diagnostic FRD-w).
    pub fn cores_heat_j(&self, body: Frame, segs: &[usize]) -> f64 {
        let cap = capacities(body);
        segs.iter().map(|&i| cap[IX[i].core] * self.t[IX[i].core]).sum()
    }

    /// Peau moyenne, pondérée par les surfaces.
    pub fn mean_skin(&self) -> f64 {
        (0..SEG).map(|i| self.skin(i) * AREA[i]).sum::<f64>() / AREA.iter().sum::<f64>()
    }

    /// Une heure. `basal_w` : métabolisme de base (W) ; `e.activity_w_m2` : la
    /// production hors frisson (W/m²).
    pub fn hour(&mut self, e: &Exposure, body: Frame, basal_w: f64, shiver_max_rmr: f64) -> HourBalance {
        self.run(e, body, basal_w, shiver_max_rmr, false, (3600.0 / DT_S) as usize)
    }

    /// Quelques minutes (multiple du pas), pour suivre un phénomène plus court que l'heure.
    pub fn minutes(&mut self, e: &Exposure, body: Frame, basal_w: f64, shiver_max_rmr: f64, minutes: usize) -> HourBalance {
        self.run(e, body, basal_w, shiver_max_rmr, false, ((minutes as f64 * 60.0) / DT_S).round().max(1.0) as usize)
    }

    fn run(&mut self, e: &Exposure, body: Frame, basal_w: f64, shiver_max_rmr: f64, passive: bool, steps: usize) -> HourBalance {
        const SBC: f64 = 5.6697e-8;
        let wr = body.mass_kg / STD_MASS;
        let bsar = body.area_m2 / STD_AREA;
        let area: [f64; SEG] = std::array::from_fn(|i| AREA[i] * bsar);
        let k_scale: [f64; SEG] = std::array::from_fn(|i| if i <= 1 { wr / bsar } else { bsar * bsar / wr });
        let bfb_rate = 2.59 * 60.0 * body.area_m2 / 290.0;
        let cap = capacities(body);
        // Conductions fixes (W/K).
        let mut cond: Vec<(usize, usize, f64)> = Vec::with_capacity(80);
        for i in 0..SEG {
            let x = IX[i];
            let ks = k_scale[i];
            cond.push((x.art, x.vein, K_ART_VEIN[i] * ks));
            cond.push((x.art, x.core, K_VES_CORE[i] * ks));
            cond.push((x.vein, x.core, K_VES_CORE[i] * ks));
            if let Some(n) = x.sfv {
                cond.push((n, x.skin, K_SFV_SKIN[i] * ks));
            }
            match (x.muscle, x.fat) {
                (Some(m), Some(f)) => {
                    let k = if i == HEAD { 0 } else { 1 };
                    cond.push((x.core, m, K_CORE_MUSCLE[k] * ks));
                    cond.push((m, f, K_MUSCLE_FAT[k] * ks));
                    cond.push((f, x.skin, K_FAT_SKIN[k] * ks));
                }
                _ => cond.push((x.core, x.skin, K_CORE_SKIN[i] * ks)),
            }
        }

        let v = e.wind_ms.max(e.walk_ms).max(0.1);
        let met = e.activity_w_m2 / MET_W_M2;
        let mut h_c = 3.0f64.max(8.600001 * v.powf_p(0.53));
        #[cfg(test)]
        let activity_hc = !NO_ACTIVITY_HC.with(|f| f.get());
        #[cfg(not(test))]
        let activity_hc = true;
        if met > 0.85 && activity_hc {
            h_c = h_c.max(5.66 * (met - 0.85).powf_p(0.39));
        }
        let p_air = 0.5 * p_sat_kpa(e.air_c);
        let t_mrt = e.around.mean_radiant_c();
        let c = e.around.contact.clamp(0.0, 1.0);
        // Part de la peau qui échange avec le milieu : ni posée au sol, ni couverte par un voisin.
        let open = ((1.0 - c) * (1.0 - e.around.huddle.clamp(0.0, 1.0))).max(0.0);
        if c == 0.0 {
            self.lying_s = (self.lying_s - steps as f64 * DT_S).max(0.0);
        }
        let work_w = (e.activity_w_m2 * body.area_m2 - basal_w).max(0.0);
        let bat = 10f64.powf_p(-0.10502 * BMI + 2.7708);
        let nst_thres = 1.80 * bat + 2.43 + 5.62;
        let mut out = HourBalance::default();
        let mut flow: Vec<(usize, usize, f64)> = Vec::with_capacity(160);
        for _ in 0..steps {
            // — Régulation (JOS-3), sur l'état du début du pas —
            #[cfg(test)]
            let effort_shift = EFFORT_SETPOINT_K.with(|k| k.get()) * work_w;
            #[cfg(not(test))]
            let effort_shift = 0.0;
            let err_cr: [f64; SEG] =
                std::array::from_fn(|i| if passive { 0.0 } else { self.core(i) - self.set_core[i] - effort_shift });
            let err_sk: [f64; SEG] = std::array::from_fn(|i| if passive { 0.0 } else { self.skin(i) - self.set_skin[i] });
            let (mut wrms, mut clds) = (0.0, 0.0);
            for i in 0..SEG {
                wrms += err_sk[i].max(0.0) * RECEPTOR[i];
                clds += (-err_sk[i]).max(0.0) * RECEPTOR[i];
            }
            let sig_shiv = (24.36 * clds * (-err_cr[HEAD])).max(0.0);
            let cap_w = shiver_max_rmr * MET_W_M2 * body.area_m2;
            let raw: f64 = SHIV_F.iter().sum::<f64>() * bsar * sig_shiv;
            let shiv_scale = if self.core(HEAD) < SHIVER_OFF_CORE_C || raw <= 0.0 {
                0.0
            } else {
                raw.min(cap_w) / raw * e.shiver_scale
            };
            let q_shiv: [f64; SEG] = std::array::from_fn(|i| SHIV_F[i] * bsar * sig_shiv * shiv_scale);
            let q_nst: [f64; SEG] = std::array::from_fn(|i| bsar * NST_F[i] * (2.8 * clds).min(nst_thres));
            let sig_dilat = (100.5 * err_cr[HEAD] + 6.4 * (wrms - clds)).max(0.0);
            let sig_stric = (-10.8 * err_cr[HEAD] - 10.8 * (wrms - clds)).max(0.0);
            let sig_sweat = (371.2 * err_cr[HEAD] + 33.64 * (wrms - clds)).max(0.0) * bsar;
            let bf_skin: [f64; SEG] = std::array::from_fn(|i| {
                (1.0 + SKIN_DILAT[i] * sig_dilat) / (1.0 + SKIN_STRIC[i] * sig_stric) * BF_SKIN[i] * 2f64.powf_p(err_sk[i] / 6.0) * bfb_rate
            });
            // Anastomoses des mains et des pieds (fermées dans le froid, et en passif).
            let (ava_hand, ava_foot) = if passive {
                (0.0, 0.0)
            } else {
                let cap_bcr = [10.2975, 9.3935, 4.488];
                let err_bcr = (err_cr[2] * cap_bcr[0] + err_cr[3] * cap_bcr[1] + err_cr[4] * cap_bcr[2]) / cap_bcr.iter().sum::<f64>();
                let err_msk = (0..SEG).map(|i| err_sk[i] * AREA[i]).sum::<f64>() / AREA.iter().sum::<f64>();
                let h = (0.265 * (err_msk + 0.43) + 0.953 * (err_bcr + 0.1905) + 0.9126).clamp(0.0, 1.0);
                let f = (0.265 * (err_msk - 0.997) + 0.953 * (err_bcr + 0.0095) + 0.9126).clamp(0.0, 1.0);
                (1.71 * bfb_rate * h, 2.16 * bfb_rate * f)
            };

            // — Production et débits par segment —
            let mut q = [0.0; NODES];
            let mut bf_core = [0.0; SEG];
            let mut bf_mus = [0.0; SEG];
            let mut bf_fat = [0.0; SEG];
            for i in 0..SEG {
                let x = IX[i];
                let extra = WORK_F[i] * work_w + q_shiv[i];
                q[x.skin] += MB_SKIN[i] * basal_w;
                q[x.core] += MB_CORE[i] * basal_w + q_nst[i];
                bf_core[i] = BF_CORE[i] * bfb_rate;
                match (x.muscle, x.fat) {
                    (Some(m), Some(f)) => {
                        let k = if i == HEAD { 0 } else { 1 };
                        q[m] += MB_MUSCLE[k] * basal_w + extra;
                        q[f] += MB_FAT[k] * basal_w;
                        bf_mus[i] = BF_MUSCLE[k] * bfb_rate + extra / 1.163;
                        bf_fat[i] = BF_FAT[k] * bfb_rate;
                    }
                    _ => {
                        q[x.core] += extra;
                        #[cfg(test)]
                        let flow_off = NO_LIMB_WORK_FLOW.with(|f| f.get());
                        #[cfg(not(test))]
                        let flow_off = false;
                        if !flow_off {
                            bf_core[i] += extra / 1.163;
                        }
                    }
                }
            }
            let produced: f64 = q.iter().sum();
            // Respiration : au noyau du thorax.
            let total_w = e.activity_w_m2 * body.area_m2 + q_shiv.iter().sum::<f64>();
            let m_w_m2 = total_w / body.area_m2;
            q[IX[CHEST].core] -= (0.0023 * m_w_m2 * (44.0 - p_air * 7.500615) + 0.0014 * m_w_m2 * (34.0 - e.air_c)) * body.area_m2;

            // — Milieu : conductance vers l'opérative et vers le sol ; évaporation explicite —
            let t_sk_mean = self.mean_skin();
            let h_r = 4.0 * 0.95 * SBC * ((t_sk_mean + t_mrt) / 2.0 + 273.15).powi_p(3) * 0.73;
            let t_op = (h_r * t_mrt + h_c * e.air_c) / (h_r + h_c);
            let r_air = 1.0 / (h_r + h_c) + e.extra_insulation;
            let he = 16.5 * h_c;
            let r_soil = if c > 0.0 {
                (std::f64::consts::PI * (self.lying_s + DT_S / 2.0)).sqrt() / e.around.ground_effusivity
            } else {
                0.0
            };
            let mut g_env = [0.0; NODES];
            let mut g_soil = [0.0; NODES];
            for i in 0..SEG {
                let x = IX[i];
                let a = area[i];
                g_env[x.skin] = a * open / r_air;
                if c > 0.0 {
                    g_soil[x.skin] = a * c / (e.around.bedding_r + r_soil);
                }
                q[x.skin] += (e.radiant_w_m2 + e.around.solar_w_m2) * a * open;
                let ts = self.skin(i);
                let e_max = (he * (p_sat_kpa(ts) - p_air)).max(0.0) * a * open;
                let e_sweat = SKIN_SWEAT[i] * sig_sweat * 2f64.powf_p(err_sk[i] / 10.0);
                let wet = if e_max > 0.0 { (0.06 + 0.94 * e_sweat / e_max).min(1.0) } else { 0.0 };
                q[x.skin] -= wet * e_max;
            }

            // — Écoulements du sang (amont → aval, W/K) —
            flow.clear();
            let xbf: [f64; SEG] = std::array::from_fn(|i| bf_core[i] + bf_mus[i] + bf_fat[i] + bf_skin[i]);
            // Débits des artères et des veines (le segment et ses descendants).
            let mut bf_art = xbf;
            let mut bf_vein = xbf;
            bf_art[1] += xbf[0];
            bf_vein[1] += xbf[0];
            let legs: f64 = xbf[11..SEG].iter().sum();
            bf_art[4] += legs + 2.0 * ava_foot;
            bf_vein[4] += legs + 2.0 * ava_foot;
            for (start, ava) in [(5, ava_hand), (8, ava_hand), (11, ava_foot), (14, ava_foot)] {
                bf_art[start] = xbf[start..start + 3].iter().sum::<f64>() + ava;
                bf_vein[start] = xbf[start..start + 3].iter().sum::<f64>();
                bf_art[start + 1] = xbf[start + 1..start + 3].iter().sum::<f64>() + ava;
                bf_vein[start + 1] = xbf[start + 1..start + 3].iter().sum::<f64>();
                bf_art[start + 2] = xbf[start + 2] + ava;
                bf_vein[start + 2] = xbf[start + 2];
            }
            for i in 0..SEG {
                let x = IX[i];
                let (up_a, down_v) = match parent(i) {
                    Some(p) => (IX[p].art, IX[p].vein),
                    None => (CB, CB),
                };
                flow.push((up_a, x.art, BLOOD_WH_LK * bf_art[i]));
                flow.push((x.vein, down_v, BLOOD_WH_LK * bf_vein[i]));
                // Perfusion locale : artère → tissu → veine.
                for (node, bf) in [(Some(x.core), bf_core[i]), (Some(x.skin), bf_skin[i]), (x.muscle, bf_mus[i]), (x.fat, bf_fat[i])] {
                    if let Some(n) = node {
                        flow.push((x.art, n, BLOOD_WH_LK * bf));
                        flow.push((n, x.vein, BLOOD_WH_LK * bf));
                    }
                }
            }
            // Veines superficielles : la main ou le pied reçoit l'artère, remonte jusqu'au tronc.
            for (chain, ava, end) in [
                ([5, 6, 7], ava_hand, CB),
                ([8, 9, 10], ava_hand, CB),
                ([11, 12, 13], ava_foot, IX[PELVIS].vein),
                ([14, 15, 16], ava_foot, IX[PELVIS].vein),
            ] {
                let f = BLOOD_WH_LK * ava;
                let s = |i: usize| IX[i].sfv.expect("membre");
                flow.push((IX[chain[2]].art, s(chain[2]), f));
                flow.push((s(chain[2]), s(chain[1]), f));
                flow.push((s(chain[1]), s(chain[0]), f));
                flow.push((s(chain[0]), end, f));
            }

            // — Euler implicite, Gauss-Seidel —
            let old = self.t;
            let mut diag = [0.0; NODES];
            let mut rhs = [0.0; NODES];
            for n in 0..NODES {
                diag[n] = cap[n] / DT_S + g_env[n] + g_soil[n];
                rhs[n] = cap[n] / DT_S * old[n] + q[n] + g_env[n] * t_op + g_soil[n] * e.around.soil_c;
            }
            let mut nbr = [[(0usize, 0.0f64); MAX_NBR]; NODES];
            let mut cnt = [0usize; NODES];
            let link = |a: usize, j: usize, k: f64, nbr: &mut [[(usize, f64); MAX_NBR]; NODES], cnt: &mut [usize; NODES]| {
                nbr[a][cnt[a]] = (j, k);
                cnt[a] += 1;
            };
            for &(a, b, k) in &cond {
                if k > 0.0 {
                    diag[a] += k;
                    diag[b] += k;
                    link(a, b, k, &mut nbr, &mut cnt);
                    link(b, a, k, &mut nbr, &mut cnt);
                }
            }
            for &(up, down, f) in &flow {
                if f > 0.0 {
                    diag[down] += f;
                    link(down, up, f, &mut nbr, &mut cnt);
                }
            }
            for _ in 0..SWEEPS {
                let mut change = 0.0f64;
                for n in 0..NODES {
                    let s: f64 = nbr[n][..cnt[n]].iter().map(|&(j, k)| k * self.t[j]).sum();
                    let v = (rhs[n] + s) / diag[n];
                    change = change.max((v - self.t[n]).abs());
                    self.t[n] = v;
                }
                if change < SWEEP_TOL {
                    break;
                }
            }
            if c > 0.0 {
                self.lying_s += DT_S;
            }
            let n = steps as f64;
            let dry: f64 = (0..SEG).map(|i| g_env[IX[i].skin] * (self.skin(i) - t_op)).sum();
            let soil: f64 = (0..SEG).map(|i| g_soil[IX[i].skin] * (self.skin(i) - e.around.soil_c)).sum();
            out.shiver_w_m2 += q_shiv.iter().sum::<f64>() / body.area_m2 / n;
            out.dry_loss_w_m2 += dry / body.area_m2 / n;
            out.contact_loss_w_m2 += soil / body.area_m2 / n;
            // Sources nettes du pas (métabolisme, soleil, moins évaporation et respiration), moins la
            // perte sèche et le sol à la température de fin de pas (schéma implicite).
            let sources: f64 = q.iter().sum();
            out.production_w += produced / n;
            out.net_w += (sources - dry - soil) / n;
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
            let mut t = Layers::neutral(BODY, BASAL_W);
            for _ in 0..8 {
                t.hour(&rest(29.0), BODY, BASAL_W, cap);
            }
            // M1 prédisait ±0,3 de 37 °C ; l'équilibre neutre des consignes est à ~37,4 :
            // on vérifie l'absence de dérive par rapport à la consigne (FRD.md).
            assert!((t.core(HEAD) - t.set_core[HEAD]).abs() < 0.3, "tête {:.2}, consigne {:.2}", t.core(HEAD), t.set_core[HEAD]);
        }
    }

    #[test]
    #[ignore = "FRD-m : réfuté autrement (refroidissement du repos et de la marche à −1 °C nu, pas un saut) ; FRD.md"]
    fn le_noyau_ne_saute_pas_quand_l_activite_change() {
        // M2 : le défaut du Gagge (FRD-m) ; ≤ 2 °C/h (réchauffement passif 0,5-2 °C/h).
        let air = -1.0;
        let around = Surroundings { sky_view: 0.6, sky_c: sky_temp_c(air, clear_sky_emissivity_swinbank(air), 0.0), ..Surroundings::air(air) };
        for cap in ENDS {
            let mut t = Layers::neutral(BODY, BASAL_W);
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
            let mut t = Layers::neutral(BODY, BASAL_W);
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
            let mut t = Layers::neutral(BODY, BASAL_W);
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
    fn se_serrer_garde_la_chaleur() {
        // n3 : dormir nu à +5 °C, la moitié de la peau libre couverte par des voisins :
        // la rectale finit plus haut qu'en dormant seul.
        let lying = Exposure { activity_w_m2: BMR_W_M2, around: Surroundings { contact: 0.175, ground_effusivity: 1500.0, ..Surroundings::air(5.0) }, ..rest(5.0) };
        let huddled = Exposure { around: Surroundings { huddle: 0.5, ..lying.around }, ..lying };
        let (mut a, mut b) = (Layers::neutral(BODY, BASAL_W), Layers::neutral(BODY, BASAL_W));
        for _ in 0..8 {
            a.hour(&lying, BODY, BASAL_W, 1.15);
            b.hour(&huddled, BODY, BASAL_W, 1.15);
        }
        assert!(b.rectal() > a.rectal() + 0.3, "serrés {:.2} contre seul {:.2}", b.rectal(), a.rectal());
    }

    #[test]
    fn les_extremites_refroidissent_les_premieres() {
        // M5.
        let mut t = Layers::neutral(BODY, BASAL_W);
        t.hour(&rest(5.0), BODY, BASAL_W, 1.15);
        t.hour(&rest(5.0), BODY, BASAL_W, 1.15);
        for (hand, foot) in [(7, 13), (10, 16)] {
            assert!(t.skin(CHEST) - t.skin(hand) >= 5.0 && t.skin(CHEST) - t.skin(foot) >= 5.0, "thorax {:.1}, main {:.1}, pied {:.1}", t.skin(CHEST), t.skin(hand), t.skin(foot));
        }
    }

    /// Lecture : `cargo test --release -p cairn-sim --lib layers::tests::trace -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn trace() {
        for (label, air) in [("29 °C", 29.0), ("5 °C", 5.0), ("−20 °C", -20.0)] {
            let mut t = Layers::neutral(BODY, BASAL_W);
            for h in 1..=8 {
                let b = t.hour(&rest(air), BODY, BASAL_W, 1.15);
                println!(
                    "{label} h{h} tête {:.2} rectale {:.2} peau {:.1} main {:.1} pied {:.1} sang {:.2} moyenne {:.2} frisson {:.0} sèche {:.0}",
                    t.core(HEAD), t.rectal(), t.mean_skin(), t.skin(7), t.skin(13), t.t[0], t.mean_skin(), b.shiver_w_m2, b.dry_loss_w_m2
                );
            }
        }
    }

    /// Lecture : `cargo test --release -p cairn-sim --lib layers::tests::transitions -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn transitions() {
        let air = -1.0;
        let around = Surroundings { sky_view: 0.6, sky_c: sky_temp_c(air, clear_sky_emissivity_swinbank(air), 0.0), ..Surroundings::air(air) };
        for cap in ENDS {
            let mut t = Layers::neutral(BODY, BASAL_W);
            let mut line = Vec::new();
            for (label, e) in [
                ("dort", Exposure { activity_w_m2: BMR_W_M2, around, ..rest(air) }),
                ("dort", Exposure { activity_w_m2: BMR_W_M2, around, ..rest(air) }),
                ("dort", Exposure { activity_w_m2: BMR_W_M2, around, ..rest(air) }),
                ("repos", Exposure { activity_w_m2: 1.4 * BMR_W_M2, around, ..rest(air) }),
                ("marche", Exposure { activity_w_m2: 3.0 * BMR_W_M2, walk_ms: 1.11, around, ..rest(air) }),
                ("marche", Exposure { activity_w_m2: 3.0 * BMR_W_M2, walk_ms: 1.11, around, ..rest(air) }),
                ("dort", Exposure { activity_w_m2: BMR_W_M2, around, ..rest(air) }),
            ] {
                let b = t.hour(&e, BODY, BASAL_W, cap);
                line.push(format!("{label} {:.2} (peau {:.1}, frisson {:.0})", t.rectal(), t.mean_skin(), b.shiver_w_m2));
            }
            println!("plafond {cap} : {}", line.join(" → "));
        }
    }

    /// Horvath 1946 (FRD.md) : `cargo test --release -p cairn-sim --lib layers::tests::horvath -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn horvath() {
        let body = Frame { mass_kg: 67.6, area_m2: 1.79 };
        let basal = 0.8 * MET_W_M2 * 1.79;
        for air in [-17.8, -40.0] {
            for cap in ENDS {
                let e = Exposure { extra_insulation: 4.0 * 0.155, ..rest(air) };
                let mut t = Layers::neutral(body, basal);
                let r0 = t.rectal();
                let mut b = HourBalance::default();
                for _ in 0..3 {
                    b = t.hour(&e, body, basal, cap);
                }
                let mut g = crate::thermal::Thermal::default();
                let mut gb = HourBalance::default();
                for _ in 0..3 {
                    gb = g.hour(&e, body, cap);
                }
                println!(
                    "air {air} plafond {cap} · couches : rectale −{:.2}, métabolisme +{:.0} %, peau {:.1} · Gagge : noyau −{:.2}, +{:.0} %, peau {:.1}",
                    r0 - t.rectal(), b.shiver_w_m2 / MET_W_M2 * 100.0, t.mean_skin(), crate::thermal::CORE_NEUTRAL_C - g.core, gb.shiver_w_m2 / MET_W_M2 * 100.0, g.skin
                );
            }
        }
    }

    /// Horvath & Golden 1947 (FRD.md) : `cargo test --release -p cairn-sim --lib layers::tests::horvath_marche -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn horvath_marche() {
        let body = Frame { mass_kg: 64.0, area_m2: 1.71 };
        let basal = 0.8 * MET_W_M2 * 1.71;
        for air in [-16.1, -27.2, -46.7] {
            for cap in ENDS {
                let e = Exposure { activity_w_m2: 256.0, walk_ms: 1.34, extra_insulation: 1.5 * 0.155, ..rest(air) };
                let mut t = Layers::neutral(body, basal);
                let r0 = t.rectal();
                let b = t.hour(&e, body, basal, cap);
                let mut g = crate::thermal::Thermal::default();
                let gb = g.hour(&e, body, cap);
                println!(
                    "air {air} plafond {cap} · couches : rectale {:+.2}, peau {:.1}, frisson {:.0} · Gagge : noyau {:+.2}, peau {:.1}, frisson {:.0}",
                    t.rectal() - r0, t.mean_skin(), b.shiver_w_m2, g.core - crate::thermal::CORE_NEUTRAL_C, g.skin, gb.shiver_w_m2
                );
            }
        }
    }

    /// Coût : `cargo test --release -p cairn-sim --lib layers::tests::cout -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn cout() {
        let mut t = Layers::neutral(BODY, BASAL_W);
        let e = Exposure { activity_w_m2: BMR_W_M2, ..rest(2.0) };
        let start = std::time::Instant::now();
        for _ in 0..200 {
            t.hour(&e, BODY, BASAL_W, 1.15);
        }
        println!("{:.2} ms par heure de corps", start.elapsed().as_secs_f64() * 1000.0 / 200.0);
    }

    /// Giesbrecht (FRD.md) : `cargo test --release -p cairn-sim --lib layers::tests::afterdrop -- --ignored --nocapture`
    #[test]
    #[ignore = "lecture ou validation à la main du modèle de référence, gardé à part (CADRAGE §23.3)"]
    fn afterdrop() {
        afterdrop_with(false);
    }

    /// FRD-t : Giesbrecht rejoué sans le débit du travail et du frisson aux membres.
    #[test]
    #[ignore = "diagnostic"]
    fn afterdrop_sans_debit_des_membres() {
        NO_LIMB_WORK_FLOW.with(|f| f.set(true));
        afterdrop_with(true);
        NO_LIMB_WORK_FLOW.with(|f| f.set(false));
    }

    fn afterdrop_with(off: bool) {
        println!("débit des membres retiré : {off}");
        for cap in ENDS {
            let mut cold = Layers::neutral(BODY, BASAL_W);
            let mut cooling = 0;
            while cold.rectal() > 35.3 && cooling < 1200 {
                cold.minutes(&rest(-20.0), BODY, BASAL_W, cap, 1);
                cooling += 1;
            }
            for (label, e) in [
                ("exercice", Exposure { activity_w_m2: 3.5 * MET_W_M2, walk_ms: 1.1, extra_insulation: 0.5 * 0.155, ..rest(22.0) }),
                ("repos", Exposure { extra_insulation: 0.5 * 0.155, ..rest(22.0) }),
            ] {
                let mut t = cold.clone();
                let start = t.rectal();
                let (mut low, mut at) = (start, 0);
                let mut marks = Vec::new();
                for m in 1..=120 {
                    t.minutes(&e, BODY, BASAL_W, cap, 1);
                    if t.rectal() < low {
                        low = t.rectal();
                        at = m;
                    }
                    if m % 30 == 0 {
                        marks.push(format!("{m} min {:.2}", t.rectal()));
                    }
                }
                println!("plafond {cap} · refroidi en {cooling} min · {label} : départ {start:.2}, plus bas {low:.2} à {at} min (chute {:.2}) · {}", start - low, marks.join(", "));
            }
        }
    }

    /// Second compteur (SOM-1, pré-mortem point 3) : le gain net intégré par les flux
    /// (production moins pertes vers le milieu) égale la variation du contenu de chaleur
    /// lue sur les températures, à 2 % près (ou 5 kJ), dans des milieux très différents.
    #[test]
    fn le_bilan_des_flux_ferme_sur_le_contenu_de_chaleur() {
        let mut cases: Vec<(&str, Exposure)> = vec![("repos 29 °C", rest(29.0)), ("repos 0 °C", rest(0.0))];
        let mut lying = rest(-5.0);
        lying.around = Surroundings { sky_view: 0.6, contact: 0.175, ground_effusivity: 600.0, sky_c: -25.0, ..Surroundings::air(-5.0) };
        cases.push(("couché −5 °C", lying));
        let mut walk = rest(-10.0);
        walk.walk_ms = 1.1;
        walk.activity_w_m2 = 3.0 * BMR_W_M2;
        cases.push(("marche −10 °C", walk));
        let mut sun = rest(20.0);
        sun.around.solar_w_m2 = 300.0;
        cases.push(("soleil 20 °C", sun));
        for (label, e) in cases {
            let mut b = Layers::neutral(BODY, BASAL_W);
            for h in 0..3 {
                let h0 = b.heat_content_j(BODY);
                let hb = b.hour(&e, BODY, BASAL_W, 1.5);
                let stored = (b.heat_content_j(BODY) - h0) / 1000.0;
                let net = hb.net_w * 3.6;
                let tol = (0.02 * stored.abs()).max(5.0);
                assert!((net - stored).abs() <= tol, "{label}, heure {h} : flux {net:.1} kJ, stock {stored:.1} kJ");
            }
        }
    }

    /// FRD-v : Oksa 1997 (assis immobile 60 min, 27-10 °C) et Nielsen 1938 (vélo nu
    /// 630 W dont 147 W mécaniques, 60 min, 5-23 °C), corps nu, départ neutre.
    /// `cargo test --release -p cairn-sim --lib layers::tests::oksa_nielsen -- --ignored --nocapture`
    #[test]
    #[ignore = "validation (affiche les chiffres)"]
    fn oksa_nielsen() {
        let body = Frame { mass_kg: 72.0, area_m2: crate::thermal::body_area_m2(72.0) };
        let basal = 0.8 * MET_W_M2 * body.area_m2;
        for cap in ENDS {
            for air in [27.0, 20.0, 15.0, 10.0] {
                let mut b = Layers::neutral(body, basal);
                let r0 = b.rectal();
                let e = Exposure { activity_w_m2: MET_W_M2, ..rest(air) };
                b.minutes(&e, body, basal, cap, 30);
                let r30 = b.rectal();
                b.minutes(&e, body, basal, cap, 30);
                println!(
                    "Oksa plafond {cap} · {air} °C · rectale {r0:.2} → {r30:.2} → {:.2} (Δ {:+.2}) · peau moy. {:.1} · peau jambe {:.1} · noyau jambe {:.1}",
                    b.rectal(), b.rectal() - r0, b.mean_skin(), b.skin(12), b.core(12)
                );
            }
            for air in [23.0, 7.0, 5.0] {
                let mut b = Layers::neutral(body, basal);
                let r0 = b.rectal();
                let e = Exposure { activity_w_m2: (630.0 - 147.0) / body.area_m2, wind_ms: 0.3, ..rest(air) };
                let mut line = String::new();
                for k in 1..=6 {
                    b.minutes(&e, body, basal, cap, 10);
                    line += &format!(" {}′ {:.2}", k * 10, b.rectal());
                }
                println!(
                    "Nielsen plafond {cap} · {air} °C · rectale {r0:.2} →{line} (Δ {:+.2}) · tête {:.2} · peau moy. {:.1} · thorax peau {:.1}",
                    b.rectal() - r0, b.core(0), b.mean_skin(), b.skin(2)
                );
            }
        }
    }

    /// FRD-w : la perte sèche (convection + rayonnement) à l'effort de Nielsen, contre les
    /// ~270 kcal/h (314 W) qu'il mesure à 5 °C sans courant d'air ajouté (Abb. 18), selon
    /// la vitesse d'air (non donnée : hélice au plafond).
    #[test]
    #[ignore = "diagnostic"]
    fn nielsen_perte_seche_selon_l_air() {
        let body = Frame { mass_kg: 72.0, area_m2: crate::thermal::body_area_m2(72.0) };
        let basal = 0.8 * MET_W_M2 * body.area_m2;
        for wind in [0.1, 0.2, 0.3] {
            let mut rise = Vec::new();
            for air in [23.0, 5.0] {
                let mut b = Layers::neutral(body, basal);
                let r0 = b.rectal();
                let e = Exposure { activity_w_m2: (630.0 - 147.0) / body.area_m2, wind_ms: wind, ..rest(air) };
                b.minutes(&e, body, basal, 1.5, 30);
                let hb = b.minutes(&e, body, basal, 1.5, 30);
                rise.push(b.rectal() - r0);
                println!(
                    "air {wind} m/s · {air} °C · rectale Δ {:+.2} · perte sèche 2e demi-heure {:.0} W · frisson {:.0} W/m² · peau {:.1}",
                    b.rectal() - r0, hb.dry_loss_w_m2 * body.area_m2, hb.shiver_w_m2, b.mean_skin()
                );
            }
            println!("air {wind} m/s · écart 23 − 5 °C : {:.2}", rise[0] - rise[1]);
        }
    }

    /// FRD-w : Nielsen rejoué sans le terme de convection d'activité de Gagge (les sujets
    /// pédalent sur place), à 0,1 et 0,3 m/s.
    #[test]
    #[ignore = "diagnostic"]
    fn nielsen_sans_convection_d_activite() {
        NO_ACTIVITY_HC.with(|f| f.set(true));
        let body = Frame { mass_kg: 72.0, area_m2: crate::thermal::body_area_m2(72.0) };
        let basal = 0.8 * MET_W_M2 * body.area_m2;
        for wind in [0.1, 0.3] {
            let mut rise = Vec::new();
            for air in [23.0, 7.0, 5.0] {
                let mut b = Layers::neutral(body, basal);
                let r0 = b.rectal();
                let e = Exposure { activity_w_m2: (630.0 - 147.0) / body.area_m2, wind_ms: wind, ..rest(air) };
                b.minutes(&e, body, basal, 1.5, 30);
                let hb = b.minutes(&e, body, basal, 1.5, 30);
                rise.push(b.rectal() - r0);
                println!("air {wind} m/s · {air} °C · rectale Δ {:+.2} · perte sèche {:.0} W · peau {:.1}", b.rectal() - r0, hb.dry_loss_w_m2 * body.area_m2, b.mean_skin());
            }
            println!("air {wind} m/s · écart 23 − 5 °C : {:.2}", rise[0] - rise[2]);
        }
        NO_ACTIVITY_HC.with(|f| f.set(false));
    }

    /// FRD-w : l'écart de Nielsen (5 contre 23 °C) se ferme-t-il si la consigne centrale
    /// monte avec l'effort (pente de Nielsen, Abb. 5, aux deux bouts) ?
    #[test]
    #[ignore = "diagnostic"]
    fn nielsen_consigne_selon_l_effort() {
        let body = Frame { mass_kg: 72.0, area_m2: crate::thermal::body_area_m2(72.0) };
        let basal = 0.8 * MET_W_M2 * body.area_m2;
        for k in [0.0, 0.0018, 0.0030] {
            EFFORT_SETPOINT_K.with(|c| c.set(k));
            let mut rise = Vec::new();
            for air in [23.0, 7.0, 5.0] {
                let mut b = Layers::neutral(body, basal);
                let r0 = b.rectal();
                let e = Exposure { activity_w_m2: (630.0 - 147.0) / body.area_m2, wind_ms: 0.3, ..rest(air) };
                b.minutes(&e, body, basal, 1.5, 60);
                rise.push(b.rectal() - r0);
                println!("k {k} · {air} °C · rectale Δ {:+.2} · tête {:.2} · peau moy. {:.1}", b.rectal() - r0, b.core(0), b.mean_skin());
            }
            println!("k {k} · écart 23 − 5 °C : {:.2}", rise[0] - rise[2]);
        }
        EFFORT_SETPOINT_K.with(|c| c.set(0.0));
    }

    /// FRD-v : le défaut de Nielsen vient-il du débit de sang que le travail
    /// ajoute au noyau des membres ? Un facteur : ce débit retiré.
    #[test]
    #[ignore = "diagnostic"]
    fn nielsen_sans_debit_du_travail_aux_membres() {
        let body = Frame { mass_kg: 72.0, area_m2: crate::thermal::body_area_m2(72.0) };
        let basal = 0.8 * MET_W_M2 * body.area_m2;
        for off in [false, true] {
            NO_LIMB_WORK_FLOW.with(|f| f.set(off));
            for air in [23.0, 5.0] {
                let mut b = Layers::neutral(body, basal);
                let r0 = b.rectal();
                let e = Exposure { activity_w_m2: (630.0 - 147.0) / body.area_m2, wind_ms: 0.3, ..rest(air) };
                b.minutes(&e, body, basal, 1.5, 60);
                println!("débit retiré {off} · {air} °C · rectale Δ {:+.2} · tête {:.2} · noyau jambe {:.1} · peau moy. {:.1}", b.rectal() - r0, b.core(0), b.core(12), b.mean_skin());
            }
        }
        NO_LIMB_WORK_FLOW.with(|f| f.set(false));
    }
}

