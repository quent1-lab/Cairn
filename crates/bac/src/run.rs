//! Une run de J1 (`J1-code.md` §2 quater) : une bande de 25 adultes, sans démographie, dans un milieu,
//! pendant un nombre de jours, qui essaie des gestes sur ce qui est à sa portée, observe, croit,
//! garde, montre et raconte. Le même harnais fait tourner le modèle et ses témoins ; ils ne diffèrent
//! que par le choix de l'essai ([`Mode`]).
//!
//! Simplifications de la v1, écrites ici et dans `J1-code.md` :
//! - la matière brute du milieu est à portée chaque jour, neuve (rencontrée à nouveau) ; chaque rognon
//!   a son talon, tiré ce jour-là (v2a, pas A) ;
//! - un objet obtenu n'est gardé que s'il améliore un besoin de celui qui l'a fait, et chacun ne
//!   porte que son meilleur objet par besoin (quatre au plus) ; le reste est un déchet ;
//! - un feu naturel (L9, sur l'aire de la bande) n'est à portée que le jour de son départ : la v1 n'a
//!   ni entretien ni transport du feu par la bande.

use std::collections::{BTreeMap, HashMap};

use cairn_matiere::gestes::{Geste, Reglages, Visee, physique_visee};
use cairn_matiere::lois::l5_main::{FORCE_MAIN_FEMME_N, FORCE_MAIN_HOMME_N};
use cairn_matiere::lois::l9_foudre::{DENSITE_FOUDRE_PALOUSE, departs_par_an};
use cairn_matiere::{Materiau, Objet};

use crate::atteignable::{BESOINS, Besoin, mesures_pour};
use crate::milieux::{Milieu, est_roche, objets_bruts};
use crate::signature::{Signature, WEBER, cran, signature, talon_percu};
use crate::tirage::{Usage, normal, u};

/// Le choix de l'essai : le modèle, ou un témoin (`J1-nuls.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Modele,
    /// Le nul au hasard, run n°i (0 à 19).
    Hasard(u64),
    /// Le nul au hasard restreint aux gestes qui ont une loi en v1 (frapper, chauffer), run n°i :
    /// rapporté à côté de N-H, pour voir ce que C1b doit aux gestes sans effet (débat des seuils).
    HasardRestreint(u64),
    /// Le nul glouton, run n°i (`J1-nuls.md` §3).
    Glouton(u64),
    /// La physique neutre : aucun geste ne change rien.
    Neutre,
}

/// Les gestes qui ont une loi en v1 (`J1-registre.md` §3).
pub const GESTES_AVEC_LOI: [bool; 5] = [true, false, true, false, false];

/// Le choix de N-H (`J1-nuls.md` §2) : un geste parmi les applicables et permis, puis ses opérandes,
/// uniformément. `ux(k)` rend les tirages du choix.
pub fn choix_hasard(n: usize, permis: [bool; 5], ux: impl Fn(u64) -> f64) -> (Geste, Vec<usize>) {
    let tailles = par_geste(n);
    let gestes: Vec<usize> = (0..5).filter(|k| tailles[*k] > 0 && permis[*k]).collect();
    let kg = gestes[tirer(&vec![1.0; gestes.len()], ux(0))];
    let e = ((ux(1) * tailles[kg] as f64) as usize).min(tailles[kg] - 1);
    decoder(n, tailles[..kg].iter().sum::<usize>() + e)
}

/// L'état du nul glouton pour un humain (`J1-nuls.md` §3) : par besoin, son meilleur objet et sa
/// valeur observée, et les essais déjà faits depuis cet objet (avec leur meilleure valeur observée).
#[derive(Debug, Clone, Default)]
struct Glouton {
    meilleur: [Option<(Objet, f64)>; 4],
    essayes: [BTreeMap<SignatureEssai, f64>; 4],
}

/// Les constantes d'une run (le plan des constantes, `J1-nuls.md` §4).
#[derive(Debug, Clone)]
pub struct Constantes {
    pub humains: usize,
    pub jours: u64,
    pub heures_libres_par_jour: f64,
    pub cout_essai_h: f64,
    /// Le gain espéré d'un essai inconnu (sur la mesure d'un besoin).
    pub gain_a_priori: f64,
    /// Confiance d'une observation selon son origine : essai propre, vu, raconté.
    pub confiance: [f64; 3],
    pub seuil_confiance: f64,
    pub p_voir: f64,
    pub fidelite_recit: f64,
    pub aire_km2: f64,
    pub efficacite_allumage: f64,
    pub coups_os: (f64, f64),
    pub rayon_bord_galet_mm: f64,
    /// Pression de vapeur de l'air, Pa (L7).
    pub pa_pa: f64,
    /// Départs de camp par an (v2a, pas B ; Marlowe 2005 : médiane 5,5, moyenne 7,4). **Remplaçant** : à J3,
    /// les départs viendront des déplacements de camp simulés, et ce tirage disparaîtra du bac.
    pub departs_par_an: f64,
    /// La chance qu'un objet porté soit emporté au départ (libre : bouts 0 et 0,5).
    pub part_emportee: f64,
    /// La confiance d'une croyance de chaîne (v2a, pas D) : ce que l'essai suivant, fait sur l'ouvrage,
    /// apprend de l'essai qui l'a produit. Paramètre de cognition, libre (centre 0,5, ×0,5-×2).
    pub confiance_chaine: f64,
    /// Le coup visé (J1 v2b, pas V) ; `None` : la vitesse de L3 tirée au hasard, comme en v2a.
    pub coup_vise: Option<CoupVise>,
    /// La séance (J1 v2b, C1) : un essai de frappe se répète jusqu'au premier éclat ; `None` : un coup
    /// par essai, comme en v2a. Demande le coup visé.
    pub seance: Option<Seance>,
    /// Le coût lu (J1 v2b, C2) : le modèle pèse l'espoir d'un essai par ce qu'il croit qu'il coûte ;
    /// `None` : le coût n'est pas lu, comme en C1. Demande la séance.
    pub cout_lu: Option<CoutLu>,
}

/// Les réglages du coût lu (J1 v2b, C2, `J1-v2b.md` §7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoutLu {
    /// L'équivalent métabolique de la taille, en multiples du métabolisme de base (« légère intensité »,
    /// Mateos et al. 2019 ; voisins d'Ainsworth : 1,5 à 2,5).
    pub met: f64,
}

/// Le métabolisme de base d'un adulte de 60 kg, 18 à 30 ans, W : homme, femme (Schofield, FAO/OMS/UNU
/// 1985 : 15,057 × 60 + 692,2 et 14,818 × 60 + 486,6 kcal/j ; la formule de `cairn_sim::energy`).
pub const METABOLISME_BASE_W: (f64, f64) = (77.33, 66.63);

/// Le rendement mécanique brut du travail des bras (Zinner et al. 2016 : 0,11 ± 0,01) : l'énergie d'un
/// coup coûte au tailleur cette énergie divisée par 0,11.
pub const RENDEMENT_BRAS: f64 = 0.11;

/// Le coût d'un essai, J (C2) : une frappe coûte ses coups (le temps de chacun au MET de la taille,
/// plus l'énergie du coup au rendement des bras) ; les autres gestes, l'heure entière (une chauffe
/// dépasse l'heure ; frotter, humidifier et lier n'ont pas de loi de durée).
pub fn cout_essai_j(c: &Constantes, femme: bool, geste: Geste, coups: u64, energie_coups_j: f64) -> f64 {
    let cl = c.cout_lu.expect("coût lu");
    let s = c.seance.expect("le coût lu demande la séance");
    let p_w = cl.met * if femme { METABOLISME_BASE_W.1 } else { METABOLISME_BASE_W.0 };
    if geste == Geste::Frapper {
        coups as f64 * s.duree_coup_s * p_w + energie_coups_j / RENDEMENT_BRAS
    } else {
        c.cout_essai_h * 3600.0 * p_w
    }
}

/// Les réglages de la séance (J1 v2b, C1, `J1-v2b.md` §6.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seance {
    /// La durée d'un coup, s (non sourcée : bouts 2 et 10 s ; `J1-v2b-pasC.md` §3.4).
    pub duree_coup_s: f64,
}

/// Les réglages du coup visé (J1 v2b, pas V, `J1-v2b.md` §4.4 et §4.6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoupVise {
    /// La dispersion d'un coup à l'autre (CV ; Nonaka 2010 : 0,37 à 0,53).
    pub cv: f64,
    /// Le pas de la montée après un échec (non sourcé : bouts ×1,07, un cran de Weber, et ×1,5).
    pub pas: f64,
    /// L'énergie visée avant tout coup réussi, J (les novices de Nonaka 2010, 10,1 J : une limite écrite).
    pub depart_j: f64,
    pub ecrasement: cairn_matiere::gestes::Ecrasement,
}

/// Ce qu'un humain se rappelle de ses coups sur un même essai de frappe (pas V) : les énergies
/// **visées** des coups qui ont détaché, et l'énergie visée du dernier échec depuis la dernière
/// réussite (la montée ; elle repart de zéro à chaque réussite : pas de cliquet).
#[derive(Debug, Clone, Default)]
pub struct MemoireCoup {
    pub somme_reussites_j: f64,
    pub reussites: u64,
    pub dernier_echec_j: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Origine {
    Propre,
    Vu,
    Raconte,
}

/// La signature d'un essai : le geste et les signatures de ses opérandes (un ou deux).
pub type SignatureEssai = (Geste, Signature, Option<Signature>);

/// Ce qu'un humain croit d'un essai pour un besoin : la valeur observée (moyenne pondérée par la
/// confiance) et la confiance cumulée.
#[derive(Debug, Clone, PartialEq)]
pub struct Croyance {
    pub valeur: f64,
    pub confiance: f64,
    pub origine: Origine,
}

#[derive(Debug, Clone)]
pub struct Humain {
    pub id: u64,
    pub femme: bool,
    /// Ce qu'il porte : son meilleur objet par besoin.
    pub portes: BTreeMap<Besoin, Objet>,
    /// Ses croyances, une liste par besoin (dans l'ordre de `BESOINS`), dans l'ordre où elles sont
    /// nées : c'est elle qu'on parcourt (déterminisme). L'index ne sert qu'à retrouver une croyance,
    /// jamais à parcourir (règle 4 : pas d'itération sur une `HashMap`).
    pub croyances: [Vec<(SignatureEssai, Croyance)>; 4],
    pub index: [HashMap<SignatureEssai, usize>; 4],
    /// Les croyances retenues (confiance au seuil), par besoin : leurs rangs dans `croyances`, en ordre
    /// croissant. Une confiance ne fait que croître : une croyance retenue le reste. Le récit du soir y
    /// tire sa croyance sans parcourir toutes les autres (le même tirage, au bit près).
    pub retenues: [Vec<usize>; 4],
    /// La meilleure mesure observée par besoin, avec ce qu'il a.
    pub meilleur: BTreeMap<Besoin, f64>,
    pub essais: u64,
    pub heures_essai: f64,
    /// Les poids du choix du modèle, tenus à jour entre deux essais (une croyance ne change que les
    /// essais de sa signature) ; `None` pour un témoin, ou à refaire quand les objets à portée changent.
    pub cache: Option<Cache>,
    /// Le gain a priori et le seuil de confiance (`Constantes`), pour tenir le cache à jour.
    pub gain_a_priori: f64,
    pub seuil_confiance: f64,
    /// La mémoire des coups visés, par essai de frappe et par talon perçu (pas V). Jamais parcourue.
    pub coups: BTreeMap<(SignatureEssai, i64), MemoireCoup>,
    /// La somme et le nombre de toutes ses réussites, tous essais confondus (l'a priori d'un essai
    /// jamais réussi), tenus à jour par `retenir_coup`.
    pub coups_somme_j: f64,
    pub coups_reussis: u64,
    /// Ce qu'il croit du coût de chaque essai (C2) : la somme des coûts observés pondérés par la
    /// confiance, et la confiance (essai propre ou vu ; le récit ne dit pas le coût). Jamais parcourue.
    pub couts: HashMap<SignatureEssai, (f64, f64)>,
    /// La somme et le nombre des coûts de ses propres essais : le coût cru d'un essai qu'il n'a ni fait
    /// ni vu faire (décision 2 du pas C).
    pub couts_somme_j: f64,
    pub couts_n: u64,
}

/// L'espoir d'un essai, avec les constantes rangées dans l'humain (pour le cache).
fn c_espoir_cache(h: &Humain, essai: &SignatureEssai, b: Besoin) -> Option<f64> {
    h.cache.as_ref()?;
    let cr = h.index[b as usize].get(essai).map(|i| &h.croyances[b as usize][*i].1);
    Some(match cr {
        Some(cr) if cr.confiance >= h.seuil_confiance => (cr.valeur - h.meilleur[&b]).max(0.0),
        _ => h.gain_a_priori,
    })
}

/// Les poids du choix, par besoin, pour une liste d'objets à portée donnée.
#[derive(Debug, Clone)]
pub struct Cache {
    pub sigs: Vec<Signature>,
    pub poids: [Vec<f64>; 4],
    /// L'inverse du coût cru de chaque essai, dans le même ordre (C2) ; 0 : coût inconnu, l'a priori
    /// s'applique au moment du tirage (il change à chaque essai).
    pub inv_cout: Vec<f64>,
}

impl Humain {
    /// L'énergie qu'il vise pour cet essai de frappe (pas V), lue dans sa seule mémoire : la moyenne
    /// de ses réussites sur cet essai ; un essai jamais réussi, la moyenne de toutes ses réussites, ou
    /// `depart_j` s'il n'a jamais rien détaché ; après un échec, au moins `pas` fois l'échec.
    pub fn energie_visee(&self, essai: &(SignatureEssai, i64), cv: &CoupVise) -> f64 {
        let m = self.coups.get(essai);
        let base = match m.filter(|m| m.reussites > 0) {
            Some(m) => m.somme_reussites_j / m.reussites as f64,
            None if self.coups_reussis > 0 => self.coups_somme_j / self.coups_reussis as f64,
            None => cv.depart_j,
        };
        match m.and_then(|m| m.dernier_echec_j) {
            Some(e) => base.max(e * cv.pas),
            None => base,
        }
    }

