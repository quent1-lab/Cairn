# AFF — un affichage qui consomme le moins possible

Demande de l'utilisateur (2026-11-21) : « optimiser l'affichage et les rendus pour que ça
consomme le moins possible, sans perte de fonctionnalité ni de qualité ; surtout, sur des
déplacements rapides des personnages, la vue isométrique ne se charge pas assez vite ».
Constat de départ : en loupe au ralenti, GPU entre 80 et 100 % sur son PC, alors que
presque rien ne bouge.

## Lecture du code (avant mesure)
- **Défaut 1 (coût)** : `IsoView::render` redessine toute la scène à chaque
  `requestAnimationFrame` (60 ou 120 par seconde), que quelque chose ait bougé ou non.
  Référence : rien ne change à l'écran → rien à recalculer. En loupe, la vue est au zoom
  maximal (tuile de 32 px), le seul palier où le **décor est dessiné sprite par sprite à
  chaque image** (cuit dans les blocs jusqu'à 16 px, ISO.md) : c'est le palier le plus
  cher, et la loupe y reste.
- Ce qui change l'image sans que la caméra bouge : les figures (position interpolée,
  image d'animation à 90-160 ms, donc ~6-11 changements par seconde pour une figure
  animée), les flammes (110 ms), la fumée et la pluie (continues), la lumière (soleil),
  un bloc qui vient d'être cuit, la mini-carte en cours de peinture.
- **Défaut 2 (remplissage)** : la cuisson se fait dans un budget de 8 ms par image,
  au plus près du centre d'abord ; quand l'humain suivi va vite, la caméra peut sortir
  des blocs cuits plus vite qu'ils ne cuisent. À mesurer avant de choisir le remède.

## Banc
`affichage_etat()` (client) : temps passé dans `frame` cumulé, images isométriques
dessinées, blocs visibles et blocs manquants de la dernière image. Script navigateur
(`banc_aff.cjs`, hors dépôt) : serveur de test (seed 42 tempéré, 1 tick/s), loupe sur
l'humain 3, 1280 × 720 à l'échelle 1, Chromium sans fenêtre sur la VM (2 vCPU, rendu
logiciel : les chiffres absolus ne valent pas ceux du PC de l'utilisateur, les rapports
oui). Trois régimes : ralenti 1 h/10 min (30 s), rapide 1 h/10 s (60 s), direct (40 s).
Grandeurs : images dessinées par seconde, ms occupées par seconde, part des blocs
visibles manquants (moyenne, pire, part du temps avec des trous).

