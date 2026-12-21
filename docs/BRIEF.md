# CAIRN — Brief de projet

> Référence du projet : vision, monde, vivant, technique, affichage, architecture et jalons. **Version 2
> (2026-11-23)**, issue de la révision du cadrage. La version 1 (monde infini, six phases) est gardée sous
> l'étiquette git `brief-v1`. Le détail de chaque décision et sa source sont dans `docs/CADRAGE-COMPILE.md` (renvois
> entre crochets, par exemple [B.2]) ; le plan des jalons dans `docs/PLAN.md`.
>
> **Statut des affirmations** : sans marque, c'est une décision signée (parties A à H du compilé, ou `CADRAGE.md`
> §23-§24) ou une intention de la version 1 que rien n'a retirée ; **[R]** est une recommandation encore à valider
> (partie I du compilé) ; **[ouvert]** est une question non tranchée.

---

## Ce qui a changé depuis la version 1

| Sujet | Version 1 | Version 2 | Pourquoi |
|---|---|---|---|
| Forme du monde | infini, chunks générés à la demande | **un globe fini** de 305,6 km de rayon, plusieurs terres séparées par des mers | le monde infini était déjà contourné partout (bancs, périmètre) ; un monde fini se sauvegarde et borne la population par ses ressources [A.1, B.2] |
| Population | 1 000 à 5 000 humains, simulés un par un | **aucun plafond** : le monde borne la population ; humains toujours simulés un par un ; à l'horizon proche, on s'attend à des villages d'une centaine de personnes (200 au plus), ce qui est une échelle de travail, pas une limite | un plafond est un résultat posé, pas une conséquence (règle 10) [A.3, B.3] |
| Technique | arbre de techniques à prérequis (`techs.ron`) | **un système combinatoire** : matériaux à propriétés, gestes qui les transforment, essais qui peuvent échouer | un arbre caché reste une recette [D.2] |
| Horizon | jusqu'au bronze et à l'écriture | **ouvert**, sans fin prévue, avec des jalons | ce qui intéresse est la structure sociale qui émerge, pas une case finale [A.3] |
| Plan | six phases (sol, vie, nombre, clan, étincelle, dieu) | **jalons J0 à J3** (`docs/PLAN.md`) | le plan à six phases ne pilotait plus [A.1] |
| Divinité | phase 6 | **après tout le reste**, recadrée quand le reste sera solide | l'expérience n° 1 est de voir les techniques naître [A.3] |
| Chronique | « le meilleur produit du jeu » | expérience n° 4 (peut passer avant la divinité) ; gardée comme système de première classe | [A.3] |
| Finalité | apprentissage de Rust et portfolio | **le plaisir de regarder le monde**, puis le portfolio ; l'utilisateur n'écrit pas de code | [A.3] |
| Le corps | physiologie (faim, soif, thermie, fatigue…) sans niveau de détail fixé ; le code est allé jusqu'au corps à 85 nœuds | **une simplicité réaliste**, validée en ordre de grandeur ; les modèles fins (couches thermiques, horloge de Skeldon) servent de référence | la profondeur ne suivait plus l'objectif [A.1, C.2] |
| Savoir | ensemble de techniques possédées | **des croyances** (affirmation, confiance, origine), qui peuvent être fausses | les traditions divergent, matière du culte [C.2] |
| Perception | carte mentale partielle | **chaîne perception → mémoire et croyances → décision → action**, par canaux, pour tout le vivant ; le cerveau ne lit jamais le monde | [C.1] |
| Données du monde | ~16 octets par tuile | **état agrégé par maille**, à la résolution qui suffit à chaque modèle ; rendu individuel déterministe | [B.4, B.5] |
| Rendu | pixel art en tuiles vues de dessus | **3D pixel-art**, portée dans le client avec J2 (l'isométrique en canvas 2D reste d'ici là) ; la cadence en pixel ×1 sur grand écran n'est pas encore tenue | essai E3D [CADRAGE §24.2, PLAN §3] |
| Client | WASM réutilisant `protocol` ; le code y a ajouté un mode local (la simulation dans l'onglet) | **le serveur porte le monde**, mode local retiré ; le client ne dépend que du protocole, des fonctions pures et de `worldgen` | porter la simulation deux fois [CADRAGE §24] |
| Le temps | 1 an ≈ 7 min réelles | **le monde tourne aussi vite que la machine** ; le regard suit un humain à vitesse humaine en différé (la loupe) | [E.1] |
| Année | non fixée (le code compte 360 jours) | **365 jours à partir de J2** (le code reste à 360 d'ici là ; repli : 12 mois de 30 jours si 365 coûtait trop) | [B.1, CADRAGE §22, §24.5] |
| Feu | découvert par la foudre, critère « un clan sur trois » | aucune bande ne sait l'allumer au départ, certaines l'entretiennent ; **écart au réel assumé et nommé** ; jamais de critère calibré | [D.4] |
| Rythme | « 1 000 ans ≈ 5 jours », critères sur 500 ans | le monde **peut inventer plus vite que la Terre** ; l'écart se mesure en événements techniques par jour réel | [D.5] |
| Persistance | instantanés, journal SQLite, rejeu depuis la seed et le journal des interventions | **instantanés réguliers et migration** à chaque version ; la loupe et le rejeu ne traversent pas une migration (écart accepté) | [E.2, E.4, §23.2] |
| Machine cible | VPS 2 vCPU, 2 Go | **VPS 2 cœurs, 8 Go** ; le monde cible se calcule sur son coût mesuré | [H.6, B.3] |
| Plateforme | client d'observation | **une seule plateforme** : le monde (gestionnaire, accès) et le suivi (modèles, chantiers, journal statistique, décisions) | [F.3, F.4] |

---

## 0. Instructions au modèle

Tu accompagnes le développement de **Cairn**, un simulateur d'évolution culturelle et technique **émergente** sur un
globe fini, écrit **en Rust**, tournant en **serveur persistant**, regardé depuis une **plateforme web (WASM)**.

L'utilisateur porte la vision ; il n'écrit pas de code. Le projet sert d'abord le plaisir de regarder un monde
vivre, ensuite le portfolio [A.3].

Attentes :
1. Rester **fidèle à l'émergence** : aucun comportement narratif scripté ; tout découle de règles locales et de
   contraintes réelles (« on modélise le réel, on ne scripte rien »).
2. **Simple et lisible** d'abord ; **optimiser après mesure** ; aucune dépendance sans justification face à
   ~50 lignes maison.
3. **Déterminisme** au bit près.
4. **Corriger des mécanismes, jamais des résultats** : un critère valide, il ne calibre pas ; les valeurs naissent de
   l'usage, pas d'un plafond (règle 10 du `CLAUDE.md`).
5. **Un jalon, une démo** montrable sur la plateforme.

---

## 1. Vision

Un **globe** inventé, à la physique et à la biologie de la Terre, peuplé d'humains, d'animaux et de plantes
simulés à partir de règles réelles. Les humains naissent, ont faim et froid, perçoivent, croient, essaient,
apprennent, transmettent, oublient, et meurent.

Il n'y a **pas de joueur-personnage**, **pas de quête**, **pas de condition de victoire**. Le monde tourne en
permanence, qu'on le regarde ou non.

**Les expériences visées, dans l'ordre** [A.3] :
1. **voir les techniques naître et se répandre** — mesurée en événements techniques (invention, variante,
   adoption, transmission, perte) **par jour réel** ;
2. **suivre un humain** à la vitesse humaine (la loupe) ;
3. **intervenir en dieu** ;
4. **lire des siècles de Chronique** (3 et 4 peuvent s'inverser).

**Le principe cardinal** (inchangé) : les âges (paléolithique, néolithique…) ne sont **pas des paliers**, ce sont des
étiquettes calculées après coup. Un monde peut stagner, un autre aller vite, et **une civilisation peut oublier**.

**La nécessité est la mère de l'invention** : la pression naît des contraintes réelles du monde (le froid, la faim, le
bois qui s'épuise ; maillon « pression » de la boucle, §4.1). L'intuition de la version 1 est gardée comme hypothèse à
mesurer, pas comme formule : trop de misère, pas de temps pour penser ; trop de confort, pas de raison de penser.

**L'horizon est ouvert** : des bandes, des villages et des clans d'une centaine de personnes d'abord (200 au plus à
l'horizon proche, comme échelle attendue, pas comme limite). **Les humains sont simulés un par un** ; pas de calcul des
humains en masse pour l'instant, mais **rien ne doit empêcher une ville d'émerger**, ni ce calcul plus tard, ni le
multijoueur (chaque joueur agissant sur son clan) [A.3].

---

## 2. Le monde

### 2.1 Un globe fini [B.1, B.2, B.3]
- **Physique et biologie de la Terre** (gravité, jour de 24 h, année de 365 jours) ; **géographie inventée**. La
  différence avec notre histoire vient de l'agencement des terres, reliefs, biomes et gisements.
- **Cube-sphère** : six faces de grilles carrées projetées sur la sphère ; latitude réelle (climat, durée du jour,
  saisons). **Rayon : 305,6 km** (une face du cube de 480 km = 30 × 16 km, pour que chunks, mailles et cellules tombent juste ; ≈ 480 km de l'équateur au pôle, ≈ 350 000 km² de terres à 30 % ; 300 km avant `CADRAGE.md` §57) ; la pente de
  température, plus raide que sur Terre, est l'échelle du monde.
- **Plusieurs terres séparées par des mers** : la navigation est une technique à découvrir.
- **Dimensionner sans brider** : tout s'exprime par unité (densités au km², coût par humain-heure et par km²-heure) ;
  un **monde de développement** petit pour les bancs, un **monde cible** calculé à partir du coût mesuré et de la
  machine.
- **Validation par analogue** : chaque région se compare à une région terrestre de même biome et de même climat.

### 2.2 Le terrain [B.4]
- **Fonction pure de la seed**, à toutes les résolutions ; l'état qui change se stocke à la maille qui suffit à chaque
  modèle.
- Le pipeline physique est gardé : altitude → température (latitude, altitude) → vent → humidité (ombre
  pluviométrique) → hydrologie → biomes (Whittaker) → géologie et gisements.
- Ce qui manque et vient : **un générateur à plusieurs échelles** (la mosaïque entre 2 m et quelques kilomètres :
  sols, lisières, clairières, ripisylves, falaises, éboulis, plages), mesuré contre des cartes réelles ; **des
  volumes** (falaises verticales, surplombs, grottes) ; des rivières d'aspect naturel ; **des abris naturels** ; **la
  mer** (côtes, coquillages, poisson, marées).

### 2.3 Ressources et traces [B.5]
- Gisements : **stocks finis**. Végétation et faune : se renouvellent selon leur dynamique.
- **État agrégé par maille** (arbres abattus par essence et âge, pierre prélevée, part brûlée, usure des sols,
  dépôts) et **rendu individuel déterministe** : toutes les vues voient la même souche.
- Ce sont des **contraintes réelles** : le bois qui s'épuise pousse à aller plus loin, à changer de matériau, à
  inventer.

### 2.4 Climat et feu [B.6, B.7]
- Saisons, météo à événements corrélés dans le temps ; **le climat dérive**, couplé localement aux humains et aux
  animaux (feux, déboisement), à terme à un environnement astronomique (lune, marées, nuits claires).
- **Feux naturels à leur fréquence réelle** (la foudre selon le climat et la saison). Ni facilité ni retenue.

### 2.5 La nature loin des humains : la voie B [décidé, `CADRAGE.md` §28-29, §53-54]
Une nature éveillée sur toutes les terres coûterait au moins 19 s par pas sur la VM (calcul : M3, mesuré jusqu'à
10 000 km², étendu aux 340 000 km²) ; la voie A (une nature bien moins chère, éveillée partout) a été mesurée : ×1,7
à ×2,8 au mieux, la faune individuelle du globe hors de la mémoire de la VM [§28]. **Décision de l'utilisateur : la
voie B.** La nature est **agrégée par maille loin des humains** et **individuelle près d'eux** (ARCHITECTURE §5) ; la
nature agrégée est vivante : toutes les mailles rejouées chaque jour, les échanges entre mailles (dispersion,
migration, feu naturel, prédateurs) construits un par un [§29]. Loin des humains, le regard montre des bêtes tirées de
la densité de la maille, les mêmes pour tous, sans effet sur la simulation. La voie B est acquise contre le modèle fin
dans la boîte fermée, avec ses limites écrites [§53-54] ; son coût sur le globe entier est le critère 1 de J2. Le
périmètre de simulation ne doit pas changer ce qu'un humain perçoit (règle 10), ni dépendre de qui regarde le monde.

---

## 3. Le vivant

### 3.1 Un même schéma pour tout le vivant [C.1]
- Chaque être suit **`perception → mémoire et croyances → décision → action`**.
- **La perception** est une donnée construite canal par canal : thermique, vue (lumière, couvert, relief), ouïe,
  odorat (vent), social (qui est là, ce qu'il fait, ce qu'il dit), corps (faim, soif, froid, douleur, fatigue).
  Chaque canal a sa cadence.
- **Le cerveau ne lit jamais le monde directement.** Rien n'est omniscient ; l'attention fait partie du modèle.
- **[R]** Le milieu (sol, plante) n'est pas un agent : il reçoit les entrées d'un champ mis à jour par maille, à sa
  cadence (I.2).
- Une perception étant une donnée, les **bacs à sable** vérifient des milliers de réactions sans faire tourner de
  monde.

### 3.2 L'humain [C.2]
- **Le corps** : une simplicité réaliste (froid, faim, soif, fatigue, sommeil, maladie), validée en ordre de grandeur.
- **Des croyances** plutôt que des savoirs : affirmation, confiance, origine ; les fausses se transmettent aussi.
- **Apprendre, c'est être enseigné** : imiter, montrer, pratiquer à deux, raconter. L'habileté grandit avec la
  pratique ; un savoir porté par trop peu de gens se perd.
- **La décision** pèse des options par leur utilité (courbes de réponse, sélection variée par tirage
  seedé, donc déterministe) ; **sa trace** (ce qui a été perçu, les options, leurs scores, ce qui a gagné) est lisible dans la fiche.
- **Des traits héréditaires** (apparence, tempérament, aptitudes) : les lignées se voient. Les mêmes traits gouvernent
  le comportement et l'apparence [C.5].

### 3.3 La faune et la flore [C.3, C.4]
- **Faune par troupeaux, avec individualité** ; **espèces générées** à partir de traits fonctionnels, leurs grandeurs
  tirées des **lois allométriques** ; plusieurs espèces par biome.
- **Flore par types fonctionnels** (caduc, conifère, arbuste, herbacée, à fruits, à graines, à tubercules), en
  fractions par maille ; leurs propriétés (dureté du bois, fibre, résine, comestibilité) servent la technique.

### 3.4 Abris, constructions, élevage [C.6]
Abris naturels puis construits, cabanes, établissements ; l'élevage comme relation (tolérer, nourrir, parquer,
traire). **Rien dans l'architecture ne doit les bloquer.** **[R]** Un abri est une fonction (protection, capacité,
durée), pas un type de bâtiment (I.2, à valider à l'étape d'architecture).

---

## 4. La technique, colonne vertébrale

### 4.1 La boucle [D.1]
`contrainte → pression → idée → essai → adoption → transmission → oubli`. Chaque modèle du monde déclare le maillon
qu'il nourrit ; la technique modifie en retour ces modèles (le feu change le coût du froid).

### 4.2 Un système combinatoire [D.2]
- **Des matériaux à propriétés** (dureté, fracture, plasticité, combustibilité, imperméabilité, fibre), **des gestes
  qui suivent des lois** (frapper, frotter, chauffer, mouiller ou sécher, lier), **des techniques qui en sortent sans
  avoir été listées**. Pas d'arbre : chaque monde suit son chemin.
- **Une découverte est un essai qui peut échouer**, retenu comme croyance.
- **[R]** Les usages viennent des besoins du corps (couper, percer, porter, se chauffer, se couvrir), pas d'une liste
  d'objets ; d'où viennent les usages reste ouvert (D.2, I.2).
- **Le risque central** : que le combinatoire redevienne des recettes. Il se construit petit, se mesure, et ne doit
  produire ni rien ni n'importe quoi (critères de J1, écrits avant).

### 4.3 Le départ [D.3, D.4, D.5]
- **Paléolithique moyen**, plusieurs bandes, **humains génériques**. Le **bagage appartient à la bande** (vêtements
  simples, outils taillés), tiré dans la fourchette sourcée ; chaque humain doit l'apprendre ; un savoir a des
  niveaux.
- **Le feu** : aucune bande ne sait l'allumer, certaines savent entretenir un feu trouvé ; il se découvre par niveaux
  (s'en approcher, en tirer parti, l'entretenir, le transporter, l'allumer). **Écart voulu au réel, nommé.**
- **Le rythme** : le monde peut inventer plus vite que la Terre ; l'écart se mesure, il ne se règle pas.

### 4.4 Diffusion, perte, culture [C.2, D.6]
- Les savoirs se propagent **par contact** (mariages, échanges, voisinage, conflits, réfugiés), avec une probabilité
  inférieure à 1, et **se perdent**. L'humanité peut régresser.
- **La culture se voit** : un style par clan (motifs, parures, huttes, rites) et une langue par clan (noms de
  personnes et de lieux), qui dérivent par transmission et mélange.

### 4.5 Les clans, le commerce, les âges (gardés de la version 1)
- **Le clan est une conséquence détectée**, jamais une cause : pas de bouton « fonder un village ». Ce qui s'y attache
  (territoire, stock commun, normes, chef contestable, scission d'un clan trop nombreux, effondrement) reste
  l'intention ; sa conception se reprend avec J3 et la suite.
- **Les gisements suivent la géologie** : le cuivre et l'étain rarement au même endroit, comme sur Terre, ce qui
  peut faire naître le commerce à longue distance.
- **L'âge** d'un clan est une étiquette calculée sur ce qu'il sait, affichée, **jamais une condition**.

---

## 5. Le temps, la persistance, les mondes [E]

- **Le monde** tourne aussi vite que la machine le permet ; **le regard** suit un humain à vitesse humaine en différé
  (la loupe, par le rejeu) ; on peut faire des bonds, ralentir, revenir en arrière.
- **Un monde public** sur une version fixe du code, migré à chaque mise à jour (nouveau monde seulement si la
  migration est impossible, comme au passage au globe ; l'ancien reste consultable) ; **des mondes de développement**
  pour travailler.
- **La loupe et le rejeu ne traversent pas une migration** : ils partent des instantanés pris après elle (écart
  accepté, §23.2).
- **Des instantanés réguliers** : ils servent la migration, les mondes « et si » (revenir, changer une chose,
  comparer) et la frise.
- Si toutes les bandes meurent, le monde continue ; on propose de l'arrêter.

---

## 6. La divinité (après tout le reste)

Le joueur n'a **aucun contrôle direct** sur un agent : il agit sur le monde (pluie, sécheresse, foudre, fertilité,
maladie, révélation, signe), avec des interventions **toutes ambivalentes**, payées par la **Foi** des croyants. Les
clans **construisent leur religion à partir de ce que la divinité fait réellement** ; leurs croyances (§3.2) en sont
la matière. **La Chronique** raconte les événements notables tirés de la simulation. Ces intentions de la version 1
sont gardées ; leur conception sera recadrée quand le reste sera solide [A.3].

---

## 7. L'affichage et la plateforme [F]

### 7.1 Les vues
- **3D pixel-art** : vue **orbitale** (le globe, les zones peuplées), **aérienne**, **isométrique** (un angle de la
  caméra 3D). Portée dans le client avec J2 ; d'ici là, l'isométrique en canvas 2D reste. Les constructions gardent
  leur orientation dans le monde.
- **Le détail d'un humain** : zoom proche ou petite scène dans sa fiche.
- Ce qui s'ajoute : le son tiré de l'état simulé, la frise, le globe en accéléré, le monde vu par un clan, « pendant
  ton absence », le laboratoire (bacs à sable), la galerie des mondes, l'arbre généalogique vivant, les extraits.

### 7.2 L'inspection (inchangée dans l'esprit)
**Tout est cliquable, tout est interrogeable** : identité, corps, traits, habiletés, **trace de la décision avec ses
scores**, parenté navigable, relations, croyances, bagage, biographie ; pour un clan : population, stocks, savoirs,
style, relations, courbes, Chronique filtrée. Ces fiches sont des requêtes à la demande, pas un flux.

### 7.3 Une seule plateforme [F.3, F.4]
Servie par le serveur, dans le style de `docs/domaines/STYLE.md`, avec deux côtés : **le monde** (gestionnaire de
mondes, documentation, accès) et **le suivi** (carte des modèles, feuille de route, chantiers, validations des bacs à
sable, **journal statistique** en ajout seul écrit par les bancs et le harnais, détecteur d'inédits, **file de
décisions** de l'utilisateur).

---

## 8. Architecture

### 8.1 Le dépôt
```
crates/
  core/       types fondamentaux, RNG déterministe dérivé de la seed
  worldgen/   génération pure (fonction de la seed)
  sim/        les modèles et leur ordonnancement (toute mutation vit ici)
  protocol/   instantanés et messages, partagés serveur ↔ client
  server/     tokio + axum : fil de simulation, diffusion, API, plateforme
  client/     WASM : rendu, inspection ; ne dépend que du protocole, des fonctions pures et de worldgen
```
Les crates nouvelles (le bac à sable de J1, le journal) se décident à l'étape d'architecture.

### 8.2 Les exigences [G]
1. **Des frontières de modèle** : chaque modèle est une unité `perception → état et mémoire → réaction`, et
   l'ordonnancement une liste lisible (c'est J0).
2. **Des paramètres en données** : un fichier par modèle (valeur, unité, fourchette, source) ; une variante est un
   fichier, pas un binaire.
3. **Un harnais de scénarios unique** : contexte × variantes × seeds, propriétés attendues écrites avant, vérifiées
   sur des distributions.
4. **Un niveau de détail par famille de modèles** (agrégé, statistique, individuel, physique) ; on ne monte d'un
   niveau que si une mesure montre que le niveau inférieur fausse une décision.
5. **Le déterminisme** : RNG dérivé de la seed, aucune itération sur une table de hachage ; le rejeu entre machines
   (Pi ARM, VM et VPS x86) est à trancher (discipline des flottants, ou instantanés qui font foi).
6. **Des instantanés réguliers** et leur migration.
7. **L'état par maille** à la résolution qui suffit.
8. **Constructions, élevage, villes et calcul de masse non bloqués.**
9. **Le couplage climat ← humains et animaux** possible.
10. **Le multijoueur non empêché.**
11. **Un terrain en volumes**, pas seulement une carte des hauteurs.

### 8.3 Machines
VM de développement (2 vCPU, 2,9 Go), la Pi 5 pour les bancs, à terme un **VPS à 2 cœurs et 8 Go** pour le serveur
24/7. Le monde cible se calcule à partir du coût mesuré sur cette machine.

---

## 9. Les jalons

Le plan est dans `docs/PLAN.md` ; chaque jalon produit une démo montrable et a ses critères écrits avant.
- **J0** — découper `Sim::step` en modèles, **à comportement constant** (même monde au bit près, témoin T0), avec le
  coût de chaque modèle.
- **J1** — le bac à sable de la technique combinatoire, hors monde.
- **J2** — le globe (305,6 km de rayon, 365 jours), une nature qui tient le coût du globe, les vues du globe en 3D.
- **J3** — des bandes avec bagage, apprentissage et perte, visibles sur la plateforme ; l'expérience n° 1 mesurée.

Un test de la version 1 reste le vrai test, à tout jalon qui le permet : **deux seeds différentes racontent des
histoires différentes**.

La méthode de chantier (porte, budget, critère de fin, profondeur 1 quand un chantier bloque) est dans
`docs/CADRAGE-COMPILE.md` partie H et le `CLAUDE.md`.

---

## 10. Ce qui reste ouvert

Les questions de vision, les recommandations à valider, ce qui reste à sourcer et les mesures à faire sont dans
`docs/CADRAGE-COMPILE.md` partie I.

---

## 11. Anti-patterns à refuser explicitement

- ❌ Scripter un comportement narratif (« quand la population atteint 20, fonder un village »).
- ❌ Un arbre de techniques, même caché sous un autre nom ; une liste de recettes.
- ❌ Des agents omniscients : le cerveau ne lit que sa perception, sa mémoire et son état.
- ❌ Un plafond posé (population, prises, consommation) : les valeurs naissent de l'usage.
- ❌ Une constante réglée pour atteindre un critère : un critère valide, il ne calibre pas.
- ❌ Un périmètre de simulation qui change ce qu'un humain perçoit.
- ❌ Un modèle plus fin que ce que sa décision demande ; un chantier sans critère de fin.
- ❌ Des interventions divines univoquement bénéfiques.
- ❌ Optimiser avant d'avoir mesuré.
- ❌ Introduire une dépendance lourde pour un besoin de 50 lignes.
