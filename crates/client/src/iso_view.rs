//! La vue isométrique dans le navigateur (ISO-0), en mode local (`?iso=1`) :
//! sous 8 km de large, la carte passe en isométrique. Le terrain est cuit par
//! blocs (`iso::bake_block`) quelques-uns par image, gardés en cache dans des
//! canevas ; les humains et la faune sont redessinés à chaque image.
//!
//! Mesures affichées (`#iso-mesures`) : images par seconde (médiane et
//! 5ᵉ centile sur 120 images), temps de cuisson d'un bloc, blocs en cache et
//! mémoire. `?banc=1` enchaîne une série de vues et en dresse le tableau.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use cairn_sim::agent::{AgentId, Position};
use cairn_sim::demography::Demographics;
use cairn_sim::fauna::{FaunaId, Herd};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

use cairn_sim::fauna::{HerdState, Pack, Species};
use cairn_sim::{Activity, Behavior, ClanMembership, Kinship, WeatherKind};
use cairn_worldgen::WorldGen;

use crate::buildings::{Building, building, spread};
use crate::decor::{Decor, DecorKind, Sprite, sprite};
use crate::figures::{BeastPose, FIGURE_MIN_TW, Facing, HERD_DRAWN_MAX, Look, Pose, beast, beast_offset, human};
use crate::humid::HumidityGrid;
use crate::lumiere::{glow, sun_at, tint};
use crate::meteo::{FLAME_FRAMES, flame, flame_points, smoke};
use crate::iso::{Iso, bake_block};
use crate::mini::{MiniMap, SIDE, inside};
use crate::{App, document, set_html, set_text};

/// Largeur de vue sous laquelle on passe en isométrique (décisions de
/// l'utilisateur, 2026-11-19).
pub const SWITCH_TILES: f64 = 4000.0; // 8 km (ISO-3 ; 2 km avant)
/// Marge de l'assemblage gardé autour de la vue, en pixels du palier (AFF-5) :
/// la vue s'y déplace sans rien repeindre.
const COMPOSE_MARGIN: f64 = 384.0;
/// Budget de cuisson par image, en millisecondes.
const BAKE_BUDGET_MS: f64 = 8.0;
/// Mémoire de blocs gardée au plus, en mégaoctets.
const CACHE_MAX_MB: f64 = 160.0;

/// Un rectangle en pixels projetés du palier : x, y, largeur, hauteur.
type Rect = (f64, f64, f64, f64);

fn meets(a: Rect, b: Rect) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

fn within(a: Rect, b: Rect) -> bool {
    a.0 >= b.0 && a.1 >= b.1 && a.0 + a.2 <= b.0 + b.2 && a.1 + a.3 <= b.1 + b.3
}

/// L'assemblage gardé (AFF-5) : son origine et sa taille en pixels du
/// palier, son palier, et les blocs dont **tous** les pixels y sont justes.
/// Invariant : chaque pixel de l'assemblage est celui qu'aurait donné le
/// dessin, dans l'ordre du peintre, de tous les blocs en cache — sauf ceux
/// d'un bloc chassé depuis, qui restent vrais (le monde n'a pas changé).
struct Held {
    ax: f64,
    ay: f64,
    cw: u32,
    ch: u32,
    lvl: i32,
    ex: u32,
    drawn: BTreeMap<Key, Rect>,
}

struct Cached {
    canvas: HtmlCanvasElement,
    decor: Vec<Decor>,
    ox: f64,
    oy: f64,
    bytes: usize,
    used: u64,
}

/// Clé d'un bloc : sa place, la taille de tuile (en puissance de deux) et
/// l'exagération (×1 ou ×4).
type Key = (i64, i64, i32, u32);

/// Un sprite prêt à dessiner : son canevas et son pied.
struct SpriteCanvas {
    canvas: HtmlCanvasElement,
    ax: f64,
    ay: f64,
}

/// Ce qu'on dessine par-dessus le sol, trié par profondeur.
enum Item<'a> {
    Decor(&'a Decor),
    Beast { x: f64, y: f64, species: Species, variant: u8, pose: BeastPose, frame: u8, right: bool },
    Human { id: u64, x: f64, y: f64, look: Look, pose: Pose, frame: u8, facing: Facing },
    Building { x: f64, y: f64, kind: Building, abandoned: bool, clan: Option<u64> },
    Flame { x: f64, y: f64, variant: u8, frame: u8 },
}

/// Les blocs d'une vue centrée en (`cx`, `cy`) tuiles : on inverse la
/// projection aux coins de l'écran, avec un bloc de marge.
#[allow(clippy::too_many_arguments)]
fn view_keys(iso: Iso, wg: &WorldGen, cx: f64, cy: f64, w: f64, h: f64, k: f64, ex: u32) -> Vec<Key> {
    let zc = iso.z(wg.elevation(cx as i64, cy as i64));
    let (gx, gy) = iso.project(cx, cy, zc);
    let n = iso.block_tiles();
    let (hw, hh) = (iso.hw(), iso.hh());
    let lvl = iso.tw.log2().round() as i32;
    let inv = |sx: f64, sy: f64| {
        let (u, v) = ((sx - w / 2.0) / k + gx, (sy - h / 2.0) / k + gy + zc);
        let (u, v) = (u / hw, v / hh);
        ((u + v) / 2.0, (v - u) / 2.0)
    };
    let corners = [inv(0.0, 0.0), inv(w, 0.0), inv(0.0, h), inv(w, h)];
    let span = |f: fn(&(f64, f64)) -> f64| {
        let lo = corners.iter().map(f).fold(f64::INFINITY, f64::min);
        let hi = corners.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
        ((lo / n as f64).floor() as i64 - 1, (hi / n as f64).ceil() as i64 + 1)
    };
    let (bx0, bx1) = span(|c| c.0);
    let (by0, by1) = span(|c| c.1);
    let mut keys = Vec::new();
    for bx in bx0..=bx1 {
        for by in by0..=by1 {
            // Rejet grossier : le losange plat du bloc hors de l'écran.
            let (ox, oy) = iso.project((bx * n) as f64, (by * n) as f64, zc);
            let (sx, sy) = ((ox - gx) * k + w / 2.0, (oy - gy) * k + h / 2.0);
            let bw = 2.0 * n as f64 * hw * k;
            if sx + bw / 2.0 < -bw || sx - bw / 2.0 > w + bw || sy > h + bw || sy + bw < -bw {
                continue;
            }
            keys.push((bx, by, lvl, ex));
        }
    }
    keys
}

/// Signature d'une image (AFF-1) : tout ce qui la change, au demi-pixel près.
/// Deux images de même signature sont identiques ; le décor est celui des blocs
/// cuits (les clés visibles et celles qui le sont déjà).
#[allow(clippy::too_many_arguments)]
fn signature(cam: &Cam, unit: f64, lvl: i32, ex: u32, keys: &[Key], cache: &BTreeMap<Key, Cached>, items: &[(f64, Item)], scene: &Scene) -> u64 {
    use std::hash::{Hash, Hasher};
    let q = |v: f64| (v * unit * 2.0).round() as i64;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (cam.w.to_bits(), cam.h.to_bits(), cam.scale.to_bits(), q(cam.cx), q(cam.cy), lvl, ex).hash(&mut h);
    for key in keys {
        (key, cache.contains_key(key)).hash(&mut h);
    }
    scene.selected.hash(&mut h);
    scene.sun_deg.map(|s| (tint(s), (glow(s) * 255.0).round() as i64)).hash(&mut h);
    for (_, it) in items {
        match it {
            Item::Decor(_) => {}
            Item::Human { id, x, y, look, pose, frame, facing } => (0u8, id, q(*x), q(*y), look, pose, frame, facing).hash(&mut h),
            Item::Beast { x, y, species, variant, pose, frame, right } => (1u8, q(*x), q(*y), *species as u8, variant, pose, frame, right).hash(&mut h),
            Item::Building { x, y, kind, abandoned, clan } => (2u8, q(*x), q(*y), kind, abandoned, clan).hash(&mut h),
            Item::Flame { x, y, variant, frame } => (3u8, q(*x), q(*y), variant, frame).hash(&mut h),
        }
    }
    // La mini-carte : les humains au tick reçu.
    for f in &scene.figures {
        if matches!(f.who, Who::Human { .. }) {
            (f.to.0.to_bits(), f.to.1.to_bits()).hash(&mut h);
        }
    }
    h.finish()
}

/// Clé d'un sprite de personnage (ISO-2), à la taille de tuile du moment.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum FigKey {
    Human(Look, Pose, u8, Facing),
    Beast(u8, u8, BeastPose, u8, bool),
    Building(Building, bool, Option<[u8; 3]>),
    Flame(u8, u8),
    Smoke(u8),
}

/// Couleur d'un clan en RGB : la même teinte que son halo dans la vue de
/// dessus (`clan_color_u64` : angle d'or, saturation 70 %, clarté 55 %).
fn clan_rgb(id: u64) -> [u8; 3] {
    let h = (id.wrapping_mul(137) % 360) as f64 / 60.0;
    let (s, l) = (0.7, 0.55);
    let c = (1.0 - (2.0 * l - 1.0f64).abs()) * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8]
}

/// Image d'animation d'une figure : cadence d'affichage (dessin, pas
/// simulation), décalée par figure pour qu'un groupe ne marche pas au pas.
fn anim_frame(now: f64, id: u64, frames: u8, period_ms: f64) -> u8 {
    let phase = (id.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 54) as f64;
    ((now / period_ms + phase) as u64 % u64::from(frames.max(1))) as u8
}

/// En deçà de cette taille de tuile, le décor n'est plus dessiné sprite par
/// sprite : il est cuit dans les blocs (trop nombreux pour chaque image).
const DECOR_MIN_TW: f64 = crate::iso::DECOR_SPRITE_MIN_TW;

/// Compteurs du banc d'affichage (AFF).
#[derive(Default, Clone, Copy)]
pub(crate) struct Stats {
    pub drawn: u64,
    pub skipped: u64,
    /// Temps cumulés par phase (ms) : sol assemblé, cuisson, figures et
    /// décor, mini-carte.
    pub ground_ms: f64,
    pub bake_ms: f64,
    pub items_ms: f64,
    pub mini_ms: f64,
    /// Blocs cuits dans l'image dont le décor aurait été dessiné sans sol
    /// avant AFF-4b (cumul).
    pub decor_held: u64,
    pub visible: usize,
    pub missing: usize,
}

