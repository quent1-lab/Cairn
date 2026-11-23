# Inventaire du client et du serveur (remise en ordre du cadrage, 2026-11-23)

C'est la partie du client et du serveur dans l'inventaire de l'existant. `docs/INVENTAIRE.md` §2.12
(session sim) l'a laissée à la session web. Ce fichier sert à deux choses : le **graphe des modèles** de
P12 (point G, qui demande les types de `sim` lus par le client) et le **plan de phases**, qui doit savoir ce
que J0 et J2 cassent côté affichage. L'état est celui de `web` à `9daba9f`. Rien n'a été construit ni
relancé pour cet inventaire : les chiffres viennent du code (`wc -l`, `grep`) et des fichiers de chantier
cités.

## 1. Vue d'ensemble

| Partie | Lignes | Rôle |
|---|---|---|
| `crates/client/src` | 8 478 | WASM, canvas 2D, aucune dépendance de rendu (`web-sys`, `wasm-bindgen`, `js-sys`) |
| `crates/client/examples`, `tests` | 1 850 | rendus PNG natifs (`preview`, `client_render`, planches), bancs de cuisson, export E3D, test de la doc |
| `crates/client/site` | ≈ 1 400, plus `modeles.json` (2 467) | accueil, observateur, documentation (graphe des modèles, arbre des techniques) |
| `crates/server/src` | 1 531 | fil de simulation, diffusion par WebSocket, API (`status`, `bancs`, `humain`, `techniques`) |
| `crates/protocol` | 814 | messages et instantanés, version 5 |
| maquettes E3D | 1 708 | `docs/domaines/interface/maquettes/e3d*.html`, hors du client (essai clos) |

**Deux modes** coexistent dans le même binaire WASM :
- **local** (`lib.rs`, `iso_view.rs`) : le `Sim` entier tourne dans l'onglet, dans le fil de l'affichage. Un
  tick y coûte 80 à 230 ms (mesuré, `chantiers/ISO.md`), d'où les à-coups. Ce mode lit directement les
  composants de l'ECS ;
- **observateur** (`live.rs`, `loupe.rs`, `?live=1`) : le monde tourne sur le serveur, le client ne reçoit
  que des instantanés (`WorldSnapshot`) à 5 Hz et des marches à rejouer (`TrailTick`, P10).

Dans les deux modes, **le terrain n'est pas transmis** : le client le régénère avec `cairn_worldgen` à
partir de la seed (§3).

## 2. Ce que le client et le serveur lisent de `sim` (pour le graphe G)

### 2.1 Par le protocole (mode observateur)
`cairn_protocol` réutilise des types de `sim` sans les recopier. Un changement de ces types change le format
du fil :
- **énumérations** : `Activity`, `Age`, `Creed`, `DeathCause`, `Sex`, `Species`, `StructureKind`, `TechId`,
  `TaskKind`, `WeatherKind`, `Intervention`, `Outcome`, `DivineError`, `Event` (la Chronique) ;
- **fonctions pures rejouées des deux côtés** : `walk_hour` et `agent::WALK_TILES_PER_TICK`. La loupe
  rejoue une marche au bit près (P10), donc ces deux-là doivent rester identiques entre le serveur et le
  client ;
