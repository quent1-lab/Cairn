//! **Le champ de gibier par maille** (CHA-5). Le gibier n'est simulé en
//! troupeaux que près des humains ; hors de vue, chaque maille de pâturage de
//! 2 km garde un compte de têtes par espèce qui vit **selon les mêmes lois**
//! que les troupeaux — le fourrage de la maille (`Rangeland`) et la
//! démographie (`herd_life_tick`) — et garde l'histoire : ce qu'on a chassé,
//! ce qu'on a laissé.
//!
//! Une maille est **vivante** (ses têtes sont des troupeaux) ou **dormante**
//! (ses têtes sont un compte), d'un bloc : le fourrage d'une maille n'a qu'un
//! seul propriétaire à la fois. Elle s'endort quand son centre passe au-delà
//! de `sleep_radius` de tout humain, se réveille quand il revient à
//! moins de `wake_radius` ; l'écart entre les deux évite le va-et-vient.
//! Une maille jamais vue naît au jour 0 avec la densité du placement d'une
//! scène, puis vit jusqu'au jour où on la rencontre : elle a l'âge du monde,
//! pas celui de la visite.
//!
//! **Sans prédateurs** (décision de l'utilisateur, 2026-11-08) : un couple
//! proie-prédateur ne se grossit pas (`docs/archives/ETAT.md`, six biais mesurés). Les
//! meutes restent des entités ; le gibier dormant suit la loi sans loups. Le
//! biais est mesuré (CAP 3.3) : avec loups, le gibier vaut 96 % de ce qu'il
//! vaut sans à l'an 1, 82-84 % à l'an 4. **Le renne dormant ne migre pas.**
//!
//! Une maille dormante est rejouée **à la demande** (dépôt, réveil), jour par
//! jour depuis sa dernière date, tick par tick comme les troupeaux vivants :
//! aucun tirage ne dépend du moment du rejeu, la trajectoire est la même
//! quelle que soit la date de la visite.

use std::collections::{BTreeMap, BTreeSet};

use cairn_core::{DAYS_PER_YEAR, Pcg32, Portable, TICKS_PER_DAY, WorldSeed, splitmix64};

use crate::climate::Climate;
use crate::fauna::{
    ByHerbivore, FAUNA_ABANDON_TILES, FAUNA_PERIMETER_TILES, Forage, HERD_MIN, HERD_START, Herd, Pasture, RANGE_ZONE_TILES,
    Rangeland, SITE_HEADS, Species, Spring, ZONE_SAMPLES, accessible_forage_g_m2_yr, herd_life_tick, share_forage,
};
use crate::salt;

/// Une maille se réveille quand son centre passe à moins de cette distance
/// d'un humain : le bord de la faune (`reach`, 8 km par défaut) plus la
/// demi-diagonale d'une maille, pour que tout point en deçà du bord soit dans
/// une maille vivante.
pub fn wake_radius(reach: f64) -> f64 {
    reach + RANGE_ZONE_TILES * std::f64::consts::FRAC_1_SQRT_2
}

/// Une maille s'endort quand son centre est au-delà de cette distance de tout
/// humain : le double du bord (la distance où l'on retirait les troupeaux
/// abandonnés, `FAUNA_ABANDON_TILES`).
pub fn sleep_radius(reach: f64) -> f64 {
    2.0 * reach
}

/// Densité d'une maille au jour 0 : celle du placement d'une scène
/// (`scenario::populate`, `SITE_HEADS` têtes par site, un site tous les
/// 1,5 km), sur toute terre qui porte du fourrage. Une condition initiale,
/// pas un équilibre : la maille vit ensuite selon les lois du modèle.
const DAY0_HEADS_PER_KM2: f32 = SITE_HEADS / (1.5 * 1.5);

/// Échantillons par côté d'une maille (4 × 4, un tous les 500 m), comme la
/// production de `Rangeland`.
const SAMPLES: i64 = 4;
const SAMPLE_KM2: f32 = 4.0 / (SAMPLES * SAMPLES) as f32;
/// Aire d'une maille, km² (les groupes d'un compte, voie B).
pub const ZONE_KM2: f32 = 4.0;

const DT_DAYS: f32 = 1.0 / TICKS_PER_DAY as f32;

/// Côté du domaine d'une scène, en mailles de 2 km : 200 km (décision de
/// l'utilisateur, CADRAGE §31).
pub const DOMAIN_SIDE_ZONES: i64 = 100;

/// **Le domaine fini** (AGR-1, CADRAGE §30-31) : un carré de mailles fixé
/// sans les humains (centré sur le foyer de la scène, choisi par la seed).
/// Toutes ses mailles naissent au jour 0 et vivent chaque jour, qu'un humain
/// passe ou non : l'ensemble des mailles ne dépend plus du chemin des humains.
///
/// **Sur le globe** (J2-d) : six carrés, un par face de l'atlas
/// (`cairn_core::globe`), de `side` mailles, espacés de `stride` mailles le long
/// des `x` ; la bande vide entre deux faces est hors du domaine (la mer du
/// générateur). Le plan est le cas d'un seul carré.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Domain {
    /// La maille du coin bas-gauche (du premier carré).
    pub min: (i64, i64),
    /// Côté d'un carré, en mailles.
    pub side: i64,
    /// Nombre de carrés (1 sur le plan, 6 sur le globe).
    pub faces: i64,
    /// Pas entre deux carrés, en mailles, le long des `x`.
    pub stride: i64,
}

/// Sur le plan, la forme dérivée d'avant J2-d (le témoin T0 hache le `Debug`
/// du domaine : il ne doit pas changer d'un octet).
impl std::fmt::Debug for Domain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_struct("Domain");
        d.field("min", &self.min).field("side", &self.side);
        if self.faces != 1 {
            d.field("faces", &self.faces).field("stride", &self.stride);
        }
        d.finish()
    }
}

impl Domain {
    /// Le carré de `side` mailles autour de la maille `center` (la maille du
    /// centre est la `side / 2`-ième de chaque côté).
    pub fn around(center: (i64, i64), side: i64) -> Self {
        Domain { min: (center.0 - side / 2, center.1 - side / 2), side, faces: 1, stride: side }
    }

    /// Le globe entier (J2-d) : les mailles des six faces de l'atlas. Une
    /// face fait `n` tuiles de côté, un multiple de la maille (2 km).
    pub fn globe(g: &cairn_core::globe::Globe) -> Self {
        let t = crate::fauna::RANGE_ZONE_TILES as i64;
        assert!(g.n % t == 0, "une face de {} tuiles ne se découpe pas en mailles de {t}", g.n);
        Domain { min: (0, 0), side: g.n / t, faces: 6, stride: g.pitch() / t }
    }

    pub fn contains(&self, zone: (i64, i64)) -> bool {
        let dx = zone.0 - self.min.0;
        (0..(self.faces - 1) * self.stride + self.side).contains(&dx)
            && dx % self.stride < self.side
            && (self.min.1..self.min.1 + self.side).contains(&zone.1)
    }

    /// Le coin bas-gauche, en mailles, du carré qui contient `zone` (le
    /// domaine lui-même sur le plan).
    pub fn square_min(&self, zone: (i64, i64)) -> (i64, i64) {
        let f = (zone.0 - self.min.0).div_euclid(self.stride).clamp(0, self.faces - 1);
        (self.min.0 + f * self.stride, self.min.1)
    }

    /// Ses mailles, carré par carré, ligne par ligne.
    pub fn zones(self) -> impl Iterator<Item = (i64, i64)> {
        let (min, side, stride) = (self.min, self.side, self.stride);
        (0..self.faces).flat_map(move |f| (0..side * side).map(move |k| (min.0 + f * stride + k % side, min.1 + k / side)))
    }

