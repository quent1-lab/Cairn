# PLT — la forme des plateaux du globe

Ouvert le 2026-12-19 (demande de l'utilisateur : « Lance PLT »). Né de la contre-lecture de REL-c (`REL-c.md`, débat
points 1, 2 et 4) : « sur le globe, des plaines à la pente de la Terre et des hauteurs réelles à grande échelle
s'excluent » n'est démontré que pour une forme de bruit (7 octaves de gain 2^(−1/2), pour P et pour A).

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : J2 (le globe), critère des formes de relief réelles ; lève ou confirme le prix accepté à la clôture de
  REL-c (relief 2 à 3 fois trop raide, plaines 1,50-1,61° à 900 m contre 0,58°).
- **Ouvert le** : 2026-12-19
- **Échéance** : 2026-12-21
- **Critère de fin** : la pente des plaines décomposée en ses termes (continentalité ramenée, plateau, massif, relief
  fin) et la distance vraie à la côte comparée à c / |∇c|, 4 seeds ; au moins deux formes autres que celle en place
  (octaves tronquées, plateaux en marches) mesurées sur 4 seeds (pentes des plaines, hypsométrie, corrélation de P,
  mers intérieures) ; verdict écrit sur « s'excluent » ; si une forme tient plaines et hauteurs, la mise en service
  est une décision de l'utilisateur sur les cartes des 4 seeds (alors : test des plaines réactivé, rouge vu, plan au
  bit près).