- **ce que le serveur remplit**, lu dans le `Sim` à chaque instantané : les composants `AgentId`,
  `Position`, `Demographics`, `Behavior`, `Skills`, `ClanMembership`, `Kinship`, `FaunaId`, `Herd`
  (`state`, `population`), `Pack` ; et les champs `sim.time`, `clans`, `clan_name`, `clan_theology`,
  `weather`, `fires`, `deaths`, `known_techs`, `tech_tree`, `faith`, `chronicle_tail`, `last_walks`,
  `route_steps`, `fauna_census`, `population`, `inspect_agent` (fiche d'un humain) ;
- **les réglages de la scène** que pose le serveur : `scenario::reference`, `allow_weather`,
  `allow_wildfires`, `allow_fauna_immigration`.

### 2.2 En direct (mode local)
`lib.rs` et `iso_view.rs` interrogent l'ECS : `AgentId`, `Position`, `Demographics`, `Behavior`,
`ClanMembership`, `Kinship`, `Memory`, `Skills`, `Knowledge`, `Traits`, `Physiology`, `Exposures`,
`FaunaId`, `Herd`, `HerdState`, `Pack`. Ils appellent aussi `Sim::new`, `step`, `invoke` (gestes divins),
`scenario::{find_home, populate, drop_band, reference_seed_point}`.

### 2.3 Fonctions et constantes de `sim` reprises pour le dessin
- `climate::sun_elevation_deg` et `Climate` : la lumière jour et nuit (ISO-4) ;
- `names::agent_name`, `chronicle::tell_parts` : noms et récit ;
- `world::World` : seulement dans le test de `humid.rs`. La grille d'humidité commune (FON) passe par
  `WorldGen` ;
- `tile::baseline_biomass` : la densité du décor ;
- constantes : `social::RESIDENCE_RADIUS_TILES`, `memory::MEMORY_CELL_TILES`, `cult::SHRINE_PULL_TILES`,
  `sim::STOCK_SCALE_PER_MEMBER`, `TICKS_PER_DAY`, `DAYS_PER_YEAR` (protocole et `techs.rs` ; aucun `360`
  écrit en dur côté client ni serveur).

### 2.4 Le graphe des modèles déjà tenu côté web
`crates/client/site/doc/modeles.json` (DOC-1 et DOC-2) décrit **13 modèles, 78 sous-modèles et 36 liens**
« de → vers : quoi ». Pour chaque modèle, il donne sa cadence, ses fichiers, ses fonctions et ses
constantes. Le test `crates/client/tests/doc_modeles.rs` vérifie que chaque fichier et chaque fonction
cités existent, que chaque lien relie deux modèles déclarés et que chaque module de `sim` est rattaché à un
modèle. Ce graphe a été lu dans `docs/CODE.md` et dans le code le 2026-11-18. Il ne dit pas le maillon de la
boucle technique ni le nombre de constantes par fichier, et il ne distingue pas ce qu'un modèle lit d'un
autre modèle de ce qu'il lit du monde en direct. C'est un point de départ pour le G de la session sim, pas
le G.

## 3. Ce que les jalons cassent côté affichage

| Jalon | Ce qui change côté client et serveur |
|---|---|
| **J0** (découpe de `Sim::step`, même monde au bit près) | Rien de visible si les types de §2.1 et §2.2 gardent leur nom et leur chemin. Un composant déplacé ou renommé casse la compilation du mode local et du serveur, sans changer le fil. `last_walks` et `walk_hour` doivent rester au bit près (P10). Le mode local, qui fait tourner le `Sim` dans l'onglet, profite de la découpe sans rien demander. |
| **J1** (bac à sable de la technique, hors du monde) | Aucun lien avec le client actuel. La plateforme montrera J1 par ses propres pages. `TechId` et l'arbre de 8 techniques (`techs.rs`, TEC, DOC-4) seront remplacés plus tard, à J3. |
| **J2** (le globe, 365 jours) | **Tout ce qui régénère le terrain** dépend des coordonnées planes de `WorldGen` : `iso.rs`, `iso_view.rs`, `render.rs`, `mini.rs`, `humid.rs`, `decor.rs`, `lumiere.rs`. Il faudra des vues du globe (cadrage F.1), la 3D retenue (I.1) et une autre lumière (latitude vraie). L'année suit `DAYS_PER_YEAR`. Le monde changeant, les sauvegardes et le rejeu de la loupe ne traversent pas le passage (§23.2). |
| **J3** (bandes avec bagage) | Les nouveaux états (croyances, savoirs-faire, bagage) entrent dans `AgentDot` ou dans la fiche (`inspect_agent`). Le protocole change de version. |

## 4. Verdict, au regard du cadrage

- **Garder** : le serveur (fil de simulation, diffusion, API ; le site devient la plateforme, §6.6), le
  protocole par instantanés et le terrain régénéré côté client, la loupe et son rejeu au bit près, le style
  (`docs/domaines/STYLE.md`), les sprites et leurs planches (ils servent tels quels en 3D, E3D) et la
  documentation avec son test.
- **Remplacer** : la vue isométrique en canvas 2D par la 3D pixel-art (E3D clos, à décider au plan de
  phases, I.1) ; l'isométrique deviendra un angle de la caméra 3D. Les vues du plan infini seront remplacées
  par les vues du globe (J2).
- **Mettre de côté** : le mode local, où la simulation tourne dans l'onglet. Il a servi tant que le serveur
  n'existait pas. Il coûte des à-coups et lit l'ECS en direct, ce qui lie le client à l'intérieur de `sim`.
  Il pourrait servir les bacs à sable plus tard. **Question pour le plan de phases** : le garder (et ce qu'il
  lit à J0) ou le retirer. Réponse de l'utilisateur (2026-11-23) : cela dépend de ce qui est prévu et de son
  utilité ; garder ce mode oblige à porter la simulation deux fois. **R** : le retirer au plan de phases.
  Le serveur porte le monde ; les bacs à sable (J1) tournent en natif ou sur le serveur et se montrent par
  la plateforme ; les rendus PNG natifs (`preview`, `client_render`) restent pour vérifier le dessin sans
  navigateur. Le client ne dépend plus alors que du protocole, des fonctions pures et de `worldgen`.
  **Fait** (2026-11-23, `chantiers/LOC.md`).

## 5. Ce que cet inventaire a pu manquer

- Les rouges et les ignorés du client n'ont pas été relancés (`cargo test -p cairn-client`).
- Ce que lit le JavaScript du site (`observateur.js`, `doc.js`, `accueil.js`) passe par les API JSON du
  serveur. Ces API ne sont pas typées par `protocol` : un champ renommé côté serveur ne casse aucune
  compilation.
- Le coût du serveur par observateur est mesuré (P9 : environ 1 % du pas), mais pas avec plusieurs
  observateurs sur le globe.
