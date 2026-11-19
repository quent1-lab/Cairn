# FON — biomes fondus et cohérents entre les zooms

Retour de l'utilisateur (2026-11-19, après ISO-3) : « les biomes ne sont pas très bien
fondus » ; en vue de dessus comme en isométrique, les passages forêt, prairie, plage,
désert sont trop brusques ; en isométrique, pas de différence entre eau profonde et
proche ; « des fois une zone plaine, en zoomant une zone désert, puis en zoomant mi les
deux ». Décision de l'utilisateur : fondre le **dessin** d'abord (le monde simulé garde
ses frontières nettes).

## 1. Le biome changeait avec le zoom (défaut, corrigé)
- Cause lue dans le code : chaque vue interpolait l'humidité à sa façon — l'isométrique
  entre les coins de ses blocs (16 à 1 024 tuiles selon le palier), la vue de dessus sur
  son maillage (8 nœuds de rendu), la mini-carte sur 7 × 7 nœuds, la simulation par chunk
  de 64 tuiles. Près d'un seuil, une même tuile changeait de biome d'un zoom à l'autre.
- Mesure annexe (`examples/humidite_cout.rs`, seed 42, 400 points sur 100 × 100 km autour
  du peuple) : une humidité complète coûte 0,32 ms, la « rapide » du mode local 0,036 ms ;
  **les deux configurations donnent un biome différent en 41,5 % des points** (écart
  d'humidité jusqu'à 0,44). Le mode local (`build_sim`) tourne en humidité rapide d'un
  bout à l'autre (simulation et vues) : pas d'incohérence dans l'onglet, mais son monde
  n'est pas celui du serveur. À signaler, pas corrigé ici.
- Correction : `humid.rs`, une grille d'humidité unique, fixe dans le monde, en cache,
  au pas de 64 tuiles (les coins des chunks de la simulation) ; la vue de dessus prend un
  multiple de 64 au-delà de 2 500 nœuds par écran (au loin seulement : à la bascule de
  8 km, c'est encore 64). Test : au pas de 64, le biome tiré est celui des tuiles de la
  simulation (400 tuiles, `World`). Pas de test rouge avant correctif pour l'isométrique
  (l'humidité y était une fermeture interne) : l'invariance au zoom tient par
  construction (mêmes nœuds à tous les paliers).
- Coût : au loin, la cuisson lit plus de nœuds (natif, humidité complète : 31 ms par bloc
  à 0,5 px contre 12) ; en humidité rapide (mode local), ~9 fois moins.

## 2. L'eau selon sa profondeur (fait)
- `iso::water_color` : de clair (bord) à sombre (large) sur ~30 m, sans palier ; test
  « l'eau s'assombrit avec la profondeur ». Les lacs près du peuple sont peu profonds
  (dégradé discret) : c'est le worldgen.

## 3. Les frontières en bande de transition (fait)
- `palette::display_biome` : le climat est décalé d'un bruit fixe dans le monde (mailles
  ~100 m et ~16 m) de ±1,5 °C et ±0,03 d'humidité avant le classement ; près d'un seuil,
  les biomes s'entremêlent en dents irrégulières, la densité d'arbres suit ; loin, rien
  ne change. Côte non touchée. Test rouge d'abord (1 changement sur un transect
  synthétique : frontière nette), vert après (≥ 3 changements, extrémités inchangées).
- Lu sur les captures (`iso_preview`, seed 42, frontière forêt / prairie à 75 km au
  nord-est du peuple) : à 4 px, mosaïque de bosquets et de clairières ; à 1 px, la
  transition s'étale sur plusieurs kilomètres. Corrigé au passage : des stries
  diagonales dans le couvert lointain (hachage mal mélangé sur des multiples du pas).
