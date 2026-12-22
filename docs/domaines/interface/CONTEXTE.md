# Interface — ce que l'observateur voit et comprend

Territoire de la session web (CLAUDE.md, « Cohabitation ») : `crates/client/`, l'affichage
et la diffusion de `crates/server/`, ce domaine, `docs/domaines/STYLE.md` (à créer).

## Modules (lus le 2026-11-18)
- `crates/client/src/lib.rs` (2 069 l.) : mode local, le `Sim` tourne dans l'onglet ;
  caméra pan/zoom (0,0004 à 32 px/tuile), terrain vu de dessus échantillonné dans le
  worldgen et mis en cache, entités en carrés canvas 2D, panneaux HTML (couches, simulation,
  population, clans, miracles, Chronique, inspection d'un humain, paramètres).
- `crates/client/src/live.rs` : mode observateur `?live=1` ; reçoit la seed puis un
  instantané de sa fenêtre à 5 Hz, interpole linéairement les positions.
- `crates/client/src/render.rs`, `palette.rs` : terrain vers tampon RGBA, sans DOM ;
  maillage ancré au monde par paliers de puissance de deux (pas de scintillement).
- `crates/client/site/` (SITE, 2026-11-18) : accueil, documentation, `style.css` (seul
  endroit des valeurs de `STYLE.md`), `icones.js` (icônes pixel 8×8), polices servies par le
  site (OFL). `build.sh` assemble `dist/` : le site à la racine, le client WASM sous `monde/`.
- `crates/server/src/status.rs` (ACC, 2026-11-18) : `/api/status` (JSON écrit à la main,
  refait toutes les 2 s par le fil de simulation : date, cadence mesurée, population, clans,
  techniques, dernier fait, courbe d'un point par jour) et `/api/bancs` (fichiers d'état de
  la Pi relus par `ssh` si `CAIRN_BANCS` est posé, relayés en chaînes). `site/accueil.js`
  les affiche.
- `crates/client/site/doc/` (DOC-1, 2026-11-18) : `modeles.json` (13 modèles : résumé,
  cadence, état branché/ombre/garé, fichiers et fonctions du code, position ; 33 liens « ce
  qui passe »), lu dans `docs/CODE.md` §1-2 et le code ; `doc.js` dessine le graphe (SVG,
  disposition fixe en grille, liens de sens contraire écartés), la fiche du modèle choisi,
  la vue liste (par défaut sous 760 px), le lien direct `/doc/#<modèle>`. Garde-fou :
  `crates/client/tests/doc_modeles.rs` casse si un fichier ou une fonction cités
  disparaissent, si un lien vise un modèle inconnu, ou si un module de `crates/sim/src`
  n'est rattaché à aucun modèle, ou si une constante citée n'a plus sa valeur (vérifié :
  il casse sur une fonction renommée et sur une constante changée).
  DOC-2 (même jour) : `interieur` d'un modèle (étapes, modèles voisins en pointillés,
  liens nommés ; double-clic ou bouton pour entrer, fil d'Ariane, `/doc/#dans-<modèle>`),
  décrit pour la décision, le corps et l'invention ; `constantes` vérifiées par le test.
- `crates/server/src/techs.rs` et `site/doc/techniques/` (DOC-4, 2026-11-18) :
  `/api/techniques` tire l'arbre du `TechTree` chargé par la simulation (préalables,
  matières vues, accès, pressions, compétence, âge : jamais recopiés) et l'histoire du monde
  en cours (découvertes et oublis lus dans la Chronique, clans qui la portent) ; libellés
  français par `match` exhaustifs (une variante ajoutée côté sim casse la compilation).
  La page dessine l'arbre de haut en bas, état coloré (portée, perdue, jamais trouvée).
- `crates/server/src/inspect.rs` (DOC-3, 2026-11-18) : `/api/humain?id=` — identité,
  besoins et pile de motivations (`Sim::inspect_agent`, sans effet de bord annoncé), par
  une file de demandes servie par le fil de simulation entre deux pas ; libellés des tâches
  par `match` exhaustif. Passe par HTTP, **sans toucher au protocole partagé**. La fiche
  de « Comment un humain choisit » affiche un humain réel, rafraîchi toutes les 5 s.
