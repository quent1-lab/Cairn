//! C9 (`J1.md` §3.1) : le balayage des lois en fonction pure, bords des domaines compris. Chaque
//! entrée d'une loi parcourt une plage qui déborde son domaine (les autres entrées à une valeur
//! typique), au pas de 1 % (multiplicatif) ; une **variation suspecte** est un pas de 1 % plus de deux
//! fois plus haut que ses deux voisins. Autour d'elle, on repasse au pas de 0,1 % : c'est un **saut** si
//! le plus haut des dix petits pas vaut au moins la moitié du pas de 1 % (une rampe se divise par ≈ 10).
//!
//! Les seuils tout ou rien des gestes (l'éclat naît si l'énergie du coup suffit, l'os cède à son
//! nombre de coups) sont des comparaisons physiques sourcées, hors de ce balayage : on balaie les
//! grandeurs continues que les lois rendent.
//!
//! Usage : cargo run --release -p cairn-matiere --example c9_balayage

use cairn_core::Portable;
use cairn_matiere::lois::{l1_eclat, l2_choc, l3_coup, l4_amorce, l6_os, l7_bilan, l8_feu, l9_foudre, l10_chauffe_silex, l11_ocre, l12_brai};

/// Une grandeur balayée : son nom, sa plage (dans l'unité du balayage, strictement positive), et la
/// fonction qui rend la sortie de la loi pour une valeur de cette plage.
struct Balayage<'a> {
    nom: String,
    bas: f64,
    haut: f64,
    f: Box<dyn Fn(f64) -> f64 + 'a>,
}

/// Les sauts trouvés (position dans l'unité du balayage, hauteur au pas de 1 %, au pas de 0,1 %) et le
/// nombre de variations suspectes.
fn balayer(b: &Balayage) -> (usize, Vec<(f64, f64, f64)>) {
    let n = ((b.haut / b.bas).ln_p() / 1.01f64.ln_p()).ceil() as usize;
    let x = |i: usize| b.bas * 1.01f64.powi_p(i as i32);
    let d: Vec<f64> = (0..n).map(|i| ((b.f)(x(i + 1)) - (b.f)(x(i))).abs()).collect();
    let echelle = (0..=n).map(|i| (b.f)(x(i)).abs()).fold(0.0, f64::max).max(1e-300);
    let mut suspects = 0;
    let mut sauts = Vec::new();
    for i in 0..n {
        let voisin = |j: Option<usize>| j.and_then(|j| d.get(j)).copied().unwrap_or(0.0);
        if d[i] <= 1e-9 * echelle || d[i] <= 2.0 * voisin(i.checked_sub(1)).max(voisin(Some(i + 1))) {
            continue;
        }
        suspects += 1;
        let pas = (1.01f64).powf_p(0.1);
        let fin = (0..10).map(|j| ((b.f)(x(i) * pas.powi_p(j + 1)) - (b.f)(x(i) * pas.powi_p(j))).abs()).fold(0.0, f64::max);
        if fin >= 0.5 * d[i] {
            sauts.push((x(i), d[i], fin));
        }
    }
    (suspects, sauts)
}

/// Le contrôle du détecteur, avant toute loi : une marche doit donner un saut ; une rampe raide, un
/// coude et une rampe bornée n'en donnent aucun.
fn controle() {
    let cas: [(&str, Box<dyn Fn(f64) -> f64>, usize); 4] = [
        ("marche", Box::new(|x| if x < 5.0 { 1.0 } else { 2.0 }), 1),
        ("rampe raide sur 0,3 %", Box::new(|x: f64| ((x - 5.0) / 0.015).clamp(0.0, 1.0)), 0),
        ("coude", Box::new(|x: f64| (x - 5.0).max(0.0)), 0),
        ("rampe bornée sur 10 %", Box::new(|x: f64| ((x - 5.0) / 0.5).clamp(0.0, 1.0)), 0),
    ];
    for (nom, f, attendu) in cas {
        let (s, sauts) = balayer(&Balayage { nom: nom.into(), bas: 1.0, haut: 20.0, f });
        println!("contrôle {nom:<24} : {s} suspecte(s), {} saut(s) (attendu {attendu})", sauts.len());
        assert_eq!(sauts.len(), attendu, "le détecteur se trompe sur « {nom} »");
    }
}

