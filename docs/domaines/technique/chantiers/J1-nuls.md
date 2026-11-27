# J1 — les modèles nuls et le plan des constantes (version 2.2, 2026-11-27, avant la première run)

Version 2 après le premier tour de contre-lecture (`J1.md` §5) : tous les besoins jugés, pseudo-code,
tirages indexés, temps hors subsistance (v2.1), feux en trois grandeurs, plan recompté. **Version 2.2
(2026-11-27)** : les centres de la v1 écrits avant la première run (relecture de la session sim) ; les
constantes sans objet en v1 dites, avec leur raison.

Figés par le commit de ce fichier. Les nuls sont des **témoins** : on ne les améliore pas après
avoir vu une run. Une révision (version 2, datée) n'est permise que pour un défaut de
spécification (une ambiguïté qui laisse deux codes possibles), jamais pour un résultat ; toutes les
runs déjà faites sont alors refaites.

## 1. Ce que les trois modèles partagent
Le modèle de J1 et ses deux nuls tournent dans **le même harnais** : même bande (25), mêmes
matériaux et abondances, même milieu, même climat, mêmes feux naturels, même temps hors subsistance, même
coût d'un essai en heures, même **physique** (les lois des gestes et des besoins, fonctions pures
de `matiere`), même **bruit d'observation**, même horizon (25 ans), même graine. Ils ne diffèrent
que par **le choix de l'essai** et, pour le glouton, par la mémoire.

**Un essai** : un humain, pendant le temps qu'il consacre aux essais, applique un geste (une combinaison de
primitives) à un ou deux objets à sa portée ; la physique donne le nouvel objet ; l'humain observe
le résultat avec un bruit ; il juge l'objet sur un besoin par la mesure du besoin (bruitée).

**À sa portée** : les matières brutes du milieu (selon leur abondance), ses objets portés, les
objets de son camp ; le feu s'il en connaît un entretenu.

**Jugement** : pour les trois modèles, le résultat d'un essai est jugé sur **tous les besoins**
(débat, point 2) ; seul le choix de l'essai diffère.

**Tirages** : aucun flux consommé dans l'ordre. Chaque tirage est **indexé** :
`u = splitmix64(graine ⊕ h(étiquette) ⊕ h(humain) ⊕ h(n° d'essai de cet humain) ⊕ h(k))` → [0, 1),
où l'étiquette dit l'usage (« choix », « physique », « observation », « transmission ») et `k` le
rang du tirage dans cet usage. La physique et l'observation d'un essai donné (même humain, même
numéro, mêmes opérandes) tirent donc les mêmes nombres dans les trois modèles ; une run nulle n°i
ajoute `i` à l'étiquette « choix » seulement.

**Les gestes** : l'ensemble **G** des gestes est celui du modèle, une liste finie de combinaisons
de primitives (`ARCHITECTURE.md` §1), écrite dans le registre des lois avant le code. N-H et N-G
choisissent dans **G**, comme le modèle.

## 2. Le nul au hasard (N-H)
```
pour chaque jour, pour chaque humain h (dans l'ordre des identifiants),
  pour chaque essai n de h ce jour (les nuls reprennent, humain par humain et jour par jour, le nombre d'essais de la run du modèle sur la même graine : même nombre d'essais) :
    A ← objets à portée de h (matières brutes rencontrées ce jour, objets portés par h,
        objets du camp), dans l'ordre de leurs identifiants
    Ga ← liste des gestes de G applicables à au moins un objet de A, dans l'ordre de G
    g ← Ga[⌊u(choix, h, n, 0) × |Ga|⌋]          # on indexe la liste filtrée, pas G
       (test : avec trois gestes dont un seul applicable, il est choisi à chaque essai)
    opérandes ← tirés uniformément (u(choix, h, n, 1..)) parmi les objets de A auxquels g
        s'applique (uniforme sur les objets, pas sur leur abondance : l'abondance agit déjà
        sur ce qui est rencontré)
    résultat ← physique(g, opérandes, maîtrise de h, u(physique, h, n, ·))
    pour chaque besoin b : observé_b ← mesure_b(résultat) × (1 + bruit · z(observation, h, n, b))
    croyances, rétention, transmission : exactement comme le modèle (N-H a donc la transmission :
    l'avantage du modèle ne peut pas venir de ce qui se voit et se raconte, `J1-code.md` §2 quater)
```
**Nombre** : 20 runs N-H par graine (étiquette de choix suffixée 0 à 19).

