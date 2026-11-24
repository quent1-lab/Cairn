//! L'inspection d'un humain pour la documentation et l'observation
//! (`GET /api/humain?id=…`) : qui il est, ses besoins, et la **pile de
//! motivations** que rejoue `Sim::inspect_agent` (sans effet sur le monde).
//!
//! La demande arrive sur le fil des connexions, mais le `Sim` appartient au fil
//! de simulation : on dépose la demande dans une file avec un canal de réponse,
//! et la boucle du monde la sert entre deux pas.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::Mutex;

use cairn_sim::agent::{AgentId, Behavior, Physiology, Position, TaskKind};
use cairn_sim::demography::Demographics;
use cairn_sim::names;
use cairn_sim::social::ClanMembership;
use cairn_sim::structures::StructureKind;
use cairn_sim::Sim;
use cairn_core::tiles_to_km;
use tokio::sync::oneshot;

use crate::status::{json_num, json_str};

/// Nombre de motivations rendues (les plus probables).
const MOTIFS: usize = 8;
/// Demandes en attente au plus : au-delà, on refuse plutôt que de faire
/// attendre le monde (chaque inspection se paie sur le fil de simulation).
const MAX_PENDING: usize = 8;

/// Fiches gardées par humain suivi (LOUPE), en ticks : autant que le client
/// garde de fil (`cairn_client::loupe::KEEP_TICKS`, dix jours).
pub const HISTORY_TICKS: u64 = 240;

/// Les demandes en attente : un identifiant (ou aucun : « un adulte au
/// hasard du monde ») et où répondre.
#[derive(Default)]
pub struct Requests {
    queue: Mutex<Vec<(Option<u64>, oneshot::Sender<String>)>>,
    /// LOUPE : la fiche de chaque humain suivi, tick par tick, pour la montrer
    /// à l'heure que regarde l'observateur.
    history: Mutex<BTreeMap<u64, BTreeMap<u64, String>>>,
    /// La dernière heure demandée pour chaque humain suivi (LOUPE-4).
    watched: Mutex<BTreeMap<u64, u64>>,
}

impl Requests {
    /// Dépose une demande ; `None` si la file est pleine. Avec `tick`, la
    /// fiche gardée à ce tick même si l'humain est
    /// suivi ; sinon, celle du direct (son champ `tick` le dit).
    pub fn ask(&self, id: Option<u64>, tick: Option<u64>) -> Option<oneshot::Receiver<String>> {
        if let (Some(id), Some(tick)) = (id, tick) {
            self.watched.lock().expect("heures").insert(id, tick);
        }
        // Une fiche gardée au tick même : après un saut de la loupe, la
        // dernière gardée avant serait celle d'avant le saut.
        if let (Some(id), Some(tick)) = (id, tick)
            && let Some(body) = self.history.lock().expect("fiches").get(&id).and_then(|h| h.get(&tick)).cloned()
        {
            let (tx, rx) = oneshot::channel();
            let _ = tx.send(body);
            return Some(rx);
        }
        let mut q = self.queue.lock().expect("inspection");
        if q.len() >= MAX_PENDING {
            return None;
        }
        let (tx, rx) = oneshot::channel();
        q.push((id, tx));
        Some(rx)
    }

    /// Sert toutes les demandes en attente (fil de simulation).
    pub fn serve(&self, sim: &mut Sim) {
        let pending = std::mem::take(&mut *self.queue.lock().expect("inspection"));
        for (id, tx) in pending {
            let _ = tx.send(inspect(sim, id));
        }
    }

    /// Après chaque pas (fil de simulation) : garde la fiche des humains
    /// suivis, oublie ceux qu'on ne suit plus. `inspect` ne change rien au
    /// monde : suivre ne doit pas changer la simulation.
    pub fn record(&self, sim: &mut Sim, followed: &BTreeSet<u64>) {
        let mut history = self.history.lock().expect("fiches");
        history.retain(|id, _| followed.contains(id));
        let mut watched = self.watched.lock().expect("heures");
        watched.retain(|id, _| followed.contains(id));
        let tick = sim.time.tick;
        for &id in followed {
            let body = inspect(sim, Some(id));
            keep(history.entry(id).or_default(), tick, body, watched.get(&id).copied());
        }
    }
}

