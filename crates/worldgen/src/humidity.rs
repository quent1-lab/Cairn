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

use cairn_core::Portable;
use std::cell::RefCell;

use cairn_core::scale::km_to_tiles;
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

#[derive(Clone, Copy)]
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
    /// [`HumidityConfig::eddy_residence_steps`] pas (choix de Claude). Lu par la grille seule ; 0 : sans mélange. Au
    /// plan, sans effet (le plan reste le témoin des bancs jusqu'à J2-d). Un éventail de trajets à écart fixe a été essayé puis écarté : ce n'est
    /// pas une diffusion (l'air y reste du même côté d'une côte ; les terres en sortaient bien trop sèches), et il
    /// fallait ≈ 256 trajets par requête (`docs/domaines/monde/chantiers/HUM-2.md`).
    pub eddy_ratio: f64,
    /// Sur le globe, l'humidité de la grille précalculée ([`crate::humidity_grid`], HUM-2a, décision de l'utilisateur)
    /// au lieu de la remontée par requête ; le mélange y est une diffusion vraie. Allumée par défaut (2026-12-17) ;
    /// éteinte, la remontée de J2-a2 (la croix de cinq trajets, sans mélange).
    pub grid: bool,
    /// **La longueur de séchage des terres, sur le globe** (SEC) : la longueur d'échelle du recyclage des
    /// précipitations sur Terre, λρ = Sₐ u / E (eau précipitable × vent / évaporation), en km de la Terre ; elle est
    /// ramenée au globe par l'équivalence d'échelle de [`globe_config`]. Fourchette sourcée hors des déserts :
    /// 500-2 000 km sous les tropiques et en relief, 3 000-5 000 km en climat tempéré (van der Ent & Savenije 2011,
    /// `docs/domaines/monde/SOURCES.md`). 0 : la pluie de base du plan, `base_rainout`, sur le globe aussi (avant SEC :
    /// λρ ≈ 9 200 km de Terre, une valeur de désert). Lu par la grille seule ; sans effet au plan.
    pub recycling_length_km: f64,
    /// Le temps de résidence de la vapeur (τ = 8,9 j, `docs/domaines/monde/SOURCES.md`) en pas du modèle : fixe la
    /// durée d'un pas et, avec elle, l'étalement du mélange par pas ([`eddy_spread`]). HUM-2a le prenait égal à
    /// 1 / `base_rainout` ; SEC l'en sépare ; 100 au plan. **Sur le globe, depuis EAU-b1, [`globe_config`] le remplace**
    /// par τ / Δt, Δt tiré de la vitesse de la vapeur ([`HumidityConfig::vapour_speed`]) : ≈ 60 (à 100 pas, la vapeur
    /// allait à ≈ 9,0 m/s au v̄ du vent total, EAU-a).
    pub eddy_residence_steps: f64,
    /// **La vitesse de la vapeur, sur le globe** (EAU-b1), en m/s de la Terre : la magnitude du transport de la vapeur
    /// par l'écoulement moyen, |Q| / W, moyennée sur la sphère (le pendant de v̄ ; le transport par les tourbillons est
    /// la diffusion du mélange, à part). Mesurée sur NCEP R1 (`scripts/nei/transport.py`, écoulement moyen de chaque
    /// mois, 1991-2020) : 5,47 m/s (4,95 au vecteur de l'année). Fixe la durée du pas, Δt = (longueur d'un pas sur la
    /// Terre) × v̄ / u, et remplace alors [`HumidityConfig::eddy_residence_steps`] par τ / Δt ([`globe_config`]). 0 : la
    /// durée du pas reste `eddy_residence_steps` (u implicite ≈ 9,0 m/s au globe de Cairn, EAU-a). Sans effet au plan.
    pub vapour_speed: f64,
    /// **La vitesse à laquelle λρ est mesurée** (EAU-b2), en m/s de la Terre : λρ = W u / E, la longueur de recyclage
    /// vaut à la vitesse u de l'air où on la mesure ; seul λρ / u (le temps de vidange des terres, T_P = ρ λρ / u = W / P)
    /// passe au modèle. 0 : λρ lue au v̄ de la sphère (SEC : `base_rainout` = pas × v̄ / (ρ λρ s)). Sinon, avec
    /// [`HumidityConfig::vapour_speed`] : `base_rainout` = Δt / T_P ([`globe_config`]).
    pub recycling_speed: f64,
    /// **La subsidence, sur le globe** (SUB-2) : la descente moyenne de l'air (ω à 500 hPa, en hPa/j, positive vers le
    /// bas) au maximum de la ceinture subtropicale, là où le vent de surface diverge le plus (30° au réglage actuel).
    /// Ailleurs, la descente suit la divergence du vent de surface, ω = ω_pic × D / D(30°). Sur les terres, la pluie de
    /// base n'y garde que l'efficacité [`subsidence_efficiency`] ; l'eau qui ne tombe pas reste dans l'air. Fourchette
    /// mesurée (`docs/domaines/monde/chantiers/SUB.md`) : 10 (moyenne zonale des terres, NCEP R1) à 23 hPa/j (cœur du
    /// Sahara) ; 14 sur les océans. 0 : sans subsidence. Lu par la grille seule ; sans effet au plan.
    pub subsidence_omega_peak: f64,
    /// **L'ascendance, sur le globe** (PLU-b) : ce que l'efficacité de la pluie de base gagne par hPa/j sous l'air qui
    /// monte (ω < 0, la même échelle ω = ω_pic × D / D(30°) que la subsidence : la même circulation) ; [`vertical_efficiency`].
    /// Mesurée sur la Terre, mois par mois (GPCP v2.3 et NCEP R1, océans de 40° S à 40° N, `scripts/plu/ascendance.py`) :
    /// 0,0153 à 0,0166 selon la plage ajustée (0 à − 20 jusqu'à 0 à − 60 hPa/j), linéaire jusqu'à − 60. 0 : l'air qui
    /// monte ne change rien (SUB-2). Sans effet si `subsidence_omega_peak` vaut 0 (l'échelle manque).
    pub ascent_slope: f64,
    /// **Le mélange paie le relief, sur le globe** (OMB) : un saut de diffusion de la grille (de l'échantillon au départ
    /// du pas, s = √2 σ₁) paie la montée de son trajet, lue par tronçons d'au plus un pas (`step_tiles`), avec la même
    /// pluie orographique que le pas du vent (`orographic_rainout`, `orographic_threshold`) : l'air qui passe une crête
    /// monte, que le vent moyen ou un tourbillon le porte. La pluie qui en tombe compte dans l'indice de pluie (SUB-1).
    /// Éteint : les sauts franchissent les chaînes sans rien perdre (HUM-2a à SUB). Lu par la grille seule.
    pub eddy_pays_relief: bool,
    /// OMB, instrument : le nombre de tronçons d'un saut ; 0 = au plus un pas chacun (en service : 3 au globe de Cairn).
    pub eddy_jump_pieces: usize,
    /// OMB : la pluie des sauts entre dans l'indice de pluie (en service) ; éteint, les sauts paient la montée (h) mais
    /// leur pluie n'est pas comptée dans p (contre-lecture d'OMB, point 3 : deux changements à séparer).
    pub eddy_jump_rain: bool,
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
            // Le milieu de la fourchette sourcée (HUM-2a, décision de l'utilisateur, 2026-12-17).
            eddy_ratio: 0.40,
            grid: true,
            // EAU-b2 : mesurée sur les terres de la Terre avec sa vitesse (NCEP R1, écoulement moyen de chaque mois,
            // `scripts/nei/transport.py`) ; SEC prenait 1 600 km (le milieu géométrique de la fourchette 500-5 000 km de
            // van der Ent et Savenije 2011, décision de l'utilisateur) lue au v̄ de la sphère.
            recycling_length_km: 3392.0,
            eddy_residence_steps: 100.0,
            // EAU-b1 : l'écoulement moyen de chaque mois, moyenne de la sphère (NCEP R1, `scripts/nei/transport.py`).
            vapour_speed: 5.47,
            recycling_speed: 3.32,
            // PLU-b (décision de l'utilisateur, 2026-12-20) : le mouvement vertical sous la saison des vents, la descente
            // au milieu de la fourchette de SUB (la moyenne zonale des océans) et la pente de l'ascendance mesurée.
            subsidence_omega_peak: 14.0,
            ascent_slope: 0.016,
            // OMB (choix de Claude) : aucune constante nouvelle.
            eddy_pays_relief: true,
            eddy_jump_pieces: 0,
            eddy_jump_rain: true,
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
///
/// `f` est l'efficacité de la pluie de base au bout du pas (la subsidence, SUB-2 : 1 sans descente).
pub(crate) fn coefficients(cfg: &HumidityConfig, from: f64, to: f64, f: f64) -> (f64, f64) {
    let sea = sea_fraction(from, to);
    let e = sea * cfg.ocean_evaporation;
    // La montée du pas, depuis le niveau de la mer quand il part du large : nulle si le pas finit en mer.
    let uplift = (to - from.max(0.0) - cfg.orographic_threshold).max(0.0);
    let rainout = ((1.0 - sea) * f * cfg.base_rainout + cfg.orographic_rainout * uplift).min(1.0);
    // La pluie du pas tombe toute sur les terres (la pluie de base sur leur part du pas ; l'orographique naît d'une
    // montée, qui finit à terre) ; la terre en rend la part `land_recycling` à l'air (HUM-1a).
    (e, 1.0 - rainout * (1.0 - cfg.land_recycling))
}