- **Dessin seulement** : près d'une frontière, le biome dessiné peut différer de celui de
  la simulation (nourriture, couvert). Les écotones réels dans le monde restent une
  demande possible à la session sim (non faite, décision de l'utilisateur).

## Ce que j'ai pu manquer
- La bande dépend de la pente du climat : là où l'humidité varie lentement, ±0,03 donne
  une bande large (plusieurs km) ; près d'une montagne, étroite. Non mesuré.
- Plage et désert : la rive reste une demi-tuile de sable ; le désert n'a pas été regardé
  en capture (aucun près du peuple).

## Retour de l'utilisateur (2026-11-19, captures)
- Humidité du mode local (rapide ≠ serveur) : **notée pour plus tard**. L'utilisateur
  relève des « artefacts bizarres » de l'humidité : sur ses captures, de longues bandes
  droites en diagonale entre steppe et prairie (vue de dessus et isométrique lointaine),
  qui ressemblent aux stries d'advection que le worldgen décrit lui-même (trajets au vent,
  `HumidityConfig::lateral_samples`, mis à 0 en mode local). À instruire avec la session
  sim quand on reprendra : est-ce la configuration rapide (sans diffusion latérale) ?

## FON-2 — l'humidité du mode local (2026-11-19, nuit, demandé avec ISO-S)
- Constat : `build_sim` (mode local) génère son monde en humidité « rapide »
  (`steps: 32, lateral_samples: 0`), le serveur en configuration par défaut (64 pas,
  diffusion latérale). Même seed, deux mondes : 41,5 % des points changent de biome
  (§1) ; vu sur capture, le foyer local est une prairie arborée, celui du serveur une
  forêt (ISO-S, 2026-11-19).
- **Hypothèse** : les longues bandes droites en diagonale vues par l'utilisateur sont
  les stries d'advection du trajet unique (`lateral_samples: 0`).
- **Prédiction, écrite avant** : sur la même zone (seed 42, 80 et 300 km de large,
  couches biome et humidité), la configuration rapide montre des bandes droites
  parallèles au vent ; la configuration du serveur ne les montre pas, ou nettement
  atténuées. **Réfutation** : les mêmes bandes en configuration serveur → défaut du
  worldgen, à demander à la session sim.
- Décision prévue si tenue : le mode local prend la configuration du serveur (un seul
  monde par seed) ; coût à mesurer sur la génération des chunks du mode local.

### Mesure (2026-11-19, nuit, natif sur cette machine, `examples/stries.rs`, `cout_local.rs`)
- **Prédiction tenue.** Rugosité de l'humidité sur 80 × 80 km au pas de 1 km autour du
  point de départ (écart entre voisins, moyenne / 99ᵉ centile / max) :
  | seed | rapide | serveur |
  |---|---|---|
  | 42 | 0,0152 / 0,146 / 0,261 | 0,0042 / 0,024 / 0,051 |
  | 7 | 0,0031 / 0,011 / 0,017 | 0,0024 / 0,008 / 0,013 |
  | 1234, 99 | point en mer (0) | point en mer (0) |
  Les arêtes (99ᵉ centile) sont 6 fois plus fortes en rapide sur la 42, 1,35 fois sur la
  7. Sur les cartes (`out/client_humidity_{80,300}_{rapide,serveur}.png`), la rapide
  montre des bandes diagonales parallèles au vent et une arête droite ; la serveur est
  lisse. Les biomes des deux configurations n'ont presque rien en commun à 300 km.
- **Correction** : `build_sim` (et `client_render`) prennent la configuration du serveur.
  Le mode local et le serveur ont désormais le même monde pour une seed (foyer de la 42 :
  (750 000, 1 050 000), celui du serveur).
- **Coût** (seed 42, 40 humains, ms par tick, natif) :
  | ticks | rapide | serveur | humidités calculées par tick (serveur) |
  |---|---|---|---|
  | 0-47 | 49 | 235 | 495 |
  | 48-95 | 56 | 106 | 205 |
  | 96-143 | 59 | 169 | 107 |
  | 240-287 | 56 | 65 | 25 |
  Une humidité complète coûte ~0,32 ms (§1) : au départ, les ~500 coins de chunks neufs
  par tick font ~160 ms à eux seuls ; le surcoût fond quand le pays autour est vu
  (~10 jours de jeu). Le reste de l'écart (fenêtre 96-143) tient au monde lui-même
  (forêt contre prairie). Accepté : le mode local n'est qu'un outil (décision du
  2026-11-19, soir). Transmis à la session sim avec P9.
- Ce que j'ai pu manquer : la rugosité n'est mesurée qu'à 1 km ; les bandes vues par
  l'utilisateur en isométrique lointaine passent par la grille de la vue (pas de 64
  tuiles) et le bruit de frontière (§3), non remesurés avec la nouvelle configuration.