    /// Nombre de mailles.
    pub fn len(&self) -> i64 {
        self.faces * self.side * self.side
    }
}

/// Une maille dormante : son fourrage sur pied (herbe, brout) et ses têtes,
/// par espèce, au soir du jour `day`.
#[derive(Debug, Clone)]
pub struct Dormant {
    pub day: u64,
    pub stock: Forage,
    pub herds: Vec<Herd>,
    /// Le nombre de groupes de chaque compte, rangé comme `herds` (LOU, voie B,
    /// CADRAGE §51.2) : une meute rencontre des groupes, pas des têtes. Il vit
    /// par la scission et la fusion du modèle fin, en espérance
    /// ([`groups_hour`]) ; il ne change rien aux têtes.
    pub groups: Vec<f32>,
}

/// Une heure des groupes d'un compte de `heads` têtes en `groups` groupes, sur
/// une maille de `area_km2` (LOU, voie B, CADRAGE §51.2) : la scission et la
/// fusion du modèle fin, en espérance, sans tirage.
/// - **Scission** (`fauna::update_herds`) : un groupe de n têtes (n ≥ 2) se
///   scinde avec la probabilité `HERD_SPLIT_PER_HEAD2 · n²` par heure ; n est
///   ici la taille moyenne.
/// - **Fusion** (`fauna::merge_plan`) : deux groupes qui se voient (à moins de
///   `GROUP_CONTACT_TILES`) se rejoignent ; un groupe a un voisin en vue avec la
///   probabilité `1 − exp(−(N − 1) · π r² / aire)`, les groupes posés au hasard
///   dans la maille ; une fusion par paire, au plus une par groupe.
/// Un groupe compte au moins une bête : jamais plus de groupes que de têtes,
/// jamais moins d'un s'il reste une bête.
/// Dispersion des tailles des troupeaux du modèle fin, k = E[n²] ÷ E[n]²
/// (LOU, B0 refait) : la scission du fin croît comme n² de chaque troupeau, le
/// compte ne connaît que la moyenne n̄ et scinde donc à `k · n̄²`. Mesuré au
/// montage (`voie_b_montage fin`, jours 10-30) : 1,28-1,42 selon la densité,
/// le cerf et l'aurochs, la forêt et la prairie.
pub const COUNT_SIZE_K: f32 = 1.35;

/// Les troupeaux du modèle fin fusionnent moins qu'une pose au hasard ne le
/// prédit (LOU, B0 refait) : à nombre de troupeaux stable, fusions = scissions,
/// 0,041-0,078 par troupeau-heure contre 0,083-0,140 à pose uniforme (montage
/// fin sur 90 jours, aurochs et cerf, 4 et 8 têtes/km²) ; le rapport, 0,50-0,56.
/// Ils sont plus espacés qu'au hasard ; la cause n'est pas cherchée.
pub const COUNT_MERGE_E: f32 = 0.52;

pub fn groups_hour(heads: f32, groups: f32, area_km2: f32) -> f32 {
    if heads < HERD_MIN {
        return 0.0;
    }
    let n_groups = groups.clamp(1.0, heads);
    let size = heads / n_groups;
    let split = if size >= 2.0 {
        n_groups * (crate::fauna::HERD_SPLIT_PER_HEAD2 * COUNT_SIZE_K * size * size).min(1.0)
    } else {
        0.0
    };
    let r_km = crate::fauna::GROUP_CONTACT_TILES as f32 / cairn_core::km_to_tiles(1.0) as f32;
    let seen = 1.0 - (-(n_groups - 1.0) * std::f32::consts::PI * r_km * r_km / area_km2).exp_p();
    let merged = n_groups * 0.5 * seen * COUNT_MERGE_E;
    (n_groups + split - merged).clamp(1.0, heads)
}

/// Ce que le champ a fait aux têtes (observation, bilan de CHA-5) : têtes
/// nées au jour 0 dans les mailles créées, et croît net des rejeux.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FieldFlows {
    pub created: f64,
    pub grown: f64,
    /// Têtes prises dans les comptes par les meutes de la voie B (§51).
    pub preyed: f64,
    /// Têtes passées d'un compte à un compte voisin (§52, observation).
    pub spread: f64,
}

/// Coefficient de diffusion du gibier du modèle fin, km² par jour (LOU, §52) :
/// mesuré par un lâcher sans meute (`voie_b_montage lacher`, jours 30-120),
/// le même pour le cerf et l'aurochs, en forêt et en prairie (0,016-0,019).
pub const COUNT_SPREAD_KM2_DAY: f32 = 0.02;

/// Observation (HER, après la clôture) : par espèce (`Species as u32`) et par
/// mois de l'année (`(jour mod DAYS_PER_YEAR) × 12 / DAYS_PER_YEAR` ; le mois 0 est le cœur de l'hiver au
/// nord), les têtes·jours, les têtes·jours rationnées (satiété < 1 ; part du
/// fourrage avant HAB (b)), la somme des têtes·jours × satiété, la somme des têtes·jours ×
/// facteur d'habitat, et les adultes morts de faim. La simulation ne la lit
/// pas ; `None` par défaut (hors du témoin T0).
pub type FieldMonths = BTreeMap<(u32, u32), [f64; 5]>;

#[derive(Default)]
pub struct FaunaField {
    live: BTreeSet<(i64, i64)>,
    dormant: BTreeMap<(i64, i64), Dormant>,
    /// Le facteur d'habitat de chaque espèce dans chaque maille, pur du monde
    /// (AGR-0c) : lu une fois. Sans ce cache, un rejeu lisait seize biomes au
    /// monde (≈ 2,8 ms sur la Pi), mille fois le prix d'un jour de démographie.
    habitats: BTreeMap<(i64, i64), Vec<(Species, f32)>>,
    /// Le domaine fini, s'il y en a un (AGR-1b) ; sans lui, le champ reste
    /// paresseux (une maille naît à la première visite).
    domain: Option<Domain>,
    pub flows: FieldFlows,
    /// Observation par espèce et par mois (`FieldMonths`), allumée par un banc.
    pub months: Option<FieldMonths>,
    /// Fils du rejeu quotidien (`replay_all`, J2-d2) ; 0 et 1 : un seul. Le
    /// monde n'en dépend pas, au bit près.
    pub threads: usize,
    /// Feature `profile` (J2-d) : le temps du rejeu quotidien (`replay_all`),
    /// sommé sur les fils (le temps écoulé se lit sur la phase du champ),
    /// en (nanosecondes, mailles rejouées), des mailles avec gibier [0] et sans
    /// gibier [1] (mer, glace, désert nu) au moment du rejeu.
    #[cfg(feature = "profile")]
    pub replay_cost: [(u128, u64); 2],
}

/// Feature `profile` (J2-d1) : où va le temps d'un jour de maille rejoué, en
/// nanosecondes cumulées : la pousse du fourrage [0], la saison et la lumière
/// [1], les vingt-quatre heures des bêtes [2].
#[cfg(feature = "profile")]
pub mod replay_parts {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::time::Instant;

    static NS: [AtomicU64; 3] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];

    pub(super) fn note(i: usize, since: Instant) -> Instant {
        let now = Instant::now();
        NS[i].fetch_add((now - since).as_nanos() as u64, Relaxed);
        now
    }

    pub fn read() -> [u64; 3] {
        std::array::from_fn(|i| NS[i].load(Relaxed))
    }
}

