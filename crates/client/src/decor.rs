//! Le décor de la vue isométrique (ISO-1) : arbres, buissons, herbes, rochers.
//! **Dessin, pas simulation** : où pousse quoi se tire du biome de la tuile et
//! de sa capacité de végétation dans le modèle (`tile::baseline_biomass`), par
//! un hachage de la position, fixe dans le monde. Rien ici ne touche au monde
//! simulé. Quand la biomasse mutée arrivera sur le fil (PROTOCOLE P2), elle
//! remplacera la capacité.
//!
//! Les sprites sont du pixel art généré à la volée pour chaque taille de tuile,
//! dans la palette du style ; DOM-free, testables nativement.

use cairn_sim::tile::baseline_biomass;
use cairn_worldgen::Biome;

/// Ce qui peut pousser ou reposer sur une tuile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DecorKind {
    Broadleaf,
    Conifer,
    Tropical,
    Bush,
    Grass,
    DryGrass,
    Rock,
}

/// Un élément de décor posé : sa place (en tuiles), le sol sous lui, sa sorte
/// et sa variante (0 à 2).
#[derive(Debug, Clone, Copy)]
pub struct Decor {
    pub x: f64,
    pub y: f64,
    pub elevation: f64,
    pub kind: DecorKind,
    pub variant: u8,
}

fn hash(x: i64, y: i64, salt: u64) -> u64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ salt;
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    h
}

fn unit(h: u64, shift: u32) -> f64 {
    ((h >> shift) & 0xFFFF) as f64 / 65535.0
}

/// Bruit de valeur lissé, entre 0 et 1, de maille `cell` tuiles : fixe dans
/// le monde (hachage des nœuds), interpolé en douceur.
pub fn smooth_noise(x: f64, y: f64, cell: f64, salt: u64) -> f64 {
    let (fx, fy) = (x / cell, y / cell);
    let (ix, iy) = (fx.floor() as i64, fy.floor() as i64);
    let (tx, ty) = (fx - ix as f64, fy - iy as f64);
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let n = |i: i64, j: i64| {
        let mut h = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ salt;
        h ^= h >> 33;
        h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
        h ^= h >> 33;
        (h & 0xFFFF) as f64 / 65535.0
    };
    let (a, b, c, d) = (n(ix, iy), n(ix + 1, iy), n(ix, iy + 1), n(ix + 1, iy + 1));
    let top = a + (b - a) * s(tx);
    let bot = c + (d - c) * s(tx);
    top + (bot - top) * s(ty)
}

/// Ce qui se pose sur une tuile (au plus un élément), ou rien. La densité suit
/// la capacité de végétation du biome : un arbre pour ~6 tuiles en forêt
/// tempérée (canopée), bien moins en taïga claire, rien sur un glacier.
pub fn decor_at(x: i64, y: i64, biome: Biome, elevation: f64) -> Option<Decor> {
    if elevation <= 0.0 {
        return None;
    }
    let k = f64::from(baseline_biomass(biome)) / 255.0;
    let table: &[(DecorKind, f64)] = match biome {
        Biome::TemperateForest => &[(DecorKind::Broadleaf, 0.20), (DecorKind::Bush, 0.05), (DecorKind::Grass, 0.04)],
        Biome::Taiga => &[(DecorKind::Conifer, 0.22), (DecorKind::Bush, 0.03), (DecorKind::Rock, 0.01)],
        Biome::TropicalForest => &[(DecorKind::Tropical, 0.20), (DecorKind::Bush, 0.08)],
        Biome::Grassland => &[(DecorKind::Grass, 0.30), (DecorKind::Bush, 0.03), (DecorKind::Broadleaf, 0.012)],
        Biome::Steppe => &[(DecorKind::DryGrass, 0.30), (DecorKind::Bush, 0.03), (DecorKind::Rock, 0.01)],
        Biome::Savanna => &[(DecorKind::DryGrass, 0.25), (DecorKind::Bush, 0.05), (DecorKind::Tropical, 0.02)],
        Biome::Tundra => &[(DecorKind::DryGrass, 0.25), (DecorKind::Rock, 0.05)],
        Biome::ColdDesert | Biome::HotDesert => &[(DecorKind::Rock, 0.5), (DecorKind::Bush, 0.4)],
        Biome::Glacier | Biome::Ocean | Biome::Coast => &[],
    };
    let h = hash(x, y, 0xDEC0);
    let mut r = unit(h, 0);
    // Les arbres se groupent en bosquets et s'ouvrent en trouées selon un
    // bruit de ~50 m, à densité moyenne à peu près gardée (ECH ; trouées de
    // 10 à 18 % en forêt ancienne, SOURCES.md). Dessin, pas simulation.
    let g = 0.65 * smooth_noise(x as f64, y as f64, 25.0, 0x6B05) + 0.35 * smooth_noise(x as f64, y as f64, 8.0, 0x6B06);
    let grove = ((g - 0.3) / 0.4).clamp(0.0, 1.0) * 2.0;
    for &(kind, p) in table {
        let p = if matches!(kind, DecorKind::Broadleaf | DecorKind::Conifer | DecorKind::Tropical) { p * grove } else { p };
        // La capacité module la densité ; en désert, la faible capacité fait
        // le travail (12/255 × 0,5 ≈ 2 % de rochers).
        let p = p * k.max(0.05);
        if r < p {
            return Some(Decor {
                x: x as f64 + 0.2 + 0.6 * unit(h, 16),
                y: y as f64 + 0.2 + 0.6 * unit(h, 32),
                elevation,
                kind,
                variant: ((h >> 48) % 3) as u8,
            });
        }
        r -= p;
    }
    None
}

