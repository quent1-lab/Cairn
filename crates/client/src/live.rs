//! Le mode **observateur** (`?live=1`) : le monde ne tourne plus dans
//! l'onglet, il tourne sur le serveur (`cairn-server`) ; le client n'en reçoit
//! que ce qui se dessine.
//!
//! Ce que le fil apporte, et ce qu'il n'apporte pas :
//! - la **seed**, une fois ([`Hello`]) : le terrain est régénéré ici, aucun
//!   octet de tuile ne transite ;
//! - l'**instantané** de la fenêtre regardée, à 5 Hz ([`WorldSnapshot`]) ; on
//!   interpole les positions entre les deux derniers pour que le mouvement
//!   reste continu.
//!
//! Le panneau d'inspection, les gestes divins et la Chronique restent au mode
//! local tant que le protocole ne les porte pas (incréments suivants de SRV).

use std::cell::RefCell;
use std::collections::BTreeMap;

use cairn_core::WorldSeed;
use cairn_core::scale::tiles_to_km;
use cairn_core::time::SimTime;
use cairn_protocol::{ClientMsg, FaunaRole, PROTOCOL_VERSION, Region, ServerMsg, WorldSnapshot};
use cairn_worldgen::WorldGen;
use wasm_bindgen::prelude::*;
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{BinaryType, CanvasRenderingContext2d, HtmlCanvasElement, ImageData, MessageEvent, WebSocket};

use crate::palette::Layer;
use crate::{
    MAX_SCALE, MIN_SCALE, activity_color, clan_color_u64, document, render, set_display, set_html,
    set_text, species_color, structure_color, structure_offset, window,
};

/// Période des instantanés côté serveur (5 Hz) : sert à l'interpolation.
const FRAME_MS: f64 = 200.0;
/// Marge autour de l'écran, en fraction de sa largeur : on demande un peu
/// plus que ce qu'on voit, pour qu'un petit déplacement ne laisse pas un bord
/// vide le temps qu'arrive l'instantané suivant.
const REGION_MARGIN: f64 = 0.25;

thread_local! {
    static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
    /// Le choix à annoncer à la page, une fois `LIVE` rendu : la page rappelle
    /// aussitôt la vue (`suivre_humain`…), ce qui paniquerait (« already
    /// borrowed ») si l'événement partait pendant l'emprunt.
    static ANNOUNCE: std::cell::Cell<Option<Option<u64>>> = const { std::cell::Cell::new(None) };
}

struct Live {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    socket: WebSocket,
    width: usize,
    height: usize,
    cx: f64,
    cy: f64,
    scale: f64,
    drag: Option<(f64, f64)>,
    /// Le terrain n'existe qu'une fois la seed connue.
    worldgen: Option<WorldGen>,
    terrain: Vec<u8>,
    terrain_valid: bool,
    /// L'humidité commune à toutes les vues (FON).
    humid: crate::humid::HumidityGrid,
    snapshot: Option<WorldSnapshot>,
    /// Positions de l'instantané précédent, par identifiant : le point de
    /// départ de l'interpolation.
    prev_agents: BTreeMap<u64, (f64, f64)>,
    prev_fauna: BTreeMap<u64, (f64, f64)>,
    /// La caméra ne s'est pas encore posée sur le peuple.
    framed: bool,
    subscribed: Option<Region>,
    status: String,
    /// L'humain choisi d'un clic (ou d'un lien), entouré sur la carte ; la
    /// page lit son inspection par `/api/humain`.
    selected: Option<u64>,
    /// Les doigts (ou la souris) posés sur la carte, par identifiant de
    /// pointeur : un seul fait glisser, deux font pincer.
    pointers: BTreeMap<i32, (f64, f64)>,
    /// Où le pointeur s'est posé : un relâché tout près est un clic.
    press: Option<(f64, f64)>,
    /// La caméra suit l'humain choisi, image par image.
    follow: bool,
    /// La vue isométrique sous 8 km de large (ISO-S), sauf `?iso=0`.
    iso: Option<crate::iso_view::IsoView>,
    /// Tick de l'instantané courant, et quand il a changé : l'interpolation
    /// va d'un tick au suivant, pas d'un instantané au suivant (à 1 tick/s,
    /// cinq instantanés de suite portent les mêmes positions).
    clock: TickClock,
    /// LOUPE : l'humain suivi en différé ralenti, et l'instant de la dernière
    /// image (pour avancer le différé).
    loupe: Option<crate::loupe::Loupe>,
    /// Banc d'affichage (AFF) : la caméra glisse en ligne droite, départ
    /// (tuiles), vitesse (tuiles par seconde), heure de départ (ms).
    pan: Option<((f64, f64), (f64, f64), f64)>,
    /// Temps passé dans `frame`, cumulé (banc d'affichage, AFF).
    busy_ms: f64,
    last_frame_ms: f64,
}

/// L'horloge d'interpolation du mode serveur : le serveur publie 5 instantanés
/// par seconde quelle que soit sa cadence de ticks, et seuls ceux qui portent
/// un nouveau tick font bouger le monde. Le trajet d'un tick au suivant
/// s'étale sur l'intervalle mesuré entre deux changements de tick.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TickClock {
    tick: Option<u64>,
    since_ms: f64,
    period_ms: f64,
}

impl TickClock {
    pub fn new() -> Self {
        Self { tick: None, since_ms: 0.0, period_ms: FRAME_MS }
    }
    /// Un instantané au tick `tick` arrive à `now` : vrai s'il ouvre un
    /// nouveau trajet (le tick a changé).
    pub fn on_snapshot(&mut self, tick: u64, now: f64) -> bool {
        if self.tick == Some(tick) {
            return false;
        }
        if self.tick.is_some() {
            let span = (now - self.since_ms).clamp(FRAME_MS * 0.5, 5_000.0);
            self.period_ms = 0.7 * self.period_ms + 0.3 * span;
        }
        self.tick = Some(tick);
        self.since_ms = now;
        true
    }
    /// Où en est le trajet en cours, dans [0, 1].
    pub fn alpha(&self, now: f64) -> f64 {
        ((now - self.since_ms) / self.period_ms.max(1.0)).clamp(0.0, 1.0)
    }
}

fn with_live(f: impl FnOnce(&mut Live)) {
    LIVE.with(|slot| {
        if let Some(l) = slot.borrow_mut().as_mut() {
            f(l);
        }
    });
    if let Some(id) = ANNOUNCE.take() {
        dispatch_selection(id);
    }
}

fn now_ms() -> f64 {
    window().performance().map(|p| p.now()).unwrap_or(0.0)
}

/// L'adresse du serveur : `?server=hôte:port`, sinon celui qui a servi la page.
fn server_url() -> String {
    let loc = window().location();
    let search = loc.search().unwrap_or_default();
    let host = search
        .trim_start_matches('?')
        .split('&')
        .find_map(|kv| kv.strip_prefix("server="))
        .map(str::to_owned)
        .unwrap_or_else(|| loc.host().unwrap_or_default());
    let secure = loc.protocol().map(|p| p == "https:").unwrap_or(false);
    format!("{}://{host}/ws", if secure { "wss" } else { "ws" })
}

