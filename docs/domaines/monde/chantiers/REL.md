# REL — le relief du globe

Ouvert le 2026-12-18 (décision de l'utilisateur, `../CONTEXTE.md` : « le relief d'abord », J2-b2 suspendu). L'autre
moitié de J2-b (`J2.md`, CADRAGE-COMPILE B.4 et I.3 : « un générateur à plusieurs échelles, avec des formes de relief
réelles, mesuré contre des cartes réelles (distribution des pentes, taille des taches de forêt) »).

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : J2 (le globe), critère des formes de relief réelles ; la reprise de J2-b2, dont la mosaïque naîtra de
  l'exposition des versants et des ravins.
- **Ouvert le** : 2026-12-18
- **Échéance** : 2026-12-23
- **Critère de fin** : la distribution des pentes de la Terre sourcée (par classe de relief, à une base donnée) ; la
  distribution du globe mesurée au témoin et après, sur 4 seeds, aux mêmes bases ; le relief du globe dans l'ordre de
  grandeur de la Terre, par un mécanisme dont les entrées sont sourcées (jamais réglées sur la pente visée) ; test
  rouge vu qui vise la pente ; les voisins mesurés (pluie au vent, biomes, terres, coût) ; plan au bit près ; cartes
  des 4 seeds montrées à l'utilisateur.
- **Chaîne** : J2 → J2-b → REL
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : 9f555c6 (2026-12-18, ouverture)
- **Dérogations** : (aucune)

## Lire (code à `8c93227`)

- **Le code** (`altitude.rs`) : élévation = continentalité (350 km en rayons sur le globe, J2-b1) + relief × (0,1 + 0,5
  × montagnes), écrêtée à [−1, 1] ; 1 d'élévation = 4 000 m (`TemperatureConfig::max_elevation_m`). Le relief est un
  bruit fractal de 10 octaves, de 150 km à ≈ 0,3 km, **gain 0,5 et lacunarité 2** : chaque octave a la même pente
  (amplitude et longueur d'onde divisées ensemble par deux), et la somme est normalisée dans [−1, 1]. L'amplitude
  totale du relief en montagne est donc ≈ ± 2 400 m sur 150 km, et la pente ne dépend pas de la base.
- **Mesuré** (`J2-b2.md`, `globe_taches pentes`, 4 seeds) : pente médiane 0,8-1,0° en plaine, 1,4-1,8° en montagne,
  p99 au plus 4,4°, **aucune pente au-dessus de 5°** ; la même à 100 m et à 1 km.
- **Référence** : à sourcer (sourceur lancé le 2026-12-18) : la distribution des pentes des terres de la Terre à une
  base connue (90 m, 1 km), par classe de relief ; les pentes seuils des versants de montagne ; le spectre du relief
  (exposant de Hurst) qui dit comment la pente change avec la base.
- **Classement** : modèle, forme fausse par construction (porte B de la règle 11) ; l'amont de tout ce qui lit le
  relief (pluie au vent, OMB, température, hydrologie, biomes).

## Questions de modèle à trancher en lisant les sources

- **L'échelle** : sur le globe, les longueurs du climat suivent l'équivalence de SEC (× R / R_Terre) ; la pente est une
  grandeur locale (gravité, résistance des roches), qui ne se met pas à l'échelle. Les chaînes de montagnes (largeur,
  hauteur) sont entre les deux.
- **La forme** : un bruit fractal ne fait ni vallées ni crêtes ; les pentes réelles viennent de l'érosion (versants
  près de leur pente seuil, fonds de vallée plats).
