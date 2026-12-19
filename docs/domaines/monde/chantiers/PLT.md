# PLT — la forme des plateaux du globe

Ouvert le 2026-12-19 (demande de l'utilisateur : « Lance PLT »). Né de la contre-lecture de REL-c (`REL-c.md`, débat
points 1, 2 et 4) : « sur le globe, des plaines à la pente de la Terre et des hauteurs réelles à grande échelle
s'excluent » n'est démontré que pour une forme de bruit (7 octaves de gain 2^(−1/2), pour P et pour A).

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-19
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
- **Dernier point de cap** : e9075ba3 (2026-12-19, P4 A4 en service, clore)
- **Dérogations** : 2026-12-19, premier point de cap (garde-fou : 3 « réfutées » comptées après l'étape 0, dont une
  seule prédiction manquée, de peu : la distance à la côte près du bord) : **continuer**, échéance 21/12 et
  profondeur 1 inchangées (décision de l'utilisateur).
  2026-12-19, second point de cap (garde-fou : 6 prédictions réfutées de l'étape 1, P4 A4 plaines 1,02-1,07°) :
  **les cartes des 4 seeds (en service contre P4 A4), puis les plateaux en marches** comme seconde forme ; la mise en
  service se décide ensuite sur les deux formes ; échéance 21/12 inchangée (décision de l'utilisateur).
  2026-12-19, troisième point de cap (garde-fou : 4 prédictions réfutées de l'étape 2, les marches n'apportent rien) :
  **P4 A4 en service, clore** ; le code des marches retiré ; test qui vise la pente des plaines, voisins, contre-lecture
  (décision de l'utilisateur).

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

## Étape 2 : plateaux en marches (prédictions, 2026-12-19)

**Forme** (choix de Claude, non sourcé dans sa géométrie ; le paysage en gradins existe sur la Terre : cuestas,
escaliers de plateaux, grands escarpements) : sur la base P4 A4, la hauteur du plateau P (en m, après les quantiles)
devient P_t = Δ (n + s(f)), avec u = P / Δ, n = ⌊u⌋, f = u − n et s = smoothstep(½ − w/2, ½ + w/2, f) : des paliers
plats, et une contremarche sur la fraction w de chaque pas ; la moyenne est gardée, chaque hauteur bouge d'au plus Δ/2.
Désactivée par défaut (`Plateau::terrace = None`, globe et plan au bit près). Deux bouts : **Δ = 100 m, w = 0,2**
(contremarches de ≈ 2°, sur ≈ 3 km) et **Δ = 250 m, w = 0,1** (≈ 4°, ≈ 3,5 km).

**Prédictions** (plaines < 300 m, médiane à 900 m ; « fausse si ») :
- T_P seul, médiane : < 0,1° aux deux bouts (la plupart des points sur un palier ; fausse si > 0,2°) ;
- plaines : Δ100 0,65-0,9°, Δ250 0,55-0,8° (fausse si > 1,0° à un bout) ;
- plaines, moyenne de la pente : à ± 15 % de P4 A4 (la marche déplace la pente, ne l'ôte pas) ; p90 en hausse ;
- toutes terres, médiane : 1,3-1,7° ;
- hypsométrie p50 / p90 à ± 10 % de P4 A4 ; mers intérieures < 2 %.

**Seuil** : la forme en marches ne vaut que si les plaines passent sous 1,0° aux deux bouts ; la mise en service
(P4 A4 seul, ou avec marches) se décide sur les cartes des 4 seeds.

## Étape 2 mesurée (2026-12-19)

Code : `Plateau::terrace` (éteint par défaut ; empreintes du plan `5c48b0f4848b1f56` et `dd70452b806f2614`
inchangées), `out/plt/etape2.sh`, sorties `out/plt/e2/` (P4 A4 et en service rejoués : identiques à l'étape 1).
Première passe perdue (`env` ne lance pas une fonction du shell), relancée.

Plaines < 300 m, à 900 m (degrés), 4 seeds :

| | Terre | en service | P4 A4 | M100 (Δ 100 m, w 0,2) | M250 (Δ 250 m, w 0,1) |
|---|---|---|---|---|---|
| plaines, médiane | 0,58 | 1,50-1,61 | 1,02-1,07 | 1,04-1,11 | 1,02-1,15 |
| plaines, moyenne | | 1,97-2,04 | 1,44-1,48 | 1,56-1,59 | 1,70-1,78 |
| plaines, p90 | | 3,99-4,12 | 3,02-3,18 | 3,48-3,62 | 3,99-4,33 |
| plaines où m_P = 1, médiane | | 1,66-1,79 | 0,91-0,96 | 0,89-0,98 | 0,72-1,00 |
| T_P seul, médiane (plaines) | | 0,79-0,87 | 0,40-0,49 | 0,05-0,34 | 0,00-0,03 |
| toutes terres, médiane | 1,11 | 2,54-3,10 | 1,60-1,87 | 1,70-2,01 | 1,56-1,89 |

Hypsométrie : M100 identique à P4 A4 ; M250 p50 / p90 / p99 = 296-372 / 767-1 094 / 1 542-2 264 m (à 5 % près), p10
plus bas (28-58 m contre 44-109). Mers intérieures inchangées. Cartes : `out/plt/planche_alt.png`,
`out/plt/planche_biome.png` (4 seeds × en service / P4 A4 / M250), `out/plt/zoom_42.png` (fenêtre de ≈ 560 × 370 km) :
biomes presque identiques ; P4 A4 fait des hautes terres en larges taches lisses, les marches des courbes de niveau.

**Prédictions** : T_P < 0,1° **tenue** pour M250, **réfutée** pour M100 (0,19-0,34° sur 3 seeds) ; plaines M100 et
M250 **réfutées** (au-dessus de 1,0°) ; moyenne à ± 15 % **tenue** pour M100 (+ 6 à + 8 %), **réfutée** pour M250
(+ 15 à + 24 %) ; toutes terres 1,3-1,7° **réfutée** (1,56-2,01°) ; hypsométrie et mers **tenues**.

**Lecture** : une marche ôte la pente du plateau sur les paliers, mais ses contremarches, avec la bande de 900 m qui
les voit, couvrent assez de terres pour que la médiane des plaines ne baisse pas (1,02-1,15°) ; la moyenne et le p90
montent. Seules les plaines intérieures de M250 descendent un peu (0,72-1,00°). **Les marches n'apportent rien.**

## Verdict sur « s'excluent » (2026-12-19, corrigé après la contre-lecture)

**À moitié vrai, et pas pour une seule raison.** Sur 1,50-1,61° de pente médiane des plaines, ≈ 0,5° tenait aux
octaves fines de P et de A et se retire sans rien perdre des hauteurs (P4 A4 : 1,02-1,07°, toutes terres 1,60-1,87°,
hypsométrie à 1 % près). Le reste (≈ 0,45° au-dessus de la Terre) a deux causes selon le lieu :
- **à la côte** (la rampe, 42-62 % des plaines) : la montée du plateau depuis la côte, une hauteur de la Terre sur une
  longueur ramenée ; sans T_P, les plaines de la rampe tombent à 0,47-0,57° ;
- **à l'intérieur** (m_P = 1, 38-58 % des plaines ; 0,91-0,96°) : le relief fin seul y donne déjà 0,60-0,70°, au-dessus
  de la Terre ; sans T_r 0,59-0,63°, sans T_P 0,66-0,78° : P, q et le relief fin se superposent ; c'est un double
  comptage de la variance aux échelles de quelques km (le spectre du relief fin est ajusté sur toute l'altitude de la
  Terre), à traiter dans `REL-c2` (spectre réajusté avec P et q), pas une hauteur réelle sur une longueur ramenée.
Aucune des trois formes essayées ne retire ce reste ; les marches baissent l'intérieur (0,72-1,00° pour M250) et
raidissent d'autant la rampe (1,20-1,27°).

## Mise en service (2026-12-19)

`GLOBE_VERTICAL.plateau` : 4 octaves, écart type 0,1479 ; `GLOBE_RELIEF_ZONES` : 4 octaves, écart type 0,1498 ;
le code des marches retiré (dans l'histoire de git, `ea3bc25f`). Test `les_plaines_du_globe_n_ont_pas_la_pente_des_octaves_fines`
(seed 42, médiane des plaines < 1,2° à 900 m) **rouge vu** avant la mise en service : 1,61°. Mesures
`out/plt/service.sh`, sorties `out/plt/service/` ; témoin (7 octaves, par l'environnement) dans le même dossier.

**Prédictions** (écrites avant ; « fausse si ») :
- le test passe (0,95-1,15°) ; tous les autres tests de `cairn-worldgen` aussi ; le plan au bit près (empreintes) ;
- second compteur : `composantes` rend au centième les chiffres de P4 A4 de l'étape 1 (forme posée par
  l'environnement contre forme en service ; fausse si un écart) ;
- γ à 3 / 10 / 30 km (REL-c 180-227 / 313-371 / 452-543 m, Terre 147 / 236 / 350) : 150-200 / 250-330 / 380-500 ;
- dispersion de la rugosité p90 / p10 (test ignoré de REL, 9,3 ; Terre 24-28) : 7-14 (fausse si < 6) ;
- forêt, part des terres : ± 3 points du témoin sur chaque seed.

**Mesuré** (code de la mise en service ; `out/plt/service/`) :
- tests de `cairn-worldgen` verts (48 + 6) ; le test des plaines rend 1,02° (passe) ; le test ignoré
  `les_plaines_du_globe_ont_la_pente_de_la_terre` rend 1,02° (seuil 1,0 : reste ignoré, l'écart réel) ;
  `la_rugosite_du_globe_varie_comme_sur_la_terre` **passe** : p90 / p10 = 13,3 (9,3 avant, seuil 10, Terre 24-28),
  réactivé (rouge à 9,3 sur la forme d'avant) ;
- plan au bit près (`5c48b0f4848b1f56`, `dd70452b806f2614`) ;
- `composantes` identique au centième à P4 A4 de l'étape 1 ;
- γ à 3 / 10 / 30 km (m) : témoin 180-227 / 313-371 / 452-543, en service 137-176 / 288-343 / 443-532 (Terre 147 / 236
  / 350) ;
- forêt, part des terres : témoin 30,9 / 59,0 / 61,3 / 48,5 %, en service 29,6 / 56,6 / 58,7 / 46,3 % (− 1,3 à
  − 2,6 points) ; `globe_taches` 151 s.

**Prédictions** : test, plan, second compteur, dispersion (13,3 dans 7-14), forêt (± 3) **tenues** ; γ à 3 km
**réfutée** sur 7 et 2024 (137-143, sous 150 : plus bas que prévu, à la valeur de la Terre) ; γ à 10 et 30 km
**réfutées** sur 42 (343 et 532 au-dessus) : à 30 km, γ ne bouge presque pas (− 1 à − 2 %), l'excès y tient aux
grandes échelles (P, A, massif), `REL-c2`.

**Voisins** (pentes médianes ; `pentes900.txt`, `pentes90.txt` ; témoin REL-c `out/relc/e1b_ramene/`, Terre REL) :

| | Terre | REL-c (P7 A7) | PLT (P4 A4) |
|---|---|---|---|
| plaines, 900 m (p90) | 0,58° (3,7°) | 1,50-1,61° (3,99-4,12°) | 1,02-1,07° (3,02-3,18°) |
| collines 300-1 000 m, 900 m | 1,07° | 4,03-4,36° | 2,29-2,63° |
| montagnes > 1 000 m, 900 m | 3,45° | 6,73-14,23° | 3,42-9,79° |
| toutes terres, 900 m | 1,11° | 2,54-3,10° | 1,60-1,87° |
| toutes terres, 90 m | 2,19° | 3,15-3,94° | 2,18-2,70° |

Hypsométrie inchangée (p50 / p90 / p99 = 286-387 / 746-1 102 / 1 518-2 261 m).

## Ce que j'ai pu manquer

- **Le climat n'est lu que par la forêt** (− 1,3 à − 2,6 points) et par les cartes des biomes : la pluie de relief
  (OMB) dépend des pentes, que PLT baisse de moitié ; un recul des ombres de pluie ou des déserts passerait inaperçu.
- **La rampe du massif (2 km) et la distance estimée d** : d est ≈ 2 fois trop courte à moins de 2 km de la côte ;
  les plaines de la rampe (1,14-1,18°) restent plus raides que l'intérieur (0,91-0,96°) ; ni la rampe ni d n'ont été
  changées.
- **Le nombre d'octaves est un choix entre deux bouts** (4 et 5) ; 3 octaves n'a pas été mesuré (la corrélation de P à
  10 km, 0,82-0,85 à 4 octaves, s'écarterait de la Terre, 0,83, vers le haut) ; une autre explication des mêmes
  chiffres : ce n'est pas l'absence de source sous 5 km mais la variance du relief fin, déjà ajustée sur la Terre, qui
  devrait être réduite (REL-c2) ; les deux lectures donnent la même pente, pas le même γ.
- **Le régime** : 4 seeds, le rayon de Cairn ; les échelles sont en rayons, la rampe en km absolus.

## Débat (2026-12-19, contre-lecture) — mesure du point 2, prédiction

La corrélation de P en moyennes de blocs de 5,3 km (le grain des cellules de 1° de la Terre ramenées ;
`globe_taches bruit 193 <n> 0.7071 5.3`), pour P4, P5, P7. Prédiction (écrite avant) : la moyenne par blocs relève
toutes les corrélations courtes ; P7 0,93-0,95 à 5,3 km et 0,83-0,86 à 10,7 km, P4 0,95-0,97 et 0,85-0,88 ; la Terre
(0,917 à 4,8 km, 0,83 à 9,6 km, 0,70 à 19 km) serait alors plus proche de P7 que de P4 aux courtes distances : la
corrélation ne fonderait pas le choix de 4 octaves (fausse si P4 est le plus proche de la Terre à 5-11 km).

**Mesuré** (`out/plt/bruit_blocs_P{4,5,7}.txt`, 8 globes) — corrélation de P en blocs de 5,3 km, P4 / P5 / P7 contre
la Terre (cellules de 1° du tercile lisse, ramenées ; interpolée aux mêmes distances) :

| distance | P4 | P5 | P7 | Terre |
|---|---|---|---|---|
| 5,3 km | 0,962 | 0,946 | 0,942 | ≈ 0,91 (0,917 à 4,8 km) |
| 10,7 km | 0,873 | 0,852 | 0,847 | ≈ 0,815 |
| 21 km | 0,698 | 0,683 | 0,679 | ≈ 0,67 |
| 43 km | 0,397 | 0,388 | 0,385 | ≈ 0,38 |

Prédiction **tenue** : au grain de la source, toutes les formes sont trop corrélées aux courtes distances, et P7 le
moins ; la source ne fonde pas les 4 octaves, elle pencherait plutôt pour plus de variance fine (mais elle compare P
seul à toute l'altitude de la Terre, dont les cellules portent aussi le relief de 5 à 20 km que le modèle met dans q
et r_S).

## Débat (2026-12-19, contre-lecture)

Contradicteur (Opus), sur ce fichier, REL-c, CONTEXTE, le code et `out/plt/`. Réponses :
1. **« L'autre moitié est réelle » : vrai à la côte, faux à l'intérieur** (m_P = 1 : T_r seul 0,60-0,70°, sans T_r
   0,59-0,63°). **Retenu** : verdict réécrit (ci-dessus) ; l'intérieur va à `REL-c2` ; le commentaire du test ignoré
   corrigé.
2. **« Aucune source sous 15-24 km » trop large ; comparaison à grain différent.** **Retenu, mesuré** (tableau
   ci-dessus) : au grain des cellules, la corrélation ne fonde pas P4 et pencherait vers P7 ; « sans source » ne vaut
   que sous ≈ 5 km (les octaves de 6 et 3 km de P, de 3,8 et 1,9 km de A).
3. **Le choix de 4 octaves est un réglage sur le critère** (règle 10 ; le seuil du test, 1,2°, écrit après la mesure,
   P5 A5 le passe aussi). **Retenu** : écrit comme **choix de Claude, non sourcé** (`../CONTEXTE.md`) : entre les deux
   bouts mesurés, le plus proche de la Terre sur la pente de toutes les classes (plaines, collines, montagnes, 90 m) ;
   l'argument de mécanisme (le double comptage avec le relief fin, qui porte déjà les échelles de 37 km et moins)
   désignerait plutôt 3 octaves, non mesuré ; c'est `REL-c2` qui doit décider, en réajustant le spectre avec P et q.
   Le test garde le retour aux octaves fines (1,61°), pas le choix entre 4 et 5.
4. **Les marches visent le mauvais terme** (M250 : T_P 0, plaines inchangées). **Retenu** : relu par classe
   (`out/plt/e2/M250_composantes.txt`) : intérieur 0,72-1,00° (plus bas que P4 A4 sur 3 seeds), rampe 1,20-1,27° (plus
   raide) ; la médiane des plaines ne bouge pas parce que les deux se compensent ; écrit dans le verdict.
5. **Le recul de la forêt n'est pas expliqué.** **Retenu, relu** (`out/plt/service/taches.csv` contre le témoin) :
   forêt tropicale − 1,0 à − 2,1 points, tempérée − 0,3 à − 0,8, savane + 1,6 à + 2,1, steppe + 0,4 à + 0,6, déserts
   − 0,1 à − 0,5 : la forêt cède à la savane, pas au désert ; la pluie de relief (OMB, qui dépend des pentes) est
   l'explication probable, non mesurée (`REL-c2`, voisins du climat).
6. **Le haut de la distribution** (collines 2,1-2,5 fois la Terre, pire que les plaines ; dispersion 13,3 sur une seed).
   **Retenu, écrit** : γ à 3 km entre fenêtres de 120 km, p10 / p90 : témoin 86-101 / 226-309 m, PLT 64-67 / 174-249 m
   (les deux bouts baissent, le p10 plus) ; collines et dispersion vont à `REL-c2`.
7. **Régime** (d deux fois trop courte au bord, rampes en km absolus). **Retenu comme limite** (déjà dans « Ce que j'ai
   pu manquer »).

## Clôture (2026-12-19)

- **En service** (`5b9cbdaa`, globe seul, plan au bit près, empreintes `5c48b0f4848b1f56` et `dd70452b806f2614`) :
  `GLOBE_VERTICAL.plateau` à 4 octaves (écart type 0,1479), `GLOBE_RELIEF_ZONES` à 4 octaves (0,1498) ; test
  `les_plaines_du_globe_n_ont_pas_la_pente_des_octaves_fines` (rouge vu à 1,61°, 1,02° après) ;
  `la_rugosite_du_globe_varie_comme_sur_la_terre` réactivé (13,3, seuil 10). Instruments : `AltitudeField::vertical_terms`,
  `WorldGen::vertical_terms`, `globe_taches composantes` (la pente décomposée, la distance vraie à la côte),
  `globe_taches bruit … <bloc_km>` (moyennes par blocs), `examples/commun/forme.rs` (octaves de P et A par
  l'environnement, aussi dans `globe_png`). Les marches, mesurées puis retirées (`ea3bc25f`).
- **Acquis** (4 seeds) : plaines 1,02-1,07° à 900 m (1,50-1,61° avant, Terre 0,58°), collines 2,29-2,63° (4,03-4,36°,
  Terre 1,07°), montagnes 3,42-9,79° (6,73-14,23°, Terre 3,45°), toutes terres 1,60-1,87° (2,54-3,10°, Terre 1,11°), à
  90 m 2,18-2,70° (Terre 2,19°) ; hauteurs inchangées ; forêt − 1,3 à − 2,6 points (vers la savane).
- **Réfuté et appris** : la pente des plaines n'a pas de coupable unique (plateau ≈ 0,8°, massif ≈ 0,6°, relief fin
  ≈ 0,5°) ; le relief fin seul donne déjà la pente de la Terre ; les marches déplacent la pente sans la baisser ; d =
  c / |∇c| est 2 fois trop courte au bord de la côte, ≈ 1,2 plus loin ; au grain de la source, la corrélation des
  plateaux ne fonde pas la coupure à 4 octaves.
- **Choix de Claude, à renverser** : 4 octaves plutôt que 5 (`../CONTEXTE.md`).
- **À `REL-c2`** : le spectre du relief fin réajusté avec P et q (double comptage à l'intérieur ; décidera de la
  coupure) ; collines 2,1-2,5 fois la Terre ; γ à 10-30 km + 22 à + 52 % ; la dispersion de la rugosité (13,3 contre
  24-28) ; les voisins du climat (pluie de relief, la forêt qui cède à la savane).