pub fn start() -> Result<(), JsValue> {
    let canvas = document()
        .get_element_by_id("view")
        .ok_or("canvas #view introuvable")?
        .dyn_into::<HtmlCanvasElement>()?;
    let ctx = canvas
        .get_context("2d")?
        .ok_or("contexte 2d indisponible")?
        .dyn_into::<CanvasRenderingContext2d>()?;
    // Ce qui suppose une simulation locale n'a pas de sens ici ; la page
    // passe en vue d'observateur (épurée, outils sur demande).
    for id in ["panel-right", "panel-params"] {
        set_display(id, false);
    }
    if let Some(body) = document().body() {
        let _ = body.class_list().add_1("observateur");
    }

    let socket = WebSocket::new(&server_url())?;
    socket.set_binary_type(BinaryType::Arraybuffer);
    let on_message = Closure::<dyn FnMut(MessageEvent)>::new(|e: MessageEvent| {
        if let Ok(buf) = e.data().dyn_into::<js_sys::ArrayBuffer>() {
            let bytes = js_sys::Uint8Array::new(&buf).to_vec();
            with_live(|l| l.on_message(&bytes));
        }
    });
    socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    on_message.forget();
    let on_close = Closure::<dyn FnMut(JsValue)>::new(|_| {
        with_live(|l| l.status = "connexion perdue — rechargez la page".into());
    });
    socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));
    on_close.forget();

    let mut live = Live {
        canvas,
        ctx,
        socket,
        width: 0,
        height: 0,
        cx: 0.0,
        cy: 0.0,
        scale: 2.0,
        drag: None,
        worldgen: None,
        terrain: Vec::new(),
        terrain_valid: false,
        humid: crate::humid::HumidityGrid::new(),
        snapshot: None,
        prev_agents: BTreeMap::new(),
        prev_fauna: BTreeMap::new(),
        framed: false,
        subscribed: None,
        selected: None,
        pointers: BTreeMap::new(),
        press: None,
        follow: false,
        status: "connexion au serveur…".into(),
        iso: (!crate::query_param_u64("iso").is_some_and(|v| v == 0)).then(|| crate::iso_view::IsoView::new(false)),
        clock: TickClock::new(),
        loupe: None,
        pan: None,
        busy_ms: 0.0,
        last_frame_ms: 0.0,
    };
    if live.iso.is_some()
        && let Some(body) = document().body()
    {
        let _ = body.class_list().add_1("iso");
        if crate::query_param_present("mesures") {
            let _ = body.class_list().add_1("mesures");
        }
    }
    live.resize();
    LIVE.with(|slot| *slot.borrow_mut() = Some(live));
    install_handlers()?;
    schedule_frame();
    Ok(())
}

impl Live {
    fn resize(&mut self) {
        let win = window();
        let w = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(800.0) as usize;
        let h = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(600.0) as usize;
        self.width = w.max(1);
        self.height = h.max(1);
        self.canvas.set_width(self.width as u32);
        self.canvas.set_height(self.height as u32);
        self.terrain_valid = false;
        if let Some(v) = self.iso.as_mut() {
            v.invalidate();
        }
    }

    /// Curseur d'interpolation : où en est-on entre le dernier tick reçu et
    /// le suivant attendu.
    fn alpha(&self) -> f64 {
        self.clock.alpha(now_ms())
    }

    fn cam(&self) -> crate::iso_view::Cam {
        crate::iso_view::Cam { cx: self.cx, cy: self.cy, scale: self.scale, w: self.width as f64, h: self.height as f64 }
    }

    /// L'isométrique s'applique-t-elle à la caméra actuelle ?
    fn iso_active(&self) -> bool {
        self.iso.is_some() && self.cam().iso()
    }

    /// Un écart à l'écran (px) en écart au sol (tuiles), selon la vue.
    fn offset_to_tiles(&self, sx: f64, sy: f64) -> (f64, f64) {
        if self.iso_active() { self.cam().offset_to_tiles(sx, sy) } else { (sx / self.scale, sy / self.scale) }
    }

    /// Le point du monde sous un pixel de l'écran.
    fn tile_at(&self, px: f64, py: f64) -> (f64, f64) {
        let (dx, dy) = self.offset_to_tiles(px - self.width as f64 / 2.0, py - self.height as f64 / 2.0);
        (self.cx + dx, self.cy + dy)
    }

    fn scene(&self) -> crate::iso_view::Scene {
        if let Some(sc) = self.loupe_scene() {
            return sc;
        }
        let mut sc = match &self.snapshot {
            Some(snap) => scene_of(snap, &self.prev_agents, &self.prev_fauna),
            None => crate::iso_view::Scene::default(),
        };
        sc.alpha = self.alpha();
        sc.selected = self.selected;
        if let (Some(snap), Some(wg)) = (&self.snapshot, &self.worldgen) {
            sc.sun_deg = Some(crate::lumiere::sun_at(wg, self.cy, snap.status.tick.saturating_sub(1), sc.alpha));
        }
        sc
    }

    /// LOUPE : la scène au tick affiché, tirée des instantanés gardés ;
    /// l'humain suivi, lui, est à sa marche rejouée.
    fn loupe_scene(&self) -> Option<crate::iso_view::Scene> {
        let l = self.loupe.as_ref()?;
        let (s0, s1, a) = l.snapshots()?;
        let prev_a: BTreeMap<u64, (f64, f64)> = s0.agents.iter().map(|g| (g.id, (g.x, g.y))).collect();
        let prev_f: BTreeMap<u64, (f64, f64)> = s0.fauna.iter().map(|f| (f.id, (f.x, f.y))).collect();
        let mut sc = scene_of(s1, &prev_a, &prev_f);
        sc.alpha = a;
        sc.selected = Some(l.id);
        if let Some((pos, dir)) = l.position() {
            let to = (pos.0 + dir.0, pos.1 + dir.1);
            match sc.figures.iter_mut().find(|f| f.id == l.id) {
                Some(f) => {
                    f.from = pos;
                    f.to = to;
                    f.at = Some(pos);
                }
                None => {
                    // Hors des instantanés gardés (il vient d'y entrer) : son
                    // allure depuis le dernier instantané qui le porte.
                    let g = s1.agents.iter().chain(s0.agents.iter()).find(|g| g.id == l.id).or_else(|| self.snapshot.as_ref().and_then(|s| s.agents.iter().find(|g| g.id == l.id)));
                    if let Some(g) = g {
                        sc.figures.push(crate::iso_view::Figure {
                            id: l.id,
                            from: pos,
                            to,
                            at: Some(pos),
                            who: crate::iso_view::Who::Human { female: g.sex == cairn_sim::Sex::Female, age: f64::from(g.age_years), clan: g.clan, activity: g.activity, carrying: false },
                        });
                    }
                }
            }
        }
        if let Some(wg) = &self.worldgen {
            let h = l.play.floor();
            sc.sun_deg = Some(crate::lumiere::sun_at(wg, self.cy, h as u64, l.play - h));
        }
        Some(sc)
    }

