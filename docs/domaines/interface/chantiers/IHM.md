# IHM — audit de l'interface et découpage (2026-11-18)

## 1. Ce que demande l'utilisateur
1. Un **accueil** épuré : les simulations en cours, leur avancement, quelques infos.
2. Une **documentation interactive** : les modèles, leurs entrées et sorties, leur
   fonctionnement, les liens logiques entre eux ; simple, très liée, interactive.
3. Des **idées** (accessibilité, compréhension, intérêt, fonctions innovantes).
4. Ensuite, la **passe visuelle** : isométrique façon premiers RCT, personnages pixel,
   visuel procédural tiré du terrain, performances, lien calcul/visuel, zoom jusqu'au
   personnage à l'échelle 1:1, simulation ralentie pour voir ses actes.

## 2. Audit de l'existant (lu dans le code)
- **Une seule page** (`index.html`, 487 l.) qui mêle tout : couches de debug, contrôles,
  population, clans, miracles, Chronique, inspection, paramètres. Le panneau gauche est une
  pile d'outils de développeur (capture `~/Cairn/out/client_ui2.png`) : utile pour le
  debug, illisible pour un visiteur.
- **Deux modes** de client qui ne partagent pas leur interface : local (sim dans l'onglet,
  tout l'outillage) et observateur `?live=1` (sans inspection, ni miracles, ni Chronique,
  SRV-1b non fait).
- **Serveur** : un monde par processus, aucune route d'état (`/ws` et fichiers seulement),
  pas de persistance. « Toutes les simulations en cours » n'existe donc nulle part.
- **Rendu** : vue de dessus, canvas 2D, terrain = couleur par biome, entités = carrés
  colorés. Rien n'est isométrique, aucun sprite, aucun atlas.
- **Granularité du temps** : 1 tick = 1 h ; un humain parcourt jusqu'à 4 km par tick. Le
  client interpole en ligne droite entre deux instantanés. **Aucun acte simulé ne dure
  moins d'une heure.**
- **Faune** : un troupeau est une entité (position, effectif), pas des bêtes.
- **Savoir sur les modèles** : `docs/CODE.md` §1-2 (domaine par domaine ; table « ce
  qu'exécute un tick » avec Lit / Écrit), la page « Carte de Cairn » (orientée chantiers et
  défauts, pas visiteur), les `CONTEXTE.md` des domaines, les doc-commentaires du code.
- **Pas de style** : `docs/domaines/STYLE.md` n'existe pas (le noyau l'exige avant tout
  visible).

## 3. Ce qui se fait ailleurs (repères)
- **Zoom à paliers** : Songs of Syx bascule de mode de rendu selon le zoom (vue de
  colonie, carte locale, carte du monde) ; les joueurs reprochent la rupture entre paliers.
  OpenTTD/OpenRCT2 : isométrique par sprites pré-dessinés, algorithme du peintre, tri par
  dépendances quand deux sprites se chevauchent ; quatre niveaux de zoom fixes (puissances
  de deux), jamais continus.
- **RCT** : losange 2:1 (64×31 px au zoom max), hauteur par pas d'un quart de tuile,
  pentes en jeu fini de formes ; tout est un sprite d'atlas.
