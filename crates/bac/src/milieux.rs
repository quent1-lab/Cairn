//! Les trois milieux de J1 et leurs matières brutes. **Provisoire** (pas 5) : la présence d'une
//! matière dans un milieu n'est pas sourcée (`J1-nuls.md` §4, « abondance : libre ») ; elle se fixe
//! avec la session sim au pas 6, avant toute run. La table de vacuité la donne pour chaque milieu et
//! pour le catalogue entier, pour qu'on voie ce qui en dépend.

use cairn_matiere::catalogue::MASSE_PERCUTEUR_KG;
use cairn_matiere::gestes::{BoutTalon, rayon_sphere_mm, tirer_talon};
use cairn_matiere::{Etat, Forme, MatId, Materiau, ObjId, Objet, PropId};

/// Un milieu : son nom (affichage), la température de son air (°C, pour B4), ses matières brutes.
#[derive(Debug, Clone)]
pub struct Milieu {
    pub nom: &'static str,
    pub t_air_c: f64,
    pub matieres: Vec<MatId>,
}

/// Les trois milieux provisoires, et le catalogue entier (sous le nom « tout »).
pub fn provisoires() -> Vec<Milieu> {
    let m = |v: &[u32]| v.iter().map(|i| MatId(*i)).collect();
    vec![
        Milieu { nom: "forêt tempérée", t_air_c: 10.0, matieres: m(&[0, 2, 3, 4, 5, 6, 7, 9, 10]) },
        Milieu { nom: "steppe froide", t_air_c: -10.0, matieres: m(&[1, 2, 3, 6, 7, 8, 10]) },
        Milieu { nom: "côte", t_air_c: 5.0, matieres: m(&[0, 1, 3, 6, 7, 9]) },
        Milieu { nom: "tout", t_air_c: 0.0, matieres: m(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]) },
    ]
}

/// Une roche, pour la forme brute et pour le relevé de C8a : un module et une masse volumique de pierre.
pub fn est_roche(m: &Materiau) -> bool {
    m.get(PropId::ModuleYoung).is_some() && m.get(PropId::MasseVolumique).is_some_and(|g| g.centre > 2000.0)
}

/// Les formes brutes posées pour l'espace atteignable (`J1-code.md` §2 bis) : un rognon d'1 kg par
/// roche, trois galets (masse basse, centrale, haute de la fourchette sourcée) au bord de rayon donné,
/// un humérus et un radius, un bâton, une peau, un morceau d'écorce ou d'ocre. Les masses du rognon,
/// de l'os, du bâton et de la peau sont des définitions de l'énumération, pas des hypothèses lues
/// par une loi (seule la masse du percuteur l'est).
pub fn objets_bruts(
    milieu: &Milieu,
    materiaux: &[Materiau],
    talon: BoutTalon,
    rayon_bord_galet_mm: f64,
    coups: (f64, f64),
    u: &mut dyn FnMut() -> f64,
) -> Vec<Objet> {
    let mut out = Vec::new();
    let mut id = 1u64;
    let mut ajoute = |mat: MatId, masse: f64, forme: Forme| {
        out.push(Objet { id: ObjId(id), parts: vec![(mat, masse)], forme, etat: Etat { chauffe_max_c: 20.0, humidite: 0.0, coups_recus: 0.0 }, usure: 0.0 });
        id += 1;
    };
    let vide = |r: f64| Forme { rayon_contact_mm: r, longueur_mm: 2.0 * r, coups_requis: None, arete: None, pointe: None, talon: None };
    for mat in &milieu.matieres {
        let Some(m) = materiaux.iter().find(|x| x.id == *mat) else { continue };
        if est_roche(m) {
            let rho = m.get(PropId::MasseVolumique).unwrap().centre;
            let mut rognon = vide(rayon_sphere_mm(1.0, rho));
            rognon.talon = Some(tirer_talon(talon, u));
            ajoute(*mat, 1.0, rognon);
            for masse in [MASSE_PERCUTEUR_KG.bas, MASSE_PERCUTEUR_KG.centre, MASSE_PERCUTEUR_KG.haut] {
                let mut g = vide(rayon_sphere_mm(masse, rho));
                g.arete = Some(cairn_matiere::Arete { angle_deg: 0.0, longueur_mm: g.longueur_mm, rayon_um: rayon_bord_galet_mm * 1000.0 });
                g.pointe = Some(cairn_matiere::Pointe { rayon_um: rayon_bord_galet_mm * 1000.0 });
                ajoute(*mat, masse, g);
            }
        } else if m.get(PropId::TenaciteKic).is_some() {
            // Un os long : un humérus et un radius, avec le juge de B3 au bout choisi.
            for requis in [coups.0, coups.1] {
                let mut f = vide(15.0);
                f.coups_requis = Some(requis);
                ajoute(*mat, 0.4, f);
            }
        } else {
            ajoute(*mat, 0.3, vide(15.0));
        }
    }
    out
}
