//! Palettes communes aux cartes de debug du générateur (`map_png`, `globe_png`).

use cairn_worldgen::Biome;

/// Palette hypsométrique, indexée par l'élévation normalisée. Rupture nette
/// au niveau de la mer pour lire le trait de côte.
pub const HYPSO_STOPS: &[(f64, [u8; 3])] = &[
    (-1.0, [8, 16, 64]),     // abysses
    (-0.4, [16, 48, 128]),   // océan
    (0.0, [70, 138, 200]),   // eaux côtières
    (0.001, [62, 126, 71]),  // plaines
    (0.25, [134, 158, 88]),  // collines
    (0.5, [168, 136, 88]),   // moyenne montagne
    (0.75, [136, 108, 96]),  // haute montagne
    (1.0, [245, 245, 245]),  // neiges
];

/// Échelle thermique, indexée en °C.
pub const THERMAL_STOPS: &[(f64, [u8; 3])] = &[
    (-30.0, [128, 60, 168]), // violet polaire
    (-10.0, [64, 88, 200]),  // bleu
    (0.0, [120, 180, 230]),  // bleu clair
    (10.0, [120, 190, 120]), // vert tempéré
    (20.0, [230, 210, 90]),  // jaune
    (30.0, [230, 120, 60]),  // orange
    (38.0, [180, 30, 40]),   // rouge écrasant
];

/// Échelle d'humidité, indexée dans [0, 1].
pub const MOISTURE_STOPS: &[(f64, [u8; 3])] = &[
    (0.0, [172, 132, 82]),  // aride
    (0.2, [196, 172, 104]), // steppe
    (0.4, [150, 168, 94]),  // herbeux
    (0.6, [86, 142, 86]),   // humide
    (0.8, [42, 112, 102]),  // très humide
    (1.0, [18, 76, 122]),   // saturé
];

/// Couleur d'aplat par biome — préfiguration de la palette du tileset.
pub fn biome_color(biome: Biome) -> [u8; 3] {
    match biome {
        Biome::Ocean => [24, 48, 96],
        Biome::Coast => [56, 108, 160],
        Biome::Glacier => [232, 238, 244],
        Biome::Tundra => [150, 158, 144],
        Biome::Taiga => [72, 106, 88],
        Biome::ColdDesert => [168, 152, 122],
        Biome::Steppe => [190, 174, 104],
        Biome::Grassland => [140, 172, 90],
        Biome::TemperateForest => [64, 122, 66],
        Biome::HotDesert => [228, 198, 132],
        Biome::Savanna => [204, 182, 92],
        Biome::TropicalForest => [30, 96, 48],
    }
}

pub fn darken_if(condition: bool, c: image::Rgb<u8>) -> image::Rgb<u8> {
    if condition {
        image::Rgb(c.0.map(|v| (f64::from(v) * 0.55) as u8))
    } else {
        c
    }
}

/// Interpolation linéaire par morceaux dans une rampe de couleurs.
pub fn gradient(stops: &[(f64, [u8; 3])], v: f64) -> image::Rgb<u8> {
    if v <= stops[0].0 {
        return image::Rgb(stops[0].1);
    }
    for pair in stops.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if v <= b.0 {
            let t = (v - a.0) / (b.0 - a.0);
            let lerp =
                |from: u8, to: u8| (f64::from(from) + (f64::from(to) - f64::from(from)) * t) as u8;
            return image::Rgb([
                lerp(a.1[0], b.1[0]),
                lerp(a.1[1], b.1[1]),
                lerp(a.1[2], b.1[2]),
            ]);
        }
    }
    image::Rgb(stops[stops.len() - 1].1)
}
