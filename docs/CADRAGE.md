# Cairn — refaire le cadrage (2026-11-22)

Point demandé par l'utilisateur le 2026-11-22 : la simulation avance lentement, sans
doute par manque de méthode, d'objectifs clairs et d'une bonne façon de mesurer. On
revient à la base avant de toucher à quoi que ce soit. Ce fichier contient trois choses :

1. **la demande**, remise en ordre (§1) ;
2. **un premier audit** de la structure, du code, des règles et de la documentation (§2) ;
3. **mon avis** sur les propositions, ce qui me semble oublié, et les décisions qui
   reviennent à l'utilisateur (§3 à §5).

Rien n'est encore décidé. Les chiffres de l'audit ont été relevés sur la branche `web`
(`9a00b44`), le 2026-11-22.

---

## 1. La demande

### 1.1 Le constat
- La simulation **traîne**. Causes supposées : un manque de méthode, d'objectifs
  clairs, et une mauvaise façon de travailler sur les bancs et les calculs.
- L'utilisateur commence à **s'y perdre** : trop de chantiers, on ne voit plus leur
  ordre ni comment ils se touchent.
- **L'innovation technique**, qui est le cœur du projet, a été délaissée. Pas oubliée :
  d'autres choses passaient avant. Il faut que les deux avancent ensemble, et que la
  technique progresse en même temps que le reste du monde.

### 1.2 Ce qu'il faut revoir
| Thème | Question |
|---|---|
| Objectifs | Où on va à long terme, ce qu'on vise à court terme |
| Cadrage | Ce qu'on simule, comment, et jusqu'à quel niveau de détail |
| Machines | Où ça tourne (VM de dev, Pi, serveur 24/7, navigateur) |
| Rendus | Ce qu'on montre, et à qui |
| Suivi | Qui a fait quoi, ce qui reste à faire, chantiers, ordre, interactions |
| Méthode | Comment on avance sans finir en « petits bouts par-ci par-là » |

### 1.3 Les propositions de l'utilisateur
1. **Un audit** : structure, architecture, code (ce qui est propre, ce qui est
   brouillon, où ça dérive), règles et documentation, et comment garder une structure
   qui supporte bien les améliorations.
2. **Un monde fini.** Aujourd'hui le monde est infini et rien ne peut se borner, ce qui
   n'a pas de sens : on simule un monde, il doit donc avoir un terrain fini et des
   ressources finies. On pose un **nouveau monde** de dimension fixe, avec ses biomes et
   ses quantités. Il n'est **pas** la Terre, mais il s'en inspire pour avoir des valeurs
   cohérentes.
3. **Une table de conversion Terre → notre monde**, pour chaque unité et chaque
   comportement : taille de la planète, nombre de personnes, consommation, gravité, etc.
   Elle sert à vérifier que la simulation se comporte comme la Terre, ses humains et
   ses sociétés.
4. Ensuite seulement, **reprendre l'existant** : ce qu'il faut modifier, améliorer ou
   ajouter pour que chaque modèle soit optimisé, réaliste et utile.
5. **Une interface web de suivi**, plus détaillée que la carte actuelle : ce qui est
   fait, ce qui reste à faire, chaque modèle, les améliorations prévues, les dates, les
   chantiers et la façon de travailler. Le but est de **comprendre les chantiers, leur
   ordre et leurs interactions**.
6. **Des bacs à sable** pour tester les modèles : un ajout s'essaie sur beaucoup de
   variantes (d'humain, d'environnement, de comportement, de contrainte), sous forme de
   **cas d'utilisation**. On vérifie que, dans chaque cas, le modèle fait ce qu'il doit
   faire, **sans rien scripter** : tout reste émergent.
7. **Remettre l'innovation au centre**, et la construire avec le reste plutôt
   qu'après.

---

## 2. Audit

### 2.1 L'état en chiffres

| Grandeur | Valeur | Remarque |
|---|---|---|
| Durée du projet | 2026-07-14 → 2026-11-22 (4 mois) | |
| Commits | 919 | `docs` ≈ 453, `feat` ≈ 289, `fix` ≈ 78 |
| Code source (`crates/*/src`) | 44 000 lignes | sans les exemples |
| Fichiers `.rs` (exemples et bancs compris) | 2,5 Mo | |
| Documentation | **≈ 1,9 Mo** | `docs/*.md` 0,5 Mo, `docs/domaines/` 1,4 Mo (111 fichiers) |
| Plus gros fichiers de chantier | MAR 159 Ko, FRD 115 Ko, CAP 99 Ko, CHA-5 92 Ko, SOM 77 Ko | chacun plus gros que `sim.rs` |
| Plus gros modules | `sim.rs` 6 170 lignes, `fauna.rs` 4 426, `social.rs` 2 294 | |
| `Sim::step` | **786 lignes** (l. 1108-1894) | tout l'ordonnancement du tick, écrit à la main |
| Constantes numériques (`const …: f32/f64`) | ≈ 356 | registre des hypothèses à part, dans `CODE.md` §7 |
| Tests | ≈ 505 | des rouges connus sur `main` (curieux, chasse) |
| Bancs | 23 exemples `sim`, 17 `client`, 2 `worldgen` | chacun avec ses arguments et son format de sortie |
| Techniques dans l'arbre | **8** (`assets/techs.ron`) | feu → bronze |
| Chantiers du domaine `technique` | **0** | `tech.rs` modifié 8 jours en 4 mois |
| Population de la scène de référence | 40 à 60 humains | BRIEF : 1 000 à 5 000 |
| Coût d'un tick (client, mode local) | 80 à 230 ms | ≈ 50 humains et ≈ 30 000 bêtes |
| Banc d'acceptation 5 ans × 8 runs | ≈ 2 h | |

### 2.2 Ce qui est bien fait
- **Le déterminisme** : `hecs`, `BTreeMap`, RNG dérivé de la seed, rejeu au bit près
  (P10). C'est rare et précieux, il faut le garder dans toute refonte.
- **La génération du monde** est pure, physique, en étapes (altitude → température →
  vent → humidité → hydrologie → biomes → géologie). Elle tient la phase 1.
- **Le découpage en crates** : `core`, `worldgen`, `sim`, `protocol`, `server`, `client`.
  Les frontières sont saines, et le serveur et le client ne touchent pas à la
  simulation.
- **La méthode de mesure** : prédire avant, quatre seeds, deux compteurs indépendants,
  régime affiché, porte avant chantier. Ces règles viennent d'erreurs réelles et elles
  ont évité beaucoup de fausses conclusions.
- **Les sources** : les chiffres réels sont notés avec leur unité, leur population et
  leur lien (`SOURCES.md`). C'est la base dont la table de conversion aura besoin.
- **Des modèles en fonction pure** commencent à apparaître (`circadian.rs`,
  `thermal.rs`, `layers.rs`) : on peut les tester seuls, sans monter un monde. C'est la
  bonne direction (voir §3.4).
- **Le client** : rendu isométrique, loupe, rejeu, mesures de performance par phase.

### 2.3 Où ça dérive

**D1. La profondeur ne suit plus l'objectif.** Plusieurs sous-modèles ont atteint un
niveau de recherche : un corps thermique à 85 nœuds (JOS-3), l'horloge circadienne de
Skeldon, le modèle de Gagge, la taille des groupes d'ongulés, le vent qui porte les
odeurs. Pendant ce temps, l'innovation, qui est le cœur du BRIEF, se résume à 8
techniques tirées avec une probabilité `0,004 × curiosité × compétence × pression`.
Aucun sous-système n'a de **budget de fidélité** : rien ne dit « ce modèle n'a besoin
que de ça pour servir le reste ». Chaque modèle se creuse donc jusqu'à ce que la
littérature cède, et le projet glisse vers un simulateur de physiologie et d'écologie
paléolithiques.

**D2. Les chantiers s'ouvrent en cascade.** Chaque chantier en ouvre deux ou trois :
CHA-5 → CAP → GRP, VEN → FOU, LCH, PRE, HAB, RFH → L50 → REP ; ANO → FRD → SOM → IDH,
FHC, MBA. La règle « finir plus de chantiers qu'on n'en ouvre » est écrite mais rien ne
la fait respecter. Aucun chantier n'a de date limite ni de « défini comme fini » posé à
l'ouverture.

**D3. Le plan du BRIEF ne pilote plus.** Le BRIEF prévoit six phases avec des critères
d'acceptation. Sur le papier, on est aux phases 5 et 6 (techniques, serveur) ; en
pratique, des critères des phases 2 et 3 ne sont pas tenus (tests rouges : curieux,
chasse). Et l'ordre des chantiers (`CODE.md` §5.2, « révisé 2026-10-24 ») s'est empilé
par couches au lieu d'être refait. Le plan a été abandonné sans être révisé.

**D4. L'échelle n'a jamais été chiffrée.** Le BRIEF vise 1 000 à 5 000 humains, des
siècles simulés, et 2 vCPU. Aujourd'hui, avec 50 humains, 30 000 bêtes individuelles,
des tuiles de 2 m et un tick d'une heure, un tick coûte 80 à 230 ms. À titre d'ordre de
grandeur : simuler 1 000 ans en une semaine réelle demande ≈ 14 ticks/s, soit
≈ 70 ms par tick **pour tout le monde**. Personne n'a posé ce calcul en amont, alors
qu'il fixe le détail qu'on peut se permettre pour chaque modèle.

**D5. Le monde infini est déjà contourné.** Les bancs de faune tournent dans une
**boîte** fermée (CAP 3.3, L50 : « la densité de loups vient pour une bonne part de la
boîte »). Le périmètre de simulation autour des humains a produit des artefacts mesurés
(CHA-5 : du gibier effacé à 16 km ; PLU : une météo qui n'existe que près des humains).
Le champ par maille (`field.rs`) a été écrit pour rejouer ce qu'on ne regarde pas. Une
bonne partie du travail de faune a servi à réparer les effets de l'infini.

### 2.4 Ce qui est brouillon dans le code
- **`Sim` sait tout et `step` fait tout.** 786 lignes enchaînent les phases à la main,
  avec des vues construites pour chaque phase. Il n'existe aucune frontière de modèle
  (par exemple un trait ou une fonction « entrées → sorties » par sous-système). Pour
  tester un comportement, il faut donc monter un monde entier et le faire tourner des
  années. C'est la **cause racine** des bancs de deux heures et du besoin de bacs à
  sable.
- **`fauna.rs` (4 426 lignes)** et **`social.rs` (2 294)** mêlent plusieurs modèles
  (déplacement, reproduction, prédation, groupes / liens, clans, conflits).
- **Les paramètres sont noyés dans le code** : ≈ 356 constantes, avec leur source et
  leur fourchette dans des commentaires ou dans `CODE.md` §7. Faire tourner une variante
  demande de recompiler, d'où les binaires figés par variante.
- **Les bancs sont faits à la main.** 23 exemples, chacun avec ses arguments et son
  format. Il n'y a pas de harnais commun (scénario, variantes, seeds, mesures,
  verdict).
- **Quatre features de comptage** (`food-stats`, `fauna-stats`…) et 60
  `cfg(feature)` : l'instrumentation est cousue dans le modèle au lieu d'en être une
  sortie.
- **Les tests rouges restent rouges** sur `main`, si bien qu'un rouge ne déclenche plus
  rien.

### 2.5 Les règles et la documentation
- **Sur le fond, les règles sont bonnes** et chacune a été payée cher. Mais elles
  s'empilent : le noyau, le `CLAUDE.md` du projet (11 règles, dont plusieurs révisées
  sur place), les skills, les mémoires. Un nouveau venu ne peut plus en tirer la
  hiérarchie.
- **Les règles disent comment mesurer, pas quoi construire.** Elles protègent contre
  les fausses conclusions, mais rien ne protège contre la dérive D1. La porte de la
  règle 11 juge si un chantier est *fondé*, jamais s'il est *utile à l'objectif*.
- **« Un fait, un endroit » n'est pas tenu.** L'état d'avancement vit à la fois dans
  le paragraphe « Où reprendre » du `CLAUDE.md` (≈ 3 000 mots en un bloc), dans
  `CODE.md` §5.1-5.2, dans chaque `CHANTIERS.md`, dans `carte.html` et dans les
  `HISTORIQUE.md`. Ces copies divergent.
- **La documentation pèse autant que le code.** Les fichiers de chantier sont devenus
  des journaux (159 Ko pour MAR) plutôt que des documents de décision. Les relire coûte
  cher, à l'utilisateur comme à Claude, et la réponse à « où en est-on ? » se retrouve
  enfouie.
- **Le registre `CODE.md` §5.1** a des lignes de plus de 600 caractères : c'est un
  journal mis en tableau, pas un tableau de bord.

---

## 3. Mon avis sur les propositions

### 3.1 Le monde fini : oui, et c'est plus qu'une question de logique
C'est la bonne décision, et l'audit l'appuie (D5) : il supprime le périmètre de
simulation, la boîte des bancs, le rejeu des mailles qu'on ne regarde pas, et il rend
possibles une population totale, une ressource totale, une sauvegarde de taille fixe et
une découpe du travail sur 2 vCPU.

**Une réserve sur « pas la Terre »** : si on change la gravité, la durée du jour ou la
physiologie, plus aucune source terrestre ne s'applique directement. Il faudrait une loi
de mise à l'échelle pour chaque valeur, et ces lois-là ne se sourcent pas. Je propose de
séparer deux choses :
- **Garder telles quelles la physique et la biologie de la Terre** : 1 g, jour de 24 h,
  année de 365 jours, mêmes humains, même métabolisme, mêmes animaux. La conversion vaut
  alors 1 et chaque source reste valable.
- **Inventer la géographie** : taille, forme, continents, biomes, gisements, climat
  dans la gamme terrestre. C'est là que le monde nous appartient.

Avec ce choix, la « table de conversion » devient une **table d'échelle** : surface
totale, densité de chasseurs-cueilleurs par km² et par biome, ressources par km²,
population soutenable, rendement par heure de travail… Chaque ligne porte la valeur
terrestre sourcée, la valeur de notre monde et le rapport entre les deux. C'est elle qui
sert à juger la simulation.

Exemple d'ordre de grandeur, à vérifier : avec une densité de chasseurs-cueilleurs de
0,05 à 0,5 habitant/km², 2 000 humains occupent 4 000 à 40 000 km², soit un monde de 65
à 200 km de côté. **La taille du monde découle donc du budget de calcul et de la
population voulue**, pas l'inverse.

### 3.2 Le cadrage qui manque : un budget, puis une fidélité par modèle
Avant de refaire les modèles, il faut écrire un **budget** :
`humains × années simulées / temps réel disponible / machine` → coût admissible par tick
→ **niveau de détail admissible pour chaque modèle**. Ensuite, chaque modèle reçoit un
**niveau de fidélité** (agrégé, statistique, individuel, physique) et une raison
d'exister : **quelle pression ou quelle possibilité technique produit-il ?** Le froid
existe parce qu'il pousse au feu, au vêtement et à l'abri. Il a besoin d'un coût juste
en ordre de grandeur, pas de 85 nœuds. Un modèle plus fin ne se justifie que si une
mesure montre que le niveau plus grossier fausse une décision.

### 3.3 Remettre la technique au centre
La boucle centrale devrait servir de **colonne vertébrale** au plan, et chaque modèle se
brancher dessus :

`besoin / contrainte → pression → idée → essai → adoption → transmission → oubli`

- Les modèles du monde (climat, faune, flore, corps) **fournissent des contraintes et
  des possibilités** (matières vues, gestes pratiqués, manques ressentis).
- La technique **modifie en retour** ces modèles : le feu change le coût du froid, la
  poterie le stockage, l'agriculture la densité soutenable.

Proposition : n'accepter un chantier sur un modèle du monde que s'il nomme le maillon de
cette boucle qu'il nourrit, et faire avancer à chaque jalon un morceau de la technique
(nouveaux matériaux, gestes, essais ratés, transmission) **en parallèle** des modèles du
monde.

### 3.4 Les bacs à sable : d'accord, à condition de découper le code d'abord
Ce que tu demandes suppose que chaque modèle soit **une fonction pure** : `(état
d'entrée, paramètres, contexte) → (état de sortie, mesures)`. Les modèles du corps en
prennent déjà le chemin. Il faut :
1. **Des frontières de modèle** : sortir de `Sim::step` les sous-systèmes en modules à
   l'interface explicite, avec l'ordonnancement en une seule liste lisible.
2. **Des paramètres en données** (un fichier par modèle : valeur, unité, fourchette,
   source), et non plus en constantes. Une variante devient alors un fichier, pas un
   binaire.
3. **Un harnais de scénarios unique** : un cas d'utilisation = un contexte (âge, sexe,
   santé, climat, saison, ressources, groupe) × des variantes × des seeds, plus des
   **propriétés attendues** écrites avant (par exemple : « à −10 °C sans abri ni feu, un
   adulte nu perd X °C en Y h, dans telle fourchette » ; « un clan sans silex ne
   découvre jamais le feu par percussion »). On vérifie des **propriétés sur des
   distributions**, jamais une suite d'actions : c'est ce qui préserve l'émergence.
4. Les bancs longs restent pour l'**intégration** (le monde entier), mais un modèle se
   valide d'abord seul, en quelques secondes.

### 3.5 L'interface de suivi : une source structurée, puis des vues
La carte actuelle se dégrade parce qu'elle est recopiée à la main depuis du texte. Je
propose **une source unique et structurée** (un fichier de données par modèle, chantier
et jalon), d'où l'on tire plusieurs vues :
- **La carte des modèles** : un graphe montrant chaque modèle, ses entrées et sorties,
  son niveau de fidélité, son état de validation, et le maillon de la boucle technique
  qu'il nourrit.
- **La feuille de route** : les jalons du projet sur une frise, avec leur critère et
  leur dernier chiffre mesuré (commit compris).
- **Le tableau des chantiers** : à faire, en cours, garé, clos ; qui (session sim,
  session web, utilisateur) ; ce qui bloque quoi.
- **La table d'échelle** Terre → notre monde, avec les écarts mesurés.
- **Les validations** : chaque propriété attendue des bacs à sable, verte ou rouge.

Il faudra une **maquette** avant de la construire (skill `cadrage`), parce que tu as
encore du mal à la décrire. C'est normal, et c'est justement ce qu'une maquette règle.