## 3. Le nul glouton (N-G)
```
chaque humain h garde, pour chaque besoin b, son meilleur objet M[h][b] (au départ : la meilleure
matière brute rencontrée pour b, observée) et l'ensemble E[h][b] des (geste, opérandes) déjà
essayés depuis M[h][b] ; E se vide quand M change.
pour chaque jour, pour chaque humain h, pour chaque essai n :
    b ← besoin numéro (nombre d'essais déjà faits par h) mod (nombre de besoins)   # à tour de rôle
    C ← { (g, opérandes) : g ∈ G applicable, M[h][b] parmi les opérandes, les autres opérandes
          parmi les objets portés par h et les matières brutes rencontrées ce jour }   # fini
    si C \ E[h][b] n'est pas vide : (g, op) ← tiré uniformément dans C \ E[h][b] (u(choix, h, n, ·))
    sinon : (g, op) ← celui de E[h][b] qui a donné la meilleure valeur observée pour b
    résultat ← physique(…) ; observé ← mesure_b(résultat) bruitée ; E[h][b] ← E[h][b] ∪ {(g, op)}
    si observé > valeur observée de M[h][b] : M[h][b] ← résultat
```
**Ce qu'il n'a pas** : ni croyance, ni transmission, ni objets du camp (il ne voit que les siens et
la matière brute), ni seuil de confiance. **Nombre** : 20 runs par graine.

## 4. Le plan des constantes
Chaque constante a un **statut** :
- **physique** : une grandeur mesurée de la matière ou du corps (propriétés des matériaux,
  budget de force, déficit thermique) ; elle varie dans sa fourchette sourcée, jamais au-delà ;
- **sourcée** : une grandeur de comportement mesurée sur le terrain, qui entre comme une
  condition et non comme un résultat (temps hors subsistance, taille de bande, aire parcourue, feux) ;
- **libre** : sans source ; elle varie de **×0,5 à ×2** autour du centre ;
- **définition** : un choix de l'expérience, pas une hypothèse sur le monde (horizon, nombre de
  graines) ; elle ne varie pas.

