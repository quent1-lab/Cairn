# FHC — la famine d'hiver des clans trop gros

Ouvert le 2026-11-21 (décision de l'utilisateur), né de SOM-2 (`../../corps/chantiers/SOM.md`, « Série de fusion »,
« (A) Le bruit du modèle contre lui-même »).
**Constat mesuré** (scène froide, 1 an, `main` + IDH, `out/som2n/`) : froid 42 a des morts de faim dans 7 départs sur 8,
777 dans 7 sur 8, 314 dans 1 sur 8 ; à froid 42, les 15 morts d'une famine sont **toutes du seul clan** (53-57
membres au premier mort), adultes de 19 à 39 ans, en 17-20 jours de plein hiver (j220-261 du banc) ; la famine s'arrête
quand le clan revient à ~40. Les réserves passent de pleines à zéro en 20 à 60 jours : c'est la famine du clan entier.
**Porte A ou B, à trancher par la lecture** : les mécanismes qui devraient l'éviter existent — **lever le camp** quand le
pays rend moins que l'habitude (MAR-6b, `camp.rs`, valeur marginale de Charnov) et **la fission** d'un clan trop nombreux
(`social.rs`, cohésion et rivalité) ; le réel (chasseurs-cueilleurs des hautes latitudes) se disperse en hiver en petits
groupes. Avant tout chantier de code : savoir lequel ne joue pas, et pourquoi.

## Étape 1 — mesure, sans code de simulation (prédictions écrites avant)
Instrument (`froid.rs`, observation seule) : par clan et par jour, membres, position du camp, kcal de cueillette et de
chasse de ses membres, heures de cueillette, stock. Banc : froid 42 et 777 aux 8 départs, froid 7 et 1337 (sans faim)
à j135, `main` actuel.
**Prédictions** : dans les runs avec famine, (a) un clan de plus de 45 membres l'hiver ; (b) son camp **ne bouge pas**
(moins de 2 km) dans les 30 jours avant le premier mort ; (c) les kcal de cueillette par heure de ses membres
**baissent de plus de moitié** sur ces 30 jours. Dans les runs sans famine : clans plus petits, ou camp déplacé.
**Ce qui réfuterait** : un camp qui bouge et une cueillette qui ne baisse pas avant la famine (la cause serait ailleurs :
dépense, chasse, stock).

## Étape 1 — mesuré (`137cc18`, Pi, 2026-11-21, 4 h 14-5 h 40 ; `out/fhc/`)
Scène froide, 1 an, `main` ; 42 et 777 aux 8 départs (j125-160), 7 et 1337 à j135. Runs avec morts de faim : 42 j130
(3), j135 (15), j160 (9) ; 777 j135 (4), j140 (4), j145 (13), j150 (5), j155 (7) ; les 10 autres : 0.
- **(a) réfutée** : la famine frappe des clans de 18, 28, 33, 38 et 54-58 membres ; des clans de 53-60 passent l'hiver
  sans faim (1337, 42 j140 et j145, 777 j125, j130, j160, 7).
- **(b) réfutée** : le camp a bougé de 1,7 à 11,2 km dans les 30 jours avant le premier mort (sauf 42 j130 : 0).
- **(c) réfutée** : la cueillette rend **autant par heure** avant la famine (600-900 kcal/h, stable).
- **Ce qui sépare les runs** (par membre et par jour, 30 jours avant le premier mort, ou j200-230 sans famine) : **la
  chasse s'effondre** dans tous les runs avec famine (0 à 413 kcal par membre et par jour, contre 1 400-3 100 avant) ;
  dans les runs sans famine, elle tient (1 400-3 100), **ou** la cueillette monte (1337 : 4,5 h et 2 590 kcal ; 42 j145 :
  3,1 h et 2 140 kcal). Quand la chasse tombe, les heures de cueillette des runs affamés **ne montent pas** (0-2,5 h,
  600-1 700 kcal).
**Lecture** : la famine d'hiver est une **chasse qui échoue** sans que la cueillette prenne le relais. Deux questions
pour l'étape 2 : (H1) pourquoi la chasse échoue (gibier épuisé ou parti autour du camp, en hiver) ; (H2) pourquoi les
heures de cueillette ne montent pas quand la chasse ne rend plus (le choix des tâches lit-il ce que rend la chasse ?).