pub struct IsoView {
    pub exag: f64,
    sprites: BTreeMap<(DecorKind, u8, i32), SpriteCanvas>,
    cache: BTreeMap<Key, Cached>,
    queued: BTreeSet<Key>,
    queue: VecDeque<Key>,
    frame: u64,
    frame_ms: VecDeque<f64>,
    last_ts: Option<f64>,
    bake_ms: VecDeque<f64>,
    bench: Option<Bench>,
    /// Canevas où les blocs sont assemblés au pixel près, à la taille du
    /// palier, avant d'être mis à l'échelle de l'écran d'un seul coup : deux
    /// blocs ne peuvent plus être arrondis chacun de son côté (jointures).
    compose: Option<(HtmlCanvasElement, CanvasRenderingContext2d)>,
    /// AFF-5 : l'assemblage se garde d'une image à l'autre, avec une marge
    /// autour de la vue ; `spare` sert à le décaler quand la vue en sort.
    held: Option<Held>,
    spare: Option<(HtmlCanvasElement, CanvasRenderingContext2d)>,
    /// Interrupteur du banc (AFF-5) : `false` réassemble tout à chaque image.
    pub(crate) incremental: bool,
    /// Plafond du cache (Mo) ; le banc peut le relever pour vérifier sans chasse.
    pub(crate) cache_max_mb: f64,
    /// La mini-carte (MINI), si la page en a une.
    mini: Option<MiniView>,
    /// Phases de l'image en cours (à-coups) et images passées : intervalle
    /// entre deux `requestAnimationFrame`, et les phases de l'image qui l'a
    /// ouvert.
    pub(crate) cur: Phases,
    /// Compteurs du banc d'affichage (AFF) : images dessinées, blocs visibles
    /// et blocs encore à cuire dans la dernière image.
    pub(crate) stats: Stats,
    /// Compteurs au dernier affichage des mesures, et son heure (ms) : les
    /// phases s'affichent en ms par seconde.
    shown: Option<(f64, Stats)>,
    /// Signature de la dernière image dessinée (AFF-1) : une image dont la
    /// signature n'a pas changé n'est pas redessinée.
    last_sig: Option<u64>,
    /// Interrupteur du banc (AFF) : `false` redessine à chaque image, comme
    /// avant AFF-1.
    pub(crate) economy: bool,
    /// Sprites des personnages à la taille de tuile `fig_lvl` (vidés quand
    /// elle change) et dernière orientation de chaque figure (quand elle ne
    /// bouge pas, elle garde la sienne).
    figures: BTreeMap<FigKey, SpriteCanvas>,
    fig_lvl: i32,
    facing: BTreeMap<u64, Facing>,
    perf: VecDeque<(f64, Phases)>,
    raf_last: Option<f64>,
    /// Humains dessinés à la dernière image (identifiant, centre à l'écran) :
    /// le clic choisit parmi eux.
    shown_humans: Vec<(u64, f64, f64)>,
}

/// Temps passé dans chaque phase d'une image, en millisecondes.
#[derive(Clone, Copy, Default)]
pub(crate) struct Phases {
    pub sim: f64,
    pub ticks: u32,
    pub ground: f64,
    pub bake: f64,
    pub items: f64,
    pub mini: f64,
    pub panels: f64,
}

impl Phases {
    fn sum(&self) -> f64 {
        self.sim + self.ground + self.bake + self.items + self.mini + self.panels
    }
}

/// La mini-carte à l'écran : son canevas (`#mini`, 2 × `mini::SIDE` px), la
/// peinture affichée, celle en cours, et le glisser du cadre.
struct MiniView {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    base: HtmlCanvasElement,
    bctx: CanvasRenderingContext2d,
    shown: Option<MiniMap>,
    pending: Option<MiniMap>,
    /// Pendant un glisser : écart entre le centre de la vue et le point saisi.
    drag: Option<(f64, f64)>,
    visible: bool,
}

/// La mini-carte couvre ce multiple de la largeur de la vue (décision de
/// l'utilisateur, 2026-11-19).
const MINI_SPAN: f64 = 8.0;
/// Budget de peinture de la mini-carte par image, en millisecondes.
const MINI_BUDGET_MS: f64 = 4.0;

fn canvas_2d(id: Option<&str>, w: u32, h: u32) -> Option<(HtmlCanvasElement, CanvasRenderingContext2d)> {
    let c = match id {
        Some(id) => document().get_element_by_id(id)?.dyn_into::<HtmlCanvasElement>().ok()?,
        None => document().create_element("canvas").ok()?.dyn_into::<HtmlCanvasElement>().ok()?,
    };
    c.set_width(w);
    c.set_height(h);
    let x = c.get_context("2d").ok()??.dyn_into::<CanvasRenderingContext2d>().ok()?;
    x.set_image_smoothing_enabled(false);
    Some((c, x))
}

/// Le banc : une suite de vues (tuile, exagération), chacune mesurée 4 s une
/// fois sa cuisson terminée.
struct Bench {
    steps: Vec<(f64, f64)>,
    i: usize,
    started_at: Option<f64>,
    /// Début du palier en cours (avant cuisson) : mesure le temps de remplir
    /// l'écran.
    step_t0: Option<f64>,
    fill_s: f64,
    rows: Vec<String>,
    /// Début de la mesure en déplacement (la vue glisse d'un écran en 4 s).
    pan_started: Option<f64>,
    /// Tableau des à-coups : une ligne par palier et par régime.
    jolts: Vec<String>,
    /// Centre de la vue au premier palier : chaque palier y revient (le
    /// glissement ne s'accumule pas d'un palier à l'autre).
    home: Option<(f64, f64)>,
}

impl IsoView {
    pub fn new(bench: bool) -> Self {
        Self {
            exag: 1.0,
            sprites: BTreeMap::new(),
            cache: BTreeMap::new(),
            queued: BTreeSet::new(),
            queue: VecDeque::new(),
            frame: 0,
            frame_ms: VecDeque::new(),
            last_ts: None,
            bake_ms: VecDeque::new(),
            compose: None,
            held: None,
            spare: None,
            incremental: true,
            cache_max_mb: CACHE_MAX_MB,
            cur: Phases::default(),
            stats: Stats::default(),
            shown: None,
            last_sig: None,
            economy: true,
            figures: BTreeMap::new(),
            fig_lvl: i32::MIN,
            facing: BTreeMap::new(),
            perf: VecDeque::new(),
            raf_last: None,
            shown_humans: Vec::new(),
            mini: canvas_2d(Some("mini"), 2 * SIDE as u32, 2 * SIDE as u32).zip(canvas_2d(None, SIDE as u32, SIDE as u32)).map(|((canvas, ctx), (base, bctx))| MiniView {
                canvas,
                ctx,
                base,
                bctx,
                shown: None,
                pending: None,
                drag: None,
                visible: false,
            }),
            bench: bench.then(|| Bench {
                steps: vec![(0.5, 1.0), (1.0, 1.0), (2.0, 1.0), (4.0, 1.0), (8.0, 1.0), (16.0, 1.0), (32.0, 1.0), (8.0, 4.0), (16.0, 4.0)],
                i: 0,
                started_at: None,
                step_t0: None,
                fill_s: 0.0,
                rows: Vec::new(),
                pan_started: None,
                jolts: Vec::new(),
                home: None,
            }),
        }
    }

    /// Début d'une image (`requestAnimationFrame`) : clôt la précédente.
    pub(crate) fn frame_begin(&mut self, ts: f64) {
        if let Some(last) = self.raf_last {
            self.perf.push_back((ts - last, self.cur));
            if self.perf.len() > 600 {
                self.perf.pop_front();
            }
        }
        self.cur = Phases::default();
        self.raf_last = Some(ts);
    }

    pub fn toggle_exag(&mut self) {
        self.exag = if self.exag > 1.0 { 1.0 } else { 4.0 };
    }

    /// Dernier intervalle entre deux images, en millisecondes.
    fn raf_dt(&self) -> f64 {
        self.perf.back().map_or(16.7, |p| p.0.min(100.0))
    }

    fn mem_mb(&self) -> f64 {
        self.cache.values().map(|c| c.bytes).sum::<usize>() as f64 / 1e6
    }

    /// Rend la mémoire au-delà du plafond, les blocs les moins récemment
    /// servis d'abord — jamais un bloc servi dans l'image en cours (AFF-4a) :
    /// le plafond borne ce qu'on garde hors de l'écran, pas ce qu'on montre
    /// (sinon, sur un grand écran, chaque cuisson chasse un bloc visible, à
    /// recuire, sans fin).
    fn evict(&mut self) {
        let frame = self.frame;
        while self.mem_mb() > self.cache_max_mb {
            let Some((&k, _)) = self.cache.iter().filter(|(_, c)| c.used != frame).min_by_key(|(_, c)| c.used) else { break };
            self.cache.remove(&k);
        }
    }
}

pub(crate) fn now_ms() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map(|p| p.now()).unwrap_or(0.0)
}

fn percentile(v: &VecDeque<f64>, p: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let mut s: Vec<f64> = v.iter().copied().collect();
    s.sort_by(f64::total_cmp);
    s[((s.len() - 1) as f64 * p).round() as usize]
}

/// Taille de tuile (palier en puissance de deux) pour une échelle de la vue de
/// dessus : à surface égale, une tuile isométrique fait √2 fois l'échelle.
pub fn tile_px(scale: f64) -> f64 {
    let raw = (scale * std::f64::consts::SQRT_2).clamp(0.25, 64.0);
    2f64.powf(raw.log2().round())
}

/// La caméra vue par l'isométrique : centre (tuiles), échelle de la vue de
/// dessus (px par tuile), taille de l'écran.
#[derive(Clone, Copy)]
pub(crate) struct Cam {
    pub cx: f64,
    pub cy: f64,
    pub scale: f64,
    pub w: f64,
    pub h: f64,
}

impl Cam {
    /// La vue isométrique s'applique-t-elle à cette caméra ?
    pub fn iso(&self) -> bool {
        self.w / self.scale < SWITCH_TILES
    }
    /// Un écart à l'écran (px) en écart au sol (tuiles), en isométrique
    /// (inverse de la projection 2:1, relief ignoré : ISO.md).
    pub fn offset_to_tiles(&self, sx: f64, sy: f64) -> (f64, f64) {
        let s = self.scale;
        let (u, v) = (sx * std::f64::consts::SQRT_2 / s, sy * 2.0 * std::f64::consts::SQRT_2 / s);
        ((u + v) / 2.0, (v - u) / 2.0)
    }
    /// L'empreinte de l'écran au sol (quatre coins, en tuiles).
    pub fn footprint(&self) -> [(f64, f64); 4] {
        let at = |px: f64, py: f64| {
            let (dx, dy) = self.offset_to_tiles(px - self.w / 2.0, py - self.h / 2.0);
            (self.cx + dx, self.cy + dy)
        };
        [at(0.0, 0.0), at(self.w, 0.0), at(self.w, self.h), at(0.0, self.h)]
    }
}

