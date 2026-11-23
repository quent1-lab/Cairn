# Plan de phases : la contribution de la session web (2026-11-23, soir)

Demandé par la session sim (cadrage §24) pour `docs/PLAN.md`. Rien n'est construit : ce
fichier ne contient que des choix proposés, des critères écrits avant et des estimations.
Les chiffres de l'existant viennent du code de `web` rebasé sur `1e72c26` (`wc -l`, `grep`).
Les durées sont **estimées**, pas mesurées.

Ordre proposé pour la session web, une fois le plan validé :
1. retrait du mode local (§3), avant que J0 ne déplace des composants ;
2. maquette de la plateforme (étape c, §2), avec `cadrage` et `STYLE.md` ;
3. types de J1, écrits avec la session sim à l'étape (d) (§1.5) ;
4. J1 et les pages qui le montrent (§1, §2) ;
5. la 3D : une mesure courte sur la maquette tout de suite, le portage dans le client avec
   J2 (§4).

---

## 1. J1 : le bac à sable de la technique

### 1.1 Ce qu'il doit établir
Une physique naïve des matériaux, des gestes qui suivent des lois et des besoins du corps
(cadrage D.2, I.2) produisent-ils des découvertes **ni nulles, ni absurdes, ni toujours les
mêmes** ? J1 ne cherche pas un rythme : le monde peut inventer plus vite que la Terre (D.5).

### 1.2 Périmètre minimal
- **Hors du monde.** Une crate neuve (nom à fixer en (d), par exemple `crates/labo`), qui ne
  dépend que de `cairn-core` (graine, tirage déterministe). Elle ne touche pas `crates/sim`.
  Elle tourne **en natif**, comme un banc (`cargo run --release -p … --example j1`), et écrit
  son journal au format de F.4. Le serveur ne la fait pas tourner : il **sert ses sorties**
  sur la plateforme. Le temps de calcul attendu est de l'ordre de la seconde par graine ;
  une run passe sur la VM, sous `~/CHARGE_LOURDE` pour la compilation seulement.
- **Une bande** de 25 humains (médiane des bandes résidentielles : 27, Marlowe 2005, §18.2),
  sans démographie : ni naissance, ni mort, ni perte d'un savoir par la mort. La perte vient
  à J3.
- **Un milieu réduit à ce qu'il offre** : les matériaux présents, chacun avec une abondance,
  et des feux naturels à une fréquence donnée (D.4, B.7). Pas de terrain, pas de marche.
