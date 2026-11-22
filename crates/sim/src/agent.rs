//! L'agent et sa physiologie (BRIEF §3.1) : faim, soif, fatigue, froid,
//! santé, mort. Les autres blocs du brief vivent dans leurs propres modules —
//! traits et démographie dans `demography`, mémoire spatiale dans `memory`,
//! compétences dans `skills` — pour que chacun reste lisible seul.
//!
//! Chaque agent est une entité `hecs` composée de petits **composants** :
//! son identité, sa position, sa physiologie, son comportement. Les systèmes
//! de la boucle requêtent les combinaisons dont ils ont besoin.
//!
//! Toutes les constantes sont **par tick, donc par heure de jeu** — c'est ce
//! qui les rend lisibles : « la soif sature en 24 h », « on meurt en 2 jours
//! de soif maximale ».

use cairn_core::km_to_tiles;

/// Identifiant stable et monotone, indépendant des identifiants internes de
/// `hecs` (qui recyclent les slots). C'est lui qui nourrit les flux RNG par
/// agent — le déterminisme ne doit pas dépendre des détails de l'ECS — et,
/// plus tard, la Chronique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct AgentId(pub u64);

/// Position **continue** en coordonnées de tuiles (1 tuile = 2 m). Continue :
/// à 2 000 tuiles/h de marche, des positions entières feraient des sauts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

impl Position {
    /// La tuile sous les pieds de l'agent.
    pub fn tile(&self) -> (i64, i64) {
        (self.x.floor() as i64, self.y.floor() as i64)
    }

    pub fn distance_tiles(&self, to: (i64, i64)) -> f64 {
        let dx = to.0 as f64 + 0.5 - self.x;
        let dy = to.1 as f64 + 0.5 - self.y;
        (dx * dx + dy * dy).sqrt()
    }
}

/// Vitesse de marche : 4 km/h en terrain sauvage.
pub const WALK_TILES_PER_TICK: f64 = km_to_tiles(4.0);

// — Rythmes physiologiques, par tick (= par heure) —

/// La faim sature en 2 jours sans manger — pour l'adulte de référence ; chaque
/// corps la creuse à sa dépense (`energy`).
pub const HUNGER_PER_TICK: f32 = 1.0 / 48.0;
/// Plancher de la faim par unité de réserves perdues : des réserves vides
/// laissent une faim de 0,5 même repu de l'heure — l'appétit qui pousse à
/// refaire ses réserves après une disette. Choix (forme : la leptine baisse
/// avec la masse grasse et entretient la faim).
pub const HUNGER_FLOOR_PER_DEPLETION: f32 = 0.5;
/// Dépense horaire de l'adulte de référence (2 500 kcal/j) : celle qui creuse
/// la faim de `HUNGER_PER_TICK` à l'échelle 1.
pub const REFERENCE_KCAL_PER_TICK: f32 = 2_500.0 / 24.0;
/// La soif sature en 24 h sans boire.
pub const THIRST_PER_TICK: f32 = 1.0 / 24.0;
/// La fatigue sature après 16 h d'éveil…
pub const FATIGUE_AWAKE_PER_TICK: f32 = 1.0 / 16.0;
/// …et se résorbe en 8 h de sommeil.
pub const FATIGUE_SLEEP_RECOVERY: f32 = 1.0 / 8.0;

/// En dessous de cette température ressentie, le froid mord.
pub const COLD_THRESHOLD_C: f64 = 0.0;
/// Abri comportemental (se blottir à couvert) : gain de température ressentie.
pub const SHELTER_BONUS_C: f64 = 8.0;
/// Abri passif d'un biome forestier (coupe-vent, canopée).
pub const FOREST_BONUS_C: f64 = 4.0;

// — Érosion de la santé quand un besoin est à saturation, par tick —

/// Mort de soif en ~2 jours après saturation (≈ 3 jours sans boire).
pub const DAMAGE_DEHYDRATION: f32 = 1.0 / 48.0;
/// Mort de faim en ~2 semaines après saturation (≈ 16 jours sans manger).
pub const DAMAGE_STARVATION: f32 = 1.0 / 336.0;
/// Mort de froid en ~1 jour de stress thermique maximal.
pub const DAMAGE_HYPOTHERMIA: f32 = 1.0 / 24.0;
/// Mémoire de l'usure, pour la cause d'une mort lente : une semaine.
pub const WORN_HALF_LIFE_DAYS: f32 = 7.0;
const WORN_CAUSES: [DeathCause; 4] = [DeathCause::Dehydration, DeathCause::Starvation, DeathCause::Hypothermia, DeathCause::Disease];