- **Lecture du « pourquoi »** : Dwarf Fortress « Legends » (l'histoire du monde en
  hypertexte, chaque personne, lieu, événement cliquable) ; RimWorld (journal par colon,
  info-bulles qui détaillent chaque modificateur d'un chiffre).
- **Documentation explorable** : explorable explanations (Bret Victor, Nicky Case :
  curseurs qui recalculent un modèle sous les yeux) ; outils de graphe causal pour non
  spécialistes (Omnigram Explorer, Outcome-Explorer, Multiverse Explorer).
- **Rendu terrain web** : cache de tuiles par chunk dans des bitmaps (une fois), seules
  les entités redessinées chaque image ; typed arrays ; WebGL quand le nombre de sprites
  dépasse ce que canvas 2D tient.

## 4. Le nœud du problème : le zoom 1:1 et le temps
Voir un humain agir à l'échelle 1:1 suppose un état sous l'heure **qui n'existe pas**.
Trois voies, une seule dans mon territoire :
- **A. Reconstitution visuelle** (client) : à partir de la tâche et de la destination,
  le client anime l'heure (chemin, geste de cueillette, de chasse). C'est du dessin, pas de
  la simulation ; à afficher comme tel. Exige que le fil porte la cible ou le chemin
  (`crates/protocol`, partagé : demande à l'utilisateur, fait côté sim).
- **B. Ralentir le monde** : le serveur est **un monde partagé et persistant** ; le
  ralentir pour un spectateur le ralentit pour tous. Possible en mode local seulement
  (le `Sim` tourne dans l'onglet), ou sur un monde « bac à sable » dédié.
- **C. Un pas sous l'heure** (sim) : change le modèle, les bancs, le déterminisme ; hors de
  mon territoire et chantier de fond pour la session sim.
Recommandation : A en vue, B en mode local ; C n'est pas à ouvrir pour l'affichage.

## 5. Plan proposé (un chantier, une chose ; l'ordre est une proposition)

### Étape 0 — STY : le style (prérequis du noyau)
Skill `style-visuel` : palette (BRIEF : 32-48 couleurs), typographie, ton, densité ; une
maquette de l'accueil et d'une fiche de modèle. Livrable : `docs/domaines/STYLE.md`.

### Étape 1 — ACC : l'accueil (pré-interface)
- ACC-1 **route d'état** côté serveur : `GET /api/status` (seed, scène, tick, date de jeu,
  ticks/s réels contre visés, population, clans, âge dérivé, techs connues, uptime). Pas de
  nouveau calcul simulé : lecture de ce que `WorldStatus` porte déjà.
- ACC-2 **annuaire** : que veut dire « toutes les simulations » ? (question 1). Proposition :
  chaque serveur s'enregistre dans un fichier d'annuaire ; une page statique interroge leurs
  `/api/status`. Plusieurs mondes vivants = plusieurs cœurs : sur 2 vCPU partagés, un seul
  monde vivant réaliste, les autres en pause ou figés.
- ACC-3 **page d'accueil** : une carte par monde (vignette de la carte, nom, âge du monde,
  population et sa courbe, dernier fait de Chronique, « regarder »).
- Routage : `/` accueil, `/monde/<id>` observation, `/doc` documentation.

### Étape 2 — DOC : la documentation interactive
- DOC-1 **le graphe des modèles comme donnée** : un fichier (`docs/modeles.ron` ou JSON)
  décrit chaque modèle : nom, domaine, fichier source, entrées, sorties, cadence, constantes
  (avec source), lien. La page le rend en graphe cliquable (entrée → modèle → sortie →
  modèle suivant). Source de vérité : à décider (question 3), pour ne pas créer un troisième
  endroit qui dérive de `CODE.md`.
- DOC-2 **fiches** : une page par modèle, prose courte (`style-redaction`), schéma, ce qu'il
  lit, ce qu'il écrit, ce qu'il ne modélise pas.
- DOC-3 **bacs à sable** : les fonctions pures (`thermal.rs`, `layers.rs`, courbes de
  `curves.rs`, worldgen) compilées en WASM dans la page : curseurs → courbe recalculée par
  le **vrai** code (pas une réimplémentation JS).
- DOC-4 **doc vivante** : depuis la fiche, « voir ce modèle dans le monde en cours » (une
  valeur réelle tirée de l'inspection d'un humain). Dépend de SRV-1b.

### Étape 3 — IHM-obs : l'interface d'observation (fonctionnelle, avant le visuel)
- Séparer le public et le debug : vue épurée par défaut (carte, temps, un panneau
  contextuel), outils de développeur derrière une touche.
- Inspection en direct (SRV-1b, côté serveur : `inspect(id)`), Chronique sur le fil.
- Liens profonds : URL d'un humain, d'un clan, d'un lieu, d'un moment.

### Étape 4 — ISO : la passe visuelle (découpée)
- ISO-0 **prototype de faisabilité** (à mesurer avant tout) : projection isométrique 2:1,
  hauteur tirée du worldgen quantifiée en pas, chunks de tuiles cuits une fois en bitmaps,
  entités redessinées ; mesurer images/s, mémoire, coût de cuisson d'un chunk, en canvas 2D,
  dans un navigateur réel. Seuil écrit avant : si < 30 images/s sur la vue type, passer à
  WebGL2 (moins de dépendance que wgpu ; à mesurer).
- ISO-1 **atlas procédural** : tuiles et sprites **générés au chargement** depuis des règles
  (biome, pente, humidité, roche, saison) et une palette unique ; variantes par hachage de
  la position (pas de RNG de simulation) ; autotiling des transitions.
- ISO-2 **sprites** : humains 16×24 animés par activité et direction ; faune : le troupeau
  dessiné en N bêtes placées par hachage autour du centre (N lié à l'effectif ; dessin, pas
  simulation) ; structures.
- ISO-3 **zoom à paliers** : vue de dessus actuelle pour les grandes échelles (le
  continent), isométrique sous un seuil ; transition à soigner (reproche fait à Songs of
  Syx). Paliers entiers ×1 ×2 ×4 pour garder le pixel net.
- ISO-4 **lumière et temps** : jour/nuit (teinte de palette), saisons, météo existante.
- ISO-5 **la loupe** : suivre un humain à 1:1, reconstitution de l'heure (voie A), mode
  local ralenti (voie B).

## 6. Idées soumises (à trier avec l'utilisateur)
Compréhension
- **« Pourquoi ? » partout** : chaque chiffre affiché s'ouvre sur ce qui le fait (la pile de
  motivations existe déjà ; l'étendre aux besoins, à la mort, à l'invention).
