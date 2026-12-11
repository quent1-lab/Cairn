//! **La météo** (BRIEF §2.5) : averses et sécheresses passagères, par-dessus le
//! climat moyen que le worldgen a figé.
//!
//! ## Un phénomène, pas un effet divin
//!
//! La divinité peut déclencher une pluie (§6.2), mais **la pluie ne lui
//! appartient pas** : elle naît d'elle-même, et [`start`] est le même chemin
//! pour les deux causes — exactement comme un feu se moque de savoir si c'est
//! la friction, la foudre ou un dieu qui l'a allumé (`fire::ignite_at`). Le
//! jour où une vraie météo dirigée par les vents arrivera, elle appellera cette
//! même fonction ; rien de ce module n'aura à changer.
//!
//! ## Ce que ça change, et l'ambivalence qui en tombe
//!
//! Une cellule ne touche **jamais** `Tile::humidity` : elle vit dans un registre
//! clairsemé côté `Sim`, comme les feux et les structures. Deux raisons — le
//! chunking ne sait persister que deux champs mutables (fertilité, biomasse), et
//! surtout **une averse est temporaire** par nature. On lit donc un *décalage*
//! ([`shift_at`]) là où l'humidité compte vraiment :
//!
//! - la **capacité de charge** de la végétation (`ecology`) : il pousse plus
//!   sous la pluie, moins sous la sécheresse ;
//! - l'**inflammabilité** (`fire`) : un sol détrempé ne prend pas feu.
//!
//! De là, l'ambivalence, qu'aucune ligne n'a besoin d'écrire :
//!
//! - **la pluie** nourrit la végétation — et **éteint la voie du feu**. Un
//!   peuple sans silex ne découvre la maîtrise du feu qu'en voyant brûler
//!   (`EventKind::FireWitnessed`) ; bénir sa vallée d'une pluie généreuse, c'est
//!   le condamner à ne jamais voir d'incendie.
//! - **la sécheresse** affame — et c'est le moteur de l'invention (`pressure`),
//!   en même temps qu'elle rend la brousse inflammable. La disette qui pousse à
//!   penser et le feu qui attend d'être vu arrivent par le même geste.
//!
//! Le joueur ne choisit donc pas entre faire le bien et faire le mal : il choisit
//! ce qu'il sacrifie.

use cairn_core::Portable;

use cairn_core::{Pcg32, TICKS_PER_DAY, km_to_tiles};

use crate::agent::Position;
use crate::salt;
use crate::sim::Sim;

/// Rayon d'une cellule (~1,5 km) : une averse locale, pas un front régional.
pub(crate) const WEATHER_RADIUS_TILES: f64 = km_to_tiles(1.5);
/// Durée de vie d'une cellule, en jours.
const WEATHER_DURATION_DAYS: u64 = 5;
/// Chance qu'une cellule naisse d'elle-même un jour donné, près des habitants.
/// Comme pour les feux, on ne simule pas la météo du monde entier : seulement là
/// où quelqu'un peut la subir.
const WEATHER_CHANCE_PER_DAY: f64 = 0.06;
/// Distance à laquelle une cellule naturelle se forme d'un habitant.
const WEATHER_SPAWN_MIN_TILES: f64 = km_to_tiles(0.5);
const WEATHER_SPAWN_MAX_TILES: f64 = km_to_tiles(4.0);

/// De combien la capacité de charge végétale varie sous une cellule pleine
/// (±40 %) : une bonne pluie verdit, une sécheresse grille.
pub const CAPACITY_EFFECT: f32 = 0.4;
/// De combien l'humidité perçue varie sous une cellule pleine, en unités de
/// tuile (0–255). Assez pour faire basculer un sol de part et d'autre du seuil
/// d'inflammabilité (`fire`), ce qui est tout l'enjeu.
pub const HUMIDITY_EFFECT: f32 = 70.0;

/// Averse ou sécheresse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum WeatherKind {
    Rain,
    Drought,
}

