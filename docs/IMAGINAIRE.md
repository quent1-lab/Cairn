# Cairn — exercice d'imagination (2026-11-22)

Demande de l'utilisateur, avant le tour de contradicteurs : se projeter. Partir de la
simulation actuelle et de celle qu'imagine l'utilisateur, voir ce qu'elle pourrait
devenir, ce qui n'a pas été pensé, ce qui pourrait bloquer, ce qui améliorerait la
simulation, l'affichage et les modes de jeu. Le tout en gardant la logique du cadrage
(`docs/CADRAGE.md`, §6 à §17) : tout émerge, rien n'est scripté, et la physique et la
biologie sont celles de la Terre.

Ce ne sont pas des décisions, ce sont des pistes. Chacune porte un repère : **[V]**
pour une question de vision qui revient à l'utilisateur, **[A]** pour une exigence à
garder en tête pour l'architecture, **[J]** pour une idée de jeu ou d'affichage.

---

## 1. Une soirée dans deux ans

On ouvre la plateforme. Le globe tourne lentement. Sur la terre de l'Est, des points
orangés brillent du côté de la nuit : ce sont des foyers. Sur la grande terre du Sud,
il n'y en a aucun. Les bandes y ont survécu sans jamais garder le feu, et elles vivent
au bord des lacs. Un bandeau annonce : « Première fois : un récipient en argile cuite,
clan des Hautes-Eaux, il y a 3 jours ».

On descend. La vue aérienne montre une vallée où les forêts se sont éclaircies en
taches autour de trois campements. Un sentier usé les relie : personne ne l'a tracé,
il est né des allers et retours. On passe en isométrique. On tourne autour d'un
surplomb rocheux noirci de suie, avec des huttes adossées à la paroi. Une femme
ramène de l'argile du ruisseau, son enfant la suit. On ouvre sa fiche. On voit ce
qu'elle perçoit (le froid qui monte, la pluie qui arrive, la sœur qui l'appelle), ce
qu'elle croit (« l'argile rouge du coude ne casse pas au feu »), d'où lui vient ce
savoir (de sa mère, qui le tenait d'une voisine d'un autre clan), et pourquoi elle
fait ce qu'elle fait.

On recule dans le temps : la frise montre la poterie qui se répand de clan en clan
en suivant les mariages. On revient au présent. On regarde l'heure suivante en direct,
puis on referme. Le monde continue sans nous.

---

## 2. Ce qui n'a pas encore été pensé