fn worn_index(c: DeathCause) -> Option<usize> {
    WORN_CAUSES.iter().position(|&w| w == c)
}
/// Récupération quand tous les besoins sont contenus : ~10 jours pour
/// remonter de mourant à plein.
pub const HEALTH_REGEN: f32 = 1.0 / 240.0;

/// Ce que l'agent fait de son heure. Posé par l'exécution des tâches, lu par
/// la dérive physiologique (dormir récupère, s'abriter réchauffe).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Activity {
    #[default]
    Idle,
    Walking,
    Eating,
    Drinking,
    Sleeping,
    Sheltering,
    Hunting,
    /// Entretenir un champ : semer, sarcler — le travail agricole qui élève la
    /// biomasse d'une prairie au-dessus de son état sauvage.
    Farming,
    /// En découdre avec une meute de prédateurs — l'affrontement lui-même
    /// (voir `crate::combat`), où l'on blesse et où l'on est blessé.
    Fighting,
}

/// Tâche persistante de moyen terme (BRIEF §4 : on ne re-délibère pas à
/// chaque tick, sinon les agents papillonnent et rien ne s'achève).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Task {
    pub kind: TaskKind,
    /// Tuile visée. Pour les tâches sur place, la tuile courante.
    pub target: (i64, i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TaskKind {
    Drink,
    Forage,
    /// Chasser un troupeau : bien plus nourrissant que la cueillette, mais il
    /// faut rejoindre du gibier qui fuit. Réservé aux adultes.
    Hunt,
    Sleep,
    Shelter,
    Wander,
    /// Un enfant rejoint son parent : la cible est la dernière position
    /// connue du parent — re-visée à chaque délibération, ce qui suffit à le
    /// suivre sans machinerie de cible mobile.
    Follow,
    /// Rejoindre le plus proche congénère quand on est isolé. C'est le drive
    /// « appartenir » réduit à sa plus simple expression : sans lui, une
    /// population sans clans diffuse jusqu'à ce que plus personne ne se
    /// croise — et sans rencontres, ni reproduction ni transmission.
    Socialize,
    /// Marcher vers une cellule jamais visitée : le drive « comprendre »,
    /// réservé aux curieux dont les besoins sont contenus (voir `brain`).
    Explore,
    /// Pister le gibier : marcher vers le dernier troupeau aperçu quand aucun
    /// n'est à vue (D10). Arrivé, on délibère de nouveau — chasser si le
    /// troupeau est là, oublier la piste sinon.
    Track,
    /// Partir en quête de gibier : sans troupeau en vue ni piste fraîche, un
    /// chasseur d'un clan qui a besoin de viande balaie le territoire depuis le
    /// foyer (D10). En route, le premier troupeau aperçu devient une chasse à
    /// la délibération suivante.
    SeekGame,
    /// Se rendre au lieu que la divinité a désigné (BRIEF §6.2, « le Signe »).
    /// Réservé à ceux qui ont assez de ferveur pour se déranger — et c'est tout
    /// ce que le Signe fait : il n'a aucun effet propre, il attire. Ce qui suit
    /// (des peuples qui convergent, se touchent et finissent par se disputer le
    /// lieu) tombe de mécanismes qui existaient déjà.
    Pilgrimage,
    /// Rejoindre le territoire de son clan (voir `crate::social::Clan::home`)
    /// quand on s'en est trop éloigné. La rétroaction qui donne un sens à la
    /// co-résidence : sans elle, la population diffuse sans jamais revenir
    /// (voir le commentaire de module de `social`).
    ReturnToClan,
    /// FB-2 : rejoindre le foyer du clan la nuit et s'y tenir, éveillé, jusqu'au jour.
    StayAtFire,
    /// Puiser dans le stock commun du clan (`crate::social::Clan::stock`)
    /// quand rien de local ne répond à la faim. La cible est le foyer du
    /// clan : le stock se puise sur place, il ne se livre pas.
    EatFromStock,
    /// Rapporter au foyer le surplus d'une chasse (`Carrying`) pour qu'il
    /// rejoigne le stock commun. Symétrique d'`EatFromStock` : le dépôt, comme
    /// le retrait, exige d'être sur place — la viande ne se téléporte pas.
    BringSurplusHome,
    /// Bâtir, au foyer du clan, la structure que le clan désire
    /// (`crate::structures`). Le type est porté par la tâche : un membre
    /// s'engage sur *cette* construction précise. Payée par le stock commun,
    /// exige d'être sur place — un chantier ne se mène pas à distance.
    Build(crate::structures::StructureKind),
    /// Marcher vers l'étape courante d'une expédition (`crate::commerce`) :
    /// l'étain lointain à l'aller, le foyer au retour. Assignée directement par
    /// `sim::step` à un envoyé, hors délibération normale (tant qu'aucun besoin
    /// vital ne presse) — c'est ce qui la fait *résister au rappel du clan* le
    /// temps d'aller au bout de la route.
    Expedition,
    /// Entretenir un champ dans le territoire du clan (agriculture, Phase 5) :
    /// l'agriculteur élève la biomasse de la prairie où il se tient au-dessus de
    /// ce que la nature y met. La récolte passe par la cueillette ordinaire (une
    /// tuile plus riche rend davantage) ; un champ laissé à l'abandon retourne en
    /// friche (l'écologie le ramène vers sa capacité sauvage — §2.4). Réservé à
    /// qui maîtrise l'agriculture.
    Cultivate,
    /// Aller en découdre avec une meute de prédateurs qui rôde près du foyer
    /// (défense de la faune et du troupeau, `crate::combat`). Réservé aux
    /// adultes assez agressifs pour s'y risquer ; l'affrontement peut blesser
    /// ou tuer. La cible est la meute la plus proche, re-visée en chemin (comme
    /// la chasse ordinaire suit son gibier).
    HuntPredator,
    /// Garder le cheptel (domestication, `crate::pastoral`) : un éleveur va
    /// traire/prélever durablement sur un troupeau **apprivoisé** de son
    /// territoire, ce qui alimente le stock commun sans le décimer (le cheptel,
    /// protégé, se refait). Réservé aux adultes au calme, au foyer. La cible est
    /// le troupeau apprivoisé le plus proche, re-visé en chemin (il bouge peu,
    /// étant ancré).
    Herd,
    /// Razzier un clan rival (conflit inter-clans, `crate::combat`) : un
    /// agresseur va en découdre avec un membre d'un clan avec lequel le sien est
    /// **en tension** (mesurée depuis la Phase 4), au corps à corps — les deux
    /// peuvent être blessés ou tués, et un raid réussi razzie le stock du rival.
    /// La cible est le rival hostile le plus proche, re-visé en chemin.
    Raid,
}

/// Le composant « comportement » : la tâche en cours et l'activité de l'heure.
#[derive(Debug, Clone, Copy, Default)]
pub struct Behavior {
    pub task: Option<Task>,
    pub activity: Activity,
    /// La cible vers laquelle la marche vient de buter (eau sans contournement
    /// trouvé) : transmise à la mémoire à la délibération suivante, qui la met
    /// de côté (D11).
    pub stuck_on: Option<(i64, i64)>,
}

/// Surplus de chasse porté vers le foyer du clan, en attente de dépôt
/// (`TaskKind::BringSurplusHome`) — mêmes unités que `Physiology::hunger`.
/// **Perdu si l'agent meurt en chemin**, ou change durablement de priorité
/// sans jamais rentrer : la viande crue livrée à elle-même ne se conserve
/// pas, et rien ne force le retour — c'est juste un candidat de plus parmi
/// d'autres à la délibération (voir `brain::decide`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Carrying(pub f32);

/// Prestige accumulé, à vie — jamais plafonné, jamais relâché (BRIEF §5.1,
/// Phase 4 « le chef »). Un seul déclencheur pour l'instant : ce qu'un agent
/// a effectivement rapporté à son clan (`TaskKind::BringSurplusHome`, même
/// montant que le stock reçoit — voir `sim::execute`). Un compagnon qui a
/// nourri le groupe pendant des années garde son ascendant même le jour où
/// il chasse moins bien qu'un jeune loup : c'est voulu, pas un oubli de
/// décroissance — voir `social::elect_chiefs`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Prestige(pub f32);

/// Blessure accumulée, dans [0, 1] (BRIEF §3.1 « blessures ») — infligée en
/// combattant les prédateurs (`crate::combat`). **Persistante et distincte de
/// la santé** : une plaie handicape (moins de travail, marche plus lente) et
/// se referme lentement, indépendamment des besoins vitaux. À 1, elle est
/// mortelle (la santé tombe alors à zéro, cause `Predation`). Vierge à la
/// naissance, comme les autres composants d'agent.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wound(pub f32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DeathCause {
    Starvation,
    Dehydration,
    Hypothermia,
    /// Sénescence (tirage quotidien de Gompertz, voir `demography`).
    OldAge,
    /// Tué par une meute de prédateurs en la combattant (voir `crate::combat`).
    Predation,
    /// Emporté par une maladie (§6.2, l'intervention « maladie » — et, un
    /// jour, les épidémies naturelles du §3.1).
    Disease,
    /// Foudroyé — la seule mort que le joueur-divinité peut donner (§6.2).
    /// Ambivalence assumée : le même geste qui offre le feu à un peuple peut
    /// le brûler vif.
    Lightning,
    /// Tué par un autre humain lors d'un raid inter-clans (`crate::combat`) :
    /// la tension entre clans voisins qui trouve sa conclusion dans le sang.
    Violence,
}