- **5 à 10 matériaux à propriétés**, tirés dans des fourchettes sourcées : silex ou roche à
  fracture conchoïdale, galet dur, bois vert, bois sec, os, peau, fibre végétale, argile,
  résine, ocre. Les valeurs sont des grandeurs physiques (dureté, mode de fracture,
  plasticité humide, température de transformation, pouvoir calorifique, imperméabilité,
  résistance d'une fibre).
- **5 gestes qui suivent des lois** : frapper, frotter, chauffer, mouiller ou sécher, lier
  (tresser, ligaturer). Un geste transforme un objet selon ses propriétés. Aucun résultat
  n'est écrit d'avance.
- **Des besoins du corps** comme seuls juges de l'usage (I.2) : couper, percer, porter, se
  chauffer, frapper (abattre, briser), se couvrir. Chaque besoin a une **mesure de
  performance** tirée des propriétés (un tranchant, c'est un bord dur et fin ; porter, c'est
  un volume, une étanchéité et une masse). Ce n'est pas une liste d'objets : aucun nom
  d'objet n'existe dans le modèle.
- **Des essais qui peuvent échouer, retenus comme croyances** (IMAGINAIRE §2.1) : une
  affirmation sur une propriété ou un effet, une confiance, une origine (essai propre, vu
  chez un autre, raconté). Une croyance peut être fausse et se transmettre.
- **Le temps** : chaque humain dispose d'heures libres par jour, qui sont une **entrée** en
  fourchette (à sourcer : temps hors subsistance des chasseurs-cueilleurs). Le banc tourne
  aux deux bouts.
- **Deux états de départ** : (i) **nu**, sans aucun savoir technique, pour voir si l'ordre
  des découvertes ressemble à celui de la préhistoire ; (ii) le **bagage du Paléolithique
  moyen** (D.3 : outils taillés, vêtements simples, pour certaines bandes l'entretien d'un
  feu trouvé). Le minimum est (i) ; (ii) suit si (i) passe.
- **Trois milieux** : forêt tempérée, steppe froide, côte. Ils ne diffèrent que par les
  matériaux et leur abondance.
- **Horizon** : 25 ans (une génération), journal tenu chaque jour simulé.

### 1.3 Ce qu'on mesure
- **Une découverte** : la première fois qu'un humain de la bande obtient, par un essai, un
  objet ou un état qui améliore la performance d'un besoin au-delà du meilleur connu, et la
  retient avec une confiance d'au moins 0,5.
- **Sa signature** : le besoin servi, les matériaux et la suite de gestes. Elle sert à
  comparer, jamais à nommer.
- **Un chemin** : la suite ordonnée des trois premières signatures d'une run.
- **Le classeur de l'observateur**, écrit et figé **avant le code du modèle**, par la
  session web avec le sourceur, relu par le contradicteur. Il range chaque signature en
  quatre classes :
  - **A1**, attestée au Paléolithique moyen ou avant (éclat tranchant, outil façonné,
    épieu, emmanchement au brai, raclette à peaux, cordelette, ocre broyée, stockage de
    moelle, §18.2) ;
  - **A2**, attestée plus tard dans la préhistoire (aiguille, propulsion, poterie) ;
  - **P**, plausible mais périssable, donc rarement conservée (contenant en écorce, sac
    en peau, natte) ;
  - **X**, absurde : le résultat contredit la physique réelle du matériau.
  Ce classeur vit dans le banc. **Le modèle ne le lit jamais** : sinon les recettes
  reviendraient par la mesure.

### 1.4 Critères, écrits avant (à valider par l'utilisateur au plan)
Contexte du verdict : 8 graines par milieu (au moins 4, règle 7), 3 milieux, départ nu,
heures libres aux deux bouts de leur fourchette. Un critère ne compte que s'il tient aux
deux bouts.

| # | Critère | Seuil | Ce que le critère écarte |
|---|---|---|---|
| C1 | Pas rien | au moins 3 découvertes en 25 ans, sur au moins 6 graines sur 8 dans chaque milieu | un système qui ne produit rien |
| C2 | Pas d'explosion | au plus 60 signatures distinctes en 25 ans pour une graine (ordre de grandeur : la liste de Bordes pour le Paléolithique inférieur et moyen compte 63 types, **à vérifier par le sourceur**) | un système qui produit n'importe quoi en masse |
| C3 | Pas une recette | au moins 2 chemins distincts sur 8 graines dans chaque milieu | un arbre caché sous un autre nom |
| C4 | Le milieu compte | le chemin le plus fréquent diffère dans au moins 2 milieux sur 3 | une technique insensible à ce que le milieu offre |
| C5 | Plausible | A1 + A2 + P ≥ 90 % des découvertes ; A1 + A2 ≥ 50 % | l'absurde, et un modèle qui n'invente que du périssable |
| C6 | Rien d'absurde par construction | X = 0 sur toutes les runs ; une seule absurdité est un bug, cherché avant toute autre lecture | une loi de geste fausse |
| C7 | Contre-épreuve des noms | renommer tous les matériaux ne change aucune run au bit près | un nom lu dans le code |
| C8 | Contre-épreuve des propriétés | rendre le silex non conchoïdal fait disparaître les tranchants de silex dans 8 graines sur 8, et le chemin change dans au moins la moitié des graines | une découverte qui ne dépend pas des propriétés |

**Réserve sur C2** (relecture de la session sim, 2026-11-23) : la typologie de Bordes couvre des
centaines de milliers d'années et des milliers de sites ; une bande de 25 humains sur 25 ans n'est
pas dans le même régime (règle 11 A2). Le seuil de 60 n'est donc qu'un garde-fou sans référence.
Pour le remplacer, deux voies : (a) un nombre de signatures par humain-année, à sourcer (par
exemple l'inventaire des types d'objets d'une bande ethnographique, rapporté à son effectif) ;
(b) un seuil tiré de la seule distribution des runs, en jugeant la forme de la courbe des
découvertes plutôt que leur nombre : elle sature si le système est borné par la physique des
matériaux, elle croît sans fin s'il combine sans contrainte. Le choix revient à l'utilisateur.

**Prédictions** (écrites avant) : C1 à C7 tenus ; le premier pas est presque toujours un
tranchant par percussion (A1) ; la fourchette des heures libres déplace le nombre de
découvertes d'un facteur 2 à 3 sans changer les chemins. Je prédis aussi des croyances
fausses (10 à 40 % des croyances retenues), sans en faire un critère : rien ne la source.

**Ce qui réfuterait J1 tel qu'il est conçu** : C1 ou C2 manqué aux deux bouts (le système
est vide ou explose) ; C3 ou C4 manqué (une recette ou un milieu sans effet) ; C5 manqué de
plus de 20 points ; C7 ou C8 manqué. Dans ces cas, on écrit pourquoi et on retourne au
cadrage. On ne règle pas une constante pour passer le seuil (règle 10).

### 1.5 Les types dont J1 a besoin (à écrire ensemble à l'étape d)
Ces types sont **partagés** avec le monde à J3 : ils ne se fixent pas seuls (I.1, question 1).
- **Matériau** : ses propriétés physiques, avec leur unité et leur fourchette. Il recoupe
  les ressources de B.5.
- **Objet** : un ou plusieurs matériaux, une forme naïve (arête, pointe, creux, longueur,
  masse), un état (humide, sec, chauffé, durci).
- **Geste** : une transformation qui suit une loi des propriétés, et un niveau de maîtrise
  propre à l'humain (D.3 : un savoir a des niveaux).
- **Besoin du corps** : la mesure de performance d'un usage (couper, percer, porter, se
  chauffer, frapper, se couvrir). Il recoupe la physiologie de C.2 (se chauffer, c'est le
  froid du corps).
