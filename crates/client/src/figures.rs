//! Les personnages de la vue isométrique (ISO-2) : humains et bêtes en pixel
//! art généré pour chaque taille de tuile, **à l'échelle réelle** (1 tuile =
//! 2 m). Dessin, pas simulation : un sprite ne montre que ce que la simulation
//! transmet (sexe, âge, activité, clan, espèce, déplacement) ; aucun vêtement
//! n'est dessiné tant qu'aucun n'est simulé.
//!
//! Chaque figure est un squelette (segments en mètres, angles par pose et par
//! image) tramé en capsules, puis cerné d'un liseré sombre pour se détacher du
//! sol. DOM-free, testable nativement.

use cairn_sim::Activity;
use cairn_sim::fauna::Species;

use crate::decor::Sprite;
use crate::iso::{px_per_m_across, px_per_m_up};

/// Sous cette taille de tuile, les personnages deviennent des marqueurs
/// (décision de l'utilisateur : échelle réelle tant qu'un adulte fait ~8 px).
pub const FIGURE_MIN_TW: f64 = 16.0;

/// Ce que fait la figure, lu dans l'activité simulée et le déplacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Pose {
    Idle,
    Walk,
    Run,
    Eat,
    Drink,
    Farm,
    Shelter,
    Sleep,
    Fight,
}

impl Pose {
    /// Images de l'animation de cette pose.
    pub fn frames(self) -> u8 {
        match self {
            Pose::Walk | Pose::Run => 4,
            Pose::Farm | Pose::Fight => 2,
            _ => 1,
        }
    }

    /// La pose d'un humain : l'activité, et la marche si l'on bouge.
    pub fn of(activity: Activity, moving: bool) -> Pose {
        match activity {
            Activity::Sleeping => Pose::Sleep,
            Activity::Eating => Pose::Eat,
            Activity::Drinking => Pose::Drink,
            Activity::Sheltering => Pose::Shelter,
            Activity::Farming => Pose::Farm,
            Activity::Fighting => Pose::Fight,
            Activity::Hunting => {
                if moving {
                    Pose::Run
                } else {
                    Pose::Idle
                }
            }
            Activity::Idle | Activity::Walking => {
                if moving {
                    Pose::Walk
                } else {
                    Pose::Idle
                }
            }
        }
    }
}

/// Orientation à l'écran : vers la droite ou la gauche, de face (vers le bas
/// de l'écran) ou de dos. Les quatre directions de l'isométrique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Facing {
    pub right: bool,
    pub front: bool,
}

impl Facing {
    /// D'un déplacement au sol (en tuiles) : l'écran isométrique voit x − y
    /// vers la droite et x + y vers le bas.
    pub fn of_motion(dx: f64, dy: f64) -> Facing {
        Facing { right: dx - dy >= 0.0, front: dx + dy >= 0.0 }
    }
}

/// L'apparence d'un humain, tirée de ce que la simulation transmet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Look {
    pub female: bool,
    /// Taille en centimètres (arrondie : sert de clé de cache).
    pub height_cm: u16,
    /// Ancien : cheveux gris, dos un peu voûté.
    pub elder: bool,
    /// Variante de chevelure (0 à 2), tirée de l'identifiant.
    pub hair: u8,
    /// Couleur du clan (peinture corporelle), s'il en a un.
    pub clan: Option<[u8; 3]>,
    /// Porte un nourrisson (de moins d'un an), qui n'est pas dessiné à part.
    pub carrying: bool,
}

/// Taille adulte, en mètres : ordre de grandeur des chasseurs-cueilleurs
/// actuels (hommes ~1,60-1,65 m, femmes ~1,50-1,55 m). Dessin seulement.
const ADULT_M: [f64; 2] = [1.64, 1.54];
/// Âge auquel on dessine un ancien.
const ELDER_YEARS: f64 = 55.0;

/// Fraction de la taille adulte selon l'âge (courbe de croissance à la
/// louche : 30 % à la naissance, 66 % à 5 ans, adulte vers 18 ans).
fn growth(age: f64) -> f64 {
    const PTS: [(f64, f64); 7] = [(0.0, 0.30), (1.0, 0.45), (2.0, 0.52), (5.0, 0.66), (10.0, 0.84), (15.0, 0.97), (18.0, 1.0)];
    if age >= 18.0 {
        return 1.0;
    }
    let a = age.max(0.0);
    for w in PTS.windows(2) {
        let ((a0, f0), (a1, f1)) = (w[0], w[1]);
        if a <= a1 {
            return f0 + (f1 - f0) * (a - a0) / (a1 - a0);
        }
    }
    1.0
}

impl Look {
    pub fn new(female: bool, age_years: f64, id: u64, clan: Option<[u8; 3]>) -> Look {
        let h = ADULT_M[female as usize] * growth(age_years) * if age_years >= ELDER_YEARS { 0.97 } else { 1.0 };
        Look {
            female,
            // Par pas de 4 cm : assez fin pour l'œil, peu de sprites distincts.
            height_cm: ((h * 25.0).round() * 4.0) as u16,
            elder: age_years >= ELDER_YEARS,
            hair: ((id.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) % 3) as u8,
            clan,
            carrying: false,
        }
    }
    pub fn height_m(&self) -> f64 {
        f64::from(self.height_cm) / 100.0
    }
    /// Fraction de croissance (1 adulte) : les enfants ont la tête plus grosse
    /// et les jambes plus courtes.
    fn growth(&self) -> f64 {
        (self.height_m() / ADULT_M[self.female as usize]).min(1.0)
    }
}