## Débat (2026-11-21, matin, contre-lecture de l'étape 1) — réponses
1. *« La chasse s'effondre » est fabriqué par le relevé : cumuls à vie des membres présents ; un mort emporte son passé
   (42 j135 : −0,7 à −2,2 M aux jours des morts) ; `vivres.csv` compte six prises entre j214 et j227 (~1 200 kcal par
   membre et par jour).* **Retenu** : la lecture de l'étape 1 et le paragraphe « ce qui sépare les runs » sont
   **retirés** ; (a), (b), (c) restent réfutées pour la taille et le camp, (c) est suspendue. Relevé refait par
   différence de chaque agent avec la veille, attribuée à son clan du jour.
2. *Le chasseur acquiert la bête, le clan ne la mange pas forcément ; `alim.csv` vide (food-stats non activée).*
   **Retenu** : banc reconstruit avec `food-stats`.
3. *Un troisième poste de temps (abri, sommeil, obscurité) ; morts en dormant, à l'abri ou en marchant.* **Retenu** :
   heures par activité et par clan.
4. *H1 ou H2 seulement après 1-2.* **Retenu.**
5. *Pistes de code pour H2 (`brain.rs`) : la maille partagée dilue la cueillette d'un gros clan ; porte tout ou rien
   `FORAGE_MIN_BIOMASS` ; urgence de chasse par l'écart du clan non pondérée par le rendement ; la cueillette ne se
   rapporte pas au camp.* **Retenu** : à lire et tester en fonction pure, prédiction avant, après le nouveau relevé.
6. *Maladie mêlée (6 des 20 premiers morts de 42 j135) ; faim par âge ; fin de famine = fin de l'hiver ? ; dénominateur
   avec enfants.* **Retenu** : à relever.

## Étape 1 refaite — mesuré (`ece55c4`, `food-stats`, Pi, 2026-11-21, 5 h 07-6 h 35 ; `out/fhc2/`)
Par membre du clan et par jour, sur les 30 jours avant le premier mort de faim (j200-230 sans famine) ; gains par
différence de chaque agent avec la veille ; heures par activité.
- **Acquis total (cueillette + chasse)** : runs avec famine **1 690-1 950** kcal (42 j130, j135, j160 ; 777 j135, j140,
  j145), 2 190 (777 j150), 2 570 (777 j155) ; runs sans famine **2 400-3 670**. La frontière passe vers 2 200-2 500
  kcal par membre et par jour (besoin d'hiver d'un adulte au froid, enfants compris dans le dénominateur).
- **Ce qui fait la différence** : la chasse (famine : 250-1 390 kcal ; sans famine : 1 600-3 130), sauf deux runs sains
  qui cueillent beaucoup (1337 : 2 580 kcal en 4,0 h ; 42 j145 : 2 070 en 2,4 h).
- **Le temps** : l'hiver, un membre **s'abrite 7 à 10 h par jour** (famine : 8,2-9,7 h, médiane ~9,3 ; sans famine :
  4,0-9,2 h, médiane ~7,4), dort 7,8 h, marche 3-4 h, boit ~1,8 h : il reste **1,1-1,9 h de cueillette et 0,3 h de
  chasse sur place**. Le run sain qui cueille 4 h (1337) s'abrite 4 h.
- Rien n'est perdu à la chasse (`chasse_perdue` 0) ; le stock du clan fournit 27-79 % de la faim retirée.
**Lecture** : l'hiver, l'abri prend 7-10 h par jour et ne laisse que 2-3 h de subsistance ; la survie dépend alors de la
chance à la chasse. L'abri est commandé par l'**ancienne jauge `cold`** (défaut connu de FRD : elle ne correspond à aucun
corps, `../../corps/chantiers/FRD.md`). **La cause amont de FHC est donc dans FRD** : brancher le corps à couches
(le froid réellement subi) à la place de l'ancienne jauge réglera le temps d'abri par un mécanisme ; corriger la faim
avant serait corriger un résultat. FHC **attend FRD** ; à vérifier après le branchement : heures d'abri l'hiver et
fréquence des famines (même régime).
**Ce que j'ai pu manquer** : la corrélation abri-famine n'est pas nette (42 j155 s'abrite 9 h sans faim) ; la chasse peut
échouer pour une autre raison (gibier de l'hiver, H1) que ce relevé ne voit pas ; la maladie mêlée aux morts n'est
pas séparée.
