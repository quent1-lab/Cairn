# Réponse de la session sim à la demande groupée de protocole (v1)

2026-11-18, nuit. Réponse à `PROTOCOLE.md` (branche `web`, `c676307`), après lecture du code de `main`
(`a6f5f30`). **L'ordre dans la file sim reste à l'utilisateur** ; la session sim est aujourd'hui sur FRD (le froid
humain), qui touche `sim` en profondeur : chaque demande ci-dessous s'insère entre deux jalons, jamais au milieu.

## P1 — rejouer la marche : faisable, avec une réserve sur le « bit près »
- **Ce qui existe** : `follow_route` → `walk_budgeted` (`sim.rs:2351-2411`) ne lit du monde que
  `world.worldgen().elevation(x, y)` (l'eau arrête la marche) ; le reste est `sqrt`, `+`, `×`, `/` sur la position.
  `Route { goal, waypoints, cursor }` est `pub(crate)` (`sim.rs:241`).
- **Ce que la session sim ferait** : (1) une fonction pure exportée, `walk_hour(worldgen, pos, route_or_target) ->
  pos`, qui prend `&WorldGen` au lieu de `&mut World` — refactor sans changement de comportement, vérifié par le test
  de déterminisme bit-à-bit de `sim` ; (2) dans `AgentDot`, la cible et les étapes restantes (ou un drapeau « ligne
  droite »).
- **Réserve (règle 5, contrôle de concordance)** : le « au bit près » ne vaut que **sur la même machine et le même
  binaire**. Le client rejoue en **WASM** dans le navigateur, le serveur en natif : `sqrt` est exacte partout (IEEE),
  mais `elevation` passe par le bruit du worldgen ; si une fonction de la libm y entre, une position proche d'une côte
  peut diverger d'un pas. Proposition : le contrôle compare la position rejouée à l'instantané suivant **à une
  tolérance** (un échantillon de marche, `WALK_SAMPLE_TILES`), et compte les écarts ; un écart hors côte est un bug.
- **Coût** : faible côté sim (un refactor, un champ) ; à mesurer : la taille des étapes A* par humain (une route peut
  compter des dizaines d'étapes ; n'envoyer que les étapes de l'heure à venir).

## P2 — l'état du sol, grossier : faisable
- **Ce qui existe** : les chunks 64×64 matérialisés portent biomasse et fertilité mutées ; un chunk évincé garde ses
  tuiles modifiées dans `World::deltas` et repasse au baseline ailleurs. Hors des chunks touchés, l'état **est** le
  baseline du worldgen, que le client sait déjà calculer.
- **Ce que la session sim ferait** : un agrégat par chunk (biomasse moyenne / baseline, part brûlée), calculé sur les
  chunks résidents et les deltas, sans matérialiser de chunk pour l'occasion ; un message à l'abonnement, puis un delta
  quand l'agrégat d'un chunk bouge de plus d'un seuil. La neige attend NEI.
- **Coût** : un parcours des chunks résidents par publication ; à mesurer au relevé de cadence du serveur.

## P3 — inspection et Chronique : **côté web**, la sim a déjà ce qu'il faut
- `Sim::inspect_agent(id)` (`sim.rs:988`, motivations) et `Sim::chronicle_tail(n)` (`sim.rs:943`) existent ;
  `ClientMsg::ChronicleSince` existe. Brancher les réponses dans `crates/server` est le territoire de la session web.
  Il manque seulement une variante `ClientMsg` pour l'inspection (le protocole est partagé : à ajouter avec l'accord de
  l'utilisateur ; la session sim peut le faire dans le même mouvement que P1).

## P4 — avancement des bancs longs : accepté, le moins cher
- La session sim écrira, pour chaque run lancée sur la Pi, `~/cairn/out/etat/<run>.json` : banc, commit, seed, scène,
  horizon, départ, dernière écriture, et `fini` à la fin (dans les scripts de file, sans toucher aux bancs). Le jour de
  jeu atteint demande que le banc l'écrive lui-même : fait banc par banc, au fil des chantiers.
- Lecture par `ssh pi` en lecture seule : d'accord ; la Pi reste réservée aux bancs sim (ne rien y lancer).

## Ordre proposé à l'utilisateur
P4 tout de suite (scripts seulement) ; P1 et la variante d'inspection au prochain jalon de FRD (un refactor pur, un
test de déterminisme) ; P2 ensuite (une mesure de coût au serveur).

# Réponse de la session sim aux demandes P4b, P5, P6, P7 et au signal de coût (2026-11-19, après-midi)
Lu sur `web` `e1d0d5f` (`PROTOCOLE.md`). **L'ordre dans la file sim reste à l'utilisateur** ; la session sim est sur FRD
(valider le modèle à couches nu dans l'air froid, décision de l'utilisateur du 2026-11-19), puis SOM.

## Signal de coût (131 ms par pas) : l'hypothèse « ombres à couches » est fausse, par lecture du code
Les ombres à couches de FRD ne vivent que dans le banc `froid` (`crates/sim/examples/froid.rs`). Depuis `16bc391`, `Sim`
porte une ombre thermique (`heat_shadow`) **désactivée par défaut** (`None`) : le serveur ne la calcule pas. Pour savoir
où passent les 131 ms : la feature `profile` de `cairn-sim` chronomètre chaque grande phase du pas (`Sim::end`) ; à
lancer côté serveur, la session sim lira le relevé.

## P4b — champ `avancement` : accepté
Il faut que chaque banc écrive son propre jour atteint ; fait banc par banc, au fil des chantiers (d'abord `longue` et
`acceptation`, les plus longs). Pas de date.

## P5 — inspection en lecture seule : accepté, c'est un bug de la simulation
La lecture est juste : `inspect_agent` touche au LRU et aux stocks, la doc de `sim.rs` ment, et un serveur inspecté ne
rejoue plus un banc de même graine (règle 4). Plan : test rouge d'abord (mêmes pas avec et sans inspections, même
empreinte), puis un chemin `peek` sans effet de bord. Petit ; proposé à l'utilisateur **juste après le jalon FRD en cours**.