/// Garde la fiche de `tick` dans l'historique d'un humain suivi.
/// Comme le fil du client (LOUPE-4), la fenêtre suit l'heure regardée
/// (`watched`, la dernière demandée) : on garde les dix jours qui la suivent,
/// rien au-delà. Sans heure demandée, les dix derniers jours.
fn keep(h: &mut BTreeMap<u64, String>, tick: u64, body: String, watched: Option<u64>) {
    let (from, until) = match watched {
        Some(w) => (w, w + HISTORY_TICKS),
        None => (tick.saturating_sub(HISTORY_TICKS), tick),
    };
    if tick <= until {
        h.insert(tick, body);
    }
    h.retain(|&t, _| t >= from);
}

fn structure(k: StructureKind) -> &'static str {
    match k {
        StructureKind::Hut => "une hutte",
        StructureKind::Granary => "un grenier",
        StructureKind::Palisade => "une palissade",
        StructureKind::ChiefHut => "la hutte du chef",
    }
}

/// La tâche en mots ; exhaustif : une tâche ajoutée côté simulation casse la
/// compilation ici.
pub fn task_label(kind: TaskKind) -> String {
    match kind {
        TaskKind::Drink => "boire".into(),
        TaskKind::Forage => "cueillir".into(),
        TaskKind::Hunt => "chasser".into(),
        TaskKind::Sleep => "dormir".into(),
        TaskKind::Shelter => "s'abriter".into(),
        TaskKind::Wander => "errer".into(),
        TaskKind::Follow => "suivre un parent".into(),
        TaskKind::Socialize => "rejoindre les siens".into(),
        TaskKind::Explore => "explorer l'inconnu".into(),
        TaskKind::Track => "pister le gibier".into(),
        TaskKind::SeekGame => "partir en quête de gibier".into(),
        TaskKind::ReturnToClan => "rentrer au clan".into(),
        TaskKind::Pilgrimage => "se rendre au lieu sacré".into(),
        TaskKind::EatFromStock => "puiser dans le stock du clan".into(),
        TaskKind::BringSurplusHome => "rapporter du gibier".into(),
        TaskKind::Build(k) => format!("bâtir {}", structure(k)),
        TaskKind::Expedition => "partir chercher l'étain".into(),
        TaskKind::Cultivate => "cultiver un champ".into(),
        TaskKind::HuntPredator => "chasser un prédateur".into(),
        TaskKind::Herd => "garder le cheptel".into(),
        TaskKind::Raid => "razzier un rival".into(),
    }
}

