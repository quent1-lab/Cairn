//! La géométrie du globe : un cube-sphère (J2-a1, `docs/domaines/monde/chantiers/J2-a1.md`).
//!
//! Le monde est une sphère de rayon [`Globe::radius`] (en tuiles de 2 m), découpée en six faces d'un cube projetées
//! sur elle. Chaque face est une grille carrée de `n × n` tuiles, en projection **équi-angulaire** : la coordonnée de
//! grille suit l'angle vu du centre de la sphère, ce qui rend les tuiles plus régulières que la projection directe du
//! cube (l'aire d'une tuile varie d'un facteur √2 entre le centre d'une face et le milieu d'une arête, au lieu de 5).
//!
//! **Où vit la face** : dans la coordonnée, par un atlas à bandes espacées. Une position reste `(f64, f64)` en tuiles ;
//! la face `f` occupe la bande `x ∈ [f·2n, f·2n + n)`, `y ∈ [0, n)`, et une bande vide sépare deux faces
//! ([`Globe::pitch`]). Aucun type de la simulation ne change ; une face contient des chunks entiers.
//!
//! **La métrique est vraie, la grille ne l'est pas** : une tuile de grille mesure de 1,41 à 2 m de côté selon
//! l'endroit. Une distance ou un pas se compte donc sur la sphère, jamais en tuiles de grille : [`Globe::delta`] rend
//! le vecteur local vrai (direction du grand cercle, longueur de l'arc, en unités de 2 m) dans le **repère de la
//! grille** au point de départ (x le long de la grille, y perpendiculaire, du côté des `y` croissants) ;
//! [`Globe::advance`] suit le grand cercle et transporte le cap dans le repère d'arrivée. La grille ne sert qu'à
//! adresser : tuile, chunk, maille.
//!
//! Orientation : les quatre faces équatoriales (0 à 3, vers l'est) ont x vers l'est et y vers le sud, comme le monde
//! plan ; la face 4 porte le pôle nord, la face 5 le pôle sud. Toutes les faces ont la même orientation (`eu × ev`
//! rentre dans la sphère), d'où un seul repère local pour tout le globe.

use crate::math::Portable;
use crate::scale::km_to_tiles;
use std::f64::consts::FRAC_PI_4;

/// Une position continue de l'atlas, en tuiles.
pub type Pos = (f64, f64);

type V3 = [f64; 3];

#[inline]
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[inline]
fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

#[inline]
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

#[inline]
fn unit(a: V3) -> V3 {
    scale(a, 1.0 / norm(a))
}

/// La composante de `a` tangente à la sphère au point unitaire `p`.
#[inline]
fn tangent(a: V3, p: V3) -> V3 {
    sub(a, scale(p, dot(a, p)))
}

/// `atan(x)` par la fonction portable.
#[inline]
fn atan(x: f64) -> f64 {
    x.atan2_p(1.0)
}

/// Une face : son centre et ses deux axes de grille (u vers les `x` croissants, v vers les `y` croissants).
#[derive(Debug, Clone, Copy)]
struct Face {
    c: V3,
    eu: V3,
    ev: V3,
}

/// Les six faces. Équatoriales 0 à 3 vers l'est (centre aux longitudes 0, 90, 180, 270°), x vers l'est et y vers le
/// sud ; 4 au pôle nord, 5 au pôle sud. Partout `eu × ev = −c`.
const FACES: [Face; 6] = [
    Face { c: [1.0, 0.0, 0.0], eu: [0.0, 1.0, 0.0], ev: [0.0, 0.0, -1.0] },
    Face { c: [0.0, 1.0, 0.0], eu: [-1.0, 0.0, 0.0], ev: [0.0, 0.0, -1.0] },
    Face { c: [-1.0, 0.0, 0.0], eu: [0.0, -1.0, 0.0], ev: [0.0, 0.0, -1.0] },
    Face { c: [0.0, -1.0, 0.0], eu: [1.0, 0.0, 0.0], ev: [0.0, 0.0, -1.0] },
    Face { c: [0.0, 0.0, 1.0], eu: [0.0, 1.0, 0.0], ev: [1.0, 0.0, 0.0] },
    Face { c: [0.0, 0.0, -1.0], eu: [0.0, 1.0, 0.0], ev: [-1.0, 0.0, 0.0] },
];

