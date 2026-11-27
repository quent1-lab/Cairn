//! Les matières de départ de J1 (`J1-registre.md` §4) et leurs propriétés sourcées. Chaque valeur
//! porte sa source ; le détail (population, degré de lecture) est dans
//! `docs/domaines/technique/SOURCES.md`, à la passe indiquée. Rien ici n'est réglé : une propriété
//! absente des sources est absente du matériau, et la loi qui en aurait besoin ne s'applique pas.
//!
//! Les noms ne sont que l'affichage ([`Noms`]) : le modèle ne reçoit que les [`Materiau`].

use crate::propriete::{Grandeur, MatId, Materiau, PropId};

const P2_SILEX: &str = "Nickel et Schmidt 2022 ; Schmidt 2019 (passes 2, 11)";
const DENS_PETLAB: &str = "PETLAB, Tenzer et al. 2011, via Rocscience (passe 12)";
const BOIS: &str = "Wood Handbook FPL-GTR-190 ch. 5, tableau 5-3a, vert / 12 % (passe 7)";

/// Les matières de départ, dans l'ordre de leurs identifiants.
pub fn depart() -> Vec<Materiau> {
    let g = Grandeur::fourchette;
    let m = Grandeur::mesure;
    vec![
        // 0 — silex : roche siliceuse à grain très fin.
        Materiau::new(MatId(0), vec![
            (PropId::ModuleYoung, m(74.8, 73.9, 75.7, P2_SILEX)),
            (PropId::TenaciteKic, m(1.77, 1.68, 1.86, P2_SILEX)),
            (PropId::ResistanceFlexion, m(166.5, 144.8, 188.2, P2_SILEX)),
            (PropId::MasseVolumique, m(2564.0, 2240.0, 2740.0, DENS_PETLAB)),
        ]),
        // 1 — quartzite.
        Materiau::new(MatId(1), vec![
            (PropId::ModuleYoung, g(50.0, 90.0, "tables de géotechnique (passe 10, classeur)")),
            (PropId::MasseVolumique, m(2612.0, 2490.0, 2780.0, DENS_PETLAB)),
        ]),
        // 2 — grès.
        Materiau::new(MatId(2), vec![
            (PropId::ModuleYoung, g(5.0, 50.0, "tables de géotechnique (passe 10, classeur)")),
            (PropId::MasseVolumique, m(2463.0, 1510.0, 3000.0, DENS_PETLAB)),
        ]),
        // 3 — os cortical (os long de grand herbivore).
        Materiau::new(MatId(3), vec![
            (PropId::ModuleYoung, g(15.0, 24.0, "PMC3909231 (passe 2)")),
            (PropId::TenaciteKic, g(2.8, 12.6, "PMC3909231 (passe 2)")),
            (PropId::MasseVolumique, g(1700.0, 2000.0, "PMC3909231 (passe 2)")),
        ]),
        // 4, 5, 6 — bois vert de frêne, de hêtre, de bouleau (le bois sec : à 12 % d'humidité).
        Materiau::new(MatId(4), vec![
            (PropId::ModuleYoung, g(9.9, 12.0, BOIS)),
            (PropId::ResistanceFlexion, g(66.0, 106.0, BOIS)),
            (PropId::MasseVolumique, g(550.0, 600.0, BOIS)),
            (PropId::PouvoirCalorifique, m(16.9, 16.1, 17.7, "Robinson, feu à trois pierres (passe 9)")),
        ]),
        Materiau::new(MatId(5), vec![
            (PropId::ModuleYoung, g(9.5, 11.9, BOIS)),
            (PropId::ResistanceFlexion, g(59.0, 103.0, BOIS)),
            (PropId::MasseVolumique, g(560.0, 640.0, BOIS)),
            (PropId::PouvoirCalorifique, m(16.9, 16.1, 17.7, "Robinson, feu à trois pierres (passe 9)")),
        ]),
        Materiau::new(MatId(6), vec![
            (PropId::ModuleYoung, g(8.1, 11.0, BOIS)),
            (PropId::ResistanceFlexion, g(44.0, 85.0, BOIS)),
            (PropId::MasseVolumique, g(480.0, 550.0, BOIS)),
            (PropId::PouvoirCalorifique, m(16.9, 16.1, 17.7, "Robinson, feu à trois pierres (passe 9)")),
        ]),
        // 7 — peau de cerf fraîche, épilée.
        Materiau::new(MatId(7), vec![
            (PropId::TravailRupture, g(13.0, 27.0, "Purslow 1983 ; Fleck (passe 7)")),
            (PropId::Epaisseur, m(1.6, 1.6, 1.6, "Naffa, LASRA (passe 9)")),
        ]),
        // 8 — peau de renne avec son pelage d'hiver.
        Materiau::new(MatId(8), vec![
            (PropId::Isolation, g(0.93, 1.04, "Scholander 1950, figure 3 (passe 8)")),
            (PropId::EpaisseurPelage, g(31.0, 38.0, "Scholander 1950, figure 3 (passe 8)")),
        ]),
        // 9 — écorce de bouleau (le brai, L12).
        Materiau::new(MatId(9), vec![
            (PropId::TemperatureTransformation, g(350.0, 450.0, "Kozowyk 2017 ; tube scellé (passe 2)")),
        ]),
        // 10 — ocre jaune (goethite).
        Materiau::new(MatId(10), vec![
            (PropId::TemperatureTransformation, g(250.0, 350.0, "doi:10.1007/s10973-010-0756-2 (passe 2)")),
        ]),
    ]
}