## Prédictions (écrites avant le témoin)
- **AFF-1, ne dessiner que ce qui change** (signature de l'image : caméra au demi-pixel,
  figures au demi-pixel avec leur image d'animation, flammes, soleil au 1/20 de degré,
  blocs cuits, mini-carte en cours ; fumée ou pluie à l'écran → on dessine toujours).
  - Ralenti : images dessinées par seconde ≤ 12 (les figures animées imposent ~7/s) ;
    ms occupées par seconde divisées par **au moins 3**.
  - Rapide et direct : inchangés à ±20 % (tout bouge).
  - Réfuté si, au ralenti, plus de 15 images/s ou une baisse de moins de 3×.
  - Qualité : une image sautée doit être identique à celle déjà affichée — test sur la
    signature (une figure qui avance d'un pixel, ou change d'image d'animation, doit
    redessiner).
- **AFF-2, remplissage** : décidé après la mesure du régime rapide.

## Témoin (commit `7d9204a`, instrument seul ; VM, Chromium sans fenêtre)
| régime | heure simulée | ticks vus | images/s | ms occupées/s | blocs manquants (moy. / pire) | temps avec trous |
|---|---|---|---|---|---|---|
| ralenti 1 h/10 min | 19 h | 0 | 6,6 | 350 | 0 / 0 | 0 % |
| rapide 1 h/10 s | 1 h (nuit) | 6 | 7,7 | 363 | 0 / 0 | 0 % |
| direct | 22 h | 41 | 8,8 | 535 | **0,57 / 1** | **83 %** |
- La VM plafonne à 7-9 images/s (rendu logiciel) : les images/s ne disent rien ici ; les
  ms occupées par seconde, si (≈ 50 ms par image).
- Le régime « rapide » est tombé de nuit (l'humain dort) : il ne mesure pas un
  déplacement rapide. À refaire de jour pour AFF-2.
- **Au direct, plus de la moitié de l'écran manque en moyenne** : l'humain suivi parcourt
  jusqu'à 2 000 tuiles (4 km) par tick, soit par seconde sur le serveur de test ; la
  caméra glisse à cette vitesse et la cuisson (8 ms par image) ne suit pas.

## AFF-1 — ne dessiner que ce qui change (2026-11-21)
Une signature de l'image (`iso_view::signature`) : caméra, figures et flammes au
demi-pixel avec leur image d'animation, constructions, lumière, blocs cuits, humains de la
mini-carte. Même signature, pas de file de cuisson, pas de fumée ni de pluie à l'écran, pas
de mini-carte en cours : on ne redessine pas. L'image se redessine après un
redimensionnement ou un passage par la vue de dessus (`invalidate`). Test :
`la_signature_change_des_qu_un_pixel_change` (un dixième de pixel : même image ; un pixel,
une autre image d'animation, la caméra d'un pixel : nouvelle image).

### Mesures (VM, 1280 × 720)
Run séparé (commit du correctif, régime voisin du témoin) : ralenti, humain immobile
(18 h) : **350 → 39 ms occupées par seconde (÷ 9)**, 0,1 image dessinée par seconde.
Prédiction tenue (≥ ÷ 3).

A/B alterné dans le même run (`affichage_economie`, fenêtres de 5 à 10 s) :
| régime | économie | images/s | ms occupées/s | blocs manquants (moy. / pire) | temps avec trous |
|---|---|---|---|---|---|
| ralenti, l'humain marche (21 h) | oui | 10,1 | 432 | 0,04 / 0,43 | 35 % |
| | non | 10,8 | 431 | 0,01 / 0,08 | 25 % |
| rapide 1 h/10 s, 6-11 h | oui | **4,2** | **296** | 0,19 / 0,98 | 27 % |
| | non | 10,5 | 422 | 0,21 / 0,96 | 24 % |
| direct | oui | 8,2 | 455 | 0,47 / 1 | 69 % |
| | non | 8,6 | 520 | 0,55 / 1 | 95 % |
- Quand la caméra suit un humain qui marche, chaque image change : on redessine, c'est
  voulu (fluidité). Le gain vient des moments immobiles (sommeil, cueillette) : ÷ 9 à
  l'arrêt, −30 % au régime rapide qui mêle marche et arrêts.
- Pas de trou ajouté par l'économie : les écarts restent dans le bruit d'un run.
- Le premier run séparé montrait des trous au régime rapide que le témoin n'avait pas :
  c'était le régime (le monde avait avancé), pas le correctif — d'où l'A/B.
- **Ce que la mesure ne couvre pas** : le GPU du PC de l'utilisateur (ici, rendu
  logiciel) ; la fumée et la pluie forcent toujours le redessin (rares, non mesurées).
- **Défaut de l'instrument** : « blocs manquants » compte aussi les blocs de la marge
  hors écran (la liste des clés déborde d'un bloc) ; il surestime les trous visibles.
  À corriger avant AFF-2.
- **Défaut d'AFF-1 trouvé en relisant** (corrigé, commit suivant) : le fond était peint
  avant la décision de sauter l'image ; une image sautée laissait l'écran vide. Vu au
  navigateur (`vide.cjs`, centre de l'écran, ralenti immobile) : avant, une seule couleur
  (le fond, luminance 22) ; après, 1 006 couleurs (luminance 86), images bien sautées.
  Les mesures d'AFF-1 restent justes (le coût d'une image sautée), le rendu ne l'était pas.
  Leçon : une économie d'affichage se vérifie sur l'image, pas seulement sur le compteur.

## AFF-2 — cuire d'avance où la caméra va passer
La loupe connaît le chemin des heures à venir (le fil est reçu avant d'être rejoué). On
ajoute à la file de cuisson les blocs des vues centrées sur les positions des 3 prochaines
secondes réelles (un centre tous les 8 tuiles), après les blocs visibles. Au direct, seule
la fin de l'heure en cours est connue. Choix non sourcés : 3 s et 8 tuiles.

### Prédictions (écrites avant la mesure ; A/B alterné, `affichage_anticipe`)
Grandeur : part des blocs **à l'écran** manquants (instrument corrigé, `384c6b7`).
- Rapide 1 h/10 s, de jour : baisse d'**au moins 30 %** (relatif) de la part moyenne
  manquante. Réfuté sous 15 %.
- Direct : baisse de moins de 15 % (le chemin connu ne couvre que la fin de l'heure, que la
  caméra parcourt en moins d'une seconde).
- Ralenti : inchangé (rien à anticiper).
- Coût : ms occupées par seconde en hausse au régime rapide (on cuit plus), au plus +30 %.
- Limite de la VM : 7-9 images/s, donc 8 ms × 8 = 64 ms de cuisson par seconde contre
  ~480 sur la machine de référence ; les trous y sont bien plus nombreux que chez
  l'utilisateur, l'A/B reste comparable.

### Premier A/B alterné (fenêtres de 5-10 s, même run)
| régime | anticipation | blocs manquants (moy. / pire) | temps avec trous | ms occupées/s |
|---|---|---|---|---|
| ralenti (9 h) | oui / non | 0 / 0 | 0 % | 398 / 394 |
| rapide 1 h/10 s, 6-14 h | oui | **0,32** / 0,94 | 37 % | 286 |
| | non | **0,05** / 0,89 | 9 % | 252 |
| direct | oui | **0,21** / 1 | 44 % | 530 |
| | non | **0,39** / 1 | 56 % | 505 |
- Rapide : **prédiction réfutée, dans le mauvais sens** (pire avec). Direct : mieux que
  prédit (−45 % au lieu de moins de 15 %).
- Mais le protocole ne sépare pas l'effet du régime : les fenêtres « oui » et « non »
  tombent sur des heures différentes (marche ou arrêt), et ce qui est cuit dans une
  fenêtre profite à la suivante. Pistes de mécanisme, non vérifiées : le cache plafonné
  à 160 Mo (~200 blocs à 32 px) déborde quand on cuit 3 s d'avance à 200 tuiles/s, et
  les blocs d'avance passent devant les coins visibles (la file se trie par distance au
  centre).
- D'où un **banc contrôlé** (`affichage_trajet`) : la caméra glisse en ligne droite à
  vitesse fixe, depuis le même point, cache vidé, anticipation coupée puis active dans
  l'ordre A B B A.

### Banc contrôlé (`banc_trajet.cjs` ; caméra en ligne droite vers l'est, 15 s par passage, ordre A B B A)
| vitesse (tuiles/s) | anticipation | blocs à l'écran manquants (moy.) | passages | ms/bloc cuit (VM, WASM) |
|---|---|---|---|---|
| 33 | non / oui | 0,416 / 0,413 | 0,423-0,408 / 0,412-0,414 | 27,5 / 27,9 |
| 100 | non / oui | 0,761 / 0,759 | | 28,9 / 28,0 |
| 200 | non / oui | 0,860 / 0,865 | | 30,3 / 29,1 |
- **AFF-2 réfutée : aucun effet** (écarts de 0,5 %, sous l'écart entre deux passages
  identiques). Mécanisme : **un bloc coûte 28 ms sur la VM, pour un budget de 8 ms par
  image** ; on cuit un seul bloc par image et il ne reste jamais de temps pour cuire
  d'avance. Les écarts de l'A/B alterné étaient ceux du régime. **Anticipation retirée**
  (on n'optimise qu'après mesure) ; le banc de trajet est gardé.
- Ce que la VM ne dit pas : sur la machine de référence (1 ms/bloc à 32 px avant FON,
  ISO.md), il reste du temps libre ; l'anticipation pourrait y servir. À ne rouvrir que si
  une mesure sur cette machine montre des trous au régime rapide.

## AFF-3 — le coût d'un bloc (lecture et mesure natives)
`cout_cuisson` (natif, VM, seed 42, 40 blocs près de l'humain 3, tuile 32 px, blocs de 16
tuiles) :
| étape | µs/tuile | ms/bloc |
|---|---|---|
| élévation | 1,23 | 0,31 |
| température moyenne | 0,35 | 0,09 |
| humidité (grille) | 0,10 | 0,03 |
| biome affiché | 0,16 | 0,04 |
| décor | 0,36 | 0,09 |
| bruit du sol ×2 | 0,22 | 0,06 |
| **bake_block entier** | **18,1** | **4,62** |
- Les calculs du monde : ~0,6 ms sur 4,6. Le reste est le **remplissage des triangles**
  (`fill_triangle`) : à 32 px, chaque tuile fait deux triangles dont on teste toute la
  boîte (~1 200 pixels, la moitié hors du triangle), avec trois fonctions de bord, deux
  divisions et la couleur tramée recalculée **à chaque pixel**.

### Prédictions AFF-3 (écrites avant)
Changement : `fill_triangle` ne parcourt, par ligne, que la plage où le triangle peut
tomber (bornes analytiques élargies d'un pixel), en gardant le test exact par pixel ; les
16 couleurs tramées se calculent une fois par triangle. Image **identique au bit près**
(test contre l'ancienne fonction sur des triangles tirés au hasard).
- `bake_block` natif à 32 px : 4,6 → **1,8 à 2,8 ms/bloc**. Réfuté au-dessus de 3,5.
- À 16 px : 2,2 → au plus 1,6 ms/bloc.
- Navigateur (banc de trajet, VM) : ms par bloc en baisse dans le même rapport ; blocs
  manquants en baisse à 33 tuiles/s.

### Mesures AFF-3
Natif, VM chargée (charge 3 sur 2 vCPU) : versions alternées, 5 runs chacune, minimum
(médiane des runs entre parenthèses) :
| tuile | avant (`b3cd4c2`) | après | gain |
|---|---|---|---|
| 32 px | 4,25 (4,58) ms/bloc | **2,38** (2,47) | ×1,8 |
| 16 px | 2,22 (2,26) | 1,99 (2,43) | ×1,1 |
- 32 px : **prédiction tenue** (1,8 à 2,8). 16 px : **réfutée** (≤ 1,6 prédit) : à 16 px
  une tuile fait 16 × 8 px, le remplissage n'y est plus l'essentiel ; le reste (élévation
  aux coins, biome, bruit du sol, image du bloc) n'a pas été découpé.
- Image identique au bit près : test `le_remplissage_rapide_est_identique_au_bit_pres`
  (4 000 triangles contre l'ancienne fonction ; il échoue si l'on resserre la plage de
  0,3 px ou l'intérieur sûr de 1,3 px) et l'ancien `un_bloc_se_cuit_a_l_identique`.
- Navigateur (banc de trajet, VM) : **27,5 → 15,9 ms par bloc** à 33 tuiles/s (×1,7) ;
  blocs manquants inchangés (0,44 contre 0,42). Mécanisme : la VM dessine ~10 images/s et
  un bloc dépasse encore le budget de 8 ms, donc un bloc par image dans les deux cas ;
  le gain ne se voit qu'où plusieurs blocs tiennent dans le budget (machine rapide).
- Une mesure par un premier run séparé (8,9 ms à 32 px) était faussée par la charge de la
  machine : sur cette VM partagée, une mesure de temps se fait en alternance, au minimum.

## Où en est AFF (2026-11-21)
- Fait : AFF-1 (ne redessiner que si l'image change ; ÷ 9 à l'arrêt), son défaut corrigé
  (écran vide), AFF-3 (cuisson ×1,8 à 32 px, au bit près). Retiré : AFF-2 (anticipation,
  sans effet).
- **La VM ne peut pas juger les trous** : elle plafonne à ~10 images/s parce qu'à 32 px
  (zoom de la loupe) le décor est dessiné sprite par sprite à chaque image (~50 ms).
  Il faut la mesure de la machine de référence : `/monde/?live=1&mesures=1`, loupe
  ouverte, lire « images/s », « cuisson … ms/bloc » et « en attente ».
- Pistes suivantes, non mesurées : cuire aussi le décor à 32 px et ne dessiner en sprites
  que les arbres voilés autour des humains (moins de travail par image) ; au direct, le
  rejeu parcourt jusqu'à 4 km par seconde réelle : aucune cuisson ne suit à 32 px, il
  faudrait un palier plus grossier pendant le mouvement (perte de netteté passagère,
  décision de l'utilisateur).
- Ce que j'ai pu manquer : la mémoire du cache (160 Mo) n'a pas été regardée pendant les
  trajets ; la fumée et la pluie forcent toujours le redessin ; AFF-1 n'est vérifié à
  l'image qu'au centre de l'écran, pas sur la mini-carte.