/// Les besoins vitaux, tous dans [0, 1] : 0 = comblé, 1 = critique.
/// La santé, elle, va de 1 (plein) à 0 (mort).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Physiology {
    pub hunger: f32,
    pub thirst: f32,
    pub fatigue: f32,
    /// Stress thermique accumulé (hypothermie progressive).
    pub cold: f32,
    pub health: f32,
    /// Le besoin qui a rongé la santé en dernier — le futur « cause du
    /// décès » de la Chronique.
    pub last_damage: Option<DeathCause>,
    /// Ce qui a usé la santé ces derniers jours, par cause lente (soif, faim,
    /// froid, maladie ; demi-vie `WORN_HALF_LIFE_DAYS`) : la cause d'une mort
    /// lente est celle qui a le plus usé le corps, pas la morsure de la
    /// dernière heure (2026-10-23 : un corps affamé et transi depuis des jours,
    /// achevé par quelques heures de soif, était compté mort de soif).
    pub worn: [f32; 4],
    /// Points de nourriture par unité de faim : deux jours du besoin de
    /// référence de **ce** corps (`energy::Body::scale`) ; 1 pour l'adulte de
    /// référence. Tenu à jour par la physiologie.
    pub scale: f32,
    /// Dépense de la dernière heure, en kcal (instrument).
    pub burn_kcal: f32,
    /// Réserves (graisse au-dessus de la graisse essentielle), en kcal : la
    /// dépense y puise quand la faim est saturée ; vides, la santé s'érode.
    pub reserves_kcal: f32,
    /// Réserves pleines de ce corps (`energy::Body::reserve_target`), tenu à
    /// jour par la physiologie. 0 : un corps sans réserves (tests).
    pub reserve_target: f32,
    /// SOM-2 : l'horloge et la pression de sommeil (Skeldon 2023), avancées chaque
    /// heure par la physiologie sous la lumière du lieu, l'état veille-sommeil
    /// imposé par l'activité.
    pub clock: crate::circadian::Skeldon,
    /// Le sommeil suit l'horloge (adultes de 12 ans et plus) ; sinon la fatigue
    /// (enfants : pas de source sur leur sommeil). Tenu à jour par la physiologie.
    pub circadian: bool,
    /// FB-2 : le froid de la peau (signal cutané du corps à couches, 0-1), lu par le cerveau
    /// quand la conduite au feu est active ; 0 sinon.
    pub chill: f32,
    /// FB-2 : le froid dont on se souvient d'être sorti du feu la nuit (0-1), appris de
    /// l'expérience ; et le suivi de la sortie en cours (heures depuis, pic ressenti).
    pub exit_chill: f32,
    pub exit_hours: u8,
    pub exit_peak: f32,
}

