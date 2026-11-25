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
//! espèce d'herbivore, au soir du dernier jour de l'année. Une ligne `#f,an,jeune,ancien` : le
//! fourrage sur pied de tout le domaine ce soir-là (kg). Une ligne `#o,an,pianka,n` : le
//! recouvrement de régime (Pianka) entre la gazelle (tout jeune) et ceux qui mangent les deux (au
//! prorata du sur-pied, part du jeune y : y / √(y² + (1 − y)²)), moyen sur les soirs de l'année et
//! les `n` couples (maille, soir) où ils vivent ensemble. Une ligne
//! `#d,an,pianka_mange,faim,depasse` (pré-mortem de NIC) : le même recouvrement calculé sur ce qui
//! est **mangé** dans les mailles partagées (kg de jeune et d'ancien pris par les grands), la part
//! des ticks où la gazelle trouve moins de la moitié de sa ration, et la part des ticks partagés où
//! la demande des grands dépasse à elle seule le sur-pied. Une ligne `#m,an,…` : la part de ration
//! trouvée par la gazelle, mois par mois (jour / 30), puis ses extinctions mois par mois.
//!
//! `cargo run --release -p cairn-sim --example extinctions_champ -- [seed] [tempere|froid] [jours] [temoin|decale] [décalage]`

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
            let f = 4f32.powf(2.0 * rng.next_f32() - 1.0);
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
    let (mut pianka, mut pianka_n) = (0.0f64, 0u64);
    let mut flows0 = sim.fauna_field.flows;
    let mut month_ext = [0u64; 12];
    let s = sim.world.seed();
    for day in 1..=days {
        sim.fauna_field.replay_domain(sim.world.worldgen(), &sim.climate, &mut sim.rangeland, s, offset + day);
        let (now, n) = masks(&sim, &mut names);
        for (z, m) in &now {
            let lost = prev.get(z).copied().unwrap_or(0) & !m;
            for b in 0..32 {
                if lost & (1 << b) != 0 {
                    *year.entry(b).or_default() += 1;
                    if b == cairn_sim::fauna::Species::Gazelle as u32 {
                        month_ext[((offset + day) % 360 / 30) as usize] += 1;
                    }
                }
            }
        }
        prev = now;
        for (_, d) in sim.fauna_field.dormant_zones() {
            let alive = |p: fn(cairn_sim::fauna::Species) -> bool| d.herds.iter().any(|h| h.population > 0.0 && p(h.species));
            if alive(|s| s == cairn_sim::fauna::Species::Gazelle) && alive(|s| s.eats_old_forage()) && d.stock.total() > 0.0 {
                let y = f64::from(d.stock.young / d.stock.total());
                pianka += y / (y * y + (1.0 - y) * (1.0 - y)).sqrt();
                pianka_n += 1;
            }
        }
        if day % 360 == 0 || day == days {
            let mut heads: BTreeMap<u32, (f64, u64, u64)> = BTreeMap::new();
            let (mut young, mut old) = (0.0f64, 0.0f64);
            for (_, d) in sim.fauna_field.dormant_zones() {
                young += f64::from(d.stock.young);
                old += f64::from(d.stock.old);
                let mut seen = 0u32;
                for h in d.herds.iter().filter(|h| h.population > 0.0) {
                    let b = h.species as u32;
                    heads.entry(b).or_default().0 += f64::from(h.population);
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
                println!("{},{name},{},{n},{t:.0},{m},{p}", day.div_ceil(360), year.get(b).copied().unwrap_or(0));
            }
            println!("#f,{},{young:.0},{old:.0}", day.div_ceil(360));
            println!("#o,{},{:.3},{pianka_n}", day.div_ceil(360), if pianka_n > 0 { pianka / pianka_n as f64 } else { f64::NAN });
            (pianka, pianka_n) = (0.0, 0);
            let f = sim.fauna_field.flows;
            let dk = |k: usize| f.diet_kg[k] - flows0.diet_kg[k];
            let (qy, qo) = (dk(1), dk(2));
            let eaten_pianka = if qy + qo > 0.0 { qy / (qy * qy + qo * qo).sqrt() } else { f64::NAN };
            let ratio = |a: u64, b: u64| if b > 0 { a as f64 / b as f64 } else { f64::NAN };
            let hungry = ratio(f.small_ticks[1] - flows0.small_ticks[1], f.small_ticks[0] - flows0.small_ticks[0]);
            let over = ratio(f.shared_ticks[1] - flows0.shared_ticks[1], f.shared_ticks[0] - flows0.shared_ticks[0]);
            println!("#d,{},{eaten_pianka:.3},{hungry:.3},{over:.3}", day.div_ceil(360));
            let months: Vec<String> = (0..12)
                .map(|m| {
                    let w = f.small_month_kg[m][0] - flows0.small_month_kg[m][0];
                    let e = f.small_month_kg[m][1] - flows0.small_month_kg[m][1];
                    if w > 0.0 { format!("{:.2}", e / w) } else { "nan".into() }
                })
                .collect();
            let ext: Vec<String> = month_ext.iter().map(|x| x.to_string()).collect();
            println!("#m,{},{},{}", day.div_ceil(360), months.join(","), ext.join(","));
            flows0 = f;
            month_ext = [0; 12];
            year.clear();
        }
    }
}
