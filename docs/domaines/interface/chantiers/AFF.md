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
