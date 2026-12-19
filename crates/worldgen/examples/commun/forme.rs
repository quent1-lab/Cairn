//! La forme des plateaux et des zones de rugosité du globe, réglable par l'environnement (PLT,
//! `docs/domaines/monde/chantiers/PLT.md`) ; sans variable, la configuration par défaut (le globe en service).
//! - `PLT_P_OCT`, `PLT_P_STD` : octaves du bruit des plateaux et son écart type mesuré (`globe_taches bruit`) ;
//! - `PLT_A_OCT`, `PLT_A_STD` : de même pour les zones de rugosité.
//! - `RELC2_AMPS` (12 amplitudes séparées par des virgules) et `RELC2_Q` : le spectre du relief et le niveau de base
//!   réajustés de REL-c2 ; `RELC2_SIGMA` : σ des zones de rugosité (REL-c2, étape 2) (`docs/domaines/monde/chantiers/REL-c2.md`, `scripts/relc2/spectre.py`).
//! Les plateaux en marches de PLT (étape 2, n'apportent rien) ont été retirés ; ils sont dans l'histoire de git.

use cairn_worldgen::WorldGenConfig;
use cairn_worldgen::altitude::{GLOBE_RELIEF_ZONES, GLOBE_VERTICAL};

fn var(nom: &str) -> Option<f64> {
    std::env::var(nom).ok().map(|v| v.parse().expect(nom))
}

/// Pose sur `cfg` la forme demandée par l'environnement.
pub fn appliquer(cfg: &mut WorldGenConfig) {
    if let Some(n) = var("PLT_P_OCT") {
        let mut v = GLOBE_VERTICAL;
        v.plateau.octaves = n as usize;
        v.plateau.noise_std = var("PLT_P_STD").expect("PLT_P_STD avec PLT_P_OCT");
        cfg.altitude.vertical = Some(v);
    }
    if let Some(n) = var("PLT_A_OCT") {
        let mut z = GLOBE_RELIEF_ZONES;
        z.octaves = n as usize;
        z.noise_std = var("PLT_A_STD").expect("PLT_A_STD avec PLT_A_OCT");
        cfg.altitude.relief_zones = Some(z);
    }
    if let Some(sigma) = var("RELC2_SIGMA") {
        let mut z = cfg.altitude.relief_zones.unwrap_or(GLOBE_RELIEF_ZONES);
        z.sigma = sigma;
        cfg.altitude.relief_zones = Some(z);
    }
    if let Ok(a) = std::env::var("RELC2_AMPS") {
        let v: Vec<f64> = a.split(',').map(|x| x.trim().parse().expect("RELC2_AMPS")).collect();
        cfg.altitude.relief_amplitudes = Some(Box::leak(v.into_boxed_slice()));
    }
    if let Some(q) = var("RELC2_Q") {
        let mut v = cfg.altitude.vertical.unwrap_or(GLOBE_VERTICAL);
        v.base_level = q;
        cfg.altitude.vertical = Some(v);
    }
}