// ───────────────────────────── trame ─────────────────────────────

const OUTLINE: [u8; 3] = [34, 24, 20];

/// Toile RGBA avec un repère en mètres : x vers l'avant de la figure, y vers
/// le haut depuis le sol.
struct Raster {
    w: usize,
    h: usize,
    px: Vec<u8>,
    /// Pixels du corps (pour le liseré), à part de l'ombre.
    body: Vec<bool>,
    ox: f64,
    oy: f64,
    mw: f64,
    mh: f64,
    flip: bool,
}

impl Raster {
    fn new(w: usize, h: usize, ox: f64, oy: f64, mw: f64, mh: f64, flip: bool) -> Raster {
        Raster { w, h, px: vec![0; w * h * 4], body: vec![false; w * h], ox, oy, mw, mh, flip }
    }
    fn to_px(&self, x: f64, y: f64) -> (f64, f64) {
        let x = if self.flip { -x } else { x };
        (self.ox + x * self.mw, self.oy - y * self.mh)
    }
    fn put(&mut self, x: i64, y: i64, c: [u8; 3], a: u8, body: bool) {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return;
        }
        let i = y as usize * self.w + x as usize;
        if !body && self.body[i] {
            return;
        }
        self.px[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], a]);
        if body {
            self.body[i] = true;
        }
    }
    /// Segment épais (capsule) entre deux points en mètres, de rayon `r` m
    /// (au moins un demi-pixel, pour ne jamais disparaître).
    fn capsule(&mut self, a: (f64, f64), b: (f64, f64), r: f64, c: [u8; 3]) {
        let (pa, pb) = (self.to_px(a.0, a.1), self.to_px(b.0, b.1));
        let r = (r * self.mw).max(0.5);
        let (x0, x1) = (pa.0.min(pb.0) - r - 1.0, pa.0.max(pb.0) + r + 1.0);
        let (y0, y1) = (pa.1.min(pb.1) - r - 1.0, pa.1.max(pb.1) + r + 1.0);
        let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
        let l2 = (dx * dx + dy * dy).max(1e-9);
        for y in y0.floor() as i64..=y1.ceil() as i64 {
            for x in x0.floor() as i64..=x1.ceil() as i64 {
                let (qx, qy) = (x as f64 + 0.5, y as f64 + 0.5);
                let t = (((qx - pa.0) * dx + (qy - pa.1) * dy) / l2).clamp(0.0, 1.0);
                let (ex, ey) = (qx - pa.0 - t * dx, qy - pa.1 - t * dy);
                if ex * ex + ey * ey <= r * r {
                    self.put(x, y, c, 255, true);
                }
            }
        }
    }
    /// Ellipse pleine de demi-axes `rx`, `ry` (m), colorée par `paint` selon
    /// la position normalisée (−1 à 1) dans l'ellipse.
    fn ellipse(&mut self, c: (f64, f64), rx: f64, ry: f64, paint: impl Fn(f64, f64) -> Option<[u8; 3]>) {
        let p = self.to_px(c.0, c.1);
        let (rx, ry) = ((rx * self.mw).max(0.5), (ry * self.mh).max(0.5));
        for y in (p.1 - ry - 1.0).floor() as i64..=(p.1 + ry + 1.0).ceil() as i64 {
            for x in (p.0 - rx - 1.0).floor() as i64..=(p.0 + rx + 1.0).ceil() as i64 {
                let (u, v) = ((x as f64 + 0.5 - p.0) / rx, (y as f64 + 0.5 - p.1) / ry);
                if u * u + v * v <= 1.0 {
                    let u = if self.flip { -u } else { u };
                    if let Some(col) = paint(u, -v) {
                        self.put(x, y, col, 255, true);
                    }
                }
            }
        }
    }
    /// Ombre au sol sous la figure (ellipse translucide).
    fn shadow(&mut self, cx: f64, half: f64) {
        let p = self.to_px(cx, 0.0);
        let rx = (half * self.mw).max(1.0);
        let ry = (rx * 0.35).max(0.5);
        for y in (p.1 - ry).floor() as i64..=(p.1 + ry).ceil() as i64 {
            for x in (p.0 - rx).floor() as i64..=(p.0 + rx).ceil() as i64 {
                let (u, v) = ((x as f64 + 0.5 - p.0) / rx, (y as f64 + 0.5 - p.1) / ry);
                if u * u + v * v <= 1.0 {
                    self.put(x, y, [0, 0, 0], 70, false);
                }
            }
        }
    }
    /// Liseré sombre d'un pixel autour du corps.
    fn outline(&mut self) {
        let mut edge = Vec::new();
        for y in 0..self.h as i64 {
            for x in 0..self.w as i64 {
                if self.body[y as usize * self.w + x as usize] {
                    continue;
                }
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx >= 0 && ny >= 0 && nx < self.w as i64 && ny < self.h as i64 && self.body[ny as usize * self.w + nx as usize]
                });
                if near {
                    edge.push((x, y));
                }
            }
        }
        for (x, y) in edge {
            let i = y as usize * self.w + x as usize;
            self.px[i * 4..i * 4 + 4].copy_from_slice(&[OUTLINE[0], OUTLINE[1], OUTLINE[2], 230]);
        }
    }
    fn sprite(self) -> Sprite {
        Sprite { rgba: self.px, w: self.w, h: self.h, ax: self.ox, ay: self.oy }
    }
}