### 3.6 La documentation et la méthode
- Un chantier = **un document court** : objectif, maillon servi, budget de temps,
  critère de fin, décision. Le journal brut va dans `out/` ou dans un fichier annexe.
- Les règles : un **noyau court et hiérarchisé**, avec les « règles payées cher »
  rangées par thème. La règle 11 (la porte) gagne une condition : *le chantier sert-il
  le jalon en cours ?*
- **Geler** `JOURNAL.md`, `ETAT.md`, `CARTE.md` et les gros fichiers de chantier en
  archives explicites, et ne plus y écrire.
- Le paragraphe « Où reprendre » est **remplacé par la vue de suivi**.

---

## 4. Ce que tu n'as peut-être pas mentionné

- **L'expérience visée.** Qu'est-ce qu'on doit voir en 20 minutes ? Et en une semaine
  de serveur ? C'est ce qui fixe la vitesse du temps simulé et la taille du monde
  (BRIEF §10.1 n'a jamais été tranché).
- **La vitesse du temps et la durée d'une partie** : combien d'années simulées par jour
  réel, et combien de siècles avant le bronze. Sans ce chiffre, il n'y a pas de budget.
- **La faune, individuelle ou agrégée.** C'est la plus grosse dépense (30 000 têtes
  pour 50 humains). Dans un monde fini, des troupeaux agrégés loin des humains
  deviennent légitimes.
- **La forme du monde** : une île ? un continent bordé d'océan ? une planète entière
  avec ses latitudes, ou une région ? Plan ou tore ? Ça décide du climat (gradient de
  latitude) et de ce qui se passe aux bords.
- **Le départ du monde** (DEP) : rodage de la nature, bande qui arrive. Un monde fini
  permet de **sauvegarder un monde rodé** et de repartir de là à chaque banc.
- **La divinité, la Foi et la Chronique** (phase 6) : où se placent-elles dans le
  nouveau plan ?
- **Ce que deviennent les chantiers en cours** (FRD, SOM, NEI, FHC…) : on les gèle
  pendant la refondation, ou on les finit ?
- **La définition de « fini »** pour un modèle, et un **budget de temps par chantier**
  (par exemple : passé ce budget, on garde ce qu'on a et on note la limite).
- **Le portfolio et l'apprentissage de Rust** : la refonte est une bonne occasion
  (traits, modules, ordonnancement, données en `serde`), mais une démo montrable à
  chaque jalon doit le rester.
- **Les deux sessions** : la refondation touche le territoire de la session sim
  (`crates/sim`) ; il faudra décider qui fait quoi.
- **Les machines** : la VM (2 vCPU, 2,9 Go, partagée), la Pi pour les bancs, la cible
  de 2 Go du BRIEF. Il faut un rôle clair pour chacune, et une machine pour le serveur
  24/7.

---

## 5. Décisions qui reviennent à l'utilisateur (avant la suite)

1. **Le monde fini** : on garde la physique et la biologie de la Terre et on invente
   seulement la géographie (ma recommandation) ? Ou on change vraiment de planète
   (gravité, jour, année) ?
2. **L'expérience et le budget** : combien d'humains (ordre de grandeur), combien
   d'années simulées, à quelle vitesse réelle, et sur quelle machine pour le serveur ?
3. **Les chantiers en cours** : on les gèle pendant la refondation ?
4. **Le suivi** : page publiée (artefact), page servie par le serveur de Cairn, ou les
   deux ?

Réponses le 2026-11-22 : voir §6.

**Suite proposée**, dans cet ordre, sans encore toucher au code de simulation :
(a) écrire le cadrage (objectif, budget, monde, boucle technique, fidélité par modèle) ;
(b) dresser l'inventaire des modèles existants avec leur niveau et leur maillon ;
(c) faire la maquette de l'interface de suivi ;
(d) poser l'architecture cible (frontières de modèle, paramètres en données, harnais de
scénarios) ;
(e) établir le plan de migration en jalons courts, chacun montrable.

---

## 6. Décisions de l'utilisateur (2026-11-22)

1. **Le but de la révision** : se recentrer et faire avancer la simulation. Le
   diagnostic et les propositions des §2 et §3 sont acceptés comme point de départ.
2. **Le monde** : il est fini, avec une **géographie inventée** qui ne ressemble à
   aucun lieu de la Terre. On garde **la physique et la biologie de la Terre**
   (gravité, jour de 24 h, année de 365 jours, humains, animaux, plantes).
3. **Les machines** : on garde la VM de développement actuelle, et la Pi reste la
   machine des bancs et des essais. **À terme : un VPS à 2 cœurs et 8 Go**, qui fera
   tourner le serveur 24/7.
4. **Voir à la vitesse humaine** : l'utilisateur tient à pouvoir suivre en temps réel
   ce que fait un humain (la loupe). Les animations et le décor évolueront ; reste à
   trouver comment mieux intégrer cette vue.
5. **Tous les chantiers sont gelés** jusqu'à la fin de la révision. On les inventorie
   et on les garde en mémoire, mais on n'en fait avancer aucun.
6. **Le suivi** : **une seule plateforme, servie par le serveur de Cairn**, dans le
   même style et la même interface que le reste (`docs/domaines/STYLE.md`). Elle a deux
   côtés :
   - **le monde** : le gestionnaire de mondes, l'accès à la documentation et l'accès au
     monde lui-même ;
   - **le suivi** : les modèles, les chantiers, l'ordre, les interactions, les
     validations.
7. **Encore ouverts** : la population visée, la durée simulée et la vitesse du temps.
   Contrainte posée : rien ne doit empêcher le monde de grandir plus tard. Les réponses
   proposées sont au §7.

## 7. Réponses proposées aux questions ouvertes (à valider)

### 7.1 « Un monde différent » : où mettre la différence
Il y a deux voies : tout déterminer de façon cohérente nous-mêmes, ou s'inspirer du
réel et modéliser ce qui diffère. **Avec la physique et la biologie de la Terre, la
différence n'est que dans la géographie**, et cette question disparaît en grande
partie.
- Les lois (manger, marcher, avoir froid, se reproduire, chasser) restent **terrestres
  et sourcées**, sans aucune conversion.
- Ce qui change, c'est **l'agencement** : les continents, les reliefs, les biomes qui
  se côtoient, les gisements qu'on trouve (ou non) près les uns des autres. C'est cet
  agencement qui fera une histoire différente de la nôtre, par émergence.
- **On valide par analogue** : chaque région de notre monde se compare à une région de
  la Terre de même biome et de même climat (même régime, règle 11 A2). Par exemple, une
  forêt tempérée de chez nous doit porter à peu près autant de cerfs au km² qu'une
  forêt tempérée terrestre. La table d'échelle devient alors une **table des analogues**
  : biome, climat, valeur terrestre sourcée, valeur mesurée chez nous.
- On ne crée pas de « loi différente » à justifier, ce qui évite le travail en double
  que l'utilisateur craignait.

Garder le jour et l'année de la Terre n'apporte rien au coût de calcul. En revanche,
toutes les sources (lumière, saisons, gestation, croissance) s'y appliquent
directement, et c'est là tout leur intérêt.

### 7.2 Dimensionner sans brider : régler la taille du monde, pas le nombre d'humains
- **On ne fixe pas de plafond d'humains** : ce serait poser un plafond, ce que la
  règle 10 interdit. Dans un monde fini, **c'est le monde qui borne la population**,
  par ses ressources. Le réglage qui compte est donc **la surface du monde**, pas le
  nombre de gens.
- **Tout s'exprime par unité** : densités au km², ressources au km², coût de calcul
  par humain-heure et par km²-heure. Faire grandir le monde revient alors à changer un
  paramètre, et le coût suit selon un rapport qu'on a mesuré.
- **Deux tailles de monde** :
  - un **monde de développement**, petit, pour que les bancs restent courts sur la VM
    et sur la Pi ;
  - un **monde cible**, calculé à partir du coût mesuré par humain-heure et de la
    machine (VPS à 2 cœurs, 8 Go).
  Le monde de développement est **le même générateur à une autre surface**, pas un monde
  à part.
- **Le premier chiffre à mesurer**, une fois les modèles découpés, est le coût d'un
  tick ventilé par humain, par bête et par km². Ce chiffre donne le monde cible.

### 7.3 La vitesse du temps : découpler le monde et le regard
Le rejeu au bit près (P10) et la loupe existent déjà. On peut donc **séparer la vitesse
du monde de la vitesse du regard** :
- **le monde** tourne aussi vite que la machine le permet (ou à une vitesse qu'on
  choisit) ;
- **le regard** de l'utilisateur peut suivre un humain à la vitesse humaine, en
  différé, grâce au rejeu, sans ralentir le monde.
On n'a donc pas à choisir entre « des siècles simulés » et « voir quelqu'un vivre » :
les deux tiennent ensemble. Le chiffre à fixer plus tard est seulement le **nombre
d'années simulées par jour réel**, sur le VPS.

### 7.4 Les étapes suivantes (inchangées, précisées)
- (a) **Le cadrage** : l'objectif et l'expérience, le monde fini (forme, bords,
  surface comme paramètre), la boucle technique comme colonne vertébrale, le niveau de
  détail par modèle, la méthode révisée (un chantier = un document court, sa porte,
  son budget, son critère de fin).
- (b) **L'inventaire** des modèles existants et des chantiers gelés, chacun avec son
  niveau et son maillon.
- (c) **La maquette** de la plateforme : le monde d'un côté, le suivi de l'autre.
- (d) **L'architecture cible** : frontières de modèle, paramètres en données, harnais
  de scénarios, monde fini.
- (e) **La migration** en jalons courts, chacun montrable.

**Qui fait quoi** : la révision touche le territoire de la session sim
(`crates/sim`, `docs/domaines/` hors interface, l'ordre des chantiers). Le gel des
chantiers et le partage du travail sont à transmettre à la session sim.

## 8. Organisation (décision de l'utilisateur, 2026-11-22)

- L'ordre (a) → (e) du §7.4 est validé.
- La session sim **termine son chantier en cours**, puis l'utilisateur l'arrête. Les
  deux sessions mettent alors leurs connaissances en commun pour la révision.
- Ensuite, **deux sessions travaillent sur la simulation**, chacune avec sa
  spécialité (par exemple : l'une sur le monde et le terrain, l'autre sur les modèles).
  La session web changera de spécialité à ce moment-là. Le découpage reste à fixer
  (§9, question 9).

## 9. Le cadrage — trame proposée (en cours)

Chaque partie donne ma recommandation (**R**). Les questions à l'utilisateur sont
marquées **Q**.

### 9.1 La finalité et l'expérience
- Cairn est à la fois une pièce de portfolio, un projet pour apprendre Rust et le
  plaisir de regarder une civilisation émerger. **Q1** : laquelle passe en premier quand
  elles se contredisent ?
- On propose quatre expériences : (i) suivre un humain à la vitesse humaine ;
  (ii) lire des siècles d'histoire dans la Chronique ; (iii) voir une technique naître
  puis se répandre ; (iv) intervenir en dieu. **Q2** : dans quel ordre ?
- **Q3** : l'horizon. Le BRIEF s'arrête au bronze. On s'y arrête, ou on vise plus loin
  (fer, écriture, villes) ? Le niveau de détail tolérable des modèles du corps en
  dépend.

### 9.2 Le monde fini
- **R** : un seul continent entouré d'océan. L'océan est le bord naturel, il n'y a
  rien à inventer pour les limites. Les latitudes vont du tempéré chaud au froid, ce qui
  correspond aux climats où les techniques anciennes sont nées et ont été mises sous
  pression.
- **Q4** : un continent, ou plusieurs terres séparées par la mer (la navigation
  devient alors une technique à découvrir, et les terres un isolement réel) ?
- La surface est un paramètre (§7.2). Les gisements sont des **stocks finis**, qu'on
  peut épuiser. La végétation et la faune se renouvellent selon leur dynamique.
- **R** (technique, à confirmer en (d)) : le terrain reste une fonction pure de la
  seed, à toutes les résolutions. L'état qui change (végétation, gisements, traces) se
  stocke **à la maille qui suffit à chaque modèle**, pas toujours à la tuile de 2 m.

### 9.3 La colonne vertébrale : la technique
- La boucle : `contrainte → pression → idée → essai → adoption → transmission → oubli`.
- **R** : une découverte n'est pas un simple tirage de dé. C'est un **essai** qui peut
  échouer : on tente, on obtient un résultat, on retient. Un savoir se décline en geste,
  en outil, en matériau ou en connaissance, et l'arbre s'enrichit bien au-delà de 8
  entrées (entretenir le feu avant de savoir l'allumer, vêtement, abri, contenant,
  piège, conservation…).
- **Q5** : un arbre décrit en données (des recettes écrites par nous, avec leurs
  conditions) ou un système combinatoire (des matériaux qui ont des propriétés, des
  gestes qui les transforment, et des techniques qui en sortent sans avoir été
  listées) ? Le second est plus émergent et beaucoup plus coûteux à construire et à
  valider.
- Chaque modèle du monde déclare le **maillon** qu'il nourrit (une contrainte, une
  matière vue, un geste pratiqué) et ce que la technique change pour lui en retour.

### 9.4 Le niveau de détail des modèles
- **R** : chaque famille de modèles reçoit un niveau (agrégé, statistique,
  individuel, physique). On ne monte d'un niveau que si une mesure montre que le niveau
  inférieur fausse une décision humaine ou technique.
