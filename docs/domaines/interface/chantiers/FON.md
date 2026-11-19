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
