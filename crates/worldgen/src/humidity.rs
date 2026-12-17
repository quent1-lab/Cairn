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
use cairn_core::Portable;
use std::f64::consts::PI;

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
    /// Plafond du nombre de pas de la remontée au vent ; elle s'arrête avant, après assez de pleine mer
    /// ([`sea_memory`], HUM-1b).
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
    /// **Le mélange par les tourbillons, sur le globe** (HUM-2a) : l'étalement latéral de l'air pendant son temps de
    /// résidence, en fraction de la largeur d'une bande de circulation (30° de latitude). Sur Terre, √(2 D τ) avec
    /// D ≈ 1,16·10⁶ m²/s et τ ≈ 8,9 j : 1 340 km pour une bande de 3 340 km, r = 0,40 (fourchette 0,21-0,57,
    /// `docs/domaines/monde/SOURCES.md`, « Mélange par les tourbillons »). Le temps de résidence du modèle est
    /// 1 / `base_rainout` pas (choix de Claude). 0 : la croix de `lateral_samples` (HUM-0a), sans mélange. Au plan,
    /// sans effet (le plan reste le témoin des bancs jusqu'à J2-d).
    pub eddy_ratio: f64,
    /// Nombre de trajets de la bouffée qui échantillonnent le mélange ([`fan_offset`]).
    pub eddy_paths: usize,
    /// Sur le globe, l'humidité de la grille précalculée ([`crate::humidity_grid`], HUM-2a, décision de l'utilisateur)
    /// au lieu de la remontée par requête ; le mélange y est une diffusion vraie.
    pub grid: bool,
}