/// Point au bout d'un segment de longueur `l` partant de `p`, d'angle `a`
/// (degrés) compté depuis la verticale descendante, positif vers l'avant.
fn limb(p: (f64, f64), a: f64, l: f64) -> (f64, f64) {
    let r = a.to_radians();
    (p.0 + l * r.sin(), p.1 - l * r.cos())
}

fn rot(p: (f64, f64), deg: f64) -> (f64, f64) {
    let (s, c) = deg.to_radians().sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

// ───────────────────────────── humains ─────────────────────────────

/// Angles d'une pose, en degrés : penchée du buste ; cuisse et jambe (relative
/// au genou, négative vers l'arrière) pour la jambe proche puis lointaine ;
/// bras et avant-bras (relatif au coude) de même.
struct Angles {
    lean: f64,
    legs: [(f64, f64); 2],
    arms: [(f64, f64); 2],
}

fn angles(pose: Pose, frame: u8) -> Angles {
    let f = frame % pose.frames().max(1);
    let a = |lean, l0, l1, a0, a1| Angles { lean, legs: [l0, l1], arms: [a0, a1] };
    match pose {
        Pose::Idle => a(0.0, (4.0, 0.0), (-4.0, 0.0), (6.0, 8.0), (-6.0, 8.0)),
        Pose::Walk => match f {
            0 => a(3.0, (24.0, -6.0), (-22.0, -18.0), (-18.0, 10.0), (18.0, 15.0)),
            1 => a(3.0, (2.0, -4.0), (12.0, -45.0), (0.0, 10.0), (0.0, 10.0)),
            2 => a(3.0, (-22.0, -18.0), (24.0, -6.0), (18.0, 15.0), (-18.0, 10.0)),
            _ => a(3.0, (12.0, -45.0), (2.0, -4.0), (0.0, 10.0), (0.0, 10.0)),
        },
        Pose::Run => match f {
            0 => a(16.0, (40.0, -20.0), (-30.0, -50.0), (-30.0, 80.0), (40.0, 80.0)),
            1 => a(16.0, (10.0, -10.0), (25.0, -95.0), (5.0, 80.0), (5.0, 80.0)),
            2 => a(16.0, (-30.0, -50.0), (40.0, -20.0), (40.0, 80.0), (-30.0, 80.0)),
            _ => a(16.0, (25.0, -95.0), (10.0, -10.0), (5.0, 80.0), (5.0, 80.0)),
        },
        // Cueillir ou manger : accroupi, une main au sol, l'autre à la bouche.
        Pose::Eat => a(25.0, (100.0, -160.0), (85.0, -150.0), (20.0, 0.0), (40.0, 120.0)),
        // Boire : à genoux, penché, les mains en coupe vers l'eau.
        Pose::Drink => a(60.0, (20.0, -100.0), (10.0, -95.0), (15.0, 5.0), (10.0, 10.0)),
        // Cultiver : penché, les mains au sol, puis on se redresse un peu.
        Pose::Farm => match f {
            0 => a(70.0, (18.0, -6.0), (-14.0, 0.0), (10.0, 0.0), (-5.0, 5.0)),
            _ => a(50.0, (18.0, -6.0), (-14.0, 0.0), (30.0, 10.0), (20.0, 15.0)),
        },
        Pose::Shelter => a(18.0, (95.0, -150.0), (85.0, -145.0), (55.0, 70.0), (45.0, 75.0)),
        Pose::Sleep => a(0.0, (8.0, -12.0), (-2.0, -6.0), (10.0, 20.0), (-8.0, 10.0)),
        Pose::Fight => match f {
            0 => a(10.0, (28.0, -12.0), (-26.0, -4.0), (115.0, 20.0), (60.0, 70.0)),
            _ => a(14.0, (28.0, -12.0), (-26.0, -4.0), (70.0, 60.0), (120.0, 15.0)),
        },
    }
}

const SKIN: [[u8; 3]; 3] = [[226, 176, 132], [194, 138, 98], [146, 98, 68]];
const HAIR: [[u8; 3]; 3] = [[42, 30, 24], [72, 46, 30], [26, 22, 20]];
const GREY: [u8; 3] = [176, 174, 168];

/// Le sprite d'un humain pour une tuile de `tw` px. Le pied (ancrage) est
/// sous les hanches, au sol.
pub fn human(look: &Look, pose: Pose, frame: u8, facing: Facing, tw: f64) -> Sprite {
    human_dim(look, pose, frame, facing, tw, DIMORPH, HEAD)
}

/// Grossissement de la tête (style, pas mesure : la taille totale reste la
/// taille réelle ; à 64 px de tuile, une tête réelle fait 3 px).
pub const HEAD: f64 = 1.35;

/// Accentuation des différences d'homme à femme (SPR) : 0 = premier dessin
/// d'ISO-2. Seul le corps les porte (la simulation n'a pas de vêtement) :
/// épaules, hanches, poitrine, cheveux, barbe.
pub const DIMORPH: f64 = 2.0;

/// `human` à une accentuation donnée (planche de choix de SPR).
#[doc(hidden)]
pub fn human_dim(look: &Look, pose: Pose, frame: u8, facing: Facing, tw: f64, d: f64, head_k: f64) -> Sprite {
    let (mw, mh) = (px_per_m_across(tw), px_per_m_up(tw));
    let t = look.height_m();
    let g = look.growth();
    let ang = angles(pose, frame);
    // Proportions (fractions de la taille) : l'enfant a la tête plus grosse
    // et les jambes plus courtes.
    let head_r = t * (0.066 * head_k + 0.05 * (1.0 - g));
    let leg = t * (0.53 - 0.12 * (1.0 - g));
    let (thigh, shin) = (leg * 0.51, leg * 0.49);
    let torso = t - leg - 2.0 * head_r - t * 0.035;
    let (upper, fore) = (t * 0.19, t * 0.17);
    let k = t / 1.6; // épaisseurs à l'échelle de la figure
    let lean = ang.lean + if look.elder { 10.0 } else { 0.0 };

    // Squelette, hanche à l'origine.
    let hip = (0.0, 0.0);
    let shoulder = limb(hip, 180.0 - lean, torso);
    let neck = limb(shoulder, 180.0 - lean * 1.1, t * 0.035);
    let head = limb(neck, 180.0 - lean * 1.1, head_r);
    let legs: Vec<[(f64, f64); 3]> = ang
        .legs
        .iter()
        .map(|&(th, sh)| {
            let knee = limb(hip, th, thigh);
            let ankle = limb(knee, th + sh, shin);
            let toe = limb(ankle, th + sh + 90.0, t * 0.08);
            [knee, ankle, toe]
        })
        .collect();
    let arms: Vec<[(f64, f64); 2]> = ang
        .arms
        .iter()
        .map(|&(ua, fa)| {
            let elbow = limb(shoulder, ua, upper);
            [elbow, limb(elbow, ua + fa, fore)]
        })
        .collect();

    // Couché : tout le corps tourne de 90°, tête vers l'arrière.
    let lying = pose == Pose::Sleep;
    let tf = |p: (f64, f64)| if lying { rot(p, 90.0) } else { p };
    let mut pts: Vec<(f64, f64)> = vec![hip, shoulder, neck, head];
    for l in &legs {
        pts.extend_from_slice(l);
    }
    for a in &arms {
        pts.extend_from_slice(a);
    }
    let pts: Vec<(f64, f64)> = pts.into_iter().map(tf).collect();
    let pad = head_r * 1.2 + 0.1;
    let min_y = pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min) - if lying { 0.12 * k } else { 0.04 };
    let max_y = pts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max) + pad;
    let min_x = pts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min) - pad;
    let max_x = pts.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max) + pad;
    // Recaler : le point le plus bas touche le sol (y = 0).
    let lift = -min_y;
    let sh = |p: (f64, f64)| {
        let p = tf(p);
        (p.0, p.1 + lift)
    };
    let half_w = (max_x - min_x).max(0.5) / 2.0 + 0.1;
    let w = ((2.0 * half_w * mw).ceil() as usize + 4).max(4);
    let h = (((max_y - min_y) * mh).ceil() as usize + 4).max(4);
    let ox = w as f64 / 2.0 - (min_x + max_x) / 2.0 * mw * if facing.right { 1.0 } else { -1.0 };
    let mut r = Raster::new(w, h, ox, h as f64 - 2.0, mw, mh, !facing.right);

    let shade = |c: [u8; 3], f: f64| [(f64::from(c[0]) * f) as u8, (f64::from(c[1]) * f) as u8, (f64::from(c[2]) * f) as u8];
    let hair = if look.elder { GREY } else { HAIR[look.hair as usize % 3] };
    let paint = look.clan;

    r.shadow(sh(hip).0, if lying { t * 0.55 } else { 0.28 * k });
    // Du plus loin au plus proche : jambe et bras lointains (plus sombres),
    // buste, tête, puis jambe et bras proches.
    let far = 1usize;
    // Vue de trois quarts : les membres proches et lointains sont décalés de
    // part et d'autre du buste (sinon la figure de profil n'a pas d'épaisseur).
    let adult = g > 0.9;
    // Le corps s'accentue jusqu'à 1 (au-delà, la figure devient un sac) ;
    // cheveux et barbe continuent.
    let da = if adult { d.min(1.0) } else { 0.0 };
    let (rs, rh) = if look.female { ((0.13 - 0.01 * da) * k, (0.15 + 0.025 * da) * k) } else { ((0.16 + 0.03 * da) * k, (0.13 - 0.01 * da) * k) };
    let off = |p: (f64, f64), dx: f64| (p.0 + dx, p.1);
    let draw_leg = |r: &mut Raster, l: &[(f64, f64); 3], c: [u8; 3], dx: f64| {
        let s2 = |p| sh(off(p, dx));
        r.capsule(s2(hip), s2(l[0]), 0.065 * k, c);
        r.capsule(s2(l[0]), s2(l[1]), 0.05 * k, c);
        r.capsule(s2(l[1]), s2(l[2]), 0.035 * k, c);
    };
    let draw_arm = |r: &mut Raster, a: &[(f64, f64); 2], c: [u8; 3], dx: f64| {
        let s2 = |p| sh(off(p, dx));
        r.capsule(s2(shoulder), s2(a[0]), 0.045 * k, c);
        r.capsule(s2(a[0]), s2(a[1]), 0.04 * k, c);
    };
    let (leg_dx, arm_dx) = if lying { (0.0, 0.0) } else { (0.06 * k, rs * 0.85) };
    draw_leg(&mut r, &legs[far], SKIN[2], -leg_dx);
    draw_arm(&mut r, &arms[far], SKIN[2], -arm_dx);
    // Buste : épaules plus larges chez l'homme, hanches chez la femme.
    let mid = ((hip.0 + shoulder.0) / 2.0, (hip.1 + shoulder.1) / 2.0);
    r.capsule(sh(hip), sh(mid), rh, SKIN[1]);
    r.capsule(sh(mid), sh(shoulder), rs, SKIN[1]);
    if look.female && g > 0.9 {
        let chest = limb(shoulder, 180.0 - lean + 180.0, torso * 0.28);
        r.capsule(sh(chest), sh(limb(chest, 90.0 - lean, (0.06 + 0.03 * da) * k)), (0.05 + 0.02 * da) * k, SKIN[1]);
    }
    // Peinture du clan : une bande en travers du buste.
    if let Some(c) = paint {
        let a = limb(shoulder, -lean, torso * 0.22);
        let b = limb(shoulder, -lean, torso * 0.34);
        r.capsule(sh(a), sh(b), rs * 0.95, c);
    }
    r.capsule(sh(shoulder), sh(neck), 0.045 * k, SKIN[1]);
    // Tête : visage de face, cheveux derrière et dessus ; de dos, cheveux.
    let long_hair = look.female || (look.hair == 2 && d == 0.0);
    let front = facing.front;
    // (g ≥ 0,98 : la taille est arrondie à 4 cm, g vaut 0,999… pour un adulte.)
    let beard = !look.female && (g >= 0.98 || look.elder);
    let hr = head_r;
    let big = hr * mw >= 2.5;
    r.ellipse(sh(head), hr, hr * 1.1, |u, v| {
        let back = u < -0.25 + 0.2 * v;
        let top = v > 0.35 - 0.15 * u;
        if !front || back || top {
            return Some(hair);
        }
        if beard && (big || d > 0.0) && v < -0.45 + 0.12 * d && u > -0.1 {
            return Some(if look.elder { GREY } else { hair });
        }
        if big && (0.25..0.6).contains(&u) && (0.0..0.3).contains(&v) {
            return Some([40, 26, 20]); // œil
        }
        Some(if u > 0.5 { SKIN[0] } else { SKIN[1] })
    });
    // La chevelure avant le nourrisson, qu'elle ne doit pas cacher.
    if long_hair && !lying {
        let nape = limb(head, -35.0 - lean, hr * 0.9); // derrière la tête, vers le bas
        r.capsule(sh(nape), sh(limb(nape, -lean * 0.5, hr * (1.1 + 0.9 * d))), hr * (0.35 + 0.15 * d), hair);
    }
    // Le nourrisson porté sur le dos, la tête dépassant de l'épaule (couché :
    // contre la mère).
    if look.carrying {
        let at = (shoulder.0 - rs * 1.15, shoulder.1 - torso * 0.2);
        r.ellipse(sh(at), 0.10 * k, 0.15 * k, |u, _| Some(if u < -0.3 { SKIN[2] } else { SKIN[1] }));
        let hd = (at.0 + 0.02 * k, at.1 + 0.19 * k);
        r.ellipse(sh(hd), 0.065 * k, 0.065 * k, |u, v| Some(if v > 0.1 || u < -0.2 { HAIR[0] } else { SKIN[0] }));
    }
    draw_leg(&mut r, &legs[0], SKIN[1], leg_dx);
    draw_arm(&mut r, &arms[0], shade(SKIN[0], 0.96), arm_dx);
    if let Some(c) = paint
        && big
    {
        // Un trait au bras proche aussi, quand la figure est assez grande.
        let e = arms[0][0];
        let m = ((shoulder.0 + e.0) / 2.0 + arm_dx, (shoulder.1 + e.1) / 2.0);
        r.capsule(sh(m), sh(limb(m, ang.arms[0].0, upper * 0.15)), 0.05 * k, c);
    }
    r.outline();
    r.sprite()
}

