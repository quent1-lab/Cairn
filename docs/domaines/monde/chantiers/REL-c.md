# REL-c — l'échelle verticale du globe

Ouvert le 2026-12-18 (décision de l'utilisateur : « on reprend REL-c »). Né de la contre-lecture de REL (`REL.md`,
débat point 1) : les plaines du globe sont deux fois trop rugueuses (pente médiane 1,21-1,30° à 900 m contre 0,58° sur
la Terre), et la continentalité seule leur en donne déjà 0,80-0,86°.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : J2 (le globe), critère des formes de relief réelles ; la décision de l'utilisateur du 2026-12-18
  (`../CONTEXTE.md`) : les hauteurs ramenées avec les longueurs, « tout doit être cohérent ».
- **Ouvert le** : 2026-12-18
- **Échéance** : 2026-12-22
- **Critère de fin** : les hauteurs qui vont avec une longueur ramenée (continents, profondeur de la mer) ramenées
  dans le code ; l'hypsométrie et les pentes des plaines du globe mesurées au témoin et après (4 seeds) contre la Terre
  ramenée ; le spectre du relief réajusté (E[A²] normalisé) ; test rouge vu qui vise la pente des plaines ; voisins
  mesurés (terres, côtes, mers intérieures, biomes, températures) ; plan au bit près ; cartes des 4 seeds montrées.
- **Chaîne** : J2 → J2-b → REL-c
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : (2026-12-18, point de cap d'ouverture : continuer ; commit qui l'enregistre)
- **Dérogations** : aucune. 2026-12-18, point de cap d'ouverture (après la sonde 1) : **continuer**, échéance 22/12,
  profondeur 1 ; **les chaînes gardent leur hauteur réelle** (seules la marche continent-mer et la profondeur de la mer
  sont ramenées) ; **la côte reste tracée par les continents** (le relief s'atténue près de la mer, les basses terres
  lisses) (décisions de l'utilisateur).

## Lire (code à `bf169a9`)

- **L'altitude** (`altitude.rs`, `elevation_at`) : e = c + r × amp, écrêtée à [−1, 1], **1 = 4 000 m**
  (`TemperatureConfig::max_elevation_m`, qui donne aussi le refroidissement de 6,5 °C/km). c = continentalité − 0,1
  (3 octaves, 350 km en rayons sur le globe : J2-b1) ; r = le relief (12 octaves de 150 km à 73 m, spectre de REL-a2) ;
  amp = (0,1 + 0,5 × smoothstep(0, 0,4, c)) × A (zones de REL-b). La mer est e ≤ 0.
- **Ce qui est ramené** (× R / R_Terre = 305,6 / 6 371 = 0,048) : la longueur des continents (350 km ≈ 7 300 km sur la
  Terre), celle des zones de rugosité (28 km ≈ 580 km), la pluie de base (SEC). **Ce qui ne l'est pas** : la hauteur
  des continents et de la mer (c × 4 000 m), les octaves de 150 et 75 km du relief (amplitudes du plan), le spectre de
  37 km à 73 m (ajusté sur la Terre à longueur égale : la pente est locale, REL).
- **L'écart** : une hauteur de la Terre portée par une longueur ramenée × 0,048 fait des pentes × 21 ; la décision de
  l'utilisateur dit de ramener la hauteur avec. Référence : la Terre ramenée (hypsométrie, pentes des plaines).
- **Classement** : modèle, forme fausse par construction (porte B) ; l'amont de tout (température par l'altitude,
  pluie au vent, biomes, côtes).
- **Le nœud** : le relief local reste absolu (≈ ± 100 à 400 m selon A, près des côtes amp = 0,1 × A), alors que la
  marche entre continent et mer, ramenée, tombe à ≈ ± 200 m. Si la côte est e = 0, c'est alors le relief local, et non
  la continentalité, qui la trace. À mesurer avant de choisir une forme (sonde ci-dessous).