/// **L'indice de pluie** d'un pas de `from` à `to` (SUB-1) : la pluie qui tombe sur la terre au bout du pas, rapportée
/// à la pluie de base d'un air de même eau sur terre plate. 1 sur terre plate ; au-dessus sur une pente au vent, où la
/// pluie orographique s'ajoute (`orographic_rainout` × la montée, la même que dans [`coefficients`]). Les biomes du
/// globe lisent p = h × cet indice : la pluie à l'échelle de h, égale à h sur terre plate (`chantiers/SUB.md`).
///
/// Sous la subsidence (SUB-2), la pluie de base n'a que l'efficacité `f` : l'indice part de f au lieu de 1.
pub(crate) fn rain_index(cfg: &HumidityConfig, from: f64, to: f64, f: f64) -> f64 {
    let uplift = (to - from.max(0.0) - cfg.orographic_threshold).max(0.0);
    f + cfg.orographic_rainout * uplift / cfg.base_rainout
}

/// La pente de l'efficacité de la pluie avec la descente de l'air, par hPa/j (SUB-2) : mesurée sur les océans de 40° S
/// à 40° N (GPCP v2.3 et NCEP R1, 1991-2020 ; P / W par classe de ω500, `scripts/sub/climatologie.py`) : l'efficacité,
/// rapportée à l'air immobile, vaut 0,88 de 0 à 10 hPa/j, 0,55 de 10 à 20, 0,34 de 20 à 30.
pub const SUBSIDENCE_SLOPE: f64 = 0.030;
/// Le plancher de l'efficacité sous une forte descente (SUB-2) : 0,34, mesuré de 20 à plus de 40 hPa/j (même source).
pub const SUBSIDENCE_FLOOR: f64 = 0.34;

