# J1 — les modèles nuls et le plan des constantes (version 1, 2026-11-24, avant le code)

Figés par le commit de ce fichier. Les nuls sont des **témoins** : on ne les améliore pas après
avoir vu une run. Une révision (version 2, datée) n'est permise que pour un défaut de
spécification (une ambiguïté qui laisse deux codes possibles), jamais pour un résultat ; toutes les
runs déjà faites sont alors refaites.

## 1. Ce que les trois modèles partagent
Le modèle de J1 et ses deux nuls tournent dans **le même harnais** : même bande (25), mêmes
matériaux et abondances, même milieu, même climat, mêmes feux naturels, mêmes heures libres, même
coût d'un essai en heures, même **physique** (les lois des gestes et des besoins, fonctions pures
de `matiere`), même **bruit d'observation**, même horizon (25 ans), même graine. Ils ne diffèrent
que par **le choix de l'essai** et, pour le glouton, par la mémoire.

**Un essai** : un humain, pendant ses heures libres, applique un geste (une combinaison de
primitives) à un ou deux objets à sa portée ; la physique donne le nouvel objet ; l'humain observe
le résultat avec un bruit ; il juge l'objet sur un besoin par la mesure du besoin (bruitée).

**À sa portée** : les matières brutes du milieu (selon leur abondance), ses objets portés, les
objets de son camp ; le feu s'il en connaît un entretenu.

## 2. Le nul au hasard (N-H)
- **Le choix** : à chaque essai, un geste tiré **uniformément** parmi les gestes applicables ; puis
  ses opérandes tirés uniformément parmi les objets à portée auxquels il s'applique ; puis un
  besoin tiré uniformément parmi les besoins pour juger le résultat. Aucun poids, aucune mémoire
  dans le choix.
- **Gardé du modèle** (deuxième tour, point 1) : la **croyance** (un résultat observé au-dessus du
  seuil de confiance devient une croyance, avec la même règle de confiance), la **rétention** (les
  objets et croyances gardés de la même façon), la **transmission** (voir faire, être montré,
  entendre, avec les mêmes probabilités). Seul le choix de l'essai est au hasard.
- **Tirages** : un flux de hasard propre au choix, dérivé de la graine de la run et d'une étiquette
  (« nul-hasard ») ; les flux de la physique et de l'observation sont ceux du modèle, pour que les
  deux runs ne diffèrent que par le choix.
- **Nombre** : **20 runs N-H par graine** (graines dérivées de la graine de la run et de l'indice
  0 à 19). Un critère compare le modèle à la **distribution** des 20, pas à une seule run.

## 3. Le nul glouton (N-G)
- **Le choix** : chaque humain sert les besoins **à tour de rôle** (dans un ordre fixe, le même pour
  tous), un essai par tour. Pour le besoin du tour, il prend son **meilleur objet courant** pour ce
  besoin (une matière brute au départ) et lui applique le geste et l'opérande qui donnent la plus
  grande amélioration **observée** parmi ceux qu'il a déjà essayés depuis cet objet ; s'il en reste
  d'inessayés, il essaie d'abord un inessayé, tiré au hasard. Il garde le nouvel objet s'il fait
  mieux (observé) que l'ancien.
- **Ce qu'il n'a pas** : ni croyance (il ne garde que son meilleur objet par besoin et la liste de
  ce qu'il a essayé depuis), ni transmission (chacun cherche seul), ni seuil de confiance.
- **Nombre** : 20 runs par graine, comme N-H.
- **Ce qu'il dit** : ce qu'une recherche avide, besoin par besoin, trouve sans savoir partagé. Le
  modèle contre N-G dit ce qu'ajoutent les croyances et la transmission (grandeur rapportée).

## 4. Le plan des constantes
Chaque constante a un **statut** :
- **physique** : une grandeur mesurée de la matière ou du corps (propriétés des matériaux,
  budget de force, déficit thermique) ; elle varie dans sa fourchette sourcée, jamais au-delà ;
- **sourcée** : une grandeur de comportement mesurée sur le terrain, qui entre comme une
  condition et non comme un résultat (heures libres, taille de bande, aire parcourue, feux) ;
- **libre** : sans source ; elle varie de **×0,5 à ×2** autour du centre ;
- **définition** : un choix de l'expérience, pas une hypothèse sur le monde (horizon, nombre de
  graines) ; elle ne varie pas.

