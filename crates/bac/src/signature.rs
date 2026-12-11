//! La signature d'un objet : ce qu'un humain en distingue, au pas de la fraction de Weber. Elle ne
//! contient aucun nom : le matériau n'y est que son identifiant opaque (C7), et elle sert aux
//! croyances (« un essai sur des objets de même signature ») comme au dédoublonnage de l'espace
//! atteignable.

use cairn_core::Portable;
use cairn_matiere::Objet;

/// La fraction de Weber de la force (Jones 1989) : un écart plus petit ne se perçoit pas.
pub const WEBER: f64 = 0.07;

/// L'indice d'une grandeur sur la grille de Weber (log de base 1 + Weber).
pub fn cran(x: f64) -> i64 {
    if x <= 0.0 { i64::MIN } else { (x.ln_p() / (1.0 + WEBER).ln_p()).floor() as i64 }
}

/// La signature d'un objet.
/// La place du talon est l'épaisseur perçue, au pas de Weber (`i64::MIN` sans talon ; J1 v2b, pas V0 :
/// pour frapper selon la cible, il faut voir la cible).
pub type Signature = (u32, i64, i64, i64, i64, i64, bool);

pub fn signature(o: &Objet) -> Signature {
    let (mat, masse) = o.parts[0];
    (
        mat.0,
        cran(masse),
        (o.etat.chauffe_max_c / 50.0).floor() as i64,
        o.forme.arete.map_or(i64::MIN, |a| cran(a.rayon_um)),
        o.forme.talon.map_or(i64::MIN, |t| cran(t.epaisseur_mm)),
        (o.etat.coups_recus * 10.0).floor() as i64,
        o.forme.coups_requis.is_some(),
    )
}
