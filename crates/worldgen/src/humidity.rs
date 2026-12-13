//! Couche 4 du pipeline : l'humidité, par advection le long du vent.
//!
//! Pour connaître l'humidité en un point, on remonte le vent sur quelques
//! milliers de tuiles (d'où vient l'air ?), puis on rejoue le trajet dans le
//! sens du vent en transportant une masse d'humidité :
//!
//! - au-dessus de l'**océan**, l'air se recharge (évaporation, saturante) ;
//! - au-dessus des **terres**, il se décharge lentement (pluie de base), et la terre lui rend la part de cette pluie
//!   qui s'évapore (HUM-1a) : elle ne rend jamais plus qu'elle n'a reçu ;
//! - à chaque **montée de relief**, il se décharge brutalement (pluie
//!   orographique) — l'air qui franchit une chaîne arrive sec de l'autre
//!   côté : c'est l'**ombre pluviométrique**, et c'est elle qui place les
//!   déserts derrière les montagnes.
//!
//! Aucun bruit dédié : l'humidité est entièrement dérivée des couches
//! altitude et vent. Coût : `steps` évaluations d'altitude par requête —
//! cher ; sera calculé sur macro-grille et mis en cache au chunking.

use std::cell::RefCell;

use cairn_core::scale::km_to_tiles;

use cairn_core::globe::{Globe, Pos};

use crate::altitude::AltitudeField;
use crate::fbm::Point;
use crate::pipeline::SEA_ELEVATION;
use crate::wind::WindField;

thread_local! {
    // Tampon de travail de l'advection, réutilisé d'un appel à l'autre pour
    // éviter une allocation tas par échantillon (le rendu du client en
    // produirait des dizaines de milliers par image). `thread_local!` donne un
    // tampon propre à chaque thread — donc pas de partage à synchroniser — et
    // son contenu est intégralement réécrit à chaque appel, sans effet sur le
    // déterminisme. Le `const { }` rend l'initialiseur constant (idiome depuis
    // Rust 1.59, plus léger qu'un `lazy` à la première lecture).
    static PATH_ELEVATIONS: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
}

pub struct HumidityConfig {
    /// Nombre de pas de la remontée au vent.
    pub steps: usize,
    /// Longueur d'un pas en tuiles (portée totale = steps × step_tiles × |vent|).
    pub step_tiles: f64,
    /// Recharge par pas au-dessus de l'océan (fraction du déficit).
    pub ocean_evaporation: f64,
    /// Part de la pluie tombée sur les terres qui retourne à l'air par évaporation (ET / P), HUM-1a. Avant, la terre
    /// rendait 1,5 % du déficit de l'air à chaque pas, quelle que soit l'eau reçue : elle créait de l'eau (ET / P
    /// infini pour l'air sec), et un intérieur loin de toute mer ne séchait jamais sous 0,6.
    pub land_recycling: f64,
    /// Décharge de base par pas au-dessus des terres.
    pub base_rainout: f64,
    /// Décharge supplémentaire par unité d'élévation gravie en un pas.
    pub orographic_rainout: f64,
    /// Montée minimale (par pas) pour déclencher la pluie orographique :
    /// filtre les ondulations du bruit de relief, sinon chaque bosse
    /// essore l'air et l'ombre pluviométrique se noie dans une aridité
    /// générale.
    pub orographic_threshold: f64,
    /// Diffusion latérale : 0 = trajet unique (calcul brut) ; sinon, le trajet central et quatre trajets parallèles
    /// partis aux quatre points cardinaux, à `lateral_samples × lateral_step`, dont on moyenne
    /// l'humidité. Lisse les stries d'advection. Coût × 5.
    ///
    /// Depuis HUM-0a (2026-12-13), les décalages ne dépendent plus du vent : ils tiennent lieu d'une diffusion, qui
    /// s'étale autant pendant la durée fixe du trajet quel que soit le vent, et dans toutes les directions. Avant, ils
    /// suivaient la perpendiculaire normalisée du vent, qui pivotait d'un coup là où le vent change de direction en
    /// s'annulant (l'équateur : un saut de 0,21 mesuré). Sur le globe, la croix suit le nord et l'est locaux, et non la
    /// grille, dont les repères des deux faces d'une arête ne diffèrent pas d'un quart de tour près des coins.
    pub lateral_samples: usize,
    /// Pas des décalages latéraux, en tuiles (le rayon est `lateral_samples × lateral_step`).
    pub lateral_step: f64,
}