    fn on_message(&mut self, bytes: &[u8]) {
        let Ok(msg) = cairn_protocol::decode::<ServerMsg>(bytes) else {
            self.status = "message illisible — client et serveur de versions différentes ?".into();
            return;
        };
        match msg {
            ServerMsg::Hello(h) => {
                if h.protocol != PROTOCOL_VERSION {
                    self.status = format!(
                        "protocole {} attendu, le serveur parle {} — rechargez la page",
                        PROTOCOL_VERSION, h.protocol
                    );
                    let _ = self.socket.close();
                    return;
                }
                // La même génération que le serveur (`Sim::new`, configuration
                // par défaut) : sinon on peindrait un autre monde sous les pas.
                self.worldgen = Some(WorldGen::new(WorldSeed(h.seed)));
                self.terrain_valid = false;
                self.status = format!("connecté · seed {}", h.seed);
                // Avant de savoir où est le peuple, on regarde tout le monde
                // pour le trouver ; la caméra se posera au premier instantané.
                self.send_subscribe(Region::everything());
            }
            ServerMsg::Snapshot(snap) => {
                // Le point de départ de l'interpolation ne change qu'avec le
                // tick : un instantané au même tick n'apporte que la fenêtre
                // (abonnement) et les humains qui y entrent.
                let now = now_ms();
                // Position affichée juste avant (l'interpolation en cours
                // n'était peut-être pas finie) : le départ du nouveau trajet.
                let a = self.alpha();
                if self.clock.on_snapshot(snap.status.tick, now)
                    && let Some(old) = &self.snapshot
                {
                    let mid = |p: Option<&(f64, f64)>, x: f64, y: f64| {
                        let (px, py) = p.copied().unwrap_or((x, y));
                        (px + (x - px) * a, py + (y - py) * a)
                    };
                    self.prev_agents = old.agents.iter().map(|g| (g.id, mid(self.prev_agents.get(&g.id), g.x, g.y))).collect();
                    self.prev_fauna = old.fauna.iter().map(|f| (f.id, mid(self.prev_fauna.get(&f.id), f.x, f.y))).collect();
                }
                if !self.framed {
                    self.frame_on(&snap);
                }
                if let Some(l) = self.loupe.as_mut() {
                    l.on_snapshot((*snap).clone());
                }
                self.snapshot = Some(*snap);
            }
            ServerMsg::Trail { id, ticks } => {
                if let (Some(l), Some(wg)) = (self.loupe.as_mut(), &self.worldgen)
                    && l.id == id
                {
                    l.on_trail(wg, ticks);
                }
            }
            ServerMsg::Refused(why) => self.status = format!("refusé : {why}"),
            ServerMsg::Chronicle(_) | ServerMsg::MiracleResult(_) => {}
        }
    }

    /// Pose la caméra sur le peuple (le premier foyer, à défaut le premier
    /// humain), puis restreint l'abonnement à ce qu'on voit.
    fn frame_on(&mut self, snap: &WorldSnapshot) {
        let target = snap
            .clans
            .first()
            .map(|c| (c.home_x, c.home_y))
            .or_else(|| snap.agents.first().map(|a| (a.x, a.y)));
        if let Some((x, y)) = target {
            self.cx = x;
            self.cy = y;
            self.framed = true;
            self.terrain_valid = false;
        }
    }

    fn send_subscribe(&mut self, region: Region) {
        if self.socket.ready_state() != WebSocket::OPEN || self.subscribed == Some(region) {
            return;
        }
        if let Ok(bytes) = cairn_protocol::encode(&ClientMsg::Subscribe { region }) {
            let _ = self.socket.send_with_u8_array(&bytes);
            self.subscribed = Some(region);
        }
    }

    /// La fenêtre visible, élargie de la marge. On ne renvoie l'abonnement
    /// que si l'écran est sorti de la fenêtre déjà demandée.
    fn update_subscription(&mut self) {
        if !self.framed {
            return;
        }
        let (half_w, half_h) = if self.iso_active() {
            // En isométrique, l'écran couvre un losange au sol : sa boîte.
            let f = self.cam().footprint();
            let hx = f.iter().map(|c| (c.0 - self.cx).abs()).fold(0.0, f64::max);
            let hy = f.iter().map(|c| (c.1 - self.cy).abs()).fold(0.0, f64::max);
            (hx, hy)
        } else {
            (self.width as f64 / 2.0 / self.scale, self.height as f64 / 2.0 / self.scale)
        };
        // Suivre : l'humain peut marcher d'un bout à l'autre de l'écran entre
        // deux instantanés ; la fenêtre demandée porte au-delà de l'écran ce
        // qu'il peut parcourir en un tick, quel que soit le zoom.
        let reach = if self.follow { FOLLOW_REACH_TILES } else { 0.0 };
        let (half_w, half_h) = (half_w + reach, half_h + reach);
        // LOUPE : on regarde le passé, mais les instantanés gardés doivent
        // couvrir là où l'humain suivi est **maintenant** (on le rejouera là).
        let (cx, cy) = self.loupe.as_ref().and_then(|l| l.live_position()).unwrap_or((self.cx, self.cy));
        let seen = Region {
            min_x: (cx - half_w) as i64,
            min_y: (cy - half_h) as i64,
            max_x: (cx + half_w) as i64,
            max_y: (cy + half_h) as i64,
        };
        let inside = self.subscribed.is_some_and(|r| {
            r != Region::everything()
                && r.min_x <= seen.min_x
                && r.min_y <= seen.min_y
                && r.max_x >= seen.max_x
                && r.max_y >= seen.max_y
                // Un zoom avant laisse l'écran dans la fenêtre : on la resserre
                // quand même dès qu'elle est trop grande pour ce qu'on voit.
                && (r.max_x - r.min_x) as f64 <= 4.0 * half_w * (1.0 + REGION_MARGIN)
        });
        if inside {
            return;
        }
        let m = 1.0 + REGION_MARGIN;
        self.send_subscribe(Region::around(
            (cx, cy),
            (half_w * m).ceil() as i64,
            (half_h * m).ceil() as i64,
        ));
    }

    fn frame(&mut self) {
        let now = now_ms();
        self.frame_inner(now);
        self.busy_ms += now_ms() - now;
    }