/// Compose le JSON d'un humain ; sans identifiant, le premier adulte vivant
/// (ordre des identifiants : stable d'un appel à l'autre).
fn inspect(sim: &mut Sim, wanted: Option<u64>) -> String {
    let tick = sim.time.tick;
    let seed = sim.world.seed();
    // Un passage pour trouver l'humain et copier ce qu'on en dit ; l'emprunt
    // des composants est relâché avant `inspect_agent`, qui veut `&mut sim`.
    let mut found = None;
    let mut adults: Vec<u64> = Vec::new();
    for (_, (id, phys, demo, beh, pos, clan)) in
        sim.agents.query::<(&AgentId, &Physiology, &Demographics, &Behavior, &Position, &ClanMembership)>().iter()
    {
        if demo.is_adult(tick) {
            adults.push(id.0);
        }
        if Some(id.0) == wanted {
            found = Some((*id, *phys, demo.sex, demo.age_years(tick), beh.task, (pos.x, pos.y), clan.0));
        }
    }
    adults.sort_unstable();
    if found.is_none() && wanted.is_none() {
        if let Some(&first) = adults.first() {
            return inspect(sim, Some(first));
        }
    }
    let Some((id, phys, sex, age, task, pos, clan)) = found else {
        return "{\"trouve\":false}".into();
    };
    // Les adultes voisins dans l'ordre, pour « un autre humain ».
    let next = adults.iter().copied().find(|&a| a > id.0).or(adults.first().copied());

    let mut o = String::with_capacity(1024);
    let _ = write!(o, "{{\"trouve\":true,\"tick\":{tick},\"id\":{},\"x\":", id.0);
    json_num(&mut o, pos.0, 1);
    o.push_str(",\"y\":");
    json_num(&mut o, pos.1, 1);
    o.push_str(",\"suivant\":");
    match next {
        Some(n) => {
            let _ = write!(o, "{n}");
        }
        None => o.push_str("null"),
    }
    o.push_str(",\"nom\":");
    json_str(&mut o, &names::agent_name(seed, id, sex));
    let _ = write!(o, ",\"femme\":{},\"age\":{:.0},\"clan\":", matches!(sex, cairn_sim::demography::Sex::Female), age.floor());
    match clan {
        Some(c) => json_str(&mut o, &sim.clan_name(c)),
        None => o.push_str("null"),
    }
    o.push_str(",\"tache\":");
    match task {
        Some(t) => json_str(&mut o, &task_label(t.kind)),
        None => o.push_str("null"),
    }
    o.push_str(",\"besoins\":{");
    for (i, (k, v)) in [("faim", phys.hunger), ("soif", phys.thirst), ("fatigue", phys.fatigue), ("froid", phys.cold), ("sante", phys.health)]
        .into_iter()
        .enumerate()
    {
        if i > 0 {
            o.push(',');
        }
        let _ = write!(o, "\"{k}\":");
        json_num(&mut o, f64::from(v), 2);
    }
    o.push('}');
    o.push_str(",\"motifs\":[");
    let motifs = sim.inspect_agent(id).unwrap_or_default();
    for (i, m) in motifs.iter().take(MOTIFS).enumerate() {
        if i > 0 {
            o.push(',');
        }
        let dist = ((m.target.0 as f64 + 0.5 - pos.0).powi(2) + (m.target.1 as f64 + 0.5 - pos.1).powi(2)).sqrt();
        o.push_str("{\"tache\":");
        json_str(&mut o, &task_label(m.kind));
        o.push_str(",\"note\":");
        json_num(&mut o, f64::from(m.score), 3);
        o.push_str(",\"chance\":");
        json_num(&mut o, f64::from(m.probability), 3);
        o.push_str(",\"km\":");
        json_num(&mut o, tiles_to_km(dist), 2);
        o.push('}');
    }
    let _ = write!(o, "],\"motifs_total\":{}}}", motifs.len());
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tick_of(body: &str) -> u64 {
        let rest = body.split("\"tick\":").nth(1).expect("champ tick");
        rest.split(',').next().unwrap().parse().unwrap()
    }

    /// LOUPE-4 : au-delà de dix jours de retard, les fiches gardées sont les
    /// dix jours qui suivent l'heure regardée, comme le fil du client.
    #[test]
    fn les_fiches_gardees_suivent_l_heure_regardee() {
        let mut h = BTreeMap::new();
        for t in 0..400 {
            keep(&mut h, t, String::new(), Some(10));
        }
        assert_eq!(h.keys().next(), Some(&10), "l'heure regardée est gardée");
        assert_eq!(h.keys().next_back(), Some(&(10 + HISTORY_TICKS)), "rien au-delà de dix jours");
    }

    /// LOUPE : la fiche d'un humain suivi se garde tick par tick et se sert à
    /// l'heure demandée ; la garder ne change rien au monde.
    #[test]
    fn la_fiche_du_suivi_se_sert_a_l_heure_regardee_sans_toucher_au_monde() {
        let (mut seen, _, _) = cairn_sim::scenario::reference_in(42, false, 135, 10);
        let (mut alone, _, _) = cairn_sim::scenario::reference_in(42, false, 135, 10);
        let who = seen.agents.query::<&AgentId>().iter().map(|(_, id)| id.0).min().expect("un humain");
        let req = Requests::default();
        let followed = BTreeSet::from([who]);
        let mut ticks = Vec::new();
        for _ in 0..4 {
            seen.step();
            req.record(&mut seen, &followed);
            ticks.push(seen.time.tick);
            alone.step();
        }
        let state = |sim: &Sim| -> Vec<(u64, u64, u64, u32, u32)> {
            let mut v: Vec<_> = sim
                .agents
                .query::<(&AgentId, &Position, &Physiology)>()
                .iter()
                .map(|(_, (id, p, ph))| (id.0, p.x.to_bits(), p.y.to_bits(), ph.hunger.to_bits(), ph.fatigue.to_bits()))
                .collect();
            v.sort_unstable();
            v
        };
        assert_eq!(state(&seen), state(&alone), "suivre a changé le monde");
        // Une heure passée : sa fiche, pas celle du direct.
        let body = req.ask(Some(who), Some(ticks[1])).expect("réponse").try_recv().expect("servie sans attendre");
        assert_eq!(tick_of(&body), ticks[1]);
        // Avant la première fiche gardée : rien de gardé, la demande part au direct.
        let mut rx = req.ask(Some(who), Some(ticks[0] - 1)).expect("file");
        assert!(rx.try_recv().is_err(), "rien n'est gardé avant le suivi");
        req.serve(&mut seen);
        assert_eq!(tick_of(&rx.try_recv().expect("direct")), ticks[3]);
        // On ne suit plus : la fiche s'oublie.
        req.record(&mut seen, &BTreeSet::new());
        assert!(req.history.lock().unwrap().is_empty());
    }
}