| Constante | Statut | Centre | Bornes du balayage | Source ou raison |
|---|---|---|---|---|
| heures libres par semaine et par adulte | sourcée | à fixer quand les deux bouts seront sourcés | haut : ≈ 30 h/sem (Agta, loisir diurne) ; bas : non sourcé (les !Kung donnent 40-44 h/sem de travail total, pas un loisir ; Kaplan 2000 et les Hadza à lire) | `SOURCES.md`, J1 |
| taille de la bande | sourcée | 25 | 13-41 (hors balayage : J1 n'en dépend pas au premier ordre) | Marlowe 2005 (médiane 27) |
| aire parcourue en un an | sourcée | ≈ 210 km² (calcul) | 80-210 km² (calcul depuis la densité) | à sourcer directement |
| feux naturels par km² et par an | sourcée, par milieu | à sourcer par biome | fourchette de la source | `CADRAGE.md` §20.1-20.2 |
| propriétés des matériaux | physique | milieu de la fourchette | fourchette (balayage continu, C9) | passe 2 |
| budget de force par tâche | physique | à sourcer | fourchette | passe 3 |
| seuil de différence perçue | physique | 0,07 (force) | 0,07-0,14 | Jones 1989 ; poids 1/7 |
| coût d'un essai (heures) | libre | 1 h | 0,5-2 h | aucune |
| bruit d'observation (écart type relatif) | libre | égal à la fraction de Weber | ×0,5-×2 | lié au seuil perçu, sans mesure propre |
| seuil de confiance d'une croyance | libre | 0,5 | 0,25-1,0 (borne haute ramenée à 0,9) | C1 se lit en fonction de lui |
| gain minimal d'une découverte | physique | = fraction de Weber | celle du seuil perçu | `PLAN-WEB.md` §1.3 |
| probabilité de voir faire (par essai, par témoin présent) | libre | 0,2 | 0,1-0,4 | aucune |
| fidélité d'une transmission | libre | à fixer avec la loi | ×0,5-×2 | aucune |
| vitesse d'apprentissage d'un geste (maîtrise) | libre | à fixer avec la loi | ×0,5-×2 | aucune |
| abondance d'une matière dans un milieu | libre | à fixer par milieu | ×0,5-×2 | pas de source par milieu |
| horizon | définition | 25 ans | — | une génération |
| graines | définition | 8 par milieu | — | règle 7 (au moins 4) |

**Le plan** : un point central, puis **un facteur à la fois** à chacune de ses deux bornes, les
autres au centre. Chaque point : 8 graines × 3 milieux × (1 run du modèle + 20 N-H + 20 N-G).
Avec 8 constantes libres ou sourcées balayées, 17 points × 24 × 41 ≈ 16 700 runs ; à environ une
seconde par run (`PLAN-WEB.md` §1.2, à mesurer), ≈ 4,6 h sur la VM, à faire tourner sur la Pi si la
session sim l'accepte. Les propriétés des matériaux ont leur propre balayage continu (C9), qui
ne croise pas ce plan.

**Les critères** se lisent **à chaque point du plan** : un critère qui ne tient qu'au centre ne
tient pas.

## 5. La machine qui fait foi
Depuis DET-2 et REJ (2026-11-24), le monde et le client se rejouent au bit près sur la VM, la Pi
et en WASM, à condition de passer par la façade `cairn_core::Portable`. **Proposition** : la crate
de J1 est soumise à la même garde (clippy interdit les fonctions de la plateforme) ; aucune
machine ne fait alors foi plus qu'une autre, et chaque enregistrement du journal porte quand même
son champ `machine` (`ARCHITECTURE.md` §8). Une run refaite sur une autre machine doit donner les
mêmes bits : c'est un test de la crate, pas une hypothèse.

## 6. Ce que ce plan a pu manquer
- **Les nuls partagent la physique** : si une loi est une recette, les nuls la trouvent aussi, et
  la comparaison ne la voit pas. C'est le rôle de C3, C8 et C9, pas des nuls.
- **N-H dépend du nombre de gestes applicables** : si le modèle a beaucoup de gestes inutiles, le
  nul au hasard est faible et C1b passe facilement. Le rapport donnera la part des essais du nul
  qui changent quelque chose.
- **Un facteur à la fois ne voit pas les interactions** (heures libres basses et seuil de
  confiance haut). Si un critère manque à une borne, on regarde le croisement de cette borne avec
  les autres avant de conclure.