| Constante | Statut | Centre | Bornes du balayage | Source ou raison |
|---|---|---|---|---|
| **temps hors subsistance** par jour et par adulte | sourcée (condition) | **3,3 h/j**, moyenne géométrique des deux bouts (plan en échelle logarithmique) | 2,6 h/j (Aché en forêt : 155 min d'oisiveté sur 705, Hawkes 1987, seconde main) ; 4,3 h/j (Agta : ≈ 30 h/sem de loisir diurne, Dyble 2019, seconde main) | `SOURCES.md` ; **la part consacrée aux essais émerge** (décision de l'utilisateur, 2026-11-24) ; le temps de fabrication des Hadza la juge en ordre de grandeur |
| taille de la bande | sourcée | 25 | 13-41 (hors balayage : J1 n'en dépend pas au premier ordre) | Marlowe 2005 (médiane 27) |
| aire parcourue en un an | sourcée | ≈ 210 km² (calcul) | 80-210 km² (calcul depuis la densité) | à sourcer directement |
| feux naturels : départs par km² et par an, surface d'un feu, durée | sourcée, par milieu | boréal ≈ 1 départ / 1 000 km² / an ; tempéré, steppe, côte non trouvés | **échelle logarithmique** (débat, point 7), bornes de la source ; un milieu sans source n'a pas de feu naturel calibré, et ce manque est écrit | `CADRAGE.md` §20.1-20.2, `SOURCES.md` |
| propriétés des matériaux | physique | milieu de la fourchette | fourchette (balayage continu, C9) | passe 2 |
| juges des besoins (résistance d'une peau, énergie qui brise un os, isolation, bilan thermique) | physique | à sourcer | fourchette ; **jamais libre** (`J1.md` §2 bis) | passes 3 et 6 |
| force du corps (préhension) | physique | 487 N (hommes), 291 N (femmes) | Hadza 35 kg (σ 5,6) à 49,7 kg | Tomkinson 2025 ; PMC3234546 |
| talon d'un rognon (PD, EPA), tiré par bloc | forme brute, non sourcée | **deux bouts** : favorable PD 3-8 mm, EPA 65-80° ; défavorable PD 10-25 mm, EPA 80-110° | — | décision de la session sim, 2026-11-27 (`J1-code.md` §2 bis) |
| rayon du bord d'un galet | forme brute, non sourcée | **deux bouts** : 0,5 et 2 mm | — | idem |
| rayon du tranchant d'un éclat neuf (L4) | physique, non sourcé | **deux bouts** : 1 et 5 µm | — | registre, L4 |
| masse d'un galet | sourcée | tirée, uniforme 0,028-0,698 kg | — | Li 2025 ; Dapena 2006 ; Pickering 2006 |
| température atteinte en chauffant | sourcée en haut, posée en bas | tirée, uniforme 100-900 °C | — | Kozowyk 2017 (feu jusqu'à 900 °C) |
| pression de vapeur de l'air (L7) | physique, non sourcée par milieu | 0 et 1,5 kPa, **les deux bouts** | 0-1,5 kPa | pas de climat d'humidité par milieu dans J1 ; effet faible (≈ 5 W/m² à 1 kPa, `J1-registre.md`, L7) |
| facteur d'exposition d'un corps au feu (B4) | physique, non sourcé | 0,25 et 0,5, **les deux bouts** | 0,25-0,5 | la part de la surface du corps tournée vers le feu ; 0,5 : une face entière (`J1-registre.md`, mesures des besoins) |
| rayon du tranchant émoussé (L4) | physique, non mesuré | 5 et 20 µm, **les deux bouts** (pas de centre : la conclusion se lit aux deux) | 5-20 µm | McCarthy 2007 ne mesure pas le rayon de sa lame émoussée ; 5 µm est la borne de l'étude de 2010 (`J1-registre.md`, L4) |
| seuil de différence perçue | physique | 0,07 (force) | 0,07-0,14 | Jones 1989 ; poids 1/7 |
| coût d'un essai (heures) | libre | 1 h | 0,5-2 h | aucune |
| bruit d'observation (écart type relatif) | physique | égal à la fraction de Weber | celle du seuil perçu (balayés ensemble) | lié au seuil perçu |
| seuil de confiance d'une croyance | libre | 0,5 (2026-11-27) | 0,25-1,0 (borne haute ramenée à 0,9) | C1 se lit en fonction de lui |
| gain minimal d'une découverte | physique | = fraction de Weber | celle du seuil perçu | `PLAN-WEB.md` §1.3 |
| probabilité de voir faire (par essai, par témoin présent) | libre | 0,2 (2026-11-27) | 0,1-0,4 | aucune |
| fidélité d'un récit (une croyance retenue passe le soir) | libre | **0,5** (2026-11-27) | 0,25-1,0 | aucune |
| vitesse d'apprentissage d'un geste (maîtrise) | **sans objet en v1** | — | — | aucune loi du registre ne lit la maîtrise : une valeur ferait croire qu'elle compte |
| abondance d'une matière dans un milieu | **sans objet en v1** | — | — | la matière brute du milieu est neuve et toute présente chaque jour (simplification de la v1, `J1-code.md` §2 quater) ; la présence par milieu reste provisoire |
| gain espéré a priori d'un essai inconnu | libre | **0,1** (2026-11-27) | 0,05-0,2 | aucune |
| confiance d'une observation selon son origine (propre, vue, racontée) | libre | **1 / 0,5 / 0,25** (2026-11-27) | ×0,5-×2 chacune | aucune |
| efficacité d'allumage de la foudre (L9) | sourcée | **1,0 pour 1 000 impacts** (Palouse, toutes végétations : 0,93 feu pour 0,94 impact) | 0,3-2,4 | Palouse 2019 |
| horizon | définition | 25 ans | — | une génération |
| graines | définition | 8 par milieu | — | règle 7 (au moins 4) |

**Le plan** : un point central, puis **un facteur à la fois** à chacune de ses deux bornes, les
autres au centre. Constantes balayées (hors propriétés et juges, qui ont leur balayage continu,
C9) : temps hors subsistance, aire parcourue, feux, seuil de Weber (= bruit d'observation et gain minimal),
coût d'un essai, seuil de confiance, probabilité de voir faire, fidélité de transmission, vitesse
d'apprentissage, abondance : **10**, soit 21 points. Chaque point : 8 graines × 3 milieux ×
(1 + 20 N-H + 20 N-G) runs, soit 21 × 24 × 41 ≈ 20 700 runs. **La durée d'une run est à mesurer**
(`PLAN-WEB.md` §1.2 l'estime à une seconde, sans mesure) : à une seconde, ≈ 5,7 h ; au-delà, sur
la Pi si la session sim l'accepte. Les propriétés des matériaux ont leur propre balayage continu (C9), qui
ne croise pas ce plan.

**Les critères** (décision de l'utilisateur, 2026-11-27, `../CONTEXTE.md`) : le verdict se prend
**au point central** ; les 20 autres points sont rapportés, et un point ne fait manquer un critère que
s'il manque dans le mauvais sens. **La version 1 réduite ne tourne qu'au point central** (24 graines ×
(modèle + 20 N-H + 20 N-H restreint + 20 N-G) + 24 N-0 ≈ 1 500 runs) ; le plan entier revient en
version 2.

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
- **Un facteur à la fois ne voit pas les interactions** (temps hors subsistance bas et seuil de
  confiance haut). Si un critère manque à une borne, on regarde le croisement de cette borne avec
  les autres avant de conclure.
