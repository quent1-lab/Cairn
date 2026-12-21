//! La géométrie du monde en un seul endroit (J2-a0, `docs/domaines/monde/chantiers/J2-a0.md`).
//!
//! Toute opération qui relie deux positions (un écart, une distance) ou qui en déplace une passe par ce module. Le
//! monde est aujourd'hui un **plan** en coordonnées de tuiles (1 tuile = 2 m ; le nord vers les `y` décroissants) :
//! chaque fonction fait exactement les opérations flottantes, dans le même ordre, que les calculs écrits en ligne
//! qu'elle remplace, pour que le monde ne change pas d'un bit. Le globe a sa géométrie dans [`crate::globe`] (J2-a1) :
//! `delta` y rend le vecteur local vrai au point de départ (direction du grand cercle, longueur de l'arc) et `advance`
//! transporte le cap ; le branchement de ce module sur lui est J2-d, et quelques appelants y changeront (les opérations
//! en tuiles de grille cessent d'être des distances, `offset` devient `advance` là où un cap est gardé :
//! `docs/domaines/monde/chantiers/J2-a1.md`, « Ce que J2-d doit faire »).
//!
//! Une norme calculée par l'appelant sur un écart rendu par `delta` reste juste sur la sphère : elle porte sur un
//! vecteur local, à l'échelle d'une interaction. `distance` et `distance2` en sont les deux formes courantes.

use crate::math::Portable;

/// Feature `geo-compte` (mesure seulement, J2-d) : chaque appel d'une fonction qui relie ou déplace des positions est
/// compté, pour borner ce que coûterait la sphère (`Globe::delta` ≈ 300 ns contre 4 ns sur le plan) avant de brancher.
/// Les fonctions d'adressage (tuile, cellule) ne sont pas comptées : elles restent des opérations de grille.
#[cfg(feature = "geo-compte")]
pub mod compte {
    use std::sync::atomic::{AtomicU64, Ordering};

    /// Les fonctions comptées, dans l'ordre des compteurs.
    pub const NOMS: [&str; 10] =
        ["delta", "distance", "distance2", "offset", "toward", "midpoint", "north", "delta_tiles", "distance2_tiles", "offset_tile"];
    #[allow(clippy::declare_interior_mutable_const)]
    const Z: AtomicU64 = AtomicU64::new(0);
    static N: [AtomicU64; 10] = [Z; 10];

    #[inline]
    pub(super) fn un(i: usize) {
        N[i].fetch_add(1, Ordering::Relaxed);
    }

    /// Les comptes cumulés, dans l'ordre de [`NOMS`].
    pub fn releve() -> [u64; 10] {
        std::array::from_fn(|i| N[i].load(Ordering::Relaxed))
    }
}

/// Compte un appel sous `geo-compte`, rien sinon.
macro_rules! compter {
    ($i:expr) => {
        #[cfg(feature = "geo-compte")]
        compte::un($i);
    };
}

/// Une position continue, en tuiles.
pub type Pos = (f64, f64);

/// L'écart local de `from` à `to`, en tuiles : `to − from`, toujours dans ce sens (le signe d'un zéro compte :
/// `atan2(−0, x)` ≠ `atan2(+0, x)`).
#[inline]
pub fn delta(from: Pos, to: Pos) -> (f64, f64) {
    compter!(0);
    (to.0 - from.0, to.1 - from.1)
}

/// La distance de `from` à `to`, en tuiles : `hypot_p` de l'écart.
#[inline]
pub fn distance(from: Pos, to: Pos) -> f64 {
    compter!(1);
    let (dx, dy) = (to.0 - from.0, to.1 - from.1); // `delta`, sans le compter deux fois
    dx.hypot_p(dy)
}

/// Le carré de la distance de `from` à `to`, en tuiles² : `dx.powi_p(2) + dy.powi_p(2)` (pour comparer sans racine).
#[inline]
pub fn distance2(from: Pos, to: Pos) -> f64 {
    compter!(2);
    let (dx, dy) = (to.0 - from.0, to.1 - from.1); // `delta`, sans le compter deux fois
    dx.powi_p(2) + dy.powi_p(2)
}

/// L'écart local d'une tuile `from` à une tuile `to`, en tuiles entières.
#[inline]
pub fn delta_tiles(from: (i64, i64), to: (i64, i64)) -> (i64, i64) {
    compter!(7);
    (to.0 - from.0, to.1 - from.1)
}

/// La position atteinte en partant de `pos` d'un vecteur local `step` (en tuiles).
#[inline]
pub fn offset(pos: Pos, step: (f64, f64)) -> Pos {
    compter!(3);
    (pos.0 + step.0, pos.1 + step.1)
}