- **Croyance** : sujet (matériau, objet, geste), affirmation, confiance, origine (C.2,
  IMAGINAIRE §2.1).
- **Essai** : qui, quel geste, sur quoi, quel résultat observé. L'observation est bruitée,
  d'où les croyances fausses.
- **Transmission** : voir faire, être montré, entendre raconter (IMAGINAIRE §2.8). C'est la
  frontière avec le canal social de la perception (§15.2).
- **Feu** : un état du milieu (trouvé, entretenu) et un savoir à niveaux (D.4).
- **Événement du journal** : le format de F.4, commun à J0 et J1.

---

## 2. La plateforme minimale pour J0 et J1

### 2.1 Ce qu'elle montre
- **J0, le coût ventilé par modèle** : pour chaque scène du témoin T0 (scène de référence,
  même scène à 1 024 chunks), le coût d'un pas par modèle (µs), rapporté à son unité
  (humain-heure, km²-heure), avec le commit et la machine. Une barre empilée par commit
  permet de voir qu'une découpe ne coûte rien.
- **J0, le témoin** : pour chaque graine, l'empreinte journalière est-elle identique au bit
  près ? Le verdict est vert ou rouge, avec le premier jour qui diverge s'il y en a un.
- **Le journal statistique (F.4)** : la liste des événements (chantier, banc lancé ou fini,
  test, décision), filtrée par type, chantier ou commit ; les séries en courbes (coût d'un
  tick par modèle, puis populations à J3).
- **J1** : une page par run (milieu, graines, état de départ, heures libres) ; la frise des
  chemins, une ligne par graine ; le tableau des découvertes avec leur classe ; les huit
  critères avec seuil, valeur et verdict ; le détail d'une découverte (l'essai, la croyance,
  qui, quand, et qui l'a apprise ensuite).
- **La carte des modèles** : celle de la documentation (`modeles.json`) devient la source de
  la carte des frontières tracées par J0. Le test `doc_modeles.rs` garde le lien avec le
  code.
- **La file de décisions** de F.3 n'est pas dans le minimum. Au départ, la plateforme
  montre les questions ouvertes ; on y répond encore dans la conversation.

### 2.2 Ce qu'on garde du site actuel
- **Gardé** : les jetons, les polices, les icônes et `STYLE.md` ; l'accueil ;
  l'observateur du monde (`/monde/?live=1`) tel quel jusqu'à la 3D ; la documentation et son
  test ; les API `/api/status`, `/api/humain` et `/api/chronique`.
- **Transformé** : `/api/bancs` (l'état des bancs longs de la Pi) devient une vue du
  journal.
- **Retiré plus tard** : l'arbre des 8 techniques (`techs.rs`, `/api/techniques`, TEC,
  DOC-4), remplacé par J1 puis par la technique du monde à J3.