    /// Retient un coup visé : une réussite entre dans la moyenne et efface la montée ; un échec devient
    /// le dernier échec. Un talon écrasé se voit : le coup était trop fort, et il entre dans la moyenne
    /// un pas plus bas (le prix d'un coup trop fort, L13, n'agit que si le tailleur le voit).
    pub fn retenir_coup(&mut self, essai: (SignatureEssai, i64), visee_j: f64, detache: bool, ecrase: bool, pas: f64) {
        let m = self.coups.entry(essai).or_default();
        let visee_j = if ecrase { visee_j / pas } else { visee_j };
        if detache {
            m.somme_reussites_j += visee_j;
            m.reussites += 1;
            m.dernier_echec_j = None;
            self.coups_somme_j += visee_j;
            self.coups_reussis += 1;
        } else {
            m.dernier_echec_j = Some(visee_j);
        }
    }

    fn force_main(&self) -> f64 {
        if self.femme { FORCE_MAIN_FEMME_N } else { FORCE_MAIN_HOMME_N }
    }

    /// Le manque d'un besoin : 1 − la meilleure mesure qu'il a, borné à [0, 1].
    pub fn manque(&self, b: Besoin) -> f64 {
        (1.0 - self.meilleur[&b]).clamp(0.0, 1.0)
    }

    /// L'espoir d'un essai pour un besoin : le gain attendu sur le meilleur actuel ; sans croyance
    /// retenue, le gain espéré a priori.
    pub fn espoir(&self, essai: &SignatureEssai, b: Besoin, c: &Constantes) -> f64 {
        match self.index[b as usize].get(essai).map(|i| &self.croyances[b as usize][*i].1) {
            Some(cr) if cr.confiance >= c.seuil_confiance => (cr.valeur - self.meilleur[&b]).max(0.0),
            _ => c.gain_a_priori,
        }
    }

    fn croire(&mut self, essai: &SignatureEssai, b: Besoin, valeur: f64, confiance: f64, origine: Origine) {
        let kb = b as usize;
        let i = *self.index[kb].entry(*essai).or_insert_with(|| {
            self.croyances[kb].push((*essai, Croyance { valeur, confiance: 0.0, origine }));
            self.croyances[kb].len() - 1
        });
        let e = &mut self.croyances[kb][i].1;
        let avant = e.confiance >= self.seuil_confiance;
        let total = e.confiance + confiance;
        e.valeur = (e.valeur * e.confiance + valeur * confiance) / total;
        e.confiance = total;
        e.origine = e.origine.min(origine);
        if !avant && total >= self.seuil_confiance {
            let r = &mut self.retenues[kb];
            let rang = r.partition_point(|&x| x < i);
            r.insert(rang, i);
        }
        self.maj_cache(essai, b, c_espoir_cache(self, essai, b));
    }

    /// Met à jour les poids des essais de cette signature, pour ce besoin.
    fn maj_cache(&mut self, essai: &SignatureEssai, b: Besoin, espoir: Option<f64>) {
        let (Some(cache), Some(espoir)) = (self.cache.as_mut(), espoir) else { return };
        let (base, rangs) = rangs(&cache.sigs, essai);
        for r in rangs {
            cache.poids[b as usize][r] = base * espoir;
        }
    }

    /// Le coût cru d'un essai qu'il a fait ou vu faire (C2).
    pub fn cout_cru(&self, essai: &SignatureEssai) -> Option<f64> {
        self.couts.get(essai).map(|(s, w)| s / w)
    }

    /// Le coût cru d'un essai qu'il n'a ni fait ni vu faire : la moyenne des coûts de ses essais ; avant
    /// tout essai, l'heure d'un geste sans coup (décision 2 du pas C).
    pub fn cout_a_priori(&self, c: &Constantes) -> f64 {
        if self.couts_n > 0 { self.couts_somme_j / self.couts_n as f64 } else { cout_essai_j(c, self.femme, Geste::Chauffer, 0, 0.0) }
    }

    /// Retient le coût observé d'un essai, avec la confiance de son origine ; un essai propre entre
    /// aussi dans l'a priori.
    pub fn retenir_cout(&mut self, essai: &SignatureEssai, cout_j: f64, confiance: f64, propre: bool) {
        let e = self.couts.entry(*essai).or_insert((0.0, 0.0));
        e.0 += cout_j * confiance;
        e.1 += confiance;
        let inv = e.1 / e.0;
        if propre {
            self.couts_somme_j += cout_j;
            self.couts_n += 1;
        }
        if let Some(cache) = self.cache.as_mut() {
            for r in rangs(&cache.sigs, essai).1 {
                cache.inv_cout[r] = inv;
            }
        }
    }
}

/// Les rangs, dans l'ordre de [`decoder`], des essais de cette signature parmi les objets de
/// signatures `sigs`, et leur poids de base sous N-H.
fn rangs(sigs: &[Signature], essai: &SignatureEssai) -> (f64, Vec<usize>) {
    let n = sigs.len();
    let tailles = par_geste(n);
    let n_gestes = tailles.iter().filter(|m| **m > 0).count() as f64;
    let (g, s0, s1) = essai;
    let k = Geste::TOUS.iter().position(|x| x == g).expect("geste de G");
    let debut: usize = tailles[..k].iter().sum();
    let mut r = Vec::new();
    for i in (0..n).filter(|i| sigs[*i] == *s0) {
        match s1 {
            None => r.push(debut + i),
            Some(s1) => {
                for j in (0..n).filter(|j| *j != i && sigs[*j] == *s1) {
                    r.push(debut + i * (n - 1) + if j < i { j } else { j - 1 });
                }
            }
        }
    }
    (1.0 / (n_gestes * tailles[k] as f64), r)
}

/// Une découverte vue par le harnais (sur la valeur vraie).
#[derive(Debug, Clone, PartialEq)]
pub struct Decouverte {
    pub besoin: Besoin,
    pub jour: u64,
    pub humain: u64,
    /// Le rang de l'essai dans la bande, quand elle est née.
    pub essai_bande: u64,
    pub valeur: f64,
    /// Le geste et les matériaux des opérandes de l'essai qui l'a faite (pour les fiches du classeur).
    pub geste: Geste,
    pub matieres: Vec<cairn_matiere::MatId>,
    /// La plus haute température subie par l'objet, °C (la moitié scellée en a besoin).
    pub chauffe_max_c: f64,
}

/// Le relevé de la taille d'une roche, pour C8a (`J1.md` §3.3) : rien de ce qui est ici n'est lu par
/// le modèle ni par les témoins.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Taille {
    /// Les coups portés sur un bloc de cette roche avec un percuteur de pierre d'au moins
    /// [`PERCUTEUR_LOURD_KG`], et ceux qui ont détaché un éclat.
    pub coups_lourds: u64,
    pub eclats_lourds: u64,
    /// Les mêmes, avec un percuteur de pierre plus léger (galet léger, éclat).
    pub coups_legers: u64,
    pub eclats_legers: u64,
    /// Le premier éclat de cette roche gardé par quelqu'un : (jour, rang de l'essai dans la bande).
    pub premier_garde: Option<(u64, u64)>,
    /// Les éclats de cette roche gardés (chaque fois qu'un humain en garde un pour un besoin).
    pub gardes: u64,
    /// Les éclats de cette roche portés à la fin (humains × besoins).
    pub portes_fin: u64,
    /// Coups visés (pas V) : plafonnés à 9 m/s, et talons écrasés.
    pub plafonnes: u64,
    pub ecrases: u64,
    /// L'énergie des coups visés qui ont détaché, par tranche de 1 J (la dernière : 31 J et plus).
    pub energies_detache: [u64; 32],
    /// Les coups portés avec un éclat pris comme percuteur (tous légers ou presque), et ceux qui ont
    /// détaché (`J1-v2b.md` §5.2).
    pub coups_eclat: u64,
    pub eclats_eclat: u64,
    /// Les essais (séances, ou coups sans séance) sur un bloc de cette roche, au percuteur lourd et au
    /// léger : la grandeur du choix se lit en essais (`J1-v2b.md` §5).
    pub essais_lourds: u64,
    pub essais_legers: u64,
    /// Les essais du modèle tirés sur une croyance retenue (l'espoir lu), et non sur l'a priori :
    /// là seulement un coût lu peut peser autrement que sur tous les essais neufs à la fois (C2).
    pub essais_crus: u64,
}

/// La masse à partir de laquelle un percuteur de pierre compte pour « à percuteur égal » (C8a, point 3).
pub const PERCUTEUR_LOURD_KG: f64 = 0.3;

/// Les objets nés d'un essai portent un identifiant à partir d'ici ; la matière brute en dessous.
const PREMIER_NE: u64 = 1_000_000;

