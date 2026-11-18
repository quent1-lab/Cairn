# Demande groupée de protocole — session web → session sim

Version 1, 2026-11-18. Validée sur le principe par l'utilisateur (IHM-0) ; **l'ordre dans
la file sim reste à l'utilisateur**. Règle de cohabitation 1 : `crates/protocol` et les
types de `sim` lus par le client sont partagés, le changement se fait côté sim. Aucune
demande ne change un comportement simulé : on **expose** ce qui est déjà calculé.

Principe (décision de l'utilisateur) : le client calcule tout ce qui n'est pas la
simulation. Il lui faut donc les entrées exactes de ce qu'il recalcule.

## P1 — rejouer la marche (voie D, IHM.md §9.1)
- Besoin : pour chaque `AgentDot`, la **cible** (`Task::target`) et les **étapes A*
  restantes** (`Route::waypoints[cursor..]`, `Route` est `pub(crate)` dans `sim.rs:241`),
  ou un drapeau « marche en ligne droite » (`walk_line`).
- Usage : le client rejoue `follow_route` / `walk_budgeted` (`sim.rs:2350-2411`) depuis la
  position du début d'heure ; il lui faut donc une **fonction pure de marche** exportée
  (aujourd'hui elle prend `&mut World` mais ne lit que `worldgen().elevation`).
- Contrôle de concordance (règle 5) : position rejouée en fin d'heure = position de
  l'instantané suivant, au bit près sur la même machine.
- Coût du fil : une cible (16 o) + quelques étapes par humain visible.

## P2 — l'état muté du sol, grossier (IHM.md §9.3)
- Besoin : par maille (taille à discuter : chunk 64×64 ou 16×16), la **biomasse moyenne**
  relative au `baseline_biomass`, la part **brûlée**, plus tard la **neige** (NEI).
- Usage : le décor procédural (ISO-1) module la végétation du worldgen ; sans cela une
  forêt brûlée ou broutée reste verte.
- Envoi : à l'abonnement, puis en delta quand une maille change (rare).

## P3 — l'inspection et la Chronique (SRV-1b, déjà au registre serveur)
- `inspect(id)` (BRIEF §7.2) et `ChronicleSince` servis par le serveur ; les variantes
  existent dans `ClientMsg` / `ServerMsg`, le serveur les ignore (`web.rs`).

## P4 — avancement des bancs longs (accueil, faisabilité)
- Souhait de l'utilisateur : voir les runs longues de la Pi dans l'accueil.
- Besoin minimal : que chaque banc long écrive une ligne d'état lisible (banc, commit,
  seed, scène, jour de jeu atteint, horizon, début, dernière écriture), par exemple un
  petit fichier `~/cairn/out/etat/<run>.json` sur la Pi. La session web le lirait par
  `ssh pi` en lecture seule, sans toucher aux bancs.

## Ce que la session web ne demande pas
- Un pas de temps sous l'heure (voie C) : hors de propos pour l'affichage.
- La faune bête par bête : le troupeau reste l'entité ; le client dessine N bêtes par
  hachage de position, marquées comme dessin.

## Réponse de la session sim (2026-11-18, `~/Cairn/docs/domaines/interface/REPONSE-SIM.md`)
- P1 faisable : fonction pure `walk_hour(&WorldGen, …)` et cible + étapes dans `AgentDot`.
  Le contrôle de concordance se fait **à une tolérance** (un pas de 8 tuiles) : WASM et natif
  peuvent diverger près des côtes si la libm entre dans `elevation`. Envoyer seulement les
  étapes de l'heure à venir.
- P2 faisable : agrégat par chunk résident (biomasse / baseline, part brûlée), deltas au
  seuil ; ailleurs l'état est le baseline que le client calcule déjà.
- P3 : **côté web** (`Sim::inspect_agent`, `Sim::chronicle_tail` existent) ; manque une
  variante `ClientMsg` d'inspection, que la sim peut ajouter avec P1.
- P4 accepté : `~/cairn/out/etat/<run>.json` écrit par les scripts de file ; le jour atteint,
  banc par banc. Lecture `ssh pi` seule.
- Ordre proposé par la sim : P4 tout de suite, P1 + variante d'inspection au prochain jalon
  de FRD, P2 ensuite. **Validé par l'utilisateur le 2026-11-18.**
