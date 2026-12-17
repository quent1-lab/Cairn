# HUM-2 — le mélange par les tourbillons, puis la saison des vents

Ouvert le 2026-12-13 (décision de l'utilisateur, `../CONTEXTE.md`, après la carte de la seed 42 au code de HUM-1 : les
bandes d'humidité sont très linéaires, les biomes vont en bandes). Deux temps, un changement chacun, jugés sur les cartes :

- **HUM-2a, le mélange par les tourbillons** (ce fichier, d'abord) ;
- **HUM-2b, la saison des vents** : les ceintures migrent au fil de l'année, l'humidité moyenne sur l'année (la porte
  du calme de 30° et des pôles ; `HUM-1.md`, « Point 1 — mesure »).

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : J2 (le globe) : un climat dont les taches de forêt (J2-b2) se jugent sur des bords d'humidité qui ne sont
  pas des artefacts du transport (bords nets et droits, calme exact).
- **Ouvert le** : 2026-12-13
- **Échéance** : 2026-12-20
- **Critère de fin** : HUM-2a : le mélange sourcé (en fourchette), test rouge vu qui vise la grandeur (l'étalement
  latéral), mesuré aux deux bouts de la fourchette sur 4 seeds (netteté, porte du calme, marches ciblées, coût), cartes
  des 4 seeds montrées à l'utilisateur. HUM-2b : même forme, cadré après HUM-2a.
- **Chaîne** : J2 → J2-b → HUM-2
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : af7d801 (2026-12-17, seconde réponse au point de cap)
- **Dérogations** : 2026-12-13, point de cap après 3 prédictions réfutées (P7 à 16 et à 64 trajets, P2) : **recadrer**
  (décision de l'utilisateur, sur les cartes) : le mélange se calcule sur une **grille précalculée** (advection et
  diffusion sur une grille grossière du globe, calculée une fois par monde), la macro-grille de J2-d avancée ;
  **r = 0,40** ; ensuite, le vent qui varie avec la longitude (la cause 2 des bandes droites). Échéance gardée au
  2026-12-18.
  2026-12-17, point de cap après G1, G2, G3 réfutés : **continuer** (décision de l'utilisateur) : cartes des 4 seeds
  avec la grille, netteté, porte du calme et marches remesurées, clôture de HUM-2a ; échéance reportée au 2026-12-20 ;
  le coût de construction (24-27 s par monde) noté pour J2-d.
  2026-12-17, point de cap après P3 (la ceinture sèche disparue) et G4 (le pôle) : **clore HUM-2a avec la grille et
  le mélange allumés sur le globe**, puis deux chantiers sourcés, un changement chacun, jugés sur les cartes : la
  longueur de séchage des terres ramenée à la taille de la planète, puis la subsidence ; le vent en longitude et
  HUM-2b ensuite (décision de l'utilisateur).

## HUM-2a — lire (code à `8f6b6bf`)

- `humidity::humidity_globe` : moyenne de **cinq trajets** : le trajet central et quatre trajets partis à 8 km aux
  points cardinaux (HUM-0a : ils « tiennent lieu d'une diffusion »). Chaque trajet remonte le vent **sans aucun écart**
  jusqu'à 1 024 pas de 4 km.
- `wind::east_poleward` : le vent est une fonction de la seule latitude. Tous les trajets d'une bande suivent donc la
  même droite oblique ; deux points voisins en travers du vent ont des trajets parallèles à 8 km au plus près, sur des
  milliers de kilomètres. Un bord de désert est l'ombre, portée le long du vent, d'un trait de côte ou d'un pied de la
  ligne de calme : il reste net sur toute sa longueur.
- **Référence** : sur Terre, l'air ne suit pas une trajectoire moyenne : les tourbillons de l'échelle synoptique le
  dispersent. Ce mélange se mesure par une diffusivité d'environ 10⁶ m²/s (`../SOURCES.md`, « Mélange par les
  tourbillons ») : pendant le temps de résidence de la vapeur (≈ 9 jours), l'air s'étale d'environ 1 300 km en travers,
  quand le modèle l'étale de 8 km quelle que soit la longueur du trajet. Les transitions réelles entre désert et pays
  humide font des centaines de kilomètres (Sahel : 350-450 km).
- **Classer** : **modèle** (un mécanisme absent : la dispersion turbulente), amont des biomes, de la flore et des
  taches de forêt (J2-b2). Cause 3 de la lecture de HUM-2 (`../CHANTIERS.md`) ; les causes 1 (le calme exact et
  immobile) et 2 (le vent fonction de la seule latitude) n'en relèvent pas.
- **Porte (règle 11, type B)** : le phénomène est réel et sourcé (diffusivité 1,16·10⁶ m²/s, variable de deux à trois
  fois) ; son absence se lit dans le code (l'écart latéral ne croît pas avec le trajet) ; entrée sourcée en fourchette,
  banc aux deux bouts ; jugé contre le statu quo (8 km d'étalement à tout âge de l'air, soit 0,002 du mélange réel
  rapporté à la largeur des bandes).

## HUM-2a — l'échelle (choix de Claude, à renverser par l'utilisateur s'il veut)

Le globe de Cairn est petit (rayon 305,6 km) : une bande de circulation (30° de latitude) y fait **160 km**, contre
3 340 km sur Terre. Un mélange de 1 300 km, pris tel quel, effacerait toute la structure du climat. Or les bandes du
modèle sont celles de la Terre **en fraction de la planète** (le vent suit λ = |latitude| / 90°, les continents sont
en rayons depuis J2-b1). Le mélange suit donc la même règle : on garde **le rapport entre l'étalement pendant le temps
de résidence et la largeur d'une bande**.

- Terre : σ(τ) = √(2 D τ) par composante. Milieu : D = 1,16·10⁶ m²/s, τ = 8,9 j : **1 340 km**, soit **r = 0,40**
  de la bande de 3 340 km. Bouts de la fourchette : D / 2 et τ médian 5 j : 710 km, **r = 0,21** ; 2 D et τ = 8,9 j :
  1 890 km, **r = 0,57**.
- Modèle : le temps de résidence est le pas où l'air perd son eau une fois au-dessus des terres, 1 / `base_rainout` =
  **100 pas** (choix de Claude : un pas du modèle vaut τ / 100). L'étalement par pas est donc
  σ₁ = r × 160 km / √100 : **3,4 / 6,4 / 9,1 km** (r = 0,21 / 0,40 / 0,57), et σ(k) = σ₁ √k après k pas (190 km au
  plafond de 1 024 pas, au milieu).
- Au plan, rien ne change : il reste le témoin des bancs de faune jusqu'à J2-d (T0 intact). Choix de Claude.

## HUM-2a — la forme (choix de Claude)

**Une bouffée gaussienne échantillonnée par N trajets en éventail.** Le trajet i porte un écart fixe zᵢ (deux
composantes, est et nord locaux) tiré d'une loi normale réduite ; à chaque pas de la remontée, il avance du vent puis
de (σ(k+1) − σ(k)) zᵢ ; au pas k, son écart cumulé vaut σ(k) zᵢ, la dispersion d'une bouffée. Les zᵢ sont un
ensemble fixe et régulier (tournesol : rayon √(−2 ln(1 − (i + ½)/N)), angle i × l'angle d'or), **les mêmes pour
tous les points** : l'humidité reste une fonction continue du point. Le vent se lit à la position écartée : un trajet
qui sort du calme y est emporté. Ces N trajets remplacent la croix de cinq sur le globe (à σ₁ ≈ 6 km, le premier pas
fait déjà ce que faisait la croix de 8 km).

- Écarté : la marche aléatoire (écarts indépendants d'un pas à l'autre) : elle zigzague sur le relief, et chaque
  montée d'un zigzag déclenche la pluie orographique (un assèchement qui ne vient que du tirage) ; l'éventail avance
  toujours du même côté.
- Écarté pour HUM-2a : une grille eulérienne précalculée (advection et diffusion sur une macro-grille du globe) :
  meilleure et moins chère par requête, mais un changement d'architecture (un précalcul à la construction du monde, le
  client WASM compris) ; elle relève de J2-d, où l'on mesurera le coût.
- Ce que l'éventail fait mal : un écart parfaitement corrélé d'un pas à l'autre n'est pas une diffusion (seule la
  dispersion à chaque pas est juste) ; et N trajets d'une même bouffée font, loin en amont, N copies décalées d'une
  même ombre (des **fantômes**) si N est trop petit. N se choisit sur la convergence (N = 16 contre 64, ci-dessous).

## HUM-2a — témoin (binaire `out/hum2/humidite_temoin`, code à `8f6b6bf` plus l'instrument `nettete`)

Le générateur n'a pas changé depuis `2629f42` : la porte du calme (`pieds`) et les marches ciblées (`cibles`) du témoin
sont celles de la clôture de HUM-1 (`out/hum1/pieds.txt`, `out/hum1/final_cibles.txt`).

**Netteté** (`humidite nettete 42,7,1337,2024 32`, `out/hum2/temoin_nettete.txt`, 2 min 57 s sur la VM) : terres du
globe où |v| > 0,1 ; écart d'humidité par 10 km, en travers du vent et le long ; part des points dont le gradient
dépasse 0,05, 0,1, 0,2 par 10 km.

| seed | points | travers méd. / p90 | long méd. / p90 | rapport des médianes | > 0,05 | > 0,1 | > 0,2 |
|---|---|---|---|---|---|---|---|
| 42 | 2 404 | 0,019 / 0,268 | 0,008 / 0,039 | 2,36 | 0,36 | 0,24 | 0,15 |
| 7 | 1 369 | 0,019 / 0,108 | 0,011 / 0,038 | 1,72 | 0,24 | 0,12 | 0,06 |
| 1337 | 1 271 | 0,024 / 0,304 | 0,009 / 0,033 | 2,65 | 0,36 | 0,26 | 0,19 |
| 2024 | 1 659 | 0,018 / 0,207 | 0,010 / 0,033 | 1,90 | 0,27 | 0,16 | 0,11 |

- Les bords sont **en travers du vent** : au 90ᵉ centile, l'écart en travers est 3 à 9 fois celui le long. 6 à 19 % des
  terres sont sur un bord qui passe de 0 à 1 en moins de 50 km.
- **Porte du calme** (HUM-1) : à 25-35°, 27 à 78 % des terres sous 0,02 ; 4 à 11 % entre 0,02 et 0,25.
- **Marches ciblées** (HUM-1) : globe, équateur 2 (5,8·10⁻²), 30° 0, 60° 12 (0,14), coutures 5 (1,2·10⁻³).

## HUM-2a — prédictions (écrites avant la mesure ; le test de la bouffée est vert, rouge vu)

Régime : globe de Cairn, 4 seeds (42, 7, 1337, 2024), mêmes grilles que le témoin ; r = 0,40, N = 16, sauf mention.
Un bord de 0 à 1 étalé par σ ≈ 64-110 km (100 à 300 pas de remontée) s'étend sur ≈ 2,5 σ : 160-270 km, soit un
gradient de 0,04-0,06 par 10 km.

- **P1 (bords)** : le 90ᵉ centile en travers tombe à **0,05-0,12** par 10 km (de 0,11-0,30) ; la part au-dessus de
  0,2 sous **0,03** (de 0,06-0,19), sur les 4 seeds. Réfuterait : une seed garde plus de la moitié de sa part au-dessus
  de 0,2.
- **P2 (linéarité)** : le rapport des médianes travers / long tombe **sous 1,5** sur les 4 seeds (de 1,72-2,65). Le
  long du vent, les écarts viennent de la pluie en route, que le mélange ne touche pas. Réfuterait : une seed reste
  au-dessus de 1,7.
- **P3 (porte du calme)** : un trajet écarté de la ligne de 30° est repris par le vent d'est ou d'ouest et va chercher
  la mer : à 25-35°, la part des terres sous 0,02 tombe **sous 10 %** sur les 4 seeds (de 27-78 %) ; mais la ceinture
  sèche reste : part sous 0,25 à 25-35° **au-dessus de 20 %** sur au moins 3 seeds (elle tient aussi aux longs trajets
  de terre, HUM-1 P2). Réfuterait : la porte reste au-dessus de 20 % sur une seed, ou si la ceinture disparaît (< 10 %)
  sur 2 seeds ou plus.
- **P4 (marches ciblées)** : sur les lignes de convergence, les trajets s'écartent de la ligne et le rebroussement se
  lisse : équateur 2 → 0, 60° 12 → **au plus 2** ; 30° reste à 0 ; coutures au plus 5.
- **P5 (coût)** : × 16 / 5 = **3,2 ± 20 %** par requête sur le globe ; le plan identique au bit près (son code n'a pas
  changé).
- **P6 (deux bouts)** : à r = 0,21 et 0,57, P1 à P3 vont dans le même sens, d'ampleur moindre à 0,21 ; si P1 ou P3
  s'inverse à un bout, la conclusion ne tient pas.
- **P7 (fantômes)** : l'échantillon de 16 trajets a convergé : |h₁₆ − h₆₄| au 99ᵉ centile des terres **sous 0,02**.
  Sinon, N passe à 32 ou 64 (le coût double à chaque fois) avant toute autre mesure.
- **Validation, en ordre de grandeur** : la transition Sahel (350-450 km) vaut 0,10-0,13 de la bande terrestre, soit
  16-22 km sur le globe ; la transition prédite de l'humidité (160-270 km) est **dix fois plus large**. Attendu, et non
  une réfutation : sur Terre, la pluie croît très vite avec l'humidité de la colonne (un seuil de la convection) et la
  pluie qui fait le biome s'arrête net là où l'humidité ne fait que décroître ; le modèle classe les biomes sur
  l'humidité elle-même. À regarder sur les cartes : si les biomes s'étalent trop, c'est ce seuil qui manque (PLU), et
  non le mélange qu'il faut réduire (règle 10).

## HUM-2a — pré-mortem (contradicteur, 2026-12-13) et réponses

1. **P3 mesure peut-être le plafond** : en remontée, le vent converge vers 30° ; l'écart de l'éventail croît de
   moins en moins (σ₁ / 2√k par pas) et ne bat pas cette convergence ; l'échappée suit la ligne, bornée par
   σ(1 024) ≈ 205 km ; et avec N = 16, h n'y vaut que des seizièmes (« sous 0,02 » = les 16 trajets secs). **Accepté** :
   `pieds` sera relevé aux plafonds 1 024 et 4 096 ; si la porte change de plus de 5 points entre les deux, P3 mesure
   le plafond et la porte reste à HUM-2b. Histogramme en seizièmes : la part sous 0,02 se lit avec cette réserve.
2. **La validation par le Sahel peut juger contre le changement** : ramené au globe, le Sahel fait 16-22 km, plus
   près du statu quo (bords de moins de 50 km) que de la transition prédite (160-270 km) ; renvoyer l'écart à PLU
   rendait la validation irréfutable. **Accepté** : la largeur d'un bord de h se mesure (profils en travers) et se
   compare **aux deux** ; la grandeur réelle de même nature que h (une humidité de l'air, pas une pluie) est à sourcer.
   Si le changement éloigne du réel la seule grandeur sourcée, il ne passe pas sans que l'utilisateur le voie.
3. **Le chantier floute les bandes sans les défaire** : un bord droit flouté reste droit ; la rectitude vient du vent
   fonction de la seule latitude (cause 2), qu'aucune métrique ne mesure. **Accepté, c'est le point principal** : les
   **cartes des 4 seeds** (r = 0,40, et la seed 42 aux deux bouts) passent **avant** le banc complet, et l'utilisateur
   juge si HUM-2a sert son reproche ; la cause 2 (un vent qui varie en longitude : cellules subtropicales sur les
   océans, contraste terre-mer) lui est présentée avec elles.
4. **Fantômes** : 16 trajets = 4 rayons × 4 rotations ; loin en amont, chaque copie d'un bord fait une marche de
   1/16, au-dessus du seuil de 0,05 de P1. **Accepté** : P7 (16 contre 64, en cours) décide de N avant toute autre
   mesure ; le gradient se compare aussi.
5. **L'éventail n'est pas une diffusion** (un trajet écarté reste du même côté d'une chaîne : plus bimodal ; z tourne
   avec le repère près du pôle ; le test vise la position, pas l'humidité). **Noté** : la comparaison à une marche
   aléatoire de milliers de trajets sur un cas synthétique (vent uniforme, côte droite : un profil en erf de largeur
   σ√k) est le test qui viserait l'humidité ; à écrire si les cartes justifient de garder la forme.
6. **L'échelle** : 100 pas est la résidence d'une molécule au-dessus des terres ; la mémoire de l'humidité est de
   286 pas (σ₁ ≈ 3,8 km, le bas de la fourchette) ; D est sans doute plus faible sous les hautes pressions
   subtropicales. **Noté** : le bout bas (r = 0,21, σ₁ = 3,4 km) couvre cette autre équivalence.
7. **Netteté** : exclut les calmes ; l'éventail est isotrope, il touche aussi l'axe du vent ; médianes au niveau du
   bruit. **Accepté** : P2 se lit au 90ᵉ centile autant qu'à la médiane.
8. **Coût** : probablement au-dessus de × 3,8 (`north` à chaque pas, trajets de calme jusqu'au plafond). Mesuré.

## HUM-2a — mesures

### P7, les fantômes (VM, `c36bb3c` sans le défaut éteint : binaire `out/hum2/humidite_a`, r = 0,40 ; `humidite points 42,7,1337,2024 32`, globe ; `out/hum2/fantomes_16_64.txt`)

| seed | points | \|h₁₆ − h₆₄\| moyen | p99 | max | biome changé |
|---|---|---|---|---|---|
| 42 | 2 519 | 0,023 | 0,093 | 0,129 | 4,7 % |
| 7 | 1 431 | 0,010 | 0,068 | 0,102 | 1,3 % |
| 1337 | 1 332 | 0,020 | 0,093 | 0,115 | 5,0 % |
| 2024 | 1 734 | 0,018 | 0,086 | 0,118 | 5,8 % |

- **P7 réfuté pour N = 16** : p99 de 0,07 à 0,09 (seuil 0,02) ; 1 à 6 % des terres changent de biome. 16 trajets
  n'échantillonnent pas la bouffée (point 4 du pré-mortem). **N passe à 64** (défaut du code) ; 64 contre 128 à
  vérifier avant toute autre mesure. Coût : × 64 / 5 ≈ 13 par requête au lieu de × 3,2 (P5 hors de sa fourchette par
  construction).
- Le mécanisme est commité **éteint** (`eddy_ratio` = 0 par défaut, `c36bb3c`) : globe et plan inchangés ; les
  variantes passent par `HUM_R` et `HUM_N` dans les bancs `humidite` et `globe_png`.

### Cartes et convergence (Pi, `938cc9f`, binaires `~/cairn/out/bin/hum2a/`)

Banc lancé le 2026-12-13 vers 14 h 30 (heure de Paris) : file `~/cairn/out/hum2/q.sh` ; d'abord les cartes
équirectangulaires 512 px des 4 seeds à r = 0,40, N = 64 ; puis `points` N = 64 contre N = 128 (r = 0,40) et la seed 42
aux deux bouts (r = 0,21, 0,57). Témoin des cartes : `out/globe_<seed>_eqr.png` (code de HUM-1, identique au
générateur éteint).

### Netteté à r = 0,40, N = 64 (VM, binaire `out/hum2/humidite_a`, `HUM_R=0.40 HUM_N=64 … nettete <seeds> 32` ; `out/hum2/nettete_r40_*.txt`)

| seed | travers méd. / p90 | long méd. / p90 | rapport méd. | rapport p90 | > 0,05 | > 0,1 | > 0,2 |
|---|---|---|---|---|---|---|---|
| 42 | 0,022 / 0,076 (0,268) | 0,010 / 0,041 | 2,31 (2,36) | 1,8 (6,8) | 0,30 (0,36) | 0,07 (0,24) | 0,002 (0,15) |
| 7 | 0,015 / 0,040 (0,108) | 0,011 / 0,035 | 1,37 (1,72) | 1,1 (2,8) | 0,11 (0,24) | 0,01 (0,12) | 0 (0,06) |
| 1337 | 0,022 / 0,071 (0,304) | 0,009 / 0,031 | 2,58 (2,65) | 2,3 (9,1) | 0,24 (0,36) | 0,04 (0,26) | 0 (0,19) |
| 2024 | 0,021 / 0,068 (0,207) | 0,009 / 0,029 | 2,24 (1,90) | 2,4 (6,4) | 0,20 (0,27) | 0,05 (0,16) | 0,001 (0,11) |

Entre parenthèses, le témoin.

- **P1 tenue** : p90 en travers 0,04-0,08 (prédit 0,05-0,12 ; seed 7 un peu en dessous, dans le même sens) ; part
  au-dessus de 0,2 de 0 à 0,2 % (prédit sous 3 %, de 6-19 %). Les bords de moins de 50 km ont disparu.
- **P2 réfutée** : le rapport des **médianes** ne tombe sous 1,5 que pour la seed 7 (2,24-2,58 ailleurs ; 2024 monte de
  1,90 à 2,24). Point 7 du pré-mortem : les médianes (0,01-0,02 par 10 km) sont le gradient lent de l'intérieur des
  bandes, pas leurs bords. Le rapport des **90ᵉ centiles** tombe de 2,8-9,1 à 1,1-2,4 : ce sont les bords qui
  s'adoucissent, la pente de fond reste orientée en travers du vent (une bande reste une bande : point 3).

### Convergence 64 contre 128 trajets (Pi, `938cc9f`, `points … 32`, r = 0,40 ; `out/hum2/fantomes_64_128.txt`)

| seed | \|h₆₄ − h₁₂₈\| moyen | p99 | max | biome changé |
|---|---|---|---|---|
| 42 | 0,010 | 0,039 | 0,055 | 3,3 % |
| 7 | 0,004 | 0,028 | 0,052 | 0,5 % |
| 1337 | 0,007 | 0,036 | 0,044 | 1,3 % |
| 2024 | 0,006 | 0,034 | 0,053 | 1,2 % |

- **P7 réfutée aussi à N = 64** : p99 de 0,028 à 0,039 (seuil 0,02). L'erreur décroît comme N^−0,6 environ
  (16 → 64 : 0,07-0,09 ; 64 → 128 : 0,03-0,04) : il faudrait de l'ordre de 256 trajets, soit ≈ 50 fois le coût
  d'avant. Coût mesuré à N = 64 : une carte équirectangulaire de 512 px prend 1 300 à 2 400 s sur la Pi (un cœur).
- **Trois prédictions réfutées** (P7 à 16, P2, P7 à 64) : point de cap (règle 12).

### Cartes (Pi, `938cc9f`, N = 64 ; `out/hum2/cartes/`, page `out/hum2/cartes/index.html`)

- r = 0,40, 4 seeds : les bords nets et droits des déserts deviennent des **panaches flous** ; les déserts reculent
  (seed 2024 : les quatre bandes obliques de désert presque effacées ; seed 42 : la grande bande nord garde un désert,
  les bandes du sud se réduisent). **La direction oblique reste** sur la carte des biomes (point 3 du pré-mortem).
- Seed 42, r = 0,21 : les bandes restent nettes et striées (des filaments dans les panaches) ; r = 0,57 : presque plus
  de bandes, les déserts se regroupent sur la grande terre du nord.

## HUM-2a, recadré — la grille (décision de l'utilisateur, 2026-12-13)

### La forme (choix de Claude)

- **Une grille en latitude et longitude** sur la sphère, de 4 km à l'équateur (480 × 240 mailles), calculée une fois
  par monde à la première requête d'humidité (`OnceLock`), et lue par interpolation bilinéaire. Écartée : une grille
  sur les six faces du cube (les coutures demandent des mailles fantômes interpolées, la source des sauts de HUM-0a) ;
  la grille en latitude n'a de point singulier qu'aux pôles, déjà singuliers (`Globe::north`).
- **Une itération = un pas de temps du modèle** (semi-lagrangien) : en chaque maille x, le point de départ
  x₀ = x − v(x) × 4 km (sur le grand cercle) ; l'humidité qui arrive est la **moyenne de quatre échantillons** pris à
  s = √2 σ₁ de x₀ vers l'est, l'ouest, le nord et le sud (interpolés sur la grille) : l'étalement ajouté vaut s² / 2 =
  σ₁² par composante et par pas, la diffusion de la bouffée ; puis le pas du rejeu actuel (`coefficients`), avec la
  part de mer et la montée lues de x₀ à x. **Le relief et la mer se lisent le long du vent seul** : un échantillon de
  diffusion qui gravit une pente ne fait pas pleuvoir (le zigzag écarté plus haut).
- **Jusqu'à l'état stationnaire** : on itère jusqu'à ce que l'humidité ne bouge plus de 10⁻⁷ (au plus 8 192
  itérations). Plus de plafond de remontée : sur une ligne de calme, l'état est celui d'un trajet infini (point 1 du
  pré-mortem).
- Au plan, rien ne change.

### Un changement, une chose

1. **La grille sans mélange** (r = 0) contre la remontée actuelle (croix de cinq trajets, plafond 1 024) : la méthode
   seule.
2. **Le mélange** (r = 0,40) sur la grille contre l'éventail de 128 trajets : deux compteurs indépendants.

### Prédictions (écrites avant le code)

- **G1 (méthode)** : grille à r = 0 contre la remontée, 4 seeds, `points … 32` : |Δh| moyen sous **0,02**, p99 sous
  **0,10**, biome changé sous **3 %**. Les écarts attendus : les côtes (une maille de 4 km mêle mer et terre), la
  diffusion numérique de l'interpolation (≤ 2 km par pas, contre 6,4 km de mélange), les calmes (plafond levé).
  Réfuterait : p99 au-dessus de 0,15 ou plus de 5 % de biomes changés.
- **G2 (deux compteurs)** : grille à r = 0,40 contre l'éventail de 128 trajets : |Δh| moyen sous **0,015**, p99 sous
  **0,05** (le bruit de l'éventail à 128 vaut ≈ 0,02-0,03 au p99).
- **G3 (coût)** : la grille se construit en **moins de 10 s** sur la VM et une requête coûte moins d'une
  microseconde (contre ≈ 5 ms aujourd'hui) ; une carte de 512 px en moins d'une minute.
- **G4 (continuité)** : transects ciblés du globe (équateur, 30°, 60°, coutures) : **aucune marche isolée** (une
  interpolation bilinéaire est continue) ; aux pôles, au plus 2.
- Puis, sur la grille à r = 0,40 : P1 (netteté), P3 (porte du calme, au plafond levé), P4 (marches) remesurés, et les
  cartes des 4 seeds.

### La grille : premières mesures (VM, code non commité de 2026-12-13 puis 2026-12-17, binaire `out/hum2/humidite_g`)

- **G3 réfuté** (coût de construction) : seed 42, **27 s** à r = 0 (4 478 balayages), **24 s** à r = 0,40
  (1 155 balayages) ; prédit sous 10 s. La lenteur vient de la convergence sur les terres (l'air y perd 0,35 % par
  pas : 0,9965ᵏ < 10⁻⁹ demande des milliers de balayages sans mélange). Une requête ne coûte plus qu'une interpolation.
- **G1 réfuté** (grille à r = 0 contre la remontée, `points … 32`, `out/hum2/points_{lagr,grille}_r0.txt`) : |Δh|
  moyen 0,024-0,044, p99 **0,25-0,28**, biome changé **3,8-8,3 %** ; la grille plus humide (+0,011 à +0,027), des
  déserts passés en savane (168 points). Lecture : l'interpolation bilinéaire diffuse à chaque pas (variance ≈ Δx² / 6
  ≈ 2,7 km² par composante, l'équivalent d'un mélange r ≈ 0,10), **et cette diffusion s'accumule** le long du trajet :
  ma prédiction la croyait négligeable pas par pas, sans la cumuler. À r = 0, la grille n'est donc pas « sans mélange ».
- **G2 réfuté** (grille à r = 0,40 contre l'éventail de 128 trajets) : un **biais**, pas du bruit : la grille plus
  humide de +0,043 (seed 7) à +0,151 (seed 42) en moyenne, p99 0,23-0,45, biome changé 6-33 % (savane → forêt
  tropicale, prairie → forêt tempérée). Lecture (point 5 du pré-mortem) : l'éventail n'est pas une diffusion. Un trajet
  de l'éventail garde son écart et reste du même côté d'une côte ; dans une diffusion, l'air revient vers la mer et en
  repart sans cesse, et les terres proches des côtes reçoivent plus d'eau. **Les deux compteurs ne mesuraient pas le
  même modèle** : ma prédiction les supposait équivalents. Vérification : un second compteur **du même schéma** que la
  grille (des trajets au hasard, un saut tiré parmi les quatre échantillons à chaque pas : `random_walks`, mode
  `hasard`), qui doit retomber sur la grille à l'erreur d'interpolation près.
- **Les deux compteurs du même schéma concordent** (seed 42, 155 points de terre, `hasard 42 8 1024`,
  `out/hum2/hasard_42_r*.txt`, 11 min sur la VM) : à **r = 0,40**, grille − trajets au hasard = **+0,004** en moyenne,
  |écart| moyen 0,006, p99 **0,023**, max 0,030 (le bruit de 1 024 tirages vaut jusqu'à ≈ 0,015) : **la grille résout
  bien son schéma**. À r = 0, le trajet unique et la grille divergent (p99 0,39) : sans mélange physique, la diffusion
  numérique de la grille pèse seule sur les bords nets (la lecture de G1).
- **Conclusion** : l'écart entre la grille et l'éventail (G2) est un écart **de modèle** : l'éventail sous-estimait le
  mélange près des côtes. La diffusion vraie rend les terres plus humides que ne le montraient les cartes de l'éventail
  (seed 42 : +0,15 en moyenne). G1, G2 et G3 réfutés : point de cap (règle 12).

### La grille à r = 0,40 : mesures (VM, `198e9c4` plus l'instrument, binaires `out/hum2/{humidite,globe_png}_g` ; `out/hum2/{nettete,pieds,cibles}_g40.txt`, cartes `out/hum2/cartes/globe_<seed>_g40_eqr.png`)

- **Cartes** : 18-68 s par carte de 512 px (construction de la grille comprise ; 1 300-2 400 s avec l'éventail sur la
  Pi). Les bandes droites et les bords nets ont disparu, mais **les déserts aussi** : la seed 42 garde une bande de
  savane, la seed 2024 n'a plus que de la savane.
- **P1 tenue** : p90 en travers 0,034-0,053 (témoin 0,11-0,30) ; part au-dessus de 0,2 : **0** sur les 4 seeds.
- **P2 réfutée** (déjà) : rapport des médianes 1,29-2,00 ; des p90, 1,2-1,7 (témoin 2,8-9,1).
- **P3** : porte du calme **levée** (0 % sous 0,02 à 25-35°, de 27-78 %) ; mais **la ceinture sèche a disparu** :
  0 % sous 0,25 à 25-35° sur les 4 seeds (h moyen 0,69-0,87) : **seconde moitié réfutée**. **Aucun désert** sur les
  terres des 4 seeds (`pieds`, toutes bandes ; témoin HUM-1 : 8-38 %).
- **P4 tenue** : marches isolées : équateur 2 → **0**, 60° 12 → **0**, 30° 0, coutures 5 → **0** (plus grand écart
  4·10⁻⁵).
- **G4 réfuté au pôle** : 19 marches isolées sur 16 transects (2,8·10⁻³) : au-delà de la dernière rangée de mailles,
  l'interpolation est bloquée sur cette rangée et saute d'une longitude à l'autre en passant le pôle. Correctif à
  part (une calotte : la valeur du pôle est la moyenne de la dernière rangée).
- **Lecture des déserts** : ils ne tenaient qu'à la porte du calme. Sur le globe, l'air ne sèche au-dessus des terres
  que sur ≈ 286 pas (1 100 km au vent de 1), quand les continents font 350 km : aucun intérieur n'est assez loin de la
  mer. La longueur de la pluie (`base_rainout`) est restée en km quand les bandes et les continents sont passés en
  fraction de la planète (rapport 2,5 bandes contre ≈ 0,6 sur Terre, noté dès l'échelle de HUM-2a). Et le modèle n'a
  pas la subsidence : l'air sec qui descend à 15-35° (la cellule de Hadley), la cause réelle des déserts subtropicaux.

### Clôture de HUM-2a (code de clôture : grille et mélange allumés sur le globe)

- **Retiré** : l'éventail de trajets (`fan_offset`, `eddy_paths`, `walk_globe` à écart), écarté parce qu'il n'est pas
  une diffusion ; la remontée par requête du globe revient à sa forme de J2-a2 (la croix de cinq trajets), gardée
  derrière `grid: false` (bancs historiques, `HUM_REMONTEE`).
- **Allumé par défaut** : `HumidityConfig::grid = true`, `eddy_ratio = 0,40`. Le plan n'est pas touché (sa remontée ne
  lit ni l'un ni l'autre) : T0 intact.
- **Tests** : `le_melange_porte_la_mer_dans_les_terres_sur_la_longueur_d_une_diffusion` (air calme, côte droite : la
  décroissance vers l'intérieur sur L ≈ 76 km, la longueur de la diffusion ; rouge vu sans le mélange : humidité nulle)
  et `l_humidite_de_la_grille_est_continue_au_pole` (rouge vu sans la calotte : 5,2·10⁻³).
- **Pôle corrigé** (`c06ee32`, `cibles`, `out/hum2/cibles_g40_pole.txt`) : 0 marche isolée sur 16 transects (2,5·10⁻⁶) ;
  équateur, 30°, 60°, coutures inchangés (0 ; 4·10⁻⁵ au plus).

## Bilan de HUM-2a

- **Le mélange par les tourbillons est une diffusion sourcée** (D ≈ 1,16·10⁶ m²/s, temps de résidence 8,9 j, ramenés à
  la largeur des bandes : r = 0,40), calculée sur **une grille du globe à l'état stationnaire** (4 km, 24-27 s par monde
  sur la VM, une requête = une interpolation) ; un second compteur indépendant (1 024 trajets au hasard par point) la
  retrouve à 0,006 près.
- **Ce qu'il fait** : plus de bords nets (part des terres sur un bord de moins de 50 km : de 6-19 % à 0), plus de
  bandes droites, plus de porte du calme (27-78 % des terres de 25-35° sous 0,02 → 0), plus de marches sur les lignes
  de convergence ni aux coutures.
- **Ce qu'il révèle** : **plus aucun désert** sur les 4 seeds (8-38 % des terres au code de HUM-1). Les déserts du globe
  ne tenaient qu'à l'artefact du calme exact. Deux causes réelles manquent : la longueur de séchage des terres restée
  en km (≈ 1 100 km de mémoire de l'air pour des continents de 350 km) et la subsidence. → deux chantiers (décision de
  l'utilisateur, 2026-12-17).
- **Réfutations** : P2 (le rapport des médianes : les médianes sont la pente de fond, pas les bords) ; P3 en partie
  (la ceinture sèche disparaît) ; P7 à 16 et à 64 trajets (les fantômes de l'éventail) ; G1 (la diffusion numérique
  de la grille s'accumule le long du trajet) ; G2 (l'éventail n'était pas une diffusion) ; G3 (24-27 s au lieu de
  10) ; G4 au pôle (corrigé).

## Ce que j'ai pu manquer (HUM-2a)

- **La diffusion numérique de la grille** (≈ 2,7 km² par pas, contre 41 km² de mélange) : à r = 0,40 elle ajoute
  ≈ 7 % de variance, mesurée seulement par l'écart grille-trajets au hasard sur une seed (+0,004) ; un mélange plus
  faible (r = 0,21) en serait plus affecté. Non mesuré sur les 4 seeds.
- **Un D uniforme** : sur Terre, la diffusivité varie de deux à trois fois avec la latitude et la saison, sans doute
  plus faible sous les hautes pressions subtropicales (pré-mortem, point 6) : précisément là où le mélange a effacé les
  déserts. Une partie de l'humidité de 30° peut venir de ce choix, pas seulement de l'absence de subsidence.
- **Le coût de construction** (24-27 s par monde, 230 000 évaluations du relief et ≈ 1 000 balayages) : le client WASM
  le paiera aux vues du globe (J2-e) ; une convergence accélérée ou une grille plus grossière sont possibles, non
  mesurées.
- **La simulation sur le globe** n'existe pas encore : la grille ne sert que le générateur ; à J2-d, la mémoire
  (≈ 22 Mo de gabarits pendant la construction) et l'accès concurrent sont à revoir.
- **Tests en release (VM)** : bibliothèque 33/33 ; `tests/globe.rs` : `le_globe_n_a_pas_de_couture` échouait sur les
  coins de la seed 42 (coutures 1,57·10⁻⁶ contre 5,06·10⁻⁷, rapport 3,10 pour 3). Mesuré : les paires de couture des
  coins sont **plus courtes** (0,82 tuile contre 0,94) ; l'écart vient de la direction : aux coins, l'intérieur prenait
  toutes les voisines de la face, quand les arêtes comparent chaque paire à sa paire miroir ; sur le champ lisse de la
  grille, l'écart suit la direction de la paire par rapport à la pente. Les coins prennent désormais la paire miroir,
  comme les arêtes : pire rapport **2,26**, vert. La grille en latitude n'a pas de couture par construction (`cibles` :
  0 marche aux coutures).
- **Le plan est identique au bit près** (`humidite profil plan 42 …`, 201 points, même empreinte au témoin et au code
  final) : T0 n'est pas à refiger.

## HUM-2a — contre-lecture (contradicteur, 2026-12-17) et réponses

1. **« Plus aucun désert » mêle quatre changements** (plafond levé, diffusion numérique, mélange, relief lu le long du
   vent seul) ; deux bouts non mesurés sur la grille ; les plafonds promis au pré-mortem non rapportés. **Mesuré**
   (`scripts/hum/decomposition.sh`, VM, `a277a9f` + `HUM_STEPS`, `pieds … 24`, `out/hum2/decomposition.txt`) : part de
   désert des terres (et part sous 0,25 à 25-35°) :

   | seed | remontée 1 024 | remontée 4 096 | grille r = 0 | r = 0,21 | r = 0,40 | r = 0,57 |
   |---|---|---|---|---|---|---|
   | 42 | 0,385 (0,81) | 0,385 (0,81) | 0,354 (0,73) | 0,123 (0,18) | 0 (0) | 0 (0) |
   | 7 | 0,079 (0,46) | 0,079 (0,46) | 0,065 (0,36) | 0 (0) | 0 (0) | 0 (0) |
   | 1337 | 0,234 (0,69) | 0,234 (0,69) | 0,183 (0,57) | 0 (0) | 0 (0) | 0 (0) |
   | 2024 | 0,275 (0,80) | 0,275 (0,80) | 0,250 (0,76) | 0,069 (0,20) | 0 (0) | 0 (0) |

   Le plafond ne joue **aucun rôle** (identique au bit près) ; la méthode (grille et diffusion numérique) retire 1 à
   5 points ; **le mélange efface les déserts dès le bas de la fourchette** (0 à 12 % à r = 0,21, 0 au-delà), aux deux
   bouts. La conclusion tient.
2. **L'équivalence d'échelle sous-estime peut-être le mélange** (σ₁ √286 ≈ 108 km = 0,68 bande sur la mémoire de l'air
   au-dessus des terres). Réponse : la comparaison se fait temps de résidence contre temps de résidence (un cycle
   évaporation-pluie, 8,9 j ↔ 100 pas) ; la mémoire plus longue vient du recyclage, le même des deux côtés (ρ = 0,65
   sourcé). Mais le bout bas (0,21) efface déjà la moitié des déserts : le point ne change pas la conclusion. **Noté**
   pour SEC : une seule équivalence d'échelle, écrite, d'où découlent `base_rainout`, σ₁ et le vent.
3. **Les sauts de diffusion traversent les chaînes sans payer** et peuvent remplir les ombres de pluie. **Non mesuré**
   (l'instrument de HUM-1 est un profil synthétique) : à mesurer sur le globe à SEC, grille à r = 0 contre r = 0,40.
4. **P1 tient parce que l'amplitude s'effondre** (h de 0,69-0,87 à 25-35°), pas forcément parce que les bords
   s'adoucissent ; la rectitude n'est pas mesurée. **Accepté** : le jugement des bords et des bandes de HUM-2a reste
   **suspendu jusqu'au retour des déserts** (SEC, SUB) ; il se refera avec un gradient rapporté à l'amplitude locale.
5. **Le test des coutures** : justification affirmée plus que mesurée. **Mesuré** sur trois champs analytiques sans
   couture possible (0,5 + 0,4 × x, y ou z de la sphère, aux 24 coins) : l'ancien appariement donne **1,50** partout,
   la paire miroir 0,75 à 1,00. Le biais de l'ancien critère est prouvé, mais il n'explique que la moitié du 3,10 de
   la seed 42 ; le reste est la pente locale de l'humidité à ces coins. Une couture de cube ne peut pas exister dans
   une grille en latitude : pour l'humidité, le test ne garde que le passage tuile → sphère ; l'altitude garde le reste.
6. **Le second compteur** : une seed, 155 points, plafonné, même schéma : il valide le solveur, pas le modèle.
   **Accepté** (c'était son but) ; un tirage par bande de latitude sur 4 seeds reste à faire si un doute naît.
7. **Risques pour SEC et SUB** : σ₁ ∝ √`base_rainout` : en touchant `base_rainout`, SEC déplacerait aussi le mélange
   (deux changements en un) ; SUB, fonction de la seule latitude, redessinerait des bandes droites ; J2-b2 ne part pas
   d'un globe sans déserts. **Accepté** : écrit au registre (SEC, SUB) et dans « Ce que j'ai pu manquer ».
8. **HUM-2a sert-il son but ?** Le reproche des bandes linéaires est levé parce que le contraste a disparu ; le
   jugement attend le retour des déserts (point 4).