- **Q6** : la faune. On garde chaque bête individuelle partout (le coût dominant
  aujourd'hui), ou des troupeaux agrégés loin des humains et des individus près d'eux ?
- **R** : le corps humain revient à un modèle simple, **validé en ordre de grandeur**
  (froid, faim, soif, fatigue, maladie). Les modèles fins (couches thermiques, horloge)
  servent de **référence** dans les bacs à sable pour valider ce modèle simple, au lieu
  de tourner dans le monde.

### 9.5 Le départ et le temps
- **Q7** : le départ. Une bande arrive dans un monde rodé, ou plusieurs bandes
  apparaissent à plusieurs endroits, ou le monde commence déjà peuplé ?
- La vitesse du monde et celle du regard sont séparées (§7.3).

### 9.6 La divinité
- **Q8** : la divinité (Foi, gestes, culte) reste-t-elle dans le périmètre de la
  révision, ou est-elle mise de côté jusqu'à ce que la boucle technique vive ?

### 9.7 La méthode révisée
- **R** : un chantier tient en **un document court** : l'objectif, le maillon qu'il
  sert, le jalon auquel il contribue, un budget de temps, un critère de fin écrit à
  l'ouverture, et la décision prise. Le journal brut va à part.
- **R** : la porte de la règle 11 gagne une condition : *le chantier sert-il le
  jalon en cours ?*
- **R** : **un seul chantier ouvert par session**. Un voisin découvert va au registre,
  pas dans le travail en cours.
- **R** : une fois le budget de temps dépassé, on garde ce qu'on a, on écrit la
  limite, et on clôt ou on demande.
- **R** : un test rouge sur `main` bloque la fusion, ou bien il est marqué
  « connu » avec un chantier, au registre et non dans un paragraphe.
- **R** : chaque jalon du projet produit une **démo montrable** sur la plateforme.
- **Q9** : le découpage des deux sessions de simulation. Monde (terrain, climat,
  flore, faune) d'un côté et humains + technique de l'autre ? Ou bien modèles d'un côté
  et architecture et outils (harnais, plateforme, performance) de l'autre ?
- **Q10** : l'apprentissage de Rust. Veux-tu écrire toi-même certaines parties de la
  refonte (par exemple le harnais de scénarios ou les frontières de modèle), ou
  seulement les relire avec les explications ?

## 10. Réponses de l'utilisateur au §9 (2026-11-22)

1. **Finalité** : d'abord le plaisir de regarder le monde, puis le portfolio.
   L'apprentissage de Rust n'est plus un but, et l'utilisateur n'écrit pas de code.
2. **Expériences, dans l'ordre** : voir les techniques naître et se répandre, suivre
   un humain, intervenir en dieu, lire des siècles de Chronique. Les deux dernières
   peuvent s'inverser.
3. **Horizon** : il est ouvert, sans fin prévue. On se fixe des jalons, mais on ne
   s'arrête pas au bronze. Ce qui intéresse l'utilisateur, c'est de voir comment des
   humains, à partir de règles et sans rien de scripté, structurent un monde social,
   des villes, un écosystème complexe.
4. **Monde** : **plusieurs terres séparées par des mers ou des océans**, sur **un
   globe**. Trois vues, à la manière de Kerbal Space Program :
   - une vue **orbitale** qui montre le globe de loin, avec les zones peuplées ;
   - une vue **aérienne** à plat ;
   - une vue **isométrique** assez large.
   Chaque vue a un zoom borné (minimum, maximum), et on passe de l'une à l'autre par
   des touches ou des boutons. Le terrain doit être **réaliste aux bonnes dimensions** :
   de vraies montagnes, de vraies falaises, de vraies plages, de vraies forêts.
   L'utilisateur a l'impression que, dans la version actuelle, tout est trop grand et
   les biomes trop larges.
5. **Technique** : **le système combinatoire** (matériaux à propriétés, gestes qui
   transforment, techniques qui en sortent sans avoir été listées). L'arbre actuel
   impose le même chemin d'évolution à chaque partie, et c'est ce qui gênait.
6. **Faune** : on calcule **par troupeaux**, à condition que la masse garde une
   individualité. Un troupeau réagit selon son environnement, il diffère de son
   voisin, une bête peut le quitter, il peut y avoir des conflits internes.
7. **Corps humain** : un modèle plus large accepté. Le modèle fin est **gardé à
   part** et pourra être réintégré plus tard.
8. **Départ** : **plusieurs bandes lâchées en même temps**, ou un état de départ
   tiré au hasard mais cohérent. Vision à terme : une planète, plusieurs joueurs qui
   ont chacun leur clan, n'agissent que sur lui et regardent les autres.
9. **Divinité** : elle passe **après tout le reste**. Elle reste le point
   d'aboutissement (le joueur doit pouvoir agir), mais elle sera recadrée une fois le
   reste solide.
10. **Organisation** : ouverte. Plusieurs sessions, ou une session avec des
    sous-agents, pour un travail **plus autonome**. L'utilisateur intervient surtout
    **depuis la plateforme de suivi** : il voit l'avancement, valide, répond et lance
    les chantiers.
11. **Règles du §9.7** : acceptées. Question posée : que fait-on quand un chantier
    bloque parce qu'il manque autre chose ? Voir §11.3.

## 11. Ce que ces réponses impliquent (analyse, à valider)

### 11.1 Le globe
- **Le précédent de KSP** : la planète Kerbin a 600 km de rayon et la pesanteur de
  la Terre. Une petite planète avec la physique de la Terre est donc un choix connu et
  accepté. **Le rayon devient un paramètre de la géographie**, au même titre que la
  surface du §7.2.
- **R** : un globe découpé en **cube-sphère**, six faces de grilles carrées projetées
  sur la sphère. Localement on garde des tuiles et des mailles carrées (le code actuel
  s'y prête), le monde est fini et sans bord, et la latitude existe vraiment (climat,
  durée du jour, saisons, inclinaison de l'axe choisie par nous). La difficulté se
  limite aux coutures entre faces, qu'on traite une fois pour toutes dans `worldgen`.
- **Ordre de grandeur** (avec 30 % de terres) : un rayon de 150 km donne ≈ 85 000 km²
  de terres, un rayon de 300 km ≈ 340 000 km². À 0,1 chasseur-cueilleur au km², cela
  fait 8 500 et 34 000 humains à terme.

### 11.2 L'horizon ouvert pose la question de l'échelle humaine
Des villes, c'est 10 à 1 000 fois la densité des chasseurs-cueilleurs, et aucun
serveur à 2 cœurs ne simule individuellement des centaines de milliers de personnes.
L'horizon ouvert impose donc tôt un **principe de niveau de détail pour les humains
aussi**, comme pour la faune : des individus là où l'on regarde et là où naissent les
idées, une masse dotée d'individualité ailleurs. Il faudra le faire sans perdre le
déterminisme ni l'émergence. **C'est la question d'architecture la plus difficile de
la révision.** Elle n'a pas besoin d'être résolue maintenant, mais l'architecture ne
doit pas l'empêcher.

### 11.3 Quand un chantier bloque sur un manque
Trois cas, et une règle de profondeur :
1. **Le manque était prévisible** : une dépendance que l'inventaire et le graphe des
   modèles auraient dû montrer. C'est une erreur de **plan**, pas de chantier. On
   suspend le chantier (son état est écrit), on corrige le plan du jalon, et
   l'utilisateur valide le nouvel ordre sur la plateforme.
2. **Le manque est réel et sert le même jalon** : le chantier passe à « bloqué par
   X », avec ce qu'il sait (« l'hypothèse tient si X »). X passe la porte et devient le
   chantier ouvert (toujours un seul). Quand X est fini, on **revient de droit** au
   chantier bloqué.
3. **Le manque ne sert pas le jalon** : on clôt le chantier en écrivant sa limite
   (« vrai sous l'hypothèse X, non modélisé »), et X va au registre sans être ouvert.

**Règle de profondeur** : un chantier bloqué peut attendre **un seul** chantier. Si X
bloque à son tour, on arrête et on demande à l'utilisateur. Deux blocages en chaîne
sont le signe d'un mauvais cadrage du jalon. C'est ce qui manquait (FRD → SOM → IDH,
CHA-5 → CAP → GRP → …) : la cascade n'avait pas de fond.
**Le test rouge** : il bloque une fusion qui fait passer au rouge un test vert. Un
test rouge parce qu'il attend un mécanisme absent est **marqué comme attendu, avec le
code du chantier qu'il attend**. Il est visible dans le suivi, sans bloquer.

### 11.4 Le terrain trop grand : une impression fondée, mais pas sur les biomes
Dans `worldgen/altitude.rs`, la continentalité a une longueur d'onde de ≈ 3 000 km et
le relief va de ≈ 150 km (massifs) à ≈ 300 m. Les biomes suivent le climat, qui varie
sur des centaines de kilomètres. **À grande échelle, c'est réaliste** : une forêt
tempérée couvre bien des centaines de kilomètres. Ce qui manque, c'est la **mosaïque**
entre 2 m et quelques kilomètres : les sols, l'exposition des pentes, le drainage, les
lisières, les clairières, les ripisylves, les falaises, les plages, les éboulis. Le
paysage réel est fait de taches de 100 m à quelques kilomètres à l'intérieur d'un
biome. **R** : un générateur à plusieurs échelles, avec des formes de relief réelles
(falaises, vallées glaciaires ou fluviales, côtes), mesurées contre des cartes
réelles (distribution des pentes, taille des taches de forêt).

### 11.5 L'autonomie depuis la plateforme
**R** : oui, mais en deux temps, parce que l'autonomie amplifie la dérive que ce
cadrage veut corriger.
1. D'abord la **méthode tenue par la structure** : chantier court, porte, budget,
   critère de fin, profondeur 1. Ces règles vivent dans les données du suivi, que les
   sessions lisent et écrivent, et non plus dans la mémoire de Claude.
2. Ensuite l'**autonomie** : la plateforme montre une **file de décisions** (valider
   une porte, trancher une question de vision, accepter une clôture). L'utilisateur y
   répond, et les sessions reprennent sur sa réponse. Côté outils, c'est faisable :
   des sessions Claude Code avec des tâches planifiées et des messages entre sessions,
   un orchestrateur et des spécialistes. Le choix technique (plusieurs sessions ou une
   session avec des sous-agents) se fait à l'étape (d).

## 12. Décisions de l'utilisateur sur le §11 (2026-11-22, fin de soirée)

1. **Chantiers** : la méthode du §11.3 est acceptée (trois cas, profondeur 1, test
   rouge marqué « attend X »).
2. **Terrain** : l'analyse du §11.4 est acceptée. On ajoute **les rivières, les plans
   d'eau et le détail à hauteur d'homme**.
3. **Autonomie** : le §11.5 est accepté, en deux temps.
4. **Globe** : accepté (cube-sphère, rayon en paramètre, §11.1).
5. **Humains en masse** : pas pour l'instant. L'horizon proche, ce sont des villages
   et des clans d'une centaine de personnes, 200 au plus, dispersés. Un calcul de
   masse reste envisageable plus tard. **Contrainte : rien ne doit empêcher une ville
   d'émerger.**
6. **Multijoueur** : on ne le construit pas, mais on ne l'empêche pas.
7. **Premier jalon accepté** : un petit globe de développement, plusieurs bandes
   lâchées, une boucle technique combinatoire minimale (matériaux, gestes : feu, pierre
   taillée, contenant) qui émerge et se diffuse, le tout visible sur la plateforme.
8. **Rien ne se construit pour l'instant.** On attend que la session sim termine son
   chantier en cours, puis les deux sessions mettent en commun (§8).

## 13. La trace des humains et de la nature sur le monde (demande de l'utilisateur, 2026-11-22)

**Demande** : la récolte des matériaux et la construction doivent être réalistes.
Abattre des arbres, ramasser des pierres, casser des choses, et que cela se répercute
dans la simulation. On n'a pas besoin de savoir exactement quel arbre a été coupé :
il suffit de savoir quelle région, quelle maille, et dans quelle proportion. L'affichage
traduit ensuite cet état. Même chose pour l'environnement : la pluie qui mouille, le
feu qui brûle et laisse des cendres. Dans la simulation, ce détail peut rester mince,
mais il compte beaucoup pour l'affichage et pour ce que visiteurs et joueurs
apprécient.

**Analyse (R, à valider à l'étape d)** : la règle est **un état agrégé dans la
simulation, un rendu individuel déterministe**.
- **La simulation** garde, maille par maille, des **fractions et des stocks** : la
  part des arbres abattus (par essence et par âge), la pierre prélevée par type de
  roche, l'humidité de surface, la part brûlée et l'âge de la brûlure (cendres,
  repousse), l'usure des sols (sentiers, abords du camp), les dépôts (déchets, os,
  éclats de taille).
- **L'affichage** en déduit chaque objet de façon déterministe. Les arbres d'une maille
  sont tirés de la seed ; si 30 % ont été abattus, ce sont **toujours les mêmes 30 %**,
  choisis par un ordre tiré de la seed et du lieu (les plus proches du camp en
  premier, par exemple). Toutes les vues, tous les observateurs et tous les instants
  montrent donc la même souche au même endroit, sans stocker chaque arbre.
- **Ce n'est pas que du décor.** Le bois qui s'épuise autour d'un village, la pierre
  qui manque, la forêt qui repousse après un feu : ce sont des **contraintes réelles**
  qui nourrissent la boucle technique (§9.3). Aller chercher plus loin, changer de
  matériau, inventer. La récolte fournit aussi aux techniques leurs **matériaux à
  propriétés** (essences, roches).
- **Le monde fini rend tout cela possible** : l'état de chaque maille se sauvegarde,
  ce que le monde infini et ses chunks régénérés empêchaient (D7).
- **À cadrer** : la résolution de chaque état (tuile, maille de 100 m, de 2 km ?), sa
  dynamique de retour (repousse, séchage, érosion des sentiers) et son coût.

## 14. La diversité du vivant (demande de l'utilisateur, 2026-11-22)

**Demande** : chaque humain est différent, chaque action aussi. Il faut des
générateurs d'actions, d'apparences et de traits pour diversifier les populations,
humaines comme animales. Dans un même biome vivent beaucoup d'espèces animales et
végétales, pas un gibier par biome comme aujourd'hui. Le but : quelque chose
d'agréable à regarder, réaliste, simple à simuler, et sans rien de scripté.
**Performance** : les chiffres ne se fixent pas maintenant. On les obtiendra par des
essais à l'étape (d), puis on choisira de façon raisonnée.

**Analyse (R, à valider)** : **les mêmes traits gouvernent le comportement et
l'apparence**. Une espèce ou un individu est un vecteur de traits tiré par un
générateur. La simulation lit ces traits, et l'affichage en tire la forme, la couleur
et l'allure. Ce qu'on voit est donc toujours la conséquence de ce qui est simulé, pas
un habillage posé dessus.
- **Faune** : des espèces **générées** (pas une liste d'espèces de la Terre) à partir
  de quelques traits fonctionnels : masse, régime alimentaire, vie en groupe ou seule,
  heures d'activité, milieu, défense (fuite, groupe, cornes, terrier). Leurs grandeurs
  découlent des **lois allométriques réelles** : métabolisme selon Kleiber
  (∝ M^0,75), domaine vital, densité selon Damuth (∝ M^−0,75), durée de gestation,
  vitesse. Une espèce inventée reste ainsi réaliste et **se valide contre les lois
  terrestres** sans qu'il faille la sourcer espèce par espèce. Chaque biome tire son
  cortège d'espèces d'un réservoir régional. Il peut y en avoir beaucoup à l'écran ;
  **la simulation, elle, regroupe ce qui joue le même rôle** (troupeaux, §10.6 ; petit
  gibier en stock par maille).
- **Flore** : la simulation travaille par **types fonctionnels** (arbre à feuilles
  caduques, conifère, arbuste, herbacée, plante à fruits, à graines, à tubercules),
  avec des fractions par maille (§13). L'affichage les décline en essences générées et
  variées. Les propriétés utiles à la technique (dureté du bois, fibre, résine,
  comestibilité, toxicité) sont des traits de l'essence.
- **Humains** : des traits héréditaires (apparence : taille, carrure, peau, cheveux,
  traits du visage ; tempérament ; aptitudes), transmis des parents avec mutation, ce
  qui rend les lignées **visibles**. Les vêtements, les outils et les parures viennent
  de ce que le clan sait faire et des matériaux qu'il a (la technique se voit sur les
  corps). Les gestes à l'écran se déduisent de la tâche en cours, de l'outil, de l'état
  (fatigue, froid, blessure) et des traits.
- **Coût** : la diversité ne coûte presque rien à simuler si la simulation travaille
  sur les traits et les rôles, et si l'affichage génère le détail localement, de façon
  déterministe (même principe qu'au §13).
- **À cadrer** : le nombre de traits par famille, la taille du réservoir d'espèces,
  et les validations (lois allométriques, richesse en espèces par biome selon des
  sources terrestres).

## 15. Statistiques, modèle de l'humain, caméra (demandes de l'utilisateur, 2026-11-22)

Principe validé : ce qui reste à fixer dans les §13 et §14 se détaillera à l'ouverture
du chantier concerné.

### 15.1 Un journal statistique du projet
**Demande** : pour le projet, pour chaque chantier et pour chaque simulation, savoir
depuis quand c'est ouvert, quand ça l'a été, combien d'essais, de tests et de bancs
ont été faits. Tracer des courbes (des simulations, de l'avancement) et noter les cas
exceptionnels ou inédits, simplement et de façon qu'on puisse les suivre.

**R** :
- **Un journal d'événements en ajout seul**, structuré (une ligne par événement :
  date, type, chantier, commit, variante, données). Les types : chantier ouvert,
  bloqué, clos ; essai ; banc lancé ou fini (seeds, régime, durée, verdict) ; test
  vert ou rouge ; décision de l'utilisateur.
- **Ce n'est pas Claude qui l'écrit à la main** : le harnais de scénarios et les bancs
  l'écrivent eux-mêmes. Un chiffre porte donc toujours son commit et sa variante, sans
  effort.
- **Les séries des simulations** (populations, morts par cause, techniques connues,
  coût d'un tick…) sont enregistrées à une cadence adaptée à chaque phénomène, et
  affichées en courbes sur la plateforme.
- **Un détecteur d'inédit** : les « premières fois » (premier feu, première
  matière travaillée, premier village de plus de N personnes, premier contact entre
  deux terres), les records et les valeurs hors de la distribution habituelle sont
  notés automatiquement. C'est aussi la matière première de la future Chronique.

### 15.2 Le modèle de l'humain : percevoir, puis décider
**Demande** : que le modèle de l'humain prenne en entrée **tout son environnement**,
c'est-à-dire les sorties des autres modèles (température, humidité, ce qu'il voit,
entend, sent, les humains autour de lui), puis qu'il compile et réagisse, sans rien
oublier.

**R : oui, c'est faisable, et c'est la bonne architecture.** Chaque tick suit la
chaîne `perception → mémoire et croyances → décision → action`.
- **La perception** est une structure de données construite à partir du monde, canal
  par canal : le thermique (air, vent, pluie, rayonnement, sol), la vue (portée selon
  la lumière, couvert et relief), l'ouïe, l'odorat (selon le vent), le social (qui est
  là, ce qu'il fait, ce qu'il dit), le corps (faim, soif, froid, douleur, fatigue).
- **Le cerveau ne lit jamais le monde directement**, seulement sa perception, sa
  mémoire et son propre état. Deux garanties en découlent : rien n'échappe au modèle
  (toute influence passe par un canal déclaré), et rien n'est omniscient (la carte
  mentale reste incluse dans ce qui a été perçu, comme le veut le BRIEF).
- **Pour les bacs à sable, c'est un gain décisif** : une perception est une donnée.
  On peut donc fabriquer des milliers de perceptions de test (froid, faim, un loup à
  50 m sous le vent, un enfant qui pleure) et vérifier les réactions **sans faire
  tourner un monde**.
- **Une nuance** : un humain réel n'utilise pas tout ce qu'il perçoit. L'**attention**
  (limitée, tirée par l'urgence et l'intérêt) fait partie du modèle. « Ne rien
  oublier » veut dire ici que tout arrive à la porte, pas que tout est traité.
- **Le coût** est surtout dans la perception (la vue et l'odorat sont les plus chers).
  Chaque canal aura sa cadence, à mesurer.
- **À vérifier à l'inventaire** (b) : la part du code actuel qui lit déjà une
  perception, et celle qui lit le monde directement.

### 15.3 La caméra et les vues
**Demande** :
- **Vue globe** : tourner autour du globe, s'y déplacer, avec du relief visible,
  éventuellement un faux relief.
- **Vue isométrique** : pouvoir dézoomer assez loin, voir le relief, **tourner autour
  d'un point**, avec une caméra plus libre qu'aujourd'hui.
- **Le détail d'un humain** : un zoom encore plus proche, ou, dans sa fiche quand on
  le suit, une vue rapprochée qui le montre dans son environnement.

**R, et une question de vision** : une caméra libre qui tourne autour d'un point, avec
du relief vu sous plusieurs angles, nous fait passer du **canvas 2D à sprites** (le
choix actuel, mesuré et gardé dans `chantiers/ISO.md`) à un **rendu 3D** (WebGL2 ou
wgpu) : terrain en maillage, ombrage, objets en volumes simples ou en sprites
orientés. L'isométrique pixel-art d'aujourd'hui permet au mieux quatre orientations
fixes. Il faut trancher **le style** : un pixel-art à quatre angles, une 3D libre au
rendu stylisé (volumes simples, palette du `STYLE.md`), ou un mélange (globe et vue
aérienne en 3D, vue rapprochée en sprites). À traiter à l'étape (c), maquette à
l'appui. La vue rapprochée d'un humain dans sa fiche est faisable dans tous les cas :
c'est une petite scène centrée sur lui.

## 16. Décisions de l'utilisateur sur le §15 (2026-11-22)

1. **Affichage et style** : on tranche plus tard. D'ici là, on garde ce qui existe.
2. **Perception → décision** : le §15.2 correspond exactement à l'intention, et le
   principe s'étend à **tout le vivant et à l'environnement**. Les animaux, les
   plantes et le milieu suivent le même schéma : percevoir ce qu'il y a autour,
   l'intégrer, mémoriser, réagir. Les canaux diffèrent (un arbre ne voit pas, mais il
   reçoit lumière, eau, chaleur, blessure, feu ; un sol reçoit pluie, piétinement,
   cendres), le principe reste le même : **la nature aussi est vivante, elle ressent,
   elle mémorise, elle réagit**. Conséquence pour l'architecture (étape d) : chaque
   modèle est une unité `perception → état et mémoire → réaction`, et les sorties des
   uns sont les entrées des autres, par des canaux déclarés.
3. **Les §6 à §16 sont signés** comme base du cadrage.
4. **Étape suivante** : un tour de **contradicteurs** sur l'ensemble, puis une
   **compilation** au propre : rien ne doit se chevaucher ni manquer. On en tire un
   **plan de phases** qui reprend l'existant, dit ce qu'on garde et ce qu'on remplace,
   et fixe les priorités.

