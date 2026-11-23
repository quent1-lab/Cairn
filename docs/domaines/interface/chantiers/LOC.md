# LOC — retrait du mode local du client (2026-11-23)

Décision de l'utilisateur (cadrage §24.3, plan de phases) : le serveur porte le monde, le client
ne fait plus tourner de simulation dans l'onglet. Ordre de la session web validé par l'utilisateur :
LOC d'abord, avant que J0 ne déplace des composants de `sim`. Plan et estimation :
`PLAN-WEB.md` §3.

- **Mode** : léger (local, réversible), avec une prédiction chiffrée sur la taille du WASM.
- **Fin** : le client n'a qu'un mode, l'observateur ; vérifié dans Chromium sur le port 8090.

## Prédiction (écrite avant, PLAN-WEB §3.4)
Le WASM passe de 2,44 Mo à 1,2-1,8 Mo, la simulation n'étant plus liée. Au-dessus de 2,2 Mo, la
simulation serait encore liée par un autre chemin.

## Fait
- `src/lib.rs` : 2 206 → 135 lignes. Partent `App` et ses méthodes (simulation dans l'onglet,
  gestes divins, placement d'une bande, panneaux de l'agent, des clans, pyramide, graphique de
  population, Chronique locale), `build_sim`, `ArmedMiracle`, les accroches `?ticks`, `?select`,
  `?static`, `?tuile`. Restent `start` (qui ouvre l'observateur), les couleurs et l'accès au DOM.
- `src/iso_view.rs` : 1 693 → 1 366 lignes. Partent le bloc `impl App` (scène lue dans l'ECS), le
  banc `?banc=1` du mode local (paliers ISO-0/ISO-3) et le tableau des à-coups ; le banc AFF de
  l'observateur reste.
- `index.html` : panneaux de l'agent et des paramètres, couches, gestes divins, pyramide, clans,
  Chronique locale, boutons de vitesse et leurs styles. Le panneau des outils (touche D) garde la
  légende et les effectifs.
- `examples/cout_local.rs` retiré. Le lien « Regarder » de l'accueil mène à `/monde/` ; `?live=1`
  reste accepté et sans effet.
- Client : 8 478 → 6 076 lignes de Rust.

## Mesures
Construction `--release`, cible `wasm32-unknown-unknown`, VM, commit de départ `70141f3` ; taille
du `.wasm` après `wasm-bindgen` (celui que sert le site).

| | brut | après wasm-bindgen |
|---|---|---|
| avant | 3 235 153 o | 2 474 880 o |
| après | 1 509 203 o | **679 003 o (−73 %)** |

**Prédiction réfutée, dans le sens favorable** : 0,68 Mo, sous la fourchette de 1,2-1,8 Mo. La
simulation pesait plus que je ne l'estimais dans le WASM. Le reste de `cairn-sim` encore lu
(énumérations, `walk_hour`, `sun_elevation_deg`, `baseline_biomass`, constantes) pèse peu.

Tests du client (`cargo test -p cairn-client`) : 42 + 5 verts, dont le test de la documentation
(`doc_modeles`).

Vérification dans Chromium sans fenêtre (VM, `cairn-server 42 tempere 8090`, serveur reconstruit) :
`/monde/` et `/monde/?live=1` ouvrent l'observateur en isométrique, la date avance (8 heures de jeu
en 8 s), les effectifs s'affichent, aucun élément du mode local dans la page, **aucune erreur de
console** ; la touche D ouvre le panneau des outils (légende, effectifs) ; le lien de l'accueil
mène à `/monde/`.

## Ce qui est perdu
- **Les gestes divins n'ont plus d'interface** : le serveur n'a pas d'API d'intervention (JEU,
  après le reste, H.8).
- **Plus de monde sans serveur.**
- **L'essai météo `?essai_meteo=1|2`** (ISO-S) n'existait que dans le mode local. Les planches
  natives (`feu_planche`) restent ; l'essai se porte dans l'observateur si on en a besoin.
- **Le banc `?banc=1`** (paliers ISO-3) : remplacé par le banc AFF de l'observateur.

## Ce que ça libère pour J0
Le client ne lit plus de `sim` que des énumérations, des fonctions pures et des constantes. Les
composants de l'ECS (`AgentId`, `Position`, `Demographics`, `Behavior`, `ClanMembership`,
`Kinship`, `Memory`, `Skills`, `Knowledge`, `Traits`, `Physiology`, `Exposures`, `FaunaId`,
`Herd`, `HerdState`, `Pack`), `Sim::new`, `step`, `invoke` et `scenario::{find_home, populate,
drop_band}` ne sont plus lus que par `protocol` (`WorldSnapshot::from_sim`), le serveur et les
exemples natifs (`client_render`).