    fn frame_inner(&mut self, now: f64) {
        let dt = if self.last_frame_ms > 0.0 { (now - self.last_frame_ms).min(250.0) } else { 0.0 };
        self.last_frame_ms = now;
        if self.loupe.is_some() {
            let a = self.alpha();
            let l = self.loupe.as_mut().expect("loupe");
            if let Some(wg) = &self.worldgen {
                l.advance(wg, dt, a);
            }
            if let Some(((x, y), _)) = l.position()
                && ((x - self.cx).abs() * self.scale > 0.5 || (y - self.cy).abs() * self.scale > 0.5)
            {
                self.cx = x;
                self.cy = y;
                self.framed = true;
                self.terrain_valid = false;
            }
        }
        // Suivre l'humain choisi : la caméra se pose sur sa position interpolée.
        if self.follow
            && let Some(sel) = self.selected
        {
            let found = self.snapshot.as_ref().and_then(|s| s.agents.iter().find(|a| a.id == sel)).map(|a| (a.x, a.y));
            if let Some((x, y)) = found {
                let (wx, wy) = self.world_of(sel, x, y);
                if (wx - self.cx).abs() * self.scale > 0.5 || (wy - self.cy).abs() * self.scale > 0.5 {
                    self.cx = wx;
                    self.cy = wy;
                    self.framed = true;
                    self.terrain_valid = false;
                }
            }
        }
        self.update_subscription();
        if self.iso_active()
            && let Some(wg) = &self.worldgen
        {
            if let Some(((x0, y0), (vx, vy), t0)) = self.pan {
                let t = (now - t0) / 1000.0;
                (self.cx, self.cy) = (x0 + vx * t, y0 + vy * t);
            }
            let (scene, cam) = (self.scene(), self.cam());
            if let Some(v) = self.iso.as_mut() {
                v.render(&self.ctx, wg, &mut self.humid, cam, &scene);
            }
            self.update_readout();
            return;
        }
        if let Some(v) = self.iso.as_mut() {
            v.show_mini(false);
            set_text("iso-mesures", "vue de dessus (au-delà de 8 km de large) : zoomer pour passer en isométrique");
        }
        if let (Some(wg), false) = (&self.worldgen, self.terrain_valid) {
            self.terrain = render::render_to_buffer(
                wg,
                &mut self.humid,
                self.cx,
                self.cy,
                self.scale,
                Layer::Biome,
                self.width,
                self.height,
            );
            self.terrain_valid = true;
        }
        if self.terrain_valid {
            if let Ok(img) = ImageData::new_with_u8_clamped_array_and_sh(
                Clamped(&self.terrain),
                self.width as u32,
                self.height as u32,
            ) {
                let _ = self.ctx.put_image_data(&img, 0.0, 0.0);
            }
        } else {
            self.ctx.set_fill_style_str("#0b0d12");
            self.ctx.fill_rect(0.0, 0.0, self.width as f64, self.height as f64);
        }
        self.draw_entities();
        self.update_readout();
    }

    fn draw_entities(&self) {
        let Some(snap) = &self.snapshot else { return };
        let (w, h) = (self.width as f64, self.height as f64);
        let (cx, cy, scale) = (self.cx, self.cy, self.scale);
        let a = self.alpha();
        let to_screen = |x: f64, y: f64| ((x - cx) * scale + w / 2.0, (y - cy) * scale + h / 2.0);
        let place = |prev: Option<&(f64, f64)>, x: f64, y: f64| {
            let (px, py) = prev.copied().unwrap_or((x, y));
            to_screen(px + (x - px) * a, py + (y - py) * a)
        };
        let ctx = &self.ctx;
        let tau = std::f64::consts::TAU;

        // Territoires et foyers : le même fond que le mode local.
        let terr_r = cairn_sim::social::RESIDENCE_RADIUS_TILES * scale;
        ctx.set_line_width(1.0);
        ctx.set_global_alpha(0.28);
        for clan in &snap.clans {
            let (sx, sy) = to_screen(clan.home_x, clan.home_y);
            ctx.set_stroke_style_str(&clan_color_u64(clan.id));
            ctx.begin_path();
            let _ = ctx.arc(sx, sy, terr_r, 0.0, tau);
            ctx.stroke();
        }
        ctx.set_global_alpha(1.0);
        ctx.set_stroke_style_str("#e0503a");
        for &(ia, ib, t) in &snap.tensions {
            if t < 0.05 {
                continue;
            }
            let home = |id: u64| snap.clans.iter().find(|c| c.id == id).map(|c| (c.home_x, c.home_y));
            let (Some(pa), Some(pb)) = (home(ia), home(ib)) else { continue };
            let (ax, ay) = to_screen(pa.0, pa.1);
            let (bx, by) = to_screen(pb.0, pb.1);
            ctx.set_global_alpha(f64::from(t).clamp(0.2, 0.9));
            ctx.set_line_width(1.0 + 3.0 * f64::from(t));
            ctx.begin_path();
            ctx.move_to(ax, ay);
            ctx.line_to(bx, by);
            ctx.stroke();
        }
        ctx.set_global_alpha(1.0);
        ctx.set_line_width(2.0);
        for clan in &snap.clans {
            let (sx, sy) = to_screen(clan.home_x, clan.home_y);
            ctx.set_stroke_style_str(&clan_color_u64(clan.id));
            ctx.begin_path();
            let _ = ctx.arc(sx, sy, (scale * 6.0).clamp(6.0, 40.0), 0.0, tau);
            ctx.stroke();
        }
        for st in &snap.structures {
            let (bx, by) = to_screen(st.x, st.y);
            let (ox, oy) = structure_offset(st.kind);
            let sz = (scale * 4.0).clamp(5.0, 12.0);
            ctx.set_global_alpha(if st.abandoned { 0.4 } else { 1.0 });
            ctx.set_fill_style_str(structure_color(st.kind));
            ctx.fill_rect(bx + ox - sz / 2.0, by + oy - sz / 2.0, sz, sz);
        }
        // Feux et météo : des voiles translucides.
        for cell in &snap.weather {
            let (sx, sy) = to_screen(cell.x, cell.y);
            let (alpha, color) = match cell.kind {
                None => (0.4, "#ff6a2a"),
                Some(cairn_sim::WeatherKind::Rain) => (0.14, "#5aa9ff"),
                Some(_) => (0.14, "#d8a24a"),
            };
            ctx.set_global_alpha(alpha);
            ctx.set_fill_style_str(color);
            ctx.begin_path();
            let _ = ctx.arc(sx, sy, (cell.radius * scale).max(2.0), 0.0, tau);
            ctx.fill();
        }
        ctx.set_global_alpha(0.95);
        ctx.set_fill_style_str("#ded0ff");
        for &(x, y) in &snap.shrines {
            let (sx, sy) = to_screen(x, y);
            ctx.begin_path();
            ctx.move_to(sx, sy - 5.0);
            ctx.line_to(sx + 5.0, sy);
            ctx.line_to(sx, sy + 5.0);
            ctx.line_to(sx - 5.0, sy);
            ctx.close_path();
            ctx.fill();
        }
        ctx.set_global_alpha(1.0);

        // La faune, puis les humains par-dessus : un carré par groupe, un
        // carré par être, à la taille de l'âge.
        for f in &snap.fauna {
            let (sx, sy) = place(self.prev_fauna.get(&f.id), f.x, f.y);
            let sz = match f.role {
                FaunaRole::Herd => ((scale * 1.5) * (1.0 + f64::from(f.population) / 60.0)).clamp(3.0, 16.0),
                FaunaRole::Pack => ((scale * 1.5) * (1.0 + f64::from(f.population) / 8.0)).clamp(3.0, 12.0),
            };
            ctx.set_fill_style_str(species_color(f.species));
            ctx.fill_rect(sx - sz / 2.0, sy - sz / 2.0, sz, sz);
        }
        let s = scale.clamp(2.5, 8.0);
        for ag in &snap.agents {
            let (sx, sy) = place(self.prev_agents.get(&ag.id), ag.x, ag.y);
            let adult = ag.age_years >= 14.0;
            let sz = if adult { s } else { (s * 0.55).max(2.0) };
            ctx.set_fill_style_str(activity_color(ag.activity));
            ctx.fill_rect(sx - sz / 2.0, sy - sz / 2.0, sz, sz);
        }
        // L'humain choisi : un carré d'accent autour de lui.
        if let Some(sel) = self.selected
            && let Some(ag) = snap.agents.iter().find(|a| a.id == sel)
        {
            let (sx, sy) = place(self.prev_agents.get(&ag.id), ag.x, ag.y);
            ctx.set_stroke_style_str("#e7a94b");
            ctx.set_line_width(2.0);
            ctx.stroke_rect(sx - 9.0, sy - 9.0, 18.0, 18.0);
        }
    }

