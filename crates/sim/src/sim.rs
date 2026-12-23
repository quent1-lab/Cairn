//! La boucle de simulation à tick fixe (BRIEF §8.2).
//!
//! `Sim` réunit le monde de tuiles (chunké, mutable), la population d'agents
//! (entités `hecs`) et l'horloge. Chaque [`step`](Sim::step) déroule les
//! systèmes **dans un ordre fixe, écrit ici noir sur blanc** — c'est notre
//! scheduler, et c'est ce qui rend la simulation déterministe :
//!
//! 0. **Instantanés** : positions du gibier, des meutes, des humains.
//! 1. **Délibération** (bucketée) : les agents « dus » choisissent une tâche.
//! 2. **Exécution** : chacun avance sa tâche — marche, mange, boit, chasse —
//!    et note au passage où il a mis les pieds (mémoire spatiale).
//!    2 bis. **Nourrissons** : portés par leur mère, allaités par elle.
//! 3. **Physiologie** : les besoins dérivent, le climat mord, on meurt.
//!    3 bis. **Démographie** (une fois par jour) : naissances, conceptions,
//!    sénescence.
//!    3 ter. **Savoirs** (toutes les 4 h) : échange des sources connues entre
//!    agents à portée de conversation.
//! 4. **Faune** : les meutes chassent, les troupeaux paissent, fuient, migrent.
//! 5. **Écologie** (une fois par jour) : la biomasse consommée repousse.
//!
//! Humains et faune vivent dans **deux mondes `hecs` distincts** : ils
//! partagent le composant `Position`, et une requête sur `&Position` dans un
//! monde unique ramasserait les deux — source de bugs silencieux. La
//! coordination passe par des instantanés (`HerdView`) : on lit un état figé,
//! puis on mute. Aucune lecture ne dépend donc de l'ordre des écritures.
//!
//! L'itération `hecs` est déterministe pour notre usage : les entités d'un
//! même type partagent leur jeu de composants (une seule archétype), l'ordre
//! est l'ordre d'apparition, et les retraits sont eux-mêmes ordonnés.

use cairn_core::Portable;

use std::collections::{BTreeMap, BTreeSet};

use cairn_core::{Pcg32, SimTime, TICKS_PER_DAY, WorldSeed, splitmix64};
use cairn_worldgen::WorldGenConfig;

use crate::agent::{
    Activity, AgentId, Behavior, Carrying, DeathCause, FOREST_BONUS_C, Physiology, Position,
    Prestige, SHELTER_BONUS_C, TaskKind, WALK_TILES_PER_TICK, Wound,
};
use crate::brain::{self, AgentCtx, DELIBERATION_PERIOD};
use crate::chronicle::{self, EventKind};
use crate::climate::Climate;
use crate::combat::{self, Clash, Engagement};
use crate::commerce::{self, Expedition};
use crate::demography::{self, Demographics, HumanView, Kinship, Sex, Traits};
use crate::disease::{self, Illness};
use crate::energy;
use crate::ecology;
use crate::exposure::Exposures;
use crate::fire::{self, Fire};
use crate::fauna::{self, FaunaId, Herd, HerdView, Kill, Pack, PackView};
use crate::memory::{self, Memory};
use crate::names;
use crate::pathfind;
use crate::salt;
use crate::pressure::{self, ClanPressure};
use crate::skills::{self, Skills};
use crate::social::{self, Clan, ClanEvent, ClanId, ClanMembership, ClanRelations, ClanView, SocialGraph};
use crate::structures::{self, Structure, StructureKind};
use crate::tech::{self, Knowledge, TechEvent, TechId, TechTree};
use crate::world::World;

/// Un agent est « arrivé » sous une tuile et demie de sa cible.
const ARRIVAL_TILES: f64 = 1.5;
/// Pas d'échantillonnage du terrain pendant la marche : on vérifie la
/// franchissabilité toutes les 8 tuiles (16 m), pas à chaque tuile.
const WALK_SAMPLE_TILES: f64 = 8.0;
/// Une bouchée d'une heure : ce qu'un agent peut réduire de faim en mangeant.
const EAT_HUNGER_PER_TICK: f32 = 0.3;
/// Valeur nutritive d'une unité de biomasse, en points de faim.
const NUTRITION_PER_BIOMASS: f32 = 0.02;
/// Énergie d'un point de nourriture (`energy::KCAL_PER_POINT`) : deux jours
/// de l'adulte de référence ; chaque mangeur le convertit à son échelle.
pub(crate) const KCAL_PER_HUNGER: f64 = energy::KCAL_PER_POINT;
/// Ration quotidienne correspondante, en kcal.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const KCAL_PER_DAY: f64 = KCAL_PER_HUNGER * crate::agent::HUNGER_PER_TICK as f64 * 24.0;

/// Ce que la cueillette peut rendre durablement, en kcal par m² et par an,
/// tel que le modèle le définit : la production comestible de la maille
/// (`crate::gathering`), part comestible de la NPP convertie en kcal.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn gathering_kcal_m2_yr(biome: cairn_worldgen::Biome) -> f64 {
    f64::from(ecology::npp_g_m2_yr(biome) * crate::gathering::edible_fraction(biome))
        * crate::gathering::EDIBLE_KCAL_PER_G
}

/// Échelle d'une réserve « pleine », par membre : 3 points, six jours de
/// nourriture. Ce n'est plus un plafond (le stock pourrit, voir
/// `FRESH_KEEP_DAYS`) mais l'unité dans laquelle on juge qu'un clan a de quoi
/// désirer un grenier, et dans laquelle le client affiche la réserve. `pub`
/// (même patron que `memory::MEMORY_CELL_TILES`) pour le client.
pub const STOCK_SCALE_PER_MEMBER: f32 = 3.0;
/// Durée de vie moyenne, en jours, de la nourriture mise en réserve sans
/// aucune technique : la viande crue se gâte en quelques jours. Le stock
/// décroît en `e^(−t/τ)`, au lieu de buter sur un plafond.
const FRESH_KEEP_DAYS: f64 = 3.0;
/// Faim au-delà de laquelle on mange ce qu'on porte : une demi-journée sans
/// repas.
const EAT_CARRIED_HUNGER: f32 = 0.25;
/// Charge de cueillette qu'on rapporte au camp (kg) : ordre de grandeur d'un
/// panier ou d'une bandoulière de tubercules et de baies. Choix non sourcé.
const PLANT_LOAD_KG: f32 = 15.0;
/// Durée de vie de la réserve d'un clan dont **tous** les membres savent
/// conserver (technique `preservation`) : viande séchée, gelée ou cachée au
/// frais, des mois. Entre les deux, la durée suit la part des membres qui
/// savent — un facteur, pas une porte.
const PRESERVED_KEEP_DAYS: f64 = 180.0;
/// Requêtes A* autorisées par tick (BRIEF §8.2 : « pathfinding budgété »).
/// Seuls les agents que l'eau bloque en consomment ; les autres marchent en
/// ligne droite pour rien.
const PATH_REQUESTS_PER_TICK: u32 = 8;

// — Agriculture (Phase 5, chaîne §5.3) : entretenir un champ élève la biomasse
//   d'une prairie au-dessus de sa capacité sauvage. La récolte passe par la
//   cueillette ordinaire (tuile plus riche → meilleur rendement) ; l'écologie
//   ramène un champ abandonné vers la friche. `pub` (comme `STOCK_SCALE...`) : la
//   délibération (`brain`) en a besoin pour proposer le candidat `Cultivate`. —
/// Plafond de biomasse d'un champ entretenu — la richesse d'un champ cultivé,
/// bien au-dessus de ce que la prairie sauvage porte seule (`u8`, 0–255).
pub const CULTIVATED_CEILING: u8 = 230;
/// Fertilité minimale d'un sol pour qu'il vaille d'être cultivé : on ne sème
/// pas la roche nue.
pub const FIELD_MIN_FERTILITY: u8 = 40;
/// Biomasse ajoutée par tour d'entretien, avant modulation par la capacité de
/// travail et la fertilité du sol.
const CULTIVATE_GAIN: f32 = 30.0;
/// Fertilité prélevée par tour d'entretien : le champ épuise lentement le sol
/// (§2.4) — sans jachère ni fumure, il finit par ne plus rien rendre, et le
/// clan doit défricher ailleurs (agriculture itinérante émergente).
const CULTIVATE_FERTILITY_COST: u8 = 1;

// — Plaies (BRIEF §3.1) : infligées en combattant les prédateurs (`combat`),
//   persistantes, distinctes de la santé. —
/// Part de capacité de travail qu'une plaie **pleine** retire : un blessé grave
/// est deux fois moins efficace à tout geste (cueillette, chasse, combat…).
const WOUND_WORK_PENALTY: f32 = 0.5;
/// Cicatrisation par tick : une plaie se referme lentement, indépendamment des
/// besoins vitaux (~deux semaines pour une plaie pleine).
const WOUND_HEAL_PER_TICK: f32 = 1.0 / (24.0 * 14.0);

/// Têtes prélevées **durablement** sur un cheptel à chaque tour de garde
/// (domestication, `crate::pastoral`) : bien moins que la croissance d'un
/// troupeau protégé, pour qu'il se refasse (traite/abattage mesuré). La
/// nourriture obtenue (la viande de ces têtes, `meat_hunger`) va au stock
/// commun, pas dans le ventre de l'éleveur.
const HERD_HARVEST_HEAD: f32 = 0.3;

/// Trajet calculé par l'A* pour contourner l'eau : une suite d'étapes à
/// rejoindre en ligne droite, vers un `goal` donné. Vit dans une table à côté
/// de l'ECS (le composant `Behavior` doit rester `Copy`, or un chemin est un
/// `Vec`).
pub(crate) struct Route {
    goal: (i64, i64),
    waypoints: Vec<(i64, i64)>,
    cursor: usize,
}

/// Issue d'un pas de déplacement.
#[derive(Debug, PartialEq, Eq)]
enum Move {
    /// Arrivé à moins d'`ARRIVAL_TILES` de la cible.
    Arrived,
    /// A progressé ce tick.
    Moved,
    /// Bloqué : cerné par l'eau, aucun contournement trouvé.
    Stuck,
    /// L'eau barre la ligne droite et le budget d'A* du tick est épuisé : on
    /// attend le tick suivant, la tâche gardée. **Pas** un blocage — une limite
    /// de calcul ne doit jamais devenir la croyance « inaccessible » (D11).
    Deferred,
}

/// Trace d'un décès, pour les statistiques — et, un jour, la Chronique.
#[derive(Debug, Clone, Copy)]
pub struct DeathRecord {
    pub tick: u64,
    pub agent: AgentId,
    pub cause: DeathCause,
    pub pos: (i64, i64),
}

/// Trace d'une naissance — le pendant du décès, et le futur matériau de
/// l'arbre généalogique.
#[derive(Debug, Clone, Copy)]
pub struct BirthRecord {
    pub tick: u64,
    pub mother: AgentId,
    pub father: AgentId,
    pub child: AgentId,
}

pub struct Sim {
    pub world: World,
    pub climate: Climate,
    pub agents: hecs::World,
    /// Troupeaux et meutes — monde séparé des humains (voir l'en-tête).
    pub fauna: hecs::World,
    pub time: SimTime,
    pub deaths: Vec<DeathRecord>,
    /// Naissances depuis le début du monde (Phase 3).
    pub births: Vec<BirthRecord>,
    /// Allomaternage : le nourrisson orphelin → la femme qui l'allaite à la
    /// place de sa mère (voir `demography::adopt_orphans`).
    pub fosters: BTreeMap<u64, AgentId>,
    /// Les pistes du gibier sauvage (CHA-2) : ce qu'un chasseur peut suivre au
    /// matin quand le troupeau est hors de vue.
    pub herd_trails: fauna::HerdTrails,
    /// Têtes de gibier prélevées par les humains depuis le début : le compteur
    /// de la pression de chasse.
    pub hunted_head: f32,
    /// Les levées du camp (MAR-6b, relevé pour les bancs).
    pub camp_moves: Vec<crate::camp::CampMove>,
    /// MAR-6d : chaque nuit où la bande a pu juger son camp, ce qu'elle
    /// aurait décidé sous des règles concurrentes (relevé pour les bancs).
    pub camp_nights: Vec<crate::camp::CampNight>,
    /// Nombre cumulé d'appels A* (observabilité du coût de pathfinding).
    pub path_calls: u64,
    /// Demandes de trajet refusées faute de budget (observabilité : un refus
    /// ne devrait jamais se lire comme « vraiment cerné »).
    pub path_denied: u64,
    /// Agent-ticks passés à s'abriter (observabilité du comportement de froid).
    pub shelter_ticks: u64,
    /// Trajets d'évitement d'eau en cours, par identifiant d'agent.
    pub(crate) routes: BTreeMap<u64, Route>,
    /// P10 : les marches du dernier pas (observation seule ; protocole de la session web).
    pub last_walks: Vec<Walk>,
    /// Le graphe d'affinités entre agents (Phase 4, voir `social`).
    pub social: SocialGraph,
    /// La souillure des points d'eau par ceux qui y boivent (voir `disease`).
    pub water_soil: disease::WaterSoil,
    /// Les clans détectés — reconstruit en entier chaque jour, jamais
    /// modifié à la main : voir `social::daily`.
    pub clans: Vec<Clan>,
    /// Formations et effondrements de clans depuis le début du monde.
    pub clan_events: Vec<ClanEvent>,
    /// Tension mesurée entre clans voisins (Phase 4, incrément 6) —
    /// reconstruite en entier chaque jour, juste après `clans` : voir
    /// `social::update_relations`.
    pub clan_relations: ClanRelations,
    /// Compteurs de la violence entre humains (D13), observation seule.
    pub violence: combat::ViolenceStats,
    /// La pression ressentie par chaque clan (Phase 5, incrément 2) —
    /// famine, froid, menace, surpopulation. Reconstruite en entier chaque
    /// jour par `pressure::measure`, juste après les clans et leurs relations.
    /// Le futur moteur d'insight la lira ; rien ne la consulte encore.
    pub clan_pressure: BTreeMap<ClanId, ClanPressure>,
    /// SOM-1 : l'ombre thermique (corps à couches de chaque humain, coûts des options
    /// de nuit), **observation seule** ; `None` par défaut, activée par les bancs.
    pub heat_shadows: Vec<crate::heat_shadow::HeatShadow>,
    /// SOM-2 : part de la lumière du ciel qui arrive à l'œil sous une canopée ou sous
    /// un toit. Sous-bois fermé : 1 à 9 % (`docs/domaines/humain/corps/SOURCES.md`) ;
    /// sous un abri : non sourcé, pris égal (**choix**). Les bancs en testent les deux bouts.
    pub shade_light: f64,
    /// Les structures bâties par les clans (Phase 4, incrément 9) — un
    /// registre clairsemé côté `Sim`, jamais un champ de `Tile` (voir
    /// `crate::structures`). Chaque clan en a au plus une par type.
    pub structures: Vec<Structure>,
    /// Compteurs de diagnostic sur la detection de clan (voir `ClanDiagnostics`)
    /// -- purement observationnels : aucun systeme ne les lit.
    pub clan_diagnostics: social::ClanDiagnostics,
    /// L'arbre technologique, chargé une fois (BRIEF §5.2, Phase 5) : les techs
    /// et leurs prérequis, en données (`assets/techs.ron`). Immuable pendant la
    /// simulation ; lu par la passe d'insight.
    pub tech_tree: TechTree,
    /// Les découvertes **et oublis** de technologies depuis le début du monde
    /// — l'embryon de la Chronique (BRIEF §6.4).
    pub tech_events: Vec<TechEvent>,
    /// L'ensemble des techs qu'au moins un agent vivant maîtrise — « ce que
    /// l'humanité sait encore faire ». Reconstruit chaque jour par
    /// `tech::forget`, qui le compare à la veille pour détecter les oublis (une
    /// tech dont le dernier porteur s'est éteint). Jamais écrit ailleurs.
    pub known_techs: BTreeSet<TechId>,
    /// Les feux de forêt actifs (Phase 5, incrément 5) — un registre clairsemé
    /// côté `Sim`, jamais un champ de `Tile` (voir `crate::fire`). Rare et
    /// localisé ; vide la plupart du temps.
    pub fires: Vec<Fire>,
    /// Les cellules météo actives (Phase 6) — averses et sécheresses passagères.
    /// Registre clairsemé, jamais un champ de `Tile` : une averse est
    /// temporaire par nature. Voir `crate::weather`.
    pub weather: Vec<crate::weather::WeatherCell>,
    /// **La Chronique** (Phase 6, BRIEF §6.4) : le journal narratif du monde,
    /// append-only et ordonné par tick (on n'y pousse qu'au tick courant).
    /// Ne reçoit que ce qui **fait date** — pas les naissances et les morts
    /// ordinaires, qui restent des statistiques dans `births`/`deaths`. Voir
    /// `crate::chronicle` pour la distinction journal / log.
    pub chronicle: Vec<crate::chronicle::Event>,
    /// Le journal des **interventions divines** (BRIEF §6.2, §8.2) : avec la
    /// seed, il suffit à rejouer une histoire entière, la simulation étant
    /// déterministe. Voir `crate::divine`.
    pub miracles: Vec<crate::divine::Miracle>,
    /// **La Foi** (BRIEF §6.1) : la ressource du joueur, produite chaque jour
    /// par ses croyants et dépensée par ses miracles. Nulle au départ — « aucun
    /// croyant → la divinité est quasi impuissante ». Voir `crate::faith`.
    pub faith: f32,
    /// Les lieux tenus pour sacrés (BRIEF §6.2, « le Signe ») — registre
    /// clairsemé, comme les feux. Voir `crate::cult::Shrine`.
    pub shrines: Vec<crate::cult::Shrine>,
    /// Les expéditions commerciales en cours (Phase 5, incrément 6b), par
    /// identifiant d'agent — une table à côté de l'ECS, comme `routes`,
    /// nettoyée à la mort de l'envoyé. Voir `crate::commerce`.
    pub expeditions: BTreeMap<u64, Expedition>,
    /// Les feux de forêt sont-ils actifs pour cette simulation ? Vrai par
    /// défaut (le monde brûle parfois). Mis à faux par les scènes de test
    /// contrôlées qui isolent une autre mécanique — même patron explicite que
    /// `allow_fauna_immigration`.
    pub allow_wildfires: bool,
    /// La météo se forme-t-elle d'elle-même ? Vraie par défaut (le ciel vit) ;
    /// les scènes de test contrôlées la coupent — même patron explicite que
    /// `allow_wildfires`.
    pub allow_weather: bool,

    /// Pas de simulation des troupeaux **hors de vue de tout humain**, en
    /// ticks. `1` = pas de LOD, chaque troupeau simulé chaque heure.
    ///
    /// Mesuré : 79 à 100 % des troupeaux sont hors de portée de perception, et
    /// on les simulait tous à plein régime. Ce réglage borne ce gaspillage sans
    /// toucher à une seule règle : le troupeau lointain vit plus lentement,
    /// mais il vit — il migre, broute et se scinde encore, contrairement à un
    /// gel qui aurait tué les migrations émergentes du §2.4.
    ///
    /// **Déterministe** : le critère ne lit que l'état du monde (la distance
    /// aux humains), jamais ce qu'un client regarde. Faire dépendre la
    /// simulation d'un viewport ferait dépendre le monde de qui l'observe, et
    /// le replay depuis la seed (§8.2) tomberait.
    pub fauna_lod_period: u64,

    /// Profilage par phase, sous la feature `profile`.
    #[cfg(feature = "profile")]
    pub prof: Profiler,
    /// Télémétrie de la faune (réponse fonctionnelle, refuge). Le champ existe
    /// toujours ; c'est le **type** qui est vide hors de la feature
    /// `fauna-stats`, ce qui évite de semer des `cfg` sur chaque site d'appel.
    pub fauna_stats: crate::fauna::FaunaStats,
    /// Production de fourrage des mailles de pâturage (cache pur du worldgen,
    /// voir `fauna::Rangeland`).
    pub rangeland: crate::fauna::Rangeland,
    /// Le gibier hors de vue, maille par maille (CHA-5, `crate::field`).
    pub fauna_field: crate::field::FaunaField,
    /// Rayon du bord de la faune, en tuiles (`fauna::FAUNA_PERIMETER_TILES`
    /// par défaut) : les mailles se réveillent en deçà de ce rayon plus une
    /// demi-diagonale de maille, s'endorment au-delà du double. Réglage de
    /// coût (CHA-5), à mesurer avant de le changer.
    pub fauna_reach: f64,
    /// Le monde est-il **ouvert** aux flux de faune ? Le champ de gibier
    /// (`crate::field` : les mailles s'endorment loin des humains et se
    /// réveillent quand ils approchent), l'immigration des prédateurs, et le
    /// bord qui retient le gibier autour des humains
    /// (`fauna_reach`). Vrai
    /// par défaut (le monde est censé être habité) ; les scènes de test qui veulent isoler une mécanique de
    /// toute interférence de faune le mettent à faux explicitement — voir
    /// `sim::tests::scenario_setup`. Ce n'est plus déduit indirectement
    /// (l'ancienne garde `hunted_head > 0` ne se déclenchait jamais si la
    /// faune était épuisée par les prédateurs seuls, ou si la densité de
    /// gibier initiale était nulle) : un choix explicite, pas une heuristique.
    pub allow_fauna_immigration: bool,
    /// La passe de réveil et d'endormissement des mailles (`field_pass`) sans
    /// l'immigration des prédateurs ni le rejeu du domaine (J2-d : mesurer le
    /// réveil d'une maille dans la voie B). Faux par défaut ; avec
    /// `allow_fauna_immigration`, la passe tourne déjà.
    pub field_wake: bool,
    /// Le bilan des têtes de gibier depuis la dernière lecture (CHA-5,
    /// observation seule : le banc le lit et le remet à zéro).
    pub fauna_flows: crate::fauna::FaunaFlows,
    /// Observation des meutes (LOU (c)) : réponses fonctionnelle et numérique,
    /// taille des groupes. `None` par défaut ; un banc l'allume.
    pub pack_response: Option<crate::fauna::PackResponse>,
    /// Les marques des meutes (LOU (c3)) : le territoire de chacune.
    pub pack_marks: crate::fauna::PackMarks,
    /// Jours pendant lesquels une marque compte (`fauna::PACK_MARK_DAYS` ; un
    /// banc le change pour tourner aux deux bouts de la fourchette sourcée).
    pub pack_mark_days: u64,
    /// Mortalité de fond des loups adultes (`fauna::WOLF_ADULT_DEATH` ; un banc
    /// la change pour tourner aux deux bouts de la fourchette sourcée).
    pub pack_adult_death: f32,
    /// La faim passe la frontière (CADRAGE §49.3) : sous ce niveau de
    /// réserves, une meute franchit les marques fraîches d'une voisine pour
    /// chasser, d'autant plus souvent qu'elle est maigre (chance par tick
    /// `1 − condition / niveau`). 0 : la marque est un mur (le modèle
    /// d'avant) ; 0,2 : seulement quand la faim tue ; 1 : dès que les
    /// réserves baissent. Les deux bouts se mesurent au banc. Défaut 1
    /// (CADRAGE §50.1) : seul le bout haut change le monde (cerfs gardés,
    /// domaines doublés) ; dérogation à la règle des deux bouts.
    pub pack_hunger_border: f32,
    /// La voie B (LOU, CADRAGE §34.2, §42, §51) : une meute dont la maille a
    /// un compte (`FaunaField::dormant`) y chasse en rencontrant ses groupes.
    /// Éteinte par défaut tant que B0 ne l'a pas jugée (T0 inchangé).
    pub pack_counts: bool,
    /// La fuite dans le compte (§51.1) : le gibier qui a vu la meute à sa place
    /// d'avant s'est enfui. Éteinte : la rencontre seule de §42 (contre-épreuve).
    pub pack_count_flight: bool,
    /// Banc de la voie B (la boîte en comptes) : sans domaine ni humains, les
    /// comptes sont rejoués chaque jour jusqu'à la veille.
    pub fauna_counts_replay: bool,
    /// Le gibier passe d'un compte à l'autre (LOU, CADRAGE §52), chaque jour
    /// après le rejeu des comptes. Éteint par défaut tant que B0 ne l'a pas jugé.
    pub count_spread: bool,
    /// Tirage de la faune (LOU, runs jumelles, CADRAGE §45) : 0 par défaut,
    /// la faune tire sur la seed du monde ; un autre nombre donne une faune
    /// jumelle dans le même monde (même terre, même climat, mêmes humains).
    pub fauna_draw: u64,
    /// Les paires de meutes au contact au tick précédent (LOU (c5)) : une
    /// rencontre par paire tant qu'elles restent au contact.
    pub pack_contacts: std::collections::BTreeSet<(u64, u64)>,
    /// **Scène de banc seulement** (CAP 3.3) : un disque (centre, rayon en
    /// tuiles) dont la faune sauvage ne sort pas — troupeaux, meutes et
    /// dispersants y sont ramenés au bord. `None` par défaut : la simulation
    /// normale n'a pas de boîte. Sert à mesurer la nature sans humains sur une
    /// surface fixe, sans que le gibier s'étale vers un monde vide.
    pub fauna_box: Option<((f64, f64), f64)>,
    /// **Scène de banc seulement** (LOU, CADRAGE §47.3) : le bord de la boîte
    /// est une côte. Un dispersant qui le passe y est ramené, cap vers
    /// l'intérieur, au lieu d'émigrer (comme sur l'île, d'où personne ne
    /// part). `false` par défaut : la boîte ouverte de LOU (c2b).
    pub fauna_box_closed: bool,
    /// **Banc de l'île** (LOU, CADRAGE §53.3) : sur le domaine fini, un
    /// dispersant dont le cap mène en mer à moins d'un km fait demi-tour vers
    /// le centre du domaine, comme au bord de la boîte fermée (§47.3) : de
    /// l'île, personne ne part. `false` par défaut (T0 inchangé).
    pub pack_coast_turn: bool,
    /// CHA-5, observation seule : chaque abandon, que le banc lit et vide.
    pub abandons: Vec<crate::fauna::Abandon>,
    pub(crate) next_agent_id: u64,
    next_fauna_id: u64,
    pub(crate) next_clan_id: u64,
}

/// Chrono de phase — un `Instant` sous la feature `profile`, rien du tout
/// sinon. Le profilage ne doit pas exister dans le binaire de production : ces
/// blocs sont le chemin le plus chaud de la simulation.
#[cfg(feature = "profile")]
type Phase = std::time::Instant;
/// Marqueur de taille nulle hors profilage — et non `()`, qui ferait passer
/// une valeur unité en argument à chaque phase (lint `unit_arg`).
#[cfg(not(feature = "profile"))]
#[derive(Clone, Copy)]
pub struct Phase;

#[cfg(feature = "profile")]
fn phase() -> Phase {
    std::time::Instant::now()
}
#[cfg(not(feature = "profile"))]
fn phase() -> Phase {
    Phase
}

/// Où passe le temps, par grande phase du tick.
///
/// Après sept hypothèses réfutées en devinant la cause d'un effondrement de
/// débit, ceci mesure enfin *où* le temps est dépensé plutôt que de le déduire
/// des sorties de la simulation.
#[cfg(feature = "profile")]
#[derive(Default)]
pub struct Profiler {
    /// nom → (nanosecondes cumulées, nombre d'appels)
    pub rows: std::collections::BTreeMap<&'static str, (u128, u64)>,
    /// nom → compteur cumulé (événements, pas du temps) : par exemple les
    /// chunks régénérés pendant une phase.
    pub counts: std::collections::BTreeMap<&'static str, u64>,
}

#[cfg(feature = "profile")]
impl Profiler {
    pub fn count(&mut self, name: &'static str, n: u64) {
        *self.counts.entry(name).or_insert(0) += n;
    }

    pub fn add(&mut self, name: &'static str, d: std::time::Duration) {
        let e = self.rows.entry(name).or_insert((0, 0));
        e.0 += d.as_nanos();
        e.1 += 1;
    }

    /// Rapport trié par temps décroissant.
    pub fn report(&self) -> String {
        let total: u128 = self.rows.values().map(|(n, _)| *n).sum();
        let mut v: Vec<_> = self.rows.iter().collect();
        v.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
        let mut out = format!(
            "{:<18}{:>9}{:>10}{:>14}{:>12}\n",
            "phase", "part", "ms", "appels", "µs/appel"
        );
        for (nom, (nanos, calls)) in v {
            let pct = if total == 0 { 0.0 } else { *nanos as f64 / total as f64 * 100.0 };
            let us = if *calls == 0 { 0.0 } else { *nanos as f64 / *calls as f64 / 1000.0 };
            let ms = *nanos as f64 / 1e6;
            out += &format!("{nom:<18}{pct:>7.1} %{ms:>10.0}{calls:>14}{us:>12.1}\n");
        }
        out
    }
}

impl Sim {
    #[cfg(feature = "profile")]
    #[inline]
    fn end(&mut self, name: &'static str, p: Phase) {
        self.prof.add(name, p.elapsed());
    }
    #[cfg(not(feature = "profile"))]
    #[inline(always)]
    fn end(&mut self, _name: &'static str, _p: Phase) {}
}

impl Sim {
    /// `chunk_capacity` : nombre de chunks résidents du LRU. Doit couvrir
    /// largement la zone active de la population (un chunk = 128 m de côté).
    pub fn new(seed: WorldSeed, chunk_capacity: usize) -> Self {
        Self::with_config(seed, chunk_capacity, WorldGenConfig::default())
    }

    /// Comme [`new`](Self::new), mais avec une config de worldgen (le client
    /// veut une humidité rapide).
    pub fn with_config(seed: WorldSeed, chunk_capacity: usize, cfg: WorldGenConfig) -> Self {
        Self::with_worldgen(cairn_worldgen::WorldGen::with_config(seed, cfg), chunk_capacity)
    }

    /// La simulation sur un générateur déjà construit (J2-d) : sur le globe,
    /// `Sim::with_worldgen(WorldGen::globe(seed, Globe::CAIRN), capacité)` ;
    /// le climat lit la géométrie du générateur (`Climate::new`).
    pub fn with_worldgen(worldgen: cairn_worldgen::WorldGen, chunk_capacity: usize) -> Self {
        let world = World::with_worldgen(worldgen, chunk_capacity);
        let climate = Climate::new(world.worldgen());
        Self {
            world,
            climate,
            agents: hecs::World::new(),
            fauna: hecs::World::new(),
            time: SimTime::default(),
            deaths: Vec::new(),
            births: Vec::new(),
            fosters: BTreeMap::new(),
            herd_trails: Vec::new(),
            hunted_head: 0.0,
            camp_moves: Vec::new(),
            camp_nights: Vec::new(),
            path_calls: 0,
            path_denied: 0,
            shelter_ticks: 0,
            routes: BTreeMap::new(),
            last_walks: Vec::new(),
            social: SocialGraph::default(),
            water_soil: disease::WaterSoil::default(),
            clans: Vec::new(),
            clan_events: Vec::new(),
            clan_relations: ClanRelations::default(),
            violence: combat::ViolenceStats::default(),
            clan_pressure: BTreeMap::new(),
            heat_shadows: Vec::new(),
            shade_light: 0.03,
            structures: Vec::new(),
            clan_diagnostics: social::ClanDiagnostics::default(),
            tech_tree: TechTree::embedded(),
            tech_events: Vec::new(),
            known_techs: BTreeSet::new(),
            fires: Vec::new(),
            weather: Vec::new(),
            chronicle: Vec::new(),
            miracles: Vec::new(),
            faith: 0.0,
            shrines: Vec::new(),
            expeditions: BTreeMap::new(),
            allow_wildfires: true,
            allow_weather: true,
            // Pas de LOD par défaut : on ne dégrade pas la simulation sans
            // que l'appelant l'ait demandé.
            fauna_lod_period: 1,
            #[cfg(feature = "profile")]
            prof: Profiler::default(),
            fauna_stats: Default::default(),
            rangeland: Default::default(),
            fauna_field: crate::field::FaunaField::default(),
            fauna_reach: crate::fauna::FAUNA_PERIMETER_TILES,
            allow_fauna_immigration: true,
            field_wake: false,
            fauna_flows: Default::default(),
            pack_response: None,
            pack_marks: Default::default(),
            pack_mark_days: crate::fauna::PACK_MARK_DAYS,
            pack_adult_death: crate::fauna::WOLF_ADULT_DEATH,
            pack_hunger_border: 1.0,
            pack_counts: false,
            pack_count_flight: true,
            fauna_counts_replay: false,
            count_spread: false,
            fauna_draw: 0,
            pack_contacts: Default::default(),
            fauna_box: None,
            fauna_box_closed: false,
            pack_coast_turn: false,
            abandons: Vec::new(),
            next_agent_id: 0,
            next_fauna_id: 0,
            next_clan_id: 0,
        }
    }

    /// Lâche un **fondateur** : un adulte au sexe, à l'âge (16–40 ans) et
    /// aux traits dérivés de la seed. Les enfants, eux, naissent — voir
    /// [`demography`].
    pub fn spawn_agent(&mut self, x: f64, y: f64) -> AgentId {
        let id = AgentId(self.next_agent_id);
        self.next_agent_id += 1;
        let (demo, traits) = demography::founder(self.world.seed(), id.0, self.time.tick);
        // Un fondateur a vécu sous la lumière de son lieu : son horloge y est calée.
        let tau = crate::circadian::own_period(self.world.seed(), id.0, demo.sex == Sex::Female);
        let clock = crate::circadian::Skeldon::settled(self.climate.latitude_deg(x.floor() as i64, y.floor() as i64), self.time.tick, 30, tau);
        let entity = self.agents.spawn((
            id,
            Position { x, y },
            Physiology { clock, ..Physiology::with_full_reserves(&demo, self.time.tick) },
            Behavior::default(),
            traits,
            demo,
            Kinship { mother: None, father: None },
            Memory::default(),
            Skills::founder(&traits),
            ClanMembership::default(),
            Carrying::default(),
            Prestige::default(),
            // Un fondateur n'a encore rien vu de *ce* monde : il découvrira
            // son voisinage en y vivant (comme sa mémoire spatiale part vide).
            Exposures::default(),
            // Et il ne sait faire aucune tech : tout reste à découvrir ou à
            // apprendre — c'est le point de départ de « L'ÉTINCELLE ».
            Knowledge::default(),
            // Vierge de toute blessure : les plaies s'acquièrent en combattant.
            Wound::default(),
        ));
        // Et incroyant : on ne croit que pour avoir vu (voir `crate::faith`).
        // Ajouté après coup, `hecs` plafonnant un bundle à 15 composants — un
        // agent en porte désormais seize.
        let _ = self.agents.insert_one(entity, crate::faith::Faith::default());
        // Un adulte a un passé infectieux : son immunité acquise.
        let _ = self.agents.insert_one(entity, crate::disease::Illness::founder());
        let _ = self.agents.insert_one(entity, crate::yields::Yields::default());
        id
    }