/// Qui est dessiné : un humain, ou un troupeau / une meute.
#[derive(Clone, Copy)]
pub(crate) enum Who {
    Human { female: bool, age: f64, clan: Option<u64>, activity: Activity, carrying: bool },
    Herd { species: Species, population: f32, fleeing: bool },
}

/// Une figure de la scène : son identifiant (les troupeaux portent le bit
/// 63), sa position au tick précédent et au tick courant.
#[derive(Clone, Copy)]
pub(crate) struct Figure {
    pub id: u64,
    pub from: (f64, f64),
    pub to: (f64, f64),
    /// Position imposée (LOUPE : la marche rejouée) ; `from` → `to` ne
    /// donne alors que la direction.
    pub at: Option<(f64, f64)>,
    pub who: Who,
}

/// Une construction posée (tuiles).
#[derive(Clone, Copy)]
pub(crate) struct Built {
    pub kind: Building,
    pub clan: Option<u64>,
    pub abandoned: bool,
    pub x: f64,
    pub y: f64,
}

/// Un incendie (`kind: None`) ou une cellule météo, en tuiles.
#[derive(Clone, Copy)]
pub(crate) struct Cell {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub kind: Option<WeatherKind>,
}

/// Ce que l'isométrique dessine, rempli par le mode local (la simulation de
/// l'onglet) ou par le mode serveur (l'instantané reçu) : la vue ne lit
/// qu'elle.
#[derive(Default)]
pub(crate) struct Scene {
    pub figures: Vec<Figure>,
    pub buildings: Vec<Built>,
    pub cells: Vec<Cell>,
    /// Curseur d'interpolation entre `from` et `to`, dans [0, 1].
    pub alpha: f64,
    /// L'humain choisi : entouré au sol.
    pub selected: Option<u64>,
    /// Hauteur du soleil au centre de la vue (degrés), ISO-4 ; `None` :
    /// plein jour.
    pub sun_deg: Option<f64>,
}

/// Marque d'identifiant des troupeaux et meutes (pas de collision avec les
/// humains dans les tables d'orientation).
pub(crate) const HERD_BIT: u64 = 1 << 63;

