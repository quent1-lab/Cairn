//! Le côté réseau : servir le client (fichiers statiques) et tenir une
//! connexion WebSocket par observateur.

use std::net::SocketAddr;
use std::path::{Component, Path};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use axum::Router;
use axum::extract::{ConnectInfo, State};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::http::{StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use cairn_protocol::{ClientMsg, Hello, PROTOCOL_VERSION, ServerMsg};

use crate::{Shared, hub};

pub async fn serve(shared: Arc<Shared>, port: u16) {
    let app = Router::new()
        .route("/ws", get(ws_upgrade))
        .route("/api/status", get(api_status))
        .route("/api/bancs", get(api_benches))
        .route("/api/techniques", get(api_techs))
        .route("/api/humain", get(api_human))
        .route("/api/chronique", get(api_chronicle))
        .route("/suivi", get(suivi_redirect))
        .route("/suivi/", get(suivi_page))
        .route("/api/suivi", get(api_suivi))
        .fallback(get(static_file))
        .with_state(shared);
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await.expect("port occupé");
    eprintln!("Cairn servi sur http://localhost:{port}/");
    // L'adresse du pair sert au filtre du suivi privé.
    axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await.expect("serveur");
}

/// La page du suivi est dans le binaire, pas dans le dossier du client : le
/// site public ne la porte pas.
const SUIVI_HTML: &str = include_str!("../suivi/index.html");

async fn suivi_redirect(ConnectInfo(peer): ConnectInfo<SocketAddr>) -> Response {
    if !crate::suivi::private_peer(peer.ip()) {
        return StatusCode::NOT_FOUND.into_response();
    }
    (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, "/suivi/")]).into_response()
}

/// `/suivi/` : 404 pour toute adresse hors de la machine et de Tailscale.
async fn suivi_page(ConnectInfo(peer): ConnectInfo<SocketAddr>) -> Response {
    if !crate::suivi::private_peer(peer.ip()) {
        return StatusCode::NOT_FOUND.into_response();
    }
    ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], SUIVI_HTML).into_response()
}

