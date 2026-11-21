//! LOUPE : suivre un humain de près, en différé ralenti.
//!
//! Le monde du serveur est partagé : on ne le ralentit pas pour un spectateur.
//! Le client garde donc ce qu'il reçoit (le fil de l'humain suivi, un tick
//! par pas ; les instantanés de son voisinage) et le **rejoue** plus lentement
//! que le direct : le retard grandit tant qu'on regarde au ralenti, et l'on
//! peut revenir au direct.
//!
//! La marche de l'humain suivi n'est pas inventée : chaque heure se rejoue
//! par le calcul de la simulation (`cairn_sim::walk_hour`, P1) depuis sa
//! position, sa cible et les étapes de son trajet. Un tick dont la marche
//! rejouée ne retombe pas sur le tick suivant (tâche changée dans l'heure,
//! trajet calculé pendant l'heure, poursuite d'une bête) est dessiné en ligne
//! droite et compté à part.

use std::collections::BTreeMap;

use cairn_protocol::{TrailTick, WorldSnapshot};
use cairn_worldgen::WorldGen;

/// Écart toléré entre la marche rejouée et la position reçue, en tuiles :
/// un échantillon de marche de la simulation (`WALK_SAMPLE_TILES`). Le client
/// tourne en WASM, le serveur en natif : le bruit du relief peut différer
/// d'un pas près d'une côte (REPONSE-SIM, P1).
pub const CONCORD_TILES: f64 = 8.0;

/// Ticks gardés (instantanés et fil) : dix jours simulés.
pub const KEEP_TICKS: u64 = 240;

/// Vitesses proposées, en ticks (heures simulées) par seconde réelle.
pub const RATES: [(f64, &str); 3] = [(1.0 / 10.0, "1 h en 10 s"), (1.0 / 60.0, "1 h en 1 min"), (1.0 / 600.0, "1 h en 10 min")];

/// Comment se dessine une heure de l'humain suivi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hour {
    /// La marche rejouée retombe sur le tick suivant.
    Replayed,
    /// Déplacé sans marche relevée (porté) : ligne droite d'un tick au
    /// suivant, c'est un dessin.
    Drawn,
    /// Rejeu tenté, écart au-delà de la tolérance.
    Differ,
}

pub struct Loupe {
    pub id: u64,
    trail: BTreeMap<u64, TrailTick>,
    snaps: BTreeMap<u64, WorldSnapshot>,
    /// Chemin de chaque heure déjà jugée (rejouée : la marche ; sinon deux points).
    paths: BTreeMap<u64, (Hour, Vec<(f64, f64)>)>,
    /// Le tick affiché, fractionnaire.
    pub play: f64,
    /// Ticks simulés par seconde réelle ; `None` : le direct.
    pub rate: Option<f64>,
}

impl Loupe {
    pub fn new(id: u64, tick: u64) -> Self {
        Self { id, trail: BTreeMap::new(), snaps: BTreeMap::new(), paths: BTreeMap::new(), play: tick as f64, rate: Some(RATES[1].0) }
    }

    /// Le dernier tick reçu de l'humain suivi.
    pub fn live_tick(&self) -> Option<u64> {
        self.trail.keys().next_back().copied()
    }

    /// Retard sur le direct, en ticks (heures simulées).
    pub fn delay(&self) -> f64 {
        self.live_tick().map_or(0.0, |t| (t as f64 - self.play).max(0.0))
    }

    /// Où est l'humain suivi en direct (le serveur s'abonne autour : les
    /// instantanés gardés couvrent là où il sera quand on le rejouera).
    pub fn live_position(&self) -> Option<(f64, f64)> {
        self.trail.values().next_back().map(|t| (t.x, t.y))
    }

    pub fn on_trail(&mut self, wg: &WorldGen, ticks: Vec<TrailTick>) {
        for t in ticks {
            self.trail.insert(t.tick, t);
        }
        // Juger chaque heure dont on a les deux bouts.
        let keys: Vec<u64> = self.trail.keys().copied().collect();
        for w in keys.windows(2) {
            if w[1] == w[0] + 1 && !self.paths.contains_key(&w[0]) {
                let (a, b) = (&self.trail[&w[0]], &self.trail[&w[1]]);
                self.paths.insert(w[0], hour_path(wg, a, b));
            }
        }
        self.forget();
    }

    pub fn on_snapshot(&mut self, snap: WorldSnapshot) {
        self.snaps.insert(snap.status.tick, snap);
        self.forget();
    }

    fn forget(&mut self) {
        let Some(last) = self.live_tick().max(self.snaps.keys().next_back().copied()) else { return };
        let keep_from = last.saturating_sub(KEEP_TICKS);
        self.trail.retain(|&t, _| t >= keep_from);
        self.snaps.retain(|&t, _| t >= keep_from);
        self.paths.retain(|&t, _| t >= keep_from);
    }