- **Chaîne** : J2 → J2-b → PLT
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : 5412ff8f (2026-12-19, cartes puis marches)
- **Dérogations** : 2026-12-19, premier point de cap (garde-fou : 3 « réfutées » comptées après l'étape 0, dont une
  seule prédiction manquée, de peu : la distance à la côte près du bord) : **continuer**, échéance 21/12 et
  profondeur 1 inchangées (décision de l'utilisateur).
  2026-12-19, second point de cap (garde-fou : 6 prédictions réfutées de l'étape 1, P4 A4 plaines 1,02-1,07°) :
  **les cartes des 4 seeds (en service contre P4 A4), puis les plateaux en marches** comme seconde forme ; la mise en
  service se décide ensuite sur les deux formes ; échéance 21/12 inchangée (décision de l'utilisateur).

## Lire (code à `a3570a70`)

Sur terre (`altitude.rs`, `elevation_vertical`), e = T_k + T_P + T_q + T_r :
- T_k = k (c + a' A (r_L + (1 − m_R) r_S)) : la continentalité et les deux grandes octaves du relief, ramenées
  (k = 0,048) ;
- T_P = m_P P : le plateau, bruit de la sphère (7 octaves, gain 2^(−1/2), première onde 193 km, la dernière 3 km)
  porté sur les quantiles des terres lisses de la Terre (20 à 1 185 m), rampe de 12 km depuis la côte ;
- T_q = m_R a' A q : le massif (niveau de base q = 0,366), qui suit A (zones de rugosité, ≈ 28 km) et a'
  (0,1 + 0,5 × smoothstep(0, 0,4, c)) ;
- T_r = m_R a' A r_S : le relief fin (octaves de 37 km à 73 m, spectre de la Terre).

**L'écart** : plaines (< 300 m) à 1,50-1,61° de pente médiane à 900 m contre 0,58° sur la Terre (ETOPO, REL).
Référence : la Terre (pente des plaines, REL ; altitude des terres lisses, REL-c). **Classement** : modèle, forme
(porte B, l'écart lu au code et mesuré à REL-c) ; l'amont du climat (température par l'altitude, pluie de relief).

**Ce qu'on ne sait pas** : quel terme fait la pente des plaines. Estimation grossière (à ne pas croire, règle 1) :
la pente d'une octave croît comme amplitude / longueur d'onde, 2^(k/2) pour un gain 2^(−1/2) : la dernière octave de P
(3 km) et celle de A domineraient ; une forme tronquée les retirerait. Mais T_q suit A, log-normale de σ = 1,16 sur
28 km : ses variations de hauteur (≈ 40 à 400 m) se font sur quelques km, sous la maille de P.

## Étape 0 : la décomposition (instrument seul)

`globe_taches composantes` (grille 6 × 400 × 400, différences centrées sur 900 m, comme `pentes`) : par point de
terre, la pente de chaque terme seul, et la pente de e privée de chaque terme ; plaines (< 300 m), plaines où
m_P = 1, toutes terres ; somme des termes contre `elevation` (second compteur). Distance vraie à la côte : la cellule
de mer (e ≤ 0) la plus proche sur la grille 6 × 480 × 480 (≈ 1 km), en grand cercle, contre d = c / |∇c|.

**Prédictions** (écrites avant ; « fausse si » entre parenthèses) :
- second compteur : somme des termes = `elevation` à 10⁻¹² près hors écrêtage, plaines totales 1,50-1,61° comme à
  REL-c (fausse si un écart > 0,05°) ;
- T_P seul, médiane sur les plaines : 0,6-1,3° ; T_q seul 0,3-0,9° ; T_r seul 0,2-0,6° ; T_k seul < 0,2° (fausse si
  T_k > 0,3°, ou si T_P < 0,4°) ;
- e sans T_P : plaines 0,6-1,1° ; e sans T_q : 1,2-1,5° (fausse si retirer un seul terme ramène les plaines sous
  0,7° : un seul coupable, et la forme est vite trouvée) ;
- plaines où m_P = 1 : 1,3-1,8° (la sélection des plaines < 300 m, contre-lecture point 2, ne baisse pas la pente) ;
- distance vraie / d : médiane 1,1-1,5 (d sous-estimée par la composante radiale, √(3/2) = 1,22), p10-p90 large
  (0,6-3) ; à d < 12 km (la rampe), la médiane du rapport 1,0-1,6.

**Seuil de décision** : la forme essayée en premier vise le terme dont le retrait baisse le plus la pente des
plaines ; si aucun retrait seul ne passe sous 1,0°, deux termes à la fois, et « s'excluent » se rejuge sur les deux.

## Étape 0 mesurée (2026-12-19)

Code `a3570a70` plus l'instrument (`vertical_terms`, `globe_taches composantes`) ; `out/plt/composantes.txt` (135 s).
Première passe écartée : l'instrument laissait de côté la frange côtière où c ≤ 0 mais e > 0 (5 188 points de
plaine sur la seed 42, plats) et prenait 0 pour un voisin dans ce cas : plaines 1,63-1,67°, le second compteur
l'a vu (`pentes` rejoué : 1,61 / 1,56). Corrigé (T_k y vaut l'altitude), seconde passe ci-dessous.

Médianes de pente à 900 m (degrés), plaines < 300 m, seeds 42 / 7 / 1337 / 2024 :

| | Terre | 42 | 7 | 1337 | 2024 |
|---|---|---|---|---|---|
| total (elevation ; somme des termes) | 0,58 | 1,61 ; 1,61 | 1,56 ; 1,56 | 1,56 ; 1,56 | 1,50 ; 1,50 |
| T_k seul | | 0,04 | 0,05 | 0,05 | 0,04 |
| T_P seul (plateau) | | 0,85 | 0,79 | 0,87 | 0,79 |
| T_q seul (massif) | | 0,67 | 0,65 | 0,56 | 0,56 |
| T_r seul (relief fin) | | 0,59 | 0,55 | 0,47 | 0,47 |
| sans T_P | | 0,87 | 0,84 | 0,73 | 0,74 |
| sans T_q | | 1,34 | 1,26 | 1,28 | 1,23 |
| sans T_r | | 1,46 | 1,41 | 1,43 | 1,38 |
| sans T_P ni T_q | | 0,59 | 0,56 | 0,48 | 0,49 |
| plaines où m_P = 1 (total) | | 1,70 | 1,70 | 1,79 | 1,66 |
| plaines dans la rampe (total) | | 1,48 | 1,43 | 1,41 | 1,36 |

Toutes terres : total 2,54-3,10°, T_P 1,31-1,51°, T_q 0,99-1,36°, T_r 0,88-1,25°.

Distance vraie à la côte (cellule de mer la plus proche, grille de 1 km) / d = c / |∇c| : médiane 1,05-1,13
(p10 0,55-0,70, p90 1,86-2,08) ; par d estimée : 0-2 km 1,82-1,96, 2-6 km 1,25-1,31, 6-12 km 1,13-1,21, 12-25 km
1,06-1,23, > 25 km 0,82-0,91 (au-delà de 80 km le plus proche n'est pas garanti) ; terres à moins de 12 km de la
côte : vraies 18-35 %, estimées 22-40 %.

**Prédictions** : second compteur **tenu** (au bit près, 2 × 10⁻¹⁶ ; pentes identiques à REL-c) ; T_P 0,79-0,87°,
T_q 0,56-0,67°, T_r 0,47-0,59°, T_k 0,04-0,05° **tenues** ; sans T_P 0,73-0,87° et sans T_q 1,23-1,34° **tenues** ;
aucun retrait seul sous 0,7° : **pas de coupable unique** ; plaines où m_P = 1 **tenue** (1,66-1,79°) ; distance vraie
/ d : médiane **réfutée de peu** sur 2 seeds (1,05 et 1,08 sous 1,1), dans la rampe **réfutée** à d < 2 km (1,8-2,0
au-dessus de 1,6) : d sous-estime la distance d'un facteur ≈ 2 au bord de la côte, ≈ 1,2 plus loin ; la rampe de P
est donc un peu plus courte qu'écrite (≈ 10 km vraie), effet faible.

**Lecture** :
- **Le relief fin seul (T_r, le spectre ajusté sur la Terre) donne déjà la pente des plaines de la Terre**
  (0,47-0,59° contre 0,58°). Le plateau (≈ 0,8°) et le massif (≈ 0,6°) s'y ajoutent : ils remettent de la variance
  aux échelles de quelques km, que le spectre de REL compte déjà (le variogramme de la Terre contient toutes ses
  hauteurs). C'est aussi une explication de γ + 30 à + 55 % à 10-30 km (REL-c, à vérifier dans `REL-c2`).
- **Ce que la source contraint** : la corrélation de P à 5,3 / 10,7 km (0,909 / 0,813, `out/relc/bruit45.txt`) suit
  déjà la Terre (0,917 à 4,8 km, 0,83 à 9,6 km ramenés, `out/relc/plateaux_terre.txt`) ; mais la Terre y est faite
  de **moyennes de cellules de 1°** (≈ 5 km ramenés) : la structure de P sous 5 km n'est contrainte par rien. De même
  pour A (REL-b, cellules de 1°). Les octaves de P de 6 et 3 km et celles de A de 3,8 et 1,9 km ne portent que 2 à 3 %
  de leur variance, mais l'essentiel de leur pente (la pente d'une octave croît comme 2^(k/2)).
- La sélection des plaines (contre-lecture de REL-c, point 2) joue dans le sens prévu mais peu : là où m_P = 1, les
  plaines sont à 1,66-1,79°, plus raides que dans la rampe.

## Étape 1 : P et A tronqués (prédictions, 2026-12-19)

**Forme** : P et A gardent leurs premières octaves (première onde, gain, quantiles et σ inchangés), sans les fines,
que la source ne contraint pas ; l'écart type du bruit est remesuré pour chaque nombre d'octaves (`globe_taches
bruit`, 8 globes, fixe pour toutes les seeds). Variantes, réglées par l'environnement (`examples/commun/forme.rs`,
générateur inchangé) : **P4 A4** (dernières ondes 24 km pour P, 15 km pour A) et **P5 A5** (12 et 7,5 km) aux deux
bouts ; **P4 seul** et **A4 seul** pour attribuer. Choix non sourcé : le nombre d'octaves (la source dit seulement
« rien sous 5 km »), d'où les deux bouts.

**Prédictions** (« fausse si » entre parenthèses ; plaines < 300 m, médiane à 900 m) :
- P4 A4 : T_P seul 0,15-0,35°, T_q seul 0,15-0,35°, plaines 0,6-0,85° (fausse si > 1,0°) ;
- P5 A5 : T_P 0,3-0,5°, T_q 0,25-0,45°, plaines 0,7-1,0° (fausse si > 1,1°) ;
- P4 seul : plaines 1,1-1,35° ; A4 seul : plaines 1,25-1,45° (il faut les deux) ;
- T_r seul reste 0,45-0,6° dans toutes les variantes (A tronqué ne change pas la marge de A) ;
- hypsométrie des terres (p50 / p90 / p99) à ± 10 % de REL-c (288-387 / 747-1 107 / 1 541-2 267 m) : la marge de P
  et de A ne change pas (fausse si un écart > 20 %) ;
- corrélation de P à 43 km (cible 0,37) : de 0,22-0,34 à 0,28-0,42 ; à 10 km : monte au-dessus de 0,85 (P4) ;
- toutes terres : 2,54-3,10° → 1,6-2,3° (P4 A4) ;
- mers intérieures < 2 % des terres, comme à REL-c.

**Seuil de décision** : si P4 A4 ou P5 A5 tient les plaines ≤ 1,0° et l'hypsométrie, « s'excluent » est réfuté :
mesurer les voisins (γ, dispersion de la rugosité, biomes) et montrer les cartes des 4 seeds à l'utilisateur, qui
décide de la mise en service. Sinon, les plateaux en marches.

## Étape 1 mesurée (2026-12-19)

Code `0aa2366b` (générateur inchangé, forme posée par `examples/commun/forme.rs`) ; `out/plt/etape1.sh`, sorties
`out/plt/e1/`. Écarts types mesurés (8 globes) : P4 0,1479, P5 0,1369, A4 0,1498, A5 0,1387 ; A7 rejoué 0,1268
(la constante en service : l'instrument concorde).

Plaines < 300 m, médiane de pente à 900 m (degrés), 4 seeds (42 / 7 / 1337 / 2024) :

| | Terre | en service (P7 A7) | P4 seul | A4 seul | P5 A5 | P4 A4 |
|---|---|---|---|---|---|---|
| plaines | 0,58 | 1,50-1,61 | 1,18-1,24 | 1,36-1,43 | 1,14-1,19 | **1,02-1,07** |
| plaines où m_P = 1 | | 1,66-1,79 | 1,12-1,20 | 1,46-1,58 | 1,09-1,16 | 0,91-0,96 |
| plaines dans la rampe | | 1,36-1,48 | | | | 1,14-1,18 |
| T_P seul | | 0,79-0,87 | 0,40-0,49 | 0,79-0,87 | 0,51-0,59 | 0,40-0,49 |
| T_q seul | | 0,56-0,67 | 0,56-0,67 | 0,25-0,29 | 0,34-0,40 | 0,25-0,29 |
| T_r seul | | 0,47-0,59 | 0,47-0,59 | 0,44-0,56 | 0,45-0,56 | 0,44-0,56 |
| toutes terres | 1,11 | 2,54-3,10 | 1,88-2,29 | 2,28-2,70 | 1,82-2,15 | **1,60-1,87** |

P4 A4 et P5 A5 : hypsométrie des terres identique à REL-c à 1 % près (p50 / p90 / p99 = 286-387 / 746-1 102 /
1 518-2 261 m pour P4 A4) ; terres, côtes et mers intérieures (0,04-1,65 % des terres) inchangées. Corrélation de P
(cible : la Terre ramenée, 0,83 à 9,6 km, 0,70 à 19 km, 0,33-0,43 à 38-48 km) : en service 0,75-0,79 / 0,47-0,64 /
0,22-0,34 à 10 / 21 / 43 km ; P4 0,82-0,85 / 0,54-0,64 / 0,24-0,36 ; P5 0,78-0,81 / 0,48-0,63 / 0,23-0,35. Pente due à
P dans la rampe : médiane 1,00-1,16° en service, 0,74-0,88° P4.

**Prédictions** : P4 A4 plaines 0,6-0,85° **réfutée** (1,02-1,07°, au-dessus de 1,0) ; T_P 0,15-0,35° **réfutée**
(0,40-0,49°) ; T_q **tenue** ; P5 A5 plaines **réfutée** (1,14-1,19°, au-dessus de 1,1) ; T_P 0,3-0,5° **réfutée** de
peu (0,51-0,59°) ; P4 seul et A4 seul, T_r, hypsométrie, toutes terres, mers intérieures **tenues** ; corrélation de P
à 43 km **réfutée** sur 1337 (0,24) et à 10 km **réfutée** de peu (0,82-0,85, sous 0,85 sur 2 seeds).

**Lecture** :
- **Tronquer ne coûte rien et gagne beaucoup** : sans les octaves de P et de A sous 15-24 km, les plaines passent de
  1,50-1,61° à 1,02-1,07° et toutes les terres de 2,5-3,1° à 1,6-1,9°, à hauteurs égales ; la corrélation de P se
  rapproche de la Terre à 10 km (0,82-0,85 contre 0,83). Les octaves fines de P et de A étaient sans source et
  faisaient la moitié de l'excès.
- **Ce qui reste est la grande échelle** : T_P à 4 octaves (0,40-0,49°) est la pente du plateau lui-même (≈ 250 m sur
  ≈ 45 km), et les rampes depuis la côte (P sur 12 km, le massif sur 2 km) font les plaines de la rampe plus raides
  (1,14-1,18°) que l'intérieur (0,91-0,96°). La rampe de P est sourcée (sur la Terre l'altitude monte de 162 à 430 m
  sur ≈ 250 km, ramenés 12 km : ≈ 1,3°) : **cette partie de l'exclusion est réelle**, conséquence directe d'une
  hauteur de la Terre sur une longueur ramenée.
- **« S'excluent » est donc à moitié vrai** : la forme du bruit (octaves fines) portait la moitié de l'écart ; le
  reste, ≈ 0,4-0,5° au-dessus de la Terre, tient aux hauteurs réelles sur longueurs ramenées. Seule une forme qui
  concentre la pente de P dans des escarpements (plateaux en marches) pourrait baisser la médiane des plaines
  au-dessous ; elle ne baisserait pas la pente moyenne.