## 17. Abris, constructions, établissements, élevage (demande de l'utilisateur, 2026-11-22)

**Demande** : aujourd'hui, les bâtiments sont posés presque au hasard, sans lien entre
eux ni logique. Il faut une logique dans la façon dont on les place, dont ils
interagissent et dont ils évoluent. On ne construit pas une hutte d'emblée : il y a
d'abord des abris, des cabanes, des grottes. Tout cela découle de la technique, mais
le terrain et le reste des modèles doivent pouvoir le prendre en compte, y compris
dans ce que perçoivent les humains et les animaux. Viendront aussi l'élevage et la
traite, même simulés simplement. **Rien dans l'architecture ne doit les bloquer.**

**Analyse (R, à valider à l'étape d)** :
- **Un abri est une fonction, pas un type de bâtiment.** Une grotte, un surplomb
  rocheux, un gros arbre, un pare-vent de branches, une hutte, une maison :
  ce sont tous des **lieux qui portent des propriétés**. Ils protègent de la pluie, du
  vent, du froid et des prédateurs, ils ont une capacité, une durée de vie, un coût
  d'entretien. Le modèle de l'humain **cherche des propriétés**, pas un bâtiment
  nommé. Il prend donc une grotte s'il en trouve une, et une hutte n'apparaît que
  lorsqu'un savoir combinatoire (§10.5) permet de **fabriquer** ces propriétés avec des
  matériaux et des gestes.
- **Le terrain doit offrir des abris naturels** : grottes, abris sous roche,
  surplombs, fourrés denses, creux à l'abri du vent. C'est une exigence posée au
  générateur de terrain (§11.4).
- **L'emplacement naît de la décision, jamais d'un plan de village.** Où poser son
  abri dépend de ce qu'on perçoit et de ce que ça coûte : l'eau et le bois à portée,
  la pente, l'exposition au vent et au soleil, le sol inondable ou non, la proximité
  de la parenté et des voisins, la défense, les abris déjà là (un mur commun, un foyer
  partagé). La forme du campement, puis du village, **émerge** de ces choix répétés.
  On la valide contre l'ethnographie et l'archéologie : distances entre huttes,
  orientation, taille et plan des campements de chasseurs-cueilleurs, puis des
  villages.
- **Une construction vit** : elle s'use, se répare, s'agrandit, se transforme
  (pare-vent → cabane → hutte), s'abandonne et se dégrade, laisse des traces (§13).
  On modifie l'existant plutôt que de remplacer d'un bloc, ce qui produit une
  évolution graduelle et lisible.
- **Les constructions sont perçues** par les humains comme par les animaux (§16.2) :
  un enclos retient, une palissade arrête, un tas de déchets attire, une grotte habitée
  chasse l'ours qui y vivait.
- **L'élevage est une relation, pas un type d'animal.** Un animal peut être toléré,
  nourri, approché, parqué, trait ou abattu par un clan. Ces relations se nouent par
  des interactions répétées et par des savoirs. Sur des générations, la sélection de
  traits plus dociles peut mener à la domestication (§14 : traits héréditaires des
  espèces). L'architecture doit permettre qu'un animal soit **lié à un clan et à un
  lieu**, qu'il soit nourri par lui et qu'il lui fournisse des ressources (lait, laine,
  force).
- **Exigences pour l'architecture** : (1) les constructions sont des objets du monde
  à propriétés, pas des types au comportement codé en dur ; (2) les abris naturels et
  construits partagent ces propriétés ; (3) l'emplacement est toujours choisi par un
  agent à partir de sa perception et de ses coûts ; (4) les liens entre constructions
  (distance, sentier, mur commun) se mesurent, pour qu'une forme d'établissement soit
  observable ; (5) des liens d'usage et de propriété relient constructions, humains,
  clans et animaux ; (6) rien ne borne la taille d'un établissement (§12.5 : une
  ville doit pouvoir émerger).

## 18. Décisions sur l'exercice d'imagination (2026-11-22, `docs/IMAGINAIRE.md`)

1. **Acceptés** : les croyances plutôt que les savoirs (§2.1), le risque des recettes
   (§2.2 : c'est la partie la plus difficile et la plus centrale, elle se construit),
   la culture visible (§2.7), l'apprentissage par imitation et enseignement, le son, la
   trace des décisions, la mer, et les modes du §4. **Les croyances fausses et la
   culture visible entrent dans le cadrage.**
2. **Le départ** : une période réelle où les humains savaient déjà se servir du feu,
   faire des outils et chasser, mais où l'évolution reste intéressante à regarder. Il
   faut **voir** qu'ils apprennent. Le cadrage proposé est en §18.1, la période reste à
   choisir.
3. **Le temps** : il faut pouvoir **faire des bonds dans le temps, le ralentir pour
   observer, et revenir en arrière**.
4. **Monde persistant et versions du code** :
   - **un monde public** tourne sur une version du code ;
   - le développement se fait sur des **mondes de développement** ;
   - à chaque grosse mise à jour, le monde public est **mis en pause** avec son ancienne
     version (on peut toujours l'ouvrir), et **un nouveau monde** démarre sur la
     nouvelle version.
5. **Si toutes les bandes meurent** : le monde continue de tourner, on regarde la
   nature reprendre le dessus, et on propose d'arrêter le monde.
6. **Le climat dérive**. Il est influencé par les actions des humains et des animaux,
   et à terme par un environnement astronomique (le soleil et ses états, une lune).
   C'est un modèle à part. Note : à l'échelle paléolithique, l'effet humain sur le
   climat est surtout **local** (feux, déboisement, microclimat). L'architecture doit
   permettre ce couplage sans le grossir. La lune apporte aussi les marées et la lumière
   des nuits, qui joue sur la chasse et sur les prédateurs.
7. **Les mondes « et si »** : **acceptés**, comme mode de jeu et comme outil de
   débogage (revenir à un instant passé, changer une seule chose, comparer les deux
   histoires). Exigence pour l'architecture : des instantanés réguliers du monde.
8. **La période de départ n'est pas fixée** : le Paléolithique moyen, ou plus tard,
   ou plus tôt (moins évolué). À sourcer et à débattre (prévu le 2026-11-23).

### 18.1 Cadrer le départ : une période réelle, un bagage, un apprentissage visible
- **Choisir la période sur la Terre**, avec ses sources (sourceur). Deux candidates :
  - **le Paléolithique moyen tardif** (≈ 100 000 à 50 000 ans) : feu entretenu,
    outils taillés (débitage préparé), chasse au gros gibier, abris simples. Il reste
    à découvrir l'aiguille, la couture, le propulseur, l'art, le stockage ;
  - **le début du Paléolithique supérieur** (≈ 45 000 à 40 000 ans) : lames, outils
    en os, aiguilles, parures. Il reste à découvrir l'arc, la poterie, le stockage de
    longue durée, la sédentarité, l'élevage, l'agriculture.
  **R** : le Paléolithique moyen tardif laisse plus à voir naître, avec un départ qui
  survit.
- **Le bagage appartient à la bande, pas à chaque individu.** Les croyances et les
  gestes de la période sont tirés pour chaque bande, avec des variantes. Mais chaque
  humain doit les **apprendre**. Un enfant apprend en regardant, en imitant, en étant
  montré, et son habileté grandit avec la pratique. Un savoir porté par trop peu de
  gens peut se perdre. On **voit donc l'apprentissage** à l'échelle de chaque individu,
  et **l'évolution** à l'échelle des clans : de nouveaux gestes, de meilleurs outils,
  des essais ratés, des savoirs perdus.
- **Distinguer les niveaux d'un même savoir**, comme dans le réel : entretenir un feu
  trouvé, puis le transporter, puis savoir l'allumer.

### 18.2 La période : ce que disent les sources (sourceur, 2026-11-23)
Seconde main (extraits de recherche), aucune page lue en entier ; « non trouvé » veut
dire introuvable, pas absent. Trois candidates : (A) ≈ 400-300 ka, (B) ≈ 100-50 ka,
(C) ≈ 45-40 ka.

**Le feu, par niveau**
| Niveau | Date, site | Solidité | Source |
|---|---|---|---|
| Occasionnel | ≈ 1 Ma, Wonderwerk ; ≈ 790 ka, Gesher Benot Ya'aqov | débattu | Goren-Inbar 2004, Science 304:725 |
| Habituel (Europe) | ≈ 400-300 ka (141 sites candidats) | débattu (Sandgathe 2011 : bien plus tard) | Roebroeks & Villa 2011, PNAS |
| Produit | ≈ 400 ka, Barnham (pyrite, bifaces éclatés au feu) | isolé, un site, sans reste humain | Davis et al., Nature, déc. 2025 |
| Produit par les Néandertaliens | micro-usure de bifaces MTA (Sorensen 2018) ; MnO₂ à Pech de l'Azé I (Heyes 2016) | débattu | Sci Rep 8:10065 ; Sci Rep 6:22159 |
| Contre | Pech IV, Roc de Marsal : longues occupations sans feu ; feu entretenu, pris à la foudre | critiqué (Combe Grenal) | Dibble et al. 2017 |

**Premières attestations** (date, site, solidité)
- Épieux de bois : 337-300 ka, Schöningen, solide (Leder 2024, PNAS).
- Levallois : ≈ 400 ka, Kapthurin, solide.
- Brai de bouleau (emmanchement) : ≥ 191 ka, Campitello, isolé.
- Outils en os : alènes 76-71 ka (Blombos) ; pointes néandertaliennes ≈ 50 ka (Abric
  Romaní), 80-70 ka à Mezmaiskaya contesté.
- Parure : ≥ 142 ka, Bizmoune (Maroc, 33 perles) ; ≈ 115 ka, Contrebandiers.
- Sépulture : ≈ 100 ka, Qafzeh, probable.
- Stockage : moelle conservée jusqu'à 9 semaines, Qesem ≈ 420-200 ka, un site.
- Coquillages : ≈ 164 ka, Pinnacle Point ; exploitation côtière organisée ≈ 100 ka.
- Vêtements : poux de corps, divergence 170 ka (83-229) ; raclette à peaux ≈ 200 ka
  (Neumark-Nord) ; cordelette néandertalienne 52-41 ka.
- Arc ou propulsion mécanique : ≈ 54 ka, Mandrin ; ≥ 60-71 ka en Afrique, débattu.
- Aiguille à chas : 49-44 ka, Strashnaya ; Denisova ≈ 50 ka contesté.
- Art figuratif : ≥ 51 ka, Sulawesi ; Lion-Man 41-39 ka.
- Poterie : 20-19 ka, Xianrendong. Chien : ≈ 14 ka, Bonn-Oberkassel.
- Propulseur : non trouvé.

**Groupes et densités**
- Bande résidentielle des chasseurs-cueilleurs actuels : médiane 27, moyenne 41,
  13 à 250 (263 cas ; Marlowe 2005).
- Densité ethnographique (Binford 2001, seconde main) : moyenne ≈ 12, médiane
  ≈ 4 personnes / 100 km².
- Aurignacien, Europe occidentale et centrale : ≈ 1 500 personnes (800-3 300) ;
  Paléolithique européen ≈ 0,13 / 100 km² (Schmidt & Zimmermann 2019).
- Néandertaliens, population totale : 5 000 à 70 000 (Bocquet-Appel & Degioanni 2013).
- Sapiens ≥ 10 fois plus denses que les Néandertaliens en Périgord (Mellars & French
  2011, critiqué).

**Rythme** : aucun chiffre trouvé sur l'intervalle entre innovations ni sur la durée
des industries. **Savoirs perdus** : Tasmanie, outils en os disparus vers 3,5 ka
(Henrich 2004, contesté par Vaesen 2016) ; aucun cas néandertalien.

**Ce que cela implique (R, à débattre)**
- **Le feu est le meilleur exemple de « niveaux d'un même savoir »** (§18.1) : en (B),
  savoir l'allumer est réellement débattu. Une bande qui entretient le feu sans savoir
  l'allumer, et le perd, est un départ fondé. Les bagages peuvent différer d'une bande
  à l'autre sans rien inventer.
- **Le rythme réel est lent.** De (B) à (C), il y a ≈ 50 000 ans pour l'aiguille, l'art
  figuratif, peut-être l'arc. À un tick par heure, 50 000 ans font ≈ 440 millions de
  ticks. Trois issues, qui ne s'excluent pas :
  1. **sauter le temps** (§18, point 3 ; `IMAGINAIRE.md` §2.4) : le monde avance par pas longs quand rien ne se
     passe, ce qui demande des modèles agrégés pour les longues durées ;
  2. **laisser le rythme émerger** et le constater : si le modèle invente cent fois plus
     vite que le réel, c'est un écart de modèle (règle 10 : le réel valide, il ne
     règle pas), pas une constante à corriger ;
  3. **partir plus tard** (C), où les innovations suivantes (arc, chien, poterie,
     agriculture) s'enchaînent en ≈ 30 000 ans, et plus vite vers la fin.
- **Les densités fixent la taille du monde** (§7.2). Dix bandes de 27 personnes, à la
  densité médiane ethnographique (4 / 100 km²), occupent ≈ 6 800 km², soit un carré de
  ≈ 80 km de côté. À la densité paléolithique européenne, il faudrait trente fois plus.
  Mais 270 personnes sont sous la taille d'un réseau de mariages (§19, point 11) :
  le monde de développement se dimensionne sur ce réseau, pas sur la bande.
- **La perte des savoirs** a besoin de petites populations : la Tasmanie ne donne pas
  la sienne. Le phénomène est réel mais son seuil n'est pas sourcé.

Exercice d'imagination (2026-11-22) : `docs/IMAGINAIRE.md` (pistes, risques, questions de vision), à verser dans la compilation.

## 19. Débat (2026-11-23, contre-lecture du cadrage)

Contradicteur sur les §6 à §18 et `IMAGINAIRE.md`. Chaque point, puis ma réponse.

**Corrections de mon analyse**
1. **Le petit globe sort du régime des sources** (§11.1) : à 150 km de rayon, ≈ 236 km
   de l'équateur au pôle, un gradient de latitude ≈ 40 fois plus raide que sur Terre ;
   les cellules de circulation (≈ 1 000 km, à sourcer) dépassent la planète, et une
   forêt de 30 km de large n'est dans le régime d'aucune source (règle 11 A2).
   — **Retenu.** Avant de figer la cube-sphère : générer le monde actuel à 150, 300 et
   600 km de rayon et relever °C par km et largeur des bandes de biome. Question de
   vision liée : point 13.
2. **Le budget n'est toujours pas chiffré** (§7.2) alors que le périmètre a triplé
   (globe, perception de tout le vivant, croyances, son, climat, instantanés) : c'est la
   cause D4. — **Retenu.** Le coût par humain-heure, par bête et par km²-heure se mesure
   sur le code actuel (profil de P9), sans rien construire : il entre dans l'inventaire
   (étape 3), avant le plan de phases.
3. **Aucune des trois issues du §18.2 ne fait voir une technique naître** : à 70 ms
   par tick, 50 000 ans font un an de VPS. Et l'issue 2 compare deux régimes : le
   rythme archéologique est celui de 10⁴ à 10⁵ personnes, lu sur des premières
   attestations biaisées par la conservation. Si le modèle est juste, 270 humains
   inventent *plus lentement* que la Terre. Ce qui se voit à hauteur d'homme, c'est
   l'adoption, la perte, la réinvention locale et les variantes. — **Retenu.** L'issue 2
   est fausse telle qu'écrite (règle 11 A2) ; l'expérience n°1 se redéfinit en grandeur
   mesurable : événements techniques (adoption, transmission, perte, variante,
   invention) par jour réel. Question de vision : point 12.
4. **Le premier jalon se contredit et empile** (§12.7 contre §18.1) : en (B), le feu et
   la pierre taillée sont déjà connus ; et le jalon porte cinq gros chantiers
   (cube-sphère, découpe de `Sim::step`, technique combinatoire, perception,
   plateforme). — **Retenu.** Proposition de découpe, à valider : **J0** découpe à
   comportement constant et coût ventilé ; **J1** bac à sable de la technique
   combinatoire hors monde ; **J2** globe ; **J3** bandes avec bagage, apprentissage et
   perte, visibles sur la plateforme. Question à l'utilisateur.
5. **Le témoin gratuit** (§7.4 d-e) : grâce au déterminisme, la découpe de `Sim::step`
   en frontières de modèle doit reproduire le monde actuel au bit près, sur le monde
   plat, avant tout nouveau comportement. Sinon on perd ce qui a été validé (CAP 3.3,
   VEN…). — **Retenu**, c'est J0.
6. **Le bagage de (B) est incomplet** (§18.1) : il omet les vêtements (poux 170 ka,
   raclette 200 ka) ; sans eux, une bande nue en terre froide rejoue FRD. Et les
   preuves du feu par niveaux sont néandertaliennes ; un sapiens africain de la même
   période (parures 142 ka) a un autre bagage. — **Retenu.** Les vêtements simples
   entrent dans le bagage de (B). De quels humains on parle : question de vision
   (point 16).
7. **« La nature ressent et mémorise »** (§16.2), à la lettre, fait de chaque maille un
   agent. — **Retenu.** Précision : pour le milieu, percevoir veut dire recevoir les
   entrées d'un champ mis à jour par maille, à sa propre cadence ; seuls les êtres
   mobiles sont des agents.
8. **Les recettes reviennent par les fonctions d'usage** (`IMAGINAIRE.md` §2.2) : nous
   écrivons « contenant = creux et imperméable », et chaque usage listé est une feuille
   d'arbre ; « ni rien ni n'importe quoi » n'a pas de seuil écrit avant. — **Retenu.**
   Le bac à sable J1 écrit ses critères avant : nombre de chemins distincts sur au moins
   4 seeds, part des découvertes attestées en préhistoire. Les usages viennent des
   besoins du corps (porter, couper, se chauffer), pas d'une liste d'objets.
9. **Le déterminisme est local à la machine** : Pi (ARM), VM et VPS (x86) ne rejouent
   pas forcément le même monde, ni les mondes « et si ». — **Retenu**, décision
   d'architecture à prendre tôt (étape d) : discipline des flottants, ou instantanés
   qui font foi et rejeu sur la machine qui les a produits.
10. **Deux sessions de simulation sur 2 vCPU ne doublent pas le débit**, et faire de la
    plateforme le préalable de l'autonomie risque de livrer les outils avant le monde.
    — **Retenu comme limite** : l'organisation (§8, §10.10) se décidera avec le coût
    mesuré (point 2) ; la plateforme commence par ce qui sert J0 et J1.
11. **270 humains sont sous la taille d'un réseau de mariages** (Wobst, ≈ 500, à
    sourcer) : avec des traits héréditaires, le monde de développement s'effondrerait
    pour cette seule raison. — **Retenu.** Le monde de développement se dimensionne
    sur ce réseau (à sourcer), pas sur la bande ; le calcul du §18.2 est corrigé en ce
    sens.

