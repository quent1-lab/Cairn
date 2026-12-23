//! AGR — les extinctions dans le domaine de la nature agrégée, sans humains.
//!
//! Le domaine fini de la scène de référence (même foyer, mêmes 10 000 mailles) rejoué jour par
//! jour depuis sa création au soir du jour 0, sans aucun humain. Chaque jour, les couples
//! (maille, espèce) présents la veille et absents ce jour (une extinction : une maille du champ
//! seul ne reçoit rien) ; une ligne par an et par espèce, et le nombre de troupeaux.
//!
//! Le 4ᵉ argument `decale` multiplie, au jour 0, les têtes de chaque troupeau par un facteur tiré
//! par maille, log-uniforme entre 1/4 et 4 (au moins une tête) : un départ qui n'est plus le même
//! partout. Il sert à savoir si une vague d'extinctions commune à toutes les mailles vient de leur
//! départ en phase (run longue au bord, vague des gazelles des ans 30-40).
//!
//! Le 5ᵉ argument décale l'horloge : toutes les mailles, créées dans le même état, commencent à
//! vivre au jour `décalage` au lieu du jour 0 (contre-lecture du 2026-11-25, point 1 : la vague
//! suit-elle le calendrier, un forçage, ou le temps écoulé depuis le départ ?). Les années du CSV
//! comptent depuis ce départ.
//!
//! Colonnes `tetes`, `mailles` et `partagees` (NIC, observation) : les têtes de l'espèce dans
//! tout le domaine, le nombre de mailles où elle vit, et parmi elles celles où vit aussi une autre
//! espèce d'herbivore, au soir du dernier jour de l'année. Une ligne `#f,an,kg` : le fourrage sur
//! pied de tout le domaine ce soir-là.
//!
//! Lignes `#c,an,espece,t0,t1,t2,t3` et `#fc,an,f0,f1,f2,f3` (HER, observation) : les têtes de
//! l'espèce et le fourrage sur pied, ce même soir, par classe de jours froids de la maille
//! (`Rangeland::cold_days`, jours de l'année moyenne au plus le seuil de pousse) : 0 (sans hiver),
//! 1-90, 91-180, plus de 180. Le fourrage s'y perd lentement ces jours-là ; le total du domaine
//! mêle des mailles où HER joue en sens contraires.
//!
//! Avec `CAIRN_MOIS=1`, des lignes `#h,an,espece,mois,tetes_jours,rationnes,part,habitat,morts_faim`
//! (HER, observation, `FaunaField::months`) : par espèce et par mois de l'année (0 = cœur de
//! l'hiver au nord), les têtes·jours, la part rationnée (fourrage < demande), la part du fourrage
//! et le facteur d'habitat moyens, et les adultes morts de faim.
//!
//! `cargo run --release -p cairn-sim --example extinctions_champ -- [seed] [tempere|froid] [jours] [temoin|decale] [décalage]`

