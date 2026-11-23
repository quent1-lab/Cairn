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

## Retours de la session web (2026-11-18, nuit)
- **P4 branché** : `cairn-server` relit `~/cairn/out/etat/*.json` par `ssh pi` toutes les
  60 s si `CAIRN_BANCS=pi` ; l'accueil les affiche. **P4b, demande** : un champ
  `"avancement"` (nombre de 0 à 1) dans chaque fichier, mis à jour en cours de run ; sans
  lui, l'accueil n'affiche que la durée écoulée, et la barre seulement à la fin.
- **Signal de coût** (mesuré, `main` 3b35dd2 + SITE/ACC, seed 42 tempéré, cette machine,
  40 humains) : le serveur tient **7,7 ticks/s pour 20 visés**, pas de simulation
  **131 ms** (relevé du serveur) ; la cadence lue par `/api/status` (8,1) concorde. Hypothèse
  non vérifiée : les ombres à couches de FRD (quatre corps JOS-3 par humain, ~1,1 ms par
  heure de corps). Pour la session sim, qui décidera.

## P5 — inspection en lecture seule (2026-11-19, demande nouvelle)
- Constat (contradicteur, vérifié dans le code) : `Sim::inspect_agent` passe par
  `brain::inspect` → `build_candidates` → `World::tile` (`ensure_resident` : horloge,
  LRU, génération et éviction de chunks ; un chunk sale évincé rattrape sa repousse
  autrement, `ecology.rs:100-105`) et `World::edible_kcal` (crée ou avance un stock,
  `gathering.rs`). La doc de `sim.rs` (« sans aucun effet de bord ») est donc fausse.
- Conséquence : le serveur, qui inspecte à la demande des visiteurs (`/api/humain`),
  sert un monde qui n'est plus celui d'un banc de même graine. Le client local aussi.
- Demande : un chemin d'inspection en lecture seule (`peek` des tuiles sans toucher au
  LRU, `edible_kcal_peek` qui existe déjà), et un test rouge d'abord : mêmes pas avec et
  sans inspections, même empreinte de l'état.

## P6 — du relief à l'échelle de la centaine de mètres (2026-11-19, demande de l'utilisateur, après ISO-1)
- Mesuré (seed 42, `RESULTATS.md` du domaine interface) : 2,6 m de dénivelé sur 360 m là où
  vit le peuple ; 43 m sur 2 km au sommet le plus haut à 1 400 km (3 244 m). Les montagnes
  sont des dômes de centaines de kilomètres : rien ne se voit dans une vue de 2 km.
- Souhait de l'utilisateur : des collines et des vallons réels, **dans le worldgen** (la
  simulation les connaîtrait), plutôt qu'un relief décoratif. Ça change le monde simulé
  (marche, eau, températures) : chantier de la session sim, à porter par la porte de type B.

