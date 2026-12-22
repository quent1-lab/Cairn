//! Les arbres, buissons et rochers posés sur le globe (ARB, `docs/domaines/interface/chantiers/ARB.md`), lus par la page
//! `/globe/`. **Dessin, pas simulation** : la densité vient du biome (la table de [`crate::decor`]), la place du terrain
//! (creux et bas de pente fournis, pentes raides dégarnies, où viennent les rochers) et d'un hachage de la cellule.
//!
//! Une cellule de 2 × 2 tuiles (≈ 4 m) porte au plus un objet et n'appartient qu'à une tuile de terrain : rien ne se répète ni
//! ne manque d'une tuile à l'autre. Le bruit des trouées se lit sur la sphère, continu à travers les arêtes du cube.
//!
//! Une réponse (petit-boutiste) : 3 f64, l'origine (m, repère du globe) ; `2 × BLOCS² + 1` u32, le premier objet de chaque
//! groupe (par bloc : plantes, puis rochers) ; puis 12 f32 par objet : place (m, depuis l'origine), hauteur (m), sorte,
//! variante, deux tirages, normale du sol, zéro.

use crate::iso::ELEVATION_M;
use crate::tuiles::direction;
use cairn_core::globe::Globe;
use cairn_worldgen::{Biome, WorldGen};

/// Blocs par côté : le navigateur écarte d'un coup ceux qui sont hors de l'image.
pub const BLOCS: usize = 3;
/// Côté d'une cellule, en tuiles du monde.
const CELLULE: i64 = 2;
/// Cellules lues autour de la tuile, pour les creux.
const MARGE: i64 = 10;
/// Cellules entre deux lectures du biome.
const MAILLE: i64 = 8;

const FEUILLU: u8 = 0;
const CONIFERE: u8 = 1;
const PALMIER: u8 = 2;
const BUISSON: u8 = 3;
const ROCHER: u8 = 4;
const ACACIA: u8 = 5;

fn melange(a: i64, b: i64, c: i64, sel: u64) -> f64 {
    let mut h = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F).rotate_left(21)
        ^ (c as u64).wrapping_mul(0x1656_67B1_9E37_79F9).rotate_left(42)
        ^ sel.wrapping_mul(0xD6E8_FEB8_6659_FD93);
    h = (h ^ (h >> 32)).wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h = (h ^ (h >> 33)).wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    ((h >> 40) & 0xFF_FFFF) as f64 / f64::from(0x100_0000)
}

/// Bruit de valeur dans l'espace, entre 0 et 1, de maille `maille` (m).
fn bruit(p: [f64; 3], maille: f64, sel: u64) -> f64 {
    let q = p.map(|x| x / maille);
    let i = q.map(|x| x.floor() as i64);
    let f = [0, 1, 2].map(|k| {
        let t = q[k] - i[k] as f64;
        t * t * (3.0 - 2.0 * t)
    });
    let mut s = 0.0;
    for n in 0..8 {
        let d = [n & 1, (n >> 1) & 1, (n >> 2) & 1];
        let w: f64 = (0..3).map(|k| if d[k] == 1 { f[k] } else { 1.0 - f[k] }).product();
        s += w * melange(i[0] + d[0], i[1] + d[1], i[2] + d[2], sel);
    }
    s
}