- **Légendes** à la Dwarf Fortress : l'histoire du monde en hypertexte (personnes, clans,
  lieux, inventions), alimentée par la Chronique.
- **Fil de l'invention** : pour une tech, la chaîne de contexte réunie, qui l'a eue, où, et
  comment elle s'est diffusée sur la carte (overlay animé).
- **Comparer des mondes** : deux seeds côte à côte au même âge (le banc à 4 seeds rendu
  visible) — montre que l'émergence n'est pas scriptée.
- **Doc vivante** (DOC-4) et **bacs à sable** (DOC-3) : le vrai code, pas un schéma.
Accessibilité
- Palettes sûres pour les daltoniens (biomes et clans), contraste, taille de texte réglable,
  navigation clavier, mouvement réduit (`prefers-reduced-motion`), alternative texte de la
  carte (la Chronique comme récit lisible seul), mobile en lecture seule.
Intérêt
- **Notifications d'événements rares** (premier feu, schisme, famine) avec saut caméra.
- **Retour en arrière** une fois la persistance faite (SRV-2) : rejouer un moment (le
  déterminisme le permet).
- **Portrait procédural** (BRIEF §7.2), **arbre généalogique** navigable.
- **Bande sonore procédurale** discrète (vent, pluie, feu) liée à la météo simulée.