    fn update_readout(&self) {
        set_text(
            "readout",
            &format!(
                "{} · centre ({:.0}, {:.0}) km · largeur {:.1} km",
                self.status,
                tiles_to_km(self.cx),
                tiles_to_km(self.cy),
                tiles_to_km(if self.iso_active() {
                    // En isométrique : la diagonale au sol de l'écran.
                    let f = self.cam().footprint();
                    (f[1].0 - f[3].0).hypot(f[1].1 - f[3].1)
                } else {
                    self.width as f64 / self.scale
                }),
            ),
        );
        let Some(snap) = &self.snapshot else { return };
        let s = &snap.status;
        let t = SimTime { tick: s.tick };
        // La date suit l'instantané (et donc la lumière de la vue) ;
        // `/api/status`, relu toutes les 5 s, retardait de plusieurs heures de
        // jeu. En loupe, c'est l'heure qu'on regarde, pas celle du direct :
        // le dock (seule date visible sur téléphone) et la barre la montrent.
        let t = self.loupe.as_ref().map_or(t, |l| SimTime { tick: l.play.floor() as u64 });
        set_html("dock-date", &format!("An <b>{}</b> · jour <b>{}</b> · <b>{}</b> h", t.year(), t.day_of_year(), t.hour_of_day()));
        set_text("obs-date", &format!("an {}, jour {}, {} h", t.year(), t.day_of_year(), t.hour_of_day()));
        set_text("faith-value", &format!("{:.0}", s.faith));
        set_text("sim-readout", &format!("{:.0} gibier · {:.0} prédateurs", s.herbivores, s.predators));
        set_html(
            "pop-stats",
            &format!(
                "<div>{} humains ({} ♀, {} ♂, {} enfants) · {} naissances, {} morts · {} clans · {} visibles</div>",
                s.population,
                s.females,
                s.males,
                s.children,
                s.births,
                s.deaths,
                snap.clans.len(),
                snap.agents.len(),
            ),
        );
    }

    fn on_wheel(&mut self, delta_y: f64, mx: f64, my: f64) {
        self.zoom_at((-delta_y * 0.0015).exp(), mx, my);
    }

    /// Zoome d'un facteur en gardant fixe le point du monde sous (mx, my).
    fn zoom_at(&mut self, factor: f64, mx: f64, my: f64) {
        let (wx, wy) = self.tile_at(mx, my);
        self.scale = (self.scale * factor).clamp(MIN_SCALE, MAX_SCALE);
        let (dx, dy) = self.offset_to_tiles(mx - self.width as f64 / 2.0, my - self.height as f64 / 2.0);
        self.cx = wx - dx;
        self.cy = wy - dy;
        self.terrain_valid = false;
    }

    fn on_move(&mut self, px: f64, py: f64) {
        if let Some((lx, ly)) = self.drag {
            let (dx, dy) = self.offset_to_tiles(px - lx, py - ly);
            self.cx -= dx;
            self.cy -= dy;
            self.drag = Some((px, py));
            self.terrain_valid = false;
        }
    }

    // ── Pointeurs : souris, doigt, stylet ──────────────────────────────

    fn pointer_down(&mut self, id: i32, x: f64, y: f64) {
        self.pointers.insert(id, (x, y));
        self.follow = false;
        if self.pointers.len() == 1 {
            self.drag = Some((x, y));
            self.press = Some((x, y));
        } else {
            // Un second doigt : ce n'est plus un clic, et le glissé s'arrête.
            self.drag = None;
            self.press = None;
        }
    }

    fn pointer_move(&mut self, id: i32, x: f64, y: f64) {
        let Some(&old) = self.pointers.get(&id) else { return };
        if self.pointers.len() == 2 {
            // Pincer : le rapport des écarts entre les deux doigts, centré sur
            // leur milieu.
            let other = self.pointers.iter().find(|(k, _)| **k != id).map(|(_, v)| *v).unwrap_or(old);
            let before = (old.0 - other.0).hypot(old.1 - other.1);
            let after = (x - other.0).hypot(y - other.1);
            if before > 1.0 && after > 1.0 {
                self.zoom_at(after / before, (x + other.0) / 2.0, (y + other.1) / 2.0);
            }
        } else {
            self.on_move(x, y);
        }
        self.pointers.insert(id, (x, y));
    }

    /// `finger` : un doigt ou un stylet, moins précis qu'une souris — il bouge
    /// un peu en touchant, et un humain au loin fait un ou deux pixels.
    fn pointer_up(&mut self, id: i32, x: f64, y: f64, finger: bool) {
        self.pointers.remove(&id);
        let (still, radius) = if finger { (TAP_SLOP_FINGER_PX, PICK_RADIUS_FINGER_PX) } else { (6.0, PICK_RADIUS_PX) };
        if let Some((px, py)) = self.press.take()
            && (x - px).hypot(y - py) < still
        {
            self.pick(x, y, radius);
        }
        self.drag = if self.pointers.len() == 1 { self.pointers.values().next().copied() } else { None };
    }

    /// Le clic : l'humain le plus proche sous le pointeur, ou personne.
    fn pick(&mut self, x: f64, y: f64, radius: f64) {
        if self.iso_active() {
            self.selected = self.iso.as_ref().and_then(|v| v.pick(x, y, radius));
            announce_selection(self.selected);
            return;
        }
        let Some(snap) = &self.snapshot else { return };
        let mut best: Option<(f64, u64)> = None;
        for ag in &snap.agents {
            let (sx, sy) = self.screen_of(ag.id, ag.x, ag.y);
            let d = (sx - x).hypot(sy - y);
            if d <= radius && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, ag.id));
            }
        }
        self.selected = best.map(|(_, id)| id);
        announce_selection(self.selected);
    }

    /// Position d'un humain dans le monde, interpolée comme au dessin.
    fn world_of(&self, id: u64, x: f64, y: f64) -> (f64, f64) {
        let a = self.alpha();
        let (px, py) = self.prev_agents.get(&id).copied().unwrap_or((x, y));
        (px + (x - px) * a, py + (y - py) * a)
    }

    /// Position à l'écran d'un humain, interpolée comme au dessin.
    fn screen_of(&self, id: u64, x: f64, y: f64) -> (f64, f64) {
        let (wx, wy) = self.world_of(id, x, y);
        ((wx - self.cx) * self.scale + self.width as f64 / 2.0, (wy - self.cy) * self.scale + self.height as f64 / 2.0)
    }
}