impl Default for Physiology {
    fn default() -> Self {
        Self {
            hunger: 0.3,
            thirst: 0.3,
            fatigue: 0.2,
            cold: 0.0,
            health: 1.0,
            last_damage: None,
            worn: [0.0; 4],
            scale: 1.0,
            burn_kcal: 0.0,
            reserves_kcal: 0.0,
            reserve_target: 0.0,
            clock: crate::circadian::Skeldon::default(),
            circadian: false,
            chill: 0.0,
            exit_chill: 0.0,
            exit_hours: u8::MAX,
            exit_peak: 0.0,
        }
    }
}

impl Physiology {
    /// La somnolence lue par le cerveau (0-1) : la position de la pression de sommeil
    /// dans la bande de Skeldon pour un adulte (`circadian`), la fatigue pour un enfant.
    pub fn drowsiness(&self) -> f32 {
        if self.circadian { self.clock.sleepiness().clamp(0.0, 1.0) as f32 } else { self.fatigue }
    }

    /// Une heure de dérive passive : les besoins montent, le corps subit la
    /// température **ressentie** `felt_c` (air + abris), la santé s'érode ou
    /// se répare. Pure — c'est ce qui la rend testable sans monde.
    ///
    /// `endurance` est le trait hérité (0–1) : un corps endurant fatigue
    /// moins vite (×0,75 à endurance 1, ×1,25 à endurance 0). `kcal` : la
    /// dépense de l'heure (`energy::Body::hourly_kcal`), qui creuse la faim à
    /// l'échelle de ce corps.
    pub fn drift(&mut self, felt_c: f64, activity: Activity, endurance: f32, kcal: f32) {
        self.burn_kcal = kcal;
        // La faim d'abord ; saturée, la dépense puise dans les réserves.
        let dh = self.hunger_of_kcal(kcal);
        let room = 1.0 - self.hunger;
        if dh <= room {
            self.hunger += dh;
        } else {
            self.hunger = 1.0;
            let over = (dh - room) * self.scale * crate::energy::KCAL_PER_POINT as f32;
            self.reserves_kcal = (self.reserves_kcal - over).max(0.0);
        }
        self.thirst = (self.thirst + THIRST_PER_TICK).min(1.0);

        if activity == Activity::Sleeping {
            self.fatigue = (self.fatigue - FATIGUE_SLEEP_RECOVERY).max(0.0);
        } else {
            let rate = FATIGUE_AWAKE_PER_TICK * (1.25 - 0.5 * endurance);
            self.fatigue = (self.fatigue + rate).min(1.0);
        }

        // Froid : accumulation proportionnelle au déficit (à -20 °C ressenti,
        // saturation en 12 h) ; récupération plus rapide au chaud.
        if felt_c < COLD_THRESHOLD_C {
            let deficit = COLD_THRESHOLD_C - felt_c;
            self.cold = (self.cold + (deficit / 20.0 / 12.0) as f32).min(1.0);
        } else {
            let warmth = (felt_c - COLD_THRESHOLD_C) / 15.0;
            self.cold = (self.cold - (warmth.min(1.0) / 6.0) as f32).max(0.0);
        }

        // Érosion : chaque besoin saturé mord ; on retient le plus mordant
        // comme cause dominante.
        let starving = self.starving();
        let mut worst: Option<(f32, DeathCause)> = None;
        let keep = 0.5f32.powf(1.0 / (WORN_HALF_LIFE_DAYS * 24.0));
        for w in &mut self.worn {
            *w *= keep;
        }
        let mut bite = |damage: f32, cause: DeathCause, worst: &mut Option<(f32, DeathCause)>| {
            self.health -= damage;
            if let Some(i) = worn_index(cause) {
                self.worn[i] += damage;
            }
            if worst.is_none_or(|(w, _)| damage > w) {
                *worst = Some((damage, cause));
            }
        };
        if self.thirst >= 1.0 {
            bite(DAMAGE_DEHYDRATION, DeathCause::Dehydration, &mut worst);
        }
        if starving {
            bite(DAMAGE_STARVATION, DeathCause::Starvation, &mut worst);
        }
        if self.cold >= 1.0 {
            bite(DAMAGE_HYPOTHERMIA, DeathCause::Hypothermia, &mut worst);
        }
        if let Some((_, cause)) = worst {
            self.last_damage = Some(cause);
        } else if self.health > 0.0 && self.hunger < 0.8 && self.thirst < 0.8 && self.cold < 0.8 {
            // `health > 0` : **on ne soigne pas un cadavre**. Sans cette garde,
            // un combattant bien nourri que le combat vient de tuer (santé mise
            // à zéro par `crate::combat`, plaie pleine) se voyait rendre un peu
            // de santé ici même, dans le tick de sa mort — et ne mourait donc
            // jamais. Mesuré : une année de la scène par défaut annonçait des
            // centaines de morts en raids pour **une seule** mort réelle (de
            // soif). La régénération n'a jamais eu vocation à ressusciter ; elle
            // ne concerne que les vivants dont les besoins sont couverts.
            self.health = (self.health + HEALTH_REGEN).min(1.0);
        }
        self.health = self.health.max(0.0);
    }