impl Default for HumidityConfig {
    fn default() -> Self {
        Self {
            // Portée = steps × step_tiles ≈ 256 km : distance de pénétration
            // de l'humidité océanique dans les terres (intérieurs profonds
            // secs). Le pas de 4 km reste assez fin pour résoudre les
            // barrières montagneuses (larges de dizaines de km) — l'ombre
            // pluviométrique en dépend.
            steps: 64,
            step_tiles: km_to_tiles(4.0),
            ocean_evaporation: 0.15,
            // ET / P des terres : 0,62 à 0,70 en moyenne mondiale (`docs/domaines/monde/SOURCES.md`, « Bilan d'eau
            // des terres ») ; le milieu, choix de Claude (HUM-1a). Un seul rapport pour tous les climats : sur Terre,
            // il va d'environ 0,5 en climat humide à 1 au désert (Budyko).
            land_recycling: 0.65,
            base_rainout: 0.01,
            orographic_rainout: 2.5,
            orographic_threshold: 0.01,
            // Diffusion latérale : 5 trajets, dont 4 à 8 km. L'écart doit être à
            // l'échelle des features de terrain (relief ~150 km) pour lisser
            // les stries d'advection ; un écart sous-pixel ne fait rien.
            // La vraie diffusion sur grille (moins chère) viendra avec le
            // précalcul macro-grille du chunking.
            lateral_samples: 2,
            lateral_step: km_to_tiles(4.0),
        }
    }
}

/// Humidité de l'air arrivant en (x, y), dans [0, 1].
///
/// Moyenne de cinq advections parallèles, la centrale et quatre décalées aux points cardinaux (voir
/// [`HumidityConfig::lateral_samples`]) : c'est cette diffusion qui gomme les stries que produirait un trajet unique.
pub fn humidity(
    altitude: &AltitudeField,
    wind: &WindField,
    cfg: &HumidityConfig,
    x: i64,
    y: i64,
) -> f64 {
    if cfg.lateral_samples == 0 {
        return advect(altitude, wind, cfg, x as f64, y as f64);
    }
    let r = cfg.lateral_samples as f64 * cfg.lateral_step;
    let mut sum = advect(altitude, wind, cfg, x as f64, y as f64);
    for (dx, dy) in CARDINAL {
        sum += advect(altitude, wind, cfg, x as f64 + dx * r, y as f64 + dy * r);
    }
    sum / 5.0
}

/// Les quatre directions des trajets parallèles (HUM-0a) : au plan, dans le repère de la grille (x vers l'est, y vers
/// le nord) ; sur le globe, en (est, nord) locaux.
const CARDINAL: [(f64, f64); 4] = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];

/// Une advection unique : remontée au vent puis transport de l'humidité.
fn advect(altitude: &AltitudeField, wind: &WindField, cfg: &HumidityConfig, x: f64, y: f64) -> f64 {
    PATH_ELEVATIONS.with(|scratch| {
        let elevations = &mut *scratch.borrow_mut();
        elevations.clear();

        // 1. Remontée au vent : on retrace le chemin qu'a suivi l'air pour
        // arriver ici, en relevant l'altitude à chaque pas. Le déplacement est
        // proportionnel au vent : dans les zones de calme, l'air ne vient pas
        // de loin — les terres y restent sèches. On mémorise les altitudes
        // (et non les positions) : c'est tout ce dont le rejeu a besoin, et le
        // tampon reste réutilisable tel quel.
        let (mut px, mut py) = (x, y);
        elevations.push(altitude.elevation(px.round() as i64, py.round() as i64));
        for _ in 0..cfg.steps {
            let (vx, vy) = wind.wind(px.round() as i64, py.round() as i64);
            px -= vx * cfg.step_tiles;
            py -= vy * cfg.step_tiles;
            elevations.push(altitude.elevation(px.round() as i64, py.round() as i64));
        }

        replay(cfg, elevations)
    })
}