/// Le facteur d'habitat de `species` dans `zone`, calculé la première fois
/// sur les biomes d'échantillon de la maille (`Rangeland::zone_biomes`).
fn habitat_cached(
    cache: &mut BTreeMap<(i64, i64), Vec<(Species, f32)>>,
    worldgen: &cairn_worldgen::WorldGen,
    range: &mut Rangeland,
    zone: (i64, i64),
    species: Species,
) -> f32 {
    let known = cache.entry(zone).or_default();
    match known.iter().find(|(s, _)| *s == species) {
        Some(&(_, f)) => f,
        None => {
            let f = habitat(&range.zone_biomes(worldgen, zone), species);
            known.push((species, f));
            f
        }
    }
}

/// Centre d'une maille, en tuiles.
pub fn zone_center(zone: (i64, i64)) -> (f64, f64) {
    ((zone.0 as f64 + 0.5) * RANGE_ZONE_TILES, (zone.1 as f64 + 0.5) * RANGE_ZONE_TILES)
}

/// Une place sur la terre ferme de la maille, tirée au hasard : seize tirages
/// (les mêmes qu'avant ce correctif quand l'un d'eux tombe sur la terre) ; sinon
/// (maille presque noyée), la première tuile de terre d'un balayage tous les
/// 4 tuiles, parti d'un point tiré. `None` si la maille n'a pas de terre.
/// Avant (2026-11-19), le dernier tirage était gardé même dans l'eau : du gibier
/// naissait en mer et n'en sortait plus.
pub fn land_spot(zone: (i64, i64), rng: &mut Pcg32, mut walkable: impl FnMut(i64, i64) -> bool) -> Option<(f64, f64)> {
    let mut at;
    for _ in 0..16 {
        let p = (
            zone.0 as f64 * RANGE_ZONE_TILES + rng.next_f64() * RANGE_ZONE_TILES,
            zone.1 as f64 * RANGE_ZONE_TILES + rng.next_f64() * RANGE_ZONE_TILES,
        );
        at = p;
        if walkable(p.0.floor() as i64, p.1.floor() as i64) {
            return Some(p);
        }
    }
    let _ = at;
    const STEP: i64 = 4;
    let side = (RANGE_ZONE_TILES as i64) / STEP;
    let n = side * side;
    let start = (rng.next_f64() * n as f64) as i64;
    let (x0, y0) = ((zone.0 as f64 * RANGE_ZONE_TILES) as i64, (zone.1 as f64 * RANGE_ZONE_TILES) as i64);
    (0..n).map(|k| (start + k) % n).find_map(|k| {
        let (x, y) = (x0 + (k % side) * STEP, y0 + (k / side) * STEP);
        walkable(x, y).then_some((x as f64 + 0.5, y as f64 + 0.5))
    })
}

fn zone_rng(seed: WorldSeed, zone: (i64, i64), a: u64, b: u64) -> Pcg32 {
    let h = splitmix64(zone.0 as u64 ^ splitmix64(zone.1 as u64 ^ splitmix64(a ^ splitmix64(b))));
    Pcg32::new(seed.derive(salt::FIELD) ^ h, 0)
}

/// Fusionne `o` dans `into` : la règle de la fusion des troupeaux
/// (`Sim::step`) — réserves à proportion des têtes, jeunes et naissances à
/// venir additionnés.
pub fn merge_into(into: &mut Herd, o: &Herd) {
    into.absorb(o);
}

/// Coupe un compte en groupes d'au plus `HERD_START` têtes (le placement
/// d'une scène) ; chacun emporte sa part des jeunes et des naissances. La
/// scission et la fusion (GRP-1b) refont ensuite la taille réelle.
pub fn split(herd: &Herd) -> Vec<Herd> {
    let n = (herd.population / HERD_START).ceil().max(1.0);
    let f = 1.0 / n;
    (0..n as usize)
        .map(|_| {
            let mut g = *herd;
            g.population *= f;
            g.scale_classes(f);
            g.home = None;
            g.flee_ticks = 0;
            g
        })
        .collect()
}

/// La moyenne du facteur d'habitat de l'espèce sur les échantillons de la
/// maille qui portent du fourrage. Observation seule depuis HAB (b) (mois du
/// champ) : ce que mange une espèce passe par son régime.
pub fn habitat(biomes: &[cairn_worldgen::Biome; ZONE_SAMPLES], species: Species) -> f32 {
    let (mut sum, mut n) = (0.0f32, 0u32);
    for &biome in biomes {
        if accessible_forage_g_m2_yr(biome) > 0.0 {
            sum += species.habitat_factor(biome);
            n += 1;
        }
    }
    if n == 0 { 0.0 } else { sum / n as f32 }
}

/// Une maille où rien ne pousse et où rien ne vit (la mer, surtout) ne change
/// pas : seule sa date avance, que lit le réveil (J2-d2). Rend vrai si c'est fait.
fn skip_barren(d: &mut Dormant, p: &Pasture, through: u64) -> bool {
    let still = d.herds.is_empty() && d.stock == [0.0; 2] && p.barren();
    if still {
        d.day = through;
    }
    still
}

/// Fait vivre une maille dormante jusqu'au soir du jour `through`, tick par
/// tick (voir [`FaunaField::replay`]) ; rend la variation de ses têtes. Ne lit
/// et n'écrit que cette maille : les mailles se rejouent dans n'importe quel
/// ordre, sur n'importe quel fil (J2-d2). `watch` : les relevés mensuels et
/// l'habitat de chaque compte.
fn live_through(
    climate: &Climate,
    p: &Pasture,
    seed: WorldSeed,
    zone: (i64, i64),
    d: &mut Dormant,
    through: u64,
    mut watch: Option<(&mut FieldMonths, Vec<f32>)>,
) -> f64 {
    let before: f64 = d.herds.iter().map(|h| f64::from(h.population)).sum();
    for day in d.day + 1..=through {
        #[cfg(feature = "profile")]
        let t0 = std::time::Instant::now();
        d.stock = p.grow(climate, d.stock, day);
        #[cfg(feature = "profile")]
        let t1 = replay_parts::note(0, t0);
        if d.herds.is_empty() {
            continue;
        }
        let spring = p.spring(climate, day);
        let pd = crate::fauna::photo_day(climate, ((zone.0 as f64 + 0.5) * crate::fauna::RANGE_ZONE_TILES) as i64, ((zone.1 as f64 + 0.5) * crate::fauna::RANGE_ZONE_TILES) as i64, day);
        #[cfg(feature = "profile")]
        let t2 = replay_parts::note(1, t1);
        for t in 0..TICKS_PER_DAY {
            // Le même partage qu'en voie B (HAB (b)) : chaque espèce son
            // régime, dans sa panse.
            // À l'appétit du jour (HIV-1c).
            let mut want: ByHerbivore = [0.0; 4];
            for h in &d.herds {
                if let Some(i) = h.species.herbivore_index() {
                    want[i] += h.forage_heads() * h.species.daily_ration_kg() * h.species.appetite_at(pd) * DT_DAYS;
                }
            }
            let (satiety, _) = share_forage(&mut d.stock, &want);
            let sp = match spring {
                Spring::Continuous => Spring::Continuous,
                Spring::GreenUp if t == 0 => Spring::GreenUp,
                _ => Spring::None,
            };
            for (i, h) in d.herds.iter_mut().enumerate() {
                if h.population <= 0.0 {
                    continue;
                }
                let heads = f64::from(h.population);
                let share = h.species.herbivore_index().map_or(1.0, |k| satiety[k] * h.species.appetite_at(pd));
                let life = herd_life_tick(h, share, sp, pd);
                if let Some((m, hab)) = watch.as_mut() {
                    let w = heads * f64::from(DT_DAYS);
                    let e = m.entry((h.species as u32, (day % DAYS_PER_YEAR * 12 / DAYS_PER_YEAR) as u32)).or_default();
                    e[0] += w;
                    e[1] += if share < 1.0 { w } else { 0.0 };
                    e[2] += w * f64::from(share);
                    e[3] += w * f64::from(hab[i]);
                    e[4] += f64::from(life.adults_starved);
                }
                if h.population < HERD_MIN && h.population > 0.0 {
                    let tick = day * TICKS_PER_DAY + t;
                    let keep = h.population / HERD_MIN;
                    if zone_rng(seed, zone, tick, i as u64 + 1).next_f32() < keep {
                        let k = HERD_MIN / h.population;
                        h.scale_classes(k);
                        h.population = HERD_MIN;
                    } else {
                        h.population = 0.0;
                    }
                }
            }
            // Les groupes (voie B, §51.2) : lus par les meutes seules.
            for (h, g) in d.herds.iter().zip(d.groups.iter_mut()) {
                *g = groups_hour(h.population, *g, ZONE_KM2);
            }
            // Un troupeau éteint quitte la maille à l'instant, comme un
            // troupeau vivant (`update_herds` le retire au tick de sa
            // mort) : il ne mange plus par ses jeunes, et le rang des
            // suivants (leur tirage) ne dépend pas de la longueur du rejeu
            // (contre-lecture d'AGR-1, point 1).
            if d.herds.iter().any(|h| h.population <= 0.0) {
                let alive: Vec<bool> = d.herds.iter().map(|h| h.population > 0.0).collect();
                let mut k = 0;
                if let Some((_, hab)) = watch.as_mut() {
                    hab.retain(|_| {
                        k += 1;
                        alive[k - 1]
                    });
                    k = 0;
                }
                d.groups.retain(|_| {
                    k += 1;
                    alive[k - 1]
                });
                d.herds.retain(|h| h.population > 0.0);
            }
        }
        #[cfg(feature = "profile")]
        replay_parts::note(2, t2);
    }
    let alive: Vec<bool> = d.herds.iter().map(|h| h.population > 0.0).collect();
    let mut k = 0;
    d.groups.retain(|_| {
        k += 1;
        alive[k - 1]
    });
    d.herds.retain(|h| h.population > 0.0);
    d.day = through;
    let after: f64 = d.herds.iter().map(|h| f64::from(h.population)).sum();
    after - before
}

