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

## AFF-4 — le cache chasse des blocs encore à l'écran (2026-11-22)
Mesure de l'utilisateur sur la machine de référence (`?mesures=1`, loupe, écran
~2 000 × 1 000) : tuile **64 px**, 18-25 images/s au régime rapide et 11-12 au direct,
cuisson 3-4 ms/bloc, **75 blocs, 160 Mo (le plafond), 5 à 52 en attente**, rendu 35 à
120 ms ; GPU à 30 % au plus. Et : « en zoom max, les buissons s'affichent avant le sol ».

### Lecture du code
- Au zoom de la loupe (`MAX_SCALE` 32), la tuile cuite est de 64 px (`tile_px` arrondit
  45 px à la puissance de deux la plus proche ; l'image est réduite ×0,7 à l'écran). Un
  bloc de 16 tuiles y fait ~1 024 × 530 px, ~2,1 Mo : **75 blocs = 160 Mo**, le plafond
  du cache, et c'est à peu près ce qu'il faut pour couvrir 2 000 × 1 000 px avec la marge.
- `evict` retire le bloc le moins récemment utilisé, **même s'il sert à l'image en
  cours** : quand le visible dépasse le plafond, chaque cuisson chasse un bloc visible,
  qui sera recuit ; la file ne se vide jamais (défaut : le plafond devrait borner ce
  qu'on garde hors de l'écran, pas ce qu'on montre).
- **Buissons avant le sol** : le sol se compose avant la cuisson, le décor se lit après,
  dans le cache. Un bloc cuit pendant l'image a son décor dessiné sans son sol ; un bloc
  chassé pendant l'image a son sol sans son décor. Avec la chasse en boucle, c'est
  permanent.

### Prédictions (écrites avant ; banc `banc_cache.cjs`, VM, 2 000 × 1 000, zoom de la loupe)
- Témoin : à caméra fixe, au bout de 20 s, file non vide (> 10) et des blocs manquants
  (> 10 %), cache au plafond.
- AFF-4a (ne jamais chasser un bloc de l'image en cours) : à caméra fixe, file vide et
  **0 bloc manquant** en moins de 25 s ; cache au-dessus du plafond, de la taille du
  visible (prévu 160 à 220 Mo). En trajet à 33 tuiles/s : moins de manquants que le témoin.
- AFF-4b (le décor ne se dessine que pour les blocs dont le sol a été posé dans la même
  image) : plus de décor sans sol (vérifié à l'image).

### Témoin AFF-4 (`3ed3e98`, VM, 2 000 × 1 000, tuile 64 px)
| régime | images/s | ms occupées/s | manquants (5 dernières s) | file (5 dernières s) | cache | ms/bloc |
|---|---|---|---|---|---|---|
| fixe | 4,0 / 6,6 | 295 / 412 | 0 / 0 | 0 / 0 | 143 Mo | 14-17 |
| 33 tuiles/s | 9,4 / 7,0 | 474 / 481 | 0,54 / 0,65 | 49 / 53 | 160 Mo | 14-15 |
- **Prédiction du témoin réfutée** : à caméra fixe, rien ne manque, la file est vide, le
  cache tient sous le plafond (143 Mo : ~67 blocs avec la marge, dont 28 à l'écran).
  La chasse d'un bloc visible n'a pas lieu ici. **AFF-4a abandonnée** (pas de défaut
  mesuré) ; à rouvrir si un écran plus grand fait dépasser le visible au-delà de 160 Mo.
- En mouvement, c'est le **débit** : à 33 tuiles/s il faut ~20 blocs neufs par seconde ;
  la VM en cuit ~9 (un par image). Sur la machine de référence (3-4 ms/bloc, deux par
  image dans le budget de 8 ms, 18-25 images/s) : ~40-50 blocs/s, assez pour 33
  tuiles/s, pas pour le régime rapide (200 tuiles/s, ~120 blocs/s).
- Deux leviers en vue : le coût d'une image à ce zoom (rendu 35-120 ms chez
  l'utilisateur : moins d'images, donc moins de cuisson) et la taille cuite (64 px réduits
  ×0,7 à l'écran : on cuit deux fois plus de pixels qu'on n'en montre).

### AFF-4b mesuré (VM, 2 000 × 1 000, tuile 64 px, 2 passages par régime)
- Décor qui aurait été dessiné sans son sol (compté, désormais retenu) : **130 à 152 blocs
  par fenêtre** (25 s fixe après vidage du cache, 15 s en trajet) : le défaut vu par
  l'utilisateur, en continu dès qu'on cuit. Retenu désormais : un bloc n'a ses arbres
  qu'avec son sol ; la chasse du cache se fait en fin d'image.
- **Où passe le temps d'une image à ce zoom** (ms par seconde, fixe / trajet) :
  | phase | fixe | 33 tuiles/s |
  |---|---|---|
  | sol (assembler les blocs, puis l'écran) | 213-230 | 205-219 |
  | cuisson | 75-83 | 134-145 |
  | décor, figures | 49-51 | 43-49 |
  | mini-carte | 1-2 | 5-8 |
  **Le sol domine** : chaque image redessine ~67 blocs de ~1 024 × 530 px dans le
  canevas d'assemblage (~2 850 × 1 430 px), puis le réduit à l'écran. Quand la caméra
  suit un humain qui marche, c'est à chaque image.

## AFF-5 — garder l'assemblage du sol d'une image à l'autre
L'assemblage couvre la vue et une marge de 384 px du palier ; tant que la vue y reste, on
ne repeint rien ; quand elle en sort, on le décale (copie dans un second canevas) et
seule la bande découverte se repeint ; un bloc qui arrive fait repeindre son rectangle,
où l'on redessine **tous** les blocs en cache qui le touchent, dans l'ordre du peintre
(l'image reste celle d'un assemblage refait de zéro). Choix non sourcé : 384 px de marge
(deux canevas de ~3 600 × 2 200 px à 2 000 × 1 000, ~32 Mo chacun).

### Prédictions (écrites avant ; A/B `affichage_sol_garde`, ordre A B B A, cache vidé)
- VM 2 000 × 1 000, trajet à 33 tuiles/s : temps « sol » de 205-219 ms/s à **moins de 70**
  (÷ 3) ; images/s en hausse (8,5 → au moins 11) ; blocs manquants en baisse (plus
  d'images, donc plus de cuissons). Réfuté si le sol baisse de moins de ÷ 2.
- Exactitude : `affichage_sol_ecart` = **0 pixel** différent d'un assemblage refait de zéro,
  à 1 280 × 720 (cache sous le plafond, aucun bloc chassé) en fin de trajet.

### Mesures AFF-5 (VM)
- **Exactitude tenue** : `verif_sol.cjs` (1 280 × 720, plafond du cache levé : aucun bloc
  chassé ; trois trajets de 4-5 s dans trois directions, file vidée) : **0 pixel**
  différent d'un assemblage refait de zéro, aux trois.
- **Gain réfuté** : 2 000 × 1 000, 33 tuiles/s, sol gardé : 202 puis 227 ms/s de « sol »,
  7,9-9,4 images/s — autant que le témoin de l'ancien code (205-219 ms/s, 8,5 images/s).
  Prédit : moins de 70. L'interrupteur du même run (« non » : tout repeint, marge
  comprise) coûtait 472-570 ms/s, un faux témoin plus lourd que l'ancien code.
- Lecture : sur la VM (dessin logiciel), le coût du sol ne suit pas le nombre de blocs
  recopiés (67 par image avant, ~6-9 après) ; il tient sans doute à la recopie à l'échelle
  de l'écran ou au découpage ; non séparé. **AFF-5 retiré** (gardé hors dépôt :
  `out/aff5_sol_garde.patch`) : pas de gain mesuré, deux canevas de plus (~64 Mo).
- La VM dessine en logiciel, la machine de référence par la carte graphique : leurs
  goulots diffèrent. D'où un relevé **par phase** dans les mesures affichées
  (`?mesures=1` : « par seconde : sol, cuisson, décor et figures, mini-carte »), pour
  mesurer là où l'utilisateur regarde.

## AFF-4a rouverte : la chasse en boucle à l'arrêt (mesure de l'utilisateur, 2026-11-22)
Machine de référence, `?mesures=1`, loupe à 1 h/10 s, tuile 64 px :
| | images/s | cuisson | blocs | file | rendu | sol | cuisson | décor et figures | mini |
|---|---|---|---|---|---|---|---|---|---|
| l'humain dort | 43 | 1 ms/bloc | 95, 160 Mo | 6 | 47 ms | 511 ms/s | 236 | 203 | 8 |
| il marche | 42 | 4 ms/bloc | 75, 160 Mo | 57 | 63 ms | 687 ms/s | 164 | 111 | 10 |
- **À l'arrêt, la vue travaille à plein** : 43 images/s, 236 ms/s de cuisson, file non
  vide, cache au plafond. L'écran de l'utilisateur demande plus de 160 Mo de blocs (95
  blocs) : chaque cuisson chasse un bloc encore à l'écran, recuit ensuite — une boucle
  sans fin, qui empêche aussi AFF-1 de sauter les images (la file n'est jamais vide).
  C'est AFF-4a, écartée sur la VM parce que son écran de banc (2 000 × 1 000) tenait sous
  le plafond (143 Mo) : **la VM ne mesurait pas le régime de l'utilisateur**.
- Le sol domine ensuite (511-687 ms/s).

### Prédictions AFF-4a (écrites avant ; VM, écran 2 600 × 1 400 pour dépasser le plafond)
- Témoin : à caméra fixe, au bout de 25 s, file non vide, cuisson continue (> 50 ms/s),
  images dessinées en continu.
- Correctif (un bloc servi dans l'image en cours n'est jamais chassé ; le plafond borne ce
  qu'on garde hors de l'écran) : à caméra fixe, **file vide, cuisson ~0, images sautées**
  (< 1 dessinée/s hors animations) ; cache au-dessus de 160 Mo, à la taille du visible.

### Mesures AFF-4a (VM ; fenêtres de 30 s depuis un cache vide, « fin » = 5 dernières s)
| écran, régime | variante | file (fin) | manquants (fin) | cache | images/s (fenêtre) |
|---|---|---|---|---|---|
| 2 600 × 1 400, fixe | témoin (`cfd015f`) | **34 / 25** | 0,002 / 0 | 159 Mo (plafond) | 2,5 / 3,3 |
| | correctif | **1,6 / 0** | 0 / 0 | 215 Mo | 3,8 / 3,4 |
| 2 000 × 1 000, fixe | correctif | 0 / 0 | 0 / 0 | 152 Mo | 4,4 / 4,3 |
| 2 000 × 1 000, 33 tuiles/s | correctif | 51 / 51 | 0,48 / 0,50 | 159 Mo | 10,3 / 10,4 |
- **Boucle reproduite puis arrêtée** : sur un écran qui demande plus que le plafond, la
  file restait à 25-34 blocs après 30 s ; corrigée, elle se vide (0 à 1,6) et le cache
  monte à la taille du visible (215 Mo). Prédiction tenue pour la file ; la cuisson et
  les images « à l'arrêt » ne sont pas isolées par ce banc (la fenêtre inclut le
  remplissage depuis un cache vide) — c'est AFF-1 qui les fait tomber une fois la file
  vide (÷ 9 mesuré plus haut).
- En mouvement (2 000 × 1 000) : comme avant (manquants 0,48-0,50 contre 0,54-0,65 au
  témoin d'AFF-4, file ~51) ; pas de régression.
- Coût : la mémoire n'est plus bornée à 160 Mo sur un grand écran ; elle suit la taille du
  visible (~2,1 Mo par bloc à 64 px).

## Mesure de l'utilisateur après AFF-4a (2026-11-22) et retour d'AFF-5
| | images/s | blocs | file | rendu | sol | cuisson | décor et figures | mini |
|---|---|---|---|---|---|---|---|---|
| dort | 8 | 74, 158 Mo | **0** | 114 ms | **963 ms/s** | **0** | 21 | 1 |
| marche | 9 | 74, 158 Mo | 38 | 41 ms | 733 ms/s | 213 | 17 | 10 |
- **AFF-4a tenue chez l'utilisateur** : à l'arrêt, file vide et cuisson nulle (avant : 6 en
  attente, 236 ms/s de cuisson).
- Mais le sol coûte **~120 ms par image** (963 ms/s à 8 images/s), contre ~12 avant
  (511 ms/s à 43 images/s) : dix fois plus pour le même assemblage de ~74 blocs. Non
  expliqué ; hypothèse non vérifiée : le navigateur ne garde plus ces canevas sur la carte
  graphique (mémoire) et fait les copies au processeur. Des images restent dessinées à
  l'arrêt (8/s) : les figures animées (une image d'animation toutes les 150 ms).
- Quelle que soit la cause, réassembler 74 blocs à chaque image est le coût : **AFF-5
  remis** (assemblage gardé, exact au pixel près sur la VM), avec l'interrupteur
  `cairn.affichage_sol_garde(false)` qui revient, sans marge, à l'assemblage à chaque
  image — pour la comparaison sur la machine de référence, seule à pouvoir trancher.
- Vérifié de nouveau après remise (VM, 1 280 × 720, plafond levé, trois trajets) : **0 pixel** d'écart.

### Mesure de l'utilisateur avec AFF-5 (2026-11-22, machine de référence, `30c2046`)
| | images/s (médiane / pire 5 %) | file | rendu | sol | cuisson | décor et figures | mini |
|---|---|---|---|---|---|---|---|
| dort | 71 / 3 | 0 | **0 ms** | **0 ms/s** | 0 | 1 | 1 |
| marche | **100 / 67** | **0** | 2 ms | **48 ms/s** | 0 | 173 | — |
- Avant (AFF-4a seule) : dort 8 images/s, sol 963 ms/s, rendu 114 ms ; marche 9
  images/s, sol 733 ms/s, 38 en attente. **Sol ÷ 15 en marche, nul à l'arrêt ; images/s
  ×11 en marche ; plus de file.** AFF-5 gardé. La VM, qui dessine sans carte graphique,
  ne voyait pas ce gain : elle ne mesurait pas le goulot de l'utilisateur.
- Non fait : la comparaison avec l'interrupteur dans le même moment (le témoin est la
  mesure précédente, même machine, même loupe, une heure avant).
- Le poste suivant, en marche : décor et figures (173 ms/s), soit les arbres dessinés un
  par un au zoom de la loupe. Au direct, non mesuré depuis.

## Clôture (2026-11-22)
Retour de l'utilisateur : en direct ou au régime rapide, le terrain met du temps à se
cuire, « mais ça reste ok ». AFF close. Gardé pour plus tard : les arbres dessinés un par
un au zoom de la loupe (premier poste en marche, 173 ms/s), un terrain moins détaillé
pendant les déplacements très rapides (décision de l'utilisateur si on y revient).
Ce que j'ai pu manquer : la mémoire n'est plus bornée sur un très grand écran (le visible
seul, ~2 Mo par bloc à 64 px, plus deux canevas d'assemblage) ; le mode local (`?iso=1`)
partage ce code mais n'a pas été mesuré ; le téléphone non plus.