## Sonde 1 : ramener la seule continentalité (2026-12-18)

`globe_taches verticale` (code de `bf169a9` plus ce mode) : e_k = e − (1 − k) c, le relief inchangé, k = 1 / 0,3 /
0,1 / 0,048, 4 seeds, grille 6 × 480 × 480 (cellule ≈ 1 km).

**Prédictions** (écrites avant) :
- k = 1 reproduit le témoin (terres 40,5 / 23,3 / 21,6 / 28,1 % du globe, mers intérieures 0,5-2,7 % des terres).
- k = 0,048 : la côte suit le relief ; terres 35 à 50 % du globe sur chaque seed (la moyenne de c, − 0,1 × 0,048 ×
  4 000 ≈ − 20 m, contre un relief de ± 100 m et plus) ; plus de 1 000 terres par seed ; mers intérieures > 10 % des
  terres ; profondeur médiane de la mer < 300 m. **Réfuté** si les terres restent à ± 3 points du témoin et les mers
  intérieures sous 3 %.
- **Seuil de décision** : si réfuté, ramener c suffit et le chantier se poursuit sur la pente des plaines ; sinon, la
  forme de la côte est une question de modèle à trancher (avec l'utilisateur si les options se valent).

**Mesuré** (`out/relc/sonde1.csv`, seeds 42 / 7 / 1337 / 2024) :

| k | terres % du globe | terres (≥ 10 km²) | mers intérieures, % des terres | altitude p50 / p99 (m) | profondeur p50 (m) |
|---|---|---|---|---|---|
| 1 (témoin) | 40,5 / 24,1 / 21,6 / 28,0 | 394-613 (6-26) | 2,7 / 0,5 / 1,2 / 1,0 | 317-546 / 1 371-1 672 | 696-813 |
| 0,3 | 39,4 / 24,3 / 21,9 / 28,4 | 1 778-2 332 (38-63) | 6,6 / 3,2 / 3,9 / 4,2 | 96-162 / 674-848 | 212-245 |
| 0,1 | 38,2 / 25,9 / 24,0 / 30,1 | 4 961-5 642 (115-168) | 20,0 / 6,9 / 6,8 / 7,6 | 39-61 / 548-707 | 76-86 |
| 0,048 | 38,7 / 28,9 / 27,3 / 32,8 | 7 414-8 140 (175-234) | 16,3 / 8,2 / 7,9 / 9,4 | 27-37 / 512-649 | 41-45 |

- k = 1 : mers intérieures du témoin reproduites (0,5-2,7 %) ; terres de la seed 7 à 24,1 % (23,3 % dans REL, autre
  grille).
- k = 0,048 : **terres 35-50 % : réfutée** (seule la seed 42 y est ; − 1,8 à + 5,7 points) ; plus de 1 000 terres :
  tenue (7 400-8 100, dont 175-234 de plus de 10 km²) ; mers intérieures > 10 % : réfutée sur 3 seeds (8-9 %, 16 % sur
  42) ; profondeur médiane < 300 m : tenue (41-45 m). Le critère « réfuté » (terres à ± 3 points **et** mers
  intérieures < 3 %) n'est pas atteint : **la côte n'est plus tracée par la seule continentalité**. Les grandes terres
  survivent en gros (plus grande terre 52-60 % des terres sur 42, 14,6 % au lieu de 25,8 % sur 7).
- **Révélé** : au témoin, la mer du globe est déjà peu profonde (médiane 0,7-0,8 km, Terre ≈ 4 km) ; le relief seul
  porte au plus 510-650 m (p99) : avec les continents ramenés, plus de froid d'altitude (6,5 °C/km : − 4 °C au plus
  sur 1 % des terres) et plus de glaciers ni de toundra d'altitude.
- **Seuil de décision atteint** : la forme de la côte, et avec elle la place des montagnes, est une question de modèle
  posée à l'utilisateur (point de cap d'ouverture).