/// Un rejeu à faire par un fil : la maille, son pâturage, et ce qu'il rend.
struct Replay<'a> {
    zone: (i64, i64),
    d: &'a mut Dormant,
    p: &'a Pasture,
    grown: f64,
    /// Feature `profile` : temps du rejeu (ns), et si la maille portait du gibier.
    #[cfg(feature = "profile")]
    cost: (u64, bool),
}

impl Replay<'_> {
    fn run(&mut self, climate: &Climate, seed: WorldSeed, through: u64) {
        #[cfg(feature = "profile")]
        let (t0, game) = (std::time::Instant::now(), !self.d.herds.is_empty());
        self.grown = live_through(climate, self.p, seed, self.zone, self.d, through, None);
        #[cfg(feature = "profile")]
        {
            self.cost = (t0.elapsed().as_nanos() as u64, game);
        }
    }
}

/// Mailles prises à la fois par un fil.
const REPLAY_BATCH: usize = 256;

impl FaunaField {
    pub fn is_live(&self, zone: (i64, i64)) -> bool {
        self.live.contains(&zone)
    }

    pub fn live_zones(&self) -> impl Iterator<Item = &(i64, i64)> {
        self.live.iter()
    }

    /// Mailles vivantes et dormantes.
    pub fn len(&self) -> (usize, usize) {
        (self.live.len(), self.dormant.len())
    }

    pub fn is_empty(&self) -> bool {
        self.live.is_empty() && self.dormant.is_empty()
    }

    /// Têtes dormantes, à la date de leur dernier rejeu (observation).
    pub fn dormant_heads(&self) -> f64 {
        self.dormant.values().flat_map(|d| d.herds.iter()).map(|h| f64::from(h.population)).sum()
    }

    /// Une maille jamais vue, au soir du jour 0.
    fn create(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        range: &mut Rangeland,
        seed: WorldSeed,
        zone: (i64, i64),
    ) -> Dormant {
        let mut herds: Vec<Herd> = Vec::new();
        for (k, &biome) in range.zone_biomes(worldgen, zone).iter().enumerate() {
            if accessible_forage_g_m2_yr(biome) <= 0.0 {
                continue;
            }
            let species = Species::herbivore_for_biome(biome, &mut zone_rng(seed, zone, 0, k as u64));
            let heads = DAY0_HEADS_PER_KM2 * SAMPLE_KM2;
            match herds.iter_mut().find(|h| h.species == species) {
                Some(h) => h.population += heads,
                None => herds.push(Herd::new(heads, species)),
            }
        }
        self.flows.created += herds.iter().map(|h| f64::from(h.population)).sum::<f64>();
        // Les groupes du placement d'une scène (`split`) : des groupes de `HERD_START`.
        let groups = herds.iter().map(|h| (h.population / HERD_START).ceil().max(1.0)).collect();
        Dormant { day: 0, stock: range.initial_stock(worldgen, climate, zone, 0), herds, groups }
    }

    /// Fait vivre une maille dormante jusqu'au soir du jour `through`, tick
    /// par tick, comme `fauna::update_herds` fait vivre un troupeau : la
    /// maille offre sa part de fourrage à la demande de toutes ses têtes, la
    /// saison ouvre les naissances, une bête vit ou meurt entière (GRP-1c).
    #[allow(clippy::too_many_arguments)]
    fn replay(
        flows: &mut FieldFlows,
        months: &mut Option<FieldMonths>,
        habitats: &mut BTreeMap<(i64, i64), Vec<(Species, f32)>>,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        range: &mut Rangeland,
        seed: WorldSeed,
        zone: (i64, i64),
        d: &mut Dormant,
        through: u64,
    ) {
        if through <= d.day {
            return;
        }
        let p = range.pasture(worldgen, climate, zone);
        if skip_barren(d, &p, through) {
            return;
        }
        // L'habitat n'est lu que par les relevés mensuels.
        let watch = months.as_mut().map(|m| (m, d.herds.iter().map(|h| habitat_cached(habitats, worldgen, range, zone, h.species)).collect()));
        flows.grown += live_through(climate, &p, seed, zone, d, through, watch);
    }

    /// La maille dormante `zone`, rejouée jusqu'au soir du jour `through`
    /// (créée au jour 0 si on ne l'a jamais vue).
    fn dormant_through(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        range: &mut Rangeland,
        seed: WorldSeed,
        zone: (i64, i64),
        through: u64,
    ) -> Dormant {
        let mut d = match self.dormant.remove(&zone) {
            Some(d) => d,
            None => self.create(worldgen, climate, range, seed, zone),
        };
        Self::replay(&mut self.flows, &mut self.months, &mut self.habitats, worldgen, climate, range, seed, zone, &mut d, through);
        d
    }

    /// Observation (AGR-0, le coût du champ) : rejoue la maille dormante
    /// `zone` jusqu'au soir du jour `through` (créée au jour 0 si on ne l'a
    /// jamais vue) et la garde dormante. Le même chemin que le réveil et le
    /// dépôt ; la simulation ne l'appelle pas.
    #[allow(clippy::too_many_arguments)]
    pub fn replay_through(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        range: &mut Rangeland,
        seed: WorldSeed,
        zone: (i64, i64),
        through: u64,
    ) {
        debug_assert!(!self.is_live(zone));
        let d = self.dormant_through(worldgen, climate, range, seed, zone, through);
        self.dormant.insert(zone, d);
    }