impl IsoView {
    /// Bêtes et humains de la scène, à leur position interpolée, avec leur
    /// image d'animation.
    fn figure_items(&mut self, scene: &Scene, a: f64, now: f64, items: &mut Vec<(f64, Item<'_>)>) {
            // Bêtes : une par tête simulée, plafonnée, placées par hachage autour
            // du centre du troupeau (l'entité simulée reste le troupeau). Humains :
            // sexe, âge, clan, activité et déplacement (ISO-2).
            for f in &scene.figures {
                let (px, py) = f.from;
                let (x1, y1) = f.to;
                let (x, y) = f.at.unwrap_or((px + (x1 - px) * a, py + (y1 - py) * a));
                let (mx, my) = (x1 - px, y1 - py);
                let moving = mx.abs() + my.abs() > 0.05;
                match f.who {
                    Who::Herd { species, population, fleeing } => {
                        if moving {
                            self.facing.insert(f.id, Facing::of_motion(mx, my));
                        }
                        let right = self.facing.get(&f.id).is_none_or(|f| f.right);
                        let fid = f.id & !HERD_BIT;
                        let n = (population.round() as u64).clamp(1, HERD_DRAWN_MAX);
                        for b in 0..n {
                            let (dx, dy, variant) = beast_offset(fid, b, n);
                            let bid = fid.wrapping_mul(31).wrapping_add(b);
                            let pose = if fleeing {
                                BeastPose::Run
                            } else if moving {
                                BeastPose::Walk
                            } else if variant == 1 {
                                BeastPose::Graze
                            } else {
                                BeastPose::Stand
                            };
                            let frame = anim_frame(now, bid, pose.frames(), if pose == BeastPose::Run { 90.0 } else { 160.0 });
                            items.push((x + dx + y + dy, Item::Beast { x: x + dx, y: y + dy, species, variant, pose, frame, right }));
                        }
                    }
                    Who::Human { female, age, clan, activity, carrying } => {
                        if moving {
                            self.facing.insert(f.id, Facing::of_motion(mx, my));
                        }
                        let facing = self.facing.get(&f.id).copied().unwrap_or(Facing { right: true, front: true });
                        let mut look = Look::new(female, age, f.id, clan.map(clan_rgb));
                        look.carrying = carrying;
                        let pose = Pose::of(activity, moving);
                        let frame = anim_frame(now, f.id, pose.frames(), if pose == Pose::Run { 90.0 } else { 150.0 });
                        items.push((x + y, Item::Human { id: f.id, x, y, look, pose, frame, facing }));
                    }
                }
            }
    }

    /// Dessine une image en isométrique : terrain par blocs, puis décor,
    /// constructions et figures, puis la mini-carte.
    pub(crate) fn render(&mut self, ctx: &CanvasRenderingContext2d, wg: &WorldGen, humid: &mut HumidityGrid, cam: Cam, scene: &Scene) {
        let t0 = now_ms();
        self.frame += 1;

        let (w, h) = (cam.w, cam.h);
        let tw = tile_px(cam.scale);
        let iso = Iso { tw, exag: self.exag };
        // Facteur entre le palier et l'échelle demandée (≈ 0,7 à 1,4).
        let k = cam.scale * std::f64::consts::SQRT_2 / tw;
        let (cx, cy) = (cam.cx, cam.cy);
        let zc = iso.z(wg.elevation(cx as i64, cy as i64));
        let (gx, gy) = iso.project(cx, cy, zc);
        let to_screen = |x: f64, y: f64| ((x - gx) * k + w / 2.0, (y - gy) * k + h / 2.0);

        // Blocs visibles : on inverse la projection aux coins de l'écran.
        let n = iso.block_tiles();
        let (hw, hh) = (iso.hw(), iso.hh());
        let lvl = tw.log2().round() as i32;
        let ex = self.exag as u32;
        let mut keys = view_keys(iso, wg, cx, cy, w, h, k, ex);
        keys.sort_by_key(|&(bx, by, _, _)| (bx + by, bx));

        // Constructions, flammes et figures d'abord : elles ne dépendent pas du
        // sol cuit, et disent si l'image change (AFF-1).
        let a = scene.alpha;
        let ground = |x: f64, y: f64| iso.z(wg.elevation(x.floor() as i64, y.floor() as i64));
        let unit = tw * k; // pixels d'une tuile de large à l'écran
        let now = t0;
        let mut items: Vec<(f64, Item)> = Vec::new();
        for b in &scene.buildings {
            let (dx, dy) = spread(b.kind);
            let (x, y) = (b.x + dx, b.y + dy);
            items.push((x + y, Item::Building { x, y, kind: b.kind, abandoned: b.abandoned, clan: b.clan }));
        }
        // Cellules : leur ellipse à l'écran (centre, demi-axes).
        let r2 = std::f64::consts::SQRT_2;
        let ellipse = |c: &Cell| {
            let (sx, sy) = to_screen_pt(iso.project(c.x, c.y, ground(c.x, c.y)), gx, gy, k, w, h);
            (sx, sy, c.radius * r2 * hw * k, c.radius * r2 * hh * k)
        };
        let on_screen = |(sx, sy, rx, ry): (f64, f64, f64, f64)| sx + rx > 0.0 && sx - rx < w && sy + ry > 0.0 && sy - ry < h;
        for c in scene.cells.iter().filter(|c| c.kind.is_none()) {
            if !on_screen(ellipse(c)) {
                continue;
            }
            for (x, y, variant) in flame_points((c.x, c.y), c.radius) {
                let frame = anim_frame(now, (x.to_bits() ^ y.to_bits()) >> 3, FLAME_FRAMES, 110.0);
                items.push((x + y, Item::Flame { x, y, variant, frame }));
            }
        }
        self.figure_items(scene, a, now, &mut items);
        let sig = signature(&cam, unit, lvl, ex, &keys, &self.cache, &items, scene);
        // Fumée et pluie bougent en continu ; la mini-carte se peint par
        // morceaux ; le banc compte chaque image.
        let animated = scene.cells.iter().any(|c| on_screen(ellipse(c)));
        let mini_busy = self.mini.as_ref().is_some_and(|m| m.pending.is_some() || m.drag.is_some());
        if self.economy && self.bench.is_none() && self.queue.is_empty() && !animated && !mini_busy && self.last_sig == Some(sig) {
            self.stats.skipped += 1;
            return;
        }
        self.last_sig = Some(sig);
        if let Some(last) = self.last_ts {
            self.frame_ms.push_back(t0 - last);
            if self.frame_ms.len() > 120 {
                self.frame_ms.pop_front();
            }
        }
        self.last_ts = Some(t0);

        // On dessine : le fond d'abord (jamais avant la décision, une image
        // sautée doit rester celle affichée).
        let t_ground = now_ms();
        ctx.set_image_smoothing_enabled(false);
        ctx.set_fill_style_str("#12151c");
        ctx.fill_rect(0.0, 0.0, w, h);

        // Dessin des blocs cuits ; les autres vont à la file. Les blocs sont
        // posés à leur origine entière dans le canevas d'assemblage (palier
        // natif), puis l'assemblage est mis à l'échelle de l'écran en un seul
        // tracé.
        let frame = self.frame;
        // L'assemblage couvre la vue et une marge (AFF-5), en pixels du palier.
        let (vw, vh) = (w / k, h / k);
        // Sans assemblage gardé (banc), pas de marge : comme avant AFF-5.
        let margin = if self.incremental { COMPOSE_MARGIN } else { 0.0 };
        let (cw, ch) = ((vw + 2.0 * margin).ceil() as u32 + 2, (vh + 2.0 * margin).ceil() as u32 + 2);
        let (vx0, vy0) = (gx - vw / 2.0, gy - vh / 2.0);
        if self.compose.as_ref().is_none_or(|(c, _)| c.width() != cw || c.height() != ch) {
            self.compose = canvas_2d(None, cw, ch);
            self.spare = canvas_2d(None, cw, ch);
            self.held = None;
        }
        let (nax, nay) = ((vx0 - margin).floor(), (vy0 - margin).floor());
        let mut regions: Vec<Rect> = Vec::new();
        let same = |hd: &Held| hd.lvl == lvl && hd.ex == ex && hd.cw == cw && hd.ch == ch;
        let inside = |hd: &Held| vx0 >= hd.ax + 1.0 && vy0 >= hd.ay + 1.0 && vx0 + vw <= hd.ax + f64::from(cw) - 1.0 && vy0 + vh <= hd.ay + f64::from(ch) - 1.0;
        match self.held.as_mut() {
            Some(hd) if self.incremental && same(hd) && inside(hd) => {}
            Some(hd) if !self.incremental && same(hd) => {
                // Banc : comme avant AFF-5, tout se réassemble à chaque image.
                hd.ax = nax;
                hd.ay = nay;
                hd.drawn.clear();
                regions.push((nax, nay, f64::from(cw), f64::from(ch)));
            }
            Some(hd) if self.incremental && same(hd) => {
                // La vue sort de l'assemblage : on le décale (copie dans le
                // canevas de réserve) ; seule la bande découverte se repeint.
                if let (Some((_, sctx)), Some((ccanvas, _))) = (self.spare.as_ref(), self.compose.as_ref()) {
                    sctx.clear_rect(0.0, 0.0, f64::from(cw), f64::from(ch));
                    let _ = sctx.draw_image_with_html_canvas_element(ccanvas, hd.ax - nax, hd.ay - nay);
                }
                std::mem::swap(&mut self.compose, &mut self.spare);
                let old: Rect = (hd.ax, hd.ay, f64::from(cw), f64::from(ch));
                let new_r: Rect = (nax, nay, f64::from(cw), f64::from(ch));
                hd.ax = nax;
                hd.ay = nay;
                hd.drawn.retain(|_, r| within(*r, old) && within(*r, new_r));
                // La bande découverte : au plus deux rectangles.
                let (ox0, ox1) = (old.0.max(new_r.0), (old.0 + old.2).min(new_r.0 + new_r.2));
                if new_r.1 < old.1 {
                    regions.push((new_r.0, new_r.1, new_r.2, old.1 - new_r.1));
                }
                if new_r.1 + new_r.3 > old.1 + old.3 {
                    regions.push((new_r.0, old.1 + old.3, new_r.2, new_r.1 + new_r.3 - old.1 - old.3));
                }
                let (y0, y1) = (old.1.max(new_r.1), (old.1 + old.3).min(new_r.1 + new_r.3));
                if y1 > y0 {
                    if new_r.0 < ox0 {
                        regions.push((new_r.0, y0, ox0 - new_r.0, y1 - y0));
                    }
                    if new_r.0 + new_r.2 > ox1 {
                        regions.push((ox1, y0, new_r.0 + new_r.2 - ox1, y1 - y0));
                    }
                }
                if ox1 <= ox0 || y1 <= y0 {
                    regions = vec![new_r];
                    hd.drawn.clear();
                }
            }
            _ => {
                self.held = Some(Held { ax: nax, ay: nay, cw, ch, lvl, ex, drawn: BTreeMap::new() });
                regions.push((nax, nay, f64::from(cw), f64::from(ch)));
            }
        }
        self.stats.drawn += 1;
        // Blocs à l'écran (le losange plat du bloc touche l'écran ; la marge
        // de la liste des clés n'est pas comptée).
        let on_view = |&&(bx, by, _, _): &&Key| {
            let pts = [(bx, by), (bx + 1, by), (bx, by + 1), (bx + 1, by + 1)].map(|(u, v)| {
                let (x, y) = iso.project((u * n) as f64, (v * n) as f64, zc);
                to_screen(x, y)
            });
            let (x0, x1) = (pts.iter().map(|p| p.0).fold(f64::INFINITY, f64::min), pts.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max));
            let (y0, y1) = (pts.iter().map(|p| p.1).fold(f64::INFINITY, f64::min), pts.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max));
            x1 > 0.0 && x0 < w && y1 > 0.0 && y0 < h
        };
        self.stats.visible = keys.iter().filter(on_view).count();
        self.stats.missing = keys.iter().filter(on_view).filter(|k| !self.cache.contains_key(k)).count();
        // Les blocs en cache pas encore justes dans l'assemblage : leur
        // rectangle se repeint. Les manquants vont à la file.
        for key in &keys {
            if let Some(c) = self.cache.get_mut(key) {
                c.used = frame;
                let r: Rect = (c.ox, c.oy, f64::from(c.canvas.width()), f64::from(c.canvas.height()));
                if self.held.as_ref().is_some_and(|hd| !hd.drawn.contains_key(key)) {
                    regions.push(r);
                }
            } else if self.queued.insert(*key) {
                self.queue.push_back(*key);
            }
        }
        if !regions.is_empty() {
            self.repaint(&regions, lvl, ex);
        }
        let Some(hd) = self.held.as_ref() else { return };
        let (ax, ay) = (hd.ax, hd.ay);
        // Les blocs dont le sol est posé : seuls leurs arbres et buissons se
        // dessinent (AFF-4b).
        let composed: Vec<Key> = keys.iter().filter(|k| hd.drawn.contains_key(k) && self.cache.contains_key(k)).copied().collect();
        if let Some((canvas, _)) = self.compose.as_ref() {
            // Seule la partie de l'assemblage qui tombe à l'écran est recopiée
            // (pixels entiers du palier, à leur place exacte à l'écran).
            let (sx0, sy0) = ((vx0 - ax).floor().max(0.0), (vy0 - ay).floor().max(0.0));
            let (sx1, sy1) = ((vx0 + vw - ax).ceil().min(f64::from(cw)), (vy0 + vh - ay).ceil().min(f64::from(ch)));
            let (dx, dy) = to_screen(ax + sx0, ay + sy0);
            let _ = ctx.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                canvas,
                sx0,
                sy0,
                sx1 - sx0,
                sy1 - sy0,
                dx,
                dy,
                (sx1 - sx0) * k,
                (sy1 - sy0) * k,
            );
        }
        // On jette de la file ce qui n'est plus à l'écran (palier changé).
        let wanted: BTreeSet<Key> = keys.iter().copied().collect();
        self.queue.retain(|k| wanted.contains(k));
        self.queued.retain(|k| wanted.contains(k));

        // Cuisson dans le budget de l'image : les plus proches du centre d'abord.
        let center = ((cx / n as f64).floor() as i64, (cy / n as f64).floor() as i64);
        self.queue.make_contiguous().sort_by_key(|&(bx, by, _, _)| (bx - center.0).abs() + (by - center.1).abs());
        let start = now_ms();
        self.cur.ground = start - t_ground;
        while now_ms() - start < BAKE_BUDGET_MS {
            let Some(key) = self.queue.pop_front() else { break };
            self.queued.remove(&key);
            let tb = now_ms();
            let blk = bake_block(wg, humid, Iso { tw: 2f64.powi(key.2), exag: key.3 as f64 }, key.0, key.1);
            let Ok(canvas) = document().create_element("canvas").and_then(|e| e.dyn_into::<HtmlCanvasElement>().map_err(Into::into)) else { break };
            canvas.set_width(blk.w as u32);
            canvas.set_height(blk.h as u32);
            if let Ok(Some(c2)) = canvas.get_context("2d")
                && let Ok(c2) = c2.dyn_into::<CanvasRenderingContext2d>()
                && let Ok(img) = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&blk.rgba), blk.w as u32, blk.h as u32)
            {
                let _ = c2.put_image_data(&img, 0.0, 0.0);
            }
            self.bake_ms.push_back(now_ms() - tb);
            if self.bake_ms.len() > 200 {
                self.bake_ms.pop_front();
            }
            self.cache.insert(key, Cached { canvas, decor: blk.decor, ox: blk.ox, oy: blk.oy, bytes: blk.rgba.len(), used: frame });
        }
        let t_items = now_ms();
        self.cur.bake = t_items - start;

        // Par-dessus le sol : décor, constructions, bêtes et humains, triés
        // par profondeur (x + y) et posés sur le sol de leur tuile.
        self.stats.decor_held += keys.iter().filter(|k| self.cache.contains_key(k)).count().saturating_sub(composed.len()) as u64;
        if tw >= DECOR_MIN_TW {
            for key in &composed {
                if let Some(c) = self.cache.get(key) {
                    items.extend(c.decor.iter().map(|d| (d.x + d.y, Item::Decor(d))));
                }
            }
        }
        // Incendies : sol noirci sous le disque (les flammes sont dans `items`).
        for c in scene.cells.iter().filter(|c| c.kind.is_none()) {
            let e = ellipse(c);
            if !on_screen(e) {
                continue;
            }
            ctx.set_global_alpha(0.45);
            ctx.set_fill_style_str("#1c1612");
            ctx.begin_path();
            let _ = ctx.ellipse(e.0, e.1, e.2, e.3, 0.0, 0.0, std::f64::consts::TAU);
            ctx.fill();
            ctx.set_global_alpha(1.0);
        }
        items.sort_by(|p, q| p.0.total_cmp(&q.0));
        let fires: Vec<&Cell> = scene.cells.iter().filter(|c| c.kind.is_none()).collect();
        let lvl_now = tw.log2().round() as i32;
        if self.fig_lvl != lvl_now {
            self.figures.clear();
            self.fig_lvl = lvl_now;
        }
        self.shown_humans.clear();
        // Les humains à l'écran, la zone autour d'eux et leur profondeur : le
        // décor dessiné devant eux s'éclaircit (sinon, en forêt dense, on ne
        // voit qu'une forêt immobile). Seulement quand on les dessine en
        // personnages : au loin, la forêt resterait mitée.
        let veiled_zones: Vec<((f64, f64, f64, f64), f64)> = if tw < FIGURE_MIN_TW {
            Vec::new()
        } else {
            items
                .iter()
                .filter_map(|(depth, it)| match it {
                    Item::Human { x, y, look, .. } => {
                        let (sx, sy) = to_screen_pt(iso.project(*x, *y, ground(*x, *y)), gx, gy, k, w, h);
                        let tall = (look.height_m() * crate::iso::px_per_m_up(unit)).max(3.0);
                        let r = (VEIL_REACH * tall).max(VEIL_MIN_PX);
                        let zone = (sx - r, sy - tall - r, sx + r, sy + r / 2.0);
                        (zone.2 > 0.0 && zone.0 < w && zone.3 > 0.0 && zone.1 < h).then_some((zone, *depth))
                    }
                    _ => None,
                })
                .collect()
        };
        // Flammes dessinées (sprite, position) : la nuit, on les repose après
        // la passe de lumière, car elles éclairent au lieu d'être éclairées.
        let mut lit: Vec<(FigKey, f64, f64)> = Vec::new();
        for (_, item) in &items {
            match item {
                Item::Decor(d) => {
                    // Au cœur d'un incendie, la végétation est consumée
                    // (dessin : le fil ne dit pas encore ce qui a brûlé, P2).
                    if fires.iter().any(|c| (d.x - c.x).hypot(d.y - c.y) < 0.6 * c.radius) {
                        continue;
                    }
                    let (sx, sy) = to_screen_pt(iso.project(d.x, d.y, iso.z(d.elevation)), gx, gy, k, w, h);
                    if sx < -200.0 || sx > w + 200.0 || sy < -20.0 || sy > h + 400.0 {
                        continue;
                    }
                    let sp = self.sprites.entry((d.kind, d.variant, lvl_now)).or_insert_with(|| make_sprite(d.kind, d.variant, tw));
                    let (x0, y0) = (sx - sp.ax * k, sy - sp.ay * k);
                    let rect = (x0, y0, x0 + sp.canvas.width() as f64 * k, y0 + sp.canvas.height() as f64 * k);
                    let veiled = veiled_zones.iter().any(|&(who, wd)| veils(rect, d.x + d.y, who, wd));
                    if veiled {
                        ctx.set_global_alpha(VEIL_ALPHA);
                    }
                    draw_sprite(ctx, sp, sx, sy, k);
                    if veiled {
                        ctx.set_global_alpha(1.0);
                    }
                }
                Item::Building { x, y, kind, abandoned, clan } => {
                    let (sx, sy) = to_screen_pt(iso.project(*x, *y, ground(*x, *y)), gx, gy, k, w, h);
                    if sx < -300.0 || sx > w + 300.0 || sy < -20.0 || sy > h + 300.0 {
                        continue;
                    }
                    let rgb = clan.map(clan_rgb);
                    let sp = self.figures.entry(FigKey::Building(*kind, *abandoned, rgb)).or_insert_with(|| to_canvas(&building(*kind, *abandoned, rgb, tw)));
                    draw_sprite(ctx, sp, sx, sy, k);
                }
                Item::Flame { x, y, variant, frame } => {
                    let (sx, sy) = to_screen_pt(iso.project(*x, *y, ground(*x, *y)), gx, gy, k, w, h);
                    if sx < -40.0 || sx > w + 40.0 || sy < -10.0 || sy > h + 60.0 {
                        continue;
                    }
                    if tw < 8.0 {
                        // Au loin, un point orangé de 2 px.
                        ctx.set_fill_style_str(if *frame == 1 { "#ffd27a" } else { "#f08a2c" });
                        ctx.fill_rect((sx - 1.0).round(), (sy - 2.0).round(), 2.0, 2.0);
                        continue;
                    }
                    let sp = self.figures.entry(FigKey::Flame(*variant, *frame)).or_insert_with(|| to_canvas(&flame(*variant, *frame, tw)));
                    draw_sprite(ctx, sp, sx, sy, k);
                    lit.push((FigKey::Flame(*variant, *frame), sx, sy));
                }
                Item::Beast { x, y, species, variant, pose, frame, right } => {
                    let (sx, sy) = to_screen_pt(iso.project(*x, *y, ground(*x, *y)), gx, gy, k, w, h);
                    if sx < -60.0 || sx > w + 60.0 || sy < -20.0 || sy > h + 60.0 {
                        continue;
                    }
                    if tw < FIGURE_MIN_TW {
                        // Au loin, un marqueur de 2 px au moins (ISO-3).
                        let (bw, bh) = ((unit * 0.5).max(2.0), (unit * 0.3).max(2.0));
                        ctx.set_fill_style_str(crate::species_color(*species));
                        ctx.fill_rect((sx - bw / 2.0).round(), (sy - bh).round(), bw, bh);
                        continue;
                    }
                    let sp = self.figures.entry(FigKey::Beast(*species as u8, *variant, *pose, *frame, *right)).or_insert_with(|| to_canvas(&beast(*species, *variant, *pose, *frame, *right, tw)));
                    draw_sprite(ctx, sp, sx, sy, k);
                }
                Item::Human { id, x, y, look, pose, frame, facing } => {
                    let (sx, sy) = to_screen_pt(iso.project(*x, *y, ground(*x, *y)), gx, gy, k, w, h);
                    if sx < -40.0 || sx > w + 40.0 || sy < -20.0 || sy > h + 60.0 {
                        continue;
                    }
                    let tall = look.height_m() * crate::iso::px_per_m_up(unit);
                    self.shown_humans.push((*id, sx, sy - tall.max(3.0) / 2.0));
                    if scene.selected == Some(*id) {
                        // L'humain choisi : un anneau au sol.
                        let r = (0.6 * crate::iso::px_per_m_across(unit)).max(5.0);
                        ctx.set_stroke_style_str("#e7a94b");
                        ctx.set_line_width(2.0);
                        ctx.begin_path();
                        let _ = ctx.ellipse(sx, sy, r, r / 2.0, 0.0, 0.0, std::f64::consts::TAU);
                        ctx.stroke();
                    }
                    if tw < FIGURE_MIN_TW {
                        // Au loin, un marqueur de 2 × 3 px au moins (ISO-3) :
                        // tête couleur de peau, corps couleur du clan.
                        let (pw, ph) = ((0.55 * crate::iso::px_per_m_across(unit)).max(2.0), tall.max(3.0));
                        let (x0, y0) = ((sx - pw / 2.0).round(), (sy - ph).round());
                        ctx.set_fill_style_str("#e0b48c");
                        ctx.fill_rect(x0, y0, pw, (ph * 0.34).max(1.0));
                        let body = look.clan.map_or_else(|| "#b5562f".to_string(), |c| format!("rgb({},{},{})", c[0], c[1], c[2]));
                        ctx.set_fill_style_str(&body);
                        ctx.fill_rect(x0, y0 + (ph * 0.34).max(1.0), pw, ph - (ph * 0.34).max(1.0));
                        continue;
                    }
                    let sp = self.figures.entry(FigKey::Human(*look, *pose, *frame, *facing)).or_insert_with(|| to_canvas(&human(look, *pose, *frame, *facing, tw)));
                    draw_sprite(ctx, sp, sx, sy, k);
                }
            }
        }

        // Par-dessus tout : fumée des incendies, voile et gouttes de la pluie,
        // voile de la sécheresse.
        for c in &scene.cells {
            let e = ellipse(c);
            if !on_screen(e) {
                continue;
            }
            match c.kind {
                None => {
                    // Quelques volutes qui montent et dérivent, puis s'effacent.
                    let n = (2.0 + c.radius / 4.0).min(10.0) as u64;
                    for i in 0..n {
                        let seed = (c.x.to_bits() ^ c.y.to_bits().rotate_left(17)).wrapping_add(i.wrapping_mul(0x9E37_79B9));
                        let p = (now / 5000.0 + i as f64 * 0.37 + (seed % 1000) as f64 / 1000.0).fract();
                        let ang = (seed >> 12) as f64 / 1000.0;
                        let (ox, oy) = (ang.cos() * 0.6 * c.radius, ang.sin() * 0.6 * c.radius);
                        let (sx, sy) = to_screen_pt(iso.project(c.x + ox, c.y + oy, ground(c.x, c.y)), gx, gy, k, w, h);
                        // Monte jusqu'à ~35 m (au-dessus des arbres), grossit
                        // de 8 à 20 m, dérive.
                        let up = p * 35.0 * crate::iso::px_per_m_up(unit);
                        let drift = p * 12.0 * crate::iso::px_per_m_across(unit);
                        let size = (8.0 + 12.0 * p) as u8;
                        let sp = self.figures.entry(FigKey::Smoke(size)).or_insert_with(|| to_canvas(&smoke(f64::from(size), u64::from(size), tw)));
                        ctx.set_global_alpha(0.85 * (1.0 - p * p));
                        draw_sprite(ctx, sp, sx + drift, sy - up - 2.0 * crate::iso::px_per_m_up(unit), k);
                    }
                    ctx.set_global_alpha(1.0);
                }
                Some(WeatherKind::Rain) => {
                    ctx.save();
                    ctx.begin_path();
                    let _ = ctx.ellipse(e.0, e.1, e.2, e.3, 0.0, 0.0, std::f64::consts::TAU);
                    ctx.clip();
                    ctx.set_fill_style_str("rgba(20,30,52,0.20)");
                    ctx.fill_rect(0.0, 0.0, w, h);
                    // Gouttes : un trait oblique par ~500 px² de l'écran
                    // couvert, à la vitesse réelle (~7 m/s), jamais moins de
                    // 150 px/s pour qu'on les voie tomber au loin.
                    let (x0, x1) = ((e.0 - e.2).max(0.0), (e.0 + e.2).min(w));
                    let (y0, y1) = ((e.1 - e.3).max(0.0), (e.1 + e.3).min(h));
                    let (bw, bh) = (x1 - x0, y1 - y0);
                    let speed = (7.0 * crate::iso::px_per_m_up(unit)).max(150.0);
                    let len = (0.8 * crate::iso::px_per_m_up(unit)).clamp(4.0, 14.0);
                    let n = ((bw * bh) / 500.0).min(2500.0) as u64;
                    ctx.set_stroke_style_str("rgba(176,204,236,0.6)");
                    ctx.set_line_width(1.0);
                    ctx.begin_path();
                    for i in 0..n {
                        let hsh = i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA5A5;
                        let (u, v) = ((hsh >> 16 & 0xFFFF) as f64 / 65535.0, (hsh >> 32 & 0xFFFF) as f64 / 65535.0);
                        let px = x0 + u * bw;
                        let py = y0 + ((v * bh + now / 1000.0 * speed) % bh.max(1.0));
                        ctx.move_to(px.round() + 0.5, py.round());
                        ctx.line_to(px.round() + 0.5 - len * 0.25, py.round() + len);
                    }
                    ctx.stroke();
                    ctx.restore();
                }
                Some(WeatherKind::Drought) => {
                    // Sécheresse : un voile ocre de chaleur (rien ne tombe).
                    ctx.set_fill_style_str("rgba(214,160,64,0.13)");
                    ctx.begin_path();
                    let _ = ctx.ellipse(e.0, e.1, e.2, e.3, 0.0, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }
            }
        }

        // La lumière (ISO-4) : une teinte multipliée sur toute l'image, puis
        // la lueur des incendies la nuit.
        if let Some(sun) = scene.sun_deg {
            let c = tint(sun);
            if c != [255, 255, 255] {
                let _ = ctx.set_global_composite_operation("multiply");
                ctx.set_fill_style_str(&format!("rgb({},{},{})", c[0], c[1], c[2]));
                ctx.fill_rect(0.0, 0.0, w, h);
                let _ = ctx.set_global_composite_operation("source-over");
            }
            let g = glow(sun);
            if g > 0.0 {
                let _ = ctx.set_global_composite_operation("lighter");
                for c in scene.cells.iter().filter(|c| c.kind.is_none()) {
                    let e = ellipse(c);
                    // Halo en anneaux concentriques (2:1, comme le sol), fins
                    // et légers : ils s'additionnent vers le centre.
                    for i in 0..14 {
                        let f = 1.6 - 0.1 * f64::from(i);
                        ctx.set_fill_style_str(&format!("rgba(255,140,50,{:.3})", 0.035 * g));
                        ctx.begin_path();
                        let _ = ctx.ellipse(e.0, e.1, e.2.max(8.0) * f, e.3.max(4.0) * f, 0.0, 0.0, std::f64::consts::TAU);
                        ctx.fill();
                    }
                }
                let _ = ctx.set_global_composite_operation("source-over");
                // Les flammes gardent leur éclat.
                ctx.set_global_alpha(g);
                for (key, sx, sy) in &lit {
                    if let Some(sp) = self.figures.get(key) {
                        draw_sprite(ctx, sp, *sx, *sy, k);
                    }
                }
                ctx.set_global_alpha(1.0);
            }
        }

        let t_mini = now_ms();
        let dots: Vec<(f64, f64)> = scene.figures.iter().filter(|f| matches!(f.who, Who::Human { .. })).map(|f| f.to).collect();
        self.draw_mini(wg, humid, cam, &dots);
        self.cur.items = t_mini - t_items;
        self.cur.mini = now_ms() - t_mini;
        self.stats.ground_ms += self.cur.ground;
        self.stats.bake_ms += self.cur.bake;
        self.stats.items_ms += self.cur.items;
        self.stats.mini_ms += self.cur.mini;

        // La mémoire du cache se rend en fin d'image : un bloc dont le sol
        // vient d'être posé garde son décor jusqu'au bout (AFF-4b).
        self.evict();

        // Mesures.
        if self.frame % 15 == 0 {
            // Où passe le temps, en ms par seconde depuis le dernier affichage
            // (AFF) : sol assemblé, cuisson, décor et figures, mini-carte.
            let now = now_ms();
            let phases = match self.shown {
                Some((t, p)) if now > t => {
                    let r = 1000.0 / (now - t);
                    let st = self.stats;
                    format!(
                        " · par seconde : sol {:.0} ms, cuisson {:.0}, décor et figures {:.0}, mini-carte {:.0}",
                        (st.ground_ms - p.ground_ms) * r,
                        (st.bake_ms - p.bake_ms) * r,
                        (st.items_ms - p.items_ms) * r,
                        (st.mini_ms - p.mini_ms) * r
                    )
                }
                _ => String::new(),
            };
            self.shown = Some((now, self.stats));
            let med = percentile(&self.frame_ms, 0.5);
            let p95 = percentile(&self.frame_ms, 0.95);
            let bake = percentile(&self.bake_ms, 0.5);
            set_text(
                "iso-mesures",
                &(format!(
                    "isométrique · tuile {tw} px · relief ×{} (touche R) · {:.0} images/s (médiane), {:.0} au pire 5 % · cuisson {:.1} ms/bloc · {} blocs, {:.0} Mo · {} en attente · rendu {:.1} ms",
                    self.exag,
                    1000.0 / med.max(0.1),
                    1000.0 / p95.max(0.1),
                    bake,
                    self.cache.len(),
                    self.mem_mb(),
                    self.queue.len(),
                    now_ms() - t0,
                ) + &phases),
            );
        }
    }

    /// L'humain dessiné le plus proche d'un point de l'écran, à `radius` px.
    pub(crate) fn pick(&self, x: f64, y: f64, radius: f64) -> Option<u64> {
        self.shown_humans
            .iter()
            .map(|&(id, sx, sy)| ((sx - x).hypot(sy - y), id))
            .filter(|&(d, _)| d <= radius)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    /// Montre ou cache la mini-carte (elle n'existe qu'en isométrique).
    /// Repeint des régions de l'assemblage (AFF-5) : dans chacune, on efface
    /// et l'on redessine, dans l'ordre du peintre, tous les blocs en cache
    /// qui la touchent ; la région devient exacte. Un bloc entièrement
    /// repeint devient juste ; un bloc touché mais absent du cache cesse de
    /// l'être.
    fn repaint(&mut self, regions: &[Rect], lvl: i32, ex: u32) {
        let (Some(hd), Some((_, cctx))) = (self.held.as_mut(), self.compose.as_ref()) else { return };
        let mut blocks: Vec<(&Key, &Cached)> = self.cache.iter().filter(|(k, _)| k.2 == lvl && k.3 == ex).collect();
        blocks.sort_by_key(|(k, _)| (k.0 + k.1, k.0));
        for &r in regions {
            cctx.save();
            cctx.begin_path();
            cctx.rect(r.0 - hd.ax, r.1 - hd.ay, r.2, r.3);
            cctx.clip();
            cctx.clear_rect(r.0 - hd.ax, r.1 - hd.ay, r.2, r.3);
            for (key, c) in &blocks {
                let br: Rect = (c.ox, c.oy, f64::from(c.canvas.width()), f64::from(c.canvas.height()));
                if meets(br, r) {
                    let _ = cctx.draw_image_with_html_canvas_element(&c.canvas, c.ox - hd.ax, c.oy - hd.ay);
                    if within(br, r) {
                        hd.drawn.insert(**key, br);
                    }
                }
            }
            cctx.restore();
            let cached = &self.cache;
            hd.drawn.retain(|k, br| !meets(*br, r) || cached.contains_key(k));
        }
    }

    /// AFF-5, banc : pixels de l'assemblage gardé qui diffèrent d'un
    /// assemblage refait de zéro (tous les blocs en cache, même origine).
    pub(crate) fn ground_check(&self) -> Option<u32> {
        let hd = self.held.as_ref()?;
        let (_, cctx) = self.compose.as_ref()?;
        let (_, x) = canvas_2d(None, hd.cw, hd.ch)?;
        let mut blocks: Vec<(&Key, &Cached)> = self.cache.iter().filter(|(k, _)| k.2 == hd.lvl && k.3 == hd.ex).collect();
        blocks.sort_by_key(|(k, _)| (k.0 + k.1, k.0));
        for (_, c) in blocks {
            let _ = x.draw_image_with_html_canvas_element(&c.canvas, c.ox - hd.ax, c.oy - hd.ay);
        }
        let (w, h) = (f64::from(hd.cw), f64::from(hd.ch));
        let a = cctx.get_image_data(0.0, 0.0, w, h).ok()?.data();
        let b = x.get_image_data(0.0, 0.0, w, h).ok()?.data();
        Some(a.chunks(4).zip(b.chunks(4)).filter(|(p, q)| p != q).count() as u32)
    }

    /// Vide le cache de blocs et la file (banc AFF).
    pub(crate) fn clear_cache(&mut self) {
        self.held = None;
        self.cache.clear();
        self.queue.clear();
        self.queued.clear();
        self.last_sig = None;
    }

    /// Blocs en attente de cuisson, mémoire du cache (Mo) : banc AFF.
    pub(crate) fn queue_len(&self) -> usize {
        self.queue.len()
    }
    pub(crate) fn cache_mb(&self) -> f64 {
        self.mem_mb()
    }

    /// Temps médian de cuisson d'un bloc (ms), sur les 200 derniers.
    pub(crate) fn bake_median(&self) -> f64 {
        percentile(&self.bake_ms, 0.5)
    }

    /// L'image affichée n'est plus la dernière dessinée (canevas redimensionné,
    /// vue de dessus passée par-dessus) : la prochaine se dessine.
    pub(crate) fn invalidate(&mut self) {
        self.last_sig = None;
    }

    pub(crate) fn show_mini(&mut self, on: bool) {
        if !on {
            self.invalidate();
        }
        let Some(m) = self.mini.as_mut() else { return };
        if m.visible != on {
            m.visible = on;
            let _ = m.canvas.style().set_property("display", if on { "block" } else { "none" });
        }
    }

    /// Peint (par morceaux) et dessine la mini-carte : biomes, humains, cadre
    /// de la zone vue.
    fn draw_mini(&mut self, wg: &WorldGen, humid: &mut HumidityGrid, cam: Cam, humans: &[(f64, f64)]) {
        self.show_mini(true);
        let foot = cam.footprint();
        let (cx, cy) = (cam.cx, cam.cy);
        let span = foot.iter().map(|c| (c.0 - cx).abs().max((c.1 - cy).abs())).fold(0.0, f64::max) * 2.0;
        let extent = MINI_SPAN * span;
        let Some(m) = self.mini.as_mut() else { return };
        // Nouvelle peinture si le zoom a trop changé ou si la vue approche
        // du bord ; jamais pendant un glisser (le repère bougerait sous le
        // doigt).
        if m.drag.is_none() {
            let target = m.pending.as_ref().or(m.shown.as_ref());
            let stale = target.is_none_or(|t| {
                let r = extent / t.extent;
                !(0.7..=1.4).contains(&r) || (cx - t.cx).abs().max((cy - t.cy).abs()) > 0.3 * t.extent
            });
            if stale {
                m.pending = Some(MiniMap::new(cx, cy, extent));
            }
        }
        if let Some(p) = m.pending.as_mut() {
            let start = now_ms();
            p.paint(wg, humid, || now_ms() - start < MINI_BUDGET_MS);
            if p.done() {
                if let Ok(img) = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&p.rgba), SIDE as u32, SIDE as u32) {
                    let _ = m.bctx.put_image_data(&img, 0.0, 0.0);
                }
                m.shown = m.pending.take();
            }
        }
        let side = 2.0 * SIDE as f64;
        m.ctx.set_fill_style_str("#1b202b");
        m.ctx.fill_rect(0.0, 0.0, side, side);
        let Some(shown) = m.shown.as_ref() else { return };
        let _ = m.ctx.draw_image_with_html_canvas_element_and_dw_and_dh(&m.base, 0.0, 0.0, side, side);
        m.ctx.set_fill_style_str("#e6e9ee");
        for &(x, y) in humans {
            let (px, py) = shown.to_mini(x, y);
            m.ctx.fill_rect((2.0 * px).floor() - 1.0, (2.0 * py).floor() - 1.0, 2.0, 2.0);
        }
        m.ctx.set_stroke_style_str("#e7a94b");
        m.ctx.set_line_width(2.0);
        m.ctx.begin_path();
        for (i, c) in foot.iter().enumerate() {
            let (px, py) = shown.to_mini(c.0, c.1);
            if i == 0 {
                m.ctx.move_to(2.0 * px, 2.0 * py);
            } else {
                m.ctx.line_to(2.0 * px, 2.0 * py);
            }
        }
        m.ctx.close_path();
        m.ctx.stroke();
    }

    /// Appui sur la mini-carte, en points de la mini-carte : dans le cadre,
    /// on le saisit ; ailleurs, la vue y saute (et on peut continuer à
    /// glisser). Rend le nouveau centre de la vue.
    pub(crate) fn mini_press(&mut self, cam: Cam, px: f64, py: f64) -> Option<(f64, f64)> {
        let foot = cam.footprint();
        let m = self.mini.as_mut()?;
        let shown = m.shown.as_ref()?;
        let (wx, wy) = shown.to_world(px, py);
        let q = foot.map(|c| shown.to_mini(c.0, c.1));
        let d = if inside(&q, px, py) { (cam.cx - wx, cam.cy - wy) } else { (0.0, 0.0) };
        m.drag = Some(d);
        Some((wx + d.0, wy + d.1))
    }

    /// Glisser sur la mini-carte : le nouveau centre de la vue, si l'on glisse.
    pub(crate) fn mini_drag(&self, px: f64, py: f64) -> Option<(f64, f64)> {
        let m = self.mini.as_ref()?;
        let (Some((dx, dy)), Some(shown)) = (m.drag, m.shown.as_ref()) else { return None };
        let (wx, wy) = shown.to_world(px, py);
        Some((wx + dx, wy + dy))
    }

    pub(crate) fn mini_release(&mut self) {
        if let Some(m) = self.mini.as_mut() {
            m.drag = None;
        }
    }
}