/// Une cellule météo active. `Copy` et légère, comme [`crate::fire::Fire`].
#[derive(Debug, Clone, Copy)]
pub struct WeatherCell {
    pub pos: (f64, f64),
    pub radius: f64,
    pub kind: WeatherKind,
    pub age_days: u64,
}

/// Déclenche une cellule. **Le seul chemin**, quelle que soit la cause — la
/// météo naturelle et la divinité passent tous deux par ici.
pub(crate) fn start(sim: &mut Sim, pos: (f64, f64), kind: WeatherKind) {
    sim.weather.push(WeatherCell { pos, radius: WEATHER_RADIUS_TILES, kind, age_days: 0 });
}

/// Le décalage d'humidité en un point, dans `[-1, 1]` : `+1` sous le cœur d'une
/// averse, `-1` sous celui d'une sécheresse, nul au-delà des cellules.
///
/// Décroît linéairement du centre au bord — une averse n'a pas de frontière
/// nette. Les cellules qui se recouvrent s'ajoutent, puis on borne : deux pluies
/// superposées ne font pas un déluge, et pluie + sécheresse se neutralisent, ce
/// qui est physiquement raisonnable.
pub fn shift_at(point: (f64, f64), cells: &[WeatherCell]) -> f32 {
    let mut shift = 0.0f32;
    for cell in cells {
        let d = cairn_core::geo::distance(cell.pos, point);
        if d >= cell.radius {
            continue;
        }
        let strength = 1.0 - (d / cell.radius) as f32;
        shift += match cell.kind {
            WeatherKind::Rain => strength,
            WeatherKind::Drought => -strength,
        };
    }
    shift.clamp(-1.0, 1.0)
}

/// La passe quotidienne : vieillir les cellules, dissiper les épuisées, puis
/// tenter une naissance naturelle. No-op complet quand le ciel est calme.
pub(crate) fn daily(sim: &mut Sim) {
    for cell in &mut sim.weather {
        cell.age_days += 1;
    }
    sim.weather.retain(|c| c.age_days < WEATHER_DURATION_DAYS);
    if sim.allow_weather {
        try_form(sim);
    }
}

/// Tente une cellule naturelle. **Le climat local décide de son signe** : un
/// pays humide reçoit des averses, un pays sec des sécheresses — la même
/// géographie qui gouverne déjà les incendies, sans règle dédiée.
fn try_form(sim: &mut Sim) {
    let day = sim.time.tick / TICKS_PER_DAY;
    let mut rng = Pcg32::new(sim.world.seed().derive(salt::WEATHER), day);
    if rng.next_f64() >= WEATHER_CHANCE_PER_DAY {
        return;
    }
    let anchors: Vec<(f64, f64)> =
        sim.agents.query::<&Position>().iter().map(|(_, p)| (p.x, p.y)).collect();
    if anchors.is_empty() {
        return;
    }
    let anchor = anchors[(rng.next_u32() as usize) % anchors.len()];
    let angle = rng.next_f64() * std::f64::consts::TAU;
    let dist = WEATHER_SPAWN_MIN_TILES
        + rng.next_f64() * (WEATHER_SPAWN_MAX_TILES - WEATHER_SPAWN_MIN_TILES);
    let pos = cairn_core::geo::offset(anchor, (angle.cos_p() * dist, angle.sin_p() * dist));

    // L'humidité du lieu donne la probabilité qu'il pleuve plutôt qu'il sèche.
    let tile = sim.world.tile(pos.0.floor() as i64, pos.1.floor() as i64);
    let wetness = f64::from(tile.humidity) / 255.0;
    let kind = if rng.next_f64() < wetness { WeatherKind::Rain } else { WeatherKind::Drought };
    start(sim, pos, kind);
}

// — Le vent du jour (VEN-1) —
//
// Le worldgen ne connaît que le vent **dominant** de la latitude (`wind.rs`).
// Le vent d'un jour s'en écarte : les situations météo durent quelques jours,
// puis tournent, et l'air est parfois calme. Le vent du jour est une fonction
// pure de la seed et du jour (aucun état) : l'écart d'un jour est la somme
// filtrée des tirages des jours précédents, un processus autorégressif
// d'ordre 1 tronqué là où les poids deviennent négligeables.

