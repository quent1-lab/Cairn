//! Le carrefour entre la simulation et les observateurs.
//!
//! La simulation vit dans **un seul fil**, qui la possède : aucun verrou ne
//! la protège, parce que personne d'autre n'y touche. Ce que les connexions
//! partagent avec elle, c'est seulement ce registre : qui regarde, et quelle
//! fenêtre. À chaque publication, le fil de simulation parcourt le registre,
//! extrait l'instantané de chaque fenêtre et le dépose dans la boîte de
//! l'abonné.
//!
//! LOUPE (P1, P10) : un observateur peut aussi **suivre** un humain. Après
//! chaque pas, le fil de simulation note où il en est et la marche qu'il vient
//! de faire (`Sim::last_walks` : cible effective, étapes) dans un anneau propre
//! à l'observateur ; chaque publication lui
//! envoie l'anneau entier (`ServerMsg::Trail`), le client fusionne par tick.
//!
//! La boîte ne garde que le **dernier** instantané (`watch`) : un client lent
//! ne fait pas grossir une file, il saute des images. Un observateur veut voir
//! le monde tel qu'il est, pas rattraper son retard.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};

use cairn_protocol::{Region, ServerMsg, TrailTick, WorldSnapshot};
use cairn_sim::{AgentId, Behavior, Position};
use cairn_sim::Sim;
use tokio::sync::watch;

/// Un instantané déjà encodé : on l'encode une fois dans le fil de simulation,
/// la connexion n'a plus qu'à pousser les octets.
pub type Frame = Arc<Vec<u8>>;

struct Subscriber {
    /// `None` tant que le client n'a pas dit ce qu'il regarde : on ne paie
    /// pas d'instantané pour une fenêtre inconnue.
    region: Option<Region>,
    tx: watch::Sender<Option<Frame>>,
    /// L'humain suivi (LOUPE) et ses derniers ticks.
    follow: Option<u64>,
    trail: VecDeque<TrailTick>,
    trail_tx: watch::Sender<Option<Frame>>,
}

/// Ticks gardés par humain suivi : l'anneau part entier à chaque publication,
/// il couvre largement l'écart entre deux publications (5 Hz) même à 20 ticks/s.
pub const TRAIL_KEEP: usize = 32;

/// Les deux boîtes d'un observateur : les instantanés, et le fil de l'humain
/// suivi.
pub struct Boxes {
    pub frames: watch::Receiver<Option<Frame>>,
    pub trail: watch::Receiver<Option<Frame>>,
}

/// Ce que mesure une publication — de quoi juger, plus tard, si un delta
/// devient nécessaire (BRIEF §8.5).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Published {
    pub subscribers: usize,
    pub bytes: usize,
}

#[derive(Default)]
pub struct Hub {
    // `BTreeMap` et non `HashMap` : l'ordre de parcours ne touche pas la
    // simulation, mais la règle du déterminisme ne coûte rien à suivre ici.
    subs: Mutex<BTreeMap<u64, Subscriber>>,
    next_id: Mutex<u64>,
}

impl Hub {
    /// Inscrit un observateur ; il reçoit sa boîte et son numéro.
    pub fn join(&self) -> (u64, Boxes) {
        let (tx, rx) = watch::channel(None);
        let (trail_tx, trail_rx) = watch::channel(None);
        let id = {
            let mut next = self.next_id.lock().unwrap();
            *next += 1;
            *next
        };
        self.subs.lock().unwrap().insert(id, Subscriber { region: None, tx, follow: None, trail: VecDeque::new(), trail_tx });
        (id, Boxes { frames: rx, trail: trail_rx })
    }

    /// Suivre un humain (`None` : cesser). L'anneau repart de zéro.
    pub fn follow(&self, id: u64, who: Option<u64>) {
        if let Some(s) = self.subs.lock().unwrap().get_mut(&id) {
            s.follow = who;
            s.trail.clear();
        }
    }

    /// Les humains que suit au moins un observateur.
    pub fn followed(&self) -> std::collections::BTreeSet<u64> {
        self.subs.lock().unwrap().values().filter_map(|s| s.follow).collect()
    }