// ───────────────────────────── bêtes ─────────────────────────────

/// Ce que fait une bête : debout, en marche, broutant, au galop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BeastPose {
    Stand,
    Graze,
    Walk,
    Run,
}

impl BeastPose {
    pub fn frames(self) -> u8 {
        match self {
            BeastPose::Walk | BeastPose::Run => 4,
            _ => 1,
        }
    }
}

/// Gabarit d'une espèce : hauteur au garrot et longueur du corps (m), robe
/// (claire, moyenne, sombre, ventre), et ce qu'elle porte sur la tête.
struct Build {
    withers: f64,
    length: f64,
    coat: [[u8; 3]; 4],
    head: Head,
    tail: f64,
    neck: f64,
}

#[derive(PartialEq)]
enum Head {
    Antlers,
    Horns,
    SmallHorns,
    Ears,
}

fn build(s: Species, variant: u8) -> Build {
    match s {
        // Cerf élaphe : ~1,2 m au garrot ; bois sur une bête sur trois (dessin).
        Species::Deer => Build {
            withers: 1.2,
            length: 2.0,
            coat: [[184, 124, 80], [150, 94, 58], [108, 66, 42], [206, 180, 146]],
            head: if variant == 0 { Head::Antlers } else { Head::Ears },
            tail: 0.15,
            neck: 0.55,
        },
        // Aurochs : ~1,7 m, robe sombre, raie dorsale claire, cornes en avant.
        Species::Aurochs => Build {
            withers: 1.7,
            length: 2.9,
            coat: [[86, 66, 52], [56, 42, 34], [36, 28, 24], [120, 98, 76]],
            head: Head::Horns,
            tail: 0.6,
            neck: 0.35,
        },
        // Gazelle : ~0,8 m, fauve à ventre blanc, cornes fines.
        Species::Gazelle => Build {
            withers: 0.8,
            length: 1.1,
            coat: [[214, 178, 126], [190, 150, 100], [120, 84, 54], [236, 228, 214]],
            head: Head::SmallHorns,
            tail: 0.12,
            neck: 0.5,
        },
        // Renne : ~1,1 m, gris-brun à cou clair ; bois chez les deux sexes.
        Species::Reindeer => Build {
            withers: 1.1,
            length: 1.8,
            coat: [[160, 146, 128], [126, 112, 96], [88, 78, 68], [214, 206, 192]],
            head: Head::Antlers,
            tail: 0.1,
            neck: 0.45,
        },
        // Loup : ~0,8 m, gris, queue touffue.
        Species::Wolf => Build {
            withers: 0.8,
            length: 1.25,
            coat: [[168, 162, 152], [124, 118, 110], [80, 76, 70], [200, 196, 188]],
            head: Head::Ears,
            tail: 0.45,
            neck: 0.25,
        },
        // Lion des cavernes : ~1,2 m, sable, sans crinière (art pariétal).
        Species::CaveLion => Build {
            withers: 1.2,
            length: 2.3,
            coat: [[216, 188, 138], [190, 158, 110], [146, 116, 78], [228, 214, 186]],
            head: Head::Ears,
            tail: 0.8,
            neck: 0.25,
        },
    }
}