/// Rayon de clic autour d'un humain, en pixels d'écran.
const PICK_RADIUS_PX: f64 = 16.0;
/// Au doigt : la moitié de la cible tactile usuelle (~ 48 px de côté)
/// au-delà du rayon souris, et le doigt peut glisser de 12 px en touchant.
const PICK_RADIUS_FINGER_PX: f64 = 32.0;
const TAP_SLOP_FINGER_PX: f64 = 12.0;

/// Prévient la page qu'un humain est choisi (ou plus personne) : un événement
/// `cairn-humain` sur la fenêtre, dont `detail` porte l'identifiant ou `null`.
/// Il part à la sortie de `with_live`, l'emprunt rendu.
fn announce_selection(id: Option<u64>) {
    ANNOUNCE.set(Some(id));
}

fn dispatch_selection(id: Option<u64>) {
    let init = web_sys::CustomEventInit::new();
    init.set_detail(&id.map_or(JsValue::NULL, |v| JsValue::from_f64(v as f64)));
    if let Ok(ev) = web_sys::CustomEvent::new_with_event_init_dict("cairn-humain", &init) {
        let _ = window().dispatch_event(&ev);
    }
}

/// Choisir un humain depuis la page (lien direct `#humain-<id>`).
#[wasm_bindgen]
pub fn choisir_humain(id: f64) {
    with_live(|l| l.selected = (id >= 0.0).then_some(id as u64));
}

/// Suivre (ou non) l'humain choisi : la caméra se cale sur lui à chaque image.
#[wasm_bindgen]
pub fn suivre_humain(on: bool) {
    with_live(|l| {
        // Le zoom ne change pas : la fenêtre demandée au serveur s'élargit
        // (FOLLOW_REACH_TILES, `update_subscription`).
        l.follow = on;
        l.subscribed = None;
    });
}

/// LOUPE : suivre un humain de près en différé ralenti (`id` < 0 : quitter).
/// Le serveur envoie alors son fil, un tick par pas ; la vue se cale sur sa
/// marche rejouée, au zoom le plus proche.
#[wasm_bindgen]
pub fn loupe(id: f64) {
    with_live(|l| {
        let msg = if id >= 0.0 { ClientMsg::Follow { id: id as u64 } } else { ClientMsg::Unfollow };
        if l.socket.ready_state() == WebSocket::OPEN
            && let Ok(bytes) = cairn_protocol::encode(&msg)
        {
            let _ = l.socket.send_with_u8_array(&bytes);
        }
        if id >= 0.0 {
            let tick = l.snapshot.as_ref().map_or(0, |s| s.status.tick);
            l.loupe = Some(crate::loupe::Loupe::new(id as u64, tick));
            l.selected = Some(id as u64);
            l.follow = false;
            l.scale = MAX_SCALE;
        } else {
            l.loupe = None;
        }
        // L'abonnement se recentre (sur l'humain en direct, ou sur la vue).
        l.subscribed = None;
        l.terrain_valid = false;
    });
}

/// LOUPE : la vitesse du différé, rang dans `loupe::RATES` (< 0 : le direct).
#[wasm_bindgen]
pub fn loupe_vitesse(rank: i32) {
    with_live(|l| {
        if let Some(lp) = l.loupe.as_mut() {
            lp.rate = usize::try_from(rank).ok().and_then(|r| crate::loupe::RATES.get(r)).map(|r| r.0);
        }
    });
}

/// AFF : compteurs de l'affichage, en JSON, pour le banc navigateur.
#[wasm_bindgen]
pub fn affichage_etat() -> String {
    let mut out = "null".to_string();
    with_live(|l| {
        let st = l.iso.as_ref().map(|v| v.stats).unwrap_or_default();
        out = format!(
            "{{\"occupe_ms\":{:.1},\"dessins\":{},\"sautees\":{},\"visibles\":{},\"manquants\":{},\"cuisson_ms\":{:.2},\"attente\":{},\"cache_mo\":{:.0},\"tuile\":{},\"sol_ms\":{:.0},\"cuisson_tot_ms\":{:.0},\"figures_ms\":{:.0},\"mini_ms\":{:.0},\"decor_retenu\":{},\"iso\":{}}}",
            l.busy_ms,
            st.drawn,
            st.skipped,
            st.visible,
            st.missing,
            l.iso.as_ref().map_or(0.0, |v| v.bake_median()),
            l.iso.as_ref().map_or(0, |v| v.queue_len()),
            l.iso.as_ref().map_or(0.0, |v| v.cache_mb()),
            crate::iso_view::tile_px(l.scale),
            st.ground_ms,
            st.bake_ms,
            st.items_ms,
            st.mini_ms,
            st.decor_held,
            l.iso_active()
        );
    });
    out
}

/// AFF, banc : la caméra glisse de (`x`, `y`) tuiles à (`vx`, `vy`) tuiles
/// par seconde, cache isométrique vidé ; `vx` et `vy` nuls l'arrêtent sur place.
#[wasm_bindgen]
pub fn affichage_trajet(x: f64, y: f64, vx: f64, vy: f64) {
    with_live(|l| {
        l.pan = (vx != 0.0 || vy != 0.0).then(|| ((x, y), (vx, vy), now_ms()));
        l.loupe = None;
        l.follow = false;
        l.scale = MAX_SCALE;
        // Un départ vide le cache ; un arrêt laisse la caméra et le cache.
        if l.pan.is_some()
            && let Some(v) = l.iso.as_mut()
        {
            v.clear_cache();
        }
    });
}

/// AFF : la position de la caméra, pour le banc.
#[wasm_bindgen]
pub fn affichage_camera() -> Vec<f64> {
    let mut out = Vec::new();
    with_live(|l| out = vec![l.cx, l.cy]);
    out
}

/// AFF-5 : garder l'assemblage du sol d'une image à l'autre (vrai, par
/// défaut) ou le refaire à chaque image ; pour le banc.
#[wasm_bindgen]
pub fn affichage_sol_garde(on: bool) {
    with_live(|l| {
        if let Some(v) = l.iso.as_mut() {
            v.incremental = on;
        }
    });
}

/// AFF-5, banc : plafond du cache de blocs, en Mo.
#[wasm_bindgen]
pub fn affichage_cache_max(mb: f64) {
    with_live(|l| {
        if let Some(v) = l.iso.as_mut() {
            v.cache_max_mb = mb;
        }
    });
}

