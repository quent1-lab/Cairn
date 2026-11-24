//! P12 T0 — le témoin de J0 (`docs/domaines/performance/chantiers/T0.md`).
//!
//! La scène de référence (`scenario::reference`, ou la même avec une autre capacité du store),
//! et à chaque minuit une empreinte de l'état vivant : chaque humain (position, physiologie,
//! maladie, tâche, mémoire, savoirs, compétences, traits, expositions), chaque troupeau et chaque
//! meute (position, état complet), les clans, les structures, la Chronique. Chaque composante est
//! prise par sa forme `Debug` (un flottant s'y écrit au plus court qui se relit au bit près) et
//! hachée en FNV-1a 64. La terre entre par son état mutable (biomasse et fertilité des tuiles
//! marquées et des instantanés d'éviction, `World::mutable_land`), lu sans charger de chunk :
//! charger changerait le monde (D7). J0, 2026-11-23 : colonne `terre` ajoutée.
//! AGR-1, 2026-11-24 : colonne `domaine`, en dernier (les neuf premières se comparent à
//! l'ancien témoin) : chaque maille dormante du domaine fini (date, fourrage, troupeaux),
//! les mailles vivantes, le fourrage sur pied et le bilan du champ. Sans elle, T0 ne voyait
//! que le vivant près des humains ; une extinction dans une maille loin d'eux lui échappait.
//!
//! Lecture seule. Le 5ᵉ argument `sonde` change l'ordre d'éviction (`World::evict_order_probe`) :
//! le témoin doit alors échouer dès qu'une éviction a lieu.
//!
//! `cargo run --release -p cairn-sim --example temoin_j0 -- [seed] [tempere|froid] [jours] [capacité, 0 = référence] [sonde] > empreinte.csv`

use cairn_core::{TICKS_PER_DAY, WorldSeed};
use cairn_sim::fauna::{FaunaId, Herd, Pack};
use cairn_sim::{AgentId, Position, Sim, scenario};
use std::collections::BTreeMap;
use std::fmt::Debug;

