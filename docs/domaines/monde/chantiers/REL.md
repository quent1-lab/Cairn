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
- **Référence** : les sources publiées ne donnent pas la distribution des pentes (sourceur, 2026-12-18 : Geomorpho90m,
  HWSD, Meybeck 2001 sans chiffre utilisable ; `../SOURCES.md`). **Mesurée ici sur la Terre** (ci-dessous).
- **Classement** : modèle, forme fausse par construction (porte B de la règle 11) ; l'amont de tout ce qui lit le
  relief (pluie au vent, OMB, température, hydrologie, biomes).

## Questions de modèle à trancher en lisant les sources

- **L'échelle** : sur le globe, les longueurs du climat suivent l'équivalence de SEC (× R / R_Terre) ; la pente est une
  grandeur locale (gravité, résistance des roches), qui ne se met pas à l'échelle. Les chaînes de montagnes (largeur,
  hauteur) sont entre les deux.
- **La forme** : un bruit fractal ne fait ni vallées ni crêtes ; les pentes réelles viennent de l'érosion (versants
  près de leur pente seuil, fonds de vallée plats).

## Les pentes de la Terre et du globe (2026-12-18)

**Terre** : `scripts/rel/terre.py` (sortie `out/rel/terre.txt`), Copernicus DEM GLO-90 (≈ 90 m), 150 tuiles de 1° de
terre tirées uniformément en (latitude, longitude) entre 60° S et 60° N, graine 1 (466 tirages : 32 % de terre), un
pixel sur 50 gardé, pondéré par l'aire. **Globe** : `globe_taches pentes` à `462f1b8` (sortie `out/rel/globe_temoin.csv`),
grille de 6 × 400 × 400 points, 4 seeds (42, 7, 1337, 2024). Même définition : pente = arc tangente du gradient, base
= distance entre les deux points de la différence ; classes de l'altitude du point.

| base 900 m | Terre | globe (4 seeds) |
|---|---|---|
| médiane, toutes terres | 1,11° | 0,91-1,05° |
| p90 / p99 | 10,8° / 29,1° | 1,75-2,02° / 2,6-3,2° |
| part > 5° / > 15° / > 30° | 20,5 % / 6,1 % / 0,9 % | 0 / 0 / 0 % |
| plaines < 300 m : médiane (p90) | 0,58° (3,7°) | 0,82-0,94° (1,5-1,7°) |
| montagnes > 1 000 m : médiane (p90) | 3,45° (19,7°) | 1,36-1,68° (2,5-2,9°) |

| base 90 m | Terre | globe |
|---|---|---|
| médiane / p90 / p99 | 2,19° / 19,6° / 38,9° | 0,98-1,12° / 1,9-2,25° / 3,0-3,6° |
| part > 5° / > 15° / > 30° | 32,8 % / 14,3 % / 3,7 % | 0 / 0 / 0 % |
| montagnes : médiane (p90) | 5,76° (29,9°) | 1,49-1,86° (2,9-3,3°) |
| rapport des médianes 90 m / 900 m | 1,97 (plaines 2,3, montagnes 1,7) | 1,07-1,10 |

- Parts des classes d'altitude : Terre 33 / 43 / 24 % (plaines, collines, montagnes) ; globe 28-49 / 46-55 / 5-17 %.
- **Lecture** : la médiane du globe est dans l'ordre de grandeur de la Terre, ce n'est pas un relief « trop plat
  partout » ; c'est un relief **sans queue** : la Terre mêle des terres très plates et des terres raides (un cinquième
  au-dessus de 5° à 900 m), le globe ondule doucement partout. Deux écarts :
  - **D1, le contraste** : là où il y a du relief, la pente est 5 à 10 fois trop faible (p90 des montagnes 20° contre
    3°) ; les plaines sont un peu trop rugueuses (médiane 0,8-0,9° contre 0,58°). Le masque des montagnes du code
    (0,1 + 0,5 × montagnes, rapport 6, tiré de la continentalité) ne fait pas ce contraste.
  - **D2, l'échelle** : la pente de la Terre double de 900 m à 90 m ; celle du globe ne bouge pas (gain 0,5 : exposant
    de Hurst 1 par construction ; la Terre ≈ 0,7, lu sur le rapport des médianes : 10^(H−1) = 1/1,97).
- **Ce que j'ai pu manquer** : Copernicus est un **modèle de surface** (canopée et bâti compris) : les lisières de
  forêt (20-30 m de haut) font des pentes fausses à 90 m, surtout en plaine ; la base de 900 m et la médiane en
  souffrent moins. Les inlandsis et les terres au-delà de 60° sont exclus. 150 tuiles : l'erreur d'échantillonnage des
  percentiles n'est pas mesurée (une seconde graine la donnerait).
