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

use cairn_core::{Pcg32, TICKS_PER_DAY, WorldSeed, splitmix64};

use crate::climate::Climate;
use crate::fauna::{
    Demand, FAUNA_ABANDON_TILES, FAUNA_PERIMETER_TILES, Fodder, HERD_MIN, HERD_START, Herd, RANGE_ZONE_TILES, Rangeland,
    SITE_HEADS, Shares, Species, Spring, ZONE_SAMPLES, accessible_forage_g_m2_yr, graze_forage, herd_life_tick,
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

const DT_DAYS: f32 = 1.0 / TICKS_PER_DAY as f32;

/// Côté du domaine d'une scène, en mailles de 2 km : 200 km (décision de
/// l'utilisateur, CADRAGE §31).
pub const DOMAIN_SIDE_ZONES: i64 = 100;

/// **Le domaine fini** (AGR-1, CADRAGE §30-31) : un carré de mailles fixé
/// sans les humains (centré sur le foyer de la scène, choisi par la seed).
/// Toutes ses mailles naissent au jour 0 et vivent chaque jour, qu'un humain
/// passe ou non : l'ensemble des mailles ne dépend plus du chemin des humains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Domain {
    /// La maille du coin bas-gauche.
    pub min: (i64, i64),
    /// Côté, en mailles.
    pub side: i64,
}

impl Domain {
    /// Le carré de `side` mailles autour de la maille `center` (la maille du
    /// centre est la `side / 2`-ième de chaque côté).
    pub fn around(center: (i64, i64), side: i64) -> Self {
        Domain { min: (center.0 - side / 2, center.1 - side / 2), side }
    }

    pub fn contains(&self, zone: (i64, i64)) -> bool {
        (self.min.0..self.min.0 + self.side).contains(&zone.0) && (self.min.1..self.min.1 + self.side).contains(&zone.1)
    }

    /// Ses mailles, ligne par ligne.
    pub fn zones(self) -> impl Iterator<Item = (i64, i64)> {
        let (min, side) = (self.min, self.side);
        (0..side * side).map(move |k| (min.0 + k % side, min.1 + k / side))
    }
}

/// Une maille dormante : son fourrage sur pied et ses têtes, par espèce, au
/// soir du jour `day`.
#[derive(Debug, Clone)]
pub struct Dormant {
    pub day: u64,
    pub stock: Fodder,
    pub herds: Vec<Herd>,
}

/// Ce que le champ a fait aux têtes (observation, bilan de CHA-5) : têtes
/// nées au jour 0 dans les mailles créées, et croît net des rejeux.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FieldFlows {
    pub created: f64,
    pub grown: f64,
    /// NIC, observation : ce que mangent, dans les mailles où les deux vivent,
    /// ceux qui ne prennent que le jeune (`[0]`) et ceux qui prennent les deux
    /// (`[1]` le jeune, `[2]` l'ancien), en kg.
    pub diet_kg: [f64; 3],
    /// NIC, observation : ticks de broutage des mangeurs du seul jeune, et
    /// ceux où ils trouvent moins de la moitié de leur ration.
    pub small_ticks: [u64; 2],
    /// NIC, observation : ticks où les deux vivent ensemble, et ceux où la
    /// demande des grands dépasse à elle seule le sur-pied (b > T).
    pub shared_ticks: [u64; 2],
    /// NIC, observation : ration demandée et trouvée par les mangeurs du
    /// seul jeune, par mois de l'année (jour / 30), en kg.
    pub small_month_kg: [[f64; 2]; 12],
}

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
}