/// Les données du suivi, relues dans `main` et les sorties des bancs. La
/// lecture lance `git` : hors du fil des connexions.
async fn api_suivi(State(shared): State<Arc<Shared>>, ConnectInfo(peer): ConnectInfo<SocketAddr>) -> Response {
    if !crate::suivi::private_peer(peer.ip()) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match tokio::task::spawn_blocking(move || shared.suivi.json()).await {
        Ok(body) => json(body),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// L'état du monde pour l'accueil : un texte JSON déjà composé par le fil de
/// simulation, recopié tel quel.
async fn api_status(State(shared): State<Arc<Shared>>) -> Response {
    let body = shared.status.lock().expect("état").clone();
    json(body)
}

/// L'état des bancs longs, tel que relu sur la machine de bancs.
async fn api_benches(State(shared): State<Arc<Shared>>) -> Response {
    let body = shared.benches.json.lock().expect("bancs").clone();
    json(body)
}

/// L'arbre des techniques et ce que ce monde en a fait.
async fn api_techs(State(shared): State<Arc<Shared>>) -> Response {
    let body = shared.techs.lock().expect("techniques").clone();
    json(body)
}

/// Un humain inspecté : `?id=<identifiant>`, ou sans rien pour le premier
/// adulte du monde. Le fil de simulation répond entre deux pas. Avec
/// `&tick=<n>`, la fiche gardée à ce tick pour un humain suivi (LOUPE).
async fn api_human(State(shared): State<Arc<Shared>>, uri: Uri) -> Response {
    // `?id=<entier>` ; absent : le premier adulte ; illisible : erreur.
    let id = match uri.query().and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("id="))) {
        None => None,
        Some(v) => match v.parse::<u64>() {
            Ok(n) => Some(n),
            Err(_) => return StatusCode::BAD_REQUEST.into_response(),
        },
    };
    // `&tick=<entier>` (LOUPE) : la fiche à l'heure regardée.
    let tick = match uri.query().and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("tick="))) {
        None => None,
        Some(v) => match v.parse::<u64>() {
            Ok(n) => Some(n),
            Err(_) => return StatusCode::BAD_REQUEST.into_response(),
        },
    };
    let Some(answer) = shared.inspect.ask(id, tick) else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    match answer.await {
        Ok(body) => json(body),
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

/// Les derniers faits de la Chronique, rédigés, du plus récent au plus ancien.
async fn api_chronicle(State(shared): State<Arc<Shared>>) -> Response {
    let body = shared.chronicle.lock().expect("chronique").clone();
    json(body)
}

fn json(body: String) -> Response {
    ([(header::CONTENT_TYPE, "application/json"), (header::CACHE_CONTROL, "no-store")], body).into_response()
}

async fn ws_upgrade(ws: WebSocketUpgrade, State(shared): State<Arc<Shared>>) -> Response {
    ws.on_upgrade(move |socket| observe(socket, shared))
}

/// La vie d'une connexion : on dit de quel monde il s'agit, puis on relaie
/// les instantanés de la fenêtre que le client demande, jusqu'à ce qu'il parte.
async fn observe(mut socket: WebSocket, shared: Arc<Shared>) {
    // Le bord de l'île n'est connu qu'une fois la scène posée (une minute au
    // démarrage) : sans lui, le client peindrait de la terre sur la mer.
    let land = loop {
        if let Some(land) = shared.land.get() {
            break *land;
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    };
    let hello = ServerMsg::Hello(Hello {
        protocol: PROTOCOL_VERSION,
        seed: shared.seed,
        tick: shared.tick.load(Ordering::Relaxed),
        land,
    });
    let bytes = cairn_protocol::encode(&hello).expect("Hello s'encode");
    if socket.send(Message::Binary(bytes.into())).await.is_err() {
        return;
    }

    let (id, hub::Boxes { mut frames, mut trail }) = shared.hub.join();
    loop {
        tokio::select! {
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Binary(b))) => match cairn_protocol::decode::<ClientMsg>(&b) {
                    Ok(ClientMsg::Subscribe { region }) => shared.hub.subscribe(id, region),
                    Ok(ClientMsg::Follow { id: who }) => shared.hub.follow(id, Some(who)),
                    Ok(ClientMsg::Unfollow) => shared.hub.follow(id, None),
                    // Les gestes divins et la Chronique passent par le fil aux
                    // incréments suivants (SRV-1 ne fait qu'observer).
                    Ok(_) => {}
                    Err(_) => break,
                },
                Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                Some(Ok(_)) => {}
            },
            changed = trail.changed() => {
                if changed.is_err() {
                    break;
                }
                let frame = trail.borrow_and_update().clone();
                if let Some(frame) = frame {
                    if socket.send(Message::Binary(frame.to_vec().into())).await.is_err() {
                        break;
                    }
                }
            }
            changed = frames.changed() => {
                if changed.is_err() {
                    break;
                }
                let frame = frames.borrow_and_update().clone();
                if let Some(frame) = frame {
                    if socket.send(Message::Binary(frame.to_vec().into())).await.is_err() {
                        break;
                    }
                }
            }
        }
    }
    shared.hub.leave(id);
}

/// Sert le bundle du client (`build.sh`). `.wasm` doit partir en
/// `application/wasm`, sinon le navigateur refuse de l'instancier.
///
/// Le site a trois pages : l'accueil (`/`), la documentation (`/doc/`) et la
/// vue du monde (`/monde/`). Un chemin en `/` sert l'`index.html` du dossier ;
/// un dossier demandé sans `/` final est redirigé, pour que les chemins
/// relatifs de sa page (le client WASM sous `monde/`) se résolvent dans le
/// dossier et non à côté.
async fn static_file(State(shared): State<Arc<Shared>>, uri: Uri) -> Response {
    let path = uri.path();
    let rel = path.trim_start_matches('/');
    let rel_path = Path::new(rel);
    // Anti-traversée : rien que des noms, jamais `..` ni racine.
    if !rel_path.components().all(|c| matches!(c, Component::Normal(_))) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let on_disk = shared.client_dir.join(rel_path);
    if !rel.is_empty() && !path.ends_with('/') && on_disk.is_dir() {
        let query = uri.query().map(|q| format!("?{q}")).unwrap_or_default();
        return (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, format!("{path}/{query}"))]).into_response();
    }
    let file = if rel.is_empty() || path.ends_with('/') { on_disk.join("index.html") } else { on_disk };
    // Lecture bloquante : quelques fichiers de quelques centaines de Ko, lus
    // au chargement de la page — pas de quoi gêner le relais des instantanés.
    match std::fs::read(&file) {
        Ok(body) => ([(header::CONTENT_TYPE, mime(&file))], body).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

fn mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css; charset=utf-8",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        Some("json") => "application/json",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}