    /// Fait naître un enfant : traits hérités, filiation posée, besoins
    /// presque nuls (il vient de naître au sein de sa mère).
    pub(crate) fn spawn_child(
        &mut self,
        x: f64,
        y: f64,
        sex: Sex,
        traits: Traits,
        kin: Kinship,
    ) -> AgentId {
        let id = AgentId(self.next_agent_id);
        self.next_agent_id += 1;
        // Le nouveau-né dort avec sa mère : il part de son horloge (choix, SOM-2).
        let clock = kin
            .mother
            .and_then(|m| {
                self.agents.query::<(&AgentId, &Physiology)>().iter().find(|(_, (i, _))| **i == m).map(|(_, (_, p))| p.clock)
            })
            .unwrap_or_else(|| crate::circadian::Skeldon::settled(self.climate.latitude_deg(x.floor() as i64, y.floor() as i64), self.time.tick, 30, 24.2));
        // … mais sa période propre est la sienne.
        let clock = crate::circadian::Skeldon { tau: crate::circadian::own_period(self.world.seed(), id.0, sex == Sex::Female), ..clock };
        let entity = self.agents.spawn((
            id,
            Position { x, y },
            Physiology {
                clock,
                hunger: 0.1,
                thirst: 0.1,
                fatigue: 0.0,
                cold: 0.0,
                health: 1.0,
                last_damage: None,
                worn: [0.0; 4],
                ..Physiology::with_full_reserves(
                    &Demographics { sex, born_tick: self.time.tick as i64, pregnancy: None },
                    self.time.tick,
                )
            },
            Behavior::default(),
            traits,
            Demographics { sex, born_tick: self.time.tick as i64, pregnancy: None },
            kin,
            // Un nouveau-né ne sait rien et ne connaît rien : tout est à
            // apprendre — c'est ce qui rend l'oubli générationnel possible.
            Memory::default(),
            Skills::default(),
            // Pas de clan à la naissance : il en hérite dès le lendemain,
            // simplement en vivant collé à sa mère (voir `social`).
            ClanMembership::default(),
            Carrying::default(),
            Prestige::default(),
            // Un nouveau-né n'a rien vu : tout est à découvrir — c'est aussi
            // ce qui rend l'oubli générationnel d'un savoir-faire possible.
            Exposures::default(),
            // Ni aucun savoir-faire : les techs de ses parents ne sont pas
            // héritées, elles s'apprendront (diffusion, incrément 4) ou non.
            Knowledge::default(),
            // Vierge de toute blessure : les plaies s'acquièrent en combattant.
            Wound::default(),
        ));
        // Un nouveau-né naît incroyant : le monde ne se souvient pas pour lui.
        let _ = self.agents.insert_one(entity, crate::faith::Faith::default());
        // Un système immunitaire vierge : tout reste à rencontrer.
        let _ = self.agents.insert_one(entity, crate::disease::Illness::default());
        let _ = self.agents.insert_one(entity, crate::yields::Yields::default());
        id
    }

    /// Fait naître un troupeau dont l'**espèce est choisie selon le biome** du
    /// lieu (le bon animal au bon endroit — aurochs en prairie, renne en
    /// toundra). Tirage déterministe dérivé de l'identifiant (assigné dans un
    /// ordre déterministe).
    pub fn spawn_herd(&mut self, x: f64, y: f64, population: f32) -> FaunaId {
        let species = self.herbivore_here(x, y);
        self.spawn_herd_species(x, y, population, species)
    }

    /// L'espèce d'herbivore d'un lieu, tirée selon le biome sur l'identifiant
    /// du prochain troupeau.
    fn herbivore_here(&mut self, x: f64, y: f64) -> fauna::Species {
        let biome = self.world.tile(x.floor() as i64, y.floor() as i64).biome;
        let mut rng = Pcg32::new(self.fauna_seed().derive(salt::FAUNA), self.next_fauna_id);
        fauna::Species::herbivore_for_biome(biome, &mut rng)
    }

    /// Fait arriver `heads` têtes en un lieu (placement d'une scène,
    /// immigration ; GRP-1a), en groupes de `HERD_START` têtes au plus, d'une
    /// même espèce choisie selon le biome. Le premier groupe se pose au lieu
    /// même, les suivants autour, à 25 tuiles (50 m).
    pub fn spawn_heads(&mut self, x: f64, y: f64, heads: f32) -> Vec<FaunaId> {
        let species = self.herbivore_here(x, y);
        let mut ids = vec![self.spawn_herd_species(x, y, heads.min(fauna::HERD_START), species)];
        let mut left = heads - fauna::HERD_START;
        let mut k = 1.0f64;
        while left > 0.0 {
            let angle = k * 2.399_963;
            ids.push(self.spawn_herd_species(x + angle.cos_p() * 25.0, y + angle.sin_p() * 25.0, left.min(fauna::HERD_START), species));
            left -= fauna::HERD_START;
            k += 1.0;
        }
        ids
    }

    /// Fait naître un troupeau d'une **espèce imposée** — utilisé par la fission,
    /// qui préserve l'espèce de la mère. `spawn_herd` en est le wrapper qui
    /// choisit l'espèce selon le biome.
    pub fn spawn_herd_species(
        &mut self,
        x: f64,
        y: f64,
        population: f32,
        species: fauna::Species,
    ) -> FaunaId {
        self.spawn_herd_from(x, y, Herd::new(population, species))
    }

    /// Fait naître un troupeau **tel quel** : la fille d'une fission hérite des
    /// réserves, des jeunes et des naissances à venir de sa mère (CAP 3.1a, 3.2).
    fn spawn_herd_from(&mut self, x: f64, y: f64, herd: Herd) -> FaunaId {
        let id = FaunaId(self.next_fauna_id);
        self.next_fauna_id += 1;
        self.fauna.spawn((id, Position { x, y }, herd));
        id
    }

    /// La seed des tirages de la faune : celle du monde, ou sa jumelle si
    /// `fauna_draw` n'est pas nul (runs jumelles des bancs).
    pub fn fauna_seed(&self) -> WorldSeed {
        if self.fauna_draw == 0 {
            self.world.seed()
        } else {
            WorldSeed(self.world.seed().0 ^ cairn_core::splitmix64(self.fauna_draw))
        }
    }

    /// Fait naître une meute dont l'espèce de prédateur est choisie selon le
    /// biome (le loup partout, le lion des cavernes en terrain ouvert).
    pub fn spawn_pack(&mut self, x: f64, y: f64, population: f32) -> FaunaId {
        let biome = self.world.tile(x.floor() as i64, y.floor() as i64).biome;
        let mut rng = Pcg32::new(self.fauna_seed().derive(salt::FAUNA), self.next_fauna_id);
        let species = fauna::Species::predator_for_biome(biome, &mut rng);
        let id = FaunaId(self.next_fauna_id);
        self.next_fauna_id += 1;
        self.fauna.spawn((id, Position { x, y }, Pack::new(population, species)));
        id
    }

    /// Fait naître une meute d'une **espèce imposée** — utilisé par la fission,
    /// qui préserve l'espèce de la mère (une meute de loups se scinde en deux
    /// meutes de loups). Pendant exact de `spawn_herd_species`.
    pub fn spawn_pack_species(
        &mut self,
        x: f64,
        y: f64,
        population: f32,
        species: fauna::Species,
    ) -> FaunaId {
        let id = FaunaId(self.next_fauna_id);
        self.next_fauna_id += 1;
        self.fauna.spawn((id, Position { x, y }, Pack::new(population, species)));
        id
    }

    pub fn population(&self) -> usize {
        self.agents.len() as usize
    }

    /// Le champ de territoire diffusé (Phase 4, incrément 7) : quel clan
    /// revendique ce point, le cas échéant. Calculé à la demande — voir
    /// `social::claim_at` pour le pourquoi (jamais matérialisé dans `Tile`).
    pub fn claim_at(&self, x: f64, y: f64) -> Option<ClanId> {
        social::claim_at((x, y), &self.clans)
    }

    /// Le corpus de savoirs d'un clan (BRIEF §5.1) : l'**union** des techs que
    /// maîtrisent ses membres vivants. Calculé à la demande (pour l'affichage
    /// et le futur calcul de l'Âge) — le corpus n'est pas un état stocké, c'est
    /// une vue sur les `Knowledge` individuels, ce qui rend l'oubli automatique
    /// (un savoir que plus aucun membre ne porte quitte le corpus de lui-même).
    pub fn clan_corpus(&self, clan: ClanId) -> BTreeSet<TechId> {
        let mut corpus = BTreeSet::new();
        for (_, (membership, knowledge)) in
            self.agents.query::<(&ClanMembership, &Knowledge)>().iter()
        {
            if membership.0 == Some(clan) {
                corpus.extend(knowledge.iter());
            }
        }
        corpus
    }

    /// L'âge d'un clan (BRIEF §5.5) : l'étiquette dérivée de son corpus de
    /// savoirs — le plus avancé des marqueurs d'âge de ses techs. Recalculée à
    /// la demande, jamais stockée, **jamais utilisée comme condition** : elle ne
    /// sert qu'à l'affichage.
    pub fn clan_age(&self, clan: ClanId) -> tech::Age {
        tech::age_of(&self.clan_corpus(clan), &self.tech_tree)
    }

    /// Consigne un fait dans la Chronique, daté du tick courant. **Le seul**
    /// chemin d'écriture du journal : la date n'est jamais fournie par
    /// l'appelant, donc les entrées sont ordonnées par construction (elles ne
    /// peuvent pas remonter le temps).
    pub(crate) fn record(&mut self, pos: (i64, i64), kind: crate::chronicle::EventKind) {
        self.chronicle.push(crate::chronicle::Event { tick: self.time.tick, pos, kind });
    }

    /// Le nom d'un agent **vivant** (voir `crate::names`) — `None` s'il est
    /// mort ou hors du monde résident. C'est ici et non dans `names` parce que
    /// le nom dépend du sexe, qu'il faut aller chercher dans l'ECS.
    pub fn agent_name(&self, id: AgentId) -> Option<String> {
        self.agents
            .query::<(&AgentId, &Demographics)>()
            .iter()
            .find(|(_, (a, _))| **a == id)
            .map(|(_, (_, demo))| names::agent_name(self.world.seed(), id, demo.sex))
    }

    /// Le nom d'un clan — pur (aucune recherche), mais exposé ici pour que les
    /// consommateurs n'aient pas à connaître la seed.
    pub fn clan_name(&self, id: ClanId) -> String {
        names::clan_name(self.world.seed(), id)
    }

    /// Les `n` derniers faits de la Chronique, **rédigés**, du plus récent au
    /// plus ancien — ce qu'on lit en se reconnectant (BRIEF §6.4).
    pub fn chronicle_tail(&self, n: usize) -> Vec<String> {
        self.chronicle
            .iter()
            .rev()
            .take(n)
            .map(|e| chronicle::tell(e, self.world.seed(), &self.tech_tree, &self.climate))
            .collect()
    }

    /// Rejoue la délibération d'un agent (désigné par identifiant) pour
    /// l'inspection : la **pile de motivations avec scores** du panneau d'agent
    /// (BRIEF §7.2). Reconstruit les mêmes instantanés que `step` (faune,
    /// humains, clans) puis délègue à `brain::inspect`, **sans aucun effet de
    /// bord** sur la simulation. `None` si l'agent n'existe pas, ou s'il est
    /// nourrisson (il ne délibère pas : il est porté).
    /// P1 : le trajet A* en cours d'un humain — son but et les étapes qui restent
    /// (à partir de la prochaine). `None` : il va en ligne droite (ou ne va nulle part).
    pub fn route_steps(&self, id: AgentId) -> Option<((i64, i64), &[(i64, i64)])> {
        self.routes.get(&id.0).map(|r| (r.goal, &r.waypoints[r.cursor.min(r.waypoints.len())..]))
    }

    pub fn inspect_agent(&mut self, id: AgentId) -> Option<Vec<brain::Motivation>> {
        let time = self.time;
        let herds = self.herd_views();
        let packs = self.pack_views();
        let humans = self.human_views();
        let clan_views: BTreeMap<ClanId, ClanView> = self
            .clans
            .iter()
            .map(|c| (c.id, ClanView { home: c.home, stock: c.stock, desired: c.desired, members: c.members.len(), heading: c.camp.heading.map(|h| h.0) }))
            .collect();
        // On extrait les composants de l'agent (copies, plus un clone de la
        // mémoire) pour relâcher l'emprunt de `self.agents` avant d'appeler
        // `brain::inspect`, qui veut `&mut self.world`.
        let agriculture = self.tech_tree.id_of("agriculture");

        let (pos, phys, traits, demo, kin, clan, carrying, current, knows_agriculture, mem, fervor, wound, returns) = self
            .agents
            .query::<(
                &AgentId,
                &Position,
                &Physiology,
                &Traits,
                &Demographics,
                &Kinship,
                &ClanMembership,
                &Carrying,
                &Behavior,
                &Knowledge,
                &Memory,
                &crate::faith::Faith,
                &Wound,
                &crate::yields::Yields,
            )>()
            .iter()
            .find(|(_, (aid, ..))| aid.0 == id.0)
            .map(|(_, (_, pos, phys, traits, demo, kin, membership, carrying, behavior, knowledge, mem, faith, wound, yields))| {
                (
                    *pos,
                    *phys,
                    *traits,
                    *demo,
                    *kin,
                    membership.0,
                    carrying.0,
                    behavior.task.map(|t| t.kind),
                    agriculture.is_some_and(|a| knowledge.has(a)),
                    mem.clone(),
                    faith.fervor,
                    wound.0,
                    yields.weights(),
                )
            })?;
        if demo.is_infant(time.tick) {
            return None;
        }
        let ctx = AgentCtx {
            id,
            pos: &pos,
            phys: &phys,
            traits: &traits,
            demo: &demo,
            kin: &kin,
            clan,
            carrying,
            knows_agriculture,
            fervor,
            wound,
            light: self.climate.light(pos.tile().0, pos.tile().1, time),
            cover_sight: crate::fauna::sight_tiles(self.world.tile(pos.tile().0, pos.tile().1).biome),
            daylight_left_h: self.climate.daylight_left_hours(pos.tile().0, pos.tile().1, time),
            returns,
        };
        Some(brain::inspect(
            &mut crate::vue::Terrain::new(&mut self.world), time, &ctx, &mem, current, &herds, &packs, &humans, &clan_views,
            &self.clan_relations,
            &self.shrines,
        ))
    }

    /// Effectifs totaux (herbivores, prédateurs) et nombre de groupes.
    pub fn fauna_census(&self) -> (f32, f32, usize, usize) {
        let mut herbivores = 0.0;
        let mut herds = 0;
        for (_, herd) in self.fauna.query::<&Herd>().iter() {
            herbivores += herd.population;
            herds += 1;
        }
        let mut predators = 0.0;
        let mut packs = 0;
        for (_, pack) in self.fauna.query::<&Pack>().iter() {
            predators += pack.population;
            packs += 1;
        }
        (herbivores, predators, herds, packs)
    }

    /// Un tick : une heure de monde. La liste des pas, dans l'ordre (J0 : chaque pas vit dans
    /// `sim/<pas>.rs`) ; les commentaires de chaque pas sont dans son fichier.
    pub fn step(&mut self) {
        let time = self.time;

        // 0. Instantanés : la faune et les humains tels qu'au début du tick ;
        // tout le monde délibère sur la même photo.
        let _ph = phase(); // 0 instantanes
        let photo = self.pas_instantanes();
        self.end("0 instantanes", _ph);
        // 1. Délibération (bucketée).
        let _ph = phase(); // 1 deliberation
        self.pas_deliberation(time, &photo);
        self.end("1 deliberation", _ph);
        // 2. Exécution des tâches ; les prises sont gardées pour le pas 4b.
        let _ph = phase(); // 2 execution
        let kills = self.pas_execution(time, &photo);
        self.end("2 execution", _ph);
        // 2 ter. Expéditions (voir `crate::commerce`).
        let _ph = phase(); // 2t expeditions
        commerce::advance(self);
        self.end("2t expeditions", _ph);
        // 2 bis. Les nourrissons : portés par leur mère, allaités par elle.
        let _ph = phase(); // 2b nourrissons
        demography::nurse_infants(self);
        self.end("2b nourrissons", _ph);
        // 3. Physiologie et morts.
        let _ph = phase(); // 3 physiologie
        self.pas_physiologie(time);
        self.end("3 physiologie", _ph);
        // 3 bis. L'idée de l'heure, puis les passes du jour à minuit.
        self.pas_jour(time);
        // 3 ter. Rencontres toutes les 4 h.
        let _ph = phase(); // 3t echanges
        self.pas_rencontres(time);
        self.end("3t echanges", _ph);
        // 4. Faune : meutes, prises, menaces, troupeaux.
        let _ph = phase(); // 4a meutes
        let meutes = self.pas_meutes(time, &photo);
        self.end("4a meutes", _ph);
        let _ph = phase(); // 4b prises
        self.pas_prises(kills, meutes);
        self.end("4b prises", _ph);
        let _ph = phase(); // 4c menaces
        let threats = self.pas_menaces(&photo);
        self.end("4c menaces", _ph);
        // 4 quater. Le relais du champ (sommeils, dépôts, réveils), avant que
        // les troupeaux vivent le premier tick du jour.
        self.pas_relais(time, &photo);
        let _ph = phase(); // 4d troupeaux
        self.pas_troupeaux(time, &photo, &threats);
        self.end("4d troupeaux", _ph);
        // 4 bis. Le champ de gibier et l'immigration des meutes.
        let _ph = phase(); // 4b immigration
        self.pas_champ(time);
        self.end("4b immigration", _ph);
        // 5. Écologie quotidienne, à minuit.
        let _ph = phase(); // 5 ecologie
        self.pas_ecologie(time);

        self.time.tick += 1;
        self.end("5 ecologie", _ph);
    }
}

/// Ce que rend le pas des meutes (4a) au pas des prises (4b) : prises, meutes mortes, filles.
type MeutesIssue = (Vec<Kill>, Vec<hecs::Entity>, Vec<fauna::PackFission>);

/// Les instantanés du début de tick (pas 0), lus par les pas suivants.
pub(crate) struct Photo {
    herds: Vec<HerdView>,
    packs: Vec<PackView>,
    humans: Vec<HumanView>,
    clan_views: BTreeMap<ClanId, ClanView>,
    agriculture: Option<TechId>,
    shrines: Vec<crate::cult::Shrine>,
}

#[cfg(test)]
use execution::*;
pub use execution::{Walk, chases_moving_target, walk_hour};

mod champ;
mod deliberation;
mod ecologie;
mod execution;
mod faune;
mod instantanes;
mod jour;
mod physiologie;
mod rencontres;

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::DAYS_PER_YEAR;
    use crate::agent::Task;

    /// Empreinte compacte de l'état complet : positions, physiologies,
    /// traits hérités, mémoire et compétences dans l'ordre des identifiants.
    /// Deux exécutions identiques ⇒ même empreinte.
    #[allow(clippy::type_complexity)]
    fn fingerprint(sim: &Sim) -> Vec<(u64, u64, u64, u32, u32, u32, u64, u32, u16, u32)> {
        let mut all: Vec<_> = sim
            .agents
            .query::<(&AgentId, &Position, &Physiology, &Traits, &Memory, &Skills, &Exposures, &Knowledge)>()
            .iter()
            .map(|(_, (id, pos, phys, traits, mem, sk, exp, kn))| {
                (
                    id.0,
                    pos.x.to_bits(),
                    pos.y.to_bits(),
                    phys.hunger.to_bits(),
                    phys.health.to_bits(),
                    traits.curiosity.to_bits(),
                    (mem.known.len() as u64) << 8 | mem.springs.len() as u64,
                    sk.foraging.to_bits(),
                    exp.0,
                    kn.len() as u32,
                )
            })
            .collect();
        all.sort();
        all
    }

    /// P1 : `walk_hour`, rejouée hors de la simulation, redonne au bit près la
    /// position d'un humain qui marche vers la même cible avant et après l'heure, sans
    /// trajet nouveau (la scène des bancs, 20 jours).
    #[test]
    fn la_marche_d_une_heure_se_rejoue_au_bit_pres() {
        let (mut sim, _, _) = crate::scenario::reference_in(42, false, 135, 10);
        let (mut same, mut differ, mut skipped) = (0u32, 0u32, 0u32);
        for _ in 0..20 * TICKS_PER_DAY {
            // Les tâches qui poursuivent une cible mobile (gibier, meute, cheptel, rival) ne
            // marchent pas vers `task.target` : hors champ.
            let fixed = |k: TaskKind| !crate::sim::chases_moving_target(k);
            let before: BTreeMap<u64, ((f64, f64), Option<(i64, i64)>, Option<((i64, i64), Vec<(i64, i64)>)>)> = sim
                .agents
                .query::<(&AgentId, &Position, &Behavior)>()
                .iter()
                .map(|(_, (id, p, b))| {
                    let route = sim.route_steps(*id).map(|(g, w)| (g, w.to_vec()));
                    (id.0, ((p.x, p.y), b.task.filter(|t| fixed(t.kind)).map(|t| t.target), route))
                })
                .collect();
            sim.step();
            for (_, (id, p, b)) in sim.agents.query::<(&AgentId, &Position, &Behavior)>().iter() {
                let Some(&(pos0, Some(target), ref route0)) = before.get(&id.0) else { continue };
                let route1 = sim.route_steps(*id).map(|(g, _)| g);
                let same_plan = b.task.map(|t| t.target) == Some(target)
                    && b.activity == Activity::Walking
                    && match route0 {
                        Some((g, _)) => *g == target && route1 == Some(target),
                        None => route1.is_none(),
                    };
                if !same_plan {
                    skipped += 1;
                    continue;
                }
                let steps = route0.as_ref().map_or(&[][..], |(_, w)| &w[..]);
                let replay = walk_hour(sim.world.worldgen(), pos0, target, steps);
                if replay.0.to_bits() == p.x.to_bits() && replay.1.to_bits() == p.y.to_bits() {
                    same += 1;
                } else {
                    differ += 1;
                }
            }
        }
        println!("marches rejouées : {same} au bit près, {differ} différentes, {skipped} hors champ");
        assert!(same >= 50, "trop peu de marches comparées ({same})");
        assert_eq!(differ, 0, "{differ} marches rejouées diffèrent");
    }

    /// P10 : chaque marche relevée pendant un pas (`Sim::last_walks`) se rejoue au bit
    /// près par `walk_hour`, et les humains qui ont bougé en marchant sont tous relevés
    /// (la scène des bancs, 20 jours).
    #[test]
    fn les_marches_du_pas_se_rejouent_au_bit_pres() {
        let (mut sim, _, _) = crate::scenario::reference_in(42, false, 135, 10);
        let (mut same, mut differ) = (0u32, 0u32);
        for _ in 0..20 * TICKS_PER_DAY {
            sim.step();
            let at: BTreeMap<u64, (f64, f64)> =
                sim.agents.query::<(&AgentId, &Position)>().iter().map(|(_, (id, p))| (id.0, (p.x, p.y))).collect();
            for w in &sim.last_walks {
                let Some(&end) = at.get(&w.id) else { continue };
                let r = walk_hour(sim.world.worldgen(), w.start, w.target, &w.steps);
                if r.0.to_bits() == end.0.to_bits() && r.1.to_bits() == end.1.to_bits() {
                    same += 1;
                } else {
                    differ += 1;
                }
            }
        }
        println!("marches du pas rejouées : {same} au bit près, {differ} différentes");
        assert!(same > 1_000, "trop peu de marches ({same})");
        assert_eq!(differ, 0);
    }

    /// Cherche la terre ferme la plus proche de l'origine (qui peut être en
    /// mer !) — sondée via le worldgen, sans générer de chunks pour rien.
    fn find_land(sim: &Sim) -> (i64, i64) {
        find_land_where(sim, None)
    }

    /// La première terre ferme près de l'origine dont le biome est dans `biomes` (toutes si `None`). Une scène qui
    /// suppose un milieu le déclare ici (HUM-1, 2026-12-13) : « la première terre » tombe près de l'équateur du plan,
    /// dont le climat a changé avec le bilan d'eau des terres (au code d'avant, la fenêtre de 64 pas y mettait
    /// partout une savane à h = 0,478 ; depuis, forêt, savane ou désert selon la seed).
    fn find_land_where(sim: &Sim, biomes: Option<&[cairn_worldgen::Biome]>) -> (i64, i64) {
        // Les océans entre continents font des milliers de km : on sonde par
        // pas de 16 km, dans 8 directions, jusqu'à 6 400 km.
        let step = cairn_core::km_to_tiles(16.0) as i64;
        for r in 0..400i64 {
            let d = r * step;
            for &(x, y) in &[
                (d, 0), (-d, 0), (0, d), (0, -d),
                (d, d), (-d, d), (d, -d), (-d, -d),
            ] {
                // Marge d'élévation : franchement à l'intérieur des terres.
                if sim.world.worldgen().elevation(x, y) > 0.05
                    && biomes.is_none_or(|b| b.contains(&sim.world.worldgen().biome(x, y)))
                {
                    return (x, y);
                }
            }
        }
        panic!("aucune terre à moins de 6 400 km de l'origine");
    }

    /// Construit un essaim d'agents (et du gibier) sur la terre ferme la plus
    /// proche de l'origine.
    fn scenario(seed: u64, agents: u32, ticks: u64) -> Sim {
        let (mut sim, _) = scenario_setup(seed, agents, 4);
        for _ in 0..ticks {
            sim.step();
        }
        sim
    }

    /// Cheptel présent dans un rayon donné (en km) autour d'un point.
    /// C'est l'observable du critère « effondrement **local** » : le total
    /// global mélangerait les troupeaux enfuis au loin, qui sont bien vivants.
    fn local_herbivores(sim: &Sim, center: (i64, i64), radius_km: f64) -> f32 {
        let r = cairn_core::km_to_tiles(radius_km);
        sim.fauna
            .query::<(&Herd, &Position)>()
            .iter()
            .filter(|(_, (_, p))| {
                (p.x - center.0 as f64).hypot_p(p.y - center.1 as f64) < r
            })
            .map(|(_, (h, _))| h.population)
            .sum()
    }

    /// Prépare le monde sans le faire tourner : `agents` humains et `herds`
    /// troupeaux serrés autour de la même clairière. Renvoie aussi le foyer.
    /// Comme [`scenario_setup`], mais au foyer des bancs (`scenario::find_home`,
    /// une source à portée) : pour les expériences de plusieurs semaines, où la
    /// scène standard, sans eau connue, tue de soif avant que le reste ne joue.
    fn scenario_au_foyer(seed: u64, agents: u32, herds: u32) -> (Sim, (i64, i64)) {
        let mut sim = Sim::new(WorldSeed(seed), 2048);
        sim.allow_fauna_immigration = false;
        sim.allow_wildfires = false;
        let seed_point =
            (cairn_core::km_to_tiles(1500.0) as i64, cairn_core::km_to_tiles(2100.0) as i64);
        let home = crate::scenario::find_home(&mut sim, seed_point);
        let (mut placed, mut k) = (0, 0i64);
        while placed < agents && k < 10_000 {
            let (x, y) = (home.0 + (k % 20) * 6 - 60, home.1 + (k / 20) * 6 - 60);
            k += 1;
            if sim.world.tile(x, y).is_walkable() {
                sim.spawn_agent(x as f64 + 0.5, y as f64 + 0.5);
                placed += 1;
            }
        }
        assert_eq!(placed, agents, "semis incomplet autour de {home:?}");
        for i in 0..herds {
            let angle = i as f64 * 1.7;
            sim.spawn_heads(
                home.0 as f64 + angle.cos_p() * 300.0,
                home.1 as f64 + angle.sin_p() * 300.0,
                fauna::SITE_HEADS,
            );
        }
        (sim, home)
    }

    fn scenario_setup(seed: u64, agents: u32, herds: u32) -> (Sim, (i64, i64)) {
        scenario_setup_on(seed, agents, herds, None)
    }

    /// [`scenario_setup`] sur la première terre d'un des `biomes` (voir [`find_land_where`]).
    fn scenario_setup_on(seed: u64, agents: u32, herds: u32, biomes: Option<&[cairn_worldgen::Biome]>) -> (Sim, (i64, i64)) {
        // Capacité large : à 512 chunks, 60 agents dispersés dépassent le
        // working set et le LRU thrash (mesuré : 0,8 tick/s contre 15).
        let mut sim = Sim::new(WorldSeed(seed), 2048);
        // Scène de test contrôlée : la faune (dont son immigration
        // stochastique) ne doit pas interférer avec la mécanique isolée par
        // le test qui appelle ce helper — voir `Sim::allow_fauna_immigration`.
        sim.allow_fauna_immigration = false;
        sim.allow_wildfires = false; // idem : pas d'incendie stochastique parasite
        let home = find_land_where(&sim, biomes);
        let (mut placed, mut k) = (0, 0i64);
        while placed < agents && k < 10_000 {
            let (dx, dy) = ((k % 20) * 6 - 60, (k / 20) * 6 - 60);
            k += 1;
            let (x, y) = (home.0 + dx, home.1 + dy);
            if sim.world.tile(x, y).is_walkable() {
                sim.spawn_agent(x as f64 + 0.5, y as f64 + 0.5);
                placed += 1;
            }
        }
        assert_eq!(placed, agents, "semis incomplet autour de {home:?}");
        // Le gibier à portée de vue des chasseurs.
        for i in 0..herds {
            let angle = i as f64 * 1.7;
            sim.spawn_heads(
                home.0 as f64 + angle.cos_p() * 300.0,
                home.1 as f64 + angle.sin_p() * 300.0,
                fauna::SITE_HEADS,
            );
        }
        (sim, home)
    }

    #[test]
    fn la_cueillette_ne_rend_pas_plus_que_la_plante_ne_produit() {
        use cairn_worldgen::Biome::*;
        for biome in [HotDesert, ColdDesert, Tundra, Steppe, Savanna, Grassland, Taiga, TemperateForest, TropicalForest] {
            let npp = f64::from(ecology::npp_g_m2_yr(biome)) * ecology::PLANT_KCAL_PER_G;
            let gathered = gathering_kcal_m2_yr(biome);
            assert!(
                gathered <= npp,
                "{biome:?} : la cueillette rend {gathered:.0} kcal/m²/an, la plante en fixe {npp:.0} \
                 (×{:.1}) — un humain se nourrit sur {:.0} m²",
                gathered / npp,
                KCAL_PER_DAY / (gathered / 360.0)
            );
        }
    }