/// NIC, observation : ce qu'un tick de broutage dit des régimes (voir
/// [`FieldFlows`]). Sans effet sur la trajectoire.
fn observe_diet(flows: &mut FieldFlows, before: Fodder, demand: Demand, shares: Shares, day: u64) {
    let (want_y, want_b) = (f64::from(demand.young_only * DT_DAYS), f64::from(demand.both * DT_DAYS));
    if want_y > 0.0 {
        flows.small_ticks[0] += 1;
        flows.small_ticks[1] += u64::from(shares.young_only < 0.5);
        let m = (day % cairn_core::DAYS_PER_YEAR / 30) as usize;
        flows.small_month_kg[m][0] += want_y;
        flows.small_month_kg[m][1] += want_y * f64::from(shares.young_only);
    }
    if want_y > 0.0 && want_b > 0.0 {
        flows.diet_kg[0] += want_y * f64::from(shares.young_only);
        flows.diet_kg[1] += f64::from(shares.both_young_kg);
        flows.diet_kg[2] += want_b * f64::from(shares.both) - f64::from(shares.both_young_kg);
        flows.shared_ticks[0] += 1;
        flows.shared_ticks[1] += u64::from(want_b > f64::from(before.total()));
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

/// Ce que mange une espèce dans la maille : la moyenne de son facteur
/// d'habitat sur les échantillons qui portent du fourrage.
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
        Dormant { day: 0, stock: range.initial_stock(worldgen, climate, zone, 0), herds }
    }

    /// Fait vivre une maille dormante jusqu'au soir du jour `through`, tick
    /// par tick, comme `fauna::update_herds` fait vivre un troupeau : la
    /// maille offre sa part de fourrage à la demande de toutes ses têtes, la
    /// saison ouvre les naissances, une bête vit ou meurt entière (GRP-1c).
    #[allow(clippy::too_many_arguments)]
    fn replay(
        flows: &mut FieldFlows,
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
        let before: f64 = d.herds.iter().map(|h| f64::from(h.population)).sum();
        let mut hab: Vec<f32> = d.herds.iter().map(|h| habitat_cached(habitats, worldgen, range, zone, h.species)).collect();
        for day in d.day + 1..=through {
            d.stock = range.grow_day(worldgen, climate, zone, d.stock, day);
            if d.herds.is_empty() {
                continue;
            }
            let spring = range.spring(worldgen, climate, zone, day);
            let pd = crate::fauna::photo_day(climate, ((zone.1 as f64 + 0.5) * crate::fauna::RANGE_ZONE_TILES) as i64, day);
            for t in 0..TICKS_PER_DAY {
                let mut demand = Demand::default();
                for (h, f) in d.herds.iter().zip(&hab) {
                    demand.add(h.species, h.forage_heads() * h.species.daily_ration_kg() * f);
                }
                let before = d.stock;
                let shares = if demand.young_only > 0.0 || demand.both > 0.0 {
                    graze_forage(&mut d.stock, demand, DT_DAYS)
                } else {
                    Shares::default()
                };
                observe_diet(flows, before, demand, shares, day);
                let sp = match spring {
                    Spring::Continuous => Spring::Continuous,
                    Spring::GreenUp if t == 0 => Spring::GreenUp,
                    _ => Spring::None,
                };
                for (i, (h, f)) in d.herds.iter_mut().zip(&hab).enumerate() {
                    if h.population <= 0.0 {
                        continue;
                    }
                    let _ = herd_life_tick(h, (shares.of(h.species) * f).min(1.0), sp, pd);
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
                // Un troupeau éteint quitte la maille à l'instant, comme un
                // troupeau vivant (`update_herds` le retire au tick de sa
                // mort) : il ne mange plus par ses jeunes, et le rang des
                // suivants (leur tirage) ne dépend pas de la longueur du rejeu
                // (contre-lecture d'AGR-1, point 1).
                if d.herds.iter().any(|h| h.population <= 0.0) {
                    let alive: Vec<bool> = d.herds.iter().map(|h| h.population > 0.0).collect();
                    let mut k = 0;
                    hab.retain(|_| {
                        k += 1;
                        alive[k - 1]
                    });
                    d.herds.retain(|h| h.population > 0.0);
                }
            }
        }
        d.herds.retain(|h| h.population > 0.0);
        d.day = through;
        let after: f64 = d.herds.iter().map(|h| f64::from(h.population)).sum();
        flows.grown += after - before;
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
        Self::replay(&mut self.flows, &mut self.habitats, worldgen, climate, range, seed, zone, &mut d, through);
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
        for z in domain.zones() {
            if let Some(d) = self.dormant.get_mut(&z) {
                Self::replay(&mut self.flows, &mut self.habitats, worldgen, climate, range, seed, z, d, through);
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
    pub fn sleep(&mut self, zone: (i64, i64), herds: &[Herd], stock: Fodder, through: u64) {
        self.live.remove(&zone);
        let mut d = Dormant { day: through, stock, herds: Vec::new() };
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
    match d.herds.iter_mut().find(|a| a.species == h.species) {
        Some(a) => merge_into(a, h),
        None => {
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
                let c = (z.0 + dx, z.1 + dy);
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
            assert_eq!(a.stock.to_bits(), b.stock.to_bits(), "fourrage de {z:?}");
            assert_eq!(format!("{:?}", a.herds), format!("{:?}", b.herds), "têtes de {z:?}");
            game += a.herds.len();
        }
        assert!(game > 0, "aucun gibier dans le domaine d'essai : le test ne verrait rien");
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
            }
        };
        let days = 60;
        let (mut range_l, mut range_d) = (Rangeland::default(), Rangeland::default());
        let (mut flows, mut hab_l, mut hab_d) = (FieldFlows::default(), BTreeMap::new(), BTreeMap::new());
        let mut lazy = start(&mut range_l);
        FaunaField::replay(&mut flows, &mut hab_l, wg, climate, &mut range_l, seed, zone, &mut lazy, days);
        let mut daily = start(&mut range_d);
        for day in 1..=days {
            FaunaField::replay(&mut flows, &mut hab_d, wg, climate, &mut range_d, seed, zone, &mut daily, day);
        }
        assert!(lazy.herds.iter().all(|h| h.species != Species::Deer), "le cerf seul n'est pas mort : le test ne verrait rien");
        assert_eq!(lazy.stock.to_bits(), daily.stock.to_bits(), "fourrage : {:?} d'un coup, {:?} jour par jour", lazy.stock, daily.stock);
        assert_eq!(format!("{:?}", lazy.herds), format!("{:?}", daily.herds));
    }
}