    /// La faim que représentent `kcal`, à l'échelle de ce corps.
    pub fn hunger_of_kcal(&self, kcal: f32) -> f32 {
        (f64::from(kcal) / (f64::from(self.scale) * crate::energy::KCAL_PER_POINT)) as f32
    }

    /// Un corps bien nourri : réserves pleines pour son âge et son sexe.
    pub fn with_full_reserves(demo: &crate::demography::Demographics, tick: u64) -> Self {
        let age = demo.age_years(tick);
        let body = crate::energy::Body::of(age, demo.sex);
        let target = body.reserve_target(age, demo.sex);
        Self { scale: body.scale(), reserves_kcal: target, reserve_target: target, ..Self::default() }
    }

    /// Le jeûne a vidé les réserves : la faim saturée ronge le corps.
    pub fn starving(&self) -> bool {
        self.hunger >= 1.0 && self.reserves_kcal <= 0.0
    }

    /// Part des réserves perdue (0 : pleines, 1 : vides).
    pub fn depletion(&self) -> f32 {
        if self.reserve_target <= 0.0 { 0.0 } else { (1.0 - self.reserves_kcal / self.reserve_target).clamp(0.0, 1.0) }
    }

    fn reserve_gap_points(&self) -> f32 {
        ((self.reserve_target - self.reserves_kcal).max(0.0) / crate::energy::KCAL_PER_POINT as f32).max(0.0)
    }

