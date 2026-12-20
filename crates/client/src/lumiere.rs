//! La lumière de la vue isométrique (ISO-4) : une teinte multipliée sur
//! l'image, tirée de la hauteur du soleil que calcule la simulation
//! (`climate::sun_elevation_deg` : latitude, saison, heure). Dessin : la forme
//! de la courbe et les couleurs sont des choix ; l'heure du lever, du coucher et
//! la longueur des nuits viennent du modèle.
//!
//! Décisions de l'utilisateur (2026-11-20) : la nuit est **sombre mais
//! lisible** (environ un quart de la luminosité du jour) ; seules la lumière et
//! la durée du jour marquent les saisons ; la mini-carte reste claire.

use cairn_core::time::SimTime;
use cairn_sim::Climate;
use cairn_sim::climate::sun_elevation_deg;
use cairn_worldgen::WorldGen;

/// Points de la courbe : hauteur du soleil (degrés) → teinte multipliée.
const KEYS: [(f64, [f64; 3]); 6] = [
    (-12.0, [58.0, 70.0, 112.0]),  // nuit : bleu sombre, ~27 % de luminance
    (-6.0, [84.0, 88.0, 138.0]),   // fin du crépuscule civil
    (-1.0, [196.0, 132.0, 128.0]), // soleil sous l'horizon : rose orangé
    (3.0, [252.0, 176.0, 128.0]),  // soleil rasant : orangé
    (10.0, [255.0, 226.0, 196.0]), // lumière dorée
    (20.0, [255.0, 255.0, 255.0]), // plein jour : neutre
];

/// La teinte (0-255 par canal) pour une hauteur de soleil.
pub fn tint(elevation_deg: f64) -> [u8; 3] {
    let e = elevation_deg.clamp(KEYS[0].0, KEYS[KEYS.len() - 1].0);
    for w in KEYS.windows(2) {
        let ((e0, c0), (e1, c1)) = (w[0], w[1]);
        if e <= e1 {
            let t = (e - e0) / (e1 - e0);
            return [0, 1, 2].map(|i| (c0[i] + (c1[i] - c0[i]) * t).round() as u8);
        }
    }
    [255, 255, 255]
}

/// Luminance relative (0 à 1) d'une teinte.
pub fn luminance(c: [u8; 3]) -> f64 {
    (0.2126 * f64::from(c[0]) + 0.7152 * f64::from(c[1]) + 0.0722 * f64::from(c[2])) / 255.0
}

/// Force de la lueur des flammes (0 de jour, 1 la nuit).
pub fn glow(elevation_deg: f64) -> f64 {
    ((6.0 - elevation_deg) / 12.0).clamp(0.0, 1.0)
}

/// Hauteur du soleil au point `y` du monde, au tick `tick` plus la fraction
/// `alpha` de l'heure suivante (interpolée entre les deux heures que calcule
/// la simulation : le tick est l'heure).
pub fn sun_at(wg: &WorldGen, y: f64, tick: u64, alpha: f64) -> f64 {
    let lat = Climate::new(wg).latitude_deg(0, y as i64); // le plan : x ne compte pas (le globe : J2-e)
    let a = sun_elevation_deg(lat, SimTime { tick });
    let b = sun_elevation_deg(lat, SimTime { tick: tick + 1 });
    a + (b - a) * alpha.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::WorldSeed;

    #[test]
    fn plein_jour_neutre_nuit_sombre_mais_lisible() {
        assert_eq!(tint(45.0), [255, 255, 255]);
        let night = luminance(tint(-30.0));
        assert!((0.2..0.35).contains(&night), "nuit : {night:.2}");
        // Bleue la nuit, chaude au coucher.
        let n = tint(-30.0);
        assert!(n[2] > n[0]);
        let dusk = tint(2.0);
        assert!(dusk[0] > dusk[2]);
    }

    #[test]
    fn la_lumiere_monte_avec_le_soleil() {
        let mut last = 0.0;
        for e in (-20..=30).map(f64::from) {
            let l = luminance(tint(e));
            assert!(l + 1e-9 >= last, "baisse à {e}° : {l:.3} < {last:.3}");
            last = l;
        }
    }

    /// Au point du peuple (seed 42), il fait nuit à minuit et jour à midi, et
    /// la nuit est plus longue en hiver qu'en été : c'est la simulation qui le
    /// dit, la vue le montre.
    #[test]
    fn la_nuit_suit_la_simulation() {
        let wg = WorldGen::new(WorldSeed(42));
        let y = 1_050_000.0;
        let day = |d: u64, h: u64| d * 24 + h;
        assert!(sun_at(&wg, y, day(170, 0), 0.0) < -6.0, "minuit");
        assert!(sun_at(&wg, y, day(170, 12), 0.0) > 20.0, "midi");
        let dark_hours = |d: u64| (0..24).filter(|&h| sun_at(&wg, y, day(d, h), 0.0) < -6.0).count();
        let (a, b) = (dark_hours(10), dark_hours(190));
        assert_ne!(a, b, "même durée de nuit en deux saisons opposées : {a} h");
    }
}