/// L'efficacité de la pluie de base sous le mouvement vertical de l'air, `omega` hPa/j (positif vers le bas) : sous
/// la descente (SUB-2), max([`SUBSIDENCE_FLOOR`], 1 − [`SUBSIDENCE_SLOPE`] × ω) ; sous l'ascendance (PLU-b),
/// 1 + `ascent_slope` × |ω| ; 1 sans mouvement.
pub fn vertical_efficiency(omega: f64, ascent_slope: f64) -> f64 {
    if omega < 0.0 {
        1.0 - ascent_slope * omega
    } else {
        subsidence_efficiency(omega)
    }
}

/// L'efficacité de la pluie de base sous une descente de l'air de `omega` hPa/j (SUB-2) : 1 sans descente, puis
/// max([`SUBSIDENCE_FLOOR`], 1 − [`SUBSIDENCE_SLOPE`] × ω).
pub fn subsidence_efficiency(omega: f64) -> f64 {
    if omega <= 0.0 {
        1.0
    } else {
        (1.0 - SUBSIDENCE_SLOPE * omega).max(SUBSIDENCE_FLOOR)
    }
}

/// Un pas du rejeu.
fn step(cfg: &HumidityConfig, moisture: f64, from: f64, to: f64) -> f64 {
    let (e, keep) = coefficients(cfg, from, to, 1.0);
    (moisture * (1.0 - e) + e) * keep
}