    /// Le domaine fini, s'il y en a un.
    pub fn domain(&self) -> Option<Domain> {
        self.domain
    }

    /// Pose le domaine fini (AGR-1b) : toutes ses mailles naissent au soir du
    /// jour 0 (une maille déjà connue garde son état). Au plus une fois.
    pub fn set_domain(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        range: &mut Rangeland,
        seed: WorldSeed,
        domain: Domain,
    ) {
        assert!(self.domain.is_none(), "le domaine se pose une fois");
        self.domain = Some(domain);
        for z in domain.zones() {
            if !self.is_live(z) && !self.dormant.contains_key(&z) {
                let d = self.create(worldgen, climate, range, seed, z);
                self.dormant.insert(z, d);
            }
        }
    }

    /// Fait vivre chaque maille dormante du domaine jusqu'au soir du jour
    /// `through` (AGR-1b) : la même fonction que le réveil, appelée chaque
    /// jour au lieu d'à la visite. Aucun tirage ne dépend du moment du rejeu :
    /// la trajectoire d'une maille est la même.
    pub fn replay_domain(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        range: &mut Rangeland,
        seed: WorldSeed,
        through: u64,
    ) {
        let Some(domain) = self.domain else { return };
        if self.months.is_some() {
            for z in domain.zones() {
                if let Some(d) = self.dormant.get_mut(&z) {
                    Self::replay(&mut self.flows, &mut self.months, &mut self.habitats, worldgen, climate, range, seed, z, d, through);
                }
            }
            return;
        }
        // Le bilan se somme dans l'ordre de `Domain::zones` (face, rangée,
        // colonne), celui d'avant J2-d2 : T0 le hache.
        let face = |z: (i64, i64)| if domain.faces > 1 { (z.0 - domain.min.0).div_euclid(domain.stride) } else { 0 };
        self.replay_many(worldgen, climate, range, seed, through, |z| domain.contains(z), |z| (face(z), z.1, z.0));
    }

    /// Une meute de la voie B prend une bête du compte `i` de la maille
    /// `zone` (CADRAGE §42.3) : jeunes et naissances à venir au prorata, comme
    /// `fauna::apply_kills` ; jamais plus de groupes que de têtes. Rend ce qui
    /// a été pris.
    pub fn take_head(&mut self, zone: (i64, i64), i: usize) -> f32 {
        let Some(d) = self.dormant.get_mut(&zone) else { return 0.0 };
        let h = &mut d.herds[i];
        let taken = h.population.min(1.0);
        let left = h.population - taken;
        h.scale_classes(if h.population > 0.0 { left / h.population } else { 0.0 });
        h.population = left;
        d.groups[i] = d.groups[i].min(left.max(0.0));
        self.flows.preyed += f64::from(taken);
        taken
    }