/// La tuile atteinte en partant de la tuile `tile` d'un écart entier `step`.
#[inline]
pub fn offset_tile(tile: (i64, i64), step: (i64, i64)) -> (i64, i64) {
    compter!(9);
    (tile.0 + step.0, tile.1 + step.1)
}

/// Le point à la fraction `t` du chemin de `from` à `to` : `from + t · (to − from)`.
#[inline]
pub fn toward(from: Pos, to: Pos, t: f64) -> Pos {
    compter!(4);
    (from.0 + t * (to.0 - from.0), from.1 + t * (to.1 - from.1))
}

/// Le carré de la distance entre deux tuiles, en tuiles² entières.
#[inline]
pub fn distance2_tiles(from: (i64, i64), to: (i64, i64)) -> i64 {
    compter!(8);
    let (dx, dy) = (to.0 - from.0, to.1 - from.1); // `delta_tiles`, sans le compter deux fois
    dx.pow(2) + dy.pow(2)
}

/// Les cellules du carré de demi-côté `r` (en cellules) autour de `center`, ligne par ligne (les `y` d'abord, puis
/// les `x`), dans l'ordre des boucles qu'elle remplace.
pub fn cells_around(center: (i64, i64), r: i64) -> impl Iterator<Item = (i64, i64)> {
    ((center.1 - r)..=(center.1 + r)).flat_map(move |cy| ((center.0 - r)..=(center.0 + r)).map(move |cx| (cx, cy)))
}

/// Les tuiles du carré qui contient le disque de centre `center` et de rayon `radius` (en tuiles), ligne par ligne
/// (les `y` d'abord), dans l'ordre des boucles qu'elle remplace ; l'appelant garde celles du disque par `delta`.
pub fn tiles_around(center: Pos, radius: f64) -> impl Iterator<Item = (i64, i64)> {
    let (x0, x1) = ((center.0 - radius).floor() as i64, (center.0 + radius).ceil() as i64);
    let (y0, y1) = ((center.1 - radius).floor() as i64, (center.1 + radius).ceil() as i64);
    (y0..=y1).flat_map(move |ty| (x0..=x1).map(move |tx| (tx, ty)))
}

/// Le centre d'une tuile, en position continue.
#[inline]
pub fn tile_center(tile: (i64, i64)) -> Pos {
    (tile.0 as f64 + 0.5, tile.1 as f64 + 0.5)
}

/// Le milieu de `a` et `b` : `((a + b) / 2)`.
#[inline]
pub fn midpoint(a: Pos, b: Pos) -> Pos {
    compter!(5);
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

/// Le nord local, vecteur unitaire.
#[inline]
pub fn north(_pos: Pos) -> (f64, f64) {
    compter!(6);
    (0.0, -1.0)
}

/// La tuile qui contient une position.
#[inline]
pub fn tile_of(pos: Pos) -> (i64, i64) {
    (pos.0.floor() as i64, pos.1.floor() as i64)
}

/// La cellule de côté `side` (en tuiles) qui contient une tuile : chunk, maille, cellule de mémoire.
#[inline]
pub fn cell_of(tile: (i64, i64), side: i64) -> (i64, i64) {
    (tile.0.div_euclid(side), tile.1.div_euclid(side))
}

/// Le centre de la cellule `cell` de côté `side` (en tuiles).
#[inline]
pub fn cell_center(cell: (i64, i64), side: f64) -> Pos {
    ((cell.0 as f64 + 0.5) * side, (cell.1 as f64 + 0.5) * side)
}

/// La place d'une tuile dans sa cellule de côté `side`.
#[inline]
pub fn within_cell(tile: (i64, i64), side: i64) -> (i64, i64) {
    (tile.0.rem_euclid(side), tile.1.rem_euclid(side))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_ecart_garde_le_signe_du_zero_des_calculs_en_ligne() {
        // Un calcul en ligne `to.0 - from.0` donne +0 quand les deux sont égaux ; `delta` aussi.
        let (dx, _) = delta((3.0, 1.0), (3.0, 2.0));
        assert!(dx == 0.0 && dx.is_sign_positive());
    }

    #[test]
    fn la_cellule_et_la_place_recomposent_la_tuile() {
        for &t in &[(0, 0), (-1, -1), (63, 64), (-65, 130)] {
            let (c, w) = (cell_of(t, 64), within_cell(t, 64));
            assert_eq!((c.0 * 64 + w.0, c.1 * 64 + w.1), t);
        }
    }
}