struct Fnv(u64);
impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    fn eat<T: Debug>(&mut self, v: &T) {
        for b in format!("{v:?}").bytes() {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
        self.0 ^= 0xff;
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

fn humans(sim: &Sim) -> u64 {
    use cairn_sim::agent::{Behavior, Physiology};
    let mut rows: BTreeMap<u64, Fnv> = BTreeMap::new();
    for (e, (id, pos)) in sim.agents.query::<(&AgentId, &Position)>().iter() {
        let mut h = Fnv::new();
        h.eat(pos);
        let r = sim.agents.entity(e).unwrap();
        if let Some(c) = r.get::<&Physiology>() {
            h.eat(&*c);
        }
        if let Some(c) = r.get::<&Behavior>() {
            h.eat(&*c);
        }
        if let Some(c) = r.get::<&cairn_sim::memory::Memory>() {
            h.eat(&*c);
        }
        if let Some(c) = r.get::<&cairn_sim::tech::Knowledge>() {
            h.eat(&*c);
        }
        if let Some(c) = r.get::<&cairn_sim::skills::Skills>() {
            h.eat(&*c);
        }
        if let Some(c) = r.get::<&cairn_sim::demography::Traits>() {
            h.eat(&*c);
        }
        if let Some(c) = r.get::<&cairn_sim::exposure::Exposures>() {
            h.eat(&*c);
        }
        if let Some(c) = r.get::<&cairn_sim::disease::Illness>() {
            h.eat(&*c);
        }
        rows.insert(id.0, h);
    }
    let mut all = Fnv::new();
    for (id, h) in rows {
        all.eat(&(id, h.0));
    }
    all.0
}

fn fauna(sim: &Sim) -> u64 {
    let mut rows: BTreeMap<u64, u64> = BTreeMap::new();
    for (_, (id, pos, herd)) in sim.fauna.query::<(&FaunaId, &Position, &Herd)>().iter() {
        let mut h = Fnv::new();
        h.eat(pos);
        h.eat(herd);
        rows.insert(id.0, h.0);
    }
    for (_, (id, pos, pack)) in sim.fauna.query::<(&FaunaId, &Position, &Pack)>().iter() {
        let mut h = Fnv::new();
        h.eat(pos);
        h.eat(pack);
        rows.insert(id.0, h.0);
    }
    let mut all = Fnv::new();
    for r in rows {
        all.eat(&r);
    }
    all.0
}

fn society(sim: &Sim) -> u64 {
    let mut h = Fnv::new();
    for c in &sim.clans {
        h.eat(c);
    }
    for s in &sim.structures {
        h.eat(s);
    }
    h.eat(&sim.chronicle.len());
    h.0
}

/// L'état mutable de la terre (biomasse et fertilité des tuiles marquées et des
/// instantanés d'éviction), lu sans charger de chunk (`World::mutable_land`).
fn land(sim: &Sim) -> u64 {
    let mut h = Fnv::new();
    sim.world.mutable_land(&mut |c, lx, ly, b, s| h.eat(&(c.x, c.y, lx, ly, b, s)));
    h.0
}

/// Tout le domaine de la nature agrégée (AGR-1) : les mailles dormantes
/// (dernier jour rejoué, fourrage, troupeaux), la liste des mailles vivantes
/// (leurs troupeaux sont dans `faune`), le fourrage sur pied de chaque maille
/// broutée et le bilan du champ.
fn domain(sim: &Sim) -> u64 {
    let f = &sim.fauna_field;
    let mut h = Fnv::new();
    h.eat(&f.domain());
    for (z, d) in f.dormant_zones() {
        h.eat(&(z, d));
    }
    for z in f.live_zones() {
        h.eat(z);
    }
    for s in sim.rangeland.stocks() {
        h.eat(&s);
    }
    h.eat(&f.flows);
    h.0
}

/// Une ligne par composant haché (humains) et par clan ou structure (société).
fn dump_state(sim: &Sim) {
    use cairn_sim::agent::{Behavior, Physiology};
    let mut rows: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    for (e, (id, pos)) in sim.agents.query::<(&AgentId, &Position)>().iter() {
        let r = sim.agents.entity(e).unwrap();
        let mut v = vec![format!("pos {pos:?}")];
        if let Some(c) = r.get::<&Physiology>() {
            v.push(format!("physio {:?}", &*c));
        }
        if let Some(c) = r.get::<&Behavior>() {
            v.push(format!("behavior {:?}", &*c));
        }
        if let Some(c) = r.get::<&cairn_sim::memory::Memory>() {
            v.push(format!("memory {:?}", &*c));
        }
        if let Some(c) = r.get::<&cairn_sim::tech::Knowledge>() {
            v.push(format!("knowledge {:?}", &*c));
        }
        if let Some(c) = r.get::<&cairn_sim::skills::Skills>() {
            v.push(format!("skills {:?}", &*c));
        }
        if let Some(c) = r.get::<&cairn_sim::demography::Traits>() {
            v.push(format!("traits {:?}", &*c));
        }
        if let Some(c) = r.get::<&cairn_sim::exposure::Exposures>() {
            v.push(format!("exposures {:?}", &*c));
        }
        if let Some(c) = r.get::<&cairn_sim::disease::Illness>() {
            v.push(format!("illness {:?}", &*c));
        }
        rows.insert(id.0, v);
    }
    for (id, v) in rows {
        for l in v {
            eprintln!("humain {id} {l}");
        }
    }
    for (i, c) in sim.clans.iter().enumerate() {
        eprintln!("clan {i} {c:?}");
    }
    for (i, s) in sim.structures.iter().enumerate() {
        eprintln!("structure {i} {s:?}");
    }
    eprintln!("chronique {}", sim.chronicle.len());
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let cold = args.next().is_some_and(|s| s == "froid");
    let days: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(60);
    let capacity: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let probe = args.next().is_some_and(|s| s == "sonde");

    let mut sim = if capacity == 0 {
        scenario::reference(seed, cold, 135).0
    } else {
        let mut sim = Sim::new(WorldSeed(seed), capacity);
        scenario::start_on_day(&mut sim, 135);
        let home = scenario::reference_home(&mut sim, cold, scenario::reference_seed_point());
        sim.set_domain(home);
        scenario::populate(&mut sim, home, scenario::reference_agents(cold), 2);
        sim
    };
    sim.world.evict_order_probe = probe;
    // `TEMOIN_DUMP=<jour>` : écrit sur stderr, ce jour-là, la forme `Debug` de ce que
    // hachent les colonnes humains et société, pour situer un écart entre deux machines (DET).
    let dump: Option<u64> = std::env::var("TEMOIN_DUMP").ok().and_then(|s| s.parse().ok());
    println!("jour,humains,faune,societe,terre,n_humains,n_faune,chunks,evictions,domaine");
    for day in 1..=days {
        for _ in 0..TICKS_PER_DAY {
            sim.step();
        }
        println!(
            "{day},{:016x},{:016x},{:016x},{:016x},{},{},{},{},{:016x}",
            humans(&sim),
            fauna(&sim),
            society(&sim),
            land(&sim),
            sim.agents.len(),
            sim.fauna.len(),
            sim.world.loaded(),
            sim.world.evicted,
            domain(&sim)
        );
        if dump == Some(day) {
            dump_state(&sim);
        }
    }
}
