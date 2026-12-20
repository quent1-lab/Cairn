//! J2-a2 : le générateur sur le globe (`docs/domaines/monde/chantiers/J2-a2.md`, « Critères » 1, 3 et 4).

use cairn_core::{Portable, WorldSeed};
use cairn_core::globe::Globe;
use cairn_worldgen::{AltitudeConfig, AltitudeField, WorldGen};
use std::f64::consts::PI;

const G: Globe = Globe::CAIRN;
const SEEDS: [u64; 4] = [42, 7, 1337, 2024];

/// La tuile `(u, v)` de la face `f`.
fn tuile(f: i64, u: i64, v: i64) -> (i64, i64) {
    (f * G.pitch() + u, v)
}

/// La position du point de latitude et longitude données (degrés).
fn point(lat: f64, lon: f64) -> (f64, f64) {
    let (la, lo) = (lat.to_radians(), lon.to_radians());
    G.from_sphere([la.cos_p() * lo.cos_p(), la.cos_p() * lo.sin_p(), la.sin_p()])
}

/// Critère 1 : deux générateurs du même globe et de la même seed rendent les mêmes bits, en des tuiles des six faces,
/// au centre, sur les arêtes et aux coins.
#[test]
fn le_globe_est_une_fonction_pure_de_la_seed() {
    let n = G.n;
    let a = WorldGen::globe(WorldSeed(42), G);
    let b = WorldGen::globe(WorldSeed(42), G);
    for f in 0..6 {
        for (u, v) in [(n / 2, n / 2), (0, 0), (n - 1, n - 1), (0, n / 3), (n - 1, 2 * n / 3), (n / 5, 0)] {
            let (x, y) = tuile(f, u, v);
            let (ea, eb) = (a.elevation(x, y), b.elevation(x, y));
            assert_eq!(ea.to_bits(), eb.to_bits());
            assert_eq!(a.mean_temperature(x, y, ea).to_bits(), b.mean_temperature(x, y, eb).to_bits());
            assert_eq!(a.humidity(x, y).to_bits(), b.humidity(x, y).to_bits());
            assert_eq!(a.biome(x, y), b.biome(x, y));
            assert_eq!(a.rock_type(x, y), b.rock_type(x, y));
        }
    }
}

/// Une paire de tuiles voisines.
type Paire = ((i64, i64), (i64, i64));

/// Les paires à comparer, par arête du cube (12, chacune vue de la face de plus petit numéro) puis les coins : pour
/// chaque arête, `(couture, intérieur)` en 40 points répartis le long de l'arête (la tuile du bord et sa voisine de
/// l'autre face ; la même tuile et sa voisine vers l'intérieur) ; pour les coins, la tuile de chaque coin de face et
/// ses voisines des autres faces (couture), et pour chacune la voisine opposée dans sa face (intérieur), regroupées.
fn paires() -> Vec<(String, Vec<Paire>, Vec<Paire>)> {
    let n = G.n;
    let face = |t: (i64, i64)| t.0.div_euclid(G.pitch());
    let mut groupes = Vec::new();
    let (mut coins_c, mut coins_i) = (Vec::new(), Vec::new());
    for f in 0..6 {
        for (nom, du, dv) in [("u = n", 1, 0), ("u = 0", -1, 0), ("v = 0", 0, -1), ("v = n", 0, 1)] {
            let (mut couture, mut interieur) = (Vec::new(), Vec::new());
            for q in 1..=40 {
                let k = q * n / 41;
                let (u, v) = match (du, dv) {
                    (1, 0) => (n - 1, k),
                    (-1, 0) => (0, k),
                    (0, -1) => (k, 0),
                    _ => (k, n - 1),
                };
                let t = tuile(f, u, v);
                let dehors = G.neighbor(t, du, dv).expect("voisin d'arête");
                assert_ne!(face(dehors), f);
                couture.push((t, dehors));
                interieur.push((t, tuile(f, u - du, v - dv)));
            }
            if face(couture[0].1) > f {
                groupes.push((format!("face {f}, arête {nom}"), couture, interieur));
            }
        }
        for (u, v) in [(0, 0), (n - 1, 0), (0, n - 1), (n - 1, n - 1)] {
            let t = tuile(f, u, v);
            for du in -1..=1 {
                for dv in -1..=1 {
                    if (du, dv) == (0, 0) {
                        continue;
                    }
                    // La paire de couture et sa paire miroir, dans la face (la même tuile et sa voisine dans la
                    // direction opposée), comme aux arêtes. Avant HUM-2a, l'intérieur prenait toutes les voisines de la
                    // face, dans toutes les directions : sur le champ lisse de la grille d'humidité, l'écart entre
                    // voisines suit la direction de la paire par rapport à la pente, et le groupe des coins sortait à
                    // 3,1 fois l'intérieur (seed 42) sans aucun saut (`cibles` : 0 marche aux coutures).
                    if let Some(w) = G.neighbor(t, du, dv) {
                        if face(w) != f {
                            coins_c.push((t, w));
                            coins_i.push((t, tuile(f, u - du, v - dv)));
                        }
                    }
                }
            }
        }
    }
    groupes.push(("coins".to_string(), coins_c, coins_i));
    groupes
}