use cairn_core::Portable;
use cairn_core::DAYS_PER_YEAR;
use cairn_core::rng::Pcg32;
use cairn_sim::{Sim, scenario};
use std::collections::BTreeMap;

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(42);
    let cold = args.next().is_some_and(|s| s == "froid");
    let days: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(225);
    let shifted = args.next().is_some_and(|s| s == "decale");
    let offset: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);

    let mut sim = Sim::new(cairn_core::WorldSeed(seed), scenario::REFERENCE_CAPACITY);
    let home = scenario::reference_home(&mut sim, cold, scenario::reference_seed_point());
    sim.set_domain(home);
    if shifted {
        let zones: Vec<(i64, i64)> = sim.fauna_field.domain().expect("domaine").zones().collect();
        for z in zones {
            let mut rng = Pcg32::new(seed ^ 0x5eed_dec0, (z.0 as u64).wrapping_mul(1_000_003) ^ z.1 as u64);
            let f = 4f32.powf_p(2.0 * rng.next_f32() - 1.0);
            if let Some(d) = sim.fauna_field.dormant_mut(z) {
                for h in &mut d.herds {
                    let k = f.max(1.0 / h.population);
                    h.scale_classes(k);
                    h.population *= k;
                }
            }
        }
    }
    if offset > 0 {
        let zones: Vec<(i64, i64)> = sim.fauna_field.domain().expect("domaine").zones().collect();
        for z in zones {
            if let Some(d) = sim.fauna_field.dormant_mut(z) {
                d.day = offset;
            }
        }
    }
    let mut names: BTreeMap<u32, String> = BTreeMap::new();
    let masks = |sim: &Sim, names: &mut BTreeMap<u32, String>| -> (BTreeMap<(i64, i64), u32>, usize) {
        let mut m = BTreeMap::new();
        let mut n = 0;
        for (z, d) in sim.fauna_field.dormant_zones() {
            let mut bits = 0u32;
            for h in d.herds.iter().filter(|h| h.population > 0.0) {
                let b = h.species as u32;
                names.entry(b).or_insert_with(|| format!("{:?}", h.species));
                bits |= 1 << b;
                n += 1;
            }
            m.insert(*z, bits);
        }
        (m, n)
    };
    let (mut prev, n0) = masks(&sim, &mut names);
    println!("# seed {seed} {} {} décalage {offset} ; troupeaux au jour 0 : {n0}", if cold { "froid" } else { "tempere" }, if shifted { "decale" } else { "temoin" });
    println!("an,espece,extinctions,troupeaux,tetes,mailles,partagees");
    let mut year: BTreeMap<u32, u64> = BTreeMap::new();
    let s = sim.world.seed();
    if std::env::var("CAIRN_MOIS").is_ok_and(|v| v == "1") {
        sim.fauna_field.months = Some(BTreeMap::new());
    }
    // La classe de jours froids de chaque maille (HER, observation).
    let zones: Vec<(i64, i64)> = sim.fauna_field.domain().expect("domaine").zones().collect();
    let class: BTreeMap<(i64, i64), usize> = zones
        .iter()
        .map(|&z| {
            let n = sim.rangeland.cold_days(sim.world.worldgen(), &sim.climate, z);
            (z, match n { 0 => 0, 1..=90 => 1, 91..=180 => 2, _ => 3 })
        })
        .collect();
    let mut zones_per_class = [0u32; 4];
    for c in class.values() {
        zones_per_class[*c] += 1;
    }
    println!("#zc,{},{},{},{}", zones_per_class[0], zones_per_class[1], zones_per_class[2], zones_per_class[3]);
    for day in 1..=days {
        sim.fauna_field.replay_domain(sim.world.worldgen(), &sim.climate, &mut sim.rangeland, s, offset + day);
        let (now, n) = masks(&sim, &mut names);
        for (z, m) in &now {
            let lost = prev.get(z).copied().unwrap_or(0) & !m;
            for b in 0..32 {
                if lost & (1 << b) != 0 {
                    *year.entry(b).or_default() += 1;
                }
            }
        }
        prev = now;
        if day % DAYS_PER_YEAR == 0 || day == days {
            let mut heads: BTreeMap<u32, (f64, u64, u64)> = BTreeMap::new();
            let mut forage = 0.0f64;
            let mut by_class: BTreeMap<u32, [f64; 4]> = BTreeMap::new();
            let mut forage_class = [0.0f64; 4];
            for (z, d) in sim.fauna_field.dormant_zones() {
                forage += f64::from(d.stock[0] + d.stock[1]);
                let c = class.get(z).copied().unwrap_or(0);
                forage_class[c] += f64::from(d.stock[0] + d.stock[1]);
                let mut seen = 0u32;
                for h in d.herds.iter().filter(|h| h.population > 0.0) {
                    let b = h.species as u32;
                    heads.entry(b).or_default().0 += f64::from(h.population);
                    by_class.entry(b).or_default()[c] += f64::from(h.population);
                    seen |= 1 << b;
                }
                for b in 0..32u32 {
                    if seen & (1 << b) != 0 {
                        let e = heads.entry(b).or_default();
                        e.1 += 1;
                        e.2 += u64::from(seen & !(1 << b) != 0);
                    }
                }
            }
            for (b, name) in &names {
                let (t, m, p) = heads.get(b).copied().unwrap_or_default();
                println!("{},{name},{},{n},{t:.0},{m},{p}", day.div_ceil(DAYS_PER_YEAR), year.get(b).copied().unwrap_or(0));
            }
            println!("#f,{},{forage:.0}", day.div_ceil(DAYS_PER_YEAR));
            for (b, name) in &names {
                let t = by_class.get(b).copied().unwrap_or_default();
                println!("#c,{},{name},{:.0},{:.0},{:.0},{:.0}", day.div_ceil(DAYS_PER_YEAR), t[0], t[1], t[2], t[3]);
            }
            let f = forage_class;
            println!("#fc,{},{:.0},{:.0},{:.0},{:.0}", day.div_ceil(DAYS_PER_YEAR), f[0], f[1], f[2], f[3]);
            if let Some(m) = sim.fauna_field.months.as_mut() {
                for (&(b, mo), e) in m.iter() {
                    let name = names.get(&b).cloned().unwrap_or_else(|| b.to_string());
                    let w = e[0].max(1e-9);
                    println!("#h,{},{name},{mo},{:.0},{:.4},{:.4},{:.4},{:.1}", day.div_ceil(DAYS_PER_YEAR), e[0], e[1] / w, e[2] / w, e[3] / w, e[4]);
                }
                m.clear();
            }
            year.clear();
        }
    }
}