    /// Avance le différé de `dt_ms` millisecondes réelles. Au direct, on suit
    /// le dernier tick reçu (dont la marche ne se rejoue qu'au tick suivant).
    pub fn advance(&mut self, dt_ms: f64, live_alpha: f64) {
        let Some(live) = self.live_tick() else { return };
        let oldest = self.trail.keys().next().copied().unwrap_or(live) as f64;
        // Le dernier tick complet : on ne rejoue une heure qu'une fois son bout reçu.
        let end = live.saturating_sub(1) as f64 + live_alpha.clamp(0.0, 0.999);
        match self.rate {
            Some(r) => self.play += dt_ms / 1000.0 * r,
            None => self.play = end,
        }
        self.play = self.play.clamp(oldest, end.max(oldest));
    }

    /// Les heures jugées : rejouées, dessinées, en écart.
    pub fn counts(&self) -> (usize, usize, usize) {
        let n = |h: Hour| self.paths.values().filter(|(k, _)| *k == h).count();
        (n(Hour::Replayed), n(Hour::Drawn), n(Hour::Differ))
    }

    /// Position de l'humain suivi au tick affiché, et la direction de sa
    /// marche (nulle à l'arrêt).
    pub fn position(&self) -> Option<((f64, f64), (f64, f64))> {
        let h = self.play.floor() as u64;
        let f = self.play - h as f64;
        if let Some((kind, path)) = self.paths.get(&h) {
            // Marche rejouée : à 4 km/h, arrêtée une fois arrivée. Trait droit :
            // on ne sait pas quand il a marché, il avance au fil de l'heure.
            let speed = if *kind == Hour::Replayed { cairn_sim::agent::WALK_TILES_PER_TICK } else { length(path) };
            let p = along(path, f * speed);
            let q = along(path, (f + 0.01) * speed);
            return Some((p, (q.0 - p.0, q.1 - p.1)));
        }
        self.trail.range(..=h).next_back().map(|(_, t)| ((t.x, t.y), (0.0, 0.0)))
    }

    /// Ce qu'on rejoue est-il une marche rejouée (et non un dessin) ?
    pub fn current_hour(&self) -> Option<Hour> {
        self.paths.get(&(self.play.floor() as u64)).map(|(k, _)| *k)
    }

    /// Les deux instantanés qui encadrent le tick affiché, et où l'on en est
    /// entre eux.
    pub fn snapshots(&self) -> Option<(&WorldSnapshot, &WorldSnapshot, f64)> {
        let h = self.play.floor() as u64;
        let (&t0, s0) = self.snaps.range(..=h).next_back()?;
        let (&t1, s1) = self.snaps.range(h + 1..).next().unwrap_or((&t0, s0));
        let a = if t1 > t0 { ((self.play - t0 as f64) / (t1 - t0) as f64).clamp(0.0, 1.0) } else { 1.0 };
        Some((s0, s1, a))
    }
}

/// Le chemin d'une heure, de `a` (début) à `b` (tick suivant).
pub fn hour_path(wg: &WorldGen, a: &TrailTick, b: &TrailTick) -> (Hour, Vec<(f64, f64)>) {
    let line = vec![(a.x, a.y), (b.x, b.y)];
    // P10 : `b` porte la marche faite pendant l'heure a → b (cible effective,
    // la bête du moment pour une poursuite), partie de la position de `a`.
    let Some(target) = b.target else {
        // Pas de marche : immobile (exact), ou déplacé sans marcher (porté) : dessin.
        let still = (b.x - a.x).hypot(b.y - a.y) < 1e-9;
        return (if still { Hour::Replayed } else { Hour::Drawn }, line);
    };
    let end = cairn_sim::walk_hour(wg, (a.x, a.y), target, &b.steps);
    if (end.0 - b.x).hypot(end.1 - b.y) > CONCORD_TILES {
        return (Hour::Differ, line);
    }
    // Le trajet : départ, étapes (centre des tuiles), but ; coupé là où la
    // marche s'est arrêtée.
    let mut pts = vec![(a.x, a.y)];
    pts.extend(b.steps.iter().map(|s| (s.0 as f64 + 0.5, s.1 as f64 + 0.5)));
    pts.push((target.0 as f64 + 0.5, target.1 as f64 + 0.5));
    (Hour::Replayed, cut_at(&pts, end))
}

/// Coupe une ligne brisée au point le plus proche de `end`, qui la termine.
fn cut_at(pts: &[(f64, f64)], end: (f64, f64)) -> Vec<(f64, f64)> {
    let mut best = (f64::INFINITY, 0usize);
    for i in 0..pts.len().saturating_sub(1) {
        let d = dist_to_segment(end, pts[i], pts[i + 1]);
        // Le premier segment assez proche : une marche ne revient pas en arrière.
        if d < best.0 - 1e-9 {
            best = (d, i);
        }
        if d < 0.5 {
            break;
        }
    }
    let mut out = pts[..=best.1].to_vec();
    out.push(end);
    out
}

