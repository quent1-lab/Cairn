//! Client web (WASM) de Cairn : une fenêtre sur le monde **vivant** du serveur.
//!
//! Le monde tourne sur le serveur ; le client reçoit des instantanés et des
//! marches à rejouer (`live`), régénère le terrain depuis la seed (`worldgen`)
//! et dessine : vue de dessus au loin, isométrique sous 8 km (`iso_view`),
//! loupe sur un humain (`loupe`). Le mode local, où la simulation tournait
//! dans l'onglet, est retiré (plan de phases, 2026-11-23).

// L'initialiseur du thread_local est déjà `const` ; ce lint le signale à tort.
#![allow(clippy::missing_const_for_thread_local)]

mod live;
pub mod globe_wasm;
pub mod buildings;
pub mod decor;
pub mod empreinte;
pub mod figures;
pub mod humid;
pub mod iso;
mod iso_view;
pub mod loupe;
pub mod lumiere;
pub mod meteo;
pub mod mini;
pub mod palette;
pub mod render;
pub mod objets;
pub mod tuiles;

use cairn_sim::{Activity, Species, StructureKind};
use wasm_bindgen::prelude::*;

/// Zoom minimal et maximal, en pixels par tuile.
const MIN_SCALE: f64 = 0.0004;
const MAX_SCALE: f64 = 32.0;

/// Le monde que décrit le `Hello` du serveur : la même génération que lui
/// (`Sim::new`, configuration par défaut), et ses terres s'il a un bord
/// (AGR-1, CADRAGE §31.6) : au-delà, la mer de la simulation, que la seed
/// seule ne donne pas. Sans elles, on peindrait de la terre sous la mer.
pub fn world_of(hello: &cairn_protocol::Hello) -> cairn_worldgen::WorldGen {
    let mut wg = cairn_worldgen::WorldGen::new(cairn_core::WorldSeed(hello.seed));
    if let Some(l) = hello.land {
        wg.set_land(cairn_worldgen::Land { x0: l.x0, y0: l.y0, x1: l.x1, y1: l.y1 });
    }
    wg
}

// Sous la feature `empreinte` (REJ, node sans fenêtre), pas de démarrage.
#[cfg_attr(not(feature = "empreinte"), wasm_bindgen(start))]
pub fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();
    // Le même module sert aux fils de fond de `/globe/` (J2-e) : pas de fenêtre, pas de vue du monde.
    if web_sys::window().is_none() {
        return Ok(());
    }
    // L'adresse du serveur : `?server=hôte:port`, sinon celui qui a servi la
    // page. `?live=1`, l'ancien sélecteur de mode, est ignoré.
    live::start()
}

/// Lit un paramètre `?clé=nombre` de l'URL, s'il est présent et numérique.
fn query_param_u64(key: &str) -> Option<u64> {
    let search = window().location().search().ok()?;
    let needle = format!("{key}=");
    search
        .trim_start_matches('?')
        .split('&')
        .find_map(|kv| kv.strip_prefix(&needle))
        .and_then(|v| v.parse::<u64>().ok())
}

/// Le paramètre `?clé=…` est-il présent, quelle que soit sa valeur ?
fn query_param_present(key: &str) -> bool {
    let search = window().location().search().unwrap_or_default();
    let needle = format!("{key}=");
    search.trim_start_matches('?').split('&').any(|kv| kv.starts_with(&needle))
}

/// Couleur d'un humain selon ce qu'il fait : le « pourquoi » en un coup d'œil.
fn activity_color(activity: Activity) -> &'static str {
    match activity {
        Activity::Idle | Activity::Walking => "#e8503a", // rouge : en chemin
        Activity::Eating | Activity::Hunting => "#ff9a3c", // orange : se nourrit
        Activity::Drinking => "#46b4ff",                 // bleu : boit
        Activity::Sleeping => "#6a6ad0",                 // indigo : dort
        Activity::Sheltering => "#b070c8",               // mauve : s'abrite
        Activity::Farming => "#7bc86c",                  // vert : cultive
        Activity::Fighting => "#d64545",                 // rouge sombre : combat
    }
}

/// Couleur déterministe du halo de foyer d'un clan, depuis son identifiant.
/// Le nombre de clans n'est pas borné : angle d'or (~137°) plutôt qu'une
/// palette figée, pour que deux clans voisins en id restent distincts.
fn clan_color_u64(id: u64) -> String {
    let hue = (id.wrapping_mul(137) % 360) as f64;
    format!("hsl({hue}, 70%, 55%)")
}

/// Couleur d'une espèce de faune sur la carte : teintes terreuses pour les
/// herbivores, froides/vives pour les prédateurs.
fn species_color(s: Species) -> &'static str {
    match s {
        Species::Deer => "#b5794a",     // cerf : brun roux
        Species::Aurochs => "#8a6a44",  // aurochs : brun sombre
        Species::Gazelle => "#d8b26a",  // gazelle : fauve clair
        Species::Reindeer => "#c3c0aa", // renne : gris-beige
        Species::Wolf => "#8b3fb0",     // loup : violet
        Species::CaveLion => "#c0562e", // lion des cavernes : rouille
    }
}

/// Couleur du marqueur d'une structure sur la carte, par type.
fn structure_color(kind: StructureKind) -> &'static str {
    match kind {
        StructureKind::Hut => "#a9733e",      // hutte : brun terre
        StructureKind::Granary => "#d8b24a",  // grenier : or/paille
        StructureKind::Palisade => "#9aa0a6", // palissade : bois grisé
        StructureKind::ChiefHut => "#c25b3a", // hutte du chef : terre cuite, le siège
    }
}

/// Petit décalage écran (px) par type, pour ne pas empiler au foyer les
/// structures d'un même clan.
fn structure_offset(kind: StructureKind) -> (f64, f64) {
    match kind {
        StructureKind::Hut => (-8.0, -6.0),
        StructureKind::Granary => (8.0, -6.0),
        StructureKind::Palisade => (0.0, 9.0),
        StructureKind::ChiefHut => (0.0, -10.0), // au sommet : le siège du clan
    }
}

/// Écrit le texte d'un élément par id, s'il existe (aucun effet sinon).
fn set_text(id: &str, text: &str) {
    if let Some(el) = document().get_element_by_id(id) {
        el.set_text_content(Some(text));
    }
}

/// Écrit l'HTML interne d'un élément par id. Les valeurs injectées sont toutes
/// contrôlées (nombres, étiquettes) : aucune saisie libre ne transite ici.
fn set_html(id: &str, html: &str) {
    if let Some(el) = document().get_element_by_id(id) {
        el.set_inner_html(html);
    }
}

fn window() -> web_sys::Window {
    web_sys::window().expect("pas de window")
}

fn document() -> web_sys::Document {
    window().document().expect("pas de document")
}