/// Le sprite d'une bête, de profil (tournée vers la droite ou la gauche).
pub fn beast(species: Species, variant: u8, pose: BeastPose, frame: u8, right: bool, tw: f64) -> Sprite {
    let (mw, mh) = (px_per_m_across(tw), px_per_m_up(tw));
    let b = build(species, variant);
    let (hgt, len) = (b.withers, b.length);
    let f = frame % pose.frames().max(1);
    let body_r = hgt * if species == Species::Aurochs { 0.24 } else { 0.2 };
    let leg_len = hgt - body_r * 1.4;
    let (hind, fore) = ((-len * 0.32, leg_len + body_r * 0.6), (len * 0.28, leg_len + body_r * 0.7));
    // Jambes : (angle avant, angle arrière) par image, proche puis lointaine.
    let swing: [f64; 4] = match pose {
        BeastPose::Stand | BeastPose::Graze => [6.0, -6.0, 4.0, -4.0],
        BeastPose::Walk => [[18.0, -14.0, -14.0, 18.0], [4.0, 4.0, 4.0, 4.0], [-14.0, 18.0, 18.0, -14.0], [4.0, 4.0, 4.0, 4.0]][f as usize],
        BeastPose::Run => [[50.0, -10.0, 35.0, -20.0], [10.0, 30.0, 0.0, 20.0], [-30.0, -45.0, -20.0, -35.0], [20.0, 0.0, 10.0, 10.0]][f as usize],
    };
    let lift = if pose == BeastPose::Run && f == 1 { 0.08 * hgt } else { 0.0 };
    let up = |p: (f64, f64)| (p.0, p.1 + lift);
    let neck_base = (fore.0 + body_r * 0.4, fore.1 + body_r * 0.4);
    let grazing = pose == BeastPose::Graze;
    let neck_ang = if grazing { 30.0 } else if b.neck > 0.4 { 150.0 } else { 120.0 };
    let head_c = limb(neck_base, neck_ang, hgt * (b.neck + 0.15));
    let snout = limb(head_c, if grazing { 20.0 } else { 100.0 }, hgt * 0.22);

    let pad = hgt * 0.7;
    let w = ((len + 2.0 * pad) * mw).ceil() as usize + 4;
    let h = ((hgt * 1.9 + lift) * mh).ceil() as usize + 6;
    let ox = w as f64 / 2.0;
    let mut r = Raster::new(w, h, ox, h as f64 - 2.0, mw, mh, !right);
    let [light, mid, dark, belly] = b.coat;
    r.shadow(0.0, len * 0.45);
    let leg_r = hgt * 0.03;
    let leg = |r: &mut Raster, top: (f64, f64), a: f64, c: [u8; 3]| {
        let knee = limb(up(top), a, leg_len * 0.5);
        let foot = limb(knee, a * 0.4 - 6.0, (leg_len * 0.5 + lift).max(0.0) + body_r * 0.6);
        r.capsule(up(top), knee, leg_r * 1.6, c);
        r.capsule(knee, foot, leg_r, c);
    };
    // Jambes lointaines, corps, queue, cou et tête, jambes proches.
    leg(&mut r, hind, swing[1], dark);
    leg(&mut r, fore, swing[3], dark);
    let tail_base = (hind.0 - body_r * 0.8, hind.1 + body_r * 0.5);
    let tail_end = limb(up(tail_base), if species == Species::Wolf { -55.0 } else { -20.0 }, hgt * b.tail);
    r.capsule(up(tail_base), tail_end, hgt * if species == Species::Wolf { 0.07 } else { 0.03 }, mid);
    if species == Species::CaveLion {
        r.capsule(tail_end, limb(tail_end, -10.0, hgt * 0.08), hgt * 0.05, dark);
    }
    let body_c = up(((hind.0 + fore.0) / 2.0, (hind.1 + fore.1) / 2.0));
    let half_len = (fore.0 - hind.0) / 2.0 + body_r;
    let stripe = species == Species::Aurochs;
    let flank = species == Species::Gazelle;
    r.ellipse(body_c, half_len, body_r * 1.15, |_, v| {
        Some(if v < -0.45 {
            belly
        } else if flank && v < -0.2 {
            dark
        } else if stripe && v > 0.8 {
            belly
        } else if v > 0.35 {
            light
        } else {
            mid
        })
    });
    // Garrot de l'aurochs : bosse au-dessus des épaules.
    if species == Species::Aurochs {
        r.ellipse(up((fore.0 - body_r * 0.2, fore.1 + body_r * 0.6)), body_r * 0.9, body_r * 0.8, |_, v| Some(if v > 0.6 { belly } else { mid }));
    }
    let nb = up(neck_base);
    let (hc, sn) = (up(head_c), up(snout));
    let neck_col = if species == Species::Reindeer { belly } else { mid };
    r.capsule(nb, hc, hgt * if species == Species::Aurochs { 0.16 } else { 0.09 }, neck_col);
    r.capsule(hc, sn, hgt * 0.07, mid);
    r.capsule(sn, sn, hgt * 0.05, dark);
    match b.head {
        Head::Antlers => {
            let base = limb(hc, 200.0, hgt * 0.06);
            let tip = limb(base, 190.0, hgt * 0.45);
            let c = [214, 196, 164];
            r.capsule(base, tip, 0.025, c);
            r.capsule(limb(base, 190.0, hgt * 0.2), limb(limb(base, 190.0, hgt * 0.2), 130.0, hgt * 0.2), 0.02, c);
            r.capsule(limb(base, 190.0, hgt * 0.32), limb(limb(base, 190.0, hgt * 0.32), 230.0, hgt * 0.15), 0.02, c);
        }
        Head::Horns => {
            let base = limb(hc, 190.0, hgt * 0.08);
            let mid_h = limb(base, 150.0, hgt * 0.22);
            r.capsule(base, mid_h, 0.05, [226, 216, 196]);
            r.capsule(mid_h, limb(mid_h, 200.0, hgt * 0.12), 0.035, [60, 52, 46]);
        }
        Head::SmallHorns => {
            let base = limb(hc, 195.0, hgt * 0.06);
            r.capsule(base, limb(base, 205.0, hgt * 0.3), 0.02, [44, 36, 30]);
        }
        Head::Ears => {
            let base = limb(hc, 200.0, hgt * 0.07);
            r.capsule(base, limb(base, 195.0, hgt * 0.1), hgt * 0.035, dark);
        }
    }
    leg(&mut r, hind, swing[0], mid);
    leg(&mut r, fore, swing[2], mid);
    r.outline();
    r.sprite()
}