/// Le point fixe d'un pas (HUM-1b) : m* = e·keep / (1 − (1 − e)·keep). Le dénominateur ne s'annule pas : sur terre
/// (e = 0), la pluie de base rend `keep` < 1 ; en mer, e > 0.
fn fixed_point(cfg: &HumidityConfig, from: f64, to: f64) -> f64 {
    let (e, keep) = coefficients(cfg, from, to, 1.0);
    e * keep / (1.0 - (1.0 - e) * keep)
}

/// Le nombre de pas de pleine mer de suite après lequel la remontée s'arrête (HUM-1b) : le plus petit K tel que
/// (1 − `ocean_evaporation`)^K < [`SEA_MEMORY_TOLERANCE`]. Ce qui précède ne pèse alors plus sur l'air que sous ce
/// seuil, et l'air y est à son point fixe de la mer, 1. Au réglage par défaut, 57 pas.
fn sea_memory(cfg: &HumidityConfig) -> usize {
    (SEA_MEMORY_TOLERANCE.ln_p() / (1.0 - cfg.ocean_evaporation).ln_p()).ceil() as usize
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
pub(crate) fn elevation_globe(altitude: &AltitudeField, globe: &Globe, centre: [f64; 3], pos: Pos) -> f64 {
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
        let (memory, mut at_sea) = (sea_memory(cfg), 0);
        for _ in 0..cfg.steps {
            let (vx, vy) = wind.wind_globe(globe, p);
            p = globe.advance(p, (-vx * cfg.step_tiles, -vy * cfg.step_tiles)).0;
            let e = elevation_globe(altitude, globe, centre, p);
            elevations.push(e);
            at_sea = if open_sea(e) { at_sea + 1 } else { 0 };
            if at_sea > memory {
                break;
            }
        }
        replay(cfg, elevations)
    })
}

/// Le rayon moyen de la Terre, en km : l'étalon de l'équivalence d'échelle du globe (SEC).
pub const EARTH_RADIUS_KM: f64 = 6371.0;

/// Le temps de résidence de la vapeur dans l'air de la Terre, τ, en jours (`docs/domaines/monde/SOURCES.md`, HUM-2a) :
/// le nombre de pas qu'il dure fixe l'étalement du mélange par pas ([`eddy_spread`]).
pub const VAPOUR_RESIDENCE_DAYS: f64 = 8.9;

/// L'eau précipitable de l'air de la mer de la Terre (mm), par |latitude| de 0 à 90° tous les 2,5° (NEI-b2a,
/// `docs/domaines/monde/chantiers/NEI.md`) : NCEP-NCAR R1 `pr_wtr`, moyenne annuelle 1991-2020, médiane des mailles de
/// mer de chaque rangée, Nord et Sud ensemble (`scripts/nei/w_mer_table.py`, la table de `scripts/nei/pluie_mm.py`).
/// L'humidité du modèle est rapportée à l'air de la mer : × cette eau, elle devient des mm (l'équivalence d'échelle
/// garde les colonnes d'air).
pub const EARTH_SEA_PRECIPITABLE_WATER_MM: [f64; 37] = [
    42.20, 42.38, 43.21, 42.84, 41.67, 39.84, 37.66, 34.57, 31.90, 30.24, 28.89, 27.57, 26.30, 24.44, 22.75, 21.28,
    19.93, 18.26, 16.98, 15.86, 14.66, 13.50, 12.34, 11.10, 9.93, 8.07, 6.31, 6.47, 5.93, 6.74, 6.39, 6.41, 6.00, 5.98,
    5.57, 5.44, 5.62,
];

/// [`EARTH_SEA_PRECIPITABLE_WATER_MM`] lue à `lat_deg` (|latitude|, 0 à 90°), interpolée linéairement.
pub fn sea_precipitable_water_mm(lat_deg: f64) -> f64 {
    let t = &EARTH_SEA_PRECIPITABLE_WATER_MM;
    let pos = (lat_deg.abs() / 2.5).clamp(0.0, 36.0);
    let i = (pos as usize).min(35);
    t[i] + (t[i + 1] - t[i]) * (pos - i as f64)
}

/// **La pluie en mm par jour par unité d'indice de pluie** (NEI-b2a) : à chaque pas de terre, l'air perd
/// `base_rainout` × l'indice de son eau ([`HumidityConfig::base_rainout`], l'indice valant h sur terre plate) ; le pas
/// dure Δt = τ / `eddy_residence_steps` jours. P (mm/jour) = W_mer × ce facteur × l'indice. `cfg` : la configuration
/// du globe ([`globe_config`]).
pub fn rain_mm_per_day_per_index(cfg: &HumidityConfig) -> f64 {
    cfg.base_rainout * cfg.eddy_residence_steps / VAPOUR_RESIDENCE_DAYS
}