/// La médiane des écarts du champ entre les tuiles de chaque paire. Les écarts entre tuiles voisines s'étalent sur sept
/// ordres de grandeur (10⁻¹⁰ pour la pente du champ, 10⁻³ pour les marches de l'humidité, `HUM-0`) : un centile haut
/// tiré de 40 paires est instable. Le 90ᵉ centile (J2-a2) a tenu tant que les fronts étaient rares ; à l'échelle des
/// continents du globe (J2-b1 : plus de côtes, plus de fronts), il a donné des arêtes saines à 3,5 et 4,1 fois
/// l'intérieur (seed 42, face 3, arête v = 0 : 0,97 sur 400 paires, médianes égales). Un défaut de couture touche
/// toutes les paires de son arête (vent tourné : 10³ à 10⁶ fois l'intérieur) : la médiane le voit, les fronts non.
fn mediane_ecart(w: &WorldGen, paires: &[Paire], champ: &dyn Fn(&WorldGen, (i64, i64)) -> f64) -> f64 {
    let mut v: Vec<f64> = paires.iter().map(|&(a, b)| (champ(w, a) - champ(w, b)).abs()).collect();
    v.sort_by(|a, b| a.total_cmp(b));
    v[(v.len() - 1) / 2]
}

/// Critère 3 (révisé après la contre-lecture) : sur **chaque arête** de chaque face et aux coins, l'écart d'altitude et
/// l'écart d'humidité entre tuiles voisines de part et d'autre de la couture ont le même ordre qu'à l'intérieur :
/// médiane aux coutures ≤ 3 × celle de l'intérieur + 10⁻⁸, sur 4 seeds (90ᵉ centile et plancher 10⁻¹² jusqu'à J2-b1,
/// voir [`mediane_ecart`]). Le plancher : là où le champ est constant (humidité saturée), la médiane de l'intérieur
/// vaut 0 ; 10⁻⁸, c'est dix fois l'écart ordinaire de l'humidité entre voisines (4·10⁻¹⁰ à 10⁻⁹) et 10⁴ fois sous
/// le défaut du vent tourné (seed 7, coins : 2·10⁻⁹ contre 0 avant J2-b1).
#[test]
fn le_globe_n_a_pas_de_couture() {
    let groupes = paires();
    let mut echecs = Vec::new();
    let mut pire = 0.0f64;
    for seed in SEEDS {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let alt = |w: &WorldGen, t: (i64, i64)| w.elevation(t.0, t.1);
        let hum = |w: &WorldGen, t: (i64, i64)| w.humidity(t.0, t.1);
        for (nom_champ, champ) in [("altitude", &alt as &dyn Fn(&WorldGen, (i64, i64)) -> f64), ("humidité", &hum)] {
            for (nom, couture, interieur) in &groupes {
                let (c, i) = (mediane_ecart(&w, couture, champ), mediane_ecart(&w, interieur, champ));
                if i > 0.0 {
                    pire = pire.max(c / i);
                }
                if c > 3.0 * i + 1e-8 {
                    echecs.push(format!("seed {seed}, {nom_champ}, {nom} : coutures {c:.3e}, intérieur {i:.3e}"));
                }
            }
        }
    }
    println!("pire rapport coutures / intérieur : {pire:.2}");
    assert!(echecs.is_empty(), "{} groupes en échec :\n{}", echecs.len(), echecs.join("\n"));
}