    /// Le gibier passe d'un compte à l'autre (LOU, CADRAGE §52), une fois par
    /// jour, toutes les mailles dormantes rejouées jusqu'au soir de `day` :
    /// chaque groupe d'un compte part vers chacune des quatre mailles voisines
    /// avec la probabilité `D / L²` (D = [`COUNT_SPREAD_KM2_DAY`], L le côté
    /// d'une maille), la diffusion du gibier du modèle fin. Par groupes entiers,
    /// à la taille moyenne du compte, avec leur part des jeunes et des
    /// naissances ; vers un compte dormant seulement (une maille vivante ou la
    /// mer ne reçoit rien : le groupe reste). Les départs se tirent sur l'état
    /// du début du jour (tirage par maille, espèce et jour), puis s'appliquent :
    /// l'ordre des mailles ne change rien.
    pub fn spread_day(&mut self, seed: WorldSeed, day: u64) {
        let side_km = (RANGE_ZONE_TILES / cairn_core::km_to_tiles(1.0)) as f32;
        let p = COUNT_SPREAD_KM2_DAY / (side_km * side_km);
        const NEIGHBOURS: [(i64, i64); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        // (maille, rang du compte, voisine, groupes partis)
        let mut moves: Vec<((i64, i64), usize, (i64, i64), f32)> = Vec::new();
        for (&z, d) in &self.dormant {
            for (i, (h, &g)) in d.herds.iter().zip(&d.groups).enumerate() {
                let whole = g.floor() as u32;
                if h.population < HERD_MIN || whole == 0 {
                    continue;
                }
                let mut rng = zone_rng(seed, z, day, 0x5_9E_AD_00 ^ h.species as u64);
                let mut out = [0u32; 4];
                for _ in 0..whole {
                    let u = rng.next_f32();
                    if u < 4.0 * p {
                        out[((u / p) as usize).min(3)] += 1;
                    }
                }
                for (k, &(dx, dy)) in NEIGHBOURS.iter().enumerate() {
                    let to = cairn_core::geo::offset_tile(z, (dx, dy));
                    if out[k] > 0 && self.dormant.contains_key(&to) {
                        moves.push((z, i, to, out[k] as f32));
                    }
                }
            }
        }
        // Les groupes partis, pris sur l'état du début du jour.
        let mut arriving: Vec<((i64, i64), Herd, f32)> = Vec::new();
        let mut leaving: BTreeMap<((i64, i64), usize), f32> = BTreeMap::new();
        for &(z, i, to, k) in &moves {
            let d = &self.dormant[&z];
            let f = k / d.groups[i];
            let mut h = d.herds[i];
            h.scale_classes(f);
            h.population *= f;
            arriving.push((to, h, k));
            *leaving.entry((z, i)).or_default() += f;
        }
        for ((z, i), f) in leaving {
            let d = self.dormant.get_mut(&z).expect("maille");
            let keep = (1.0 - f).max(0.0);
            self.flows.spread += f64::from(d.herds[i].population * f.min(1.0));
            d.herds[i].scale_classes(keep);
            d.herds[i].population *= keep;
            d.groups[i] *= keep;
        }
        for (to, h, k) in arriving {
            let d = self.dormant.get_mut(&to).expect("voisine");
            match d.herds.iter().position(|a| a.species == h.species) {
                Some(j) => {
                    merge_into(&mut d.herds[j], &h);
                    d.groups[j] += k;
                }
                None => {
                    d.herds.push(h);
                    d.groups.push(k);
                }
            }
        }
    }

    /// Fait vivre chaque maille dormante jusqu'au soir du jour `through`, hors
    /// de tout domaine (banc de la voie B : la boîte en comptes, sans humains).
    pub fn replay_all(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        range: &mut Rangeland,
        seed: WorldSeed,
        through: u64,
    ) {
        if self.months.is_some() {
            for (z, d) in self.dormant.iter_mut() {
                Self::replay(&mut self.flows, &mut self.months, &mut self.habitats, worldgen, climate, range, seed, *z, d, through);
            }
            return;
        }
        self.replay_many(worldgen, climate, range, seed, through, |_| true, |z| (0, z.0, z.1));
    }

    /// Le rejeu jusqu'au soir de `through` des mailles dormantes que retient
    /// `keep`, sur `threads` fils (J2-d2) ; le bilan se somme dans l'ordre de
    /// `order`, le même au bit près quel que soit le nombre de fils.
    #[allow(clippy::too_many_arguments)]
    fn replay_many(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        range: &mut Rangeland,
        seed: WorldSeed,
        through: u64,
        keep: impl Fn((i64, i64)) -> bool,
        order: impl Fn((i64, i64)) -> (i64, i64, i64),
    ) {
        range.fill_pastures(worldgen, climate, self.dormant.keys().copied().filter(|&z| keep(z)));
        let mut pastures = range.pastures();
        let mut todo: Vec<Replay> = Vec::with_capacity(self.dormant.len());
        for (&zone, d) in self.dormant.iter_mut().filter(|(z, _)| keep(**z)) {
            let p = pastures.find(|(k, _)| **k == zone).expect("pâturage calculé").1;
            if through > d.day && !skip_barren(d, p, through) {
                todo.push(Replay {
                    zone,
                    d,
                    p,
                    grown: 0.0,
                    #[cfg(feature = "profile")]
                    cost: (0, false),
                });
            }
        }
        let threads = self.threads.clamp(1, todo.len().div_ceil(REPLAY_BATCH).max(1));
        let batches = std::sync::Mutex::new(todo.chunks_mut(REPLAY_BATCH));
        let work = || {
            loop {
                let batch = batches.lock().expect("un fil du rejeu a paniqué").next();
                let Some(batch) = batch else { break };
                batch.iter_mut().for_each(|r| r.run(climate, seed, through));
            }
        };
        std::thread::scope(|s| {
            for _ in 1..threads {
                s.spawn(&work);
            }
            work();
        });
        drop(batches);
        todo.sort_by_key(|r| order(r.zone));
        for r in &todo {
            self.flows.grown += r.grown;
            #[cfg(feature = "profile")]
            {
                let c = &mut self.replay_cost[usize::from(!r.cost.1)];
                c.0 += u128::from(r.cost.0);
                c.1 += 1;
            }
        }
    }

    /// La maille dormante `zone`, telle qu'à son dernier rejeu (observation).
    pub fn dormant(&self, zone: (i64, i64)) -> Option<&Dormant> {
        self.dormant.get(&zone)
    }

    /// Une maille dormante, modifiable : pour les bancs seulement (un état de
    /// départ décalé, AGR) ; la simulation ne l'appelle pas.
    pub fn dormant_mut(&mut self, zone: (i64, i64)) -> Option<&mut Dormant> {
        self.dormant.get_mut(&zone)
    }

    /// Toutes les mailles dormantes, dans l'ordre des mailles (observation :
    /// le témoin T0 hache tout le domaine).
    pub fn dormant_zones(&self) -> impl Iterator<Item = (&(i64, i64), &Dormant)> {
        self.dormant.iter()
    }

    /// Endort une maille vivante dont les troupeaux sauvages et le fourrage
    /// ont vécu jusqu'au soir du jour `through` (la veille du jour où la passe
    /// tourne) : ils deviennent un compte par espèce.
    pub fn sleep(&mut self, zone: (i64, i64), herds: &[Herd], stock: Forage, through: u64) {
        self.live.remove(&zone);
        let mut d = Dormant { day: through, stock, herds: Vec::new(), groups: Vec::new() };
        for h in herds {
            deposit_into(&mut d, h);
        }
        self.dormant.insert(zone, d);
    }

    /// Dépose dans une maille non vivante un troupeau qui s'y trouve (un
    /// égaré hors des mailles vivantes), au premier tick du jour `today` :
    /// la maille est d'abord rejouée jusqu'au soir de la veille, jusqu'où
    /// l'égaré a vécu.
    #[allow(clippy::too_many_arguments)]
    pub fn deposit(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        range: &mut Rangeland,
        seed: WorldSeed,
        zone: (i64, i64),
        herd: &Herd,
        today: u64,
    ) {
        debug_assert!(!self.is_live(zone));
        let mut d = self.dormant_through(worldgen, climate, range, seed, zone, today.saturating_sub(1));
        deposit_into(&mut d, herd);
        self.dormant.insert(zone, d);
    }

    /// Réveille une maille au jour `today` : rejouée jusqu'au soir de la
    /// veille, elle rend ses comptes (par espèce) et son fourrage, que
    /// l'appelant rend à `Rangeland` et fait naître en troupeaux.
    pub fn wake(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        range: &mut Rangeland,
        seed: WorldSeed,
        zone: (i64, i64),
        today: u64,
    ) -> Dormant {
        debug_assert!(!self.is_live(zone));
        let d = self.dormant_through(worldgen, climate, range, seed, zone, today.saturating_sub(1));
        self.live.insert(zone);
        d
    }
}

fn deposit_into(d: &mut Dormant, h: &Herd) {
    // Un troupeau est un groupe (voie B, §51.2).
    match d.herds.iter().position(|a| a.species == h.species) {
        Some(i) => {
            merge_into(&mut d.herds[i], h);
            d.groups[i] += 1.0;
        }
        None => {
            d.groups.push(1.0);
            let mut a = *h;
            a.home = None;
            a.anchor = None;
            a.flee_ticks = 0;
            a.state = crate::fauna::HerdState::Grazing;
            d.herds.push(a);
        }
    }
}

/// Les mailles dont le centre est à moins de `radius` d'un des `humans`.
pub fn zones_near(humans: &[(f64, f64)], radius: f64) -> BTreeSet<(i64, i64)> {
    let reach = (radius / RANGE_ZONE_TILES).ceil() as i64 + 1;
    let around: BTreeSet<(i64, i64)> = humans.iter().map(|&p| crate::fauna::range_zone(p)).collect();
    let mut out = BTreeSet::new();
    for z in around {
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let c = cairn_core::geo::offset_tile(z, (dx, dy));
                if out.contains(&c) {
                    continue;
                }
                if crate::fauna::nearest_human_d2(zone_center(c), humans) <= radius * radius {
                    out.insert(c);
                }
            }
        }
    }
    out
}

// Le réveil se fait en deçà du sommeil au rayon par défaut : pas de va-et-vient.
const _: () = assert!(FAUNA_PERIMETER_TILES + RANGE_ZONE_TILES < FAUNA_ABANDON_TILES);

#[cfg(test)]
mod domaine_du_globe {
    use super::*;
    use cairn_core::globe::Globe;

    /// Le plan garde la forme d'avant J2-d (T0 hache ce `Debug`).
    #[test]
    fn le_domaine_plan_s_ecrit_comme_avant() {
        assert_eq!(format!("{:?}", Domain::around((10, 20), 4)), "Domain { min: (8, 18), side: 4 }");
    }

    /// Toute maille d'une face est dans le domaine du globe, aucune de la
    /// bande vide ; chaque maille d'une face a son centre sur le globe.
    #[test]
    fn le_domaine_du_globe_couvre_les_faces_et_rien_d_autre() {
        let g = Globe::CAIRN;
        let d = Domain::globe(&g);
        assert_eq!((d.side, d.faces, d.stride), (240, 6, 480));
        assert_eq!(d.len(), 6 * 240 * 240);
        let zones: Vec<(i64, i64)> = d.zones().collect();
        assert_eq!(zones.len() as i64, d.len());
        assert_eq!(zones.iter().collect::<BTreeSet<_>>().len(), zones.len(), "une maille comptée deux fois");
        for &z in zones.iter().step_by(97) {
            assert!(d.contains(z));
            assert!(g.is_on_globe(zone_center(z)), "maille {z:?} hors du globe");
        }
        // La bande vide, les bords au-dehors : hors du domaine, et hors du globe.
        for z in [(240, 0), (479, 239), (5 * 480 + 240, 10), (-1, 0), (0, -1), (0, 240), (6 * 480, 0)] {
            assert!(!d.contains(z), "maille {z:?} comptée");
            assert!(!g.is_on_globe(zone_center(z)), "maille {z:?} : le test se trompe de bande");
        }
        assert_eq!(d.square_min((3 * 480 + 17, 5)), (3 * 480, 0));
    }
}