### 2.1 Le savoir n'est pas toujours vrai : des croyances plutôt que des savoirs [A] [V]
Avec la technique combinatoire, un humain apprend des **propriétés** (« ce bois brûle
longtemps », « cette pierre se taille en éclats »). Dans le réel, beaucoup de ces
connaissances sont fausses, partielles ou superstitieuses, et elles se transmettent
quand même. Si le modèle stocke des **croyances** (une affirmation, une confiance,
une origine) au lieu de vérités, on obtient gratuitement des erreurs crédibles, des
traditions qui divergent d'un clan à l'autre, des tabous, et plus tard la matière de
la religion (la divinité, §16.1 du cadrage, pourra s'appuyer dessus).

### 2.2 Le risque central : la technique combinatoire peut se changer en recettes [A]
Si l'on écrit « argile + feu → céramique », on a réécrit un arbre sous un autre nom.
Pour que ce soit vraiment combinatoire, il faut une **physique naïve des matériaux** :
des propriétés (dureté, mode de fracture, plasticité humide, température de cuisson,
combustibilité, imperméabilité, fibre) et des **transformations qui suivent des lois**
(chauffer au-delà d'un seuil, mouiller, frapper, frotter, tresser, sécher). Il faut
aussi évaluer l'**usage** d'un objet par ses propriétés : un contenant, c'est une
forme creuse et imperméable, un tranchant, c'est un bord dur et fin. C'est la partie
la plus difficile du projet. Il faudra la commencer petite (5 à 10 matériaux, 5 gestes),
la mesurer, et vérifier qu'elle ne produit ni rien ni n'importe quoi.

### 2.3 Ce que les bandes savent en arrivant [V]
Un Homo sapiens d'il y a 50 000 ans savait entretenir le feu, tailler la pierre,
porter des peaux, construire un pare-vent. Partir de zéro savoir, c'est simuler des
humains qui n'ont jamais existé, et c'est ce qui a mené au drame du froid (FRD : des
adultes nus qui gèlent en une nuit). Le départ « aléatoire mais cohérent » (§10.8)
pourrait tirer pour chaque bande un **bagage d'époque** varié : un peu plus ou un peu
moins, avec des croyances différentes. **Question** : à quelle époque correspond le
départ ?

### 2.4 Le temps à plusieurs vitesses [A]
1 000 ans à un tick par heure, c'est 8,8 millions de ticks. Tout ne demande pas
d'être calculé à chaque heure : un dormeur, une forêt, un troupeau au repos peuvent
avancer par pas plus longs. Un **ordonnancement à plusieurs cadences** (chaque modèle
avance à son rythme et se réveille sur un événement) est probablement ce qui rendra
possibles à la fois le direct à hauteur d'homme et les siècles. C'est une exigence
forte pour l'architecture, à poser dès le début.

### 2.5 Un monde persistant et un code qui change [A] [V]
Le monde tourne pendant des mois, mais le code change chaque semaine. Un monde est
lié à une version du code : comment le faire survivre à une évolution d'un modèle ?
Les options : (a) une **époque par version majeure** (on démarre un nouveau monde et
l'ancien devient une archive consultable), (b) une migration d'état à chaque
changement, coûteuse, ou (c) un monde « vitrine » stable et des mondes de
développement jetables. **Question** pour l'utilisateur. C'est aussi ce qui permet de
garder les histoires passées.

### 2.6 Un monde qui s'éteint [V] [J]
Avec quelques milliers d'humains en petites bandes, toutes peuvent mourir : froid,
famine, épidémie, dérive génétique dans les petits groupes. Que se passe-t-il alors ?
On constate et on archive ? Une nouvelle bande arrive par la mer ? On recommence ?
C'est une vraie question de jeu, et l'extinction est aussi un résultat intéressant.

### 2.7 La culture au-delà de la technique [J]
La technique se voit sur les objets. La **culture** se voit aussi : motifs, parures,
façon de disposer les huttes, rites funéraires, noms. Un **générateur de style par
clan** (motifs, couleurs, formes) qui dérive par transmission et par mélange, comme une
langue, rendrait les clans **reconnaissables d'un coup d'œil**, et l'histoire de leurs
contacts se lirait sur leurs objets. Même chose pour les noms de personnes et de lieux :
une langue par clan, qui dérive. Coût de simulation faible, effet visuel fort, et c'est
une pièce de portfolio.

### 2.8 Apprendre, c'est être enseigné [A]
La transmission ne se fait pas par « rencontre à 5 % ». On imite, on montre, on
pratique à deux, on raconte. Le canal social de la perception (§15.2) devrait porter
**ce que les autres font et disent** : c'est par là qu'un geste vu chez un voisin
devient un essai chez soi. La diffusion d'une technique devient alors un phénomène
observable, avec ses chemins (mariages, échanges, voisinage).

### 2.9 Le son [J]
Le vent, la pluie, les oiseaux selon le biome et l'heure, le feu qui crépite, des voix
lointaines au campement. C'est peu coûteux, ça se tire de l'état simulé, et ça change
beaucoup l'appréciation d'un visiteur. Personne n'en a parlé.

### 2.10 Expliquer : « pourquoi fait-il ça ? » [A] [J]
Avec l'architecture perception → décision, chaque décision peut garder sa **trace** :
ce qui a été perçu, les options pesées, leur score, ce qui a gagné. La fiche montre
alors le raisonnement. Une plante ou un troupeau peuvent avoir la même trace. C'est
un critère du BRIEF, et c'est aussi le meilleur outil pour attraper un bug.

### 2.11 Le climat qui change à long terme [V]
Sur des millénaires, le climat dérive : glaciations, assèchements. Ce sont de vraies
pressions sur l'innovation et les migrations. On garde un climat stationnaire, ou on
autorise une dérive lente et naturelle ?

### 2.12 La mer [A]
Plusieurs terres séparées par la mer : il faudra simuler les côtes, les marées peut-être,
les ressources marines (coquillages, poisson), et à terme la navigation comme technique
combinatoire (flotter, propulser, s'orienter). Le terrain et la faune marine doivent
l'anticiper.

---

## 3. Ce qui pourrait bloquer

| Risque | Pourquoi | Parade |
|---|---|---|
| La technique combinatoire ne produit rien, ou n'importe quoi | Physique des matériaux trop pauvre ou trop permissive | Commencer minuscule, mesurer la diversité et la plausibilité des découvertes sur beaucoup de seeds, valider contre la préhistoire réelle en ordre de grandeur |
| Rien ne se passe à l'écran | Les découvertes sont rares, des siècles peuvent passer | Temps à plusieurs vitesses, accélération automatique quand le monde est calme, détecteur d'inédits et frise des moments forts |
| Le coût de la perception explose | Chaque être perçoit à chaque pas | Cadence par canal, regroupement (troupeaux, types de plantes), perception paresseuse (seulement ce qui a changé) |
| La refonte dure trop longtemps sans rien de visible | Tout reconstruire avant de montrer | Chaque jalon montre quelque chose ; garder le client, le serveur, le rejeu, la génération ; migrer modèle par modèle |
| Le globe ne se teste pas sur la VM | Pas de carte graphique, rendu logiciel lent | Tester les vues 3D sur la machine de l'utilisateur ; garder des rendus PNG hors ligne pour la VM |
| L'autonomie fait dériver | Plusieurs sessions sans garde-fou | Méthode tenue par les données du suivi (§11.5), budget par jalon, file de décisions |
| Monde persistant contre code qui change | Les états anciens deviennent invalides | Politique d'époques (§2.5) décidée avant le serveur 24/7 |
| Trop de paramètres générés à calibrer | Espèces, traits, matériaux | Valider par des lois générales (allométrie, densités par biome), pas paramètre par paramètre |
| Les bacs à sable deviennent des scénarios scriptés | On écrit ce qu'on veut voir | Propriétés tirées du réel et écrites en fourchettes, sur des distributions de cas, jamais une suite d'actions |

---

## 4. Ce qui pourrait enrichir l'affichage et les modes de jeu

- **Remonter le temps et bifurquer [J] [A]**. Le déterminisme rend possible une
  **frise** où l'on recule dans l'histoire, et des **mondes « et si »** : partir d'un
  instant passé, changer une chose (une foudre, une bande de plus) et comparer les deux
  histoires. Il faut pour cela des instantanés réguliers. C'est rare, et propre à
  Cairn.
- **Le globe en accéléré [J]**. Les feux qui s'allument, les forêts qui reculent autour
  des villages, les sentiers qui deviennent des chemins (§13), une technique qui se
  répand comme une tache de couleur.
- **Le monde vu par un clan [J]**. Afficher la carte telle que le clan la connaît (sa
  mémoire), avec ses noms de lieux. C'est la base naturelle du futur mode multijoueur
  (chaque joueur ne voit que ce que son clan sait).
- **« Pendant ton absence » [J]**. À la connexion, un résumé des moments forts depuis la
  dernière visite, tiré du journal des inédits.
- **Le laboratoire [J]**. Les bacs à sable, ouverts sur la plateforme : poser une bande
  dans un biome choisi, avec un bagage choisi, et regarder ce qui se passe. C'est utile
  pour tester, et parlant pour un visiteur.
- **La galerie des mondes [J]**. Plusieurs seeds côte à côte, avec leurs histoires
  différentes. C'est le « vrai test » du BRIEF, rendu visible.
- **L'arbre généalogique vivant [J]**. Les lignées, leurs traits hérités visibles, les
  savoirs qui passent de génération en génération.
- **Les extraits [J]**. Exporter un moment (une courte animation, une image du globe)
  pour le portfolio ou pour le partager.

---

## 5. Questions de vision soulevées

1. À quelle **époque** correspond le départ, et donc le bagage des bandes (§2.3) ?
2. Quelle **politique pour un monde persistant** quand le code change (§2.5) ?
3. Que se passe-t-il quand **toutes les bandes meurent** (§2.6) ?
4. Le **climat** reste stationnaire, ou dérive lentement sur des millénaires (§2.11) ?
5. Les **croyances fausses** (§2.1), la **culture visible** (§2.7) et le **son**
   (§2.9) entrent-ils dans le cadrage ?
6. Les **mondes « et si »** (§4) t'intéressent-ils assez pour peser sur l'architecture
   (instantanés réguliers) ?