/// Au loin (ISO-3), la fraction du sol sous les houppiers autour de (x, y),
/// entre 0 et 1 : la probabilité d'un arbre par tuile (la même table que
/// `decor_at`, bosquets compris) fois la surface d'un houppier en tuiles. Sert
/// à cuire des taches quand un point de cuisson couvre plusieurs tuiles, sans
/// tirer le décor tuile par tuile.
pub fn canopy_cover(x: f64, y: f64, biome: Biome) -> f64 {
    let k = f64::from(baseline_biomass(biome)) / 255.0;
    // Surface d'un houppier, en tuiles de 4 m² : feuillu 7 m, conifère 4,5 m,
    // tropical 8 m de diamètre.
    let (p, crown) = match biome {
        Biome::TemperateForest => (0.20, 9.6),
        Biome::Taiga => (0.22, 4.0),
        Biome::TropicalForest => (0.20, 12.6),
        Biome::Grassland => (0.012, 9.6),
        Biome::Savanna => (0.02, 12.6),
        _ => return 0.0,
    };
    let g = 0.65 * smooth_noise(x, y, 25.0, 0x6B05) + 0.35 * smooth_noise(x, y, 8.0, 0x6B06);
    let grove = ((g - 0.3) / 0.4).clamp(0.0, 1.0) * 2.0;
    (p * k.max(0.05) * grove * crown).clamp(0.0, 1.0)
}

/// Une image de sprite et son point d'ancrage (le pied, posé sur le sol).
pub struct Sprite {
    pub rgba: Vec<u8>,
    pub w: usize,
    pub h: usize,
    pub ax: f64,
    pub ay: f64,
}

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<u8>,
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        Self { w, h, px: vec![0; w * h * 4] }
    }
    fn set(&mut self, x: i64, y: i64, c: [u8; 3]) {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return;
        }
        let o = (y as usize * self.w + x as usize) * 4;
        self.px[o..o + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
    }
    /// Disque plein, ombré du haut-gauche (clair) au bas-droite (sombre).
    fn blob(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, light: [u8; 3], mid: [u8; 3], dark: [u8; 3], seed: u64) {
        for y in (cy - ry).floor() as i64..=(cy + ry).ceil() as i64 {
            for x in (cx - rx).floor() as i64..=(cx + rx).ceil() as i64 {
                let (dx, dy) = ((x as f64 + 0.5 - cx) / rx, (y as f64 + 0.5 - cy) / ry);
                let d = dx * dx + dy * dy;
                if d > 1.0 {
                    continue;
                }
                // Feuillage : quelques trous et taches, tirés de la position.
                let n = unit(hash(x, y, seed), 0);
                let side = dx * 0.7 + dy * 0.7 + (n - 0.5) * 0.6;
                let c = if side < -0.35 { light } else if side > 0.35 { dark } else { mid };
                if d > 0.8 && n < 0.35 {
                    continue;
                }
                self.set(x, y, c);
            }
        }
    }
    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, c: [u8; 3]) {
        for yy in y.round() as i64..(y + h).round() as i64 {
            for xx in x.round() as i64..(x + w).round() as i64 {
                self.set(xx, yy, c);
            }
        }
    }
}