### 2.3 Une donnée à décider en (d)
Le journal et les sorties de J0 et J1 passent aujourd'hui par du JSON non typé : un champ
renommé ne casse aucune compilation. Je propose des structures communes (dans `protocol`,
ou dans une petite crate du journal), lues par le serveur et écrites par les bancs.

---

## 3. Retrait du mode local

### 3.1 Ce qui part
- `crates/client/src/lib.rs` : la structure `App` et ses ≈ 1 400 lignes de méthodes (faire
  tourner le `Sim`, gestes divins, placement d'une bande, panneaux, pyramide, graphique de
  population), `build_sim`, `ArmedMiracle`. Il reste ≈ 400 à 600 lignes d'outils communs (couleurs,
  noms, accès au DOM), à ranger dans un petit module.
- `crates/client/src/iso_view.rs` : le bloc `impl App` (≈ 85 lignes), qui construit la scène
  en lisant l'ECS.
- Le point d'entrée : `/monde/` ouvre l'observateur sans `?live=1`. Les accroches de
  capture du mode local (`?ticks`, `?select`, `?static`, `?tuile`) partent ou passent à
  l'observateur.
- `crates/client/index.html` : les panneaux du mode local (gestes divins, placement,
  clans, pyramide).
- `examples/cout_local.rs`.

Au total, ≈ 1 600 lignes sur les 8 478 du client.

### 3.2 Ce qui casse
- **Les gestes divins n'ont plus d'interface** : le mode local était le seul à les offrir,
  et le serveur n'a pas d'API d'intervention. La divinité vient après tout le reste (H.8) :
  c'est accepté, mais je le nomme.
- **Plus de monde sans serveur** : une démonstration demande le serveur (et le tunnel ou
  Tailscale, à distance).
- Les captures sans navigateur passent par les exemples natifs (`preview`,
  `client_render`), qui gardent `cairn-sim` en dépendance de développement.

### 3.3 Ce que ça libère pour J0
Le client WASM garde la crate `cairn-sim`, mais n'en lit plus que des énumérations
(`Activity`, `Sex`, `Species`, `StructureKind`, `TaskKind`, `WeatherKind`…), des fonctions
pures (`walk_hour`, `sun_elevation_deg`, `baseline_biomass`) et des constantes.
- **Plus lus par le client** : `Sim::new`, `step`, `invoke`, `scenario::{find_home,
  populate, drop_band}`, et les composants de l'ECS `AgentId`, `Position`, `Demographics`,
  `Behavior`, `ClanMembership`, `Kinship`, `Memory`, `Skills`, `Knowledge`, `Traits`,
  `Physiology`, `Exposures`, `FaunaId`, `Herd`, `HerdState`, `Pack`.
- **Qui lit encore l'intérieur de `sim`** : `protocol` (`WorldSnapshot::from_sim`) et le
  serveur (`inspect.rs` lit `Memory`, `Knowledge`, `Physiology`, `Exposures` ; `status.rs`,
  `techs.rs`, la scène). Ce sont deux endroits, du côté de la sim. Un composant déplacé par
  J0 ne se corrige plus qu'à ces deux endroits. `Traits` n'est plus lu par personne hors de
  `sim`.
- Restent à garder au bit près pour la loupe (P10) : `walk_hour` et `WALK_TILES_PER_TICK`.

### 3.4 Durée et vérification
Une demi-session à une session : retrait (1 h), point d'entrée et accroches (1 h), un build
WASM sous `~/CHARGE_LOURDE`, une vérification dans Chromium (`~/outils`) sur le port 8090.
**Prédiction** : le WASM passe de 2,44 Mo à 1,2-1,8 Mo, la simulation n'étant plus liée.
Si la taille reste au-dessus de 2,2 Mo, la simulation est encore liée par un autre chemin :
on cherche lequel avant de conclure.

---

## 4. La 3D