/// Taille d'un troupeau dessiné : une bête par tête, plafonnée (décision de
/// l'utilisateur, ISO-2).
pub const HERD_DRAWN_MAX: u64 = 30;

/// Où dessiner la `b`-ième bête d'un troupeau de `n` autour de son centre (en
/// tuiles), et sa variante : hachage fixe (dessin, pas simulation). Le rayon
/// croît comme √n, pour une densité à peu près constante.
pub fn beast_offset(id: u64, b: u64, n: u64) -> (f64, f64, u8) {
    let h = id.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
    let h = (h ^ (h >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let (u, v) = (((h >> 8) & 0xFFFF) as f64 / 65535.0, ((h >> 24) & 0xFFFF) as f64 / 65535.0);
    let radius = 1.6 * (n as f64).sqrt();
    let (r, a) = (radius * u.sqrt(), v * std::f64::consts::TAU);
    (r * a.cos(), r * a.sin(), ((h >> 44) % 3) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn painted(s: &Sprite) -> usize {
        s.rgba.chunks(4).filter(|p| p[3] == 255).count()
    }

    /// Hauteur peinte (pixels opaques, liseré compris) d'un sprite.
    fn painted_height(s: &Sprite) -> usize {
        let rows: Vec<usize> = (0..s.h).filter(|&y| (0..s.w).any(|x| s.rgba[(y * s.w + x) * 4 + 3] >= 230)).collect();
        rows.last().map_or(0, |l| l - rows[0] + 1)
    }

    #[test]
    fn un_adulte_debout_est_a_l_echelle_reelle() {
        // 1,64 m à 64 px de tuile : 0,306 × 64 / 1,7 × 1,64 ≈ 32 px (liseré : +2).
        let look = Look::new(false, 30.0, 7, None);
        let s = human(&look, Pose::Idle, 0, Facing { right: true, front: true }, 64.0);
        let want = 1.64 * px_per_m_up(64.0);
        let got = painted_height(&s) as f64;
        assert!((got - want).abs() <= 4.0, "hauteur {got} px, attendu {want:.1}");
        // Un enfant de 5 ans est nettement plus petit.
        let kid = human(&Look::new(false, 5.0, 7, None), Pose::Idle, 0, Facing { right: true, front: true }, 64.0);
        assert!((painted_height(&kid) as f64) < 0.75 * got);
    }

    #[test]
    fn toutes_les_poses_et_especes_sont_peintes() {
        let look = Look::new(true, 60.0, 3, Some([200, 60, 60]));
        for pose in [Pose::Idle, Pose::Walk, Pose::Run, Pose::Eat, Pose::Drink, Pose::Farm, Pose::Shelter, Pose::Sleep, Pose::Fight] {
            for fr in 0..pose.frames() {
                for tw in [16.0, 32.0, 64.0] {
                    for right in [true, false] {
                        assert!(painted(&human(&look, pose, fr, Facing { right, front: !right }, tw)) > 10, "{pose:?} {tw}");
                    }
                }
            }
        }
        for sp in [Species::Deer, Species::Aurochs, Species::Gazelle, Species::Reindeer, Species::Wolf, Species::CaveLion] {
            for pose in [BeastPose::Stand, BeastPose::Graze, BeastPose::Walk, BeastPose::Run] {
                assert!(painted(&beast(sp, 0, pose, 1, true, 16.0)) > 4, "{sp:?} {pose:?}");
            }
        }
    }

    /// Pixels de chevelure (la couleur de cheveux de l'apparence) d'un sprite.
    fn hair_px(s: &Sprite, look: &Look) -> usize {
        let c = HAIR[look.hair as usize % 3];
        s.rgba.chunks(4).filter(|p| p[3] == 255 && p[..3] == c).count()
    }

    #[test]
    fn homme_et_femme_se_distinguent_a_64_px() {
        // SPR : à 64 px de tuile, la femme porte une chevelure longue bien
        // visible (au moins 12 px de plus que l'homme, même couleur), et
        // l'homme adulte une barbe : des pixels de cheveux sous le milieu de
        // la tête, de face.
        let fr = Facing { right: true, front: true };
        let (mut m, mut f) = (Look::new(false, 30.0, 1, None), Look::new(true, 28.0, 2, None));
        m.hair = 0;
        f.hair = 0;
        let (sm, sf) = (human(&m, Pose::Idle, 0, fr, 64.0), human(&f, Pose::Idle, 0, fr, 64.0));
        let (hm, hf) = (hair_px(&sm, &m), hair_px(&sf, &f));
        assert!(hf >= hm + 12, "cheveux : femme {hf} px, homme {hm} px");
        let gm = human_dim(&m, Pose::Idle, 0, fr, 64.0, DIMORPH, HEAD);
        assert_eq!(hair_px(&gm, &m), hm);
        // Barbe : de la couleur des cheveux dans la moitié avant de la tête.
        let c = HAIR[0];
        let rows: Vec<usize> = (0..sm.h).filter(|&y| (0..sm.w).any(|x| sm.rgba[(y * sm.w + x) * 4 + 3] == 255)).collect();
        let top = rows[0];
        let beard = (top + 3..top + 7)
            .flat_map(|y| (sm.w / 2..sm.w).map(move |x| (x, y)))
            .filter(|&(x, y)| sm.rgba[(y * sm.w + x) * 4..(y * sm.w + x) * 4 + 3] == c)
            .count();
        assert!(beard >= 2, "barbe : {beard} px");
    }

    #[test]
    fn un_aurochs_est_plus_haut_qu_un_loup() {
        let a = painted_height(&beast(Species::Aurochs, 0, BeastPose::Stand, 0, true, 64.0));
        let w = painted_height(&beast(Species::Wolf, 0, BeastPose::Stand, 0, true, 64.0));
        assert!(a as f64 > 1.6 * w as f64, "aurochs {a}, loup {w}");
    }
}