/// Un globe : `n` tuiles de grille par côté de face, rayon en tuiles de 2 m.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Globe {
    pub n: i64,
    pub radius: f64,
}

impl Globe {
    /// Le globe de Cairn (CADRAGE §57) : rayon 305,6 km, face de 480 km = 240 000 tuiles de grille (multiple des
    /// chunks de 64 tuiles et des mailles de 1 000).
    pub const CAIRN: Globe = Globe { n: 240_000, radius: km_to_tiles(305.6) };

    /// Le pas de l'atlas entre deux faces, en tuiles : `2n`. Les bandes sont espacées d'une bande vide, pour qu'un
    /// calcul qui sort d'une face sans passer par ce module tombe hors du globe au lieu de tomber, en silence, dans la
    /// face suivante (contiguë sur certaines arêtes et pas sur d'autres).
    #[inline]
    pub fn pitch(&self) -> i64 {
        2 * self.n
    }

    /// La face d'une position (0 à 5) et sa place dans la face, en tuiles de grille ; `None` hors des six bandes.
    #[inline]
    pub fn checked_face(&self, pos: Pos) -> Option<(usize, f64, f64)> {
        let (n, pitch) = (self.n as f64, self.pitch() as f64);
        let f = (pos.0 / pitch).floor();
        let u = pos.0 - f * pitch;
        let ok = (0.0..6.0).contains(&f) && (0.0..n).contains(&u) && (0.0..n).contains(&pos.1);
        ok.then_some((f as usize, u, pos.1))
    }

    /// Vrai si la position est sur le globe (dans une des six bandes).
    #[inline]
    pub fn is_on_globe(&self, pos: Pos) -> bool {
        self.checked_face(pos).is_some()
    }

    /// La face d'une position et sa place dans la face (la position doit être sur le globe).
    #[inline]
    pub fn face_of(&self, pos: Pos) -> (usize, f64, f64) {
        debug_assert!(self.is_on_globe(pos), "position hors du globe : {pos:?}");
        let pitch = self.pitch() as f64;
        let f = (pos.0 / pitch).floor().clamp(0.0, 5.0);
        (f as usize, pos.0 - f * pitch, pos.1)
    }

    /// La position de l'atlas d'un point `(u, v)` de la face `f`.
    #[inline]
    pub fn atlas(&self, face: usize, u: f64, v: f64) -> Pos {
        (face as f64 * self.pitch() as f64 + u, v)
    }

    /// Coordonnée de grille (0 à n) → coordonnée gnomonique sur la face (tangente de l'angle).
    #[inline]
    fn gnomonic(&self, u: f64) -> f64 {
        ((u / self.n as f64 * 2.0 - 1.0) * FRAC_PI_4).tan_p()
    }

    /// Coordonnée gnomonique → coordonnée de grille (0 à n sur la face, au-delà dans son plan prolongé).
    #[inline]
    fn grid(&self, t: f64) -> f64 {
        (atan(t) / FRAC_PI_4 + 1.0) * 0.5 * self.n as f64
    }

    /// Le point unitaire de la sphère d'un point `(u, v)` d'une face, ou de son plan prolongé (`u`, `v` hors de
    /// `[0, n]`, jusqu'à un quart de tour).
    #[inline]
    fn sphere_on(&self, face: usize, u: f64, v: f64) -> V3 {
        let f = FACES[face];
        unit(add(f.c, add(scale(f.eu, self.gnomonic(u)), scale(f.ev, self.gnomonic(v)))))
    }

    /// Le point unitaire de la sphère d'une position de l'atlas.
    #[inline]
    pub fn to_sphere(&self, pos: Pos) -> V3 {
        let (f, u, v) = self.face_of(pos);
        self.sphere_on(f, u, v)
    }