/// Critère 4 : le vent est vrai sur toutes les faces. Le sens se lit sans passer par `north` : on avance d'un pas dans
/// le sens du vent et l'on regarde la latitude et la longitude d'arrivée.
#[test]
fn le_vent_suit_l_est_et_le_pole_sur_toutes_les_faces() {
    let w = WorldGen::globe(WorldSeed(42), G);
    let wind = &w.wind;
    // (latitude, longitude, vers l'est ?, vers le pôle ?) : alizés à 15°, vents d'ouest à 45°, vents polaires à 75°.
    let mut cas = Vec::new();
    for lon in [0.0, 30.0, 100.0, 200.0, 290.0] {
        cas.push((15.0, lon, false, false));
        cas.push((-15.0, lon, false, false));
        cas.push((45.0, lon, true, true));
        cas.push((-45.0, lon, true, true));
        cas.push((75.0, lon, false, false));
        cas.push((-75.0, lon, false, false));
    }
    for (lat, lon, est, pole) in cas {
        let p = point(lat, lon);
        let (vx, vy) = wind.wind_globe(&G, p);
        let (q, _) = G.advance(p, (vx * 100.0, vy * 100.0));
        let ((la0, lo0), (la1, lo1)) = (G.lat_lon(p), G.lat_lon(q));
        let dlon = (lo1 - lo0 + 3.0 * PI).rem_euclid(2.0 * PI) - PI;
        let vers_pole = la1.abs() > la0.abs();
        let face = G.face_of(p).0;
        assert_eq!(dlon > 0.0, est, "({lat}, {lon}), face {face} : Δlon {dlon:.2e}");
        assert_eq!(vers_pole, pole, "({lat}, {lon}), face {face} : lat {la0:.6} → {la1:.6}");
    }
}


/// J2-a2, contre-lecture (V5) : la part de terres du globe dépend de la seed et n'est pas plafonnée. Centré sur
/// l'origine du bruit (un sommet du réseau, où le bruit de gradient vaut 0), le globe avait une continentalité presque
/// nulle pour toutes les seeds : jamais plus de 40 % de terres sur 200 seeds. Sur 16 seeds, au moins un globe doit
/// dépasser 45 % de terres (centre décalé : 14 sur 40 au-dessus de 40 %, 8 au-dessus de 60 %).
///
/// Le test lit le défaut là où il se voyait, à l'échelle des continents du plan (3 000 km) : à l'échelle du globe
/// (J2-b1, 350 km), la part de terres se resserre autour de 30 % et ne départage plus les deux centres.
#[test]
fn la_part_de_terres_depend_de_la_seed() {
    let n_pts = 2_000usize;
    let or = PI * (3.0 - 5f64.sqrt());
    let mut parts = Vec::new();
    for seed in 0..16u64 {
        let mut w = WorldGen::globe(WorldSeed(seed), G);
        w.altitude = AltitudeField::with_config(WorldSeed(seed), AltitudeConfig::default());
        let terre = (0..n_pts)
            .filter(|&k| {
                let z = 1.0 - 2.0 * (k as f64 + 0.5) / n_pts as f64;
                let r = (1.0 - z * z).sqrt();
                let (s, c) = (or * k as f64).sin_cos_p();
                let t = G.tile_of(G.from_sphere([r * c, r * s, z]));
                w.elevation(t.0, t.1) > 0.0
            })
            .count();
        parts.push(terre as f64 / n_pts as f64);
    }
    let max = parts.iter().cloned().fold(0.0, f64::max);
    assert!(max > 0.45, "parts de terres sur 16 seeds : {parts:.2?}");
}