### 4.1 Ce qui reste à faire
L'essai E3D a laissé une page autonome en WebGL2 (`maquettes/e3d*.html`, ≈ 1 700 lignes),
jugée bonne par l'utilisateur. Le seuil n'est pas tenu en pixel ×1 sur le grand écran, en vue
moyenne et à la loupe : le pire 5 % est à 28-42 ms pour un seuil de 25 ms. Il reste :
1. **3D-a, le coût au pixel ×1.** Rendre les deux critères de niveau de détail relatifs au
   pixel (une maille fait au plus 8 pixels ; un arbre fait au moins 14 à 16 pixels avant de
   passer à la texture des houppiers), puis faire mesurer par l'utilisateur sur le grand
   écran. Le seuil est celui de E3D (médiane ≥ 55 images/s, pire 5 % < 25 ms aux trois vues).
   **Prédiction** : les triangles en vue moyenne passent de 2,1 M à moins de 0,8 M, les
   objets dessinés de 760 k à moins de 250 k, et le seuil est tenu. Si le seuil n'est pas
   tenu, la vue moyenne garde le pixel ×2 sur le grand écran. Coût : une demi-session, sur la
   maquette seulement, sans toucher au client.
2. **Le portage dans le client**, à décider en (d) : WebGL2 piloté depuis Rust par
   `web-sys` (aucune crate nouvelle) ou moteur de rendu en JavaScript nourri par le WASM. Le
   terrain s'engendre par blocs depuis `worldgen`, à la demande, au lieu d'une région
   exportée.
3. **Ce que la vue 2D fait et que la 3D ne fait pas encore** : humains et bêtes sur huit
   directions, animés et interpolés par tick ; le clic sur un humain ; la loupe et son
   rejeu ; la lumière du soleil simulé (ISO-4) ; le feu et la météo ; les constructions
   orientées dans le monde (F.1) ; la mini-carte.
4. **Les volumes** (falaises, surplombs, grottes ; G.11) : le moteur doit accepter autre
   chose qu'une carte des hauteurs. Le générateur est à la session sim.
5. **La vue orbitale** (F.1), qui n'existe que sur le globe.

Estimation du portage (2 à 5) : 2 000 à 3 000 lignes, plusieurs sessions. Chaque pas
demande une mesure de l'utilisateur, car la VM n'a pas de carte graphique.

### 4.2 Où la placer
- **3D-a dès le plan validé** : c'est court, sans risque pour le client, et cela dit si le
  rendu net tient sur le grand écran.
- **Le portage avec J2, pas avant.** J2 casse déjà tout ce qui régénère le terrain côté
  client (`iso.rs`, `iso_view.rs`, `render.rs`, `mini.rs`, `humid.rs`, `decor.rs`,
  `lumiere.rs` ; `INVENTAIRE-CLIENT.md` §3). Porter la 3D sur le plan infini, puis la
  refaire sur le globe, ferait le travail deux fois. Avec J2, on écrit une seule fois des
  vues en coordonnées du globe, orbitale comprise.
- D'ici là, l'observateur garde la vue isométrique en canvas 2D : elle marche et elle est
  validée.

---

## 5. Ce que j'ai pu manquer

- **Le biais de conservation** : l'archéologie voit la pierre et rarement le bois ou la
  fibre. Un critère « part attestée » pénaliserait un modèle qui invente juste mais
  périssable. D'où la classe P et le double seuil de C5. Le seuil de 50 % pour A1 + A2 reste
  pourtant un choix sans référence.
- **Le classeur pourrait orienter le modèle.** Même si le modèle ne le lit pas, l'écrire
  avant peut pousser à concevoir les gestes pour le remplir. Parade : le classeur est écrit
  avec le sourceur et relu par le contradicteur avant le code ; les contre-épreuves C7 et C8
  testent le modèle, pas le classeur.
- **Le temps de J1 est abstrait** : C1 et C2 dépendent des heures libres, une entrée. Si la
  fourchette n'est pas sourcée, les deux bouts ne veulent rien dire.
- **J1 est du code de simulation** tenu par la session web (§23.4) : déterminisme,
  `cairn-core`, aucune itération sur une table de hachage. Je demande une relecture de la
  crate par la session sim avant de mesurer.
- **La charge de la session web à J2** : J1, la plateforme et le portage de la 3D tombent au
  même moment si J2 arrive tôt. L'ordre de J1 et de la 3D sera à trancher selon la date de
  J2.
- **Le temps de l'utilisateur est un goulot** pour la 3D : chaque mesure de cadence passe
  par ses machines.
- **Le rejeu entre machines (I.2)** touche aussi J1 : un verdict se calcule sur une seule
  machine, et la machine se note avec le commit.