## P7 — une structure du paysage entre 100 m et 1 km (2026-11-19, accord de l'utilisateur, après ECH)
- Mesuré (banc `echelle` du client, `chantiers/ECH.md` du domaine interface, seeds 42, 7,
  1234 ; la 99 n'a aucun transect retenu) : le long de transects de 20 km en terre
  tempérée, le biome ne change presque jamais (0 à 0,04 changement par km) ; aucun cours
  d'eau, des sources d'une tuile tous les 600 m à 1,2 km. Le relief (4 à 11 m/km) est
  celui d'une plaine réelle et n'est pas en cause.
- Réel (`SOURCES.md` du domaine interface, de seconde main) : 2 à 5 km de chenaux par km²
  en climat humide (un chenal tous les 200 à 500 m) ; trouées sur 10 à 18 % d'une forêt
  ancienne, de moins de 40 m² à ~5 000 m².
- Effet vu par l'utilisateur : « l'échelle du monde paraît surdimensionnée par rapport aux
  arbres et aux humains ». La vue dessine désormais des bosquets et trouées **décoratifs**
  (densité moyenne gardée), qui ne sont pas dans le monde simulé.
- Demande : que le worldgen ou la simulation porte une hétérogénéité réelle à cette
  échelle — lisières, trouées et bosquets dans la biomasse ou la capacité, et un réseau
  de ruisseaux (lié à P6, le relief fin qui les dessinerait). Ça change le monde simulé
  (nourriture, eau, déplacements) : chantier de la session sim, porte de type B. Quand il
  existera, le décor de la vue lira ces champs au lieu de son bruit.

## P8 — ce que l'isométrique du mode serveur ne reçoit pas (2026-11-19, nuit, après ISO-S)
L'isométrique tourne en mode serveur (`chantiers/ISO.md`, ISO-S). Elle dessine ce que le
mode local dessine, sauf deux choses que l'instantané ne porte pas ; la session web ne
les déduit pas (décision de l'utilisateur) :
- **La fuite d'un troupeau** : `HerdState::Fleeing` n'est pas dans `FaunaDot`. Sans lui,
  les bêtes marchent quand le troupeau bouge, jamais au galop. Demande : un champ
  `fleeing: bool` (ou l'état du troupeau) dans `FaunaDot`. Coût : un octet par troupeau.
- **La mère d'un nourrisson** : `Kinship::mother` n'est pas dans `AgentDot`. En local, un
  nourrisson (moins d'un an, mère vivante) est porté sur le dos de sa mère et n'est pas
  dessiné à part ; en mode serveur, il n'est pas dessiné du tout et personne ne le porte
  (décision de l'utilisateur). Demande : `mother: Option<u64>` dans `AgentDot`, ou
  seulement pour les moins d'un an ; ou, côté mère, `carrying: bool`.
- **Les cellules météo hors fenêtre** (ajout du 2026-11-19, nuit) : `WorldSnapshot::from_sim`
  ne retient une cellule (pluie, sécheresse : 1,5 km de rayon) ou un incendie que si son
  **centre** est dans la région demandée. En isométrique, la fenêtre fait quelques
  centaines de mètres : on peut être sous la pluie sans la recevoir. Demande : retenir une
  cellule dont le **disque** touche la région (centre à moins de `radius` du rectangle).
- Ce qui a brûlé : sans P2, la vue ne sait pas où le feu est passé ; au cœur d'un incendie
  actif, elle ne dessine plus la végétation (dessin), et rien ensuite.

## P9 — le coût d'un tick (2026-11-19, nuit ; décision de l'utilisateur : le serveur d'abord)
Demande chiffrée, pour que la session sim décide où regarder ; la session web ne touche
pas à la simulation. Toutes les mesures portent leur régime.

**Cible proposée par l'utilisateur** : **50 ms par tick en natif** sur la machine de
déploiement (20 ticks/s visés par le serveur) ; ensuite le WASM.

Ce qui est mesuré :
| où | régime | coût d'un tick | source |
|---|---|---|---|
| serveur natif (cette machine) | `main` 3b35dd2 + SITE/ACC, seed 42 tempéré, 40 humains | **131 ms** (7,7 ticks/s tenus pour 20 visés) | relevé du serveur, 2026-11-18 (§ « Retours » ci-dessus) |
| WASM, navigateur de la machine de référence (PC de l'utilisateur) | mode local, humidité « rapide », an 0, ×6 | **80 à 230 ms** dans les pires images (pire 5 %), ~100 à 160 typique | `chantiers/ISO.md`, bancs du 2026-11-19 (commits bf33658, 1990c1e) |
| natif (cette machine), `cairn-client/examples/cout_local.rs` | seed 42, 40 humains, configuration du serveur, du tick 0 | ticks 0-47 : **235 ms** ; 48-95 : 106 ; 96-143 : 169 ; 240-287 : **65** | `chantiers/FON.md`, FON-2, commit 35d42bc |
| idem, humidité « rapide » | même scène, autre monde (foyer en prairie) | 49 à 59 ms | idem |

Ce que la mesure de FON-2 dit déjà (compteur `World::humidity_computed`) :
- Une humidité complète (`WorldGen::humidity`, configuration par défaut) coûte ~0,32 ms
  en natif (`examples/humidite_cout.rs`, 400 points) ; la rapide 0,036 ms.
- Au départ d'un monde, la simulation calcule **~500 coins d'humidité par tick** (chunks
  neufs), soit ~160 ms à eux seuls ; 25 par tick après dix jours. Le cache des coins
  (1 million) ne se vide pas dans cet horizon. Ce n'est donc **probablement pas** la
  cause du régime établi du serveur (131 ms après des jours), mais c'est la cause du
  démarrage lent, et d'un coût à chaque région neuve (troupeaux, exploration).
- Ce qui reste du tick en régime établi (65 ms natif ici à 10 jours, 131 au serveur après
  des mois, 57 humains et deux clans) n'est pas décomposé. ~~L'hypothèse du 2026-11-18
  (les ombres thermiques de FRD)~~ **retirée** : `Sim::heat_shadow` vaut `None` par défaut
  et les ombres de FRD ne vivent que dans le banc `froid` (réponse de la sim, lecture du
  code, 2026-11-19 soir).

Ce qui est demandé à la session sim :
1. Un **profil d'un tick en régime établi** (serveur, seed 42, scène et horizon du
   serveur de déploiement), par phase de `Sim::step` : où partent les 131 ms.
2. Ce qui, dans ce profil, peut descendre vers **50 ms** sans changer un seul
   comportement simulé (déterminisme bit à bit, règle 4) ; ce qui ne le peut pas.
3. Ensuite seulement, le WASM (rapport au natif non mesuré : les deux chiffres
   ci-dessus viennent de deux machines) ; il compte pour la bulle temporelle (LOUPE)
   et le mode local, qui n'est plus qu'un outil.

### Suite (2026-11-19, nuit) : réponse de la sim reçue (`REPONSE-SIM.md`)
- P9 accepté : profil par phase (`--features profile`) sur j0-j180 depuis le départ du
  serveur, bosse comprise, après le jalon SOM. P8 accepté ; **accord de l'utilisateur
  donné le 2026-11-19 (nuit)**, transmis à la sim : un commit par champ, puis branchement
  côté client (galop, portage, cellules). **Fait** : sur `main` (3fb9c76, bf6e1ac,
  5a70f78), branché côté client le même soir (ISO.md, « P8 branché »).
- **L'âge du monde au relevé de 131 ms n'a pas été noté.** Ce qu'on sait : le serveur
  repart d'un monde neuf à chaque lancement (`scene::build`, jour 135 de l'an 0) et le
  relevé a été pris peu après le lancement, donc probablement dans les premiers jours de
  jeu. Remesure :

**Remesure (2026-11-19, nuit)** : `target/release/cairn-server 42 tempere 8091 20`, binaire
construit le 2026-11-19 à 00:26 UTC depuis `web` (avant SOM-1 sur `main` ; commit exact
non noté), cette machine (2 vCPU partagés, serveur de test à 1 tick/s actif à côté, sous
`nice -n 10`), 10 min, relevé du serveur toutes les 30 s, 40 humains tout du long. Le
monde démarre au tick 3 240 (jour 135, an 0).
| tick | jours depuis le départ | ticks/s (visé 20) | pas (ms) |
|---|---|---|---|
| 3 426 | 7 | 6,2 | 162 |
| 3 709 | 19 | 9,4 | 106 |
| 4 029 | 32 | 10,7 | 93 |
| 4 260 | 42 | 7,7 | 130 |
| 4 473 | 51 | 7,1 | 141 |
| 4 682 | 60 | 7,0 | 143 |
| 4 767 | 63 | 2,8 | **355** |
| 4 990 | 72 | 7,4 | 133 |
| 5 153 | 79 | 5,4 | 186 |
| 5 273 | 84 | 4,0 | 251 |
| 5 387 | 89 | 3,8 | 263 |
| 5 487 | 93 | 3,3 | 299 |
| 5 596 | 98 | 3,6 | 272 |
| 5 792 | 106 | 6,5 | 153 |
| 5 968 | 113 | 5,9 | 171 |
| 6 255 | 125 | 9,6 | 104 |
| 6 547 | 137 | 9,7 | 102 |
| 6 854 | 150 | 10,2 | 98 |
| 7 168 | 163 | 10,5 | 96 |
| 7 481 | 176 | 10,4 | 96 |
- Lecture : le coût n'est **pas** un régime de démarrage qui décroît ; il oscille entre 93
  et 355 ms sur les six premiers mois, avec une bosse de 63 à 113 jours (l'été et
  l'automne de l'an 0 ; cause non instruite). Les 131 ms d'hier sont dans cette bande ;
  mon hypothèse « régime de démarrage » est **réfutée**. Machine partagée : une part de la
  bosse peut venir d'une autre charge (non mesurée) ; le profil par phase le dira.

## P1 avancée (2026-11-20, décision de l'utilisateur, pour LOUPE)
L'utilisateur demande P1 **maintenant**, sans attendre le jalon FRD. Contenu inchangé
(`REPONSE-SIM.md`, P1) : `walk_hour(&WorldGen, pos, route_or_target) -> pos` exportée,
refactor sans changement de comportement (test de déterminisme bit à bit) ; dans
`AgentDot`, la cible et les étapes de l'heure à venir (ou le drapeau « ligne droite »).
Contrôle de concordance à une tolérance d'un échantillon de marche, écarts comptés.

Ajout, pour le différé ralenti de LOUPE (`chantiers/LOUPE.md`) : l'observateur ne reçoit
qu'un tick sur quatre. Il faut pour **un humain suivi** chaque tick. Proposition :
`ClientMsg::Follow { id }` / `ClientMsg::Unfollow`, et `ServerMsg::Trail { id, ticks }`
où chaque entrée porte tick, position de début d'heure, tâche, cible et étapes. Côté
protocole seulement (partagé) ; l'anneau des derniers ticks et l'envoi sont faits côté
web dans `crates/server`. Un commit par changement, comme P8.

## P10 — la Loupe ne rejoue plus aucune marche depuis SOM-2 (2026-11-20, soir ; mesuré)
Mesure (`hub::tests::le_suiveur_recoit_chaque_tick_de_son_humain`, scène des bancs
seed 42, jour 135, 8 humains suivis 33 h, après le rebase sur SOM-2) : 248 heures, 59 avec
déplacement ; **53 de ces 59 commencent sans tâche** au tick d'avant (la décision se prend
dans le pas où il marche, et la tâche est finie à l'arrivée), les 6 autres changent de
tâche : **0 heure rejouable** (avant SOM-2, le même test en trouvait ; au navigateur, ~30 %
des heures étaient rejouées). Le contrat P1 (« au tick T, la tâche, la cible et les étapes
de l'heure à venir ») ne tient plus : ce que le fil note à la fin du pas T n'est pas ce que
l'humain fera au pas T+1. La Loupe dessine alors chaque heure en trait droit (aucune erreur,
mais plus de marche réelle). Demande : que le fil porte **ce que l'humain a fait pendant
l'heure** (tâche, cible et étapes prises au moment de la décision, dans le pas), ou un
champ équivalent dans `Sim` lu après le pas. Le test est laissé rouge en attendant.

## P9 — côté serveur, avec et sans observateur (2026-11-20, soir ; mesuré)
Serveur de test (seed 42 tempéré, jour 135, 1 tick/s, VM de dev partagée, après rebase
sur SOM-2), relevés toutes les 30 s, commit de `web` qui ajoute « suivi » et « reste » au
rapport. Prédit avant : publication < 1 ms, suivi 1 à 10 ms, reste < 5 ms ; au-delà de
10 ms de suivi, en baisser la cadence.
- **Sans observateur** (6 relevés, le premier écarté : démarrage à 250 ms) : pas 114 à
  148 ms ; reste 0,1 à 0,4 ms.
- **Un observateur, Loupe ouverte** (7 relevés) : pas 123 à 152 ms ; **suivi 0,6 à
  1,5 ms** par tick (fil + fiche gardée) ; reste ≤ 1,5 ms ; **publication 0,6 à 0,9 ms**
  par envoi (5 par seconde), ~950 o par image.
Conclusion : la diffusion, la Loupe et le reste du fil pèsent ~1 % du pas ; l'écart avec
le banc de la sim (50-113 ms) vient de la machine (VM partagée sous `nice`), pas des
observateurs. Prédictions tenues. Non couvert : plusieurs observateurs, la VM au calme.

## P11 — deux mesures pour la refondation (2026-11-23 ; cadrage §19, §20)
**À faire à la fin du chantier en cours de la sim**, sans rien construire ni modifier de
comportement (les chantiers restent gelés, `docs/CADRAGE.md`). Les deux mesures
précèdent le plan de phases.

**M1 — la taille du globe** (§19 point 1). Le globe accepté au §12.4 a un rayon en
paramètre, et le §11.1 proposait 150 à 300 km. À 150 km, il y a ≈ 236 km de l'équateur
au pôle : le gradient de latitude serait ≈ 40 fois plus raide que sur Terre, et ≈ 17 fois
plus raide que le monde actuel (`DEFAULT_PLANET_PERIOD` = 8 000 km, soit 4 000 km de
l'équateur au pôle, un rayon équivalent d'≈ 2 550 km).
- Mesure : le générateur actuel, à `planet_period` = 2·(π·R/2) pour R = 150, 300 et
  600 km, plus le défaut ; sur 4 seeds, relever la pente de température moyenne (°C/km
  le long de y) et la largeur des bandes de biome (médiane et quartiles, en km, le long
  d'un transect nord-sud), avec la largeur à laquelle le bruit local domine la latitude.
- À écrire avant : la prédiction, et le seuil qui écarte un rayon (par exemple, une
  forêt tempérée plus étroite que la portée d'une bande sur une saison).

**M2 — le coût ventilé** (§19 point 2). Le coût d'un pas, ventilé par modèle (humains,
faune, flore, sol et climat, feu, le reste), puis ramené par humain-heure, par
bête-heure et par km²-heure. Le profil de P9 en donne une partie (50 à 113 ms par pas
au banc, 114 à 148 ms sur la VM). Régime à afficher : nombre d'humains, de bêtes,
surface chargée, machine, commit ; deux tailles de population au moins, pour savoir si
le coût suit les humains ou la surface. Ce chiffre donne le monde de développement et le
monde cible (§7.2).

## P12 — ce qu'il faut pour le plan de phases (2026-11-23 ; cadrage §22.2, §23)
Contre-lecture de la compilation et de P11 (`docs/CADRAGE.md` §22.2) et décisions de
l'utilisateur (§23). Sans rien construire ni changer de comportement (chantiers gelés).
Tout ce qui suit précède le plan de phases. Pour chaque mesure, écrire **à côté du régime
mesuré le régime visé** : le globe de 300 km de rayon, ≈ 340 000 km² de terres.

**G — le graphe des modèles** (manque de l'inventaire, point 5). Pour chaque modèle de
`INVENTAIRE.md` : ce qu'il lit (des autres modèles ou du monde en direct), ce qu'il produit,
le maillon de la boucle technique qu'il nourrit, ses constantes (nombre, fichier), et les
types de `sim` que lit le client. C'est ce graphe qui rend un manque « prévisible »
(cadrage §11.3, cas 1) et qui trace les frontières de J0.

**M3 — le coût de la nature hors périmètre** (point 1). Le banc `cout` avec le champ éveillé
sur 100, 1 000 et 10 000 km² (sans humains, ou à humains constants). Au coût de M2 (25 à
57 µs par km²-heure), les 340 000 km² du globe coûteraient 8 à 19 s par pas : ce chiffre
décide si la nature doit être agrégée loin des humains.

**M2b — le coût des humains dans le bon régime** (point 12). Machine calme (pas de serveur de
test, `~/CHARGE_LOURDE`), 4 seeds, 40, 160 et 500 humains répartis entre plusieurs foyers,
été et hiver. Le monde de développement visera ≈ 150 et ≈ 500 personnes.

**M1b — le globe de 300 km** (point 3). Dans le générateur actuel à R = 300 km : l'aire des
taches de biome en 2D (pas seulement des transects), comme témoin avant que les échelles
d'humidité et de relief deviennent fonction du rayon. Corriger aussi l'analogie
« Paris-Copenhague ≈ 7 °C » de `GLOBE.md` (point 2), et dire que le défaut (4 000 km de
l'équateur au pôle) n'est pas la Terre (≈ 10 000 km).

**T0 — le témoin de J0** (point 6). Avant J0 : figer la scène, l'horizon, les seeds et une
empreinte journalière du monde, et voir le témoin échouer quand on change l'ordre
d'éviction des chunks (sinon il ne garantit pas le « même monde au bit près »).

**À reporter dans l'inventaire** (décisions §23) : le globe a 300 km de rayon ; l'horloge de
Skeldon est mise à part comme les couches thermiques (modèle simple dans le monde, après
J0) ; l'année passe à 365 jours au passage au globe (J2, recommandation) ; les versions
publiques sont migrées, la loupe ne traverse pas une migration ; J1 va à la session web.