/// Persistance d'une direction, en jours (e-folding de l'écart). Choix non
/// sourcé (`SOURCES.md` « Vent et portées » : non trouvé) : l'ordre de
/// grandeur des systèmes synoptiques.
const WIND_PERSISTENCE_DAYS: f64 = 3.0;
/// Écart-type stationnaire de la direction autour du dominant, en radians
/// (60°). Choix non sourcé (part du temps sous le secteur dominant : non
/// trouvée).
const WIND_SPREAD_RAD: f64 = std::f64::consts::PI / 3.0;
/// Part des jours calmes : ~6 % du temps sous 1 m/s (Europe centrale,
/// `SOURCES.md`). Lue ici comme une part de jours.
const WIND_CALM_SHARE: f64 = 0.06;
/// Jours passés pris en compte : ρ^20 < 0,2 %.
const WIND_MEMORY_DAYS: u64 = 20;
/// Sous cette force du dominant (calmes de latitude : pot au noir, latitudes
/// des chevaux), il n'a pas de direction : le vent du jour tourne seul.
const WIND_DOMINANT_MIN: f64 = 0.1;

/// Le vent d'un jour en un lieu : la direction **vers laquelle** il souffle
/// (vecteur unitaire, `None` par temps calme).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wind {
    pub toward: Option<(f64, f64)>,
}

/// Un tirage gaussien centré réduit (Box-Muller).
fn gauss(rng: &mut Pcg32) -> f64 {
    let u1 = rng.next_f64().max(1e-12);
    let u2 = rng.next_f64();
    (-2.0 * u1.ln_p()).sqrt() * (std::f64::consts::TAU * u2).cos_p()
}

/// L'écart du vent du jour au dominant (radians), et s'il est calme. Pur de
/// la seed et du jour.
pub fn wind_offset(seed: cairn_core::WorldSeed, day: u64) -> (f64, bool) {
    let base = seed.derive(crate::salt::WIND);
    let rho = (-1.0 / WIND_PERSISTENCE_DAYS).exp_p();
    let sigma = WIND_SPREAD_RAD * (1.0 - rho * rho).sqrt();
    let mut offset = 0.0;
    let mut weight = 1.0;
    let mut calm = false;
    for k in 0..=WIND_MEMORY_DAYS.min(day) {
        let mut rng = Pcg32::new(base, day - k);
        if k == 0 {
            calm = rng.next_f64() < WIND_CALM_SHARE;
        } else {
            rng.next_f64();
        }
        offset += weight * sigma * gauss(&mut rng);
        weight *= rho;
    }
    (offset, calm)
}

/// Le vent du jour en `pos` : le dominant de la latitude, tourné de l'écart
/// du jour.
pub fn wind_at(worldgen: &cairn_worldgen::WorldGen, seed: cairn_core::WorldSeed, day: u64, pos: (f64, f64)) -> Wind {
    let (offset, calm) = wind_offset(seed, day);
    wind_toward(worldgen, offset, calm, pos)
}