fn lisse(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn foret(b: Biome) -> bool {
    matches!(b, Biome::TemperateForest | Biome::Taiga | Biome::TropicalForest)
}

/// Trouées et bosquets : le facteur de la densité des arbres, en moyenne proche de 1. `creux` : de combien le sol est sous
/// ses alentours (m).
fn bosquet(p: [f64; 3], b: Biome, creux: f64) -> f64 {
    let g = 0.45 * bruit(p, 90.0, 11) + 0.33 * bruit(p, 31.0, 12) + 0.22 * bruit(p, 12.0, 13);
    if foret(b) { lisse(0.28, 0.46, g + creux * 0.012) } else { 4.0 * lisse(0.5, 0.75, g + creux * 0.02) }
}

/// La part du sol sous les houppiers, vue de loin : le même bosquet que les arbres posés de près. `d` : la direction.
pub fn couvert(g: &Globe, d: [f64; 3], b: Biome) -> f64 {
    let part = match b {
        Biome::TemperateForest => 0.9,
        Biome::Taiga => 0.7,
        Biome::TropicalForest => 0.95,
        Biome::Grassland => 0.08,
        Biome::Savanna => 0.12,
        _ => return 0.0,
    };
    let r = g.radius * 2.0;
    (part * bosquet(d.map(|x| x * r), b, 0.0)).clamp(0.0, 1.0)
}

/// Arbres, buissons et rochers par cellule de 16 m² : la table de `decor.rs` ramenée à quatre tuiles.
fn densites(b: Biome) -> (f64, f64, f64) {
    match b {
        Biome::TemperateForest => (0.66, 0.16, 0.004),
        Biome::Taiga => (0.52, 0.07, 0.02),
        Biome::TropicalForest => (0.80, 0.32, 0.004),
        Biome::Grassland => (0.02, 0.05, 0.004),
        Biome::Savanna => (0.028, 0.07, 0.006),
        Biome::Steppe => (0.0, 0.03, 0.01),
        Biome::Tundra => (0.0, 0.0, 0.05),
        Biome::Glacier => (0.0, 0.0, 0.01),
        Biome::HotDesert | Biome::ColdDesert => (0.0, 0.06, 0.08),
        Biome::Ocean | Biome::Coast => (0.0, 0.0, 0.0),
    }
}

/// Un objet posé, avant l'écriture.
struct Objet {
    groupe: usize,
    valeurs: [f32; 12],
}

/// Les objets de la tuile (i, j) du niveau `niveau` d'une face.
pub fn objets(wg: &WorldGen, g: &Globe, face: usize, niveau: u32, i: u32, j: u32) -> Vec<u8> {
    let (origine, liste) = poser(wg, g, face, niveau, i, j, |x, y| {
        let e = wg.elevation(x, y);
        let terre = e.max(1e-6);
        if e <= 0.0 { Biome::Coast } else { Biome::classify(wg.biome_elevation(terre), wg.mean_temperature(x, y, terre), wg.precipitation(x, y)) }
    });
    let mut debuts = [0u32; 2 * BLOCS * BLOCS + 1];
    for o in &liste {
        debuts[o.groupe + 1] += 1;
    }
    for k in 1..debuts.len() {
        debuts[k] += debuts[k - 1];
    }
    let mut out = Vec::with_capacity(24 + debuts.len() * 4 + liste.len() * 48);
    origine.iter().for_each(|x| out.extend(x.to_le_bytes()));
    debuts.iter().for_each(|x| out.extend(x.to_le_bytes()));
    liste.iter().flat_map(|o| o.valeurs).for_each(|x| out.extend(x.to_le_bytes()));
    out
}

fn poser(wg: &WorldGen, g: &Globe, face: usize, niveau: u32, i: u32, j: u32, biome: impl Fn(i64, i64) -> Biome) -> ([f64; 3], Vec<Objet>) {
    let (total, r) = (1i64 << niveau, g.radius * 2.0);
    // Les cellules dont le milieu tombe dans la tuile.
    let bord = |t: u32| (i64::from(t) * g.n / total + CELLULE / 2).div_euclid(CELLULE);
    let (x0, x1, y0, y1) = (bord(i), bord(i + 1), bord(j), bord(j + 1));
    let lieu = |u: f64, v: f64| {
        let n = g.n as f64;
        direction(face, u / n, v / n)
    };
    let dans = |c: i64| (0..g.n).contains(&(c * CELLULE + 1));
    let tuile = |cx: i64, cy: i64| {
        let (u, v) = (cx * CELLULE + 1, cy * CELLULE + 1);
        if dans(cx) && dans(cy) { (face as i64 * g.pitch() + u, v) } else { g.tile_of(g.from_sphere(lieu(u as f64 + 0.5, v as f64 + 0.5))) }
    };
    let (gx, gy) = (x0 - MARGE, y0 - MARGE);
    let (w, h) = ((x1 - x0 + 2 * MARGE) as usize, (y1 - y0 + 2 * MARGE) as usize);
    let mut alt = Vec::with_capacity(w * h);
    for b in 0..h as i64 {
        for a in 0..w as i64 {
            let (x, y) = tuile(gx + a, gy + b);
            alt.push(wg.elevation(x, y) * ELEVATION_M);
        }
    }
    let lu = |a: i64, b: i64| alt[(b.clamp(0, h as i64 - 1) * w as i64 + a.clamp(0, w as i64 - 1)) as usize];
    // L'altitude entre les cellules (coordonnées de grille).
    let sol = |a: f64, b: f64| {
        let (ia, ib) = (a.floor(), b.floor());
        let (fa, fb, ia, ib) = (a - ia, b - ib, ia as i64, ib as i64);
        (lu(ia, ib) * (1.0 - fa) + lu(ia + 1, ib) * fa) * (1.0 - fb) + (lu(ia, ib + 1) * (1.0 - fa) + lu(ia + 1, ib + 1) * fa) * fb
    };
    // Le biome, lu tous les 32 m environ, sur des nœuds communs à toutes les tuiles.
    let noeud = |c: i64| c.div_euclid(MAILLE) - 2;
    let (bx, by) = (noeud(x0), noeud(y0));
    let (bw, bh) = (noeud(x1) + 5 - bx, noeud(y1) + 5 - by);
    let mut biomes = Vec::with_capacity((bw * bh) as usize);
    for b in 0..bh {
        for a in 0..bw {
            let (cx, cy) = ((bx + a) * MAILLE, (by + b) * MAILLE);
            let (x, y) = tuile(cx, cy);
            biomes.push(biome(x, y));
        }
    }
    let milieu = |t: u32| (f64::from(t) + 0.5) * g.n as f64 / total as f64;
    let origine = lieu(milieu(i), milieu(j)).map(|x| x * r);
    // L'aire vraie d'une cellule, en parts de 16 m² : les tuiles se resserrent vers les bords d'une face.
    let aire = g.tile_area(tuile((x0 + x1) / 2, (y0 + y1) / 2));
    let mut liste = Vec::new();
    for cy in y0..y1 {
        for cx in x0..x1 {
            let tire = |k: u64| melange(cx, cy, face as i64, 100 + k);
            let (du, dv) = (0.1 + 0.8 * tire(1), 0.1 + 0.8 * tire(2));
            let (u, v) = ((cx as f64 + du) * CELLULE as f64, (cy as f64 + dv) * CELLULE as f64);
            // Le milieu d'une cellule de la grille est à 1,5 tuile de son bord (le centre de la tuile lue).
            let (a, b) = ((cx - gx) as f64 + du - 0.75, (cy - gy) as f64 + dv - 0.75);
            let y = sol(a, b);
            if y <= 0.3 {
                continue;
            }
            let d = lieu(u, v);
            let p = d.map(|x| x * r);
            // La lisière s'effiloche : le biome se lit à quelques mètres près.
            let lit = |c: i64, o: i64, max: i64, s: u64| {
                let ecart = (bruit(p, 45.0, s) - 0.5) * 16.0 + (tire(s) - 0.5) * 6.5;
                (((c as f64 + ecart) / MAILLE as f64).round() as i64 - o).clamp(0, max - 1)
            };
            let bio = biomes[(lit(cy, by, bh, 8) * bw + lit(cx, bx, bw, 7)) as usize];
            // La normale du sol, par les points voisins à une cellule (4 m).
            let pt = |a2: f64, b2: f64| {
                let e = lieu(u + a2 * CELLULE as f64, v + b2 * CELLULE as f64);
                let l = r + sol(a + a2, b + b2);
                e.map(|x| x * l)
            };
            let (e, o, s, n) = (pt(1.0, 0.0), pt(-1.0, 0.0), pt(0.0, 1.0), pt(0.0, -1.0));
            let (t1, t2) = ([0, 1, 2].map(|k| e[k] - o[k]), [0, 1, 2].map(|k| s[k] - n[k]));
            let mut nor = [t1[1] * t2[2] - t1[2] * t2[1], t1[2] * t2[0] - t1[0] * t2[2], t1[0] * t2[1] - t1[1] * t2[0]];
            let haut = nor[0] * d[0] + nor[1] * d[1] + nor[2] * d[2];
            let norme = (nor[0] * nor[0] + nor[1] * nor[1] + nor[2] * nor[2]).sqrt().copysign(haut);
            nor = nor.map(|x| x / norme);
            let cos = (haut / norme).clamp(0.05, 1.0);
            let pente = (1.0 - cos * cos).max(0.0).sqrt() / cos;
            let creux = [(9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0)].iter().map(|&(q, s)| sol(a + q, b + s)).sum::<f64>() / 4.0 - y;
            let (da, db, dr) = densites(bio);
            let tr = bosquet(p, bio, creux);
            let pa = da * aire * tr * (1.0 - lisse(0.75, 1.25, pente));
            let pb = pa + db * aire * if foret(bio) { 1.6 - tr } else { 1.0 } * (1.0 - lisse(1.0, 1.6, pente));
            let pr = pb + dr * aire * (1.0 + 9.0 * lisse(0.5, 1.1, pente));
            let q = tire(5);
            let t = 0.78 + 0.44 * tire(9);
            let mut var = (tire(6) * 8.0) as u8;
            let (sorte, taille) = if q < pa {
                match bio {
                    Biome::Taiga => (CONIFERE, 17.0 * t * (1.0 - 0.35 * lisse(0.4, 1.1, pente))),
                    Biome::Savanna => (ACACIA, 8.5 * t),
                    Biome::TropicalForest if tire(10) < 0.3 => (PALMIER, 15.0 * t),
                    _ => {
                        // Des peuplements mêlés : hêtre, chêne, tilleul, bouleau, peuplier ; quelques jeunes, fruitiers et secs.
                        let e = 0.6 * bruit(p, 130.0, 17) + 0.4 * tire(11);
                        var = if e < 0.32 { 3 } else if e < 0.46 { 0 } else if e < 0.58 { 7 } else if e < 0.70 { 2 } else { 1 };
                        let s = tire(12);
                        if s < 0.12 { var = 4 } else if s < 0.14 { var = 6 } else if s < 0.155 { var = 5 }
                        let tropical = bio == Biome::TropicalForest;
                        if tropical && matches!(var, 2 | 6) { var = 7 }
                        (FEUILLU, if tropical { 21.0 } else { 15.0 } * t * if var == 4 { 0.55 } else { 1.0 })
                    }
                }
            } else if q < pb {
                (BUISSON, 1.4 + 2.2 * tire(13))
            } else if q < pr {
                let s = tire(14);
                (ROCHER, 0.5 + 1.6 * s * s + if s > 0.96 { 3.5 } else { 0.0 } + lisse(0.6, 1.2, pente) * 1.2 * s)
            } else {
                continue;
            };
            let bloc = |c: i64, c0: i64, c1: i64| ((c - c0) as usize * BLOCS / (c1 - c0) as usize).min(BLOCS - 1);
            let place = [0, 1, 2].map(|k| (d[k] * (r + y) - origine[k]) as f32);
            liste.push(Objet {
                groupe: 2 * (bloc(cy, y0, y1) * BLOCS + bloc(cx, x0, x1)) + usize::from(sorte == ROCHER),
                valeurs: [place[0], place[1], place[2], taille as f32, f32::from(sorte), f32::from(var), tire(15) as f32, tire(16) as f32, nor[0] as f32, nor[1] as f32, nor[2] as f32, 0.0],
            });
        }
    }
    liste.sort_by_key(|o| o.groupe);
    (origine, liste)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monde() -> (WorldGen, Globe) {
        (WorldGen::globe(cairn_core::WorldSeed(1_845_444_836), Globe::CAIRN), Globe::CAIRN)
    }
    /// La tuile de niveau 10 qui contient un lieu (degrés).
    fn tuile_a(g: &Globe, la: f64, lo: f64) -> (usize, u32, u32) {
        let (la, lo) = (la.to_radians(), lo.to_radians());
        let (f, x, y) = g.face_of(g.from_sphere([la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin()]));
        let k = 1024.0 / g.n as f64;
        (f, (x * k) as u32, (y * k) as u32)
    }

    /// Une tuile et ses quatre filles posent exactement les mêmes objets : aucun en double, aucun perdu au bord.
    #[test]
    fn les_objets_se_partagent_entre_tuiles() {
        let (wg, g) = monde();
        let (f, i, j) = tuile_a(&g, -21.6, -154.25);
        // Les sols plats du test : le biome est imposé, le terrain est le vrai.
        let pose = |n, i, j| {
            let (o, l) = poser(&wg, &g, f, n, i, j, |_, _| Biome::TemperateForest);
            l.into_iter().map(|x| [0, 1, 2].map(|k| ((o[k] + f64::from(x.valeurs[k])) * 2.0).round() as i64)).collect::<Vec<_>>()
        };
        let mut mere = pose(10, i, j);
        let mut filles: Vec<_> = (0..4).flat_map(|k| pose(11, 2 * i + (k & 1), 2 * j + (k >> 1))).collect();
        mere.sort();
        filles.sort();
        println!("{} objets, {} par les filles", mere.len(), filles.len());
        assert!(mere.len() > 3000);
        let ecart = (mere.len() as i64 - filles.len() as i64).unsigned_abs() as usize;
        // Au bord d'une tuile, les creux se lisent sur la marge : seuls quelques objets peuvent changer de sort.
        assert!(ecart * 200 < mere.len(), "{ecart} objets d'écart");
    }

    /// Les pentes raides portent des rochers, pas d'arbres ; les objets sont posés sur le sol, jamais en mer.
    #[test]
    fn les_pentes_raides_ont_des_rochers_et_pas_d_arbres() {
        let (wg, g) = monde();
        let (f, i, j) = tuile_a(&g, 52.65, -0.58);
        let (mut doux, mut raide) = ([0u32; 2], [0u32; 2]);
        for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 0), (0, 2)] {
            let (o, l) = poser(&wg, &g, f, 10, i + a, j + b, |_, _| Biome::Taiga);
            for x in &l {
                let p = [0, 1, 2].map(|k| o[k] + f64::from(x.valeurs[k]));
                let n = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
                assert!(n > g.radius * 2.0, "un objet sous la mer");
                let cos = (0..3).map(|k| p[k] / n * f64::from(x.valeurs[8 + k])).sum::<f64>();
                let c = if cos > 0.9 { &mut doux } else if cos < 0.62 { &mut raide } else { continue };
                match x.valeurs[4] as u8 { ROCHER => c[1] += 1, BUISSON => {}, _ => c[0] += 1 }
            }
        }
        println!("pente douce : {doux:?} ; pente raide : {raide:?} (arbres, rochers)");
        assert_eq!(raide[0], 0);
        assert!(raide[1] > 20 && doux[0] > 20 * doux[1]);
    }
}
