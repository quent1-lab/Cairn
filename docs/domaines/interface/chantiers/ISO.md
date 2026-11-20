# ISO — la vue isométrique

## ISO-0 — revue d'entrée (proposition, 2026-11-19, à valider)

Ce que le prototype doit trancher : **le rendu isométrique tient-il, et sur quoi ?**
Rien d'autre (pas encore de décor riche, de sprites animés ni de lumière : ISO-1 à 4).

### Contenu proposé
- **Où** : en mode local (la simulation tourne dans l'onglet, vitesse réglable), sur une
  page à part (`/monde/?iso=1`) ; la vue actuelle reste intacte.
- **Projection** : losange 2:1 ; hauteur prise **aux coins** de chaque tuile dans
  `worldgen.elevation` (pentes lissées, pas de gradins, comme le croquis approuvé) ;
  éclairage par la pente ; couleur par biome avec la trame légère du croquis.
- **Paliers** : vue de dessus actuelle au-dessus d'un seuil de largeur, isométrique en
  dessous ; paliers entiers (×1, ×2, ×4) pour garder le pixel net.
- **Technique** : terrain cuit par blocs de 16 × 16 tuiles dans des canevas hors écran,
  gardés en cache ; entités redessinées à chaque image, triées par profondeur (x + y) ;
  humains et troupeaux en sprites minimaux (carrés de quelques pixels, comme le croquis).
- **Banc de rendu** : une page de mesure qui affiche images par seconde (médiane et 5ᵉ
  centile), temps de cuisson d'un bloc, nombre de blocs et mémoire estimée, pour une vue
  type écrite avant (zoom, nombre d'humains et de troupeaux). Mesuré **dans les
  navigateurs de l'utilisateur** : le navigateur sans écran de la machine rend en logiciel
  et ne dit rien d'un vrai écran.

### Prédictions à écrire avant la mesure (à compléter avec l'utilisateur)
- Cuisson d'un bloc 16 × 16 : de l'ordre de la milliseconde à quelques ms (l'humidité est
  le calcul cher, déjà interpolée par le client).
- Seuil de décision : moins de 30 images/s sur la vue type sur la machine de référence →
  WebGL2 (et non `wgpu`, pour la taille du WASM ; décision à écrire).

### Questions
1. Exagération verticale : relief vrai (tuiles de 2 m : presque plat) ou exagéré (×4 comme
   le croquis) ?
2. Machine de référence : quel PC, quel téléphone ?
3. Seuil de bascule dessus / isométrique : proposition, vue de moins de 2 km de large.

### Décisions de l'utilisateur (2026-11-19)
- Bascule vers l'isométrique sous 2 km de large : **validée**.
- Relief : **tester vrai et exagéré** pour juger ce qui rend réaliste.
- Machine cible : « la moyenne des PC ». Traduction proposée : le BRIEF §8.6 vise « un GPU
  intégré de 2012 » ; on prend un portable à GPU intégré, écran 1920×1080, Chrome ou
  Firefox récent. À confirmer.

### Premiers résultats (RESULTATS.md)
- `iso.rs` (module pur, deux tests : cuisson identique, aucun trou) ; aperçus natifs.
- **Le relief ne se voit pas** : 2,6 m sur 360 m là où vit le peuple, 49 m sur 2 km au
  plus vallonné à 40 km. À ×1, ×4 et même ×10, la vue est un aplat. Ce n'est pas un
  défaut du rendu : le worldgen n'a pas de relief à l'échelle de la centaine de mètres.
- Cuisson : 2 à 4,7 ms par bloc en natif, 0,4 à 1 s pour un écran : cuisson progressive
  nécessaire.
- Question ouverte à l'utilisateur : d'où viendra le relief visible (voir la réponse).

### Décisions de l'utilisateur (2026-11-19, suite)
- Machine de référence : **portable à GPU intégré, 1920×1080, Chrome ou Firefox récent**.
- Relief : **pas de relief inventé** ; la richesse vient d'abord du décor (ISO-1) ; ensuite,
  des collines à l'échelle de la centaine de mètres **dans le worldgen** (chantier de la
  session sim, à lui demander).

### ISO-0 dans le navigateur (2026-11-19)
- `iso_view.rs` : `?iso=1` en mode local ; sous 2 km de large, terrain par blocs cuits
  progressivement (8 ms par image, plus proches du centre d'abord), cache de canevas
  plafonné à 160 Mo (le moins récemment vu part), humains à l'échelle (1,7 m pour une
  tuile de 2 m), troupeaux dessinés en quelques bêtes ; touche R : relief ×1 / ×4 ;
  mesures en haut de l'écran ; `?banc=1` : six vues mesurées, tableau à capturer.
- Limites connues : le clic sur un humain suit encore la projection de dessus (faux en
  isométrique) ; le palier de tuile est mis à l'échelle de la vue par un facteur non
  entier (0,7 à 1,4), qui peut rendre des pixels inégaux ; pas d'occultation des entités
  par le relief (sans objet tant que le relief est plat).
- Décision canvas / WebGL2 : en attente de la mesure sur la machine de référence.

## ISO-1 — le décor (premier passage, 2026-11-19)
- `decor.rs` : où pousse quoi, tiré du biome de la tuile et de sa capacité de végétation
  dans le modèle (`tile::baseline_biomass`), par hachage de la position (fixe dans le
  monde) ; feuillus, conifères, arbres tropicaux, buissons, herbes vertes ou sèches,
  rochers ; sprites en pixel art générés pour chaque taille de tuile, à l'échelle réelle
  (feuillu ~10 m, conifère ~12 m). Trois tests : placement fixe, densité qui suit la
  capacité (forêt ~24 % des tuiles, glacier 0), sprites non vides.
- Le décor est dessiné à chaque image, trié par profondeur avec humains et bêtes (pas cuit
  dans les blocs : il serait coupé à leurs bords) ; absent sous 8 px de tuile.
- Rive : l'eau et le sable se décident par demi-tuile.
- Limites : la capacité du biome, pas la biomasse réelle (broutée, brûlée) — attend P2 ;
  pas de saisons ni de neige ; le décor masque parfois les humains (pas encore de
  transparence ni de silhouette).
- `?tuile=<px>` cadre la population à cette taille de tuile (capture, essai).

### Retour de l'utilisateur sur le rendu (2026-11-19)
- « Pas mal le rendu », vu sur son PC (http://172.30.30.207:8090/monde/?iso=1&tuile=16).
- **« Tout paraît gigantesque par rapport au réel »** : le terrain semble mal dimensionné.
  À instruire au prochain passage (lui demander ce qui paraît trop grand : arbres, tuiles,
  humains, étendue de la vue). Pistes lues dans le code, non vérifiées :
  1. échelle : une tuile de 2 m fait `tw` px de large ; à 16 px, un feuillu de 10 m fait
     ~40 px, un humain de 1,7 m ~7 px : les proportions entre eux sont réelles, mais une
     forêt de feuillus adultes collés peut lire « géant » ;
  2. la variation de couleur par tuile (2 m) et la trame dessinent une grille grossière
     au sol qui donne une fausse échelle ;
  3. densité et taille uniformes des arbres (3 variantes à ±15 %) ;
  4. à la bascule (2 km), la tuile fait ~2 px : ce qui se voit est un champ, pas une
     scène ; la taille des sprites dépend du palier, pas de la distance réelle.
  Méthode : comparer à une photo ou à une échelle connue (un humain à côté d'un arbre, une
  hutte), une variable à la fois.
- Mesure du banc sur sa machine : pas encore reçue.

## ISO-3 — les paliers de zoom (revue d'entrée, 2026-11-19)

Demande de l'utilisateur : la vue isométrique commence à 2 km de large et « ne montre pas
assez au global » ; l'essayer jusqu'à 4 ou 8 km ; le décor n'apparaît qu'à 8 px de tuile.

### Lecture du code
- `tile_px` borne la tuile à 2 px au moins ; la cuisson prend **un point par tuile**.
  À 8 km de large sur 1 920 px, une tuile fait ~0,7 px : ~9 millions de tuiles à l'écran.
- Coût mesuré de la cuisson (natif, `iso_preview`, seed 42) : ~14 µs par tuile à 16 px
  (décor compris), ~4,5 µs à 4 px. Extrapolé (à mesurer) : ~40 s natif pour un écran à
  8 km au point par tuile.
- Décor : dessiné sprite par sprite à chaque image, absent sous 8 px (230 000 éléments à
  4 px sur un écran ; un arbre de 10 m y fait 1 à 2 px).

### Proposition
- **Paliers** : sous 2 px de tuile, un point de cuisson pour 2 × 2, 4 × 4… tuiles, de
  sorte qu'un point fasse toujours ~2 à 4 px à l'écran ; le nombre de points par écran
  reste alors à peu près constant (~0,5 million).
- **Décor au loin** (sous 8 px) : cuit dans le sol du bloc — un arbre devient une tache de
  houppier de 1 à 4 px, ombrée, à la place du sprite ; les bosquets et trouées restent
  visibles comme des taches.
- **Entités au loin** : humains et troupeaux en marqueurs de 2 px au moins (sinon
  invisibles sous un pixel).
- **Bascule** vers la vue de dessus au-delà de 8 km.

### Prédictions (écrites avant la mesure)
- Cuisson d'un écran entier, natif : ~2 à 3 s à 8 km avec les paliers (contre ~40 s
  sans) ; progressive comme aujourd'hui, les blocs du centre d'abord.
- Seuil de décision : si un écran à 8 km dépasse 5 s en natif, la bascule reste à 4 km.
- Réfuterait : un coût dominé par autre chose que le nombre de points (l'humidité aux
  coins des blocs, le nombre de blocs).

### Décisions de l'utilisateur (2026-11-19)
- Bascule à **8 km** (sous réserve de la mesure : au-delà de 5 s natif par écran, 4 km).
- Arbres au loin : **taches cuites** dans le sol.
- Humains et troupeaux au loin : **marqueurs de 2 px** au moins.

### Première mesure (natif, `iso_preview`, seed 42, point du peuple, 1 920 × 1 080, forêt)
| tuile | bloc | points/côté | ms/bloc | blocs | écran |
|---|---|---|---|---|---|
| 0,5 px (8 km) | 512 | 128 | 94,7 | 325 | **30,8 s** |
| 1 px (4 km) | 256 | 128 | 47,3 | 342 | 16,2 s |
| 2 px | 128 | 128 | 44,6 | 342 | 15,2 s |
| 4 px | 64 | 64 | 12,2 | 351 | 4,3 s |
| 8 px | 32 | 32 | 4,8 | 334 | 1,6 s |
| 16 px | 16 | 16 | 2,9 | 334 | 1,0 s |
(« blocs » : ceux que l'aperçu cuit, marge comprise ; un vrai écran en demande moins.)

- **Prédiction réfutée** (2-3 s à 8 km) : 30,8 s. Deux causes lues dans les chiffres :
  1. ~2,7 µs par point de cuisson quel que soit le palier ; un point de 2 px de large
     n'a que ~1 px² de surface, d'où ~2 M points par écran ;
  2. à 0,5 px, le décor est tiré **tuile par tuile** (262 000 par bloc) : 95 ms par bloc
     contre 45 à 2 px, à nombre de points égal.
- Correction prévue, une chose à la fois : (a) un point de ~4 px de large (pas 4/tw) ;
  (b) quand un point couvre plusieurs tuiles, le décor se tire **par point** sous forme de
  couvert (fraction du sol sous les houppiers, bosquets compris), en taches de la taille
  du point ; les arbres un par un restent à partir de 4 px de tuile.
- Prédiction après (a) et (b) : 8 km ≈ 3 à 4 s dans l'aperçu (qui cuit trop de blocs),
  ~1,5 s pour un vrai écran ; seuil inchangé (5 s).

### Mesure après correction (même régime)
| tuile | (a) point de 4 px | (a) + (b) couvert par point |
|---|---|---|
| 0,5 px (8 km) | 22,6 s | **3,8 s** |
| 1 px (4 km) | 8,7 s | 4,2 s |
| 2 px | 5,2 s | 3,9 s |
| 4 px | 4,3 s | 4,4 s (inchangé : arbres un par un) |
- Prédiction tenue (3 à 4 s dans l'aperçu, sous le seuil de 5 s) : **bascule à 8 km
  gardée**. Un vrai écran cuit environ deux tiers de ces blocs, progressivement, les plus
  proches du centre d'abord ; en WASM, compter 1,5 à 2 fois le natif (non mesuré).
- Rendu : à 8 km, forêt en taches avec trouées et bosquets lisibles, lacs nets ; à 4 px,
  arbres un par un. Teintes du couvert prises sur celles des sprites (clair et moyen)
  pour éviter un saut de couleur au changement de palier.
- Non vérifié : la cuisson dans le navigateur (images par seconde pendant la cuisson,
  temps pour remplir l'écran) ; le banc `?banc=1` couvre maintenant 0,5 à 32 px.
- Ce que j'ai pu manquer : le couvert au loin suit la capacité du biome, comme les arbres
  de près ; quand la biomasse réelle arrivera (P2), les deux devront la lire ensemble. Le
  décor de 4 px coûte autant qu'avant (4,4 s) : c'est maintenant le palier le plus cher.

### Banc sur la machine de référence (PC de l'utilisateur, 2026-11-19, commit du banc à avancement, avant FON)
| tuile | relief | remplir l'écran (s) | images/s | pire 5 % | ms/bloc | blocs | Mo |
|---|---|---|---|---|---|---|---|
| 0,5 px | ×1 | 2,3 | 62 | 12 | 7,0 | 170 | 24 |
| 1 px | ×1 | 3,6 | 48 | 9 | 6,0 | 466 | 67 |
| 2 px | ×1 | 0,2 | 43 | 7 | 6,0 | 886 | 129 |
| 4 px | ×1 | 0,0 | 59 | 29 | 6,0 | 1 079 | 160 |
| 8 px | ×1 | 7,8 | **10** | 4 | 2,0 | 1 097 | 160 |
| 16 px | ×1 | 1,0 | 33 | 6 | 1,0 | 1 124 | 160 |
| 32 px | ×1 | 0,6 | 59 | 5 | 2,0 | 938 | 160 |
| 8 px | ×4 | 4,2 | 12 | 4 | 2,0 | 952 | 160 |
| 16 px | ×4 | 1,1 | 45 | 6 | 1,0 | 951 | 160 |
- Les paliers cuits (0,5 à 4 px) tiennent 43 à 62 images/s ; le remplissage lointain
  prend 2,3 à 3,6 s (prédit ~1,5 à 2 fois le natif : tenu). 2 et 4 px se remplissent en
  0,0-0,2 s parce que leurs blocs étaient déjà en cache (le banc ne vide pas le cache
  entre paliers ; à corriger si on veut ce chiffre).
- **Seul 8 px passe sous le seuil de 30 images/s** écrit en ISO-0 (16 px juste au-dessus).
  Cause lue dans le code : à 8 et 16 px, le décor était dessiné sprite par sprite à chaque
  image (~80 000 arbres à 8 px) ; 7,8 s de remplissage = la cuisson étranglée par la
  lenteur des images.
- Décision : avant WebGL2, une chose — **cuire le décor jusqu'à 16 px** (sprites à chaque
  image seulement à 32 px), avec une marge en haut et sur les côtés du bloc pour que les
  houppiers ne soient pas coupés. Natif : 4,2 ms/bloc à 8 px, 2,0 à 16 px. Prédiction :
  8 et 16 px au-dessus de 45 images/s sur la machine de référence ; sinon, WebGL2.
- « Pire 5 % » bas partout (4 à 29 images/s) : des à-coups, sans doute la cuisson (8 ms
  par image) et la mini-carte (4 ms) qui s'ajoutent au rendu ; non mesuré séparément.

### Banc après décor cuit jusqu'à 16 px (machine de référence, 2026-11-19, cache vidé entre paliers)
| tuile | relief | remplir l'écran (s) | images/s | pire 5 % | ms/bloc | blocs | Mo |
|---|---|---|---|---|---|---|---|
| 0,5 px | ×1 | 2,1 | 62 | 24 | 7,0 | 170 | 24 |
| 1 px | ×1 | 2,4 | 62 | 31 | 6,0 | 169 | 25 |
| 2 px | ×1 | 3,0 | 59 | 9 | 6,0 | 168 | 26 |
| 4 px | ×1 | 2,0 | 62 | 31 | 6,0 | 167 | 28 |
| 8 px | ×1 | 1,6 | 62 | 27 | 2,0 | 167 | 33 |
| 16 px | ×1 | 1,3 | 62 | 9 | 1,0 | 167 | 43 |
| 32 px | ×1 | 0,5 | 62 | 7 | 1,0 | 66 | 36 |
| 8 px | ×4 | 1,0 | 62 | 6 | 2,0 | 167 | 34 |
| 16 px | ×4 | 0,7 | 62 | 8 | 1,0 | 167 | 45 |
- **Prédiction tenue** (8 et 16 px au-dessus de 45 images/s) : 62 partout, soit la
  cadence de l'écran (plafond de synchronisation) ; 8 px passe de 10 à 62.
- Remplissage de l'écran : 0,5 à 3,0 s à tous les paliers ; mémoire 24 à 45 Mo pour un écran.
- **Décision canvas / WebGL2 (ISO-0) : on reste en canvas 2D** — tous les paliers sont à
  la cadence de l'écran sur la machine de référence. WebGL2 ne se rouvre que si une
  fonction future (lumière, sprites animés nombreux) fait repasser sous 30 images/s.
- Reste : les à-coups (« pire 5 % » de 6 à 31 images/s), surtout aux paliers proches ;
  la cuisson (8 ms par image) et la mini-carte (4 ms) en sont les suspects, non mesurés.

## À-coups (« pire 5 % »), 2026-11-19

Revue d'entrée : l'utilisateur demande de mesurer la part de la cuisson, de la mini-carte
et du rendu **avant** toute correction.

### Lecture du code (avant mesure)
- Pendant les 4 s mesurées par le banc, la file de cuisson est **vide** (la mesure ne
  commence qu'une fois l'écran rempli) et la mini-carte est déjà peinte : dans ce régime,
  ni la cuisson ni la mini-carte ne travaillent. Elles ne peuvent pas expliquer le pire
  5 % du banc ; elles comptent seulement pendant un déplacement.
- Ce qui tourne à chaque image : la simulation (`App::frame` : à la vitesse ×6 par défaut,
  6 ticks par seconde, donc **un tick toutes les ~10 images** à 62 images/s), le rendu
  iso (assemblage des blocs, décor, entités), la mini-carte (dessin du cadre), puis les
  panneaux réécrits en HTML **à chaque image** (lecture, population, clans, Chronique,
  humain, courbe).
- Une image sur dix porte un tick : c'est plus que 5 %, donc le pire 5 % peut être
  entièrement fait des images à tick.

### Prédictions (écrites avant la mesure)
- Régime statique (banc actuel) : **au moins 70 % des images du pire 5 % portent un tick**,
  et la simulation y fait **plus de la moitié** du temps ; cuisson et mini-carte ~0.
- Régime en déplacement (nouveau : la vue glisse d'un écran en 4 s) : la cuisson (≤ 8 ms)
  et la peinture de la mini-carte (≤ 4 ms) s'ajoutent ; le pire 5 % baisse encore, et
  ce sont les images où tick et cuisson tombent ensemble.
- Réfuterait : un pire 5 % sans tick, ou dominé par le temps hors de notre code (le
  navigateur : mise en page des panneaux, ramasse-miettes, composition).
- Seuil de décision : si la simulation fait plus de la moitié du pire 5 %, le remède est
  côté ordonnancement des ticks (à discuter avec l'utilisateur : étaler, ou sortir la
  simulation du fil de l'affichage) ; si le hors-code domine, regarder les panneaux
  réécrits à chaque image.

### Instrumentation
Chaque image est découpée en phases, chronométrées dans le code : simulation (et nombre
de ticks), sol (assemblage des blocs), cuisson, entités (décor, bêtes, humains),
mini-carte, panneaux. L'intervalle entre deux appels de `requestAnimationFrame` donne la
durée de l'image ; ce qui n'est pas dans une phase est « hors code ». Deuxième compteur :
le pire 5 % déjà affiché (horloge prise au début du rendu), qui doit concorder.

### Première mesure (machine de référence, 2026-11-19, commit bf33658, vitesse ×6, an 0)
Moyennes du pire 5 % des images (ms), régime fixe puis en déplacement :
| palier | régime | tick (toutes) | tick (pire 5 %) | pire 5 % : ms | sim | sol | cuisson | entités | mini | panneaux | hors code |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0,5 px | fixe | 11 % | 82 % | 61 | 56 | 0,5 | 0 | 4,6 | 0,3 | 0,3 | −0,6 |
| 0,5 px | glisse | 14 % | 89 % | 98 | 68 | 16 | 6,2 | 2,7 | 0,2 | 0,3 | 4,2 |
| 1 px | fixe | 29 % | 100 % | 183 | 145 | 32 | 0 | 2,8 | 0,5 | 0,2 | 2,6 |
| 2 px | glisse | 19 % | 100 % | 198 | 164 | 17 | 7,8 | 3,2 | 0,3 | 0,3 | 5,1 |
| 8 px | fixe | 14 % | 100 % | 140 | 131 | 4,2 | 0 | 3,9 | 0,6 | 0,6 | −0,9 |
| 16 px | glisse | 19 % | 100 % | 200 | 158 | 26 | 2,2 | 4,0 | 0 | 0,7 | 9,0 |
| 32 px | fixe | 30 % | 67 % | 350 | 162 | 180 | 0 | 3,7 | 0,7 | 0,3 | 3,6 |
(extrait ; les 18 lignes donnent le même tableau : sim 55 à 185 ms, cuisson ≤ 10 ms,
mini-carte ≤ 1 ms, panneaux ≤ 1 ms.)

- **Prédiction tenue** : 67 à 100 % des images du pire 5 % portent un tick (contre 11 à
  35 % de toutes les images), et la simulation y fait 55 à 185 ms, soit de 50 à 95 % de
  l'image. La cuisson (≤ 10 ms, régime en déplacement) et la mini-carte (≤ 1 ms) ne sont
  **pas** la cause. Le « hors code » est petit (−3 à +10 ms) : les phases chronométrées
  couvrent l'image, les deux horloges concordent.
- **Un tick coûte ~100 à 160 ms** en WASM sur la machine de référence ; à ×6 (6 ticks/s),
  la simulation prend en moyenne 4 à 25 ms par image, ce qui fait aussi tomber la
  **médiane** à 20-30 images/s à plusieurs paliers (62 partout au banc précédent : non
  expliqué ; la simulation n'en était pas au même moment).
- **Défaut du banc** (vu par l'utilisateur) : le glissement s'accumulait d'un palier à
  l'autre, la vue a fini en mer dès le 3ᵉ palier ; les colonnes sol, cuisson, entités
  sont donc lues sur de l'eau. La simulation, elle, ne dépend pas de la caméra : la
  conclusion tient. Corrigé (chaque palier revient au point de départ). Le « pire 5 % »
  du tableau des à-coups prenait la borne basse du pire 5 % ; il prend maintenant le
  même centile que l'autre compteur.
- Anomalie à revoir après correction : 32 px fixe, sol 180 ms (sur l'eau).
- **Seuil franchi** (simulation > moitié du pire 5 %) : le remède est l'ordonnancement
  des ticks, à décider avec l'utilisateur. Un tick ne se coupe pas ; la vue
  isométrique n'existe qu'en mode local, où la simulation tourne dans le fil de
  l'affichage. En mode serveur, le client ne simule pas.

### Décision de l'utilisateur (2026-11-19, soir)
- Le mode local n'est qu'un **outil** : tout viendra du serveur. Seul intérêt futur noté
  par l'utilisateur : une **bulle temporelle**, le temps très ralenti pour suivre les
  actions d'un humain pendant que le reste du serveur continue (à reprendre avec LOUPE).
- Voies retenues : **(1) la vue isométrique en mode serveur** (le client ne simule plus,
  les à-coups disparaissent par construction ; l'humidité locale / serveur est à régler
  au passage) et **(3) une demande chiffrée à la session sim** sur le coût d'un tick en
  WASM (100 à 160 ms). Le Web Worker en mode local est écarté.
- Ordre : **ISO-2 d'abord**, puis (1) et (3).

## ISO-2 — personnages (revue d'entrée, 2026-11-19)

### Ce qu'on a pour dessiner (lu dans le code)
- Le protocole serveur (`AgentDot`, `FaunaDot`) porte déjà : sexe, âge, **activité**
  (repos, marche, mange, boit, dort, s'abrite, chasse, cultive, combat), clan ; pour la
  faune : espèce (cerf, aurochs, gazelle, renne, loup, lion des cavernes), rôle
  (troupeau / meute), effectif. La direction se déduit de deux positions successives.
  Tout ce qu'ISO-2 dessine en local le sera donc aussi en mode serveur.
- Aucun vêtement n'est simulé (FRD : les humains sont nus).
- Échelle réelle (1 tuile = 2 m) : un adulte de 1,7 m fait 0,306 × tuile px de haut, soit
  **33 px à 64 px de tuile, 17 à 32, 8 à 16, 4 à 8**, et moins d'un pixel au-delà ; les
  arbres sont déjà à l'échelle réelle (ECH). En dessous, ISO-3 a décidé des marqueurs de
  2 px au moins. Le plan IHM disait 16 × 24 px : c'est l'échelle réelle à ~46 px de tuile.
- Aujourd'hui : un rectangle de deux couleurs par humain ; 1 à 6 rectangles par troupeau.

### Décisions de l'utilisateur (2026-11-19)
- **Échelle réelle** tant qu'un humain fait au moins ~8 px de haut ; en dessous, un
  marqueur simple (2-4 px) lisible par sa couleur.
- Le sprite montre **l'activité** (pose), **l'âge** (enfant, adulte, ancien), **le sexe**,
  **la direction** (4 directions iso) et **le clan** (une touche de couleur).
- **Corps sans vêtement**, stylisé (peau, cheveux) : on n'affiche que ce que la
  simulation produit.
- Faune : **une bête par tête simulée, plafonnée (~30)**, placées par hachage autour du
  centre ; sprite par espèce à l'échelle réelle.
- Maquette : planche de sprites générée par le code (PNG), validée avant intégration.

### Réalisation (2026-11-19)
- `figures.rs` : squelettes en mètres tramés en capsules, liseré sombre, ombre au sol.
  Humains : 9 poses (repos, marche ×4, chasse ×4, manger, boire, cultiver ×2, s'abriter,
  dormir, combattre ×2), 4 directions, taille selon l'âge (courbe à la louche), ancien
  voûté aux cheveux gris, silhouette selon le sexe, bande de peinture à la couleur du
  clan (la teinte de son halo en vue de dessus). Bêtes de profil : 6 espèces à leur
  hauteur au garrot (cerf 1,2 m, aurochs 1,7, gazelle 0,8, renne 1,1, loup 0,8, lion des
  cavernes 1,2), debout, broutant, en marche ×4, au galop ×4.
- Vue : une bête par tête jusqu'à 30, rayon du troupeau ∝ √n ; **les meutes sont
  maintenant dessinées** (elles manquaient en isométrique) ; orientation tirée du
  déplacement, gardée à l'arrêt ; animation à la cadence de l'affichage, décalée par
  figure ; sous 16 px de tuile, marqueurs (corps à la couleur du clan).
- Tests : un adulte debout mesure sa taille réelle (±4 px à 64 px de tuile), toutes les
  poses et espèces sont peintes, un aurochs dépasse 1,6 fois un loup.
- Maquettes : `out/iso2_planche.png`, `out/iso_42_32_x1.png` (servies sous
  `/maquettes/` par le serveur de test).
- Choix de dessin, non simulés : tailles adultes 1,64 / 1,54 m (ordre de grandeur des
  chasseurs-cueilleurs, non sourcé) ; bois sur un cerf sur trois (par hachage) ; une
  bête sur trois broute à l'arrêt ; le galop lit `HerdState::Fleeing`, que le protocole
  ne transmet pas encore (en mode serveur : à demander, ou déduire de la vitesse).
- Ce que j'ai pu manquer : un nourrisson est dessiné **debout** (0,5 m) alors qu'il
  serait porté ; le dormeur est toujours couché de gauche à droite à l'écran, quelle
  que soit sa direction ; le coût de 30 bêtes par troupeau n'est pas mesuré dans le
  navigateur (le banc `?banc=1` le couvre).

### Retour de l'utilisateur et suites (2026-11-19)
- Sprites jugés suffisants « pour l'instant », bien qu'homme et femme se distinguent mal.
- Poses manger, boire, cultiver jugées illisibles : refaites (accroupi une main au sol
  et l'autre à la bouche ; à genoux penché vers l'eau ; penché les mains au sol).
- Nourrisson (moins d'un an, mère vivante) : **porté sur le dos de sa mère**, pas dessiné
  à part (décision de l'utilisateur).
- « Le banc n'a pas marché » chez l'utilisateur : ici, dans un Chromium sans fenêtre
  (`~/outils`), il va au bout sur la terre ferme (commit dd5bbf4, 8 images/s
  sur cette machine lente, sim 140 à 660 ms dans le pire 5 %). Cause chez l'utilisateur
  à préciser. Défaut vu : sous 20 images mesurées, la ligne d'à-coups est omise.

### Banc de la machine de référence avec les sprites (2026-11-19, commit 1990c1e, écran ~2000 px, an 0)
- Le banc attendait sans fin : sur un écran de 2000 px, le palier 0,5 px fait plus de
  8 km de large et reste en vue de dessus, où le banc ne tournait pas (il remettait aussi
  le zoom à chaque image). Corrigé : le banc tourne à chaque image, un palier trop large
  est noté et sauté.
- Résultat, sur la terre ferme et avec les sprites (pire 5 %, ms) :
  | palier | régime | images/s | tick (pire 5 %) | sim | sol | cuisson | entités | mini | panneaux |
  |---|---|---|---|---|---|---|---|---|---|
  | 1 px | glisse | 18 | 100 % | 112 | 23 | 10,5 | 3,5 | 0,2 | 0,8 |
  | 4 px | fixe | 48 | 100 % | 152 | 10 | 0 | 4,5 | 0,8 | 0,5 |
  | 16 px | glisse | 36 | 100 % | 203 | 13 | 2,3 | 4,8 | 0,5 | 1,2 |
  | 32 px | fixe | 48 | 100 % | 229 | 7,6 | 0 | 6,2 | 0 | 0,6 |
  | 8 px ×4 | fixe | 14 | 100 % | 96 | 58 | 0 | 4,0 | 0,3 | 0,7 |
  (16 lignes en tout ; même lecture partout.)
- **Diagnostic confirmé sur la terre ferme** : 83 à 100 % des pires images portent un tick ;
  la simulation y fait 81 à 229 ms. Cuisson ≤ 11 ms (en déplacement), mini-carte ≤ 1 ms,
  panneaux ≤ 1,2 ms. **Les sprites coûtent 3 à 9 ms** (entités), y compris 30 bêtes par
  troupeau.
- L'anomalie « sol 180 ms à 32 px » du premier banc venait de l'eau : 7,6 ms ici.
- Reste à regarder : **sol 39 à 58 ms à 8 px ×4** (relief exagéré), seul palier où
  l'affichage seul fait tomber la médiane (14 images/s) ; non instruit.
- **ISO-2 clos.** Suites : la vue isométrique en mode serveur, la demande chiffrée à la
  session sim (coût d'un tick en WASM : 80 à 230 ms sur la machine de référence).

## ISO-S — l'isométrique en mode serveur (revue d'entrée, 2026-11-19, nuit)

### Ce qui existe (lu dans le code)
- `iso_view.rs` est écrit comme des méthodes de `App` (mode local) : il lit `self.sim`
  (troupeaux, meutes, humains, parenté, état de fuite), `prev_pos`, `render_alpha`, la
  caméra. `live.rs` (mode serveur) n'a que la vue de dessus et ses propres gestes
  (glisser, pincer, clic, suivre). Travail : sortir de `App` une **scène neutre** (liste de
  figures : position avant / après, sexe, âge, activité, clan ; troupeau : espèce, effectif)
  que les deux modes remplissent, et une vue isométrique qui ne lit qu'elle, la caméra, le
  `WorldGen` et la grille d'humidité.
- **Cadence** : le serveur publie 5 instantanés par seconde, quelle que soit sa cadence de
  ticks (1 tick/s sur le serveur de test, 20 visés en production, 7,7 tenus). `live.rs`
  remplace la position « avant » à **chaque** instantané : à 1 tick/s, un humain glisse
  pendant 200 ms puis reste figé 800 ms. Correction prévue : n'avancer l'interpolation
  qu'au changement de tick (l'instantané porte `status.tick`), sur la durée mesurée entre
  deux ticks.
- **Vitesse** : un marcheur fait 4 km par tick (`WALK_TILES_PER_TICK`). La vue isométrique
  fait au plus 8 km de large : à 1 tick/s, il la traverse en deux secondes ; à 20, en une
  image. De près, on ne verra bien que ceux qui s'arrêtent (repos, repas, sommeil). C'est
  le sujet de la bulle temporelle (LOUPE), pas de ce chantier. « Suivre » impose 12 km de
  large (`FOLLOW_MIN_KM`) : il repasse en vue de dessus.
- **Le fil n'apporte pas** (à demander à la sim, P8 de `PROTOCOLE.md`) : l'état de fuite
  d'un troupeau (galop) ; la mère d'un nourrisson (porté sur le dos). Sans eux : les bêtes
  marchent quand le troupeau bouge, jamais au galop.
- Constructions (huttes, feux), autels, météo : la vue de dessus du mode serveur les
  dessine ; l'isométrique locale ne les dessine pas.
- Mini-carte : le serveur n'envoie que la fenêtre regardée (+25 %) ; la mini-carte couvre
  8 fois la vue : les humains hors fenêtre n'y figurent pas (les foyers des clans, si :
  `ClanSummary::home_x/y`, pour tout le monde).

### Décisions de l'utilisateur (2026-11-19, nuit)
- Nourrisson en mode serveur : **rien** (ni dessiné, ni porté) tant que le fil n'a pas la
  mère (P8).
- Isométrique **par défaut** sous 8 km en mode serveur (mini-carte comprise) ; `?iso=0`
  garde la vue de dessus seule.
- Constructions et autels : **sprites dès maintenant**, à l'échelle réelle, planche à
  valider avant intégration.
- Demande sur le coût d'un tick : **le serveur d'abord** (cible 50 ms natif, 20 ticks/s),
  le WASM en second.

### Réalisation (2026-11-19, nuit, commits 6f6cf48, 35d42bc)
- `iso_view.rs` dessine une **scène neutre** (`Scene` : figures avec position avant /
  après, constructions, humain choisi) et une caméra (`Cam`) ; le mode local la remplit
  depuis sa simulation, `live.rs` depuis l'instantané. Mini-carte, glisser, pincer,
  molette et clic en coordonnées isométriques dans les deux modes ; touche R.
- **Mode serveur** : isométrique par défaut sous 8 km ; `?iso=0` pour la vue de dessus
  seule ; `?mesures=1` montre la ligne de mesures (cachée aux visiteurs). La fenêtre
  demandée au serveur couvre la boîte du losange au sol.
- **Interpolation par tick** (`TickClock`, testée : rouge avec l'ancienne règle) : le
  trajet d'un tick au suivant dure l'intervalle mesuré entre deux changements de tick.
- **Constructions** (`buildings.rs`, planche `out/isos_batiments.png`, servie sous
  `/maquettes/`) : hutte 4 m × 2,2 m, hutte du chef 6 m × 3 m à la bande du clan,
  grenier sur pilotis 3 m, palissade de 8 m, autel en cairn de 1,3 m ; abandonnées :
  grisées et trouées. Choix de dessin, non simulés : dimensions, et un écart de
  quelques tuiles par type (un clan bâtit tout au même endroit). **Planche à valider
  par l'utilisateur** ; elle est déjà branchée (retouche facile).
- Vérifié dans le Chromium sans fenêtre (`~/outils`) contre le serveur de test (8090) :
  sol, décor, figures, mini-carte en mode serveur ; mode local inchangé à l'œil. Cette
  machine : 11 à 18 images/s en mode serveur (ce ne sont pas les chiffres de la machine
  de référence).
- Ce que j'ai pu manquer : de près, un marcheur traverse la vue en une à deux secondes à
  1 tick/s (4 km par tick) et en une image à 20 : on ne voit bien que ceux qui
  s'arrêtent (LOUPE) ; « Suivre » repasse en vue de dessus (12 km imposés) ; feux et
  météo ne sont pas dessinés en isométrique ; un humain qui entre dans la fenêtre
  apparaît sans trajet ; le clic ne choisit que parmi les figures de la dernière image.

### Feu et météo en sprites (2026-11-19, nuit, demande de l'utilisateur ; planche des constructions validée)
- `meteo.rs` : flammes (1,2 / 1,8 / 2,6 m, trois images), fumée en boules translucides ;
  flammes posées sur une grille fixe dans le monde, au pas en puissance de deux (le test
  « fixes quand le feu s'étend » a été rouge avec un pas proportionnel au rayon), plus
  serrées sur le front qu'au cœur (test : densité ≥ 2,5 fois). Planche
  `out/isos_feu.png` (servie sous `/maquettes/`).
- Dans la vue : sol noirci sous l'incendie, végétation retirée au cœur (dessin), flammes
  triées avec le reste, fumée qui monte à ~35 m et dérive. Pluie : voile sombre et
  gouttes obliques animées sur l'ellipse de la cellule (vitesse réelle ~7 m/s, au moins
  150 px/s). Sécheresse : un voile ocre seulement (rien ne tombe). **Décision de l'utilisateur
  (2026-11-19, nuit) : on reste ainsi tant que la météo de la simulation n'est pas plus
  développée.**
- Essai sans attendre le monde : `?iso=1&essai_meteo=1` (incendie et pluie) ou `=2`
  (incendie et sécheresse), mode local, **dessin seulement** (rien n'entre dans la
  simulation). Vérifié en capture à 8 et 32 px.
- Limites : sous 16 px, le décor est cuit dans les blocs et reste dessiné au cœur du feu ;
  en mode serveur, une cellule n'arrive que si son centre est dans la fenêtre (P8).

### P8 branché (2026-11-19, nuit, après les commits sim 3fb9c76, bf6e1ac, 5a70f78)
- Mode serveur : un troupeau qui fuit galope ; un nourrisson dont la mère est dans
  l'instantané n'est pas dessiné, elle le porte ; si elle n'y est pas, il est dessiné
  (comme en local quand la mère est morte). Test `la_mere_porte_son_nourrisson_et_le_troupeau_fuit`
  (rouge sans le champ `fleeing`). Les cellules météo touchant la fenêtre arrivent
  désormais (filtre côté serveur).
- Client et serveur de test reconstruits ensemble ; serveur 8090 relancé (monde neuf).
- Noté : `PROTOCOL_VERSION` est resté à 1 alors que le format a changé ; un onglet ancien
  face au nouveau serveur affiche « message illisible » au lieu du message de version.

## ISO-4 — la lumière (revue d'entrée, 2026-11-20 ; choisie par l'utilisateur avant TEC)

### Ce qui existe (lu dans le code)
- La simulation calcule la hauteur du soleil : `climate::sun_elevation_deg(latitude, temps)`
  (déclinaison saisonnière, heure solaire, latitude du monde à `y`) et la lumière pour
  l'œil `climate::daylight` (0 sous −6°, 1 au-dessus de +6°), utilisée par la vue des
  humains (`sight`, `NIGHT_SIGHT`). Fonctions pures : le client peut les appeler avec le
  `WorldGen` qu'il a déjà (`Climate::new(latitude, seed)`), sans rien demander au fil. Le
  tick est l'heure : entre deux ticks, la vue interpolerait la hauteur du soleil.
- Pas de neige simulée (NEI à venir), pas de lune (« viendra plus tard » dans le code),
  pas de feu de camp comme entité (le feu connu ne chauffe pas encore, FRD) ; les
  incendies existent. La biomasse saisonnière n'est pas sur le fil (P2).
- La vue est en plein jour à toute heure ; les humains dorment la nuit (activité
  `Sleeping`).

### Proposition de réalisation
- Une passe de lumière sur l'image isométrique entière (multiplication d'une teinte :
  jour neutre, aube et crépuscule orangés, nuit bleu sombre), réglée par la hauteur du
  soleil au centre de la vue ; les flammes d'incendie éclairent autour d'elles la nuit.
- Le coût attendu est d'un remplissage d'écran par image (< 1 ms) ; mesuré au banc.

### Décisions de l'utilisateur (2026-11-20)
- Nuit **sombre mais lisible** (~un quart de la luminosité du jour) ; saisons : **seulement
  la lumière** (feuillage et neige attendent la simulation : P2, NEI) ; mini-carte
  **toujours claire**.

### Réalisation (2026-11-20)
- `lumiere.rs` : la hauteur du soleil vient de la simulation (`climate::sun_elevation_deg`
  à la latitude de la caméra, `Climate::new(latitude du worldgen)`), interpolée entre deux
  heures ; une teinte multipliée sur l'image (plein jour neutre, doré, orangé rasant, rose
  au coucher, bleu nuit à 27 % de luminance). Tests : neutre à midi, nuit entre 20 et
  35 %, luminance croissante avec le soleil, nuit à minuit et jour à midi au point du
  peuple, durée de nuit différente entre deux saisons.
- La nuit, les incendies répandent une lueur orangée et leurs flammes gardent leur éclat
  (reposées après la teinte).
- La date de la barre du mode serveur suit l'instantané : relue de `/api/status` toutes
  les 5 s, elle retardait de 5 heures de jeu à 1 tick/s (100 à 20) et ne concordait pas
  avec la lumière (vu en capture : « 13 h » affiché sur une vue de nuit ; la vue était
  juste, la sonde le confirme : jour 45 à 47,2° de latitude, soleil à 26° à 13 h et sous
  −6° de 17 h à 6 h).
- Vérifié en captures au fil d'une journée du serveur de test (1 tick/s) et la nuit avec
  `?essai_meteo=2`. Coût de la passe non isolé au banc (un remplissage d'écran, et 14
  ellipses par incendie la nuit) ; « rendu » du même ordre qu'avant sur cette machine.
- Ce que j'ai pu manquer : la lumière est celle du centre de la vue (8 km au plus : la
  latitude n'y change pas) ; pas de lune, pas d'ombres portées qui tourneraient avec le
  soleil ; la teinte s'applique aussi aux voiles de pluie et de sécheresse.

## Validation de l'utilisateur (2026-11-20)
- ISO-3 (paliers jusqu'à 8 km) et ISO-S (isométrique en mode serveur, constructions,
  feu et météo) essayés sans retour : validés.