    /// Ce que ce corps peut encore manger, en points de nourriture : sa faim
    /// et ce qui manque à ses réserves (on mange davantage après une disette).
    pub fn appetite_points(&self) -> f32 {
        self.hunger * self.scale + self.reserve_gap_points()
    }

    /// Mange jusqu'à `points` de nourriture, au plus son appétit ; renvoie ce
    /// qui a été mangé, en points (la source le perd au même montant).
    /// La faim s'apaise d'abord, mais pas sous un plancher que fixent les
    /// réserves entamées (on reste en appétit après une disette) ; le reste
    /// refait les réserves ; réserves pleines, la faim s'apaise tout à fait.
    pub fn eat_points(&mut self, points: f32) -> f32 {
        let mut left = points.max(0.0);
        let calm = |phys: &mut Self, floor: f32, left: &mut f32| {
            let room = (phys.hunger - floor).max(0.0) * phys.scale;
            let calmed = left.min(room);
            phys.hunger -= calmed / phys.scale;
            *left -= calmed;
        };
        calm(self, HUNGER_FLOOR_PER_DEPLETION * self.depletion(), &mut left);
        let refill = left.min(self.reserve_gap_points());
        self.reserves_kcal += refill * crate::energy::KCAL_PER_POINT as f32;
        left -= refill;
        calm(self, 0.0, &mut left);
        self.hunger = self.hunger.max(0.0);
        points.max(0.0) - left
    }

    /// L'atteinte de l'heure par les besoins saturés, la plus forte : ce
    /// contre quoi une autre cause se compare pour être retenue.
    pub fn need_bite(&self) -> f32 {
        let mut bite: f32 = 0.0;
        if self.thirst >= 1.0 {
            bite = bite.max(DAMAGE_DEHYDRATION);
        }
        if self.starving() {
            bite = bite.max(DAMAGE_STARVATION);
        }
        if self.cold >= 1.0 {
            bite = bite.max(DAMAGE_HYPOTHERMIA);
        }
        bite
    }

    pub fn is_dead(&self) -> bool {
        self.health <= 0.0
    }

