# Serveur — le monde qui tourne sans l'onglet, et ce qu'on en voit

Ce que le code fait aujourd'hui dans ce domaine, la référence (BRIEF) et les décisions de
l'utilisateur. Lu dans le code, tenu à jour à chaque jalon.

## Modules
- `crates/server` (SRV-1, 2026-10-24) : `main.rs` (arguments, fil de simulation au pas
  fixe, relevé de cadence toutes les 30 s), `hub.rs` (registre des observateurs, une boîte
  `watch` par abonné, instantané encodé une fois par abonné et par publication), `scene.rs`
  (la scène du banc d'acceptation, recopiée), `web.rs` (axum : `/ws` et fichiers du client).
- `crates/protocol` : `Hello`, `ServerMsg`, `ClientMsg`, `WorldSnapshot::from_sim`.
- `crates/client/src/live.rs` : mode observateur `?live=1` (ou `?server=hôte:port`).

## Référence
- BRIEF §8 (architecture : tokio + axum, WebSocket, abonnement par région, 5-10 Hz), §10
  phase 6 (critères : une semaine sans fuite ni dérive, trois clients sur trois régions
  sans surcoût notable).

## Décisions de l'utilisateur
- 2026-10-24 : SRV-1 avant MAR-6d — « voir le monde dans le navigateur » ; sans persistance.
- 2026-11-24 (DET-2) : la condition « les distributions d'`acceptation` ne bougent pas dans le même sens sur 4 seeds »
  (`docs/CADRAGE.md` §27.1) se lit ainsi : un critère n'alerte que s'il bouge dans le même sens sur les 4 seeds
  **des deux scènes** (8 runs sur 8, une égalité rompt la série) ; une alerte se relance sur 4 autres seeds, avant et
  après, avant de conclure.
- 2026-11-24 (DET-2) : **la façade `libm` est gardée** malgré +17 à +22 % par pas sur la Pi (≈ 0 sur la VM x86) ; le
  pistage (`crossed_trail`, 0,92 M `hypot` par pas) passe aux carrés des distances dans un chantier de coût séparé
  (DET-3), puis le coût de la façade se remesure sur la Pi.
- 2026-11-24 (clôture de DET-2 et DET-3, seuil écrit avant, tenu) : la façade `libm` reste en service (code :
  `cairn_core::Portable`, `crates/core/src/math.rs`, garde clippy dans `core`, `worldgen`, `sim`) ; T0 `libm` figé sur
  la Pi (`docs/domaines/performance/chantiers/T0.md`).