fn dist_to_segment(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

fn length(pts: &[(f64, f64)]) -> f64 {
    pts.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum()
}

/// Le point à la distance `d` (tuiles) le long d'une ligne brisée ; au-delà,
/// son bout. La marche va à vitesse constante (4 km/h) et s'arrête arrivée.
pub fn along(pts: &[(f64, f64)], mut d: f64) -> (f64, f64) {
    for w in pts.windows(2) {
        let l = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        if d <= l && l > 0.0 {
            let t = d / l;
            return (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t);
        }
        d -= l;
    }
    *pts.last().unwrap_or(&(0.0, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cairn_core::WorldSeed;
    use cairn_sim::TaskKind;

    fn tick(t: u64, x: f64, y: f64, target: Option<(i64, i64)>, steps: Vec<(i64, i64)>) -> TrailTick {
        TrailTick { tick: t, x, y, task: target.map(|_| TaskKind::Wander), target, steps }
    }

    /// Un point de terre ferme : on marche à l'est de là sans rencontrer l'eau.
    fn land(wg: &WorldGen) -> (f64, f64) {
        // Autour du point de départ de la scène des bancs (l'origine est en mer).
        let (cx, cy) = cairn_sim::scenario::reference_seed_point();
        for y in (cy - 50_000..cy + 50_000).step_by(997) {
            for x in (cx - 50_000..cx + 50_000).step_by(503) {
                if (0..2_200).step_by(4).all(|dx| wg.elevation(x + dx, y) > 0.0) {
                    return (x as f64 + 0.5, y as f64 + 0.5);
                }
            }
        }
        panic!("pas de terre ferme");
    }

    #[test]
    fn une_heure_de_marche_se_rejoue_et_finit_sur_le_tick_suivant() {
        let wg = WorldGen::new(WorldSeed(42));
        let p = land(&wg);
        let target = (p.0 as i64 + 3_000, p.1 as i64);
        let end = cairn_sim::walk_hour(&wg, p, target, &[]);
        assert!(end.0 - p.0 > 1_000.0, "la marche avance ({end:?})");
        // P10 : le tick 11 porte la marche faite pendant l'heure 10 → 11.
        let (a, b) = (tick(10, p.0, p.1, None, vec![]), tick(11, end.0, end.1, Some(target), vec![]));
        let (kind, path) = hour_path(&wg, &a, &b);
        assert_eq!(kind, Hour::Replayed);
        assert_eq!(*path.last().unwrap(), end);
        let mut l = Loupe::new(7, 10);
        l.on_trail(&wg, vec![a, b]);
        l.play = 10.0;
        assert_eq!(l.position().unwrap().0, p);
        // À mi-heure : à 2 km du départ (4 km/h), sur le chemin.
        l.play = 10.5;
        let (m, dir) = l.position().unwrap();
        assert!((m.0 - p.0 - cairn_sim::agent::WALK_TILES_PER_TICK / 2.0).abs() < 1.0, "{m:?}");
        assert!(dir.0 > 0.0);
        assert_eq!(l.counts(), (1, 0, 0));
    }

    #[test]
    fn un_ecart_se_compte_et_se_dessine_droit() {
        let wg = WorldGen::new(WorldSeed(42));
        let p = land(&wg);
        let target = (p.0 as i64 + 3_000, p.1 as i64);
        // Le tick suivant n'est pas où la marche mène : écart.
        let (a, b) = (tick(10, p.0, p.1, None, vec![]), tick(11, p.0 + 100.0, p.1, Some(target), vec![]));
        assert_eq!(hour_path(&wg, &a, &b).0, Hour::Differ);
        // Déplacé sans marche relevée (porté) : dessin, pas d'écart.
        let mut c = b.clone();
        c.target = None;
        assert_eq!(hour_path(&wg, &a, &c).0, Hour::Drawn);
        let mut l = Loupe::new(7, 10);
        l.on_trail(&wg, vec![a, b]);
        l.play = 10.5;
        assert_eq!(l.position().unwrap().0, (p.0 + 50.0, p.1));
        assert_eq!(l.counts(), (0, 0, 1));
    }

    #[test]
    fn le_differe_ralentit_et_le_direct_rattrape() {
        let wg = WorldGen::new(WorldSeed(42));
        let mut l = Loupe::new(7, 100);
        l.on_trail(&wg, (100..=110).map(|t| tick(t, 0.5, 0.5, None, vec![])).collect());
        l.play = 100.0;
        l.rate = Some(RATES[1].0); // 1 h par minute
        l.advance(30_000.0, 0.0);
        assert!((l.play - 100.5).abs() < 1e-9);
        assert!((l.delay() - 9.5).abs() < 1e-9);
        l.rate = None;
        l.advance(16.0, 0.25);
        assert!((l.play - 109.25).abs() < 1e-9, "direct : le dernier tick complet ({})", l.play);
    }

    #[test]
    fn on_ne_garde_que_dix_jours() {
        let wg = WorldGen::new(WorldSeed(42));
        let mut l = Loupe::new(7, 0);
        l.on_trail(&wg, (0..=300).map(|t| tick(t, 0.5, 0.5, None, vec![])).collect());
        assert_eq!(l.trail.len() as u64, KEEP_TICKS + 1);
        l.play = 0.0;
        l.advance(0.0, 0.0);
        assert_eq!(l.play, (300 - KEEP_TICKS) as f64, "le différé ne recule pas sous ce qu'on garde");
    }
}