**Questions de vision** (pour l'utilisateur)
12. Le rythme de l'innovation : un monde qui invente plus vite que la Terre (écart
    assumé et nommé), ou le rythme réel, avec des mois de serveur entre deux nouveautés ?
13. Un petit globe compressé, ou une région d'un globe à l'échelle terrestre ? (après la
    mesure du point 1)
14. Si le monde public repart à chaque grosse version et que le rythme est lent, il
    n'atteindra peut-être jamais une époque nouvelle. À quelle fréquence de versions
    publiques s'arrête-t-on ? **R** : rarement ; une version qui ne casse pas le format
    des instantanés reprend le monde en cours.
15. Jusqu'où remonter le temps ? Taille d'un instantané × cadence = disque du VPS.
    **R** : se décide après la mesure de la taille d'un instantané.
16. (ajouté, point 6) Les humains de départ : des humains génériques au bagage tiré
    dans la fourchette de (B), ou une référence précise (néandertaliens d'Europe,
    sapiens d'Afrique) ?

## 20. Décisions de l'utilisateur sur le §19 (2026-11-23)

1. **Rythme de l'innovation : écart assumé.** Le monde peut inventer plus vite que la
   Terre ; l'écart est nommé et mesuré, jamais obtenu par une constante réglée
   (règle 10). L'expérience n°1 se mesure en événements techniques (adoption,
   transmission, perte, variante, invention) par jour réel.
2. **Le premier jalon est découpé** : J0 découpe à comportement constant (même monde
   au bit près) et coût ventilé par modèle ; J1 bac à sable de la technique
   combinatoire hors monde, critères écrits avant ; J2 globe ; J3 bandes avec bagage,
   apprentissage et perte, visibles sur la plateforme.
3. **Humains génériques** : aucune référence à une espèce ; le bagage de chaque bande
   est tiré dans la fourchette sourcée de la période (feu entretenu ou allumé,
   vêtements simples, outils taillés), et les bandes diffèrent entre elles.
4. **Période : le Paléolithique moyen**, avec **un écart assumé sur le feu** : au
   départ, aucune bande ne sait l'allumer, et sa découverte doit être vécue dans le
   monde. Savoir entretenir un feu trouvé peut faire partie du bagage de certaines
   bandes (tiré), mais pas le produire. Dans le réel, l'usage habituel du feu précède
   cette période (§18.2) : c'est un décalage voulu, nommé comme tel. Exigences : le
   monde produit des feux naturels à leur fréquence réelle (foudre selon le climat et
   la saison, à sourcer ; règle 10, « la nature reste la nature »), et le feu se
   découvre par niveaux (s'en approcher, en tirer parti, l'entretenir, le transporter,
   l'allumer).

### 20.1 Sources : réseau de mariages et feux naturels (sourceur, 2026-11-23)
Seconde main pour la plupart ; Wobst 1974, MacCluer & Dyke 1976, Christian 2003 et les
cartes LIS/OTD n'ont pas pu être lus.

**Réseau de mariages, viabilité**
- Wobst 1974, taille minimale d'équilibre : 79 à 332 personnes (40 runs de 400 ans) ;
  bande « maximale » 175 à 475. Débattu (Gamble 2000). Cité par White 2017, JASSS 20(4):9.
- Birdsell, tribu dialectale australienne : ≈ 500 personnes, des groupes sous 200
  courants ; « abstraction statistique » selon son auteur. Débattu.
- White 2017 (simulation) : population viable (95 % de survie sur 400 ans) de 40 à 140
  personnes selon les règles de mariage et la mortalité, ≈ 150 dans les cas sévères.
  Isolé (un modèle).
- Hill et al. 2011, Science 331:1286 : 32 sociétés, plus de 5 000 individus ; bande
  moyenne ≈ 28 adultes, la plupart non apparentés. Solide.
- Part des mariages hors de la bande, distance entre conjoints : non trouvé.

**Feux naturels**
- La foudre est la seule source naturelle constante ; volcans trop rares, combustion
  spontanée sans source (Bowman et al. 2011, qualitatif).
- Densité d'éclairs : 20 à 50 / km² / an dans les régions les plus orageuses (Afrique et
  Amérique centrales) ; tempéré et boréal non trouvés.
- Part des impacts qui allument un feu : de ≈ 0,02 % (gros feux boréaux, ESSD 2025) à
  0,2-1,75 % selon la région et la définition. Écart d'un ordre de grandeur, débattu.
- Canada : ≈ 8 000 feux par an, 45 % de foudre, 81 % de la surface brûlée (statistique
  officielle). Alaska : 93 % de la surface brûlée due à la foudre (1990-1996).
- Feux de foudre par 1 000 km² et par an selon le biome, saisonnalité : non trouvé
  (Tasmanie : maximum en été).

**Ce que cela implique (R)**
- **270 personnes sont dans la fourchette, pas dessous** : la viabilité simulée va de
  40 à 150, le réseau de Wobst de 175 à 475, la tribu de Birdsell vers 500. Le point 11
  du §19 est nuancé : le monde de développement se teste aux deux bouts (≈ 150 et
  ≈ 500 personnes, règle 11 B2), et l'extinction par manque de partenaires est une
  grandeur à mesurer, pas un risque à supposer.
- **Le feu naturel est assez fréquent pour être rencontré.** Ordre de grandeur, calculé
  et non mesuré : 3 600 feux de foudre par an au Canada sur ≈ 3,5 millions de km² de
  forêt (surface à sourcer) font ≈ 1 feu par 1 000 km² et par an. Une bande qui parcourt
  quelques centaines de km² en verrait un toutes les quelques années, plus souvent en
  savane sèche. La découverte vécue du feu (§20, point 4) n'a donc pas besoin d'être
  facilitée ; il faut seulement que le monde produise la foudre et le feu à leur
  fréquence, selon le climat et la saison.
- À sourcer encore : la densité d'éclairs par climat (cartes LIS/OTD), les feux de
  foudre par biome, l'exogamie.

### 20.2 Sources, suite (sourceur, 2026-11-23, session web)
Trois passes. Aucun article primaire n'a été lu en entier, sauf l'article sur les Agta. Le reste vient
d'extraits ou de seconde main.

**Foudre et feux**
- Canada, éclairs nuage-sol (réseau CLDN, 1999-2018, ECCC) : **0,5 à 1,5 éclair/km²/an** sur la plus grande
  partie du pays, nulle part plus de 3 (au plus 2,8 dans le sud-ouest de l'Ontario). Environ 2,25 millions
  d'éclairs par an, dont environ 900 000 en juillet, 580 000 en août et 480 000 en juin. Moins de 10 000 par
  mois de novembre à mars. Saison dans le Nord : de mi-mai à fin août ou mi-septembre.
- Maximum mondial, éclairs totaux (LIS/OTD, Cecil et al. 2014, de seconde main) : 160/km²/an dans l'est du
  bassin du Congo, 233 au lac Maracaibo. Rien n'a été trouvé pour l'Europe, la Scandinavie, la Sibérie ou la
  savane, ni pour le rapport entre éclairs dans les nuages et éclairs au sol.
- Canada, part de la foudre : **56 % des feux en 2023, 53 % en 2024, environ 93 % de la surface brûlée**
  (NRCan, de seconde main). Le §20.1 donnait 45 % (statistique plus ancienne). Les feux de plus de 200 ha
  font 3,1 % des feux (Stocks et al. 2002, 1959-1997).
- Europe (EFFIS, Land 2022) : environ 96,5 % de la surface brûlée a une origine humaine. La foudre allume
  13 à 15 % des feux en Finlande et en Autriche, moins de 1 % en Europe centrale. Forêt boréale 2012-2022
  (ESSD 2025) : 6 902 grands feux de foudre, dont 4 201 en Eurasie.
- Surface forestière du Canada : **369 Mha** (NRCan, rapport 2025). L'ancien chiffre était de 347 Mha,
  dont 270 Mha de forêt boréale ; l'écart viendrait d'un changement de méthode.
- Feux de foudre par 1 000 km² et par biome : **non trouvé**. L'ordre de grandeur du §20.1 se recalcule
  ainsi : environ 8 000 feux par an × 45 à 56 % ÷ 3,5 à 3,7 millions de km² donnent **≈ 1 à 1,3 feu de
  foudre par 1 000 km² et par an** au Canada (calcul, non mesuré). Avec environ 1 éclair au sol par km² et
  par an, cela fait de l'ordre d'**un feu pour 1 000 éclairs au sol** (≈ 0,1 %), dans la fourchette du
  §20.1 (0,02 à 1,75 %).

**Exogamie et mariage**
- Wik (Cape York, Australie ; Sutton et Rigsby, de seconde main) : **76 % des mariages relient deux
  dialectes différents**. C'est l'inverse d'une tribu dialectale endogame : le chiffre de Birdsell (≈ 85 %
  d'endogamie) n'a pas été trouvé.
- Hadza (Woodburn, généalogies 1959-1967) : très peu de mariages hors Hadza, sans pourcentage. Entre l'est
  et l'ouest du lac Eyasi, un peu moins d'une femme par an dans chaque sens.
- Agta de Palanan (lu en entier) : sur 80 mariages, 78 sans ancêtre commun connu. Un ménage réside en
  moyenne dans 6,7 des 15 camps au cours du temps. Aucune distance n'est donnée en km.
- !Kung (Lee, ch. 6) : les interdits de parenté et de nom excluent jusqu'aux trois quarts des conjoints
  possibles. Wiessner : 16 partenaires d'échange (hxaro) en moyenne, dans un rayon de 200 km. Ce ne sont
  pas des conjoints.
- Résidence après le mariage (Kelly 1995, tableau 7.2, N = 193, de seconde main) : patrilocale 51 %,
  matrilocale 15 %, autre 34 %. Marlowe 2004 : les chasseurs-cueilleurs sont plus souvent multilocaux et
  pas majoritairement virilocaux (pourcentages non lus).
- Wobst 1974 : réseau d'échange de conjoints « d'environ 500 personnes » ; tailles minimales simulées de
  79 à 332. Le « 475 » du §20.1 n'est pas confirmé.
- **Non trouvé** : la part des mariages hors de la bande et la distance entre conjoints en km. Articles à
  demander à l'utilisateur : Marlowe 2004 (DOI 10.1086/382256), Hill et al. 2011 et son supplément,
  Blurton Jones 2016 (chapitre « Marriage »), Sutton et Rigsby, Birdsell 1953 et 1958.

**Pour la session sim (correction de `GLOBE.md`, P12 M1b)** : Paris-Montsouris a une moyenne annuelle de
12,8 °C (normales 1991-2020, fiche Météo-France 75114001, lue). Pour Copenhague, la valeur n'est pas
encore lue : DMI la publie dans `dk_wwr_1991_2020.xlsx` (rapport DMI 21-11) ; pour le Danemark entier, on
trouve 8,3 à 8,7 °C, de seconde main. Paris-Copenhague mesure environ 1 000 à 1 030 km. Le gradient
terrestre vaut environ 1 °C pour 145 km entre 20° et 80° de latitude (manuel, de seconde main). Le quart
de méridien mesure 10 002 km. L'écart Paris-Copenhague serait donc de l'ordre de 4 °C : cela correspond
aux 30 km d'un globe de 300 km de rayon, pas de 150 km.

**Ce que cela implique (R)**
- La foudre et le feu ont un ordre de grandeur utilisable pour le boréal (environ 1 éclair au sol par km²
  et par an, environ 1 feu par 1 000 km² et par an, en été). Le tempéré et la savane restent sans chiffre.
  Le modèle du feu naturel (§20.4) peut se valider en ordre de grandeur sur le boréal seulement.
- L'exogamie n'est pas chiffrée. Le peu qu'on a (Wik 76 %, Agta presque sans consanguinité, résidence
  surtout patrilocale ou multilocale) dit que **les mariages entre groupes sont la règle**. Le monde de
  développement doit donc avoir plusieurs groupes en contact dès le départ. La viabilité à ≈ 150 et ≈ 500
  personnes (I.2) reste une grandeur à mesurer.

## 21. Rôles pour la remise en ordre (décision de l'utilisateur, 2026-11-23)

P11 est faite (session sim, `docs/domaines/interface/REPONSE-SIM.md`) : M1
`docs/domaines/monde/chantiers/GLOBE.md`, M2 `docs/domaines/performance/chantiers/COUT.md`.
En bref : la largeur des biomes ne suit pas le rayon (7 à 42 km partout) ; le coût par
humain-heure (1,3 à 2,0 ms) croît avec la population.

Partage **provisoire**, pour la remise en ordre seulement ; le partage définitif des
sessions (§9, question 9) se fixe après le plan de phases, quand J0 aura tracé les
frontières des modèles.
- **Session web** : la compilation au propre du cadrage (§6 à §21 et `IMAGINAIRE.md`),
  dans un fichier neuf `docs/CADRAGE-COMPILE.md`, sans chevauchement ni oubli. Elle ne
  touche pas l'inventaire.
- **Session sim** : l'inventaire de l'existant, dans `docs/INVENTAIRE.md` : chaque modèle
  (monde, flore, faune, humain et corps, technique, feu, climat, serveur), son niveau de
  détail, ce qu'il a validé (avec la mesure et le commit), son coût (M2), ce qu'on garde,
  remplace ou met de côté au regard du cadrage ; les chantiers gelés, chacun avec son
  état et sa branche ; les rouges connus ; la dette. Elle ne touche pas au cadrage.
- **Ensemble**, une fois les deux rendus faits : le plan de phases (J0 à J3).
- **Git** : `main` avance jusqu'à `web` par avance rapide (depuis `~/Cairn`) au début ;
  chaque session commite ensuite sur sa branche, la session web se rebase sur `main`
  avant de rendre.

**Retour de l'inventaire** (session sim, 2026-11-23, `docs/INVENTAIRE.md`), points à
traiter dans la compilation, non tranchés :
1. Le code compte 360 jours par an, le cadrage dit 365 (§6.2).
2. Le cerveau lit le monde en direct (`nearest_spring`, `edible_kcal`, `tile`) : la
   perception du §15.2 n'existe qu'en partie (la vue et le vent, pour le gibier).
3. Avec des vêtements dans le bagage (§19 point 6, §20 point 3), la prémisse de FRD
   (« humain nu ») tombe ; FB-2 reste sur la branche `fb2`.
4. Ordre de grandeur calculé, non mesuré : à 270 humains, ≈ 0,5 à 0,8 s par pas, soit
   ≈ 12 à 20 ans simulés par jour réel sur la VM.

## 22. Réponses de l'utilisateur sur la compilation (2026-11-23)

