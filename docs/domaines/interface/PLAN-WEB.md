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
- **Des besoins du corps** comme seuls juges de l'usage (I.2) : séparer une peau ou une
  chair, percer une peau, transporter de l'eau ou des graines, garder la chaleur, briser un
  os pour la moelle, se couvrir. Un besoin est **une tâche sur une matière cible**, avec un
  budget de force et de temps du corps. Il n'a pas de formule d'usage à lui. Son issue se
  calcule par **les mêmes lois que les gestes** (pression de contact contre la résistance de
  la cible, rupture, conduction de la chaleur, perméabilité, traction). On n'écrit donc pas
  « un tranchant, c'est un bord dur et fin » : un objet coupe si la loi de contact dit que la
  peau cède sous la force disponible (révisé après la contre-lecture, `docs/PLAN.md` §5.1,
  point 1). **Chaque tâche s'évalue par toutes les lois qui s'appliquent**, pas par une loi
  attachée à elle (deuxième tour, point 2) : garder la chaleur peut passer par la combustion
  (un feu entretenu) comme par la conduction (une peau sur le corps). Le budget de force par
  tâche est sourcé. Aucun nom d'objet n'existe dans le modèle.
- **Chaque loi est validée en fonction pure** contre des mesures expérimentales avant tout
  banc (axe du deuxième tour).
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
- **Trois milieux** : forêt tempérée, steppe froide, côte. Ils diffèrent par les matériaux
  et leur abondance, par le climat et par la fréquence des feux naturels. Sans le climat,
  l'épreuve d'échange (C4) serait une tautologie. Le poids d'un besoin n'est pas un
  coefficient du milieu : « garder la chaleur » naît du **déficit thermique du corps** dans
  ce climat (deuxième tour, point 6). Les feux se rencontrent selon leur **fréquence par
  biome** et **l'aire que parcourt la bande**, deux grandeurs sourcées avant le code (point 7).
- **Deux modèles nuls**, témoins permanents, figés avant la première run. Chaque run du
  modèle a ses runs nulles, sur la même graine.
  - **Le nul au hasard** (points 2 et 1 du deuxième tour) : même physique, mêmes matériaux,
    même nombre d'essais, **mêmes croyances, même rétention, même transmission** ; seul le
    choix de l'essai est tiré au hasard parmi les gestes et les objets à portée.
  - **Le nul glouton** (axe du deuxième tour) : pour chaque besoin, il essaie ce qui
    améliore tout de suite le mieux ce besoin, sans croyances ni transmission.
- **Un plan des constantes** (point 6, puis point 8 du deuxième tour) : chaque constante a
  son statut, *physique* (dureté, température de transformation…), *sourcée* (heures
  libres) ou *libre*. Les libres connues : le coût d'un essai, le bruit d'observation, le
  seuil de confiance pour retenir une croyance (0,5 dans la première version), le gain
  minimal qui fait une découverte, la probabilité de voir faire. On fait varier **un facteur
  à la fois autour du centre**, avec des bornes écrites avant : la fourchette de la source
  pour une sourcée, **×0,5 et ×2** pour une libre sans source.
- **Un balayage continu de chaque propriété** des matériaux (axe du deuxième tour) : on fait
  varier une propriété pas à pas et on suit la performance de chaque besoin. Un saut sans
  seuil physique sourcé est une porte cachée, donc une recette (règle 10 : une porte tout ou
  rien correspond à une impossibilité physique).
- **Horizon** : 25 ans (une génération), journal tenu chaque jour simulé.

### 1.3 Ce qu'on mesure
- **Une découverte** : un objet **transformé par au moins un geste**, qui fait mieux sur un
  besoin que **toute matière brute** du milieu, retenu par un humain avec une confiance au
  moins égale au seuil (point 7 : un bord quelconque vaut mieux que rien, ce n'est pas une
  découverte).