impl App {
    /// La caméra du mode local, vue par l'isométrique.
    pub(crate) fn cam(&self) -> Cam {
        Cam { cx: self.camera.cx, cy: self.camera.cy, scale: self.camera.scale, w: self.width as f64, h: self.height as f64 }
    }

    /// La vue isométrique est-elle active pour la caméra actuelle ?
    pub(crate) fn iso_active(&self) -> bool {
        self.iso.is_some() && self.cam().iso()
    }

    /// La scène du mode local, lue dans la simulation de l'onglet.
    fn local_scene(&self) -> Scene {
        let mut s = Scene { alpha: self.render_alpha, selected: self.selected, ..Scene::default() };
        // L'image montre le trajet du tick précédent au tick courant.
        s.sun_deg = Some(sun_at(self.sim.world.worldgen(), self.camera.cy, self.sim.time.tick.saturating_sub(1), self.render_alpha));
        for (_, (id, herd, pos)) in self.sim.fauna.query::<(&FaunaId, &Herd, &Position)>().iter() {
            let from = self.prev_fauna.get(&id.0).copied().unwrap_or((pos.x, pos.y));
            s.figures.push(Figure { id: id.0 | HERD_BIT, from, to: (pos.x, pos.y), at: None, who: Who::Herd { species: herd.species, population: herd.population, fleeing: herd.state == HerdState::Fleeing } });
        }
        for (_, (id, pack, pos)) in self.sim.fauna.query::<(&FaunaId, &Pack, &Position)>().iter() {
            let from = self.prev_fauna.get(&id.0).copied().unwrap_or((pos.x, pos.y));
            s.figures.push(Figure { id: id.0 | HERD_BIT, from, to: (pos.x, pos.y), at: None, who: Who::Herd { species: pack.species, population: pack.population, fleeing: false } });
        }
        let tick = self.sim.time.tick;
        // Un nourrisson (moins d'un an) est porté par sa mère : on ne le
        // dessine pas, elle le porte (décision de l'utilisateur, ISO-2).
        let alive: BTreeSet<u64> = self.sim.agents.query::<&AgentId>().iter().map(|(_, id)| id.0).collect();
        let infants: BTreeMap<u64, u64> = self
            .sim
            .agents
            .query::<(&AgentId, &Demographics, &Kinship)>()
            .iter()
            .filter(|(_, (_, d, _))| d.age_years(tick) < 1.0)
            .filter_map(|(_, (id, _, k))| k.mother.map(|m| (id.0, m.0)))
            .filter(|(_, m)| alive.contains(m))
            .collect();
        let mothers: BTreeSet<u64> = infants.values().copied().collect();
        for (_, (id, pos, demo, beh, clan)) in self.sim.agents.query::<(&AgentId, &Position, &Demographics, &Behavior, Option<&ClanMembership>)>().iter() {
            if infants.contains_key(&id.0) {
                continue;
            }
            let from = self.prev_pos.get(&id.0).copied().unwrap_or((pos.x, pos.y));
            s.figures.push(Figure {
                id: id.0,
                from,
                to: (pos.x, pos.y),
                at: None,
                who: Who::Human {
                    female: demo.sex == cairn_sim::Sex::Female,
                    age: demo.age_years(tick),
                    clan: clan.and_then(|c| c.0).map(|c| c.0),
                    activity: beh.activity,
                    carrying: mothers.contains(&id.0),
                },
            });
        }
        for f in &self.sim.fires {
            s.cells.push(Cell { x: f.pos.0, y: f.pos.1, radius: f.radius, kind: None });
        }
        for c in &self.sim.weather {
            s.cells.push(Cell { x: c.pos.0, y: c.pos.1, radius: c.radius, kind: Some(c.kind) });
        }
        // `?essai_meteo=1` (pluie) ou `=2` (sécheresse), avec un incendie :
        // des cellules de **dessin seulement**, près de la caméra, pour voir
        // le rendu sans attendre que le monde en produise (rien n'entre dans
        // la simulation).
        if let Some(m) = crate::query_param_u64("essai_meteo") {
            let (cx, cy) = (self.camera.cx, self.camera.cy);
            s.cells.push(Cell { x: cx - 10.0, y: cy + 10.0, radius: 24.0, kind: None });
            let kind = if m == 2 { WeatherKind::Drought } else { WeatherKind::Rain };
            s.cells.push(Cell { x: cx + 300.0, y: cy - 300.0, radius: 750.0, kind: Some(kind) });
        }
        for st in &self.sim.structures {
            s.buildings.push(Built { kind: Building::Structure(st.kind), clan: Some(st.clan.0), abandoned: st.abandoned_since.is_some(), x: st.pos.0, y: st.pos.1 });
        }
        s
    }