/// Les terres d'un seul tenant du globe, sur une grille de 6 × m × m cellules (4-voisinage, à travers les arêtes) :
/// part de terres et aires en part de la surface, décroissantes.
fn terres(w: &WorldGen, m: i64) -> (f64, Vec<f64>) {
    let n = G.n;
    let k = n / m;
    let idx = |f: i64, i: i64, j: i64| ((f * m + j) * m + i) as usize;
    let mut terre = vec![false; (6 * m * m) as usize];
    let mut aire = vec![0.0; (6 * m * m) as usize];
    let mut tot = 0.0;
    for f in 0..6 {
        for j in 0..m {
            for i in 0..m {
                let t = (f * G.pitch() + i * k + k / 2, j * k + k / 2);
                aire[idx(f, i, j)] = G.tile_area(t);
                tot += G.tile_area(t);
                terre[idx(f, i, j)] = w.elevation(t.0, t.1) > 0.0;
            }
        }
    }
    let voisin = |f: i64, i: i64, j: i64, di: i64, dj: i64| -> usize {
        let (i2, j2) = (i + di, j + dj);
        if (0..m).contains(&i2) && (0..m).contains(&j2) {
            return idx(f, i2, j2);
        }
        let u = if di > 0 { n - 1 } else if di < 0 { 0 } else { i * k + k / 2 };
        let v = if dj > 0 { n - 1 } else if dj < 0 { 0 } else { j * k + k / 2 };
        let t = G.neighbor((f * G.pitch() + u, v), di, dj).expect("voisin d'arête");
        let (f2, u2) = (t.0.div_euclid(G.pitch()), t.0.rem_euclid(G.pitch()));
        idx(f2, (u2 / k).min(m - 1), (t.1 / k).min(m - 1))
    };
    let mut vu = vec![false; terre.len()];
    let mut aires = Vec::new();
    let mut a_terre = 0.0;
    for s in 0..terre.len() {
        if !terre[s] || vu[s] {
            continue;
        }
        vu[s] = true;
        let mut pile = vec![s];
        let mut a = 0.0;
        while let Some(q) = pile.pop() {
            a += aire[q];
            let q = q as i64;
            let (f, j, i) = (q / (m * m), (q / m) % m, q % m);
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let r = voisin(f, i, j, di, dj);
                if terre[r] && !vu[r] {
                    vu[r] = true;
                    pile.push(r);
                }
            }
        }
        a_terre += a;
        aires.push(a / tot);
    }
    aires.sort_by(|a, b| b.total_cmp(a));
    (a_terre / tot, aires)
}

/// J2-b1 : le globe a plusieurs terres séparées par des mers (BRIEF §2.1). Mesuré sur les seeds 0 à 7, grille de 8 km
/// (`globe_formes echelles 0..8 60`) : au moins 4 terres de 0,1 % de la surface sur 7/8 à 350 km, 4/8 à 500 km, 1/8 à
/// 700 km, 1/8 à 3 000 km ; plus grande terre sous 70 % des terres sur 8/8 à 350 km, 2/8 à 500 et 700 km, 0/8 à
/// 3 000 km. Le test exige 6 sur 8 pour chacun : il sépare l'échelle retenue de ses voisines, pas seulement du plan.
#[test]
fn le_globe_a_plusieurs_terres() {
    let (mut plusieurs, mut partagees, mut lignes) = (0, 0, Vec::new());
    for seed in 0..8u64 {
        let w = WorldGen::globe(WorldSeed(seed), G);
        let (p, aires) = terres(&w, 60);
        let n = aires.iter().filter(|&&a| a >= 0.001).count();
        let grande = if p > 0.0 { aires[0] / p } else { 1.0 };
        plusieurs += (n >= 4) as usize;
        partagees += (grande < 0.7) as usize;
        lignes.push(format!("seed {seed} : terres {:.0} %, {n} terres ≥ 0,1 %, plus grande {:.0} %", p * 100.0, grande * 100.0));
    }
    assert!(plusieurs >= 6 && partagees >= 6, "{plusieurs}/8 à ≥ 4 terres, {partagees}/8 sous 70 % :\n{}", lignes.join("\n"));
}