## 7. Questions à l'utilisateur
1. « Toutes les simulations en cours » : les mondes vivants servis (aujourd'hui un seul),
   ou aussi les bancs (Pi, runs longues) avec leur avancement ?
2. Style : passer `style-visuel` maintenant (même pour l'accueil épuré), ou une maquette
   fonctionnelle grise d'abord, le style ensuite ?
3. Documentation : source de vérité = un fichier de modèles dédié (`CODE.md` y renverrait),
   ou extraction depuis le code (doc-commentaires balisés) ?
4. Zoom 1:1 : accepter que les actes vus de près soient une **reconstitution** de l'heure
   simulée (et l'afficher comme telle) ?
5. Public : le site est-il public (portfolio) ou privé ? Cela décide de la sécurité
   (miracles), de l'hébergement des pages et du ton de la documentation.

## 8. Ce que j'ai pu manquer
- Le coût réel d'un client isométrique en WASM sur une machine modeste : rien n'est mesuré.
- Le prix de chaque extension du protocole pour la session sim (cible, chemin, biomasse).
- Que la documentation la plus juste soit peut-être `CODE.md` §2 déjà existant, rendu
  autrement, plutôt qu'un nouveau fichier.

## 9. Débat (contradicteur, pré-mortem, 2026-11-18)
1. **Zoom 1:1 : l'état sous l'heure existe, il est jeté** — *accepté, vérifié.*
   `follow_route` / `walk_budgeted` (`sim.rs:2350-2411`) avancent par pas de 8 tuiles
   (16 m, soit ~14 s de marche à 4 km/h ; le contradicteur écrit 7,2 min, faux, mais la
   conclusion tient mieux encore) ; chaque pas ne dépend que de la position, de la cible, des
   étapes A* et de `worldgen().elevation` (pure). **Voie D** : avec la cible et les étapes de
   route sur le fil, le client **rejoue la vraie marche** avec le code de la sim. Seuls les
   gestes (cueillir, chasser) restent dessinés et marqués comme tels. Remplace A pour la
   marche.
2. **L'observateur voit des blocs de 4 h** (`PUBLISH_HZ` 5 contre 20 ticks/s) — *accepté.*
   L'interpolation droite traverse l'eau. Écrit dans CONTEXTE.md ; à mesurer avant de
   dessiner plus fin.
3. **Le procédural tiré du seul worldgen ment** (forêt brûlée qui reste verte) — *accepté.*
   Un champ grossier par chunk (biomasse, brûlé, neige plus tard) doit être sur le fil
   **avant** ISO-1.
4. **L'isométrique en direct ne montre que des sauts** — *accepté.* ISO-0 se fait en mode
   local (sim dans l'onglet, vitesse réglable). En direct, le zoom fin n'a de sens qu'avec
   la voie D et un monde plus lent.
5. **ISO-0 mal posé** — *accepté.* Mémoire de cuisson calculée (~8 Mo par chunk 64×64 en
   losange 32×16, à mesurer) → unités de 16×16 tuiles ; humidité interpolée côté client
   (biome dessiné ≠ biome simulé à la tuile près) ; exagération verticale à décider ;
   seuil à reposer avec vue type (N humains, M troupeaux, zoom) et machine cible.
   WebGL2 brut contre `wgpu` du BRIEF : décision à écrire, pas à glisser.
6. **DOC dérivera** — *accepté.* Pas de `modeles.ron` tenu par la session web. La doc rend
   ce qui existe (`CODE.md` §2, `CONTEXTE.md`) avec un drapeau « branché / ombre » lu dans le
   code. Problème ouvert : `docs/domaines/` est local ; une doc publique ne peut pas en
   dépendre telle quelle (question 5).
7. **Annuaire surdimensionné, « âge du monde » faux** sans persistance — *accepté.*
   ACC = `/api/status` + page d'un monde ; l'annuaire après SRV-2.
8. **Dépendance à la file sim non comptée** ; « retour en arrière » contredit le
   déterminisme non portable — *accepté.* Une seule demande de protocole groupée et
   versionnée (`docs/domaines/interface/PROTOCOLE.md`, à écrire) ; un rejeu dans le
   navigateur s'affiche comme une branche, pas comme le passé.

## 10. Plan révisé
1. **STY** — le style (maquettes de l'accueil et de la vue épurée).
2. **ACC** — `/api/status` et l'accueil d'un monde (plusieurs mondes : après SRV-2).
3. **OBS** — vue d'observation épurée (public / debug séparés), liens profonds ; sans
   inspection en direct tant que SRV-1b n'est pas fait.
4. **PROTOCOLE** — une demande groupée à la session sim : cible et étapes de route (voie D),
   champ par chunk (biomasse, brûlé), inspection et Chronique (SRV-1b).
5. **ISO-0** en mode local : banc de rendu (`client_render` étendu) avec prédictions écrites,
   vue type et machine fixées.
6. **ISO-1 à ISO-5** selon ISO-0 ; la loupe (voie D) en dernier.
7. **DOC** — rendu des fichiers existants avec drapeau branché/ombre ; bacs à sable seulement
   sur des modèles branchés.

## 11. Plan de chantier (2026-11-18, après le retour sur le style)
Chaque chantier commence par une **revue d'entrée** avec l'utilisateur : ce qu'il contient,
ce que la sim a changé depuis, faut-il l'approfondir. Le contenu ci-dessous est la
proposition de départ, pas un engagement.

| # | Code | Contenu de départ | Dépend de |
|---|---|---|---|
| 1 | **STY** | Une piste D : le fini de A (sombre, net, moderne) et l'identité de B (police pixel aux titres, palette commune avec les sprites, icônes pixel, portraits). Maquettes : accueil, une fiche de modèle, la vue d'observation. `STYLE.md` et jetons CSS à un seul endroit. | — |
| 2 | **SITE** | Squelette servi par `cairn-server` : `/` accueil, `/monde`, `/doc` ; une feuille de style commune ; navigation. | STY |
| 3 | **ACC** | `/api/status` ; l'accueil d'un monde ; les bancs de la Pi (lecture `ssh pi` des fichiers d'état). | SITE, P4 |
| 4 | **DOC-1** | Le **graphe des modèles** : domaines reliés par leurs flux (ce que l'un écrit, l'autre le lit), tiré de la table « ce qu'exécute un tick » (`CODE.md` §2). | SITE |
| 5 | **DOC-2** | **Ouvrir un modèle** : ses sous-modèles et fonctions essentielles, entrées, sorties, cadence, ce qu'il ne modélise pas ; drapeau branché / ombre. | DOC-1 |
| 6 | **DOC-3** | **Comment un humain choisit** : l'utility AI (`brain.rs`) expliquée, puis la pile de motivations d'un humain réel du monde en cours. | DOC-2, OBS-2 pour le direct |
| 7 | **DOC-4** | **Arbre des techniques** (`assets/techs.ron` : prérequis de techs, d'exposition, d'environnement, pression) ; pour le monde en cours : qui l'a trouvée, où, quand, dans quel contexte (Chronique), diffusion, oubli. | DOC-1, OBS-2 |
| 8 | **OBS-1** | Vue d'observation épurée : public et debug séparés, liens profonds. | STY |
| 9 | **OBS-2** | Inspection et Chronique en direct (`inspect_agent`, `chronicle_tail` sur le fil). | variante `ClientMsg` (sim) |
| 10 | **JEU** | Jouable : Foi et gestes divins sur le fil, retour du monde. À trancher en revue : qui joue sur un monde partagé et public (un dieu par monde, un monde par joueur, des mondes « bac à sable » locaux). | OBS-2 |
| 11 | **ISO-0** | Prototype isométrique **en mode local**, pentes lissées (pas de gradins), résolution réelle ; banc de rendu avec prédictions. Décide canvas 2D ou WebGL2. | STY |
| 12 | **ISO-1…4** | Décor procédural (avec P2), sprites, paliers de zoom, lumière et saisons. | ISO-0, P2 |
| 13 | **LOUPE** | Suivre un humain à 1:1, marche rejouée (P1), gestes dessinés et marqués. | ISO, P1 |
| — | **DOC-5** | Bacs à sable : le vrai code d'un modèle branché, curseurs. | DOC-2 |

## 12. Contre-lecture du travail de nuit (contradicteur, 2026-11-19)
1. **L'inspection change le monde servi** — *accepté, vérifié* (`world.rs:362-397`,
   `ecology.rs:100-105`, `gathering.rs`). Demandé à la sim (PROTOCOLE P5) ; décision de
   garder ou couper l'inspection en direct posée à l'utilisateur.
2. **Chiffres faux ou ambigus dans la doc publique** — *accepté, corrigé* : saisons
   (±18 °C au pôle, nul à l'équateur), météo (6 % par jour, pas « quelques jours par an »),
   40 % au centre seulement, feu de 80 m de rayon au plus, cône d'odeur de 90°. Le test ne
   lit que les constantes déclarées, pas la prose : la proposition de lier chaque nombre de
   la prose à sa constante est retenue pour plus tard (pas faite).
3. **File d'inspections non bornée** — *accepté, corrigé* : 8 demandes au plus, 503 au-delà
   (vérifié : rafale de 30, 8 servies). Pas encore de cache ni de budget par pas.
4. **JSON invalide sur NaN** — *accepté, corrigé* : `json_num` écrit `null` (test) ;
   `?id=` illisible → 400 (vérifié).
5. **Contenu brut de la Pi relayé** — *en partie* : ssh borné (`ServerAliveInterval`) ;
   la liste blanche des champs reste à faire avant toute mise en ligne publique (le serveur
   public n'aura pas `CAIRN_BANCS`).
6. **« 12 km » présenté comme mesuré** — *accepté* : reformulé (observé à 1 km, déduit
   pour la vitesse). Le rejeu de la marche (LOUPE) rejoue le **calcul** de la sim (voie D,
   pas inventé), mais seulement après P1.
7. **Faits contradictoires** — *corrigé* (« aucun point d'état HTTP »). La cadence de
   8 ticks/s pour 20 reste attribuée par hypothèse (signal transmis à la sim).
8. **Territoire** — vérifié : `git diff main...web -- crates/sim crates/protocol` est vide.