/// AFF-5, banc : pixels de l'assemblage gardé qui diffèrent d'un assemblage
/// refait de zéro (-1 : pas d'assemblage).
#[wasm_bindgen]
pub fn affichage_sol_ecart() -> f64 {
    let mut out = -1.0;
    with_live(|l| {
        if let Some(n) = l.iso.as_ref().and_then(|v| v.ground_check()) {
            out = f64::from(n);
        }
    });
    out
}

/// AFF : ne dessiner que ce qui change (vrai, par défaut) ou chaque image
/// (faux) ; pour le banc, qui compare les deux dans le même régime.
#[wasm_bindgen]
pub fn affichage_economie(on: bool) {
    with_live(|l| {
        if let Some(v) = l.iso.as_mut() {
            v.economy = on;
        }
    });
}

/// LOUPE : l'état pour le bandeau de la page, en JSON (`null` sans loupe).
#[wasm_bindgen]
pub fn loupe_etat() -> String {
    let mut out = "null".to_string();
    with_live(|l| {
        let Some(lp) = &l.loupe else { return };
        let (rep, drawn, differ) = lp.counts();
        let rank = lp.rate.and_then(|r| crate::loupe::RATES.iter().position(|x| x.0 == r)).map_or(-1, |i| i as i64);
        let hour = match lp.current_hour() {
            Some(crate::loupe::Hour::Replayed) => "\"rejouee\"",
            Some(_) => "\"dessin\"",
            None => "null",
        };
        out = format!(
            "{{\"id\":{},\"tick\":{},\"retard_h\":{:.2},\"vitesse\":{rank},\"rejouees\":{rep},\"dessinees\":{drawn},\"ecarts\":{differ},\"heure\":{hour},\"pret\":{},\"sauts\":{},\"dernier_saut_h\":{}}}",
            lp.id,
            lp.play.floor() as u64,
            lp.delay(),
            lp.position().is_some(),
            lp.jumps,
            lp.last_jump
        );
    });
    out
}

/// Ce qu'un humain suivi peut parcourir en un tick, au-delà de l'écran : deux
/// heures de marche, la course comprise.
const FOLLOW_REACH_TILES: f64 = 2.0 * cairn_sim::agent::WALK_TILES_PER_TICK;

/// Rattraper l'humain suivi quand il est hors de la fenêtre reçue : le serveur
/// n'envoie que ce que la caméra regarde, donc un humain loin de l'écran n'est
/// pas dans l'instantané ; la page passe sa position, lue par `/api/humain`.
#[wasm_bindgen]
pub fn rattraper(x: f64, y: f64) {
    with_live(|l| {
        let visible = l.selected.is_some_and(|sel| l.snapshot.as_ref().is_some_and(|s| s.agents.iter().any(|a| a.id == sel)));
        if l.follow && !visible {
            l.cx = x;
            l.cy = y;
            l.framed = true;
            l.terrain_valid = false;
        }
    });
}

/// Centrer la carte sur un point du monde, en tuiles (la page le fait pour
/// suivre l'humain choisi).
#[wasm_bindgen]
pub fn centrer(x: f64, y: f64) {
    with_live(|l| {
        l.cx = x;
        l.cy = y;
        l.framed = true;
        l.terrain_valid = false;
    });
}

fn schedule_frame() {
    let cb = Closure::once_into_js(move |_ts: f64| {
        with_live(|l| l.frame());
        schedule_frame();
    });
    let _ = window().request_animation_frame(cb.unchecked_ref());
}

fn install_handlers() -> Result<(), JsValue> {
    let canvas = document().get_element_by_id("view").ok_or("canvas #view introuvable")?;
    let win = window();
    // Pointeurs : souris, doigts et stylet par le même chemin. Le canvas
    // capture le pointeur posé pour en recevoir la suite même hors de lui.
    let target = canvas.clone();
    let down = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
        let _ = target.set_pointer_capture(e.pointer_id());
        with_live(|l| l.pointer_down(e.pointer_id(), e.client_x() as f64, e.client_y() as f64));
    });
    canvas.add_event_listener_with_callback("pointerdown", down.as_ref().unchecked_ref())?;
    down.forget();
    let mv = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(|e: web_sys::PointerEvent| {
        with_live(|l| l.pointer_move(e.pointer_id(), e.client_x() as f64, e.client_y() as f64));
    });
    canvas.add_event_listener_with_callback("pointermove", mv.as_ref().unchecked_ref())?;
    mv.forget();
    let up = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(|e: web_sys::PointerEvent| {
        let finger = e.pointer_type() != "mouse";
        with_live(|l| l.pointer_up(e.pointer_id(), e.client_x() as f64, e.client_y() as f64, finger));
    });
    canvas.add_event_listener_with_callback("pointerup", up.as_ref().unchecked_ref())?;
    up.forget();
    let cancel = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(|e: web_sys::PointerEvent| {
        with_live(|l| {
            l.pointers.remove(&e.pointer_id());
            l.press = None;
            l.drag = None;
        });
    });
    canvas.add_event_listener_with_callback("pointercancel", cancel.as_ref().unchecked_ref())?;
    cancel.forget();
    let wheel = Closure::<dyn FnMut(web_sys::WheelEvent)>::new(|e: web_sys::WheelEvent| {
        e.prevent_default();
        with_live(|l| l.on_wheel(e.delta_y(), e.client_x() as f64, e.client_y() as f64));
    });
    canvas.add_event_listener_with_callback("wheel", wheel.as_ref().unchecked_ref())?;
    wheel.forget();
    let resize = Closure::<dyn FnMut(web_sys::Event)>::new(|_e: web_sys::Event| {
        with_live(|l| l.resize());
    });
    win.add_event_listener_with_callback("resize", resize.as_ref().unchecked_ref())?;
    resize.forget();
    // Mini-carte : saisir le cadre, ou sauter ailleurs, puis glisser.
    if let Some(mini) = document().get_element_by_id("mini") {
        let local = |el: &web_sys::Element, e: &web_sys::PointerEvent| {
            let r = el.get_bounding_client_rect();
            let k = crate::mini::SIDE as f64 / r.width().max(1.0);
            ((e.client_x() as f64 - r.left()) * k, (e.client_y() as f64 - r.top()) * k)
        };
        let el = mini.clone();
        let press = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
            e.prevent_default();
            e.stop_propagation();
            let (x, y) = local(&el, &e);
            with_live(|l| {
                let cam = l.cam();
                if let Some(c) = l.iso.as_mut().and_then(|v| v.mini_press(cam, x, y)) {
                    (l.cx, l.cy) = c;
                    l.follow = false;
                    l.framed = true;
                    l.terrain_valid = false;
                }
            });
        });
        mini.add_event_listener_with_callback("pointerdown", press.as_ref().unchecked_ref())?;
        press.forget();
        let el = mini.clone();
        let drag = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
            let (x, y) = local(&el, &e);
            with_live(|l| {
                if let Some(c) = l.iso.as_ref().and_then(|v| v.mini_drag(x, y)) {
                    (l.cx, l.cy) = c;
                    l.terrain_valid = false;
                }
            });
        });
        win.add_event_listener_with_callback("pointermove", drag.as_ref().unchecked_ref())?;
        drag.forget();
        let release = Closure::<dyn FnMut(web_sys::PointerEvent)>::new(|_e: web_sys::PointerEvent| {
            with_live(|l| {
                if let Some(v) = l.iso.as_mut() {
                    v.mini_release();
                }
            });
        });
        win.add_event_listener_with_callback("pointerup", release.as_ref().unchecked_ref())?;
        release.forget();
        let wheel = Closure::<dyn FnMut(web_sys::WheelEvent)>::new(|e: web_sys::WheelEvent| {
            e.prevent_default();
            with_live(|l| {
                let (w, h) = (l.width as f64, l.height as f64);
                l.on_wheel(e.delta_y(), w / 2.0, h / 2.0);
            });
        });
        mini.add_event_listener_with_callback("wheel", wheel.as_ref().unchecked_ref())?;
        wheel.forget();
    }
    // Isométrique : R bascule le relief vrai / exagéré ×4.
    let key = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(|e: web_sys::KeyboardEvent| {
        if e.key() == "r" || e.key() == "R" {
            with_live(|l| {
                if let Some(v) = l.iso.as_mut() {
                    v.toggle_exag();
                }
            });
        }
    });
    win.add_event_listener_with_callback("keydown", key.as_ref().unchecked_ref())?;
    key.forget();
    Ok(())
}