/// Rejeu du trajet dans le sens du vent (des altitudes les plus en amont vers le point courant), humidité
/// transportée ; `elevations` va du point vers l'amont.
///
/// Le rejeu va **pas par pas** (HUM-0a) : chaque pas, entre deux points relevés, porte une part de mer lue sur
/// l'interpolation linéaire de l'altitude entre ses deux bouts ([`sea_fraction`]). Un point qui franchit la côte
/// fait glisser cette part sur la longueur d'un pas au lieu de basculer d'un coup : l'humidité reste continue
/// quand le point d'arrivée se déplace d'une tuile (avant, elle sautait d'environ 5·10⁻³ à chaque franchissement).
fn replay(cfg: &HumidityConfig, elevations: &[f64]) -> f64 {
    let mut moisture: f64 = 0.0;
    let mut upwind = elevations.iter().rev();
    let Some(&first) = upwind.next() else { return 0.0 };
    let mut from = first;
    for &to in upwind {
        let sea = sea_fraction(from, to);
        moisture += sea * cfg.ocean_evaporation * (1.0 - moisture);
        // La montée du pas, depuis le niveau de la mer quand il part du large : nulle si le pas finit en mer.
        let uplift = (to - from.max(0.0) - cfg.orographic_threshold).max(0.0);
        let rainout = ((1.0 - sea) * cfg.base_rainout + cfg.orographic_rainout * uplift).min(1.0);
        // La pluie du pas tombe toute sur les terres (la pluie de base sur leur part du pas ; l'orographique naît d'une
        // montée, qui finit à terre) ; la terre en rend la part `land_recycling` à l'air (HUM-1a).
        moisture -= moisture * rainout * (1.0 - cfg.land_recycling);
        from = to;
    }
    moisture.clamp(0.0, 1.0)
}

/// La part d'un pas qui passe au-dessus de la mer, l'altitude allant linéairement de `a` à `b` (HUM-0a).
///
/// La côte a une **épaisseur** en altitude, [`COAST_THICKNESS`] : la part de mer d'un point passe de 1 à 0 en rampe sur
/// cette épaisseur autour du niveau de la mer, et le pas en prend la moyenne exacte (primitive de la rampe). Sans
/// elle, un pas dont les deux bouts frôlent le niveau de la mer (côte plate et découpée) verrait sa part de mer
/// `a / (a − b)` basculer de plusieurs dixièmes pour 10⁻⁵ d'altitude, et l'humidité sauter encore d'une tuile à
/// l'autre (mesuré : 10⁻³, `docs/domaines/monde/chantiers/HUM-0.md`).
fn sea_fraction(a: f64, b: f64) -> f64 {
    let d = COAST_THICKNESS;
    let ramp = |e: f64| (0.5 - e / d).clamp(0.0, 1.0);
    // Primitive de la rampe, nulle en 0.
    let primitive = |e: f64| {
        if e <= -d / 2.0 {
            e + d / 8.0
        } else if e >= d / 2.0 {
            d / 8.0
        } else {
            0.5 * e - e * e / (2.0 * d)
        }
    };
    if (b - a).abs() < 1e-9 {
        ramp(0.5 * (a + b))
    } else {
        (primitive(b) - primitive(a)) / (b - a)
    }
}

/// L'épaisseur de la côte en élévation normalisée (1,0 = 4 000 m) : 0,0025, soit 10 m, l'ordre du marnage et des
/// estrans. Choix de Claude, non sourcé (HUM-0a) : un paramètre de discrétisation, qui borne la sensibilité de la part
/// de mer à l'altitude (au plus 1 / 0,0025 par unité d'élévation) sans déplacer la côte à l'échelle d'un pas de 4 km.
pub const COAST_THICKNESS: f64 = 0.0025;