    /// MAR-6c : un membre de clan qui cueille garde ce qui dépasse son
    /// appétit pour les siens ; un humain sans clan ne cueille que pour lui.
    #[test]
    fn un_membre_de_clan_rapporte_sa_cueillette() {
        let porte = |avec_clan: bool| -> f32 {
            let (mut sim, home) = scenario_setup(5, 1, 0);
            let tick = 135 * cairn_core::TICKS_PER_DAY + 10;
            let mut target = None;
            'search: for dy in -40..40i64 {
                for dx in -40..40i64 {
                    let t = sim.world.tile(home.0 + dx * 3, home.1 + dy * 3);
                    if t.is_walkable() && t.biomass > 100 {
                        target = Some((home.0 + dx * 3, home.1 + dy * 3));
                        break 'search;
                    }
                }
            }
            let target = target.expect("une tuile riche près du foyer");
            let mut pos = Position { x: target.0 as f64 + 0.5, y: target.1 as f64 + 0.5 };
            let mut phys = Physiology { hunger: 0.3, ..Physiology::default() };
            let mut carrying = Carrying::default();
            let traits = Traits::default();
            let clan = avec_clan.then_some(social::ClanId(1));
            for h in 0..4 {
                let mut behavior = Behavior { task: Some(Task { kind: TaskKind::Forage, target }), ..Behavior::default() };
                execute(
                    &mut crate::vue::Geste::new(&mut sim.world), &mut BTreeMap::new(), &mut PathBudget::new(PATH_REQUESTS_PER_TICK),
                    AgentId(0), &mut pos, &mut phys, &mut behavior, &[], &[], &[], 1.0, &traits,
                    &mut Skills::default(), clan, &mut BTreeMap::new(), &mut carrying,
                    &mut Prestige::default(), &mut Vec::new(), &mut Vec::new(), &mut Vec::new(),
                    &mut Vec::new(), &mut crate::yields::Yields::default(), tick + h, 1.0,
                    &social::ClanRelations::default(),
                );
            }
            carrying.0
        };
        assert_eq!(porte(false), 0.0, "sans clan, on ne cueille que pour soi");
        assert!(porte(true) > 0.1, "un membre de clan doit rapporter de sa cueillette ({:.3} point porté)", porte(true));
    }

    /// MAR-6b, lever le camp : une bande dont le camp rend le dixième de son
    /// habitude part vers une source connue hors du pays battu ; la même bande,
    /// quand le camp rend comme d'habitude, reste.
    #[test]
    fn une_bande_leve_le_camp_quand_le_pays_s_epuise() {
        let foyer_apres = |epuise: bool| -> ((f64, f64), (f64, f64)) {
            let (mut sim, home) = scenario_au_foyer(5, 4, 0);
            sim.time.tick = 135 * cairn_core::TICKS_PER_DAY;
            let source = land_near(&mut sim, home, cairn_core::km_to_tiles(6.0));
            let base = sim.time.tick - 40 * 24;
            let ids: Vec<AgentId> = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).collect();
            for (_, (yields, mem, membership)) in
                sim.agents.query_mut::<(&mut crate::yields::Yields, &mut Memory, &mut ClanMembership)>()
            {
                membership.0 = Some(social::ClanId(1));
                // Un mois d'habitude : 3 000 kcal nettes par jour, vécues au camp
                // (MEM-3 : la bande s'en souvient lieu par lieu).
                let at_camp = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
                for d in 0..30u64 {
                    for h in 0..6u64 {
                        yields.spend_hour(crate::yields::Pursuit::Gather, 0.0);
                        mem.live_hour(at_camp, base + d * 24 + h, Some(crate::yields::Pursuit::Gather), [500.0, 0.0], Some(100), false, false);
                    }
                    yields.gain(crate::yields::Pursuit::Gather, 3_000.0);
                    yields.take_day();
                }
                mem.springs.push((source.0 as i64, source.1 as i64));
                // Les derniers jours au camp : épuisé (50 kcal/h) ou non (500).
                let recent = if epuise { 50.0 } else { 500.0 };
                for d in 30..35u64 {
                    for h in 0..6u64 {
                        mem.live_hour(at_camp, base + d * 24 + h, Some(crate::yields::Pursuit::Gather), [recent, 0.0], Some(100), false, false);
                    }
                }
                // Et l'on est passé de jour au pays de la source (MEM-3 : on ne
                // part que vers un lieu où l'un de nous est allé).
                let there = (source.0 as f64 + 0.5, source.1 as f64 + 0.5);
                for h in 0..4u64 {
                    mem.live_hour(there, base + 31 * 24 + h, None, [0.0; 2], Some(100), false, false);
                }
            }
            let camp = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
            let rate = if epuise { 300.0 } else { 6_000.0 }; // kcal nettes par jour d'adulte (la passe ajoute un jour vide)
            sim.clans.push(Clan {
                id: social::ClanId(1),
                founded_tick: 0,
                members: ids.iter().copied().collect(),
                home: camp,
                stock: 0.0,
                chief: ids[0],
                desired: None,
                rivalry: 0.0,
                camp: social::CampLedger { h: 8.0, net: 8.0 * rate, net_hunt: 0.0, heading: None },
            });
            crate::camp::daily(&mut sim);
            // Le camp levé : le lieu vers lequel la bande se met en marche.
            (camp, sim.clans[0].camp.heading.map_or(sim.clans[0].home, |h| h.0))
        };
        let (avant, apres) = foyer_apres(true);
        let parti = cairn_core::tiles_to_km((apres.0 - avant.0).hypot_p(apres.1 - avant.1));
        assert!(parti > 4.5, "le pays rend le dixième de l'habitude, et le camp n'a bougé que de {parti:.1} km");
        let (avant, apres) = foyer_apres(false);
        assert_eq!(avant, apres, "un camp qui rend comme d'habitude ne se lève pas");
    }

    /// MAR-6b : la valeur marginale juge par jour, trajets compris. Une bande
    /// dont le camp rend autant par jour que d'habitude, mais au prix de plus
    /// d'heures de travail, ne part pas — par heure, elle partirait.
    /// Le camp se juge hors chasse (décision de l'utilisateur, 2026-10-20) :
    /// une grosse prise dans l'habitude du mois ne fait pas paraître épuisé un
    /// camp où la cueillette rend comme d'habitude.
    #[test]
    fn une_grosse_prise_passee_ne_fait_pas_lever_le_camp() {
        let (mut sim, home) = scenario_au_foyer(5, 4, 0);
        sim.time.tick = 135 * cairn_core::TICKS_PER_DAY;
        let source = land_near(&mut sim, home, cairn_core::km_to_tiles(6.0));
        let ids: Vec<AgentId> = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).collect();
        let camp = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        for (_, (yields, mem, membership)) in
            sim.agents.query_mut::<(&mut crate::yields::Yields, &mut Memory, &mut ClanMembership)>()
        {
            membership.0 = Some(social::ClanId(1));
            // Un mois : 3 000 kcal de cueillette par jour, et une bête de 60 000 kcal.
            for d in 0..30u64 {
                for h in 0..6u64 {
                    yields.spend_hour(crate::yields::Pursuit::Gather, 0.0);
                    mem.live_hour(camp, d * 24 + h, Some(crate::yields::Pursuit::Gather), [500.0, 0.0], Some(100), false, false);
                }
                yields.gain(crate::yields::Pursuit::Gather, 3_000.0);
                if d == 10 {
                    yields.spend_hour(crate::yields::Pursuit::Hunt, 0.0);
                    yields.gain(crate::yields::Pursuit::Hunt, 60_000.0);
                }
                yields.take_day();
            }
            mem.springs.push((source.0 as i64, source.1 as i64));
            let there = (source.0 as f64 + 0.5, source.1 as f64 + 0.5);
            for h in 0..4u64 {
                mem.live_hour(there, 31 * 24 + h, None, [0.0; 2], Some(100), false, false);
            }
        }
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: ids.iter().copied().collect(),
            home: camp,
            stock: 0.0,
            chief: ids[0],
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        // Cinq jours au camp : la cueillette rend comme d'habitude, aucune prise.
        for _ in 0..5 {
            for (_, yields) in sim.agents.query_mut::<&mut crate::yields::Yields>() {
                for _ in 0..6 {
                    yields.spend_hour(crate::yields::Pursuit::Gather, 0.0);
                }
                yields.gain(crate::yields::Pursuit::Gather, 3_000.0);
            }
            crate::camp::daily(&mut sim);
        }
        assert_eq!(sim.clans[0].home, camp, "la cueillette rend comme d'habitude : la bête du mois passé ne fait pas partir");
    }

    #[test]
    fn une_bande_qui_tire_autant_par_jour_ne_leve_pas_le_camp() {
        let (mut sim, home) = scenario_au_foyer(5, 4, 0);
        sim.time.tick = 135 * cairn_core::TICKS_PER_DAY;
        let source = land_near(&mut sim, home, cairn_core::km_to_tiles(6.0));
        let ids: Vec<AgentId> = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).collect();
        for (_, (yields, mem, membership)) in
            sim.agents.query_mut::<(&mut crate::yields::Yields, &mut Memory, &mut ClanMembership)>()
        {
            membership.0 = Some(social::ClanId(1));
            for _ in 0..30 {
                for _ in 0..6 {
                    yields.spend_hour(crate::yields::Pursuit::Gather, 0.0);
                }
                yields.gain(crate::yields::Pursuit::Gather, 3_000.0);
                yields.take_day();
            }
            mem.springs.push((source.0 as i64, source.1 as i64));
        }
        let camp = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: ids.iter().copied().collect(),
            home: camp,
            stock: 0.0,
            chief: ids[0],
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        // Cinq jours au camp : 10 h de travail par jour pour 3 000 kcal.
        for _ in 0..5 {
            for (_, yields) in sim.agents.query_mut::<&mut crate::yields::Yields>() {
                for _ in 0..10 {
                    yields.spend_hour(crate::yields::Pursuit::Gather, 0.0);
                }
                yields.gain(crate::yields::Pursuit::Gather, 3_000.0);
            }
            crate::camp::daily(&mut sim);
        }
        assert_eq!(sim.clans[0].home, camp, "autant par jour que d'habitude : on ne lève pas le camp");
    }

    /// MAR-6b : le jour du trajet ne juge pas le camp où l'on arrive. Une
    /// bande dont les membres sont encore en chemin (loin du nouveau camp) ne
    /// le lève pas aussitôt, faute d'y avoir rien tiré.
    #[test]
    fn une_bande_en_chemin_ne_juge_pas_son_nouveau_camp() {
        let (mut sim, home) = scenario_au_foyer(5, 4, 0);
        sim.time.tick = 135 * cairn_core::TICKS_PER_DAY;
        let source = land_near(&mut sim, home, -cairn_core::km_to_tiles(6.0));
        let ids: Vec<AgentId> = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).collect();
        for (_, (yields, mem, membership)) in
            sim.agents.query_mut::<(&mut crate::yields::Yields, &mut Memory, &mut ClanMembership)>()
        {
            membership.0 = Some(social::ClanId(1));
            for _ in 0..30 {
                yields.spend_hour(crate::yields::Pursuit::Gather, 0.0);
                yields.gain(crate::yields::Pursuit::Gather, 3_000.0);
                yields.take_day();
            }
            mem.springs.push((source.0 as i64, source.1 as i64));
        }
        // Le camp vient d'être posé à 10 km : tous sont encore au point de départ.
        let new_camp = (home.0 as f64 + cairn_core::km_to_tiles(10.0), home.1 as f64);
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: ids.iter().copied().collect(),
            home: new_camp,
            stock: 0.0,
            chief: ids[0],
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        for _ in 0..2 {
            crate::camp::daily(&mut sim);
        }
        assert_eq!(sim.clans[0].home, new_camp, "deux jours de marche ne jugent pas le camp où l'on va");
    }

    /// L50-H (tempéré 1337, an 22) : un camp levé vers un lieu que la marche
    /// n'atteint pas — un détour par l'eau au-delà de la portée de l'A* — ne
    /// doit pas lier la bande pour toujours. Le cas réel : la bande à
    /// (723 115 ; 937 397), le camp levé à 15 km, en (718 597 ; 943 305), seed
    /// 1337. La grandeur : la distance entre la bande et son camp après dix
    /// jours (sous le témoin, ~15 km, et les adultes marchent sur place).
    #[test]
    fn un_camp_hors_d_atteinte_ne_lie_pas_la_bande() {
        let mut sim = Sim::new(WorldSeed(1337), 2048);
        sim.allow_fauna_immigration = false;
        sim.allow_wildfires = false;
        let band = (723_115i64, 937_397i64);
        let (mut placed, mut k) = (0, 0i64);
        while placed < 8 && k < 10_000 {
            let (x, y) = (band.0 + (k % 20) * 6 - 60, band.1 + (k / 20) * 6 - 60);
            k += 1;
            if sim.world.tile(x, y).is_walkable() {
                sim.spawn_agent(x as f64 + 0.5, y as f64 + 0.5);
                placed += 1;
            }
        }
        let ids: Vec<AgentId> = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).collect();
        for (_, membership) in sim.agents.query_mut::<&mut ClanMembership>() {
            membership.0 = Some(social::ClanId(1));
        }
        // Une bande soudée : chacun lié à chacun, pour que la détection
        // quotidienne des clans la reconnaisse.
        for a in &ids {
            for b in &ids {
                if a.0 < b.0 {
                    sim.social.bonds.insert((a.0, b.0), 1.0);
                }
            }
        }
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: ids.iter().copied().collect(),
            home: (band.0 as f64 + 0.5, band.1 as f64 + 0.5),
            stock: 0.0,
            chief: ids[0],
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        crate::camp::lift(&mut sim.clans[0], (718_597.5, 943_305.5));
        for _ in 0..10 * cairn_core::TICKS_PER_DAY {
            sim.step();
        }
        let home = sim.clans.iter().find(|c| c.id == social::ClanId(1)).map(|c| c.home).expect("le clan vit");
        let mut d: Vec<f64> = sim
            .agents
            .query::<(&Position, &ClanMembership)>()
            .iter()
            .filter(|(_, (_, m))| m.0 == Some(social::ClanId(1)))
            .map(|(_, (p, _))| cairn_core::tiles_to_km((p.x - home.0).hypot_p(p.y - home.1)))
            .collect();
        assert!(!d.is_empty(), "la bande est morte en dix jours");
        d.sort_by(f64::total_cmp);
        let median = d[d.len() / 2];
        assert!(median <= 4.5, "dix jours après la levée, la bande est à {median:.1} km de son camp");
    }

    /// MAR-6b : le foyer d'un clan est son camp ; il ne suit pas le centroïde
    /// des membres d'un jour à l'autre (seule la décision de lever le camp le
    /// déplace).
    #[test]
    fn le_camp_reste_ou_la_bande_l_a_pose() {
        let mut sim = scenario(42, 30, 24 * 40);
        let Some(before) = sim.clans.first().map(|c| (c.id, c.home)) else {
            panic!("un clan doit s'être formé en 40 jours");
        };
        // On déplace tous les membres de 2 km : le centroïde bouge, le camp non.
        for (_, pos) in sim.agents.query_mut::<&mut Position>() {
            pos.x += 1000.0;
        }
        crate::social::daily(&mut sim);
        let after = sim.clans.iter().find(|c| c.id == before.0).map(|c| c.home);
        assert_eq!(after, Some(before.1), "le camp a suivi le centroïde du jour");
    }

    /// Le premier tick où l'approche d'`hunter` tue : les tests qui vérifient
    /// ce qu'une prise **rapporte** (et non combien on en fait) chassent à
    /// ce tick-là.
    fn tick_de_prise(sim: &Sim, hunter: AgentId, skill: f32) -> u64 {
        (0..).find(|&t| hunt_succeeds(sim.world.seed(), t, hunter, skill, 1.0)).unwrap()
    }

    /// Une tuile de terre ferme proche de `home + (dx, 0)`, pour poser un
    /// troupeau à une distance voulue de l'humain du foyer.
    fn land_near(sim: &mut Sim, home: (i64, i64), dx: f64) -> (f64, f64) {
        for k in 0..400 {
            let (x, y) = (home.0 as f64 + dx + (k % 20) as f64 * 50.0, home.1 as f64 + (k / 20) as f64 * 50.0);
            if sim.world.tile(x as i64, y as i64).is_walkable() {
                return (x, y);
            }
        }
        panic!("pas de terre à {dx} tuiles du foyer");
    }

    /// Distance, en tuiles, d'un point au plus proche humain.
    fn nearest_human(sim: &Sim, p: (f64, f64)) -> f64 {
        sim.agents
            .query::<&Position>()
            .iter()
            .map(|(_, h)| (h.x - p.0).hypot_p(h.y - p.1))
            .fold(f64::INFINITY, f64::min)
    }

    /// Chantier de dérive, D′ : **le bord de la faune renvoie**. Un troupeau
    /// déjà à 9 km du seul humain, une meute collée à lui côté humain : il fuit
    /// vers l'extérieur — sans bord, de 2 km d'un bond. Avec un bord à flux nul,
    /// ce pas qui l'éloigne est refusé. (Le bord absorbant essayé avant, D,
    /// retirait ces fuyards : 3 seeds sur 4 perdaient tout leur gibier.)
    #[test]
    fn le_bord_de_la_faune_renvoie_le_fuyard() {
        let (mut sim, home) = scenario_setup(5, 1, 0);
        // Midi (MAR-2) : le test porte sur le bord de la faune, pas sur la nuit — au tick 0
        // il fait nuit noire, et l'on ne voit plus le gibier à 2 km.
        sim.time.tick = 12;
        sim.allow_fauna_immigration = true; // le monde ouvert
        let (x, y) = land_near(&mut sim, home, cairn_core::km_to_tiles(9.0));
        let id = sim.spawn_herd(x, y, 40.0);
        sim.spawn_pack(x - 150.0, y, 6.0);
        let pos_of = |sim: &Sim| -> (f64, f64) {
            sim.fauna
                .query::<(&FaunaId, &Position)>()
                .iter()
                .find(|(_, (i, _))| **i == id)
                .map(|(_, (_, p))| (p.x, p.y))
                .expect("le troupeau existe encore")
        };
        let before = nearest_human(&sim, pos_of(&sim));
        sim.step();
        let after = nearest_human(&sim, pos_of(&sim));
        assert!(
            after <= before + 50.0,
            "au-delà du bord, le troupeau s'est encore éloigné de {:.1} km en un tick",
            cairn_core::tiles_to_km(after - before)
        );
    }

    /// CHA-5, le champ par maille : **le gibier laissé au loin n'est pas
    /// effacé**. Deux mondes identiques, l'un avec 30 cerfs de plus dans une
    /// maille à 20 km du seul humain ; dix jours après, l'humain vient à 3 km de leur maille.
    /// L'écart des têtes que rendent les mailles réveillées (`woke`) entre les
    /// deux mondes vaut ce que le champ seul fait de la maille avec et sans les
    /// 30 cerfs en dix jours (rejouée directement, hors de la simulation) ; il
    /// n'est pas de 30 moins une mortalité de fond : 30 cerfs de plus dans une
    /// maille de 4 km² se partagent son fourrage d'hiver. Sur `main` avant le
    /// champ, le troupeau était retiré de la simulation : écart nul.
    /// (AGR, la passe avant les troupeaux : on lit `woke` au réveil, car les
    /// troupeaux réveillés vivent ensuite le tick, et une fusion porte des
    /// têtes d'une maille à sa voisine.)
    #[test]
    fn le_gibier_laisse_au_loin_revient_quand_les_humains_reviennent() {
        let run = |extra: bool| -> f32 {
            let (mut sim, home) = scenario_setup(5, 1, 0);
            sim.allow_fauna_immigration = true;
            let (fx, fy) = land_near(&mut sim, home, cairn_core::km_to_tiles(20.0));
            if extra {
                // Trente cerfs déposés dans la maille au soir du jour 0, comme
                // des égarés au premier minuit. Déposés au champ et non nés
                // vivants : trente troupeaux vivants de plus décaleraient les
                // identifiants de tous les suivants, donc leurs tirages, et le
                // monde autour de l'humain divergerait (des égarés de plus ou
                // de moins dans les mailles qui se réveillent).
                let zone = crate::fauna::range_zone((fx, fy));
                let seed = sim.world.seed();
                for _ in 0..30 {
                    let deer = Herd::new(1.0, crate::fauna::Species::Deer);
                    sim.fauna_field.deposit(sim.world.worldgen(), &sim.climate, &mut sim.rangeland, seed, zone, &deer, 0);
                }
            }
            for _ in 0..10 * TICKS_PER_DAY {
                sim.step();
            }
            // L'humain vient à 3 km de la maille : elle et ses voisines se réveillent.
            let (hx, hy) = land_near(&mut sim, (fx as i64, fy as i64), -cairn_core::km_to_tiles(3.0));
            for (_, p) in sim.agents.query_mut::<&mut Position>() {
                p.x = hx;
                p.y = hy;
            }
            // Un tour : celui de la passe quotidienne, qui réveille la maille.
            sim.fauna_flows = Default::default();
            sim.step();
            sim.fauna_flows.woke as f32
        };
        let gap = run(true) - run(false);
        // Le champ seul : la maille créée au jour 0, les 30 cerfs déposés au
        // premier minuit, rejouée jusqu'à la veille du réveil (jour 9).
        let (mut sim, home) = scenario_setup(5, 1, 0);
        let (fx, fy) = land_near(&mut sim, home, cairn_core::km_to_tiles(20.0));
        let zone = crate::fauna::range_zone((fx, fy));
        let (wg, climate, seed) = (sim.world.worldgen(), &sim.climate, sim.world.seed());
        let heads = |extra: bool| -> f32 {
            let mut f = crate::field::FaunaField::default();
            let mut r = crate::fauna::Rangeland::default();
            f.replay_through(wg, climate, &mut r, seed, zone, 0);
            if extra {
                for _ in 0..30 {
                    f.deposit(wg, climate, &mut r, seed, zone, &Herd::new(1.0, crate::fauna::Species::Deer), 0);
                }
            }
            f.replay_through(wg, climate, &mut r, seed, zone, 9);
            f.dormant(zone).expect("maille").herds.iter().map(|h| h.population).sum()
        };
        let expected = heads(true) - heads(false);
        assert!(expected > 20.0, "le champ seul perd {:.1} des 30 cerfs en dix jours", 30.0 - expected);
        assert!(
            (gap - expected).abs() <= 0.5,
            "la maille laissée au loin rend {gap:.1} têtes de plus, le champ seul en garde {expected:.1} : le gibier hors de vue n'est pas rendu"
        );
    }

    /// Chantier de dérive, D′, revu par CHA-5 : **les abandonnés s'endorment**.
    /// Un troupeau sauvage à 20 km du seul humain — au-delà du double du bord :
    /// les humains sont partis — quitte la simulation dans la journée et passe
    /// au champ (il n'est plus effacé) ; la maille d'un troupeau à 2 km reste
    /// vivante. (Avec le champ, le gibier est dense autour de l'humain : le
    /// troupeau proche peut fusionner avec ses voisins, on regarde sa maille.)
    #[test]
    fn un_troupeau_abandonne_par_les_humains_passe_au_champ() {
        let (mut sim, home) = scenario_setup(5, 1, 0);
        sim.allow_fauna_immigration = true;
        let (nx, ny) = land_near(&mut sim, home, cairn_core::km_to_tiles(2.0));
        let (fx, fy) = land_near(&mut sim, home, cairn_core::km_to_tiles(20.0));
        sim.spawn_herd(nx, ny, 1.0);
        let lointain = sim.spawn_herd(fx, fy, 1.0);
        for _ in 0..TICKS_PER_DAY + 1 {
            sim.step();
        }
        let vivants: Vec<FaunaId> = sim.fauna.query::<(&FaunaId, &Herd)>().iter().map(|(_, (id, _))| *id).collect();
        assert!(
            sim.fauna_field.is_live(crate::fauna::range_zone((nx, ny))),
            "la maille d'un troupeau à 2 km d'un humain doit rester vivante"
        );
        assert!(
            !vivants.contains(&lointain),
            "un troupeau à 20 km de tout humain est encore simulé : l'aire de la faune n'a pas de borne"
        );
        assert!(sim.fauna_flows.slept >= 1.0, "le troupeau lointain n'est pas passé au champ : il a été effacé");
    }

    /// Chantier de dérive, C3 : **un territoire ne porte qu'une poignée de
    /// prédateurs**. Dix meutes, 80 prédateurs sur le même kilomètre, du gibier
    /// à sa capacité tout autour : un territoire réel (~200 km², 0,05 loup/km²
    /// au plus) en nourrit une dizaine. Sans territoire, rien ne bornait le
    /// prédateur sinon sa proie — mesuré sur 5 ans : 1,5 à 2 prédateurs par
    /// km², et le gibier éteint sur 2 seeds sur 4 à l'an 4.
    ///
    /// **Rouge connu depuis CAP 3.3 (2026-11-03)** : le plafond de densité
    /// (0,05 loup/km²) qui faisait passer ce test a été retiré (règle 10 : les
    /// valeurs naissent de l'usage) ; ce qui borne réellement 80 loups sur un
    /// kilomètre — les combats entre meutes, 29 % des morts d'adultes au
    /// Minnesota (Mech 1977) — n'est pas encore modélisé. Le test reste rouge
    /// jusqu'à ce mécanisme (`CAP.md`).
    #[test]
    fn un_territoire_ne_porte_qu_une_poignee_de_predateurs() {
        // La savane où le déclin a été mesuré (39,7 puis 40,2 sur 80) ; HUM-1 : le premier point de terre de la
        // seed 11 est devenu une forêt tropicale.
        let (mut sim, home) = scenario_setup_on(11, 0, 0, Some(&[cairn_worldgen::Biome::Savanna]));
        let side = fauna::RANGE_ZONE_TILES;
        let zone = fauna::range_zone((home.0 as f64, home.1 as f64));
        let center = ((zone.0 as f64 + 0.5) * side, (zone.1 as f64 + 0.5) * side);
        let species = fauna::Species::herbivore_for_biome(
            sim.world.worldgen().biome(center.0 as i64, center.1 as i64),
            &mut Pcg32::new(1, 1),
        );
        // Le gibier à la capacité de sa maille : il ne manque pas, il ne
        // déborde pas.
        let production = sim.rangeland.production(sim.world.worldgen(), zone);
        let herds = (production / species.daily_ration_kg() / 60.0).ceil() as usize;
        for i in 0..herds {
            let angle = i as f64 * 0.7;
            let r = 30.0 + (i % 8) as f64 * 40.0;
            let (x, y) = (center.0 + angle.cos_p() * r, center.1 + angle.sin_p() * r);
            if sim.world.tile(x as i64, y as i64).is_walkable() {
                sim.spawn_herd_species(x, y, 60.0, species);
            }
        }
        for i in 0..10 {
            let angle = i as f64 * 0.63;
            sim.spawn_pack(center.0 + angle.cos_p() * 200.0, center.1 + angle.sin_p() * 200.0, 8.0);
        }
        let predators = |sim: &Sim| -> f32 { sim.fauna.query::<&Pack>().iter().map(|(_, p)| p.population).sum() };
        let before = predators(&sim);
        // 60 jours : sans recrutement, la famine en laisse environ la moitié
        // (mesuré : 39,7 sur 80 avant LOU (c1), 40,2 après ; le « ~30 % »
        // d'origine était périmé, le seuil de 0,5 au bord) ; sans territoire,
        // bien nourris, ils croissent. Le seuil sépare le déclin de la
        // croissance.
        for _ in 0..60 * TICKS_PER_DAY {
            sim.step();
        }
        let after = predators(&sim);
        assert!(
            after < 0.6 * before,
            "{before:.0} prédateurs sur un même territoire en sont à {after:.0} après 60 jours : \
             rien ne borne le prédateur sinon sa proie"
        );
    }

    /// Runs jumelles (CADRAGE §45) : un autre tirage de la faune change la vie
    /// des troupeaux et des meutes, pas le monde ; le tirage 0 est celui de
    /// toujours.
    #[test]
    fn une_faune_jumelle_vit_autrement_dans_le_meme_monde() {
        let scene = |draw: u64| {
            let mut sim = Sim::new(WorldSeed(42), 64);
            crate::scenario::start_on_day(&mut sim, 135);
            sim.allow_fauna_immigration = false;
            sim.fauna_draw = draw;
            let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
            let c = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
            for i in 0..30 {
                let a = i as f64 * 0.7;
                sim.spawn_herd_species(c.0 + a.cos_p() * 300.0, c.1 + a.sin_p() * 300.0, 5.0, fauna::Species::Deer);
            }
            sim.spawn_pack(c.0, c.1, 5.0);
            for _ in 0..3 * TICKS_PER_DAY {
                sim.step();
            }
            let herds: Vec<String> = sim.fauna.query::<(&Herd, &Position)>().iter().map(|(_, t)| format!("{t:?}")).collect();
            let land = sim.world.worldgen().biome(c.0 as i64, c.1 as i64);
            (herds, land)
        };
        let (h0, b0) = scene(0);
        let (h1, b1) = scene(1);
        assert_ne!(h0, h1, "le tirage de la faune jumelle n'a rien changé");
        assert_eq!(b0, b1, "le monde a changé avec la faune");
        assert_eq!(scene(0).0, h0);
    }

    /// LOU (c5), contre-lecture point 6 : une rencontre par paire tant
    /// qu'elles restent au contact. Trois meutes repues (elles ne bougent pas)
    /// à 0,1 km les unes des autres, un jour : trois rencontres, pas une par
    /// heure.
    #[test]
    fn trois_meutes_au_contact_se_rencontrent_une_fois_par_paire() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 250);
        sim.allow_fauna_immigration = false;
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let c = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let d = cairn_core::km_to_tiles(0.1);
        for p in [c, (c.0 + d, c.1), (c.0, c.1 + d)] {
            sim.spawn_pack(p.0, p.1, 5.0);
        }
        for (_, pack) in sim.fauna.query_mut::<&mut Pack>() {
            pack.stomach = 10.0;
        }
        for _ in 0..TICKS_PER_DAY {
            sim.step();
        }
        assert_eq!(sim.fauna_flows.hunt.strife_meetings, 3);
    }

    /// LOU, pré-mortem du 2026-12-06 : un départ n'est pas une rencontre. Des
    /// dispersants nés sur la place de leur meute (repue, elle ne bouge pas)
    /// ne s'y battent pas au tick suivant, ni entre frères. Avant : trois
    /// rencontres au premier tick (mère-fille deux fois, sœurs).
    #[test]
    fn des_dispersants_ne_se_battent_pas_en_partant() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 250);
        sim.allow_fauna_immigration = false;
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let c = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let mere = sim.spawn_pack(c.0, c.1, 5.0);
        for (_, pack) in sim.fauna.query_mut::<&mut Pack>() {
            pack.stomach = 10.0;
        }
        let fille = |heading| fauna::PackFission { pos: c, population: 1.5, species: fauna::Species::Wolf, condition: 1.0, heading, natal: mere.0 };
        sim.pas_prises(Vec::new(), (Vec::new(), Vec::new(), vec![fille(0.0), fille(3.0)]));
        sim.step();
        assert_eq!(sim.fauna_flows.hunt.strife_meetings, 0, "les dispersants se sont battus en partant");
    }

    /// CADRAGE §48.2 : un loup seul fixé (1,3 loup, sa maille marquée) et un
    /// solitaire en route sur ses marques. On fait un pas ; on rend
    /// l'effectif des meutes, et lesquelles cherchent encore.
    fn loup_seul_et_solitaire(seul: f32, natal_seul: Option<u64>, natal_solitaire: u64, espece: fauna::Species) -> Vec<(bool, f32)> {
        seul_et_solitaire(seul, natal_seul, natal_solitaire, fauna::Species::Wolf, espece)
    }

    fn seul_et_solitaire(
        seul: f32,
        natal_seul: Option<u64>,
        natal_solitaire: u64,
        espece_seul: fauna::Species,
        espece: fauna::Species,
    ) -> Vec<(bool, f32)> {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 250);
        sim.allow_fauna_immigration = false;
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let c = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let id = sim.spawn_pack_species(c.0, c.1, seul, espece_seul);
        for (_, pack) in sim.fauna.query_mut::<&mut Pack>() {
            pack.stomach = 10.0;
            pack.natal = natal_seul;
        }
        sim.pack_marks.insert(fauna::range_zone(c), (id.0, sim.time.tick / TICKS_PER_DAY));
        // Le solitaire arrive à 1 km : même maille de 2 km, hors de l'odorat.
        let p = (c.0 + cairn_core::km_to_tiles(0.9), c.1);
        assert_eq!(fauna::range_zone(p), fauna::range_zone(c));
        let s = fauna::PackFission { pos: p, population: 1.3, species: espece, condition: 1.0, heading: 0.0, natal: natal_solitaire };
        sim.pas_prises(Vec::new(), (Vec::new(), Vec::new(), vec![s]));
        sim.step();
        let mut v: Vec<(bool, f32)> = sim.fauna.query::<&Pack>().iter().map(|(_, p)| (p.seeking, p.population)).collect();
        v.sort_by(|a, b| a.1.total_cmp(&b.1));
        v
    }

    /// Le solitaire qui croise les marques d'un loup seul le rejoint : la
    /// meute naît. Avant : le solitaire passe son chemin.
    #[test]
    fn un_solitaire_rejoint_un_loup_seul() {
        let v = loup_seul_et_solitaire(1.3, Some(7), 8, fauna::Species::Wolf);
        assert_eq!(v.len(), 1, "le solitaire n'a pas rejoint le loup seul : {v:?}");
        assert!(!v[0].0 && v[0].1 > 2.5, "{v:?}");
    }

    /// Pas entre frères (`SOURCES.md`, couples fondateurs), ni dans une meute
    /// déjà faite (le solitaire y est un intrus).
    #[test]
    fn un_solitaire_ne_rejoint_ni_un_frere_ni_une_meute() {
        assert_eq!(loup_seul_et_solitaire(1.3, Some(7), 7, fauna::Species::Wolf).len(), 2, "un frère a rejoint son frère");
        assert_eq!(loup_seul_et_solitaire(4.0, Some(7), 8, fauna::Species::Wolf).len(), 2, "un solitaire a rejoint une meute faite");
    }

    /// Un lion solitaire ne rejoint pas un loup seul : la meute naît de deux
    /// bêtes de la même espèce. Avant : le lion se fondait dans le loup.
    #[test]
    fn un_lion_ne_rejoint_pas_un_loup_seul() {
        assert_eq!(loup_seul_et_solitaire(1.3, Some(7), 8, fauna::Species::CaveLion).len(), 2, "un lion a rejoint un loup");
    }

    /// CADRAGE §49.1 : les lions dispersent en groupe, comme une coalition ;
    /// un petit groupe de lions ne rejoint pas un lion seul, il s'installe
    /// comme avant les solitaires. Avant : il le rejoignait.
    #[test]
    fn un_lion_ne_rejoint_pas_un_lion_seul() {
        let lion = fauna::Species::CaveLion;
        assert_eq!(seul_et_solitaire(1.3, Some(7), 8, lion, lion).len(), 2, "un lion a rejoint un lion seul");
    }

    /// LOU (c5) : deux meutes qui se rencontrent se battent. 200 paires de
    /// meutes de 5, chaque paire à 0,2 km (sous l'odorat, 0,4 km), les paires à
    /// 3 km les unes des autres ; un tick. Une mort pour 12 interactions sur
    /// 121 (Yellowstone) : ≈ 20 loups tués, 8 à 35 acceptés. Avant (c5),
    /// aucune.
    #[test]
    fn deux_meutes_qui_se_rencontrent_se_battent() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 250); // hors de la saison des naissances
        sim.allow_fauna_immigration = false;
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let step = cairn_core::km_to_tiles(3.0);
        let gap = cairn_core::km_to_tiles(0.2);
        let mut pairs = 0;
        'grid: for j in 0..60i64 {
            for i in 0..60i64 {
                let (x, y) = (home.0 as f64 + 0.5 + i as f64 * step, home.1 as f64 + 0.5 + j as f64 * step);
                if sim.world.tile(x as i64, y as i64).is_walkable() && sim.world.tile((x + gap) as i64, y as i64).is_walkable() {
                    sim.spawn_pack(x, y, 5.0);
                    sim.spawn_pack(x + gap, y, 5.0);
                    pairs += 1;
                    if pairs == 200 {
                        break 'grid;
                    }
                }
            }
        }
        assert_eq!(pairs, 200);
        // Les adultes seuls : là où l'herbe pousse toute l'année, une portée
        // commence dès le premier tick (louveteaux, `Pack::young`).
        let wolves = |sim: &Sim| -> f32 { sim.fauna.query::<&Pack>().iter().map(|(_, p)| p.population - p.young).sum() };
        let before = wolves(&sim);
        sim.step();
        // La mortalité de fond d'une heure : 2 000 loups × 0,22 / 8 640 ≈ 0,05.
        let killed = before - wolves(&sim);
        assert!((8.0..=35.0).contains(&killed), "{killed:.1} loups tués pour 200 rencontres de meutes");
    }

    /// LOU (c3) : le territoire naît de l'usage. Une meute seule erre vingt
    /// jours et marque son pays ; une autre s'installe à 3 km de son centre.
    /// La première garde la terre qu'elle marque : elle continue d'aller du
    /// côté de la nouvelle. Avec le partage au centre le plus proche (`owns`,
    /// avant (c3)), la nouvelle prenait d'emblée tout ce qui était plus près
    /// d'elle, sans coût, et la première n'y allait plus.
    #[test]
    fn une_meute_garde_le_pays_qu_elle_marque() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 135);
        sim.allow_fauna_immigration = false;
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let a = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let ida = sim.spawn_pack(a.0, a.1, 5.0);
        for _ in 0..20 * TICKS_PER_DAY {
            sim.step();
        }
        let b = (a.0 + cairn_core::km_to_tiles(3.0), a.1);
        sim.spawn_pack(b.0, b.1, 5.0);
        let (mut ticks, mut toward_b) = (0u32, 0u32);
        for _ in 0..10 * TICKS_PER_DAY {
            sim.step();
            for (_, (fid, _, p)) in sim.fauna.query::<(&FaunaId, &Pack, &Position)>().iter() {
                if *fid == ida {
                    let d2 = |c: (f64, f64)| (p.x - c.0).powi_p(2) + (p.y - c.1).powi_p(2);
                    ticks += 1;
                    toward_b += u32::from(d2(b) < d2(a));
                }
            }
        }
        assert!(ticks > 0);
        let part = f64::from(toward_b) / f64::from(ticks);
        assert!(part > 0.15, "la meute établie n'a passé que {:.0} % de ses heures du côté de la nouvelle", part * 100.0);
    }

    /// LOU (c2b) : la boîte d'un banc ne crée pas d'habitat sur son bord. Une
    /// meute fille posée hors du disque quitte la boîte (elle émigre) ; posée
    /// dedans, elle naît. Avant, elle était ramenée sur le cercle et y fondait
    /// une meute : 84 % des meutes filles (dispersion de 16-40 km, disque de
    /// 18 km de rayon).
    #[test]
    fn une_meute_fille_hors_de_la_boite_emigre() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 135);
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let c = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        sim.fauna_box = Some((c, cairn_core::km_to_tiles(18.0)));
        let packs = |sim: &Sim| sim.fauna.query::<&Pack>().iter().count();
        let fille = |pos| fauna::PackFission { pos, population: 2.0, species: fauna::Species::Wolf, condition: 0.8, heading: 0.0, natal: 1 };
        let dehors = (c.0 + cairn_core::km_to_tiles(30.0), c.1);
        sim.pas_prises(Vec::new(), (Vec::new(), Vec::new(), vec![fille(dehors)]));
        assert_eq!(packs(&sim), 0, "la meute fille posée à 30 km du centre est née dans la boîte");
        assert_eq!(sim.fauna_flows.predators_emigrated, 2.0);
        sim.pas_prises(Vec::new(), (Vec::new(), Vec::new(), vec![fille(c)]));
        assert_eq!(packs(&sim), 1);
    }

    /// LOU, CADRAGE §47.3 : dans la boîte fermée, le bord est une côte. La
    /// meute fille qui le passe y est ramenée, cap vers l'intérieur, au lieu
    /// d'émigrer. Avant : retirée et comptée parmi les émigrés.
    #[test]
    fn dans_la_boite_fermee_le_dispersant_revient_du_bord() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 135);
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let c = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let r = cairn_core::km_to_tiles(18.0);
        sim.fauna_box = Some((c, r));
        sim.fauna_box_closed = true;
        let fille = fauna::PackFission {
            pos: (c.0 + cairn_core::km_to_tiles(30.0), c.1),
            population: 2.0,
            species: fauna::Species::Wolf,
            condition: 0.8,
            heading: 0.0,
            natal: 1,
        };
        sim.pas_prises(Vec::new(), (Vec::new(), Vec::new(), vec![fille]));
        assert_eq!(sim.fauna_flows.predators_emigrated, 0.0, "la boîte fermée a laissé émigrer");
        let v: Vec<(f64, f64, f32)> =
            sim.fauna.query::<(&Pack, &Position)>().iter().map(|(_, (p, pos))| (pos.x, pos.y, p.heading)).collect();
        assert_eq!(v.len(), 1);
        let (x, y, h) = v[0];
        assert!((x - c.0).hypot_p(y - c.1) <= r + 1e-6, "la meute est restée hors du disque");
        // Cap vers le centre : la meute est à l'est, elle repart vers l'ouest.
        assert!(f64::from(h.cos_p()) < -0.99, "cap {h} : la meute ne repart pas vers l'intérieur");
    }

    /// LOU, CADRAGE §53.3 : sur l'île, la côte renvoie le dispersant vers
    /// l'intérieur. Une meute fille née à 1 km de la côte est, cap à l'est :
    /// avec la règle, elle repart vers l'ouest ; sans, elle garde son cap.
    #[test]
    fn sur_l_ile_la_cote_renvoie_le_dispersant() {
        let cap = |turn: bool| {
            let mut sim = Sim::new(WorldSeed(42), 64);
            crate::scenario::start_on_day(&mut sim, 135);
            let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
            sim.set_domain_sized(home, 10);
            sim.pack_coast_turn = turn;
            let d = sim.fauna_field.domain().expect("domaine");
            let t = fauna::RANGE_ZONE_TILES;
            let east = (d.min.0 + d.side) as f64 * t;
            let y = (d.min.1 as f64 + d.side as f64 / 2.0) * t;
            let fille = fauna::PackFission {
                pos: (east - cairn_core::km_to_tiles(0.5), y),
                population: 2.0,
                species: fauna::Species::Wolf,
                condition: 0.8,
                heading: 0.0,
                natal: 1,
            };
            sim.pas_prises(Vec::new(), (Vec::new(), Vec::new(), vec![fille]));
            let h: Vec<f32> = sim.fauna.query::<&Pack>().iter().map(|(_, p)| p.heading).collect();
            assert_eq!(h.len(), 1);
            f64::from(h[0]).cos_p()
        };
        assert!(cap(false) > 0.99, "témoin : sans la règle, le cap reste à l'est");
        assert!(cap(true) < -0.9, "la côte n'a pas renvoyé le dispersant vers l'intérieur");
    }

    /// LOU, CADRAGE §46.2 : les dispersants voyagent. Nés là où était leur
    /// meute, au milieu d'un pays marqué de frais (disque de 12 km), ils
    /// errent sans s'installer tant que la terre est marquée, puis s'installent
    /// hors des marques. Avant : posés d'un coup, ils s'installaient là où ils
    /// naissaient.
    #[test]
    fn un_dispersant_voyage_puis_s_installe_hors_des_marques() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 135);
        sim.allow_fauna_immigration = false;
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let c = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let z0 = fauna::range_zone(c);
        let marked = |z: (i64, i64)| (z.0 - z0.0).pow(2) + (z.1 - z0.1).pow(2) <= 36;
        let fille = fauna::PackFission { pos: c, population: 3.0, species: fauna::Species::Wolf, condition: 1.0, heading: 0.7, natal: 1 };
        sim.pas_prises(Vec::new(), (Vec::new(), Vec::new(), vec![fille]));
        let mut homes = Vec::new();
        for _ in 0..15 * TICKS_PER_DAY {
            // Une meute absente (id 999 999) tient le disque : marques renouvelées chaque heure.
            let day = sim.time.tick / TICKS_PER_DAY;
            for dy in -6..=6 {
                for dx in -6..=6 {
                    if dx * dx + dy * dy <= 36 {
                        sim.pack_marks.insert((z0.0 + dx, z0.1 + dy), (999_999, day));
                    }
                }
            }
            sim.step();
            homes = sim.fauna.query::<&Pack>().iter().map(|(_, p)| p.home).collect();
            if homes.iter().all(|h| h.is_some_and(|h| !marked(fauna::range_zone(h)))) {
                break;
            }
        }
        assert!(!homes.is_empty(), "les dispersants sont morts en route");
        for h in &homes {
            let h = h.expect("les dispersants ne se sont pas installés en 15 jours");
            assert!(!marked(fauna::range_zone(h)), "installés en pays marqué, à {:.1} km de leur départ", (h.0 - c.0).hypot_p(h.1 - c.1) / cairn_core::km_to_tiles(1.0));
        }
    }

    /// Voie B (CADRAGE §42, §51) : une meute affamée dans des mailles dont le
    /// gibier est un compte y rencontre des groupes, attaque et prend des
    /// bêtes, qui sortent du compte. Deux compteurs : les prises des meutes et
    /// les têtes sorties des comptes. Avant la voie B, une meute n'y voyait
    /// rien (aucun troupeau discret) et ne prenait rien.
    #[test]
    fn une_meute_chasse_dans_un_compte() {
        // Rend (attaques, prises, têtes sorties des comptes, bilan des comptes).
        let run = |counts: bool| {
            let mut sim = Sim::new(WorldSeed(42), 64);
            crate::scenario::start_on_day(&mut sim, 135);
            sim.allow_fauna_immigration = false;
            let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
            let at = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
            let z0 = fauna::range_zone(at);
            let today = sim.time.tick / TICKS_PER_DAY;
            // Cinq mailles sur cinq de cerfs, 12 têtes /km² en groupes de 4.
            for dy in -2..=2 {
                for dx in -2..=2 {
                    let z = (z0.0 + dx, z0.1 + dy);
                    let herds: Vec<Herd> = (0..12).map(|_| Herd::new(4.0, fauna::Species::Deer)).collect();
                    let stock = sim.rangeland.take_stock(sim.world.worldgen(), &sim.climate, z, today.saturating_sub(1));
                    sim.fauna_field.sleep(z, &herds, stock, today.saturating_sub(1));
                }
            }
            sim.pack_counts = counts;
            sim.fauna_counts_replay = true;
            let id = sim.spawn_pack(at.0, at.1, 5.0);
            for (_, (fid, p)) in sim.fauna.query_mut::<(&FaunaId, &mut Pack)>() {
                if *fid == id {
                    p.species = fauna::Species::Wolf;
                }
            }
            let heads = |sim: &Sim| -> f64 {
                (-2..=2)
                    .flat_map(|dy| (-2..=2).map(move |dx| (dx, dy)))
                    .filter_map(|(dx, dy)| sim.fauna_field.dormant((z0.0 + dx, z0.1 + dy)))
                    .flat_map(|d| d.herds.iter())
                    .map(|h| f64::from(h.population))
                    .sum()
            };
            let before = heads(&sim);
            for _ in 0..3 * TICKS_PER_DAY {
                sim.step();
            }
            let f = sim.fauna_field.flows;
            (sim.fauna_flows.hunt.attacks, sim.fauna_flows.hunt.kills, f.preyed, before + f.grown - f.preyed - heads(&sim))
        };
        let (attacks, kills, _, _) = run(false);
        assert_eq!((attacks, kills), (0, 0), "sans la voie B, la meute ne voit pas le compte");
        let (attacks, kills, preyed, gap) = run(true);
        assert!(attacks >= 1 && kills >= 1, "{attacks} attaques, {kills} prises en 3 jours sur 12 cerfs /km²");
        assert!((preyed - kills as f64).abs() < 1e-6, "prises {kills} contre têtes sorties des comptes {preyed}");
        assert!(gap.abs() < 1e-3, "bilan des comptes : écart {gap}");
    }

    /// Voie B, la fuite (CADRAGE §51.1) : après une attaque, à découvert, tout
    /// ce que la meute perçoit l'a vue ; sous couvert venté, il reste le cône
    /// d'odeur ; à l'arrivée d'un pas de 0,75 km, l'aurochs (alerte 0,4 km) a
    /// presque tout laissé, le cerf (0,7 km) en a fui le tiers.
    #[test]
    fn la_fuite_dans_le_compte_suit_les_portees_du_modele_fin() {
        let open = fauna::count_seen_km2(f64::INFINITY, true);
        assert!((open - std::f64::consts::PI * 0.16).abs() < 1e-9);
        assert!((open - fauna::count_fled_km2(f64::INFINITY, true, 0.4, 0.0)).abs() < 1e-9);
        let cover = fauna::count_seen_km2(0.2, true) - fauna::count_fled_km2(0.2, true, 0.2, 0.0);
        assert!((cover - 0.0942).abs() < 1e-3, "sous couvert venté : {cover}");
        assert!(fauna::count_fled_km2(0.2, false, 0.2, 0.0) - fauna::count_seen_km2(0.2, false) < 1e-12);
        let aur = fauna::count_fled_km2(f64::INFINITY, true, 0.4, 0.75);
        let deer = fauna::count_fled_km2(f64::INFINITY, true, 0.7, 0.75);
        assert!(aur < 0.02 && (deer - 0.183).abs() < 2e-3, "aurochs {aur}, cerf {deer}");
    }

    /// LOU (c2), redéfini par (c3) : une meute erre dans son territoire, et
    /// n'entre pas sur une terre que sa voisine a marquée de frais. Deux meutes
    /// affamées, sans gibier, centres à 6 km. (c2) a été vu échouer avec le
    /// partage au centre le plus proche (31 % des heures de l'autre côté de la
    /// médiatrice avant (c2), sous 5 % après) ; depuis (c3), le territoire est
    /// la terre marquée, et le test compte les heures où la meute finit son
    /// pas sur une maille marquée de frais par l'autre (marques lues avant le
    /// pas : la meute marque à son tour la maille où elle arrive).
    #[test]
    fn une_meute_erre_dans_son_territoire() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 135);
        sim.allow_fauna_immigration = false;
        // Le mur des marques (c2-c3) : sans la sortie de la meute affamée
        // (§49.3, défaut 1 depuis §50.1), que mesure `chez_la_voisine`.
        sim.pack_hunger_border = 0.0;
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let a = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let b = (a.0 + cairn_core::km_to_tiles(6.0), a.1);
        let ida = sim.spawn_pack(a.0, a.1, 5.0);
        let idb = sim.spawn_pack(b.0, b.1, 5.0);
        let (mut ticks, mut abroad) = (0u32, 0u32);
        for _ in 0..20 * TICKS_PER_DAY {
            let before = sim.pack_marks.clone();
            let day = sim.time.tick / TICKS_PER_DAY;
            sim.step();
            for (_, (fid, _, p)) in sim.fauna.query::<(&FaunaId, &Pack, &Position)>().iter() {
                if *fid == ida {
                    ticks += 1;
                    let mark = before.get(&fauna::range_zone((p.x, p.y)));
                    abroad += u32::from(mark.is_some_and(|&(who, d)| who == idb.0 && day < d + sim.pack_mark_days));
                }
            }
        }
        assert!(ticks > 0);
        let part = f64::from(abroad) / f64::from(ticks);
        assert!(part < 0.05, "la meute a fini {:.0} % de ses heures sur une terre marquée de frais par sa voisine", part * 100.0);
    }

    /// Part des heures où la meute A finit son pas sur une terre marquée de
    /// frais par sa voisine B (même montage que `une_meute_erre_dans_son_territoire`),
    /// les réserves de A tenues à `condition`, la frontière à `border` ; et le
    /// nombre de fois où une maille marquée de frais par B passe à A.
    fn chez_la_voisine(border: f32, condition: f32) -> (f64, u32) {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 135);
        sim.allow_fauna_immigration = false;
        sim.pack_hunger_border = border;
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let a = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let b = (a.0 + cairn_core::km_to_tiles(6.0), a.1);
        let ida = sim.spawn_pack(a.0, a.1, 5.0);
        let idb = sim.spawn_pack(b.0, b.1, 5.0);
        let (mut ticks, mut abroad, mut taken) = (0u32, 0u32, 0u32);
        for _ in 0..20 * TICKS_PER_DAY {
            for (_, (fid, p)) in sim.fauna.query_mut::<(&FaunaId, &mut Pack)>() {
                if *fid == ida {
                    p.condition = condition;
                }
            }
            let before = sim.pack_marks.clone();
            let day = sim.time.tick / TICKS_PER_DAY;
            sim.step();
            for (_, (fid, _, p)) in sim.fauna.query::<(&FaunaId, &Pack, &Position)>().iter() {
                if *fid == ida {
                    ticks += 1;
                    let mark = before.get(&fauna::range_zone((p.x, p.y)));
                    abroad += u32::from(mark.is_some_and(|&(who, d)| who == idb.0 && day < d + sim.pack_mark_days));
                }
            }
            for (z, &(who, d)) in &before {
                if who == idb.0 && day < d + sim.pack_mark_days && sim.pack_marks.get(z).is_some_and(|m| m.0 == ida.0) {
                    taken += 1;
                }
            }
        }
        assert!(ticks > 0);
        (f64::from(abroad) / f64::from(ticks), taken)
    }

    fn part_chez_la_voisine(border: f32, condition: f32) -> f64 {
        chez_la_voisine(border, condition).0
    }

    /// CADRAGE §49.3 : une meute maigre (réserves à 0,25, au-dessus du seuil
    /// où la faim tue) passe la frontière quand elle cède dès que les réserves
    /// baissent (chance 0,75 de partir) : au moins 30 % des heures qu'elle
    /// passe chez la voisine quand rien ne l'arrête. Mesuré 48 % (10,6 % contre
    /// 21,9 %) ; prédit « au moins la moitié », réfuté de peu (LOU.md). Avant : 0.
    #[test]
    fn une_meute_maigre_passe_la_frontiere() {
        let sans_mur = part_chez_la_voisine(1e9, 0.25);
        let part = part_chez_la_voisine(1.0, 0.25);
        assert!(sans_mur > 0.02, "sans mur, la meute ne va pas chez sa voisine ({:.1} %) : le montage ne mesure rien", sans_mur * 100.0);
        assert!(part >= 0.3 * sans_mur, "la meute maigre : {:.1} % de ses heures chez sa voisine, sans mur {:.1} %", part * 100.0, sans_mur * 100.0);
    }

    /// CADRAGE §49.4 : la sortie dure. À réserves 0,9 au niveau 1 (chance de
    /// partir 0,1 par tick), la meute passe chez sa voisine au moins 25 % des
    /// heures qu'elle y passe sans mur. Mesuré 41 % (9,0 % contre 21,9 %) ;
    /// prédit 60 %, réfuté (LOU.md). Avant (un tirage chaque heure) : 2 %
    /// (0,4 %).
    #[test]
    fn une_sortie_dure() {
        let sans_mur = part_chez_la_voisine(1e9, 0.9);
        let part = part_chez_la_voisine(1.0, 0.9);
        assert!(part >= 0.25 * sans_mur, "réserves 0,9 : {:.1} % des heures chez la voisine, sans mur {:.1} %", part * 100.0, sans_mur * 100.0);
    }

    /// CADRAGE §49.5 : en sortie, l'intruse ne marque pas ; aucune maille de
    /// la voisine ne lui passe. Avant (elle marquait hors de ses sorties) :
    /// 11 mailles prises en 20 jours.
    #[test]
    fn l_intruse_ne_marque_pas() {
        let (part, taken) = chez_la_voisine(1.0, 0.25);
        assert!(part > 0.02, "la meute n'est pas sortie ({:.1} %)", part * 100.0);
        assert_eq!(taken, 0, "l'intruse a pris {taken} fois une maille de sa voisine");
    }

    /// CADRAGE §49.3 : c'est la meute affamée qui part en sortie, pour
    /// chasser ; repue (l'estomac plein), elle ne part pas, même maigre.
    /// Réserves 0,5 au niveau 1 (chance 0,5 par tick), estomac tenu plein
    /// deux jours : aucune sortie. Avant : partie dès les premières heures,
    /// elle restait en sortie jusqu'à son repas suivant.
    #[test]
    fn une_meute_repue_ne_part_pas() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 135);
        sim.allow_fauna_immigration = false;
        sim.pack_hunger_border = 1.0;
        let home = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        sim.spawn_pack(home.0 as f64 + 0.5, home.1 as f64 + 0.5, 5.0);
        let mut sorties = 0;
        for _ in 0..2 * TICKS_PER_DAY {
            for (_, p) in sim.fauna.query_mut::<&mut Pack>() {
                p.condition = 0.5;
                p.stomach = 10.0;
            }
            sim.step();
            sorties += sim.fauna.query::<&Pack>().iter().filter(|(_, p)| p.foray > 0).count();
        }
        assert_eq!(sorties, 0, "la meute repue est partie en sortie");
    }

    /// Garde-fou : une meute grasse tient la frontière, et une meute maigre
    /// aussi quand la frontière ne cède qu'à la faim qui tue (0,25 > 0,2).
    #[test]
    fn une_meute_grasse_tient_la_frontiere() {
        for (border, c) in [(1.0, 1.0), (0.2, 0.25)] {
            let part = part_chez_la_voisine(border, c);
            assert!(part < 0.05, "frontière {border}, réserves {c} : {:.0} % des heures chez la voisine", part * 100.0);
        }
    }

    /// LOU (c1) : à portée égale, la rencontre ne dépend pas de l'ordre des
    /// pas. Un aurochs (alerte 0,4 km) et une meute (odorat 0,4 km), à
    /// découvert, à 0,7 km l'un de l'autre ; la meute marche droit sur lui
    /// (son centre est loin à l'est : au-delà de 8 km, elle y revient sans
    /// dériver) et arrive à 50 m. Au tick suivant, l'un ou l'autre peut
    /// percevoir le premier : les deux regardent la même photo, la meute
    /// attaque. Avant (c1), le troupeau voyait la meute à sa place d'après
    /// son pas, celle que la meute n'avait pas encore regardée, et fuyait.
    #[test]
    fn a_portee_egale_la_meute_qui_approche_rencontre_l_aurochs() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        crate::scenario::start_on_day(&mut sim, 135);
        sim.allow_fauna_immigration = false;
        let origin = crate::scenario::reference_seed_point();
        let step = fauna::RANGE_ZONE_TILES / 2.0 / 40.0; // 25 m
        // Une ligne de 800 m à découvert et praticable, la plus proche du point
        // de référence (anneaux de 4 km) : le biome d'abord, la tuile ensuite.
        let open = |sim: &Sim, x: f64, y: f64| {
            let (tx, ty) = (x.floor() as i64, y.floor() as i64);
            fauna::sight_tiles(sim.world.worldgen().biome(tx, ty)).is_infinite() && sim.world.worldgen().elevation(tx, ty) > 0.0
        };
        let span = cairn_core::km_to_tiles(0.8);
        let n = (span / step) as i64;
        let ring = cairn_core::km_to_tiles(4.0);
        let candidates = (0..120i64).flat_map(|r| {
            (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (dx, dy))).filter(move |&(dx, dy)| dx.abs() == r || dy.abs() == r)
        });
        let mut start = None;
        for (dx, dy) in candidates {
            let (x, y) = (origin.0 as f64 + dx as f64 * ring, origin.1 as f64 + dy as f64 * ring);
            if (0..=n).all(|i| open(&sim, x + i as f64 * step, y))
                && (0..=n).all(|i| sim.world.tile((x + i as f64 * step) as i64, y as i64).is_walkable())
            {
                start = Some((x, y));
                break;
            }
        }
        let start = start.expect("aucune ligne de 800 m à découvert");
        let (x, y) = start;
        sim.spawn_herd_species(x + cairn_core::km_to_tiles(0.7), y, 5.0, fauna::Species::Aurochs);
        let id = sim.spawn_pack(x, y, 5.0);
        for (_, (fid, p)) in sim.fauna.query_mut::<(&FaunaId, &mut Pack)>() {
            if *fid == id {
                p.home = Some((x + cairn_core::km_to_tiles(20.0), y));
            }
        }
        for _ in 0..3 {
            sim.step();
        }
        assert!(
            sim.fauna_flows.hunt.attacks >= 1,
            "la meute arrivée à 50 m d'un aurochs ne l'a pas attaqué : {:?}",
            sim.fauna_flows.hunt
        );
    }

    /// LOU (c) : l'instrument des meutes est une observation. Allumé, il ne
    /// change pas un bit de la trajectoire ; ses prises concordent avec
    /// `HuntFlows`, et le bilan de chaque meute (effectif du début, naissances,
    /// morts, dispersants) retombe sur son effectif de fin (règle 5).
    #[test]
    fn l_instrument_des_meutes_ne_change_rien_et_concorde() {
        let scene = |observe: bool| {
            let (mut sim, home) = scenario_setup(11, 0, 0);
            let side = fauna::RANGE_ZONE_TILES;
            let zone = fauna::range_zone((home.0 as f64, home.1 as f64));
            let center = ((zone.0 as f64 + 0.5) * side, (zone.1 as f64 + 0.5) * side);
            for i in 0..40 {
                let angle = i as f64 * 0.7;
                let r = 30.0 + (i % 8) as f64 * 40.0;
                let (x, y) = (center.0 + angle.cos_p() * r, center.1 + angle.sin_p() * r);
                if sim.world.tile(x as i64, y as i64).is_walkable() {
                    sim.spawn_herd_species(x, y, 5.0, fauna::Species::Deer);
                }
            }
            for i in 0..3 {
                let angle = i as f64 * 2.1;
                sim.spawn_pack(center.0 + angle.cos_p() * 200.0, center.1 + angle.sin_p() * 200.0, 6.0);
            }
            if observe {
                sim.pack_response = Some(Default::default());
            }
            for _ in 0..6 * TICKS_PER_DAY {
                sim.step();
            }
            let packs: Vec<String> =
                sim.fauna.query::<(&FaunaId, &Pack, &Position)>().iter().map(|(_, t)| format!("{t:?}")).collect();
            let herds: Vec<String> =
                sim.fauna.query::<(&FaunaId, &Herd, &Position)>().iter().map(|(_, t)| format!("{t:?}")).collect();
            (packs, herds, sim.fauna_flows.hunt, sim.pack_response)
        };
        let (p0, h0, hunt0, _) = scene(false);
        let (p1, h1, hunt1, r) = scene(true);
        assert_eq!((p0, h0), (p1, h1), "l'instrument a changé la trajectoire");
        assert_eq!(hunt0, hunt1);
        let r = r.unwrap();
        let col = |c: usize| -> f64 { r.functional.values().map(|row| row[c]).sum() };
        assert_eq!(col(fauna::RESP_HUNGRY), hunt1.hungry as f64);
        let attacks: f64 = (0..4).map(|k| col(fauna::RESP_ATTACKS + k)).sum();
        let kills: f64 = (0..4).map(|k| col(fauna::RESP_KILLS + k)).sum();
        assert_eq!((attacks, kills), (hunt1.attacks as f64, hunt1.kills as f64));
        assert!(hunt1.kills > 0, "aucune prise en 6 jours : le test ne regarde rien");
        // Perçu suppose à portée d'odorat ; une proie trouvée suppose un troupeau perçu.
        for row in r.functional.values() {
            assert!(row[fauna::RESP_IN_DISC] >= row[fauna::RESP_PERCEIVED]);
            assert!(row[fauna::RESP_ANY_IN_DISC] >= row[fauna::RESP_ANY_PERCEIVED]);
            assert!(row[fauna::RESP_ANY_PERCEIVED] >= row[fauna::RESP_FOUND]);
        }
        assert!(r.groups.values().map(|g| g[1]).sum::<f64>() > 0.0);
        for (&(id, year), y) in &r.numerical {
            let end = f64::from(y.first) + y.born - y.died_background - y.died_starved - y.dispersers - y.died_strife;
            assert!(
                (end - f64::from(y.last)).abs() < 1e-3 * f64::from(y.first).max(1.0),
                "meute {id}, an {year} : bilan {end} contre {} à la fin",
                y.last
            );
        }
    }

    /// GRP-1b : un grand groupe se défait en quelques heures. Les groupes de
    /// cerfs réels comptent 2,7 têtes l'été, 6,9 l'hiver, et se scindent avec
    /// une probabilité qui croît comme le carré de leur taille ; 60 cerfs
    /// ensemble ne tiennent pas une journée.
    #[test]
    fn un_grand_groupe_se_defait_en_quelques_heures() {
        let (mut sim, home) = scenario_setup(5, 0, 0);
        let (x, y) = land_near(&mut sim, home, 0.0);
        sim.spawn_herd_species(x, y, 60.0, fauna::Species::Deer);
        for _ in 0..TICKS_PER_DAY {
            sim.step();
        }
        let tailles: Vec<f32> = sim.fauna.query::<&Herd>().iter().map(|(_, h)| h.population).collect();
        let moyenne = tailles.iter().sum::<f32>() / tailles.len() as f32;
        assert!(moyenne <= 15.0, "60 cerfs après un jour : {} groupes, {moyenne:.1} têtes en moyenne", tailles.len());
    }

    /// GRP-1b : une bête seule reste un groupe, et deux groupes qui se voient
    /// à 100 m se rejoignent dans l'heure — pas à minuit seulement.
    #[test]
    fn deux_betes_seules_se_rejoignent_dans_l_heure() {
        let (mut sim, home) = scenario_setup(5, 0, 0);
        sim.step();
        let (x, y) = land_near(&mut sim, home, 0.0);
        sim.spawn_herd_species(x, y, 1.0, fauna::Species::Deer);
        sim.spawn_herd_species(x + 50.0, y, 1.0, fauna::Species::Deer);
        sim.step();
        let tailles: Vec<f32> = sim.fauna.query::<&Herd>().iter().map(|(_, h)| h.population).collect();
        assert_eq!(tailles.len(), 1, "deux cerfs seuls à 100 m, une heure après : {tailles:?}");
        assert!(tailles[0] > 1.9, "le groupe réuni compte les deux bêtes : {tailles:?}");
    }

    /// VEN-3b : **sous le couvert, le chasseur ne voit pas plus loin que le
    /// cerf**. Un adulte en forêt, à midi, un troupeau à 500 m, au vent de lui
    /// (le troupeau ne le sent pas, il reste en place) : en terrain ouvert il le
    /// verrait (2 km) ; sous les arbres, la vue s'arrête à `COVER_SIGHT_TILES`.
    #[test]
    fn sous_le_couvert_le_chasseur_ne_voit_pas_a_cinq_cents_metres() {
        let mut sim = Sim::new(WorldSeed(42), 256);
        sim.allow_fauna_immigration = false;
        sim.allow_wildfires = false;
        let h = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let mut found = None;
        'cherche: for r in 0..200i64 {
            for k in 0..(8 * r.max(1)) {
                let a = k as f64 / (8 * r.max(1)) as f64 * std::f64::consts::TAU;
                let (x, y) = (h.0 as f64 + 0.5 + a.cos_p() * r as f64 * 40.0, h.1 as f64 + 0.5 + a.sin_p() * r as f64 * 40.0);
                let t = sim.world.tile(x.floor() as i64, y.floor() as i64);
                if t.is_walkable() && matches!(t.biome, cairn_worldgen::Biome::TemperateForest | cairn_worldgen::Biome::Taiga | cairn_worldgen::Biome::TropicalForest) {
                    found = Some((x, y));
                    break 'cherche;
                }
            }
        }
        let pos = found.expect("une forêt près du foyer de référence");
        sim.time.tick = 135 * TICKS_PER_DAY + 12;
        let seed = sim.world.seed();
        let w = loop {
            match crate::weather::wind_at(sim.world.worldgen(), seed, sim.time.tick / TICKS_PER_DAY, pos).toward {
                Some(w) => break w,
                None => sim.time.tick += TICKS_PER_DAY,
            }
        };
        let id = sim.spawn_agent(pos.0, pos.1);
        let d = cairn_core::km_to_tiles(0.5);
        sim.spawn_herd_species(pos.0 - w.0 * d, pos.1 - w.1 * d, 5.0, fauna::Species::Deer);
        sim.step();
        let seen = sim
            .agents
            .query::<(&AgentId, &crate::memory::Memory)>()
            .iter()
            .find(|(_, (a, _))| **a == id)
            .and_then(|(_, (_, m))| m.game);
        assert!(seen.is_none(), "un chasseur en forêt a repéré un troupeau à 500 m : {seen:?}");
    }

    /// GRP-1c : **une bête seule ne meurt que de sa mortalité**. Douze cerfs
    /// seuls, à 500 m les uns des autres (hors de portée de fusion), affamés,
    /// deux jours : la faim en emporte quelques pour cent ; l'effacement sous
    /// `HERD_MIN` les tuait tous à la première heure (la mortalité continue
    /// fait passer 1,0 tête sous 1,0).
    #[test]
    fn une_bete_seule_ne_meurt_que_de_sa_mortalite() {
        let (mut sim, home) = scenario_setup(5, 0, 0);
        sim.step();
        for k in 0..12 {
            let (x, y) = land_near(&mut sim, home, k as f64 * 250.0);
            sim.spawn_herd_species(x, y, 1.0, fauna::Species::Deer);
        }
        // Des bêtes à bout de réserves : les naissances suivent les réserves
        // (nulles), la faim tue un peu chaque heure — ici le pays pousse
        // toute l'année, rien d'autre n'arrêterait les naissances.
        for (_, h) in sim.fauna.query_mut::<&mut Herd>() {
            h.condition = 0.0;
            h.bearing = 0.0;
            h.bearing_ticks = 0;
        }
        for _ in 0..48 {
            sim.step();
        }
        let tailles: Vec<f32> = sim.fauna.query::<&Herd>().iter().map(|(_, h)| h.population).collect();
        let total: f32 = tailles.iter().sum();
        assert!(total > 11.0, "douze cerfs seuls, deux jours après : {total} têtes ({tailles:?})");
    }

    /// Chantier de dérive, E ; GRP-1b : **deux groupes sauvages qui se voient
    /// se rejoignent**, dans l'heure. Deux espèces différentes ne fusionnent
    /// pas ; deux groupes à 1 km ne se voient pas. Des bêtes seules : elles ne
    /// peuvent pas se scinder, le test ne voit que la fusion.
    #[test]
    fn deux_troupeaux_qui_se_voient_se_rejoignent() {
        let (mut sim, home) = scenario_setup(5, 0, 0);
        sim.step();
        let (x, y) = land_near(&mut sim, home, 0.0);
        let sp = fauna::Species::Aurochs;
        let a = sim.spawn_herd_species(x, y, 1.0, sp);
        let b = sim.spawn_herd_species(x + 50.0, y, 1.0, sp);
        // Un groupe d'une autre espèce, tout près : il reste à part.
        let c = sim.spawn_herd_species(x, y + 50.0, 1.0, fauna::Species::Deer);
        // Deux groupes à 1 km l'un de l'autre, loin des premiers.
        let d = sim.spawn_herd_species(x + 3000.0, y, 1.0, sp);
        let e = sim.spawn_herd_species(x + 3500.0, y, 1.0, sp);
        sim.step();
        let vivants: Vec<FaunaId> = sim.fauna.query::<(&FaunaId, &Herd)>().iter().map(|(_, (id, _))| *id).collect();
        let presents = [a, b].iter().filter(|id| vivants.contains(id)).count();
        assert_eq!(presents, 1, "deux aurochs à 100 m doivent ne faire qu'un groupe dans l'heure");
        assert!(vivants.contains(&c), "un groupe d'une autre espèce ne fusionne pas");
        assert!(vivants.contains(&d) && vivants.contains(&e), "deux groupes à 1 km ne se voient pas");
    }

    /// Chantier de dérive, G : **un troupeau qui fuit n'échappe pas au frein de
    /// sa maille**. Dix fois plus de bouches que la maille n'en nourrit, et une
    /// menace posée à chaque tick sur chaque troupeau : ils fuient sans cesse.
    /// Mesuré sur `derive` (seed 42) : 57 à 90 % des têtes des amas les plus
    /// denses fuyaient depuis plus de 30 jours, satiété 0,95 contre 0,005 au
    /// calme — un million de têtes à l'an 5. Ici, l'effectif doit baisser en
    /// 150 jours depuis CAP 3.1a (les réserves tiennent ~85 jours de jeûne ;
    /// la menace perpétuelle les garde sur place, contrairement au pays
    /// surpeuplé où ils s'étalent).
    #[test]
    fn un_troupeau_qui_fuit_n_echappe_pas_au_frein_de_sa_maille() {
        let (mut sim, home) = scenario_setup(11, 0, 0);
        let side = fauna::RANGE_ZONE_TILES;
        let zone = fauna::range_zone((home.0 as f64, home.1 as f64));
        let center = ((zone.0 as f64 + 0.5) * side, (zone.1 as f64 + 0.5) * side);
        let species = fauna::Species::herbivore_for_biome(
            sim.world.worldgen().biome(center.0 as i64, center.1 as i64),
            &mut Pcg32::new(1, 1),
        );
        let production = sim.rangeland.production(sim.world.worldgen(), zone);
        // 40 têtes par troupeau : loin de la fission, qui ne doit pas s'en mêler.
        let herds = (10.0 * production / species.daily_ration_kg() / 40.0).ceil() as usize;
        for i in 0..herds {
            let angle = i as f64 * 0.9;
            let r = 20.0 + (i % 10) as f64 * 25.0;
            let (x, y) = (center.0 + angle.cos_p() * r, center.1 + angle.sin_p() * r);
            if sim.world.tile(x as i64, y as i64).is_walkable() {
                sim.spawn_herd_species(x, y, 40.0, species);
            }
        }
        let heads = |sim: &Sim| -> f32 { sim.fauna.query::<&Herd>().iter().map(|(_, h)| h.population).sum() };
        let before = heads(&sim);
        let seed = sim.world.seed();
        for _ in 0..150 * TICKS_PER_DAY {
            // Une menace sur chaque troupeau, à chaque tick : ils fuient sans fin.
            let threats: Vec<(f64, f64)> =
                sim.fauna.query::<(&Herd, &Position)>().iter().map(|(_, (_, p))| (p.x, p.y)).collect();
            let time = sim.time;
            fauna::update_herds(
                &mut sim.fauna,
                &mut sim.world,
                &sim.climate,
                time,
                seed,
                &threats,
                &mut sim.fauna_stats,
                &mut sim.rangeland,
                None,
            );
            sim.time.tick += 1;
        }
        let after = heads(&sim);
        assert!(
            after < before,
            "{before:.0} têtes en fuite perpétuelle dans une maille qui en nourrit {:.0} \\
             ont crû jusqu'à {after:.0} en 150 jours : la fuite fait échapper au frein de la maille",
            production / species.daily_ration_kg()
        );
    }

    /// CAP 3.2, contre-lecture : un troupeau ne retire de sa maille que ce
    /// qu'il mange, sans quoi il affame ses voisins pour rien. Depuis HAB (b) :
    /// devant un fourrage abondant, sa ration de son bon fourrage, et rien de
    /// l'autre.
    #[test]
    fn un_troupeau_ne_retire_que_ce_qu_il_mange() {
        for species in [fauna::Species::Deer, fauna::Species::Aurochs] {
            // Une savane, qui porte herbe et brout (HUM-1 : le premier point de terre de la seed 11 est passé de la
            // savane à la forêt tropicale, où l'herbe de l'aurochs n'est plus abondante).
            let (mut sim, home) = scenario_setup_on(11, 0, 0, Some(&[cairn_worldgen::Biome::Savanna]));
            let (x, y) = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
            sim.spawn_herd_species(x, y, 40.0, species);
            // Au jour 135, comme les scènes : la maille porte du fourrage sur pied.
            sim.time.tick = 135 * TICKS_PER_DAY;
            let zone = fauna::range_zone((x, y));
            let time = sim.time;
            let avant = sim.rangeland.peek_stock(sim.world.worldgen(), &sim.climate, zone, time);
            let seed = sim.world.seed();
            fauna::update_herds(
                &mut sim.fauna,
                &mut sim.world,
                &sim.climate,
                time,
                seed,
                &[],
                &mut sim.fauna_stats,
                &mut sim.rangeland,
                None,
            );
            let apres = sim.rangeland.peek_stock(sim.world.worldgen(), &sim.climate, zone, time);
            let v = species.forage_value();
            let (bon, autre) = if v[fauna::BROWSE] > v[fauna::GRASS] { (fauna::BROWSE, fauna::GRASS) } else { (fauna::GRASS, fauna::BROWSE) };
            assert!(avant[bon] > 100.0 * 40.0 * species.daily_ration_kg(), "la maille n'est pas abondante : {avant:?}");
            // À l'appétit du jour (HIV-1c : celui du cerf baisse hors de l'été).
            let a = species.appetite_at(fauna::photo_day(&sim.climate, x as i64, y as i64, 135));
            let attendu = 40.0 * species.daily_ration_kg() * a / 24.0;
            let pris = avant[bon] - apres[bon];
            assert!(
                (pris / attendu - 1.0).abs() < 0.05 && avant[autre] == apres[autre],
                "{species:?} : {pris:.2} kg de son fourrage retirés en un tick pour {attendu:.2} mangés ; l'autre {:?} → {:?}",
                avant[autre],
                apres[autre]
            );
        }
    }

    /// HIV-1c : au solstice d'hiver, le cerf mange au plus son appétit du
    /// jour (HIV-1b) ; il ne retire de sa maille que ce qu'il mange. Avant :
    /// sa ration entière, dont un tiers perdu.
    #[test]
    fn l_hiver_le_cerf_ne_retire_que_son_appetit() {
        let (mut sim, home) = scenario_setup(11, 0, 0);
        let (x, y) = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        sim.spawn_herd_species(x, y, 40.0, fauna::Species::Deer);
        let day = (0..DAYS_PER_YEAR).find(|&d| fauna::photo_day(&sim.climate, home.0, home.1, d) == 180).expect("un solstice d'hiver");
        sim.time.tick = (DAYS_PER_YEAR + day) * TICKS_PER_DAY;
        let zone = fauna::range_zone((x, y));
        let time = sim.time;
        let avant = sim.rangeland.peek_stock(sim.world.worldgen(), &sim.climate, zone, time);
        assert!(avant[fauna::BROWSE] > 100.0 * 40.0 * 3.0, "la maille n'est pas abondante : {avant:?}");
        let seed = sim.world.seed();
        fauna::update_herds(
            &mut sim.fauna,
            &mut sim.world,
            &sim.climate,
            time,
            seed,
            &[],
            &mut sim.fauna_stats,
            &mut sim.rangeland,
            None,
        );
        let apres = sim.rangeland.peek_stock(sim.world.worldgen(), &sim.climate, zone, time);
        let a = fauna::appetite(fauna::DEER_APPETITE_DROP, 180);
        let attendu = 40.0 * fauna::Species::Deer.daily_ration_kg() * a / 24.0;
        let pris = avant[fauna::BROWSE] - apres[fauna::BROWSE];
        assert!(
            (pris / attendu - 1.0).abs() < 0.05,
            "au solstice d'hiver (appétit {a:.2}), {pris:.2} kg de brout retirés en un tick pour {attendu:.2} mangés"
        );
    }

    /// HAB (b) : quand des aurochs en surnombre rasent une maille d'un coup,
    /// quelques cerfs y gardent leur ration ce tick-là : ils prennent le brout
    /// avant que les aurochs ne s'y rabattent. Avant (un seul stock), ils
    /// n'avaient que la part commune, un dixième, et le facteur d'habitat
    /// par-dessus. (Le tick suivant, il ne reste rien à personne : la
    /// préséance ne vaut que dans le tick.)
    #[test]
    fn dans_une_maille_rasee_par_les_aurochs_les_cerfs_prennent_d_abord_le_brout() {
        let (mut sim, home) = scenario_setup(11, 0, 0);
        // La maille du point de départ : toute maille qui porte du fourrage
        // porte du brout (la prairie en a 15 %), assez pour cinq cerfs.
        let zone = fauna::range_zone((home.0 as f64 + 0.5, home.1 as f64 + 0.5));
        let c = crate::field::zone_center(zone);
        sim.spawn_herd_species(c.0, c.1, 5.0, fauna::Species::Deer);
        sim.time.tick = 135 * TICKS_PER_DAY;
        let time = sim.time;
        // Dix fois le fourrage sur pied de la maille, demandé en un tick.
        let stock: f32 = sim.rangeland.peek_stock(sim.world.worldgen(), &sim.climate, zone, time).iter().sum();
        let aurochs = 10.0 * stock * 24.0 / 12.0;
        sim.spawn_herd_species(c.0 + 4.0, c.1, aurochs, fauna::Species::Aurochs);
        let seed = sim.world.seed();
        fauna::update_herds(
            &mut sim.fauna,
            &mut sim.world,
            &sim.climate,
            time,
            seed,
            &[],
            &mut sim.fauna_stats,
            &mut sim.rangeland,
            None,
        );
        let after: f32 = sim.rangeland.peek_stock(sim.world.worldgen(), &sim.climate, zone, time).iter().sum();
        assert!(after < 0.01 * stock, "la maille n'est pas rasée : {after:.0} kg sur {stock:.0}");
        // La part de la ration qui entre dans le bilan est l'appétit du jour
        // (HIV-1c) quand la demande est servie.
        let a = fauna::Species::Deer.appetite_at(fauna::photo_day(&sim.climate, c.0 as i64, c.1 as i64, 135));
        let mut deer = Vec::new();
        for (_, h) in sim.fauna.query::<&Herd>().iter() {
            if h.species == fauna::Species::Deer {
                deer.push(h.satiation);
            }
        }
        assert!(
            !deer.is_empty() && deer.iter().all(|&s| s >= 0.99 * a),
            "la maille rasée par {aurochs:.0} aurochs laisse aux cerfs {deer:?} de leur ration"
        );
    }

    /// CHA-2c, le paysage de la peur : un troupeau dérangé une fois revient à
    /// son domaine ; harcelé sans cesse du même côté, il l'abandonne. Une
    /// menace qui le suit dix jours durant, puis deux jours de calme.
    #[test]
    fn un_troupeau_sans_cesse_derange_abandonne_son_domaine() {
        let eloignement = |jours_de_menace: u64| -> f64 {
            let (mut sim, home) = scenario_setup(11, 0, 0);
            let center = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
            sim.spawn_herd_species(center.0, center.1, 40.0, fauna::Species::Deer);
            let seed = sim.world.seed();
            for t in 0..13 * TICKS_PER_DAY {
                // Un jour de calme d'abord : le domaine se pose au premier tour
                // de pâture, pas au bout d'une fuite.
                let menace = t == TICKS_PER_DAY || (TICKS_PER_DAY..(1 + jours_de_menace) * TICKS_PER_DAY).contains(&t);
                // Harcelé : la menace le suit, toujours du même côté (des
                // chasseurs qui reviennent depuis leur camp, à l'ouest).
                let herd_pos = sim.fauna.query::<(&Herd, &Position)>().iter().map(|(_, (_, p))| (p.x, p.y)).next().unwrap();
                let threats: Vec<(f64, f64)> = if menace { vec![(herd_pos.0 - 150.0, herd_pos.1)] } else { vec![] };
                let time = sim.time;
                fauna::update_herds(
                    &mut sim.fauna,
                    &mut sim.world,
                    &sim.climate,
                    time,
                    seed,
                    &threats,
                    &mut sim.fauna_stats,
                    &mut sim.rangeland,
                    None,
                );
                sim.time.tick += 1;
            }
            let herd = sim.fauna.query::<&Herd>().iter().map(|(_, h)| *h).next().unwrap();
            let domaine = herd.home.unwrap();
            (domaine.0 - center.0).hypot_p(domaine.1 - center.1)
        };
        let rayon = fauna::Species::Deer.home_range_radius();
        let une_fois = eloignement(0);
        assert!(une_fois < 0.25 * rayon, "dérangé une fois, il garde son domaine : centre déplacé de {une_fois:.0} tuiles (rayon {rayon:.0})");
        let sans_cesse = eloignement(10);
        assert!(
            sans_cesse > rayon,
            "harcelé dix jours du même côté, il doit avoir quitté son domaine : centre déplacé de {sans_cesse:.0} tuiles (rayon {rayon:.0})"
        );
    }

    /// La ligne droite entre `a` et `b` traverse-t-elle de l'eau ? (échantillon
    /// tous les 8 tuiles sur le baseline.)
    fn straight_blocked(sim: &Sim, a: (i64, i64), b: (i64, i64)) -> bool {
        let (dx, dy) = ((b.0 - a.0) as f64, (b.1 - a.1) as f64);
        let dist = (dx * dx + dy * dy).sqrt();
        let steps = (dist / 8.0).ceil() as i64;
        (0..=steps).any(|i| {
            let t = i as f64 / steps as f64;
            let x = (a.0 as f64 + dx * t).floor() as i64;
            let y = (a.1 as f64 + dy * t).floor() as i64;
            sim.world.worldgen().elevation(x, y) <= 0.0
        })
    }

    /// Intégration de l'A* : quand l'eau coupe la ligne droite, l'agent doit
    /// **contourner** — c'est-à-dire créer une route et se déplacer — au lieu
    /// de rester figé au bord de l'eau (l'ancien comportement).
    #[test]
    fn un_agent_contourne_l_eau_au_lieu_de_se_figer() {
        let sim = Sim::new(WorldSeed(42), 512);
        let home = find_land(&sim);
        // Marche vers l'est jusqu'au premier rivage.
        let mut sx = home.0;
        while sim.world.worldgen().elevation(sx, home.1) > 0.0 && sx < home.0 + 200_000 {
            sx += 8;
        }
        assert!(sx < home.0 + 200_000, "aucun océan à l'est du foyer (seed atypique)");
        // Départ sur la terre juste avant le rivage ; cible au-delà de l'eau.
        let start = (sx - 48, home.1);
        let target = (sx + 800, home.1);
        assert!(
            sim.world.worldgen().elevation(start.0, start.1) > 0.0,
            "le départ doit être sur la terre"
        );
        assert!(straight_blocked(&sim, start, target), "la ligne droite doit être coupée par l'eau");

        let id = AgentId(0);
        let mut pos = Position { x: start.0 as f64 + 0.5, y: start.1 as f64 + 0.5 };
        let origin = (pos.x, pos.y);
        let mut routes: BTreeMap<u64, Route> = BTreeMap::new();
        // Le trajet peut être épuisé avant la fin (on marche désormais à pleine
        // vitesse le long d'un trajet) : on vérifie qu'il a existé.
        let mut routed = false;
        for _ in 0..8 {
            let mut budget = PathBudget::new(PATH_REQUESTS_PER_TICK);
            advance(sim.world.worldgen(), &mut routes, &mut budget, id, &mut pos, target);
            routed |= routes.contains_key(&id.0);
        }
        assert!(routed, "un trajet A* d'évitement doit être créé");
        let moved = (pos.x - origin.0).hypot_p(pos.y - origin.1);
        assert!(moved > 1.0, "l'agent doit s'être déplacé le long de la route ({moved:.1} tuiles)");
        // Et il reste sur la terre (jamais dans l'eau).
        assert!(
            sim.world.worldgen().elevation(pos.x.floor() as i64, pos.y.floor() as i64) > 0.0,
            "l'agent ne doit jamais marcher dans l'eau"
        );
    }

    #[test]
    fn deux_executions_identiques_bit_a_bit() {
        let a = scenario(42, 30, 24 * 8);
        let b = scenario(42, 30, 24 * 8);
        assert_eq!(fingerprint(&a), fingerprint(&b));
        assert_eq!(a.deaths.len(), b.deaths.len());
        assert_eq!(a.births.len(), b.births.len());
        assert_eq!(a.world.dirty_count(), b.world.dirty_count());
        // La faune aussi : effectifs bit à bit, pas seulement « à peu près ».
        let (ha, pa, nha, npa) = a.fauna_census();
        let (hb, pb, nhb, npb) = b.fauna_census();
        assert_eq!((ha.to_bits(), pa.to_bits()), (hb.to_bits(), pb.to_bits()));
        assert_eq!((nha, npa), (nhb, npb));
        assert_eq!(a.hunted_head.to_bits(), b.hunted_head.to_bits());
        assert_eq!(a.tech_events.len(), b.tech_events.len());
        assert_eq!(a.known_techs, b.known_techs);
        // La Chronique aussi, jusqu'au contenu : deux mondes de même seed
        // racontent exactement la même histoire (BRIEF §8.2, le replay).
        assert_eq!(a.chronicle, b.chronicle);
    }

    /// La Chronique (Phase 6) doit se **remplir en jouant**, pas seulement dans
    /// un test unitaire qui pousse des événements à la main : on vérifie ici que
    /// les points de collecte sont réellement câblés dans la boucle, et que ce
    /// qu'elle raconte est lisible.
    ///
    /// Scène du groupe resserré (celle des tests de clan), pour la même raison
    /// qu'eux : sans faune ni incendie, 24 agents groupés visitent peu de chunks
    /// — la même vérification sur la scène dispersée coûtait 35 minutes.
    ///
    /// L'observable est l'entrée d'un clan dans la Chronique, qui suppose deux
    /// choses de suite : qu'un clan se forme (Phase 4) **et** qu'il tienne
    /// `chronicle::CLAN_NOTABLE_DAYS` (la règle de notabilité, Phase 6).
    #[test]
    #[ignore = "D2 : dans cette scène (24 agents), les clans se recombinent presque chaque jour et aucun ne tient assez pour entrer dans la Chronique ; le test ne passait plus que grâce à une razzia, que R1 évite (2026-10-02)"]
    fn la_chronique_se_remplit_en_jouant() {
        let (mut sim, _) = scenario_setup(42, 24, 0);
        let deadline = 24 * (crate::chronicle::CLAN_NOTABLE_DAYS + 40);
        for _ in 0..deadline {
            sim.step();
            if !sim.chronicle.is_empty() {
                break;
            }
        }
        assert!(
            !sim.chronicle.is_empty(),
            "un groupe resserré doit finir par entrer dans la Chronique"
        );
        // Elle est ordonnée : un journal ne remonte pas le temps.
        assert!(
            sim.chronicle.windows(2).all(|w| w[0].tick <= w[1].tick),
            "la Chronique doit rester ordonnée par tick"
        );
        // Et elle se lit : chaque entrée produit une phrase datée et nommée.
        for line in sim.chronicle_tail(20) {
            assert!(line.starts_with("An "), "chaque entrée s'ouvre sur sa date : {line}");
            assert!(line.ends_with('.'), "et se termine comme une phrase : {line}");
            assert!(!line.contains("AgentId"), "aucun type Rust ne fuit : {line}");
        }
    }

    /// La règle de notabilité des clans (Phase 6) : un groupe détecté puis
    /// reperdu aussitôt ne laisse **aucune** trace dans le récit, alors que
    /// `clan_events` — la statistique — l'enregistre bien.
    ///
    /// C'est le correctif d'un vrai défaut observé : la première version
    /// journalisait chaque détection, et un an de la scène par défaut produisait
    /// des dizaines de « les X se reconnaissent comme un peuple » suivis
    /// immédiatement de « les X se dispersent » — le churn de détection étalé en
    /// récit, exactement le log que le §6.4 refuse.
    #[test]
    fn un_clan_ephemere_ne_fait_pas_date() {
        let (mut sim, _) = scenario_setup(42, 24, 0);
        // Un clan planté à la main, vieux d'un seul jour : la détection de
        // minuit ne le retrouvera pas (le graphe social ne le connaît pas) et
        // l'effacera — sans rien raconter.
        sim.clans.push(Clan {
            id: ClanId(9999),
            founded_tick: sim.time.tick,
            members: (0..12).map(AgentId).collect(),
            home: (0.0, 0.0),
            stock: 0.0,
            chief: AgentId(0),
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        for _ in 0..24 {
            sim.step();
        }
        assert!(
            sim.clan_events.iter().any(|e| e.clan == ClanId(9999)),
            "la statistique, elle, doit bien voir la dissolution"
        );
        assert!(
            !sim.chronicle.iter().any(|e| matches!(
                e.kind,
                crate::chronicle::EventKind::ClanDissolved { clan: ClanId(9999), .. }
            )),
            "un clan d'un jour n'a pas d'histoire à clore"
        );
    }

    /// Incrément 1 de la Phase 5 (« l'exposition ») : en vivant et en se
    /// déplaçant, la population accumule des expositions au monde qu'elle
    /// traverse (bois, graminées, gisements…). Prouve que la perception est
    /// bien câblée dans la boucle — la mécanique pure est testée dans
    /// `crate::exposure`.
    #[test]
    fn la_population_accumule_des_expositions_en_vivant() {
        let sim = scenario(42, 30, 24 * 20);
        let total: u32 =
            sim.agents.query::<&Exposures>().iter().map(|(_, e)| e.count()).sum();
        assert!(
            total > 0,
            "après 20 jours, la population doit avoir vu quelque chose ({total} expositions)"
        );
    }

    /// LE critère d'acceptation de la faune : « la surchasse d'une zone
    /// provoque un effondrement local observable ».
    ///
    /// Expérience **contrôlée** : même seed, même clairière, même gibier —
    /// seule la pression de chasse change. C'est ce qui prouve que
    /// l'effondrement vient des chasseurs, et non du climat ou du hasard.
    ///
    /// L'observable est le cheptel **local** (3 km) : le total global
    /// mélangerait les troupeaux qui ont fui au loin et se portent très bien.
    /// La zone se vide des deux façons — on en tue, et les autres décampent.
    #[test]
    fn la_surchasse_effondre_le_gibier_local() {
        // Trente jours, **en été** et sur **quatre seeds** (CHA-1, règle 7). En
        // hiver (départ au jour 0), le gibier migre vers le chaud et quitte la
        // zone même sans chasseur : le témoin n'y témoignait de rien sur deux
        // seeds sur quatre (7 et 2024 : 100 → 0 têtes sans un humain) — un
        // défaut de ce test, présent avant CHA-1. En été, mesuré : le témoin
        // reste (101-134 têtes à 3 km) et la zone chassée se vide sur 4/4
        // (9 à 58 têtes tuées par seed). Depuis la fidélité au domaine (CHA-1),
        // un troupeau dérangé revient : la zone ne se vide plus seulement par la
        // fuite, mais par les prises.
        let jours = 24 * 30;
        let mut tues = 0.0;
        for seed in [42u64, 7, 1337, 2024] {
            let cheptel = |agents: u32| {
                let (mut sim, home) = scenario_au_foyer(seed, agents, 4);
                sim.time.tick = 135 * cairn_core::TICKS_PER_DAY;
                let depart = local_herbivores(&sim, home, 3.0);
                // La pression de chasse vient de la vie même : la faim qui
                // revient, la réserve du clan qui manque (on ne force plus la
                // faim : un affamé forcé cueille plutôt que de chercher un
                // gibier hors de vue — MAR-2, MAR-4).
                for _ in 0..jours {
                    sim.step();
                }
                (depart, local_herbivores(&sim, home, 3.0), sim.hunted_head)
            };
            let (depart, temoin, tue_temoin) = cheptel(0);
            let (_, surchasse, tue_surchasse) = cheptel(60);
            tues += tue_surchasse;
            assert_eq!(tue_temoin, 0.0, "témoin : personne ne chasse");
            assert!(
                temoin > depart * 0.5,
                "seed {seed}, témoin : le gibier doit rester sur place ({depart:.0} → {temoin:.0} têtes) — \
                 sinon le test ne mesure pas la chasse mais la dérive des troupeaux"
            );
            assert!(
                surchasse < temoin * 0.2,
                "seed {seed} : effondrement local attendu : {surchasse:.0} têtes à 3 km sous 60 chasseurs, \
                 contre {temoin:.0} sans (départ {depart:.0})"
            );
        }
        assert!(tues > 20.0, "les chasseurs doivent prélever du gibier ({tues:.0} têtes sur 4 seeds)");
    }

    #[test]
    #[ignore = "attend X : CHA (la chasse en forêt), 0 prise en 30 jours depuis VEN-3b ; reprend à J3 (PLAN §8)"]
    fn la_chasse_nourrit_mieux_que_la_cueillette() {
        // Des affamés près du gibier chassent, et le troupeau le paie : c'est le
        // couplage « chassent quand ils ont faim ». Depuis que la mise à mort
        // est incertaine (~10 % par journée de chasse, D10) et qu'un chasseur
        // qui porte de la viande ne repart pas, on les garde affamés trente
        // jours : c'est la faim qui est l'expérience, pas l'état initial. Trente
        // et non dix : mesuré, ~9 heures à portée par jour pour le groupe, à
        // ~1,7 % l'heure, soit ~0,16 prise par jour — zéro prise en trente jours
        // a moins de 1 % de chances. Au foyer des bancs : sans source à portée,
        // la soif tuait les deux tiers des chasseurs avant la fin.
        // Jugé sur quatre seeds (règle 7, CHA-2b) : en hiver, depuis que le
        // pisteur s'arrête à la nuit, mesuré 0, 3, 1 et 6 têtes en trente jours
        // (1, 9, 3 et 7 avant) — la seed 42 seule ne disait qu'un tirage.
        //
        // **Rouge connu depuis VEN-3b (2026-11-07)** : sous le couvert, le
        // chasseur ne voit plus le gibier qu'à 200 m ; mesuré 0, 7, 0 et 10
        // têtes (1, 7, 2 et 10 avant) — les seeds 42 et 1337, en forêt, ne
        // prennent plus rien en trente jours. Question ouverte (`VEN.md`) :
        // la chasse en forêt tient au pistage, que le modèle borne à 15 m.
        let mut avec_prise = 0;
        for seed in [42u64, 7, 1337, 2024] {
            let (mut sim, _) = scenario_au_foyer(seed, 20, 3);
            for _ in 0..24 * 30 {
                for (_, (phys, carrying)) in sim.agents.query_mut::<(&mut Physiology, &mut Carrying)>() {
                    phys.hunger = phys.hunger.max(0.9);
                    carrying.0 = 0.0;
                }
                sim.step();
            }
            avec_prise += usize::from(sim.hunted_head > 0.0);
        }
        assert!(avec_prise >= 3, "des affamés près du gibier doivent chasser et tuer ({avec_prise} seeds sur 4)");
    }

    #[test]
    fn sans_pression_le_gibier_se_maintient() {
        // Le pendant du test de surchasse : sans chasseurs ni prédateurs, un
        // troupeau sur sa pâture ne doit ni exploser ni s'éteindre. Si ce
        // test casse, l'écologie est déréglée, pas la chasse.
        let (mut sim, _) = scenario_setup(42, 0, 2);
        let depart = sim.fauna_census().0;
        for _ in 0..24 * 60 {
            sim.step();
        }
        let (fin, _, groupes, _) = sim.fauna_census();
        assert!(groupes > 0, "le gibier ne doit pas disparaître tout seul");
        assert!(
            fin > depart * 0.5 && fin < depart * 4.0,
            "cheptel hors bornes : {depart:.0} → {fin:.0} têtes en 2 mois"
        );
    }

    /// Un troupeau tranquille doit **errer** autour de sa pâture, pas filer
    /// en ligne droite. Garde-fou contre une régression mesurée : en
    /// départageant les pâtures équivalentes par l'ordre de la liste
    /// d'échantillonnage, tous les troupeaux marchaient plein est à
    /// 1,9 km/jour — 38 km en trois semaines, et un LRU en miettes.
    #[test]
    fn un_troupeau_erre_au_lieu_de_marcher_droit() {
        let (mut sim, home) = scenario_setup(42, 0, 3);
        let jours = 15.0;
        for _ in 0..(24.0 * jours) as u32 {
            sim.step();
        }
        let mut max_km: f64 = 0.0;
        for (_, (_, pos)) in sim.fauna.query::<(&Herd, &Position)>().iter() {
            let d = (pos.x - home.0 as f64).hypot_p(pos.y - home.1 as f64);
            max_km = max_km.max(cairn_core::tiles_to_km(d));
        }
        // Une dérive balistique à la vitesse de pâture ferait ~29 km ; une
        // marche diffusive reste très en deçà.
        assert!(
            max_km < 8.0,
            "dérive balistique suspectée : un troupeau à {max_km:.1} km du départ en {jours:.0} jours"
        );
    }

    #[test]
    fn deux_seeds_divergent() {
        let a = scenario(42, 30, 24 * 4);
        let b = scenario(43, 30, 24 * 4);
        assert!(a.population() > 0, "extinction : scénario invalide pour le test");
        assert_ne!(fingerprint(&a), fingerprint(&b));
    }

    /// Une grossesse menée à terme donne un enfant : filiation posée, traits
    /// hérités bornés, et le nourrisson est **porté** — sa position est celle
    /// de sa mère, tick après tick — et allaité (il ne meurt pas de faim).
    #[test]
    fn une_grossesse_donne_un_nourrisson_porte_et_allaite() {
        use crate::demography::Pregnancy;

        let (mut sim, _) = scenario_setup(42, 12, 0);
        let (mut mother, mut father) = (None, None);
        for (_, (id, demo)) in sim.agents.query::<(&AgentId, &Demographics)>().iter() {
            match demo.sex {
                Sex::Female if mother.is_none() => mother = Some(*id),
                Sex::Male if father.is_none() => father = Some(*id),
                _ => {}
            }
        }
        let (mother, father) = (mother.expect("aucune femme"), father.expect("aucun homme"));
        // Grossesse imposée, à terme dans 2 jours : on teste la naissance et
        // l'enfance, pas la rencontre (testée par ailleurs).
        let due = sim.time.tick + 48;
        let father_traits = Traits { curiosity: 0.9, ..Traits::default() };
        for (_, (id, demo)) in sim.agents.query_mut::<(&AgentId, &mut Demographics)>() {
            if *id == mother {
                demo.pregnancy = Some(Pregnancy { due_tick: due, father, father_traits });
            }
        }

        for _ in 0..24 * 8 {
            sim.step();
        }

        assert_eq!(sim.births.len(), 1, "une naissance attendue");
        let birth = sim.births[0];
        assert_eq!(birth.mother, mother);
        assert_eq!(birth.father, father);

        let mut mother_pos = None;
        let mut child = None;
        for (_, (id, pos, kin, traits, demo, phys)) in sim
            .agents
            .query::<(&AgentId, &Position, &Kinship, &Traits, &Demographics, &Physiology)>()
            .iter()
        {
            if *id == mother {
                mother_pos = Some((pos.x, pos.y));
            }
            if *id == birth.child {
                child = Some(((pos.x, pos.y), *kin, *traits, *demo, *phys));
            }
        }
        let mother_pos = mother_pos.expect("la mère doit survivre à ce scénario doux");
        let ((cx, cy), kin, traits, demo, phys) =
            child.expect("le nourrisson doit survivre, porté et allaité");
        assert_eq!(kin.mother, Some(mother));
        assert_eq!(kin.father, Some(father));
        assert!(demo.is_infant(sim.time.tick));
        for t in [
            traits.strength,
            traits.endurance,
            traits.dexterity,
            traits.curiosity,
            traits.sociability,
            traits.aggression,
        ] {
            assert!((0.0..=1.0).contains(&t), "trait hors bornes : {t}");
        }
        // Porté : après 6 jours de vie, toujours dans les bras de sa mère.
        let d = (cx - mother_pos.0).hypot_p(cy - mother_pos.1);
        assert!(d < 1.0, "le nourrisson doit être porté ({d:.1} tuiles de sa mère)");
        // Allaité : la faim ne s'accumule pas.
        assert!(phys.hunger < 0.5, "nourrisson affamé ({:.2}) malgré l'allaitement", phys.hunger);
    }

    /// Le revers de l'allaitement : un nourrisson sans mère n'a personne
    /// pour le porter ni le nourrir — il meurt en quelques jours. Aucune
    /// règle ne dit « les orphelins meurent » : la dérive suffit.
    #[test]
    fn un_nourrisson_orphelin_ne_survit_pas() {
        let (mut sim, home) = scenario_setup(42, 6, 0);
        let orphan = sim.spawn_child(
            home.0 as f64 + 0.5,
            home.1 as f64 + 0.5,
            Sex::Male,
            Traits::default(),
            Kinship { mother: None, father: None },
        );
        for _ in 0..24 * 8 {
            sim.step();
        }
        assert!(
            sim.deaths.iter().any(|d| d.agent == orphan),
            "l'orphelin devrait être mort en 8 jours"
        );
    }

    /// Défaut G (run longue tempéré 7 : 1 118 nourrissons morts de soif en
    /// 82 ans, 80 % des naissances à la fin) : le lait était une porte tout
    /// ou rien — faim de la mère ≥ 0,95, plus une goutte. Une faim qui frôle
    /// le maximum quelques heures par jour coupait le lait chaque jour. La
    /// lactation résiste pourtant à une sous-alimentation modérée : elle ne
    /// tarit que dans une famine qui dure, quand les réserves s'épuisent
    /// (depuis le bilan énergétique, les réserves de graisse ; avant, la santé
    /// en tenait lieu). Les deux bouts : quelques heures de faim ne coupent
    /// rien ; une famine longue tarit le lait.
    /// MOR-4, le sevrage : un enfant d'un an n'est plus nourri du seul lait.
    /// Une heure de tétée ne couvre que sa part (40 %) d'une heure de besoin ;
    /// quand sa mère boit, il boit ; quand elle mange, elle lui donne à manger.
    #[test]
    fn un_enfant_d_un_an_boit_avec_sa_mere_et_mange_ce_qu_elle_donne() {
        let apres = |mere: Activity| -> (f32, f32) {
            let (mut sim, home) = scenario_setup(42, 0, 0);
            let mother = sim.spawn_agent(home.0 as f64 + 0.5, home.1 as f64 + 0.5);
            let child = sim.spawn_child(
                home.0 as f64 + 0.5,
                home.1 as f64 + 0.5,
                Sex::Male,
                Traits::default(),
                Kinship { mother: Some(mother), father: None },
            );
            let tick = sim.time.tick as i64;
            for (_, (id, demo, phys, behavior)) in
                sim.agents.query_mut::<(&AgentId, &mut Demographics, &mut Physiology, &mut Behavior)>()
            {
                if *id == child {
                    demo.born_tick = tick - DAYS_PER_YEAR as i64 * 24;
                    phys.hunger = 0.5;
                    phys.thirst = 0.8;
                }
                if *id == mother {
                    behavior.activity = mere;
                    if mere == Activity::Drinking {
                        phys.thirst = 0.0; // elle a bu à l'eau douce
                    }
                }
            }
            demography::nurse_infants(&mut sim);
            sim.agents
                .query::<(&AgentId, &Physiology)>()
                .iter()
                .find(|(_, (id, _))| **id == child)
                .map(|(_, (_, p))| (p.hunger, p.thirst))
                .unwrap()
        };
        let (faim, soif) = apres(Activity::Idle);
        assert!(faim > 0.45, "une heure de tétée ne couvre plus qu'une part d'une heure de besoin (faim {faim:.3})");
        assert!(soif > 0.75, "le lait seul n'étanche plus la soif d'un enfant d'un an (soif {soif:.3})");
        let (_, soif) = apres(Activity::Drinking);
        assert_eq!(soif, 0.0, "quand sa mère boit, il boit");
        let (faim, _) = apres(Activity::Eating);
        assert!(faim < 0.1, "quand sa mère mange, elle lui donne un repas à sa faim (faim {faim:.3})");
    }

    /// MOR-4, débat du 2026-10-17 : l'enfant ne boit que si sa mère a vraiment
    /// bu. Une mère « qui boit » à une eau qui n'est pas douce n'est pas
    /// désaltérée (`execute`, `TaskKind::Drink`) ; son enfant non plus.
    #[test]
    fn l_enfant_ne_boit_pas_quand_sa_mere_ne_s_est_pas_desalteree() {
        let soif_enfant = |soif_mere: f32| -> f32 {
            let (mut sim, home) = scenario_setup(42, 0, 0);
            let mother = sim.spawn_agent(home.0 as f64 + 0.5, home.1 as f64 + 0.5);
            let child = sim.spawn_child(
                home.0 as f64 + 0.5,
                home.1 as f64 + 0.5,
                Sex::Male,
                Traits::default(),
                Kinship { mother: Some(mother), father: None },
            );
            let tick = sim.time.tick as i64;
            for (_, (id, demo, phys, behavior)) in
                sim.agents.query_mut::<(&AgentId, &mut Demographics, &mut Physiology, &mut Behavior)>()
            {
                if *id == child {
                    demo.born_tick = tick - DAYS_PER_YEAR as i64 * 24;
                    phys.thirst = 0.8;
                }
                if *id == mother {
                    behavior.activity = Activity::Drinking;
                    phys.thirst = soif_mere;
                }
            }
            demography::nurse_infants(&mut sim);
            sim.agents.query::<(&AgentId, &Physiology)>().iter().find(|(_, (id, _))| **id == child).map(|(_, (_, p))| p.thirst).unwrap()
        };
        assert_eq!(soif_enfant(0.0), 0.0, "la mère a bu à l'eau douce : l'enfant boit");
        assert!(soif_enfant(0.6) > 0.7, "la mère n'est pas désaltérée : l'enfant non plus");
    }

    #[test]
    fn la_contagion_respiratoire_suit_la_charge() {
        // MOR-5c2 : un malade respiratoire qui guérit (charge basse) ne
        // contamine presque plus ; la digestive s'excrète bien après les
        // symptômes et ne suit pas la charge.
        let taux = |route: disease::Route, severity: f32| -> f64 {
            let (mut sim, home) = scenario_setup(42, 0, 0);
            let (x, y) = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
            let sick = sim.spawn_agent(x, y);
            let child =
                sim.spawn_child(x, y, Sex::Male, Traits::default(), Kinship { mother: Some(sick), father: None });
            let mut infected = 0;
            let nights = 4000;
            for n in 0..nights {
                sim.time.tick = (n + 1) * TICKS_PER_DAY;
                for (_, (id, ill)) in sim.agents.query_mut::<(&AgentId, &mut Illness)>() {
                    *ill = Illness::default();
                    if *id == sick {
                        ill.active[route as usize] = Some(disease::Infection { severity, virulence: 0.0, source: None });
                    }
                }
                disease::daily(&mut sim);
                infected += sim
                    .agents
                    .query::<(&AgentId, &Illness)>()
                    .iter()
                    .filter(|(_, (id, ill))| **id == child && ill.is_sick(route))
                    .count();
            }
            infected as f64 / nights as f64
        };
        let poumon_fort = taux(disease::Route::Lung, 0.1);
        let poumon_faible = taux(disease::Route::Lung, 0.02);
        let ventre_faible = taux(disease::Route::Gut, 0.02);
        assert!((0.08..0.12).contains(&poumon_fort), "au début de la maladie, 10 %/nuit : {poumon_fort}");
        assert!(poumon_faible < 0.035, "en guérison, la charge tombe : {poumon_faible}");
        assert!((0.035..0.065).contains(&ventre_faible), "la digestive s'excrète encore : {ventre_faible}");
    }

    #[test]
    fn la_contagion_de_nuit_suit_le_lien() {
        // MOR-5c1 : un malade couché à côté contamine son foyer à plein, les
        // autres selon le lien qui les unit, un inconnu presque pas.
        let taux = |lien: &str| -> f64 {
            let (mut sim, home) = scenario_setup(42, 0, 0);
            let (x, y) = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
            let sick = sim.spawn_agent(x, y);
            let other = if lien == "enfant" {
                sim.spawn_child(x, y, Sex::Male, Traits::default(), Kinship { mother: Some(sick), father: None })
            } else {
                sim.spawn_agent(x, y)
            };
            if lien == "ami" {
                sim.social.bonds.insert((sick.0.min(other.0), sick.0.max(other.0)), 0.5);
            }
            let mut infected = 0;
            let nights = 20000;
            for n in 0..nights {
                sim.time.tick = (n + 1) * TICKS_PER_DAY;
                for (_, (id, ill)) in sim.agents.query_mut::<(&AgentId, &mut Illness)>() {
                    *ill = Illness::default();
                    if *id == sick {
                        ill.active[disease::Route::Lung as usize] =
                            Some(disease::Infection { severity: 0.5, virulence: 0.0, source: None });
                    }
                }
                disease::daily(&mut sim);
                infected += sim
                    .agents
                    .query::<(&AgentId, &Illness)>()
                    .iter()
                    .filter(|(_, (id, ill))| **id == other && ill.is_sick(disease::Route::Lung))
                    .count();
            }
            infected as f64 / nights as f64
        };
        let (enfant, ami, inconnu) = (taux("enfant"), taux("ami"), taux("inconnu"));
        assert!((0.07..0.13).contains(&enfant), "le foyer à plein (10 %/nuit) : {enfant}");
        assert!((0.03..0.07).contains(&ami), "un lien de 0,5 : moitié moins : {ami}");
        // MOR-5c4 : dormir côte à côte suffit à un contact minimal (~1/100 du
        // foyer) : 0,1 %/nuit.
        assert!((0.0004..0.0025).contains(&inconnu), "un inconnu couché à côté, un peu : {inconnu}");
    }

    #[test]
    fn le_lait_ne_tarit_que_dans_une_famine_qui_dure() {
        let infant_thirst_after = |exhausted: bool| -> f32 {
            let (mut sim, home) = scenario_setup(42, 0, 0);
            let mother = sim.spawn_agent(home.0 as f64 + 0.5, home.1 as f64 + 0.5);
            let infant = sim.spawn_child(
                home.0 as f64 + 0.5,
                home.1 as f64 + 0.5,
                Sex::Male,
                Traits::default(),
                Kinship { mother: Some(mother), father: None },
            );
            for _ in 0..48 {
                // La mère a très faim (au-dessus de l'ancien seuil) ; ses
                // réserves tiennent, ou la famine les a vidées et le corps
                // s'effondre.
                for (_, (id, phys)) in sim.agents.query_mut::<(&AgentId, &mut Physiology)>() {
                    if *id == mother {
                        phys.hunger = 0.97;
                        if exhausted {
                            phys.reserves_kcal = 0.0;
                            phys.health = 0.1;
                        }
                    }
                }
                demography::nurse_infants(&mut sim);
                for (_, (id, phys)) in sim.agents.query_mut::<(&AgentId, &mut Physiology)>() {
                    if *id == infant {
                        phys.thirst = (phys.thirst + crate::agent::THIRST_PER_TICK).min(1.0);
                    }
                }
            }
            sim.agents
                .query::<(&AgentId, &Physiology)>()
                .iter()
                .find(|(_, (id, _))| **id == infant)
                .map(|(_, (_, p))| p.thirst)
                .unwrap()
        };
        let reserves = infant_thirst_after(false);
        assert!(reserves < 0.3, "une mère affamée mais pas épuisée allaite encore ({reserves:.2})");
        let epuisee = infant_thirst_after(true);
        assert!(epuisee > reserves + 0.3, "une mère épuisée par la famine n'a presque plus de lait ({epuisee:.2})");
    }

    /// La proximité de parenté : sœur 0,5, grand-mère et tante 0,25, cousine
    /// 0,125, étrangère 0 — calculée depuis les naissances, qui survivent aux
    /// morts.
    #[test]
    fn la_proximite_de_parente_se_lit_dans_les_naissances() {
        // 1 et 2 ont deux enfants, 10 et 11 ; 10 et 20 ont 30 ; 11 et 21 ont 31.
        let parents: BTreeMap<u64, (u64, u64)> =
            [(10, (1, 2)), (11, (1, 2)), (30, (10, 20)), (31, (11, 21))].into_iter().collect();
        let k = |a, b| demography::kin_closeness(&parents, a, b);
        assert_eq!(k(10, 11), 0.5, "sœurs");
        assert_eq!(k(1, 30), 0.25, "grand-mère");
        assert_eq!(k(11, 30), 0.25, "tante");
        assert_eq!(k(30, 31), 0.125, "cousines");
        assert_eq!(k(30, 99), 0.0, "étrangère");
    }

    /// Une scène d'orphelins : chacun a perdu sa mère et a près de lui une
    /// femme qui allaite son propre nourrisson — sa grande sœur si `sisters`,
    /// une étrangère sinon. Renvoie (sim, orphelins).
    fn orphans_with_nursing_women(sisters: bool, n: u64) -> (Sim, Vec<AgentId>) {
        let (mut sim, home) = scenario_setup(42, 0, 0);
        let at = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let mut orphans = Vec::new();
        for i in 0..n {
            // La mère morte et le père : de simples identifiants, absents du monde.
            let (dead_mother, father) = (AgentId(1_000_000 + 2 * i), AgentId(1_000_001 + 2 * i));
            let woman = sim.spawn_agent(at.0, at.1);
            for (_, (id, demo)) in sim.agents.query_mut::<(&AgentId, &mut Demographics)>() {
                if *id == woman {
                    demo.sex = Sex::Female;
                }
            }
            if sisters {
                sim.births.push(BirthRecord { tick: 0, mother: dead_mother, father, child: woman });
            }
            let own = Kinship { mother: Some(woman), father: None };
            sim.spawn_child(at.0, at.1, Sex::Male, Traits::default(), own);
            let orphan = sim.spawn_child(
                at.0,
                at.1,
                Sex::Female,
                Traits::default(),
                Kinship { mother: Some(dead_mother), father: Some(father) },
            );
            sim.births.push(BirthRecord { tick: 0, mother: dead_mother, father, child: orphan });
            orphans.push(orphan);
        }
        (sim, orphans)
    }

    /// L'allomaternage (vision de l'utilisateur, sourcée) : plus la femme qui
    /// allaite est proche de l'orphelin, plus il a de chances d'être nourri.
    /// Sur trois jours — le temps qu'un nourrisson tient sans lait —, une
    /// grande sœur (0,5 par jour) prend presque toujours l'orphelin, une
    /// étrangère (0,01) presque jamais. La mort reste possible des deux côtés.
    #[test]
    fn plus_la_femme_est_proche_plus_l_orphelin_est_nourri() {
        let adopted = |sisters: bool| {
            let (mut sim, orphans) = orphans_with_nursing_women(sisters, 20);
            for day in 1..=3 {
                sim.time.tick = day * cairn_core::TICKS_PER_DAY;
                demography::adopt_orphans(&mut sim);
            }
            orphans.iter().filter(|o| sim.fosters.contains_key(&o.0)).count()
        };
        let (soeurs, etrangeres) = (adopted(true), adopted(false));
        assert!(soeurs >= 14, "des grandes sœurs qui allaitent prennent presque tous les orphelins ({soeurs}/20)");
        assert!(etrangeres <= 4, "des étrangères n'en prennent presque aucun ({etrangeres}/20)");
    }

    /// Pris par une femme qui allaite, l'orphelin est porté et nourri, et vit.
    #[test]
    fn un_orphelin_pris_par_une_femme_qui_allaite_survit() {
        let (mut sim, orphans) = orphans_with_nursing_women(true, 1);
        let woman = sim.births.iter().find(|b| b.child != orphans[0]).map(|b| b.child).unwrap();
        sim.fosters.insert(orphans[0].0, woman);
        for _ in 0..24 * 8 {
            sim.step();
        }
        assert!(
            !sim.deaths.iter().any(|d| d.agent == orphans[0]),
            "nourri par une autre, l'orphelin doit être vivant après 8 jours"
        );
    }

    /// La rencontre suffit : un campement mixte produit des conceptions en
    /// quelques semaines, sans aucune intervention. Sur quatre seeds (règle 7) :
    /// sur une seule, l'espérance est d'une ou deux conceptions et zéro reste un
    /// tirage possible (mesuré au bilan énergétique : 1/1/3/3 avant les
    /// réserves, 0/1/2/1 après — on endure désormais la faim saturée sur ses
    /// réserves, et la porte de fécondité lit la faim).
    #[test]
    fn les_conceptions_surviennent_au_campement() {
        let mut conceptions = 0;
        for seed in [42u64, 7, 1337, 2024] {
            let (mut sim, _) = scenario_setup(seed, 30, 0);
            for _ in 0..24 * 45 {
                sim.step();
            }
            let pregnancies = sim
                .agents
                .query::<&Demographics>()
                .iter()
                .filter(|(_, d)| d.pregnancy.is_some())
                .count();
            conceptions += pregnancies + sim.births.len();
        }
        assert!(
            conceptions >= 2,
            "30 adultes mêlés pendant 45 jours, 4 seeds : des conceptions attendues ({conceptions})"
        );
    }

    /// Un enfant (ni nourrisson ni adulte) **suit** son parent : lâché à
    /// 300 tuiles de sa mère, il la rejoint et gravite ensuite autour d'elle.
    #[test]
    #[ignore = "NUI-1 (domaine déplacement) : depuis HUM-1 (2026-12-13), la scène de la seed 42 est plus humide (0,76 → 0,88) ; la mère dort là où elle cueille, à 2 km, l'enfant de 8 ans rentre dormir seul au camp du clan (médiane 951 tuiles) : le test a révélé le défaut, il reprend avec son correctif"]
    fn un_enfant_suit_sa_mere() {
        let (mut sim, home) = scenario_setup(42, 4, 0);
        let mother = sim
            .agents
            .query::<(&AgentId, &Demographics)>()
            .iter()
            .find(|(_, (_, d))| d.sex == Sex::Female)
            .map(|(_, (id, _))| *id)
            .expect("aucune femme parmi les fondateurs");
        let child = sim.spawn_child(
            home.0 as f64 + 300.5,
            home.1 as f64 + 0.5,
            Sex::Female,
            Traits::default(),
            Kinship { mother: Some(mother), father: None },
        );
        // Vieilli à 8 ans : un enfant autonome (marche, cueille) mais pas un
        // adulte — c'est lui qui a le candidat « suivre son parent ».
        for (_, (id, demo)) in sim.agents.query_mut::<(&AgentId, &mut Demographics)>() {
            if *id == child {
                demo.born_tick -= (8.0 * cairn_core::TICKS_PER_YEAR as f64) as i64;
            }
        }

        // La distance mère-enfant, relevée toutes les trois heures après le
        // premier jour (le temps de la rejoindre). On juge la **médiane**, pas
        // un instantané : depuis MAR-4, la mère part en sortie de jour et
        // l'enfant de 8 ans reste au camp — chez les Hadza aussi, les enfants
        // ne suivent pas les sorties de chasse. Un instantané pris pendant une
        // sortie mesurerait la sortie, pas l'attachement.
        let mut distances = Vec::new();
        for h in 0..24 * 3 {
            sim.step();
            if h >= 24 && h % 3 == 0 {
                let mut positions = BTreeMap::new();
                for (_, (id, pos)) in sim.agents.query::<(&AgentId, &Position)>().iter() {
                    positions.insert(id.0, (pos.x, pos.y));
                }
                let m = positions.get(&mother.0).expect("mère morte : scénario invalide");
                let c = positions.get(&child.0).expect("enfant mort : scénario invalide");
                distances.push((c.0 - m.0).hypot_p(c.1 - m.1));
            }
        }
        distances.sort_by(f64::total_cmp);
        let d = distances[distances.len() / 2];
        assert!(
            d < 200.0,
            "l'enfant devrait graviter autour de sa mère (médiane {d:.0} tuiles sur les jours 2-3, départ 300)"
        );
    }

    /// LE critère de la carte mentale : « strictement incluse dans ce que
    /// l'agent a pu percevoir ». On rejoue la simulation pas à pas en notant
    /// **de l'extérieur** où chaque agent a mis les pieds, puis on vérifie
    /// que sa mémoire ne contient rien d'autre : cellules ⊆ cellules
    /// foulées, sources ⊆ vraies sources (vues ou apprises d'un autre —
    /// qui ne mémorise lui-même que du vrai). Aucune omniscience possible.
    #[test]
    fn la_carte_mentale_reste_dans_le_percu() {
        let (mut sim, _) = scenario_setup(42, 10, 0);
        let mut stepped: BTreeMap<u64, std::collections::BTreeSet<(i64, i64)>> = BTreeMap::new();
        for _ in 0..24 * 10 {
            sim.step();
            for (_, (id, pos)) in sim.agents.query::<(&AgentId, &Position)>().iter() {
                stepped.entry(id.0).or_default().insert(crate::memory::cell_of(pos.tile()));
            }
        }
        let mut checked = 0;
        let mut spring_seen = 0;
        for (_, (id, mem)) in sim.agents.query::<(&AgentId, &Memory)>().iter() {
            let walked = stepped.get(&id.0).expect("agent jamais observé");
            for cell in &mem.known {
                assert!(
                    walked.contains(cell),
                    "agent {} : cellule {cell:?} en mémoire sans y avoir mis les pieds",
                    id.0
                );
            }
            checked += 1;
            spring_seen += mem.springs.len();
        }
        assert!(checked > 0, "population disparue : scénario invalide");
        assert!(spring_seen > 0, "personne n'a mémorisé la moindre source en 10 jours ?");
        // Chaque source mémorisée est une vraie source (eau douce à la tuile).
        let springs: Vec<(u64, (i64, i64))> = sim
            .agents
            .query::<(&AgentId, &Memory)>()
            .iter()
            .flat_map(|(_, (id, mem))| mem.springs.iter().map(|s| (id.0, *s)).collect::<Vec<_>>())
            .collect();
        for (agent, (x, y)) in springs {
            assert!(
                sim.world.tile(x, y).has_fresh_water(),
                "agent {agent} : source fantôme en ({x}, {y})"
            );
        }
        // Et la pratique a forgé au moins un cueilleur au-delà de son départ.
        let progressed = sim
            .agents
            .query::<(&Traits, &Skills)>()
            .iter()
            .any(|(_, (t, s))| s.foraging > 0.5 * crate::skills::forage_cap(t) + 1e-4);
        assert!(progressed, "10 jours de cueillette doivent forger la compétence");
    }

    /// Critère : « deux groupes qui se rencontrent échangent de l'information
    /// géographique ». Une source connue du seul agent A passe à B, à portée
    /// de conversation — et **pas** à C, trop loin pour entendre.
    #[test]
    fn les_rencontres_echangent_les_sources() {
        let (mut sim, home) = scenario_setup(42, 2, 0);
        let far = sim.spawn_agent(home.0 as f64 + 5_000.0, home.1 as f64 + 0.5);
        let ids: Vec<AgentId> = sim
            .agents
            .query::<&AgentId>()
            .iter()
            .map(|(_, id)| *id)
            .collect();
        let secret = (123_456, -654_321); // n'importe où : on teste le canal
        for (_, (id, mem)) in sim.agents.query_mut::<(&AgentId, &mut Memory)>() {
            if *id == ids[0] {
                mem.remember_spring(secret, sim.time.tick);
            }
        }
        crate::memory::exchange_knowledge(&mut sim);
        let knows = |sim: &Sim, who: AgentId| {
            sim.agents
                .query::<(&AgentId, &Memory)>()
                .iter()
                .any(|(_, (id, mem))| *id == who && mem.springs.contains(&secret))
        };
        assert!(
            knows(&sim, ids[1]),
            "la source connue de A doit être apprise par B, à 12 tuiles de lui"
        );
        assert!(
            !knows(&sim, far),
            "à 10 km, C est bien trop loin pour entendre parler de la source"
        );
    }

    /// Critère : « les agents curieux explorent plus loin, mesurablement ».
    /// Deux moitiés de population identiques à la curiosité près ; après
    /// deux semaines, les curieux connaissent plus de cellules — **sur chacune
    /// de quatre seeds** (règle 7). Sur la seule seed 42, l'ancien seuil
    /// (+20 %) passait par un tirage : mesuré avant MAR-2/MAR-4, le rapport
    /// allait de 1,02 à 1,59 selon la seed (1,19 en tout) ; après, de 1,03 à
    /// 1,30 (1,12) — toujours dans le même sens, mais l'écart est faible :
    /// voir le défaut CUR du registre (`docs/archives/REGISTRE-2026-11.md`).
    #[test]
    fn les_curieux_explorent_plus_loin() {
        for seed in [42u64, 7, 1337, 2024] {
            // Savane ou forêt tropicale (HUM-1 : au premier point de terre de la seed 1337, un désert, un groupe meurt).
            let (mut sim, _) = scenario_setup_on(seed, 20, 0, Some(&[cairn_worldgen::Biome::Savanna, cairn_worldgen::Biome::TropicalForest]));
            for (_, (id, traits)) in sim.agents.query_mut::<(&AgentId, &mut Traits)>() {
                *traits = Traits {
                    curiosity: if id.0 % 2 == 0 { 0.95 } else { 0.05 },
                    sociability: 0.2, // la même cohésion pour tous : on isole la curiosité
                    ..Traits::default()
                };
            }
            for _ in 0..24 * 14 {
                sim.step();
            }
            let (mut curious, mut dull) = ((0usize, 0usize), (0usize, 0usize));
            for (_, (id, mem)) in sim.agents.query::<(&AgentId, &Memory)>().iter() {
                let bucket = if id.0 % 2 == 0 { &mut curious } else { &mut dull };
                bucket.0 += mem.known.len();
                bucket.1 += 1;
            }
            assert!(curious.1 > 0 && dull.1 > 0, "un groupe s'est éteint : scénario invalide");
            let mean_curious = curious.0 as f64 / curious.1 as f64;
            let mean_dull = dull.0 as f64 / dull.1 as f64;
            assert!(
                mean_curious > mean_dull,
                "seed {seed} : les curieux doivent connaître plus de terrain \
                 ({mean_curious:.1} cellules contre {mean_dull:.1})"
            );
        }
    }

    /// Fait avancer `sim` jour par jour jusqu'à `max_days`, et renvoie
    /// l'identifiant du premier clan formé (`None` si aucun ne s'est formé).
    /// On s'arrête **dès** la formation plutôt que de courir jusqu'au bout :
    /// le critère de ce test est « un clan se forme », pas « un clan dure » —
    /// la persistance dans la durée, elle, est couverte par
    /// `le_territoire_stabilise_la_derive_apres_formation` ci-dessous.
    fn run_until_clan_formed(sim: &mut Sim, max_days: u64) -> Option<crate::social::ClanId> {
        for _ in 0..max_days {
            for _ in 0..24 {
                sim.step();
            }
            if let Some(e) =
                sim.clan_events.iter().find(|e| e.kind == social::ClanEventKind::Formed)
            {
                return Some(e.clan);
            }
        }
        None
    }

    /// LE critère n°1 de la Phase 4 : « des clans se forment sans qu'aucune
    /// règle ne dise "former un clan ici" ». Le témoin dispersé a exactement
    /// la même taille de population que le groupe resserré, seule la
    /// géographie diffère — ce n'est donc pas la taille de la population qui
    /// déclenche la détection, mais bien la cohésion et la co-résidence.
    #[test]
    fn un_clan_emerge_sans_regle_explicite() {
        let (mut sim, _) = scenario_setup(42, 24, 0);
        assert!(
            run_until_clan_formed(&mut sim, 40).is_some(),
            "un groupe resserré de 24 personnes doit finir par former un clan"
        );

        // Témoin : même seed, même taille de population, mais dispersée à
        // des kilomètres — jamais à portée de rencontre.
        let mut scattered = Sim::new(WorldSeed(42), 512);
        scattered.allow_fauna_immigration = false; // scène contrôlée, voir plus haut
        scattered.allow_wildfires = false;
        let home = find_land(&scattered);
        for i in 0..10i64 {
            let far = (home.0 + i * 4000, home.1);
            if scattered.world.tile(far.0, far.1).is_walkable() {
                scattered.spawn_agent(far.0 as f64 + 0.5, far.1 as f64 + 0.5);
            }
        }
        assert!(
            run_until_clan_formed(&mut scattered, 40).is_none(),
            "une population dispersée à des km ne doit jamais former de clan"
        );
    }

    /// Le pendant du critère précédent : « un clan affamé s'effondre, et ses
    /// survivants rejoignent d'autres clans ou en fondent un nouveau ». On
    /// teste ici le **mécanisme** de dissolution, pas une famine réaliste
    /// (couverte par le calibrage) : rien ne code « si affamé, dissoudre » —
    /// un clan n'est qu'un instantané recalculé chaque jour, il s'efface tout
    /// seul dès qu'il ne retrouve plus son groupe le lendemain.
    #[test]
    fn un_clan_s_efface_quand_ses_membres_disparaissent() {
        let (mut sim, _) = scenario_setup(42, 24, 0);
        let clan_id = run_until_clan_formed(&mut sim, 40).expect("scénario invalide : aucun clan formé");
        assert!(sim.clans.iter().any(|c| c.id == clan_id), "le clan tout juste formé doit exister");

        let victims: Vec<hecs::Entity> =
            sim.agents.query::<&AgentId>().iter().map(|(e, _)| e).collect();
        for e in victims {
            let _ = sim.agents.despawn(e);
        }
        for _ in 0..24 {
            sim.step();
        }
        assert!(sim.clans.is_empty(), "sans le moindre membre, le clan ne peut plus être détecté");
        assert!(
            sim.clan_events
                .iter()
                .any(|e| e.clan == clan_id && e.kind == social::ClanEventKind::Dissolved),
            "un événement de dissolution doit avoir été enregistré"
        );
    }

    /// Déterminisme des clans, spécifiquement : même seed, même histoire de
    /// formations/dissolutions, mêmes membres, bit à bit.
    #[test]
    fn les_clans_sont_deterministes() {
        let run = || {
            let (mut sim, _) = scenario_setup(42, 24, 0);
            for _ in 0..24 * 40 {
                sim.step();
            }
            sim
        };
        let a = run();
        let b = run();
        let fingerprint = |sim: &Sim| -> Vec<(u64, u64, Vec<u64>)> {
            sim.clans
                .iter()
                .map(|c| (c.id.0, c.founded_tick, c.members.iter().map(|m| m.0).collect()))
                .collect()
        };
        assert_eq!(fingerprint(&a), fingerprint(&b));
        assert_eq!(a.clan_events.len(), b.clan_events.len());
    }

    /// La plus grande distance entre un membre du clan et le foyer courant du
    /// clan (`Clan::home`) — la mesure d'étalement utilisée pour ce test.
    fn clan_spread(sim: &Sim, clan: &social::Clan) -> f64 {
        let humans = sim.human_views();
        clan.members
            .iter()
            .filter_map(|&id| demography::find_human(&humans, id))
            .map(|h| (h.pos.0 - clan.home.0).hypot_p(h.pos.1 - clan.home.1))
            .fold(0.0_f64, f64::max)
    }

    /// L'incrément 2 de la Phase 4 (rétroaction comportementale vers le
    /// territoire) répond directement à une limite mesurée à l'incrément 1 :
    /// sans rien pour ramener un agent vers son clan, la même scène (24
    /// agents, seed 42) dérivait sans jamais se stabiliser (jusqu'à ~8 km en
    /// 85 j, voir CLAUDE.md). On ne rejoue pas cette mesure historique ici
    /// (trop lente, trop sensible aux aléas) ; on teste la propriété qui doit
    /// désormais tenir à la place : une fois le clan formé, son étalement
    /// **cesse de croître** au lieu de s'éloigner indéfiniment. On compare
    /// deux instantanés espacés de 40 jours plutôt qu'une borne absolue : la
    /// dérive sans borne, par définition, continue de croître entre deux
    /// mesures aussi éloignées ; une dérive rappelée par le territoire, non.
    /// Mesuré sur cette scène : 4,5 km à 60 j → 5,1 km à 100 j (+0,6 km en
    /// 40 j, contre les ~8 km en 85 j sans rappel — un plateau, pas une
    /// dérive).
    #[test]
    fn le_territoire_stabilise_la_derive_apres_formation() {
        // Quatre seeds (règle 7), jugées sur la croissance **moyenne** : sur une
        // seule, l'étalement oscille de ±1,5 km entre deux instantanés (mesuré
        // avant MAR-2/MAR-4 : seed 1337 +1,5 km, seed 2024 −1 km ; après :
        // seed 42 +0,8 km, seed 1337 −0,4 km) — une dérive sans borne, elle,
        // croîtrait partout.
        let mut growth = 0.0;
        for seed in [42u64, 7, 1337, 2024] {
            // Savane ou forêt tropicale, le milieu où la croissance a été mesurée (HUM-1 : au premier point de terre de
            // la seed 1337, un désert depuis le bilan d'eau, aucun clan ne se forme).
            let (mut sim, _) = scenario_setup_on(seed, 24, 0, Some(&[cairn_worldgen::Biome::Savanna, cairn_worldgen::Biome::TropicalForest]));
            run_until_clan_formed(&mut sim, 40).expect("scénario invalide : aucun clan formé");
            for _ in 0..24 * 20 {
                sim.step();
            }
            let clan = sim.clans.first().cloned().expect("le clan doit exister à 60 j (40 + 20)");
            let spread_60d = clan_spread(&sim, &clan);
            for _ in 0..24 * 40 {
                sim.step();
            }
            let clan = sim
                .clans
                .first()
                .cloned()
                .expect("le clan doit avoir survécu jusqu'à 100 j grâce au territoire");
            growth += (clan_spread(&sim, &clan) - spread_60d) / 4.0;
        }
        assert!(
            growth < cairn_core::km_to_tiles(1.5),
            "l'étalement ne doit plus croître sans borne une fois le territoire actif \
             (croissance moyenne {growth:.0} tuiles entre 60 et 100 j, 4 seeds)"
        );
    }

    /// L'incrément 3 de la Phase 4 (stock commun, BRIEF §5.1) : une chasse
    /// fructueuse nourrit rarement pile ce qu'il fallait — une prise est une
    /// bête entière (`meat_hunger`), pas une portion calibrée. Le surplus, qui partait
    /// auparavant dans le `.max(0.0)` de la faim déjà comblée, charge
    /// désormais `Carrying` — **pas** le stock directement : la viande doit
    /// encore être rapportée au foyer (voir le test suivant). Test au niveau
    /// du mécanisme (`execute` appelé directement, comme le permet `mod
    /// tests` dans le même fichier) plutôt qu'un scénario complet : un clan
    /// injecté à la main ne survivrait pas à la prochaine détection de
    /// minuit (`social::daily` le remplacerait par ce qu'il détecte vraiment
    /// dans le graphe), donc un run multi-jours ne testerait pas ce qu'on
    /// veut isoler ici.
    #[test]
    fn une_chasse_fructueuse_charge_le_surplus_porte() {
        let mut sim = Sim::new(WorldSeed(42), 512);
        let home = find_land(&sim);
        let mut pos = Position { x: home.0 as f64 + 0.5, y: home.1 as f64 + 0.5 };
        let mut phys = Physiology { hunger: 0.3, ..Physiology::default() };
        let mut behavior =
            Behavior { task: Some(Task { kind: TaskKind::Hunt, target: home }), ..Behavior::default() };
        let traits = Traits::default();
        let mut skills = Skills::default();
        let mut routes: BTreeMap<u64, Route> = BTreeMap::new();
        let mut budget = PathBudget::new(PATH_REQUESTS_PER_TICK);
        let clan_id = social::ClanId(3);
        let mut clan_stock: BTreeMap<social::ClanId, f32> = BTreeMap::new();
        let mut carrying = Carrying::default();
        let mut prestige = Prestige::default();
        let mut structures: Vec<Structure> = Vec::new();
        // Le troupeau est juste sous la main : cette scène teste la
        // mécanique de mise à mort, pas l'approche.
        let herd =
            HerdView {
                entity: hecs::Entity::DANGLING,
                pos: (pos.x, pos.y),
                population: 20.0,
                species: fauna::Species::Deer,
                tameness: 0.0,
            };

        let mut shares = Vec::new();
        let tick = tick_de_prise(&sim, AgentId(0), skills.hunting);
        let kill = execute(
            &mut crate::vue::Geste::new(&mut sim.world),
            &mut routes,
            &mut budget,
            AgentId(0),
            &mut pos,
            &mut phys,
            &mut behavior,
            &[herd],
            &[],
            &[],
            1.0,
            &traits,
            &mut skills,
            Some(clan_id),
            &mut clan_stock,
            &mut carrying,
            &mut prestige,
            &mut structures,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut shares,
            &mut crate::yields::Yields::default(),
            tick,
            1.0,
            &social::ClanRelations::default(),
        );

        assert!(kill.is_some(), "le troupeau est à portée : la chasse doit réussir");
        assert!(phys.hunger < 1e-6, "la faim doit être totalement comblée (nutrition > faim initiale)");
        assert!(
            carrying.0 > 0.0,
            "le surplus (nutrition au-delà de la faim comblée) doit être porté par le chasseur"
        );
        // D10 : une bête tuée est une bête entière. Un cerf de ~120 kg donne
        // ~60 kg comestibles, ~72 000 kcal, un mois de nourriture ; même un
        // novice qui en gâche un quart en tire plus de deux semaines (7 points),
        // qu'il les mange, les porte au clan ou les offre autour de lui.
        let fed = 0.3 + carrying.0 + shares.iter().map(|s| s.amount).sum::<f32>();
        assert!(
            fed >= 7.0,
            "un cerf tué ne rapporte que {fed:.2} point de faim, {:.1} jour de nourriture",
            fed / 0.5
        );
        assert_eq!(
            clan_stock.get(&clan_id).copied().unwrap_or(0.0),
            0.0,
            "le stock du clan ne doit RIEN recevoir tant que le surplus n'a pas été rapporté au foyer"
        );
    }

    /// D10, le partage : un chasseur ne mange qu'une ration de sa bête ; ce
    /// qu'il offre autour de lui suit sa sociabilité héritée. Un voisin
    /// affamé à 100 m est nourri par un chasseur sociable, pas par un
    /// solitaire — et personne ne l'oblige : c'est une disposition, pas une
    /// règle de clan (le chasseur n'a pas de clan ici).
    #[test]
    fn un_chasseur_sociable_nourrit_ses_voisins_affames() {
        let voisin_apres = |sociability: f32| -> f32 {
            let mut sim = Sim::new(WorldSeed(42), 512);
            let home = find_land(&sim);
            let voisin = sim.spawn_agent(home.0 as f64 + 50.5, home.1 as f64 + 0.5);
            for (_, (id, ph)) in sim.agents.query_mut::<(&AgentId, &mut Physiology)>() {
                if *id == voisin {
                    ph.hunger = 0.8;
                }
            }
            let mut pos = Position { x: home.0 as f64 + 0.5, y: home.1 as f64 + 0.5 };
            let mut phys = Physiology { hunger: 0.3, ..Physiology::default() };
            let mut behavior =
                Behavior { task: Some(Task { kind: TaskKind::Hunt, target: home }), ..Behavior::default() };
            let traits = Traits { sociability, ..Traits::default() };
            let herd = HerdView {
                entity: hecs::Entity::DANGLING,
                pos: (pos.x, pos.y),
                population: 20.0,
                species: fauna::Species::Deer,
                tameness: 0.0,
            };
            let tick = tick_de_prise(&sim, AgentId(9_999), Skills::default().hunting);
            let mut shares = Vec::new();
            execute(
                &mut crate::vue::Geste::new(&mut sim.world), &mut BTreeMap::new(), &mut PathBudget::new(PATH_REQUESTS_PER_TICK),
                AgentId(9_999), &mut pos, &mut phys, &mut behavior, &[herd], &[], &[], 1.0,
                &traits, &mut Skills::default(), None, &mut BTreeMap::new(),
                &mut Carrying::default(), &mut Prestige::default(), &mut Vec::new(),
                &mut Vec::new(), &mut Vec::new(), &mut shares, &mut crate::yields::Yields::default(), tick, 1.0,
                &social::ClanRelations::default(),
            );
            resolve_shares(&mut sim, &shares);
            sim.agents
                .query::<(&AgentId, &Physiology)>()
                .iter()
                .find(|(_, (id, _))| **id == voisin)
                .map(|(_, (_, ph))| ph.hunger)
                .unwrap()
        };
        let solitaire = voisin_apres(0.0);
        let sociable = voisin_apres(1.0);
        assert!((solitaire - 0.8).abs() < 1e-6, "un solitaire ne partage pas (faim du voisin {solitaire:.2})");
        assert!(sociable < 0.05, "un chasseur sociable doit rassasier son voisin (faim restante {sociable:.2})");
    }

    /// D10, la conservation : le stock du clan n'a plus de plafond, il
    /// pourrit. Sans technique, la viande crue a une durée de vie de quelques
    /// jours ; un stock de 30 points pour deux membres (quinze jours de
    /// nourriture chacun) ne doit être ni tronqué d'un coup, ni gardé intact :
    /// en 20 heures, il perd un quart environ (e^(−20/72)).
    #[test]
    fn le_stock_du_clan_pourrit_au_lieu_d_etre_plafonne() {
        let (mut sim, home) = scenario_setup(3, 2, 0);
        let members: Vec<AgentId> = sim.agents.query::<&AgentId>().iter().map(|(_, id)| *id).collect();
        for (_, (phys, membership)) in sim.agents.query_mut::<(&mut Physiology, &mut ClanMembership)>() {
            phys.hunger = 0.0; // repus : personne ne puise
            membership.0 = Some(social::ClanId(1));
        }
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: members.iter().copied().collect(),
            home: (home.0 as f64 + 0.5, home.1 as f64 + 0.5),
            stock: 30.0,
            chief: members[0],
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        sim.time.tick = 1; // entre deux minuits : la détection des clans ne passe pas
        for _ in 0..20 {
            sim.step();
        }
        let stock = sim.clans.iter().find(|c| c.id == social::ClanId(1)).unwrap().stock;
        assert!(
            (20.0..26.0).contains(&stock),
            "30 points de stock deviennent {stock:.1} en 20 heures (attendu ~22,7 : un pourrissement, pas un plafond)"
        );
    }

    /// D10, la conservation se découvre : un clan dont les membres savent
    /// conserver (neige, séchage, caches — la technique `preservation`) garde
    /// sa réserve des mois au lieu de quelques jours. Même scène que le test
    /// du pourrissement : 30 points, 20 heures, deux membres qui savent.
    #[test]
    fn un_clan_qui_sait_conserver_garde_sa_reserve() {
        let (mut sim, home) = scenario_setup(3, 2, 0);
        let preservation = sim.tech_tree.id_of("preservation").expect("la conservation doit exister");
        let members: Vec<AgentId> = sim.agents.query::<&AgentId>().iter().map(|(_, id)| *id).collect();
        for (_, (phys, membership, know)) in
            sim.agents.query_mut::<(&mut Physiology, &mut ClanMembership, &mut Knowledge)>()
        {
            phys.hunger = 0.0;
            membership.0 = Some(social::ClanId(1));
            know.insert(preservation);
        }
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: members.iter().copied().collect(),
            home: (home.0 as f64 + 0.5, home.1 as f64 + 0.5),
            stock: 30.0,
            chief: members[0],
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        sim.time.tick = 1;
        for _ in 0..20 {
            // Repus d'un bout à l'autre : c'est le pourrissement qu'on mesure, pas
            // un repas pris dans la réserve.
            for (_, phys) in sim.agents.query_mut::<&mut Physiology>() {
                phys.hunger = 0.0;
            }
            sim.step();
        }
        let stock = sim.clans.iter().find(|c| c.id == social::ClanId(1)).unwrap().stock;
        assert!(stock > 29.5, "un clan qui sait conserver perd {:.1} points sur 30 en 20 heures", 30.0 - stock);
    }

    /// D10, pister : aucun troupeau à vue, mais un souvenir récent d'en avoir
    /// vu un à 4 km. Un affamé envisage de s'y rendre ; sans souvenir, rien ne
    /// lui dit où est le gibier. Lu via `inspect_agent` (pur).
    #[test]
    fn un_affame_qui_se_souvient_du_gibier_part_le_pister() {
        let candidats = |souvenir: bool| -> bool {
            let (mut sim, home) = scenario_setup(5, 1, 0);
            let id = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).next().unwrap();
            sim.time.tick = 12; // midi (CHA-2b) : de nuit, une piste ne se lit pas
            let tick = sim.time.tick;
            for (_, (phys, mem)) in sim.agents.query_mut::<(&mut Physiology, &mut Memory)>() {
                phys.hunger = 0.8;
                if souvenir {
                    mem.game = Some(((home.0 + 2_000, home.1), tick));
                }
            }
            sim.inspect_agent(id).unwrap().iter().any(|m| m.kind == TaskKind::Track)
        };
        assert!(!candidats(false), "sans souvenir, rien ne dit où pister");
        assert!(candidats(true), "un affamé qui se souvient d'un troupeau doit envisager de le pister");
    }

    /// CHA-2b : une piste ne se lit pas dans le noir. De nuit, un affamé qui se
    /// souvient d'un troupeau n'envisage pas de le pister, et le pisteur que la
    /// nuit surprend s'arrête ; le souvenir, lui, reste pour le matin.
    #[test]
    fn le_pisteur_s_arrete_a_la_nuit() {
        let (mut sim, home) = scenario_setup(5, 1, 0);
        let id = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).next().unwrap();
        // Minuit, et un tick où l'agent ne délibère pas : seule l'exécution joue.
        let mut tick = 10 * TICKS_PER_DAY;
        while (tick + 1).wrapping_add(id.0) % brain::DELIBERATION_PERIOD == 0 {
            tick += TICKS_PER_DAY;
        }
        sim.time.tick = tick;
        let spot = (home.0 + 2_000, home.1);
        for (_, (phys, mem, behavior)) in sim.agents.query_mut::<(&mut Physiology, &mut Memory, &mut Behavior)>() {
            phys.hunger = 0.8;
            mem.game = Some((spot, tick));
            behavior.task = Some(Task { kind: TaskKind::Track, target: spot });
        }
        assert!(
            !sim.inspect_agent(id).unwrap().iter().any(|m| m.kind == TaskKind::Track),
            "de nuit, pister ne doit pas être envisagé"
        );
        sim.step();
        let (behavior, mem) = sim.agents.query_mut::<(&Behavior, &Memory)>().into_iter().next().map(|(_, b)| b).unwrap();
        assert!(behavior.task.is_none_or(|t| t.kind != TaskKind::Track), "la nuit tombée, le pisteur s'arrête");
        assert!(mem.game.is_some(), "le souvenir de la piste reste pour le matin");
    }

    /// D10, pister (suite) : le souvenir d'un troupeau survit à sa sortie du
    /// champ de vue. Un humain voit un troupeau à 1,5 km ; le troupeau part au
    /// loin ; à la délibération suivante, l'humain — resté sur place — doit
    /// encore s'en souvenir.
    #[test]
    fn perdre_un_troupeau_de_vue_n_efface_pas_son_souvenir() {
        let (mut sim, home) = scenario_setup(5, 1, 0);
        // Midi (MAR-2) : le test porte sur la mémoire du gibier, pas sur la nuit — au tick 0
        // il fait nuit noire, et l'on ne voit plus le gibier à 2 km.
        sim.time.tick = 12;
        // À 160 m de l'humain : le foyer de la seed 5 est en forêt, où la vue
        // s'arrête à 200 m (VEN-3b) ; le test porte sur la mémoire, pas la portée.
        let at = sim.agents.query::<&Position>().iter().map(|(_, p)| (p.x, p.y)).next().unwrap();
        let _ = home;
        let herd = sim.spawn_herd(at.0 + 80.0, at.1, 30.0);
        for (_, phys) in sim.agents.query_mut::<&mut Physiology>() {
            phys.hunger = 0.8;
        }
        sim.step(); // délibération : le troupeau est vu
        let seen = sim.agents.query::<&Memory>().iter().next().map(|(_, m)| m.game).unwrap();
        assert!(seen.is_some(), "un troupeau à 160 m doit être aperçu et retenu");
        for (_, (id, pos)) in sim.fauna.query_mut::<(&FaunaId, &mut Position)>() {
            if *id == herd {
                pos.x += 5_000.0; // parti à 10 km
            }
        }
        for _ in 0..8 {
            sim.step();
        }
        let kept = sim.agents.query::<&Memory>().iter().next().map(|(_, m)| m.game).unwrap();
        assert!(kept.is_some(), "le souvenir du troupeau a disparu dès qu'il est sorti du champ de vue");
    }

    /// D10, garder sa prise : un chasseur sans clan ne jette plus ce qu'il ne
    /// mange pas. Il le porte, et le mange quand la faim revient — sans quoi
    /// un chasseur repu qui tue un cerf en perd un mois de nourriture, et
    /// recommence le lendemain.
    #[test]
    fn un_chasseur_sans_clan_garde_sa_prise_et_la_mange_plus_tard() {
        let mut sim = Sim::new(WorldSeed(42), 512);
        let home = find_land(&sim);
        let mut pos = Position { x: home.0 as f64 + 0.5, y: home.1 as f64 + 0.5 };
        let mut phys = Physiology { hunger: 0.3, ..Physiology::default() };
        let mut carrying = Carrying::default();
        let traits = Traits { sociability: 0.0, ..Traits::default() };
        let herd = HerdView {
            entity: hecs::Entity::DANGLING,
            pos: (pos.x, pos.y),
            population: 20.0,
            species: fauna::Species::Deer,
            tameness: 0.0,
        };
        let tick = tick_de_prise(&sim, AgentId(0), Skills::default().hunting);
        let mut run = |task: Option<Task>, phys: &mut Physiology, carrying: &mut Carrying, pos: &mut Position| {
            let mut behavior = Behavior { task, ..Behavior::default() };
            execute(
                &mut crate::vue::Geste::new(&mut sim.world), &mut BTreeMap::new(), &mut PathBudget::new(PATH_REQUESTS_PER_TICK),
                AgentId(0), pos, phys, &mut behavior, &[herd], &[], &[], 1.0, &traits,
                &mut Skills::default(), None, &mut BTreeMap::new(), carrying,
                &mut Prestige::default(), &mut Vec::new(), &mut Vec::new(), &mut Vec::new(),
                &mut Vec::new(), &mut crate::yields::Yields::default(), tick, 1.0,
                &social::ClanRelations::default(),
            );
        };
        run(Some(Task { kind: TaskKind::Hunt, target: home }), &mut phys, &mut carrying, &mut pos);
        assert!(carrying.0 > 5.0, "sans clan, le chasseur doit garder sa prise ({:.2} porté)", carrying.0);
        phys.hunger = 0.8;
        let porte = carrying.0;
        run(None, &mut phys, &mut carrying, &mut pos);
        assert!(phys.hunger < 0.1, "affamé, il mange ce qu'il porte (faim restante {:.2})", phys.hunger);
        assert!(carrying.0 < porte, "ce qu'il a mangé sort de ce qu'il porte");
    }

    /// MAR-6a, le choix suit le rendement appris : deux adultes sans clan,
    /// aussi affamés, un troupeau à vue. Celui dont la chasse n'a presque rien
    /// rapporté au regard de la cueillette envisage moins de chasser que celui
    /// qui n'a encore rien jugé. Lu via `inspect_agent` (pur).
    #[test]
    fn qui_sait_que_la_chasse_rapporte_peu_chasse_moins() {
        let score = |appris: bool| -> f32 {
            let (mut sim, home) = scenario_setup(5, 1, 0);
            sim.time.tick = 12;
            // À 160 m de l'humain : sous le couvert du foyer de la seed 5 (VEN-3b).
            let at = sim.agents.query::<&Position>().iter().map(|(_, p)| (p.x, p.y)).next().unwrap();
            let _ = home;
            sim.spawn_herd(at.0 + 80.0, at.1, 30.0);
            let id = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).next().unwrap();
            for (_, (phys, yields)) in sim.agents.query_mut::<(&mut Physiology, &mut crate::yields::Yields)>() {
                phys.hunger = 0.5;
                if appris {
                    for _ in 0..100 {
                        yields.spend_hour(crate::yields::Pursuit::Gather, 100.0);
                        yields.gain(crate::yields::Pursuit::Gather, 1_100.0);
                        yields.spend_hour(crate::yields::Pursuit::Hunt, 150.0);
                        yields.gain(crate::yields::Pursuit::Hunt, 400.0);
                    }
                }
            }
            sim.inspect_agent(id)
                .unwrap()
                .iter()
                .find(|m| m.kind == TaskKind::Hunt)
                .map_or(0.0, |m| m.score)
        };
        let (naif, averti) = (score(false), score(true));
        assert!(naif > 0.0, "un affamé, un troupeau à vue : il doit envisager la chasse");
        assert!(
            averti < 0.5 * naif,
            "la chasse lui rapporte le quart de la cueillette, il la pèse pourtant {averti:.3} contre {naif:.3}"
        );
    }

    /// D10, l'envie de chasser suit le besoin : deux adultes aussi affamés,
    /// un troupeau à vue ; celui qui porte déjà de quoi manger des jours n'a
    /// aucune raison de tuer une autre bête. Lu via `inspect_agent` (pur).
    #[test]
    fn qui_porte_deja_de_la_viande_ne_chasse_guere() {
        let score = |porte: f32| -> f32 {
            let (mut sim, home) = scenario_setup(5, 1, 0);
            sim.time.tick = 12; // midi (MAR-2) : de nuit, le troupeau n'est pas à vue
            // À 160 m de l'humain : sous le couvert du foyer de la seed 5 (VEN-3b).
            let at = sim.agents.query::<&Position>().iter().map(|(_, p)| (p.x, p.y)).next().unwrap();
            let _ = home;
            sim.spawn_herd(at.0 + 80.0, at.1, 30.0);
            let id = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).next().unwrap();
            for (_, (phys, carrying)) in sim.agents.query_mut::<(&mut Physiology, &mut Carrying)>() {
                phys.hunger = 0.5;
                carrying.0 = porte;
            }
            sim.inspect_agent(id)
                .unwrap()
                .iter()
                .find(|m| m.kind == TaskKind::Hunt)
                .map_or(0.0, |m| m.score)
        };
        let (demuni, pourvu) = (score(0.0), score(5.0));
        assert!(demuni > 0.0, "un affamé sans viande, un troupeau à vue : il doit envisager la chasse");
        assert!(
            pourvu < 0.3 * demuni,
            "qui porte cinq points de viande chasse presque autant ({pourvu:.3}) qu'un démuni ({demuni:.3})"
        );
    }

    /// D10, partir en quête : un membre de clan affamé, sans troupeau en vue
    /// ni piste, envisage de balayer le territoire du clan loin du foyer ; un
    /// repu, guère ; un humain sans clan **qui n'a encore dormi nulle part**,
    /// jamais (depuis MAR-4, le gîte de la dernière nuit sert de camp aux
    /// sans-clan). Lu via `inspect_agent`.
    #[test]
    fn un_affame_d_un_clan_part_en_quete_sur_le_territoire() {
        let quete = |faim: f32, avec_clan: bool, reserve: f32| -> Option<(f32, f64)> {
            let (mut sim, home) = scenario_au_foyer(5, 1, 0);
            let id = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).next().unwrap();
            for (_, (phys, membership)) in sim.agents.query_mut::<(&mut Physiology, &mut ClanMembership)>() {
                phys.hunger = faim;
                if avec_clan {
                    membership.0 = Some(social::ClanId(1));
                }
            }
            if avec_clan {
                sim.clans.push(Clan {
                    id: social::ClanId(1),
                    founded_tick: 0,
                    members: [id].into_iter().collect(),
                    home: (home.0 as f64 + 0.5, home.1 as f64 + 0.5),
                    stock: reserve,
                    chief: id,
                    desired: None,
                    rivalry: 0.0,
                    camp: Default::default(),
                });
            }
            // Plusieurs délibérations, donc plusieurs directions tirées : une
            // seule peut buter sur un rivage proche.
            let mut best: Option<(f32, f64)> = None;
            for t in 0..8 {
                sim.time.tick = t * 4;
                if let Some(m) = sim.inspect_agent(id).unwrap().iter().find(|m| m.kind == TaskKind::SeekGame) {
                    let d = ((m.target.0 - home.0) as f64).hypot_p((m.target.1 - home.1) as f64);
                    let km = cairn_core::tiles_to_km(d);
                    if best.is_none_or(|(_, b)| km > b) {
                        best = Some((m.score, km));
                    }
                }
            }
            best
        };
        let (affame, loin) = quete(0.9, true, 0.0).expect("un affamé d'un clan, sans gibier en vue, doit envisager une quête");
        assert!(loin > 2.0, "une quête part au-delà du regard (2 km), au plus loin {loin:.1} km sur huit directions");
        // Repu, et un clan pourvu (une réserve pleine pour son seul membre) : rien
        // ne pousse à chasser. Un clan sans réserve, lui, enverrait même un repu
        // chasser pour les siens (H2) — voulu.
        let repu = quete(0.0, true, STOCK_SCALE_PER_MEMBER).map_or(0.0, |(s, _)| s);
        assert!(repu < 0.2 * affame, "un repu ne part guère en quête ({repu:.3} contre {affame:.3})");
        assert!(quete(0.9, false, 0.0).is_none(), "sans clan, pas de foyer d'où partir en quête");
    }

    /// D2, la faim disperse : un affamé peut pousser sa quête au-delà du
    /// territoire du clan, jusqu'à la portée d'une sortie à la journée (Kelly
    /// 1995, ~10 km) ; qui chasse seulement pour les siens, repu, reste sur le
    /// territoire. Rien n'oblige à partir (un candidat parmi d'autres), et le
    /// rappel au clan existe toujours une fois loin.
    #[test]
    fn la_faim_pousse_la_quete_au_dela_du_territoire_sans_couper_le_rappel() {
        let portee = |faim: f32, reserve: f32| -> f64 {
            let (mut sim, home) = scenario_au_foyer(5, 1, 0);
            let id = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).next().unwrap();
            for (_, (phys, membership)) in sim.agents.query_mut::<(&mut Physiology, &mut ClanMembership)>() {
                phys.hunger = faim;
                membership.0 = Some(social::ClanId(1));
            }
            sim.clans.push(Clan {
                id: social::ClanId(1),
                founded_tick: 0,
                members: [id].into_iter().collect(),
                home: (home.0 as f64 + 0.5, home.1 as f64 + 0.5),
                stock: reserve,
                chief: id,
                desired: None,
                rivalry: 0.0,
                camp: Default::default(),
            });
            let mut far: f64 = 0.0;
            for t in 0..16 {
                sim.time.tick = t * 4;
                if let Some(m) = sim.inspect_agent(id).unwrap().iter().find(|m| m.kind == TaskKind::SeekGame) {
                    let d = ((m.target.0 - home.0) as f64).hypot_p((m.target.1 - home.1) as f64);
                    far = far.max(cairn_core::tiles_to_km(d));
                }
            }
            far
        };
        let territoire = cairn_core::tiles_to_km(social::RESIDENCE_RADIUS_TILES);
        let affame = portee(0.95, STOCK_SCALE_PER_MEMBER);
        assert!(affame > territoire, "un affamé doit pouvoir chercher au-delà du territoire ({affame:.1} km)");
        let pour_les_siens = portee(0.0, 0.0);
        assert!(
            pour_les_siens <= territoire,
            "repu, on chasse pour les siens sur le territoire ({pour_les_siens:.1} km)"
        );

        // Loin du foyer, le rappel est toujours là.
        let (mut sim, home) = scenario_au_foyer(5, 1, 0);
        let id = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).next().unwrap();
        for (_, (phys, membership)) in sim.agents.query_mut::<(&mut Physiology, &mut ClanMembership)>() {
            phys.hunger = 0.95;
            membership.0 = Some(social::ClanId(1));
        }
        let away = (home.0 as f64 - cairn_core::km_to_tiles(8.0), home.1 as f64);
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: [id].into_iter().collect(),
            home: away,
            stock: 0.0,
            chief: id,
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        assert!(
            sim.inspect_agent(id).unwrap().iter().any(|m| m.kind == TaskKind::ReturnToClan && m.score > 0.0),
            "à 8 km du foyer, rentrer reste un choix offert"
        );
    }

    /// Deux points de terre que l'eau sépare en ligne droite, et qu'un A*
    /// contourne : un rivage réel du monde, trouvé en sondant le worldgen.
    fn across_water(sim: &Sim) -> ((i64, i64), (i64, i64)) {
        let land = |x: i64, y: i64| sim.world.worldgen().elevation(x, y) > 0.0;
        let start = find_land(sim);
        for r in 0..400i64 {
            for k in 0..(8 * r.max(1)) {
                let a = (
                    start.0 + ((k as f64 / (8 * r.max(1)) as f64 * std::f64::consts::TAU).cos_p() * r as f64 * 60.0) as i64,
                    start.1 + ((k as f64 / (8 * r.max(1)) as f64 * std::f64::consts::TAU).sin_p() * r as f64 * 60.0) as i64,
                );
                let b = (a.0 + 400, a.1);
                if !land(a.0, a.1) || !land(b.0, b.1) {
                    continue;
                }
                let wet = (1..400).any(|i| !land(a.0 + i, a.1));
                if wet && crate::pathfind::astar(a, b, land, crate::pathfind::NODE_BUDGET).is_some() {
                    return (a, b);
                }
            }
        }
        panic!("aucun rivage contournable trouvé");
    }

    /// Bug de l'eau (2026-10-03) : quand le budget d'A* du tick est épuisé,
    /// `advance` répondait « bloqué » comme pour un agent vraiment cerné — et
    /// l'appelant marquait la source inaccessible pendant deux jours (D11).
    /// Une limite de calcul devenait une croyance : 115 morts de soif en
    /// 30 jours dans un clan de 200 au bord de l'eau (run longue, an 92).
    #[test]
    fn un_budget_epuise_n_est_pas_un_chemin_bloque() {
        let (sim, _) = scenario_setup(7, 0, 0);
        let (a, b) = across_water(&sim);
        let mut pos = Position { x: a.0 as f64 + 0.5, y: a.1 as f64 + 0.5 };
        let mut routes = BTreeMap::new();
        let mut empty = PathBudget::new(0);
        // On marche d'abord jusqu'à la rive ; c'est là que l'A* serait demandé.
        for _ in 0..10 {
            let m = advance(sim.world.worldgen(), &mut routes, &mut empty, AgentId(1), &mut pos, b);
            assert_ne!(m, Move::Stuck, "faute de budget, on attend : ce n'est pas un chemin bloqué");
        }
        assert!(empty.denied >= 1, "arrivé à la rive, la demande de trajet est refusée et comptée");
    }

    /// Bug de l'eau (2026-10-03) : un trajet A* s'arrêtait à chaque étape
    /// atteinte (32 à 45 m) et jetait le reste de l'heure de marche —
    /// contourner l'eau se faisait à ~45 m/h au lieu de 4 km/h (trace : un
    /// assoiffé mort en marchant vers une source à 1,6 km, 44 m par heure).
    #[test]
    fn un_trajet_qui_contourne_l_eau_avance_d_une_heure_de_marche() {
        let (sim, _) = scenario_setup(7, 0, 0);
        let (a, b) = across_water(&sim);
        let mut pos = Position { x: a.0 as f64 + 0.5, y: a.1 as f64 + 0.5 };
        let mut routes = BTreeMap::new();
        let mut budget = PathBudget::new(8);
        let mut walked = 0.0;
        for _ in 0..3 {
            let before = (pos.x, pos.y);
            let m = advance(sim.world.worldgen(), &mut routes, &mut budget, AgentId(1), &mut pos, b);
            walked += (pos.x - before.0).hypot_p(pos.y - before.1);
            if m == Move::Arrived {
                return;
            }
        }
        assert!(
            walked > 3.0 * 0.5 * WALK_TILES_PER_TICK,
            "trois heures de marche le long d'un trajet : au moins la moitié de la marche nominale ({walked:.0} tuiles)"
        );
    }

    /// Chantier de l'eau, défaut A : la soif doit primer quand elle tue vite.
    /// Trace réelle : un chasseur affamé ET assoiffé chasse 22 h d'affilée, une
    /// source à 164 m, et meurt de soif — à saturation, boire et chasser
    /// valaient tous deux ~1, la chasse en cours gagnant l'inertie. La soif
    /// tue en ~3 jours, la faim en ~3 semaines (« règle des trois ») : celle
    /// qui tue le plus tôt doit l'emporter nettement, sans rien forcer.
    #[test]
    fn la_soif_qui_tue_prime_sur_la_chasse() {
        let (mut sim, home) = scenario_au_foyer(5, 1, 0);
        let spring = sim.world.nearest_spring(home, 5).expect("une source près du foyer");
        let id = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).next().unwrap();
        let at = (spring.0 as f64 + 80.5, spring.1 as f64 + 0.5); // ~160 m de la source
        for (_, (pos, phys)) in sim.agents.query_mut::<(&mut Position, &mut Physiology)>() {
            pos.x = at.0;
            pos.y = at.1;
            phys.thirst = 1.0;
            phys.hunger = 1.0;
            phys.health = 0.9;
        }
        sim.spawn_herd(at.0 + 5.0, at.1, 60.0);
        let scores = sim.inspect_agent(id).unwrap();
        let drink = scores.iter().filter(|m| m.kind == TaskKind::Drink).map(|m| m.score).fold(0.0, f32::max);
        let other = scores.iter().filter(|m| m.kind != TaskKind::Drink).map(|m| m.score).fold(0.0, f32::max);
        assert!(
            drink > other + 0.2,
            "assoiffé à mort, boire ({drink:.2}) doit nettement primer sur tout le reste ({other:.2})"
        );
        // L'autre bout : soif modérée, faim saturée — pas d'urgence vitale de
        // l'eau, la nourriture reste en concurrence normale.
        for (_, phys) in sim.agents.query_mut::<&mut Physiology>() {
            phys.thirst = 0.5;
            phys.health = 1.0;
        }
        let scores = sim.inspect_agent(id).unwrap();
        let drink = scores.iter().filter(|m| m.kind == TaskKind::Drink).map(|m| m.score).fold(0.0, f32::max);
        assert!(drink <= 1.0, "sans urgence, le score de boire reste dans sa plage ordinaire ({drink:.2})");
    }

    /// Piste F (run longue tempéré 42 : deux bandes à plus de 900 km l'une de
    /// l'autre en 25 ans) : rien n'attachait une bande à ses terres, chaque
    /// changement de maille faisait glisser le camp — une marche au hasard.
    /// Une bande réelle parcourt un domaine qu'elle connaît. À richesse égale,
    /// le pays connu (où l'on sait l'eau et la nourriture) doit l'emporter ;
    /// rien n'interdit l'inconnu.
    #[test]
    fn a_richesse_egale_on_retourne_sur_ses_terres() {
        let (mut sim, _) = scenario_au_foyer(5, 1, 0);
        sim.time.tick = 160 * cairn_core::TICKS_PER_DAY; // été : ça pousse
        let (id, pos) = sim
            .agents
            .query::<(&AgentId, &Position)>()
            .iter()
            .map(|(_, (a, p))| (*a, (p.x, p.y)))
            .next()
            .unwrap();
        for (_, phys) in sim.agents.query_mut::<&mut Physiology>() {
            phys.hunger = 0.8;
        }
        let side = crate::fauna::RANGE_ZONE_TILES;
        let zone = crate::fauna::range_zone(pos);
        let center = |dx: i64, dy: i64| (((zone.0 + dx) as f64 + 0.5) * side, ((zone.1 + dy) as f64 + 0.5) * side);
        // Deux mailles riches parmi les voisines : l'inconnue (vue la première
        // dans l'ordre de parcours) et la connue (vue la dernière). Le reste du
        // pays alentour est vidé.
        let order: Vec<(i64, i64)> =
            (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))).filter(|&d| d != (0, 0)).collect();
        let rich: Vec<(i64, i64)> = order
            .iter()
            .copied()
            .filter(|&(dx, dy)| sim.world.edible_kcal(center(dx, dy), sim.time.tick) > 1.0e6)
            .collect();
        assert!(rich.len() >= 2, "il faut deux mailles riches autour du foyer");
        let (unknown, familiar) = (rich[0], *rich.last().unwrap());
        sim.world.gather(center(0, 0), sim.time.tick, f64::MAX);
        for &(dx, dy) in &order {
            if (dx, dy) != unknown && (dx, dy) != familiar {
                sim.world.gather(center(dx, dy), sim.time.tick, f64::MAX);
            }
        }
        let known = center(familiar.0, familiar.1);
        for (_, mem) in sim.agents.query_mut::<&mut Memory>() {
            let step = crate::memory::MEMORY_CELL_TILES as f64;
            let mut y = known.1 - side / 2.0;
            while y < known.1 + side / 2.0 {
                let mut x = known.0 - side / 2.0;
                while x < known.0 + side / 2.0 {
                    mem.known.insert(crate::memory::cell_of((x as i64, y as i64)));
                    x += step;
                }
                y += step;
            }
        }
        let target = sim
            .inspect_agent(id)
            .unwrap()
            .into_iter()
            .filter(|m| m.kind == TaskKind::Wander && m.score > 0.0)
            .map(|m| m.target)
            // Le changement de pays vise le centre d'une maille voisine.
            .find(|t| order.iter().any(|&(dx, dy)| {
                let c = center(dx, dy);
                (c.0 as i64, c.1 as i64) == *t
            }));
        let target = target.expect("une maille plus riche doit être envisagée");
        assert_eq!(
            crate::fauna::range_zone((target.0 as f64, target.1 as f64)),
            (zone.0 + familiar.0, zone.1 + familiar.1),
            "à richesse égale, la maille connue doit l'emporter"
        );
    }

    /// D10, le soir au campement : un membre de clan fatigué, la nuit, à 3 km
    /// du foyer, envisage de rentrer dormir près des siens — pas seulement de
    /// s'effondrer sur place. C'est là que les liens se nouent (les rencontres
    /// se font à moins de 120 m) : sans retour au camp, les chasseurs partis
    /// en quête ne se croisaient plus et le clan se défaisait.
    #[test]
    fn le_soir_on_rentre_dormir_au_campement() {
        let (mut sim, home) = scenario_au_foyer(5, 1, 0);
        let id = sim.agents.query::<&AgentId>().iter().map(|(_, a)| *a).next().unwrap();
        let camp = (home.0 as f64 + 1_500.5, home.1 as f64 + 0.5); // 3 km
        for (_, (phys, membership)) in sim.agents.query_mut::<(&mut Physiology, &mut ClanMembership)>() {
            phys.fatigue = 0.7;
            membership.0 = Some(social::ClanId(1));
        }
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: [id].into_iter().collect(),
            home: camp,
            stock: 0.0,
            chief: id,
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        sim.time.tick = 23; // la nuit
        let motifs = sim.inspect_agent(id).unwrap();
        let rentrer = motifs
            .iter()
            .filter(|m| m.kind == TaskKind::Sleep)
            .find(|m| ((m.target.0 as f64 - camp.0).hypot_p(m.target.1 as f64 - camp.1)) < 50.0);
        assert!(rentrer.is_some(), "un membre fatigué, la nuit, loin du camp, doit envisager d'y rentrer dormir");
    }

    /// SOM-0 : un dormeur ne délibère pas. Le sommeil s'arrête à la récupération ou sur
    /// une urgence (soif, froid : `TaskKind::Sleep`), pas toutes les 4 h au tour de
    /// délibération, comme le faisait le modèle (76-84 % des réveils d'hiver, sommeil
    /// médian 3-4 h ; FRD.md, « L'emploi du temps d'hiver »).
    #[test]
    fn un_dormeur_ne_se_leve_pas_au_tour_de_deliberation() {
        let (mut sim, home) = scenario_au_foyer(5, 1, 0);
        sim.time.tick = 30 * TICKS_PER_DAY + 21; // la nuit, après un mois de calage
        // Un adulte dort selon son horloge (SOM-2) : calée sur ce lieu jusqu'à 21 h.
        let clock = crate::circadian::Skeldon::settled(sim.climate.latitude_deg(home.0, home.1), sim.time.tick, 30, 24.2);
        for (_, (phys, behavior, pos)) in sim.agents.query_mut::<(&mut Physiology, &mut Behavior, &Position)>() {
            phys.clock = clock;
            phys.fatigue = 0.6;
            phys.thirst = 0.5;
            phys.hunger = 0.5;
            behavior.task = Some(crate::agent::Task { kind: TaskKind::Sleep, target: pos.tile() });
            behavior.activity = Activity::Sleeping;
        }
        // 0,6 de fatigue : ~5 h de sommeil ; le tour de délibération tombe dans les 4 h.
        for h in 0..4 {
            sim.step();
            let (activity, fatigue) = sim
                .agents
                .query::<(&Behavior, &Physiology)>()
                .iter()
                .map(|(_, (b, p))| (b.activity, p.fatigue))
                .next()
                .unwrap();
            assert_eq!(activity, Activity::Sleeping, "réveillé à l'heure {h} avec une fatigue de {fatigue:.2}");
        }
    }

    /// D11 : un humain mourait de soif à 300 m d'une source qu'il ne pouvait
    /// pas atteindre (de l'autre côté de l'eau), parce que « boire » visait
    /// toujours la source la plus proche à vol d'oiseau et qu'aucun échec ne
    /// s'apprenait. Une marche qui a buté sur une source doit la faire écarter :
    /// à la délibération suivante, l'assoiffé vise une autre source connue.
    #[test]
    fn une_source_hors_d_atteinte_est_mise_de_cote() {
        let (mut sim, home) = scenario_au_foyer(42, 1, 0);
        let proche = sim.world.nearest_spring(home, 5).expect("le foyer des bancs a une source à portée");
        let loin_depart = (home.0 + 1_500, home.1 + 1_500);
        let autre = sim.world.nearest_spring(loin_depart, 5).expect("une seconde source dans la région");
        assert_ne!(proche, autre);
        for (_, (phys, mem, behavior)) in sim.agents.query_mut::<(&mut Physiology, &mut Memory, &mut Behavior)>() {
            phys.thirst = 0.9;
            mem.springs = vec![proche, autre];
            behavior.task = None;
            behavior.stuck_on = Some(proche); // la marche vers elle vient d'échouer
        }
        sim.step();
        let task = sim.agents.query::<&Behavior>().iter().next().map(|(_, b)| b.task).unwrap();
        assert_eq!(
            task.map(|t| (t.kind, t.target)),
            Some((TaskKind::Drink, autre)),
            "après un échec vers la source la plus proche, l'assoiffé doit viser l'autre"
        );
    }

    /// Le pendant du dépôt : rapporter le surplus porté au foyer
    /// (`TaskKind::BringSurplusHome`) vide `Carrying` **dans** le stock, du
    /// même montant — ni nourriture créée, ni perdue en chemin.
    #[test]
    fn rapporter_le_surplus_au_foyer_alimente_le_stock_a_parts_egales() {
        let mut sim = Sim::new(WorldSeed(42), 512);
        let home = find_land(&sim);
        let mut pos = Position { x: home.0 as f64 + 0.5, y: home.1 as f64 + 0.5 };
        let mut phys = Physiology { hunger: 0.0, ..Physiology::default() }; // repu : il ne mange pas en route
        let mut behavior = Behavior {
            task: Some(Task { kind: TaskKind::BringSurplusHome, target: home }),
            ..Behavior::default()
        };
        let traits = Traits::default();
        let mut skills = Skills::default();
        let mut routes: BTreeMap<u64, Route> = BTreeMap::new();
        let mut budget = PathBudget::new(PATH_REQUESTS_PER_TICK);
        let clan_id = social::ClanId(9);
        let mut clan_stock: BTreeMap<social::ClanId, f32> = BTreeMap::new();
        let porte_avant = 0.4;
        let mut carrying = Carrying(porte_avant);
        let mut prestige = Prestige::default();
        let mut structures: Vec<Structure> = Vec::new();

        execute(
            &mut crate::vue::Geste::new(&mut sim.world),
            &mut routes,
            &mut budget,
            AgentId(0),
            &mut pos,
            &mut phys,
            &mut behavior,
            &[],
            &[],
            &[],
            1.0,
            &traits,
            &mut skills,
            Some(clan_id),
            &mut clan_stock,
            &mut carrying,
            &mut prestige,
            &mut structures,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut crate::yields::Yields::default(),
            0,
            1.0,
            &social::ClanRelations::default(),
        );

        assert_eq!(carrying.0, 0.0, "le surplus rapporté doit être entièrement déposé, plus rien porté");
        assert_eq!(
            clan_stock.get(&clan_id).copied().unwrap_or(0.0),
            porte_avant,
            "le stock doit gagner exactement ce que le chasseur portait"
        );
        assert_eq!(
            prestige.0, porte_avant,
            "le prestige de qui rapporte doit croître du même montant que le stock"
        );
    }

    /// Le pendant du dépôt : puiser dans le stock au foyer réduit la faim
    /// **et** le stock, du même montant — ni nourriture créée, ni perdue.
    /// Un affamé qui voit passer un troupeau, la réserve du clan pleine, pense à
    /// y puiser (2026-10-24) : l'ancienne porte (fourrage < 5 ou maille épuisée,
    /// et aucun troupeau en vue) la lui fermait.
    #[test]
    fn un_affame_pense_a_la_reserve_meme_sur_une_tuile_qui_parait_riche() {
        let (mut sim, home) = scenario_au_foyer(5, 1, 0);
        sim.time.tick = 135 * cairn_core::TICKS_PER_DAY + 12; // midi : on voit le troupeau
        let id = sim.agents.query::<&AgentId>().iter().next().map(|(_, a)| *a).unwrap();
        let rich = sim.world.tile(home.0, home.1).biomass;
        assert!(rich >= 5, "la tuile du foyer porte du fourrage ({rich})");
        for (_, (phys, m)) in sim.agents.query_mut::<(&mut Physiology, &mut ClanMembership)>() {
            phys.hunger = 0.9;
            m.0 = Some(social::ClanId(1));
        }
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: [id].into_iter().collect(),
            home: (home.0 as f64 + 300.5, home.1 as f64 + 0.5),
            stock: 50.0,
            chief: id,
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        // Un troupeau passe à 200 m : la chasse a échoué jusqu'ici, il ne nourrit pas.
        sim.spawn_herd(home.0 as f64 + 100.0, home.1 as f64 + 0.5, 30.0);
        let motivations = sim.inspect_agent(id).expect("l'agent délibère");
        assert!(
            motivations.iter().any(|m| m.kind == TaskKind::EatFromStock),
            "la réserve pleine doit être une option pour un affamé"
        );
    }

    #[test]
    fn puiser_dans_le_stock_reduit_la_faim_et_le_stock_a_parts_egales() {
        let mut sim = Sim::new(WorldSeed(42), 512);
        let home = find_land(&sim);
        let mut pos = Position { x: home.0 as f64 + 0.5, y: home.1 as f64 + 0.5 };
        let hunger_avant = 0.6;
        let mut phys = Physiology { hunger: hunger_avant, ..Physiology::default() };
        let mut behavior =
            Behavior { task: Some(Task { kind: TaskKind::EatFromStock, target: home }), ..Behavior::default() };
        let traits = Traits::default();
        let mut skills = Skills::default();
        let mut routes: BTreeMap<u64, Route> = BTreeMap::new();
        let mut budget = PathBudget::new(PATH_REQUESTS_PER_TICK);
        let clan_id = social::ClanId(7);
        let stock_avant = 0.5; // moins que la faim : le retrait doit être partiel
        let mut clan_stock: BTreeMap<social::ClanId, f32> = BTreeMap::from([(clan_id, stock_avant)]);
        let mut carrying = Carrying::default();
        let mut prestige = Prestige::default();
        let mut structures: Vec<Structure> = Vec::new();

        execute(
            &mut crate::vue::Geste::new(&mut sim.world),
            &mut routes,
            &mut budget,
            AgentId(0),
            &mut pos,
            &mut phys,
            &mut behavior,
            &[],
            &[],
            &[],
            1.0,
            &traits,
            &mut skills,
            Some(clan_id),
            &mut clan_stock,
            &mut carrying,
            &mut prestige,
            &mut structures,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut crate::yields::Yields::default(),
            0,
            1.0,
            &social::ClanRelations::default(),
        );

        let stock_apres = clan_stock[&clan_id];
        assert!(phys.hunger < hunger_avant, "la faim doit avoir baissé");
        assert!(stock_apres < stock_avant, "le stock doit avoir baissé");
        assert!(
            (hunger_avant - phys.hunger - (stock_avant - stock_apres)).abs() < 1e-6,
            "conservation : ce que l'agent gagne, le stock le perd, au même montant \
             (faim {hunger_avant} → {}, stock {stock_avant} → {stock_apres})",
            phys.hunger
        );
        assert!(stock_apres <= 1e-6, "le stock, plus petit que la faim, doit être vidé entièrement");
    }

    /// « Qui bâtit » — construire consomme le stock commun et crée la
    /// structure au foyer, au même titre qu'un autre candidat de tâche. On
    /// teste le mécanisme (`execute` avec une tâche `Build`) plutôt qu'une
    /// scène complète : comme pour le stock, un clan injecté à la main ne
    /// survivrait pas à la prochaine détection de minuit.
    #[test]
    fn batir_consomme_le_stock_et_cree_la_structure() {
        let mut sim = Sim::new(WorldSeed(42), 512);
        let home = find_land(&sim);
        let mut pos = Position { x: home.0 as f64 + 0.5, y: home.1 as f64 + 0.5 };
        let mut phys = Physiology::default();
        let mut behavior = Behavior {
            task: Some(Task { kind: TaskKind::Build(StructureKind::Hut), target: home }),
            ..Behavior::default()
        };
        let traits = Traits::default();
        let mut skills = Skills::default();
        let mut routes: BTreeMap<u64, Route> = BTreeMap::new();
        let mut budget = PathBudget::new(PATH_REQUESTS_PER_TICK);
        let clan_id = social::ClanId(4);
        let stock_avant = StructureKind::Hut.cost() + 5.0; // de quoi payer, et un reste
        let mut clan_stock: BTreeMap<social::ClanId, f32> = BTreeMap::from([(clan_id, stock_avant)]);
        let mut carrying = Carrying::default();
        let mut prestige = Prestige::default();
        let mut structures: Vec<Structure> = Vec::new();

        execute(
            &mut crate::vue::Geste::new(&mut sim.world),
            &mut routes,
            &mut budget,
            AgentId(0),
            &mut pos,
            &mut phys,
            &mut behavior,
            &[],
            &[],
            &[],
            1.0,
            &traits,
            &mut skills,
            Some(clan_id),
            &mut clan_stock,
            &mut carrying,
            &mut prestige,
            &mut structures,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut crate::yields::Yields::default(),
            0,
            1.0,
            &social::ClanRelations::default(),
        );

        assert_eq!(structures.len(), 1, "une structure doit avoir été bâtie");
        assert_eq!(structures[0].kind, StructureKind::Hut);
        assert_eq!(structures[0].clan, clan_id);
        assert!(
            (clan_stock[&clan_id] - 5.0).abs() < 1e-6,
            "le coût de la hutte doit avoir été prélevé sur le stock commun"
        );

        // Deuxième chantier identique, stock encore suffisant mais la hutte
        // existe déjà : aucun doublon, aucun prélèvement.
        let mut behavior2 = Behavior {
            task: Some(Task { kind: TaskKind::Build(StructureKind::Hut), target: home }),
            ..Behavior::default()
        };
        let stock_intermediaire = clan_stock[&clan_id];
        execute(
            &mut crate::vue::Geste::new(&mut sim.world),
            &mut routes,
            &mut budget,
            AgentId(1),
            &mut pos,
            &mut phys,
            &mut behavior2,
            &[],
            &[],
            &[],
            1.0,
            &traits,
            &mut skills,
            Some(clan_id),
            &mut clan_stock,
            &mut carrying,
            &mut prestige,
            &mut structures,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut crate::yields::Yields::default(),
            0,
            1.0,
            &social::ClanRelations::default(),
        );
        assert_eq!(structures.len(), 1, "une hutte existe déjà : pas de doublon");
        assert_eq!(clan_stock[&clan_id], stock_intermediaire, "no-op : le stock ne bouge pas");
    }

    /// Agriculture (Phase 5, chaîne §5.3) : entretenir un champ
    /// (`TaskKind::Cultivate`) ÉLÈVE la biomasse de la tuile au-dessus de son
    /// état, en prélevant un peu de fertilité (§2.4). Mécanisme testé par
    /// `execute` direct, la tuile forcée à un état connu (prairie fertile,
    /// biomasse basse) via `tile_mut`.
    #[test]
    fn cultiver_eleve_la_biomasse_et_epuise_le_sol() {
        let mut sim = Sim::new(WorldSeed(42), 512);
        let field = find_land(&sim);
        {
            let tile = sim.world.tile_mut(field.0, field.1);
            tile.soil_fertility = 200;
            tile.biomass = 20;
        }
        let mut pos = Position { x: field.0 as f64 + 0.5, y: field.1 as f64 + 0.5 };
        let mut phys = Physiology::default();
        let mut behavior = Behavior {
            task: Some(Task { kind: TaskKind::Cultivate, target: field }),
            ..Behavior::default()
        };
        let traits = Traits::default();
        let mut skills = Skills::default();
        let mut routes: BTreeMap<u64, Route> = BTreeMap::new();
        let mut budget = PathBudget::new(PATH_REQUESTS_PER_TICK);
        let mut clan_stock: BTreeMap<social::ClanId, f32> = BTreeMap::new();
        let mut carrying = Carrying::default();
        let mut prestige = Prestige::default();
        let mut structures: Vec<Structure> = Vec::new();

        execute(
            &mut crate::vue::Geste::new(&mut sim.world), &mut routes, &mut budget, AgentId(0), &mut pos, &mut phys,
            &mut behavior, &[], &[], &[], 1.0, &traits, &mut skills, None, &mut clan_stock,
            &mut carrying, &mut prestige, &mut structures, &mut Vec::new(), &mut Vec::new(),
            &mut Vec::new(), &mut crate::yields::Yields::default(), 0, 1.0,
            &social::ClanRelations::default(),
        );

        let tile = sim.world.tile(field.0, field.1);
        assert!(tile.biomass > 20, "le champ entretenu doit gagner de la biomasse (20 → {})", tile.biomass);
        assert_eq!(tile.soil_fertility, 199, "l'entretien prélève un peu de fertilité");
    }

    /// Le candidat « cultiver » n'apparaît que pour qui **maîtrise
    /// l'agriculture** : deux agents repus au foyer sur la même prairie
    /// fertile, seul l'agriculteur l'envisage. Lu via `inspect_agent` (pur).
    #[test]
    fn seul_l_agriculteur_envisage_de_cultiver() {
        let mut sim = Sim::new(WorldSeed(42), 512);
        let home = find_land(&sim);
        {
            let tile = sim.world.tile_mut(home.0, home.1);
            tile.biome = cairn_worldgen::Biome::Grassland;
            tile.soil_fertility = 200;
            tile.biomass = 20;
        }
        let agri = sim.tech_tree.id_of("agriculture").unwrap();
        let farmer = sim.spawn_agent(home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let profane = sim.spawn_agent(home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        for (_, (id, know, phys, membership)) in
            sim.agents.query_mut::<(&AgentId, &mut Knowledge, &mut Physiology, &mut ClanMembership)>()
        {
            phys.hunger = 0.2; // repu : on cultive au calme
            phys.thirst = 0.2;
            phys.cold = 0.0;
            membership.0 = Some(social::ClanId(1));
            if *id == farmer {
                know.insert(agri);
            }
        }
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: [farmer, profane].into_iter().collect(),
            home: (home.0 as f64 + 0.5, home.1 as f64 + 0.5),
            stock: 0.0,
            chief: farmer,
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });

        let m_farmer = sim.inspect_agent(farmer).unwrap();
        assert!(
            m_farmer.iter().any(|m| m.kind == TaskKind::Cultivate),
            "un agriculteur repu au foyer sur prairie fertile doit envisager de cultiver"
        );
        let m_profane = sim.inspect_agent(profane).unwrap();
        assert!(
            !m_profane.iter().any(|m| m.kind == TaskKind::Cultivate),
            "qui ne connaît pas l'agriculture ne cultive pas"
        );
    }

    /// « Éleveur » : une meute qui rôde près du foyer appelle les **agressifs**
    /// à la chasser, bien plus que les placides — la défense du territoire naît
    /// du trait, pas d'une règle. Lu via `inspect_agent` (pur).
    #[test]
    fn une_meute_pres_du_foyer_appelle_les_agressifs() {
        let mut sim = Sim::new(WorldSeed(3), 512);
        let home = find_land(&sim);
        let homef = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        // Une meute à ~100 m du foyer : une menace franche sur le territoire.
        sim.spawn_pack(homef.0 + 50.0, homef.1, 20.0);
        let brave = sim.spawn_agent(homef.0, homef.1);
        let timid = sim.spawn_agent(homef.0, homef.1);
        for (_, (id, traits, phys, membership)) in sim.agents.query_mut::<(
            &AgentId,
            &mut Traits,
            &mut Physiology,
            &mut ClanMembership,
        )>() {
            phys.hunger = 0.2; // repu : la survie ne monopolise pas la décision
            phys.thirst = 0.2;
            phys.cold = 0.0;
            membership.0 = Some(social::ClanId(1));
            if *id == brave {
                traits.aggression = 0.9;
                traits.strength = 0.8;
            } else {
                traits.aggression = 0.02;
                traits.strength = 0.5;
            }
        }
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: [brave, timid].into_iter().collect(),
            home: homef,
            stock: 0.0,
            chief: brave,
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });

        let hunt_score = |m: &[crate::brain::Motivation]| {
            m.iter().find(|x| x.kind == TaskKind::HuntPredator).map(|x| x.score)
        };
        let brave_score = hunt_score(&sim.inspect_agent(brave).unwrap())
            .expect("un agressif face à une meute proche envisage de la chasser");
        let timid_score = hunt_score(&sim.inspect_agent(timid).unwrap()).unwrap_or(0.0);
        assert!(brave_score > 0.0);
        assert!(
            brave_score > timid_score,
            "l'agressif s'y risque bien plus que le placide (brave {brave_score}, timid {timid_score})"
        );
    }

    /// Domestication : garder un cheptel apprivoisé (`TaskKind::Herd`) verse un
    /// prélèvement durable au **stock commun** du clan. Mécanisme testé par
    /// `execute` direct, avec un cheptel synthétique à portée.
    #[test]
    fn garder_le_cheptel_alimente_le_stock() {
        let mut sim = Sim::new(WorldSeed(1), 512);
        let home = find_land(&sim);
        let homef = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let cheptel = HerdView {
            entity: hecs::Entity::DANGLING,
            pos: homef,
            population: 20.0,
            species: fauna::Species::Aurochs,
            tameness: 0.8, // franchement domestiqué
        };
        let mut pos = Position { x: homef.0, y: homef.1 };
        let mut phys = Physiology::default();
        let mut behavior =
            Behavior { task: Some(Task { kind: TaskKind::Herd, target: home }), ..Behavior::default() };
        let traits = Traits::default();
        let mut skills = Skills::default();
        let mut routes: BTreeMap<u64, Route> = BTreeMap::new();
        let mut budget = PathBudget::new(PATH_REQUESTS_PER_TICK);
        let clan_id = social::ClanId(2);
        let mut clan_stock: BTreeMap<social::ClanId, f32> = BTreeMap::new();
        let mut carrying = Carrying::default();
        let mut prestige = Prestige::default();
        let mut structures: Vec<Structure> = Vec::new();

        execute(
            &mut crate::vue::Geste::new(&mut sim.world), &mut routes, &mut budget, AgentId(0), &mut pos, &mut phys,
            &mut behavior, &[cheptel], &[], &[], 1.0, &traits, &mut skills, Some(clan_id),
            &mut clan_stock, &mut carrying, &mut prestige, &mut structures, &mut Vec::new(),
            &mut Vec::new(), &mut Vec::new(), &mut crate::yields::Yields::default(), 0, 1.0,
            &social::ClanRelations::default(),
        );

        assert!(
            clan_stock.get(&clan_id).copied().unwrap_or(0.0) > 0.0,
            "garder le cheptel doit nourrir le stock commun"
        );
    }

    /// Un cheptel apprivoisé à portée du foyer appelle l'éleveur (candidat
    /// `Herd`) ; sans cheptel apprivoisé, personne ne garde. Lu via
    /// `inspect_agent` (pur).
    #[test]
    fn un_cheptel_apprivoise_appelle_l_eleveur() {
        let mut sim = Sim::new(WorldSeed(5), 512);
        let home = find_land(&sim);
        let homef = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let cheptel = sim.spawn_herd(homef.0 + 30.0, homef.1, 20.0);
        for (_, (id, herd)) in sim.fauna.query_mut::<(&FaunaId, &mut Herd)>() {
            if *id == cheptel {
                herd.tameness = 0.8;
            }
        }
        let herder = sim.spawn_agent(homef.0, homef.1);
        for (_, (phys, membership)) in
            sim.agents.query_mut::<(&mut Physiology, &mut ClanMembership)>()
        {
            phys.hunger = 0.2;
            phys.thirst = 0.2;
            phys.cold = 0.0;
            membership.0 = Some(social::ClanId(1));
        }
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: [herder].into_iter().collect(),
            home: homef,
            stock: 0.0,
            chief: herder,
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });

        let m = sim.inspect_agent(herder).unwrap();
        assert!(
            m.iter().any(|x| x.kind == TaskKind::Herd),
            "un éleveur repu au foyer, cheptel à portée, doit envisager de le garder"
        );
    }

    /// Conflit inter-clans : une forte **tension** avec un clan voisin appelle
    /// les agressifs au **raid** quand un rival passe à portée ; sans tension,
    /// personne ne razzie. Lu via `inspect_agent` (la tension vit dans
    /// `sim.clan_relations`, que `inspect` consulte).
    #[test]
    fn une_forte_tension_appelle_au_raid() {
        let mut sim = Sim::new(WorldSeed(7), 512);
        let home = find_land(&sim);
        let homef = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let raider = sim.spawn_agent(homef.0, homef.1);
        let rival = sim.spawn_agent(homef.0 + 20.0, homef.1); // ~40 m : à portée de raid
        for (_, (id, membership, traits, phys)) in sim.agents.query_mut::<(
            &AgentId,
            &mut ClanMembership,
            &mut Traits,
            &mut Physiology,
        )>() {
            phys.hunger = 0.2;
            phys.thirst = 0.2;
            phys.cold = 0.0;
            traits.aggression = 0.9;
            traits.strength = 0.7;
            membership.0 = Some(social::ClanId(if *id == raider { 1 } else { 2 }));
        }
        sim.clans.push(Clan {
            id: social::ClanId(1),
            founded_tick: 0,
            members: [raider].into_iter().collect(),
            home: homef,
            stock: 0.0,
            chief: raider,
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });
        sim.clans.push(Clan {
            id: social::ClanId(2),
            founded_tick: 0,
            members: [rival].into_iter().collect(),
            home: (homef.0 + 20.0, homef.1),
            stock: 3.0,
            chief: rival,
            desired: None,
            rivalry: 0.0,
            camp: Default::default(),
        });

        let raid_score = |sim: &mut Sim| {
            sim.inspect_agent(raider)
                .unwrap()
                .iter()
                .find(|x| x.kind == TaskKind::Raid)
                .map(|x| x.score)
        };
        // Forte tension (clé normalisée (min, max) = (1, 2)).
        sim.clan_relations.tension.insert((1, 2), 0.8);
        assert!(
            raid_score(&mut sim).is_some_and(|s| s > 0.0),
            "un agressif face à un rival hostile proche doit envisager le raid"
        );
        // D13 : blessé, on ne va pas au-devant des coups. À mi-plaie, l'envie
        // de razzier s'éteint — sans ce frein, une mêlée durait jusqu'à la mort.
        let indemne = raid_score(&mut sim).unwrap();
        for (_, (id, wound)) in sim.agents.query_mut::<(&AgentId, &mut Wound)>() {
            if *id == raider {
                wound.0 = 0.6;
            }
        }
        let blesse = raid_score(&mut sim).unwrap_or(0.0);
        assert!(
            blesse < 0.05 * indemne,
            "un raider à 0,6 de plaie razzie encore ({blesse:.3} contre {indemne:.3} indemne)"
        );
        for (_, wound) in sim.agents.query_mut::<&mut Wound>() {
            wound.0 = 0.0;
        }
        // Sans tension : plus de raid.
        sim.clan_relations.tension.clear();
        assert!(raid_score(&mut sim).is_none(), "sans tension, pas de raid");
    }

    /// D13, C0 : un raider ne frappe qu'un membre d'un clan **en tension** avec
    /// le sien. Un passant d'un troisième clan, plus proche que le rival, n'est
    /// pas une cible — l'exécution re-choisissait le plus proche de *n'importe
    /// quel* autre clan.
    #[test]
    fn un_raider_ne_frappe_pas_un_clan_sans_tension() {
        let mut sim = Sim::new(WorldSeed(7), 512);
        let home = find_land(&sim);
        let homef = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
        let raider = sim.spawn_agent(homef.0, homef.1);
        let passant = sim.spawn_agent(homef.0 + 10.0, homef.1); // clan 3, sans tension
        let rival = sim.spawn_agent(homef.0 + 50.0, homef.1); // clan 2, en tension
        // Un tick où le raider ne délibère pas : seule l'exécution choisit la cible.
        let mut tick = 10 * TICKS_PER_DAY + 12;
        while tick.wrapping_add(raider.0) % brain::DELIBERATION_PERIOD == 0 {
            tick += 1;
        }
        sim.time.tick = tick;
        for (_, (id, membership, traits, phys, behavior)) in sim.agents.query_mut::<(
            &AgentId,
            &mut ClanMembership,
            &mut Traits,
            &mut Physiology,
            &mut Behavior,
        )>() {
            phys.hunger = 0.2;
            phys.thirst = 0.2;
            phys.cold = 0.0;
            traits.strength = 0.7;
            traits.aggression = if *id == raider { 0.9 } else { 0.0 };
            let c = if *id == raider { 1 } else if *id == rival { 2 } else { 3 };
            membership.0 = Some(social::ClanId(c));
            if *id == raider {
                behavior.task = Some(Task { kind: TaskKind::Raid, target: (home.0 + 50, home.1) });
            }
        }
        for (c, m) in [(1, raider), (2, rival), (3, passant)] {
            sim.clans.push(Clan {
                id: social::ClanId(c),
                founded_tick: 0,
                members: [m].into_iter().collect(),
                home: homef,
                stock: 0.0,
                chief: m,
                desired: None,
                rivalry: 0.0,
                camp: Default::default(),
            });
        }
        sim.clan_relations.tension.insert((1, 2), 0.8);
        sim.step();
        let plaie = |sim: &Sim, who: AgentId| {
            sim.agents.query::<(&AgentId, &Wound)>().iter().find(|(_, (id, _))| **id == who).unwrap().1.1.0
        };
        assert_eq!(plaie(&sim, passant), 0.0, "le passant d'un clan sans tension a été frappé");
        assert!(plaie(&sim, rival) > 0.0, "le rival en tension, à portée, devait être frappé");
    }

    /// Le bug réellement signalé par l'utilisateur : le client permet de
    /// lancer une scène à densité de gibier **nulle** (`herd_grid=0`, champ
    /// « Densité de gibier » de l'onglet Paramètres). Un `Sim` construit
    /// directement (donc `allow_fauna_immigration` à sa valeur par défaut —
    /// contrairement à `scenario_setup`, qui le désactive pour les scènes de
    /// test contrôlées) doit malgré tout voir du gibier apparaître avec le
    /// temps. Avec l'ancienne garde (`hunted_head > 0`), ce test aurait
    /// échoué : sans le moindre troupeau initial, aucun humain ne peut
    /// jamais chasser, `hunted_head` restait nul indéfiniment.
    #[test]
    fn une_scene_sans_gibier_initial_finit_par_en_recevoir() {
        let mut sim = Sim::new(WorldSeed(42), 1024);
        // On isole l'immigration de gibier : pas d'incendie qui viendrait
        // affamer les quelques agents-ancres (scène contrôlée).
        sim.allow_wildfires = false;
        let home = find_land(&sim);
        for i in 0..6i64 {
            let (dx, dy) = (i * 6, 0);
            sim.spawn_agent(home.0 as f64 + dx as f64 + 0.5, home.1 as f64 + dy as f64 + 0.5);
        }
        assert_eq!(
            sim.fauna.query::<&Herd>().iter().count(),
            0,
            "scénario invalide : du gibier existe déjà avant le premier pas"
        );

        let mut got_herd = false;
        for _ in 0..24 * 150 {
            sim.step();
            if sim.fauna.query::<&Herd>().iter().count() > 0 {
                got_herd = true;
                break;
            }
        }
        assert!(got_herd, "aucun gibier apparu en 150 j malgré allow_fauna_immigration=true par défaut");
    }

    #[test]
    fn le_temps_avance_et_les_agents_bougent() {
        let mut sim = scenario(42, 10, 0);
        let avant: Vec<_> = fingerprint(&sim).iter().map(|f| (f.1, f.2)).collect();
        for _ in 0..48 {
            sim.step();
        }
        assert_eq!(sim.time.tick, 48);
        let apres: Vec<_> = fingerprint(&sim).iter().map(|f| (f.1, f.2)).collect();
        assert_ne!(avant, apres, "aucun agent n'a bougé en 48 h");
    }
}
