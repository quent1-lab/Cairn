//! La faune : troupeaux d'herbivores et meutes de prédateurs (BRIEF §2.4,
//! §3.2), en dynamique proie-prédateur **spatialisée**.
//!
//! **Choix de conception : l'entité est le troupeau, pas l'animal.** Le brief
//! demande une faune « simulée plus légèrement que les humains » (§3.2), et
//! le troupeau est de toute façon l'unité qui se déplace, se scinde et migre.
//! Un troupeau porte donc un **effectif continu** (`f32`) : on obtient la
//! dynamique de Lotka-Volterra sur cet effectif — croissance sur la pâture,
//! pertes par prédation et par chasse — sans payer 10 000 entités, et le
//! steering (§3.2 : machine à états + steering behaviors) s'applique au
//! groupe, ce qui est précisément l'échelle où « cohésion de troupeau » a un
//! sens.
//!
//! Rien n'est scripté ici. Les comportements observables tombent des règles :
//! - le troupeau broute la tuile la plus fournie à sa portée, donc il **laisse
//!   une traînée pâturée derrière lui** et avance vers l'herbe fraîche ;
//! - quand la pâture régionale s'effondre (surpâturage) ou que l'hiver arrête
//!   la croissance, sa satiété chute : il **migre vers le chaud** — la
//!   migration saisonnière n'est pas un calendrier, c'est une conséquence ;
//! - les prédateurs suivent les proies et s'effondrent quand elles manquent ;
//! - un troupeau trop nombreux **fissionne**, un troupeau décimé disparaît.

use cairn_core::Portable;

use cairn_core::{DAYS_PER_YEAR, Pcg32, SimTime, WorldSeed, km_to_tiles, splitmix64};
use cairn_worldgen::Biome;

use crate::agent::Position;
use crate::climate::{Climate, GROWTH_THRESHOLD_C};
use crate::salt;
use crate::world::World;

/// Identifiant stable d'une entité de faune (comme `AgentId` pour les
/// humains) : c'est lui qui nourrit les flux RNG, jamais l'`Entity` de hecs,
/// qui recycle ses slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FaunaId(pub u64);

/// Pas de temps d'un tick, en jours — les taux vitaux s'écrivent par jour.
const DT_DAYS: f32 = 1.0 / 24.0;

// — Démographie des herbivores —

/// Effectif d'un groupe à sa formation (GRP-1b) : les groupes de cerfs réels
/// comptent 2,7 têtes l'été, 6,9 l'hiver (Białowieża). Ce n'est qu'un départ :
/// la taille naît ensuite des scissions et des rencontres.
pub const HERD_START: f32 = 5.0;
/// Sous cet effectif, il ne reste personne : une bête seule est encore un
/// groupe (GRP-1b ; il était de 4, et effaçait des groupes réels de 1 à 3).
pub const HERD_MIN: f32 = 1.0;
/// Scission d'un groupe sauvage (GRP-1b) : par heure, un groupe de n têtes se
/// scinde avec la probabilité `HERD_SPLIT_PER_HEAD2 · n²` (croissance au carré
/// de la taille, chevreuil, Pays et al. 2012). Échelle : un groupe de ~5 vit
/// « quelques heures » (même source) — 3 h donnent 0,2 / 25.
pub const HERD_SPLIT_PER_HEAD2: f32 = 0.008;
/// Portée à laquelle deux groupes de même espèce se voient et se rejoignent
/// (GRP-1b) : ~200 m, la perception en forêt (même source ; plus loin, en
/// terrain ouvert, non modélisé). Une scission pose la fille juste au-delà :
/// les deux parts se perdent de vue.
pub const GROUP_CONTACT_TILES: f64 = km_to_tiles(0.2);
/// Têtes qu'un site reçoit, au placement d'une scène comme à l'immigration
/// (GRP-1a) : l'ancien effectif de départ d'un troupeau, gardé **en têtes**
/// pour que la taille des groupes ne change pas la densité de gibier. Un site
/// reçoit des têtes, pas un nombre de troupeaux ; elles arrivent en groupes de
/// `HERD_START` (`Sim::spawn_heads`).
pub const SITE_HEADS: f32 = 25.0;
// Natalité et mortalité de fond : propres à chaque espèce depuis CAP 3.2
// (`Species::vital`). Elles valaient 0,020 et 0,010 par jour pour toutes —
// r max = 3,6 /an, dix à vingt fois celui d'un ongulé réel.
/// Réserves d'un troupeau (CAP 3.1a) : jours de jeûne complet qui vident une
/// condition pleine. Endurance au jeûne du renne de Svalbard, 85 ± 17 jours
/// (48-137, Tyler ; `SOURCES.md`, section CAP 3.1).
const HERD_RESERVE_DAYS: f32 = 85.0;
/// Jours de ration entière qui remplissent des réserves vides : un été
/// d'engraissement. Choix, non sourcé.
///
/// Avec `HERD_RESERVE_DAYS`, il fixe la part d'entretien de la ration : les
/// réserves suivent `(nourriture − m) / T`, **linéaire** dans la nourriture,
/// pour qu'elles dépendent de ce que le troupeau mange dans la journée et non
/// de la répartition de ses repas. Vides à 0 en 85 j, pleines à 1 en 120 j :
/// m = 120 / (120 + 85) ≈ 0,59 — un troupeau qui trouve 59 % de sa ration ne
/// perd ni ne gagne de réserves. Une ration réelle (2-3 % de la masse) est
/// l'ingestion volontaire, au-dessus de l'entretien : l'ordre de grandeur se
/// défend, la valeur n'est pas sourcée.
const HERD_REFILL_DAYS: f32 = 120.0;
/// Sous cette condition, les réserves d'un adulte ne suffisent plus et la faim
/// le tue. Choix : aucun seuil létal de graisse ou de masse n'a été trouvé.
const HERD_STARVING_CONDITION: f32 = 0.2;
/// Même seuil pour les jeunes de l'année, plus haut : ils meurent de faim les
/// premiers (faons de Rùm en fin d'hiver ; un renne maigre tient ~45 jours de
/// moins sur 85, Svalbard). Choix.
const YOUNG_STARVING_CONDITION: f32 = 0.5;
/// Durée de la saison des naissances après le reverdissement (renne : 80-90 %
/// en 10 jours, saison complète en 4-5 semaines).
const BIRTH_WINDOW_DAYS: u16 = 30;
/// Une seule portée par an : un reverdissement n'ouvre une saison des
/// naissances que si la précédente a commencé il y a au moins ce nombre de
/// jours. Sans cette garde, un troupeau qui suit le front vert vers des mailles
/// plus tardives mettait bas à chaque maille (contre-lecture du jalon 3.1-3.2).
/// Gestation du cerf ~8 mois, du renne ~7,5 ; 300 jours est un choix.
const BIRTH_INTERVAL_DAYS: u32 = 300;
/// Mortalité de faim, par jour, aux réserves nulles : un mois. Choix.
const HERB_STARVE_DEATH_PER_DAY: f32 = 1.0 / 30.0;
/// Biomasse broutée par tête et par tick, étalée sur la tuile et ses voisines.
const GRAZE_PER_HEAD: f32 = 1.0;
/// **Part d'entretien de la ration** : à cette satiété, les réserves ne
/// bougent pas ; en dessous elles se vident, au-dessus elles se remplissent
/// (voir `HERD_REFILL_DAYS`).
pub const HERD_UPKEEP: f32 = HERD_REFILL_DAYS / (HERD_RESERVE_DAYS + HERD_REFILL_DAYS);
/// Part d'entretien du **cerf** dans le bilan en énergie (HIV-1a) :
/// `m = MEm / EI`, entretien sur énergie ingérée à ration entière l'été.
/// Webster 2000 (jeunes mâles captifs ; `SOURCES.md`, « Bilan d'hiver des
/// cervidés ») : EI 0,95, MEm 0,45 ± 0,22 MJ EM/kg^0,75/j, d'où m dans
/// 0,24-0,71 (centre 0,47). La valeur du témoin (0,59) est dans la fourchette
/// et reste celle par défaut (choix de l'utilisateur en attente, HIV.md).
pub const DEER_UPKEEP: f32 = HERD_UPKEEP;
/// Baisse d'appétit d'hiver du **cerf** (HIV-1b), en part de la ration
/// d'été : l'ingestion volontaire baisse l'hiver même à volonté, de 14 %
/// (Webster 2000, EM ingérée, jeunes mâles captifs) à 50 % (Arnold 2019 ;
/// Kay : ×2-3 chez les mâles, moins de ×2 chez les femelles ; `SOURCES.md`,
/// « Bilan d'hiver des cervidés »). 0,34 : la mesure sur des **adultes**
/// (Freudenberger 1994, mâles castrés, luzerne à volonté : 59 contre 89 g
/// MS/kg^0,75/j, digestibilité constante ; décision de l'utilisateur, HIV.md).
/// Le cerf ne perd l'hiver que si `DEER_APPETITE_DROP + DEER_UPKEEP > 1` :
/// pas au m en place (0,59, valeur adulte non sourcée).
pub const DEER_APPETITE_DROP: f32 = 0.34;
/// Dépense de lait de la biche (REP-2), en part de son entretien, payée par
/// faon vivant sur la réserve des mères : plateau au pic jusqu'au jour
/// `LACTATION_PEAK_DAYS` de la saison des naissances, puis linéaire jusqu'au
/// sevrage. Tirée du lait (1,5-2,2 kg/j au pic, 0,5-1 au sevrage ; Loudon
/// 1984, AgResearch), de son énergie (5,8-7,8 MJ/kg d'après sa composition,
/// Arman 1974), d'un rendement EM → lait de 0,6-0,7 (ruminants) et d'un
/// entretien de 24,7 MJ EM/j (biche de 120 kg, DEER NZ) ; le pic est borné
/// par le coût de la paire mère + faon, 1,8-2,8 entretiens (DEER NZ), le faon
/// broutant déjà sa ration entière. Bouts : bas 0,50 → 0,17 en 116 j, haut
/// 0,80 → 0,53 en 190 j (`docs/domaines/faune/chantiers/REP.md`).
///
/// Le faon (REP-3) : né à `calf_birth_kg`, il prend `calf_gain_kg_day`
/// jusqu'au sevrage, puis garde sa masse jusqu'à la mise bas suivante ; sa
/// demande à la maille est `échelle × (masse / 120 kg)^0,75` rations, dont la
/// part du lait décroît de 1 à 0 jusqu'au sevrage. Fourchette : naissance
/// 6,5 (Rùm) à 8,9 kg (élevage), gain 0,26-0,37 kg/j (Loudon 1984), échelle
/// d'ingestion du jeune 1,0 (Kleiber) à 1,4 (83,5 contre 59 g MS/kg^0,75/j,
/// Webster 2000, Freudenberger 1994) ; ici le milieu.
///
/// La mère qui allaite mange plus (REP-3a) : sa demande à la maille monte
/// de `intake_cover × lait × entretien` rations ; elle couvre ainsi cette
/// part de son lait quand elle trouve sa ration entière. Fourchette : sous 1
/// (les caribous allaitants ne couvrent pas leur dépense, Barboza & Parker
/// 2006, Denryter 2020) ; jusqu'à +2 h de pâture par jour chez la biche,
/// ≈ 0,6-0,7 du lait au pic (sur ~10 h de pâture, non sourcé) ; ici 0,65.
pub const DEER_LACTATION: Lactation = Lactation {
    peak: 0.50,
    end: 0.17,
    weaning_days: 116.0,
    calf_birth_kg: 7.7,
    calf_gain_kg_day: 0.31,
    calf_intake_scale: 1.2,
    intake_cover: 0.65,
};
/// Masse de la biche adulte à laquelle se rapporte la ration (kg ; 115-130,
/// DEER NZ ; `Species::daily_ration_kg`).
const DEER_ADULT_KG: f32 = 120.0;
/// Fin du plateau de lait (pic vers 30-40 j après la mise bas).
const LACTATION_PEAK_DAYS: f32 = 35.0;

/// Dépense de lait d'une espèce (REP-2) : voir [`DEER_LACTATION`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lactation {
    /// Part de l'entretien de la mère au pic, jusqu'au jour 35.
    pub peak: f32,
    /// Part au sevrage.
    pub end: f32,
    /// Jours de la saison des naissances au sevrage.
    pub weaning_days: f32,
    /// Le faon (REP-3) : masse à la naissance (kg), gain jusqu'au sevrage
    /// (kg/j), ingestion par kg^0,75 rapportée à celle de l'adulte.
    pub calf_birth_kg: f32,
    pub calf_gain_kg_day: f32,
    pub calf_intake_scale: f32,
    /// Part du lait que la mère couvre en mangeant plus (REP-3a).
    pub intake_cover: f32,
}

impl Lactation {
    /// Dépense de lait par mère suitée, en part de son entretien, `days`
    /// jours après l'ouverture de la saison des naissances.
    pub fn cost(&self, days: f32) -> f32 {
        if days < LACTATION_PEAK_DAYS {
            self.peak
        } else if days < self.weaning_days {
            let t = (days - LACTATION_PEAK_DAYS) / (self.weaning_days - LACTATION_PEAK_DAYS);
            self.peak + (self.end - self.peak) * t
        } else {
            0.0
        }
    }

    /// Ce qu'un faon demande à la maille (REP-3), en rations adultes,
    /// `days` jours après l'ouverture de la saison des naissances : sa part
    /// d'herbe croît avec sa masse et le tarissement du lait ; après le
    /// sevrage, sa masse est figée jusqu'à ce qu'il devienne subadulte.
    pub fn calf_ration(&self, days: f32) -> f32 {
        let t = days.clamp(0.0, self.weaning_days);
        let mass = self.calf_birth_kg + self.calf_gain_kg_day * t;
        let weaned = t / self.weaning_days;
        (self.calf_intake_scale * (mass / DEER_ADULT_KG).powf_p(0.75) * weaned).min(1.0)
    }
}

// — Démographie des prédateurs —

pub const PACK_START: f32 = 5.0;
pub const PACK_MIN: f32 = 1.0;
// La démographie des meutes (CAP 3.3) : la même vie que les troupeaux —
// réserves, une portée par an, jeunes qui meurent de faim les premiers — plus
// la viande de leurs prises et la dispersion des jeunes. Elle remplace une
// croissance `0,42 × prises − 0,020 × effectif` qui exigeait 17,3 prises par
// loup et par an pour seulement se maintenir, quand un loup réel en vit de
// 15 à 25 (mesuré : 13-18 prises par loup et par an, et les loups s'éteignaient
// sur 9 cases sur 12, `CAP.md`).

/// Jours de jeûne qui vident les réserves d'un loup. Choix : les sources ne
/// disent que « plusieurs jours » sans dommage.
const PACK_RESERVE_DAYS: f32 = 30.0;
/// Part d'entretien de la ration d'un loup : 2,7 kg sur 4,5 (seuil de
/// reproduction réussie 2,3-3,2 kg/j, wolf.org) ; d'où des réserves remplies en
/// 45 jours à ration entière.
const PACK_UPKEEP: f32 = 0.6;
/// Ce que l'estomac d'un loup contient au plus : ~10 kg de viande en un repas
/// (CAP 3.3, `SOURCES.md`). Il se vide au rythme de la ration ; la meute ne
/// chasse que l'estomac vide et la carcasse finie : l'apport moyen **sort** de
/// la digestion, aucun plafond de prises n'est posé (règle 10 : les valeurs
/// naissent de l'usage).
const WOLF_STOMACH_KG: f32 = 10.0;
/// Ce que les corbeaux prennent sur une carcasse, kg par jour (18,5 corbeaux
/// en moyenne, 14,1 kg/j ; Kaczensky et al. 2005, Yukon).
const RAVEN_KG_DAY: f32 = 14.0;

/// Mortalité de fond annuelle des adultes : les seules morts **non simulées**
/// hors homme moderne (maladies, accidents, blessures par les proies,
/// vieillesse ; CADRAGE §45.2). La faim (réserves) et les luttes entre meutes
/// (LOU (c5)) sont simulées : les garder ici les comptait deux fois (0,22
/// avant, toute la mortalité de Superior National Forest). Fourchette sourcée
/// 0,05-0,09 (`SOURCES.md`, « morts par cause ») ; le bout haut, 0,22 × 0,42
/// (la part hors faim et luttes de Mech 1977), jusqu'à la mesure (LOU).
/// Louveteaux : un choix (40-60 % meurent la première année, la faim faisant
/// le reste).
pub const WOLF_ADULT_DEATH: f32 = 0.09;
const WOLF_PUP_DEATH: f32 = 0.30;
/// Petits par portée, une portée par meute et par an (Yellowstone, 4,8).
const WOLF_LITTER: f32 = 4.8;
/// Part des yearlings et des adultes qui quittent la meute chaque année
/// (Minnesota : 75 % et 8 %).
const DISPERSAL_YEARLINGS: f32 = 0.75;
const DISPERSAL_ADULTS: f32 = 0.08;

// — Le territoire des prédateurs (CAP 3.3, contre-lecture) —
//
// Il bornait la densité de loups par un plafond posé (0,05 /km², ~10 loups dans
// un disque de 8 km) qui retirait aux loups « en trop » la part de leur
// nourriture : des meutes regroupées sur le même troupeau maigrissaient
// l'estomac plein (part mesurée 0,56-0,8, sous l'entretien 0,6). Le territoire
// est désormais **exclusif** : un troupeau appartient à la meute dont le
// domaine est le plus proche, et une meute ne chasse que les siens. La taille
// d'un domaine et la densité de loups en sortent (règle 10).

/// Rayon du domaine où erre une meute qui ne sent rien (~200 km², dans la
/// fourchette réelle de 100 à 1 000 km² ; Minnesota 78-953 km²). Comme le
/// domaine vital des troupeaux, c'est une fidélité au site, pas une densité :
/// le partage entre meutes, lui, se fait par la proximité des centres.
pub const PREDATOR_TERRITORY_TILES: f64 = km_to_tiles(8.0);

/// Portée à laquelle une meute sent ou voit une proie (1b) : un orignal senti à
/// ~0,4 km sous le vent, la plupart détectés à moins de ~275 m (Mech 1966,
/// Isle Royale ; « 2,4 km » cité ailleurs pour la même observation : non
/// tranché, la valeur précise est retenue).
const PACK_SMELL_TILES: f64 = km_to_tiles(0.4);

/// Pas d'errance d'une meute sans proie en vue, par tick : ~18 km par jour
/// (Alaska, GPS ; 15,4 km/j en Scandinavie). Plus lent que la poursuite.
const PACK_ROAM_STEP_TILES: f64 = km_to_tiles(0.75);

// — Capacité de charge : le domaine vital (chantier de dérive, étape 4) —
//
// La satiété de pâture (`satiation_from_forage`) ne freine à aucune densité :
// mesuré sur 4 seeds (M1-faune), un troupeau trouve toujours une tuile pleine,
// parce qu'une tête consomme 24 unités par jour quand une tuile de forêt en
// repousse 4,2 — ce qui porte la capacité implicite à ~44 000 têtes/km², mille
// fois celle d'une forêt réelle. La natalité montait donc au plafond partout.
//
// Le frein vient d'une seconde satiété, lue à l'échelle où un troupeau vit :
// une **maille de 2 km** (domaine vital mesuré : 1,5 km net sur 15 j). Sa
// production de fourrage se lit dans le **biome** — pas dans le store, qui est
// le coût mesuré de la faune (M2-faune) — et sa demande est la somme des
// rations des têtes qui y paissent, toutes espèces confondues (elles se
// disputent le même fourrage). Aucune capacité n'est écrite : elle émerge du
// rapport entre ce que le pays produit et ce que les bêtes mangent, deux
// grandeurs réelles.

/// Côté de la maille de pâturage, en tuiles (2 km).
pub const RANGE_ZONE_TILES: f64 = km_to_tiles(2.0);

/// Aire d'une maille, en km².
const RANGE_ZONE_KM2: f32 = 4.0;

/// Échantillons par côté pour estimer la production d'une maille (4 × 4, un
/// tous les 500 m). Le biome varie à l'échelle du kilomètre ; seize lectures
/// du worldgen par maille, une seule fois (mise en cache), suffisent.
const RANGE_ZONE_SAMPLES: i64 = 4;

/// g/m²/an → kg/km²/jour (10⁶ m²/km², 10⁻³ kg/g, 365 j/an).
const G_M2_YR_TO_KG_KM2_DAY: f32 = 1000.0 / 365.0;

/// Fourrage **accessible aux herbivores**, en grammes de matière sèche par m²
/// et par an : productivité primaire nette du biome × part que les grands
/// herbivores peuvent en brouter. Ordres de grandeur de la littérature
/// (productivité : Whittaker & Likens ; part broutée : ~5 % en forêt, où
/// l'essentiel est du bois hors d'atteinte, ~20-30 % dans les milieux
/// herbacés), retenus comme point de départ, pas comme mesure.
pub fn accessible_forage_g_m2_yr(biome: Biome) -> f32 {
    use Biome::*;
    match biome {
        Ocean | Coast | Glacier => 0.0,
        HotDesert | ColdDesert => 9.0,  // ~90 × 10 %
        Tundra => 28.0,                 // ~140 × 20 %
        Taiga => 40.0,                  // ~800 × 5 %
        TemperateForest => 60.0,        // ~1 200 × 5 %
        Steppe => 100.0,                // ~350 × 30 %
        TropicalForest => 110.0,        // ~2 200 × 5 %
        Grassland => 180.0,             // ~600 × 30 %
        Savanna => 270.0,               // ~900 × 30 %
    }
}

/// Les deux fourrages d'une maille (HAB (b), `docs/domaines/faune/chantiers/HAB.md`) :
/// l'**herbe** (graminées, laîches) et le **brout** (dicotylédones : feuilles,
/// rameaux, herbacées à larges feuilles ; le lichen y va faute d'un troisième
/// stock), en kg de matière sèche.
pub type Forage = [f32; 2];
/// Indice de l'herbe dans un [`Forage`].
pub const GRASS: usize = 0;
/// Indice du brout dans un [`Forage`].
pub const BROWSE: usize = 1;

/// Part d'herbe de la forêt (tempérée et tropicale). **Choix non sourcé**
/// (CADRAGE §38) : fourchette 0,2-0,5 ; la strate herbacée d'une chênaie
/// produit plus que son sous-bois ligneux, la part des graminées y est
/// inconnue (`docs/domaines/faune/SOURCES.md`).
const FOREST_GRASS_SHARE: f32 = 0.2;
/// Énergie par kilo du fourrage le moins adapté à une espèce (le cerf et le
/// renne sur l'herbe, l'aurochs et la gazelle sur le brout), en part de celle
/// de son bon fourrage. **Choix non sourcé** (CADRAGE §38) : fourchette
/// 0,45-0,75. Seul du qualitatif est connu : le mouton digère mieux l'herbe
/// que le cerf, le cerf un peu mieux la bruyère ; les bovins digèrent mieux un
/// foin pauvre ; la salive des cervidés neutralise mieux les tanins.
const OFF_DIET_VALUE: f32 = 0.45;
/// Ce qu'un ongulé peut ingérer, en multiple de sa ration, quand son fourrage
/// est moins riche : l'ingestion compensatrice, bornée par la panse. Choix :
/// le chevreuil compense un contenu de rumen 0,87 fois moins riche en forêt
/// (König 2020) ; 1/0,87 ≈ 1,15. Le cerf mulet compense le brout en remplissant
/// davantage sa panse ; l'ingestion des bovins est plafonnée par
/// l'encombrement sous ≈ 67 % de digestibilité (`SOURCES.md`).
pub const PANSE_RATION: f32 = 1.15;

/// Part d'herbe dans ce que fait pousser un biome (HAB (b)), le reste étant du
/// brout. **Choix posés** (CADRAGE §38) : prairie, steppe, savane 0,85 ; taïga
/// 0,2 ; toundra 0,35 (le renne y mange 21-36 % de graminoïdes) ; déserts 0,3 ;
/// forêt [`FOREST_GRASS_SHARE`].
pub fn grass_share(biome: Biome) -> f32 {
    use Biome::*;
    match biome {
        Grassland | Steppe | Savanna => 0.85,
        TemperateForest | TropicalForest => FOREST_GRASS_SHARE,
        Taiga => 0.2,
        Tundra => 0.35,
        HotDesert | ColdDesert => 0.3,
        Ocean | Coast | Glacier => 0.0,
    }
}

/// Les herbivores, dans l'ordre des demandes d'une maille ([`ByHerbivore`]).
pub const HERBIVORES: [Species; 4] = [Species::Deer, Species::Aurochs, Species::Gazelle, Species::Reindeer];
/// Une grandeur par herbivore, dans l'ordre de [`HERBIVORES`].
pub type ByHerbivore = [f32; 4];

/// Les bêtes d'une maille mangent pendant un tick (HAB (b)). `want` : ce que
/// chaque espèce doit ingérer ce tick, en kg de son bon fourrage (rations ×
/// têtes × durée du tick). Chaque espèce demande d'abord le fourrage qui lui
/// rapporte le plus, autant qu'il en faut ; puis, pour l'énergie qui manque,
/// l'autre fourrage, dans ce qui reste de sa panse ([`PANSE_RATION`]). À
/// chaque passe, un fourrage se partage au prorata des demandes. Renvoie la
/// satiété de chaque espèce (énergie ingérée ÷ besoin, 0-1 ; 1 sans demande) et
/// les kilos de chaque fourrage qu'elle a mangés (son régime, une sortie).
pub fn share_forage(stock: &mut Forage, want: &ByHerbivore) -> (ByHerbivore, [Forage; 4]) {
    share_forage_with(stock, want, &HERBIVORES.map(Species::forage_value), PANSE_RATION)
}

/// [`share_forage`] pour des valeurs de fourrage et une panse données (le même
/// calcul ; l'intégrateur à une maille de HAB (b) y essaie les bouts des
/// fourchettes sans recompiler).
pub fn share_forage_with(stock: &mut Forage, want: &ByHerbivore, values: &[Forage; 4], panse: f32) -> (ByHerbivore, [Forage; 4]) {
    let mut energy = [0.0f32; 4];
    let mut room: ByHerbivore = std::array::from_fn(|i| panse * want[i]);
    let mut eaten = [[0.0f32; 2]; 4];
    for pass in 0..2 {
        let mut ask = [[0.0f32; 2]; 4];
        let mut total = [0.0f32; 2];
        for i in 0..4 {
            if want[i] <= 0.0 {
                continue;
            }
            let v = values[i];
            let best = if v[BROWSE] > v[GRASS] { BROWSE } else { GRASS };
            let t = if pass == 0 { best } else { 1 - best };
            if v[t] <= 0.0 {
                continue;
            }
            let a = ((want[i] - energy[i]).max(0.0) / v[t]).min(room[i]);
            ask[i][t] = a;
            total[t] += a;
        }
        let mut part = [0.0f32; 2];
        for t in 0..2 {
            if total[t] > 0.0 {
                part[t] = (stock[t] / total[t]).min(1.0);
                stock[t] = (stock[t] - total[t] * part[t]).max(0.0);
            }
        }
        for i in 0..4 {
            let v = values[i];
            for t in 0..2 {
                let got = ask[i][t] * part[t];
                energy[i] += got * v[t];
                room[i] -= got;
                eaten[i][t] += got;
            }
        }
    }
    let satiety = std::array::from_fn(|i| if want[i] > 0.0 { (energy[i] / want[i]).min(1.0) } else { 1.0 });
    (satiety, eaten)
}

/// La maille de pâturage qui contient `pos`.
pub fn range_zone(pos: (f64, f64)) -> (i64, i64) {
    (
        (pos.0 / RANGE_ZONE_TILES).floor() as i64,
        (pos.1 / RANGE_ZONE_TILES).floor() as i64,
    )
}

/// Production de fourrage des mailles de pâturage, en kg/jour. Fonction pure
/// du worldgen, donc mise en cache sans effet sur la trajectoire : le cache ne
/// fait qu'éviter de relire seize fois le biome à chaque tick.
#[derive(Default)]
pub struct Rangeland {
    production: std::collections::BTreeMap<(i64, i64), f32>,
    /// Ce que chaque maille produit les jours de croissance (CAP 3.1b) : pur
    /// du worldgen et du climat, mis en cache.
    pastures: std::collections::BTreeMap<(i64, i64), Pasture>,
    /// Le fourrage sur pied de chaque maille broutée (herbe, brout), et le
    /// dernier jour intégré.
    stocks: std::collections::BTreeMap<(i64, i64), (Forage, u64)>,
    /// Les seize biomes d'échantillon de chaque maille, purs du worldgen
    /// (AGR-1a) : la production, le pâturage et le champ (création, habitat)
    /// lisent les mêmes points ; lus une fois au lieu de trois (≈ 175 µs la
    /// lecture sur la Pi).
    biomes: std::collections::BTreeMap<(i64, i64), [Biome; ZONE_SAMPLES]>,
    /// Observation (HAB (b)) : kilos d'herbe et de brout mangés par chaque
    /// herbivore ([`HERBIVORES`]) depuis le début, en voie B, dans les mailles
    /// surtout herbeuses (`[0]` : la pousse d'herbe au moins égale à celle du
    /// brout) et surtout ligneuses (`[1]`). La simulation ne le lit pas.
    pub diet: [[[f64; 2]; 4]; 2],
    /// Observation (HAB (b), second compteur) : énergie reçue par chaque
    /// herbivore depuis le début, lue sur chaque troupeau (têtes × ration ×
    /// satiété, kg de bon fourrage) ; doit égaler Σ kilos × valeur de `diet`.
    pub fed: [f64; 4],
}

/// Échantillons d'une maille (4 × 4).
pub const ZONE_SAMPLES: usize = (RANGE_ZONE_SAMPLES * RANGE_ZONE_SAMPLES) as usize;

/// Le point d'échantillon `k` de la maille `zone` (tuiles) : ligne `k / 4`,
/// colonne `k % 4`, un tous les 500 m, au milieu de son carré.
pub fn zone_sample(zone: (i64, i64), k: usize) -> (i64, i64) {
    let step = RANGE_ZONE_TILES / RANGE_ZONE_SAMPLES as f64;
    let (i, j) = (k as i64 % RANGE_ZONE_SAMPLES, k as i64 / RANGE_ZONE_SAMPLES);
    let x = (zone.0 as f64 * RANGE_ZONE_TILES + (i as f64 + 0.5) * step) as i64;
    let y = (zone.1 as f64 * RANGE_ZONE_TILES + (j as f64 + 0.5) * step) as i64;
    (x, y)
}

/// Production saisonnière d'une maille : kg MS (herbe, brout) par jour de croissance, et ce
/// qu'il faut pour savoir quels jours poussent (température moyenne des terres,
/// ordonnée du centre). Même règle de saison que la cueillette.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pasture {
    /// kg d'herbe et de brout par unité de poids de pousse (POU-1 : un jour
    /// produit `per_weight × Climate::growth_weight`).
    per_weight: Forage,
    /// Jours de croissance par an (0 : ne pousse jamais ; `DAYS_PER_YEAR` : sans saison).
    growing_days: u32,
    mean_temp: f64,
    x: i64,
    y: i64,
}

impl Pasture {
    /// Rien ne pousse jamais ici (mer, glace, désert nu).
    pub(crate) fn barren(&self) -> bool {
        self.per_weight == [0.0; 2]
    }

    /// Un jour de la vie du fourrage sur pied (perte, puis pousse du jour).
    pub(crate) fn grow(&self, climate: &Climate, kg: Forage, day: u64) -> Forage {
        grow_one_day(climate, self, kg, day as i64)
    }

    /// Ce que la saison dit aux mères ce jour-là (voir [`Rangeland::spring`]).
    pub(crate) fn spring(&self, climate: &Climate, day: u64) -> Spring {
        if self.growing_days >= cairn_core::DAYS_PER_YEAR as u32 {
            return Spring::Continuous;
        }
        // Le printemps **moyen** du lieu, sans l'anomalie du jour (ANO,
        // décision de l'utilisateur du 2026-11-16) : la mise bas se cale sur la
        // photopériode, que l'évolution a réglée sur le printemps moyen. Lire
        // le temps du jour la ferait partir au premier jour doux de l'hiver.
        // Le fourrage, lui, suit le vrai temps : un printemps tardif affame
        // les faons nés à la date habituelle.
        let today = crate::gathering::grows_on_average(climate, self.mean_temp, self.x, self.y, day);
        let yesterday = crate::gathering::grows_on_average(climate, self.mean_temp, self.x, self.y, day.wrapping_sub(1));
        if today && !yesterday { Spring::GreenUp } else { Spring::None }
    }
}

/// Durée de vie du fourrage laissé sur pied, en jours, les jours où il fait
/// plus de [`GROWTH_THRESHOLD_C`] (HER, `docs/domaines/flore/chantiers/HER.md`) :
/// après le pic, l'herbe sur pied se perd vite (chute vers la litière,
/// lessivage, décomposition) ; les relevés d'automne donnent 100 à 270 jours
/// (seconde main, `docs/domaines/flore/SOURCES.md`). Milieu de la fourchette
/// (décision de l'utilisateur, CADRAGE §35).
const FORAGE_PERSISTENCE_WARM_DAYS: f32 = 180.0;
/// …et les jours plus froids : au froid et sous la neige, la perte ralentit
/// (relevés d'hiver : 230 à 2 700 jours, le gros entre 340 et 700 ; la litière
/// se décompose 3 à 4 fois moins vite l'hiver). Milieu. La même loi vaut pour
/// les rameaux et le lichen, sans source.
const FORAGE_PERSISTENCE_COLD_DAYS: f32 = 600.0;

impl Rangeland {
    /// Le fourrage sur pied de chaque maille broutée et son dernier jour
    /// intégré, dans l'ordre des mailles (observation : le témoin T0).
    pub fn stocks(&self) -> impl Iterator<Item = (&(i64, i64), &(Forage, u64))> {
        self.stocks.iter()
    }

    /// Les seize biomes d'échantillon de `zone`, dans l'ordre de
    /// [`zone_sample`], lus au worldgen la première fois.
    pub fn zone_biomes(&mut self, worldgen: &cairn_worldgen::WorldGen, zone: (i64, i64)) -> [Biome; ZONE_SAMPLES] {
        *self.biomes.entry(zone).or_insert_with(|| {
            std::array::from_fn(|k| {
                let (x, y) = zone_sample(zone, k);
                worldgen.biome(x, y)
            })
        })
    }

    pub fn production(&mut self, worldgen: &cairn_worldgen::WorldGen, zone: (i64, i64)) -> f32 {
        if let Some(&p) = self.production.get(&zone) {
            return p;
        }
        let biomes = self.zone_biomes(worldgen, zone);
        let sum = biomes.iter().fold(0.0f32, |a, &b| a + accessible_forage_g_m2_yr(b));
        let mean = sum / ZONE_SAMPLES as f32;
        let p = mean * G_M2_YR_TO_KG_KM2_DAY * RANGE_ZONE_KM2;
        self.production.insert(zone, p);
        p
    }

    pub(crate) fn pasture(&mut self, worldgen: &cairn_worldgen::WorldGen, climate: &Climate, zone: (i64, i64)) -> Pasture {
        if let Some(&p) = self.pastures.get(&zone) {
            return p;
        }
        let biomes = self.zone_biomes(worldgen, zone);
        let p = {
            let (mut g_m2_yr, mut temp, mut land) = ([0.0f32; 2], 0.0f64, 0u32);
            for (k, &biome) in biomes.iter().enumerate() {
                let f = accessible_forage_g_m2_yr(biome);
                g_m2_yr[GRASS] += f * grass_share(biome);
                g_m2_yr[BROWSE] += f * (1.0 - grass_share(biome));
                if accessible_forage_g_m2_yr(biome) > 0.0 {
                    let (x, y) = zone_sample(zone, k);
                    temp += worldgen.mean_temperature(x, y, worldgen.elevation(x, y));
                    land += 1;
                }
            }
            let n = (RANGE_ZONE_SAMPLES * RANGE_ZONE_SAMPLES) as f32;
            let x = ((zone.0 as f64 + 0.5) * RANGE_ZONE_TILES) as i64;
            let y = ((zone.1 as f64 + 0.5) * RANGE_ZONE_TILES) as i64;
            let mean_temp = if land > 0 { temp / f64::from(land) } else { 0.0 };
            let growing_days = (0..cairn_core::DAYS_PER_YEAR)
                .filter(|&d| crate::gathering::grows_on_average(climate, mean_temp, x, y, d))
                .count() as u32;
            // La production se répartit selon la lumière et la chaleur du jour,
            // sur la somme attendue des poids (POU-1, ANO) ; `growing_days`
            // reste celui de la saison moyenne.
            let w = climate.expected_annual_growth_weight(mean_temp, x, y);
            // g/m²/an → kg/km²/an (×1 000), sur 4 km², répartis sur les jours qui poussent.
            let per_weight = g_m2_yr.map(|g| if w > 0.0 { (f64::from(g / n * 1000.0 * RANGE_ZONE_KM2) / w) as f32 } else { 0.0 });
            Pasture { per_weight, growing_days, mean_temp, x, y }
        };
        self.pastures.insert(zone, p);
        p
    }

    /// Le fourrage sur pied de `zone` au jour `today` : il croît les jours de
    /// croissance et se perd tous les jours ; rejoué depuis la dernière visite
    /// (au plus un an, au-delà le passé est oublié, comme pour la cueillette).
    fn stock(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        zone: (i64, i64),
        today: u64,
    ) -> &mut (Forage, u64) {
        let p = self.pasture(worldgen, climate, zone);
        let stock = self.stocks.entry(zone).or_insert(([f32::NAN; 2], today));
        // Première visite, ou plus d'un an sans visite : la maille porte une
        // année de pousse sans broutage, rejouée sur les `DAYS_PER_YEAR` jours qui
        // précèdent, jours négatifs compris (contre-lecture, point 8 : rejouée
        // depuis le jour 0, la maille visitée au jour 135 n'en avait que 135).
        if stock.0[GRASS].is_nan() || today.saturating_sub(stock.1) > DAYS_PER_YEAR {
            *stock = (fresh_stock(climate, &p, today), today);
        }
        while stock.1 < today {
            stock.1 += 1;
            stock.0 = grow_one_day(climate, &p, stock.0, stock.1 as i64);
        }
        stock
    }

    /// Les jours de l'année moyenne (sans anomalie) où `zone` est au froid, à
    /// la température de son fourrage (au plus le seuil de pousse) : ceux où le
    /// fourrage sur pied se perd lentement (HER). Observation pour les bancs ;
    /// la simulation ne la lit pas.
    pub fn cold_days(&mut self, worldgen: &cairn_worldgen::WorldGen, climate: &Climate, zone: (i64, i64)) -> u32 {
        let p = self.pasture(worldgen, climate, zone);
        let quiet = climate.clone().with_anomaly_scale(0.0);
        (0..cairn_core::DAYS_PER_YEAR as i64)
            .filter(|&d| quiet.day_temperature(p.mean_temp, p.x, p.y, d) <= GROWTH_THRESHOLD_C)
            .count() as u32
    }

    /// Le fourrage sur pied d'une maille qui n'a jamais été broutée : une
    /// année de pousse sans broutage avant `day` (CHA-5, mailles du champ).
    pub fn initial_stock(&mut self, worldgen: &cairn_worldgen::WorldGen, climate: &Climate, zone: (i64, i64), day: u64) -> Forage {
        let p = self.pasture(worldgen, climate, zone);
        fresh_stock(climate, &p, day)
    }

    /// Calcule les pâturages de `zones` (triées) qui manquent.
    pub(crate) fn fill_pastures(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        zones: impl Iterator<Item = (i64, i64)>,
    ) {
        let mut known = self.pastures.keys().peekable();
        let missing: Vec<(i64, i64)> = zones
            .filter(|z| {
                while known.next_if(|k| *k < z).is_some() {}
                known.peek().is_none_or(|k| *k != z)
            })
            .collect();
        for z in missing {
            self.pasture(worldgen, climate, z);
        }
    }

    /// Les pâturages connus, dans l'ordre des mailles : à parcourir de front
    /// avec elles, sans une recherche par maille (J2-d2).
    pub(crate) fn pastures(&self) -> impl Iterator<Item = (&(i64, i64), &Pasture)> {
        self.pastures.iter()
    }

    /// Un jour de la vie du fourrage sur pied (perte, puis pousse du jour
    /// `day`), pour le rejeu d'une maille dormante (CHA-5).
    pub fn grow_day(&mut self, worldgen: &cairn_worldgen::WorldGen, climate: &Climate, zone: (i64, i64), kg: Forage, day: u64) -> Forage {
        let p = self.pasture(worldgen, climate, zone);
        grow_one_day(climate, &p, kg, day as i64)
    }

    /// Retire le fourrage sur pied de `zone`, avancé jusqu'à `today` : la
    /// maille s'endort et le champ le garde (CHA-5).
    pub fn take_stock(&mut self, worldgen: &cairn_worldgen::WorldGen, climate: &Climate, zone: (i64, i64), today: u64) -> Forage {
        let kg = self.stock(worldgen, climate, zone, today).0;
        self.stocks.remove(&zone);
        kg
    }

    /// Rend à `zone` le fourrage que le champ a fait vivre jusqu'au jour
    /// `day` : la maille se réveille (CHA-5).
    pub fn put_stock(&mut self, zone: (i64, i64), kg: Forage, day: u64) {
        self.stocks.insert(zone, (kg, day));
    }

    /// Les bêtes de la maille `zone` broutent pendant un tick, pour une demande
    /// de `demand_kg_day` par herbivore (somme des rations, kg/jour) : chaque
    /// espèce mange d'abord son bon fourrage, puis l'autre dans sa panse
    /// ([`share_forage`], HAB (b)). Renvoie la satiété de chaque espèce (0–1).
    pub fn graze(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        zone: (i64, i64),
        time: SimTime,
        demand_kg_day: &ByHerbivore,
    ) -> ByHerbivore {
        if demand_kg_day.iter().all(|&d| d <= 0.0) {
            return [1.0; 4];
        }
        let pw = self.pasture(worldgen, climate, zone).per_weight;
        let open = usize::from(pw[GRASS] < pw[BROWSE]);
        let stock = self.stock(worldgen, climate, zone, time.tick / cairn_core::TICKS_PER_DAY);
        let want = demand_kg_day.map(|d| d * DT_DAYS);
        let (satiety, eaten) = share_forage(&mut stock.0, &want);
        for (diet, kg) in self.diet[open].iter_mut().zip(eaten) {
            diet[GRASS] += f64::from(kg[GRASS]);
            diet[BROWSE] += f64::from(kg[BROWSE]);
        }
        satiety
    }

    /// Jours de croissance par an de la maille `zone` (0 à `DAYS_PER_YEAR`), pur du
    /// worldgen et du climat (instruments).
    pub fn growing_days(&mut self, worldgen: &cairn_worldgen::WorldGen, climate: &Climate, zone: (i64, i64)) -> u32 {
        self.pasture(worldgen, climate, zone).growing_days
    }

    /// Ce que la saison dit aux mères de la maille `zone` ce jour-là (CAP 3.2) :
    /// la pousse reprend-elle aujourd'hui, pousse-t-elle toute l'année, ou
    /// rien de cela. Pur du worldgen et du climat.
    pub fn spring(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        zone: (i64, i64),
        day: u64,
    ) -> Spring {
        self.pasture(worldgen, climate, zone).spring(climate, day)
    }

    /// Fourrage sur pied de `zone` aujourd'hui, en kg, **sans rien écrire**
    /// (instruments).
    pub fn peek_stock(
        &mut self,
        worldgen: &cairn_worldgen::WorldGen,
        climate: &Climate,
        zone: (i64, i64),
        time: SimTime,
    ) -> Forage {
        let saved = self.stocks.get(&zone).copied();
        let kg = self.stock(worldgen, climate, zone, time.tick / cairn_core::TICKS_PER_DAY).0;
        match saved {
            Some(s) => {
                self.stocks.insert(zone, s);
            }
            None => {
                self.stocks.remove(&zone);
            }
        }
        kg
    }

    /// Rien n'a encore été lu ni brouté (AGR-1c : les terres se posent avant).
    pub fn is_untouched(&self) -> bool {
        self.production.is_empty() && self.pastures.is_empty() && self.stocks.is_empty() && self.biomes.is_empty()
    }

    /// Tailles des trois caches (observation de la mémoire).
    pub fn debug_lens(&self) -> [usize; 3] {
        [self.production.len(), self.pastures.len(), self.stocks.len()]
    }

    /// Mailles déjà évaluées (taille du cache).
    pub fn len(&self) -> usize {
        self.production.len()
    }

    pub fn is_empty(&self) -> bool {
        self.production.is_empty()
    }
}

/// Une année de pousse sans broutage, rejouée sur les `DAYS_PER_YEAR` jours qui précèdent
/// `today` (`today − 359 ..= today` ; avant le jour 0, le temps qu'il faisait
/// existe : l'anomalie et la saison se lisent sur des jours négatifs).
fn fresh_stock(climate: &Climate, p: &Pasture, today: u64) -> Forage {
    let mut kg = [0.0f32; 2];
    for d in today as i64 - 359..=today as i64 {
        kg = grow_one_day(climate, p, kg, d);
    }
    kg
}

/// Perte d'un jour, rapide ou lente selon la température du jour (HER), puis
/// la pousse du jour `day`, selon sa lumière et sa chaleur (POU-1) ; la même
/// loi pour l'herbe et le brout (HER, CADRAGE §35.3).
fn grow_one_day(climate: &Climate, p: &Pasture, kg: Forage, day: i64) -> Forage {
    let t = climate.day_temperature(p.mean_temp, p.x, p.y, day);
    let (keep, w) = (forage_keep(t), climate.growth_weight_at(t, p.x, p.y, day) as f32);
    [kg[GRASS] * keep + p.per_weight[GRASS] * w, kg[BROWSE] * keep + p.per_weight[BROWSE] * w]
}

/// La part du fourrage sur pied qui reste au bout d'un jour de température
/// `t` (HER) : e^(−1/τ), τ selon que le jour est au-dessus du seuil de pousse.
fn forage_keep(t: f64) -> f32 {
    let tau = if t > GROWTH_THRESHOLD_C { FORAGE_PERSISTENCE_WARM_DAYS } else { FORAGE_PERSISTENCE_COLD_DAYS };
    (-1.0 / tau).exp_p()
}

// — Déplacements (tuiles par tick, soit par heure) —

/// Dérive d'un troupeau qui broute : ~80 m/h, un pâturage qui avance.
const GRAZE_STEP_TILES: f64 = 40.0;
/// Laisse d'un cheptel ancré (~600 m) : au-delà, il revient vers son foyer
/// (domestication, voir `crate::pastoral`).
const HERD_LEASH_TILES: f64 = km_to_tiles(0.6);
/// Portée d'échantillonnage de l'herbe autour du troupeau (~40 m).
///
/// — **Ramené de 80 à 20 tuiles.** `best_pasture` lit neuf tuiles en croix à
///   cette distance ; à 80, la croix couvrait 160 tuiles de large pour un chunk
///   qui en fait 64, si bien que chaque troupeau touchait jusqu'à **neuf chunks
///   distincts à chaque tick** et forçait la génération paresseuse à
///   matérialiser des tuiles dont personne d'autre n'avait besoin (mesure M1 :
///   216 tuiles générées par tuile réellement lue). La faune pèse 84,8 % du
///   temps de tick et c'est là qu'elle lit le monde.
///
///   À 20, la croix entière tient dans la largeur d'un chunk : les sondes
///   tombent sur celui où le troupeau se trouve déjà, donc résident.
///
///   Ce n'est pas qu'une optimisation : 40 m est aussi plus juste. Un troupeau
///   choisit la touffe voisine, il ne compare pas des pâturages à 160 m. Reste
///   que sa marche en dépend — le départage aléatoire des ex æquo a déjà été
///   nécessaire pour éviter une dérive balistique — donc l'effet sur la
///   dispersion se **mesure**, il ne se suppose pas. —
const GRAZE_SAMPLE_TILES: i64 = 20;
/// Fuite : ~2 km avalés d'un trait.
const FLEE_STEP_TILES: f64 = km_to_tiles(2.0);
/// Distance à laquelle un troupeau détecte une menace (~600 m).
const FLEE_RADIUS_TILES: f64 = km_to_tiles(0.6);
/// **Souffle** : après un galop, le troupeau est à bout et ne peut plus
/// détaler pendant ces quelques heures — il reste sur ses gardes, sans
/// paître.
///
/// Cette limite n'est pas un détail d'équilibrage, c'est *le* mécanisme qui
/// rend la chasse humaine possible : une bête court plus vite qu'un homme
/// mais pas plus longtemps. Le chasseur qui marche sans relâche finit par la
/// rejoindre — c'est la **chasse à l'épuisement**, la plus ancienne qu'on
/// connaisse. Sans souffle, la proie détalait à chaque tick et aucune chasse
/// n'aboutissait jamais (mesuré : 0 prise, et le couple traqueur/troupeau
/// dérivait sur des milliers de km).
const FLEE_COOLDOWN: u16 = 3;
/// Part du chemin entre le centre du domaine et le bout d'une fuite que ce
/// centre parcourt à chaque fuite (CHA-2c). Les ongulés reviennent à leur
/// domaine après un dérangement isolé, mais désertent un lieu chassé sans
/// relâche pour un refuge (wapiti en saison de chasse). Ordre de grandeur,
/// choix : une quinzaine de fuites du même côté déplacent un domaine de cerf
/// de son rayon.
const HOME_FEAR_SHIFT: f64 = 0.05;
/// Migration : dérive **lente**, ~150 m/h soit ~3,5 km/jour. Le brout suffit
/// à chercher l'herbe fraîche voisine (`best_pasture`) ; la migration n'est
/// que le lent glissement saisonnier vers le chaud. La faire rapide était une
/// erreur mesurée : à 500 tuiles/tick, une bande de troupeaux entrant en
/// hiver ensemble se ruait vers l'horizon en générant des chunks vierges par
/// centaines à chaque tick (thrash du LRU).
const MIGRATE_STEP_TILES: f64 = km_to_tiles(0.15);
/// Distance de sondage du climat pour choisir le cap (~600 m).
const MIGRATE_PROBE_TILES: i64 = 300;
/// Poursuite d'une meute vers le gibier (~1,5 km/h).
const PACK_STEP_TILES: f64 = km_to_tiles(1.5);
/// Portée à laquelle une meute chasse un troupeau (~500 m).
pub const PACK_HUNT_RADIUS_TILES: f64 = km_to_tiles(0.5);

/// Une **espèce** de faune. Le comportement — machine à états, steering,
/// Lotka-Volterra — reste **commun** à toutes (la faune reste légère, §3.2) ;
/// l'espèce ne fait que le *paramétrer* : son habitat de prédilection (donc sa
/// place sur la carte), sa vigilance, et — pour les prédateurs — sa
/// **dangerosité** (le risque qu'il y aura à le chasser, quand les humains s'y
/// mettront pour protéger leur gibier : incrément « éleveur » à venir).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Species {
    // — Herbivores (proies) —
    /// Cerf — forêts, vif et farouche.
    Deer,
    /// Aurochs — prairies et steppes, massif et peu farouche (le futur bétail).
    Aurochs,
    /// Gazelle — savanes et steppes, la plus vive et la plus alerte.
    Gazelle,
    /// Renne — taïga et toundra (le futur troupeau du Nord).
    Reindeer,
    // — Prédateurs —
    /// Loup — chasse en meute, suit le gibier partout.
    Wolf,
    /// Lion des cavernes — solitaire, redoutable à affronter.
    CaveLion,
}

impl Species {
    pub fn is_predator(self) -> bool {
        matches!(self, Species::Wolf | Species::CaveLion)
    }

    /// Nom lisible (affichage client, Chronique à venir).
    pub fn label(self) -> &'static str {
        match self {
            Species::Deer => "cerf",
            Species::Aurochs => "aurochs",
            Species::Gazelle => "gazelle",
            Species::Reindeer => "renne",
            Species::Wolf => "loup",
            Species::CaveLion => "lion des cavernes",
        }
    }

    /// Le biome préféré de l'espèce (1), ou non (0,6 là où pousse de l'herbe,
    /// 0,35 ailleurs). Depuis HAB (b), il ne règle plus ce que mange une bête
    /// (son régime : [`Species::forage_value`], [`share_forage`]) ; il reste le
    /// choix de la pâture ([`wild_pasture`]) et des observations (temps hors
    /// habitat, mois du champ). Toujours 1 pour un prédateur.
    pub fn habitat_factor(self, biome: Biome) -> f32 {
        use Biome::*;
        if self.is_predator() {
            return 1.0;
        }
        let preferred = matches!(
            (self, biome),
            (Species::Deer, TemperateForest | TropicalForest | Taiga)
                | (Species::Aurochs, Grassland | Steppe)
                | (Species::Gazelle, Savanna | Steppe)
                | (Species::Reindeer, Taiga | Tundra)
        );
        if preferred {
            1.0
        } else {
            // Hors habitat : là où pousse de l'herbe c'est toléré (médiocre),
            // ailleurs (toundra sèche, désert, glace) c'est la disette.
            match biome {
                Grassland | Steppe | Savanna | TemperateForest | TropicalForest | Taiga => 0.6,
                _ => 0.35,
            }
        }
    }

    /// Rang de l'espèce dans [`HERBIVORES`] (`None` pour un prédateur).
    pub fn herbivore_index(self) -> Option<usize> {
        HERBIVORES.iter().position(|&s| s == self)
    }

    /// L'énergie d'un kilo d'herbe et d'un kilo de brout pour l'espèce, en
    /// part de celle de son bon fourrage (HAB (b)) : le cerf et le renne
    /// mangent d'abord le brout (cerf : concentrés 50-75 % du régime ; renne :
    /// lichens et arbrisseaux), l'aurochs et la gazelle l'herbe ; l'autre vaut
    /// [`OFF_DIET_VALUE`]. Rien pour un prédateur.
    pub fn forage_value(self) -> Forage {
        match self {
            Species::Deer | Species::Reindeer => [OFF_DIET_VALUE, 1.0],
            Species::Aurochs | Species::Gazelle => [1.0, OFF_DIET_VALUE],
            Species::Wolf | Species::CaveLion => [0.0, 0.0],
        }
    }

    /// Part d'entretien de la ration (HIV-1a) : à cette nourriture, les
    /// réserves ne bougent pas. Le cerf a la sienne (`DEER_UPKEEP`, sourcée en
    /// fourchette) ; renne, aurochs et gazelle gardent `HERD_UPKEEP` (aucune
    /// source, ou sources contradictoires).
    pub fn upkeep_share(self) -> f32 {
        match self {
            Species::Deer => DEER_UPKEEP,
            _ => HERD_UPKEEP,
        }
    }

    /// L'appétit du jour (part de la ration d'été, HIV-1b) au jour `photo_day`
    /// ([`appetite`]) ; 1 pour une espèce sans baisse d'hiver.
    pub fn appetite_at(self, photo_day: u32) -> f32 {
        appetite(self.appetite_drop(), photo_day)
    }

    /// Baisse d'appétit au solstice d'hiver (HIV-1b, voir [`appetite`]). Le
    /// cerf seul : renne (sources contradictoires), aurochs et gazelle (aucune
    /// source) gardent un appétit constant.
    pub fn appetite_drop(self) -> f32 {
        match self {
            Species::Deer => DEER_APPETITE_DROP,
            _ => 0.0,
        }
    }

    /// Dépense de lait (REP-2) : le cerf seul ; renne, aurochs et gazelle
    /// n'ont rien de sourcé et gardent une réserve unique.
    pub fn lactation(self) -> Option<Lactation> {
        match self {
            Species::Deer => Some(DEER_LACTATION),
            _ => None,
        }
    }

    /// Ration quotidienne d'une tête, en kg de matière sèche : l'ordre de
    /// grandeur réel (~2-3 % de la masse corporelle). Cerf ~120 kg, aurochs
    /// ~700 kg, gazelle ~25 kg, renne ~100 kg. Nulle pour un prédateur : il ne
    /// broute pas.
    pub fn daily_ration_kg(self) -> f32 {
        match self {
            Species::Deer | Species::Reindeer => 3.0,
            Species::Aurochs => 12.0,
            Species::Gazelle => 1.0,
            Species::Wolf | Species::CaveLion => 0.0,
        }
    }

    /// Taux vitaux annuels (CAP 3.2, `SOURCES.md`) : mortalité de fond des
    /// adultes, mortalité de fond des jeunes de l'année (hors faim), jeunes nés
    /// par adulte et par an à pleine condition. La faim s'y ajoute.
    ///
    /// - cerf : adultes 3 %/an (Rùm, sans prédateurs) ; 10 % des faons meurent
    ///   dans leurs deux premières semaines ; ~0,55 de femelles × ~0,8 de
    ///   gestation (choix : pourcentages de Rùm non trouvés) ;
    /// - renne : adultes 4-6 %/an avec peu de prédateurs ; vêlage 79 % des
    ///   biches (Finlande) × ~0,55 de femelles ;
    /// - aurochs (bison) : survie adulte 0,92-0,95 ; 0,44-0,47 veau par vache
    ///   (Yellowstone) × ~0,5 de femelles ;
    /// - gazelle : **aucune source primaire** — mortalité adulte ~1/3 par an,
    ///   un petit, jusqu'à deux mises bas par an, ~0,6 de femelles (choix
    ///   retenus faute de mieux, décision de l'utilisateur).
    ///
    /// La mortalité des jeunes hors faim (0,10) est un choix. Nuls pour un
    /// prédateur, dont la démographie est ailleurs.
    pub fn vital(self) -> Vital {
        let (adult_death, young_death, births) = match self {
            Species::Deer => (0.03, 0.10, 0.45),
            Species::Reindeer => (0.05, 0.10, 0.43),
            Species::Aurochs => (0.05, 0.10, 0.23),
            Species::Gazelle => (0.33, 0.10, 0.9),
            Species::Wolf | Species::CaveLion => (0.0, 0.0, 0.0),
        };
        Vital { adult_death, young_death, births }
    }

    /// Reproduction calée par la durée du jour (CHA-5 B1b, `SOURCES.md`,
    /// « Saison des naissances et photopériode ») : le rut s'ouvre un délai
    /// fixe après le solstice d'été (le signal est la décroissance du jour ;
    /// aucun seuil chiffré trouvé : les délais sont lus sur les dates du rut,
    /// choix), la mise bas suit à gestation fixe (sourcée). Cerf : rut ~début
    /// octobre, gestation 233 j ; renne : rut mi-octobre, 228 j ; aurochs
    /// (bison) : rut début août, 285 j. La gazelle n'en a pas (Thomson : rien
    /// trouvé) : sa saison suit la pousse. Limite écrite : les cerfs des
    /// tropiques (chital, cerf de Timor) mettent bas toute l'année ; ici ils
    /// suivent aussi le solstice.
    pub fn breeding(self) -> Option<Breeding> {
        let (rut_delay_days, gestation_days) = match self {
            Species::Deer => (100, 233),
            Species::Reindeer => (115, 228),
            Species::Aurochs => (45, 285),
            _ => return None,
        };
        Some(Breeding { rut_delay_days, gestation_days })
    }

    /// Rayon d'alerte d'un herbivore : à quelle distance il repère une menace
    /// et détale. La gazelle voit loin, l'aurochs se laisse approcher. Sans
    /// objet pour un prédateur (il ne fuit pas dans ce modèle).
    pub fn flee_radius(self) -> f64 {
        match self {
            Species::Gazelle => km_to_tiles(1.0),
            Species::Deer => km_to_tiles(0.7),
            Species::Reindeer => km_to_tiles(0.6),
            Species::Aurochs => km_to_tiles(0.4),
            _ => FLEE_RADIUS_TILES,
        }
    }

    /// L'espèce part-elle l'hiver vers le chaud (CHA-1b) ? Le renne, oui :
    /// les caribous font jusqu'à ~1 200 km aller-retour par an, 19-55 km par
    /// jour en migration. Le cerf est un migrateur **partiel** (une partie
    /// des populations glisse de quelques dizaines de km vers un quartier
    /// d'hiver ; le reste est résident) ; le bison passe l'hiver sur place en
    /// grattant la neige, son domaine se resserre (8 km² contre 70). Faute de
    /// modéliser le quartier d'hiver, cerf, aurochs et gazelle restent.
    pub fn migrates_in_winter(self) -> bool {
        matches!(self, Species::Reindeer)
    }

    /// Rayon du domaine vital (CHA-1), d'après son aire A (r = √(A/π)) :
    /// biche de cerf 2-4 km² (Rùm, Clutton-Brock) ; bison d'Europe, proxy de
    /// l'aurochs, ~30 km² sur l'année (8 l'hiver, 70 l'été ; Białowieża) ;
    /// gazelle et renne, ordre de grandeur à sourcer (10 et 30 km² hors
    /// migration).
    pub fn home_range_radius(self) -> f64 {
        let km2: f64 = match self {
            Species::Deer => 3.0,
            Species::Aurochs => 30.0,
            Species::Gazelle => 10.0,
            Species::Reindeer => 30.0,
            _ => 3.0,
        };
        km_to_tiles((km2 / std::f64::consts::PI).sqrt())
    }

    /// Énergie comestible d'une bête, en kcal : masse vivante × part
    /// consommable (~50 % chez les grands ongulés : viande, graisse, abats,
    /// moelle ; White 1953) × ~1 200 kcal/kg (gibier cru maigre, USDA — bas de
    /// fourchette, la graisse le relèverait). Masses vivantes moyennes : cerf
    /// élaphe ~120 kg, renne ~110 kg, aurochs ~700 kg, gazelle ~25 kg. Nul
    /// pour les prédateurs, qu'on ne chasse pas pour les manger.
    pub fn edible_kcal(self) -> f32 {
        let live_kg = match self {
            Species::Deer => 120.0,
            Species::Reindeer => 110.0,
            Species::Aurochs => 700.0,
            Species::Gazelle => 25.0,
            Species::Wolf | Species::CaveLion => 0.0,
        };
        live_kg * 0.5 * 1_200.0
    }

    /// **Dangerosité** — le risque à l'affronter, dans [0, 1]. Zéro pour la
    /// plupart des proies ; élevé pour les fauves. Sert au futur incrément
    /// « éleveur » : un humain qui chasse un prédateur pour protéger son gibier
    /// pourra être blessé ou tué à proportion de ce chiffre. L'aurochs en a un
    /// peu (il encorne) — anticipation, non exploitée pour l'instant.
    pub fn danger(self) -> f32 {
        match self {
            Species::CaveLion => 0.7,
            Species::Wolf => 0.3,
            Species::Aurochs => 0.15,
            _ => 0.0,
        }
    }

    /// Cette espèce se laisse-t-elle **domestiquer** ? Anticipation de
    /// l'incrément « éleveur » (l'aurochs → bétail, le renne → troupeau du
    /// Nord). Non exploité pour l'instant.
    pub fn domesticable(self) -> bool {
        matches!(self, Species::Aurochs | Species::Reindeer)
    }

    /// Choisit une espèce d'**herbivore** adaptée à `biome` (tirage déterministe
    /// parmi les candidats du biome). C'est ce qui met « le bon animal au bon
    /// endroit » : l'aurochs en prairie, le renne en toundra. Généraliste
    /// (aurochs) là où aucun n'est clairement chez lui.
    pub fn herbivore_for_biome(biome: Biome, rng: &mut Pcg32) -> Species {
        use Biome::*;
        let candidates: &[Species] = match biome {
            Grassland => &[Species::Aurochs],
            Steppe => &[Species::Aurochs, Species::Gazelle],
            Savanna => &[Species::Gazelle],
            TemperateForest | TropicalForest => &[Species::Deer],
            Taiga => &[Species::Reindeer, Species::Deer],
            Tundra => &[Species::Reindeer],
            _ => &[Species::Aurochs], // brouteur généraliste par défaut
        };
        candidates[(rng.next_u32() as usize) % candidates.len()]
    }

    /// Choisit une espèce de **prédateur** : le loup partout, le lion des
    /// cavernes plus rare et plutôt en terrain ouvert/chaud.
    pub fn predator_for_biome(biome: Biome, rng: &mut Pcg32) -> Species {
        use Biome::*;
        let lion_country = matches!(biome, Grassland | Steppe | Savanna | HotDesert);
        if lion_country && rng.next_f32() < 0.4 {
            Species::CaveLion
        } else {
            Species::Wolf
        }
    }
}

/// Ce que fait un troupeau — la machine à états du brief (§3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HerdState {
    Grazing,
    Fleeing,
    Migrating,
}

/// Calendrier de reproduction d'une espèce (voir [`Species::breeding`]).
#[derive(Debug, Clone, Copy)]
pub struct Breeding {
    pub rut_delay_days: u32,
    pub gestation_days: u32,
}

/// Jours écoulés depuis le solstice d'été à la latitude de (x, y), au jour `day`
/// (0-359) : le solstice d'été « nord » tombe à mi-année (phase 0,5, comme
/// `climate::declination_deg`), celui du sud en début d'année.
pub fn photo_day(climate: &Climate, x: i64, y: i64, day: u64) -> u32 {
    let year = cairn_core::DAYS_PER_YEAR;
    let solstice = if climate.latitude_deg(x, y) >= 0.0 { year / 2 } else { 0 };
    ((day % year + year - solstice) % year) as u32
}

/// Taux vitaux annuels d'une espèce (voir [`Species::vital`]).
#[derive(Debug, Clone, Copy)]
pub struct Vital {
    pub adult_death: f32,
    pub young_death: f32,
    pub births: f32,
}

/// Le signal de saison que lit la démographie d'un troupeau (CAP 3.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spring {
    /// La pousse reprend aujourd'hui dans la maille : les jeunes de l'an passé
    /// deviennent adultes et la saison des naissances s'ouvre.
    GreenUp,
    /// La maille pousse toute l'année : naissances et maturation continues.
    Continuous,
    /// Rien de cela aujourd'hui.
    None,
}

#[derive(Debug, Clone, Copy)]
pub struct Herd {
    pub population: f32,
    pub state: HerdState,
    /// Ticks de souffle restants : tant qu'ils courent, la bête ne peut plus
    /// galoper (voir [`FLEE_COOLDOWN`]).
    pub flee_ticks: u16,
    /// Satiété du dernier tick (0–1) : la part de sa ration trouvée. Lue par
    /// la démo et les overlays.
    pub satiation: f32,
    /// Réserves corporelles (0–1, CAP 3.1a) : se vident quand il mange moins
    /// que sa ration, se remplissent à ration entière. La natalité les suit,
    /// et la faim tue quand elles s'épuisent.
    pub condition: f32,
    /// Jeunes de l'année, compris dans `population` (CAP 3.2).
    pub young: f32,
    /// Subadultes : nés il y a au moins un an, pas encore reproducteurs,
    /// compris dans `population` (CHA-5 B1).
    pub subadults: f32,
    /// Naissances qui restent à venir dans la saison en cours (CAP 3.2).
    pub bearing: f32,
    /// Ticks qui restent dans la saison des naissances.
    pub bearing_ticks: u16,
    /// Ticks depuis l'ouverture de la dernière saison des naissances (saturé).
    pub since_birth_season: u32,
    /// Conceptions du dernier rut, qui naîtront à la fin de la gestation
    /// (CHA-5 B1b) ; et ticks depuis ce rut (saturé).
    pub pregnant: f32,
    pub since_rut: u32,
    /// Mères suitées (REP-2) : adultes qui ont mis bas à la dernière saison,
    /// comprises dans les adultes. Elles ont leur réserve, `nursing_condition`,
    /// qui paie le lait tant que leur faon vit, et leurs conceptions,
    /// `pregnant_nursing`. Tout le reste du troupeau (faons compris) vit sur
    /// `condition`. Nulles chez une espèce sans [`Species::lactation`].
    pub mothers: f32,
    pub nursing_condition: f32,
    pub pregnant_nursing: f32,
    /// L'espèce (cerf, aurochs…) : paramètre l'habitat et la vigilance.
    pub species: Species,
    /// Apprivoisement, dans [0, 1] (domestication, `crate::pastoral`) : monte
    /// pour une espèce **domesticable** protégée et gardée près d'un foyer,
    /// redescend sinon (réversion férale). Reste 0 pour le gibier sauvage.
    pub tameness: f32,
    /// Foyer auquel le cheptel est **ancré** : tant qu'il est gardé, il reste à
    /// proximité (il ne migre plus, ne dérive plus). `None` = libre.
    pub anchor: Option<(f64, f64)>,
    /// Centre du **domaine vital** du troupeau sauvage (CHA-1) : là où il est
    /// né ou arrivé ; posé au premier tour. Il y revient après une fuite, et
    /// n'en sort pas pour brouter — la fidélité au site des ongulés.
    pub home: Option<(f64, f64)>,
    /// Observation seule (HIV, condition par troupeau) : part récente du
    /// temps passé hors du biome préféré, et sur une maille rase (satiété
    /// sous 0,24 ; part de la maille avant HAB (b)), en moyennes glissantes de
    /// [`HERD_OBS_DAYS`] jours.
    /// La simulation ne les lit pas.
    pub obs_off_habitat: f32,
    pub obs_bare: f32,
}

/// Mémoire des moyennes glissantes d'observation d'un troupeau : une saison.
pub const HERD_OBS_DAYS: f32 = 90.0;

impl Herd {
    pub fn new(population: f32, species: Species) -> Self {
        Self {
            population,
            state: HerdState::Grazing,
            flee_ticks: 0,
            satiation: 1.0,
            condition: 1.0,
            young: 0.0,
            subadults: 0.0,
            bearing: 0.0,
            bearing_ticks: 0,
            since_birth_season: u32::MAX,
            pregnant: 0.0,
            since_rut: u32::MAX,
            mothers: 0.0,
            nursing_condition: 1.0,
            pregnant_nursing: 0.0,
            species,
            tameness: 0.0,
            anchor: None,
            home: None,
            obs_off_habitat: 0.0,
            obs_bare: 0.0,
        }
    }

    /// Réserves moyennes du troupeau, pondérées par les têtes (REP-2) :
    /// `condition` seule tant qu'il n'a pas de mère suitée.
    pub fn mean_condition(&self) -> f32 {
        if self.mothers <= 0.0 || self.population <= 0.0 {
            return self.condition;
        }
        (self.nursing_condition * self.mothers + self.condition * (self.population - self.mothers))
            / self.population
    }

    /// Têtes qui broutent, en rations adultes (REP-3) : les faons d'une
    /// espèce qui allaite ne demandent que leur part d'herbe. Sans
    /// lactation, l'effectif tel quel. La demande de la maille, dans
    /// `update_herds` comme dans le champ, passe par ici.
    pub fn forage_heads(&self) -> f32 {
        match self.species.lactation() {
            Some(l) if self.young > 0.0 => {
                let days = self.since_birth_season as f32 / cairn_core::TICKS_PER_DAY as f32;
                self.population - self.young + self.young * l.calf_ration(days) + self.mothers * self.nursing_extra()
            }
            _ => self.population,
        }
    }

    /// Lait de chaque mère suitée (REP-2), en part de son entretien : la
    /// dépense du jour × faons vivants par mère.
    pub fn milk(&self) -> f32 {
        match self.species.lactation() {
            Some(l) if self.mothers > 0.0 => {
                let days = self.since_birth_season as f32 / cairn_core::TICKS_PER_DAY as f32;
                l.cost(days) * (self.young / self.mothers).min(1.0)
            }
            _ => 0.0,
        }
    }

    /// Surplus de demande de chaque mère suitée (REP-3a), en rations :
    /// la part couverte de son lait × son entretien.
    pub fn nursing_extra(&self) -> f32 {
        match self.species.lactation() {
            Some(l) => l.intake_cover * self.milk() * self.species.upkeep_share(),
            None => 0.0,
        }
    }

    /// Ôte ou ajoute des têtes à proportion de chaque classe (prises, bête
    /// seule, placement) : jeunes, subadultes, mères et naissances à venir
    /// suivent le facteur `k` ; l'effectif est à fixer par l'appelant.
    pub fn scale_classes(&mut self, k: f32) {
        self.young *= k;
        self.subadults *= k;
        self.bearing *= k;
        self.pregnant *= k;
        self.mothers *= k;
        self.pregnant_nursing *= k;
    }

    /// Fusionne `o` dans `self` (GRP-1b, REP-2) : chaque réserve se mêle à
    /// proportion des têtes qui en vivent ; classes et naissances à venir
    /// s'additionnent.
    pub fn absorb(&mut self, o: &Herd) {
        let total = self.population + o.population;
        let mine = self.population - self.mothers;
        let theirs = o.population - o.mothers;
        if mine + theirs > 0.0 {
            self.condition = (self.condition * mine + o.condition * theirs) / (mine + theirs);
        }
        if self.mothers + o.mothers > 0.0 {
            self.nursing_condition = (self.nursing_condition * self.mothers + o.nursing_condition * o.mothers)
                / (self.mothers + o.mothers);
        }
        // Observation (HAB) : le temps récent de chaque groupe, à proportion
        // de ses têtes.
        if total > 0.0 {
            self.obs_off_habitat = (self.obs_off_habitat * self.population + o.obs_off_habitat * o.population) / total;
            self.obs_bare = (self.obs_bare * self.population + o.obs_bare * o.population) / total;
        }
        self.young += o.young;
        self.subadults += o.subadults;
        self.bearing += o.bearing;
        self.pregnant += o.pregnant;
        self.mothers += o.mothers;
        self.pregnant_nursing += o.pregnant_nursing;
        self.since_rut = self.since_rut.min(o.since_rut);
        self.bearing_ticks = self.bearing_ticks.max(o.bearing_ticks);
        self.since_birth_season = self.since_birth_season.min(o.since_birth_season);
        self.population = total;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Pack {
    pub population: f32,
    /// Proies tuées au dernier tick : le signal qui nourrit sa croissance.
    pub last_kills: f32,
    /// L'espèce de prédateur (loup, lion des cavernes…) : porte sa dangerosité.
    pub species: Species,
    /// **La proie choisie**, tant qu'elle vit et reste atteignable.
    ///
    /// Sans elle, la meute reciblait le troupeau le plus proche **à chaque
    /// tick**. Or la proie fuit à 2 km/tick quand la meute poursuit à 1,5 : on
    /// ne rattrape jamais par la vitesse, seulement en épuisant le gibier
    /// (`FLEE_COOLDOWN`). Une meute qui change d'avis toutes les heures
    /// n'épuise personne — et plus il y a de troupeaux, plus elle change
    /// d'avis. L'abondance protégeait donc la proie au lieu de nourrir le
    /// prédateur.
    ///
    /// Mesuré avant ce choix (banc `derive`, scénario naturel sur 6 ans) : le
    /// rendement de chasse plafonnait à 17-35 % du potentiel, et la prédation
    /// totale restait entre 0 et 10 proies/jour pendant que le gibier passait
    /// de 59 à 4 650 têtes.
    pub quarry: Option<hecs::Entity>,
    /// Le troupeau qu'elle vient d'attaquer (CAP 3.3, reprise) : l'attaque
    /// tranche la rencontre, et une proie qui a échappé a distancé la meute.
    /// Elle ne le reprend pas pour proie tant qu'il reste à portée d'odorat.
    pub tested: Option<hecs::Entity>,
    /// Viande de ses prises qui reste à manger, en kg (CAP 3.3).
    pub meat: f32,
    /// Contenu de l'estomac d'un loup, en kg (CAP 3.3).
    pub stomach: f32,
    /// Centre du domaine de la meute, là où elle s'est installée (posé au
    /// premier tour ; CAP 3.3).
    pub home: Option<(f64, f64)>,
    /// Cap de son errance quand elle ne sent aucune proie (radians).
    pub heading: f32,
    /// Réserves corporelles des loups (0–1, CAP 3.3).
    pub condition: f32,
    /// Louveteaux de l'année, compris dans `population`.
    pub young: f32,
    /// Naissances à venir dans la saison en cours, et ticks qui restent.
    pub bearing: f32,
    pub bearing_ticks: u16,
    /// Ticks depuis l'ouverture de la dernière saison des naissances (saturé).
    pub since_birth_season: u32,
    /// Des dispersants qui cherchent un pays (LOU, CADRAGE §46.2) : sans
    /// territoire, ils voyagent jusqu'à une terre que nulle autre meute n'a
    /// marquée de frais ; ils ne marquent pas et ne mettent pas bas en route.
    pub seeking: bool,
    /// D'où les dispersants sont partis (observation : la distance à leur
    /// installation).
    pub origin: Option<(f64, f64)>,
    /// La meute où ces dispersants sont nés.
    pub natal: Option<u64>,
    /// La sortie de la meute affamée chez une voisine (CADRAGE §49.3-4) :
    /// 0 chez elle, 1 sortie encore sur ses terres, 2 passée chez une voisine.
    pub foray: u8,
    /// Sa place au début du tick précédent, où le gibier l'a vue (voie B, la
    /// fuite dans le compte, CADRAGE §51.1).
    pub seen_at: Option<(f64, f64)>,
}

impl Pack {
    pub fn new(population: f32, species: Species) -> Self {
        Self {
            population,
            last_kills: 0.0,
            species,
            quarry: None,
            tested: None,
            meat: 0.0,
            stomach: 0.0,
            home: None,
            heading: 0.0,
            condition: 1.0,
            young: 0.0,
            bearing: 0.0,
            bearing_ticks: 0,
            since_birth_season: u32::MAX,
            seeking: false,
            origin: None,
            natal: None,
            foray: 0,
            seen_at: None,
        }
    }
}

/// Au-delà de cette distance, la meute abandonne sa proie et en cherche une
/// autre. Assez large pour qu'une poursuite tienne malgré les zigzags de la
/// fuite (le gibier galope 2 km par tick), assez courte pour qu'une meute ne
/// s'obstine pas à traverser la carte derrière un troupeau qu'elle ne
/// rejoindra pas.
const PACK_GIVE_UP_TILES: f64 = km_to_tiles(6.0);


/// Instantané d'un troupeau, pris avant les systèmes : c'est ce que lisent
/// les chasseurs humains, les meutes et les autres troupeaux. Travailler sur
/// un instantané (plutôt qu'en requêtant le monde pendant qu'on le mute)
/// garde l'ordre des lectures indépendant de l'ordre des écritures — donc le
/// déterminisme.
#[derive(Debug, Clone, Copy)]
pub struct HerdView {
    pub entity: hecs::Entity,
    pub pos: (f64, f64),
    pub population: f32,
    /// L'espèce : c'est elle qui dit ce qu'une prise rapporte.
    pub species: Species,
    /// Apprivoisement (0 = sauvage) : un troupeau bien apprivoisé est le
    /// **cheptel** qu'un éleveur va garder (`TaskKind::Herd`).
    pub tameness: f32,
}

/// Instantané d'une meute, pris avant les systèmes — ce que lisent les humains
/// qui songent à l'affronter (`crate::combat`). Porte l'**espèce**, donc sa
/// dangerosité (`Species::danger`) : c'est elle qui fait le risque du combat.
#[derive(Debug, Clone, Copy)]
pub struct PackView {
    pub entity: hecs::Entity,
    pub pos: (f64, f64),
    pub population: f32,
    pub species: Species,
}

/// Effectif retiré à un troupeau (prédation ou chasse humaine), à appliquer
/// après coup.
#[derive(Debug, Clone, Copy)]
pub struct Kill {
    pub herd: hecs::Entity,
    pub head: f32,
}

/// Une scission de troupeau à faire naître (hors itération) : position `(x, y)`
/// et la fille, qui **hérite de l'espèce, des réserves et de la moitié des
/// jeunes et des naissances à venir** de sa mère.
pub type Fission = (f64, f64, Herd);

// — Équations pures (testables sans monde) —

/// Un tick de réserves, bilan en énergie (HIV-1a) : `(food · EI − MEm) / R`,
/// avec `R` = `HERD_RESERVE_DAYS` jours d'entretien, soit `(food − m) / (R·m)`
/// où `m = MEm / EI` est la part d'entretien de l'espèce
/// ([`Species::upkeep_share`]). Les réserves se vident en `HERD_RESERVE_DAYS`
/// sans rien manger et se remplissent en `R·m / (1 − m)` jours à ration
/// entière (120 j à m = 0,59). Linéaire dans `food`
/// (CAP 3.1a, défaut trouvé par le stock saisonnier) : sous la forme
/// précédente, qui ne remplissait qu'à ration entière, des repas alternés
/// (rassasié 14 h, rien 10 h) gardaient les réserves qu'une ration régulière de
/// même total vidait.
pub fn herd_condition_step(condition: f32, food: f32, upkeep: f32) -> f32 {
    let f = food.clamp(0.0, 1.0);
    let rate = 1.0 / (HERD_RESERVE_DAYS * upkeep);
    (condition + (f - upkeep) * rate * DT_DAYS).clamp(0.0, 1.0)
}

/// Un tick de réserves d'une mère suitée (REP-2) : le bilan de
/// [`herd_condition_step`], moins le lait, `milk` en part de son entretien.
/// Le lait se retire au taux d'un jour d'entretien sur `HERD_RESERVE_DAYS`,
/// et non par la part d'entretien, qui le diviserait par `1 + milk`.
pub fn nursing_condition_step(condition: f32, food: f32, upkeep: f32, milk: f32) -> f32 {
    let f = food.clamp(0.0, 1.0);
    let rate = 1.0 / (HERD_RESERVE_DAYS * upkeep);
    (condition + ((f - upkeep) * rate - milk / HERD_RESERVE_DAYS) * DT_DAYS).clamp(0.0, 1.0)
}

/// Appétit du jour (HIV-1b), en part de la ration d'été : plein au solstice
/// d'été, `1 − drop` au solstice d'hiver, en sinusoïde sur `photo_day` — il
/// suit la durée du jour, comme le rut. La forme (sinusoïde, sans retard de
/// phase) est un choix ; l'amplitude est sourcée en fourchette
/// ([`DEER_APPETITE_DROP`]).
pub fn appetite(drop: f32, photo_day: u32) -> f32 {
    let phase = std::f32::consts::TAU * photo_day as f32 / cairn_core::DAYS_PER_YEAR as f32;
    1.0 - drop * (1.0 - phase.cos_p()) / 2.0
}

/// Ce qui entre dans le bilan (HIV-1b) : la part de ration trouvée, au plus
/// l'appétit du jour. L'appétit plafonne ce que le troupeau trouve, il ne le
/// multiplie pas (le facteur d'habitat n'est pas un appétit).
pub fn eaten(food: f32, drop: f32, photo_day: u32) -> f32 {
    food.clamp(0.0, 1.0).min(appetite(drop, photo_day))
}

/// Un tick de vie d'un troupeau, tout compris : `food` est la part de sa
/// ration qu'il trouve (0–1), `condition` ses réserves (0–1). Renvoie
/// (effectif, condition). Le point d'entrée commun de `update_herds` et du
/// banc réduit `cap_demo`.
/// Ce qu'un tick de vie a fait aux têtes d'un troupeau (observation : la
/// simulation l'ignore, les bancs le cumulent — contre-lecture du jalon 3.1-3.2).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LifeFlows {
    pub born: f32,
    pub adults_died: f32,
    pub adults_starved: f32,
    pub young_died: f32,
    pub young_starved: f32,
    /// Subadultes devenus adultes (CHA-5 B1).
    pub matured: f32,
    /// Naissances à venir des seules primipares (`matured × fécondité × c`).
    pub primiparous: f32,
    /// Têtes qui ont vu un reverdissement ouvrir leur saison, et ces têtes
    /// pondérées par leurs réserves (moyenne de `c` au reverdissement).
    pub greenup_heads: f32,
    pub greenup_condition: f32,
    /// Têtes dont le reverdissement a été refusé par `BIRTH_INTERVAL_DAYS`.
    pub skipped_heads: f32,
    /// REP-2, au rut : mères suitées et leurs réserves (somme pondérée),
    /// faons encore vivants, autres adultes et leurs réserves, conceptions
    /// des unes et des autres ; et morts de faim des mères (comprises dans
    /// `adults_starved`).
    pub rut_mothers: f32,
    pub rut_mothers_c: f32,
    pub rut_calves: f32,
    pub rut_others: f32,
    pub rut_others_c: f32,
    pub conceived_mothers: f32,
    pub conceived_others: f32,
    pub mothers_starved: f32,
}

impl LifeFlows {
    pub fn add(&mut self, o: &LifeFlows) {
        self.born += o.born;
        self.adults_died += o.adults_died;
        self.adults_starved += o.adults_starved;
        self.young_died += o.young_died;
        self.young_starved += o.young_starved;
        self.matured += o.matured;
        self.primiparous += o.primiparous;
        self.greenup_heads += o.greenup_heads;
        self.greenup_condition += o.greenup_condition;
        self.skipped_heads += o.skipped_heads;
        self.rut_mothers += o.rut_mothers;
        self.rut_mothers_c += o.rut_mothers_c;
        self.rut_calves += o.rut_calves;
        self.rut_others += o.rut_others;
        self.rut_others_c += o.rut_others_c;
        self.conceived_mothers += o.conceived_mothers;
        self.conceived_others += o.conceived_others;
        self.mothers_starved += o.mothers_starved;
    }
}

/// Mortalité de faim, par jour, à la condition `c` pour un seuil `threshold`.
fn starvation(c: f32, threshold: f32) -> f32 {
    HERB_STARVE_DEATH_PER_DAY * (1.0 - c / threshold).max(0.0)
}

/// Un tick de vie d'un troupeau (CAP 3.2, CHA-5 B1-B1b) : `food` est la part
/// de sa ration trouvée, `spring` le signal de pousse de sa maille,
/// `photo_day` les jours écoulés depuis le solstice d'été de sa latitude
/// ([`photo_day`]).
///
/// Les réserves suivent la nourriture. Chez une espèce dont la reproduction
/// suit la durée du jour ([`Species::breeding`]), le rut s'ouvre à un délai
/// fixe après le solstice : les subadultes y mûrissent selon leurs réserves,
/// et les adultes conçoivent `adultes × fécondité × réserves` petits ; la
/// mise bas suit à gestation fixe, et c'est elle qui fait vieillir les jeunes
/// de l'an passé. Chez les autres (la gazelle), la saison s'ouvre au
/// reverdissement, et sans saison tout est continu. Chaque classe meurt à sa
/// mortalité de fond, plus la faim — les jeunes d'abord.
pub fn herd_life_tick(herd: &mut Herd, food: f32, spring: Spring, photo_day: u32) -> LifeFlows {
    let food = eaten(food, herd.species.appetite_drop(), photo_day);
    let upkeep = herd.species.upkeep_share();
    let lactation = herd.species.lactation();
    herd.condition = herd_condition_step(herd.condition, food, upkeep);
    if herd.mothers > 0.0 {
        // REP-2 : la mère paie le lait de son faon tant qu'il vit ; sans faon,
        // elle se refait au même bilan que les autres. REP-3a : elle mange
        // `1 + surplus` fois ce que trouvent les autres, ce qui couvre la part
        // `k · f` de son lait (`f` la part de ration trouvée, appétit compris).
        let milk = herd.milk();
        let cover = lactation.map_or(0.0, |l| l.intake_cover) * food.clamp(0.0, 1.0);
        herd.nursing_condition = nursing_condition_step(herd.nursing_condition, food, upkeep, milk * (1.0 - cover));
    }
    let c = herd.condition;
    let cm = herd.nursing_condition;
    let v = herd.species.vital();
    let year = cairn_core::DAYS_PER_YEAR as f32;
    let mut young = herd.young.clamp(0.0, herd.population);
    let mut subadults = herd.subadults.clamp(0.0, herd.population - young);
    let mut continuous_born = 0.0;
    let mut adults = herd.population - young - subadults;
    let mut mothers = herd.mothers.clamp(0.0, adults.max(0.0));
    let mut seen = LifeFlows::default();
    let interval = BIRTH_INTERVAL_DAYS * cairn_core::TICKS_PER_DAY as u32;
    herd.since_birth_season = herd.since_birth_season.saturating_add(1);
    herd.since_rut = herd.since_rut.saturating_add(1);
    if let Some(b) = herd.species.breeding() {
        // Le rut : les subadultes mûrissent selon leurs réserves d'automne
        // (CHA-5 B1 ; Reimers, Albon : la conception suit le poids d'automne),
        // puis les adultes conçoivent.
        if photo_day == b.rut_delay_days {
            if herd.since_rut >= interval {
                herd.since_rut = 0;
                let matured = subadults * c;
                adults += matured;
                subadults -= matured;
                // REP-2 : chaque réserve conçoit à son taux.
                let others = adults - mothers;
                herd.pregnant = others * v.births * c;
                herd.pregnant_nursing = mothers * v.births * cm;
                seen.matured = matured;
                seen.primiparous = matured * v.births * c;
                seen.greenup_heads = herd.population;
                seen.greenup_condition = herd.population * herd.mean_condition();
                seen.rut_mothers = mothers;
                seen.rut_mothers_c = mothers * cm;
                seen.rut_calves = young;
                seen.rut_others = others;
                seen.rut_others_c = others * c;
                seen.conceived_mothers = herd.pregnant_nursing;
                seen.conceived_others = herd.pregnant;
            } else if herd.since_rut >= cairn_core::TICKS_PER_DAY as u32 {
                seen.skipped_heads = herd.population;
            }
        }
        // La mise bas, une gestation après le rut : les jeunes de l'an passé
        // deviennent subadultes (conçus au plus tôt à leur second automne, ils
        // mettent bas à 2 ans au plus tôt), et les petits naissent.
        if photo_day == (b.rut_delay_days + b.gestation_days) % cairn_core::DAYS_PER_YEAR as u32
            && herd.since_birth_season >= interval
        {
            herd.since_birth_season = 0;
            subadults += young;
            young = 0.0;
            if lactation.is_some() {
                // REP-2 : les mères de la saison sont celles qui mettent bas ;
                // elles emportent la réserve de celles qui ont conçu, le reste
                // du troupeau garde le reste (réserves totales conservées).
                let (pm, po) = (herd.pregnant_nursing, herd.pregnant);
                let carrying = pm + po;
                let reserves = mothers * cm + (herd.population - mothers) * c;
                let new_mothers = carrying.min(adults);
                let new_cm = if carrying > 0.0 { (pm * cm + po * c) / carrying } else { c };
                let rest = herd.population - new_mothers;
                if rest > 0.0 {
                    herd.condition = ((reserves - new_mothers * new_cm) / rest).clamp(0.0, 1.0);
                }
                herd.nursing_condition = new_cm;
                mothers = new_mothers;
                herd.bearing = carrying;
            } else {
                herd.bearing = herd.pregnant;
            }
            herd.pregnant = 0.0;
            herd.pregnant_nursing = 0.0;
            herd.bearing_ticks = BIRTH_WINDOW_DAYS * cairn_core::TICKS_PER_DAY as u16;
        }
    } else {
        match spring {
            Spring::GreenUp if herd.since_birth_season >= interval => {
                herd.since_birth_season = 0;
                let matured = subadults * c;
                adults += matured;
                subadults += young - matured;
                young = 0.0;
                herd.bearing = adults * v.births * c;
                seen.matured = matured;
                seen.primiparous = matured * v.births * c;
                seen.greenup_heads = herd.population;
                seen.greenup_condition = herd.population * c;
                herd.bearing_ticks = BIRTH_WINDOW_DAYS * cairn_core::TICKS_PER_DAY as u16;
            }
            Spring::Continuous => {
                let grown = young * DT_DAYS / year;
                let matured = subadults * c * DT_DAYS / year;
                let born = adults * v.births * c * DT_DAYS / year;
                young += born - grown;
                subadults += grown - matured;
                adults += matured;
                continuous_born = born;
                seen.matured = matured;
                seen.primiparous = matured * v.births * c * DT_DAYS / year;
            }
            Spring::GreenUp => seen.skipped_heads = herd.population,
            Spring::None => {}
        }
    }
    let mut flows = LifeFlows { born: continuous_born, ..seen };
    if herd.bearing_ticks > 0 {
        let born = herd.bearing / f32::from(herd.bearing_ticks);
        young += born;
        herd.bearing -= born;
        herd.bearing_ticks -= 1;
        flows.born += born;
    }
    // Les subadultes meurent comme les adultes (choix, CHA-5 B1).
    // Les mères meurent de faim sur leur réserve, tous les autres (faons
    // compris) sur la leur (REP-2).
    let (c, cm) = (herd.condition, herd.nursing_condition);
    let adult_death = v.adult_death / year * DT_DAYS;
    let adult_starve = starvation(c, HERD_STARVING_CONDITION) * DT_DAYS;
    let mother_starve = starvation(cm, HERD_STARVING_CONDITION) * DT_DAYS;
    let mut others = adults - mothers;
    flows.adults_died = (adults + subadults) * adult_death;
    flows.mothers_starved = mothers * mother_starve;
    flows.adults_starved = (others + subadults) * adult_starve + flows.mothers_starved;
    flows.young_died = young * v.young_death / year * DT_DAYS;
    flows.young_starved = young * starvation(c, YOUNG_STARVING_CONDITION) * DT_DAYS;
    others -= others * (adult_death + adult_starve);
    mothers -= mothers * (adult_death + mother_starve);
    adults = others + mothers;
    // Une mère morte emporte sa gestation.
    herd.pregnant *= (1.0 - adult_death - adult_starve).max(0.0);
    herd.pregnant_nursing *= (1.0 - adult_death - mother_starve).max(0.0);
    subadults -= subadults * (adult_death + adult_starve);
    young -= flows.young_died + flows.young_starved;
    herd.young = young.max(0.0);
    herd.subadults = subadults.max(0.0);
    herd.mothers = mothers.max(0.0);
    herd.population = adults.max(0.0) + herd.subadults + herd.young;
    flows
}


/// Ration d'un loup, kg de viande par jour (moyenne, wolf.org).
pub const WOLF_RATION_KG_DAY: f32 = 4.5;

/// Un tick de vie d'une meute (CAP 3.3) : `meat_kg` de viande gagnée par ses
/// prises ce tick, `share` la part des loups qui ont un territoire, `spring` le
/// signal de saison de sa maille. Renvoie le nombre de loups qui partent
/// (dispersion).
pub fn pack_tick(pack: &mut Pack, meat_kg: f32, spring: Spring) -> f32 {
    pack_tick_obs(pack, meat_kg, spring, WOLF_ADULT_DEATH, None).dispersers
}

/// Ce qu'un tick de [`pack_tick`] a fait à la meute (observation, LOU (c)) :
/// loups partis, nés, morts de fond et morts de faim. Les morts sont partagées
/// entre fond et faim au prorata des deux taux ; le calcul de la meute n'en
/// dépend pas.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PackTickFlows {
    pub dispersers: f32,
    pub born: f32,
    pub died_background: f32,
    pub died_starved: f32,
}

/// [`pack_tick`], avec ce qu'il a fait (observation, LOU (c)) ; `adult_death`
/// est la mortalité de fond des adultes ([`WOLF_ADULT_DEATH`] ; un banc la
/// change pour tourner aux deux bouts de la fourchette). Avec `draw`, les
/// morts sont des loups entiers tirés au hasard (CADRAGE §48.1) ; sans, leur
/// espérance (les tests de taux).
pub fn pack_tick_obs(pack: &mut Pack, meat_kg: f32, spring: Spring, adult_death: f32, draw: Option<&mut Pcg32>) -> PackTickFlows {
    let mut obs = PackTickFlows::default();
    // La carcasse : ce que la meute a tué ; les corbeaux en prennent leur part.
    pack.meat += meat_kg;
    pack.meat = (pack.meat - RAVEN_KG_DAY * DT_DAYS).max(0.0);
    // Les loups s'en remplissent l'estomac, puis le digèrent au rythme de la
    // ration : c'est la digestion, pas un plafond, qui règle l'apport.
    if pack.population > 0.0 {
        let room = (WOLF_STOMACH_KG - pack.stomach).max(0.0) * pack.population;
        let take = room.min(pack.meat);
        pack.meat -= take;
        pack.stomach += take / pack.population;
    }
    let ration_tick = WOLF_RATION_KG_DAY * DT_DAYS;
    let digested = pack.stomach.min(ration_tick);
    pack.stomach -= digested;
    let food = digested / ration_tick;
    // Les réserves, linéaires dans la ration comme celles des troupeaux.
    // Vides en `PACK_RESERVE_DAYS` sans rien manger : m × rate = 1 / T.
    let rate = 1.0 / (PACK_UPKEEP * PACK_RESERVE_DAYS);
    pack.condition = (pack.condition + (food - PACK_UPKEEP) * rate * DT_DAYS).clamp(0.0, 1.0);
    let c = pack.condition;

    let year = cairn_core::DAYS_PER_YEAR as f32;
    let tpd = cairn_core::TICKS_PER_DAY as u32;
    pack.since_birth_season = pack.since_birth_season.saturating_add(1);
    let mut young = pack.young.clamp(0.0, pack.population);
    let mut adults = pack.population - young;
    let mut dispersers = 0.0;
    let season = match spring {
        Spring::GreenUp => pack.since_birth_season >= BIRTH_INTERVAL_DAYS * tpd,
        // Sans saison : une portée par an tout de même.
        Spring::Continuous => pack.since_birth_season >= cairn_core::DAYS_PER_YEAR as u32 * tpd,
        Spring::None => false,
    };
    if season {
        pack.since_birth_season = 0;
        // Les louveteaux de l'an passé ont un an : la plupart partent — à
        // condition d'être au moins un couple pour fonder, et d'en laisser un
        // derrière eux ; sinon ils restent (défaut (b) : partis par fractions
        // de loup, ils étaient effacés sous `PACK_MIN`).
        let leaving = DISPERSAL_YEARLINGS * young + DISPERSAL_ADULTS * adults;
        if leaving >= 2.0 && adults + young - leaving >= 2.0 {
            dispersers = leaving;
        }
        adults += young - dispersers;
        young = 0.0;
        // Une portée, s'il reste un couple.
        if adults >= 2.0 && !pack.seeking {
            pack.bearing = WOLF_LITTER * c;
            pack.bearing_ticks = BIRTH_WINDOW_DAYS * cairn_core::TICKS_PER_DAY as u16;
        }
    }
    if pack.bearing_ticks > 0 {
        let born = pack.bearing / f32::from(pack.bearing_ticks);
        young += born;
        pack.bearing -= born;
        pack.bearing_ticks -= 1;
        obs.born = born;
    }
    let (bg_a, st_a) = (adult_death / year, starvation(c, HERD_STARVING_CONDITION));
    let (bg_y, st_y) = (WOLF_PUP_DEATH / year, starvation(c, YOUNG_STARVING_CONDITION));
    match draw {
        // L'espérance : des fractions de loup à chaque tick.
        None => {
            for (n, bg, starv) in [(adults, bg_a, st_a), (young, bg_y, st_y)] {
                obs.died_background += n.max(0.0) * bg * DT_DAYS;
                obs.died_starved += n.max(0.0) * starv * DT_DAYS;
            }
            adults -= adults * (bg_a + st_a) * DT_DAYS;
            young -= young * (bg_y + st_y) * DT_DAYS;
        }
        // Des loups entiers (CADRAGE §48.1) : chaque loup meurt ou non, la
        // fraction de loup restante tirée à son poids ; les causes en
        // proportion de leurs taux (observation).
        Some(rng) => {
            for (n, bg, starv) in [(&mut adults, bg_a, st_a), (&mut young, bg_y, st_y)] {
                let k = whole_deaths(*n, ((bg + starv) * DT_DAYS).min(1.0), rng);
                if k > 0.0 {
                    obs.died_background += k * bg / (bg + starv);
                    obs.died_starved += k * starv / (bg + starv);
                    *n -= k;
                }
            }
        }
    }
    pack.young = young.max(0.0);
    pack.population = adults.max(0.0) + pack.young;
    obs.dispersers = dispersers;
    obs
}

/// Les morts d'un tick parmi `n` loups, chacun avec la probabilité `p`
/// (CADRAGE §48.1) : des loups entiers ; la fraction de loup qui reste (un
/// effectif continu par les naissances) est tirée à son poids, et sa mort la
/// retire entière. L'espérance reste `n · p`.
fn whole_deaths(n: f32, p: f32, rng: &mut Pcg32) -> f32 {
    let (mut k, mut left) = (0.0f32, n);
    while left > 0.0 {
        if rng.next_f32() < p * left.min(1.0) {
            k += 1.0;
        }
        left -= 1.0;
    }
    k.min(n.max(0.0))
}

/// Probabilité qu'une attaque de la meute tue sa proie (CAP 3.3) : elle croît
/// avec le nombre de loups jusqu'à un plateau propre à la proie (MacNulty et
/// al. 2012, Yellowstone : wapiti ~2 % pour un loup seul, ~20 % dès 4 ; bison
/// 3-10 %, plateau vers 13). Cerf : le wapiti ; renne et gazelle : la même
/// valeur, faute de source (choix) ; aurochs : le bison, un loup seul à 1/10
/// du plateau (choix).
pub fn attack_success(pack: f32, prey: Species) -> f32 {
    let (lone, best, plateau) = match prey {
        Species::Aurochs => (0.006, 0.06, 13.0),
        _ => (0.02, 0.20, 4.0),
    };
    lone + (best - lone) * ((pack - 1.0) / (plateau - 1.0)).clamp(0.0, 1.0)
}

/// Vecteur unitaire fuyant `threat`. Si la menace est pile dessus, on part
/// vers +x plutôt que de diviser par zéro.
fn away_from(pos: (f64, f64), threat: (f64, f64)) -> (f64, f64) {
    let (dx, dy) = cairn_core::geo::delta(threat, pos);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-6 { (1.0, 0.0) } else { (dx / len, dy / len) }
}

/// Portée de la vue et de l'ouïe sous le couvert forestier (VEN-3a), propre à
/// la détection et distincte de la fusion des groupes. Choix non sourcé : la
/// portée de visibilité en forêt n'est pas trouvée (`SOURCES.md` « Distance
/// d'alerte et de fuite en forêt » : un loup repère un leurre de cerf à
/// ~70 m, des chevreuils fuient à 40-65 m). Elle vaut ce que valait la portée
/// de contact entre groupes en VEN-2 (200 m).
pub(crate) const COVER_SIGHT_TILES: f64 = km_to_tiles(0.2);

/// Portée de la vue et de l'ouïe sous le couvert du lieu (VEN-2) : en forêt,
/// [`COVER_SIGHT_TILES`] ; en milieu ouvert, pas de borne propre — la portée
/// de l'espèce s'applique dans toutes les directions.
pub(crate) fn sight_tiles(biome: Biome) -> f64 {
    match biome {
        Biome::TemperateForest | Biome::Taiga | Biome::TropicalForest => COVER_SIGHT_TILES,
        _ => f64::INFINITY,
    }
}

/// Cosinus du demi-angle du cône d'odeur (45°) : une cible y est « au vent ».
/// Choix non sourcé (`SOURCES.md` « Vent et portées » : non trouvé).
const SCENT_CONE_COS: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// L'observateur en `obs` perçoit-il `target` (VEN-2) ? À portée de vue,
/// dans toutes les directions (`sight`, bornée par la portée de l'espèce) ;
/// au-delà, par l'odorat seul (`scent`), si la cible est au vent — son odeur
/// arrive portée par le vent. Un jour calme (`wind` = `None`), pas d'odorat.
fn perceives(obs: (f64, f64), target: (f64, f64), scent: f64, sight: f64, wind: Option<(f64, f64)>) -> bool {
    let (dx, dy) = cairn_core::geo::delta(target, obs);
    let d2 = dx * dx + dy * dy;
    let sight = sight.min(scent);
    if d2 <= sight * sight {
        return true;
    }
    if d2 > scent * scent {
        return false;
    }
    wind.is_some_and(|w| (dx * w.0 + dy * w.1) >= SCENT_CONE_COS * d2.sqrt())
}

/// La plus grande portée d'alerte des herbivores ([`Species::flee_radius`],
/// la gazelle) : la case de l'index des menaces (VOA-5).
pub(crate) const THREAT_REACH_MAX_TILES: f64 = km_to_tiles(1.0);

/// En deçà de ce nombre de menaces, les parcourir toutes coûte moins que
/// l'index (VOA-5b : ≈ 2 ns par menace contre ≈ 100 ns par recherche dans
/// l'index, mesuré à 50 menaces). Le résultat est le même des deux façons :
/// une constante de coût, sans effet sur le monde.
pub(crate) const THREAT_INDEX_MIN: usize = 64;

/// La menace la plus proche dans `threats` que le troupeau perçoit : par
/// l'odorat dans le `radius` de l'espèce (la gazelle loin, l'aurochs non) si
/// elle est au vent, par la vue sous le couvert (`sight`) sinon (VEN-2).
/// Départage déterministe par distance puis par ordre de la liste. `near`,
/// s'il est donné, indexe `threats` par cases d'au moins `radius` (VOA-5) :
/// rien n'est perçu au-delà de `radius`, seules les cases voisines comptent ;
/// sans lui, toute la liste est parcourue (peu de menaces, VOA-5b).
fn nearest_threat(
    pos: (f64, f64),
    threats: &[(f64, f64)],
    near: Option<&CellIndex>,
    radius: f64,
    sight: f64,
    wind: Option<(f64, f64)>,
) -> Option<(f64, f64)> {
    let mut best: Option<(f64, usize)> = None;
    let mut consider = |i: usize| {
        let t = threats[i];
        let d2 = cairn_core::geo::distance2(t, pos);
        if perceives(pos, t, radius, sight, wind) && best.is_none_or(|(bd, bi)| d2 < bd || (d2 == bd && i < bi)) {
            best = Some((d2, i));
        }
    };
    match near {
        Some(near) => {
            debug_assert!(radius <= near.r, "portée d'alerte {radius} au-delà de la case de l'index {}", near.r);
            near.around(pos).for_each(&mut consider);
        }
        None => (0..threats.len()).for_each(&mut consider),
    }
    best.map(|(_, i)| threats[i])
}

/// Où naît la fille d'une scission : à `d` tuiles de la mère dans la direction
/// tirée, ou, si c'est l'eau, en tournant de 45° en 45° de part et d'autre ;
/// sinon auprès de la mère. Avant (2026-11-19), la direction tirée était gardée
/// même au large : un troupeau de la côte semait des filles en mer, qui n'en
/// sortaient plus (`try_move` refuse l'eau).
pub(crate) fn fission_spot(pos: (f64, f64), angle: f64, d: f64, land: impl Fn(i64, i64) -> bool) -> (f64, f64) {
    for turn in [0.0f64, 45.0, -45.0, 90.0, -90.0, 135.0, -135.0, 180.0] {
        let a = angle + turn.to_radians();
        let p = cairn_core::geo::offset(pos, (a.cos_p() * d, a.sin_p() * d));
        let t = cairn_core::geo::tile_of(p);
        if land(t.0, t.1) {
            return p;
        }
    }
    pos
}

/// Déplace `pos` de `step` tuiles dans la direction `dir`, en refusant
/// d'entrer dans l'eau : la faune terrestre ne traverse pas l'océan. Sondé
/// dans le **baseline** (élévation), comme la marche humaine — matérialiser
/// des chunks pour ça écroulerait le LRU.
fn try_move(world: &World, pos: &mut Position, dir: (f64, f64), step: f64) {
    let next = cairn_core::geo::offset(pos.xy(), (dir.0 * step, dir.1 * step));
    let t = cairn_core::geo::tile_of(next);
    if world.worldgen().elevation(t.0, t.1) > 0.0 {
        (pos.x, pos.y) = next;
    }
}

/// Un pas de poursuite (CAP 3.3) : droit vers la proie si la terre le permet,
/// sinon en biais — 45°, puis 90°, puis 135° de chaque côté, toujours dans le
/// même ordre — pour longer la rive au lieu de s'y arrêter. Un loup contourne
/// un lac ; sans cela, une meute dont la proie était de l'autre côté d'une eau
/// restait sur la rive jusqu'à mourir de faim (seed 1337, forêt).
pub(crate) fn pursue(worldgen: &cairn_worldgen::WorldGen, pos: &mut Position, dir: (f64, f64), step: f64) {
    for turn in [0.0f64, 45.0, -45.0, 90.0, -90.0, 135.0, -135.0] {
        let (s, c) = turn.to_radians().sin_cos_p();
        let d = (dir.0 * c - dir.1 * s, dir.0 * s + dir.1 * c);
        let next = cairn_core::geo::offset(pos.xy(), (d.0 * step, d.1 * step));
        let t = cairn_core::geo::tile_of(next);
        if worldgen.elevation(t.0, t.1) > 0.0 {
            (pos.x, pos.y) = next;
            return;
        }
    }
}

/// La tuile la plus fournie en biomasse à portée de brout, et sa biomasse.
/// Échantillonnage en croix (8 directions + sur place) : 9 lectures par
/// troupeau et par tick, pas un balayage.
///
/// **Les ex æquo sont départagés au hasard** (tirage dérivé de la seed, donc
/// déterministe), et c'est essentiel : sur une prairie uniforme les huit
/// voisins portent la même herbe, et un départage par l'ordre de la liste
/// ferait gagner toujours la même direction. Mesuré : tous les troupeaux du
/// monde marchaient **plein est en ligne droite à 1,9 km/jour** — une dérive
/// balistique au lieu d'une errance. Le hasard rend la marche diffusive,
/// c'est-à-dire un vrai domaine vital.
/// Les neuf sondes de pâture autour d'un troupeau : sur place et à
/// `GRAZE_SAMPLE_TILES` dans les huit directions.
const PASTURE_PROBES: [(i64, i64); 9] = [
    (0, 0),
    (GRAZE_SAMPLE_TILES, 0), (-GRAZE_SAMPLE_TILES, 0), (0, GRAZE_SAMPLE_TILES), (0, -GRAZE_SAMPLE_TILES),
    (GRAZE_SAMPLE_TILES, GRAZE_SAMPLE_TILES), (-GRAZE_SAMPLE_TILES, GRAZE_SAMPLE_TILES),
    (GRAZE_SAMPLE_TILES, -GRAZE_SAMPLE_TILES), (-GRAZE_SAMPLE_TILES, -GRAZE_SAMPLE_TILES),
];

/// La sonde vers laquelle un troupeau sauvage pâture ce tick, parmi les neuf de
/// [`PASTURE_PROBES`], pour un tirage `draw`.
///
/// HAB (a) : le troupeau ne garde que les sondes où il trouve le plus de sa
/// ration (son facteur d'habitat sur le sol de la sonde), et le tirage choisit
/// parmi elles. HAB (b) n'y touche pas (pré-mortem, point 4) : une sonde qui
/// lirait ce qu'elle porte est un autre mécanisme. Quand toutes se valent — loin de tout bord, presque partout —,
/// le tirage choisit exactement la même sonde qu'avant. Aucune constante : la
/// bête compare ce que vaut chaque touffe pour elle (le cerf en forêt le jour,
/// les bovins vers le milieu ouvert, `SOURCES.md`, « Choix de l'habitat »).
pub(crate) fn wild_pasture(world: &mut World, here: (i64, i64), species: Species, draw: u32) -> (i64, i64) {
    let mut value = [0.0f32; 9];
    for (k, &(dx, dy)) in PASTURE_PROBES.iter().enumerate() {
        let p = cairn_core::geo::offset_tile(here, (dx, dy));
        value[k] = species.habitat_factor(world.ground(p.0, p.1).biome);
    }
    let best = value.iter().copied().fold(f32::MIN, f32::max);
    let kept: Vec<usize> = (0..9).filter(|&k| value[k] == best).collect();
    let (dx, dy) = PASTURE_PROBES[kept[(draw as usize) % kept.len()]];
    cairn_core::geo::offset_tile(here, (dx, dy))
}

fn best_pasture(
    world: &mut World,
    rng: &mut Pcg32,
    pos: (f64, f64),
    stats: &mut FaunaStats,
) -> ((i64, i64), u8) {
    let _ = &stats;
    let here = (pos.0.floor() as i64, pos.1.floor() as i64);
    let r = GRAZE_SAMPLE_TILES;
    let mut candidates = [(here, 0u8); 9];
    let mut n = 0;
    let mut best_biomass = 0u8;
    // Remplissage des sondes : somme, minimum, nombre. Sous feature seulement —
    // calculer la capacité de neuf tuiles par troupeau et par tick est
    // exactement le genre de coût qu'on ne met pas dans le binaire de
    // production pour une mesure.
    #[cfg(feature = "fauna-stats")]
    let mut acc: (f64, f64, u32) = (0.0, f64::INFINITY, 0);
    for (dx, dy) in [
        (0, 0),
        (r, 0), (-r, 0), (0, r), (0, -r),
        (r, r), (-r, r), (r, -r), (-r, -r),
    ] {
        let p = cairn_core::geo::offset_tile(here, (dx, dy));
        let tile = world.peek_tile(p.0, p.1);
        if !tile.is_walkable() {
            continue;
        }
        #[cfg(feature = "fauna-stats")]
        {
            let cap = crate::ecology::effective_capacity(&tile);
            if cap > 0 {
                let f = f64::from(tile.biomass) / f64::from(cap);
                acc.0 += f;
                acc.1 = acc.1.min(f);
                acc.2 += 1;
            }
        }
        match tile.biomass.cmp(&best_biomass) {
            std::cmp::Ordering::Greater => {
                best_biomass = tile.biomass;
                candidates[0] = (p, tile.biomass);
                n = 1;
            }
            std::cmp::Ordering::Equal => {
                candidates[n] = (p, tile.biomass);
                n += 1;
            }
            std::cmp::Ordering::Less => {}
        }
    }
    #[cfg(feature = "fauna-stats")]
    if acc.2 > 0 {
        let biome = world.peek_tile(here.0, here.1).biome;
        stats.pasture_sample(biome, acc.0 / f64::from(acc.2), acc.1);
    }
    if n == 0 {
        return (here, 0); // cerné par l'eau : on ne bouge pas
    }
    candidates[(rng.next_u32() as usize) % n]
}

/// Cap de migration : vers le plus chaud, sondé au nord et au sud. C'est ce
/// qui produit la migration saisonnière — l'hiver rend la bande d'origine
/// stérile, le troupeau descend, et le printemps le fait remonter. Aucun
/// calendrier n'est consulté.
fn migration_heading(world: &mut World, climate: &Climate, pos: (f64, f64), time: SimTime) -> (f64, f64) {
    let here = (pos.0.floor() as i64, pos.1.floor() as i64);
    let (north, south) = (here.1 - MIGRATE_PROBE_TILES, here.1 + MIGRATE_PROBE_TILES);
    let t_north = {
        let tile = world.ground(here.0, north);
        climate.daily_mean(&tile, here.0, north, time)
    };
    let t_south = {
        let tile = world.ground(here.0, south);
        climate.daily_mean(&tile, here.0, south, time)
    };
    if t_north > t_south { (0.0, -1.0) } else { (0.0, 1.0) }
}

/// Durée pendant laquelle une piste de troupeau se lit (CHA-2) : quelques
/// heures à quelques jours selon le sol et la météo (Liebenberg, *The Art of
/// Tracking* : l'âge d'une trace se lit à sa dégradation). Ordre de grandeur,
/// choix : deux jours.
pub const TRAIL_HOURS: u64 = 48;
/// Largeur de la bande où un marcheur remarque la piste d'un troupeau en la
/// croisant (une piste de dizaines de bêtes fait une dizaine de mètres de
/// large ; on regarde le sol à quelques pas). Ordre de grandeur, choix.
pub const TRAIL_READ_TILES: f64 = km_to_tiles(0.015);
/// Vue sous laquelle une piste ne se lit plus (CHA-2b) : le pisteur lit
/// l'empreinte et sa dégradation de près, à la lumière du jour ; de nuit il
/// s'arrête et reprend au matin. Le clair de lune n'est pas modélisé. Ordre de
/// grandeur, choix : la moitié de la vue de jour.
pub const TRAIL_SIGHT: f32 = 0.5;

/// Une piste : les positions d'un troupeau, une par heure, de la plus vieille
/// à la plus récente.
pub type Trail = std::collections::VecDeque<((f64, f64), u64)>;

/// Les pistes des troupeaux sauvages : une position par heure, sur
/// [`TRAIL_HOURS`], **triées par `FaunaId`** (ordre stable ; VOA-3 : un
/// vecteur trié refait chaque heure par fusion avec la liste des vivants, au
/// lieu d'un arbre consulté troupeau par troupeau, au même contenu).
pub type HerdTrails = Vec<(u64, Trail)>;

/// Une heure de pistes : chaque troupeau sauvage laisse sa trace ; les traces
/// trop vieilles s'effacent ; les troupeaux disparus aussi.
pub fn lay_trails(fauna: &hecs::World, trails: &mut HerdTrails, tick: u64) {
    // Le cheptel gardé n'est pas du gibier qu'on piste.
    let mut now: Vec<(u64, (f64, f64))> = fauna
        .query::<(&FaunaId, &Herd, &Position)>()
        .iter()
        .filter(|(_, (_, herd, _))| herd.anchor.is_none())
        .map(|(_, (id, _, pos))| (id.0, (pos.x, pos.y)))
        .collect();
    now.sort_unstable_by_key(|&(id, _)| id);
    let mut old = std::mem::take(trails).into_iter().peekable();
    trails.reserve(now.len());
    for (id, pos) in now {
        // Les pistes des troupeaux disparus (identifiants sautés) s'effacent.
        while old.next_if(|(o, _)| *o < id).is_some() {}
        let mut t = old.next_if(|(o, _)| *o == id).map(|(_, t)| t).unwrap_or_default();
        t.push_back((pos, tick));
        while t.front().is_some_and(|(_, at)| tick.saturating_sub(*at) >= TRAIL_HOURS) {
            t.pop_front();
        }
        trails.push((id, t));
    }
}

/// La marche de `from` à `to` croise-t-elle une piste fraîche ? Renvoie le
/// point le plus récent de cette piste (où elle mène) et son heure. Le
/// pisteur suit la trace : il apprend où le troupeau est passé en dernier.
pub fn crossed_trail(trails: &HerdTrails, from: (f64, f64), to: (f64, f64), reach: f64) -> Option<((f64, f64), u64)> {
    let (mx, my) = cairn_core::geo::midpoint(from, to);
    let half = (cairn_core::geo::distance(from, to)) / 2.0;
    let mut best: Option<((f64, f64), u64)> = None;
    for (_, t) in trails {
        let Some(&newest) = t.back() else { continue };
        // Tri grossier : une piste de deux jours s'étend sur quelques km.
        if cairn_core::geo::distance((mx, my), newest.0) > half + km_to_tiles(12.0) {
            continue;
        }
        // Les carrés des distances, sans racine : la distance ne sert qu'à la comparer à la portée
        // (DET-3 : ce test faisait 0,9 million de `hypot` par pas avec 40 humains).
        let reach2 = reach * reach;
        let crosses = t.iter().zip(t.iter().skip(1)).any(|(a, b)| segment_distance2(from, to, a.0, b.0) <= reach2);
        if crosses && best.is_none_or(|(_, at)| newest.1 > at) {
            best = Some(newest);
        }
    }
    best
}

/// Carré de la distance entre deux segments du plan (0 s'ils se croisent).
fn segment_distance2(p1: (f64, f64), p2: (f64, f64), q1: (f64, f64), q2: (f64, f64)) -> f64 {
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        let ((ax, ay), (bx, by)) = (cairn_core::geo::delta(o, a), cairn_core::geo::delta(o, b));
        ax * by - ay * bx
    };
    let (d1, d2, d3, d4) = (cross(q1, q2, p1), cross(q1, q2, p2), cross(p1, p2, q1), cross(p1, p2, q2));
    if ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0)) {
        return 0.0;
    }
    let point_seg2 = |p: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        let ((abx, aby), (pax, pay)) = (cairn_core::geo::delta(a, b), cairn_core::geo::delta(a, p));
        let len2 = abx * abx + aby * aby;
        let t = if len2 > 0.0 { ((pax * abx + pay * aby) / len2).clamp(0.0, 1.0) } else { 0.0 };
        let (dx, dy) = (pax - t * abx, pay - t * aby);
        dx * dx + dy * dy
    };
    point_seg2(p1, q1, q2).min(point_seg2(p2, q1, q2)).min(point_seg2(q1, p1, p2)).min(point_seg2(q2, p1, p2))
}

/// Le système des troupeaux : fuite, pâture, migration, démographie.
/// `threats` = positions des humains et des meutes (tout ce qui fait fuir).
/// Renvoie les entités à retirer et les scissions à créer — les mutations
/// structurelles se font hors itération.
#[allow(clippy::too_many_arguments)]
pub fn update_herds(
    fauna: &mut hecs::World,
    world: &mut World,
    climate: &Climate,
    time: SimTime,
    seed: WorldSeed,
    threats: &[(f64, f64)],
    stats: &mut FaunaStats,
    range: &mut Rangeland,
    fence: Option<(&[(f64, f64)], f64)>,
) -> (Vec<hecs::Entity>, Vec<Fission>, LifeFlows) {
    // Sans la feature, `stats` est un type vide : le paramètre ne coûte rien et
    // évite une seconde signature.
    let _ = &stats;
    let tick_seed = seed.derive(salt::FAUNA) ^ splitmix64(time.tick);
    // Le vent du jour (VEN-2) : l'écart ne se tire qu'une fois par tour.
    let air = crate::weather::wind_offset(seed, time.tick / cairn_core::TICKS_PER_DAY);
    let mut doomed = Vec::new();
    let mut fissions = Vec::new();
    let mut life = LifeFlows::default();
    // Les menaces par cases de la plus grande portée d'alerte (VOA-5), quand
    // elles sont assez nombreuses pour que l'index paie (VOA-5b).
    let near_threats = (threats.len() >= THREAT_INDEX_MIN)
        .then(|| CellIndex::new(THREAT_REACH_MAX_TILES, threats.iter().copied()));
    #[cfg(feature = "profile")]
    let mut prof = [0u64; 4];
    #[cfg(feature = "profile")]
    let mut detail = [0u64; 5];

    // La demande de chaque maille, sur l'état du début du tour : toutes les
    // têtes qui y paissent, chacune à ce qu'elle peut manger.
    #[cfg(feature = "profile")]
    let t0 = std::time::Instant::now();
    // Par espèce (HAB (b)) : chacune mange son régime ; ce qu'elle retire de
    // la maille est ce qu'elle mange, panse comprise (`share_forage`), à son
    // appétit du jour (HIV-1c : le cerf mange moins l'hiver, il ne prend pas
    // plus).
    let today = time.tick / cairn_core::TICKS_PER_DAY;
    let mut demand: std::collections::BTreeMap<(i64, i64), ByHerbivore> = std::collections::BTreeMap::new();
    for (_, (herd, pos)) in fauna.query::<(&Herd, &Position)>().iter() {
        if let Some(i) = herd.species.herbivore_index() {
            let pd = photo_day(climate, pos.x as i64, pos.y as i64, today);
            demand.entry(range_zone((pos.x, pos.y))).or_insert([0.0; 4])[i] +=
                herd.forage_heads() * herd.species.daily_ration_kg() * herd.species.appetite_at(pd);
        }
    }
    // Ce que chaque maille offre ce tick : les bêtes y broutent le fourrage sur
    // pied (CAP 3.1b), une fois par maille, avant que chacune ne lise sa
    // satiété.
    let food: std::collections::BTreeMap<(i64, i64), ByHerbivore> = demand
        .iter()
        .map(|(&zone, d)| (zone, range.graze(world.worldgen(), climate, zone, time, d)))
        .collect();
    // Et ce que la saison y dit (CAP 3.2) : le reverdissement ne se lit qu'au
    // premier tick du jour, pour n'ouvrir qu'une saison des naissances.
    let day = time.tick / cairn_core::TICKS_PER_DAY;
    let first_tick = time.tick % cairn_core::TICKS_PER_DAY == 0;
    let springs: std::collections::BTreeMap<(i64, i64), Spring> = demand
        .keys()
        .map(|&zone| {
            let s = range.spring(world.worldgen(), climate, zone, day);
            (zone, if s == Spring::GreenUp && !first_tick { Spring::None } else { s })
        })
        .collect();
    #[cfg(feature = "profile")]
    {
        prof[3] += t0.elapsed().as_nanos() as u64;
    }

    for (entity, (id, herd, pos)) in fauna.query_mut::<(&FaunaId, &mut Herd, &mut Position)>() {
        // — Pas de LOD sur les troupeaux. —
        //
        //   Six tentatives mesurées, toutes fausses. Ralentir les proies seules
        //   donne +953 % de prédateurs ; ralentir les deux côtés casse la
        //   dynamique de rencontre, dont le cycle — attaquer, la proie détale,
        //   la rattraper — est plus court que la fenêtre ; exempter les meutes
        //   recrée le premier biais à +454 %.
        //
        //   **Un couple proie-prédateur ne se laisse pas grossir
        //   temporellement.** Ce qui se grossit sans dommage, c'est ce qui n'a
        //   pas de partenaire couplé : la flore (voir `ecology`), champ et non
        //   acteur, dont le rattrapage est *exact* par forme fermée.
        //
        //   **Attention en relisant ceci.** Ce commentaire s'est longtemps
        //   terminé par « la faune pèse 6,4 % du temps de tick, l'écologie
        //   58 % : il n'y a rien à gagner ici ». C'est faux depuis le
        //   balayage épars de l'écologie (92ef903) : la faune pèse désormais
        //   **84,8 %** et reste le seul effectif non borné. Ce qui reste vrai,
        //   et qui est la seule chose que ce commentaire doit interdire, c'est
        //   le **LOD temporel** — les six biais ci-dessus ne dépendent pas du
        //   profil. Optimiser la faune autrement (grille spatiale pour les
        //   requêtes de voisinage, coût par entité) reste entièrement ouvert.
        let mut rng = Pcg32::new(tick_seed, id.0);

        // Le souffle revient, qu'il y ait une menace ou non — et il revient en
        // **temps de jeu**, pas en nombre de tours. Sous LOD, un troupeau qui
        // n'agit qu'une fois toutes les 24 heures serait resté essoufflé 72
        // heures au lieu de 3 : incapable de fuir, il se faisait prendre. Le
        // biais mesuré était de +106 % sur les prédateurs, pour une confusion
        // d'unités entre « ticks » et « tours ».
        herd.flee_ticks = herd.flee_ticks.saturating_sub(1);
        // Où il était avant de bouger : le bord de la faune se juge sur le pas
        // entier du tick (fuite, pâture ou migration — un seul par tick).
        let start = (pos.x, pos.y);
        // Le pays où il est, à son échelle (CHA-5, coût) : biome et
        // température du chunk de 128 m, pas la tuile de 2 m.
        #[cfg(feature = "profile")]
        let t0 = std::time::Instant::now();
        let here_tile = world.ground(start.0.floor() as i64, start.1.floor() as i64);
        #[cfg(feature = "profile")]
        {
            detail[0] += t0.elapsed().as_nanos() as u64;
        }

        // — Fuite : elle prime sur tout le reste, y compris la faim — mais
        //   seulement si la bête a encore du souffle.
        #[cfg(feature = "profile")]
        let t0 = std::time::Instant::now();
        let wind = crate::weather::wind_toward(world.worldgen(), air.0, air.1, start).toward;
        let threat =
            nearest_threat((pos.x, pos.y), threats, near_threats.as_ref(), herd.species.flee_radius(), sight_tiles(here_tile.biome), wind);
        #[cfg(feature = "profile")]
        {
            prof[0] += t0.elapsed().as_nanos() as u64;
        }
        let bolting = match threat {
            Some(t) if herd.flee_ticks == 0 => {
                herd.state = HerdState::Fleeing;
                herd.flee_ticks = FLEE_COOLDOWN;
                try_move(world, pos, away_from((pos.x, pos.y), t), FLEE_STEP_TILES);
                // Le paysage de la peur (CHA-2c) : chaque fuite tire un peu le
                // domaine vers où elle a mené. Une alerte isolée ne le déplace
                // guère ; un dérangement répété du même côté l'emporte.
                if let Some(home) = herd.home.as_mut() {
                    *home = cairn_core::geo::toward(*home, pos.xy(), HOME_FEAR_SHIFT);
                }
                true
            }
            // Menacé mais à bout de souffle : il ne détale pas, et il ne
            // broute pas non plus — c'est là qu'il se fait prendre.
            Some(_) => {
                herd.state = HerdState::Fleeing;
                true
            }
            None => false,
        };

        if !bolting {
            // — Pâture : viser l'herbe la plus fournie à portée. C'est *elle*
            //   qui répond au manque local — un creux de pâture ne déclenche
            //   pas la migration, il pousse simplement le troupeau vers le
            //   voisin le plus vert. Une zone entièrement broutée fait donc
            //   fondre puis dériver le troupeau, sans stampede.
            #[cfg(feature = "profile")]
            let t0 = std::time::Instant::now();
            // Ce que le troupeau mange vient du fourrage de sa maille (CAP
            // 3.1b). Le cheptel ancré vise encore l'herbe la plus fournie des
            // tuiles autour du camp et la broute ; le gibier sauvage erre dans
            // son domaine, d'une des neuf sondes tirée au hasard (CHA-5, coût :
            // décision de l'utilisateur du 2026-11-08 — il ne vise plus la tuile
            // la plus verte et ne broute plus les tuiles, double compte de son
            // fourrage de maille).
            let (target, biomass) = if herd.anchor.is_some() {
                best_pasture(world, &mut rng, (pos.x, pos.y), stats)
            } else {
                let here = (pos.x.floor() as i64, pos.y.floor() as i64);
                (wild_pasture(world, here, herd.species, rng.next_u32()), 0)
            };
            let _ = biomass;
            #[cfg(feature = "profile")]
            {
                prof[1] += t0.elapsed().as_nanos() as u64;
            }

            // — Mesure du fourrage. Bloc sous `cfg` et non appel no-op, parce
            //   qu'il faut relire la tuile d'où vient l'herbe pour connaître sa
            //   capacité : ce coût-là ne doit pas exister hors de la feature. —
            #[cfg(feature = "fauna-stats")]
            {
                let t = world.peek_tile(target.0, target.1);
                stats.forage_sample(
                    here_tile.biome,
                    herd.satiation,
                    biomass,
                    crate::ecology::effective_capacity(&t),
                );
            }

            #[cfg(feature = "profile")]
            let t_walk = std::time::Instant::now();
            let winter = !climate.grows(&here_tile, pos.x.floor() as i64, pos.y.floor() as i64, time);
            #[cfg(feature = "profile")]
            {
                detail[4] += t_walk.elapsed().as_nanos() as u64;
            }
            if let Some(anchor) = herd.anchor {
                // — Cheptel ancré (domestication) : il **reste au foyer**. Trop
                //   loin → il y revient ; sinon il broute sur place. Il ne migre
                //   pas (le clan l'abrite l'hiver). C'est ce qui fait qu'un
                //   troupeau apprivoisé « suit » les gens au lieu de partir avec
                //   les saisons — sans règle « reste ici ».
                herd.state = HerdState::Grazing;
                let d = cairn_core::geo::distance2(pos.xy(), anchor).sqrt();
                if d > HERD_LEASH_TILES {
                    try_move(world, pos, away_from(anchor, (pos.x, pos.y)), GRAZE_STEP_TILES);
                } else {
                    let (dx, dy) = cairn_core::geo::delta(pos.xy(), (target.0 as f64 + 0.5, target.1 as f64 + 0.5));
                    let len = (dx * dx + dy * dy).sqrt();
                    if len > 1e-6 {
                        try_move(world, pos, (dx / len, dy / len), GRAZE_STEP_TILES.min(len));
                    }
                }
                #[cfg(feature = "profile")]
                let t0 = std::time::Instant::now();
                graze(world, (pos.x, pos.y), herd.population);
                #[cfg(feature = "profile")]
                {
                    prof[2] += t0.elapsed().as_nanos() as u64;
                }
            } else if winter && herd.species.migrates_in_winter() {
                // Seul l'hiver — la pâture gelée sur toute la bande — met le
                // migrateur en route vers le chaud. Lentement. Le domaine suit
                // le troupeau qui migre ; les résidents restent (CHA-1b).
                herd.home = Some((pos.x, pos.y));
                herd.state = HerdState::Migrating;
                let dir = migration_heading(world, climate, (pos.x, pos.y), time);
                // Un peu de dispersion latérale : les troupeaux ne migrent
                // pas en file indienne sur le même méridien.
                let jitter = (rng.next_f64() - 0.5) * 0.6;
                let len = (1.0f64 + jitter * jitter).sqrt();
                try_move(world, pos, (jitter / len, dir.1 / len), MIGRATE_STEP_TILES);
            } else {
                herd.state = HerdState::Grazing;
                // Fidélité au site (CHA-1) : hors de son domaine — chassé par
                // une fuite, ou poussé par la pâture —, il y revient au pas
                // ; dedans, il broute où l'herbe est la meilleure. Les cerfs
                // reviennent à leur domaine en quelques heures après un
                // dérangement, même un incendie (Cervus/Odocoileus).
                let home = *herd.home.get_or_insert((pos.x, pos.y));
                let (hx, hy) = cairn_core::geo::delta(pos.xy(), home);
                let from_home = (hx * hx + hy * hy).sqrt();
                let (dx, dy) = if from_home > herd.species.home_range_radius() {
                    (hx, hy)
                } else {
                    cairn_core::geo::delta(pos.xy(), (target.0 as f64 + 0.5, target.1 as f64 + 0.5))
                };
                let len = (dx * dx + dy * dy).sqrt();
                if len > 1e-6 {
                    try_move(world, pos, (dx / len, dy / len), GRAZE_STEP_TILES.min(len));
                }
            }
            #[cfg(feature = "profile")]
            {
                detail[1] += t_walk.elapsed().as_nanos() as u64;
            }
        }

        // — Le bord de la faune (D′) : un troupeau sauvage ne franchit pas le
        //   bord vers l'extérieur. Le pas est refusé, comme devant l'eau ; le
        //   cheptel domestiqué, qui suit son clan, n'est pas concerné. —
        if let Some((humans, perimeter)) = fence
            && herd.anchor.is_none()
            && crosses_perimeter(start, (pos.x, pos.y), humans, perimeter)
        {
            pos.x = start.0;
            pos.y = start.1;
        }

        // Domaine vital : chemin parcouru contre déplacement net, après que le
        // troupeau a bougé (fuite, pâture ou migration confondues).
        #[cfg(feature = "profile")]
        let t0 = std::time::Instant::now();
        stats.herd_step(id.0, (pos.x, pos.y), time.tick / cairn_core::TICKS_PER_DAY);
        #[cfg(feature = "profile")]
        {
            detail[3] += t0.elapsed().as_nanos() as u64;
        }

        // — Le pays : la satiété que sa maille donne à son espèce, **que le
        //   troupeau ait brouté ou fui** (un fuyard chronique qui y échappait
        //   montait à un million de têtes à l'an 5, chantier de dérive G) ; ce
        //   que l'espèce y trouve dépend de son régime et de ce que la maille
        //   fait pousser (HAB (b)). La maille se lit à la position de début de
        //   tour, celle qui a servi à compter sa demande.
        #[cfg(feature = "profile")]
        let t0 = std::time::Instant::now();
        let satiety = match (food.get(&range_zone(start)), herd.species.herbivore_index()) {
            (Some(f), Some(i)) => f[i],
            _ => 1.0,
        };
        let spring = springs.get(&range_zone(start)).copied().unwrap_or(Spring::None);
        let habitat = herd.species.habitat_factor(here_tile.biome);
        // La satiété est relative à la demande, faite à l'appétit du jour
        // (HIV-1c) ; ce qui entre dans le bilan est la part de la ration.
        let appetite_now = herd.species.appetite_at(photo_day(climate, start.0 as i64, start.1 as i64, today));
        herd.satiation = (satiety * appetite_now).min(1.0);
        if let Some(i) = herd.species.herbivore_index() {
            range.fed[i] += f64::from(herd.forage_heads() * herd.species.daily_ration_kg() * DT_DAYS * herd.satiation);
        }
        let k = DT_DAYS / HERD_OBS_DAYS;
        herd.obs_off_habitat += (f32::from(u8::from(habitat < 1.0)) - herd.obs_off_habitat) * k;
        herd.obs_bare += (f32::from(u8::from(satiety < 0.24)) - herd.obs_bare) * k;
        #[cfg(feature = "profile")]
        {
            prof[3] += t0.elapsed().as_nanos() as u64;
        }

        // — Démographie : la nourriture remplit ou vide les réserves, les
        //   réserves commandent (CAP 3.1a), la saison ouvre les naissances
        //   (CAP 3.2). —
        #[cfg(feature = "profile")]
        let t_life = std::time::Instant::now();
        let pd = photo_day(climate, start.0 as i64, start.1 as i64, time.tick / cairn_core::TICKS_PER_DAY);
        life.add(&herd_life_tick(herd, herd.satiation, spring, pd));
        // Sous une bête (GRP-1c) : la mortalité continue a ôté une fraction de
        // tête, mais une bête vit ou meurt entière. Elle reste une bête avec
        // la probabilité de ce qu'il en reste, sinon elle meurt : l'espérance
        // des têtes est conservée, rien n'est retiré deux fois.
        let lone = herd.population < HERD_MIN && herd.population > 0.0 && {
            let keep = herd.population / HERD_MIN;
            rng.next_f32() < keep
        };
        if lone {
            let scale = HERD_MIN / herd.population;
            herd.scale_classes(scale);
            herd.population = HERD_MIN;
        }
        if herd.population < HERD_MIN {
            doomed.push(entity);
        } else if herd.anchor.is_none()
            && herd.tameness <= 0.0
            && herd.population >= 2.0
            && rng.next_f32() < HERD_SPLIT_PER_HEAD2 * herd.population * herd.population
        {
            // Scission (GRP-1b) : une part tirée uniformément entre une bête et
            // toutes sauf une s'en va, avec sa part des jeunes et des
            // naissances à venir. Le cheptel d'un clan ne se scinde pas.
            let n = herd.population;
            let f = (1.0 + rng.next_f32() * (n - 2.0)) / n;
            let mut daughter = Herd::new(n * f, herd.species);
            herd.population = n * (1.0 - f);
            daughter.young = herd.young * f;
            herd.young *= 1.0 - f;
            daughter.subadults = herd.subadults * f;
            herd.subadults *= 1.0 - f;
            daughter.bearing = herd.bearing * f;
            herd.bearing *= 1.0 - f;
            daughter.pregnant = herd.pregnant * f;
            herd.pregnant *= 1.0 - f;
            daughter.mothers = herd.mothers * f;
            herd.mothers *= 1.0 - f;
            daughter.pregnant_nursing = herd.pregnant_nursing * f;
            herd.pregnant_nursing *= 1.0 - f;
            stats.herd_fission(id.0);
            let angle = rng.next_f64() * std::f64::consts::TAU;
            let d = GROUP_CONTACT_TILES + 1.0;
            // La fille hérite de l'espèce de la mère et de ses réserves.
            daughter.condition = herd.condition;
            daughter.nursing_condition = herd.nursing_condition;
            daughter.bearing_ticks = herd.bearing_ticks;
            daughter.since_birth_season = herd.since_birth_season;
            daughter.since_rut = herd.since_rut;
            // Observation (HAB) : la fille garde le temps récent de sa mère.
            daughter.obs_off_habitat = herd.obs_off_habitat;
            daughter.obs_bare = herd.obs_bare;
            let wg = world.worldgen();
            let at = fission_spot((pos.x, pos.y), angle, d, |x, y| wg.elevation(x, y) > 0.0);
            fissions.push((at.0, at.1, daughter));
        }
        #[cfg(feature = "profile")]
        {
            detail[2] += t_life.elapsed().as_nanos() as u64;
        }
    }
    #[cfg(feature = "profile")]
    for (acc, ns) in HERD_PROF.iter().zip(prof) {
        acc.fetch_add(ns, std::sync::atomic::Ordering::Relaxed);
    }
    #[cfg(feature = "profile")]
    for (acc, ns) in HERD_DETAIL.iter().zip(detail) {
        acc.fetch_add(ns, std::sync::atomic::Ordering::Relaxed);
    }
    (doomed, fissions, life)
}

/// Chronométrage interne de [`update_herds`] (M2-faune), sous `profile` :
/// nanosecondes cumulées de la fuite (`nearest_threat`, balaie meutes +
/// humains), de la pâture (`best_pasture` et la lecture de la tuile) et du
/// broutage (`graze`, écritures) et de la satiété de maille (demande et
/// production, étape 4). Le reste du tour — déplacements,
/// démographie — s'obtient par différence avec la phase « 4d troupeaux ».
/// Des atomiques plutôt qu'un paramètre : `fauna` ne connaît pas le profileur
/// de `Sim`, et la simulation est mono-fil.
#[cfg(feature = "profile")]
pub static HERD_PROF: [std::sync::atomic::AtomicU64; 4] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];

/// Suite du chronométrage de [`update_herds`] (voie A de la nature, coût d'un
/// troupeau-heure), sous `profile` : nanosecondes cumulées de la lecture du
/// pays (`World::ground`), de la marche (saison, pas de pâture ou de
/// migration, `try_move`), de la vie (photopériode, démographie, scission),
/// du relevé du domaine vital (`herd_step`) et, dans la marche, de la saison
/// seule (`Climate::grows`).
#[cfg(feature = "profile")]
pub static HERD_DETAIL: [std::sync::atomic::AtomicU64; 5] = [
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
    std::sync::atomic::AtomicU64::new(0),
];

/// Un index de points par cases carrées de côté `r` (VOA-4) : un vecteur trié
/// par (ligne, colonne) de case, où les trois cases voisines d'une ligne sont
/// contiguës. [`around`](CellIndex::around) rend **tous** les points à moins de
/// `r` d'une position (et d'autres, plus loin) : un filtre exact par la
/// distance suit toujours.
pub(crate) struct CellIndex {
    r: f64,
    cells: Vec<((i64, i64), usize)>,
}

impl CellIndex {
    /// Les points, indexés par leur rang dans l'itérateur.
    pub(crate) fn new(r: f64, points: impl Iterator<Item = (f64, f64)>) -> Self {
        let key = |p: (f64, f64)| ((p.1 / r).floor() as i64, (p.0 / r).floor() as i64);
        let mut cells: Vec<((i64, i64), usize)> = points.enumerate().map(|(i, p)| (key(p), i)).collect();
        cells.sort_unstable();
        Self { r, cells }
    }

    /// Les rangs des points des neuf cases autour de `p`, dans un ordre qui n'est
    /// pas celui des rangs : un départage par le rang reste à faire.
    pub(crate) fn around(&self, p: (f64, f64)) -> impl Iterator<Item = usize> + '_ {
        let (cy, cx) = ((p.1 / self.r).floor() as i64, (p.0 / self.r).floor() as i64);
        (cy - 1..=cy + 1).flat_map(move |row| {
            let lo = self.cells.partition_point(|&(k, _)| k < (row, cx - 1));
            let hi = self.cells.partition_point(|&(k, _)| k <= (row, cx + 1));
            self.cells[lo..hi].iter().map(|&(_, i)| i)
        })
    }
}

/// Les paires de points à `r` tuiles au plus l'un de l'autre, `(i, j)` avec
/// `i < j`, rangées comme deux boucles emboîtées les donneraient. Géométrie
/// plane : sur la sphère, une case de `r` tuiles de grille perdrait des paires
/// (`docs/domaines/monde/chantiers/J2-d2.md`, « Débat », point 6).
pub(crate) fn pairs_within(r: f64, points: impl Iterator<Item = (f64, f64)>) -> Vec<(usize, usize)> {
    let pts: Vec<(f64, f64)> = points.collect();
    // Une tuile de marge : deux points à `r` exactement ne sautent pas une case
    // par l'arrondi de la division.
    let index = CellIndex::new(r + 1.0, pts.iter().copied());
    let mut out = Vec::new();
    for (i, &p) in pts.iter().enumerate() {
        let first = out.len();
        out.extend(index.around(p).filter(|&j| j > i && cairn_core::geo::distance2(pts[j], p) <= r * r).map(|j| (i, j)));
        out[first..].sort_unstable();
    }
    out
}

/// Un troupeau tel que le voit la passe de fusion : (identifiant stable,
/// position, effectif, espèce, sauvage). « Sauvage » = ni ancré à un foyer ni
/// en cours d'apprivoisement : le cheptel appartient à un clan, et fondre un
/// troupeau qu'on apprivoise diluerait le travail de l'éleveur.
pub type MergeView = (u64, (f64, f64), f32, Species, bool);

/// **Fusion des groupes** (chantier de dérive, E ; GRP-1b) — le pendant de la
/// scission. Deux groupes sauvages de même espèce qui **se voient** (à moins
/// de `GROUP_CONTACT_TILES`) se rejoignent, chaque heure ; plus de plafond de
/// taille, la scission défait les gros groupes. Index par cases de la portée :
/// le même résultat qu'en comparant toutes les paires, en temps linéaire.
///
/// Pourquoi : sous la densité-dépendance (étape 4), un troupeau ne grossit plus
/// jusqu'à la fission, et les moitiés issues des fissions passées ne se
/// rejoignaient jamais. Les têtes plafonnaient, les **entités** montaient — et
/// le coût suit les entités (M2-faune) : 622 troupeaux de 34 têtes, 4 tps.
///
/// Appariement glouton dans l'ordre des identifiants, au plus proche (à
/// égalité, le plus petit identifiant) : déterministe. Au plus une fusion par
/// troupeau et par passe. Renvoie des couples (absorbeur, absorbé), en indices
/// de `herds` ; l'absorbeur est le plus gros (à égalité, le plus petit id).
pub fn merge_plan(herds: &[MergeView]) -> Vec<(usize, usize)> {
    let r = GROUP_CONTACT_TILES;
    // Clé de case (ligne, colonne) : les trois cases voisines d'une même ligne
    // sont contiguës dans le vecteur trié (VOA-1 : un vecteur trié au lieu d'un
    // arbre de cases, une allocation par case, au même plan).
    let key = |p: (f64, f64)| ((p.1 / r).floor() as i64, (p.0 / r).floor() as i64);
    let mut cells: Vec<((i64, i64), usize)> =
        herds.iter().enumerate().filter(|(_, h)| h.4).map(|(i, h)| (key(h.1), i)).collect();
    cells.sort_unstable();
    let mut order: Vec<usize> = (0..herds.len()).collect();
    order.sort_by_key(|&i| herds[i].0);
    let mut taken = vec![false; herds.len()];
    let mut plan = Vec::new();
    for &i in &order {
        let (id_i, pos_i, pop_i, sp_i, wild_i) = herds[i];
        if taken[i] || !wild_i {
            continue;
        }
        let (cy, cx) = key(pos_i);
        // Au plus proche, à égalité le plus petit identifiant : un critère qui
        // ne dépend pas de l'ordre de parcours des cases.
        let mut best: Option<(f64, u64, usize)> = None;
        for row in [cy - 1, cy, cy + 1] {
            let lo = cells.partition_point(|&(k, _)| k < (row, cx - 1));
            let hi = cells.partition_point(|&(k, _)| k <= (row, cx + 1));
            for &(_, j) in &cells[lo..hi] {
                let (id_j, pos_j, _, sp_j, _) = herds[j];
                if j == i || taken[j] || sp_j != sp_i {
                    continue;
                }
                let d2 = cairn_core::geo::distance2(pos_j, pos_i);
                if d2 < r * r && best.is_none_or(|(bd, bid, _)| d2 < bd || (d2 == bd && id_j < bid)) {
                    best = Some((d2, id_j, j));
                }
            }
        }
        if let Some((_, id_j, j)) = best {
            taken[i] = true;
            taken[j] = true;
            let pop_j = herds[j].2;
            let i_absorbs = pop_i > pop_j || (pop_i == pop_j && id_i < id_j);
            plan.push(if i_absorbs { (i, j) } else { (j, i) });
        }
    }
    plan
}

/// Le troupeau broute : la tuile sous lui et ses quatre voisines. C'est ce
/// qui laisse une traînée pâturée visible, et ce qui fait qu'un troupeau trop
/// gros épuise sa propre pâture.
fn graze(world: &mut World, pos: (f64, f64), population: f32) {
    let here = (pos.0.floor() as i64, pos.1.floor() as i64);
    let per_tile = (GRAZE_PER_HEAD * population / 5.0) as u16;
    // Moins de cinq têtes ne retirent rien (troncature) : ne pas charger ni
    // salir cinq tuiles pour une écriture nulle (CHA-5, coût).
    if per_tile == 0 {
        return;
    }
    for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        let p = cairn_core::geo::offset_tile(here, (dx, dy));
        let tile = world.tile_mut(p.0, p.1);
        tile.biomass = tile.biomass.saturating_sub(per_tile.min(255) as u8);
    }
}

/// Rayon auquel on mesure la densité locale de proies autour d'une meute :
/// 2 km, quatre fois le rayon de chasse. C'est l'échelle du garde-manger, pas
/// celle du coup de dent — une réponse fonctionnelle se lit contre la densité
/// *disponible*, pas contre celle qu'on est en train de mordre.
pub const PACK_SENSE_RADIUS_TILES: f64 = km_to_tiles(2.0);

/// Bornes hautes des classes de densité locale (têtes dans `PACK_SENSE_RADIUS`).
/// Échelonnées en puissances approximatives de trois : la question est la
/// *forme* de la courbe sur plusieurs ordres de grandeur, pas sa valeur en un
/// point.
#[cfg(feature = "fauna-stats")]
pub const DENSITY_EDGES: [f32; 8] =
    [1.0, 10.0, 30.0, 100.0, 300.0, 1000.0, 3000.0, f32::INFINITY];

/// Télémétrie de la faune — **mesure seulement**, aucune rétroaction sur la
/// simulation, donc aucun risque pour le déterminisme. Type vide hors de la
/// feature `fauna-stats` : les appels s'évaporent à la compilation, comme pour
/// `profile` et `chunk-stats`.
///
/// Elle répond à deux des trois questions de P1 (la troisième — réponse
/// numérique et son retard — se lit sur la série quotidienne du banc, qui n'a
/// besoin de rien ici) :
///
/// - **réponse fonctionnelle** : prises par prédateur et par jour, rangées par
///   classe de densité locale de proies. `attack_success` ne fait pas apparaître la
///   densité, mais le rayon de chasse et l'écrêtage par le troupeau visé
///   peuvent en introduire une dépendance *de fait* — c'est précisément ce
///   qu'on ne veut pas déduire.
/// - **fraction de refuge** : part des troupeaux jamais entrés dans le rayon de
///   chasse d'une meute. Sans refuge, rien n'empêche mathématiquement la
///   prédation d'aller jusqu'à zéro proie.
#[cfg(not(feature = "fauna-stats"))]
#[derive(Default)]
pub struct FaunaStats;

#[cfg(not(feature = "fauna-stats"))]
impl FaunaStats {
    #[inline(always)]
    pub fn encounter(&mut self, _pos: &Position, _herds: &[HerdView], _pred: f32, _kills: f32) {}
    #[inline(always)]
    pub fn herds_alive(&mut self, _herds: &[HerdView]) {}
    #[inline(always)]
    pub fn herd_step(&mut self, _id: u64, _pos: (f64, f64), _day: u64) {}
    #[inline(always)]
    pub fn herd_fission(&mut self, _id: u64) {}
}

/// Un troupeau au recensement quotidien : (identifiant, position, effectif,
/// satiété, en fuite).
#[cfg(feature = "fauna-stats")]
pub type CensusHerd = (u64, (f64, f64), f32, f32, bool);

/// Rayon du recensement de densité autour d'un troupeau (M1-faune) : 2 km, à
/// l'échelle du domaine vital mesuré (1,5 km net sur 15 j). C'est la zone dont
/// la pâture nourrit ce troupeau — donc celle où une densité-dépendance, si
/// elle existait, devrait se lire.
#[cfg(feature = "fauna-stats")]
pub const HERD_CROWD_RADIUS_TILES: f64 = km_to_tiles(2.0);

/// Bornes hautes des classes de densité du recensement (têtes dans
/// `HERD_CROWD_RADIUS`, le troupeau lui-même compris — d'où un plancher
/// pratique à `HERD_MIN`). Échelonnées comme `DENSITY_EDGES`, décalées vers le
/// haut : on cherche la forme sur plusieurs ordres de grandeur.
#[cfg(feature = "fauna-stats")]
pub const CROWD_EDGES: [f32; 8] =
    [30.0, 100.0, 300.0, 1000.0, 3000.0, 10000.0, 30000.0, f32::INFINITY];

/// Une classe de densité du recensement quotidien. Deux taux nets, et c'est
/// leur écart qui compte : le **potentiel** ne voit que la satiété (le
/// fourrage), le **réalisé** voit tout ce qui a retiré des têtes depuis la
/// veille (prédation, chasse humaine comprises).
#[cfg(feature = "fauna-stats")]
#[derive(Default, Clone, Copy)]
pub struct Crowd {
    pub herd_days: u64,
    pub heads_sum: f64,
    pub satiation_sum: f64,
    /// Troupeaux-jours à satiété ≥ 1 : la natalité est déjà à son plafond.
    pub satiated: u64,
    pub potential_sum: f64,
    /// Troupeaux-jours ayant un recensement la veille (le réalisé s'y calcule).
    pub realized_n: u64,
    pub realized_sum: f64,
    /// Pondéré par l'effectif de la veille : `Σ pop·r / Σ pop` est le taux de
    /// l'ensemble, confrontable à la série `tetes` du banc.
    pub realized_w: f64,
    pub realized_pop: f64,
    /// Troupeaux recensés la veille dans cette classe et disparus depuis
    /// (sous `HERD_MIN`) — le réalisé des survivants seuls serait biaisé.
    pub vanished: u64,
    /// — Les troupeaux EN FUITE au recensement. Leur satiété n'est pas
    ///   recalculée pendant la fuite : si un troupeau fuit sans cesse, il garde
    ///   celle de sa naissance (1,0) et échappe au frein de la maille. Ces
    ///   champs mesurent l'hypothèse au lieu de la déduire. —
    pub pop_sum: f64,
    pub fleeing: u64,
    pub fleeing_pop: f64,
    pub fleeing_sat_sum: f64,
}

/// Ce qui limite le fourrage d'un troupeau, par biome. **Le discriminateur du
/// régulateur par le bas** : sur la seule satiété, un troupeau qui fond parce
/// que la steppe ne donne pas davantage et un troupeau qui fond parce qu'il a
/// tout brouté se ressemblent exactement. Les distinguer demande de comparer la
/// biomasse trouvée à la **capacité de la tuile où elle a été trouvée**.
#[cfg(feature = "fauna-stats")]
#[derive(Default, Clone, Copy)]
pub struct Forage {
    /// Herd-ticks observés dans ce biome (hors fuite : un troupeau qui détale
    /// ne broute pas et n'a pas de satiété du jour).
    pub ticks: u64,
    pub satiation_sum: f64,
    /// Somme du **taux de remplissage** `biomasse trouvée / capacité de la
    /// tuile` : 1,0 = pâture pleine *pour ce biome*, donc le broutage n'y est
    /// pour rien.
    pub fill_sum: f64,
    /// Herd-ticks sous la satiété d'équilibre — le troupeau y perd des têtes.
    pub declining: u64,
    /// Parmi ceux-là, pâture **pleine** (remplissage > 0,9) : le biome ne peut
    /// pas les nourrir, et aucune repousse n'y changera rien.
    pub declining_full_pasture: u64,
    /// Parmi ceux-là, pâture **épuisée** (remplissage < 0,5) : le régulateur par
    /// le bas a effectivement agi, c'est le mécanisme qu'on espère voir.
    pub declining_grazed_out: u64,
    /// Parmi ceux-là, tuile **stérile** (capacité nulle : océan, glacier). Ni
    /// pleine ni broutée — il n'y a jamais rien eu à manger. Compté à part
    /// parce que les ranger sous « broutée à ras » faisait dire au verdict que
    /// le régulateur avait agi : 7 936 herd-ticks de côte sur seed 1337
    /// annonçaient « régulateur à 100 % » sur un rivage nu.
    pub declining_sterile: u64,
    /// Histogramme de satiété, dix classes de 0,1.
    pub sat_hist: [u64; 10],
    /// — Ce que les **neuf sondes** de `best_pasture` voient vraiment, et non
    ///   seulement la meilleure d'entre elles.
    ///
    ///   Le remplissage déjà mesuré (`fill_sum`) porte sur la tuile *retenue*,
    ///   donc sur un maximum : il vaut 1,000 partout, ce qui ne départage pas
    ///   « le pâturage n'est pas entamé » de « il l'est, et le maximum le
    ///   cache ». Un paysage sérieusement brouté présente encore une tuile
    ///   pleine tous les 160 m. La moyenne et le minimum du voisinage
    ///   tranchent : s'ils collent à 1 aussi, il n'y a rien à percevoir et la
    ///   régulation par le fourrage est hors d'atteinte à ces densités. —
    pub sample_ticks: u64,
    pub sample_fill_sum: f64,
    pub sample_min_fill_sum: f64,
}

/// Suivi du **domaine vital** d'un troupeau, sur une fenêtre glissante de la
/// durée d'une repousse. Ce qu'on cherche : le chemin parcouru contre le
/// déplacement net. Chemin ≫ net ⇒ la bête tourne déjà dans un domaine, et le
/// confiner demande de resserrer une portée existante. Chemin ≈ net ⇒ elle
/// dérive, et il faut lui donner un domaine qu'elle n'a pas.
#[cfg(feature = "fauna-stats")]
#[derive(Clone, Copy)]
pub struct Track {
    pub window_start: (f64, f64),
    pub last: (f64, f64),
    pub path: f64,
    pub start_day: u64,
}

/// Fenêtre de suivi, en jours : la durée qu'une tuile broutée met à repousser
/// (~15 j à r = 0,08). C'est l'échelle à laquelle « revenir sur sa pâture »
/// veut dire quelque chose.
#[cfg(feature = "fauna-stats")]
pub const RANGE_WINDOW_DAYS: u64 = 15;

#[cfg(feature = "fauna-stats")]
#[derive(Default)]
pub struct FaunaStats {
    /// Suivi en cours, par troupeau.
    pub tracks: std::collections::BTreeMap<u64, Track>,
    /// Fenêtres achevées : (chemin parcouru, déplacement net), en tuiles.
    pub windows: Vec<(f64, f64)>,
    /// Indexé par `Biome as u8` — `#[repr(u8)]` le garantit, et il y a douze
    /// biomes.
    pub forage: [Forage; 12],
    /// Par classe de densité : (pack-ticks, prédateurs cumulés, prises
    /// cumulées, pack-ticks ayant effectivement pris). Les prédateurs sont
    /// cumulés et non moyennés pour que « prises par prédateur » se calcule à
    /// la fin, pondéré par l'effectif — une classe visitée par une grosse meute
    /// ne doit pas compter comme une visitée par une petite.
    pub response: [(u64, f64, f64, u64); 8],
    /// Troupeaux **distincts** entrés dans le rayon de chasse au moins une fois.
    pub hunted: std::collections::BTreeSet<u64>,
    /// Troupeaux **distincts** ayant existé. Le complément donne le refuge.
    pub seen: std::collections::BTreeSet<u64>,
    /// Recensement quotidien par classe de densité (M1-faune).
    pub crowd: [Crowd; 8],
    /// Le recensement de la veille : effectif (corrigé des fissions survenues
    /// depuis) et classe, par troupeau.
    pub census_prev: std::collections::BTreeMap<u64, (f32, usize)>,
    /// Jours de fuite consécutifs au recensement, par troupeau.
    pub flee_streak: std::collections::BTreeMap<u64, u32>,
    /// Têtes des troupeaux en fuite, par durée de fuite ininterrompue :
    /// 1 jour, 2-6, 7-29, 30 et plus.
    pub streak_pop: [f64; 4],
}

#[cfg(feature = "fauna-stats")]
impl FaunaStats {
    /// Une rencontre : la densité locale vue par cette meute, appariée à ce
    /// qu'elle a prélevé ce tick.
    pub fn encounter(&mut self, pos: &Position, herds: &[HerdView], pred: f32, kills: f32) {
        let (sense2, hunt2) = (
            PACK_SENSE_RADIUS_TILES * PACK_SENSE_RADIUS_TILES,
            PACK_HUNT_RADIUS_TILES * PACK_HUNT_RADIUS_TILES,
        );
        let mut local = 0.0f32;
        for h in herds {
            let d2 = cairn_core::geo::distance2(h.pos, pos.xy());
            if d2 <= sense2 {
                local += h.population;
            }
            if d2 <= hunt2 {
                self.hunted.insert(h.entity.to_bits().get());
            }
        }
        let i = DENSITY_EDGES.iter().position(|&e| local < e).unwrap_or(7);
        let slot = &mut self.response[i];
        slot.0 += 1;
        slot.1 += f64::from(pred);
        slot.2 += f64::from(kills);
        if kills > 0.0 {
            slot.3 += 1;
        }
    }

    /// Les troupeaux vivants de ce tick — appelé **une fois par tick**, pas par
    /// meute, sinon on paierait le même ensemble autant de fois qu'il y a de
    /// meutes pour n'y rien ajouter.
    pub fn herds_alive(&mut self, herds: &[HerdView]) {
        for h in herds {
            self.seen.insert(h.entity.to_bits().get());
        }
    }

    /// Un pas de troupeau : cumule le chemin, et clôt la fenêtre quand elle est
    /// écoulée. Appelé après le déplacement du tick.
    pub fn herd_step(&mut self, id: u64, pos: (f64, f64), day: u64) {
        let t = self.tracks.entry(id).or_insert(Track {
            window_start: pos,
            last: pos,
            path: 0.0,
            start_day: day,
        });
        t.path += cairn_core::geo::distance(t.last, pos);
        t.last = pos;
        if day.saturating_sub(t.start_day) >= RANGE_WINDOW_DAYS {
            let net = cairn_core::geo::distance(t.window_start, pos);
            self.windows.push((t.path, net));
            *t = Track { window_start: pos, last: pos, path: 0.0, start_day: day };
        }
    }

    /// Une fission vient de couper ce troupeau en deux : son effectif de la
    /// veille est ramené à la moitié restante, sans quoi le taux réalisé
    /// lirait la scission comme une hécatombe de −0,69/j.
    pub fn herd_fission(&mut self, id: u64) {
        if let Some(prev) = self.census_prev.get_mut(&id) {
            prev.0 *= 0.5;
        }
    }

    /// Le recensement quotidien de M1-faune : pour chaque troupeau, les têtes à
    /// moins de `HERD_CROWD_RADIUS` (lui compris), sa satiété et ses deux taux
    /// nets. Quadratique en troupeaux, mais une fois par jour et sous feature.
    /// `herds` = (id, position, effectif, satiété).
    pub fn crowd_census(&mut self, herds: &[CensusHerd]) {
        let r2 = HERD_CROWD_RADIUS_TILES * HERD_CROWD_RADIUS_TILES;
        let mut next = std::collections::BTreeMap::new();
        let mut streaks = std::collections::BTreeMap::new();
        for &(id, pos, pop, sat, fleeing) in herds {
            let heads: f32 = herds
                .iter()
                .filter(|h| cairn_core::geo::distance2(pos, h.1) <= r2)
                .map(|h| h.2)
                .sum();
            let i = CROWD_EDGES.iter().position(|&e| heads < e).unwrap_or(7);
            let c = &mut self.crowd[i];
            c.herd_days += 1;
            c.heads_sum += f64::from(heads);
            c.satiation_sum += f64::from(sat);
            if sat >= 1.0 {
                c.satiated += 1;
            }
            // Depuis CAP 3.2 : la tendance des réserves (satiété − entretien).
            c.potential_sum += f64::from(sat.clamp(0.0, 1.0) - HERD_UPKEEP);
            c.pop_sum += f64::from(pop);
            if fleeing {
                c.fleeing += 1;
                c.fleeing_pop += f64::from(pop);
                c.fleeing_sat_sum += f64::from(sat);
                let streak = self.flee_streak.get(&id).copied().unwrap_or(0) + 1;
                streaks.insert(id, streak);
                let k = match streak {
                    1 => 0,
                    2..=6 => 1,
                    7..=29 => 2,
                    _ => 3,
                };
                self.streak_pop[k] += f64::from(pop);
            }
            if let Some(&(prev, _)) = self.census_prev.get(&id)
                && prev > 0.0
            {
                let r = f64::from(pop / prev).ln_p();
                c.realized_n += 1;
                c.realized_sum += r;
                c.realized_w += f64::from(prev) * r;
                c.realized_pop += f64::from(prev);
            }
            next.insert(id, (pop, i));
        }
        for (id, &(_, i)) in &self.census_prev {
            if !next.contains_key(id) {
                self.crowd[i].vanished += 1;
            }
        }
        self.census_prev = next;
        self.flee_streak = streaks;
    }

    /// Le voisinage sondé par `best_pasture`, en moyenne et au pire.
    pub fn pasture_sample(&mut self, biome: cairn_worldgen::Biome, mean: f64, min: f64) {
        let f = &mut self.forage[biome as usize];
        f.sample_ticks += 1;
        f.sample_fill_sum += mean;
        f.sample_min_fill_sum += min;
    }

    /// Un herd-tick de pâture : le biome où il broute, la satiété qui en
    /// résulte, la biomasse trouvée et la capacité de la tuile qui la portait.
    pub fn forage_sample(
        &mut self,
        biome: cairn_worldgen::Biome,
        satiation: f32,
        found: u8,
        cap: u8,
    ) {
        let f = &mut self.forage[biome as usize];
        f.ticks += 1;
        f.satiation_sum += f64::from(satiation);
        // Capacité nulle (océan, glacier) : pas de remplissage définissable.
        let fill = if cap == 0 { 0.0 } else { f64::from(found) / f64::from(cap) };
        f.fill_sum += fill;
        let bin = ((satiation.clamp(0.0, 0.999) * 10.0) as usize).min(9);
        f.sat_hist[bin] += 1;
        if satiation < HERD_UPKEEP {
            f.declining += 1;
            // Les trois classes sont exclusives et couvrent tout : sans la
            // garde sur `cap`, une tuile stérile tombait dans « broutée à ras »
            // par le seul fait que son remplissage est nul.
            if cap == 0 {
                f.declining_sterile += 1;
            } else if fill > 0.9 {
                f.declining_full_pasture += 1;
            } else if fill < 0.5 {
                f.declining_grazed_out += 1;
            }
        }
    }
}

/// Le système des meutes : poursuite du gibier, prises, démographie.
/// Renvoie les prises à appliquer aux troupeaux et les meutes à retirer.
/// Les marques des meutes (LOU (c3), CADRAGE §44) : pour chaque maille de
/// pâturage, la meute qui l'a marquée en dernier (`FaunaId`) et le jour de sa
/// marque. Le territoire d'une meute est la terre où sa marque est la plus
/// fraîche : il naît de là où elle passe, et rétrécit quand une voisine
/// marque plus souvent.
pub type PackMarks = std::collections::BTreeMap<(i64, i64), (u64, u64)>;

/// Jours pendant lesquels une marque compte : les marques odorantes restent
/// détectables 2 à 3 semaines (NPS Yellowstone, `SOURCES.md`) ; le banc
/// tourne aux deux bouts (14 et 21, porte B).
pub const PACK_MARK_DAYS: u64 = 21;

/// Lutte entre meutes (LOU (c5) ; Cassidy et al. 2015, Yellowstone,
/// `SOURCES.md`) : une mort pour 12 interactions sur 121, chez la perdante ;
/// la plus nombreuse l'emporte avec des cotes multipliées par 2,4 par loup
/// d'avance (« +140 % »).
const STRIFE_DEATH: f32 = 12.0 / 121.0;
const STRIFE_ODDS_PER_WOLF: f32 = 2.4;

/// Observation (LOU (c), CADRAGE §41.1) : ce que font les meutes selon le
/// gibier de leur maille, pour juger la voie B contre le modèle fin par le
/// **même calcul** des deux côtés. La simulation ne la lit pas ; `None` par
/// défaut (hors du témoin T0).
#[derive(Debug, Clone, Default)]
pub struct PackResponse {
    /// Réponse fonctionnelle, par (vue, classe de densité) : la vue au lieu de
    /// la meute (`RESPONSE_OPEN`, `RESPONSE_COVER_WIND`, `RESPONSE_COVER_CALM`),
    /// la classe des groupes par km² de sa maille, toutes espèces
    /// ([`density_class`]). Chaque tick de meute affamée y ajoute
    /// [`RESP_HUNGRY`] 1, [`RESP_HELD`] ou [`RESP_FOUND`] 1 (proie tenue, ou
    /// perçue ce tick), et la densité de sa maille par espèce
    /// ([`RESP_GROUPS`], [`RESP_HEADS`] : groupes et têtes par km²) ; une
    /// attaque et une prise s'ajoutent par espèce ([`RESP_ATTACKS`],
    /// [`RESP_KILLS`]).
    pub functional: std::collections::BTreeMap<(u8, u8), [f64; RESP_LEN]>,
    /// Réponse numérique, par (meute, an).
    pub numerical: std::collections::BTreeMap<(u64, u64), PackYear>,
    /// Taille des groupes sauvages, par (espèce, sous couvert) : Σ têtes et
    /// Σ groupes, relevés au premier tick de chaque jour, le couvert lu sur le
    /// sol du troupeau (`World::ground`) ; la taille moyenne est leur rapport.
    pub groups: std::collections::BTreeMap<(u8, u8), [f64; 2]>,
}

pub const RESPONSE_OPEN: u8 = 0;
pub const RESPONSE_COVER_WIND: u8 = 1;
pub const RESPONSE_COVER_CALM: u8 = 2;
pub const RESP_HUNGRY: usize = 0;
pub const RESP_HELD: usize = 1;
pub const RESP_FOUND: usize = 2;
pub const RESP_ATTACKS: usize = 3;
pub const RESP_KILLS: usize = 7;
pub const RESP_GROUPS: usize = 11;
pub const RESP_HEADS: usize = 15;
/// Parmi les ticks affamés sans proie tenue : Σ des troupeaux à moins de
/// l'odorat (0,4 km), Σ de ceux que la meute perçoit (`perceives`), ticks où
/// au moins un est à moins de l'odorat, ticks où au moins un est perçu ; sans
/// regarder à qui est le troupeau ni s'il vient d'être attaqué (la proie
/// trouvée, [`RESP_FOUND`], les regarde).
pub const RESP_IN_DISC: usize = 19;
pub const RESP_PERCEIVED: usize = 20;
pub const RESP_ANY_IN_DISC: usize = 21;
pub const RESP_ANY_PERCEIVED: usize = 22;
pub const RESP_LEN: usize = 23;

/// Une année d'une meute (observation, LOU (c)) : loups·jours, prises (têtes),
/// viande gagnée (kg), naissances, morts de fond, morts de faim, dispersants,
/// effectif au premier et au dernier tick vus dans l'année.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PackYear {
    pub species: u8,
    pub wolf_days: f64,
    pub kills: f64,
    pub meat_kg: f64,
    pub born: f64,
    pub died_background: f64,
    pub died_starved: f64,
    pub dispersers: f64,
    /// Loups morts dans la lutte entre meutes (LOU (c5)).
    pub died_strife: f64,
    /// Dispersants (CADRAGE §46.2) : loups·jours passés en route, effectif à
    /// l'installation, effectif sorti de la boîte d'un banc.
    pub seeking_days: f64,
    pub settled: f64,
    /// Distance en ligne droite du départ à l'installation, km.
    pub settled_km: f64,
    pub emigrated: f64,
    /// Morts en route (CADRAGE §47, débat du 2026-12-05) : fond, faim, lutte
    /// des ticks passés à chercher ; reste effacé d'une meute en route tombée
    /// sous `PACK_MIN`.
    pub road_background: f64,
    pub road_starved: f64,
    pub road_strife: f64,
    pub road_lost: f64,
    /// Le couple (CADRAGE §48.2) : effectif reçu par un loup seul, effectif
    /// d'un solitaire qui l'a rejoint.
    pub joined: f64,
    pub absorbed: f64,
    pub first: f32,
    pub last: f32,
}

/// Classe d'une densité de groupes par km² : 0 sans groupe ; puis une classe
/// par doublement, 1 sous 0,25 /km², 2 de 0,25 à 0,5… 9 de 32 à 64, 10 au-delà.
pub fn density_class(groups_km2: f64) -> u8 {
    if groups_km2 <= 0.0 {
        return 0;
    }
    let (mut class, mut bound) = (1u8, 0.25f64);
    while groups_km2 >= bound && class < 10 {
        class += 1;
        bound *= 2.0;
    }
    class
}

/// Aire d'une maille de pâturage, km².
/// Voie B (CADRAGE §42, §51.1) : l'aire, km², où une meute perçoit le gibier
/// à l'instant (`perceives`) : le disque de sa vue (bornée par son odorat), et
/// par vent le quart de l'anneau jusqu'à l'odorat (le cône de 45°).
pub fn count_seen_km2(sight_km: f64, wind: bool) -> f64 {
    let r = PACK_SMELL_TILES / km_to_tiles(1.0);
    let s = sight_km.min(r);
    let pi = std::f64::consts::PI;
    pi * s * s + if wind { (pi * r * r - pi * s * s) / 4.0 } else { 0.0 }
}

/// Voie B, la fuite (CADRAGE §51.1) : la part de cette aire (km²) où le
/// gibier a vu la meute à sa place d'avant, à `moved_km` d'ici, dans son rayon
/// d'alerte borné par la vue (`rho_km`), et s'est enfui. Le cône d'odeur est
/// compté pour un quart de son anneau.
pub fn count_fled_km2(sight_km: f64, wind: bool, rho_km: f64, moved_km: f64) -> f64 {
    let r = PACK_SMELL_TILES / km_to_tiles(1.0);
    let s = sight_km.min(r);
    let disc = lens_km2(s, rho_km, moved_km);
    disc + if wind { (lens_km2(r, rho_km, moved_km) - disc) / 4.0 } else { 0.0 }
}

/// Aire commune de deux disques de rayons `a` et `b` dont les centres sont à
/// `d` (mêmes unités).
fn lens_km2(a: f64, b: f64, d: f64) -> f64 {
    let pi = std::f64::consts::PI;
    if a <= 0.0 || b <= 0.0 || d >= a + b {
        return 0.0;
    }
    if d <= (a - b).abs() {
        return pi * a.min(b).powi_p(2);
    }
    let x = a * a * ((d * d + a * a - b * b) / (2.0 * d * a)).acos_p();
    let y = b * b * ((d * d + b * b - a * a) / (2.0 * d * b)).acos_p();
    let z = 0.5 * ((-d + a + b) * (d + a - b) * (d - a + b) * (d + a + b)).sqrt();
    x + y - z
}

fn zone_km2() -> f64 {
    (RANGE_ZONE_TILES / km_to_tiles(1.0)).powi_p(2)
}

#[allow(clippy::too_many_arguments)]
pub fn update_packs(
    fauna: &mut hecs::World,
    world: &World,
    herds: &[HerdView],
    stats: &mut FaunaStats,
    hunt: &mut HuntFlows,
    range: &mut Rangeland,
    climate: &Climate,
    time: SimTime,
    seed: WorldSeed,
    marks: &mut PackMarks,
    mark_days: u64,
    contacts: &mut std::collections::BTreeSet<(u64, u64)>,
    adult_death: f32,
    hunger_border: f32,
    mut response: Option<&mut PackResponse>,
    mut counts: Option<(&mut crate::field::FaunaField, bool)>,
) -> (Vec<Kill>, Vec<hecs::Entity>, Vec<PackFission>) {
    let tick_seed = seed.derive(salt::PREDATION) ^ splitmix64(time.tick);
    let day = time.tick / cairn_core::TICKS_PER_DAY;
    let air = crate::weather::wind_offset(seed, day);
    let first_tick = time.tick % cairn_core::TICKS_PER_DAY == 0;
    let mut kills = Vec::new();
    let mut doomed = Vec::new();
    let mut fissions = Vec::new();
    stats.herds_alive(herds);

    // Une meute nouvelle s'installe là où elle est : son centre, où elle
    // revient au-delà de 8 km. Des dispersants en route n'ont pas de centre
    // (CADRAGE §46.2).
    for (_, (pack, pos)) in fauna.query_mut::<(&mut Pack, &Position)>() {
        if !pack.seeking {
            pack.home.get_or_insert((pos.x, pos.y));
        }
    }
    // — Le couple (CADRAGE §48.2) : un solitaire en route sur une maille que
    //   marque de frais un loup seul fixé (moins de deux adultes) de son espèce,
    //   qui n'est ni sa meute natale ni un frère, suit ses marques et le rejoint ; la meute
    //   naît. Un loup seul en reçoit un par tour au plus. Le solitaire sort à
    //   zéro, sans mort comptée. Ordre des ids : rien ne dépend de l'itération. —
    {
        let mut lone: std::collections::BTreeMap<u64, (Option<u64>, Species)> = std::collections::BTreeMap::new();
        let mut seekers: Vec<(u64, (f64, f64), Option<u64>, Species)> = Vec::new();
        for (_, (id, p, pos)) in fauna.query::<(&FaunaId, &Pack, &Position)>().iter() {
            if p.seeking && leaves_alone(p.species) {
                seekers.push((id.0, (pos.x, pos.y), p.natal, p.species));
            } else if p.population - p.young < 2.0 {
                lone.insert(id.0, (p.natal, p.species));
            }
        }
        seekers.sort_by_key(|s| s.0);
        let mut joins: Vec<(u64, u64)> = Vec::new();
        for (me, p, natal, species) in seekers {
            let Some(&(who, d)) = marks.get(&range_zone(p)) else { continue };
            let Some(&(their_natal, their_species)) = lone.get(&who) else { continue };
            let kin = natal == Some(who) || (natal.is_some() && natal == their_natal);
            if who != me && day < d + mark_days && !kin && species == their_species {
                joins.push((who, me));
                lone.remove(&who);
            }
        }
        if !joins.is_empty() {
            let mut gone: std::collections::BTreeMap<u64, (f32, f32, f32, f32, f32)> = std::collections::BTreeMap::new();
            for (_, (id, p, pos)) in fauna.query_mut::<(&FaunaId, &mut Pack, &Position)>() {
                if !joins.iter().any(|j| j.1 == id.0) {
                    continue;
                }
                gone.insert(id.0, (p.population, p.young, p.meat, p.stomach, p.condition));
                if let Some(r) = response.as_deref_mut() {
                    // Observation : son année finit à zéro, ce qu'il a donné, d'où il venait.
                    let y = r.numerical.entry((id.0, day / cairn_core::DAYS_PER_YEAR)).or_default();
                    y.last = 0.0;
                    y.absorbed += f64::from(p.population);
                    if let Some(o) = p.origin {
                        y.settled_km = cairn_core::geo::distance(o, pos.xy()) / km_to_tiles(1.0);
                    }
                }
                p.population = 0.0;
                p.young = 0.0;
                p.meat = 0.0;
                p.stomach = 0.0;
            }
            for (_, (id, p)) in fauna.query_mut::<(&FaunaId, &mut Pack)>() {
                let Some(&(_, me)) = joins.iter().find(|j| j.0 == id.0) else { continue };
                let (n, young, meat, stomach, condition) = gone[&me];
                p.condition = (p.condition * p.population + condition * n) / (p.population + n);
                p.population += n;
                p.young += young;
                p.meat += meat;
                p.stomach += stomach;
                if let Some(r) = response.as_deref_mut() {
                    r.numerical.entry((id.0, day / cairn_core::DAYS_PER_YEAR)).or_default().joined += f64::from(n);
                }
            }
        }
    }
    // La lutte (LOU (c5)) : deux meutes à moins de l'odorat l'une de l'autre,
    // sur leurs places du début du tick, qui ne l'étaient pas au tick
    // précédent, se rencontrent ; une fois sur dix environ, un loup de la
    // perdante meurt. Tirage propre à la paire et au tick : aucun flux
    // aléatoire n'est décalé.
    let mut strife_dead: Vec<(u64, f32)> = Vec::new();
    {
        let mut all: Vec<(u64, (f64, f64), f32)> = fauna
            .query::<(&FaunaId, &Pack, &Position)>()
            .iter()
            .filter(|(_, (_, p, _))| p.population > 0.0)
            .map(|(_, (id, p, pos))| (id.0, (pos.x, pos.y), p.population))
            .collect();
        all.sort_by_key(|a| a.0);
        // Les paires au contact ce tick ; une paire déjà au contact au tick
        // précédent (`contacts`) ne se rencontre pas de nouveau.
        let mut now: std::collections::BTreeSet<(u64, u64)> = std::collections::BTreeSet::new();
        // Par cases (J2-d2) : les mêmes paires, dans le même ordre, qu'en les
        // comparant toutes ; ce balayage faisait 12 N² distances par jour.
        for (i, j) in pairs_within(PACK_SMELL_TILES, all.iter().map(|a| a.1)) {
            let (a, b) = (&all[i], &all[j]);
            now.insert((a.0, b.0));
            if contacts.contains(&(a.0, b.0)) {
                continue;
            }
            hunt.strife_meetings += 1;
            let mut rng = Pcg32::new(tick_seed ^ 0x57_21FE, splitmix64(a.0) ^ b.0);
            if rng.next_f32() < STRIFE_DEATH {
                let odds = STRIFE_ODDS_PER_WOLF.powf_p(a.2 - b.2);
                let loser = if rng.next_f32() < odds / (1.0 + odds) { b.0 } else { a.0 };
                strife_dead.push((loser, 1.0));
                hunt.strife_deaths += 1;
            }
        }
        *contacts = now;
        for (_, (id, pack)) in fauna.query_mut::<(&FaunaId, &mut Pack)>() {
            for &(who, n) in &strife_dead {
                if who == id.0 {
                    let n = n.min(pack.population);
                    let adults = (pack.population - pack.young).max(0.0);
                    pack.young -= (n - adults).max(0.0);
                    pack.population -= n;
                }
            }
        }
    }
    // Le lieu `p` est-il marqué de frais par une autre meute que `me` (LOU
    // (c3)) ? Les marques telles qu'au début du tour : chaque meute juge sur
    // la même table, quel que soit l'ordre d'itération ; les marques du tour
    // s'écrivent après.
    let foreign = |me: u64, p: (f64, f64)| -> bool {
        marks.get(&range_zone(p)).is_some_and(|&(who, d)| who != me && day < d + mark_days)
    };
    let mut marked: Vec<((i64, i64), u64)> = Vec::new();
    // Les troupeaux par case et par entité (VOA-4) : une meute ne perçoit
    // rien au-delà de son odorat, et ne cherche sa proie tenue que par son
    // entité ; elle ne parcourt plus tous les troupeaux du monde. L'index par
    // cases ne se construit qu'à la première meute qui cherche une proie
    // (VOA-4b) ; les entités se rangent par leur place dans `hecs` (un
    // tableau, pas une table hachée), la génération vérifiée à la lecture.
    let near: std::cell::OnceCell<CellIndex> = std::cell::OnceCell::new();
    let mut slots: Vec<u32> = Vec::new();
    for (i, h) in herds.iter().enumerate() {
        let slot = h.entity.id() as usize;
        if slot >= slots.len() {
            slots.resize(slot + 1, u32::MAX);
        }
        slots[slot] = i as u32;
    }
    let by_entity = |e: hecs::Entity| -> Option<&HerdView> {
        let i = *slots.get(e.id() as usize)? as usize;
        herds.get(i).filter(|h| h.entity == e)
    };
    // Les troupeaux à bout de souffle, pour le partage des acquisitions.
    let winded: std::collections::BTreeSet<hecs::Entity> =
        fauna.query::<&Herd>().iter().filter(|(_, h)| h.flee_ticks > 0).map(|(e, _)| e).collect();
    // Observation (LOU (c)) : groupes et têtes par maille et par espèce. Rien
    // n'est lu par la meute. (La taille des groupes : `Sim::pas_meutes`.)
    let mut census: std::collections::BTreeMap<(i64, i64), [(f64, f64); 4]> = std::collections::BTreeMap::new();
    if response.is_some() {
        for h in herds {
            let c = &mut census.entry(range_zone(h.pos)).or_default()[(h.species as usize).min(3)];
            c.0 += f64::from(h.population);
            c.1 += 1.0;
        }
    }

    for (entity, (id, pack, pos)) in fauna.query_mut::<(&FaunaId, &mut Pack, &mut Position)>() {
        // — Les meutes restent en simulation FINE, toujours.
        //
        //   Une interaction fondée sur des rencontres ne survit pas au
        //   grossissement temporel : le cycle d'une chasse — attaquer, la proie
        //   détale, la rattraper, retuer — est plus court que la fenêtre
        //   grossière, et aucun facteur multiplicatif ne le reproduit. Mesuré
        //   sur cinq tentatives : à pas 4 les prédateurs finissaient +59 %,
        //   à pas 24 ils s'effondraient de −75 %, sans réglage intermédiaire
        //   qui tienne.
        //
        //   Et le jeu n'en vaut pas la chandelle : une scène compte ~10 meutes
        //   pour ~150 troupeaux. Les grossir ne rapporte presque rien et casse
        //   toute l'écologie.
        //
        //   D'où la règle : **grossir ce qui est nombreux et faiblement couplé
        //   (troupeaux, flore) ; garder fin ce qui est rare et fortement couplé
        //   (prédateurs).** Un prédateur est rare par nature — c'est le sommet
        //   de la pyramide.

        // Rien de tué tant qu'on n'a pas frappé ce tick. Sans cette remise à
        // zéro, une meute hors de portée conserve son dernier bilan et le
        // reconvertit en croissance à chaque tick : mesuré à 622 meutes et
        // 10 927 prédateurs en 90 jours, contre 13 et 109 attendus.
        pack.last_kills = 0.0;
        // Le solitaire qui vient de rejoindre un loup seul (le couple) sort.
        if pack.population <= 0.0 {
            doomed.push(entity);
            continue;
        }
        // Où le gibier l'a vue au tick d'avant (voie B, la fuite) : sa place du
        // début de ce tick-là.
        let prev = pack.seen_at.replace((pos.x, pos.y));

        // — Les dispersants en route (CADRAGE §46.2) : sur une terre que nulle
        //   autre meute n'a marquée de frais, ils s'installent ; jusque-là ils
        //   n'ont pas de territoire, et chassent où ils passent. —
        if pack.seeking && !foreign(id.0, (pos.x, pos.y)) {
            pack.seeking = false;
            pack.home = Some((pos.x, pos.y));
            if let Some(r) = response.as_deref_mut() {
                let y = r.numerical.entry((id.0, day / cairn_core::DAYS_PER_YEAR)).or_default();
                y.settled += f64::from(pack.population);
                if let Some(o) = pack.origin {
                    y.settled_km = cairn_core::geo::distance(o, pos.xy()) / km_to_tiles(1.0);
                }
            }
        }
        let seeking = pack.seeking;
        // — La faim passe la frontière (CADRAGE §49.3-4) : sous `hunger_border`,
        //   une meute fixée qui a faim (l'estomac vide et la carcasse finie,
        //   comme pour chasser) part en sortie, d'autant plus souvent qu'elle
        //   est maigre ; la sortie dure jusqu'à son repas ou jusqu'à son retour sur
        //   ses terres après être passée chez une voisine. En sortie, la terre
        //   marquée de frais par une voisine ne l'arrête plus : elle y erre et y
        //   chasse, sans y marquer (§49.5) ; la lutte se joue à la rencontre.
        //   Tirage propre à la meute et au tick : aucun flux aléatoire n'est
        //   décalé. —
        if !pack.seeking && pack.foray == 0 && hunger_border > 0.0 && pack.stomach <= 0.0 && pack.meat <= 0.0 {
            let odds = (1.0 - pack.condition / hunger_border).clamp(0.0, 1.0);
            if odds > 0.0 && Pcg32::new(tick_seed ^ 0xB0_4D_E2, id.0).next_f32() < odds {
                pack.foray = 1;
            }
        }
        let bold = pack.foray > 0;
        let barred = |me: u64, p: (f64, f64)| !seeking && !bold && foreign(me, p);

        // — La proie choisie d'abord : on la garde tant qu'elle vit et qu'elle
        //   reste à portée d'obstination. C'est ce qui permet d'épuiser un
        //   gibier plus rapide que soi. —
        // — Ne chasse que la meute qui a faim (CAP 3.3) : l'estomac vide et
        //   la carcasse finie. Un loup qui digère ne chasse pas. —
        let mut meat_kg = 0.0f32;
        // La rencontre est finie quand la proie qui a échappé est hors d'odorat.
        pack.tested = pack.tested.filter(|&t| {
            by_entity(t).is_some_and(|h| {
                cairn_core::geo::distance2(h.pos, pos.xy()) <= PACK_SMELL_TILES * PACK_SMELL_TILES
            })
        });
        if pack.stomach <= 0.0 && pack.meat <= 0.0 {
            let home = pack.home.unwrap_or((pos.x, pos.y));
            // — La voie B (CADRAGE §34.2, §42, §51) : dans une maille dont le
            //   gibier est un compte, la meute rencontre un groupe du compte
            //   au lieu de regarder des troupeaux. —
            let zone_here = range_zone((pos.x, pos.y));
            let in_count = counts.as_ref().is_some_and(|(f, _)| f.dormant(zone_here).is_some());
            let mut count_census: Option<[(f64, f64); 4]> = None;
            let mut count_hit: Option<(usize, Species)> = None;
            if in_count {
                let (field, flight) = counts.as_ref().map(|(f, fl)| (&**f, *fl)).expect("compte");
                let d = field.dormant(zone_here).expect("compte");
                let mut c = [(0.0, 0.0); 4];
                for (h, g) in d.herds.iter().zip(&d.groups) {
                    let k = (h.species as usize).min(3);
                    c[k].0 += f64::from(h.population) / zone_km2();
                    c[k].1 += f64::from(*g) / zone_km2();
                }
                count_census = Some(c);
                if !barred(id.0, (pos.x, pos.y)) {
                    let here = (pos.x, pos.y);
                    let sight_km = sight_tiles(world.worldgen().biome(pos.x.floor() as i64, pos.y.floor() as i64)) / km_to_tiles(1.0);
                    let wind = crate::weather::wind_toward(world.worldgen(), air.0, air.1, here).toward.is_some();
                    let moved = prev.map(|p| cairn_core::geo::distance(here, p) / km_to_tiles(1.0));
                    let mut w: Vec<(usize, Species, f64)> = Vec::new();
                    for (i, (h, g)) in d.herds.iter().zip(&d.groups).enumerate() {
                        if h.population < HERD_MIN || h.species.herbivore_index().is_none() {
                            continue;
                        }
                        let rho = (h.species.flee_radius() / km_to_tiles(1.0)).min(sight_km);
                        let fled = match (flight, moved) {
                            (true, Some(dist)) => count_fled_km2(sight_km, wind, rho, dist),
                            _ => 0.0,
                        };
                        let area = (count_seen_km2(sight_km, wind) - fled).max(0.0);
                        w.push((i, h.species, f64::from(*g) / zone_km2() * area));
                    }
                    let lambda: f64 = w.iter().map(|x| x.2).sum();
                    let mut rng = Pcg32::new(tick_seed ^ 0xC0_47_E5, id.0);
                    if lambda > 0.0 && rng.next_f64() < 1.0 - (-lambda).exp_p() {
                        let mut u = rng.next_f64() * lambda;
                        for &(i, sp, x) in &w {
                            count_hit = Some((i, sp));
                            if u < x {
                                break;
                            }
                            u -= x;
                        }
                    }
                }
            }
            let held = if in_count { None } else { pack.quarry.and_then(|q| {
                by_entity(q).filter(|h| !barred(id.0, h.pos)).and_then(|h| {
                    let d2 = cairn_core::geo::distance2(h.pos, pos.xy());
                    (d2 <= PACK_GIVE_UP_TILES * PACK_GIVE_UP_TILES).then_some((d2, h))
                })
            }) };

            // Sinon seulement, le gibier le plus proche : départage par distance
            // puis ordre de la liste (construite dans l'ordre d'itération) →
            // déterministe.
            let nearest = if in_count { None } else { held.or_else(|| {
                // On ne prend pour proie que ce qu'on sent ou voit (1b) : le
                // vent porte l'odeur, le couvert borne la vue (VEN-2).
                let here = (pos.x, pos.y);
                let wind = crate::weather::wind_toward(world.worldgen(), air.0, air.1, here).toward;
                let sight = sight_tiles(world.worldgen().biome(pos.x.floor() as i64, pos.y.floor() as i64));
                // Seuls les troupeaux des cases voisines peuvent être perçus
                // (`perceives` ne voit rien au-delà de l'odorat). À distance
                // égale, le premier de la liste, comme en la parcourant.
                let mut best: Option<(f64, usize)> = None;
                let near = near.get_or_init(|| CellIndex::new(PACK_SMELL_TILES, herds.iter().map(|h| h.pos)));
                for i in near.around(here) {
                    let h = &herds[i];
                    if barred(id.0, h.pos) || pack.tested == Some(h.entity) {
                        continue;
                    }
                    let d2 = cairn_core::geo::distance2(h.pos, pos.xy());
                    if perceives(here, h.pos, PACK_SMELL_TILES, sight, wind)
                        && best.is_none_or(|(bd, bi)| d2 < bd || (d2 == bd && i < bi))
                    {
                        best = Some((d2, i));
                    }
                }
                best.map(|(d2, i)| (d2, &herds[i]))
            }) };
            hunt.hungry += 1;
            match (held.is_some(), nearest) {
                _ if count_hit.is_some() => hunt.acquired_fresh += 1,
                (true, _) => hunt.held += 1,
                (false, None) => hunt.roaming += 1,
                (false, Some((_, h))) if winded.contains(&h.entity) => hunt.acquired_winded += 1,
                (false, Some(_)) => hunt.acquired_fresh += 1,
            }
            if let Some(r) = response.as_deref_mut() {
                let here = (pos.x, pos.y);
                let cover = sight_tiles(world.worldgen().biome(pos.x.floor() as i64, pos.y.floor() as i64)).is_finite();
                let view = match (cover, crate::weather::wind_toward(world.worldgen(), air.0, air.1, here).toward) {
                    (false, _) => RESPONSE_OPEN,
                    (true, Some(_)) => RESPONSE_COVER_WIND,
                    (true, None) => RESPONSE_COVER_CALM,
                };
                // Dans un compte, ses têtes et ses groupes, déjà par km².
                let km2 = if count_census.is_some() { 1.0 } else { zone_km2() };
                let zone = count_census.unwrap_or_else(|| census.get(&range_zone(here)).copied().unwrap_or_default());
                let groups: f64 = zone.iter().map(|c| c.1).sum::<f64>() / km2;
                let row = r.functional.entry((view, density_class(groups))).or_insert([0.0; RESP_LEN]);
                row[RESP_HUNGRY] += 1.0;
                match (held.is_some(), nearest.is_some() || count_hit.is_some()) {
                    (true, _) => row[RESP_HELD] += 1.0,
                    (false, true) => row[RESP_FOUND] += 1.0,
                    _ => {}
                }
                for (k, c) in zone.iter().enumerate() {
                    row[RESP_GROUPS + k] += c.1 / km2;
                    row[RESP_HEADS + k] += c.0 / km2;
                }
                if held.is_none() && !in_count {
                    let wind = crate::weather::wind_toward(world.worldgen(), air.0, air.1, here).toward;
                    let sight = sight_tiles(world.worldgen().biome(pos.x.floor() as i64, pos.y.floor() as i64));
                    let near = near.get_or_init(|| CellIndex::new(PACK_SMELL_TILES, herds.iter().map(|h| h.pos)));
                    let (mut in_disc, mut seen) = (0.0, 0.0);
                    for i in near.around(here) {
                        let h = &herds[i];
                        let d2 = cairn_core::geo::distance2(h.pos, pos.xy());
                        if d2 <= PACK_SMELL_TILES * PACK_SMELL_TILES {
                            in_disc += 1.0;
                        }
                        if perceives(here, h.pos, PACK_SMELL_TILES, sight, wind) {
                            seen += 1.0;
                        }
                    }
                    row[RESP_IN_DISC] += in_disc;
                    row[RESP_PERCEIVED] += seen;
                    row[RESP_ANY_IN_DISC] += f64::from(u8::from(in_disc > 0.0));
                    row[RESP_ANY_PERCEIVED] += f64::from(u8::from(seen > 0.0));
                }
            }
            pack.quarry = nearest.map(|(_, h)| h.entity);
            if nearest.is_none() && count_hit.is_none() {
                // — Rien en vue : la meute erre dans son domaine (1b), au pas
                //   de voyage, un cap qui dérive au hasard ; trop loin de son
                //   centre, elle y revient. C'est cette errance, et non une
                //   vue sur tout le pays, qui fait ses rencontres : elles
                //   deviennent rares quand le gibier l'est. —
                let mut rng = Pcg32::new(tick_seed, id.0 ^ 0x5EED_0F_A11);
                // Elle reste dans son territoire (LOU (c2), (c3)) : un pas qui
                // la mènerait sur une terre marquée de frais par une autre
                // meute, où elle ne chasse pas, la fait tourner vers son
                // centre, comme au-delà de 8 km. Les 8 km ne bornent qu'une
                // meute seule.
                // Des dispersants n'ont pas de centre : leur cap dérive.
                let (hx, hy) = cairn_core::geo::delta(pos.xy(), home);
                let toward_home = hy.atan2_p(hx) as f32;
                pack.heading = if !seeking && hx.hypot_p(hy) > PREDATOR_TERRITORY_TILES {
                    toward_home
                } else {
                    pack.heading + (rng.next_f32() - 0.5) * std::f32::consts::FRAC_PI_3
                };
                let ahead = cairn_core::geo::offset(
                    pos.xy(),
                    (f64::from(pack.heading.cos_p()) * PACK_ROAM_STEP_TILES, f64::from(pack.heading.sin_p()) * PACK_ROAM_STEP_TILES),
                );
                if barred(id.0, ahead) {
                    pack.heading = toward_home;
                }
                let dir = (f64::from(pack.heading.cos_p()), f64::from(pack.heading.sin_p()));
                pursue(world.worldgen(), pos, dir, PACK_ROAM_STEP_TILES);
            }
            if let Some((i, species)) = count_hit {
                // L'attaque, comme sur un troupeau (une attaque, une bête) ;
                // la prise sort du compte, jeunes et naissances au prorata.
                pack.quarry = None;
                pack.tested = None;
                let mut rng = Pcg32::new(tick_seed, id.0);
                hunt.attacks += 1;
                let prey = (species as usize).min(3);
                hunt.attacks_by[prey] += 1;
                let resp_key = response.as_ref().map(|_| {
                    let here = (pos.x, pos.y);
                    let cover = sight_tiles(world.worldgen().biome(pos.x.floor() as i64, pos.y.floor() as i64)).is_finite();
                    let view = match (cover, crate::weather::wind_toward(world.worldgen(), air.0, air.1, here).toward) {
                        (false, _) => RESPONSE_OPEN,
                        (true, Some(_)) => RESPONSE_COVER_WIND,
                        (true, None) => RESPONSE_COVER_CALM,
                    };
                    (view, density_class(count_census.unwrap_or_default().iter().map(|c| c.1).sum::<f64>()))
                });
                if let (Some(r), Some(key)) = (response.as_deref_mut(), resp_key) {
                    r.functional.entry(key).or_insert([0.0; RESP_LEN])[RESP_ATTACKS + prey] += 1.0;
                }
                if rng.next_f32() < attack_success(pack.population, species) {
                    hunt.kills += 1;
                    hunt.kills_by[prey] += 1;
                    if let (Some(r), Some(key)) = (response.as_deref_mut(), resp_key) {
                        r.functional.entry(key).or_insert([0.0; RESP_LEN])[RESP_KILLS + prey] += 1.0;
                    }
                    let (field, _) = counts.as_mut().expect("compte");
                    let taken = field.take_head(zone_here, i);
                    pack.last_kills = taken;
                    meat_kg += taken * species.edible_kcal() / 1_200.0;
                }
            }
            if let Some((d2, herd)) = nearest {
                let dist = d2.sqrt();
                if dist <= PACK_HUNT_RADIUS_TILES {
                    // — Combien de temps le contact dure-t-il vraiment ?
                    //
                    //   Multiplier les prises par `steps` supposerait la meute
                    //   collée à sa proie toute la fenêtre. C'est faux : dès la
                    //   première attaque le troupeau détale de 2 km, hors du rayon
                    //   de chasse (500 m). Une rencontre ne vaut donc qu'**un
                    //   tick** — sauf si le troupeau est à bout de souffle, et
                    //   c'est là, et seulement là, qu'il se fait prendre
                    //   plusieurs fois de suite.
                    //
                    //   Mesuré sans cette borne : les meutes en LOD tuaient 30 à
                    //   38 % de plus par prédateur qu'en simulation fine.
                    // Une attaque : elle réussit ou elle échoue, et une
                    // réussite tue une bête entière (CAP 3.3).
                    // Une rencontre, une attaque : le taux de succès est un
                    // taux par rencontre, la poursuite comprise (Mech 1966 :
                    // 77 orignaux testés, 6 tués). Le tirer à chaque heure de
                    // contact comptait une rencontre des dizaines de fois.
                    pack.quarry = None;
                    pack.tested = Some(herd.entity);
                    let mut rng = Pcg32::new(tick_seed, id.0);
                    hunt.attacks += 1;
                    let prey = (herd.species as usize).min(3);
                    hunt.attacks_by[prey] += 1;
                    // La classe de la maille de la meute, comme au relevé du tick affamé.
                    let resp_key = response.as_ref().map(|_| {
                        let here = (pos.x, pos.y);
                        let cover = sight_tiles(world.worldgen().biome(pos.x.floor() as i64, pos.y.floor() as i64)).is_finite();
                        let view = match (cover, crate::weather::wind_toward(world.worldgen(), air.0, air.1, here).toward) {
                            (false, _) => RESPONSE_OPEN,
                            (true, Some(_)) => RESPONSE_COVER_WIND,
                            (true, None) => RESPONSE_COVER_CALM,
                        };
                        let zone = census.get(&range_zone(here)).copied().unwrap_or_default();
                        (view, density_class(zone.iter().map(|c| c.1).sum::<f64>() / zone_km2()))
                    });
                    if let (Some(r), Some(key)) = (response.as_deref_mut(), resp_key) {
                        r.functional.entry(key).or_insert([0.0; RESP_LEN])[RESP_ATTACKS + prey] += 1.0;
                    }
                    if rng.next_f32() < attack_success(pack.population, herd.species) {
                        hunt.kills += 1;
                        hunt.kills_by[prey] += 1;
                        if let (Some(r), Some(key)) = (response.as_deref_mut(), resp_key) {
                            r.functional.entry(key).or_insert([0.0; RESP_LEN])[RESP_KILLS + prey] += 1.0;
                        }
                        let taken = herd.population.min(1.0);
                        pack.last_kills = taken;
                        meat_kg += taken * herd.species.edible_kcal() / 1_200.0;
                        kills.push(Kill { herd: herd.entity, head: taken });
                    }
                } else {
                    // Poursuite : la meute suit les troupeaux, donc elle suit
                    // aussi leurs migrations — sans qu'on l'ait écrit.
                    let (dx, dy) = cairn_core::geo::delta(pos.xy(), herd.pos);
                    let dir = (dx / dist, dy / dist);
                    pursue(world.worldgen(), pos, dir, PACK_STEP_TILES.min(dist));
                }
            }
        }

        // Des dispersants rassasiés, la carcasse finie, poursuivent leur route
        // au pas de voyage, le cap dérivant comme dans l'errance.
        if seeking && pack.meat <= 0.0 && pack.stomach > 0.0 {
            let mut rng = Pcg32::new(tick_seed, id.0 ^ 0x5EED_0F_A11);
            pack.heading += (rng.next_f32() - 0.5) * std::f32::consts::FRAC_PI_3;
            let dir = (f64::from(pack.heading.cos_p()), f64::from(pack.heading.sin_p()));
            pursue(world.worldgen(), pos, dir, PACK_ROAM_STEP_TILES);
        }

        // Elle marque la maille où elle se trouve (LOU (c3)) ; des dispersants
        // en route ne marquent pas, ni une meute en sortie chez une voisine
        // (§49.5). La sortie finit au repas, ou au retour sur ses terres.
        let abroad = foreign(id.0, (pos.x, pos.y));
        if !seeking && !(bold && abroad) {
            marked.push((range_zone((pos.x, pos.y)), id.0));
        }
        if !seeking && meat_kg > 0.0 {
            hunt.meals += 1;
            hunt.meals_abroad += u64::from(bold && abroad);
        }
        if pack.foray > 0 {
            pack.foray = if meat_kg > 0.0 || (pack.foray == 2 && !abroad) { 0 } else if abroad { 2 } else { 1 };
        }

        // La rencontre, telle qu'elle a eu lieu : densité locale de proies
        // appariée aux prises du tick. Placé **après** le calcul des prises et
        // **avant** la démographie, seul instant où les deux sont vrais
        // ensemble. Sans la feature, cette ligne n'existe pas.
        stats.encounter(pos, herds, pack.population, pack.last_kills);

        // La saison de sa maille : le reverdissement ne se lit qu'au premier
        // tick du jour.
        let spring = match range.spring(world.worldgen(), climate, range_zone((pos.x, pos.y)), day) {
            Spring::GreenUp if !first_tick => Spring::None,
            s => s,
        };
        let strife_here: f32 = strife_dead.iter().filter(|d| d.0 == id.0).map(|d| d.1).sum();
        // L'effectif du début du tick, avant la lutte (observation).
        let before = pack.population + strife_here;
        // Les morts entières (CADRAGE §48.1) : un flux propre à la meute et au
        // tick, qui ne décale aucun autre tirage.
        let mut draw = Pcg32::new(tick_seed ^ 0xDEAD_70_11, id.0);
        let flows = pack_tick_obs(pack, meat_kg, spring, adult_death, Some(&mut draw));
        let dispersers = flows.dispersers;
        if let Some(r) = response.as_deref_mut() {
            let y = r.numerical.entry((id.0, day / cairn_core::DAYS_PER_YEAR)).or_default();
            if y.wolf_days == 0.0 {
                y.species = pack.species as u8;
                y.first = before;
            }
            y.wolf_days += f64::from(before) * f64::from(DT_DAYS);
            y.kills += f64::from(pack.last_kills);
            y.meat_kg += f64::from(meat_kg);
            y.born += f64::from(flows.born);
            y.died_background += f64::from(flows.died_background);
            y.died_starved += f64::from(flows.died_starved);
            y.dispersers += f64::from(flows.dispersers);
            y.died_strife += f64::from(strife_here);
            if pack.seeking {
                y.seeking_days += f64::from(before) * f64::from(DT_DAYS);
                y.road_background += f64::from(flows.died_background);
                y.road_starved += f64::from(flows.died_starved);
                y.road_strife += f64::from(strife_here);
                if pack.population < PACK_MIN {
                    y.road_lost += f64::from(pack.population);
                }
            }
            y.last = pack.population;
        }
        if pack.population < PACK_MIN {
            doomed.push(entity);
        }
        if dispersers >= PACK_MIN {
            // — La dispersion (CAP 3.3), qui remplace la fission à 8 : les
            //   jeunes partent fonder une meute à 16-40 km (le réel va à
            //   80-160 km ; le monde simulé autour des humains est plus petit).
            //   Là où le territoire est plein, ils n'auront pas de proies.
            //   Ils partent d'ici et voyagent jusqu'à une terre libre
            //   (CADRAGE §46.2) ; le cap de départ est dérivé de la position,
            //   sans RNG : en tirer un décalerait les flux aléatoires en aval. —
            let heading = (pos.x * 0.7 + pos.y * 1.3).rem_euclid(std::f64::consts::TAU) as f32;
            let groups = solitaires(pack.species, dispersers);
            for (k, population) in groups.into_iter().enumerate() {
                fissions.push(PackFission {
                    pos: (pos.x, pos.y),
                    population,
                    species: pack.species,
                    condition: pack.condition,
                    heading: heading + k as f32 * GOLDEN_ANGLE,
                    natal: id.0,
                });
            }
        }
    }
    for (zone, who) in marked {
        marks.insert(zone, (who, day));
    }
    (kills, doomed, fissions)
}

/// Qui part seul (CADRAGE §47.1, §49.1) : le loup. Le lion part en groupe,
/// comme une coalition de jeunes mâles, et fonde sans rencontre.
fn leaves_alone(species: Species) -> bool {
    species == Species::Wolf
}

/// Les dispersants d'une meute, tels qu'ils partent (CADRAGE §47.1) : seuls,
/// autant que de loups entiers, l'effectif continu partagé entre eux ; en
/// un groupe pour l'espèce qui ne part pas seule.
pub fn solitaires(species: Species, dispersers: f32) -> Vec<f32> {
    if !leaves_alone(species) {
        return vec![dispersers];
    }
    let n = dispersers.floor().max(1.0);
    vec![dispersers / n; n as usize]
}

/// L'angle d'or (radians) : les caps de solitaires partis ensemble s'écartent
/// sans tirage.
const GOLDEN_ANGLE: f32 = 2.399_963;

/// Une meute fille, à faire naître par l'appelant — `fauna` ne connaît pas
/// `Sim::spawn_pack`, comme le reste du module.
pub struct PackFission {
    pub pos: (f64, f64),
    pub population: f32,
    pub species: Species,
    /// Les réserves des dispersants, celles de leur meute.
    pub condition: f32,
    /// Le cap de leur départ (radians).
    pub heading: f32,
    /// L'identifiant de la meute qu'ils quittent.
    pub natal: u64,
}

/// Applique les prises (prédation + chasse humaine) aux troupeaux. L'ordre du
/// vecteur est déterministe, et un troupeau ramené sous le seuil sera retiré
/// au tick suivant par [`update_herds`].
pub fn apply_kills(fauna: &mut hecs::World, kills: &[Kill]) {
    for kill in kills {
        if let Ok(mut herd) = fauna.get::<&mut Herd>(kill.herd) {
            // Jeunes et naissances à venir à proportion des têtes (CAP 3.2).
            let left = (herd.population - kill.head).max(0.0);
            let share = if herd.population > 0.0 { left / herd.population } else { 0.0 };
            herd.scale_classes(share);
            herd.population = left;
        }
    }
}

/// Le bilan des têtes de gibier (CHA-5, observation seule) : chaque flux qui
/// fait entrer ou sortir des têtes de la faune simulée, cumulé depuis la
/// dernière lecture. Le recensement de la veille, plus ces flux, doit donner
/// celui du jour : deux compteurs indépendants qui doivent concorder.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FaunaFlows {
    /// Naissances moins morts de fond et de faim (`herd_life_tick`).
    pub growth: f64,
    /// Têtes retirées par les prises : demandées par les meutes, par les
    /// humains, et réellement ôtées (une prise ne retire pas plus qu'il n'y a).
    pub predation: f64,
    pub hunted: f64,
    pub taken: f64,
    /// Restes des troupeaux tombés sous `HERD_MIN`.
    pub dissolved: f64,
    /// Têtes des troupeaux abandonnés par les humains (avant le champ).
    pub abandoned: f64,
    /// Têtes endormies dans le champ (mailles qui s'endorment, égarés
    /// déposés) et têtes réveillées (CHA-5).
    pub slept: f64,
    pub woke: f64,
    /// Têtes arrivées par l'immigration, et prédateurs arrivés de même.
    pub immigrated: f64,
    pub predators_immigrated: f64,
    /// Loups des meutes filles posées hors de la boîte d'un banc, qui
    /// émigrent au lieu de naître sur son bord (LOU (c2b)).
    pub predators_emigrated: f64,
    /// Tirages d'immigration de meute qui passent la chance du jour, et leurs
    /// refus : site hors des terres (au-delà du bord de l'île), sol
    /// infranchissable dans les terres (lac, rivière), meute déjà trop proche
    /// (pré-mortem de la run au bord, AGR, point 7 ; observation seule).
    pub pack_draws: f64,
    pub pack_refused_sea: f64,
    pub pack_refused_ground: f64,
    pub pack_refused_pack: f64,
    /// Ce que font les meutes affamées (CAP 3.3, piste n° 1).
    pub hunt: HuntFlows,
    /// Ce que la démographie des troupeaux vivants a fait (CHA-5 B1).
    pub life: LifeFlows,
}

/// Les heures de faim des meutes, en meute-ticks (CAP 3.3, observation
/// seule) : errer sans rien sentir, suivre une proie déjà prise, en
/// **acquérir** une nouvelle — fraîche ou essoufflée (`flee_ticks > 0`) —, et
/// ce que donnent les attaques. Le partage frais/essoufflé dit si une meute
/// peut surprendre un troupeau, ou seulement ramasser ceux qu'une fuite a
/// laissés à bout de souffle.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HuntFlows {
    pub hungry: u64,
    pub roaming: u64,
    pub held: u64,
    pub acquired_fresh: u64,
    pub acquired_winded: u64,
    pub attacks: u64,
    pub kills: u64,
    /// Les mêmes attaques et prises, par espèce de la proie (indice
    /// `Species as usize` : cerf, aurochs, gazelle, renne ; LOU, pré-mortem
    /// point 2 : la meute prend le plus proche, sans regarder l'espèce).
    pub attacks_by: [u64; 4],
    pub kills_by: [u64; 4],
    /// Rencontres entre meutes et loups tués par la lutte (LOU (c5)).
    pub strife_meetings: u64,
    pub strife_deaths: u64,
    /// Ticks où une meute fixée a tué, et parmi eux ceux où elle était en
    /// sortie chez une voisine (CADRAGE §49.3, observation).
    pub meals: u64,
    pub meals_abroad: u64,
}

/// Un troupeau retiré parce que les humains l'ont laissé au-delà de
/// `FAUNA_ABANDON_TILES` (CHA-5, observation seule) : son âge, son origine
/// (0 placé, 1 immigré, 2 fission), et qui le tenait encore (distances en
/// tuiles à l'humain le plus proche, membre d'un clan ou non, et au foyer
/// de clan le plus proche).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Abandon {
    pub tick: u64,
    pub born: u64,
    pub origin: u8,
    pub population: f32,
    pub nearest_human: f64,
    pub nearest_in_clan: bool,
    pub nearest_home: f64,
}

// — Le bord de la faune —
//
// L'immigration de gibier (un troupeau de 25 têtes apparu près d'un humain,
// une chance de 0,15 par jour) a été retirée par CHA-5 : c'était une garde de
// performance, plancher par jour et non par surface. Le champ par maille
// (`crate::field`) la remplace : un pays se repeuple par les bêtes des pays
// voisins, qui gardent leur histoire hors de vue.

/// **Bord de la faune** (chantier de dérive, D′). Le gibier est simulé autour
/// des humains — l'immigration le fait naître à 1-4 km d'eux — et ce bord
/// l'y **retient** : au-delà de cette distance de tout humain, un troupeau
/// sauvage ne peut plus faire un pas qui l'éloigne davantage.
///
/// C'est un bord à **flux nul**, la condition qu'on pose en physique pour une
/// région plongée dans un milieu homogène : elle revient à supposer qu'au-delà
/// vit la même population à la même densité, qui renvoie autant de bêtes
/// qu'elle en reçoit. Le bord **absorbant** essayé avant (D, annulé) vidait ce
/// qu'il enclôt : les troupeaux fuient les humains, la fuite les poussait au
/// bord, le bord les retirait (~5 par jour contre une immigration tous les six
/// ou sept jours) — gibier éteint sur 3 seeds sur 4.
///
/// Sans aucun bord, une densité bornée (étape 4) n'empêchait pas le gibier de
/// s'étendre : jusqu'à 430 mailles de 2 km en 540 jours, débit 2,5 à 5 tps.
///
/// **Une règle de périmètre, pas un grossissement temporel** (ce dernier est
/// écarté pour la faune : six biais mesurés). 8 km : deux fois le rayon
/// maximal d'immigration, quatre fois la portée de vue d'un chasseur.
pub const FAUNA_PERIMETER_TILES: f64 = km_to_tiles(8.0);

/// Au-delà de cette distance de tout humain, un troupeau sauvage est
/// **abandonné** : les humains sont partis, le bord avec eux, et le troupeau
/// quitte la simulation. Deux fois le bord, pour que seul un déplacement des
/// humains puisse y laisser un troupeau — le bord interdit d'y aller seul.
pub const FAUNA_ABANDON_TILES: f64 = 2.0 * FAUNA_PERIMETER_TILES;

/// Carré de la distance de `pos` au plus proche humain (∞ sans humain).
pub fn nearest_human_d2(pos: (f64, f64), humans: &[(f64, f64)]) -> f64 {
    humans
        .iter()
        .map(|h| cairn_core::geo::distance2(pos, *h))
        .fold(f64::INFINITY, f64::min)
}

/// Le pas de `from` à `to` franchit-il le bord vers l'extérieur ? Refusé s'il
/// mène au-delà de `FAUNA_PERIMETER_TILES` **et** éloigne des humains ; un pas
/// qui rentre, ou qui reste dedans, passe toujours.
pub fn crosses_perimeter(from: (f64, f64), to: (f64, f64), humans: &[(f64, f64)], perimeter: f64) -> bool {
    let d2_to = nearest_human_d2(to, humans);
    d2_to > perimeter * perimeter && d2_to > nearest_human_d2(from, humans)
}

// — Immigration de prédateurs —
//
// Le pendant, longtemps manquant, de l'immigration de gibier — sans lui, un
// simple boom-bust de Lotka-Volterra qui éteint les meutes (normal, et
// récurrent) était **définitif** : rien ne faisait revenir un prédateur
// depuis zéro, alors que le gibier, lui, réapparaissait. Mesuré sur un run
// long en tempéré (voir la Chronique) : prédateurs éteints au 6ᵉ mois, puis
// gibier explosant de 495 à 66 800 têtes faute de tout frein. La symétrie
// règle ça : les prédateurs suivent leur proie, donc ils réapparaissent
// **près d'un troupeau** (leur garde-manger) plutôt que près d'un humain —
// et loin des meutes déjà là, exactement comme le gibier apparaît loin des
// troupeaux déjà là (auto-limitation : une zone déjà tenue par des meutes
// n'a jamais de site valide, pas besoin d'écrire « seulement si rare »).

/// Chance qu'un site de meute candidat soit tenté par jour. Plus basse que
/// pour le gibier (0,15) : les prédateurs sont rares par nature, et on ne
/// veut pas qu'ils sur-répriment la proie ; assez haute tout de même pour
/// qu'une extinction se répare en quelques semaines, avant que le gibier
/// n'ait le temps d'exploser.
const PREDATOR_IMMIGRATION_CHANCE_PER_DAY: f32 = 0.06;
/// Le site est tiré autour d'un troupeau (la proie) pris au hasard, entre ces
/// deux rayons : près de son garde-manger, mais pas dessus.
const PREDATOR_IMMIGRATION_MIN_RADIUS_TILES: f64 = km_to_tiles(0.5);
const PREDATOR_IMMIGRATION_MAX_RADIUS_TILES: f64 = km_to_tiles(2.0);
/// Aucune meute ne doit déjà se trouver à moins de cette distance du site —
/// c'est ce qui rend le mécanisme auto-limitant (même rôle que la distance
/// aux troupeaux pour le gibier).
const PREDATOR_IMMIGRATION_MIN_PACK_DISTANCE_TILES: f64 = km_to_tiles(3.0);

/// Le site `candidate` convient-il à une meute ? Fonction pure : praticable,
/// et loin de toute meute existante. Pas de test de biomasse — un prédateur
/// ne broute pas ; la présence de proie est garantie par l'ancrage sur un
/// troupeau dans [`daily_predator_immigration`].
pub(crate) fn is_valid_pack_site(candidate: (f64, f64), tile: &crate::Tile, packs: &[(f64, f64)]) -> bool {
    if !tile.is_walkable() {
        return false;
    }
    !packs.iter().any(|&(px, py)| {
        let d2 = (px - candidate.0).powi_p(2) + (py - candidate.1).powi_p(2);
        d2 < PREDATOR_IMMIGRATION_MIN_PACK_DISTANCE_TILES * PREDATOR_IMMIGRATION_MIN_PACK_DISTANCE_TILES
    })
}

/// Passe quotidienne : tire un site près d'un troupeau au hasard, le valide,
/// et renvoie sa position si une meute doit y apparaître (au crate appelant
/// de la faire naître). Renvoie `None` s'il n'y a aucun gibier — sans proie,
/// pas de prédateur, ce qui évite au passage de peupler un monde vide.
pub fn daily_predator_immigration(
    herds: &[(f64, f64)],
    packs: &[(f64, f64)],
    world: &mut World,
    seed: WorldSeed,
    time: SimTime,
) -> Option<(f64, f64)> {
    let candidate = daily_predator_draw(herds, seed, time)?;
    let tile = world.tile(candidate.0.floor() as i64, candidate.1.floor() as i64);
    is_valid_pack_site(candidate, &tile, packs).then_some(candidate)
}

/// Le site candidat du jour, avant validation (s'il passe la chance du
/// jour) : la moitié tirée de [`daily_predator_immigration`].
pub fn daily_predator_draw(herds: &[(f64, f64)], seed: WorldSeed, time: SimTime) -> Option<(f64, f64)> {
    let mut rng = Pcg32::new(seed.derive(salt::PREDATOR_IMMIGRATION) ^ splitmix64(time.tick), 0);
    if herds.is_empty() || rng.next_f32() >= PREDATOR_IMMIGRATION_CHANCE_PER_DAY {
        return None;
    }
    let anchor = herds[(rng.next_u32() as usize) % herds.len()];
    let angle = rng.next_f64() * std::f64::consts::TAU;
    let r = PREDATOR_IMMIGRATION_MIN_RADIUS_TILES
        + rng.next_f64() * (PREDATOR_IMMIGRATION_MAX_RADIUS_TILES - PREDATOR_IMMIGRATION_MIN_RADIUS_TILES);
    Some(cairn_core::geo::offset(anchor, (angle.cos_p() * r, angle.sin_p() * r)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Sim;

    /// CADRAGE §47.1 : les dispersants partent seuls, autant que de loups
    /// entiers, l'effectif continu partagé entre eux. Avant : un seul groupe.
    #[test]
    fn la_dispersion_part_en_solitaires() {
        let s = solitaires(Species::Wolf, 3.4);
        assert_eq!(s.len(), 3, "3,4 dispersants partent en {} groupe(s)", s.len());
        assert!(s.iter().all(|&n| (n - 3.4 / 3.0).abs() < 1e-6));
        assert_eq!(solitaires(Species::Wolf, 1.2), vec![1.2]);
    }

    /// CADRAGE §49.1 : les lions partent en groupe, comme une coalition.
    /// Avant : en solitaires, comme les loups.
    #[test]
    fn les_lions_partent_en_groupe() {
        assert_eq!(solitaires(Species::CaveLion, 3.4), vec![3.4]);
    }

    /// La distance entre segments d'avant DET-3 (avec `hypot`), gardée comme référence.
    fn segment_distance(p1: (f64, f64), p2: (f64, f64), q1: (f64, f64), q2: (f64, f64)) -> f64 {
        let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
        let (d1, d2, d3, d4) = (cross(q1, q2, p1), cross(q1, q2, p2), cross(p1, p2, q1), cross(p1, p2, q2));
        if ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0)) {
            return 0.0;
        }
        let point_seg = |p: (f64, f64), a: (f64, f64), b: (f64, f64)| {
            let (abx, aby) = (b.0 - a.0, b.1 - a.1);
            let len2 = abx * abx + aby * aby;
            let t = if len2 > 0.0 { (((p.0 - a.0) * abx + (p.1 - a.1) * aby) / len2).clamp(0.0, 1.0) } else { 0.0 };
            (p.0 - a.0 - t * abx).hypot_p(p.1 - a.1 - t * aby)
        };
        point_seg(p1, q1, q2).min(point_seg(p2, q1, q2)).min(point_seg(q1, p1, p2)).min(point_seg(q2, p1, p2))
    }

    /// DET-3 : comparer les carrés rend la même réponse que comparer les distances, sur des
    /// segments tirés au hasard et des portées qui tombent près de la distance.
    #[test]
    fn pistage_les_carres_repondent_comme_les_distances() {
        let mut rng = cairn_core::Pcg32::new(7, 3);
        let mut u = || rng.next_f64() * 200.0 - 100.0;
        let mut bascules = 0;
        for _ in 0..200_000 {
            let (p1, p2, q1, q2) = ((u(), u()), (u(), u()), (u(), u()), (u(), u()));
            let d = segment_distance(p1, p2, q1, q2);
            let d2 = segment_distance2(p1, p2, q1, q2);
            assert!((d2.sqrt() - d).abs() <= 1e-9 * d.max(1.0), "{d} contre √{d2}");
            for reach in [TRAIL_READ_TILES, d * 0.999_999_9, d * 1.000_000_1] {
                if (d <= reach) != (d2 <= reach * reach) {
                    bascules += 1;
                }
            }
        }
        // Une portée à un dix-millionième de la distance ne bascule jamais ; seule une portée égale à
        // la distance à l'arrondi près le peut (une chance sur ≈ 10¹⁶ dans le monde).
        assert_eq!(bascules, 0, "{bascules} bascules sur 600 000 comparaisons");
        // Les distances exactes sur des demi-tuiles (contre-lecture de DET-3) : la portée de
        // 7,5 tuiles est atteinte au bit près par (7,5 ; 0) et (4,5 ; 6) ; les deux tests concordent.
        let exacts = [
            ((-10.0, 0.0), (10.0, 0.0), (-5.0, 7.5), (5.0, 7.5)),
            ((0.0, 0.0), (0.0, -10.0), (4.5, 6.0), (4.5, 16.0)),
            ((0.0, 0.0), (0.0, -10.0), (-4.5, -16.0), (-4.5, -26.0)),
        ];
        assert_eq!(TRAIL_READ_TILES, 7.5);
        for (p1, p2, q1, q2) in exacts {
            let (d, d2) = (segment_distance(p1, p2, q1, q2), segment_distance2(p1, p2, q1, q2));
            assert_eq!((d, d2), (7.5, 56.25));
            assert_eq!(d <= TRAIL_READ_TILES, d2 <= TRAIL_READ_TILES * TRAIL_READ_TILES);
        }
    }

    /// CHA-2 : une marche qui coupe la piste fraîche d'un troupeau la remarque
    /// et apprend où elle mène ; une marche parallèle à 100 m, non ; une piste
    /// de plus de deux jours s'est effacée.
    #[test]
    fn on_remarque_la_piste_qu_on_croise() {
        let mut trails: HerdTrails = Vec::new();
        let trail: std::collections::VecDeque<_> = (0..10u64).map(|h| (((h * 40) as f64, 0.0), 100 + h)).collect();
        trails.push((1, trail));
        let found = crossed_trail(&trails, (200.0, -500.0), (200.0, 500.0), TRAIL_READ_TILES);
        assert_eq!(found, Some(((360.0, 0.0), 109)), "la piste mène à son point le plus récent");
        assert_eq!(crossed_trail(&trails, (0.0, 50.0), (400.0, 50.0), TRAIL_READ_TILES), None);
        let mut fauna = hecs::World::new();
        lay_trails(&fauna, &mut trails, 109 + TRAIL_HOURS);
        assert!(trails.is_empty(), "un troupeau disparu n'a plus de piste");
        fauna.spawn((FaunaId(2), Position { x: 0.0, y: 0.0 }, Herd::new(30.0, Species::Deer)));
        for h in 0..(TRAIL_HOURS + 5) {
            lay_trails(&fauna, &mut trails, h);
        }
        assert_eq!(trails[0].0, 2);
        assert_eq!(trails[0].1.len() as u64, TRAIL_HOURS, "les traces de plus de deux jours s'effacent");
    }

    /// Une maille de taïga à saisons près du point de référence (seed 42).
    fn taiga_zone(sim: &Sim) -> (i64, i64) {
                let origin = crate::scenario::reference_seed_point();
        let z0 = range_zone((origin.0 as f64, origin.1 as f64));
        let mut zone = None;
        'search: for r in 0..300i64 {
            for dx in -r..=r {
                for dy in [-r, r] {
                    let z = (z0.0 + dx, z0.1 + dy);
                    let c = ((z.0 as f64 + 0.5) * RANGE_ZONE_TILES, (z.1 as f64 + 0.5) * RANGE_ZONE_TILES);
                    if sim.world.worldgen().biome(c.0 as i64, c.1 as i64) == Biome::Taiga
                        && sim.climate.season(c.0 as i64, c.1 as i64, SimTime { tick: 0 }).is_some()
                    {
                        zone = Some(z);
                        break 'search;
                    }
                }
            }
        }
        zone.expect("aucune maille de taïga à saisons")
    }

    /// CAP 3.1b : en pays à hiver (taïga : la forêt tempérée proche du point
    /// de référence pousse toute l'année), la maille ne produit que les jours de
    /// croissance ; l'hiver, les bêtes vivent sur ce qui reste sur pied, qui se
    /// perd. À une demande égale à la production annuelle, la ration doit donc
    /// manquer à la fin de l'hiver (moins de la moitié trouvée) et être entière
    /// l'été.
    #[test]
    fn l_hiver_affame_un_pays_charge_a_sa_production_annuelle() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        let zone = taiga_zone(&sim);
        let (wg, climate, range) = (sim.world.worldgen(), &sim.climate, &mut sim.rangeland);
        // Production annuelle (kg/j sur 365 j) ramenée à l'année du jeu (`DAYS_PER_YEAR` j).
        // Des cerfs seuls (HAB (b)) : la taïga leur donne surtout du brout.
        let demand = range.production(wg, zone) * 365.0 / DAYS_PER_YEAR as f32;
        let (mut min_f, mut max_f) = (f32::MAX, 0.0f32);
        for tick in 0..2 * DAYS_PER_YEAR * 24u64 {
            let f = range.graze(wg, climate, zone, SimTime { tick }, &[demand, 0.0, 0.0, 0.0])[0];
            if tick >= DAYS_PER_YEAR * 24 {
                min_f = min_f.min(f);
                max_f = max_f.max(f);
            }
        }
        assert!(
            min_f < 0.5 && max_f >= 1.0,
            "à charge annuelle 1, la part de ration trouvée va de {min_f:.2} à {max_f:.2} sur l'année : \
             aucun hiver ne pèse"
        );
    }

    /// CAP 3.1b, contre-lecture (point 8) : une maille vierge porte, à sa
    /// première visite, le fourrage d'une année de pousse sans broutage, même
    /// visitée avant le jour 360. Avant : rejoué depuis le jour 0 seulement, la
    /// maille visitée au jour 135 n'avait que 135 jours. Depuis ANO, deux
    /// années ne se ressemblent plus (le jour 495 n'est plus le jour 135) :
    /// on compare à la pousse des `DAYS_PER_YEAR` jours qui précèdent, rejouée à la main,
    /// jours d'avant l'origine compris.
    /// HER : le fourrage sur pied se perd vite les jours chauds (après le pic,
    /// τ ≈ 180 j) et lentement au froid (τ ≈ 600 j). Sur une maille de taïga,
    /// ce qui reste de l'automne à la reprise de la pousse doit suivre la
    /// persistance de l'hiver, pas une moyenne de l'année : avant HER (300 j
    /// tous les jours), il en restait e^(−n/300) ; après, e^(−n/600).
    #[test]
    fn le_fourrage_tient_l_hiver_et_se_perd_vite_l_ete() {
        let sim = Sim::new(WorldSeed(42), 64);
        let zone = taiga_zone(&sim);
        let climate = &sim.climate;
        let mut land = Rangeland::default();
        let p = land.pasture(sim.world.worldgen(), climate, zone);
        let t = |d: i64| climate.day_temperature(p.mean_temp, p.x, p.y, d);
        // Le premier jour froid après l'été, puis le premier jour chaud après lui.
        let first_cold = (180..540i64).find(|&d| t(d) <= GROWTH_THRESHOLD_C && t(d - 1) > GROWTH_THRESHOLD_C).expect("un automne");
        let green_up = (first_cold..first_cold + DAYS_PER_YEAR as i64).find(|&d| t(d) > GROWTH_THRESHOLD_C).expect("un printemps");
        let n = (green_up - first_cold) as f32;
        assert!(n > 60.0, "la taïga a un hiver ({n} jours)");
        // L'hiver : pas de pousse, la perte seule.
        let k0 = 1.0e6f32;
        let mut kg = [k0; 2];
        for d in first_cold..green_up {
            kg = grow_one_day(climate, &p, kg, d);
        }
        assert_eq!(kg[GRASS], kg[BROWSE], "herbe et brout suivent la même loi");
        let reste = kg[GRASS] / k0;
        let attendu = (-n / 600.0).exp_p();
        assert!(
            (reste / attendu - 1.0).abs() < 1e-3,
            "après {n} jours froids, il reste {reste:.4} du fourrage d'automne ; attendu e^(−n/600) = {attendu:.4} \
             (e^(−n/300) = {:.4})",
            (-n / 300.0).exp_p()
        );
        // Un jour chaud : la perte de 180 j (la pousse s'ajoute, elle ne dépend pas du stock).
        let warm = green_up + 30;
        assert!(t(warm) > GROWTH_THRESHOLD_C);
        let perte = (grow_one_day(climate, &p, [k0; 2], warm)[GRASS] - grow_one_day(climate, &p, [0.0; 2], warm)[GRASS]) / k0;
        assert!((perte / (-1.0f32 / 180.0).exp_p() - 1.0).abs() < 1e-4, "un jour chaud garde {perte:.5}");
    }

    #[test]
    fn une_maille_vierge_porte_une_annee_de_fourrage_quel_que_soit_le_jour() {
        let sim = Sim::new(WorldSeed(42), 64);
        let zone = taiga_zone(&sim);
        let (wg, climate) = (sim.world.worldgen(), &sim.climate);
        for day in [135u64, 495] {
            let mut land = Rangeland::default();
            let a: f32 = land.peek_stock(wg, climate, zone, SimTime { tick: day * 24 }).iter().sum();
            let p = land.pasture(wg, climate, zone);
            let mut b = [0.0f32; 2];
            for d in day as i64 - 359..=day as i64 {
                b = grow_one_day(climate, &p, b, d);
            }
            let b: f32 = b.iter().sum();
            // Depuis le jour 0 seulement : ce que l'ancien rejeu donnait.
            let mut tronque = [0.0f32; 2];
            for d in 0..=day as i64 {
                tronque = grow_one_day(climate, &p, tronque, d);
            }
            let tronque: f32 = tronque.iter().sum();
            assert!(
                (a / b - 1.0).abs() < 0.01,
                "maille vierge au jour {day} : {a:.0} kg ; un an de pousse : {b:.0} kg (depuis le jour 0 : {tronque:.0})"
            );
            if day == 135 {
                assert!(tronque < 0.95 * b, "le test ne distingue pas le rejeu tronqué");
            }
        }
    }

    /// CAP 3.1b : dix fois trop de bouches pour une maille vident son
    /// fourrage sur pied, puis ne trouvent que ce qui pousse au jour le jour —
    /// au plus un cinquième de leur ration en moyenne, du 40e au 60e jour.
    /// Remplace, au niveau de la maille, le critère de l'étape 4 que
    /// `un_pays_surpeuple…` jugeait dans la simulation entière.
    #[test]
    fn dix_fois_trop_de_bouches_vident_la_maille() {
        let mut sim = Sim::new(WorldSeed(42), 64);
        let zone = taiga_zone(&sim);
        let (wg, climate, range) = (sim.world.worldgen(), &sim.climate, &mut sim.rangeland);
        let demand = 10.0 * range.production(wg, zone) * 365.0 / DAYS_PER_YEAR as f32;
        let (mut sum, mut n) = (0.0f32, 0u32);
        for tick in 0..60 * 24u64 {
            let f = range.graze(wg, climate, zone, SimTime { tick }, &[demand, 0.0, 0.0, 0.0])[0];
            if tick >= 40 * 24 {
                sum += f;
                n += 1;
            }
        }
        let moyenne = sum / n as f32;
        assert!(
            moyenne <= 0.2,
            "dix fois trop de bouches trouvent encore {:.0} % de leur ration du 40e au 60e jour",
            100.0 * moyenne
        );
    }

    /// Fait vivre `herd` `days` jours à nourriture `food`, la pousse reprenant
    /// au jour `green_up` s'il y en a un (au premier tick de ce jour) ; le
    /// solstice d'été tombe au jour 0 (`photo_day` = jour modulo `DAYS_PER_YEAR`).
    fn live(herd: &mut Herd, days: u64, food: f32, green_up: Option<u64>, mut each_day: impl FnMut(u64, &Herd)) {
        live_in(herd, days, food, |day, h| if green_up == Some(day) && h == 0 { Spring::GreenUp } else { Spring::None }, &mut each_day);
    }

    /// Comme `live`, avec le signal de pousse donné jour par jour et heure par heure.
    fn live_in(herd: &mut Herd, days: u64, food: f32, spring: impl Fn(u64, u64) -> Spring, mut each_day: impl FnMut(u64, &Herd)) {
        for day in 0..days {
            for h in 0..24 {
                herd_life_tick(herd, food, spring(day, h), (day % DAYS_PER_YEAR) as u32);
            }
            each_day(day, herd);
        }
    }

    /// CAP 3.2 : un troupeau de cerfs repu, sans prédateur, croît au plus de
    /// 40 % par an (r max du cerf ~0,3 /an ; λ calculé 1,37) — et il croît.
    /// Avant 3.2 : ×36 par an.
    #[test]
    fn un_troupeau_de_cerfs_repu_croit_d_au_plus_40_pour_cent_par_an() {
        let mut herd = Herd::new(100.0, Species::Deer);
        // Un cycle entier : d'un rut (jour 100) au suivant (jour 460).
        let mut au_rut = 0.0;
        live(&mut herd, 460, 1.0, None, |day, h| if day == 99 { au_rut = h.population });
        let l = herd.population / au_rut;
        assert!((1.15..=1.40).contains(&l), "cerfs repus : ×{l:.3} d'un rut au suivant (attendu 1,15-1,40)");
    }

    /// CAP 3.2 : chez une espèce sans rut calé par le jour (la gazelle), les
    /// naissances tombent dans les 30 jours qui suivent le reverdissement ;
    /// hors de cette fenêtre, l'effectif ne monte jamais.
    #[test]
    fn les_naissances_suivent_le_reverdissement() {
        let mut herd = Herd::new(100.0, Species::Gazelle);
        let mut veille = herd.population;
        let mut hors_fenetre = 0;
        live(&mut herd, DAYS_PER_YEAR, 1.0, Some(100), |day, h| {
            if !(100..130).contains(&day) && h.population > veille {
                hors_fenetre += 1;
            }
            veille = h.population;
        });
        assert_eq!(hors_fenetre, 0, "{hors_fenetre} jours de croissance hors de la saison des naissances");
    }

    /// CAP 3.2, contre-lecture : un troupeau qui passe dans une maille qui
    /// reverdit plus tard ne met pas bas deux fois dans l'année. Reverdi au
    /// jour 0 puis encore au jour 20 (le renne qui suit le front vert), il
    /// doit finir l'année comme s'il n'avait reverdi qu'une fois (±1 %).
    #[test]
    fn un_second_reverdissement_dans_l_annee_ne_fait_pas_une_seconde_portee() {
        let mut une = Herd::new(100.0, Species::Gazelle);
        let mut deux = Herd::new(100.0, Species::Gazelle);
        for day in 0..360u64 {
            for h in 0..24 {
                herd_life_tick(&mut une, 1.0, if day == 0 && h == 0 { Spring::GreenUp } else { Spring::None }, 0);
                let s = if (day == 0 || day == 20) && h == 0 { Spring::GreenUp } else { Spring::None };
                herd_life_tick(&mut deux, 1.0, s, 0);
            }
        }
        assert!(
            (deux.population / une.population - 1.0).abs() <= 0.01,
            "un reverdissement : {:.1} têtes au bout d'un an ; deux à 20 jours d'écart : {:.1}",
            une.population,
            deux.population
        );
    }

    /// HAB : deux groupes qui fusionnent gardent le temps hors habitat et sur
    /// maille rase **de leurs têtes** (moyenne à proportion des têtes), sans quoi
    /// le compteur d'un troupeau qui absorbe sans cesse des groupes ne montre
    /// que sa propre histoire (mesuré : 0,2 % hors habitat chez des cerfs dont
    /// 70 % sont en prairie, `HAB.md`, étape 2).
    #[test]
    fn la_fusion_garde_le_temps_hors_habitat_des_deux_groupes() {
        let mut a = Herd::new(10.0, Species::Deer);
        let mut b = Herd::new(30.0, Species::Deer);
        b.obs_off_habitat = 1.0;
        b.obs_bare = 0.5;
        a.absorb(&b);
        assert!((a.obs_off_habitat - 0.75).abs() < 1e-6, "hors habitat après fusion : {}", a.obs_off_habitat);
        assert!((a.obs_bare - 0.375).abs() < 1e-6, "maille rase après fusion : {}", a.obs_bare);
    }

    /// HAB (b), la grandeur du partage dans un tick : devant le seul brout, le
    /// cerf (son fourrage) a toute sa ration, l'aurochs `PANSE_RATION ×
    /// OFF_DIET_VALUE` de la sienne, en mangeant toute sa panse ; quand le brout
    /// ne suffit qu'au cerf, il passe d'abord ; l'herbe abondante, chacun sa
    /// ration de son fourrage et rien de l'autre.
    #[test]
    fn le_partage_donne_a_chacun_selon_son_regime() {
        let (d, a) = (Species::Deer.herbivore_index().unwrap(), Species::Aurochs.herbivore_index().unwrap());
        let mut want = [0.0f32; 4];
        want[d] = 1.0;
        want[a] = 1.0;
        let mut stock = [0.0, 1.0e6];
        let (sat, kg) = share_forage(&mut stock, &want);
        assert!((sat[d] - 1.0).abs() < 1e-6 && (kg[d][BROWSE] - 1.0).abs() < 1e-6, "cerf : {sat:?} {kg:?}");
        assert!((sat[a] - PANSE_RATION * OFF_DIET_VALUE).abs() < 1e-5, "aurochs : satiété {}", sat[a]);
        assert!((kg[a][BROWSE] - PANSE_RATION).abs() < 1e-5, "aurochs : {} kg de brout", kg[a][BROWSE]);
        let mut stock = [0.0, 1.0];
        let (sat, _) = share_forage(&mut stock, &want);
        assert!((sat[d] - 1.0).abs() < 1e-6 && sat[a] == 0.0 && stock[BROWSE] == 0.0, "brout rare : {sat:?}");
        let mut stock = [1.0e6, 1.0e6];
        let (sat, kg) = share_forage(&mut stock, &want);
        assert_eq!(sat, [1.0; 4]);
        assert!(kg[d][GRASS] == 0.0 && kg[a][BROWSE] == 0.0 && (kg[a][GRASS] - 1.0).abs() < 1e-6, "{kg:?}");
    }

    /// HAB (a) : au bord de son habitat, un troupeau sauvage pâture vers une
    /// sonde où il trouve toute sa ration (facteur d'habitat 1), quel que soit
    /// le tirage ; loin de tout bord, le tirage choisit comme avant.
    #[test]
    fn au_bord_de_son_habitat_le_troupeau_pature_chez_lui() {
        let mut world = World::new(WorldSeed(42), 256);
        let f = |world: &mut World, p: (i64, i64)| Species::Deer.habitat_factor(world.ground(p.0, p.1).biome);
        // Un point de bord pour le cerf : parmi ses neuf sondes, de la forêt et autre chose (tout au moins médiocre).
        // Cherché par le test lui-même (HUM-1, 2026-12-13, après la contre-lecture : le bord codé en dur avait été
        // déplacé deux fois à la main, par HUM-0a puis par le bilan d'eau des terres, qui a mis la forêt tempérée
        // jusqu'à plus de 120 km autour de l'ancien point) : le long de y = 1 062 000, de 2 en 2 km depuis
        // x = 913 407 et de part et d'autre, la première paire de points dont l'un est l'habitat du cerf (1) et l'autre
        // un milieu médiocre (≥ 0,6) ; puis une bissection à la tuile entre les deux, et le point de bord à moins de
        // 20 tuiles.
        let est_un_bord = |world: &mut World, p: (i64, i64)| {
            let probes: Vec<f32> = PASTURE_PROBES.iter().map(|&(dx, dy)| f(world, (p.0 + dx, p.1 + dy))).collect();
            let home = probes.iter().filter(|&&w| w >= 1.0).count();
            home > 0 && home < 9 && probes.iter().all(|&w| w >= 0.6)
        };
        let (x0, y0, pas) = (913_407i64, 1_062_000i64, 1_000i64);
        let mut here = None;
        'ligne: for k in 0..1_000i64 {
            for sens in [1i64, -1] {
                let (mut a, mut b) = ((x0 + sens * k * pas, y0), (x0 + sens * (k + 1) * pas, y0));
                let (fa, fb) = (f(&mut world, a), f(&mut world, b));
                if (fa >= 1.0) == (fb >= 1.0) || fa.min(fb) < 0.6 {
                    continue;
                }
                while (b.0 - a.0).abs() > 1 {
                    let m = ((a.0 + b.0) / 2, y0);
                    if (f(&mut world, m) >= 1.0) == (fa >= 1.0) { a = m } else { b = m }
                }
                if let Some(p) = (-20..=20).map(|d| (a.0 + d, y0)).find(|&p| est_un_bord(&mut world, p)) {
                    here = Some(p);
                    break 'ligne;
                }
            }
        }
        let here = here.expect("aucun bord forêt / milieu ouvert à moins de 2 000 km");
        for draw in 0..9u32 {
            let t = wild_pasture(&mut world, here, Species::Deer, draw);
            assert!(f(&mut world, t) >= 1.0, "tirage {draw} : sonde {t:?} hors habitat, au bord {here:?}");
        }
        // Loin de tout bord (toutes les sondes au même facteur), le tirage
        // choisit la sonde comme avant (le même indice).
        let mut inside = None;
        'scan2: for y in (here.1 - 20_000..here.1 + 20_000).step_by(1_000) {
            for x in (here.0 - 20_000..here.0 + 20_000).step_by(1_000) {
                let v0 = f(&mut world, (x, y));
                if PASTURE_PROBES.iter().all(|&(dx, dy)| f(&mut world, (x + dx, y + dy)) == v0) {
                    inside = Some((x, y));
                    break 'scan2;
                }
            }
        }
        let p = inside.expect("un point loin de tout bord");
        for draw in 0..18u32 {
            let (dx, dy) = PASTURE_PROBES[draw as usize % 9];
            assert_eq!(wild_pasture(&mut world, p, Species::Deer, draw), (p.0 + dx, p.1 + dy));
        }
    }

    /// CAP 3.2 : à 35 % de réserves, les jeunes meurent de faim, pas les
    /// adultes (seuils 0,5 et 0,2) : sur 30 jours, la part de jeunes perdue
    /// dépasse au moins trois fois celle des adultes, et 5 %.
    #[test]
    fn a_35_pour_cent_de_reserves_les_jeunes_meurent_de_faim_pas_les_adultes() {
        let mut herd = Herd::new(100.0, Species::Deer);
        herd.young = 30.0;
        herd.condition = 0.35;
        let upkeep = HERD_REFILL_DAYS / (HERD_RESERVE_DAYS + HERD_REFILL_DAYS);
        let (young0, adults0) = (herd.young, herd.population - herd.young);
        live(&mut herd, 30, upkeep, None, |_, _| {});
        let young_loss = 1.0 - herd.young / young0;
        let adult_loss = 1.0 - (herd.population - herd.young) / adults0;
        assert!(
            young_loss > 0.05 && young_loss >= 3.0 * adult_loss,
            "à 35 % de réserves, jeunes −{:.1} %, adultes −{:.1} % en 30 jours",
            100.0 * young_loss,
            100.0 * adult_loss
        );
    }

    /// HIV-1a : bilan en énergie. À toute part d'entretien `m` de la
    /// fourchette sourcée (0,24-0,71, Webster 2000), des réserves pleines se
    /// vident en `HERD_RESERVE_DAYS` (85 j) sans rien manger, et des réserves
    /// vides se remplissent en `85 · m / (1 − m)` jours à ration entière
    /// (27 j à 0,24, 120 j à 0,59, 208 j à 0,71), à un jour près.
    #[test]
    fn le_bilan_en_energie_recharge_en_85_m_sur_1_moins_m_jours() {
        let ticks_to = |start: f32, food: f32, m: f32, done: fn(f32) -> bool| {
            let mut c = start;
            let mut t = 0u32;
            while !done(c) && t < 10_000 * cairn_core::TICKS_PER_DAY as u32 {
                c = herd_condition_step(c, food, m);
                t += 1;
            }
            t as f32 / cairn_core::TICKS_PER_DAY as f32
        };
        for m in [0.24f32, 0.47, 0.59, 0.71] {
            let vide = ticks_to(1.0, 0.0, m, |c| c <= 0.0);
            let plein = ticks_to(0.0, 1.0, m, |c| c >= 1.0);
            let attendu = HERD_RESERVE_DAYS * m / (1.0 - m);
            assert!((vide - HERD_RESERVE_DAYS).abs() <= 1.0, "m = {m} : vidées en {vide:.1} j (attendu 85)");
            assert!((plein - attendu).abs() <= 1.0, "m = {m} : remplies en {plein:.1} j (attendu {attendu:.1})");
        }
    }

    /// HIV-1b : un cerf nourri à volonté (toute sa ration trouvée) perd des
    /// réserves l'hiver au coin `a` = 0,50, `m` = 0,71 — l'appétit passe sous
    /// l'entretien 161 jours par an, le creux du cycle stable vaut 0,64
    /// (calcul de `out/hiv/hiv1b_pred.py`) — et n'en perd pas au coin
    /// `a` = 0,14, `m` = 0,24 (l'appétit ne descend qu'à 0,86).
    #[test]
    fn un_cerf_a_volonte_maigrit_l_hiver_seulement_si_l_appetit_passe_sous_l_entretien() {
        let creux = |a: f32, m: f32| {
            let mut c = 1.0f32;
            let mut min = 1.0f32;
            for year in 0..6 {
                for t in 0..cairn_core::DAYS_PER_YEAR as u32 * cairn_core::TICKS_PER_DAY as u32 {
                    let pd = t / cairn_core::TICKS_PER_DAY as u32;
                    c = herd_condition_step(c, eaten(1.0, a, pd), m);
                    if year == 5 {
                        min = min.min(c);
                    }
                }
            }
            min
        };
        let maigre = creux(0.50, 0.71);
        assert!((0.60..=0.68).contains(&maigre), "a 0,50, m 0,71 : creux d'hiver {maigre:.3} (calcul : 0,64)");
        let gras = creux(0.14, 0.24);
        assert!(gras >= 0.999, "a 0,14, m 0,24 : creux d'hiver {gras:.3} (calcul : aucune perte)");
    }

    /// CAP 3.1a, défaut trouvé par le stock saisonnier : les réserves doivent
    /// suivre ce que le troupeau mange **dans la journée**, pas la façon dont
    /// ses repas s'y répartissent. Deux troupeaux trouvent en moyenne 58 % de
    /// leur ration, l'un à chaque heure, l'autre à satiété 14 heures puis rien
    /// pendant 10 : en 30 jours, leurs réserves ne doivent pas différer de plus
    /// de 0,01.
    #[test]
    fn les_reserves_suivent_la_ration_du_jour_pas_sa_repartition() {
        let (mut reguliere, mut alternee) = (0.8f32, 0.8f32);
        for _ in 0..30 {
            for h in 0..24 {
                reguliere = herd_condition_step(reguliere, 14.0 / 24.0, HERD_UPKEEP);
                alternee = herd_condition_step(alternee, if h < 14 { 1.0 } else { 0.0 }, HERD_UPKEEP);
            }
        }
        assert!(
            (reguliere - alternee).abs() <= 0.01,
            "même ration du jour, réserves {reguliere:.3} (régulière) contre {alternee:.3} (alternée)"
        );
    }

    /// CAP 3.1a : la faim tue quand les réserves sont épuisées. Cent jours
    /// sans nourriture vident les réserves d'un renne (85 j en moyenne,
    /// Svalbard) : la mortalité du jour doit alors dépasser de loin la
    /// mortalité de fond — au moins trois fois.
    #[test]
    fn la_faim_tue_une_fois_les_reserves_epuisees() {
        let mut herd = Herd::new(100.0, Species::Deer);
        let mut veille = herd.population;
        live(&mut herd, 100, 0.0, None, |day, h| {
            if day < 99 {
                veille = h.population;
            }
        });
        let taux = (veille - herd.population) / veille;
        let fond = Species::Deer.vital().adult_death / 360.0;
        assert!(
            taux >= 3.0 * fond,
            "au 100e jour de famine, {:.3} % des bêtes meurent par jour (fond : {:.3} %) : la faim ne tue pas",
            100.0 * taux,
            100.0 * fond
        );
    }

    /// CAP 3.2, CHA-5 B1b : les conceptions suivent les réserves au rut
    /// (fécondité liée au poids d'automne, Rùm, Reimers) : à moitié de
    /// réserves, moitié de conceptions.
    #[test]
    fn les_conceptions_suivent_les_reserves_au_rut_chaque_reserve_la_sienne() {
        // REP-2 : 25 mères à 0,4, 75 autres adultes à 0,8 : une mère conçoit
        // moitié moins qu'une autre.
        let mut h = Herd::new(100.0, Species::Deer);
        h.mothers = 25.0;
        h.nursing_condition = 0.4;
        h.condition = 0.8;
        let rut = Species::Deer.breeding().unwrap().rut_delay_days;
        let flows = herd_life_tick(&mut h, DEER_UPKEEP, Spring::None, rut);
        let ratio = (h.pregnant_nursing / 25.0) / (h.pregnant / 75.0);
        assert!((ratio - 0.5).abs() < 0.02, "conceptions par mère ÷ par autre adulte : {ratio:.3} (attendu 0,5)");
        assert!((flows.rut_mothers - 25.0).abs() < 1e-3 && (flows.rut_others - 75.0).abs() < 1e-3);
    }

    /// REP-2 : 100 cerfs dont 25 mères et leurs 25 faons, réserves à 0,8,
    /// nourris à l'entretien, 116 jours depuis la saison des naissances. Le
    /// lait du bout bas (0,50 au pic jusqu'au jour 35, puis 0,17 au sevrage)
    /// coûte 44,6 jours d'entretien, sur 85 de réserve : les mères perdent
    /// ~0,52 (un peu moins : des faons meurent), les autres rien.
    fn reserves_apres_lactation(young: f32) -> (f32, f32) {
        let mut h = Herd::new(100.0, Species::Deer);
        h.mothers = 25.0;
        h.young = young;
        h.condition = 0.8;
        h.nursing_condition = 0.8;
        h.since_birth_season = 0;
        for _ in 0..116 * cairn_core::TICKS_PER_DAY {
            herd_life_tick(&mut h, DEER_UPKEEP, Spring::None, 10);
            assert!(h.mothers <= h.population - h.young - h.subadults + 1e-3, "plus de mères que d'adultes");
        }
        (h.nursing_condition, h.condition)
    }

    /// REP-3 : un troupeau de 100 têtes dont 25 faons. À la naissance, les
    /// faons ne demandent rien à la maille ; au sevrage (116 j), chacun
    /// demande 1,2 × ((7,7 + 0,31 × 116) / 120)^0,75 ≈ 0,56 ration ; avant
    /// toute saison (horloge saturée), la masse du sevrage.
    #[test]
    fn le_faon_broute_selon_sa_taille() {
        let mut h = Herd::new(100.0, Species::Deer);
        h.young = 25.0;
        h.since_birth_season = 0;
        assert!((h.forage_heads() - 75.0).abs() < 1e-3, "à la naissance : {:.2} têtes (attendu 75)", h.forage_heads());
        h.since_birth_season = 116 * cairn_core::TICKS_PER_DAY as u32;
        let sevre = (h.forage_heads() - 75.0) / 25.0;
        assert!((sevre - 0.56).abs() < 0.01, "ration d'un faon sevré : {sevre:.3} (attendu 0,56)");
        h.since_birth_season = u32::MAX;
        let sature = (h.forage_heads() - 75.0) / 25.0;
        assert!((sature - sevre).abs() < 1e-4, "horloge saturée : {sature:.3}");
        // REP-3a : 25 mères suitées demandent en plus k × lait × m chacune.
        h.mothers = 25.0;
        h.since_birth_season = 0;
        let surplus = DEER_LACTATION.intake_cover * DEER_LACTATION.peak * DEER_UPKEEP;
        assert!(surplus > 0.1);
        assert!((h.forage_heads() - (75.0 + 25.0 * surplus)).abs() < 1e-3, "mères suitées : {:.2} têtes", h.forage_heads());
        let renne = Herd { young: 25.0, since_birth_season: 0, ..Herd::new(100.0, Species::Reindeer) };
        assert_eq!(renne.forage_heads(), 100.0);
    }

    #[test]
    fn la_lactation_vide_les_reserves_des_meres_seules() {
        let (cm, c) = reserves_apres_lactation(25.0);
        // REP-3a : nourrie à l'entretien (f = m), la mère couvre k · m de son
        // lait en mangeant plus ; il reste (1 − k · m) à prendre sur ses réserves.
        let reste = 1.0 - DEER_LACTATION.intake_cover * DEER_UPKEEP;
        let attendu = 0.8 - reste * (DEER_LACTATION.peak * 35.0 / 85.0
            + (DEER_LACTATION.peak + DEER_LACTATION.end) / 2.0 * (DEER_LACTATION.weaning_days - 35.0) / 85.0);
        assert!((cm - attendu).abs() < 0.02, "réserve des mères après le sevrage : {cm:.3} (attendu {attendu:.3})");
        assert!((c - 0.8).abs() < 0.01, "réserve des autres : {c:.3} (attendu 0,8)");
    }

    /// REP-3a, valeurs écrites en dur : à k = 0,65 et f = m = 0,59, la mère
    /// ne prend sur ses réserves que 1 − 0,65 × 0,59 = 0,62 de son lait :
    /// 0,525 × 0,62 ≈ 0,32 de réserves perdues en 116 jours (0,525 sans
    /// ingestion) ; et 25 mères au pic demandent 25 × 0,65 × 0,50 × 0,59 ≈
    /// 4,8 rations de plus.
    #[test]
    fn la_mere_qui_allaite_mange_plus() {
        let (cm, _) = reserves_apres_lactation(25.0);
        assert!((cm - 0.48).abs() < 0.02, "réserve des mères au sevrage : {cm:.3} (attendu 0,48)");
        let mut h = Herd::new(100.0, Species::Deer);
        h.young = 25.0;
        h.mothers = 25.0;
        h.since_birth_season = 0;
        assert!((h.forage_heads() - 79.8).abs() < 0.05, "demande de 75 têtes et 25 mères au pic : {:.2}", h.forage_heads());
    }

    #[test]
    fn une_mere_sans_faon_ne_paie_pas_de_lait() {
        let (cm, _) = reserves_apres_lactation(0.0);
        assert!((cm - 0.8).abs() < 0.01, "réserve d'une mère sans faon : {cm:.3} (attendu 0,8)");
    }

    /// REP-2 : à la mise bas, les mères sont celles qui ont conçu, avec la
    /// réserve de leurs réserves d'origine ; la réserve totale est conservée.
    #[test]
    fn a_la_mise_bas_les_meres_emportent_leur_reserve() {
        let b = Species::Deer.breeding().unwrap();
        let birth = (b.rut_delay_days + b.gestation_days) % DAYS_PER_YEAR as u32;
        let mut h = Herd::new(100.0, Species::Deer);
        h.subadults = 20.0;
        h.mothers = 30.0;
        h.nursing_condition = 0.4;
        h.condition = 0.9;
        h.pregnant_nursing = 6.0;
        h.pregnant = 24.0;
        let avant = h.mean_condition() * h.population;
        herd_life_tick(&mut h, DEER_UPKEEP, Spring::None, birth);
        let apres = h.mean_condition() * h.population;
        assert!((h.mothers - 30.0).abs() < 0.01, "mères après la mise bas : {:.2} (attendu 30)", h.mothers);
        let cm = (6.0 * 0.4 + 24.0 * 0.9) / 30.0;
        assert!((h.nursing_condition - cm).abs() < 0.005, "réserve des mères : {:.3} (attendu {cm:.3})", h.nursing_condition);
        assert!((apres - avant).abs() / avant < 0.002, "réserve totale : {avant:.2} → {apres:.2}");
    }

    #[test]
    fn les_conceptions_suivent_les_reserves_au_rut() {
        let mut gras = Herd::new(100.0, Species::Deer);
        let mut maigre = Herd::new(100.0, Species::Deer);
        maigre.condition = 0.5;
        let rut = Species::Deer.breeding().unwrap().rut_delay_days;
        herd_life_tick(&mut gras, HERD_UPKEEP, Spring::None, rut);
        herd_life_tick(&mut maigre, HERD_UPKEEP, Spring::None, rut);
        let ratio = maigre.pregnant / gras.pregnant;
        assert!((ratio - 0.5).abs() < 0.02, "naissances à moitié de réserves : {ratio:.3} de celles d'un troupeau gras");
    }

    /// Croissance annuelle d'un troupeau de cerfs tenu à réserves `condition`
    /// constantes (nourriture `food`), après 20 ans : le taux asymptotique.
    fn lambda_asymptotique(condition: f32, food: f32) -> f32 {
        let mut herd = Herd::new(100.0, Species::Deer);
        herd.condition = condition;
        let mut veille = herd.population;
        for _ in 0..19 {
            veille = herd.population;
            live(&mut herd, DAYS_PER_YEAR, food, Some(0), |_, _| {});
        }
        herd.population / veille
    }

    /// CHA-5 B1 : un faon ne met pas bas avant 2 ans ; repu, il mûrit dès
    /// que possible. λ attendu 1,278 (avant B1 : 1,375, les faons de l'an
    /// passé mettaient bas à 1 an).
    #[test]
    fn repus_les_cerfs_croissent_au_rythme_d_une_premiere_mise_bas_a_deux_ans() {
        let l = lambda_asymptotique(1.0, 1.0);
        assert!((1.25..=1.30).contains(&l), "λ de cerfs repus : {l:.3} (attendu 1,25-1,30)");
    }

    /// CHA-5 B1 : à moitié de réserves, un subadulte sur deux mûrit chaque
    /// année (première mise bas à 3 ans en moyenne, Rùm). λ attendu 1,124
    /// (avant B1 : 1,173).
    #[test]
    fn a_moitie_de_reserves_la_maturite_recule() {
        // Les réserves sont tenues à 0,5 à chaque tick : nourrir à
        // l'entretien ne les tient plus depuis l'appétit d'hiver (HIV-1b).
        // Les deux réserves (REP-2), mères suitées comprises.
        let mut herd = Herd::new(100.0, Species::Deer);
        let mut veille = herd.population;
        for _ in 0..19 {
            veille = herd.population;
            for day in 0..360u64 {
                for _ in 0..24 {
                    herd.condition = 0.5;
                    herd.nursing_condition = 0.5;
                    herd_life_tick(&mut herd, DEER_UPKEEP, Spring::None, day as u32);
                }
            }
        }
        let l = herd.population / veille;
        assert!((1.10..=1.15).contains(&l), "λ de cerfs à moitié de réserves : {l:.3} (attendu 1,10-1,15)");
    }

    /// CHA-5 B1, contre-lecture point 1 : au rut, la part des subadultes qui
    /// mûrissent **est** la réserve `c` — ce que les tests de λ ne
    /// distinguaient pas d'un âge fixe de première mise bas.
    #[test]
    fn au_rut_la_part_des_subadultes_qui_murissent_est_la_reserve() {
        let rut = Species::Deer.breeding().unwrap().rut_delay_days;
        for c in [0.3f32, 0.6, 0.9] {
            let mut herd = Herd::new(100.0, Species::Deer);
            herd.subadults = 50.0;
            herd.condition = c;
            herd_life_tick(&mut herd, HERD_UPKEEP, Spring::None, rut);
            let part = 1.0 - herd.subadults / 50.0;
            assert!((part - c).abs() < 0.005, "réserves {c} : {part:.3} des subadultes ont mûri");
        }
    }

    /// CHA-5 B1 : au second rut d'un troupeau d'adultes repus, seuls les
    /// adultes de départ conçoivent — pas les faons nés entre les deux ruts.
    /// `spring` : le signal de pousse de la maille (CHA-5 B1b : aussi dans
    /// une maille qui pousse toute l'année).
    fn naissances_du_second_cycle(spring: Spring) -> (f32, f32) {
        let mut herd = Herd::new(100.0, Species::Deer);
        let (mut nes, mut adultes) = (0.0, 0.0);
        for day in 0..2 * DAYS_PER_YEAR + 60u64 {
            for h in 0..24 {
                let s = if spring == Spring::Continuous || h == 0 { spring } else { Spring::None };
                let f = herd_life_tick(&mut herd, 1.0, s, (day % DAYS_PER_YEAR) as u32);
                if day >= 460 {
                    nes += f.born;
                }
            }
            if day == 459 {
                adultes = herd.population - herd.young - herd.subadults;
            }
        }
        (nes, adultes)
    }

    #[test]
    fn les_faons_de_l_an_passe_ne_mettent_pas_bas() {
        let (nes, adultes) = naissances_du_second_cycle(Spring::None);
        assert!(nes > 0.0 && nes <= 0.45 * adultes * 1.01, "second cycle : {nes:.1} naissances pour {adultes:.1} adultes de départ (au plus {:.1})", 0.45 * adultes);
    }

    /// CHA-5 B1b : même dans une maille qui pousse toute l'année, les faons
    /// ne mettent pas bas avant 2 ans (avant B1b : deux passages exponentiels,
    /// ~26 % d'adultes avant 1 an).
    #[test]
    fn sans_hiver_les_faons_ne_mettent_pas_bas_avant_deux_ans() {
        let (nes, adultes) = naissances_du_second_cycle(Spring::Continuous);
        // Au second rut (jour 460), les adultes ne sont que les survivants
        // des 100 de départ (3 %/an) : aucun faon n'a mûri.
        let survivants = 100.0 * (1.0f32 - 0.03).powf_p(460.0 / 360.0);
        assert!(
            nes > 0.0 && adultes <= survivants * 1.01,
            "maille sans saison : {adultes:.1} adultes au second rut pour {survivants:.1} survivants de départ"
        );
    }

    /// CHA-5 B1b, contre-lecture point 4 : le solstice d'été tombe à mi-année
    /// au nord et en début d'année au sud ; un cerf du sud met bas six mois
    /// après un cerf du nord.
    #[test]
    fn le_solstice_d_ete_du_sud_tombe_six_mois_apres_celui_du_nord() {
        let sim = Sim::new(WorldSeed(42), 64);
        let lat = |y: i64| sim.climate.latitude_deg(0, y);
        let nord = (0..2_000_000i64).step_by(1000).find(|&y| lat(y) > 30.0).expect("une latitude nord");
        let sud = (0..2_000_000i64).step_by(1000).map(|y| -y).find(|&y| lat(y) < -30.0).expect("une latitude sud");
        assert_eq!(photo_day(&sim.climate, 0, nord, 180), 0, "nord : solstice d'été au jour 180");
        assert_eq!(photo_day(&sim.climate, 0, sud, 0), 0, "sud : solstice d'été au jour 0");
        assert_eq!(photo_day(&sim.climate, 0, sud, 180), 180);
        assert_eq!((photo_day(&sim.climate, 0, nord, 100) + 180) % DAYS_PER_YEAR as u32, photo_day(&sim.climate, 0, sud, 100));
    }

    /// CHA-5 B1b, contre-lecture point 4 : une fusion additionne les
    /// gestations et garde le rut le plus récent ; une coupe en groupes
    /// conserve les gestations.
    #[test]
    fn fusion_et_coupe_conservent_les_gestations() {
        let mut a = Herd::new(20.0, Species::Deer);
        a.pregnant = 8.0;
        a.since_rut = 50;
        let b = Herd::new(10.0, Species::Deer);
        crate::field::merge_into(&mut a, &b);
        assert_eq!(a.pregnant, 8.0);
        assert_eq!(a.since_rut, 50, "le rut d'un troupeau neuf (jamais ruté) ne masque pas le dernier rut");
        let groupes = crate::field::split(&a);
        let total: f32 = groupes.iter().map(|g| g.pregnant).sum();
        assert!((total - 8.0).abs() < 1e-4 && groupes.iter().all(|g| g.since_rut == 50), "coupe : {total} gestations");
    }

    /// CHA-5 B1b : les cerfs mettent bas une gestation après le rut (233 j
    /// après le jour 100), dans la fenêtre de 30 jours, même là où l'herbe
    /// pousse toute l'année ; jamais ailleurs.
    #[test]
    fn les_cerfs_mettent_bas_une_gestation_apres_le_rut() {
        let mut herd = Herd::new(100.0, Species::Deer);
        // Rut au jour 100, gestation de 233 jours (`Species::breeding`).
        let debut = 333u64;
        let (mut hors, mut dans) = (0, 0);
        let mut veille = herd.population;
        live_in(&mut herd, 2 * DAYS_PER_YEAR, 1.0, |_, _| Spring::Continuous, |day, h| {
            let d = day % DAYS_PER_YEAR;
            if h.population > veille {
                if (debut..debut + 30).contains(&d) || d + DAYS_PER_YEAR < debut + 30 { dans += 1 } else { hors += 1 }
            }
            veille = h.population;
        });
        assert!(dans > 0 && hors == 0, "{hors} jours de croissance hors de la saison des naissances ({dans} dedans)");
    }

    #[test]
    fn les_sondes_de_pature_tiennent_dans_un_chunk() {
        // `best_pasture` lit neuf tuiles en croix, espacées de
        // `GRAZE_SAMPLE_TILES`. À 80 tuiles, la croix couvre 160 tuiles de large
        // pour un chunk qui en fait 64 : chaque troupeau touche donc jusqu'à
        // neuf **chunks distincts** à chaque tick, et force la génération
        // paresseuse à matérialiser des tuiles dont personne d'autre n'a besoin
        // (M1 : 216 tuiles générées par tuile utile). C'est le poste le plus
        // lourd de la faune, qui pèse 84,8 % du temps de tick.
        //
        // L'invariant : la croix entière doit tenir dans la largeur d'un chunk,
        // pour que les sondes tombent sur celui où le troupeau se trouve déjà.
        assert!(
            GRAZE_SAMPLE_TILES * 2 <= crate::CHUNK_SIZE,
            "sondage sur {} tuiles de large pour un chunk de {} : chaque troupeau \
             traverse plusieurs chunks à chaque tick",
            GRAZE_SAMPLE_TILES * 2,
            crate::CHUNK_SIZE
        );
    }

    /// CAP 3.3 : une meute qui trouve un cerf (60 kg comestibles) chaque fois
    /// qu'elle a faim — estomac vide, carcasse finie — se maintient trois ans
    /// (au moins 60 % de son effectif de départ). Avant 3.3, la croissance
    /// `0,42 × prises − 0,020` exigeait 17,3 prises par loup et par an pour
    /// seulement ne pas fondre ; depuis la chasse par les besoins, le nombre de
    /// prises sort de la faim et ne se pose plus (première version du test :
    /// 18 cerfs par loup et par an apportés au fil des heures, que les corbeaux
    /// mangent en entier).
    #[test]
    fn une_meute_qui_trouve_une_proie_quand_elle_a_faim_se_maintient() {
        let mut pack = Pack::new(5.0, Species::Wolf);
        let mut prises = 0;
        for day in 0..3 * 360u64 {
            for h in 0..24 {
                let spring = if day % DAYS_PER_YEAR == 0 && h == 0 { Spring::GreenUp } else { Spring::None };
                let meat = if pack.stomach <= 0.0 && pack.meat <= 0.0 {
                    prises += 1;
                    60.0
                } else {
                    0.0
                };
                pack_tick(&mut pack, meat, spring);
            }
        }
        assert!(
            pack.population >= 3.0,
            "un cerf à chaque faim ({prises} en 3 ans) : la meute tombe à {:.2} loups",
            pack.population
        );
    }

    #[test]
    fn une_meute_sans_proie_vit_d_abord_sur_ses_reserves() {
        let mut pack = Pack::new(8.0, Species::Wolf);
        for _ in 0..20 * 24 {
            pack_tick(&mut pack, 0.0, Spring::None);
        }
        assert!(pack.population >= 7.2, "après 20 jours sans proie, {:.2} loups sur 8", pack.population);
    }

    /// CAP 3.3, défaut (b) : une meute nouvelle exige un couple. Au
    /// reverdissement, 3 adultes et 2 yearlings : 75 % des yearlings et 8 %
    /// des adultes feraient 1,74 dispersant — pas de quoi fonder, et ce qui part
    /// sous un loup était effacé. Ils restent ; la meute garde ses 5 loups.
    #[test]
    fn des_dispersants_sans_couple_restent_dans_la_meute() {
        let mut pack = Pack::new(5.0, Species::Wolf);
        pack.young = 2.0;
        pack.stomach = 10.0;
        let partis = pack_tick(&mut pack, 0.0, Spring::GreenUp);
        assert!(partis == 0.0 && pack.population > 4.99, "{partis:.2} loups partis, {:.2} restent", pack.population);
    }

    /// CAP 3.3 : une portée par an, puis les jeunes d'un an partent. Nourrie à
    /// sa ration, une meute de 5 adultes met bas au reverdissement ; au
    /// suivant, ~75 % des yearlings et ~8 % des adultes la quittent (Minnesota).
    #[test]
    fn les_jeunes_d_un_an_se_dispersent_au_reverdissement() {
        let mut pack = Pack::new(5.0, Species::Wolf);
        let mut partis = 0.0;
        for day in 0..=360u64 {
            for h in 0..24 {
                let spring = if (day == 0 || day == DAYS_PER_YEAR) && h == 0 { Spring::GreenUp } else { Spring::None };
                let meat = pack.population * WOLF_RATION_KG_DAY / 24.0;
                partis += pack_tick(&mut pack, meat, spring);
            }
        }
        assert!((2.5..=5.0).contains(&partis), "{partis:.2} loups dispersés au second reverdissement (attendu ~0,75 × 4 petits survivants + 0,08 × 5)");
    }

    /// LOU, fond sans l'homme moderne (CADRAGE §45.2) : la faim (réserves) et
    /// les luttes (LOU (c5)) sont simulées ; le fond ne garde que les morts
    /// non simulées (maladies, accidents, vieillesse ; 0,05-0,09 par an,
    /// `SOURCES.md`). Une meute nourrie, sans naissance ni rivale, ne perd donc
    /// pas plus de 0,10 adulte par adulte et par an (0,22 quand le fond
    /// recomptait la faim et les luttes).
    #[test]
    fn une_meute_nourrie_ne_perd_que_ses_morts_non_simulees() {
        let mut pack = Pack::new(6.0, Species::Wolf);
        let (mut morts, mut adultes_jours) = (0.0f64, 0.0f64);
        for _ in 0..360u64 {
            for _ in 0..24 {
                // Sa ration, plus la part des corbeaux : la meute n'a jamais faim.
                let meat = (pack.population * WOLF_RATION_KG_DAY + RAVEN_KG_DAY) / 24.0;
                adultes_jours += f64::from(pack.population - pack.young) / 24.0;
                let f = pack_tick_obs(&mut pack, meat, Spring::None, WOLF_ADULT_DEATH, None);
                morts += f64::from(f.died_background + f.died_starved);
            }
        }
        let taux = morts / (adultes_jours / 360.0);
        assert!(taux <= 0.10, "une meute nourrie perd {taux:.3} adulte par adulte et par an");
    }

    /// CADRAGE §48.1 : un loup meurt entier. 400 meutes de 2,3 loups,
    /// nourries, sans naissance, au fond porté à 3 par an pour voir des morts,
    /// 30 jours : l'effectif ne bouge que d'un loup à la fois (2,3 / 1,3 /
    /// 0,3 / 0), et le nombre de morts suit l'espérance à 10 % près. Avant :
    /// des fractions de loup à chaque tick.
    #[test]
    fn un_loup_meurt_entier() {
        let (mut morts, mut attendu) = (0.0f64, 0.0f64);
        for k in 0..400u64 {
            let mut pack = Pack::new(2.3, Species::Wolf);
            let mut draw = Pcg32::new(0xC0FFEE, k);
            for _ in 0..30 * 24 {
                let meat = (pack.population * WOLF_RATION_KG_DAY + RAVEN_KG_DAY) / 24.0;
                attendu += f64::from(pack.population) * 3.0 / 360.0 * f64::from(DT_DAYS);
                let avant = pack.population;
                pack_tick_obs(&mut pack, meat, Spring::None, 3.0, Some(&mut draw));
                let perte = avant - pack.population;
                assert!(perte.abs() < 1e-4 || (perte - 1.0).abs() < 1e-4 || (pack.population.abs() < 1e-4 && perte < 1.0 + 1e-4), "la meute a perdu {perte} loup en un tick");
                morts += f64::from(perte.round());
            }
        }
        assert!((morts / attendu - 1.0).abs() < 0.10, "{morts} morts pour {attendu:.1} attendues");
    }

    #[test]
    fn une_meute_sans_proie_s_eteint() {
        let mut pack = Pack::new(8.0, Species::Wolf);
        for _ in 0..24 * DAYS_PER_YEAR {
            pack_tick(&mut pack, 0.0, Spring::None);
        }
        assert!(pack.population < PACK_MIN, "une meute sans gibier un an durant doit disparaître : {:.2}", pack.population);
    }

    /// Chantier de dérive, C1, repris par CAP 3.3 : nourrie à sa ration un an,
    /// une meute ne croît pas plus vite qu'une population de loups (×1,35 à
    /// ×1,65 ; plafond ×2).
    #[test]
    fn une_meute_ne_croit_pas_plus_vite_qu_un_loup() {
        let mut pack = Pack::new(5.0, Species::Wolf);
        for day in 0..360u64 {
            for h in 0..24 {
                let spring = if day == 0 && h == 0 { Spring::GreenUp } else { Spring::None };
                let meat = pack.population * WOLF_RATION_KG_DAY / 24.0;
                pack_tick(&mut pack, meat, spring);
            }
        }
        let facteur = pack.population / 5.0;
        assert!((1.2..=2.0).contains(&facteur), "nourrie un an, la meute a été multipliée par {facteur:.2}");
    }

    #[test]
    fn une_meute_nourrie_essaime_l_annee_suivante() {
        let mut sim = Sim::new(WorldSeed(42), 256);
        sim.allow_fauna_immigration = false;
        // Sur une terre qui pousse (le foyer de référence), pas à l'origine :
        // une maille qui ne pousse jamais n'ouvre pas de saison des naissances.
        let h = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let home = (h.0 as f64 + 0.5, h.1 as f64 + 0.5);
        sim.spawn_pack(home.0, home.1, 5.0);
        // Nourrie par construction : une rencontre ne vaut qu'une attaque
        // (CAP 3.3, reprise), un troupeau voisin ne suffit plus à la nourrir.
        for _ in 0..24 * 400 {
            for (_, p) in sim.fauna.query_mut::<&mut Pack>() {
                if p.meat <= 0.0 {
                    p.meat = p.population * WOLF_RATION_KG_DAY;
                }
            }
            sim.step();
        }
        let meutes = sim.fauna.query::<&Pack>().iter().count();
        assert!(meutes >= 2, "une meute nourrie doit essaimer dans l'année qui suit sa portée, on en compte {meutes}");
    }

    /// Une meute et un troupeau de cerfs au contact (200 m), sur une terre du
    /// foyer de référence : le banc d'essai des tests de chasse (CAP 3.3).
    fn hunt_scene() -> (Sim, hecs::Entity, Vec<HerdView>) {
        let mut sim = Sim::new(WorldSeed(42), 64);
        let h = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let pos = (h.0 as f64 + 0.5, h.1 as f64 + 0.5);
        sim.spawn_herd_species(pos.0 + 100.0, pos.1, 40.0, Species::Deer);
        let herd = sim.fauna.query::<(&Herd, &Position)>().iter().map(|(e, _)| e).next().unwrap();
        let view = HerdView { entity: herd, pos: (pos.0 + 100.0, pos.1), population: 40.0, species: Species::Deer, tameness: 0.0 };
        let pack = sim.fauna.spawn((FaunaId(9_999), Position { x: pos.0, y: pos.1 }, Pack::new(5.0, Species::Wolf)));
        (sim, pack, vec![view])
    }

    fn hunt_once(sim: &mut Sim, herds: &[HerdView]) -> Vec<Kill> {
        let time = sim.time;
        let seed = sim.world.seed();
        let (kills, _, _) = update_packs(
            &mut sim.fauna,
            &sim.world,
            herds,
            &mut sim.fauna_stats,
            &mut HuntFlows::default(),
            &mut sim.rangeland,
            &sim.climate,
            time,
            seed,
            &mut sim.pack_marks,
            PACK_MARK_DAYS,
            &mut sim.pack_contacts,
            WOLF_ADULT_DEATH,
            0.0,
            None,
            None,
        );
        sim.time.tick += 1;
        kills
    }

    /// CAP 3.3, contre-lecture : une meute ne chasse pas sur le domaine d'une
    /// autre. Le pays se partage entre les domaines : un troupeau appartient à
    /// la meute dont le domaine est le plus proche. Une meute affamée dont le
    /// seul troupeau visible est au cœur du domaine voisin, à 12 km, ne le
    /// prend pas pour proie.
    #[test]
    fn une_meute_ne_chasse_pas_sur_le_domaine_d_une_autre() {
        let (mut sim, a, mut herds) = hunt_scene();
        let pa = sim.fauna.get::<&Position>(a).map(|p| (p.x, p.y)).unwrap();
        let far = (pa.0 + km_to_tiles(12.0), pa.1);
        let mut b = Pack::new(5.0, Species::Wolf);
        b.home = Some(far);
        b.stomach = 10.0;
        sim.fauna.spawn((FaunaId(9_998), Position { x: far.0, y: far.1 }, b));
        sim.fauna.get::<&mut Pack>(a).unwrap().home = Some(pa);
        herds[0].pos = (far.0 + 100.0, far.1);
        sim.fauna.get::<&mut Position>(herds[0].entity).map(|mut p| { p.x = far.0 + 100.0; p.y = far.1; }).unwrap();
        hunt_once(&mut sim, &herds);
        let quarry = sim.fauna.get::<&Pack>(a).unwrap().quarry;
        assert!(quarry.is_none(), "la meute a pris pour proie un troupeau du domaine voisin");
    }

    /// CAP 3.3, 1b : une meute ne sent pas un troupeau à 5 km. Elle ne perçoit
    /// ses proies qu'à portée d'odorat et de vue (~0,4 km sous le vent, Mech
    /// 1966) ; avant, elle voyait le troupeau le plus proche où qu'il soit.
    #[test]
    fn une_meute_ne_sent_pas_un_troupeau_a_cinq_kilometres() {
        let (mut sim, a, mut herds) = hunt_scene();
        let pa = sim.fauna.get::<&Position>(a).map(|p| (p.x, p.y)).unwrap();
        let loin = (pa.0 + km_to_tiles(5.0), pa.1);
        herds[0].pos = loin;
        sim.fauna.get::<&mut Position>(herds[0].entity).map(|mut p| { p.x = loin.0; p.y = loin.1; }).unwrap();
        hunt_once(&mut sim, &herds);
        assert!(sim.fauna.get::<&Pack>(a).unwrap().quarry.is_none(), "la meute a pris pour proie un troupeau à 5 km");
    }

    /// Une tuile de forêt praticable près du foyer de référence, et un jour
    /// venté (VEN-2) : la scène des tests de détection selon le vent. Rend
    /// la position et la direction vers laquelle souffle le vent.
    fn forest_scene() -> (Sim, (f64, f64), (f64, f64)) {
        let mut sim = Sim::new(WorldSeed(42), 256);
        sim.allow_fauna_immigration = false;
        let h = crate::scenario::find_home(&mut sim, crate::scenario::reference_seed_point());
        let mut found = None;
        'cherche: for r in 0..200i64 {
            for k in 0..(8 * r.max(1)) {
                let a = k as f64 / (8 * r.max(1)) as f64 * std::f64::consts::TAU;
                let (x, y) = (h.0 as f64 + 0.5 + a.cos_p() * r as f64 * 40.0, h.1 as f64 + 0.5 + a.sin_p() * r as f64 * 40.0);
                let t = sim.world.tile(x.floor() as i64, y.floor() as i64);
                if t.is_walkable() && matches!(t.biome, Biome::TemperateForest | Biome::Taiga | Biome::TropicalForest) {
                    found = Some((x, y));
                    break 'cherche;
                }
            }
        }
        let pos = found.expect("une forêt près du foyer de référence");
        sim.time.tick = 135 * cairn_core::TICKS_PER_DAY;
        let seed = sim.world.seed();
        let wind = loop {
            let day = sim.time.tick / cairn_core::TICKS_PER_DAY;
            match crate::weather::wind_at(sim.world.worldgen(), seed, day, pos).toward {
                Some(w) => break w,
                None => sim.time.tick += cairn_core::TICKS_PER_DAY,
            }
        };
        (sim, pos, wind)
    }

    /// VEN-2 : **en forêt, un troupeau ne sent que la menace au vent**. Une
    /// menace à 500 m : d'où vient le vent, son odeur arrive, le cerf détale ;
    /// sous le vent, il ne la sent pas et ne la voit pas sous le couvert.
    #[test]
    fn en_foret_un_troupeau_ne_sent_que_la_menace_au_vent() {
        let fuit = |au_vent: bool| -> bool {
            let (mut sim, pos, w) = forest_scene();
            sim.spawn_herd_species(pos.0, pos.1, 5.0, Species::Deer);
            let d = km_to_tiles(0.5);
            let s = if au_vent { -1.0 } else { 1.0 };
            let threat = (pos.0 + s * w.0 * d, pos.1 + s * w.1 * d);
            let (time, seed) = (sim.time, sim.world.seed());
            update_herds(
                &mut sim.fauna,
                &mut sim.world,
                &sim.climate,
                time,
                seed,
                &[threat],
                &mut sim.fauna_stats,
                &mut sim.rangeland,
                None,
            );
            sim.fauna.query::<&Herd>().iter().any(|(_, h)| h.state == HerdState::Fleeing)
        };
        assert!(fuit(true), "une menace au vent à 500 m doit faire fuir le cerf");
        assert!(!fuit(false), "une menace sous le vent à 500 m, en forêt, ne doit pas être perçue");
    }

    /// VEN-2 : **en forêt, une meute ne sent que la proie au vent**. Un
    /// troupeau à 300 m : au vent, la meute le prend pour proie ; sous le vent
    /// et sous le couvert, elle ne le perçoit pas.
    #[test]
    fn en_foret_une_meute_ne_sent_que_la_proie_au_vent() {
        let acquiert = |au_vent: bool| -> bool {
            let (mut sim, pos, w) = forest_scene();
            let d = km_to_tiles(0.3);
            let s = if au_vent { -1.0 } else { 1.0 };
            let hp = (pos.0 + s * w.0 * d, pos.1 + s * w.1 * d);
            sim.spawn_herd_species(hp.0, hp.1, 5.0, Species::Deer);
            let herd = sim.fauna.query::<(&Herd, &Position)>().iter().map(|(e, _)| e).next().unwrap();
            let view = HerdView { entity: herd, pos: hp, population: 5.0, species: Species::Deer, tameness: 0.0 };
            let pack = sim.fauna.spawn((FaunaId(9_999), Position { x: pos.0, y: pos.1 }, Pack::new(5.0, Species::Wolf)));
            sim.fauna.get::<&mut Pack>(pack).unwrap().home = Some(pos);
            let mut hunt = HuntFlows::default();
            let (time, seed) = (sim.time, sim.world.seed());
            update_packs(&mut sim.fauna, &sim.world, &[view], &mut sim.fauna_stats, &mut hunt, &mut sim.rangeland, &sim.climate, time, seed, &mut sim.pack_marks, PACK_MARK_DAYS, &mut sim.pack_contacts, WOLF_ADULT_DEATH, 0.0, None, None);
            assert_eq!(hunt.hungry, 1, "la meute de la scène doit avoir faim");
            hunt.acquired_fresh + hunt.acquired_winded > 0
        };
        assert!(acquiert(true), "une proie au vent à 300 m doit être sentie");
        assert!(!acquiert(false), "une proie sous le vent à 300 m, en forêt, ne doit pas être perçue");
    }

    /// CAP 3.3, reprise (1) : le succès d'une attaque est un taux **par
    /// rencontre**, la poursuite comprise. Une meute affamée qui tombe sur un
    /// troupeau de cerfs ne l'attaque pas à chaque heure : une acquisition, une
    /// attaque au plus.
    #[test]
    fn une_rencontre_ne_vaut_qu_une_attaque() {
        let (mut sim, pack, _) = hunt_scene();
        sim.allow_fauna_immigration = false;
        for _ in 0..48 {
            if let Ok(mut p) = sim.fauna.get::<&mut Pack>(pack) {
                p.stomach = 0.0;
                p.meat = 0.0;
            }
            sim.step();
        }
        let h = sim.fauna_flows.hunt;
        let acquired = h.acquired_fresh + h.acquired_winded;
        assert!(acquired >= 1, "aucune rencontre : la scène ne teste rien");
        assert!(h.attacks <= acquired, "{} attaques pour {acquired} rencontres", h.attacks);
    }

    /// CAP 3.3, 1b : sans proie en vue, une meute affamée erre dans son
    /// domaine (~8 km de rayon) ; elle ne part pas en ligne droite vers une
    /// harde qu'elle ne peut pas sentir à 20 km. Sur deux jours, elle reste à
    /// moins de 9 km de son centre.
    #[test]
    fn une_meute_affamee_erre_dans_son_domaine() {
        let (mut sim, a, mut herds) = hunt_scene();
        let pa = sim.fauna.get::<&Position>(a).map(|p| (p.x, p.y)).unwrap();
        let loin = (pa.0 + km_to_tiles(20.0), pa.1);
        herds[0].pos = loin;
        sim.fauna.get::<&mut Position>(herds[0].entity).map(|mut p| { p.x = loin.0; p.y = loin.1; }).unwrap();
        let mut max_km = 0.0f64;
        for _ in 0..48 {
            hunt_once(&mut sim, &herds);
            let p = sim.fauna.get::<&Position>(a).map(|p| (p.x, p.y)).unwrap();
            max_km = max_km.max(cairn_core::tiles_to_km((p.0 - pa.0).hypot_p(p.1 - pa.1)));
        }
        assert!(max_km <= 9.0, "la meute s'est éloignée de {max_km:.1} km de son centre en deux jours");
    }

    /// CAP 3.3, contre-lecture : des meutes voisines mangent toute la viande
    /// qu'elles ont. Le plafond de territoire (0,05 loup/km²) retirait la moitié
    /// de leur nourriture à quatre meutes regroupées : elles maigrissaient
    /// l'estomac plein (mesuré : part 0,56-0,8, sous l'entretien).
    #[test]
    fn des_meutes_voisines_mangent_toute_leur_viande() {
        let (mut sim, a, herds) = hunt_scene();
        let pa = sim.fauna.get::<&Position>(a).map(|p| (p.x, p.y)).unwrap();
        sim.fauna.get::<&mut Pack>(a).unwrap().stomach = 10.0;
        for k in 0..3u64 {
            let mut p = Pack::new(5.0, Species::Wolf);
            p.stomach = 10.0;
            sim.fauna.spawn((FaunaId(9_990 + k), Position { x: pa.0, y: pa.1 }, p));
        }
        for _ in 0..24 {
            hunt_once(&mut sim, &herds);
        }
        let c = sim.fauna.get::<&Pack>(a).unwrap().condition;
        assert!(c >= 0.999, "quatre meutes repues au même endroit : réserves {c:.3} après un jour");
    }

    /// CAP 3.3 : une meute qui a l'estomac plein ne chasse pas, même sans
    /// carcasse en réserve — elle digère.
    #[test]
    fn une_meute_a_l_estomac_plein_ne_chasse_pas() {
        let (mut sim, pack, herds) = hunt_scene();
        sim.fauna.get::<&mut Pack>(pack).unwrap().stomach = 10.0;
        let kills = hunt_once(&mut sim, &herds);
        assert!(kills.is_empty(), "estomac plein, la meute a tué {:?}", kills.iter().map(|k| k.head).collect::<Vec<_>>());
    }

    /// CAP 3.3 : une prise est une bête entière, pas une fraction de troupeau à
    /// chaque heure de contact. Une meute affamée au contact pendant deux jours
    /// tue au moins une bête, et chaque prise vaut une tête.
    #[test]
    fn une_prise_est_une_bete_entiere() {
        let (mut sim, _, herds) = hunt_scene();
        let mut all = Vec::new();
        for _ in 0..48 {
            all.extend(hunt_once(&mut sim, &herds).into_iter().map(|k| k.head));
        }
        assert!(!all.is_empty() && all.iter().all(|&h| h == 1.0), "prises sur deux jours de contact : {all:?}");
    }

    /// CAP 3.3 : les corbeaux prennent ~14 kg par jour sur une carcasse
    /// (Kaczensky et al. 2005, Yukon) : sur deux jours, une carcasse de 60 kg
    /// que personne ne mange perd 24 à 32 kg.
    #[test]
    fn les_corbeaux_prennent_leur_part_d_une_carcasse() {
        let mut pack = Pack::new(0.0, Species::Wolf);
        pack.meat = 60.0;
        for _ in 0..48 {
            pack_tick(&mut pack, 0.0, Spring::None);
        }
        let perdu = 60.0 - pack.meat;
        assert!((24.0..=32.0).contains(&perdu), "une carcasse de 60 kg a perdu {perdu:.1} kg en deux jours");
    }

    /// CAP 3.3 : une meute qui poursuit sa proie contourne l'eau. Mesuré
    /// (seed 1337, forêt, jour 216) : trois meutes arrêtées sur une rive, à
    /// 11 km de la proie la plus proche, parce que chaque pas en ligne droite
    /// tombait dans l'eau et était refusé ; elles y sont mortes de faim. Ici,
    /// une meute sur la terre, l'eau droit devant et de la terre en biais,
    /// doit avancer.
    #[test]
    fn une_meute_contourne_l_eau_qui_la_separe_de_sa_proie() {
        let sim = Sim::new(WorldSeed(42), 64);
        let wg = sim.world.worldgen();
        let step = PACK_STEP_TILES;
        let land = |x: f64, y: f64| wg.elevation(x.floor() as i64, y.floor() as i64) > 0.0;
        let origin = crate::scenario::reference_seed_point();
        let d = std::f64::consts::FRAC_1_SQRT_2 * step;
        let mut found = None;
        'search: for dy in 0..2000i64 {
            for dx in 0..2000i64 {
                let (x, y) = ((origin.0 + dx * 7) as f64 + 0.5, (origin.1 + dy * 7) as f64 + 0.5);
                if land(x, y) && !land(x + step, y) && (land(x + d, y + d) || land(x + d, y - d)) {
                    found = Some((x, y));
                    break 'search;
                }
            }
        }
        let (x, y) = found.expect("une rive");
        let mut pos = Position { x, y };
        pursue(wg, &mut pos, (1.0, 0.0), step);
        assert!(
            (pos.x - x).hypot_p(pos.y - y) > 0.5 * step,
            "la meute n'a pas bougé : l'eau droit devant l'arrête"
        );
    }

    #[test]
    fn on_fuit_a_l_oppose_de_la_menace() {
        let dir = away_from((100.0, 100.0), (90.0, 100.0));
        assert!((dir.0 - 1.0).abs() < 1e-9 && dir.1.abs() < 1e-9);
        // Menace pile dessus : pas de division par zéro.
        let dir = away_from((0.0, 0.0), (0.0, 0.0));
        assert!(dir.0.is_finite() && dir.1.is_finite());
    }

    /// La menace la plus proche, par l'index construit pour l'occasion et par toute la
    /// liste : les deux chemins doivent dire la même chose (VOA-5b).
    fn menace(pos: (f64, f64), threats: &[(f64, f64)], radius: f64, sight: f64, wind: Option<(f64, f64)>) -> Option<(f64, f64)> {
        let near = super::CellIndex::new(super::THREAT_REACH_MAX_TILES, threats.iter().copied());
        let by_index = nearest_threat(pos, threats, Some(&near), radius, sight, wind);
        assert_eq!(by_index, nearest_threat(pos, threats, None, radius, sight, wind), "index et liste divergent");
        by_index
    }

    #[test]
    fn la_menace_hors_de_portee_n_alarme_pas() {
        let loin = FLEE_RADIUS_TILES + 10.0;
        assert!(menace((0.0, 0.0), &[(loin, 0.0)], FLEE_RADIUS_TILES, f64::INFINITY, None).is_none());
        assert!(menace((0.0, 0.0), &[(10.0, 0.0)], FLEE_RADIUS_TILES, f64::INFINITY, None).is_some());
        // La plus proche gagne.
        let t = menace((0.0, 0.0), &[(200.0, 0.0), (10.0, 0.0)], FLEE_RADIUS_TILES, f64::INFINITY, None).unwrap();
        assert_eq!(t, (10.0, 0.0));
    }

    /// Aucune espèce ne s'alarme au-delà de la case de l'index des menaces (VOA-5).
    #[test]
    fn la_case_des_menaces_couvre_toutes_les_portees() {
        for sp in [Species::Deer, Species::Aurochs, Species::Gazelle, Species::Reindeer, Species::Wolf, Species::CaveLion] {
            assert!(sp.flee_radius() <= super::THREAT_REACH_MAX_TILES, "{sp:?}");
        }
    }

    /// La menace par l'index est celle du parcours de toute la liste (VOA-5) : menaces sur
    /// une grille (ex æquo de distance, bords de cases), vent ou calme, couvert ou non.
    #[test]
    fn la_menace_par_cases_est_celle_de_toute_la_liste() {
        let toute_la_liste = |pos: (f64, f64), threats: &[(f64, f64)], radius: f64, sight: f64, wind: Option<(f64, f64)>| {
            let mut best: Option<(f64, (f64, f64))> = None;
            for &t in threats {
                let d2 = (pos.0 - t.0).powi_p(2) + (pos.1 - t.1).powi_p(2);
                if super::perceives(pos, t, radius, sight, wind) && best.is_none_or(|(bd, _)| d2 < bd) {
                    best = Some((d2, t));
                }
            }
            best.map(|(_, t)| t)
        };
        let mut rng = Pcg32::new(9, 2);
        let mut seen = 0;
        for case in 0..400 {
            let threats: Vec<(f64, f64)> = (0..(rng.next_u32() % 60))
                .map(|_| (f64::from(rng.next_u32() % 40) * 100.0 - 2000.0, f64::from(rng.next_u32() % 40) * 100.0 - 2000.0))
                .collect();
            let pos = (f64::from(rng.next_u32() % 40) * 100.0 - 2000.0, f64::from(rng.next_u32() % 40) * 100.0 - 2000.0);
            let radius = [Species::Deer, Species::Aurochs, Species::Gazelle, Species::Reindeer][(rng.next_u32() % 4) as usize].flee_radius();
            let sight = if case % 2 == 0 { f64::INFINITY } else { 150.0 };
            let wind = [None, Some((1.0, 0.0)), Some((0.0, -1.0))][(rng.next_u32() % 3) as usize];
            let got = menace(pos, &threats, radius, sight, wind);
            assert_eq!(got, toute_la_liste(pos, &threats, radius, sight, wind), "cas {case}");
            seen += usize::from(got.is_some());
        }
        assert!(seen > 50, "{seen} menaces trouvées : le test ne dit rien");
    }

    // — Diversité d'espèces —

    #[test]
    fn l_espece_choisie_colle_au_biome() {
        // Biomes à candidat unique : le tirage est déterministe quel que soit
        // le RNG — c'est « le bon animal au bon endroit ».
        let mut rng = Pcg32::new(1, 0);
        assert_eq!(Species::herbivore_for_biome(Biome::Grassland, &mut rng), Species::Aurochs);
        assert_eq!(Species::herbivore_for_biome(Biome::Savanna, &mut rng), Species::Gazelle);
        assert_eq!(Species::herbivore_for_biome(Biome::Tundra, &mut rng), Species::Reindeer);
        assert_eq!(Species::herbivore_for_biome(Biome::TemperateForest, &mut rng), Species::Deer);
    }

    #[test]
    fn l_habitat_borne_la_niche_et_les_predateurs_l_ignorent() {
        // Un herbivore est au mieux dans son habitat, médiocre ailleurs : c'est
        // ce qui le cantonne à sa niche (aire de répartition émergente).
        assert_eq!(Species::Aurochs.habitat_factor(Biome::Grassland), 1.0);
        assert!(Species::Aurochs.habitat_factor(Biome::HotDesert) < 1.0);
        assert_eq!(Species::Reindeer.habitat_factor(Biome::Tundra), 1.0);
        assert!(Species::Reindeer.habitat_factor(Biome::Savanna) < 1.0);
        // Un prédateur suit la proie : son habitat ne le borne pas.
        assert_eq!(Species::Wolf.habitat_factor(Biome::HotDesert), 1.0);
        assert_eq!(Species::CaveLion.habitat_factor(Biome::Tundra), 1.0);
    }

    #[test]
    fn dangerosite_et_domestication_distinguent_les_especes() {
        // Anticipation « éleveur » : les fauves sont dangereux à chasser, pas
        // les proies (sauf l'aurochs, qui encorne un peu).
        assert!(Species::CaveLion.danger() > Species::Wolf.danger());
        assert_eq!(Species::Gazelle.danger(), 0.0);
        assert!(Species::Aurochs.danger() > 0.0);
        // Domesticables : le bétail (aurochs) et le renne, pas le cerf ni les
        // fauves.
        assert!(Species::Aurochs.domesticable() && Species::Reindeer.domesticable());
        assert!(!Species::Deer.domesticable() && !Species::Wolf.domesticable());
    }

    /// Cherche une tuile praticable et giboyeuse près de `from`, pour les
    /// tests — même idiome que `sim::tests::find_land` (sondage par pas de
    /// 16 km dans 8 directions, jusqu'à 6 400 km — les océans entre
    /// continents font des milliers de km), avec la biomasse en plus de la
    /// terre : `find_land` seul retomberait parfois sur une plage ou un
    /// désert, pas assez giboyeux pour ces tests.
    fn find_lush(world: &mut World, from: (i64, i64)) -> (i64, i64) {
        let step = cairn_core::km_to_tiles(16.0) as i64;
        for r in 0..400i64 {
            let d = r * step;
            for &(x, y) in &[
                (d, 0), (-d, 0), (0, d), (0, -d),
                (d, d), (-d, d), (d, -d), (-d, -d),
            ] {
                let p = (from.0 + x, from.1 + y);
                let tile = world.tile(p.0, p.1);
                if tile.is_walkable() && tile.biomass >= 40 {
                    return p;
                }
            }
        }
        panic!("aucune tuile giboyeuse trouvée près de {from:?}");
    }

    // — Immigration de prédateurs (symétrie avec le gibier) —

    #[test]
    fn un_site_de_meute_sans_meute_voisine_est_valide() {
        let mut world = World::new(WorldSeed(42), 64);
        let land = find_lush(&mut world, (0, 0));
        let tile = world.tile(land.0, land.1);
        let candidate = (land.0 as f64 + 0.5, land.1 as f64 + 0.5);
        assert!(is_valid_pack_site(candidate, &tile, &[]), "terre sans meute voisine : site valide");
    }

    #[test]
    fn une_meute_proche_invalide_le_site_pas_une_lointaine() {
        let mut world = World::new(WorldSeed(42), 64);
        let land = find_lush(&mut world, (0, 0));
        let tile = world.tile(land.0, land.1);
        let candidate = (land.0 as f64 + 0.5, land.1 as f64 + 0.5);
        assert!(
            !is_valid_pack_site(candidate, &tile, &[(candidate.0 + 10.0, candidate.1)]),
            "une meute à 10 tuiles doit invalider le site"
        );
        assert!(
            is_valid_pack_site(candidate, &tile, &[(candidate.0 + km_to_tiles(50.0), candidate.1)]),
            "une meute à 50 km ne doit pas gêner"
        );
    }

    /// LE critère du correctif : une zone giboyeuse mais **sans prédateur**
    /// (extinction) finit par en recevoir un — c'est ce qui, longtemps
    /// manquant, laissait le gibier exploser sans frein.
    #[test]
    fn une_zone_giboyeuse_sans_meute_finit_par_recevoir_un_predateur() {
        let mut world = World::new(WorldSeed(42), 64);
        let lush = find_lush(&mut world, (0, 0));
        let herds = [(lush.0 as f64 + 0.5, lush.1 as f64 + 0.5)];
        let mut found = false;
        for day in 0..2000u64 {
            let time = SimTime { tick: day * 24 };
            if daily_predator_immigration(&herds, &[], &mut world, WorldSeed(42), time).is_some() {
                found = true;
                break;
            }
        }
        assert!(found, "un prédateur doit finir par réapparaître près d'un troupeau isolé");
    }

    /// Le pendant : sans le moindre gibier, aucun prédateur n'immigre — un
    /// prédateur suit sa proie, on ne peuple pas un monde vide de carnivores.
    #[test]
    fn sans_gibier_aucune_immigration_de_predateur() {
        let mut world = World::new(WorldSeed(42), 16);
        for day in 0..500u64 {
            let time = SimTime { tick: day * 24 };
            assert!(daily_predator_immigration(&[], &[], &mut world, WorldSeed(42), time).is_none());
        }
    }
}

#[cfg(test)]
mod ano_tests {
    use super::*;
    use cairn_core::WorldSeed;

    /// ANO : la production de fourrage **moyenne** d'une maille, jour par jour
    /// sous l'anomalie et sur 40 ans, égale sa NPP (`production` × 365) : la NPP
    /// des biomes est mesurée sur des années réelles, l'anomalie ne doit ni en
    /// retirer ni en ajouter en moyenne. Vérifié sur une maille sans hiver
    /// sous 5 °C en saison moyenne (là où un coup de froid ne peut que retirer
    /// des jours) et sur une maille à hiver.
    #[test]
    fn l_anomalie_garde_la_npp_en_moyenne() {
        let wg = cairn_worldgen::WorldGen::new(WorldSeed(42));
        let climate = Climate::new(&wg).with_anomaly_scale(1.0);
        let mut land = Rangeland::default();
        let (mut sans_hiver, mut avec_hiver) = (None, None);
        // Balayage vers le pôle d'une colonne de mailles : on garde la
        // première maille hors des tropiques qui pousse toute l'année en
        // saison moyenne, et la première qui a un hiver.
        let zx = 1000;
        for zy in 0..20_000i64 {
            let zone = (zx, zy * 50);
            if land.production(&wg, zone) <= 0.0 {
                continue;
            }
            let g = land.growing_days(&wg, &climate, zone);
            // Hors des tropiques : à l'équateur du modèle l'anomalie est nulle.
            let lat = climate.latitude_deg(((zone.0 as f64 + 0.5) * RANGE_ZONE_TILES) as i64, ((zone.1 as f64 + 0.5) * RANGE_ZONE_TILES) as i64).abs();
            if lat < 25.0 {
                continue;
            }
            let p = land.pasture(&wg, &climate, zone);
            // Sans hiver en saison moyenne, mais assez près du seuil pour qu'un
            // coup de froid y coupe la pousse : l'anomalie y déplace la somme
            // des poids de plus de 3 %.
            let moyenne: f64 = (0..360u64)
                .map(|d| {
                    let t = SimTime { tick: d * 24 + 12 };
                    crate::climate::insolation(climate.latitude_deg(p.x, p.y), t)
                        * crate::climate::growth_response(p.mean_temp + climate.seasonal_offset(p.x, p.y, t))
                })
                .sum();
            let attendue = climate.expected_annual_growth_weight(p.mean_temp, p.x, p.y);
            if g >= DAYS_PER_YEAR as u32 && (attendue / moyenne - 1.0).abs() > 0.03 && sans_hiver.is_none() {
                sans_hiver = Some(zone);
            } else if (120..300).contains(&g) && avec_hiver.is_none() {
                avec_hiver = Some(zone);
            }
            if sans_hiver.is_some() && avec_hiver.is_some() {
                break;
            }
        }
        for zone in [sans_hiver.expect("maille sans hiver"), avec_hiver.expect("maille à hiver")] {
            let npp = land.production(&wg, zone) * 365.0;
            let years = 40u64;
            let total: f32 = (0..years * DAYS_PER_YEAR).map(|d| land.grow_day(&wg, &climate, zone, [0.0; 2], d).iter().sum::<f32>()).sum();
            let ratio = total / years as f32 / npp;
            println!("maille {zone:?} : {} jours de saison moyenne, production / NPP = {ratio:.3}", land.growing_days(&wg, &climate, zone));
            assert!((0.97..1.03).contains(&ratio), "maille {zone:?} : production moyenne / NPP = {ratio:.3}");
        }
    }
}

#[cfg(test)]
mod fille_sur_la_terre {
    use super::fission_spot;

    /// Une mère à 40 tuiles d'une côte droite (terre pour x < 50) : quelle que soit la
    /// direction tirée, sa fille naît sur la terre.
    #[test]
    fn la_fille_d_une_scission_nait_sur_la_terre() {
        let land = |x: i64, _y: i64| x < 50;
        let wet = (0..72)
            .map(|k| fission_spot((10.0, 0.0), f64::from(k) * 5f64.to_radians(), 101.0, land))
            .filter(|p| !land(p.0.floor() as i64, p.1.floor() as i64))
            .count();
        assert_eq!(wet, 0, "{wet} filles sur 72 dans l'eau");
    }
}

#[cfg(test)]
mod gibier_dans_l_eau {
    use crate::{FaunaId, Position, scenario};
    use cairn_core::TICKS_PER_DAY;
    use std::collections::BTreeMap;

    /// Diagnostic (question de l'utilisateur, 2026-11-19) : la scène du serveur
    /// (`scenario::reference`, seed 42, tempéré, j135) a-t-elle du gibier posé sur
    /// l'eau (élévation ≤ 0), et depuis quand ?
    /// `cargo test --release -p cairn-sim --lib gibier_dans_l_eau -- --ignored --nocapture`
    #[test]
    #[ignore = "diagnostic"]
    fn compte() {
        for (seed, cold) in [(42u64, false)] {
            let (mut sim, _, _) = scenario::reference(seed, cold, 135);
            let mut first: BTreeMap<u64, (u64, bool)> = BTreeMap::new();
            let (mut wet_herds, mut wet_packs) = (0u32, 0u32);
            for day in 0..60u64 {
                let wg = sim.world.worldgen();
                for (_, (id, pos)) in sim.fauna.query::<(&FaunaId, &Position)>().iter() {
                    let wet = wg.elevation(pos.x.floor() as i64, pos.y.floor() as i64) <= 0.0;
                    if !first.contains_key(&id.0) && wet {
                        let e = sim.fauna.query::<(&FaunaId, Option<&crate::Pack>)>().iter().find(|(_, (i, _))| i.0 == id.0).map(|(_, (_, p))| p.is_some());
                        if e == Some(true) { wet_packs += 1 } else { wet_herds += 1 }
                    }
                    let e = first.entry(id.0).or_insert((day, wet));
                    if wet && !e.1 {
                        e.1 = true;
                        println!("seed {seed} froid {cold} : {} passe dans l'eau au jour {day}", id.0);
                    }
                }
                for _ in 0..TICKS_PER_DAY {
                    sim.step();
                }
            }
            let born_wet: Vec<_> = first.iter().filter(|(_, (_, w))| *w).map(|(i, (d, _))| (*i, *d)).collect();
            let alive_wet = sim
                .fauna
                .query::<(&FaunaId, &Position)>()
                .iter()
                .filter(|(_, (_, p))| sim.world.worldgen().elevation(p.x.floor() as i64, p.y.floor() as i64) <= 0.0)
                .count();
            println!("nés dans l'eau : troupeaux {wet_herds}, meutes {wet_packs}");
            println!("seed {seed} froid {cold} : {} groupes vus, {} vus dans l'eau (id, jour de première vue) {:?} ; dans l'eau au jour 60 : {alive_wet}", first.len(), born_wet.len(), born_wet);
        }
    }
}

#[cfg(test)]
mod fusion_par_cases {
    use super::{GROUP_CONTACT_TILES, MergeView, Species, merge_plan};
    use cairn_core::{Pcg32, Portable};

    /// La référence : le même appariement glouton, en comparant toutes les paires.
    fn toutes_les_paires(herds: &[MergeView]) -> Vec<(usize, usize)> {
        let r = GROUP_CONTACT_TILES;
        let mut order: Vec<usize> = (0..herds.len()).collect();
        order.sort_by_key(|&i| herds[i].0);
        let mut taken = vec![false; herds.len()];
        let mut plan = Vec::new();
        for &i in &order {
            let (id_i, pos_i, pop_i, sp_i, wild_i) = herds[i];
            if taken[i] || !wild_i {
                continue;
            }
            let mut best: Option<(f64, u64, usize)> = None;
            for (j, &(id_j, pos_j, _, sp_j, wild_j)) in herds.iter().enumerate() {
                if j == i || taken[j] || !wild_j || sp_j != sp_i {
                    continue;
                }
                let d2 = (pos_i.0 - pos_j.0).powi_p(2) + (pos_i.1 - pos_j.1).powi_p(2);
                if d2 < r * r && best.is_none_or(|(bd, bid, _)| d2 < bd || (d2 == bd && id_j < bid)) {
                    best = Some((d2, id_j, j));
                }
            }
            if let Some((_, id_j, j)) = best {
                taken[i] = true;
                taken[j] = true;
                let pop_j = herds[j].2;
                plan.push(if pop_i > pop_j || (pop_i == pop_j && id_i < id_j) { (i, j) } else { (j, i) });
            }
        }
        plan
    }

    /// Le plan par cases est celui de toutes les paires : positions sur une grille de pas
    /// 40 tuiles (ex æquo de distance, bords de cases, coordonnées négatives), effectifs
    /// tirés parmi trois (ex æquo d'effectif), identifiants mêlés, un sur cinq non sauvage,
    /// deux espèces.
    #[test]
    fn le_plan_par_cases_est_celui_de_toutes_les_paires() {
        for seed in 0..200u64 {
            let mut rng = Pcg32::new(seed, 7);
            let n = 20 + (rng.next_u32() % 300) as usize;
            let mut ids: Vec<u64> = (0..n as u64).map(|k| k * 3 + 1).collect();
            for k in (1..n).rev() {
                ids.swap(k, (rng.next_u32() as usize) % (k + 1));
            }
            let herds: Vec<MergeView> = ids
                .iter()
                .map(|&id| {
                    let x = f64::from(rng.next_u32() % 30) * 40.0 - 600.0;
                    let y = f64::from(rng.next_u32() % 30) * 40.0 - 600.0;
                    let pop = [3.0f32, 5.0, 8.0][(rng.next_u32() % 3) as usize];
                    let sp = if rng.next_u32().is_multiple_of(2) { Species::Deer } else { Species::Aurochs };
                    (id, (x, y), pop, sp, !rng.next_u32().is_multiple_of(5))
                })
                .collect();
            let plan = merge_plan(&herds);
            assert!(!plan.is_empty(), "seed {seed} : aucun appariement, le test ne dit rien");
            assert_eq!(plan, toutes_les_paires(&herds), "seed {seed}");
        }
    }
}

#[cfg(test)]
mod pistes_triees {
    use super::{FaunaId, Herd, HerdTrails, Species, TRAIL_HOURS, Trail, lay_trails};
    use crate::Position;
    use cairn_core::Pcg32;

    /// La référence : l'arbre consulté troupeau par troupeau (avant VOA-3).
    fn reference(fauna: &hecs::World, trails: &mut std::collections::BTreeMap<u64, Trail>, tick: u64) {
        let mut alive = std::collections::BTreeSet::new();
        for (_, (id, herd, pos)) in fauna.query::<(&FaunaId, &Herd, &Position)>().iter() {
            if herd.anchor.is_some() {
                continue;
            }
            alive.insert(id.0);
            let t = trails.entry(id.0).or_default();
            t.push_back(((pos.x, pos.y), tick));
            while t.front().is_some_and(|(_, at)| tick.saturating_sub(*at) >= TRAIL_HOURS) {
                t.pop_front();
            }
        }
        trails.retain(|id, _| alive.contains(id));
    }

    /// Sur 150 heures de naissances, de morts (les places de `hecs` se réutilisent : l'ordre
    /// d'itération n'est plus celui des identifiants), de déplacements et de troupeaux
    /// apprivoisés, les pistes triées sont celles de l'arbre, piste par piste et dans l'ordre.
    #[test]
    fn les_pistes_triees_sont_celles_de_l_arbre() {
        let mut rng = Pcg32::new(11, 3);
        let mut fauna = hecs::World::new();
        let mut next_id = 0u64;
        let mut ours: HerdTrails = Vec::new();
        let mut theirs = std::collections::BTreeMap::new();
        for tick in 0..150u64 {
            for _ in 0..(rng.next_u32() % 6) {
                let mut h = Herd::new(5.0, Species::Deer);
                if rng.next_u32().is_multiple_of(7) {
                    h.anchor = Some((0.0, 0.0));
                }
                let p = Position { x: f64::from(rng.next_u32() % 1000), y: f64::from(rng.next_u32() % 1000) };
                fauna.spawn((FaunaId(next_id), h, p));
                next_id += 1;
            }
            let all: Vec<hecs::Entity> = fauna.iter().map(|e| e.entity()).collect();
            for e in all {
                match rng.next_u32() % 40 {
                    0 => {
                        let _ = fauna.despawn(e);
                    }
                    1..=8 => {
                        if let Ok(mut p) = fauna.get::<&mut Position>(e) {
                            p.x += 7.0;
                        }
                    }
                    _ => {}
                }
            }
            lay_trails(&fauna, &mut ours, tick);
            reference(&fauna, &mut theirs, tick);
            let theirs_v: HerdTrails = theirs.iter().map(|(k, v)| (*k, v.clone())).collect();
            assert_eq!(ours, theirs_v, "heure {tick}");
        }
        assert!(ours.len() > 20, "{} pistes : le test ne dit rien", ours.len());
        assert!(ours.iter().any(|(_, t)| t.len() == TRAIL_HOURS as usize), "aucune piste pleine");
    }
}

#[cfg(test)]
mod index_par_cases {
    use super::CellIndex;
    use cairn_core::Pcg32;

    /// `around` rend tous les points à moins de `r` (bord compris), chacun une fois :
    /// points tirés sur une grille de pas r/4 (bords de cases, coordonnées négatives).
    #[test]
    fn around_rend_tous_les_points_a_portee() {
        let r = 200.0;
        let mut rng = Pcg32::new(5, 1);
        let pts: Vec<(f64, f64)> = (0..2000)
            .map(|_| (f64::from(rng.next_u32() % 64) * 50.0 - 1600.0, f64::from(rng.next_u32() % 64) * 50.0 - 1600.0))
            .collect();
        let index = CellIndex::new(r, pts.iter().copied());
        for (k, &p) in pts.iter().enumerate().step_by(7) {
            let mut got: Vec<usize> = index.around(p).collect();
            got.sort_unstable();
            let n = got.len();
            got.dedup();
            assert_eq!(n, got.len(), "point {k} : un rang rendu deux fois");
            let want: Vec<usize> = (0..pts.len())
                .filter(|&i| (pts[i].0 - p.0) * (pts[i].0 - p.0) + (pts[i].1 - p.1) * (pts[i].1 - p.1) <= r * r)
                .collect();
            assert!(want.iter().all(|i| got.binary_search(i).is_ok()), "point {k} : un voisin manque");
            assert!(want.len() > 1, "point {k} : aucun voisin, le test ne dit rien");
        }
    }

    /// `pairs_within` rend exactement les paires de deux boucles emboîtées, dans
    /// leur ordre, bord compris (J2-d2 : la lutte des meutes tire au sort dans
    /// cet ordre).
    #[test]
    fn les_paires_sont_celles_des_deux_boucles() {
        let r = 200.0;
        let mut rng = Pcg32::new(11, 1);
        let mut pts: Vec<(f64, f64)> = (0..1200)
            .map(|_| (f64::from(rng.next_u32() % 128) * 50.0 - 3200.0, f64::from(rng.next_u32() % 128) * 50.0 - 3200.0))
            .collect();
        pts.extend((0..800).map(|_| (rng.next_f64() * 6400.0 - 3200.0, rng.next_f64() * 6400.0 - 3200.0)));
        let mut want = Vec::new();
        for i in 0..pts.len() {
            for j in i + 1..pts.len() {
                if cairn_core::geo::distance2(pts[j], pts[i]) <= r * r {
                    want.push((i, j));
                }
            }
        }
        let edge = want.iter().filter(|&&(i, j)| cairn_core::geo::distance2(pts[j], pts[i]) == r * r).count();
        assert!(want.len() > 1000 && edge > 10, "{} paires, {edge} au bord : le test ne dit rien", want.len());
        assert_eq!(super::pairs_within(r, pts.iter().copied()), want);
    }
}