- OBS-1 (2026-11-19) : vue d'observateur (`/monde/?live=1`) : `body.observateur` cache
  les outils de développement (bouton « Outils » ou touche D) et la vitesse ; barre du
  monde, fiche de l'humain choisi (`site/observateur.js`, `/api/humain`), Chronique
  (`/api/chronique`, 30 derniers faits). `live.rs` : pointeurs (souris, doigt, stylet ;
  pincer pour zoomer), clic → humain le plus proche à 16 px, entouré ; exports
  `choisir_humain`, `suivre_humain`, `rattraper`, `centrer`. Lien direct
  `#humain-<id>`. Jetons du style dans `site/jetons.css`, lus par le site et la vue.
  Observé (une seule run, seed 42) : suivi à 1 km de large, l'humain choisi n'est dans
  aucun instantané (« 0 visible ») ; à 12 km, il reste dans la fenêtre. Déduit, non
  mesuré : à ≈ 8 ticks/s et jusqu'à 4 km de marche par tick, un humain qui marche fait
  jusqu'à ≈ 30 km par seconde réelle (le pire cas ; la distribution réelle des
  déplacements par tick reste à mesurer). Le suivi élargit donc la vue à 12 km : c'est
  renoncer à l'échelle humaine en direct, ce qui confirme IHM §4 (le 1:1 est au mode
  local ralenti ou au rejeu).
- `crates/server` : **un monde par processus** (scène de référence, seed, tempéré/froid),
  fil de simulation à 20 ticks/s visés, axum `/ws` + fichiers du site ; points d'état
  HTTP ajoutés par la session web (voir plus bas) ; aucune persistance.
- `crates/protocol` : `Hello`, `WorldSnapshot` (agents : position, sexe, âge, activité,
  clan ; faune **par groupe** ; structures ; météo ; clans ; statut global).

## Faits qui contraignent l'interface
- **1 tick = 1 heure** ; un humain marche jusqu'à 2 000 tuiles (4 km) par tick
  (`WALK_TILES_PER_TICK`), par pas échantillonnés de 8 tuiles. À 20 ticks/s, il traverse
  40 km par seconde réelle. Il n'existe **aucun état simulé sous l'heure**.
- La faune est simulée par troupeau et par meute (une entité, un effectif), pas par bête.
- Le terrain n'est pas transmis : le client le régénère depuis la seed. L'état muté
  (biomasse, feux, chunks) ne transite pas.
- L'observateur reçoit **5 instantanés/s pour 20 ticks/s** : chaque image saute 4 heures,
  et l'interpolation droite traverse l'eau et ignore les détours.
- La marche sous l'heure **est calculable** : pas de 8 tuiles (~14 s), fonction de la
  position, de la cible, des étapes A* et de `worldgen().elevation` (`sim.rs:2350-2411`).
- Machine de service : 2 vCPU, 2,9 Go, partagée ; un monde occupe un cœur.

## Référence
- BRIEF §7 (pixel art 16×16, palette 32-48 couleurs, un atlas, autotiling 47, jour/nuit,
  saisons, météo, overlays ; inspection de première classe), §8.5-8.6 (abonnement par
  région, deltas, interpolation, UI HTML par-dessus le canvas, wgpu ou canvas 2D).

## Décisions de l'utilisateur
- 2026-11-18 : session consacrée au site. D'abord l'interface et la « pré-interface »
  (accueil des simulations en cours, documentation interactive des modèles), puis la passe
  visuelle : 2D isométrique façon premiers RollerCoaster Tycoon, personnages pixel, visuel
  procédural lié au terrain, zoom jusqu'au personnage à l'échelle 1:1, simulation ralentie.
  Site « ultra épuré ». Demande : audit, plan, contradicteur, puis discussion.
- 2026-11-18 (réponse au plan IHM-0) : **le client calcule le maximum de ce qui n'est pas
  la simulation** (rendu, décor procédural, rejeu de la marche, documentation). Voie D
  (rejeu exact de la marche) retenue ; les gestes sont dessinés et marqués comme tels.
  Style défini avec une maquette avant tout visible. **Documentation publique.** Demande
  groupée de protocole à écrire pour la session sim. Voir les bancs longs dans l'accueil :
  souhaité, faisabilité à étudier. Le reste du plan révisé (IHM.md §10) validé.
- 2026-11-18 (retour sur les pistes de style) : **thème sombre**. Piste B (pixel) voulue
  pour l'esprit, mais « il manque quelque chose » ; piste A (ardoise) jugée la plus réussie
  en rendu (« moderne, passe bien »). La vignette isométrique de B (blocs empilés, basse
  résolution, relief en gradins) ne convainc pas : l'isométrique reste à prouver par ISO-0.
  Intention : que le visiteur **explore et comprenne** la simulation. Documentation : un
  graphe de tous les modèles reliés par leurs flux ; cliquer un modèle l'**ouvre** sur ses
  sous-modèles et fonctions essentielles ; entrées, sorties, pourquoi il se passe ceci ;
  **surtout comment les humains choisissent**. Un **graphe de l'arbre des techniques**
  (comment chacune a été trouvée, dans quel contexte, son usage). Simple et clair. Le jeu
  doit être **jouable** : créer une histoire en intervenant (BRIEF §6).