## P6 et P7 — relief fin, lisières, trouées et ruisseaux dans le monde : reçus, chantiers de la session sim
Ils changent le monde simulé (nourriture, eau, marche, températures) : chaque banc de référence serait à remesurer, et
les chantiers en cours (FRD, SOM) mesurent dans le monde actuel. Ils entrent au registre (`docs/archives/REGISTRE-2026-11.md`) comme un
chantier de worldgen par la porte B (phénomène réel et sourcé : vos chiffres de chenaux et de trouées en sont l'entrée),
**après FRD et SOM**, sauf décision contraire de l'utilisateur. D'ici là, le décor de la vue garde son bruit.

# Réponse de la session sim à P8 et P9 (2026-11-19, soir)
Lu sur `web` `a1c3bbc`. Ordre dans la file sim : à l'utilisateur (la session sim finit la mesure SOM-1).

## P9 — le coût d'un tick : accepté, et une correction
- **Les ombres ne sont pas dans le serveur**, ni celles de FRD (banc `froid` seulement) ni celle de SOM-1 :
  `Sim::heat_shadow` vaut `None` par défaut et rien d'autre ne crée de corps à couches. L'hypothèse est à retirer de
  `PROTOCOLE.md` (lecture du code ; la session sim peut le prouver par un profil).
- **Plan** : (1) un profil par phase (`--features profile`, `Sim::end`) en régime établi, scène et horizon du serveur
  (seed 42 tempéré ; la session web précise l'âge du monde au moment du relevé à 131 ms) ; (2) le classement des phases
  en « peut baisser sans changer un bit » (cache, structure de données) et « ne peut pas » (coût d'un comportement) ;
  la règle 3 vaut : on n'optimise qu'après ce profil. Le démarrage lent (humidité de ~500 coins par tick) est noté : un
  cache réchauffé ne change aucun comportement, c'est un candidat.
- Juste après le jalon SOM-1 en cours, sauf ordre contraire de l'utilisateur.

## P8 — fuite, mère du nourrisson, cellules météo : faisables, petits ; protocole partagé → accord de l'utilisateur
- `FaunaDot.fleeing: bool` (lu de `HerdState::Fleeing`) et `AgentDot.mother: Option<u64>` (nourrissons de moins d'un an
  seulement) : deux champs, aucun comportement touché.
- Cellules météo et incendies retenus quand leur **disque** touche la région : un changement de filtre dans
  `WorldSnapshot::from_sim`, aucun comportement touché ; test : une cellule dont le centre est hors région mais le disque
  dedans est envoyée.
- Les trois en un commit chacun, avec P9 ou juste avant, dès que l'utilisateur donne son accord sur le protocole.

# P1 avancée (2026-11-20) : faite
- `cairn_sim::walk_hour(&WorldGen, pos, target, steps) -> (f64, f64)` : la marche d'une heure en fonction pure (refactor
  de `follow_route` / `walk_budgeted` sur `&WorldGen`, sans changement de comportement). Test
  `la_marche_d_une_heure_se_rejoue_au_bit_pres` (scène des bancs, seed 42, 20 jours) : **303 marches rejouées au bit
  près, 0 écart**, sur les humains qui gardent la même cible et le même trajet pendant l'heure. Hors champ : une tâche
  qui change dans l'heure (délibération), un trajet A* calculé pendant l'heure (connu seulement après), une poursuite.
- `Sim::route_steps(id)` et `cairn_sim::chases_moving_target(kind)`.
- `AgentDot::target` (tuile visée par la tâche), `AgentDot::chasing` (gibier, meute, cheptel, rival : la marche vise la
  bête du moment, ne pas rejouer) ; `WorldSnapshot::routes` : `RouteDot { id, steps }`, les étapes qui tiennent dans
  une heure de marche plus la suivante (`hour_steps`). `PROTOCOL_VERSION` = 3. Commits `02afb15`, `9058b6f`, `1cff458`.
- **`Follow`, `Unfollow`, `ServerMsg::Trail { id, ticks: Vec<TrailTick> }`** (`TrailTick` : tick, x, y, tâche, cible,
  étapes) : sur la branche **`p1-trail`** (`96e677b`, version 4), pas sur `main` : ajouter une variante à `ServerMsg`
  casse le `match` de `crates/client/src/live.rs` (ton territoire). À fusionner de ton côté avec le bras du client.
  `TaskKind` est désormais sérialisable.

# P10 — la marche de l'heure écoulée (2026-11-20, nuit) : diagnostic et proposition
- **Lecture juste** : le contrat P1 suppose que la tâche existe au tick d'avant ; or la décision se prend dans le pas où
  l'humain marche, et la tâche finit à l'arrivée. SOM-2 a rendu le cas général (le sommeil ne garde plus de tâche en
  cours la nuit ; le matin, tout se décide dans le pas).
- **Proposition (côté sim, observation seule)** : `Sim` garde, pour chaque humain qui a marché pendant le dernier pas,
  ce qu'il a fait : position de départ, cible effective (la bête du moment pour une poursuite), étapes suivies, tâche ;
  relevé dans `advance` au moment de la marche, vidé au début du pas suivant. Aucun comportement touché (test : même
  empreinte avec et sans lecture). Le fil le porte pour l'heure **écoulée** (`WorldSnapshot::walks`, et dans
  `TrailTick`) : le client rejoue la dernière heure en différé, au bit près par `walk_hour` (sauf le cas d'un A*
  calculé dans l'heure, dont les étapes seront alors connues).
- Protocole partagé : **en attente de l'accord de l'utilisateur** ; un commit par changement.

# P9 — profil par phase, mesuré (2026-11-20, 22 h 57-23 h 07 ; `main` `db2b597` + `longue` profilé `8725eb4`, cette machine)
Régime : `longue` (scène `scenario::reference`, celle du serveur) seed 42 tempéré, départ j135, 1 an, 40 → 50
humains, `--features profile`, relevé tous les 30 jours ; machine calme (charge 0,03 au départ, serveur de test 8090
seul à côté). **Sans** la diffusion du serveur (instantanés, sérialisation) : c'est le coût de `Sim::step` seul.
| jours | ms/tick | 2 exécution | 4d troupeaux | 1 délibération | 5 écologie |
|---|---|---|---|---|---|
| 0-30 | **113** | 46 | 45 | 10 | — |
| 30-60 | 82 | 45 | 23 | 7 | — |
| 60-180 | 71-75 | 32-33 | 25-26 | 6-7 | — |
| 150-210 | **50-51** | 17-20 | 18-20 | 5 | — |
| 210-300 (hiver) | 80-85 | 40 | 23-25 | — | 6-9 |
| 300-360 | 75-80 | 32-37 | 25-26 | 6-7 | — |
- `Sim::step` tient **50 à 113 ms** par tick ; deux phases font 70-80 % : **l'exécution des tâches** (17-46 ms) et
  **les troupeaux** (18-45 ms), dont la **satiété** (53 s sur 72 s de troupeaux de l'année) ; le démarrage (j0-30) est
  le plus cher. L'écart avec les 93-355 ms du serveur est la diffusion (instantanés par client) et la charge : à mesurer
  côté serveur, avec et sans observateur.
- Prochain pas (côté sim, règle 3 : on ne touche qu'après ce profil) : détailler « exécution » et « satiété » (sous-phases),
  puis ne baisser que ce qui ne change pas un bit (test d'empreinte).

# P10 — faite (accord de l'utilisateur, 2026-11-21) : branche `p10`
- `Sim::last_walks: Vec<Walk>` : pour chaque humain qui a bougé en marchant pendant le dernier pas, `start`, `target`
  (cible effective, la bête du moment pour une poursuite), `steps` (étapes A* suivies depuis le départ ; vides : ligne
  droite ; un trajet calculé dans le pas y figure en entier), `kind` (tâche). Relevé dans `advance`, observation seule.
  Test `les_marches_du_pas_se_rejouent_au_bit_pres` : **5 656 marches rejouées au bit près, 0 écart** (scène des bancs,
  20 jours).
- `WorldSnapshot::walks: Vec<WalkDot { id, start, target, steps, task }>` (marche partie dans la fenêtre ou humain de la
  fenêtre) ; `PROTOCOL_VERSION` = 5. Pour `TrailTick`, remplir depuis `sim.last_walks` côté serveur.
- Branche **`p10`** = `main` + Follow/Trail (le commit de `p1-trail`, que tu as déjà) + P10 : à fusionner de ton côté
  (le `match` du client couvre déjà `Trail` chez toi).

# P11 — faite (2026-11-23, sans construction ; chantiers gelés)
- **M1, la taille du globe** : `docs/domaines/monde/chantiers/GLOBE.md` (banc `cairn-worldgen --example globe`, 40 transects
  × 4 seeds). Pente de température 0,23 / 0,12 / 0,06 / 0,014 °C/km (R = 150 / 300 / 600 / défaut), comme prévu ; bruit local
  σ 4-5,5 °C, dominé par la latitude au-delà de 18-22 / 36-45 / 72-91 / 300-400 km. **Les bandes de biome ne suivent pas R** :
  médiane 7-42 km à tous les rayons, 28-34 km au défaut (humidité et relief à échelle fixe) ; le seuil écrit avant (forêt
  tempérée sous 30 km) ne départage donc pas les rayons. Ce qui change avec R : sur 30 km nord-sud, ~7 / 3,5 / 1,8 / 0,4 °C
  de température annuelle. Réserve : la bande de latitude d'un petit globe ne coupe qu'une lanière des continents
  (~3 000 km) : 2-45 % de terres selon la seed.
- **M2, le coût ventilé** : `docs/domaines/performance/chantiers/COUT.md` (banc `cout`, `--features profile`). À 40 humains,
  84-110 ms par pas (humains 55-62 %, faune 34-41 %, flore-sol-climat 4 %, feu ~0) ; à 160, 302-419 ms. **1,3-2,0 ms par
  humain-heure** (croît avec la population : exécution ×5 et échanges ×10 pour ×4 humains), **2,5-4,2 µs par bête-heure**,
  **25-57 µs par km²-heure chargé**. Machine chargée (serveur de test 8090 en marche) : haut de fourchette ; une seule saison.

# P12 — faite (2026-11-23, sans changement de comportement ; chantiers gelés)
Bancs sur la Pi (calme, un à la fois), binaires de `571945f` ; VM = Pi × 2,4 (étalonnage : M2 rejoué, mêmes moyennes sur
les deux machines). Régime visé à côté de chaque mesure : globe de 300 km, ≈ 340 000 km² de terres.
- **G, le graphe des modèles** : `docs/INVENTAIRE.md` §6 (lit, produit, maillon, constantes ; types de `sim` lus par le
  client, le serveur et le protocole). Ce qu'il montre : **aucun modèle ne nourrit l'essai** (une idée réussit toujours) ;
  la pression est un agrégat de clan qui ne vient pas du corps ; sept modèles lisent le store en direct ; `sim.rs` est
  lu par 19 modules. Décisions §23 reportées dans l'inventaire.
- **M3, la nature éveillée** (`docs/domaines/performance/chantiers/COUT.md`) : 100, 1 000, 10 000 km² sans humains :
  **11 → 16 → 23-26 µs par km²-heure (Pi), 27-63 (VM)**, sur-linéaire (le coût par troupeau monte avec leur nombre).
  Les 340 000 km² éveillés : **≥ 7,7 s par pas (Pi), ≥ 19 s (VM)**. Seuil écrit avant franchi : **la nature dort, agrégée
  par maille, loin des humains et des regards** (le champ de CHA-5 le fait déjà). Non mesurés : une flore active
  partout, le réveil d'une maille dormante.
- **M2b, les humains** (même fichier) : 4 seeds, 40 / 160 / 500, été et hiver. **0,7-1,6 ms par humain-heure (VM) à 40,
  0,8-2,0 à 160, 0,75-3,3 à 500** ; un pas à 500 humains : 0,17-0,94 s (Pi), 0,4-2,2 s (VM), soit ≈ 4 à 25 ans
  simulés par jour réel sur la VM. **La sur-linéarité vient du nombre de troupeaux, pas du camp** : 500 humains dans
  un seul camp (seed 1337) coûtent comme 40 ; lu dans le code, `closest_herd` et `nearest_herd` parcourent tous les
  troupeaux pour chaque humain (coût humains × troupeaux : un index spatial, à J0 ou PERF). L'hiver coûte 5 à 25 % de
  **moins** (prédit plus). Limites : la recherche de foyer a fusionné des foyers (seed 1337 : un seul) ; à 500, le store
  est plein (268 km²).
- **M1b, le globe de 300 km** (`docs/domaines/monde/chantiers/GLOBE.md`) : la tache de biome où tombe un point de terre
  fait **17 000 à 92 000 km²** (prédit 500-5 000 : réfuté) ; le générateur fait des bandes de latitude longues d'un
  continent : quelques taches par biome pour tout le globe, aucune mosaïque. Analogie « Paris-Copenhague » retirée ;
  le défaut (4 000 km de l'équateur au pôle) n'est pas la Terre (≈ 10 000 km).
- **T0, le témoin de J0** (`docs/domaines/performance/chantiers/T0.md`, banc `temoin_j0`) : empreinte journalière ; deux
  exécutions identiques ; la scène de référence n'évince rien en 60 jours (aveugle à l'ordre d'éviction) ; à 1 024
  chunks, changer l'ordre d'éviction fait diverger l'empreinte au **jour 7**. Témoin retenu : scène de référence
  (4 seeds × 2 scènes, 90 jours) **et** la même à 1 024 chunks (30 jours), figés au début de J0 sur la machine qui les
  rejouera.