#[cfg(test)]
mod mailles_steriles {
    use super::*;

    /// Une maille où rien ne pousse, sautée trente jours puis rejointe par un
    /// troupeau (la diffusion en envoie en mer), vit comme si chacun de ses
    /// jours avait été rejoué (J2-d2) : fourrage, date, troupeau, au bit près.
    /// La référence fait pousser le fourrage jour par jour, sans le raccourci.
    #[test]
    fn une_maille_sterile_vit_comme_rejouee() {
        let mut sim = crate::Sim::new(WorldSeed(42), 64);
        let (wg, climate, seed) = (sim.world.worldgen(), &sim.climate, WorldSeed(42));
        let range = &mut sim.rangeland;
        let zone = (0..4000i64).map(|k| (k * 7 % 400 - 200, k * 11 % 400 - 200)).find(|&z| range.pasture(wg, climate, z).barren()).expect("aucune maille stérile");
        let mut field = FaunaField::default();
        for day in 1..=30 {
            field.replay_through(wg, climate, range, seed, zone, day);
        }
        let skipped = field.dormant(zone).expect("maille").clone();
        let mut stock = range.initial_stock(wg, climate, zone, 0);
        for day in 1..=30 {
            stock = range.grow_day(wg, climate, zone, stock, day);
        }
        assert_eq!(format!("{skipped:?}"), format!("{:?}", Dormant { day: 30, stock, herds: vec![], groups: vec![] }));

        // Le troupeau arrive : il ne vit que depuis son arrivée.
        let herd = Herd::new(20.0, Species::Deer);
        field.deposit(wg, climate, range, seed, zone, &herd, 31);
        let mut reference = FaunaField::default();
        reference.sleep(zone, &[herd], stock, 30);
        for day in 31..=40 {
            field.replay_through(wg, climate, range, seed, zone, day);
            reference.replay_through(wg, climate, range, seed, zone, day);
            assert_eq!(format!("{:?}", field.dormant(zone)), format!("{:?}", reference.dormant(zone)), "jour {day}");
        }
        assert!(field.dormant_heads() < 20.0, "le troupeau n'a pas vécu : le test ne dit rien");
    }
}

#[cfg(test)]
mod rejeu_parallele {
    use super::*;

    /// Le rejeu quotidien rend le même monde au bit près sur un, deux ou quatre
    /// fils, et le même que maille par maille (`replay_through`, le chemin
    /// du réveil) : mailles et bilan. L'ordre de la somme du bilan ne se voit
    /// pas ici (sommé à l'envers, il tombe juste) : l'empreinte du globe
    /// (`globe_voie_b`) le garde.
    #[test]
    fn le_monde_ne_depend_pas_du_nombre_de_fils() {
        let sim = crate::Sim::new(WorldSeed(42), 64);
        let (wg, climate, seed) = (sim.world.worldgen(), &sim.climate, WorldSeed(42));
        let home = crate::scenario::reference_seed_point();
        // Assez de mailles pour quatre fils (256 par lot) ; le terrain se lit une fois.
        let domain = Domain::around(crate::fauna::range_zone((home.0 as f64, home.1 as f64)), 28);
        let mut range = Rangeland::default();
        let mut live = |threads: Option<usize>| {
            let mut field = FaunaField::default();
            field.set_domain(wg, climate, &mut range, seed, domain);
            // Une maille sur trois porte des restes de troupeaux, sous
            // l'effectif minimal : leur survie se tire au sort.
            for d in field.dormant.values_mut().step_by(3) {
                for h in &mut d.herds {
                    h.scale_classes(0.6 * HERD_MIN / h.population);
                    h.population = 0.6 * HERD_MIN;
                }
            }
            field.threads = threads.unwrap_or(0);
            for day in 1..=10 {
                match threads {
                    Some(_) => field.replay_all(wg, climate, &mut range, seed, day),
                    // Dans l'ordre des mailles, comme `replay_all`.
                    None => {
                        let zones: Vec<_> = field.dormant.keys().copied().collect();
                        zones.into_iter().for_each(|z| field.replay_through(wg, climate, &mut range, seed, z, day));
                    }
                }
            }
            (format!("{:?}", field.dormant), field.flows.grown.to_bits())
        };
        let one_by_one = live(None);
        for threads in [1, 2, 4] {
            let got = live(Some(threads));
            assert!(got.0 == one_by_one.0, "{threads} fils : une maille diffère");
            assert_eq!(got.1, one_by_one.1, "{threads} fils : le bilan diffère");
        }

        // Le monde avec humains (`replay_domain`) : le même chemin, le bilan
        // sommé dans l'ordre de `Domain::zones`, comme maille par maille avant J2-d2.
        let mut domain_live = |threads: Option<usize>| {
            let mut field = FaunaField::default();
            field.set_domain(wg, climate, &mut range, seed, domain);
            for d in field.dormant.values_mut().step_by(3) {
                for h in &mut d.herds {
                    h.scale_classes(0.6 * HERD_MIN / h.population);
                    h.population = 0.6 * HERD_MIN;
                }
            }
            field.threads = threads.unwrap_or(0);
            for day in 1..=10 {
                match threads {
                    Some(_) => field.replay_domain(wg, climate, &mut range, seed, day),
                    None => domain.zones().for_each(|z| field.replay_through(wg, climate, &mut range, seed, z, day)),
                }
            }
            (format!("{:?}", field.dormant), field.flows.grown.to_bits())
        };
        let by_zones = domain_live(None);
        for threads in [1, 3] {
            let got = domain_live(Some(threads));
            assert!(got.0 == by_zones.0, "domaine, {threads} fils : une maille diffère");
            assert_eq!(got.1, by_zones.1, "domaine, {threads} fils : le bilan diffère");
        }
    }
}

#[cfg(test)]
mod place_sur_la_terre {
    use super::*;

    /// Une maille presque toute d'eau (une bande de terre de 8 tuiles sur un bord) :
    /// la place tirée est toujours sur la terre, jamais dans l'eau.
    #[test]
    fn une_maille_presque_noyee_place_le_gibier_sur_la_terre() {
        let zone = (3, -2);
        let x0 = (zone.0 as f64 * RANGE_ZONE_TILES) as i64;
        let walkable = |x: i64, _y: i64| x < x0 + 8;
        let mut wet = 0;
        for k in 0..200u64 {
            let mut rng = Pcg32::new(WorldSeed(42).derive(salt::FIELD), k);
            if let Some(p) = land_spot(zone, &mut rng, walkable) {
                if !walkable(p.0.floor() as i64, p.1.floor() as i64) {
                    wet += 1;
                }
            }
        }
        assert_eq!(wet, 0, "{wet} places sur 200 dans l'eau");
        // Une maille sans terre : aucune place.
        let mut rng = Pcg32::new(WorldSeed(42).derive(salt::FIELD), 0);
        assert_eq!(land_spot(zone, &mut rng, |_, _| false), None);
    }
}


#[cfg(test)]
mod domaine_fini {
    use super::*;