Questions posées en partie I.1 de `docs/CADRAGE-COMPILE.md`.
1. **Taille du globe** : la question n'est pas claire ; une maquette est demandée
   (`docs/domaines/interface/maquettes/globe-taille.html`, publiée :
   https://claude.ai/artifact/3VcXuCeb6AarJMTmz8h7yY).
2. **L'année** : 365 jours si ce n'est pas trop coûteux, sinon 12 mois de 30 jours.
3. **Versions publiques** : une version fixe, et des sauvegardes migrées d'une version à
   l'autre, pour ne pas redémarrer le monde à chaque fois.
4. **Remonter le temps** : à mesurer.
5. **Le rendu** : une 3D stylisée serait la plus agréable pour se promener, dans le même
   style pixel-art, à condition d'en connaître le coût.
6. **Les sessions** : deux sessions marchent bien (l'une sur la simulation, l'autre sur
   autre chose) ; une symbiose est possible malgré les 2 cœurs. Avis demandé.
7. **Le BRIEF** : on part du BRIEF et on le modifie, en disant clairement ce qui a changé.
8. Un tour de contradicteur sur la compilation et sur les réponses de la session sim
   (`INVENTAIRE.md`, P11 : `GLOBE.md`, `COUT.md`).

### 22.1 Analyse (R, à valider)
**L'année (point 2)**, lu dans le code (`web`, `4244847`). Le code n'a pas de mois : les
« 12 mois de 30 jours » ne sont qu'un commentaire de `crates/core/src/time.rs`. Tout passe
par `DAYS_PER_YEAR` (360), sauf des littéraux `360` dans 26 fichiers, surtout des tests et
des bancs (`fauna.rs`, `anomaly.rs`, `disease.rs`, `gathering.rs`, `memory.rs`,
`energy.rs`, `climate.rs`, `sim.rs`), et des conversions `365 / 360` dans les tests de la
faune. S'y ajoutent les dérivés : le solstice au jour 180, le départ au jour 135, des
fenêtres de jours, `HERD_OBS_DAYS` (43 occurrences de 90, 135, 165, 180, 225 dans 8 fichiers
de `sim`, à trier). Passer à 365 demande donc une journée plutôt que quelques heures. Le vrai coût est ailleurs : le monde change (il n'est plus le même au bit près), et
les modèles saisonniers validés (phénologie, rut, mise bas, jours de pousse) se revalident.
**R** : 365 jours, au moment où le monde change de toute façon, avec le globe (J2) : le coût
de revalidation est alors déjà payé, et les sources s'appliquent sans conversion. Pas
pendant J0, qui doit garder le même monde au bit près.

**Les versions (point 3)**. **R** : une version publique fixe sur de longues périodes. À une
mise à jour : instantané, migration, reprise. Conséquences à tenir :
- l'état du monde se sauvegarde dans un format versionné, et chaque changement de format
  vient avec sa migration et un test (un instantané migré reprend, ses invariants tiennent) ;
- une migration doit donner une valeur de départ à tout état nouveau (par exemple des
  croyances vides pour tous) : un régime transitoire est à prévoir, et il se voit ;
- l'histoire ne se rejoue plus depuis le début à travers une migration : le rejeu et les
  mondes « et si » partent des instantanés pris après elle ;
- un changement trop profond (le passage du monde plat au globe) ne se migre pas : un
  nouveau monde démarre, et l'ancien reste consultable.

**Le rendu 3D (point 5)**. Le client actuel : 8 500 lignes en canvas 2D (`iso_view.rs`
1 700, `figures.rs` 800, `decor.rs`, `buildings.rs`), aucune dépendance de rendu. Le canvas
2D a été gardé (`chantiers/ISO.md`) parce qu'il tenait la cadence de l'écran ; WebGL2 (par
`web-sys`, sans nouvelle crate, plutôt que `wgpu`, pour la taille du WASM) était le plan de
repli. Une 3D « pixel-art » se fait d'une manière connue : rendre la scène en basse
résolution (par exemple au quart), puis l'agrandir sans lissage ; une palette limitée
(celle de `STYLE.md`) appliquée dans le shader ; un contour tiré des écarts de profondeur
et de normale ; les humains, les bêtes et les arbres en sprites face à la caméra, ce qui
réutilise les dessins actuels. Ordre de grandeur, **estimé et non mesuré** : 2 000 à 4 000
lignes de client pour le terrain en maillage avec ses niveaux de détail, le globe, la caméra
libre et les sprites ; l'isométrique deviendrait un angle de la caméra 3D (les trois vues restent). Deux
limites : la VM n'a pas de carte graphique, donc la 3D ne se juge que sur la machine de
l'utilisateur (le rendu PNG natif ne vérifie plus ce que voit le navigateur) ; et un
téléphone d'entrée de gamme peut ne pas suivre. **R** : un essai court avant de décider,
hors du code du client : une page qui rend le vrai terrain de `worldgen` (une carte des
hauteurs exportée) en 3D basse résolution avec une caméra qui tourne autour d'un point, et
qui affiche ses images par seconde. 300 à 500 lignes, jugée sur les machines de
l'utilisateur (style et cadence). Seuil à écrire avant : la cadence de l'écran sur la
machine de référence, et au moins 30 images/s sur le téléphone de l'utilisateur, caméra en
mouvement, arbres et objets compris (§22.2, point 15).

**Les sessions (point 6)**. Ce qui se partage mal sur 2 cœurs, ce sont les travaux lourds
(compilation `--release`, construction WASM, bancs) ; `~/CHARGE_LOURDE` les fait déjà
passer un par un, et les bancs vont sur la Pi. La symbiose tient si les deux sessions n'ont
pas le même profil de charge et ne se bloquent pas l'une l'autre. **R**, à confirmer au plan
de phases :
- **session sim, « le monde et ses modèles »** : J0 (la découpe de `Sim::step` à
  comportement constant, le coût ventilé), puis le globe dans `worldgen` (J2), puis les
  modèles ; ses bancs tournent sur la Pi ;
- **session web, « la technique et le regard »** : J1, le bac à sable de la technique
  combinatoire, est hors du monde par définition : une crate neuve, sans toucher
  `crates/sim`, qui peut avancer en même temps que J0 ; puis la plateforme (d'abord ce qui
  montre J0 et J1), l'essai 3D, les vues du globe.
- La technique, cœur du projet, a ainsi une session à elle dès le départ (D1 du §2.3).
  Le point de jonction est J3, où le bac à sable entre dans le monde découpé : c'est là que
  les deux travaux se rejoignent, par une frontière de modèle que J0 aura tracée.

### 22.2 Débat (2026-11-23, contre-lecture de la compilation et des réponses de la sim)
Contradicteur sur `CADRAGE-COMPILE.md`, §6 à §22, `IMAGINAIRE.md`, `INVENTAIRE.md`, P11
(`GLOBE.md`, `COUT.md`). Chaque point, puis ma réponse.
1. **Le coût de la nature hors périmètre** : M2 mesure 25-57 µs par km²-heure sur 123-258 km²
   chargés autour des humains ; sur 85 000 km² de terres avec une nature active partout,
   cela ferait 2 à 5 s par pas, dix fois les humains. — **Retenu.** Mesure à faire avant de
   dimensionner : le banc `cout` avec le champ éveillé sur 100, 1 000 et 10 000 km².
2. **Le défaut n'est pas la Terre** : 4 000 km de l'équateur au pôle contre ≈ 10 000 ;
   l'option « région de la Terre » n'a pas été mesurée. — **Retenu.** La compilation et la
   maquette donnent la valeur de la Terre comme calculée (profil du générateur, R = 6 371 km),
   pas mesurée. L'analogie « Paris-Copenhague » de `GLOBE.md` est à revoir par la session sim.
3. **M1 mesure le générateur, pas un globe** : humidité et relief à échelle fixe, donc des
   bandes qui ne pouvaient pas suivre R ; photopériode et saisons non mesurées. — **Retenu.**
   La question de la taille porte d'abord sur la pente de température et sur les saisons ;
   mesures : aires des taches en 2D et durée du jour selon la latitude.
4. **L'horloge de Skeldon** : l'inventaire la garde branchée ; la compilation la range parmi
   les modèles fins gardés à part (§9.4, §10.7). — **Retenu**, question à l'utilisateur.
5. **L'inventaire n'a ni maillon ni graphe « qui lit qui »**, ni constantes par modèle, ni
   types de sim lus par le client. — **Retenu.** À faire avant le plan de phases (le cas 1 de
   §11.3 suppose ce graphe) ; c'est le territoire de la session sim.
6. **Le témoin de J0** : une découpe peut changer l'ordre de chargement des chunks et faire
   diverger le monde sans changer le comportement ; un témoin court peut ne jamais évincer.
   — **Retenu** pour le critère de J0 : figer le témoin (scène, horizon, seeds, empreinte
   journalière) et le voir échouer quand on change l'ordre d'éviction.
7. **Les versions sont devenues un hybride** (pause et nouveau monde au §18.4 ; version fixe
   et migration au §22 ; nouveau monde pour le passage au globe au §22.1). — **Retenu**, à
   faire signer.
8. **La migration suppose les instantanés qui font foi** (§19.9, ouvert), et la loupe ne
   rejoue plus au bit près à travers une migration. — **Retenu** : les deux décisions vont
   ensemble.
9. **Plafond implicite** : « 1 000 à 5 000 humains → villages de 200 au plus » confond la
   taille d'un village et la population du monde. — **Retenu**, corrigé.
10. **Deux contradictions** : « l'usage s'évalue par les propriétés » (IMA §2.2) contre §19.8 ;
    « feu entretenu » pour toutes les bandes (D.3) contre « certaines, par tirage » (§20.4).
    — **Retenu**, corrigé : §20.4 prime sur §20.3 pour le feu.
11. **L'en-tête de la compilation** : les §13 et §14 sont signés comme base, le détail reste
    à l'étape (d). — **Retenu**, corrigé.
12. **La portée de M2** : 2 seeds, une saison, une charge de 1,9 à 2,8 sur 2 vCPU, 160 humains
    au même foyer ; et 270 n'est plus le bon point (on vise 150 et 500). — **Retenu.**
    Mesure : machine calme, 4 seeds, 40, 160 et 500 humains répartis entre plusieurs foyers,
    été et hiver.
13. **L'estimation de l'année** oubliait les dérivés (solstice au jour 180, jour 135…). —
    **Retenu**, corrigé au §22.1 ; la conclusion (365 jours au passage au globe) ne change pas.
14. **J1 côté web en parallèle de J0** : J1 fixerait seul ses types avant l'architecture (d),
    et c'est du code de simulation, hors du territoire web. — **Retenu**, question à
    l'utilisateur.
15. **L'essai 3D** : une carte des hauteurs n'atteint pas le goulot connu (les arbres un par
    un, les objets de §13) ; la 3D pixel-art scintille en mouvement ; aucun téléphone n'est
    nommé ; « l'isométrique remplacé » contredit les trois vues. — **Retenu.** L'essai porte le
    terrain **et** les arbres et objets en nombre réel, se juge caméra en mouvement, sur les
    machines de l'utilisateur ; l'isométrique devient un angle de la caméra 3D, les trois vues
    restent.
Axes retenus : écrire à côté de chaque mesure de cadrage le régime cible (surface réelle,
nature partout ou sous périmètre) ; rendre le graphe des modèles avant le plan de phases ;
un tableau des décisions qui se remplacent dans la compilation.

## 23. Décisions de l'utilisateur sur le §22 (2026-11-23)

1. **Le globe a 300 km de rayon** : une planète entière, aucun bord, des régions
   cohérentes ; une pente de température plus raide que sur Terre est acceptée comme
   l'échelle du monde (≈ 21 fois la Terre à 300 km, mesuré par M1 : ≈ 3,5 °C sur 30 km vers
   le nord). Avec 30 % de terres : ≈ 340 000 km² de terres, et ≈ 470 km de l'équateur au pôle.
2. **Les versions** : l'hybride est validé (version fixe, sauvegardes migrées, nouveau monde
   seulement si la migration est impossible). La loupe ne regarde pas à travers une
   migration : écart accepté.
3. **Le corps humain reste dans une simplicité réaliste**, affiné plus tard. L'horloge de
   Skeldon est mise à part, comme les couches thermiques : elle sert de référence dans les
   bacs à sable, et un modèle simple la remplace dans le monde. Comme tout changement de
   comportement, après J0.
4. **J1 va à la session web.**
5. **L'essai 3D est lancé** (session web, `docs/domaines/interface/chantiers/E3D.md`).
6. **Les demandes à la session sim** sont écrites : P12 dans
   `docs/domaines/interface/PROTOCOLE.md`.

**Conséquence à mesurer d'abord** (§22.2, point 1) : avec 340 000 km² de terres et une nature
active partout au coût mesuré par M2 (25 à 57 µs par km²-heure), un pas coûterait 8 à 19 s.
Il faut donc soit une nature bien moins chère par km², soit une nature agrégée loin des
humains (§9.4, §10.6). La mesure M3 de P12 le dira.

**Où reprendre** : (1) P11 faite (§21) ; sources de la foudre, des feux et de l'exogamie complétées au
§20.2 (restent : feux par biome, exogamie chiffrée, articles à demander) ; inventaire du client et du
serveur fait (`docs/domaines/interface/INVENTAIRE-CLIENT.md`, session web) ; (2) compilation faite (`docs/CADRAGE-COMPILE.md`, session web ; questions ouvertes en
partie I) ; (3) inventaire fait (`docs/INVENTAIRE.md`, retour ci-dessus) ;
(4) réponses au §22, débat au §22.2, décisions au §23 ; P12 à la session sim ; essai 3D (E3D) ; puis plan de phases et priorités (J0 à J3), BRIEF modifié en le disant ; puis maquette de la plateforme,
architecture et migration. Rien ne se construit avant que la session sim ait fini et
que les deux sessions aient mis en commun.

## 24. Décisions de l'utilisateur avant le plan de phases (2026-11-23, soir)

1. **Organisation** : la session sim reprend la main et **pilote la session web** : elle lui
   envoie ses tâches par message, la session web travaille sur `web` dans `~/Cairn-web`, la
   session sim relit son rendu et l'intègre dans `main` (avance rapide). Remplace le partage
   « ensemble » du §21 pour le plan de phases : la session sim l'écrit, la session web y
   contribue sur son territoire.
2. **Rendu** : la **3D pixel-art** est retenue (I.1, question 2) ; l'isométrique devient un
   angle de la caméra 3D.
3. **Le mode local du client est retiré** (`INVENTAIRE-CLIENT.md` §4) : le serveur porte le
   monde, les bacs à sable passent par la plateforme, le client ne dépend plus que du
   protocole, des fonctions pures et de `worldgen`.
4. **J0 commence dès le plan validé**, avant l'étape d'architecture (d) : à comportement
   constant, c'est lui qui trace les frontières des modèles dont (d) a besoin.
5. Par défaut (recommandation non contredite, I.1 question 3) : l'année passe à **365 jours
   avec J2**.

**Où reprendre** : plan de phases dans `docs/PLAN.md` (session sim), contribution de la
session web demandée (critères de J1, plateforme minimale pour J0 et J1, coût du retrait du
mode local).

## 25. Débat (2026-11-23, contre-lecture du BRIEF v2)

Contradicteur sur `docs/BRIEF.md` v2 (`2b279a7`), contre le compilé, §23-§24, le plan et `brief-v1`.
1. « La nature dort… loin des humains et des regards » présenté comme décidé (seuil de P12, non signé ; « des regards »
   contre le déterminisme et le multijoueur ; 19 s calculé, pas mesuré) — **retenu** : BRIEF §2.5 passe en [ouvert],
   « regards » retiré, PLAN §6 corrigé ; question à l'utilisateur.
2. Recommandations de I.2 données pour décidées (milieu non agent, abri fonction, usages des besoins) — **retenu** :
   marquées [R] ; l'anti-pattern « liste d'usages » retiré.
3. « Pas par une formule de pression posée » sans source ; tension surplus/oisiveté de la v1 disparue — **retenu** :
   la pression est un maillon de la boucle ; la tension de la v1 gardée comme hypothèse à mesurer.
4. Humains simulés un par un perdus ; « 200 au plus » à côté de « aucun plafond » — **retenu** : rétablis, 200 =
   échelle attendue, pas une limite.
5. Écart de la loupe à la migration, ancien monde consultable, expériences 3 et 4 inversables, perdus — **retenu**.
6. Tableau inexact (états du code attribués à la v1), lignes absentes (VPS 8 Go, persistance, Chronique), abandons
   muets (clans, cuivre et étain, « deux seeds, deux histoires ») — **retenu** : colonne v1 corrigée, lignes ajoutées,
   intentions de la v1 gardées (§4.5, §9).
7. Contradictions avec le PLAN (brouillon) et le compilé (I.1, J, F.1) — **retenu** : plan marqué validé, compilé mis
   à jour (I.1 q2-q3, F.1, J).
8. « Non déterministe », 365 jours au présent, isométrique sans date, `CLAUDE.md` périmé — **retenu** pour les trois
   premiers ; `CLAUDE.md` entre dans le ménage (PLAN §11, point 3).
Axe « statut de chaque affirmation » : **retenu** (marques [R], [ouvert]). Deuxième tour : non nécessaire, aucun point
écarté.

## 26. Décisions de l'utilisateur (2026-11-23, nuit)

1. **La nature loin des humains** : préférence pour **une nature bien moins chère par km², éveillée partout**. La
   viabilité des deux voies (moins chère partout ; agrégée loin des humains) se **mesure** avant de trancher, à
   l'étape d'architecture ; si la nature moins chère tient le coût du globe, elle l'emporte.
2. **Le ménage** (`docs/PLAN.md` §11) : validé en entier.
3. **Les branches distantes** : supprimées (5 sur `origin`, 17 sur la Pi) ; les non fusionnées gardées sous
   `archive/<nom>` (`archive/pi-som`, `archive/pi-som2` pour les variantes de la Pi), étiquettes poussées sur
   `origin` avec `brief-v1`.

## 27. Décisions de l'utilisateur sur l'architecture (d) (2026-11-24)

Sur le projet `docs/ARCHITECTURE.md`, contredit, et la mesure DET (`docs/domaines/serveur/chantiers/DET.md`) :
1. **Le rejeu entre machines** : la façade `cairn_core::math` sur la crate `libm` (version épinglée, `f64` et `f32`,
   méthodes de la plateforme interdites par clippy). Un monde se rejoue sur toute machine. Conditions : le coût sur
   T0 et sur M3 ne dépasse pas +5 %, et les distributions d'`acceptation` ne bougent pas dans le même sens sur
   4 seeds. Sinon, retour à la glibc et rejeu sur la machine productrice.
2. **La vitesse visée du monde public** : **1 an simulé par jour réel, avec quelques centaines d'humains** (≈ 10 s par
   heure simulée sur la VM). La nature du globe doit coûter au moins 7 fois moins cher qu'en M3 : on mesure d'abord la
   voie A (même nature partout, moins chère).
3. **Un objet porté a une identité** (il s'use, se perd, se donne, se transmet) ; la matière brute reste un stock
   par maille.

## 28. Décision de l'utilisateur sur la nature du globe (2026-11-24)

Sur la mesure de la voie A (`docs/domaines/faune/chantiers/VOA.md`) : ×1,7 sans changer le monde, ×2,2-2,8 au mieux,
la cadence ≈ 3 % à la densité de meutes de l'équilibre, la faune individuelle du globe hors de la mémoire de la VM.
1. **La voie B** : la nature est **agrégée par maille loin des humains** et **individuelle près d'eux** (ARCHITECTURE
   §5). D'abord les mesures : le coût du réveil d'une maille, l'écart entre nature agrégée et nature individuelle sur la
   même surface. Les leviers au bit près de VOA restent sur `main`.

## 29. Décision de l'utilisateur sur la nature loin des humains (2026-11-24)

Sur le pré-mortem d'AGR (`docs/domaines/faune/chantiers/AGR.md`) : la maille dormante de CHA-5 n'est qu'un compte
rattrapé à la demande, sans échange entre mailles ni prédateurs.
1. **Une nature agrégée vivante** : toutes les mailles du globe rejouées chaque jour ; les échanges entre mailles
   (dispersion, migration, feu naturel, loups) se construisent un par un, chacun en chantier séparé. L'individuel
   reste près des humains.
2. **Le regard** : loin des humains, des bêtes tirées de la densité de la maille, les mêmes pour tous, sans effet sur
   la simulation (session web).
3. Le banc de nature individuelle à 100 000 km² est abandonné : ce régime n'existera pas.

## 30. Décisions de l'utilisateur après la contre-lecture d'AGR-0 (2026-11-24)

1. **Avant J2, un domaine fini fixé sans les humains** : un monde de développement à bords fermés (BRIEF §2.2), toutes
   ses mailles créées au jour 0 et rejouées chaque jour ; sur le plan infini, l'ensemble des mailles dépendait du
   chemin des humains. J2 n'en changera que la forme.