/// Humidité de l'air arrivant à la tuile `(x, y)` de l'atlas du globe, dans [0, 1] (J2-a2) : la même advection que
/// [`humidity`], sur la sphère. Le vent se lit dans le repère de la grille au point ([`WindField::wind_globe`]), la
/// remontée suit les grands cercles ([`Globe::advance`], pas vrai de `step_tiles`), et les trajets parallèles partent
/// de points décalés sur la sphère aux quatre points cardinaux (nord et est locaux). La tuile doit être sur le globe.
pub fn humidity_globe(
    altitude: &AltitudeField,
    wind: &WindField,
    cfg: &HumidityConfig,
    globe: &Globe,
    centre: [f64; 3],
    x: i64,
    y: i64,
) -> f64 {
    let start = (x as f64 + 0.5, y as f64 + 0.5);
    if cfg.lateral_samples == 0 {
        return advect_globe(altitude, wind, cfg, globe, centre, start);
    }
    // Les points cardinaux géographiques (nord et est locaux), pas ceux de la grille : près d'un coin du cube, les
    // repères des deux faces d'une arête ne diffèrent pas d'un quart de tour, et une croix orientée sur la grille y
    // sautait (HUM-0a, transects ciblés : 3·10⁻² à une couture). Seul le pôle exact, où le nord n'est pas défini, reste
    // un point singulier.
    let r = cfg.lateral_samples as f64 * cfg.lateral_step;
    let (nx, ny) = globe.north(start);
    let (ex, ey) = (-ny, nx);
    let mut sum = advect_globe(altitude, wind, cfg, globe, centre, start);
    for (a, b) in CARDINAL {
        let (from, _) = globe.advance(start, ((a * ex + b * nx) * r, (a * ey + b * ny) * r));
        sum += advect_globe(altitude, wind, cfg, globe, centre, from);
    }
    sum / 5.0
}

/// L'altitude de la tuile où tombe la position `pos` du globe.
fn elevation_globe(altitude: &AltitudeField, globe: &Globe, centre: [f64; 3], pos: Pos) -> f64 {
    let (tx, ty) = globe.tile_of(pos);
    match Point::on_globe(globe, centre, tx, ty) {
        Some(p) => altitude.elevation_at(p),
        None => SEA_ELEVATION,
    }
}

/// Une advection unique sur la sphère.
fn advect_globe(
    altitude: &AltitudeField,
    wind: &WindField,
    cfg: &HumidityConfig,
    globe: &Globe,
    centre: [f64; 3],
    from: Pos,
) -> f64 {
    PATH_ELEVATIONS.with(|scratch| {
        let elevations = &mut *scratch.borrow_mut();
        elevations.clear();
        let mut p = from;
        elevations.push(elevation_globe(altitude, globe, centre, p));
        for _ in 0..cfg.steps {
            let (vx, vy) = wind.wind_globe(globe, p);
            p = globe.advance(p, (-vx * cfg.step_tiles, -vy * cfg.step_tiles)).0;
            elevations.push(elevation_globe(altitude, globe, centre, p));
        }
        replay(cfg, elevations)
    })
}

#[cfg(test)]
mod tests {
    use super::{replay, HumidityConfig};
    use crate::pipeline::WorldGen;
    use cairn_core::WorldSeed;

    /// Un trajet de rejeu (du point vers l'amont, comme `advect`) : `mer` points de pleine mer en amont, puis `terre`
    /// points de terre plate jusqu'au point.
    fn trajet(mer: usize, terre: usize) -> Vec<f64> {
        let mut e = vec![0.1; terre];
        e.extend(std::iter::repeat(-0.5).take(mer));
        e
    }