    /// Appelé par le fil de simulation après chaque pas : note le tick de
    /// chaque humain suivi. Rien à faire (aucun parcours) si personne ne suit.
    pub fn record(&self, sim: &Sim) {
        let mut subs = self.subs.lock().unwrap();
        let wanted: std::collections::BTreeSet<u64> = subs.values().filter_map(|s| s.follow).collect();
        if wanted.is_empty() {
            return;
        }
        let tick = sim.time.tick;
        // P10 : la marche de l'heure écoulée (départ, cible effective, étapes),
        // relevée par la simulation pendant le pas.
        let walks: BTreeMap<u64, &cairn_sim::Walk> = sim.last_walks.iter().filter(|w| wanted.contains(&w.id)).map(|w| (w.id, w)).collect();
        let mut found: BTreeMap<u64, TrailTick> = BTreeMap::new();
        for (_, (id, pos, behavior)) in sim.agents.query::<(&AgentId, &Position, &Behavior)>().iter() {
            if !wanted.contains(&id.0) {
                continue;
            }
            let walk = walks.get(&id.0);
            found.insert(id.0, TrailTick {
                tick,
                x: pos.x,
                y: pos.y,
                task: walk.map_or(behavior.task.map(|t| t.kind), |w| w.kind),
                target: walk.map(|w| w.target),
                steps: walk.map(|w| w.steps.clone()).unwrap_or_default(),
            });
        }
        for s in subs.values_mut() {
            let Some(t) = s.follow.and_then(|w| found.get(&w)) else { continue };
            if s.trail.back().is_some_and(|b| b.tick == tick) {
                s.trail.pop_back();
            }
            s.trail.push_back(t.clone());
            while s.trail.len() > TRAIL_KEEP {
                s.trail.pop_front();
            }
        }
    }

    pub fn subscribe(&self, id: u64, region: Region) {
        if let Some(s) = self.subs.lock().unwrap().get_mut(&id) {
            s.region = Some(region);
        }
    }

    pub fn leave(&self, id: u64) {
        self.subs.lock().unwrap().remove(&id);
    }