- 2026-11-18 : **revue d'entrée à chaque chantier** — avant de commencer un chantier, on
  repasse avec l'utilisateur sur ce qu'il contient et s'il faut l'approfondir, en tenant
  compte de ce que la simulation a changé entre-temps (`git log main`).
- 2026-11-18 (revue d'entrée de STY) : ordre du plan et ordre sim (P4, P1, P2) validés.
  Rendu isométrique de la maquette B « trop gros et pas assez détaillé ». Interface : allier
  le moderne au pixel, rester léger avec une touche rétro. Trois nuances proposées
  (`maquettes/sty-nuances.html`, D1 ardoise ponctuée, D2 coins crénelés, D3 trame).
- 2026-11-18 : **style retenu : D2 avec les barres de D1** (orange en cours, vert fini) ;
  croquis isométrique fin approuvé. La fiche de modèle de la maquette n'était pas
  compréhensible : refaite en chaîne « lit → calcule → produit » (`maquettes/sty-retenu.html`).
  Valeurs dans `docs/domaines/STYLE.md`.
- 2026-11-18 : **style validé, STY clos.** La fiche « lit → calcule → produit » n'est **pas**
  la représentation de la documentation : la documentation est un **graphe navigable** (tous
  les modèles et leurs flux ; cliquer un modèle y entre graphiquement, sur ses sous-modèles).
  La fiche convient à un **suivi de chantier**. Téléphone : la maquette n'y est pas dessinée ;
  bloquer ou n'y servir que la documentation, à trancher (revue de SITE).
- 2026-11-18 (revue de SITE) : téléphone : accueil et documentation accessibles. Monde :
  « ouvrir sur un écran plus grand » n'est pas une raison compréhensible ; ce qui bloque
  vraiment aujourd'hui : **aucun geste tactile** (le client n'écoute que la souris et la
  molette), panneaux dessinés pour le bureau, coût du rendu jamais mesuré sur téléphone ou
  tablette. → OBS-1 ajoute le tactile et une mise en page étroite ; un message n'apparaît
  que si la fluidité mesurée sur l'appareil est insuffisante, et il dit cette raison.
  **Suivi des chantiers sur le site** : retenu (chantier SUI) — le chantier en cours, celui
  d'avant, celui d'après, et les suites logiques (neige → froid → feu…), à cadrer le moment
  venu. **Mise en ligne** : en local pour l'instant ; plus tard sur un autre serveur de
  l'utilisateur, qui a un nom de domaine.
- 2026-11-18 (nuit, en autonomie) : revue d'entrée de DOC-1 tenue seule, choix à faire
  relire : disposition fixe en grille plutôt qu'un placement automatique (lisible, sans
  dépendance) ; source = un fichier de modèles **avec un test anti-dérive** plutôt qu'une
  lecture de `CODE.md` (trop libre pour en tirer un graphe) ; textes au style de rédaction.
- 2026-11-18 (nuit, en autonomie) : l'inspection passe par une route HTTP du serveur
  (territoire web) plutôt que par la variante `ClientMsg` demandée à la sim (P3) : la
  documentation n'a pas besoin du WebSocket. La variante reste utile à la vue de jeu (OBS-2).
  Observation (non jugée, à transmettre) : au début du monde, les notes des tâches sont
  petites devant τ = 0,12 (dormir 0,11, boire 0,025…), et le tirage est presque égal entre
  elles ; le choix ne devient net que quand un besoin presse.
- 2026-11-19 (contre-lecture du contradicteur, IHM.md §12) : **`Sim::inspect_agent` n'est
  pas sans effet** — il lit les tuiles par `World::tile` (LRU, génération et éviction de
  chunks, donc repousse rattrapée autrement) et `edible_kcal` (crée ou avance un stock de
  cueillette). Une inspection demandée par un visiteur peut donc changer l'histoire du monde
  servi au bit près. **Décision à l'utilisateur** : garder l'inspection en direct
  (monde servi non reproductible tant qu'on l'utilise) ou la couper, en attendant le
  chemin en lecture seule demandé à la sim (PROTOCOLE P5).