fn main() {
    controle();
    let k_k = 273.15; // les températures de l'air se balaient en kelvins (positives)
    let mut v: Vec<Balayage> = Vec::new();
    let mut ajoute = |nom: &str, bas: f64, haut: f64, f: Box<dyn Fn(f64) -> f64>| v.push(Balayage { nom: nom.into(), bas, haut, f });

    // L1, l'éclat : talon (domaine 1,5-19 mm), angle (55-95°), ténacité ; masse et force.
    ajoute("L1 masse(PD mm)", 0.75, 40.0, Box::new(|x| l1_eclat::eclat(x, 70.0, 1.77).masse_g));
    ajoute("L1 force(PD mm)", 0.75, 40.0, Box::new(|x| l1_eclat::eclat(x, 70.0, 1.77).force_n));
    ajoute("L1 masse(EPA °)", 30.0, 130.0, Box::new(|x| l1_eclat::eclat(6.0, x, 1.77).masse_g));
    ajoute("L1 force(EPA °)", 30.0, 130.0, Box::new(|x| l1_eclat::eclat(6.0, x, 1.77).force_n));
    ajoute("L1 force(K_Ic)", 0.4, 4.0, Box::new(|x| l1_eclat::eclat(6.0, 70.0, x).force_n));
    ajoute("L1 énergie requise(PD mm)", 0.75, 40.0, Box::new(|x| l1_eclat::energie_requise_j(x, 1.77, 2.5)));
    ajoute("L1 énergie requise(K_Ic)", 0.4, 4.0, Box::new(|x| l1_eclat::energie_requise_j(6.0, x, 2.5)));
    ajoute("L1 énergie requise(k)", 1.5, 3.5, Box::new(|x| l1_eclat::energie_requise_j(10.0, 1.77, x)));
    // L2, le choc.
    ajoute("L2 force(masse kg)", 0.01, 2.0, Box::new(|x| l2_choc::choc(x, 6.6, 30.0, 60.0, 75.0).force_max_n));
    ajoute("L2 force(vitesse m/s)", 2.0, 15.0, Box::new(|x| l2_choc::choc(0.36, x, 30.0, 60.0, 75.0).force_max_n));
    ajoute("L2 force(rayon mm)", 2.0, 100.0, Box::new(|x| l2_choc::choc(0.36, 6.6, x, 60.0, 75.0).force_max_n));
    ajoute("L2 force(E percuteur GPa)", 2.0, 150.0, Box::new(|x| l2_choc::choc(0.36, 6.6, 30.0, x, 75.0).force_max_n));
    ajoute("L2 enfoncement(E bloc GPa)", 2.0, 150.0, Box::new(|x| l2_choc::choc(0.36, 6.6, 30.0, 60.0, x).enfoncement_mm));
    // L3, le coup.
    ajoute("L3 énergie(masse kg)", 0.01, 2.0, Box::new(|x| l3_coup::energie(x, 6.6)));
    ajoute("L3 énergie(vitesse m/s)", 2.0, 15.0, Box::new(|x| l3_coup::energie(0.36, x)));
    // L4, l'amorce (bord du domaine : 5 µm).
    ajoute("L4 force(rayon µm)", 0.2, 500.0, Box::new(|x| l4_amorce::amorce(x, 10.0, 1.6, 20.0).force_n));
    ajoute("L4 force(émoussé µm)", 2.0, 50.0, Box::new(|x| l4_amorce::amorce(2.2, x, 1.6, 20.0).force_n));
    ajoute("L4 force(épaisseur mm)", 0.3, 10.0, Box::new(|x| l4_amorce::amorce(2.2, 10.0, x, 20.0).force_n));
    ajoute("L4 force(travail kJ/m²)", 5.0, 60.0, Box::new(|x| l4_amorce::amorce(2.2, 10.0, 1.6, x).force_n));
    // L6, l'os.
    ajoute("L6 équivalents(énergie J)", 1.0, 100.0, Box::new(|x| l6_os::bris(&[x], 24.9, 2.0).equivalents));
    ajoute("L6 équivalents(coup de référence J)", 10.0, 60.0, Box::new(|x| l6_os::bris(&[20.0], x, 2.0).equivalents));
    // L7, le bilan : air de −50 à 40 °C, en kelvins.
    for (sortie, g) in [
        ("solde", (|b: l7_bilan::Bilan| b.solde) as fn(l7_bilan::Bilan) -> f64),
        ("perte sèche", |b| b.perte_seche),
        ("pertes insensibles", |b| b.pertes_insensibles),
    ] {
        ajoute(&format!("L7 {sortie}(air K)"), k_k - 50.0, k_k + 40.0, Box::new(move |x| g(l7_bilan::bilan(65.0, x - k_k, 750.0, 0.15, 0.0))));
        ajoute(&format!("L7 {sortie}(isolation m²K/W)"), 0.01, 3.0, Box::new(move |x| g(l7_bilan::bilan(65.0, 0.0, 750.0, x, 0.0))));
        ajoute(&format!("L7 {sortie}(vapeur Pa)"), 50.0, 5000.0, Box::new(move |x| g(l7_bilan::bilan(65.0, 0.0, x, 0.15, 0.0))));
        ajoute(&format!("L7 {sortie}(activité W/m²)"), 40.0, 300.0, Box::new(move |x| g(l7_bilan::bilan(x, 0.0, 750.0, 0.15, 0.0))));
        ajoute(&format!("L7 {sortie}(gain W/m²)"), 1.0, 500.0, Box::new(move |x| g(l7_bilan::bilan(65.0, 0.0, 750.0, 0.15, x))));
    }
    // L8, le feu (bord du domaine : 1 m).
    ajoute("L8 puissance(débit kg/h)", 0.5, 10.0, Box::new(|x| l8_feu::puissance_w(x, 16.9)));
    ajoute("L8 flux(distance m)", 0.2, 20.0, Box::new(|x| l8_feu::flux_recu(30_000.0, 0.2, x).0));
    ajoute("L8 durée(bois kg)", 0.1, 100.0, Box::new(|x| l8_feu::duree_h(x, 2.1)));
    // L9, la foudre.
    ajoute("L9 départs(aire km²)", 1.0, 5000.0, Box::new(|x| l9_foudre::departs_par_an(x, 0.94, 1.0)));
    ajoute("L9 départs(densité /km²/an)", 0.05, 10.0, Box::new(|x| l9_foudre::departs_par_an(210.0, x, 1.0)));
    // L10, la chauffe du silex (domaine 110-350 °C, roche 1,2-1,85).
    ajoute("L10 K_Ic(chauffe °C)", 20.0, 1000.0, Box::new(|x| l10_chauffe_silex::kic_apres_chauffe(1.77, x).0));
    ajoute("L10 K_Ic(K_Ic non chauffé)", 0.5, 3.0, Box::new(|x| l10_chauffe_silex::kic_apres_chauffe(x, 250.0).0));
    // L11, l'ocre ; L12, le brai.
    ajoute("L11 part(chauffe °C)", 20.0, 1000.0, Box::new(|x| l11_ocre::part_transformee(x, 250.0, 350.0)));
    ajoute("L12 brai(chauffe °C)", 20.0, 1000.0, Box::new(|x| l12_brai::brai_g(100.0, x)));
    ajoute("L12 brai(écorce g)", 1.0, 1000.0, Box::new(|x| l12_brai::brai_g(x, 400.0)));

    let mut total_sauts = 0;
    let mut total_suspects = 0;
    for b in &v {
        let (s, sauts) = balayer(b);
        total_suspects += s;
        total_sauts += sauts.len();
        let detail: Vec<String> = sauts.iter().map(|(x, d1, d01)| format!("à {x:.4} : {d1:.3e} au pas de 1 %, {d01:.3e} au pas de 0,1 %")).collect();
        println!("{:<40} [{} ; {}] : {s} suspecte(s), {} saut(s) {}", b.nom, b.bas, b.haut, sauts.len(), detail.join(" ; "));
    }
    println!("C9 : {} grandeurs balayées, {total_suspects} variation(s) suspecte(s), {total_sauts} saut(s)", v.len());
}