2. **Le feu naturel** (une chance globale par jour, placée près d'un humain) : chantier séparé, FNA, après AGR-1.

## 31. Décisions de l'utilisateur sur la règle du domaine fini (2026-11-24)

Sur AGR-1 (`docs/domaines/faune/chantiers/AGR.md`, « AGR-1 — le domaine fini ») :
1. **Le bord est la mer** : le domaine est une île ; au-delà, de l'océan (infranchissable et non potable, comme
   aujourd'hui).
2. **200 × 200 km** par scène (10 000 mailles de 4 km²).
3. **Un carré** aligné sur les mailles.
4. **Centré sur le foyer** de la scène, choisi par la seed avant tout humain ; un domaine par scène.
5. **La mer est un bord, pas un climat** : de l'eau infranchissable et non potable au-delà du bord ; l'intérieur garde
   exactement le terrain d'aujourd'hui (l'humidité n'en tient pas compte). Le climat insulaire viendra avec J2.
6. **Les terres dans le protocole** (2026-11-24, après la clôture d'AGR-1) : `Hello` porte les terres du domaine pour
   que le client peigne la mer au-delà du bord ; confié à la session web (protocole, serveur, client), relu et intégré
   par la session sim.

## 32. Décisions de l'utilisateur après la run longue au bord (2026-11-25)

Sur AGR (`docs/domaines/faune/chantiers/AGR.md`, « Run longue au bord — mesuré », « La vague des gazelles », débat du
2026-11-25) :
1. **Des niches par taille** : chaque herbivore mange surtout sa part de la végétation selon sa taille (principe de
   Jarman-Bell, à sourcer), au lieu d'un fourrage commun où toutes les espèces prennent la même part. Mécanisme absent
   aujourd'hui ; chantier de type B (règle 11).
2. **Un rodage avant le jour 0** : le domaine vit seul un temps fixé, sans humains, avant le jour 0, et part de son
   propre régime, sans cible. Son régime dépend des niches : le rodage vient après elles.
- **Ordre** (contre-lecture) : niches, rodage, porte B des loups (mortalité de fond séparée de la prédation, sources du
  2026-11-25), recolonisation entre mailles (à l'échelle du domaine vital), FNA ; la run jumelle sans mer en dernier.
3. **Le découpage des niches** (2026-11-25, après lecture des sources fournies par l'utilisateur) : le fourrage d'une
   maille en **vivant** (vert, riche, pousse à la saison) et **mort** (pauvre, reste l'hiver, se dégrade) ; une qualité
   minimale par espèce selon sa taille (la gazelle ne mange que le vivant, l'aurochs les deux). Les vitesses manquantes
   (vivant → mort, disparition du mort) en fourchette, banc aux deux bouts. Chantier NIC
   (`docs/domaines/faune/chantiers/NIC.md`) ; le rodage est DEP-a.

## 33. Décisions de l'utilisateur après NIC (2026-11-25)

NIC (`docs/domaines/faune/chantiers/NIC.md`) mesuré : le partage herbe jeune / herbe ancienne ne joue pas dans le champ
sans prédateurs (les aurochs quadruplent, le fourrage baisse de 10 à 35 fois, l'ancien disparaît ; N300 = témoin à 1 %
près sur 4 seeds × 2 climats). Le seuil écrit avant disait retrait.
1. **NIC retiré du code**, à rouvrir quand quelque chose tient les aurochs.
2. **Ordre** : la porte B des loups (mortalité de fond séparée de la prédation) passe **avant** le rodage (DEP-a) ;
   puis le rodage, la recolonisation, FNA ; la run jumelle sans mer en dernier.
3. **La persistance de l'herbe de l'année** (300 j contre 80-210 sourcés sur deux relevés) : porte B à part, après les
   loups.

## 34. Décisions de l'utilisateur sur la porte B des loups (2026-11-25)

Sur LOU (`docs/domaines/faune/chantiers/LOU.md`) : la porte B passe (au champ, la prédation fait 0 % des morts
naturelles, contre 31 à 75 % dans les sources) ; mais à densité réelle (≈ 0,055 loup /km², ≈ 90 kg de viande /km² /an),
des loups ne tiennent aucune des densités du champ sans loups (aurochs 25-61 /km², cerfs 15-58 /km² à l'an 50) : ce qui
les fixe est en amont, dans le fourrage (pré-mortem, points 4 et 6).
1. **L'herbe d'abord** : la persistance de l'herbe de l'année (300 jours en place, 80 à 210 sourcés), en porte B à part
   (chantier HER, domaine `flore`), **avant** les loups.
2. **La forme des loups loin des humains** : des **meutes entières** sur tout le domaine, avec leurs lois actuelles ;
   loin des humains, elles vont de maille en maille et chassent dans le compte de la maille. Vérifiée d'abord contre le
   modèle fin sur la même boîte (étape B0).
- **Ordre** : HER, puis LOU (plafond d'effet des loups dans le modèle fin, B0, puis la voie B), puis le rodage (DEP-a),
  la recolonisation, FNA ; NIC à rouvrir selon ce que l'herbe et les loups laissent ; la run jumelle sans mer en dernier.

## 35. Décisions de l'utilisateur sur HER (2026-11-25)

HER (`docs/domaines/flore/chantiers/HER.md`) : la porte B lue ne passe pas (le 300 constant est entre la perte rapide
d'automne, τ 100-270 j, et la perte lente d'hiver, τ 230-2 700 j, toutes de seconde main ; aux deux bouts, le signe de
l'effet change). **L'utilisateur ouvre HER quand même** (dérogation à la règle 11, notée ici).
1. **Forme** : deux vitesses de perte, rapide les jours au-dessus du seuil de pousse (5 °C, température du jour), lente
   en dessous.
2. **Valeurs** : le milieu des fourchettes (≈ 180 j au chaud, ≈ 600 j au froid), après le banc aux deux bouts.
3. **Portée** : tout le fourrage (herbe, rameaux, lichen), un seul stock par maille ; rameaux et lichen non sourcés.

## 36. Décisions de l'utilisateur après LOU (a) (2026-11-26)

LOU (a) (`docs/domaines/faune/chantiers/LOU.md`, « mesuré » et « contre-lecture ») : dans une boîte forêt + prairie,
cerfs et aurochs ne coexistent pas, même sans prédateurs ; hors habitat, `habitat_factor` (0,6) est au-dessus de
l'entretien (≈ 0,585) et le gibier pâture sans regarder le biome. La condition de réouverture de HAB (2026-11-10 :
« une espèce présente là où elle ne devrait pas ») est remplie.
1. **L'habitat d'abord** : HAB rouvert (`docs/domaines/faune/chantiers/HAB.md`), avant B0 et la voie B de LOU.
2. **Ce qui sépare les espèces est leur régime**, sourcé : ce que chacune mange (feuilles et rameaux, herbe) ; le
   biome n'agit qu'à travers ce qu'il fait pousser. À sourcer avant tout code.

## 37. Décisions de l'utilisateur sur la forme de HAB (2026-11-27)

HAB (`docs/domaines/faune/chantiers/HAB.md`, étapes 2-2c) : hors habitat, une bête trouve 0,6 de sa ration, au-dessus
de son entretien ; le troupeau sauvage pâture vers une sonde tirée au hasard.
1. **La pâture d'abord** : (a) le troupeau évalue ses sondes selon ce qu'il peut y manger, avec le facteur actuel,
   mesuré seul ; puis (b) le régime par type de fourrage (énergie par kilo selon l'espèce, ingestion compensatrice
   bornée par la panse, le régime comme sortie).
2. **Des stocks par type de fourrage** (herbe ; feuilles et rameaux) dans chaque maille pour (b) : la règle « un seul
   stock par maille » (§35.3) est revue.
3. **Critère** : cerfs et aurochs coexistent dans la boîte mixte et dans la boîte aux espèces échangées, sur 4/4 seeds,
   à 30 ans, sans prédateurs, chacun majoritaire dans son biome.

## 38. Décisions de l'utilisateur sur HAB (b) (2026-11-28)

HAB (b) (`docs/domaines/faune/chantiers/HAB.md`, « HAB (b) — lecture et forme proposée ») : aucune valeur chiffrée de
l'herbe et du brout pour un bovin et un cerf (`docs/domaines/faune/SOURCES.md`, 2026-11-28) ; la porte B ne passe pas
sur les entrées. **L'utilisateur ouvre HAB (b) quand même** (dérogation à la règle 11, notée ici).
1. **Forme** (celle du §37.1, détaillée par Claude dans `HAB.md` et présentée avec les questions ; l'utilisateur n'a
   tranché que l'ouverture et les valeurs) : deux stocks par maille, herbe et brout ; chaque espèce mange d'abord le fourrage qui lui rapporte le
   plus, puis l'autre dans ce qui reste de sa panse (1,15 fois la ration) ; satiété = énergie ÷ besoin ; le régime est
   une sortie ; `habitat_factor` quitte le calcul.
2. **Valeur du fourrage le moins adapté** (le cerf et le renne sur l'herbe, l'aurochs et la gazelle sur le brout) :
   **0,45 à 0,75**, banc aux deux bouts.
3. **Part d'herbe par biome** : forêt tempérée **0,2 à 0,5** (deux bouts) ; prairie, steppe, savane 0,85 ; taïga 0,2 ;
   toundra 0,35 ; déserts 0,3. Renne mangeur de brout comme le cerf, gazelle mangeuse d'herbe comme l'aurochs.

## 39. Décisions de l'utilisateur après la mesure de HAB (b) (2026-11-29)

HAB (b) (`docs/domaines/faune/chantiers/HAB.md`, « HAB (b) — mesuré ») : critère du §37.3 tenu au bout bas (8/8), tombé
au bout haut ; (a) seul l'atteint vers l'an 32.
1. **(b) gardé au bout bas** (valeur du fourrage le moins adapté 0,45 ; forêt à 0,2 d'herbe), sous réserve du contrôle
   hors boîte (B5). Le régime trop pur des cerfs de forêt est un chantier à part.
2. **Prochain pas** : corriger la demande d'hiver du cerf (il prélève sa ration entière et n'en profite qu'à son
   appétit), avant LOU.

## 40. Décision de l'utilisateur après la mesure de HIV-1c (2026-11-30)

HIV-1c (`docs/domaines/faune/chantiers/HIV.md`, « HIV-1c », mesuré) : le critère du §37.3 reste tenu (8/8) ; cerfs de
forêt +12 à +31 % sur 6 boîtes sur 8 (moyenne des ans 21-29) ; sur la boîte échangée de 7 et de 2024, les cerfs de
prairie perdent 16 à 23 % au profit des aurochs, parce que le partage, au prorata des demandes, donne moins au cerf qui
demande moins en fin d'hiver. Contrôle hors boîte de HAB (b) (B5) tenu.
1. **HIV-1c gardé** ; T0 refigé à `e58d29c`.
2. Le partage au prorata de la demande rejoint le chantier à part du régime du cerf quand l'herbe manque (§39).
3. Prochain pas : LOU (§34).

## 41. Décisions de l'utilisateur sur la voie B des loups (2026-12-01)

LOU (b) (`docs/domaines/faune/chantiers/LOU.md`, « référence de B0 mesurée » et contre-lecture) : dans le modèle fin,
l'effet des prédateurs dépend du monde (cerfs −60 % et forêt presque prise par les aurochs sur 42, effet nul sur 7 et
2024) ; sur 42, le report passe par le partage du fourrage au prorata de la demande (ouvert, §40.2).
1. **Ordre : la voie B maintenant**, **jugée au mécanisme** : B0 compare voie B et modèle fin par la réponse
   fonctionnelle (prises par prédateur selon la densité de proies, par maille) et la réponse numérique (jeunes et morts
   des meutes selon les prises), avec le même instrument des deux côtés ; le signe de l'effet sur les effectifs vient
   ensuite, tolérance écrite avant. Le partage du fourrage et le choix de la proie selon le gain viennent après.
2. **Loups et lions** dans la voie B, avec la répartition par biome du modèle fin.
3. **Meutes au jour 0 posées selon les proies** : une meute par surface au prorata du gibier de chaque région (comme
   dans les boîtes, une par ≈ 200 km²) ; naissances, dispersion et morts font la suite.

## 42. Décisions de l'utilisateur sur la forme de la voie B (2026-12-01)

LOU (c) (`docs/domaines/faune/chantiers/LOU.md`, « lecture du code et forme de la voie B ») : loin des humains, une meute
rencontre un compte avec la probabilité `1 − exp(−G · A)` (groupes par km², aire vue par `perceives`).
1. **Taille des groupes d'un compte** : celle que le modèle fin produit pour chaque espèce, relevée par l'instrument et
   figée avant B0.
2. **Immigration des meutes retirée quand un domaine est posé** ; gardée sans domaine (tests, anciennes scènes).
3. **Dispersion sur la terre ferme**, 16-40 km gardés (même direction, distance raccourcie jusqu'à la terre), en étape à
   part avant la run sur l'île ; la distance réelle (80-160 km) en chantier à part, après lecture des sources.

## 43. Décisions de l'utilisateur après la référence fine des meutes (2026-12-01)

LOU (c) (i) (`docs/domaines/faune/chantiers/LOU.md`, « référence du modèle fin mesurée » et débat) : à découvert, la
meute affamée trouve 3-11 % des cerfs et 14-40 % des aurochs qu'une rencontre sur gibier immobile lui donnerait ; la
part des troupeaux perçus perdue (territoire) suit le nombre de loups.
1. **Corriger le modèle fin avant la voie B**, en étapes séparées (test vu échouer, mesure) : (1) à portée égale, la
   rencontre ne dépend plus de l'ordre des pas ; (2) l'errance reste dans le territoire de la meute, qui rétrécit quand
   les meutes se serrent. Puis la référence refaite, puis B0.
2. **La fuite à distance est gardée et sourcée** : distances d'alerte réelles du cerf et de l'aurochs (bison, wapiti)
   face au loup, et un taux de rencontre de terrain (rencontres par loup et par jour), qui jugera si le modèle compte
   la fuite deux fois avec le taux de réussite de terrain. Les rayons d'alerte ne changent que si la source le dit.

## 44. Décisions de l'utilisateur sur le territoire des meutes (2026-12-02)

LOU (c2) (`docs/domaines/faune/chantiers/LOU.md`, « (c2) mesuré » et débat) : chez elles, les meutes se serrent
(territoires de 10-15 km², 1,2 à 4 fois trop de prédateurs par tonne de gibier) ; (c2) est gardé.
1. **Un territoire qui naît de l'usage**, en trois étapes séparées, chacune testée et mesurée : (1) la meute marque où
   elle passe (marques de 2-3 semaines, sourcées), le territoire est la terre où sa marque est la plus fraîche, il
   remplace le partage au centre le plus proche (`owns`) ; (2) le dispersant s'installe hors des terres marquées ;
   (3) deux meutes qui se croisent se battent, risque de mort par rencontre tiré du terrain (Yellowstone : 12 morts pour
   121 rencontres). Aucune taille de territoire posée.
2. **Banc** : d'abord, en étape à part, la boîte laisse partir pour de bon le dispersant qui en sort (émigré) ; on y
   compare pas à pas ; la densité des meutes se juge ensuite sur l'île.

## 45. Décisions de l'utilisateur après (c1)-(c5) (2026-12-03)

LOU (`docs/domaines/faune/chantiers/LOU.md`, « (c5) mesuré » et débat du 2026-12-03) : les corrections du modèle fin
des meutes sont faites et testées, mais leur effet sur la densité a été lu dans une phase de croissance, sans bruit
connu ; la mortalité de fond du loup compte deux fois la faim et la lutte.
1. **L'outil de mesure d'abord** : runs jumelles (tirage de la faune séparé du monde) et jugement sur un niveau (60 ans,
   médiane et minimum des 15 dernières années) ; mesurer le modèle actuel (4 seeds × 2 jumelles) pour connaître le
   bruit et le niveau des loups ; ensuite la mortalité de fond, la référence fine et B0.
2. **La mortalité de fond ne compte pas l'homme moderne** : maladies, accidents, vieillesse ; ni faim, ni lutte, ni
   piégeage ou chasse ; la part des causes humaines est à sourcer. Les humains de Cairn tueront des loups par leurs
   propres actes s'ils le font.

## 46. La mort en dispersion d'abord (2026-12-04)

LOU (« Bilan fermé de la boîte ») : dans la boîte, les prédateurs sortent surtout par émigration (45-55 % des sorties),
puis par le fond (30-45 %) ; la faim et la lutte 5-20 %. Leur nombre vient de la portée, de la part qui disperse
(75 % / 8 %) et du fond, pas de la nourriture ; sur l'île, rien ne tuerait un dispersant.
1. **La mort en dispersion d'abord** : mécanisme réel absent ; un dispersant qui cherche un pays libre risque la mort
   (à sourcer, porte B aux deux bouts). La part qui disperse reste 75 % / 8 % pour l'instant ; qu'elle naisse de l'usage
   (nourriture par loup, taille de la meute) reste ouvert pour après.
2. **Les dispersants voyagent** (même jour, après les sources : hors homme moderne, un dispersant meurt comme un
   résident ; une constante ne tuerait que 1-2 % d'entre eux) : ils deviennent une petite meute sans territoire qui erre
   jusqu'à un pays libre, chasse à son effectif, croise les résidents ; leur mort naît de ce qu'ils vivent (règle 10).

## 47. Les meutes naissent de la rencontre de solitaires ; la voie B se juge sur l'île (2026-12-05)

LOU (« Les dispersants voyagent », mesuré, et débat du 2026-12-05) : la boîte garde ses dispersants, mais la meute fille
se pose sur la première maille sans marque fraîche, une fois sur deux à moins de 8 km de sa mère, après 2-4 jours
(terrain : 90-130 km, des semaines à des mois) ; les prédateurs triplent avant que les cerfs cèdent (4/4). La boîte de
1 024 km² laisse sortir la moitié des dispersants et cache leur distance et leur sort.
1. **Les dispersants partent seuls ; une meute naît de la rencontre de deux solitaires sur une terre sans marque.** Le
   nombre de meutes naît des rencontres, de la chasse en solitaire et des morts de route ; « partir en groupe » cesse
   d'être posé.
2. **La voie B se juge sur l'île** (personne n'émigre), comme la densité (§44.2), plus dans la boîte.
3. **Correction le même jour** : sur l'île, loin des humains, le modèle fin des meutes ne voit pas les troupeaux en
   comptes ; y juger les meutes demande d'abord la voie B (plusieurs jours). **La boîte fermée d'abord** : le bord du
   disque devient une côte (personne n'émigre) ; témoin puis solitaires dans le modèle fin ; la voie B et l'île ensuite,
   en recopiant un modèle fin corrigé.

## 48. Les morts loup par loup ; le loup seul se fixe (2026-12-06)

LOU (pré-mortem des solitaires) : l'effectif continu fait vivre un solitaire de sa marge au-dessus d'un loup et laisse
stérile un couple tombé sous 2 ; la rencontre de deux errants à 0,4 km est rare et dépend du pas de temps.
1. **Les morts sont des loups entiers**, tirés au hasard avec les mêmes taux moyens, pour toutes les meutes ; changement
   à part, mesuré contre son témoin, avant les solitaires.
2. **Le loup seul se fixe** : un solitaire sur une terre libre s'y fixe et marque ; un autre solitaire qui croise ses
   marques le rejoint et la meute naît (seul, il ne met pas bas). Précise §47.1.

## 49. Les lions partent en groupe ; le territoire selon les proies (2026-12-07)

Après le banc des trois variantes (`LOU.md`, 1a27995) : des lions des cavernes vivent dans la boîte fermée sur 3 seeds
sur 4 et le code leur appliquait les solitaires, que §47 ne décidait que pour les loups ; les solitaires ne retiennent
pas les prédateurs (cerfs sous 300 têtes aux ans 26-33 contre 23-28) ; un loup s'installe sur la première maille libre
de 4 km², à 6-10 km de sa meute, sans lien entre la taille du territoire et ce qu'il nourrit.
1. **Les lions dispersent en groupe**, comme une coalition de jeunes mâles ; les solitaires et la rencontre ne valent
   que pour les loups. Les runs (c) sont refaites.
2. **Prochain pas : le territoire selon les proies**, dans le modèle fin : un territoire grandit quand ses proies sont
   rares, ce qui éloigne l'installation et borne le nombre de meutes. Le lien est sourcé d'abord, puis mesuré contre le
   modèle en place ; la voie B attend.
3. **Premier mécanisme du territoire : la faim passe la frontière** (décision du même jour). Une meute affamée franchit
   les marques voisines pour chasser ; les rencontres finissent en lutte (règle en place) : l'aire naît de la faim et
   des combats aux limites. « On fonde là où l'on mange » et « fonder exige de la place » restent possibles ensuite,
   un mécanisme à la fois.
4. **L'audace est une sortie qui dure** (pré-mortem, même jour) : la meute qui ose garde sa sortie jusqu'à son repas ou
   jusqu'à son retour sur ses terres, au lieu d'un tirage à chaque heure.
5. **L'intruse ne marque pas** : en sortie chez une voisine, la meute chasse sans marquer ; la terre reste à sa
   propriétaire, le domaine parcouru grandit sans conquête. Plusieurs marqueurs par maille restent possibles plus tard.
6. **Les lions suivent la même règle** que les loups ; les résultats se lisent espèce par espèce.

## 50. Point de cap de LOU : le modèle fin en pause (2026-12-09)

Banc de la frontière (`LOU.md`, deb2905) : au niveau 1, les cerfs tiennent sur 4/4 seeds et les domaines vitaux
doublent ; au niveau 0,2, presque rien ; les lions éliminent les loups sur 3 seeds sur 4 (lutte entre espèces non
sourcée) ; garde-fou : 4 prédictions réfutées, échéance du jour.
1. **Le modèle fin est mis en pause**, figé comme référence de la voie B, **avec la frontière au bout haut** (niveau 1
   par défaut) ; dérogation à la règle des deux bouts (règle 11 B.2), comme HER. La lutte et les marques entre loups et
   lions, la densité des aurochs et les autres limites sont écrites dans `LOU.md` et restent hors du chantier.
2. **LOU est recadré sur la voie B** (son but de départ, §34.2, §41) : échéance, critère de fin et profondeur à écrire
   au nouveau bloc `## Cap`.
3. **Critère de fin de LOU (voie B)** : dans la boîte fermée (4 seeds × 2 tirages), la voie B reproduit la réponse
   fonctionnelle et la réponse numérique du modèle fin dans la tolérance écrite avant B0 (sur le bruit des jumelles),
   avec le même signe d'effet sur les effectifs ; puis une run de 60 ans sur l'île tient sans dérive, coût par pas
   mesuré. **Budget** : 7 jours, échéance le 2026-12-16.

## 51. La voie B : la fuite, les groupes du compte, les seuils de fin (2026-12-09)

LOU (`docs/domaines/faune/chantiers/LOU.md`, « Voie B — conception et tolérance de B0 », pré-mortem et forme figée hors
échantillon) : la rencontre en espérance de §42 trouve 23 à 101 % de proies de trop ; avec la fuite, 57-89 % des heures
affamées tombent à ±15 % du modèle fin là où les aurochs dominent, mais 26-65 % seulement là où les cerfs sont nombreux,
faute de connaître le nombre de groupes d'un compte.
1. **La fuite entre dans le compte** (ajout à §42) : après une attaque, la place est vide tant que la meute n'a pas
   bougé ; à l'arrivée, les groupes qui l'ont vue venir sont partis. Les seules portées du modèle fin, aucune constante
   nouvelle. Un bras « rencontre seule » sur une seed en contre-épreuve.
2. **Le compte scinde et fusionne** (remplace la taille figée de §42.1) : il garde un nombre de groupes par espèce, qui
   se scindent et fusionnent selon les règles du modèle fin ; la taille naît de la densité de la maille. Vérifié d'abord
   sur un montage (une meute, troupeaux discrets contre compte, même densité), avant B0.
3. **Seuils du critère de fin** : sur l'île, prédateurs, cerfs et aurochs avec une pente sous 2 % par an aux ans 46-60 ;
   les 60 ans d'île en moins de 24 h sur la Pi.

## 52. Point de cap de LOU : le gibier passe d'un compte à l'autre (2026-12-09)

Garde-fou (3 prédictions réfutées : M2, B2, et le montage) ; B0 (`LOU.md`, « B0, bras de la voie B ») : la rencontre
dans le compte reproduit le modèle fin classe par classe (−17 à +2 %), mais un compte vidé par la chasse ne se repeuple
jamais (le cliquet) et B0 échoue sur la distribution des densités.
1. **LOU continue, avec dérogation** : la voie B reçoit le passage du gibier d'une maille à l'autre, recopié du modèle
   fin (la fuite après une attaque envoie des têtes dans les mailles voisines ; la pâture les fait dériver vers les
   mailles moins chargées) : la recolonisation du PLAN, avancée. Puis les bras de la voie B de B0 sont refaits.
   Échéance gardée au 2026-12-16, profondeur 1.

## 53. Point de cap de LOU : la voie B close sur un nouveau juge (2026-12-10)

LOU (`docs/domaines/faune/chantiers/LOU.md`, « B0 avec k et e » et « Débat (2026-12-10, contre-lecture) ») : quatre B0 et
cinq prédictions réfutées en deux jours, une correction de plus à chaque fois ; la contre-lecture conteste le juge (une
copie à ±15 % d'une référence qu'on sait fausse) ; la lecture qui en sort : les meutes du compte prennent autant
d'aurochs par tête que le fin là où sont les loups (−6 %), 25 à 40 % de moins là où sont les lions.
1. **Nouveau juge de la voie B** (remplace la première moitié du critère de fin de §50.3) : sa dynamique contre le
   modèle fin dans la boîte fermée — nombre de prédateurs, réponse numérique dans la tolérance écrite avant B0, prises
   par prédateur et par an. Acquis sur B0 avec k et e (`d529f91`). Le signe de l'effet sur les effectifs est « non jugé »
   (trois cas lisibles au plus avec le bruit des jumelles avec prédateurs).
2. **Limites écrites de la voie B** : la prédation des lions sur les aurochs du compte (−25 à −40 % par tête) ; la
   rencontre à découvert dense (−17 à −33 % par groupe) ; k et e mesurés à 4-8 têtes/km² (taille des groupes +15 à
   +24 % à 1 têtes/km², −15 à −19 % à 16) ; le partage de l'herbe des comptes sans prédateurs (cerfs +20 à +60 %) ; la
   fuite qui ne coûte rien au gibier du compte.
3. **Suite** : le bras sans prédateurs refait avec k et e ; puis la run de 60 ans sur l'île, lancée au plus tard le
   2026-12-14 (seuils §51.3). Échéance gardée au 2026-12-16, profondeur 1.

## 54. Clôture de LOU : la voie B acquise dans la boîte, l'île laissée à un chantier à part (2026-12-11)

LOU (`docs/domaines/faune/chantiers/LOU.md`, « L'île en voie B : mesurée ») : l'île de 60 ans (4 seeds, `e552633`)
tient le coût (3,4-9,1 h sur la Pi) et les aurochs (sous 0,3 %/an aux ans 46-60) ; les prédateurs dérivent sur 3 seeds
sur 4, les cerfs baissent partout et s'éteignent sur 2 ; **les lions remplacent les loups sur les 4 seeds** (93-99 % des
prédateurs à l'an 60). Explication candidate, non mesurée : le loup du modèle fin ne retient que le cerf, le lion vit
de l'aurochs et achève le cerf ; une limite du modèle fin, que la boîte (une espèce de prédateur par seed) ne pouvait
pas montrer.
1. **Décision de l'utilisateur** (point de cap) : **LOU se clôt**. La voie B est acquise sur la boîte fermée (§53.1) ;
   la seconde moitié du critère de fin (l'île sans dérive) n'est pas atteinte et devient une limite écrite.
2. **Chantier à part** : la coexistence des loups et des lions sur un même domaine (ce que mange chacun, la place du
   lion en pays tempéré : question de vision à l'utilisateur), à ouvrir par sa porte (règle 11) ; premier pas, mesurer
   les prises par espèce sur l'île avant toute correction.
   *Correction (2026-12-11, contre-lecture)* : la boîte fine montrait déjà le remplacement (runs (c), `96c0fa3`), et
   le lion du modèle n'a pas de régime propre : `docs/domaines/faune/chantiers/coexistence-predateurs.md`.
3. **Ménage de clôture** : les réglages de banc `CAIRN_MORTS_ENTIERES` et `CAIRN_SOLITAIRES` retirés avec le modèle
   d'avant qu'ils gardaient ; `docs/CODE.md` à jour ; T0 refigé.

## 55. La forme des prédateurs, la coexistence suspendue, J2 ensuite (2026-12-11)

Après la contre-lecture (`docs/domaines/faune/chantiers/coexistence-predateurs.md`) : le lion du modèle est un loup
sous un autre nom (même attaque, mêmes constantes, même lutte), et deux prédateurs sont pauvres pour tous les biomes.
1. **Décision de l'utilisateur : la forme cible des prédateurs** est un mélange de (d) et (e) : des espèces nommées et
   réelles, chacune décrite par une ligne de traits sourcés (masse, ration, portée, proies) ; un prédateur diffère
   d'un autre par ses données, sans règle à part ; une espèce générée depuis les mêmes traits reste possible plus tard.
2. **La coexistence des prédateurs est suspendue sans code** ; elle se reprend avec J2, quand le globe porte tous les
   biomes. Limites écrites d'ici là : le lion clone du loup, la dérive de l'île (§54).
3. **La session sim passe à J2** (PLAN §6), avant la liste de la faune (mortalité de fond du renne et de la gazelle,
   DEP-a, recolonisation, FNA), qui attend.

## 56. J2 : l'ordre des étapes, la session web, la vitesse en question (2026-12-11)

Plan du jalon : `docs/domaines/monde/chantiers/J2.md`.
1. **Décision de l'utilisateur : J2-a d'abord** (la géométrie : le générateur actuel sur le cube-sphère, échelles
   inchangées, carte du globe en PNG), avec un pré-mortem du contradicteur sur les coordonnées de la simulation ; le
   sourceur cherche en parallèle les tailles réelles des taches de forêt et des pentes pour J2-b. Ordre et critères
   du plan validés.
2. **Décision de l'utilisateur : la session web fait J1 v2 maintenant** et passe aux vues du globe quand la géométrie
   et le protocole de J2-a sont prêts.
3. **Le seuil de coût reste ouvert.** L'utilisateur : la machine cible n'est pas connue (le serveur, la Pi, peut-être
   un VPS dédié) ; 20 ans par jour réel feraient 600 ans par mois, trop lent pour un monde de 10 000 ans ; un monde
   devrait évoluer en 2 ou 3 mois réels pour rester intéressant ; comment définir qu'une simulation est finie ?

## 57. J2 : le rayon, le monde plan, la vitesse visée (2026-12-11)

Après le pré-mortem de J2-a (`docs/domaines/monde/chantiers/J2.md`, « Débat »). Décisions de l'utilisateur :
1. **Rayon 305,6 km** : une face du cube fait 480 km = 30 × 16 km, multiple commun des chunks (64 tuiles), des mailles
   de 2 km et des cellules de mémoire (256 tuiles) ; ≈ 350 000 km² de terres à 30 % (300 km donnaient 29,45 × 16 km).
2. **Le monde plan est gardé jusqu'à J2-d**, à côté du globe : témoin du refactor J2-a0 et des bancs de faune ; le
   monde de développement (plan ou petit globe) se tranche avant J2-d.
3. **La vitesse visée : 50 ans de jeu par jour réel**, mesurée sur la Pi (machine de mesure ; la cible, serveur ou VPS,
   s'y rapporte par un rapport mesuré) ; **plancher : 20 ans par jour** (« déjà un bon début ») ; l'objectif se juge
   aussi à son coût de développement. Réponse à la question du §56.3 : un monde ne finit pas (BRIEF §1, §5) ; on vise
   une durée d'intérêt, 10 000 ans en quelques mois réels.
4. **La nature du globe entier, sans humains, au plus un quart du budget** (choix de Claude, non sourcé) : au plus
   432 s de calcul par année de jeu sur la Pi pour l'objectif, 1 080 s pour le plancher.

## 58. Bilan depuis le cadrage : J2-d tout de suite, le climat gelé, les vues du globe lancées (2026-12-21)

Bilan de l'avancement depuis le cadrage (23 nov. → 21 déc.) : J0, l'architecture (d) et la voie B sont faits ; J2-a, b et
c sont clos, mais en une vingtaine de chantiers de climat et de relief hors du plan, dont plusieurs fermés sur du code
que rien ne lit encore (le défaut D1 du cadrage, A.1, qui revient) ; le monde qui tourne est toujours le plan ; le coût
du globe (critère 1 de J2), seul critère qui peut vraiment faire échouer le jalon, n'est pas mesuré.
1. **Décision de l'utilisateur : J2-d tout de suite**, en commençant par **mesurer le coût** de la nature du globe
   (critère 1, réveil d'une maille compris), puis la déclinaison vraie et les 365 jours.
2. **Décision de l'utilisateur : les chantiers de fidélité du générateur sont gelés jusqu'après J3** : `NEI-c`, `ORO`,
   `BIO`, `REL-c3`, `NTP`, et de même `OMB-2`, `VLO-2`, `HUM-2b-2`, `MER`, `EXP`, `SOL`, `FOR` (extension de Claude, même
   nature). Ils ne se rouvrent que si J2-d ou J3 ne peut pas avancer sans eux (H.2, manque réel au service du jalon).
3. **Décision de l'utilisateur : la session web commence J2-e maintenant** (les vues du globe, la lumière à la latitude
   vraie, le portage de la 3D, PLAN §3 et ARCHITECTURE §7), sur le générateur seul, qui est pur ; ce qui passe par le
   protocole (positions par face) attend J2-d.
4. **Encore ouvert (question à l'utilisateur)** : J1 avant J3. La v2b laisse C1b manqué (le choix de l'essai ne bat pas
   le hasard) et C8a réfuté au centre ; soit une J1 v3 qui le démontre avant J3, soit J1 branchée telle quelle et jugée
   par l'expérience n° 1 dans J3.

## 59. Après J2-d2 : la coexistence des prédateurs avant la suite du globe (2026-12-22)

Mesures : `docs/domaines/monde/chantiers/J2-d2.md` (coût divisé par 2,4 à 2,6 au bit près ; 221 à 396 s l'an 2 ; huit ans sans
plateau des meutes, an 8 à 696 et 530 s).
1. **Décision de l'utilisateur : réduire le coût d'abord** (2026-12-21, point de cap de J2-d) : J2-d2 faite et close.
2. **Décision de l'utilisateur : mesurer l'équilibre des meutes** (2026-12-21) : aucun plateau en huit ans (prédateurs + 16 à
   25 % par an, gibier + 2 à 3 %), le coût suit les meutes.
3. **Décision de l'utilisateur : la coexistence des prédateurs d'abord** (2026-12-22), comme prévu au §55.2 (« avec J2, quand
   le globe porte tous les biomes ») : des espèces réelles décrites par leurs traits sourcés, et ce qui les tient à
   l'équilibre ; le coût se rejuge au plateau. **J2-d est suspendue** (reste : table de la neige, sphère et index en 3D,
   365 jours, heure solaire) ; la session web poursuit J2-e.
4. **Décisions de l'utilisateur en route** (relayée par la session web, puis réponse à une question) : les sommets du globe
   ne sont plus écrêtés à 4 000 m, dérogation au gel du §58.2 pour ce seul point ; « limite douce » vers la hauteur de
   l'Everest (`SOM`).


## 60. Le dépôt public remis en état, licence AGPL (2026-12-23)

1. **Décision de l'utilisateur : licence AGPL, version 3 ou ultérieure** (`LICENSE`), plutôt que MIT : Cairn est un serveur, une version
   modifiée mise en ligne doit ouvrir ses sources. Du code venu d'autres personnes demanderait leur accord pour en changer.
2. **Choix de l'utilisateur** : README réécrit et validé ; `CLAUDE.md` et `docs/domaines/` restent publics.
3. Fait : GitHub à jour (47 jours de retard), clippy vert et intégration continue (`docs/COMMANDES.md`), branches de variantes archivées
   sous `archive/<nom>` ; il ne reste que `main` et `web`.