- **Sa signature** : le besoin servi, les matériaux et la suite de gestes. Deux signatures
  ne sont distinctes que si leurs performances diffèrent au-delà du **seuil de différence
  perçue** (fraction de Weber pour la force ou l'effort, **à sourcer**). Elle sert à
  comparer, jamais à nommer.
- **L'ensemble** d'une run : ses signatures distinctes. **L'ordre** : leur ordre
  d'apparition.
- **Le rapport lois / signatures** (point 1) : nombre de lois écrites dans le code, sur
  nombre de signatures distinctes observées. S'il y a à peu près autant de signatures que de
  lois, chaque loi est une recette.
- **La courbe des découvertes** S(t) en fonction des essais, sur 25 ans, et son aire.
- **Le classement à l'aveugle** (point 4). Les signatures sont anonymisées : on ne sait ni
  la run, ni la graine, ni le milieu, ni s'il s'agit du modèle ou d'un modèle nul. Deux
  classeurs indépendants les rangent : la session sim et **l'utilisateur** (décision du
  2026-11-23 ; le sourceur ne peut pas classer, son rôle exclut l'interprétation). La session web, qui écrit les lois, ne
  classe pas. L'accord se mesure (κ de Cohen). Proposition : κ ≥ 0,6 (« accord
  substantiel » dans l'échelle usuelle de Landis et Koch) ; en dessous, les signatures en
  désaccord sont rapportées à part et C6 se lit sur chaque classement séparément. Seuil et
  conduite à valider par l'utilisateur. Classes :
  - **A1**, attestée au Paléolithique moyen ou avant (§18.2) ;
  - **A2**, attestée plus tard dans la préhistoire ;
  - **P**, plausible mais périssable, donc rarement conservée ;
  - **X**, absurde : elle contredit l'un des **faits d'archéologie expérimentale** sourcés
    avant le code (point 5). Ces faits sont **coupés en deux** (deuxième tour, point 4) :
    une moitié ouverte sert à valider les lois (des tests qui échouent avant que la loi soit
    écrite, règle 6) ; l'autre moitié est **scellée chez la session sim**, qui la fait
    sourcer, et ne s'ouvre qu'à la mesure. La session web ne la lit pas : sinon les lois
    s'écriraient pour passer les faits.
  Le modèle ne lit jamais ce classement.

### 1.4 Critères (révisés après deux tours de contre-lecture, `docs/PLAN.md` §5.1)
Plus de seuil absolu sans référence. Chaque critère est une **comparaison aux modèles nuls**,
une **loi d'échelle** ou une **contre-épreuve**. Il compte s'il va **dans le même sens sur
chaque graine**, au moins 4 graines par milieu (règle 7 ; 8 prévues). Le verdict se prend au point
central du plan des constantes, les autres points étant rapportés (décision de l'utilisateur,
2026-11-27 ; règle et seuils chiffrés : `technique/chantiers/J1.md` §3.1).

**Critères qui peuvent réfuter J1**

| # | Question | Épreuve | Tient si |
|---|---|---|---|
| C1 | Pas rien | découvertes au-delà de la matière brute, en fonction du seuil de confiance | au moins une découverte dans chaque graine, à chaque point du plan. La référence est zéro. |
| C1b | Le choix de l'essai compte | aire de la courbe découvertes/essais sur 25 ans, modèle contre nul au hasard (qui garde croyances, rétention et transmission) | l'aire du modèle dépasse celle du nul au hasard, même sens sur chaque graine. Sinon les besoins ne guident rien. |
| C2 | Pas d'explosion | loi d'échelle : 10 puis 20 matériaux, les 10 de plus à **profils de propriétés distincts** (pas de doublons qu'écraserait le seuil de Weber) ; rapport S(20)/S(10) | le rapport du modèle ne dépasse pas celui **mesuré sur le nul au hasard**, même sens sur chaque graine. S(t) est rapportée. |
| C3 | Pas une recette | les chemins qui servent chaque besoin, et les lois qu'ils mettent en jeu | **au moins un besoin servi par deux chemins aux lois différentes, sur au moins 4 graines** (deuxième tour, point 2). |
| C4 | Les chemins suivent les matériaux | échange : la steppe reçoit les matériaux de la forêt et garde son climat | l'indice de Jaccard sur **toutes** les signatures est plus proche du milieu donneur que du milieu d'origine, même sens sur chaque graine. |
| C6 | Rien d'absurde | classement à l'aveugle contre la moitié **scellée** des faits | X = 0. Une absurdité est un bug de loi, cherché avant toute autre lecture. |
| C7 | Aucun nom lu | renommer tous les matériaux | aucune run ne change au bit près. Nécessaire, pas suffisant. |
| C8 | Épreuve à l'aveugle | (a) un **matériau inventé**, physiquement possible mais absent de la liste ; son issue est écrite **par la session sim, depuis la physique réelle, avant de relire la crate** ; (b) le silex rendu non conchoïdal | (a) l'usage observé suit la prédiction ; (b) les tranchants de silex disparaissent et le chemin change, même sens sur chaque graine. |
| C9 | Pas de porte cachée | balayage continu de chaque propriété | aucun saut de performance sans seuil physique sourcé. |

**Grandeurs rapportées, sans verdict**
- **La diversité**, en deux mesures séparées : la diversité des ensembles (indice de Jaccard
  moyen entre graines) et celle des ordres (τ de Kendall sur les signatures communes), contre
  les deux nuls. Une convergence (tous les chemins passent par l'éclat, comme l'Oldowayen) est
  un résultat possible, pas un échec.
- **C5, la plausibilité** : parts de A1, A2, P et X, modèle contre les deux nuls. Le rythme de
  la Terre n'est pas une cible (D.5).
- **Le modèle contre le nul glouton** : aire de la courbe, diversité, transmission. Il dit ce
  que les croyances et la transmission ajoutent à une recherche avide.
- **Le rapport lois / signatures.**
- **Les croyances fausses** : leur part, et leur persistance (combien de temps une croyance
  fausse est gardée).
- **La variance** entre graines, comparée à la variance entre milieux.
- **La transmission** : part des découvertes connues de plus d'un humain à la fin ; délai
  médian entre une découverte et son deuxième porteur.

**Prédictions** (écrites avant) : C1 tenu au seuil de confiance bas, peut-être pas au plus
haut ; C1b tenu, avec une aire 1,5 à 3 fois celle du nul au hasard ; C2 tenu (le modèle
cherche par besoin, le nul combine tout) ; C3 tenu par « garder la chaleur » (feu et
couverture) ; C4 tenu ; C8 (a) tenu ; C9 : au moins un saut trouvé à la première version,
à corriger avant toute autre lecture ; premier pas presque toujours un tranchant par
percussion ; croyances fausses entre 10 et 40 % ; variance entre milieux supérieure à la
variance entre graines ; part A1 + A2 plus haute que celle du nul au hasard.

**Ce qui réfuterait J1 tel qu'il est conçu** : C1 manqué (rien) ; C1b manqué (le choix de
l'essai ne vaut pas le hasard) ; C2 manqué (explosion au-delà du nul) ; C3 manqué (un besoin,
une loi : des recettes) ; C4 manqué ; une absurdité qui survit à la recherche de bug (C6) ;
C7, C8 ou C9 manqué. Dans ces cas, on écrit pourquoi et on retourne au cadrage. On ne règle
jamais une constante pour passer une épreuve (règle 10).

**Avant de commencer J1** (deuxième tour) : les sources ; les types, à l'étape
d'architecture, donc après J0 ; les deux nuls figés ; le plan des constantes écrit ; la
machine qui fait foi ; le seuil d'accord entre les deux classeurs et la conduite si l'accord est
faible ; les seuils restants validés par l'utilisateur. **Aucun code de J1 avant l'étape
d'architecture.**

**À sourcer avant le code** (`SOURCES.md` du domaine, une source à la fois) : les heures hors
subsistance des chasseurs-cueilleurs ; le seuil de différence perçue (fraction de Weber) ; les
fourchettes des propriétés des matériaux ; le budget de force par tâche ; l'aire parcourue par
une bande ; les feux naturels par biome. Les faits d'archéologie expérimentale sont sourcés par
la session sim (moitié scellée).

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
- **L'épreuve à l'aveugle (C8 a)** : sa prédiction est écrite par la session sim depuis la
  physique réelle (retenu au deuxième tour). Il reste qu'un seul matériau inventé est un
  seul tirage ; deux ou trois matériaux inventés diraient mieux si l'usage suit les
  propriétés.
- **Le modèle nul n'est pas unique** : tirer au hasard parmi « les gestes et les objets à
  portée » dépend de ce qu'on appelle à portée. Il faudra le définir avant la première run
  et ne plus y toucher.
- **C2 dépend du seuil de différence perçue** : un seuil trop fin multiplie les signatures,
  un seuil trop large les écrase. Il tourne lui aussi à ses deux bouts.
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
