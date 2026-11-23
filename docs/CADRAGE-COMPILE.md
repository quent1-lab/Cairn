# Cairn — le cadrage compilé (2026-11-23)

Compilation au propre de la révision du cadrage : `docs/CADRAGE.md` §1 à §21 et
`docs/IMAGINAIRE.md`. Ce fichier dit **ce qui est décidé**, sans l'historique des échanges
(il reste dans `CADRAGE.md`). Les renvois entre crochets, comme [§12.5], pointent vers la
source dans `CADRAGE.md` ; [IMA §2.1] vers `IMAGINAIRE.md`.

- Les parties A à H ne contiennent que des **décisions signées** de l'utilisateur et des
  **recommandations validées** : les §6 à §16 ont été signés comme base [§16.3], et les
  décisions des §18, §20, §22 et §23 s'y ajoutent. Les analyses des §13 et §14 (B.5, C.3 à C.5)
  sont signées comme base ; leur détail se fixe à l'étape (d) ou à l'ouverture du chantier.
- La partie **J** dit quelle décision prime quand deux se remplacent.
- La partie **I** rassemble ce qui reste ouvert : les questions de vision, les
  recommandations pas encore validées, ce qui reste à sourcer, les mesures à faire.
- L'inventaire de l'existant n'est pas ici : il est dans `docs/INVENTAIRE.md` (session
  sim). Le plan de phases se fera à partir des deux fichiers.
- Les données sourcées (la période, le réseau de mariages, les feux naturels) restent dans
  `CADRAGE.md` §18.2 et §20.1 ; on n'en garde ici que ce qui fonde une décision.

---

## A. Pourquoi la révision, et ce qu'elle vise

### A.1 Le diagnostic retenu [§2, accepté au §6.1]
- **D1, la profondeur ne suit plus l'objectif** : des sous-modèles au niveau de la
  recherche (corps à 85 nœuds, horloge de Skeldon) pendant que l'innovation, le cœur du
  projet, se réduit à 8 techniques tirées au dé. Aucun modèle n'a de budget de fidélité.
- **D2, les chantiers s'ouvrent en cascade**, sans date limite ni critère de fin posé à
  l'ouverture.
- **D3, le plan du BRIEF ne pilote plus** : abandonné sans être révisé.
- **D4, l'échelle n'a jamais été chiffrée** : aucun budget de calcul posé en amont.
- **D5, le monde infini est déjà contourné** (boîtes de banc, périmètre de simulation,
  rejeu des mailles non regardées).
- Dans le code : `Sim::step` fait tout (786 lignes, aucune frontière de modèle) ; des
  modules qui mêlent plusieurs modèles (`fauna.rs`, `social.rs`) ; ≈ 356 constantes dans
  le code ; 23 bancs faits à la main sans harnais commun ; l'instrumentation cousue dans
  les modèles (features de comptage) ; des tests rouges qui ne déclenchent plus rien.
- Dans la documentation : des règles bonnes mais empilées, qui disent comment mesurer et
  pas quoi construire ; l'état d'avancement recopié en cinq endroits qui divergent ; des
  fichiers de chantier devenus des journaux.

### A.2 Ce qu'on garde de l'existant [§2.2]
Le déterminisme (rejeu au bit près), la génération du monde pure et physique, le
découpage en crates, la méthode de mesure, les sources notées, les modèles en fonction
pure (`circadian.rs`, `thermal.rs`, `layers.rs`), le client (isométrique, loupe, rejeu).
Le détail, modèle par modèle, est dans `docs/INVENTAIRE.md`.

### A.3 Le but [§6.1, §10.1-3, §12.5-6]
- **Se recentrer et faire avancer la simulation.**
- **Finalité** : d'abord le plaisir de regarder le monde, puis le portfolio.
  L'apprentissage de Rust n'est plus un but ; l'utilisateur n'écrit pas de code.
- **Les expériences, dans l'ordre** :
  1. voir les techniques naître et se répandre ;
  2. suivre un humain à la vitesse humaine (la loupe) ;
  3. intervenir en dieu ;
  4. lire des siècles de Chronique (3 et 4 peuvent s'inverser).
- **L'expérience n° 1 se mesure** en événements techniques (adoption, transmission,
  perte, variante, invention) **par jour réel** [§20.1].
- **Horizon ouvert**, sans fin prévue, avec des jalons ; on ne s'arrête pas au bronze.
  Ce qui intéresse : voir des humains, à partir de règles et sans rien de scripté,
  structurer un monde social, des villes, un écosystème complexe.
- **Horizon proche** : des villages et des clans d'une centaine de personnes, 200 au
  plus, dispersés. Pas de calcul des humains en masse pour l'instant, mais **rien ne doit
  empêcher une ville d'émerger**, ni un calcul de masse plus tard.
- **Multijoueur** (à terme, une planète, chaque joueur agit sur son clan et regarde les
  autres) : on ne le construit pas, on ne l'empêche pas.
- **Divinité** : elle passe après tout le reste. Elle reste le point d'aboutissement, et
  sera recadrée quand le reste sera solide.

### A.4 Les règles de fond, inchangées
Émergence stricte, déterminisme, mécanismes et non résultats (règle 10), la nature reste
la nature, les valeurs naissent de l'usage. Elles s'appliquent à tout ce qui suit.

---

## B. Le monde