/// Le relevé de la taille de la roche frappée, si l'essai est un coup de percuteur de pierre sur un
/// bloc à talon (C8a) ; `None` sinon.
fn taille_de<'a>(taille: &'a mut BTreeMap<cairn_matiere::MatId, Taille>, geste: Geste, ops: &[Objet], materiaux: &[Materiau]) -> Option<&'a mut Taille> {
    let frappe_roche = geste == Geste::Frapper && ops.len() > 1 && ops[1].forme.talon.is_some() && materiaux.iter().any(|m| m.id == ops[0].parts[0].0 && est_roche(m));
    frappe_roche.then(|| taille.entry(ops[1].parts[0].0).or_default())
}

/// Relève `n` coups identiques (`n` > 1 : les coups d'une séance qu'on sait sans issue, comptés sans
/// être tirés) d'un essai de frappe, sur les opérandes d'avant le coup.
fn relever_coup(taille: &mut BTreeMap<cairn_matiere::MatId, Taille>, geste: Geste, ops: &[Objet], r: &cairn_matiere::gestes::Resultat, n: u64, materiaux: &[Materiau]) {
    let Some(t) = taille_de(taille, geste, ops, materiaux) else { return };
    let eclat = u64::from(!r.nouveaux.is_empty());
    if let Some(k) = r.coup {
        t.plafonnes += n * u64::from(k.plafonne);
        t.ecrases += u64::from(k.ecrase);
        if eclat == 1 {
            t.energies_detache[(k.energie_j as usize).min(31)] += 1;
        }
    }
    if eclat_de(&ops[0], materiaux).is_some() {
        t.coups_eclat += n;
        t.eclats_eclat += eclat;
    }
    if ops[0].masse() >= PERCUTEUR_LOURD_KG {
        t.coups_lourds += n;
        t.eclats_lourds += eclat;
    } else {
        t.coups_legers += n;
        t.eclats_legers += eclat;
    }
}

/// Un essai qui se fait en séance (C1) : frapper une roche à talon ou un os long.
fn est_seance(geste: Geste, ops: &[Objet]) -> bool {
    geste == Geste::Frapper && ops.len() > 1 && (ops[1].forme.talon.is_some() || ops[1].forme.coups_requis.is_some())
}

/// Le nombre de coups d'une séance qui dure tout l'essai.
fn coups_par_seance(c: &Constantes, s: Seance) -> u64 {
    assert!(c.coup_vise.is_some(), "la séance demande le coup visé (sans lui, un coup qui échoue ne dit rien des suivants)");
    ((c.cout_essai_h * 3600.0 / s.duree_coup_s).floor() as u64).max(1)
}

/// Un essai de frappe, en séance (J1 v2b, C1, `J1-v2b.md` §6.1) : le coup se répète, la visée relue
/// dans la mémoire avant chaque coup, jusqu'au premier éclat ou à l'os ouvert, ou jusqu'à `n_max` coups
/// (1 : un coup, sans séance). Un coup **plafonné** qui échoue sur une roche à talon, ou un coup sans
/// issue physique (aucun coup rendu), dit que tous les suivants échouent aussi (l'énergie ne dépasse
/// jamais le plafond, le talon n'a pas changé) : ils sont relevés sans être tirés, et la mémoire ne
/// retient que les coups tirés. `relever` reçoit chaque coup tiré (opérandes d'avant, résultat, nombre
/// de coups qu'il représente). Rend le résultat du dernier coup tiré.
#[allow(clippy::too_many_arguments)]
fn seance(
    geste: Geste,
    ops: &[Objet],
    materiaux: &[Materiau],
    reglages: &Reglages,
    feu: bool,
    c: &Constantes,
    humain: &mut Humain,
    cle: (SignatureEssai, i64),
    n_max: u64,
    up: &mut dyn FnMut() -> f64,
    prochain_id: &mut u64,
    mut relever: impl FnMut(&[Objet], &cairn_matiere::gestes::Resultat, u64),
) -> cairn_matiere::gestes::Resultat {
    let mut cur: Vec<Objet> = ops.to_vec();
    let mut n = 0;
    loop {
        let visee = c.coup_vise.filter(|_| geste == Geste::Frapper && cur.len() > 1 && cur[1].forme.talon.is_some()).map(|cv| Visee {
            energie_j: humain.energie_visee(&cle, &cv),
            cv: cv.cv,
            ecrasement: cv.ecrasement,
        });
        let r = physique_visee(geste, &cur, materiaux, reglages, feu, visee.as_ref(), up, prochain_id);
        if let (Some(vi), Some(k), Some(cv)) = (visee, r.coup, c.coup_vise) {
            humain.retenir_coup(cle, vi.energie_j, !r.nouveaux.is_empty(), k.ecrase, cv.pas);
        }
        n += 1;
        let fini = !r.nouveaux.is_empty() || r.os_ouvert || n >= n_max;
        let sans_issue = !fini && cur[1].forme.talon.is_some() && r.coup.is_none_or(|k| k.plafonne);
        let reste = if sans_issue { n_max - n } else { 0 };
        relever(&cur, &r, 1);
        if reste > 0 {
            relever(&cur, &cairn_matiere::gestes::Resultat { apres: r.apres.clone(), coup: r.coup, ..Default::default() }, reste);
        }
        if fini || sans_issue {
            return r;
        }
        cur = r.apres;
    }
}

/// Un éclat : un objet né d'un essai (seul « frapper » fait naître), d'une roche.
fn eclat_de(o: &Objet, materiaux: &[Materiau]) -> Option<cairn_matiere::MatId> {
    let mat = o.parts[0].0;
    (o.id.0 >= PREMIER_NE && materiaux.iter().any(|m| m.id == mat && est_roche(m))).then_some(mat)
}

/// Ce qu'une run rend.
#[derive(Debug, Clone, PartialEq)]
pub struct Sortie {
    pub essais: u64,
    pub decouvertes: Vec<Decouverte>,
    /// L'aire de S(essais) sur la run : Σ sur les essais du nombre de découvertes déjà faites.
    pub aire: f64,
    pub heures_essai_par_jour: f64,
    pub jours_feu: u64,
    pub hors_domaine: BTreeMap<&'static str, u64>,
    /// Le nombre moyen de croyances d'un humain à la fin.
    pub croyances_par_humain: f64,
    /// Le nombre d'essais de chaque humain, chaque jour (indice jour × humains + humain) : les témoins
    /// le reprennent de la run du modèle (`J1-nuls.md` §2, « même nombre d'essais »).
    pub calendrier: Vec<u8>,
    /// La taille, par roche (C8a).
    pub taille: BTreeMap<cairn_matiere::MatId, Taille>,
    /// Les jours de départ du camp (v2a, pas B).
    pub departs: u64,
    /// Les essais faits sur un ouvrage en main (v2a, pas D).
    pub chaines: u64,
    /// Les objets gardés, nés d'un coup sur un bloc chauffé (chauffer puis tailler ; v2a, pas D).
    pub chauffe_puis_taille: u64,
}

/// Le nombre d'essais applicables à `n` objets, par geste, dans l'ordre de `Geste::TOUS` : un geste
/// à un objet en a `n`, un geste à deux objets `n (n − 1)` (paires ordonnées).
fn par_geste(n: usize) -> [usize; 5] {
    Geste::TOUS.map(|g| if g.arite() == 1 { n } else { n * n.saturating_sub(1) })
}

/// L'essai numéro `k` parmi les applicables à `n` objets : son geste et ses opérandes.
fn decoder(n: usize, mut k: usize) -> (Geste, Vec<usize>) {
    for (g, m) in Geste::TOUS.into_iter().zip(par_geste(n)) {
        if k < m {
            return if g.arite() == 1 {
                (g, vec![k])
            } else {
                let (i, r) = (k / (n - 1), k % (n - 1));
                (g, vec![i, if r < i { r } else { r + 1 }])
            };
        }
        k -= m;
    }
    unreachable!("essai hors de la liste")
}

/// La signature de l'essai `(g, ops)` sur ces objets.
fn signature_essai(g: Geste, sigs: &[Signature], ops: &[usize]) -> SignatureEssai {
    (g, sigs[ops[0]], ops.get(1).map(|j| sigs[*j]))
}

/// Les poids du choix du modèle pour le besoin `b`, dans l'ordre de [`decoder`] : la probabilité de
/// l'essai sous N-H (un geste parmi les applicables, puis ses opérandes), fois l'espoir. Avant toute
/// croyance, le modèle tire donc exactement comme N-H (relecture de la session sim).
fn poids_modele(h: &Humain, sigs: &[Signature], b: Besoin, c: &Constantes) -> Vec<f64> {
    let n = sigs.len();
    let tailles = par_geste(n);
    let n_gestes = tailles.iter().filter(|m| **m > 0).count() as f64;
    let mut poids = Vec::with_capacity(tailles.iter().sum());
    for (k, g) in Geste::TOUS.into_iter().enumerate() {
        if tailles[k] == 0 {
            continue;
        }
        let base = 1.0 / (n_gestes * tailles[k] as f64);
        for e in 0..tailles[k] {
            let ops = if g.arite() == 1 { [e, usize::MAX] } else { let (i, r) = (e / (n - 1), e % (n - 1)); [i, if r < i { r } else { r + 1 }] };
            let essai = (g, sigs[ops[0]], (ops[1] != usize::MAX).then(|| sigs[ops[1]]));
            poids.push(base * h.espoir(&essai, b, c));
        }
    }
    poids
}

/// L'inverse du coût cru de chaque essai, dans l'ordre de [`decoder`] ; 0 pour un coût inconnu (C2).
fn inv_couts(h: &Humain, sigs: &[Signature]) -> Vec<f64> {
    let n = sigs.len();
    let tailles = par_geste(n);
    let mut inv = Vec::with_capacity(tailles.iter().sum());
    for (k, g) in Geste::TOUS.into_iter().enumerate() {
        for e in 0..tailles[k] {
            let ops = if g.arite() == 1 { [e, usize::MAX] } else { let (i, r) = (e / (n - 1), e % (n - 1)); [i, if r < i { r } else { r + 1 }] };
            let essai = (g, sigs[ops[0]], (ops[1] != usize::MAX).then(|| sigs[ops[1]]));
            inv.push(h.cout_cru(&essai).map_or(0.0, |c| 1.0 / c));
        }
    }
    inv
}

/// Le manque de chaque besoin, mis à 0 pour un besoin dont aucun essai à portée n'a plus d'espoir
/// (tous connus, sans gain). Demande le cache des poids à jour.
fn manques_avec_espoir(h: &Humain) -> [f64; 4] {
    let cache = h.cache.as_ref().expect("cache à jour");
    BESOINS.map(|b| if cache.poids[b as usize].iter().any(|p| *p > 0.0) { h.manque(b) } else { 0.0 })
}

/// Tire un indice en proportion des poids (tous nuls : uniforme).
fn tirer(poids: &[f64], x: f64) -> usize {
    tirer_par(poids.len(), |i| poids[i], x)
}

/// Tire un indice parmi `n` en proportion de `w(i)` (tous nuls : uniforme).
fn tirer_par(n: usize, w: impl Fn(usize) -> f64, x: f64) -> usize {
    let total: f64 = (0..n).map(&w).sum();
    if total <= 0.0 {
        return ((x * n as f64) as usize).min(n - 1);
    }
    let mut cible = x * total;
    for i in 0..n {
        let p = w(i);
        if cible < p {
            return i;
        }
        cible -= p;
    }
    n - 1
}