impl Default for HumidityConfig {
    fn default() -> Self {
        Self {
            // Plafond de 1 024 pas (HUM-1b, mesuré) : le plus petit qui laisse moins de 1 % des terres à plus de 0,01
            // de la remontée de 4 096 pas, plan et globe, 4 seeds (globe : 256 suffisent ; plan : écart max 0,005).
            // Avant, 64 pas d'un air parti sec : la « portée de 256 km » était le bord de la fenêtre, pas un
            // phénomène (HUM-0, HUM-1). Le pas de 4 km reste assez fin pour résoudre les barrières montagneuses
            // (larges de dizaines de km) — l'ombre pluviométrique en dépend.
            steps: 1024,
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
            // Éteint tant que HUM-2a n'est pas jugé (variantes par configuration) ; la valeur sourcée est 0,40.
            eddy_ratio: 0.0,
            eddy_paths: 64,
            grid: false,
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
        let (memory, mut at_sea) = (sea_memory(cfg), 0);
        for _ in 0..cfg.steps {
            let (vx, vy) = wind.wind(px.round() as i64, py.round() as i64);
            px -= vx * cfg.step_tiles;
            py -= vy * cfg.step_tiles;
            let e = altitude.elevation(px.round() as i64, py.round() as i64);
            elevations.push(e);
            // HUM-1b : assez de pleine mer en amont, l'air y est à 1 (voir `sea_memory`).
            at_sea = if open_sea(e) { at_sea + 1 } else { 0 };
            if at_sea > memory {
                break;
            }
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
///
/// L'air part du **point fixe du pas le plus en amont** (HUM-1b) : l'état d'un air qui aurait toujours fait ce pas,
/// 1 en pleine mer, 0 sur terre (la terre ne rend que ce qui tombe : HUM-1a), entre les deux sur la côte. Avant, il
/// partait sec, et l'humidité dépendait de la longueur de la remontée.
fn replay(cfg: &HumidityConfig, elevations: &[f64]) -> f64 {
    let n = elevations.len();
    if n < 2 {
        return 0.0;
    }
    let mut moisture = fixed_point(cfg, elevations[n - 1], elevations[n - 2]);
    for k in (1..n).rev() {
        moisture = step(cfg, moisture, elevations[k], elevations[k - 1]);
    }
    moisture.clamp(0.0, 1.0)
}

/// Les deux coefficients d'un pas de `from` à `to` : la part de mer recharge l'air de `ocean_evaporation` × sa part du
/// pas, puis l'air garde la part `keep` de son eau (sa pluie, moins la part que la terre rend). Un pas est donc
/// l'application affine m ↦ (m (1 − e) + e) × keep.
pub(crate) fn coefficients(cfg: &HumidityConfig, from: f64, to: f64) -> (f64, f64) {
    let sea = sea_fraction(from, to);
    let e = sea * cfg.ocean_evaporation;
    // La montée du pas, depuis le niveau de la mer quand il part du large : nulle si le pas finit en mer.
    let uplift = (to - from.max(0.0) - cfg.orographic_threshold).max(0.0);
    let rainout = ((1.0 - sea) * cfg.base_rainout + cfg.orographic_rainout * uplift).min(1.0);
    // La pluie du pas tombe toute sur les terres (la pluie de base sur leur part du pas ; l'orographique naît d'une
    // montée, qui finit à terre) ; la terre en rend la part `land_recycling` à l'air (HUM-1a).
    (e, 1.0 - rainout * (1.0 - cfg.land_recycling))
}

/// Un pas du rejeu.
fn step(cfg: &HumidityConfig, moisture: f64, from: f64, to: f64) -> f64 {
    let (e, keep) = coefficients(cfg, from, to);
    (moisture * (1.0 - e) + e) * keep
}

/// Le point fixe d'un pas (HUM-1b) : m* = e·keep / (1 − (1 − e)·keep). Le dénominateur ne s'annule pas : sur terre
/// (e = 0), la pluie de base rend `keep` < 1 ; en mer, e > 0.
fn fixed_point(cfg: &HumidityConfig, from: f64, to: f64) -> f64 {
    let (e, keep) = coefficients(cfg, from, to);
    e * keep / (1.0 - (1.0 - e) * keep)
}

/// Le nombre de pas de pleine mer de suite après lequel la remontée s'arrête (HUM-1b) : le plus petit K tel que
/// (1 − `ocean_evaporation`)^K < [`SEA_MEMORY_TOLERANCE`]. Ce qui précède ne pèse alors plus sur l'air que sous ce
/// seuil, et l'air y est à son point fixe de la mer, 1. Au réglage par défaut, 57 pas.
fn sea_memory(cfg: &HumidityConfig) -> usize {
    (SEA_MEMORY_TOLERANCE.ln() / (1.0 - cfg.ocean_evaporation).ln()).ceil() as usize
}

/// Le poids que garde l'air de l'amont après la traversée de la mer qui arrête la remontée : 10⁻⁴, le seuil d'une
/// marche d'humidité d'une tuile à la voisine (HUM-0a). Choix de Claude (HUM-1b).
pub const SEA_MEMORY_TOLERANCE: f64 = 1e-4;

/// La pleine mer pour la remontée : sous la demi-épaisseur de la côte, la part de mer d'un point vaut 1.
fn open_sea(e: f64) -> bool {
    e <= -COAST_THICKNESS / 2.0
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
    let paths = globe_paths(cfg, globe, (x as f64 + 0.5, y as f64 + 0.5));
    let sum: f64 = paths.iter().map(|&(from, z, spread)| advect_globe(altitude, wind, cfg, globe, centre, from, z, spread)).sum();
    sum / paths.len() as f64
}

/// Les trajets dont [`humidity_globe`] moyenne l'humidité, pour un point `start` : (départ, écart réduit, étalement par
/// pas). Avec le mélange (HUM-2a), les `eddy_paths` trajets de la bouffée, tous partis du point ; sans lui, la croix de
/// HUM-0a (le point et quatre départs décalés, sans écart en route) ou le seul point.
pub fn globe_paths(cfg: &HumidityConfig, globe: &Globe, start: Pos) -> Vec<(Pos, (f64, f64), f64)> {
    if cfg.eddy_ratio > 0.0 && cfg.eddy_paths > 0 {
        let (s1, n) = (eddy_spread(cfg, globe), cfg.eddy_paths);
        return (0..n).map(|i| (start, fan_offset(i, n), s1)).collect();
    }
    let mut paths = vec![(start, (0.0, 0.0), 0.0)];
    if cfg.lateral_samples == 0 {
        return paths;
    }
    // Les points cardinaux géographiques (nord et est locaux), pas ceux de la grille : près d'un coin du cube, les
    // repères des deux faces d'une arête ne diffèrent pas d'un quart de tour, et une croix orientée sur la grille y
    // sautait (HUM-0a, transects ciblés : 3·10⁻² à une couture). Seul le pôle exact, où le nord n'est pas défini, reste
    // un point singulier.
    let r = cfg.lateral_samples as f64 * cfg.lateral_step;
    let (nx, ny) = globe.north(start);
    let (ex, ey) = (-ny, nx);
    for (a, b) in CARDINAL {
        let (from, _) = globe.advance(start, ((a * ex + b * nx) * r, (a * ey + b * ny) * r));
        paths.push((from, (0.0, 0.0), 0.0));
    }
    paths
}

/// L'altitude de la tuile où tombe la position `pos` du globe.
pub(crate) fn elevation_globe(altitude: &AltitudeField, globe: &Globe, centre: [f64; 3], pos: Pos) -> f64 {
    let (tx, ty) = globe.tile_of(pos);
    match Point::on_globe(globe, centre, tx, ty) {
        Some(p) => altitude.elevation_at(p),
        None => SEA_ELEVATION,
    }
}

/// L'étalement par pas du mélange sur le globe, σ₁, en tuiles (HUM-2a) : après k pas, un trajet de la bouffée s'est
/// écarté de σ₁ √k par composante. σ₁ = r × (largeur d'une bande, π/6 × rayon) / √(temps de résidence, 1 / `base_rainout`
/// pas) : 6,4 km au globe de Cairn (r = 0,40).
pub fn eddy_spread(cfg: &HumidityConfig, globe: &Globe) -> f64 {
    cfg.eddy_ratio * (PI / 6.0) * globe.radius * cfg.base_rainout.sqrt()
}

/// L'écart réduit (est, nord) du trajet `i` sur `n` de la bouffée (HUM-2a), `n` multiple de 4 : un échantillon à poids
/// égaux de la loi normale réduite du plan. Un tournesol de `n / 4` points (rayon par la loi de Rayleigh inverse, angle
/// tourné de l'angle d'or), repris quatre fois tourné d'un quart de tour : la moyenne est nulle et la variance la même
/// dans toutes les directions, exactement (un tournesol seul de 16 points a 0,81 et 1,15) ; les rayons sont remis à
/// l'échelle pour que la variance vaille exactement 1. Les mêmes pour tous les points : l'humidité reste continue d'un
/// point au voisin.
pub fn fan_offset(i: usize, n: usize) -> (f64, f64) {
    debug_assert!(n % 4 == 0 && n > 0, "eddy_paths = {n} : un multiple de 4");
    let m = (n / 4).max(1);
    let r2 = |j: usize| -2.0 * (1.0 - (j as f64 + 0.5) / m as f64).ln_p();
    let mean_r2 = (0..m).map(r2).sum::<f64>() / m as f64;
    let j = i / 4;
    let rho = (2.0 * r2(j) / mean_r2).sqrt();
    let (s, c) = (j as f64 * PI * (3.0 - 5f64.sqrt())).sin_cos_p();
    let (x, y) = (rho * c, rho * s);
    match i % 4 {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        _ => (y, -x),
    }
}

/// Le chemin d'un trajet de la remontée sur la sphère (HUM-2a) : de `from`, chaque pas recule du vent lu au point
/// (`step_tiles`), puis s'écarte de (σ(k+1) − σ(k)) × `z`, en (est, nord) locaux, avec σ(k) = `spread` √k ; `visit`
/// reçoit chaque position, la première comprise, et arrête le chemin en rendant `false`. Sans écart (`spread` nul), le
/// chemin de J2-a2 au bit près.
pub fn walk_globe(wind: &WindField, cfg: &HumidityConfig, globe: &Globe, from: Pos, z: (f64, f64), spread: f64, mut visit: impl FnMut(Pos) -> bool) {
    let mut p = from;
    if !visit(p) {
        return;
    }
    let mut sigma = 0.0;
    for k in 0..cfg.steps {
        let (vx, vy) = wind.wind_globe(globe, p);
        let (mut dx, mut dy) = (-vx * cfg.step_tiles, -vy * cfg.step_tiles);
        if spread > 0.0 {
            let next = spread * ((k + 1) as f64).sqrt();
            let ds = next - sigma;
            sigma = next;
            let (nx, ny) = globe.north(p);
            let (ex, ey) = (-ny, nx);
            dx += ds * (z.0 * ex + z.1 * nx);
            dy += ds * (z.0 * ey + z.1 * ny);
        }
        p = globe.advance(p, (dx, dy)).0;
        if !visit(p) {
            break;
        }
    }
}

/// Une advection unique sur la sphère, le long de [`walk_globe`].
#[allow(clippy::too_many_arguments)]
fn advect_globe(
    altitude: &AltitudeField,
    wind: &WindField,
    cfg: &HumidityConfig,
    globe: &Globe,
    centre: [f64; 3],
    from: Pos,
    z: (f64, f64),
    spread: f64,
) -> f64 {
    PATH_ELEVATIONS.with(|scratch| {
        let elevations = &mut *scratch.borrow_mut();
        elevations.clear();
        let (memory, mut at_sea, mut first) = (sea_memory(cfg), 0, true);
        walk_globe(wind, cfg, globe, from, z, spread, |p| {
            let e = elevation_globe(altitude, globe, centre, p);
            elevations.push(e);
            if std::mem::take(&mut first) {
                return true;
            }
            // HUM-1b : assez de pleine mer en amont, l'air y est à 1 (voir `sea_memory`).
            at_sea = if open_sea(e) { at_sea + 1 } else { 0 };
            at_sea <= memory
        });
        replay(cfg, elevations)
    })
}

#[cfg(test)]
mod tests {
    use super::{globe_paths, replay, walk_globe, HumidityConfig};
    use crate::pipeline::WorldGen;
    use crate::wind::{WindConfig, WindField};
    use cairn_core::globe::Globe;
    use cairn_core::WorldSeed;
    use std::f64::consts::FRAC_PI_4;

    /// HUM-2a : l'air se mélange en route, et d'autant plus que son trajet est long. En air calme, les trajets que
    /// moyenne l'humidité du globe s'écartent du point de départ, après k pas, d'un écart quadratique moyen de σ₁ √k
    /// vers l'est comme vers le nord : la dispersion d'une bouffée de diffusivité constante (6,4 km × 10 = 64 km à
    /// 100 pas, r = 0,40). Sans le mélange (la croix de HUM-0a, cinq trajets parallèles à 8 km), 5 km quel que soit k.
    #[test]
    fn l_air_s_etale_comme_une_bouffee() {
        let (g, cfg) = (Globe::CAIRN, HumidityConfig { eddy_ratio: 0.40, ..HumidityConfig::default() });
        let calme = WindField::new(WindConfig { zonal_strength: 0.0, meridional_strength: 0.0, ..WindConfig::default() });
        // Le centre d'une face équatoriale, avancé vers le nord d'un huitième de tour (45°).
        let p0 = (0..6)
            .map(|f| g.atlas(f, g.n as f64 / 2.0, g.n as f64 / 2.0))
            .find(|&p| g.lat_lon(p).0.abs() < 1e-6)
            .unwrap();
        let (nx, ny) = g.north(p0);
        let start = g.advance(p0, (nx * FRAC_PI_4 * g.radius, ny * FRAC_PI_4 * g.radius)).0;
        let (nx, ny) = g.north(start);
        let k = 100;
        let ecarts: Vec<(f64, f64)> = globe_paths(&cfg, &g, start)
            .into_iter()
            .map(|(from, z, spread)| {
                let mut walk = Vec::new();
                walk_globe(&calme, &cfg, &g, from, z, spread, |p| {
                    walk.push(p);
                    true
                });
                let d = g.delta(start, walk[k]);
                (d.0 * -ny + d.1 * nx, d.0 * nx + d.1 * ny)
            })
            .collect();
        let rms = |f: &dyn Fn(&(f64, f64)) -> f64| (ecarts.iter().map(|e| f(e).powi(2)).sum::<f64>() / ecarts.len() as f64).sqrt();
        let (est, nord) = (rms(&|e| e.0), rms(&|e| e.1));
        // r = 0,40 (sourcé), écrit ici à part de `eddy_spread` : 0,40 × π/6 × R × √`base_rainout` par pas.
        let attendu = 0.40 * std::f64::consts::PI / 6.0 * g.radius * cfg.base_rainout.sqrt() * (k as f64).sqrt();
        for (nom, v) in [("est", est), ("nord", nord)] {
            assert!((v / attendu - 1.0).abs() < 0.05, "étalement vers le {nom} à {k} pas : {:.1} km, attendu {:.1} km", v * 2e-3, attendu * 2e-3);
        }
    }

    /// La plus grande **marche** d'une série d'humidités tuile à tuile : un écart de plus de 10⁻⁴ et de plus de dix fois la
    /// médiane des écarts de ses 20 voisines (le saut isolé du banc `humidite marches`, HUM-0a) ; (écart, indice,
    /// médiane voisine), ou `None`. Une pente lisse ou une ondulation, dont les écarts voisins sont du même ordre, n'en
    /// est pas une.
    fn marche(h: &[f64]) -> Option<(f64, usize, f64)> {
        let d: Vec<f64> = h.windows(2).map(|p| (p[1] - p[0]).abs()).collect();
        (0..d.len())
            .filter_map(|i| {
                let mut v: Vec<f64> = (i.saturating_sub(10)..(i + 11).min(d.len())).filter(|&j| j != i).map(|j| d[j]).collect();
                v.sort_by(|a, b| a.total_cmp(b));
                let med = v[v.len() / 2];
                (d[i] > 1e-4 && d[i] > 10.0 * med).then_some((d[i], i, med))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }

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

    /// HUM-1b : l'air de l'amont part de l'état de l'amont. Trois pas de pleine mer en tête du trajet donnent la même
    /// humidité que deux cents : la mer y tient l'air à son point fixe, 1. Parti sec (avant HUM-1b), l'air n'y était
    /// qu'à 1 − 0,85² = 0,28 après deux pas de mer.
    #[test]
    fn l_air_de_l_amont_part_de_l_etat_de_l_amont() {
        let cfg = HumidityConfig { steps: 400, ..HumidityConfig::default() };
        let (court, long) = (replay(&cfg, &trajet(3, 20)), replay(&cfg, &trajet(200, 20)));
        assert!((court - long).abs() < 1e-12, "3 pas de mer : {court:.6} ; 200 pas : {long:.6}");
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
        if let Some((e, i, med)) = marche(&h) {
            panic!("marche de {e:.2e} en y = {} (médiane voisine {med:.2e})", 518_600 + i);
        }
    }

    /// HUM-0a : l'humidité est continue à travers l'équateur. Le vent y change de direction d'un coup (alizés de
    /// nord-est d'un côté, de sud-est de l'autre) en s'annulant ; quand les trajets parallèles étaient décalés
    /// perpendiculairement au vent sur un vecteur **normalisé**, ils pivotaient de 53° d'une tuile à l'autre et
    /// l'humidité sautait (0,21 ici, plan, seed 42, une côte à quelques km). Jugé sur les marches isolées depuis HUM-1b :
    /// avec une remontée de 1 024 pas, l'air garde la mémoire du micro-relief lu le long du trajet et ondule de ±10⁻⁴
    /// sur une vingtaine de tuiles (plus grand écart 1,57·10⁻⁴) ; rouge revu aux décalages perpendiculaires au vent.
    #[test]
    fn l_humidite_est_continue_a_l_equateur() {
        let w = WorldGen::new(WorldSeed(42));
        let x = 700_000;
        let h: Vec<f64> = (-100..100).map(|y| w.humidity(x, y)).collect();
        if let Some((e, i, med)) = marche(&h) {
            panic!("marche de {e:.2e} en y = {} (médiane voisine {med:.2e})", i as i64 - 100);
        }
    }
}