/// **L'équivalence d'échelle du globe** (SEC, `docs/domaines/monde/chantiers/SEC.md`) : la configuration de
/// l'humidité sur le globe `globe`, dont le vent a la magnitude moyenne `mean_wind` (sur la sphère, pondérée par la
/// surface : [`crate::wind::WindField::mean_magnitude`]).
///
/// Une longueur de la Terre vaut × s = R / R_Terre sur le globe (les bandes de circulation, les continents, et ici la
/// longueur de recyclage λρ). Le pas est l'unité de temps Δt : l'air y avance de `step_tiles` au vent de 1, y perd la
/// part `base_rainout` = Δt / T_P de son eau, et s'y étale de σ₁ = √(2 D Δt) × s ([`eddy_spread`], qui ne dépend que de
/// Δt). Le pas garde sa longueur (la maille de la grille) et sa durée (`eddy_residence_steps`) ; c'est le temps de
/// vidange des terres T_P que fixe λρ : λρ du modèle, `step_tiles` × v̄ / (ρ × `base_rainout`), vaut λρ_Terre × s, d'où
/// `base_rainout` = `step_tiles` × v̄ / (ρ × λρ_Terre × s) (SEC, λρ lue au v̄ de la sphère ; à 1 600 km : 0,057 ; au plan, 0,01).
/// Depuis EAU-b1, la durée du pas suit la vitesse de la vapeur mesurée sur la Terre ([`HumidityConfig::vapour_speed`]) :
/// `eddy_residence_steps` = τ / Δt, Δt = (pas ramené à la Terre) × v̄ / u, ≈ 60 pas par τ au globe de Cairn.
/// Depuis EAU-b2, λρ est lue à la vitesse où elle est mesurée ([`HumidityConfig::recycling_speed`]) :
/// `base_rainout` = Δt / T_P, T_P = ρ λρ / u = 7,69 jours, ≈ 0,019 au globe de Cairn.
pub fn globe_config(cfg: &HumidityConfig, globe: &Globe, mean_wind: f64) -> HumidityConfig {
    let mut c = *cfg;
    if cfg.recycling_length_km > 0.0 {
        let scaled = km_to_tiles(cfg.recycling_length_km) * globe.radius / km_to_tiles(EARTH_RADIUS_KM);
        c.base_rainout = (cfg.step_tiles * mean_wind / (cfg.land_recycling * scaled)).min(1.0);
    }
    if cfg.vapour_speed > 0.0 {
        // EAU-b1 : la durée du pas, celle que met la vapeur à parcourir un pas (ramené à la Terre) au vent moyen.
        let step_m = cfg.step_tiles * EARTH_RADIUS_KM * 1000.0 / globe.radius;
        let dt = step_m * mean_wind / cfg.vapour_speed;
        c.eddy_residence_steps = VAPOUR_RESIDENCE_DAYS * 86_400.0 / dt;
        if cfg.recycling_length_km > 0.0 && cfg.recycling_speed > 0.0 {
            // EAU-b2 : l'air des terres se vide en T_P = ρ λρ / u, λρ et u mesurés ensemble sur la Terre.
            let t_p = cfg.land_recycling * cfg.recycling_length_km * 1000.0 / cfg.recycling_speed;
            c.base_rainout = (dt / t_p).min(1.0);
        }
    }
    c
}

/// L'étalement par pas du mélange sur le globe, σ₁, en tuiles (HUM-2a) : après k pas, l'air s'est étalé de σ₁ √k par
/// composante. σ₁ = r × (largeur d'une bande, π/6 × rayon) / √(temps de résidence de la vapeur en pas,
/// [`HumidityConfig::eddy_residence_steps`]) : 8,2 km au globe de Cairn depuis EAU-b1 (r = 0,40 ; 6,4 km à 100 pas). Lu par la grille
/// ([`crate::humidity_grid`]). **Ne dépend pas de la pluie de base** (SEC) : σ₁ = √(2 D Δt) × s ne dépend que de la durée
/// du pas, fixée par le vent ; la pluie de base ramenée au globe ([`globe_config`]) ne la change pas.
pub fn eddy_spread(cfg: &HumidityConfig, globe: &Globe) -> f64 {
    cfg.eddy_ratio * (PI / 6.0) * globe.radius / cfg.eddy_residence_steps.sqrt()
}