    /// La place d'un point de la sphère (non nul) dans le plan prolongé de la face `face` ; le point doit être du
    /// côté de la face (`d · c > 0`).
    #[inline]
    fn on_face(&self, face: usize, d: V3) -> (f64, f64) {
        let f = FACES[face];
        let dc = dot(d, f.c);
        (self.grid(dot(d, f.eu) / dc), self.grid(dot(d, f.ev) / dc))
    }

    /// La face qui contient un point de la sphère : celle de la plus grande composante (à égalité, la première de
    /// x, y, z ; le signe choisit entre les deux faces de l'axe).
    fn face_containing(d: V3) -> usize {
        let (ax, ay, az) = (d[0].abs(), d[1].abs(), d[2].abs());
        if ax >= ay && ax >= az {
            if d[0] >= 0.0 { 0 } else { 2 }
        } else if ay >= az {
            if d[1] >= 0.0 { 1 } else { 3 }
        } else if d[2] >= 0.0 {
            4
        } else {
            5
        }
    }

    /// La position de l'atlas d'un point de la sphère (non nul, de norme quelconque).
    pub fn from_sphere(&self, d: V3) -> Pos {
        let face = Self::face_containing(d);
        let (u, v) = self.on_face(face, d);
        // Un point sur une arête donne `u = n` par arrondi : il reste dans sa face. La borne se prend dans l'atlas,
        // où l'arrondi de `f·2n + u` peut à lui seul atteindre le bord.
        let x0 = self.atlas(face, 0.0, 0.0).0;
        let x = self.atlas(face, u, v).0.clamp(x0, (x0 + self.n as f64).next_down());
        (x, v.clamp(0.0, (self.n as f64).next_down()))
    }

    /// Le repère local au point unitaire `p` de la face `face` : x le long de la grille (les `u` croissants), y
    /// perpendiculaire, du côté des `v` croissants. Orthonormé, tangent à la sphère.
    #[inline]
    fn frame(face: usize, p: V3) -> (V3, V3) {
        let ex = unit(tangent(FACES[face].eu, p));
        (ex, cross(ex, p))
    }

    /// Le vecteur local vrai de `from` à `to`, en tuiles de 2 m, dans le repère de `from` : direction initiale du
    /// grand cercle, longueur de l'arc. Passe par la corde (jamais `acos` d'un produit scalaire : faux entre points
    /// proches).
    pub fn delta(&self, from: Pos, to: Pos) -> (f64, f64) {
        let (f, u, v) = self.face_of(from);
        let p = self.sphere_on(f, u, v);
        let q = self.to_sphere(to);
        let w = sub(q, p);
        let t = tangent(w, p);
        let tn = norm(t);
        let arc = 2.0 * self.radius * (0.5 * norm(w)).asin_p();
        if tn == 0.0 {
            // Le même point, ou l'antipode exact, où toutes les directions se valent : le nord.
            return if arc == 0.0 { (0.0, 0.0) } else { let nd = self.north(from); (nd.0 * arc, nd.1 * arc) };
        }
        let (ex, ey) = Self::frame(f, p);
        let k = arc / tn;
        (dot(t, ex) * k, dot(t, ey) * k)
    }

    /// La distance vraie de `from` à `to` sur la sphère, en tuiles de 2 m.
    pub fn distance(&self, from: Pos, to: Pos) -> f64 {
        let w = sub(self.to_sphere(to), self.to_sphere(from));
        2.0 * self.radius * (0.5 * norm(w)).asin_p()
    }

    /// Le point atteint en partant de `pos` du vecteur local `step` (tuiles de 2 m, repère de `pos`), le long du grand
    /// cercle ; rend aussi ce vecteur **transporté** dans le repère d'arrivée (même longueur) : c'est le cap à garder
    /// pour continuer tout droit.
    pub fn advance(&self, pos: Pos, step: (f64, f64)) -> (Pos, (f64, f64)) {
        let (f, u, v) = self.face_of(pos);
        let p = self.sphere_on(f, u, v);
        let (ex, ey) = Self::frame(f, p);
        let t = add(scale(ex, step.0), scale(ey, step.1));
        let s = norm(t);
        if s == 0.0 {
            return (pos, step);
        }
        let th = unit(t);
        let (sin, cos) = (s / self.radius).sin_cos_p();
        let q = unit(add(scale(p, cos), scale(th, sin)));
        let th2 = sub(scale(th, cos), scale(p, sin));
        let to = self.from_sphere(q);
        let (g, _, _) = self.face_of(to);
        let (ex2, ey2) = Self::frame(g, q);
        (to, (dot(th2, ex2) * s, dot(th2, ey2) * s))
    }