/// HUM-0a : l'humidité est continue à travers une arête du cube près d'un coin (seed 2024, de la face 4 à la face 1,
/// à 10 % du coin), où les grilles des deux faces ne sont pas tournées d'un quart de tour l'une par rapport à l'autre.
/// Des trajets parallèles orientés sur la grille y sautaient de 3·10⁻² (altitude continue, 1,6·10⁻⁵ d'une tuile à
/// l'autre) ; orientés sur le nord et l'est locaux, ils passent l'arête sans saut. Le test des coutures, qui juge la
/// médiane par arête, ne voyait pas ce défaut d'un point.
#[test]
fn l_humidite_passe_l_arete_sans_saut() {
    let w = WorldGen::globe(WorldSeed(2024), G);
    let (mut p, mut d) = ((4.0 * G.pitch() as f64 + 239_988.5, 24_646.5), (1.0, 0.0));
    let mut h = Vec::new();
    for _ in 0..24 {
        let t = G.tile_of(p);
        h.push(w.humidity(t.0, t.1));
        (p, d) = G.advance(p, d);
    }
    let pire = h.windows(2).map(|x| (x[1] - x[0]).abs()).fold(0.0, f64::max);
    assert!(pire < 1e-4, "saut de {pire:.2e} à l'arête : {h:?}");
}

/// PLU-c (`docs/domaines/monde/chantiers/PLU.md`) : la pluie de la saison passe par les moments de l'année et en garde
/// la moyenne (la pluie annuelle, à l'arrondi près) ; aux tropiques (5-25°, terres de la seed 42), elle a une saison :
/// l'écart entre les moments extrêmes (c = ± 0,87), rapporté à la pluie annuelle, vaut en moyenne ≈ 1,7 × r1, r1 mesuré
/// 0,15-0,28 (PLU-b) : entre 0,1 et 1,5. Une pluie sans saison rendrait 0.
#[test]
fn la_pluie_a_une_saison_dont_la_moyenne_est_la_pluie_de_l_annee() {
    let w = WorldGen::globe(WorldSeed(42), G);
    let noeuds = w.rain_cycle_globe(&G).nodes().to_vec();
    assert_eq!(noeuds.len(), 3, "3 moments de l'année en service");
    let (mut n, mut ecart) = (0usize, 0.0);
    for lat in 5..25 {
        for lon in (-180..180).step_by(3) {
            for s in [1.0, -1.0] {
                let (x, y) = G.tile_of(point(s * (lat as f64 + 0.5), lon as f64));
                if w.elevation(x, y) <= 0.0 {
                    continue;
                }
                let annuelle = w.precipitation(x, y);
                let p: Vec<f64> = noeuds.iter().map(|&c| w.seasonal_precipitation(x, y, c).unwrap()).collect();
                let moyenne = p.iter().sum::<f64>() / p.len() as f64;
                assert!((moyenne / annuelle - 1.0).abs() < 1e-9, "({x}, {y}) : moyenne {moyenne}, annuelle {annuelle}");
                ecart += (p[0] - p[2]).abs() / annuelle;
                n += 1;
            }
        }
    }
    let ecart = ecart / n as f64;
    assert!(n > 200, "{n} tuiles de terre");
    assert!((0.1..1.5).contains(&ecart), "écart relatif moyen des moments extrêmes : {ecart:.3} sur {n} tuiles");
}
