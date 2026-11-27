//! Les propriétés physiques d'un matériau : chacune a une unité fixe, une valeur centrale et sa
//! fourchette sourcée (le plan des constantes balaie la fourchette, jamais au-delà ; `J1-nuls.md`
//! §4), et sa source.

/// Un matériau, par son seul identifiant. L'ordre des identifiants est celui du catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MatId(pub u32);

/// Les propriétés connues. L'unité fait partie de l'identifiant : une propriété ne change jamais
/// d'unité.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PropId {
    /// Module d'Young, GPa.
    ModuleYoung,
    /// Ténacité K_Ic, MPa·m^½ (roche, os).
    TenaciteKic,
    /// Résistance en flexion (module de rupture), MPa.
    ResistanceFlexion,
    /// Masse volumique, kg/m³.
    MasseVolumique,
    /// Travail de rupture d'une matière molle (peau), kJ/m² (= N/mm).
    TravailRupture,
    /// Épaisseur d'une peau, mm.
    Epaisseur,
    /// Épaisseur d'un pelage, mm.
    EpaisseurPelage,
    /// Isolation thermique d'une couverture telle quelle, m²·K/W.
    Isolation,
    /// Pouvoir calorifique, tel que brûlé, MJ/kg.
    PouvoirCalorifique,
    /// Température d'une transformation de la matière par la chaleur, °C (ocre, brai).
    TemperatureTransformation,
}

impl PropId {
    pub fn unite(self) -> &'static str {
        match self {
            PropId::ModuleYoung => "GPa",
            PropId::TenaciteKic => "MPa·m^½",
            PropId::ResistanceFlexion => "MPa",
            PropId::MasseVolumique => "kg/m³",
            PropId::TravailRupture => "kJ/m²",
            PropId::Epaisseur | PropId::EpaisseurPelage => "mm",
            PropId::Isolation => "m²·K/W",
            PropId::PouvoirCalorifique => "MJ/kg",
            PropId::TemperatureTransformation => "°C",
        }
    }
}

/// Une grandeur sourcée : centre, bornes de la fourchette, source (référence de `SOURCES.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grandeur {
    pub centre: f64,
    pub bas: f64,
    pub haut: f64,
    pub source: &'static str,
}

impl Grandeur {
    /// Une fourchette ; le centre est son milieu.
    pub const fn fourchette(bas: f64, haut: f64, source: &'static str) -> Self {
        Grandeur { centre: (bas + haut) / 2.0, bas, haut, source }
    }

    /// Une valeur mesurée avec son centre propre (une moyenne ± écart).
    pub const fn mesure(centre: f64, bas: f64, haut: f64, source: &'static str) -> Self {
        Grandeur { centre, bas, haut, source }
    }
}

/// Un matériau : un identifiant et ses propriétés, rangées par identifiant de propriété (une seule
/// valeur par propriété). Pas de nom.
#[derive(Debug, Clone, PartialEq)]
pub struct Materiau {
    pub id: MatId,
    proprietes: Vec<(PropId, Grandeur)>,
}

impl Materiau {
    /// Construit un matériau ; les propriétés sont rangées, une propriété en double est une erreur
    /// de catalogue.
    pub fn new(id: MatId, mut proprietes: Vec<(PropId, Grandeur)>) -> Self {
        proprietes.sort_by_key(|(p, _)| *p);
        assert!(proprietes.windows(2).all(|w| w[0].0 != w[1].0), "propriété en double dans {id:?}");
        for (p, g) in &proprietes {
            assert!(g.bas <= g.centre && g.centre <= g.haut, "{id:?} {p:?} : centre hors de sa fourchette");
        }
        Materiau { id, proprietes }
    }

    pub fn get(&self, p: PropId) -> Option<Grandeur> {
        self.proprietes.binary_search_by_key(&p, |(q, _)| *q).ok().map(|i| self.proprietes[i].1)
    }

    pub fn proprietes(&self) -> &[(PropId, Grandeur)] {
        &self.proprietes
    }
}