    /// Le point à la fraction `t` du grand cercle de `from` à `to`.
    pub fn toward(&self, from: Pos, to: Pos, t: f64) -> Pos {
        let d = self.delta(from, to);
        self.advance(from, (d.0 * t, d.1 * t)).0
    }

    /// Le milieu du grand cercle de `a` à `b`.
    pub fn midpoint(&self, a: Pos, b: Pos) -> Pos {
        self.toward(a, b, 0.5)
    }

    /// Le nord local, vecteur unitaire dans le repère de `pos` ; `(0, −1)` aux pôles exacts, où il n'est pas défini.
    pub fn north(&self, pos: Pos) -> (f64, f64) {
        let (f, u, v) = self.face_of(pos);
        let p = self.sphere_on(f, u, v);
        let n = tangent([0.0, 0.0, 1.0], p);
        let nn = norm(n);
        if nn == 0.0 {
            return (0.0, -1.0);
        }
        let (ex, ey) = Self::frame(f, p);
        (dot(n, ex) / nn, dot(n, ey) / nn)
    }

    /// Latitude et longitude d'une position, en radians (longitude 0 au centre de la face 0, croissante vers l'est).
    pub fn lat_lon(&self, pos: Pos) -> (f64, f64) {
        let p = self.to_sphere(pos);
        (p[2].asin_p(), p[1].atan2_p(p[0]))
    }

    /// L'aire vraie de la tuile de grille `tile` de l'atlas, en tuiles² de 2 m (4 m² l'une) : l'intégrale de
    /// l'élément d'aire en angles, `R² sec²α sec²β / (1 + tan²α + tan²β)^(3/2)`, par Gauss-Legendre à 3 points sur
    /// chaque axe (erreur ∝ h⁶, nulle en `f64` à la grille réelle). La forme close par l'angle solide perd ≈ 1e-6 en
    /// relatif à la grille réelle (différence de quatre termes d'ordre 1 pour une tuile de 1,7e-10 sr).
    pub fn tile_area(&self, tile: (i64, i64)) -> f64 {
        let (_, u, v) = self.face_of((tile.0 as f64 + 0.5, tile.1 as f64 + 0.5));
        let h = 2.0 * FRAC_PI_4 / self.n as f64;
        let angle = |g: f64| (g / self.n as f64 * 2.0 - 1.0) * FRAC_PI_4;
        let (a0, b0) = (angle(u.floor()), angle(v.floor()));
        const X: [f64; 3] = [-0.774_596_669_241_483_4, 0.0, 0.774_596_669_241_483_4];
        const W: [f64; 3] = [5.0 / 9.0, 8.0 / 9.0, 5.0 / 9.0];
        let mut sum = 0.0;
        for (xi, wi) in X.iter().zip(W) {
            let ta = (a0 + h * 0.5 * (1.0 + xi)).tan_p();
            for (xj, wj) in X.iter().zip(W) {
                let tb = (b0 + h * 0.5 * (1.0 + xj)).tan_p();
                let q = 1.0 + ta * ta + tb * tb;
                sum += wi * wj * (1.0 + ta * ta) * (1.0 + tb * tb) / (q * q.sqrt());
            }
        }
        sum * 0.25 * h * h * self.radius * self.radius
    }

    /// La tuile de l'atlas qui contient une position.
    #[inline]
    pub fn tile_of(&self, pos: Pos) -> (i64, i64) {
        (pos.0.floor() as i64, pos.1.floor() as i64)
    }

