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
