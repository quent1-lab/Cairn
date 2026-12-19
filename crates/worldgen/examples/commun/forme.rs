//! La forme des plateaux et des zones de rugosité du globe, réglable par l'environnement (PLT,
//! `docs/domaines/monde/chantiers/PLT.md`) ; sans variable, la configuration par défaut (le globe en service).
//! - `PLT_P_OCT`, `PLT_P_STD` : octaves du bruit des plateaux et son écart type mesuré (`globe_taches bruit`) ;
//! - `PLT_A_OCT`, `PLT_A_STD` : de même pour les zones de rugosité.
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
}