    /// Dessine une image en isométrique (mode local).
    pub(crate) fn render_iso(&mut self) {
        let scene = self.local_scene();
        let cam = self.cam();
        let Some(view) = self.iso.as_mut() else { return };
        view.render(&self.ctx, self.sim.world.worldgen(), &mut self.humid, cam, &scene);
    }

    pub(crate) fn show_mini(&mut self, on: bool) {
        if let Some(v) = self.iso.as_mut() {
            v.show_mini(on);
        }
    }

    pub(crate) fn mini_press(&mut self, px: f64, py: f64) {
        let cam = self.cam();
        let Some(c) = self.iso.as_mut().and_then(|v| v.mini_press(cam, px, py)) else { return };
        (self.camera.cx, self.camera.cy) = c;
        self.set_follow(false);
        self.invalidate_terrain();
    }

    pub(crate) fn mini_drag(&mut self, px: f64, py: f64) {
        let Some(c) = self.iso.as_ref().and_then(|v| v.mini_drag(px, py)) else { return };
        (self.camera.cx, self.camera.cy) = c;
        self.invalidate_terrain();
    }

    pub(crate) fn mini_release(&mut self) {
        if let Some(v) = self.iso.as_mut() {
            v.mini_release();
        }
    }

    /// Le banc : une vue après l'autre, mesurée 4 s une fois la file vide.
    /// Appelé à chaque image, isométrique ou non : un palier trop large pour
    /// l'écran resterait en vue de dessus, et le banc l'attendrait sans fin.
    pub(crate) fn bench_step(&mut self, now: f64) {
        let width = self.width as f64;
        let Some(view) = self.iso.as_mut() else { return };
        let Some(b) = view.bench.as_mut() else { return };
        if b.i >= b.steps.len() {
            return;
        }
        let (tw, exag) = b.steps[b.i];
        let header = "<tr><th>tuile</th><th>relief</th><th>remplir l'écran (s)</th><th>images/s</th><th>pire 5 %</th><th>ms/bloc</th><th>blocs</th><th>Mo</th></tr>";
        let show = |b: &Bench, state: &str| {
            set_html("iso-banc", &format!("<table>{header}{}</table><p>{state}</p>", b.rows.join("")));
        };
        if width * std::f64::consts::SQRT_2 / tw >= SWITCH_TILES {
            b.rows.push(format!("<tr><td>{tw} px</td><td>×{exag}</td><td colspan=\"6\">écran trop large : vue de dessus à ce palier</td></tr>"));
            b.i += 1;
            if b.i >= b.steps.len() {
                set_html("iso-banc", &bench_done_html(b, header));
            } else {
                show(b, "Banc en cours…");
            }
            return;
        }
        if view.exag != exag || (self.camera.scale * std::f64::consts::SQRT_2 - tw).abs() > 1e-6 {
            view.exag = exag;
            self.camera.scale = tw / std::f64::consts::SQRT_2;
            let (hx, hy) = *b.home.get_or_insert((self.camera.cx, self.camera.cy));
            self.camera.cx = hx;
            self.camera.cy = hy;
            b.started_at = None;
            b.step_t0 = Some(now);
            view.frame_ms.clear();
            b.pan_started = None;
            // Cache vidé : le temps de remplissage mesure une vraie cuisson.
            view.cache.clear();
            view.queue.clear();
            view.queued.clear();
            show(b, &format!("Banc : palier {} sur {} ({tw} px de tuile), cuisson…", b.i + 1, b.steps.len()));
            return;
        }
        let _ = width;
        if !view.queue.is_empty() && b.pan_started.is_none() {
            if view.frame % 30 == 0 {
                show(b, &format!("Banc : palier {} sur {} ({tw} px de tuile), cuisson — {} blocs en attente", b.i + 1, b.steps.len(), view.queue.len()));
            }
            return;
        }
        match b.started_at {
            None => {
                b.started_at = Some(now);
                b.fill_s = b.step_t0.map_or(0.0, |t| (now - t) / 1000.0);
                view.frame_ms.clear();
                view.perf.clear();
                show(b, &format!("Banc : palier {} sur {} ({tw} px de tuile), mesure des images (4 s)…", b.i + 1, b.steps.len()));
            }
            Some(t) if now - t > 4000.0 && b.pan_started.is_none() => {
                let mem = view.cache.values().map(|c| c.bytes).sum::<usize>() as f64 / 1e6;
                let med = percentile(&view.frame_ms, 0.5);
                let p95 = percentile(&view.frame_ms, 0.95);
                b.rows.push(format!(
                    "<tr><td>{tw} px</td><td>×{exag}</td><td>{:.1}</td><td>{:.0}</td><td>{:.0}</td><td>{:.1}</td><td>{}</td><td>{:.0}</td></tr>",
                    b.fill_s,
                    1000.0 / med.max(0.1),
                    1000.0 / p95.max(0.1),
                    percentile(&view.bake_ms, 0.5),
                    view.cache.len(),
                    mem
                ));
                b.jolts.push(jolt_row(&view.perf, tw, exag, "fixe"));
                // Puis la vue glisse d'un écran en 4 s : cuisson et
                // mini-carte travaillent.
                b.pan_started = Some(now);
                view.perf.clear();
                show(b, &format!("Banc : palier {} sur {} ({tw} px de tuile), mesure en déplacement (4 s)…", b.i + 1, b.steps.len()));
            }
            Some(_) => {
                let Some(p0) = b.pan_started else { return };
                if now - p0 > 4000.0 {
                    b.jolts.push(jolt_row(&view.perf, tw, exag, "glisse"));
                    b.pan_started = None;
                    b.started_at = None;
                    b.step_t0 = None;
                    b.i += 1;
                    if b.i >= b.steps.len() {
                        set_html("iso-banc", &bench_done_html(b, header));
                    } else {
                        set_html("iso-banc", &format!("<table>{header}{}</table><p>Banc en cours…</p>", b.rows.join("")));
                    }
                    return;
                }
                // Glissement : un écran (en tuiles au sol) en 4 s.
                let tiles = width / self.camera.scale;
                let pan_dt = view.raf_dt();
                self.camera.cx += tiles / 4000.0 * pan_dt;
                self.invalidate_terrain();
            }
        }
    }
}

