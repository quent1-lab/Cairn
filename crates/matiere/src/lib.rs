//! Le vocabulaire de la technique (`docs/ARCHITECTURE.md` §1), commun au bac à sable de J1 et, à
//! J3, au monde.
//!
//! **Aucun nom dans le modèle** : un matériau est un identifiant opaque et une table de propriétés
//! physiques sourcées ; son nom n'existe que pour l'affichage ([`catalogue::Noms`]). Renommer ne
//! change aucun bit (contre-épreuve C7, `docs/domaines/technique/chantiers/J1.md` §3.1).
//!
//! Les lois des gestes et les mesures des besoins (pas 3 et 4 de `J1-code.md`) seront des fonctions
//! pures de ces types, chacune tirée du registre (`J1-registre.md`) et d'aucun autre endroit.

pub mod besoins;
pub mod catalogue;
pub mod gestes;
pub mod lois;
pub mod objet;
pub mod propriete;

pub use objet::{Arete, Etat, Forme, ObjId, Objet, Pointe, Talon};
pub use propriete::{Grandeur, MatId, Materiau, PropId};

/// Une primitive physique d'un geste (`ARCHITECTURE.md` §1). « Frapper », « lier » ne sont que des
/// noms d'affichage d'une suite de primitives ; le modèle ne voit que celles-ci.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Primitive {
    /// Un objet tenu en frappe un autre à la vitesse donnée (m/s).
    Choc { vitesse_m_s: f64 },
    /// Une pression continue (N), sur une arête ou une pointe.
    Pression { force_n: f64 },
    /// Un frottement de l'un contre l'autre pendant une durée (h).
    Frottement { duree_h: f64 },
    /// Un apport de chaleur : température atteinte (°C) pendant une durée (h).
    Chaleur { temperature_c: f64, duree_h: f64 },
    /// Une immersion (`humidite_visee` 1) ou un séchage (0) pendant une durée (h).
    Humidite { humidite_visee: f64, duree_h: f64 },
    /// Une liaison de deux objets.
    Liaison,
}

/// Un geste : une suite de primitives appliquée à un ou deux objets.
#[derive(Debug, Clone, PartialEq)]
pub struct Geste {
    pub primitives: Vec<Primitive>,
}