    /// Le voisin de la tuile `tile` d'un pas de grille `(du, dv)` (chacun −1, 0 ou 1), à travers les arêtes ; `None`
    /// pour la diagonale d'une tuile de coin vers le coin du cube, où trois faces se touchent et où il n'y a pas de
    /// tuile (une tuile de coin a 7 voisins, les autres 8).
    pub fn neighbor(&self, tile: (i64, i64), du: i64, dv: i64) -> Option<(i64, i64)> {
        let n = self.n;
        let f = tile.0.div_euclid(self.pitch()) as usize;
        let (u, v) = (tile.0.rem_euclid(self.pitch()) + du, tile.1 + dv);
        let (out_u, out_v) = (!(0..n).contains(&u), !(0..n).contains(&v));
        if !out_u && !out_v {
            return Some((f as i64 * self.pitch() + u, v));
        }
        if out_u && out_v {
            return None;
        }
        // Une arête franchie : le point de l'arête au milieu de la rangée d'arrivée, porté sur la face voisine ; la
        // tuile de cette face qui touche l'arête, à la même rangée. Les rangées des deux faces coïncident le long de
        // l'arête (même angle de part et d'autre).
        let (eu, ev) = if out_u { (if u < 0 { 0.0 } else { n as f64 }, v as f64 + 0.5) } else { (u as f64 + 0.5, if v < 0 { 0.0 } else { n as f64 }) };
        let fc = FACES[f];
        let dir = if out_u { if u < 0 { -1.0 } else { 1.0 } } else if v < 0 { -1.0 } else { 1.0 };
        let axis = if out_u { fc.eu } else { fc.ev };
        let g = (0..6).find(|&g| dot(FACES[g].c, axis) * dir > 0.5).expect("une face au-delà de chaque arête");
        let d = self.sphere_on(f, eu, ev);
        let (gu, gv) = self.on_face(g, d);
        let snap = |t: f64| (t.floor() as i64).clamp(0, n - 1);
        Some((g as i64 * self.pitch() + snap(gu), snap(gv)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    const G: Globe = Globe::CAIRN;
    /// Le pas de l'atlas du globe de Cairn.
    const P: i64 = 2 * Globe::CAIRN.n;

    /// Les tuiles à éprouver : coins, arêtes et un échantillon régulier de chaque face.
    fn tiles_to_try(g: &Globe) -> Vec<(i64, i64)> {
        let n = g.n;
        let mut out = Vec::new();
        for f in 0..6 {
            let mut ks = vec![0, 1, n / 2 - 1, n / 2, n - 2, n - 1];
            ks.extend((1..17).map(|i| i * n / 17));
            for &a in &ks {
                for &b in &ks {
                    out.push((f * g.pitch() + a, b));
                }
            }
        }
        out
    }

    #[test]
    fn la_tuile_revient_a_elle_meme_par_la_sphere() {
        for t in tiles_to_try(&G) {
            let c = (t.0 as f64 + 0.5, t.1 as f64 + 0.5);
            assert_eq!(G.tile_of(G.from_sphere(G.to_sphere(c))), t, "tuile {t:?}");
        }
    }

    #[test]
    fn les_voisins_sont_reciproques_et_un_coin_en_a_sept() {
        for g in [Globe { n: 8, radius: 100.0 }, G] {
            for t in tiles_to_try(&g) {
                let mut seen = Vec::new();
                for dv in -1..=1 {
                    for du in -1..=1 {
                        if (du, dv) == (0, 0) {
                            continue;
                        }
                        if let Some(b) = g.neighbor(t, du, dv) {
                            assert_ne!(b, t);
                            assert!(!seen.contains(&b), "{t:?} : voisin {b:?} en double");
                            seen.push(b);
                            let back = (-1..=1)
                                .flat_map(|y| (-1..=1).map(move |x| (x, y)))
                                .filter_map(|(x, y)| g.neighbor(b, x, y))
                                .any(|a| a == t);
                            assert!(back, "{t:?} → {b:?} sans retour (n = {})", g.n);
                        }
                    }
                }
                let (u, v) = (t.0.rem_euclid(g.pitch()), t.1);
                let corner = (u == 0 || u == g.n - 1) && (v == 0 || v == g.n - 1);
                assert_eq!(seen.len(), if corner { 7 } else { 8 }, "{t:?} (n = {})", g.n);
            }
        }
    }

    #[test]
    fn les_aires_couvrent_la_sphere() {
        let g = Globe { n: 64, radius: 1000.0 };
        let mut sum = 0.0;
        for f in 0..6 {
            for v in 0..g.n {
                for u in 0..g.n {
                    sum += g.tile_area((f * g.pitch() + u, v));
                }
            }
        }
        let sphere = 4.0 * PI * g.radius * g.radius;
        assert!(((sum - sphere) / sphere).abs() < 1e-10, "somme {sum} contre {sphere}");
    }

    #[test]
    fn trois_calculs_de_l_aire_concordent() {
        // L'intégrale (`tile_area`), le quadrilatère plan des quatre coins (la courbure n'y change que la 10ᵉ
        // décimale) et la forme close par l'angle solide (qui perd ≈ 1e-6 par différence de grands termes).
        let quad = |t: (i64, i64)| {
            let (f, u, v) = G.face_of((t.0 as f64, t.1 as f64));
            let p = |a: f64, b: f64| scale(G.sphere_on(f, u + a, v + b), G.radius);
            let (a, b, c, d) = (p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0));
            0.5 * norm(cross(sub(c, a), sub(d, b)))
        };
        let closed = |t: (i64, i64)| {
            let (_, u, v) = G.face_of((t.0 as f64, t.1 as f64));
            let (x0, x1, y0, y1) = (G.gnomonic(u), G.gnomonic(u + 1.0), G.gnomonic(v), G.gnomonic(v + 1.0));
            let om = |x: f64, y: f64| (x * y).atan2_p((1.0 + x * x + y * y).sqrt());
            (om(x1, y1) - om(x0, y1) - om(x1, y0) + om(x0, y0)) * G.radius * G.radius
        };
        let n = G.n;
        for t in [(0, 0), (n / 2, n / 2), (n - 1, n / 2), (3 * P + 17, n - 1), (4 * P + n / 3, 5)] {
            let (a, q, c) = (G.tile_area(t), quad(t), closed(t));
            assert!(((a - q) / q).abs() < 1e-9, "{t:?} : intégrale {a} contre coins {q}");
            assert!(((a - c) / c).abs() < 1e-5, "{t:?} : intégrale {a} contre forme close {c}");
        }
    }

    #[test]
    fn le_rapport_des_aires_extremes_est_racine_de_deux() {
        let n = G.n;
        let centre = G.tile_area((n / 2, n / 2));
        let arete = G.tile_area((n - 1, n / 2));
        let coin = G.tile_area((n - 1, n - 1));
        // Mesuré : voir J2-a1.md, « Journal ».
        eprintln!("aire (m²) : centre {:.4}, milieu d'arête {:.4}, coin {:.4} ; rapport {:.4}", centre * 4.0, arete * 4.0, coin * 4.0, centre / arete);
        assert!((1.40..1.42).contains(&(centre / arete)));
    }

    /// Des paires de points : même face, à travers une arête, près d'un coin, d'une face à la face polaire, au pôle.
    fn pairs() -> Vec<(Pos, Pos)> {
        let n = G.n as f64;
        let p = P as f64;
        vec![
            ((n * 0.5, n * 0.5), (n * 0.5 + 3.0, n * 0.5 - 4.0)),
            ((n - 10.0, n * 0.3), (p + 25.0, n * 0.3 + 7.0)),
            ((n - 3.0, 2.0), (p + 4.0, 1.0)),
            ((n - 3.0, 2.0), (p * 4.0 + n - 2.0, n - 3.0)),
            ((5.0, 1.0), (p * 4.0 + n * 0.5, n - 2.0)),
            ((p * 4.0 + n * 0.5, n * 0.5), (p * 4.0 + n * 0.5, n * 0.5 + 300.0)),
            ((p * 3.0 + 0.2, n * 0.9), (p * 5.0 + 1.0, 0.3)),
        ]
    }

    #[test]
    fn l_ecart_est_symetrique_et_s_inverse_par_le_transport() {
        for (p, q) in pairs() {
            let d = G.delta(p, q);
            let (r, carried) = G.advance(p, d);
            assert!(G.distance(r, q) < 1e-6, "{p:?} → {q:?} : arrivé à {r:?}");
            let back = G.delta(q, p);
            assert!((d.0.hypot_p(d.1) - back.0.hypot_p(back.1)).abs() < 1e-6, "{p:?} ↔ {q:?}");
            // Revenir, c'est partir à l'opposé du cap transporté.
            let e = (back.0 + carried.0).hypot_p(back.1 + carried.1);
            assert!(e < 1e-6, "{p:?} → {q:?} : retour {back:?} contre transport {carried:?}");
        }
    }

    #[test]
    fn l_ecart_est_continu_quand_la_cible_franchit_une_arete_ou_un_coin() {
        let n = G.n as f64;
        // Vers l'arête 0 → 1, puis vers le coin (n, n) de la face 0 : la cible avance par centièmes de tuile autour
        // du passage ; l'écart doit rester le vecteur suivi.
        for (p, aim) in [((n - 30.0, n * 0.4), (1.0, 0.2)), ((n - 20.0, n - 20.0), (1.0, 1.0))] {
            let l = aim.0.hypot_p(aim.1);
            let dir = (aim.0 / l, aim.1 / l);
            let mut faces = std::collections::BTreeSet::new();
            for k in 0..6000 {
                let s = 10.0 + k as f64 * 0.01;
                let (q, _) = G.advance(p, (dir.0 * s, dir.1 * s));
                faces.insert(G.face_of(q).0);
                let d = G.delta(p, q);
                assert!((d.0 - dir.0 * s).hypot_p(d.1 - dir.1 * s) < 1e-6, "{p:?}, s = {s} : {d:?}");
            }
            assert!(faces.len() >= 2, "{p:?} : l'arête est franchie ({faces:?})");
        }
    }

    #[test]
    fn l_ecart_lointain_a_la_longueur_de_l_arc() {
        let n = G.n as f64;
        let start = (n * 0.5, n * 0.5);
        let antipode = G.atlas(2, n * 0.5, n * 0.5);
        let half = PI * G.radius;
        for (q, arc) in [(G.atlas(1, n * 0.5, n * 0.5), half / 2.0), (G.atlas(4, n * 0.5, n * 0.5), half / 2.0), (antipode, half)] {
            let d = G.delta(start, q);
            assert!((d.0.hypot_p(d.1) - arc).abs() < 1e-6 * arc, "{q:?} : {d:?} contre {arc}");
        }
    }

    #[test]
    fn un_point_d_arete_ou_de_coin_reste_sur_le_globe() {
        let r = G.radius;
        for d in [[1.0, 1.0, 0.0], [1.0, 1.0, 1.0], [-1.0, 1.0, -1.0], [0.0, -1.0, 1.0], [-1.0, -1.0, -1.0], [1.0, 0.0, -1.0]] {
            let pos = G.from_sphere(scale(d, r));
            assert!(G.is_on_globe(pos), "{d:?} → {pos:?}");
        }
        for t in tiles_to_try(&G) {
            for (du, dv) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                if let Some(b) = G.neighbor(t, du, dv) {
                    assert!(G.is_on_globe((b.0 as f64 + 0.5, b.1 as f64 + 0.5)), "{t:?} → {b:?}");
                }
            }
        }
        // Une sortie de face sans passer par le module tombe dans la bande vide.
        assert!(!G.is_on_globe((G.n as f64 + 0.5, 10.0)));
    }

    /// Marche tout droit depuis `start`, cap initial `heading` (radians, repère de `start`), par pas de `len`, en
    /// gardant le cap comme la faune le garde : un angle `f32`, relu à chaque pas.
    fn walk_f32(start: Pos, heading: f64, len: f64, steps: usize) -> (Pos, Vec<Pos>) {
        let mut p = start;
        let mut h = heading as f32;
        let mut trace = Vec::with_capacity(steps / 1000 + 1);
        for i in 0..steps {
            let hd = h as f64;
            let (q, carried) = G.advance(p, (hd.cos_p() * len, hd.sin_p() * len));
            p = q;
            h = carried.1.atan2_p(carried.0) as f32;
            if i % 1000 == 0 {
                trace.push(p);
            }
        }
        (p, trace)
    }

    /// Marche tout droit en gardant le cap transporté en `f64`.
    fn walk_f64(start: Pos, heading: f64, len: f64, steps: usize) -> Pos {
        let (mut p, mut d) = (start, (heading.cos_p() * len, heading.sin_p() * len));
        for _ in 0..steps {
            (p, d) = G.advance(p, d);
        }
        p
    }

    #[test]
    fn le_marcheur_au_pas_d_une_tuile_fait_le_tour_et_revient() {
        let n = G.n as f64;
        let tour = 2.0 * PI * G.radius;
        let k = tour.floor() as usize; // pas d'une tuile
        let reste = tour - k as f64;
        // Un grand cercle incliné (cap 50° depuis la face 0) : il passe sur des faces polaires et près de coins.
        let start = (n * 0.37, n * 0.61);
        let heading = -50f64.to_radians();
        let p = walk_f64(start, heading, 1.0, k);
        let e64 = G.distance(p, start);
        let (p32, trace) = walk_f32(start, heading, 1.0, k);
        let e32 = G.distance(p32, start);
        let faces: std::collections::BTreeSet<usize> = trace.iter().map(|&q| G.face_of(q).0).collect();
        eprintln!("tour incliné, {k} pas d'une tuile : écart au départ {e64:.4} (cap f64), {e32:.2} (cap f32) ; reste attendu {reste:.4} ; faces {faces:?}");
        assert!((e64 - reste).abs() < 1.0, "cap f64 : {e64} contre {reste}");
        assert!(faces.contains(&4) || faces.contains(&5), "une face polaire traversée");
        // Sur 10 km (l'échelle d'une course d'animal), le cap f32 ne dévie pas d'une tuile.
        let s = 5000;
        let a = walk_f64(start, heading, 1.0, s);
        let (b, _) = walk_f32(start, heading, 1.0, s);
        let ecart = G.distance(a, b);
        eprintln!("10 km au pas d'une tuile : écart cap f32 contre f64 {ecart:.5} tuile");
        assert!(ecart < 1.0);
    }

    #[test]
    fn le_cap_d_un_meridien_reste_le_nord_a_travers_les_aretes() {
        let n = G.n as f64;
        // Plein nord depuis la face 0 jusqu'à la face polaire (le pôle est à ~ 240 km).
        let mut p = (0.3 * n, 0.7 * n);
        let nd = G.north(p);
        let mut d = (nd.0 * 500.0, nd.1 * 500.0);
        let (mut crossed, mut lat) = (false, G.lat_lon(p).0);
        for _ in 0..400 {
            let f0 = G.face_of(p).0;
            (p, d) = G.advance(p, d);
            crossed |= G.face_of(p).0 != f0;
            let l = G.lat_lon(p).0;
            if l < 89.0f64.to_radians() {
                assert!(l > lat, "{p:?} : la latitude monte");
                let nd = G.north(p);
                let angle = (d.0 * nd.1 - d.1 * nd.0).atan2_p(d.0 * nd.0 + d.1 * nd.1);
                assert!(angle.abs() < 1e-6, "{p:?} : cap à {angle} rad du nord");
            } else {
                break;
            }
            lat = l;
        }
        assert!(crossed, "l'arête vers la face polaire est franchie");
    }

    #[test]
    fn le_pas_de_grille_au_centre_vaut_deux_metres() {
        let n = G.n as f64;
        let d = G.delta((n * 0.5 + 0.5, n * 0.5 + 0.5), (n * 0.5 + 1.5, n * 0.5 + 0.5));
        assert!((d.0 - 1.0).abs() < 1e-3 && d.1.abs() < 1e-9, "{d:?}");
    }

    #[test]
    fn le_point_a_mi_chemin_est_a_egale_distance() {
        for (p, q) in pairs() {
            let m = G.midpoint(p, q);
            let (a, b) = (G.distance(p, m), G.distance(m, q));
            assert!((a - b).abs() < 1e-6 && (a + b - G.distance(p, q)).abs() < 1e-6, "{p:?} {q:?} : {a} {b}");
        }
    }
}