- 2026-11-19 (réponses de l'utilisateur) : inspection en direct **gardée** (« pas d'impact
  tant que la simulation reste viable ; on réglera plus tard », P5 reste demandé) ; **un
  seul dieu par monde** (JEU) ; ISO-0 ensuite. Documentation : la carte des modèles plaît ;
  l'arbre des techniques **de gauche à droite, liens droits** (lisible quand il grandira) ;
  toute la documentation en **une seule page** qui tient dans l'écran, où seuls les textes
  défilent ; le graphe doit rentrer dans la page ; **pas de texte d'explication au-dessus
  des graphes**.
- 2026-11-23 (cadrage de la plateforme, réponses transmises par la session sim) : le suivi vit en
  **`/suivi/`** dans le même site, servi par cairn-server, **privé** (l'utilisateur seul, sur la
  machine et par Tailscale ; jamais sur le serveur public ; la documentation des modèles reste
  publique). Premier écran : **la feuille de route d'abord** (J0 à J3 : état, critère, dernier chiffre
  avec son commit), puis les questions en attente (lecture seule), puis les derniers événements. Coût de
  J0 en barres empilées par commit, verdict de T0 en une ligne par graine ; pages de J1 : frise des
  chemins, courbe contre les deux nuls, tableau des critères ; journal en liste filtrable, séries sur un
  onglet à part ; lisible sur téléphone ; maquette en données fictives marquées comme telles ; trois
  pistes pour le premier écran (A cartes, B feuille de route verticale, C journal d'abord) puis fusion,
  la feuille de route restant en tête. J1 : le second classeur est l'utilisateur, κ ≥ 0,6.
- 2026-11-23 : premier écran du suivi : **piste B** (feuille de route verticale) **avec la bande de C** quand on
  descend dans le journal. Les maquettes se montrent par la VM sur Tailscale (port 8091) : la machine de
  travail de l'utilisateur n'a pas le même compte Claude que la VM, les artefacts n'y sont pas lisibles.
- 2026-11-26 : le vrai suivi (SUI). Pages J0, J1 et journal de la maquette **validées**. Le serveur lit à
  chaque requête les fichiers où chaque fait vit déjà (le plan, les `CHANTIERS.md`, les `HISTORIQUE.md`, les
  sorties brutes des bancs), dans le dépôt intégré, sans rien recopier. Une ligne illisible est montrée telle
  quelle. J1 sans chiffres : critères « pas encore mesurés » et état des préalables. `/suivi/` ne répond
  qu'à la machine et aux adresses Tailscale (404 sinon).
- 2026-12-18 (DEF) : le défilé des seeds suit la **piste A** de la maquette : une seed à la fois, biomes en
  grand, les trois autres couches en vignettes ; notes garder, bof, écarter, et un mot facultatif.
- 2026-12-18 (DEF, choix de Claude, à renverser par l'utilisateur s'il veut) : l'outil est **à part du
  serveur de Cairn** (`crates/server/defile/`, Python sans dépendance), parce que `cairn-server` démarre la
  simulation ; **lots de 40 seeds** tirées dans [1, 2³²[, préparés d'avance (20 min environ) ; les notes
  vivent **dans le lot** (`out/defile/<lot>/classements.jsonl`, avec seed, commit et dernier commit du
  générateur) ; page privée sur Tailscale, port 8091 ; projection plate au départ ; pas de geste de glissement au téléphone, les boutons suffisent. `chantiers/DEF.md`.
- 2026-12-18 (DEF, utilisateur) : **un mode globe** pour la vue principale, à basculer avec la vue à plat :
  la forme déformée de la carte à plat ne doit pas peser sur l'avis. Choix de Claude : globe par défaut
  (le choix se garde dans le navigateur), face visible et antipode côte à côte (un seul globe sur un écran
  étroit), qu'on tourne en le faisant glisser, sans rotation automatique ; une légère ombre vers le bord.
- 2026-12-21 (J2-e, utilisateur, sur maquette) : vues du globe, **piste A « Planète »** : rendu réaliste en pixel art,
  descente de l'orbite au sol sans coupure ; **sans tracés** (ni tropiques, ni limite du jour). La nuit sombre fait
  partie de la piste retenue. `chantiers/J2-e.md`.
- 2026-12-22 (ARB, utilisateur, sur maquette) : près du sol, **plantes de la piste C** (dessins sans contour, éclairés) et **rochers de
  la piste B** (volumes, qui ne tournent pas avec la vue). Choix de Claude : pixels fins sous 4 km, × 2 au-dessus ; descente jusqu'à
  40 m ; rotation à deux doigts. `chantiers/ARB.md`.