    /// HUM-1a : la terre ne rend à l'air que la part ρ de la pluie qu'elle reçoit. Sur terre plate, l'air perd donc
    /// exactement (1 − ρ) × `base_rainout` de son eau à chaque pas : 50 pas de terre de plus multiplient l'humidité par
    /// (1 − (1 − ρ) r)⁵⁰ = 0,839 (ρ = 0,65). Avec une recharge propre des terres (avant HUM-1a), l'air venu de la mer
    /// redescendait vers le point fixe des terres, 0,598, et le rapport valait 0,95 à 0,99.
    #[test]
    fn la_terre_ne_rend_que_ce_qu_elle_recoit() {
        let cfg = HumidityConfig { steps: 400, ..HumidityConfig::default() };
        let rho = cfg.land_recycling;
        let (a, b) = (replay(&cfg, &trajet(100, 100)), replay(&cfg, &trajet(100, 150)));
        let attendu = (1.0 - (1.0 - rho) * cfg.base_rainout).powi(50);
        assert!((b / a - attendu).abs() < 1e-9, "rapport {:.6}, attendu {attendu:.6} (a = {a:.4}, b = {b:.4})", b / a);
    }

    /// HUM-1a : un air qui n'a jamais vu la mer n'a pas d'eau : la terre ne rend que ce qui est tombé. Avant HUM-1a,
    /// 64 pas de terre donnaient 0,478 (la relaxation vers le point fixe des terres, 0,598).
    #[test]
    fn un_air_qui_n_a_vu_que_la_terre_est_sec() {
        let cfg = HumidityConfig::default();
        let h = replay(&cfg, &trajet(0, 65));
        assert_eq!(h, 0.0, "humidité {h:.4} sans mer en amont");
    }

    /// HUM-0a : l'humidité est continue d'une tuile à la voisine. Sur ce transect (plan, seed 42, à λ ≈ 0,26, dans les
    /// alizés), un point du trajet au vent franchit une côte découpée trois fois en 600 tuiles ; tant que la côte est
    /// une bascule du rejeu, l'humidité y saute d'environ 5·10⁻³ d'un coup. Une **marche** est un écart de plus de
    /// 10⁻⁴ d'une tuile à la voisine et de plus de dix fois la médiane des écarts de ses 20 voisines (le saut isolé du
    /// banc `humidite marches`) : depuis HUM-1a, la terre ne ramène plus l'air vers un point fixe et la pente lisse
    /// atteint ici 1,2·10⁻⁴ par tuile (l'air à 0,002-0,02) ; avant, elle restait vers 10⁻⁵ et le test jugeait le
    /// plus grand écart seul.
    #[test]
    fn l_humidite_est_continue_a_la_tuile() {
        let w = WorldGen::new(WorldSeed(42));
        let x = 1_622_186;
        let h: Vec<f64> = (518_600..519_200).map(|y| w.humidity(x, y)).collect();
        let d: Vec<f64> = h.windows(2).map(|p| (p[1] - p[0]).abs()).collect();
        for (i, &e) in d.iter().enumerate() {
            let mut v: Vec<f64> = (i.saturating_sub(10)..(i + 11).min(d.len())).filter(|&j| j != i).map(|j| d[j]).collect();
            v.sort_by(|a, b| a.total_cmp(b));
            assert!(e < 1e-4 || e < 10.0 * v[v.len() / 2], "marche de {e:.2e} en y = {} (médiane voisine {:.2e})", 518_600 + i, v[v.len() / 2]);
        }
    }

    /// HUM-0a : l'humidité est continue à travers l'équateur. Le vent y change de direction d'un coup (alizés de
    /// nord-est d'un côté, de sud-est de l'autre) en s'annulant ; quand les trajets parallèles étaient décalés
    /// perpendiculairement au vent sur un vecteur **normalisé**, ils pivotaient de 53° d'une tuile à l'autre et
    /// l'humidité sautait (0,21 ici, plan, seed 42, une côte à quelques km).
    #[test]
    fn l_humidite_est_continue_a_l_equateur() {
        let w = WorldGen::new(WorldSeed(42));
        let x = 700_000;
        let h: Vec<f64> = (-100..100).map(|y| w.humidity(x, y)).collect();
        let (pire, ou) = h
            .windows(2)
            .enumerate()
            .map(|(i, d)| ((d[1] - d[0]).abs(), i as i64 - 100))
            .fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
        assert!(pire < 1e-4, "saut de {pire:.2e} en y = {ou}");
    }
}