/// Le vent en `pos` pour un écart du jour déjà tiré ([`wind_offset`]) : ce
/// qu'appellent les boucles par bête, l'écart ne se tirant qu'une fois par tour.
pub fn wind_toward(worldgen: &cairn_worldgen::WorldGen, offset: f64, calm: bool, pos: (f64, f64)) -> Wind {
    if calm {
        return Wind { toward: None };
    }
    let (vx, vy) = worldgen.wind.wind(pos.0.floor() as i64, pos.1.floor() as i64);
    let base = if vx.hypot_p(vy) < WIND_DOMINANT_MIN { 0.0 } else { vy.atan2_p(vx) };
    let a = base + offset;
    Wind { toward: Some((a.cos_p(), a.sin_p())) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::WorldSeed;

    fn cell(kind: WeatherKind, x: f64) -> WeatherCell {
        WeatherCell { pos: (x, 0.0), radius: WEATHER_RADIUS_TILES, kind, age_days: 0 }
    }

    #[test]
    fn le_decalage_est_maximal_au_centre_et_nul_au_loin() {
        let cells = vec![cell(WeatherKind::Rain, 0.0)];
        assert!((shift_at((0.0, 0.0), &cells) - 1.0).abs() < 1e-5, "plein centre : +1");
        let bord = shift_at((WEATHER_RADIUS_TILES * 0.5, 0.0), &cells);
        assert!((bord - 0.5).abs() < 0.01, "mi-rayon : ~0,5 ({bord:.3})");
        assert_eq!(shift_at((WEATHER_RADIUS_TILES + 1.0, 0.0), &cells), 0.0, "au-delà : rien");
    }

    /// Les signes sont opposés, et deux cellules contraires se neutralisent —
    /// c'est ce qui fait que « pluie » et « sécheresse » sont bien un seul
    /// mécanisme et non deux systèmes qui pourraient diverger.
    #[test]
    fn pluie_et_secheresse_sont_de_signes_opposes_et_se_compensent() {
        assert!(shift_at((0.0, 0.0), &[cell(WeatherKind::Rain, 0.0)]) > 0.0);
        assert!(shift_at((0.0, 0.0), &[cell(WeatherKind::Drought, 0.0)]) < 0.0);
        let opposees = vec![cell(WeatherKind::Rain, 0.0), cell(WeatherKind::Drought, 0.0)];
        assert_eq!(shift_at((0.0, 0.0), &opposees), 0.0, "elles s'annulent");
    }

    /// Une cellule se dissipe d'elle-même : la météo est passagère, c'est
    /// précisément pourquoi elle ne touche jamais `Tile::humidity`.
    #[test]
    fn une_cellule_se_dissipe() {
        let mut sim = Sim::new(WorldSeed(1), 64);
        sim.allow_weather = false; // pas de naissance parasite pendant le test
        start(&mut sim, (0.0, 0.0), WeatherKind::Rain);
        assert_eq!(sim.weather.len(), 1);
        for _ in 0..WEATHER_DURATION_DAYS {
            daily(&mut sim);
        }
        assert!(sim.weather.is_empty(), "l'averse doit finir par passer");
    }

    /// VEN-1 : le vent du jour suit le dominant en moyenne, garde sa direction
    /// quelques jours, et se calme ~6 % des jours. Dix ans de jours.
    #[test]
    fn le_vent_du_jour_suit_le_dominant_et_persiste() {
        let seed = WorldSeed(42);
        let days: Vec<(f64, bool)> = (0..3600).map(|d| wind_offset(seed, d)).collect();
        let calm = days.iter().filter(|d| d.1).count() as f64 / days.len() as f64;
        assert!((0.045..0.075).contains(&calm), "part des jours calmes : {calm:.3}");
        // Moyenne circulaire de l'écart : proche de zéro.
        let (c, s) = days.iter().fold((0.0, 0.0), |(c, s), d| (c + d.0.cos_p(), s + d.0.sin_p()));
        let mean = s.atan2_p(c).to_degrees();
        assert!(mean.abs() < 10.0, "direction moyenne : {mean:.1}° du dominant");
        // Autocorrélation à un jour : ρ = e^(-1/3) ≈ 0,72.
        let x: Vec<f64> = days.iter().map(|d| d.0).collect();
        let m = x.iter().sum::<f64>() / x.len() as f64;
        let var = x.iter().map(|v| (v - m).powi_p(2)).sum::<f64>();
        let cov = x.windows(2).map(|w| (w[0] - m) * (w[1] - m)).sum::<f64>();
        let r = cov / var;
        assert!((0.62..0.82).contains(&r), "autocorrélation à un jour : {r:.2}");
        let sd = (var / x.len() as f64).sqrt().to_degrees();
        assert!((50.0..70.0).contains(&sd), "écart-type : {sd:.0}°");
        assert_eq!(wind_offset(seed, 1234), wind_offset(seed, 1234), "pur de la seed et du jour");
    }
}