#[cfg(test)]
mod tests {
    use cairn_core::Portable;
    use super::{
        globe_config, rain_mm_per_day_per_index, replay, sea_precipitable_water_mm, HumidityConfig, EARTH_RADIUS_KM,
        VAPOUR_RESIDENCE_DAYS,
    };
    use cairn_core::globe::Globe;
    use crate::pipeline::WorldGen;
    use cairn_core::WorldSeed;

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
        let attendu = (1.0 - (1.0 - rho) * cfg.base_rainout).powi_p(50);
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

    /// EAU-b1 : sur le globe, la vapeur parcourt un pas (ramené à la Terre, 83,4 km au globe de Cairn) au vent moyen
    /// en une durée Δt = τ / `eddy_residence_steps` qui rend la vitesse de transport mesurée sur la Terre, 5,47 m/s
    /// (écoulement moyen, moyenne de la sphère). Avant : 100 pas par τ, soit ≈ 9,0 m/s au v̄ de 0,83.
    #[test]
    fn la_vapeur_du_globe_va_a_la_vitesse_de_la_terre() {
        let g = Globe::CAIRN;
        for v in [0.715, 0.83] {
            let c = globe_config(&HumidityConfig::default(), &g, v);
            let pas_m = c.step_tiles * EARTH_RADIUS_KM * 1000.0 / g.radius;
            let dt = VAPOUR_RESIDENCE_DAYS * 86_400.0 / c.eddy_residence_steps;
            let u = pas_m * v / dt;
            assert!((u - 5.47).abs() < 1e-9, "v̄ = {v} : la vapeur va à {u:.2} m/s ({:.1} pas par τ)", c.eddy_residence_steps);
        }
    }

    /// EAU-b2 : sur le globe, l'air des terres se vide de la pluie de base en T_P = Δt / `base_rainout` = ρ λρ / u, le
    /// temps de la Terre (λρ = 3 392 km et u = 3,32 m/s, mesurés ensemble sur ses terres : 7,69 jours ; W / P de GPCP et
    /// R1, 6 à 18 jours). Avant (SEC, λρ = 1 600 km lue au v̄ de la sphère) : 1,3 jour à 100 pas, 2,2 jours à 60.
    #[test]
    fn les_terres_du_globe_se_vident_au_temps_de_la_terre() {
        let g = Globe::CAIRN;
        for v in [0.715, 0.83] {
            let c = globe_config(&HumidityConfig::default(), &g, v);
            let dt = VAPOUR_RESIDENCE_DAYS / c.eddy_residence_steps;
            let t_p = dt / c.base_rainout;
            let attendu = 0.65 * 3_392_000.0 / 3.32 / 86_400.0;
            assert!((t_p / attendu - 1.0).abs() < 1e-9, "v̄ = {v} : T_P = {t_p:.2} j (attendu {attendu:.2})");
        }
    }

    /// NEI-b2a : la pluie en mm d'un air de mer (indice 1) sur une terre plate du globe vaut W_mer / T_P : à 45°,
    /// 16,98 mm (NCEP R1) en 7,69 jours, 2,21 mm/jour ; la table aux nœuds et entre eux, par interpolation linéaire.
    #[test]
    fn la_pluie_en_mm_est_l_eau_de_la_mer_sur_le_temps_de_vidange() {
        assert_eq!(sea_precipitable_water_mm(0.0), 42.20);
        assert_eq!(sea_precipitable_water_mm(-45.0), 16.98);
        assert!((sea_precipitable_water_mm(46.25) - (16.98 + 15.86) / 2.0).abs() < 1e-12);
        assert_eq!(sea_precipitable_water_mm(90.0), 5.62);
        let c = globe_config(&HumidityConfig::default(), &Globe::CAIRN, 0.8);
        let p = sea_precipitable_water_mm(45.0) * rain_mm_per_day_per_index(&c);
        let attendu = 16.98 / (0.65 * 3_392_000.0 / 3.32 / 86_400.0);
        assert!((p / attendu - 1.0).abs() < 1e-9, "{p:.4} mm/j (attendu {attendu:.4})");
    }
}