/// Les poids du tirage du modèle pour le besoin `b` (le cache à jour) : le nombre d'essais, et le poids
/// de chacun. Sans le coût lu, les poids du cache ; avec lui (C2), chacun divisé par le coût cru de
/// l'essai, ou par l'a priori pour un essai dont il ne sait pas le coût.
fn poids_du_tirage<'a>(h: &'a Humain, b: Besoin, c: &Constantes) -> (usize, impl Fn(usize) -> f64 + 'a) {
    let cache = h.cache.as_ref().expect("cache à jour");
    let poids = &cache.poids[b as usize];
    let inv_a_priori = c.cout_lu.map(|_| 1.0 / h.cout_a_priori(c));
    (poids.len(), move |i: usize| match inv_a_priori {
        None => poids[i],
        Some(ip) => poids[i] * if cache.inv_cout[i] > 0.0 { cache.inv_cout[i] } else { ip },
    })
}

/// Les objets à portée d'un humain : la matière brute du jour, puis ce qu'il porte (un même objet porté pour
/// deux besoins n'y entre qu'une fois). On compare les objets entiers, pas leurs identifiants : un objet
/// changé (un galet chauffé) garde l'identifiant de la matière brute dont il vient.
fn objets_a_portee(bruts: &[Objet], portes: &BTreeMap<Besoin, Objet>) -> Vec<Objet> {
    let mut a_portee = bruts.to_vec();
    for o in portes.values() {
        if !a_portee.contains(o) {
            a_portee.push(o.clone());
        }
    }
    a_portee
}

/// Un objet est gardé s'il améliore un besoin d'une différence perçue (`J1-code.md` §2 quater, point 5) :
/// la mesure observée dépasse la meilleure d'une fraction de Weber, et elle n'est pas nulle (un objet qui ne
/// vaut rien ne sert aucun besoin, même quand le meilleur vaut 0).
fn ameliore(observe: f64, meilleur: f64) -> bool {
    observe > 0.0 && observe >= meilleur * (1.0 + WEBER)
}

/// C8a : un humain vient de garder `o` ; si c'est un éclat, le relever.
fn garde_eclat(sortie: &mut Sortie, o: &Objet, materiaux: &[Materiau], jour: u64) {
    if let Some(mat) = eclat_de(o, materiaux) {
        let essai = sortie.essais;
        let t = sortie.taille.entry(mat).or_default();
        t.gardes += 1;
        t.premier_garde.get_or_insert((jour, essai));
    }
}

/// Une run.
/// `calendrier` : pour un témoin, le calendrier des essais de la run du modèle sur la même graine ;
/// `None` pour le modèle, dont le temps d'essai émerge de ses manques.
/// La matière brute à portée un jour donné (J1 v2a, pas A ; `J1-v2.md` §4.1) : les mêmes objets chaque
/// jour, mais chaque rognon a son talon, tiré ce jour-là. Le tirage est indexé par le jour ; le jour 0
/// tire les mêmes nombres que la v1.
pub fn bruts_du_jour(graine: u64, jour: u64, milieu: &Milieu, materiaux: &[Materiau], reglages: &Reglages, c: &Constantes) -> Vec<Objet> {
    let mut k = 0u64;
    let mut tire = move || {
        k += 1;
        u(graine, Usage::Monde, 0, 0, jour, k)
    };
    objets_bruts(milieu, materiaux, reglages.talon, c.rayon_bord_galet_mm, c.coups_os, &mut tire)
}

