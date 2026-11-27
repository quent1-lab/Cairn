//! Les objets : un ou plusieurs matériaux, une forme naïve, un état, une usure
//! (`ARCHITECTURE.md` §1). Un objet porté a une identité : cet outil-là s'use, se perd, se donne.
//!
//! La forme ne dit que ce que les lois du registre lisent : l'arête et la pointe (L4 : leur rayon),
//! le talon d'un bloc qu'on taille (L1 : épaisseur et angle), la taille caractéristique d'un
//! percuteur (L2 : son rayon) et la masse (L3).

use crate::propriete::MatId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjId(pub u64);

/// Une arête : son angle, sa longueur, le rayon de son tranchant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arete {
    pub angle_deg: f64,
    pub longueur_mm: f64,
    pub rayon_um: f64,
}

/// Une pointe, par le rayon de son extrémité.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pointe {
    pub rayon_um: f64,
}

/// Le talon offert à un coup qui détache un éclat (L1) : épaisseur (mm) et angle extérieur (°).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Talon {
    pub epaisseur_mm: f64,
    pub angle_exterieur_deg: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Forme {
    pub masse_kg: f64,
    /// Rayon de courbure de la face qui frappe ou reçoit un coup (L2), mm.
    pub rayon_contact_mm: f64,
    pub longueur_mm: f64,
    pub arete: Option<Arete>,
    pub pointe: Option<Pointe>,
    pub talon: Option<Talon>,
}

/// Ce que la chaleur et l'eau ont fait à l'objet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Etat {
    /// La plus haute température subie, °C (L10, L11, L12 lisent l'histoire thermique).
    pub chauffe_max_c: f64,
    /// 0 sec, 1 frais ou trempé.
    pub humidite: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Objet {
    pub id: ObjId,
    /// Les matériaux et leur masse (kg) ; un seul dans la version 1 (lier n'a pas de loi).
    pub parts: Vec<(MatId, f64)>,
    pub forme: Forme,
    pub etat: Etat,
    /// 0 neuf ; l'usure n'a pas encore de loi (frotter n'en a pas, `J1-registre.md` §3).
    pub usure: f64,
}