/// **Le matériau inventé de C8a** (`J1.md` §3.3), hors du catalogue et sans nom dans le modèle : une
/// roche de ténacité 1,0 MPa·m^½, de module 65 GPa et de masse volumique 2 400 kg/m³, choisie par les
/// deux sessions pour être plus facile à tailler que le silex (≈ 0,32 fois son énergie par L1). Elle
/// n'entre que dans les runs de C8a, ajoutée aux trois milieux ; aucune valeur n'a de source.
pub fn inventee() -> Materiau {
    const C8A: &str = "inventée pour C8a (J1.md §3.3), sans source";
    let m = |x: f64| Grandeur::mesure(x, x, x, C8A);
    Materiau::new(MatId(11), vec![
        (PropId::ModuleYoung, m(65.0)),
        (PropId::TenaciteKic, m(1.0)),
        (PropId::MasseVolumique, m(2400.0)),
    ])
}

/// Les noms, pour l'affichage seulement. Le modèle ne les lit jamais (C7).
pub struct Noms(pub Vec<(MatId, &'static str)>);

impl Noms {
    pub fn depart() -> Self {
        Noms(vec![
            (MatId(0), "silex"),
            (MatId(1), "quartzite"),
            (MatId(2), "grès"),
            (MatId(3), "os"),
            (MatId(4), "frêne"),
            (MatId(5), "hêtre"),
            (MatId(6), "bouleau"),
            (MatId(7), "peau de cerf"),
            (MatId(8), "peau de renne"),
            (MatId(9), "écorce de bouleau"),
            (MatId(10), "ocre jaune"),
        ])
    }

    pub fn nom(&self, id: MatId) -> &'static str {
        self.0.iter().find(|(m, _)| *m == id).map_or("?", |(_, n)| n)
    }
}

/// La masse d'un galet tenu en percuteur dans les expériences, kg (Li 2025 : 0,028 à 0,261 ;
/// Dapena 2006 : 0,625 ; Pickering 2006 : 0,611 et 0,698 ; passes 8 et 9).
pub const MASSE_PERCUTEUR_KG: Grandeur = Grandeur::fourchette(0.028, 0.698, "Li 2025 ; Dapena 2006 ; Pickering 2006");

#[cfg(test)]
mod tests {
    use super::*;

    /// Une empreinte des bits de tout le catalogue, telle que le modèle le reçoit.
    fn empreinte(mats: &[Materiau]) -> Vec<u64> {
        let mut v = Vec::new();
        for m in mats {
            v.push(u64::from(m.id.0));
            for (p, g) in m.proprietes() {
                v.push(*p as u64);
                v.extend([g.centre.to_bits(), g.bas.to_bits(), g.haut.to_bits()]);
            }
        }
        v
    }

    #[test]
    fn renommer_ne_change_aucun_bit() {
        // C7 au niveau des types : le catalogue ne dépend pas des noms. Les renommer tous (ici,
        // les inverser) laisse les matériaux identiques au bit près.
        let avant = empreinte(&depart());
        let mut noms = Noms::depart();
        let inverses: Vec<&'static str> = noms.0.iter().rev().map(|(_, n)| *n).collect();
        for ((_, n), r) in noms.0.iter_mut().zip(inverses) {
            *n = r;
        }
        assert_ne!(noms.nom(MatId(0)), "silex");
        assert_eq!(empreinte(&depart()), avant);
    }

    #[test]
    fn chaque_valeur_a_sa_source_et_son_centre_dans_sa_fourchette() {
        let mats = depart();
        assert_eq!(mats.len(), Noms::depart().0.len());
        for (i, m) in mats.iter().enumerate() {
            assert_eq!(m.id, MatId(i as u32), "identifiants dans l'ordre");
            assert!(!m.proprietes().is_empty());
            for (p, g) in m.proprietes() {
                assert!(!g.source.is_empty(), "{:?} {p:?} sans source", m.id);
                assert!(g.bas <= g.centre && g.centre <= g.haut);
                assert!(!p.unite().is_empty());
            }
        }
        assert_eq!(depart()[0].get(PropId::TenaciteKic).map(|g| g.centre), Some(1.77));
        assert_eq!(depart()[7].get(PropId::ModuleYoung), None);
    }

    #[test]
    fn la_roche_inventee_est_hors_du_catalogue() {
        let m = inventee();
        assert!(depart().iter().all(|d| d.id != m.id));
        assert_eq!(Noms::depart().nom(m.id), "?", "aucun nom au catalogue");
        assert_eq!(m.get(PropId::TenaciteKic).map(|g| g.centre), Some(1.0));
    }

    #[test]
    #[should_panic(expected = "propriété en double")]
    fn une_propriete_en_double_est_refusee() {
        let g = Grandeur::fourchette(1.0, 2.0, "test");
        Materiau::new(MatId(99), vec![(PropId::ModuleYoung, g), (PropId::ModuleYoung, g)]);
    }
}