    /// Appelé par le fil de simulation, entre deux pas : chaque abonné reçoit
    /// l'instantané de **sa** fenêtre.
    pub fn publish(&self, sim: &Sim) -> Published {
        let subs = self.subs.lock().unwrap();
        let mut out = Published::default();
        for s in subs.values() {
            let Some(region) = s.region else { continue };
            let snap = WorldSnapshot::from_sim(sim, region);
            let bytes = cairn_protocol::encode(&ServerMsg::Snapshot(Box::new(snap)))
                .expect("un instantané s'encode toujours");
            out.subscribers += 1;
            out.bytes += bytes.len();
            // Un envoi n'échoue que si la connexion est déjà tombée ; elle se
            // désinscrira d'elle-même.
            let _ = s.tx.send(Some(Arc::new(bytes)));
        }
        for s in subs.values() {
            let Some(who) = s.follow else { continue };
            if s.trail.is_empty() {
                continue;
            }
            let msg = ServerMsg::Trail { id: who, ticks: s.trail.iter().cloned().collect() };
            let bytes = cairn_protocol::encode(&msg).expect("un fil s'encode toujours");
            out.bytes += bytes.len();
            let _ = s.trail_tx.send(Some(Arc::new(bytes)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::WorldSeed;

    fn decode(frame: &Frame) -> WorldSnapshot {
        match cairn_protocol::decode::<ServerMsg>(frame).expect("décodage") {
            ServerMsg::Snapshot(s) => *s,
            other => panic!("attendu un instantané, reçu {other:?}"),
        }
    }

    /// Le critère du BRIEF (§10, phase 6) : plusieurs observateurs de régions
    /// différentes, chacun ne reçoit que la sienne.
    #[test]
    fn chaque_observateur_recoit_sa_fenetre() {
        let mut sim = Sim::new(WorldSeed(42), 256);
        sim.allow_wildfires = false;
        sim.allow_weather = false;
        sim.allow_fauna_immigration = false;
        sim.spawn_agent(0.0, 0.0);
        sim.spawn_agent(10_000.0, 0.0);
        sim.spawn_agent(10_001.0, 0.0);

        let hub = Hub::default();
        let (a, Boxes { frames: mut rx_a, .. }) = hub.join();
        let (b, Boxes { frames: mut rx_b, .. }) = hub.join();
        let (_c, Boxes { frames: rx_c, .. }) = hub.join();
        hub.subscribe(a, Region::around((0.0, 0.0), 100, 100));
        hub.subscribe(b, Region::around((10_000.0, 0.0), 100, 100));

        let p = hub.publish(&sim);
        assert_eq!(p.subscribers, 2, "celui qui n'a rien demandé ne coûte rien");

        let snap_a = decode(rx_a.borrow_and_update().as_ref().expect("a servi"));
        let snap_b = decode(rx_b.borrow_and_update().as_ref().expect("b servi"));
        assert_eq!(snap_a.agents.len(), 1);
        assert_eq!(snap_b.agents.len(), 2);
        assert!(rx_c.borrow().is_none());
        // Ce qui se résume reste le monde entier, des deux côtés.
        assert_eq!(snap_a.status.population, 3);
        assert_eq!(snap_b.status.population, 3);
    }

    #[test]
    fn un_observateur_parti_n_est_plus_servi() {
        let sim = Sim::new(WorldSeed(42), 256);
        let hub = Hub::default();
        let (a, _rx) = hub.join();
        hub.subscribe(a, Region::everything());
        hub.leave(a);
        assert_eq!(hub.publish(&sim).subscribers, 0);
    }

    /// LOUPE : celui qui suit un humain reçoit ses ticks, un par pas, dans
    /// l'ordre, et la marche de chaque heure, rejouée depuis le tick d'avant,
    /// tombe sur la position du tick (P10 : `walk_hour`, au bit près).
    #[test]
    fn le_suiveur_recoit_chaque_tick_de_son_humain() {
        // La scène des bancs : un humain seul sur une carte vide ne bouge pas.
        // Huit suivis, un par observateur : un seul peut dormir 33 h de suite
        // ou presque, et le test ne vérifierait rien.
        let (mut sim, _, _) = cairn_sim::scenario::reference_in(42, false, 135, 10);
        let mut ids: Vec<u64> = sim.agents.query::<&AgentId>().iter().map(|(_, id)| id.0).collect();
        ids.sort_unstable();
        ids.truncate(8);
        let hub = Hub::default();
        let mut followers = Vec::new();
        for &who in &ids {
            let (a, boxes) = hub.join();
            hub.follow(a, Some(who));
            followers.push((who, boxes));
        }
        let (_b, mut other) = hub.join();
        // Un tick de plus que l'anneau : il doit avoir oublié le premier.
        // (Scène des bancs : ~4 min en debug, à lancer en --release.)
        for _ in 0..=TRAIL_KEEP {
            sim.step();
            hub.record(&sim);
        }
        hub.publish(&sim);
        assert!(other.trail.borrow_and_update().is_none(), "qui ne suit pas ne reçoit rien");
        let mut replayed = 0;
        for (who, boxes) in &mut followers {
            let frame = boxes.trail.borrow_and_update().clone().expect("fil envoyé");
            let ServerMsg::Trail { id, ticks } = cairn_protocol::decode::<ServerMsg>(&frame).expect("décodage") else {
                panic!("attendu un fil");
            };
            assert_eq!(id, *who);
            assert_eq!(ticks.len(), TRAIL_KEEP, "l'anneau garde les derniers ticks");
            assert!(ticks.windows(2).all(|w| w[1].tick == w[0].tick + 1));
            // P10 : chaque tick porte la marche de l'heure écoulée ; partie de
            // la position du tick d'avant, elle retombe au bit près sur la
            // sienne — toutes, poursuites comprises.
            for w in ticks.windows(2) {
                if let Some(target) = w[1].target {
                    let end = cairn_sim::walk_hour(sim.world.worldgen(), (w[0].x, w[0].y), target, &w[1].steps);
                    assert_eq!(end, (w[1].x, w[1].y), "humain {who}, tick {}", w[1].tick);
                    replayed += 1;
                }
            }
        }
        assert!(replayed >= 1, "aucune marche rejouée : le test ne vérifie rien");
    }
}