    /// AGR-1b : une maille du domaine que personne ne visite vit chaque jour,
    /// et son état est **au bit près** celui d'une maille rejouée d'un coup à
    /// la visite (le chemin paresseux) : aucun tirage ne dépend du moment du
    /// rejeu.
    #[test]
    fn le_domaine_vit_chaque_jour_au_bit_pres_du_rejeu_paresseux() {
        let sim = crate::Sim::new(WorldSeed(42), 64);
        let (wg, climate, seed) = (sim.world.worldgen(), &sim.climate, WorldSeed(42));
        let home = crate::scenario::reference_seed_point();
        let center = crate::fauna::range_zone((home.0 as f64, home.1 as f64));
        let domain = Domain::around(center, 3);
        let days = 40;

        let mut daily = FaunaField::default();
        let mut range_d = Rangeland::default();
        daily.set_domain(wg, climate, &mut range_d, seed, domain);
        for day in 1..=days {
            daily.replay_domain(wg, climate, &mut range_d, seed, day);
        }

        let mut lazy = FaunaField::default();
        let mut range_l = Rangeland::default();
        let mut game = 0;
        for z in domain.zones() {
            lazy.replay_through(wg, climate, &mut range_l, seed, z, days);
            let (a, b) = (daily.dormant(z).expect("maille du domaine"), lazy.dormant(z).unwrap());
            assert_eq!(a.day, days, "maille {z:?} pas à jour");
            assert_eq!(a.stock.map(f32::to_bits), b.stock.map(f32::to_bits), "fourrage de {z:?}");
            assert_eq!(format!("{:?}", a.herds), format!("{:?}", b.herds), "têtes de {z:?}");
            game += a.herds.len();
        }
        assert!(game > 0, "aucun gibier dans le domaine d'essai : le test ne verrait rien");
    }

    /// Voie B (CADRAGE §51.2) : les groupes d'un compte naissent de la
    /// scission et de la fusion ; leur taille croît avec la densité, comme
    /// dans le modèle fin (cerfs à découvert : 1,5 tête à 0,25 /km², 4,0 à
    /// 4 /km², 7,1 à 16 /km², `LOU.md`). Partis de groupes de 5, quelle que
    /// soit la densité.
    #[test]
    fn la_taille_des_groupes_d_un_compte_suit_la_densite() {
        let size = |per_km2: f32| {
            let heads = per_km2 * ZONE_KM2;
            let mut g = (heads / HERD_START).max(1.0);
            for _ in 0..30 * TICKS_PER_DAY {
                g = groups_hour(heads, g, ZONE_KM2);
            }
            heads / g
        };
        let (low, mid, high) = (size(0.5), size(4.0), size(16.0));
        assert!(low <= 2.0, "0,5 /km² : {low:.2} têtes par groupe");
        assert!((2.0..=5.0).contains(&mid), "4 /km² : {mid:.2}");
        // Le fin tient 3,58-3,80 têtes par groupe à 16 /km² (montage, `5c1b257`) ;
        // la borne d'avant (3,5) n'était qu'une plausibilité.
        assert!((3.0..=4.4).contains(&high) && high > mid, "16 /km² : {high:.2}");
        assert_eq!(groups_hour(0.5, 1.0, ZONE_KM2), 0.0);
        assert_eq!(groups_hour(3.0, 10.0, ZONE_KM2).max(1.0), groups_hour(3.0, 10.0, ZONE_KM2));
    }

    /// Voie B (LOU, B0 refait) : le compte scinde à la taille moyenne, le fin à
    /// la taille de chaque troupeau ; la scission croît comme n², donc le
    /// compte doit porter k = E[n²] ÷ E[n]² du fin. À 4 aurochs/km² sur une
    /// maille, le fin tient des groupes de 2,25 têtes (montage) ; sans k, le
    /// compte en tenait ≈ 2,9.
    #[test]
    fn la_scission_du_compte_suit_la_dispersion_des_tailles() {
        let heads = 4.0 * ZONE_KM2;
        let mut g = (heads / HERD_START).max(1.0);
        for _ in 0..60 * TICKS_PER_DAY {
            g = groups_hour(heads, g, ZONE_KM2);
        }
        let size = heads / g;
        assert!(size < 2.6, "4 /km² : {size:.2} têtes par groupe (fin 2,25)");
    }

    /// Voie B (CADRAGE §52) : une maille vidée se repeuple par ses voisines, et
    /// le passage ne crée ni ne perd de têtes. Avant, un compte vide le restait.
    #[test]
    fn une_maille_videe_se_repeuple_par_ses_voisines() {
        let mut field = FaunaField::default();
        let full = |n: f32| Dormant { day: 0, stock: [0.0; 2], herds: vec![Herd::new(n, Species::Deer)], groups: vec![n / 4.0] };
        let c = (10, 10);
        field.dormant.insert(c, Dormant { day: 0, stock: [0.0; 2], herds: Vec::new(), groups: Vec::new() });
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            field.dormant.insert((c.0 + dx, c.1 + dy), full(40.0));
        }
        let total = |f: &FaunaField| f.dormant.values().flat_map(|d| d.herds.iter()).map(|h| f64::from(h.population)).sum::<f64>();
        let before = total(&field);
        for day in 1..=60 {
            field.spread_day(WorldSeed(42), day);
        }
        let center: f32 = field.dormant[&c].herds.iter().map(|h| h.population).sum();
        assert!(center >= 4.0, "maille vidée : {center} têtes après 60 jours");
        assert!((total(&field) - before).abs() < 1e-3, "têtes : {before} → {}", total(&field));
        assert!(field.dormant.values().all(|d| d.herds.len() == d.groups.len()));
    }

    /// Contre-lecture d'AGR-1, point 1 : un troupeau qui s'éteint en cours de
    /// rejeu doit quitter la maille **à l'instant**, comme un troupeau vivant
    /// (`update_herds` le despawn au tick de sa mort). Sinon il mange encore
    /// par ses jeunes et décale le rang (donc le tirage) des suivants jusqu'à
    /// la fin du lot, et le rejeu d'un coup diffère du rejeu jour par jour.
    #[test]
    fn une_extinction_en_cours_de_rejeu_ne_depend_pas_du_lot() {
        let sim = crate::Sim::new(WorldSeed(42), 64);
        let (wg, climate, seed) = (sim.world.worldgen(), &sim.climate, WorldSeed(42));
        let home = crate::scenario::reference_seed_point();
        let zone = crate::fauna::range_zone((home.0 as f64, home.1 as f64));
        let start = |range: &mut Rangeland| {
            // Une fraction de bête : elle meurt au premier tick avec 95 % de chance.
            let mut deer = Herd::new(0.05, Species::Deer);
            deer.young = 0.03;
            Dormant {
                day: 0,
                stock: range.initial_stock(wg, climate, zone, 0),
                herds: vec![deer, Herd::new(30.0, Species::Aurochs), Herd::new(0.9, Species::Gazelle)],
                groups: vec![1.0, 6.0, 1.0],
            }
        };
        let days = 60;
        let (mut range_l, mut range_d) = (Rangeland::default(), Rangeland::default());
        let (mut flows, mut hab_l, mut hab_d) = (FieldFlows::default(), BTreeMap::new(), BTreeMap::new());
        let mut lazy = start(&mut range_l);
        FaunaField::replay(&mut flows, &mut None, &mut hab_l, wg, climate, &mut range_l, seed, zone, &mut lazy, days);
        let mut daily = start(&mut range_d);
        for day in 1..=days {
            FaunaField::replay(&mut flows, &mut None, &mut hab_d, wg, climate, &mut range_d, seed, zone, &mut daily, day);
        }
        assert!(lazy.herds.iter().all(|h| h.species != Species::Deer), "le cerf seul n'est pas mort : le test ne verrait rien");
        assert_eq!(lazy.stock.map(f32::to_bits), daily.stock.map(f32::to_bits), "fourrage : {:?} d'un coup, {:?} jour par jour", lazy.stock, daily.stock);
        assert_eq!(format!("{:?}", lazy.herds), format!("{:?}", daily.herds));
    }
}