pub fn run(graine: u64, milieu: &Milieu, materiaux: &[Materiau], reglages: &Reglages, c: &Constantes, mode: Mode, calendrier: Option<&[u8]>) -> Sortie {
    let run_id = match mode {
        Mode::Hasard(i) => i + 1,
        Mode::HasardRestreint(i) => 1001 + i,
        Mode::Glouton(i) => 2001 + i,
        Mode::Modele | Mode::Neutre => 0,
    };
    let bruts = bruts_du_jour(graine, 0, milieu, materiaux, reglages, c);
    let mesure = |o: &Objet, force: f64| mesures_pour(o, materiaux, milieu, reglages, force, c.pa_pa);
    // La meilleure valeur vraie d'une matière brute, par besoin (le seuil d'une découverte).
    let mut brute: BTreeMap<Besoin, f64> = BESOINS.iter().map(|b| (*b, 0.0)).collect();
    for o in &bruts {
        for (b, v) in mesure(o, FORCE_MAIN_FEMME_N) {
            let e = brute.get_mut(&b).unwrap();
            *e = e.max(v);
        }
    }
    let mut humains: Vec<Humain> = (0..c.humains as u64)
        .map(|id| {
            let femme = id % 2 == 0;
            let force = if femme { FORCE_MAIN_FEMME_N } else { FORCE_MAIN_HOMME_N };
            let mut meilleur: BTreeMap<Besoin, f64> = BESOINS.iter().map(|b| (*b, 0.0)).collect();
            for o in &bruts {
                for (b, v) in mesure(o, force) {
                    let e = meilleur.get_mut(&b).unwrap();
                    *e = e.max(v);
                }
            }
            Humain { id, femme, portes: BTreeMap::new(), croyances: Default::default(), index: Default::default(), retenues: Default::default(), meilleur, essais: 0, heures_essai: 0.0, cache: None, gain_a_priori: c.gain_a_priori, seuil_confiance: c.seuil_confiance, coups: BTreeMap::new(), coups_somme_j: 0.0, coups_reussis: 0, couts: HashMap::new(), couts_somme_j: 0.0, couts_n: 0 }
        })
        .collect();
    // Le glouton part, pour chaque besoin, de la meilleure matière brute, observée.
    let mut gloutons: Vec<Glouton> = vec![Glouton::default(); humains.len()];
    if let Mode::Glouton(_) = mode {
        for (h, g) in gloutons.iter_mut().enumerate() {
            let force = humains[h].force_main();
            for b in BESOINS {
                let (k_obj, o) = bruts.iter().enumerate().max_by(|(_, x), (_, y)| mesure(x, force)[&b].total_cmp(&mesure(y, force)[&b])).expect("bruts");
                let z = normal(|k| u(graine, Usage::Observation, 0, h as u64, u64::MAX, 1000 * k_obj as u64 + 100 * b as u64 + k));
                g.meilleur[b as usize] = Some((o.clone(), mesure(o, force)[&b] * (1.0 + WEBER * z)));
            }
        }
    }
    // Ce que chacun a sans rien porter : on y redescend en laissant un objet au départ du camp (pas B).
    let meilleur_brut: Vec<BTreeMap<Besoin, f64>> = humains.iter().map(|h| h.meilleur.clone()).collect();
    let gloutons_init = gloutons.clone();
    // L'ouvrage en main de chacun (v2a, pas D) : l'objet qu'a produit son dernier essai sans rien
    // améliorer, et la signature de cet essai ; à portée jusqu'à son essai suivant, un seul à la fois.
    let mut ouvrages: Vec<Option<(Objet, SignatureEssai)>> = vec![None; humains.len()];
    let mut sortie = Sortie { chaines: 0, chauffe_puis_taille: 0, departs: 0, essais: 0, decouvertes: Vec::new(), aire: 0.0, heures_essai_par_jour: 0.0, jours_feu: 0, hors_domaine: BTreeMap::new(), croyances_par_humain: 0.0, calendrier: vec![0; c.jours as usize * c.humains], taille: BTreeMap::new() };
    let mut trouvees: BTreeMap<(Besoin, i64), ()> = BTreeMap::new();
    let departs_par_jour = departs_par_an(c.aire_km2, DENSITE_FOUDRE_PALOUSE, c.efficacite_allumage) / 365.0;
    let creneaux = (c.heures_libres_par_jour / c.cout_essai_h).floor() as u64;
    let mut prochain_id = PREMIER_NE;
    for jour in 0..c.jours {
        let feu = u(graine, Usage::Monde, 0, u64::MAX, jour, 0) < departs_par_jour;
        // Lever le camp (v2a, pas B) : ce jour-là, chacun laisse ce qu'il porte, sauf la part emportée.
        let depart = u(graine, Usage::Monde, 0, u64::MAX - 1, jour, 0) < c.departs_par_an / 365.0;
        if depart {
            sortie.departs += 1;
            // Un objet est emporté ou laissé tout entier, quel que soit le nombre de besoins qu'il sert :
            // le tirage est indexé par l'humain, le jour et l'objet. Les croyances restent (on sait faire).
            let emporte = |h: usize, o: &Objet| u(graine, Usage::Monde, 0, 1_000_000 + h as u64, jour, o.id.0) < c.part_emportee;
            for h in 0..humains.len() {
                // L'ouvrage en main suit la même règle que ce qu'on porte.
                if ouvrages[h].as_ref().is_some_and(|(o, _)| !emporte(h, o)) {
                    ouvrages[h] = None;
                }
                let laisses: Vec<Besoin> = humains[h].portes.iter().filter(|(_, o)| !emporte(h, o)).map(|(b, _)| *b).collect();
                for b in laisses {
                    humains[h].portes.remove(&b);
                    humains[h].meilleur.insert(b, meilleur_brut[h][&b]);
                    humains[h].cache = None;
                }
                for b in BESOINS {
                    let ne = gloutons[h].meilleur[b as usize].as_ref().is_some_and(|(o, _)| o.id.0 >= PREMIER_NE);
                    if ne && !emporte(h, &gloutons[h].meilleur[b as usize].as_ref().expect("porté").0) {
                        gloutons[h].meilleur[b as usize] = gloutons_init[h].meilleur[b as usize].clone();
                    }
                }
            }
        }
        // La matière brute du jour : chaque rognon a son talon (v2a, pas A).
        let bruts_j = if jour == 0 { bruts.clone() } else { bruts_du_jour(graine, jour, milieu, materiaux, reglages, c) };
        sortie.jours_feu += u64::from(feu);
        for h in 0..humains.len() {
            for creneau in 0..creneaux {
                let n_essai = humains[h].essais;
                // Les objets à portée : la matière brute du jour, puis ce qu'il porte.
                let mut a_portee: Vec<Objet> = objets_a_portee(&bruts_j, &humains[h].portes);
                // L'ouvrage se repère par sa place : un objet changé (un rognon chauffé) garde l'identifiant
                // de la matière brute dont il vient, et le même objet peut être aussi porté.
                let i_ouvrage = ouvrages[h].as_ref().map(|(o, _)| {
                    a_portee.push(o.clone());
                    a_portee.len() - 1
                });
                let sigs: Vec<Signature> = a_portee.iter().map(signature).collect();
                // Les poids gardés d'un essai à l'autre (modèle et témoins : la règle du temps en a
                // besoin) ; refaits quand les objets à portée ou le meilleur d'un besoin changent.
                if humains[h].cache.as_ref().is_none_or(|ca| ca.sigs != sigs) {
                    let poids = BESOINS.map(|bb| poids_modele(&humains[h], &sigs, bb, c));
                    let inv_cout = inv_couts(&humains[h], &sigs);
                    humains[h].cache = Some(Cache { sigs: sigs.clone(), poids, inv_cout });
                }
                // On essaie pour un besoin s'il manque **et** s'il reste un essai d'espoir positif
                // (relecture de la session sim) : la probabilité d'essayer dans l'heure est le plus
                // grand manque parmi ces besoins-là. Même règle pour les témoins.
                let manque = manques_avec_espoir(&humains[h]);
                let plus_grand = manque.iter().copied().fold(0.0, f64::max);
                let essaie = match calendrier {
                    // Un témoin essaie autant que le modèle, ce jour-là, cet humain-là.
                    Some(cal) => creneau < u64::from(cal[jour as usize * c.humains + h]),
                    // Le tirage du temps est indexé par le jour et l'heure : un humain qui se repose
                    // ne garde pas le même tirage d'une heure à l'autre.
                    None => u(graine, Usage::Temps, 0, h as u64, jour, creneau) < plus_grand,
                };
                if !essaie {
                    continue; // il se repose
                }
                sortie.calendrier[jour as usize * c.humains + h] += 1;
                let ux = |k: u64| u(graine, Usage::Choix, run_id, h as u64, n_essai, k);
                let n = a_portee.len();
                let mut besoin_tire = None;
                let (geste, idx) = match mode {
                    Mode::Modele | Mode::Neutre => {
                        let b = BESOINS[tirer(&manque, ux(0))];
                        besoin_tire = Some(b);
                        let cache = humains[h].cache.as_ref().expect("cache refait");
                        debug_assert!(cache.poids[b as usize] == poids_modele(&humains[h], &sigs, b, c), "le cache des poids diverge du calcul complet");
                        debug_assert!(cache.inv_cout == inv_couts(&humains[h], &sigs), "le cache des coûts diverge du calcul complet");
                        let (m, w) = poids_du_tirage(&humains[h], b, c);
                        decoder(n, tirer_par(m, w, ux(1)))
                    }
                    Mode::Hasard(_) => choix_hasard(n, [true; 5], ux),
                    Mode::HasardRestreint(_) => choix_hasard(n, GESTES_AVEC_LOI, ux),
                    Mode::Glouton(_) => {
                        // `J1-nuls.md` §3 : les besoins à tour de rôle ; parmi les essais qui touchent
                        // son meilleur objet pour ce besoin, un essai pas encore fait, sinon le meilleur
                        // des essais faits.
                        let b = BESOINS[(humains[h].essais % 4) as usize];
                        let g = &gloutons[h];
                        let (m_obj, _) = g.meilleur[b as usize].as_ref().expect("meilleur initial");
                        // L'objet même s'il est à portée ; sinon la matière brute du jour de même identifiant
                        // (un rognon renouvelé, avec le talon du jour).
                        let im = a_portee.iter().position(|o| o == m_obj).or_else(|| a_portee.iter().position(|o| o.id == m_obj.id)).expect("meilleur à portée");
                        let total: usize = par_geste(n).iter().sum();
                        let candidats: Vec<(Geste, Vec<usize>)> = (0..total).map(|k| decoder(n, k)).filter(|(_, ops)| ops.contains(&im)).collect();
                        let neufs: Vec<&(Geste, Vec<usize>)> =
                            candidats.iter().filter(|(gg, ops)| !g.essayes[b as usize].contains_key(&signature_essai(*gg, &sigs, ops))).collect();
                        if neufs.is_empty() {
                            let valeur = |(gg, ops): &(Geste, Vec<usize>)| g.essayes[b as usize][&signature_essai(*gg, &sigs, ops)];
                            candidats.iter().max_by(|x, y| valeur(x).total_cmp(&valeur(y))).expect("au moins un essai").clone()
                        } else {
                            neufs[tirer(&vec![1.0; neufs.len()], ux(1))].clone()
                        }
                    }
                };
                let ops: Vec<Objet> = idx.iter().map(|i| a_portee[*i].clone()).collect();
                let sig_essai: SignatureEssai = signature_essai(geste, &sigs, &idx);
                // Un essai fait sur l'ouvrage en main : il apprend aussi quelque chose de l'essai qui l'a
                // produit (un pas de remontée, pas plus ; `J1-v2.md` §4.1 D).
                let chaine: Option<SignatureEssai> = ouvrages[h].take().and_then(|(_, s)| i_ouvrage.is_some_and(|io| idx.contains(&io)).then_some(s));
                let bloc_chauffe = geste == Geste::Frapper && ops.len() > 1 && ops[1].etat.chauffe_max_c > 20.0;
                let mut up = { let mut k = 0u64; move || { k += 1; u(graine, Usage::Physique, 0, h as u64, n_essai, k) } };
                // Les coups de l'essai et leur énergie, pour son coût (C2).
                let (mut coups_essai, mut energie_essai_j) = (u64::from(mode == Mode::Neutre), 0.0);
                let res = if mode == Mode::Neutre {
                    cairn_matiere::gestes::Resultat { apres: ops.clone(), ..Default::default() }
                } else {
                    // Le coup visé (pas V) : sur une roche à talon, l'énergie se lit dans sa mémoire.
                    let cle = (sig_essai, ops.get(1).map_or(i64::MIN, talon_percu));
                    let n_max = c.seance.filter(|_| est_seance(geste, &ops)).map_or(1, |s| coups_par_seance(c, s));
                    seance(geste, &ops, materiaux, reglages, feu, c, &mut humains[h], cle, n_max, &mut up, &mut prochain_id, |ops_coup, r, n| {
                        for l in &r.hors_domaine {
                            *sortie.hors_domaine.entry(l).or_insert(0) += n;
                        }
                        relever_coup(&mut sortie.taille, geste, ops_coup, r, n, materiaux);
                        coups_essai += n;
                        energie_essai_j += n as f64 * r.coup.map_or(0.0, |k| k.energie_j);
                    })
                };
                if mode == Mode::Neutre {
                    for l in &res.hors_domaine {
                        *sortie.hors_domaine.entry(l).or_insert(0) += 1;
                    }
                    relever_coup(&mut sortie.taille, geste, &ops, &res, 1, materiaux);
                }
                if let Some(t) = taille_de(&mut sortie.taille, geste, &ops, materiaux) {
                    if ops[0].masse() >= PERCUTEUR_LOURD_KG {
                        t.essais_lourds += 1;
                    } else {
                        t.essais_legers += 1;
                    }
                    let h_ = &humains[h];
                    let cru = besoin_tire.is_some_and(|b| h_.index[b as usize].get(&sig_essai).is_some_and(|i| h_.croyances[b as usize][*i].1.confiance >= c.seuil_confiance));
                    t.essais_crus += u64::from(cru);
                }
                // Le coût lu (C2) : il sait ce que l'essai lui a coûté ; qui le voit faire le sait aussi.
                if c.cout_lu.is_some() && besoin_tire.is_some() {
                    let cout = cout_essai_j(c, humains[h].femme, geste, coups_essai, energie_essai_j);
                    humains[h].retenir_cout(&sig_essai, cout, c.confiance[0], true);
                    for (t, ht) in humains.iter_mut().enumerate() {
                        if t != h && u(graine, Usage::Transmission, 0, t as u64, n_essai, (h as u64) << 8 | 4) < c.p_voir {
                            ht.retenir_cout(&sig_essai, cout, c.confiance[1], false);
                        }
                    }
                }
                humains[h].essais += 1;
                humains[h].heures_essai += c.cout_essai_h;
                sortie.essais += 1;
                // Les objets obtenus : nés, ou changés.
                let obtenus: Vec<Objet> =
                    res.nouveaux.iter().cloned().chain(res.apres.iter().zip(&ops).filter(|(a, b)| a != b).map(|(a, _)| a.clone())).collect();
                let force = humains[h].force_main();
                if let Mode::Glouton(_) = mode {
                    // Le glouton n'a ni croyances ni transmission : il observe le besoin du tour et
                    // garde le meilleur objet.
                    let b = BESOINS[((humains[h].essais - 1) % 4) as usize];
                    let mut meilleur_obs: Option<(f64, usize)> = None;
                    for (k_obj, o) in obtenus.iter().enumerate() {
                        let z = normal(|k| u(graine, Usage::Observation, 0, h as u64, n_essai, 1000 * k_obj as u64 + 100 * b as u64 + k));
                        let observe = mesure(o, force)[&b] * (1.0 + WEBER * z);
                        if meilleur_obs.is_none_or(|(v, _)| observe > v) {
                            meilleur_obs = Some((observe, k_obj));
                        }
                    }
                    let gl = &mut gloutons[h];
                    let e = gl.essayes[b as usize].entry(sig_essai).or_insert(0.0);
                    *e = e.max(meilleur_obs.map_or(0.0, |(v, _)| v));
                    if let Some((v, k_obj)) = meilleur_obs
                        && v > gl.meilleur[b as usize].as_ref().map_or(0.0, |(_, mv)| *mv)
                    {
                        gl.meilleur[b as usize] = Some((obtenus[k_obj].clone(), v));
                        gl.essayes[b as usize].clear();
                        humains[h].portes.insert(b, obtenus[k_obj].clone());
                        garde_eclat(&mut sortie, &obtenus[k_obj], materiaux, jour);
                        sortie.chauffe_puis_taille += u64::from(bloc_chauffe);
                    }
                }
                if chaine.is_some() && !matches!(mode, Mode::Glouton(_)) {
                    sortie.chaines += 1;
                }
                if obtenus.is_empty() && !matches!(mode, Mode::Glouton(_)) {
                    // Rien n'a changé : l'essai est cru sans valeur, pour lui et pour qui l'a vu.
                    for (kb, b) in BESOINS.iter().enumerate() {
                        humains[h].croire(&sig_essai, *b, 0.0, c.confiance[0], Origine::Propre);
                        if let Some(s) = &chaine {
                            humains[h].croire(s, *b, 0.0, c.confiance_chaine, Origine::Propre);
                        }
                        for (t, ht) in humains.iter_mut().enumerate() {
                            if t != h && u(graine, Usage::Transmission, 0, t as u64, n_essai, (h as u64) << 8 | kb as u64) < c.p_voir {
                                ht.croire(&sig_essai, *b, 0.0, c.confiance[1], Origine::Vu);
                            }
                        }
                    }
                }
                let mut garder = Vec::new();
                let glouton = matches!(mode, Mode::Glouton(_));
                for (k_obj, o) in obtenus.iter().enumerate() {
                    let vrai = mesure(o, force);
                    // Le harnais compte les découvertes avec une main de référence (la plus faible),
                    // pour qu'un même objet ne fasse pas deux découvertes selon qui le tient.
                    let reference = mesure(o, FORCE_MAIN_FEMME_N);
                    for (kb, b) in BESOINS.iter().enumerate() {
                        let z = normal(|k| u(graine, Usage::Observation, 0, h as u64, n_essai, 1000 * k_obj as u64 + 100 * kb as u64 + k));
                        let observe = vrai[b] * (1.0 + WEBER * z);
                        if !glouton {
                            humains[h].croire(&sig_essai, *b, observe, c.confiance[0], Origine::Propre);
                            if let Some(s) = &chaine {
                                humains[h].croire(s, *b, observe, c.confiance_chaine, Origine::Propre);
                            }
                            // Les témoins du camp voient faire.
                            for (t, ht) in humains.iter_mut().enumerate() {
                                if t != h && u(graine, Usage::Transmission, 0, t as u64, n_essai, (h as u64) << 8 | kb as u64) < c.p_voir {
                                    ht.croire(&sig_essai, *b, observe, c.confiance[1], Origine::Vu);
                                }
                            }
                        }
                        if !glouton && ameliore(observe, humains[h].meilleur[b]) {
                            humains[h].meilleur.insert(*b, observe);
                            humains[h].cache = None; // les gains attendus de ce besoin changent tous
                            garder.push((*b, k_obj));
                        }
                        // Le harnais compte les découvertes sur la valeur vraie.
                        if reference[b] >= brute[b] * (1.0 + WEBER) && reference[b] > 0.0 && trouvees.insert((*b, cran(reference[b])), ()).is_none() {
                            sortie.decouvertes.push(Decouverte {
                                besoin: *b,
                                jour,
                                humain: h as u64,
                                essai_bande: sortie.essais,
                                valeur: reference[b],
                                geste,
                                matieres: ops.iter().map(|o| o.parts[0].0).collect(),
                                chauffe_max_c: o.etat.chauffe_max_c,
                            });
                        }
                    }
                }
                // Ce qui n'améliore rien reste en main jusqu'à l'essai suivant (pas le glouton, qui ne garde que
                // son meilleur objet par besoin).
                if !glouton && garder.is_empty() {
                    ouvrages[h] = obtenus.first().map(|o| (o.clone(), sig_essai));
                }
                for (b, k_obj) in garder {
                    humains[h].portes.insert(b, obtenus[k_obj].clone());
                    garde_eclat(&mut sortie, &obtenus[k_obj], materiaux, jour);
                    sortie.chauffe_puis_taille += u64::from(bloc_chauffe);
                }
                sortie.aire += sortie.decouvertes.len() as f64;
            }
        }
        // Le soir, chacun raconte une croyance retenue à un membre tiré au hasard (pas le glouton).
        for h in 0..if matches!(mode, Mode::Glouton(_)) { 0 } else { humains.len() } {
            // La k-ième croyance retenue, dans l'ordre des besoins puis de naissance.
            let n: usize = humains[h].retenues.iter().map(Vec::len).sum();
            if n == 0 {
                continue;
            }
            let ur = |k: u64| u(graine, Usage::Transmission, 0, h as u64, jour, 1_000_000 + k);
            let k = ((ur(0) * n as f64) as usize).min(n - 1);
            let (mut kb, mut j) = (0, k);
            while j >= humains[h].retenues[kb].len() {
                j -= humains[h].retenues[kb].len();
                kb += 1;
            }
            let (essai, cr) = humains[h].croyances[kb][humains[h].retenues[kb][j]].clone();
            let besoin = BESOINS[kb];
            let t = tirer(&vec![1.0; humains.len()], ur(1));
            if t != h && ur(2) < c.fidelite_recit {
                humains[t].croire(&essai, besoin, cr.valeur, c.confiance[2], Origine::Raconte);
            }
        }
    }
    for o in humains.iter().flat_map(|h| h.portes.values()) {
        if let Some(mat) = eclat_de(o, materiaux) {
            sortie.taille.entry(mat).or_default().portes_fin += 1;
        }
    }
    let heures: f64 = humains.iter().map(|h| h.heures_essai).sum();
    sortie.heures_essai_par_jour = heures / (humains.len() as f64 * c.jours.max(1) as f64);
    sortie.croyances_par_humain = humains.iter().map(|h| h.croyances.iter().map(Vec::len).sum::<usize>()).sum::<usize>() as f64 / humains.len() as f64;
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::milieux::provisoires;
    use cairn_matiere::catalogue::depart;
    use cairn_matiere::gestes::{Surchauffe, TALON_FAVORABLE};

    fn constantes(jours: u64) -> Constantes {
        Constantes {
            humains: 25,
            jours,
            heures_libres_par_jour: 4.0,
            cout_essai_h: 1.0,
            gain_a_priori: 0.1,
            confiance: [1.0, 0.5, 0.25],
            seuil_confiance: 0.5,
            p_voir: 0.2,
            fidelite_recit: 0.5,
            aire_km2: 210.0,
            efficacite_allumage: 1.0,
            coups_os: (2.0, 6.0),
            rayon_bord_galet_mm: 1.0,
            pa_pa: 0.0,
            departs_par_an: 0.0,
            part_emportee: 1.0,
            confiance_chaine: 0.5,
            coup_vise: None,
            seance: None,
            cout_lu: None,
        }
    }

    fn reglages() -> Reglages {
        Reglages { talon: TALON_FAVORABLE, rayon_eclat_um: 1.0, emousse_um: 5.0, surchauffe: Surchauffe::Bord, e_ref_os_j: 24.9, exposant_talon: 2.0 }
    }

    #[test]
    fn un_essai_qui_vaut_le_meilleur_n_est_pas_prefere_a_un_inconnu() {
        let c = constantes(1);
        let mut h = Humain {
            id: 0,
            femme: true,
            portes: BTreeMap::new(),
            croyances: Default::default(),
            index: Default::default(),
            retenues: Default::default(),
            meilleur: BESOINS.iter().map(|b| (*b, 0.89)).collect(),
            essais: 0,
            heures_essai: 0.0,
            cache: None,
            gain_a_priori: c.gain_a_priori,
            seuil_confiance: c.seuil_confiance,
            coups: BTreeMap::new(),
            coups_somme_j: 0.0,
            coups_reussis: 0,
            couts: HashMap::new(),
            couts_somme_j: 0.0,
            couts_n: 0,
        };
        let z: Signature = (0, 0, 0, 0, false, 0, false);
        let connu: SignatureEssai = (Geste::Frapper, z, Some(z));
        let inconnu: SignatureEssai = (Geste::Lier, z, Some(z));
        h.croire(&connu, Besoin::BriserOs, 0.89, 1.0, Origine::Propre);
        assert!(h.espoir(&connu, Besoin::BriserOs, &c) <= h.espoir(&inconnu, Besoin::BriserOs, &c));
        h.croire(&connu, Besoin::Couper, 3.0, 1.0, Origine::Propre);
        assert!((h.espoir(&connu, Besoin::Couper, &c) - (3.0 - 0.89)).abs() < 1e-12);
    }

    #[test]
    fn les_retenues_sont_les_croyances_au_seuil_dans_l_ordre() {
        // Le récit du soir tire dans `retenues` : elle doit valoir le filtre des croyances au seuil, dans
        // l'ordre de naissance, quel que soit l'ordre où les confiances franchissent le seuil.
        let c = constantes(1);
        let mut h = Humain { id: 0, femme: true, portes: BTreeMap::new(), croyances: Default::default(), index: Default::default(), retenues: Default::default(), meilleur: BESOINS.iter().map(|b| (*b, 0.2)).collect(), essais: 0, heures_essai: 0.0, cache: None, gain_a_priori: c.gain_a_priori, seuil_confiance: c.seuil_confiance, coups: BTreeMap::new(), coups_somme_j: 0.0, coups_reussis: 0, couts: HashMap::new(), couts_somme_j: 0.0, couts_n: 0 };
        let essai = |i: i64| -> SignatureEssai { (Geste::Frapper, (0, i, 0, 0, false, 0, false), None) };
        for pas in 0..400u64 {
            let i = (pas * 37 % 23) as i64;
            let b = BESOINS[(pas % 4) as usize];
            let confiance = [0.25, 0.5, 1.0, 0.1][(pas * 7 % 4) as usize];
            h.croire(&essai(i), b, 1.0, confiance, Origine::Raconte);
            for kb in 0..4 {
                let attendu: Vec<usize> = h.croyances[kb].iter().enumerate().filter(|(_, (_, cr))| cr.confiance >= c.seuil_confiance).map(|(k, _)| k).collect();
                assert_eq!(h.retenues[kb], attendu, "pas {pas}, besoin {kb}");
            }
        }
    }

    #[test]
    fn les_poids_rapides_valent_l_espoir_fois_la_base_de_n_h() {
        let mats = depart();
        let foret = &provisoires()[0];
        let c = constantes(1);
        let mut u0 = || 0.5;
        let objets = objets_bruts(foret, &mats, TALON_FAVORABLE, 1.0, (2.0, 6.0), &mut u0);
        let mut h = Humain { id: 0, femme: true, portes: BTreeMap::new(), croyances: Default::default(), index: Default::default(), retenues: Default::default(), meilleur: BESOINS.iter().map(|b| (*b, 0.2)).collect(), essais: 0, heures_essai: 0.0, cache: None, gain_a_priori: c.gain_a_priori, seuil_confiance: c.seuil_confiance, coups: BTreeMap::new(), coups_somme_j: 0.0, coups_reussis: 0, couts: HashMap::new(), couts_somme_j: 0.0, couts_n: 0 };
        let sigs: Vec<Signature> = objets.iter().map(signature).collect();
        let n = objets.len();
        let total: usize = par_geste(n).iter().sum();
        let sig = |k: usize| -> SignatureEssai { let (g, ops) = decoder(n, k); signature_essai(g, &sigs, &ops) };
        h.croire(&sig(5), Besoin::Couper, 3.0, 1.0, Origine::Propre);
        h.croire(&sig(400), Besoin::Couper, 0.0, 1.0, Origine::Propre);
        let rapides = poids_modele(&h, &sigs, Besoin::Couper, &c);
        assert_eq!(rapides.len(), total);
        for (k, rapide) in rapides.iter().enumerate() {
            let (g, ops) = decoder(n, k);
            // Le décodage est une liste de tous les essais, sans doublon.
            assert!(ops.iter().all(|i| *i < n) && (ops.len() == 1 || ops[0] != ops[1]));
            let attendu = h.espoir(&sig(k), Besoin::Couper, &c) / (5.0 * par_geste(n)[Geste::TOUS.iter().position(|x| *x == g).unwrap()] as f64);
            assert!((rapide - attendu).abs() < 1e-15, "essai {k}");
        }
        let tous: std::collections::BTreeSet<(Geste, Vec<usize>)> = (0..total).map(|k| decoder(n, k)).collect();
        assert_eq!(tous.len(), total);
    }

    #[test]
    fn le_cout_lu_divise_l_espoir_par_le_cout_cru() {
        // C2 (`J1-v2b.md` §7) : deux essais de même espoir, l'un cru deux fois plus coûteux, pèsent dans
        // le rapport 2 ; un essai au coût inconnu pèse sur la moyenne de ses propres essais (le coût vu
        // n'y entre pas) ; avant tout essai, sur l'heure d'un geste sans coup.
        let mats = depart();
        let foret = &provisoires()[0];
        let c = Constantes { coup_vise: Some(CoupVise { cv: 0.53, pas: 1.07, depart_j: 10.1, ecrasement: cairn_matiere::gestes::Ecrasement::Totale }), seance: Some(Seance { duree_coup_s: 10.0 }), cout_lu: Some(CoutLu { met: 2.0 }), ..constantes(1) };
        let mut u0 = || 0.5;
        let objets = objets_bruts(foret, &mats, TALON_FAVORABLE, 1.0, (2.0, 6.0), &mut u0);
        let mut h = Humain { id: 0, femme: true, portes: BTreeMap::new(), croyances: Default::default(), index: Default::default(), retenues: Default::default(), meilleur: BESOINS.iter().map(|b| (*b, 0.2)).collect(), essais: 0, heures_essai: 0.0, cache: None, gain_a_priori: c.gain_a_priori, seuil_confiance: c.seuil_confiance, coups: BTreeMap::new(), coups_somme_j: 0.0, coups_reussis: 0, couts: HashMap::new(), couts_somme_j: 0.0, couts_n: 0 };
        let sigs: Vec<Signature> = objets.iter().map(signature).collect();
        let n = objets.len();
        let sig = |k: usize| -> SignatureEssai { let (g, ops) = decoder(n, k); signature_essai(g, &sigs, &ops) };
        h.cache = Some(Cache { sigs: sigs.clone(), poids: BESOINS.map(|b| poids_modele(&h, &sigs, b, &c)), inv_cout: inv_couts(&h, &sigs) });
        let heure = 3600.0 * 2.0 * METABOLISME_BASE_W.1;
        assert!((h.cout_a_priori(&c) - heure).abs() < 1e-9, "avant tout essai : l'heure");
        let (a, d) = (5, (0..n).find(|k| sig(*k) != sig(5)).unwrap());
        h.croire(&sig(a), Besoin::Couper, 3.0, 1.0, Origine::Propre);
        h.croire(&sig(d), Besoin::Couper, 3.0, 1.0, Origine::Propre);
        h.retenir_cout(&sig(a), 1000.0, 1.0, true);
        h.retenir_cout(&sig(d), 2000.0, 1.0, true);
        // Vu deux fois plus cher : la croyance de l'essai d passe à (2000 + 0,5 × 4000) / 1,5 ; l'a priori
        // reste la moyenne de ses essais à lui.
        h.retenir_cout(&sig(d), 4000.0, 0.5, false);
        assert!((h.cout_cru(&sig(d)).unwrap() - 4000.0 / 1.5).abs() < 1e-9);
        assert!((h.cout_a_priori(&c) - 1500.0).abs() < 1e-9);
        assert!(h.cache.as_ref().unwrap().inv_cout == inv_couts(&h, &sigs), "cache des coûts à jour");
        let (m, w) = poids_du_tirage(&h, Besoin::Couper, &c);
        let poids = &h.cache.as_ref().unwrap().poids[Besoin::Couper as usize];
        let (ra, rd) = (rangs(&sigs, &sig(a)), rangs(&sigs, &sig(d)));
        for i in 0..m {
            let attendu = if ra.1.contains(&i) { poids[i] / 1000.0 } else if rd.1.contains(&i) { poids[i] / (4000.0 / 1.5) } else { poids[i] / 1500.0 };
            assert!((w(i) - attendu).abs() <= 1e-12 * attendu.abs().max(1e-30), "essai {i} : {} au lieu de {attendu}", w(i));
        }
        // Le rapport des poids de deux essais de même espoir et de même base est l'inverse du rapport de
        // leurs coûts crus.
        let (ia, id) = (ra.1[0], rd.1[0]);
        assert!(((w(ia) / poids[ia]) / (w(id) / poids[id]) - 4000.0 / 1.5 / 1000.0).abs() < 1e-9);
        // Sans le coût lu, les poids du cache, au bit près.
        let c0 = Constantes { cout_lu: None, ..c.clone() };
        let (_, w0) = poids_du_tirage(&h, Besoin::Couper, &c0);
        assert!((0..m).all(|i| w0(i).to_bits() == poids[i].to_bits()));
    }

    #[test]
    fn le_cout_d_un_essai_suit_ses_coups_ou_l_heure() {
        let c = Constantes { seance: Some(Seance { duree_coup_s: 10.0 }), cout_lu: Some(CoutLu { met: 2.5 }), ..constantes(1) };
        let p = 2.5 * METABOLISME_BASE_W.0;
        // Une séance qui frappe l'heure entière à 28,3 J le coup : le temps de l'heure, plus l'énergie au
        // rendement des bras ; un coup qui détache : 360 fois moins de temps.
        let echec = cout_essai_j(&c, false, Geste::Frapper, 360, 360.0 * 28.3);
        assert!((echec - (3600.0 * p + 360.0 * 28.3 / 0.11)).abs() < 1e-6);
        let un_coup = cout_essai_j(&c, false, Geste::Frapper, 1, 8.5);
        assert!((un_coup - (10.0 * p + 8.5 / 0.11)).abs() < 1e-9);
        assert!(echec / un_coup > 300.0);
        // Les autres gestes : l'heure, sans coup.
        assert!((cout_essai_j(&c, false, Geste::Chauffer, 0, 0.0) - 3600.0 * p).abs() < 1e-9);
        assert!((cout_essai_j(&c, false, Geste::Frotter, 7, 50.0) - 3600.0 * p).abs() < 1e-9);
    }

    #[test]
    fn le_cas_a_trois_gestes_du_nul_au_hasard() {
        // `J1-nuls.md` §2 : avec trois gestes dont un seul applicable, il est choisi à chaque essai.
        // Restreint à frapper et chauffer, avec un seul objet à portée, seul chauffer s'applique.
        for k in 0..200u64 {
            let ux = |r: u64| u(7, Usage::Choix, 1, 0, k, r);
            assert_eq!(choix_hasard(1, GESTES_AVEC_LOI, ux).0, Geste::Chauffer);
            let (g, ops) = choix_hasard(1, [true; 5], ux);
            assert!(g.arite() == 1 && ops == vec![0], "un seul objet : un geste à un objet");
            assert!(GESTES_AVEC_LOI[Geste::TOUS.iter().position(|x| *x == choix_hasard(5, GESTES_AVEC_LOI, ux).0).unwrap()]);
        }
    }

    #[test]
    fn les_temoins_tournent_au_calendrier_du_modele() {
        let mats = depart();
        let foret = &provisoires()[0];
        let c = constantes(10);
        let modele = run(42, foret, &mats, &reglages(), &c, Mode::Modele, None);
        for mode in [Mode::HasardRestreint(0), Mode::Glouton(0), Mode::Neutre] {
            let t = run(42, foret, &mats, &reglages(), &c, mode, Some(&modele.calendrier));
            assert_eq!(t.calendrier, modele.calendrier, "{mode:?}");
            assert_eq!(t, run(42, foret, &mats, &reglages(), &c, mode, Some(&modele.calendrier)), "{mode:?} déterministe");
            if mode == Mode::Neutre {
                assert!(t.decouvertes.is_empty());
            } else {
                assert!(t.decouvertes.iter().any(|d| d.besoin == Besoin::Couper), "{mode:?} : {:?}", t.decouvertes);
            }
        }
    }

    #[test]
    fn qui_a_tout_essaye_sans_gain_n_essaie_plus() {
        let c = constantes(1);
        let z: Signature = (0, 0, 0, 0, false, 0, false);
        let mut h = Humain {
            id: 0, femme: true, portes: BTreeMap::new(), croyances: Default::default(), index: Default::default(), retenues: Default::default(),
            meilleur: BESOINS.iter().map(|b| (*b, 0.5)).collect(), essais: 0, heures_essai: 0.0, cache: None,
            gain_a_priori: c.gain_a_priori, seuil_confiance: c.seuil_confiance, coups: BTreeMap::new(), coups_somme_j: 0.0, coups_reussis: 0, couts: HashMap::new(), couts_somme_j: 0.0, couts_n: 0,
        };
        let sigs = vec![z, z];
        h.cache = Some(Cache { sigs: sigs.clone(), poids: BESOINS.map(|b| poids_modele(&h, &sigs, b, &c)), inv_cout: inv_couts(&h, &sigs) });
        assert!(manques_avec_espoir(&h).iter().all(|m| (*m - 0.5).abs() < 1e-12), "tout reste à essayer");
        // Tous les essais à portée (les mêmes signatures) sont crus sans valeur, pour tous les besoins.
        for g in Geste::TOUS {
            let e: SignatureEssai = (g, z, if g.arite() == 2 { Some(z) } else { None });
            for b in BESOINS {
                h.croire(&e, b, 0.0, 1.0, Origine::Propre);
            }
        }
        assert_eq!(manques_avec_espoir(&h), [0.0; 4], "plus d'espoir : il n'essaie plus");
    }

    #[test]
    fn le_releve_de_la_taille_compte_les_coups_et_les_eclats_gardes() {
        // C8a : le relevé par roche. En forêt, au talon favorable, les coups lourds sur le silex
        // détachent des éclats (table de vacuité, `J1-code.md` §2 ter) ; des éclats de silex sont gardés,
        // et le premier l'est au plus tard à la fin de la run.
        let mats = depart();
        let foret = &provisoires()[0];
        let s = run(42, foret, &mats, &reglages(), &constantes(10), Mode::Modele, None);
        let silex = s.taille.get(&cairn_matiere::MatId(0)).copied().expect("des coups sur le silex");
        // Depuis la v2a (pas A), un rognon a son talon du jour : un talon épais peut refuser un coup
        // lourd ; la plupart cèdent encore au talon favorable.
        assert!(silex.coups_lourds > 0 && silex.eclats_lourds > 0 && silex.eclats_lourds <= silex.coups_lourds, "{silex:?}");
        assert!(silex.coups_legers >= silex.eclats_legers, "{silex:?}");
        assert!(silex.coups_eclat <= silex.coups_lourds + silex.coups_legers && silex.eclats_eclat <= silex.coups_eclat, "{silex:?}");
        assert!(silex.gardes > 0 && silex.premier_garde.is_some_and(|(j, k)| j < 10 && k <= s.essais), "{silex:?}");
        assert!(silex.portes_fin > 0 && silex.portes_fin <= 25 * 4 && silex.portes_fin <= silex.gardes, "{silex:?}");
        // Aucune autre roche de la forêt n'a de ténacité : aucun éclat d'elle.
        assert!(s.taille.iter().all(|(m, t)| m.0 == 0 || (t.eclats_lourds == 0 && t.eclats_legers == 0 && t.gardes == 0)), "{:?}", s.taille);
    }

    #[test]
    fn chaque_jour_le_rognon_a_son_talon() {
        // J1 v2a, pas A : le talon du rognon de silex se tire chaque jour ; le jour 0 reste celui de la v1.
        let mats = depart();
        let foret = &provisoires()[0];
        let c = constantes(30);
        let talon = |j: u64| {
            let b = bruts_du_jour(42, j, foret, &mats, &reglages(), &c);
            b.iter().find(|o| o.parts[0].0 == cairn_matiere::MatId(0) && o.forme.talon.is_some()).and_then(|o| o.forme.talon).expect("un rognon de silex").epaisseur_mm.to_bits()
        };
        let mut v1 = { let mut k = 0u64; move || { k += 1; u(42, Usage::Monde, 0, 0, 0, k) } };
        let jour0 = objets_bruts(foret, &mats, reglages().talon, c.rayon_bord_galet_mm, c.coups_os, &mut v1);
        assert_eq!(bruts_du_jour(42, 0, foret, &mats, &reglages(), &c), jour0);
        let distincts: std::collections::BTreeSet<u64> = (0..30).map(talon).collect();
        assert!(distincts.len() >= 20, "{} talons distincts sur 30 jours", distincts.len());
    }

    #[test]
    fn la_montee_repart_de_zero_apres_une_reussite() {
        // J1 v2b, pas V : départ à 10,1 J ; un échec fait monter d'un pas ; une réussite efface la
        // montée (pas de cliquet : un vieil échec fort ne pousse plus) ; un essai jamais réussi part de
        // la moyenne de toutes ses réussites.
        let c = constantes(1);
        let cv = CoupVise { cv: 0.53, pas: 1.07, depart_j: 10.1, ecrasement: cairn_matiere::gestes::Ecrasement::Totale };
        let z: Signature = (0, 0, 0, 0, false, 0, false);
        let essai = |t: i64| -> (SignatureEssai, i64) { ((Geste::Frapper, z, Some(z)), t) };
        let mut h = Humain {
            id: 0, femme: true, portes: BTreeMap::new(), croyances: Default::default(), index: Default::default(), retenues: Default::default(),
            meilleur: BESOINS.iter().map(|b| (*b, 0.5)).collect(), essais: 0, heures_essai: 0.0, cache: None,
            gain_a_priori: c.gain_a_priori, seuil_confiance: c.seuil_confiance, coups: BTreeMap::new(), coups_somme_j: 0.0, coups_reussis: 0, couts: HashMap::new(), couts_somme_j: 0.0, couts_n: 0,
        };
        assert_eq!(h.energie_visee(&essai(1), &cv), 10.1);
        h.retenir_coup(essai(1), 20.0, false, false, 1.07);
        assert!((h.energie_visee(&essai(1), &cv) - 21.4).abs() < 1e-9);
        h.retenir_coup(essai(1), 12.0, true, false, 1.07);
        assert_eq!(h.energie_visee(&essai(1), &cv), 12.0);
        h.retenir_coup(essai(1), 8.0, true, false, 1.07);
        assert_eq!(h.energie_visee(&essai(1), &cv), 10.0);
        assert_eq!(h.energie_visee(&essai(2), &cv), 10.0);
        // Un talon écrasé : le coup réussi entre un pas plus bas, la visée descend.
        h.retenir_coup(essai(3), 10.7, true, true, 1.07);
        assert!((h.energie_visee(&essai(3), &cv) - 10.0).abs() < 1e-9);
    }

    #[test]
    fn une_seance_frappe_jusqu_au_premier_eclat_ou_a_la_porte() {
        // J1 v2b, C1 (`J1-v2b.md` §6.1) : un talon favorable au percuteur lourd, un coup et un éclat ;
        // un talon trop épais pour ½ m (9 m/s)², pas d'éclat, les 360 coups de l'heure comptés, la
        // physique tirée jusqu'au premier coup plafonné seulement ; un os long s'ouvre dans la séance.
        let mats = depart();
        let foret = &provisoires()[0];
        let cv = CoupVise { cv: 0.53, pas: 1.07, depart_j: 10.1, ecrasement: cairn_matiere::gestes::Ecrasement::Totale };
        let c = Constantes { coup_vise: Some(cv), seance: Some(Seance { duree_coup_s: 10.0 }), ..constantes(1) };
        let mut v = { let mut k = 0u64; move || { k += 1; u(7, Usage::Monde, 0, 0, 0, k) } };
        let bruts = objets_bruts(foret, &mats, reglages().talon, c.rayon_bord_galet_mm, c.coups_os, &mut v);
        let silex = cairn_matiere::MatId(0);
        let rognon = bruts.iter().find(|o| o.parts[0].0 == silex && o.forme.talon.is_some()).expect("rognon").clone();
        let lourd = bruts.iter().filter(|o| o.parts[0].0 == silex && o.forme.talon.is_none()).max_by(|a, b| a.masse().total_cmp(&b.masse())).expect("galet").clone();
        let os = bruts.iter().find(|o| o.forme.coups_requis.is_some()).expect("os").clone();
        let humain = || Humain {
            id: 0, femme: false, portes: BTreeMap::new(), croyances: Default::default(), index: Default::default(), retenues: Default::default(),
            meilleur: BESOINS.iter().map(|b| (*b, 0.5)).collect(), essais: 0, heures_essai: 0.0, cache: None,
            gain_a_priori: c.gain_a_priori, seuil_confiance: c.seuil_confiance, coups: BTreeMap::new(), coups_somme_j: 0.0, coups_reussis: 0, couts: HashMap::new(), couts_somme_j: 0.0, couts_n: 0,
        };
        let z: Signature = (0, 0, 0, 0, false, 0, false);
        let cle = ((Geste::Frapper, z, Some(z)), 0);
        let n_max = coups_par_seance(&c, c.seance.unwrap());
        assert_eq!(n_max, 360);
        let essai = |cible: &Objet| {
            let ops = vec![lourd.clone(), cible.clone()];
            assert!(est_seance(Geste::Frapper, &ops));
            let mut h = humain();
            let (mut tires, mut coups) = (0u64, 0u64);
            let mut up = { let mut k = 0u64; move || { k += 1; u(7, Usage::Physique, 0, 0, 0, k) } };
            let mut id = PREMIER_NE;
            let r = seance(Geste::Frapper, &ops, &mats, &reglages(), false, &c, &mut h, cle, n_max, &mut up, &mut id, |_, _, n| {
                tires += u64::from(n == 1);
                coups += n;
            });
            (r, tires, coups)
        };
        let mut fin = rognon.clone();
        fin.forme.talon = Some(cairn_matiere::Talon { epaisseur_mm: 5.0, angle_exterieur_deg: 70.0 });
        let (r, tires, coups) = essai(&fin);
        assert_eq!((r.nouveaux.len(), tires, coups), (1, 1, 1));
        let mut epais = rognon.clone();
        epais.forme.talon = Some(cairn_matiere::Talon { epaisseur_mm: 25.0, angle_exterieur_deg: 100.0 });
        let (r, tires, coups) = essai(&epais);
        assert!(r.nouveaux.is_empty() && coups == n_max && tires <= 60, "{tires} coups tirés, {coups} comptés");
        let (r, _, coups) = essai(&os);
        assert!(r.os_ouvert && coups < n_max, "os ouvert : {}, {coups} coups", r.os_ouvert);
        // Le relevé ne compte que la frappe : frotter le même galet sur le même rognon n'est pas un coup.
        let mut taille = BTreeMap::new();
        let ops = vec![lourd.clone(), fin.clone()];
        relever_coup(&mut taille, Geste::Frotter, &ops, &cairn_matiere::gestes::Resultat::default(), 1, &mats);
        assert!(taille.is_empty(), "{taille:?}");
        relever_coup(&mut taille, Geste::Frapper, &ops, &cairn_matiere::gestes::Resultat::default(), 1, &mats);
        assert_eq!(taille[&silex].coups_lourds, 1);
    }

    #[test]
    fn le_talon_se_voit_au_pas_de_weber() {
        // J1 v2b, pas V0 : deux rognons de même matière et de même masse, talons de 5 et 7 mm, se
        // voient différents pour viser, et deux talons à moins d'un cran de Weber non ; la signature
        // des croyances ne les distingue pas.
        let b = bruts_du_jour(42, 0, &provisoires()[0], &depart(), &reglages(), &constantes(1));
        let rognon = b.iter().find(|o| o.forme.talon.is_some()).expect("un rognon").clone();
        let avec = |pd: f64| {
            let mut o = rognon.clone();
            o.forme.talon.as_mut().expect("talon").epaisseur_mm = pd;
            (talon_percu(&o), signature(&o))
        };
        assert_ne!(avec(5.0).0, avec(7.0).0);
        assert_eq!(avec(5.0).0, avec(5.0 * 1.01).0);
        assert_eq!(avec(5.0).1, avec(7.0).1);
    }

    #[test]
    fn lever_le_camp_fait_refaire_et_tout_emporter_ne_change_rien() {
        // J1 v2a, pas B. Tout emporter : la run est celle sans départ, au bit près (hors le compte des
        // départs). Ne rien emporter, en levant le camp chaque mois : on refait ses éclats, donc on en
        // garde bien plus que sans départ.
        let mats = depart();
        let foret = &provisoires()[0];
        let sans = run(42, foret, &mats, &reglages(), &constantes(120), Mode::Modele, None);
        let tout = run(42, foret, &mats, &reglages(), &Constantes { departs_par_an: 12.0, part_emportee: 1.0, ..constantes(120) }, Mode::Modele, None);
        assert!(tout.departs > 0);
        assert_eq!(Sortie { departs: 0, ..tout }, sans);
        let rien = run(42, foret, &mats, &reglages(), &Constantes { departs_par_an: 12.0, part_emportee: 0.0, ..constantes(120) }, Mode::Modele, None);
        let gardes = |s: &Sortie| s.taille.get(&cairn_matiere::MatId(0)).map_or(0, |t| t.gardes);
        assert!(gardes(&rien) >= 2 * gardes(&sans), "éclats de silex gardés : {} sans départ, {} en ne rien emportant", gardes(&sans), gardes(&rien));
    }

    #[test]
    fn un_objet_sans_valeur_n_ameliore_rien() {
        // Défaut de la v1, trouvé au pas D de la v2a : quand le meilleur d'un besoin vaut 0 (la chaleur en
        // forêt provisoire), « ≥ 0 × (1 + Weber) » gardait tout objet, même de valeur 0.
        assert!(!ameliore(0.0, 0.0));
        assert!(ameliore(0.1, 0.0));
        assert!(!ameliore(1.0, 1.0));
        assert!(ameliore(1.0 + 2.0 * WEBER, 1.0));
    }

    #[test]
    fn un_objet_change_porte_reste_a_portee() {
        // Défaut de la v1, trouvé au pas D de la v2a : un objet changé (un galet chauffé) garde
        // l'identifiant de la matière brute dont il vient ; le brut du jour, de même identifiant, le masquait.
        let mats = depart();
        let foret = &provisoires()[0];
        let bruts = bruts_du_jour(42, 0, foret, &mats, &reglages(), &constantes(1));
        let mut chauffe = bruts[1].clone();
        chauffe.etat.chauffe_max_c = 300.0;
        let mut eclat = bruts[0].clone();
        eclat.id = cairn_matiere::ObjId(PREMIER_NE);
        let portes: BTreeMap<Besoin, Objet> = [(Besoin::Couper, eclat.clone()), (Besoin::Percer, eclat.clone()), (Besoin::BriserOs, chauffe.clone())].into_iter().collect();
        let a = objets_a_portee(&bruts, &portes);
        assert!(a.contains(&chauffe), "le galet chauffé porté n'est pas à portée");
        assert_eq!(a.iter().filter(|o| **o == eclat).count(), 1, "l'éclat porté pour deux besoins n'entre qu'une fois");
        assert_eq!(a.len(), bruts.len() + 2);
    }

    #[test]
    fn un_bloc_chauffe_se_garde_en_main_puis_se_taille() {
        // J1 v2a, pas D : au talon défavorable, avec un feu chaque jour, un bloc chauffé reste en main
        // jusqu'à l'essai suivant ; la bande finit par tailler un bloc chauffé et garder ce qui en sort.
        // En v1, un bloc chauffé n'améliore rien, n'est jamais gardé, donc jamais taillé (0 par construction).
        let mats = depart();
        let foret = &provisoires()[0];
        let r = Reglages { talon: cairn_matiere::gestes::TALON_DEFAVORABLE, ..reglages() };
        let c = Constantes { aire_km2: 1.0e7, ..constantes(60) };
        let s = run(42, foret, &mats, &r, &c, Mode::Modele, None);
        assert!(s.jours_feu >= 50, "feux : {}", s.jours_feu);
        assert!(s.chaines > 0 && s.chauffe_puis_taille > 0, "essais sur un ouvrage {}, gardés après chauffer puis tailler {}", s.chaines, s.chauffe_puis_taille);
    }

    #[test]
    fn une_run_est_deterministe_et_trouve_l_eclat_en_foret() {
        let mats = depart();
        let foret = &provisoires()[0];
        let a = run(42, foret, &mats, &reglages(), &constantes(10), Mode::Modele, None);
        let b = run(42, foret, &mats, &reglages(), &constantes(10), Mode::Modele, None);
        assert_eq!(a, b);
        let besoins: Vec<Besoin> = a.decouvertes.iter().map(|d| d.besoin).collect();
        assert!(besoins.contains(&Besoin::Couper) && besoins.contains(&Besoin::Percer), "{:?}", a.decouvertes);
        // Une seule découverte par besoin (couper et percer, nées du même éclat), dans les premiers jours.
        assert_eq!(a.decouvertes.len(), 2, "{:?}", a.decouvertes);
        assert!(a.decouvertes.iter().all(|d| d.jour < 10), "{:?}", a.decouvertes);
    }

    #[test]
    fn la_physique_neutre_ne_decouvre_rien_et_la_steppe_non_plus() {
        let mats = depart();
        let m = provisoires();
        assert!(run(42, &m[0], &mats, &reglages(), &constantes(3), Mode::Neutre, None).decouvertes.is_empty());
        assert!(run(42, &m[1], &mats, &reglages(), &constantes(3), Mode::Modele, None).decouvertes.is_empty());
    }

    #[test]
    fn le_nul_au_hasard_tourne_et_differe_du_modele() {
        let mats = depart();
        let foret = &provisoires()[0];
        let modele = run(42, foret, &mats, &reglages(), &constantes(3), Mode::Modele, None);
        let nh = run(42, foret, &mats, &reglages(), &constantes(3), Mode::Hasard(0), Some(&modele.calendrier));
        assert_eq!(nh.essais, modele.essais, "même nombre d'essais (J1-nuls.md §2)");
        assert_eq!(nh.calendrier, modele.calendrier);
        assert!(nh.essais > 0 && nh != modele);
    }
}