/// Ligne du tableau des à-coups : le pire 5 % des images (par intervalle
/// entre deux `requestAnimationFrame`), ses phases moyennes, et la part
/// des images qui portent un tick.
fn jolt_row(perf: &VecDeque<(f64, Phases)>, tw: f64, exag: f64, regime: &str) -> String {
    let n = perf.len();
    if n < 20 {
        return format!("<tr><td>{tw} px ×{exag}</td><td>{regime}</td><td>{n}</td><td colspan=\"13\">trop peu d'images pour un pire 5 %</td></tr>");
    }
    let mut v: Vec<&(f64, Phases)> = perf.iter().collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let med = v[n / 2].0;
    let worst = &v[n - n.div_ceil(20)..];
    let m = worst.len() as f64;
    let avg = |f: fn(&Phases) -> f64| worst.iter().map(|w| f(&w.1)).sum::<f64>() / m;
    let dur = worst.iter().map(|w| w.0).sum::<f64>() / m;
    let tick_all = perf.iter().filter(|p| p.1.ticks > 0).count() as f64 / n as f64 * 100.0;
    let tick_worst = worst.iter().filter(|p| p.1.ticks > 0).count() as f64 / m * 100.0;
    let rest = worst.iter().map(|w| w.0 - w.1.sum()).sum::<f64>() / m;
    // Moyennes sur toutes les images, pour comparer.
    let all_avg = |f: fn(&Phases) -> f64| perf.iter().map(|p| f(&p.1)).sum::<f64>() / n as f64;
    format!(
        "<tr><td>{tw} px ×{exag}</td><td>{regime}</td><td>{n}</td><td>{:.0}</td><td>{:.0}</td><td>{tick_all:.0} %</td><td>{tick_worst:.0} %</td><td>{dur:.1}</td><td>{:.1}</td><td>{:.1}</td><td>{:.1}</td><td>{:.1}</td><td>{:.1}</td><td>{:.1}</td><td>{rest:.1}</td><td>{:.1} / {:.1}</td></tr>",
        1000.0 / med.max(0.1),
        1000.0 / v[((n - 1) as f64 * 0.95).round() as usize].0.max(0.1),
        avg(|p| p.sim),
        avg(|p| p.ground),
        avg(|p| p.bake),
        avg(|p| p.items),
        avg(|p| p.mini),
        avg(|p| p.panels),
        all_avg(|p| p.sim),
        all_avg(|p| p.sum()),
    )
}