### B.1 Physique, biologie, géographie [§6.2, §7.1]
- **Physique et biologie de la Terre** : gravité, jour de 24 h, année de 365 jours,
  humains, animaux, plantes. Les lois (manger, marcher, avoir froid, se reproduire,
  chasser) restent terrestres et sourcées, sans conversion.
- **Géographie inventée**, qui ne ressemble à aucun lieu de la Terre. La différence avec
  notre histoire vient de **l'agencement** (terres, reliefs, biomes voisins, gisements
  proches ou non), par émergence.
- **Validation par analogue** : chaque région se compare à une région terrestre de même
  biome et de même climat (même régime, règle 11 A2). La table de conversion devient une
  **table des analogues** : biome, climat, valeur terrestre sourcée, valeur mesurée chez
  nous.

### B.2 La forme : un globe [§10.4, §11.1, §12.4]
- **Plusieurs terres séparées par des mers ou des océans, sur un globe** fini et sans
  bord. La navigation devient une technique à découvrir, et l'isolement des terres est
  réel.
- **Cube-sphère** : six faces de grilles carrées projetées sur la sphère ; localement,
  tuiles et mailles carrées ; latitude réelle (climat, durée du jour, saisons, inclinaison
  de l'axe choisie par nous). Les coutures entre faces se traitent une fois dans
  `worldgen`.
- **Le rayon est un paramètre** de la géographie ; **il vaut 300 km** [§23.1] : une planète
  entière, ≈ 470 km de l'équateur au pôle, ≈ 340 000 km² de terres à 30 % de terres. La
  pente de température, ≈ 21 fois celle de la Terre (≈ 3,5 °C sur 30 km vers le nord, M1),
  est acceptée comme l'échelle du monde.
- Maquette des options : `docs/domaines/interface/maquettes/globe-taille.html`.

### B.3 Dimensionner sans brider [§7.2, §12.5]
- **Aucun plafond d'humains** (règle 10). Dans un monde fini, c'est le monde qui borne la
  population, par ses ressources. Le réglage qui compte est **la surface du monde**.
- **Tout s'exprime par unité** : densités et ressources au km², coût par humain-heure,
  par bête-heure et par km²-heure. Faire grandir le monde = changer un paramètre, avec un
  coût qui suit selon un rapport mesuré.
- **Deux tailles** : un **monde de développement**, petit, pour des bancs courts sur la VM
  et la Pi ; un **monde cible**, calculé à partir du coût mesuré et de la machine (VPS).
  C'est le même générateur à une autre surface.

### B.4 Le terrain [§9.2, §11.4, §12.2, §17]
- Le terrain reste une **fonction pure de la seed**, à toutes les résolutions. L'état qui
  change se stocke **à la maille qui suffit à chaque modèle**, pas toujours à la tuile de
  2 m.
- **Réaliste aux bonnes dimensions** : de vraies montagnes, falaises, plages, forêts. La
  grande échelle actuelle est juste ; ce qui manque, c'est la **mosaïque** entre 2 m et
  quelques kilomètres (sols, exposition des pentes, drainage, lisières, clairières,
  ripisylves, falaises, plages, éboulis).
- **Un générateur à plusieurs échelles**, avec des formes de relief réelles (falaises,
  vallées glaciaires ou fluviales, côtes), mesuré contre des cartes réelles (distribution
  des pentes, taille des taches de forêt).
- **Les rivières, les plans d'eau et le détail à hauteur d'homme** en font partie.
- **Des abris naturels** : grottes, abris sous roche, surplombs, fourrés denses, creux à
  l'abri du vent [§17].
- **La mer** : côtes, ressources marines (coquillages, poisson), marées, à anticiper dans
  le terrain et la faune [IMA §2.12].

### B.5 Les ressources et les traces [§9.2, §13]
- Les gisements sont des **stocks finis**, épuisables. La végétation et la faune se
  renouvellent selon leur dynamique.
- **Un état agrégé dans la simulation, un rendu individuel déterministe.** La simulation
  garde, maille par maille, des **fractions et des stocks** : arbres abattus (par essence
  et par âge), pierre prélevée par roche, humidité de surface, part brûlée et âge de la
  brûlure (cendres, repousse), usure des sols (sentiers, abords des camps), dépôts
  (déchets, os, éclats).
- **L'affichage en déduit chaque objet** de façon déterministe : si 30 % des arbres
  d'une maille sont abattus, ce sont toujours les mêmes 30 %, dans un ordre tiré de la
  seed et du lieu. Toutes les vues et tous les observateurs voient la même souche.
- **Ce sont des contraintes réelles**, pas du décor : le bois qui s'épuise autour d'un
  village pousse à aller plus loin, à changer de matériau, à inventer. La récolte fournit
  aux techniques leurs matériaux à propriétés.
- Le monde fini permet de sauvegarder l'état de chaque maille.
- La résolution de chaque état, sa dynamique de retour et son coût se fixent à
  l'ouverture du chantier concerné [§15].

### B.6 Le climat [§18.6]
- **Le climat dérive.** Il est influencé par les humains et les animaux, et à terme par un
  environnement astronomique (le soleil et ses états, une lune). C'est un modèle à part.
- À l'échelle paléolithique, l'effet humain est surtout **local** (feux, déboisement,
  microclimat) : l'architecture permet ce couplage sans le grossir.
- La lune apporte les marées et la lumière des nuits (chasse, prédateurs).

### B.7 Le feu naturel [§20.4]
Le monde produit des **feux naturels à leur fréquence réelle** : la foudre selon le climat
et la saison (la seule source naturelle constante, §20.1). Ni facilité ni retenue : la
découverte du feu se vit dans le monde (D.4).

---

## C. Le vivant

### C.1 Un même schéma pour tout le vivant et le milieu [§15.2, §16.2]
- Chaque tick suit la chaîne **`perception → mémoire et croyances → décision → action`**.
- **La perception** est une structure de données construite à partir du monde, canal
  par canal : thermique (air, vent, pluie, rayonnement, sol), vue (selon la lumière, le
  couvert, le relief), ouïe, odorat (selon le vent), social (qui est là, ce qu'il fait, ce
  qu'il dit), corps (faim, soif, froid, douleur, fatigue).
- **Le cerveau ne lit jamais le monde directement**, seulement sa perception, sa mémoire
  et son état. Rien n'échappe au modèle (toute influence passe par un canal déclaré),
  rien n'est omniscient.
- **L'attention** fait partie du modèle : tout arrive à la porte, tout n'est pas traité.
- **Chaque canal a sa cadence**, à mesurer (la vue et l'odorat sont les plus chers).
- **Le principe s'étend aux animaux, aux plantes et au milieu** : un arbre reçoit
  lumière, eau, chaleur, blessure, feu ; un sol reçoit pluie, piétinement, cendres. Chaque
  modèle est une unité `perception → état et mémoire → réaction`, et les sorties des uns
  sont les entrées des autres, par des canaux déclarés.
- Une perception étant une donnée, les bacs à sable fabriquent des milliers de
  perceptions de test et vérifient les réactions **sans faire tourner un monde**.

### C.2 L'humain [§9.4, §10.7, §14, §18.1, IMA §2.1, §2.8, §2.10]
- **Le corps** : une **simplicité réaliste**, un modèle plus large **validé en ordre de
  grandeur** (froid, faim, soif, fatigue, sommeil, maladie), affiné plus tard. Les modèles
  fins, les couches thermiques **et l'horloge de Skeldon**, sont **gardés à part** : ils
  servent de référence dans les bacs à sable et pourront être réintégrés. Le remplacement
  dans le monde vient après J0 [§23.3].
- **Des croyances plutôt que des savoirs** : une affirmation, une confiance, une origine.
  Les croyances fausses, partielles ou superstitieuses se transmettent aussi ; elles font
  diverger les traditions et préparent la matière du culte.
- **Apprendre, c'est être enseigné** : on imite, on montre, on pratique à deux, on
  raconte. Le canal social porte ce que les autres font et disent ; la diffusion suit des
  chemins observables (mariages, échanges, voisinage).
- **L'habileté grandit avec la pratique** ; un savoir porté par trop peu de gens peut se
  perdre.
- **La trace des décisions** : ce qui a été perçu, les options pesées, leur score, ce
  qui a gagné. La fiche montre le raisonnement (critère du BRIEF, et meilleur outil
  contre les bugs). Une plante ou un troupeau peuvent avoir la même trace.
- **Des traits héréditaires** (apparence, tempérament, aptitudes), transmis avec
  mutation : les lignées se voient.

### C.3 La faune [§10.6, §14]
- **Par troupeaux, avec individualité** : un troupeau réagit à son environnement, diffère
  de son voisin ; une bête peut le quitter ; il peut y avoir des conflits internes. Le
  petit gibier peut être un stock par maille.
- **Des espèces générées**, pas une liste terrestre, à partir de traits fonctionnels
  (masse, régime, vie en groupe ou seule, heures d'activité, milieu, défense). Leurs
  grandeurs découlent des **lois allométriques** (Kleiber, domaine vital, Damuth,
  gestation, vitesse) : une espèce inventée se valide contre les lois terrestres sans
  sourcer chaque espèce.
- **Plusieurs espèces par biome**, tirées d'un réservoir régional. La simulation
  regroupe ce qui joue le même rôle.

### C.4 La flore [§14]
La simulation travaille par **types fonctionnels** (caduc, conifère, arbuste, herbacée,
plante à fruits, à graines, à tubercules), en fractions par maille (B.5). L'affichage les
décline en essences générées. Les propriétés utiles à la technique (dureté du bois, fibre,
résine, comestibilité, toxicité) sont des traits de l'essence.

### C.5 Traits et apparence [§14]
**Les mêmes traits gouvernent le comportement et l'apparence.** Ce qu'on voit est
toujours la conséquence de ce qui est simulé. La diversité coûte peu si la simulation
travaille sur les traits et les rôles et que l'affichage génère le détail localement, de
façon déterministe. Le nombre de traits, la taille des réservoirs et les validations se
fixent à l'ouverture du chantier concerné [§15].

### C.6 Abris, constructions, établissements, élevage [§17]
Exigence de l'utilisateur : une logique de placement, d'interaction et d'évolution des
constructions ; d'abord des abris, des cabanes, des grottes ; l'élevage et la traite à
venir. **Rien dans l'architecture ne doit les bloquer.** L'analyse qui en tire des
exigences d'architecture est à valider à l'étape (d) (I.2).

---

## D. La technique, colonne vertébrale

### D.1 La boucle [§3.3, §9.3]
`contrainte → pression → idée → essai → adoption → transmission → oubli`
- Les modèles du monde **fournissent** des contraintes et des possibilités (matières
  vues, gestes pratiqués, manques ressentis). Chacun déclare le **maillon** qu'il nourrit.
- La technique **modifie en retour** ces modèles (le feu change le coût du froid, la
  poterie le stockage…).
- La technique avance **en même temps** que le reste du monde, à chaque jalon.

### D.2 Un système combinatoire [§10.5, §18.1, IMA §2.2]
- **Des matériaux à propriétés, des gestes qui les transforment, des techniques qui en
  sortent sans avoir été listées.** Pas d'arbre : chaque partie peut suivre un chemin
  différent.
- Une découverte est un **essai** qui peut échouer : on tente, on obtient un résultat, on
  retient (sous forme de croyance, C.2). Un savoir se décline en geste, outil, matériau
  ou connaissance.
- **Une physique naïve des matériaux** : des propriétés (dureté, fracture, plasticité
  humide, température de cuisson, combustibilité, imperméabilité, fibre) et des
  transformations qui suivent des lois (chauffer, mouiller, frapper, frotter, tresser,
  sécher). L'usage d'un objet s'évalue par ses propriétés. Écrire la liste des usages
  (« contenant = creux et imperméable ») ramènerait les recettes par une autre porte : d'où
  viennent les usages reste ouvert (I.2).
- **Le risque central** : que le combinatoire redevienne des recettes. C'est la partie la
  plus difficile et la plus centrale ; elle se construit petite (5 à 10 matériaux,
  5 gestes), se mesure, et ne doit produire ni rien ni n'importe quoi.
- **Les critères s'écrivent avant** (J1, [§20.2]).

### D.3 Le départ : période, bagage, apprentissage [§10.8, §18.2, §18.1, §20.3-4]
- **Plusieurs bandes lâchées en même temps**, ou un état de départ tiré au hasard mais
  cohérent.
- **Période : le Paléolithique moyen.**
- **Des humains génériques**, sans référence à une espèce. Le **bagage appartient à la
  bande** et se tire dans la fourchette sourcée de la période (vêtements simples, outils
  taillés, et pour certaines bandes l'entretien d'un feu trouvé, jamais son allumage : D.4) ;
  les bandes diffèrent entre elles.
- **Chaque humain doit apprendre** ce bagage : on voit l'apprentissage chez l'individu et
  l'évolution chez les clans (nouveaux gestes, meilleurs outils, essais ratés, savoirs
  perdus).
- **Un même savoir a des niveaux**, comme dans le réel.

### D.4 Le feu : un écart assumé [§20.4]
- **Au départ, aucune bande ne sait allumer le feu.** Certaines (tirage) savent entretenir
  un feu trouvé. Dans le réel, l'usage habituel du feu précède la période : c'est un
  **décalage voulu, nommé comme tel**.
- Le feu **se découvre par niveaux** : s'en approcher, en tirer parti, l'entretenir, le
  transporter, l'allumer.
- Il naît des feux naturels à leur fréquence réelle (B.7).

### D.5 Le rythme de l'innovation : un écart assumé [§19.3, §20.1]
Le monde **peut inventer plus vite que la Terre**. L'écart est **nommé et mesuré**, jamais
obtenu par une constante réglée (règle 10). Le rythme archéologique (10⁴ à 10⁵ personnes,
premières attestations biaisées par la conservation) n'est pas dans le régime d'un monde
de quelques centaines d'humains : il ne sert pas de cible.

### D.6 La culture visible [§18.1, IMA §2.7]
Un **style par clan** (motifs, parures, couleurs, formes, disposition des huttes, rites
funéraires) qui dérive par transmission et par mélange ; **une langue par clan** pour les
noms de personnes et de lieux, qui dérive. Les clans se reconnaissent d'un coup d'œil et
leurs contacts se lisent sur leurs objets. Les vêtements, outils et parures viennent de ce
que le clan sait faire et des matériaux qu'il a [§14].

---

## E. Le temps, la persistance, les mondes

### E.1 La vitesse du monde et celle du regard [§6.4, §7.3, §18.3]
- **Le monde** tourne aussi vite que la machine le permet, ou à une vitesse choisie.
- **Le regard** peut suivre un humain à la vitesse humaine, en différé, grâce au rejeu,
  sans ralentir le monde. La loupe est gardée.
- Il faut pouvoir **faire des bonds dans le temps, ralentir pour observer, revenir en
  arrière**.

### E.2 Monde public et mondes de développement [§18.4]
- **Un monde public** tourne sur une version du code ; le développement se fait sur des
  **mondes de développement**.
- **Une version publique fixe**, sur de longues périodes. À une mise à jour : instantané,
  migration, reprise du monde en cours [§22, §23.2]. Un nouveau monde ne démarre que si la
  migration est impossible (le passage au globe) ; l'ancien reste consultable.
- Chaque changement de format vient avec sa migration et un test (un instantané migré
  reprend, ses invariants tiennent) ; une migration donne une valeur de départ à tout état
  nouveau, et le régime transitoire se voit [§22.1].
- La loupe et le rejeu ne traversent pas une migration : ils partent des instantanés pris
  après elle. **Écart accepté** [§23.2].

### E.3 Si toutes les bandes meurent [§18.5]
Le monde continue, on regarde la nature reprendre le dessus, et on propose d'arrêter le
monde.

### E.4 Les mondes « et si » [§18.7]
Acceptés comme mode de jeu et comme outil de débogage : revenir à un instant passé,
changer une seule chose, comparer les deux histoires. **Exigence : des instantanés
réguliers du monde.**

---

## F. L'affichage et la plateforme

### F.1 Les vues [§10.4, §15.3, §16.1]
- **Trois vues** : **orbitale** (le globe de loin, les zones peuplées ; tourner autour, s'y
  déplacer, relief visible, éventuellement faux relief), **aérienne** à plat,
  **isométrique** assez large (dézoomer loin, voir le relief, tourner autour d'un point,
  caméra plus libre).
- Chaque vue a un zoom borné ; on passe de l'une à l'autre par des touches ou des boutons.
- **Le détail d'un humain** : un zoom plus proche, ou une vue rapprochée dans sa fiche
  (une petite scène centrée sur lui).
- **Le style de rendu** : 3D pixel-art (§24.2), portée dans le client avec J2 ; d'ici là, on garde ce qui existe.
- **Les constructions gardent leur orientation dans le monde**, quel que soit l'angle de la
  caméra : sans cela, les plans de village et les chemins deviennent incohérents (exigence de
  l'utilisateur, 2026-11-23, essai E3D).

### F.2 Ce que l'affichage montre en plus [§18.1, IMA §2.9, §4]
- **Le son** : vent, pluie, oiseaux selon le biome et l'heure, feu, voix au campement,
  tiré de l'état simulé.
- **Les modes** : la **frise** pour remonter le temps et les mondes « et si » ; le **globe
  en accéléré** (feux, forêts qui reculent, sentiers qui deviennent des chemins, une
  technique qui se répand) ; **le monde vu par un clan** (sa carte mentale, ses noms de
  lieux, base du futur multijoueur) ; **« pendant ton absence »** (les moments forts depuis
  la dernière visite) ; **le laboratoire** (les bacs à sable ouverts sur la plateforme) ;
  **la galerie des mondes** (plusieurs seeds côte à côte) ; **l'arbre généalogique
  vivant** ; **les extraits** (exporter une animation ou une image).

### F.3 Une seule plateforme [§6.6, §3.5, §11.5]
- **Servie par le serveur de Cairn**, dans le style de `docs/domaines/STYLE.md`, avec deux
  côtés :
  - **le monde** : gestionnaire de mondes, documentation, accès au monde ;
  - **le suivi** : modèles, chantiers, ordre, interactions, validations.
- **Une source unique et structurée** (une donnée par modèle, chantier et jalon), d'où
  l'on tire les vues : carte des modèles (entrées, sorties, niveau, validation, maillon),
  feuille de route (jalons, critère, dernier chiffre avec son commit), tableau des
  chantiers (état, qui, ce qui bloque quoi), table des analogues, validations des bacs à
  sable.
- **L'utilisateur intervient depuis la plateforme** : il voit l'avancement, valide,
  répond et lance les chantiers, par une **file de décisions** (valider une porte,
  trancher une question de vision, accepter une clôture).
- Elle commence par ce qui sert J0 et J1 [§19.10].
- Une maquette précède sa construction (étape c).

### F.4 Le journal statistique [§15.1]
- **Un journal d'événements en ajout seul**, structuré (date, type, chantier, commit,
  variante, données) : chantier ouvert, bloqué, clos ; essai ; banc lancé ou fini (seeds,
  régime, durée, verdict) ; test vert ou rouge ; décision de l'utilisateur.
- **Écrit par le harnais et les bancs**, pas à la main : chaque chiffre porte son commit
  et sa variante.
- **Les séries des simulations** (populations, morts par cause, techniques connues, coût
  d'un tick…) enregistrées à la cadence de chaque phénomène, en courbes sur la plateforme.
- **Un détecteur d'inédit** : premières fois, records, valeurs hors distribution. C'est
  aussi la matière de « pendant ton absence » et de la future Chronique.

---

## G. L'architecture : les exigences

Ce que l'architecture (étape d) doit tenir. Les choix techniques eux-mêmes se font à
l'étape (d).
1. **Des frontières de modèle** : sortir de `Sim::step` les sous-systèmes, chacun avec
   une interface explicite `perception → état et mémoire → réaction`, et
   l'ordonnancement en une liste lisible [§3.4, §16.2].
2. **Des paramètres en données** : un fichier par modèle (valeur, unité, fourchette,
   source). Une variante est un fichier, pas un binaire [§3.4].
3. **Un harnais de scénarios unique** : un cas = un contexte × des variantes × des seeds,
   avec des **propriétés attendues écrites avant**, vérifiées sur des distributions,
   jamais une suite d'actions. Un modèle se valide seul en quelques secondes ; les bancs
   longs restent pour l'intégration [§3.4].
4. **Un niveau de détail par famille de modèles** (agrégé, statistique, individuel,
   physique). On ne monte d'un niveau que si une mesure montre que le niveau inférieur
   fausse une décision humaine ou technique [§9.4].
5. **Le déterminisme** gardé dans toute la refonte [§2.2].
6. **Des instantanés réguliers** du monde (E.4).
7. **L'état par maille** à la résolution qui suffit, rendu individuel déterministe (B.5).
8. **Les constructions et l'élevage non bloqués** (C.6) ; **une ville doit pouvoir
   émerger** ; un calcul des humains en masse doit rester possible plus tard, sans perdre
   le déterminisme ni l'émergence — c'est la question d'architecture la plus difficile,
   elle n'a pas à être résolue maintenant [§11.2, §12.5].
9. **Le couplage climat ← humains et animaux** possible sans être grossi (B.6).
10. **Le multijoueur non empêché** (A.3).
11. **Un terrain qui ne soit pas qu'une carte des hauteurs** : falaises verticales, surplombs,
    grottes creusées demandent des volumes en plus de l'altitude, pour le générateur comme pour
    le rendu (essai E3D-R, 2026-11-23 ; point du plan de phases, décision de l'utilisateur).
    Les rivières devront aussi paraître naturelles (tracé, largeur), à reprendre avec
    l'hydrologie du générateur.

---

## H. La méthode et l'organisation

### H.1 Un chantier [§9.7, §10.11, §3.6]
- **Un document court** : objectif, maillon servi, jalon auquel il contribue, budget de
  temps, critère de fin écrit à l'ouverture, décision prise. Le journal brut va à part.
- **La porte** de la règle 11 gagne une condition : *le chantier sert-il le jalon en
  cours ?*
- **Un seul chantier ouvert par session.** Un voisin découvert va au registre.
- **Budget dépassé** : on garde ce qu'on a, on écrit la limite, on clôt ou on demande.
- **Chaque jalon produit une démo montrable** sur la plateforme.

### H.2 Quand un chantier bloque sur un manque [§11.3, §12.1]
1. **Manque prévisible** (une dépendance que l'inventaire aurait dû montrer) : erreur de
   plan. On suspend le chantier (état écrit), on corrige le plan du jalon, l'utilisateur
   valide le nouvel ordre.
2. **Manque réel, au service du même jalon** : le chantier passe à « bloqué par X », avec
   ce qu'il sait ; X passe la porte et devient le chantier ouvert ; quand X est fini, on
   revient de droit au chantier bloqué.
3. **Manque hors du jalon** : on clôt en écrivant la limite (« vrai sous l'hypothèse X,
   non modélisé ») ; X va au registre sans être ouvert.
- **Profondeur 1** : un chantier bloqué attend un seul chantier. Si X bloque à son tour,
  on arrête et on demande.

### H.3 Les tests [§11.3, §12.1]
Une fusion qui fait passer au rouge un test vert est bloquée. Un test rouge parce qu'il
attend un mécanisme absent est **marqué « attend X »** avec le code du chantier, visible
dans le suivi, sans bloquer.

### H.4 La documentation [§3.6, §2.5]
- Un **noyau de règles court et hiérarchisé**, les règles payées cher rangées par thème.
- `JOURNAL.md`, `ETAT.md`, `CARTE.md` et les gros fichiers de chantier deviennent des
  archives explicites.
- Le paragraphe « Où reprendre » est **remplacé par la vue de suivi**.

### H.5 L'autonomie, en deux temps [§11.5, §12.3]
1. D'abord **la méthode tenue par la structure** : ses règles vivent dans les données du
   suivi, que les sessions lisent et écrivent, et non dans la mémoire de Claude.
2. Ensuite **l'autonomie** : la file de décisions de la plateforme (F.3).

### H.6 Les machines [§6.3]
La VM de développement actuelle ; la Pi pour les bancs et les essais ; **à terme un VPS à
2 cœurs et 8 Go** pour le serveur 24/7.

### H.7 Les étapes et le premier jalon [§7.4, §8, §20.2, §21]
- **Étapes** : (a) le cadrage (ce fichier) ; (b) l'inventaire (`docs/INVENTAIRE.md`) ;
  puis le **plan de phases** (ce qu'on garde, ce qu'on remplace, les priorités), fait par
  les deux sessions ensemble ; (c) la maquette de la plateforme ; (d) l'architecture
  cible ; (e) la migration en jalons courts, chacun montrable.
- **Le premier jalon est découpé** :
  - **J0** : découpe de `Sim::step` en frontières de modèle **à comportement constant**
    (même monde au bit près, sur le monde plat actuel) et coût ventilé par modèle ;
  - **J1** : bac à sable de la technique combinatoire, hors monde, critères écrits avant ;
  - **J2** : le globe ;
  - **J3** : des bandes avec bagage, apprentissage et perte, visibles sur la plateforme.
- **Rien ne se construit** avant que la session sim ait fini son chantier et que les deux
  sessions aient mis en commun ; tous les chantiers restent gelés jusqu'à la fin de la
  révision [§6.5, §12.8].

### H.8 Le BRIEF [§22]
On repart du BRIEF et on le modifie, en disant clairement ce qui a changé. Il en change
notamment : le monde infini → un globe fini ; 1 000 à 5 000 humains simulés individuellement
→ aucun plafond de population, des villages de 200 au plus à l'horizon proche, sans calcul de
masse pour l'instant ; l'arbre de 8 techniques → le système combinatoire ; l'horizon du bronze
→ un horizon ouvert ; les six phases → J0 à J3 ; la divinité en phase 6 → après tout le reste.

### H.9 Les sessions [§8, §21, §23]
- Partage **provisoire** pour la remise en ordre : la session web compile le cadrage, la
  session sim fait l'inventaire, le plan de phases se fait ensemble.
- Ensuite, deux sessions, chacune avec sa spécialité. **J1, le bac à sable de la technique,
  va à la session web** [§23.4] ; la session sim fait J0 puis le globe. Partage proposé pour
  la suite (à confirmer au plan de phases) : la session sim, le monde et ses modèles ; la
  session web, la technique et le regard (plateforme, vues, essai 3D) [§22.1]. Le découpage définitif se fixe **après le plan de phases**, quand
  J0 aura tracé les frontières des modèles, et avec le coût mesuré.

---

## I. Ce qui reste ouvert

### I.1 Questions de vision (à l'utilisateur)
1. **Les types de J1** : J1 va à la session web, mais il fixerait seul ses types (matériau,
   geste, croyance, besoin du corps) avant l'architecture (d) [§22.2, 14]. **R** : les écrire
   avec la session sim, à l'étape (d), avant le code de J1.
2. **Le rendu 3D** — *tranché le 2026-11-23 (`CADRAGE.md` §24.2) : 3D pixel-art, portée avec J2.* L'essai E3D est clos (`docs/domaines/interface/chantiers/E3D.md`). Le
   rendu 3D pixel-art plaît à l'utilisateur (village en volumes, relief réel de Gavarnie) ; il
   tient la cadence sur le téléphone et sur l'écran du portable, pas encore en pixel ×1 sur le
   grand écran en vue moyenne (deux critères de distance à rendre relatifs au pixel). **R** :
   retenir la 3D pixel-art ; la décision s'écrit au plan de phases.
3. **L'année de 365 jours au passage au globe** (J2) [§22.1] — *retenue par défaut le 2026-11-23 (§24.5).*

### I.2 Recommandations à valider
- **Abris et constructions** [§17], à l'étape (d) : un abri est une **fonction** (des lieux
  qui portent des propriétés : protection contre pluie, vent, froid, prédateurs ;
  capacité, durée de vie, entretien), pas un type de bâtiment ; l'humain cherche des
  propriétés, et une hutte n'apparaît que lorsqu'un savoir permet de les fabriquer ;
  l'emplacement naît de la décision (eau, bois, pente, vent, soleil, inondation, parenté,
  défense, abris déjà là), validé contre l'ethnographie et l'archéologie ; une
  construction vit (usure, réparation, agrandissement, abandon, traces) ; elle est perçue
  par les humains et les animaux ; l'élevage est une **relation** (tolérer, nourrir,
  approcher, parquer, traire, abattre) qui peut mener à la domestication par sélection de
  traits. Exigences : constructions = objets à propriétés ; abris naturels et construits
  partagent ces propriétés ; emplacement choisi par un agent ; liens entre constructions
  mesurables ; liens d'usage et de propriété entre constructions, humains, clans et
  animaux ; aucune borne à la taille d'un établissement.
- **Le milieu n'est pas un agent** [§19.7] : pour le milieu, percevoir veut dire recevoir
  les entrées d'un champ mis à jour par maille, à sa propre cadence ; seuls les êtres
  mobiles sont des agents (précise C.1).
- **Les usages viennent des besoins du corps** (porter, couper, se chauffer), pas d'une
  liste d'objets ; les critères de J1 : nombre de chemins distincts sur au moins 4 seeds,
  part des découvertes attestées en préhistoire, avec des seuils écrits avant [§19.8].
- **Le déterminisme entre machines** [§19.9] : Pi (ARM), VM et VPS (x86) ne rejouent pas
  forcément le même monde. Décision à prendre tôt (étape d) : discipline des flottants, ou
  instantanés qui font foi et rejeu sur la machine qui les a produits. La migration des
  versions (E.2) suppose déjà des instantanés qui font foi.
- **Le temps à plusieurs cadences** [IMA §2.4, §18.2] : chaque modèle avance à son rythme
  et se réveille sur un événement (un dormeur, une forêt, un troupeau au repos par pas
  longs) ; des modèles agrégés pour les longues durées. C'est ce qui rendrait possibles
  les bonds dans le temps (E.1) et les siècles.
- **Le monde de développement** se dimensionne sur la **viabilité d'un réseau de
  mariages**, pas sur la bande, et se teste aux deux bouts : ≈ 150 et ≈ 500 personnes
  (règle 11 B2) ; l'extinction par manque de partenaires est une grandeur à mesurer, pas
  un risque à supposer [§19.11, §20.1].
- **Le sort des chantiers gelés** dans le plan de phases : avec des vêtements dans le
  bagage (D.3), la prémisse de FRD (« humain nu ») tombe ; FB-2 reste sur la branche
  `fb2` (retour de l'inventaire).

### I.3 À sourcer
- Densité d'éclairs du tempéré, de la Sibérie et de la savane (le Canada est fait : 0,5 à 1,5 éclair
  au sol par km² et par an, l'été) [§20.2].
- Feux de foudre par 1 000 km² et par an selon le biome. Ordre de grandeur calculé pour le Canada :
  ≈ 1 à 1,3, soit ≈ 1 feu pour 1 000 éclairs au sol [§20.2].
- L'exogamie chiffrée : part des mariages hors de la bande, distance entre conjoints. Le peu trouvé
  (Wik : 76 % entre dialectes) dit que les mariages entre groupes sont la règle [§20.2]. Articles à
  demander : Marlowe 2004, Hill et al. 2011 et son supplément, Blurton Jones 2016, Sutton et Rigsby,
  Birdsell, Wobst 1974.
- La taille des cellules de circulation atmosphérique (≈ 1 000 km avancé, non sourcé)
  [§19.1].
- Le seuil de population sous lequel un savoir se perd [§18.2].
- Le rythme réel : intervalle entre innovations, durée des industries (non trouvé)
  [§18.2] ; le propulseur (non trouvé).
- Les validations du vivant : richesse en espèces par biome [§14].
- Les formes d'établissement : distances entre huttes, orientation, taille et plan des
  campements, puis des villages [§17].
- Les cartes de référence du terrain : distribution des pentes, taille des taches de
  forêt [§11.4].

### I.4 Mesures et travaux à faire
À côté de chaque mesure, écrire le régime visé (surface réelle du monde, nature partout ou
sous périmètre) [§22.2].
- **Le graphe des modèles** (entrées, sorties, maillon, constantes, types lus par le client),
  avant le plan de phases : l'inventaire ne l'a pas [§22.2, 5]. Territoire de la session sim.
- **Le coût de la nature hors périmètre** (P12, M3) : banc `cout` avec le champ éveillé sur
  100, 1 000 et 10 000 km² [§22.2, 1]. M2 a mesuré 25 à 57 µs par km²-heure sur 123 à 258 km²
  chargés ; étendu aux 340 000 km² de terres du globe de 300 km, un pas coûterait 8 à 19 s.
  Il faudra une nature bien moins chère par km², ou agrégée loin des humains [§23].
- **Le coût des humains** dans le bon régime : machine calme, 4 seeds, 40, 160 et 500 humains
  répartis entre plusieurs foyers, été et hiver [§22.2, 12]. M2 (1,3 à 2,0 ms par
  humain-heure) vient de 2 seeds, une saison, une machine chargée, 160 humains au même foyer ;
  l'estimation de 12 à 20 ans par jour réel à 270 humains est calculée.
- **Le monde cible**, à déduire de ces deux coûts et du VPS [§7.2].
- **Le globe de 300 km** : les aires des taches de biome en 2D dans le générateur actuel
  (le témoin), puis une fois les échelles du générateur rendues fonction du rayon ; la durée
  du jour selon la distance à l'équateur [§22.2, 3].
- **La taille d'un instantané**, pour décider jusqu'où remonter le temps [§19.15, §22].
- **Le témoin de J0** : scène, horizon, seeds, empreinte journalière, et le voir échouer quand
  on change l'ordre d'éviction des chunks [§22.2, 6].
- **Le coût de la perception, canal par canal**, et la cadence de chacun [§15.2]. Selon
  l'inventaire, le cerveau lit le monde en direct (`nearest_spring`, `edible_kcal`, `tile`) ;
  la perception n'existe qu'en partie (la vue et le vent, pour le gibier).
- **L'extinction par manque de partenaires** à ≈ 150 et ≈ 500 personnes (I.2).
- **Le rejeu entre machines** : la Pi rejoue-t-elle le monde de la VM au bit près (I.2) ?
- **L'expérience n° 1** : le nombre d'événements techniques par jour réel, dès que la
  technique tourne (A.3).

### I.5 Risques connus [IMA §3]
| Risque | Parade envisagée |
|---|---|
| Le combinatoire ne produit rien, ou n'importe quoi | Commencer minuscule, mesurer diversité et plausibilité sur beaucoup de seeds, valider en ordre de grandeur contre la préhistoire |
| Rien ne se passe à l'écran | Temps à plusieurs cadences, accélération quand le monde est calme, détecteur d'inédits et frise |
| Le coût de la perception explose | Cadence par canal, regroupement (troupeaux, types de plantes), perception de ce qui a changé seulement |
| La refonte dure sans rien de visible | Un jalon, une démo ; garder client, serveur, rejeu, génération ; migrer modèle par modèle |
| Le globe ne se teste pas sur la VM (pas de carte graphique) | Vues 3D testées sur la machine de l'utilisateur ; rendus PNG hors ligne sur la VM |
| L'autonomie fait dériver | Méthode tenue par les données du suivi, budget par jalon, file de décisions |
| Monde persistant contre code qui change | Politique d'époques (E.2) avant le serveur 24/7 |
| Trop de paramètres générés à calibrer | Valider par des lois générales (allométrie, densités par biome) |
| Les bacs à sable deviennent des scénarios scriptés | Propriétés tirées du réel en fourchettes, sur des distributions de cas |
| La plateforme livrée avant le monde | Elle commence par ce qui sert J0 et J1 [§19.10] |

---

## J. Décisions qui se remplacent

| Sujet | Remplacée | Prime |
|---|---|---|
| Forme du monde | un continent entouré d'océan [§9.2] | plusieurs terres sur un globe [§10.4] |
| Premier jalon | un seul jalon : petit globe, bandes, technique minimale [§12.7] | J0 à J3 [§20.2] |
| Période de départ | Paléolithique moyen tardif ou début du supérieur, à choisir [§18.1] | Paléolithique moyen [§20.4] |
| Feu au départ | « feu entretenu ou allumé » dans le bagage [§20.3] | aucune bande ne sait l'allumer, certaines l'entretiennent [§20.4] |
| Rythme de l'innovation | « laisser le rythme émerger » et le comparer au réel [§18.2] | écart assumé, mesuré en événements par jour réel [§19.3, §20.1] |
| Monde de développement | dix bandes de 27 personnes [§18.2] | dimensionné sur le réseau de mariages, testé à ≈ 150 et ≈ 500 (à valider, I.2) [§20.1] |
| Versions publiques | pause et nouveau monde à chaque grosse version [§18.4] | version fixe et migration ; nouveau monde si la migration est impossible [§23.2] |
| Style de rendu | « se tranche plus tard » [F.1] | 3D pixel-art, portée avec J2 [§24.2] |
| Mode local du client | gardé [A.2] | retiré [§24.3] |
| Taille du globe | rayon de 150 à 300 km, à mesurer [§11.1, §19.13] | 300 km [§23.1] |
| Horloge du sommeil | Skeldon branchée (SOM-2, inventaire) | mise à part, modèle simple dans le monde [§23.3] |
| Apprentissage de Rust | une finalité du projet [§9.1] | n'est plus un but [§10.1] |
| Le BRIEF | référence obligatoire | modifié en le disant (H.8) [§22] |