/// La scène isométrique, tirée de l'instantané. Comme en local : un
/// nourrisson (moins d'un an) dont la mère est dans l'instantané n'est pas
/// dessiné, elle le porte ; un troupeau qui fuit galope (P8).
fn scene_of(snap: &WorldSnapshot, prev_agents: &BTreeMap<u64, (f64, f64)>, prev_fauna: &BTreeMap<u64, (f64, f64)>) -> crate::iso_view::Scene {
    use crate::buildings::Building;
    use crate::iso_view::{Built, Figure, HERD_BIT, Scene, Who};
    let mut sc = Scene { alpha: 1.0, ..Scene::default() };
    for f in &snap.fauna {
        let from = prev_fauna.get(&f.id).copied().unwrap_or((f.x, f.y));
        sc.figures.push(Figure { id: f.id | HERD_BIT, from, to: (f.x, f.y), at: None, who: Who::Herd { species: f.species, population: f.population, fleeing: f.fleeing } });
    }
    let present: std::collections::BTreeSet<u64> = snap.agents.iter().map(|g| g.id).collect();
    let mothers: std::collections::BTreeSet<u64> = snap.agents.iter().filter_map(|g| g.mother).filter(|m| present.contains(m)).collect();
    for g in &snap.agents {
        if g.mother.is_some_and(|m| present.contains(&m)) {
            continue;
        }
        let from = prev_agents.get(&g.id).copied().unwrap_or((g.x, g.y));
        sc.figures.push(Figure {
            id: g.id,
            from,
            to: (g.x, g.y),
            at: None,
            who: Who::Human { female: g.sex == cairn_sim::Sex::Female, age: f64::from(g.age_years), clan: g.clan, activity: g.activity, carrying: mothers.contains(&g.id) },
        });
    }
    for st in &snap.structures {
        sc.buildings.push(Built { kind: Building::Structure(st.kind), clan: Some(st.clan), abandoned: st.abandoned, x: st.x, y: st.y });
    }
    for c in &snap.weather {
        sc.cells.push(crate::iso_view::Cell { x: c.x, y: c.y, radius: c.radius, kind: c.kind });
    }
    for &(x, y) in &snap.shrines {
        sc.buildings.push(Built { kind: Building::Shrine, clan: None, abandoned: false, x, y });
    }
    sc
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P8 : un nourrisson dont la mère est là n'est pas dessiné, elle le
    /// porte ; un troupeau qui fuit galope. (Avant P8, le fil ne le disait
    /// pas : le nourrisson était caché sans que personne le porte.)
    #[test]
    fn la_mere_porte_son_nourrisson_et_le_troupeau_fuit() {
        use cairn_protocol::{AgentDot, FaunaDot};
        use crate::iso_view::Who;
        let mut snap = WorldSnapshot::from_sim(&cairn_sim::Sim::new(WorldSeed(42), 64), Region::everything());
        let dot = |id, age: f32, mother| AgentDot { id, x: 0.0, y: 0.0, sex: cairn_sim::Sex::Female, age_years: age, activity: cairn_sim::Activity::Idle, clan: None, mother, target: None, chasing: false };
        snap.agents = vec![dot(1, 25.0, None), dot(2, 0.5, Some(1)), dot(3, 0.4, Some(99))];
        snap.fauna = vec![FaunaDot { id: 7, x: 0.0, y: 0.0, role: FaunaRole::Herd, species: cairn_sim::fauna::Species::Deer, population: 12.0, fleeing: true }];
        let sc = scene_of(&snap, &BTreeMap::new(), &BTreeMap::new());
        let human = |id: u64| sc.figures.iter().find(|f| f.id == id).map(|f| f.who);
        assert!(matches!(human(1), Some(Who::Human { carrying: true, .. })), "la mère porte");
        assert!(human(2).is_none(), "le nourrisson porté n'est pas dessiné à part");
        assert!(human(3).is_some(), "mère absente de l'instantané : le nourrisson est dessiné");
        assert!(sc.figures.iter().any(|f| matches!(f.who, Who::Herd { fleeing: true, .. })), "le troupeau fuit");
    }

    /// À 1 tick/s, le serveur envoie cinq instantanés par tick : le trajet
    /// doit durer la seconde, pas les 200 ms d'un instantané (avant ISO-S,
    /// l'humain glissait 200 ms puis restait figé 800 ms).
    #[test]
    fn le_trajet_dure_l_intervalle_entre_deux_ticks() {
        let mut c = TickClock::new();
        let mut t = 0.0;
        // Quelques secondes de régime : 5 instantanés par tick.
        for tick in 0..6u64 {
            for _ in 0..5 {
                c.on_snapshot(tick, t);
                t += 200.0;
            }
        }
        // Le tick 6 arrive à t ; 600 ms plus tard, on est aux ~3/5 du trajet.
        assert!(c.on_snapshot(6, t));
        assert!(!c.on_snapshot(6, t + 200.0));
        let a = c.alpha(t + 600.0);
        assert!((0.5..0.7).contains(&a), "alpha à 600 ms : {a}");
        assert!(c.alpha(t + 1_100.0) >= 0.99);
    }

    /// À 20 ticks/s, chaque instantané porte de nouveaux ticks : le trajet
    /// dure l'intervalle des instantanés.
    #[test]
    fn a_cadence_rapide_le_trajet_dure_un_instantane() {
        let mut c = TickClock::new();
        let mut t = 0.0;
        for i in 0..20u64 {
            assert!(c.on_snapshot(i * 4, t));
            t += 200.0;
        }
        let a = c.alpha(t - 200.0 + 100.0);
        assert!((0.4..0.6).contains(&a), "alpha à mi-chemin : {a}");
    }
}