/// Le sprite d'un élément de décor, peint dans un canevas une fois pour toutes
/// (par taille de tuile).
fn make_sprite(kind: DecorKind, variant: u8, tw: f64) -> SpriteCanvas {
    let sp = sprite(kind, variant, tw);
    let canvas: HtmlCanvasElement = document().create_element("canvas").expect("canvas").dyn_into().expect("canvas");
    canvas.set_width(sp.w as u32);
    canvas.set_height(sp.h as u32);
    if let Ok(Some(c2)) = canvas.get_context("2d")
        && let Ok(c2) = c2.dyn_into::<CanvasRenderingContext2d>()
        && let Ok(img) = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&sp.rgba), sp.w as u32, sp.h as u32)
    {
        let _ = c2.put_image_data(&img, 0.0, 0.0);
    }
    SpriteCanvas { canvas, ax: sp.ax, ay: sp.ay }
}

/// Les deux tableaux du banc terminé.
fn bench_done_html(b: &Bench, header: &str) -> String {
    let jh = "<tr><th>palier</th><th>régime</th><th>images</th><th>images/s</th><th>pire 5 %</th><th>tick (toutes)</th><th>tick (pire 5 %)</th><th>pire 5 % : ms</th><th>sim</th><th>sol</th><th>cuisson</th><th>entités</th><th>mini</th><th>panneaux</th><th>hors code</th><th>moy. sim / travail</th></tr>";
    format!(
        "<table>{header}{}</table><p>À-coups (ms, moyennes du pire 5 %) :</p><table>{jh}{}</table><p>Banc terminé. Une capture de ces tableaux suffit.</p>",
        b.rows.join(""),
        b.jolts.join("")
    )
}

/// Un sprite généré, mis dans un canevas une fois pour toutes.
fn to_canvas(sp: &Sprite) -> SpriteCanvas {
    let canvas: HtmlCanvasElement = document().create_element("canvas").expect("canvas").dyn_into().expect("canvas");
    canvas.set_width(sp.w as u32);
    canvas.set_height(sp.h as u32);
    if let Ok(Some(c2)) = canvas.get_context("2d")
        && let Ok(c2) = c2.dyn_into::<CanvasRenderingContext2d>()
        && let Ok(img) = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&sp.rgba), sp.w as u32, sp.h as u32)
    {
        let _ = c2.put_image_data(&img, 0.0, 0.0);
    }
    SpriteCanvas { canvas, ax: sp.ax, ay: sp.ay }
}

/// Pose un sprite par son pied en (sx, sy), à l'échelle `k` du palier.
fn draw_sprite(ctx: &CanvasRenderingContext2d, sp: &SpriteCanvas, sx: f64, sy: f64, k: f64) {
    let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
        &sp.canvas,
        (sx - sp.ax * k).round(),
        (sy - sp.ay * k).round(),
        (sp.canvas.width() as f64 * k).round(),
        (sp.canvas.height() as f64 * k).round(),
    );
}

fn to_screen_pt(p: (f64, f64), gx: f64, gy: f64, k: f64, w: f64, h: f64) -> (f64, f64) {
    ((p.0 - gx) * k + w / 2.0, (p.1 - gy) * k + h / 2.0)
}

/// Opacité d'un décor qui cache l'humain choisi : en forêt dense, plusieurs
/// houppiers s'empilent devant lui (0,3 ne suffisait pas, retour de
/// l'utilisateur).
const VEIL_ALPHA: f64 = 0.12;
/// La zone éclaircie autour de l'humain choisi, en hauteurs d'humain de
/// chaque côté (au moins `VEIL_MIN_PX`) : on voit aussi où il va.
const VEIL_REACH: f64 = 2.5;
const VEIL_MIN_PX: f64 = 48.0;

/// Un décor voile-t-il un humain ? Il est devant lui (plus profond dans
/// l'ordre de dessin) et son image recouvre sa silhouette. Rectangles écran
/// `(x0, y0, x1, y1)`.
fn veils(decor: (f64, f64, f64, f64), depth: f64, who: (f64, f64, f64, f64), who_depth: f64) -> bool {
    depth > who_depth && decor.0 < who.2 && who.0 < decor.2 && decor.1 < who.3 && who.1 < decor.3
}

#[cfg(test)]
mod tests {
    use super::veils;
    use super::{Cam, Item, Scene, signature};
    use crate::figures::{Facing, Look, Pose};
    use std::collections::BTreeMap;

    /// AFF-1 : une image sautée doit être celle déjà affichée. Un humain qui
    /// avance d'un pixel à l'écran, ou change d'image d'animation, redessine ;
    /// un dixième de pixel non.
    #[test]
    fn la_signature_change_des_qu_un_pixel_change() {
        let cam = Cam { cx: 100.0, cy: 100.0, scale: 32.0, w: 800.0, h: 600.0 };
        let unit = 32.0; // pixels par tuile
        let look = Look::new(false, 30.0, 7, None);
        let facing = Facing { right: true, front: true };
        let sig = |x: f64, frame: u8| {
            let items = vec![(0.0, Item::Human { id: 7, x, y: 100.0, look, pose: Pose::Walk, frame, facing })];
            signature(&cam, unit, 5, 1, &[], &BTreeMap::new(), &items, &Scene::default())
        };
        let base = sig(100.0, 0);
        assert_eq!(base, sig(100.0 + 0.1 / unit, 0), "un dixième de pixel : même image");
        assert_ne!(base, sig(100.0 + 1.0 / unit, 0), "un pixel : nouvelle image");
        assert_ne!(base, sig(100.0, 1), "autre image d'animation : nouvelle image");
        let moved = Cam { cx: 100.0 + 1.0 / unit, ..cam };
        let items = vec![(0.0, Item::Human { id: 7, x: 100.0, y: 100.0, look, pose: Pose::Walk, frame: 0, facing })];
        assert_ne!(base, signature(&moved, unit, 5, 1, &[], &BTreeMap::new(), &items, &Scene::default()), "caméra déplacée d'un pixel");
    }

    #[test]
    fn un_arbre_devant_l_humain_choisi_le_voile_pas_celui_de_derriere() {
        let who = (100.0, 80.0, 106.0, 100.0);
        // Houppier au-dessus de lui, pied plus bas à l'écran : devant.
        assert!(veils((70.0, 40.0, 130.0, 110.0), 12.0, who, 10.0), "devant et par-dessus");
        assert!(!veils((70.0, 40.0, 130.0, 110.0), 8.0, who, 10.0), "derrière : dessiné avant lui");
        assert!(!veils((200.0, 40.0, 260.0, 110.0), 12.0, who, 10.0), "devant mais à côté");
        // Un bord commun ne voile pas.
        assert!(!veils((106.0, 40.0, 160.0, 110.0), 12.0, who, 10.0), "jointif");
    }
}