    /// La cause d'une mort : une cause soudaine (violence, prédation, foudre,
    /// âge) reste elle-même ; une mort lente revient à ce qui a le plus usé
    /// la santé ces derniers jours.
    pub fn cause_of_death(&self) -> DeathCause {
        match self.last_damage {
            Some(c) if worn_index(c).is_none() => c,
            last => {
                let (i, w) = self.worn.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).expect("quatre causes");
                if *w > 0.0 { WORN_CAUSES[i] } else { last.unwrap_or(DeathCause::Starvation) }
            }
        }
    }

    /// Une atteinte de la maladie (appliquée hors de `drift`).
    pub fn wear_disease(&mut self, damage: f32) {
        self.worn[3] += damage;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Non-régression : **la régénération ne ressuscite pas**.
    ///
    /// Un combattant en pleine forme que le combat vient de tuer (santé mise à
    /// zéro par `crate::combat`) doit rester mort au tick suivant. Sans la garde
    /// `health > 0` de `drift`, la branche de régénération lui rendait un peu de
    /// santé dans le tick même de sa mort : mesuré sur une année de la scène par
    /// défaut, la Chronique annonçait des centaines de morts en raids pour une
    /// seule mort réelle. Aucune plaie mortelle ne tuait jamais.
    #[test]
    fn la_regeneration_ne_ressuscite_pas() {
        // Besoins couverts (< 0,8 partout) : le cas exact qui déclenchait la
        // résurrection — un guerrier nourri, désaltéré et au chaud.
        let mut tue = Physiology {
            hunger: 0.2,
            thirst: 0.2,
            fatigue: 0.3,
            cold: 0.0,
            health: 0.0,
            last_damage: Some(DeathCause::Violence),
            ..Default::default()
        };
        tue.drift(15.0, Activity::Idle, 0.5, REFERENCE_KCAL_PER_TICK);
        assert!(tue.is_dead(), "un mort au combat ne se relève pas (santé {})", tue.health);
        assert_eq!(tue.last_damage, Some(DeathCause::Violence), "la cause reste la violence");

        // Contre-épreuve : un vivant entamé, lui, se soigne bien.
        let mut blesse = Physiology { health: 0.5, ..tue };
        blesse.drift(15.0, Activity::Idle, 0.5, REFERENCE_KCAL_PER_TICK);
        assert!(blesse.health > 0.5, "un vivant aux besoins couverts récupère");
    }

    #[test]
    fn sans_boire_on_meurt_en_trois_jours_environ() {
        let mut p = Physiology { thirst: 0.0, ..Default::default() };
        let mut heures = 0;
        while !p.is_dead() && heures < 24 * 10 {
            // Climat doux, repos : seule la soif tue.
            p.drift(15.0, Activity::Idle, 0.5, REFERENCE_KCAL_PER_TICK);
            p.hunger = 0.5; // nourri de force : isole la soif
            heures += 1;
        }
        assert!(
            (2 * 24..4 * 24).contains(&heures),
            "mort de soif en {heures} h, attendu ~72 h"
        );
        assert_eq!(p.last_damage, Some(DeathCause::Dehydration));
    }

    #[test]
    fn le_froid_extreme_tue_plus_vite_que_la_faim() {
        let mut gele = Physiology::default();
        let mut heures_froid = 0;
        while !gele.is_dead() && heures_froid < 24 * 30 {
            gele.drift(-25.0, Activity::Idle, 0.5, REFERENCE_KCAL_PER_TICK);
            gele.thirst = 0.5;
            gele.hunger = 0.5;
            heures_froid += 1;
        }
        assert!(
            heures_froid < 3 * 24,
            "à -25 °C on doit mourir en moins de 3 jours ({heures_froid} h)"
        );
        assert_eq!(gele.last_damage, Some(DeathCause::Hypothermia));
    }

    #[test]
    fn bien_pourvu_on_recupere() {
        let mut p = Physiology { health: 0.5, ..Default::default() };
        for _ in 0..24 {
            p.drift(15.0, Activity::Idle, 0.5, REFERENCE_KCAL_PER_TICK);
            p.hunger = 0.2;
            p.thirst = 0.2;
        }
        assert!(p.health > 0.5, "la santé doit remonter au calme");
    }

    #[test]
    fn dormir_efface_la_fatigue() {
        let mut p = Physiology { fatigue: 0.9, ..Default::default() };
        for _ in 0..8 {
            p.drift(15.0, Activity::Sleeping, 0.5, REFERENCE_KCAL_PER_TICK);
        }
        assert!(p.fatigue < 0.05);
    }

    #[test]
    fn l_abri_change_la_donne_par_grand_froid() {
        // À -10 °C d'air : à découvert on gèle, à couvert en forêt (+12 °C
        // ressenti) on tient. C'est le critère « s'abritent quand il fait
        // froid » rendu mesurable.
        let felt_expose = -10.0;
        let felt_abrite = -10.0 + SHELTER_BONUS_C + FOREST_BONUS_C;
        let mut expose = Physiology::default();
        let mut abrite = Physiology::default();
        for _ in 0..48 {
            expose.drift(felt_expose, Activity::Idle, 0.5, REFERENCE_KCAL_PER_TICK);
            abrite.drift(felt_abrite, Activity::Sheltering, 0.5, REFERENCE_KCAL_PER_TICK);
        }
        assert!(expose.cold > 0.15, "à découvert le froid s'accumule");
        assert_eq!(abrite.cold, 0.0, "abrité, aucun stress thermique");
    }

    /// Un adulte bien nourri privé de nourriture (mais pas d'eau) tient des
    /// semaines : 30 à 70 jours dans la réalité (grévistes de la faim de
    /// 1981 : 46 à 73 jours). Sans réserves, il mourait en ~16 jours.
    #[test]
    fn un_jeune_total_dure_des_semaines() {
        let demo = crate::demography::Demographics {
            sex: crate::demography::Sex::Female,
            born_tick: -(30 * cairn_core::TICKS_PER_YEAR as i64),
            pregnancy: None,
        };
        let mut p = Physiology::with_full_reserves(&demo, 0);
        let body = crate::energy::Body::of(30.0, crate::demography::Sex::Female);
        let mut hours = 0u32;
        while !p.is_dead() && hours < 24 * 200 {
            p.thirst = 0.0;
            p.drift(20.0, Activity::Idle, 0.5, body.hourly_kcal(Activity::Idle, 20.0, 0.0, 0.0));
            hours += 1;
        }
        let days = hours / 24;
        assert!((25..=90).contains(&days), "mort de faim après {days} jours");
        assert_eq!(p.last_damage, Some(DeathCause::Starvation));
    }

    /// Manger après une disette apaise la faim jusqu'au plancher des réserves,
    /// refait les réserves, puis apaise le reste.
    #[test]
    fn manger_refait_les_reserves() {
        // Réserves entamées de moitié : plancher de faim 0,25.
        let mut p = Physiology { hunger: 0.9, reserves_kcal: 5_000.0, reserve_target: 10_000.0, ..Default::default() };
        let eaten = p.eat_points(0.65 + 0.5);
        assert!((p.hunger - 0.25).abs() < 1e-4, "faim au plancher : {}", p.hunger);
        assert!((p.reserves_kcal - 7_500.0).abs() < 1.0, "réserves en partie refaites : {}", p.reserves_kcal);
        assert!((eaten - 1.15).abs() < 1e-4);
        // Assez pour tout : réserves pleines, faim nulle.
        p.eat_points(10.0);
        assert!(p.hunger == 0.0 && (p.reserves_kcal - 10_000.0).abs() < 1.0);
    }

    /// Un corps affamé depuis dix jours, achevé par une journée de soif, meurt
    /// de faim : la cause d'une mort lente est ce qui l'a usé, pas la morsure de
    /// la dernière heure (que l'ancienne règle, `last_damage`, retenait).
    #[test]
    fn la_cause_d_une_mort_lente_est_ce_qui_a_use_le_corps() {
        let mut p = Physiology { hunger: 1.0, thirst: 0.0, reserves_kcal: 0.0, ..Physiology::default() };
        for _ in 0..(10 * 24) {
            p.drift(20.0, Activity::Idle, 0.5, 0.0);
            p.thirst = 0.0; // on boit
        }
        assert!(p.health < 0.4, "dix jours de jeûne usent la santé : {}", p.health);
        while !p.is_dead() {
            p.drift(20.0, Activity::Idle, 0.5, 0.0); // plus d'eau
        }
        assert_eq!(p.last_damage, Some(DeathCause::Dehydration), "la dernière morsure est la soif");
        assert_eq!(p.cause_of_death(), DeathCause::Starvation, "mais c'est la faim qui l'a usé");
        let mut q = Physiology { thirst: 1.0, ..Physiology::default() };
        while !q.is_dead() {
            q.drift(20.0, Activity::Idle, 0.5, 0.0);
            q.hunger = 0.0;
        }
        assert_eq!(q.cause_of_death(), DeathCause::Dehydration, "un corps nourri sans eau meurt de soif");
    }
}