/// Le sprite d'une sorte, d'une variante, pour une tuile de `tw` pixels. Les
/// tailles sont réelles à la louche : un feuillu de ~10 m, un conifère de ~12 m,
/// une touffe d'herbe d'une trentaine de centimètres.
pub fn sprite(kind: DecorKind, variant: u8, tw: f64) -> Sprite {
    let (mw, mh) = (crate::iso::px_per_m_across(tw), crate::iso::px_per_m_up(tw)); // pixels par mètre
    let v = 0.85 + 0.15 * f64::from(variant);
    let seed = (kind as u64) << 8 | u64::from(variant);
    // Largeur et hauteur en mètres. Herbe, buisson et rocher à leur taille
    // réelle (ECH) : dessinés trois fois trop gros, ils servaient d'étalon à
    // l'œil et faisaient paraître tout le reste géant.
    let (w, h) = match kind {
        DecorKind::Broadleaf => (7.0, 10.0),
        DecorKind::Conifer => (4.5, 12.0),
        DecorKind::Tropical => (8.0, 9.0),
        DecorKind::Bush => (1.2, 1.0),
        DecorKind::Grass | DecorKind::DryGrass => (0.4, 0.3),
        DecorKind::Rock => (0.6, 0.4),
    };
    let (w, h) = (w * mw * v, h * mh * v);
    let (w, h) = (w.ceil().max(2.0) as usize + 2, h.ceil().max(2.0) as usize + 2);
    let mut c = Canvas::new(w, h);
    let (fw, fh) = (w as f64, h as f64);
    match kind {
        DecorKind::Broadleaf => {
            let trunk = (fw * 0.12).max(1.0);
            c.rect(fw / 2.0 - trunk / 2.0, fh * 0.6, trunk, fh * 0.4 - 1.0, [92, 64, 40]);
            c.blob(fw / 2.0, fh * 0.38, fw * 0.47, fh * 0.36, [104, 158, 74], [62, 112, 52], [38, 76, 38], seed);
        }
        DecorKind::Conifer => {
            let trunk = (fw * 0.14).max(1.0);
            c.rect(fw / 2.0 - trunk / 2.0, fh * 0.82, trunk, fh * 0.18 - 1.0, [86, 60, 40]);
            // Étages de branches, du bas (large) au sommet (pointu).
            for y in 1..(fh * 0.86) as i64 {
                let t = y as f64 / (fh * 0.86); // 0 au sommet, 1 en bas
                let saw = (t * 4.0).fract() * 0.35 + 0.65;
                let half = (fw * 0.48 * t * saw).max(0.5);
                for x in (fw / 2.0 - half).round() as i64..=(fw / 2.0 + half).round() as i64 {
                    let left = (x as f64) < fw / 2.0 - half * 0.3;
                    let col = if left { [64, 112, 72] } else { [36, 74, 52] };
                    c.set(x, y, col);
                }
            }
        }
        DecorKind::Tropical => {
            let trunk = (fw * 0.08).max(1.0);
            c.rect(fw / 2.0 - trunk / 2.0, fh * 0.45, trunk, fh * 0.55 - 1.0, [110, 80, 48]);
            c.blob(fw / 2.0, fh * 0.3, fw * 0.48, fh * 0.26, [96, 170, 70], [44, 120, 52], [24, 82, 40], seed);
        }
        DecorKind::Bush => {
            c.blob(fw / 2.0, fh * 0.55, fw * 0.46, fh * 0.42, [118, 150, 80], [78, 116, 60], [52, 84, 46], seed);
        }
        DecorKind::Grass | DecorKind::DryGrass => {
            let (a, b) = if kind == DecorKind::Grass { ([132, 176, 86], [96, 142, 66]) } else { ([196, 180, 112], [158, 140, 86]) };
            let blades = (fw as i64).max(2);
            for i in 0..blades {
                let x = i + ((fw as i64 - blades) / 2);
                let len = (fh * (0.5 + 0.5 * unit(hash(i, 0, seed), 0))).round() as i64;
                for y in 0..len.max(1) {
                    c.set(x, fh as i64 - 2 - y, if i % 2 == 0 { a } else { b });
                }
            }
        }
        DecorKind::Rock => {
            c.blob(fw / 2.0, fh * 0.55, fw * 0.45, fh * 0.42, [170, 166, 156], [128, 124, 116], [92, 88, 82], seed);
        }
    }
    Sprite { rgba: c.px, w, h, ax: fw / 2.0, ay: fh - 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_decor_est_fixe_dans_le_monde() {
        for (x, y) in [(10, 20), (-5, 7), (749_860, 1_049_860)] {
            let a = decor_at(x, y, Biome::TemperateForest, 0.01).map(|d| (d.kind, d.variant, d.x.to_bits(), d.y.to_bits()));
            let b = decor_at(x, y, Biome::TemperateForest, 0.01).map(|d| (d.kind, d.variant, d.x.to_bits(), d.y.to_bits()));
            assert_eq!(a, b);
        }
    }

    #[test]
    fn la_densite_suit_la_capacite_du_biome() {
        let count = |b: Biome| (0..200).flat_map(|y| (0..200).map(move |x| (x, y))).filter(|&(x, y)| decor_at(x, y, b, 0.01).is_some()).count();
        let (foret, prairie, desert, glace) = (count(Biome::TemperateForest), count(Biome::Grassland), count(Biome::HotDesert), count(Biome::Glacier));
        // Forêt : ~ (0,20 + 0,05 + 0,04) × 210/255 ≈ 24 % des tuiles ; désert ~ 4 % ; glacier 0.
        assert!((0.20..0.28).contains(&(foret as f64 / 40_000.0)), "forêt {foret}");
        assert!(prairie > desert && desert > glace, "prairie {prairie}, désert {desert}");
        assert_eq!(glace, 0);
    }

    #[test]
    fn un_sprite_a_un_pied_peint() {
        for kind in [DecorKind::Broadleaf, DecorKind::Conifer, DecorKind::Tropical, DecorKind::Bush, DecorKind::Grass, DecorKind::Rock] {
            let s = sprite(kind, 1, 16.0);
            let painted = s.rgba.chunks(4).filter(|p| p[3] == 255).count();
            assert!(painted > 0, "{kind:?} vide");
        }
    }
}
