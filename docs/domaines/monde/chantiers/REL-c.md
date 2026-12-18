# REL-c — l'échelle verticale du globe

Ouvert le 2026-12-18 (décision de l'utilisateur : « on reprend REL-c »). Né de la contre-lecture de REL (`REL.md`,
débat point 1) : les plaines du globe sont deux fois trop rugueuses (pente médiane 1,21-1,30° à 900 m contre 0,58° sur
la Terre), et la continentalité seule leur en donne déjà 0,80-0,86°.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-18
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
- **Dernier point de cap** : 9b059075 (2026-12-18, quatrième point de cap : les hauteurs priment)
- **Dérogations** : aucune. 2026-12-18, point de cap d'ouverture (après la sonde 1) : **continuer**, échéance 22/12,
  profondeur 1 ; **les chaînes gardent leur hauteur réelle** (seules la marche continent-mer et la profondeur de la mer
  sont ramenées) ; **la côte reste tracée par les continents** (le relief s'atténue près de la mer, les basses terres
  lisses) (décisions de l'utilisateur).
  2026-12-18, second point de cap (garde-fou : 4 « réfutées » comptées, qui étaient des critères écrits d'avance) :
  **continuer** ; les critères s'écrivent désormais « fausse si » (décision de l'utilisateur).
  2026-12-18, troisième point de cap (garde-fou : 6 prédictions réfutées de l'étape 1, globe bas et plat) : **les
  cartes des 4 seeds d'abord** (avant et après), la suite décidée sur pièces : garder le globe bas, ou rendre des
  plateaux (décision de l'utilisateur).
  2026-12-18, quatrième point de cap (garde-fou : 6 prédictions réfutées de l'étape 1b ; plaines et hauteurs réelles
  s'excluent sur le globe) : **les hauteurs priment, plateaux de 45 km** (`a1cf9ef`) ; le prix (relief 2 à 3 fois trop
  raide, plaines 1,5-1,6°) s'écrit, le test des plaines devient faux par construction (décision de l'utilisateur).
  2026-12-18, après la contre-lecture : **clore**, `PLT` et `REL-c2` au registre (décision de l'utilisateur).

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

## La loi de la Terre : l'altitude suit la rugosité (2026-12-18)

`out/rel/carte_cellules.csv` (REL, `scripts/rel/rugosite_carte.py`, ETOPO 2022 1′, 12 904 cellules de 1° de terre,
60° S - 60° N) : altitude moyenne de la cellule par décile de γ à 9,3 km.

| γ 9,3 km (m) | 0-12 | 12-20 | 20-29 | 29-42 | 42-63 | 63-98 | 98-154 | 154-228 | 228-332 | 332-1 063 |
|---|---|---|---|---|---|---|---|---|---|---|
| altitude médiane (m) | 113 | 187 | 256 | 292 | 343 | 390 | 485 | 536 | 790 | 1 329 |
| p10 - p90 | 7-414 | 31-484 | 57-589 | 66-756 | 76-1 035 | 86-1 138 | 110-1 319 | 170-1 716 | 241-2 095 | 421-3 751 |

Loi de puissance ajustée : altitude ≈ 30 m × γ^0,58. Hypsométrie des moyennes de cellule (pondérée par l'aire de
terre) : p10 94 m, p50 418 m, p90 1 514 m, p99 4 744 m. Les terres lisses sont basses, les rugueuses hautes (la
corrélation de rang 0,58 de REL).

## Plan (2026-12-18)

**La forme** (globe seul ; le plan au bit près) : e = k c + m(c) [U + r × A × a] sur terre, e = k (c + 0,1 A r) en mer,
avec :
- **k = R / R_Terre = 0,048** : la marche continent-mer et la mer ramenées (décision de l'utilisateur) ;
- **m(c) = smoothstep(0, 0,4, c)** : le relief et les massifs s'éteignent vers la côte, qui reste le contour c = 0
  (décision de l'utilisateur ; la largeur 0,4 est celle du masque des montagnes en place, **choix non sourcé**, banc
  aux deux bouts 0,2 et 0,8) ; le `relief_base` de 0,1 disparaît sur terre (c'est lui qui faisait les îles de la
  sonde) ;
- **U = la loi de la Terre** (tableau ci-dessus, interpolée en log) appliquée à la rugosité locale du modèle,
  γ̂ = m(c) × A × a × G₉,₃ (G₉,₃ : γ à 9,3 km d'un relief d'amplitude 1, mesuré par `globe_taches rugosite`) :
  **les massifs gardent une hauteur réelle**, portée par la rugosité, comme sur la Terre (décision de l'utilisateur :
  les chaînes à leur hauteur réelle) ; médiane de la loi (choix ; p10 et p90 aux deux bouts) ;
- a = 0,6 (l'amplitude intérieure actuelle, 0,1 + 0,5), A les zones de REL-b.

**Ordre** (un changement à la fois, chacun mesuré) : 1. la forme ci-dessus avec le spectre de REL ; 2. le spectre
réajusté sur le γ(L) de la Terre avec E[A²] normalisé, si γ sort de ± 20 % ; 3. les voisins à part : le seuil côte /
océan de `Biome::classify` (− 0,08 = 320 m, plus profond que toute la mer ramenée ≈ 190 m : sur le globe, plus aucun
océan), l'écrêtage à 4 000 m.

**Prédictions de l'étape 1** (4 seeds, écrites avant) :
- plan au bit près (empreintes `5c48b0f4848b1f56`, `dd70452b806f2614`) ;
- terres à ± 2 points du témoin par seed ; mers intérieures < 1 % des terres ; nombre de terres dans × 0,5-2 du
  témoin (394-613) ;
- **plaines (< 300 m), pente médiane à 900 m : 0,4-0,9°** (Terre 0,58°, témoin 1,21-1,30°) ; **réfutée au-dessus
  de 1,0°** ;
- hypsométrie des terres (points) : p50 150-500 m, p90 800-2 500 m, p99 2 000-5 000 m (Terre, moyennes de 1° :
  418 / 1 514 / 4 744) ; mer : profondeur médiane 30-60 m ; écrêtées < 0,1 % ;
- γ à 3 / 10 / 30 km dans ± 30 % de la Terre (147 / 236 / 350 m), réfutée si γ 30 km < 200 m ;
- forêt à ± 5 points du témoin ; glaciers et toundra d'altitude présents sur chaque seed (> 0,1 % des terres).

## Débat (2026-12-18, pré-mortem du plan)

Contradicteur (Opus) sur ce fichier, REL.md, CONTEXTE.md et le code. Réponses :

1. **Le signe du crochet décide de la côte** (U + r A a < 0 creuse la mer en plein continent ; U ∝ γ^0,58 croît moins
   vite que le relief). **Retenu** : réglé par la forme révisée (ci-dessous), où le niveau de base borne les vallées.
2. **Les octaves de 150 et 75 km oubliées** (3 100 et 1 550 km sur la Terre, portées à hauteur de montagne). **Retenu** :
   elles portent une hauteur avec une longueur ramenée ; ramenées avec c (k), comme le veut la décision.
3. **La loi U est un résultat scripté** (l'hypsométrie et la corrélation altitude-rugosité fixées par construction,
   plus de validation hors ajustement ; la médiane efface la dispersion). **Retenu** : la loi de la Terre devient une
   **validation**, pas une entrée. Forme révisée : la hauteur au-dessus du niveau de base suit l'amplitude du relief,
   bornée par le niveau de base (une vallée ne s'incise pas sous la mer ; Ahnert 1970, à sourcer).
4. **Double compte des côtes dans la loi.** Sans objet comme entrée ; pour la validation, la loi se refait sur les
   cellules intérieures.
5. **Les plaines jugées dans la seule bande côtière.** **Retenu** : la pente des plaines se lit aussi par décile de A
   et par classe de c (bande côtière m(c) < 0,5 et intérieur).
6. **L'étape 2 change U.** Sans objet avec la forme révisée (la hauteur suit l'amplitude, le spectre la déplace
   aussi) : l'étape 2 sera mesurée comme un changement à part, ses prédictions écrites avant.
7. **Voisins sans prédiction.** **Retenu** : prédictions ajoutées (ci-dessous) ; toute la mer devient « côte » au seuil
   de − 0,08 : les biomes se lisent sur les terres seules jusqu'au voisin du seuil ; les côtes rugueuses (fjords,
   rias) disparaissent par construction, c'est écrit.
8. **Le chantier sert-il encore ?** Oui ; le spectre réajusté reste conditionnel (γ hors ± 20 %).

## Plan révisé (2026-12-18)

Sur terre : e = k (c + r_L A a') + m(c) A a (q + r_S) ; en mer : e = k (c + 0,1 A r). Avec r_L les octaves de 150 et
75 km, r_S les dix autres (sommes divisées par la norme), a = 0,6, a' l'amplitude actuelle (0,1 + 0,5 × montagnes),
m(c) = smoothstep(0, 0,4, c), et **q le niveau de base** : la profondeur des vallées les plus creuses du relief fin,
q = − quantile 0,1 % de r_S (mesuré : sonde 2). Le massif qui porte le relief est donc haut de m A a q : il naît de la
même amplitude que le relief (les zones de REL-b), et ses vallées touchent au plus la mer. Seul choix non sourcé : le
quantile (0,01 % et 1 % aux deux bouts) ; la largeur 0,4 (0,2 et 0,8 aux deux bouts).

**Sonde 2** (`globe_taches niveau`, `out/relc/sonde2.csv`, terres c > 0, grille 6 × 240 × 240, code de REL) : relief
fin r_S, quantile 0,01 / 0,1 / 1 % = − 0,41 à − 0,44 / **− 0,364 à − 0,368** / − 0,285 à − 0,289 (4 seeds) ; amplitude
du relief médiane 0,047-0,063, p90 0,23-0,33, p99 0,80-1,35, p99,9 1,6-3,5. Le massif vaut amp × 0,366 × 4 000 m ≈
amp × 1 460 m.

**Prédictions de l'étape 1, révisées par la sonde 2** (écrites avant la mesure ; elles remplacent celles du premier
plan pour l'hypsométrie) :
- hypsométrie des terres (points) : p50 50-200 m, p90 300-900 m, p99 1 200-3 000 m (le globe plus bas que la Terre,
  418 / 1 514 / 4 744 : la part continentale de la Terre est ramenée par décision) ; mer : profondeur médiane 30-60 m ;
  écrêtées (e = 1) 0,05-0,5 % des terres ;
- terres à ± 2 points du témoin (40,5 / 24,1 / 21,6 / 28,0), mers intérieures < 1 % des terres ;
- plaines (< 300 m), pente médiane à 900 m : 0,3-0,8° (réfutée au-dessus de 1,0°) ; à 90 m, plaines 0,5-2° ;
- γ 3 / 10 / 30 km dans ± 30 % de la Terre (147 / 236 / 350 m) ; réfutée si γ 30 km < 200 m ;
- forêt à ± 5 points du témoin ; glaciers et toundra présents sur chaque seed ; les plaines plus basses de ≈ 200-400 m :
  + 1 à + 3 °C, la taïga recule vers les pôles, la toundra d'altitude se resserre sur les massifs ;
- plan au bit près.

**Test rouge vu** : `les_plaines_du_globe_ont_la_pente_de_la_terre` (seed 42, base 900 m, points sous 300 m, médiane
< 1°) : 1,20° sans l'échelle verticale (neutralisée), passe avec.

## Étape 1 mesurée (2026-12-18)

Code : `GLOBE_VERTICAL`, `AltitudeField::elevation_vertical`, `Fbm::split_at` (commit de ce bilan). Sorties
`out/relc/e1/` (`mesure.sh`), 4 seeds, VM. Témoin : REL (`cff31d7`, `out/rel/b/`, `out/rel/terre.txt` pour la Terre).

| | Terre | témoin (REL) | étape 1 | prédit | |
|---|---|---|---|---|---|
| plan, empreintes 42 / 7 | | `5c48b0f4848b1f56` / `dd70452b806f2614` | identiques | identiques | tenue |
| terres % du globe | | 40,5 / 24,1 / 21,6 / 28,0 | 41,0 / 24,4 / 22,0 / 28,3 | ± 2 points | tenue |
| mers intérieures, % des terres | | 2,7 / 0,5 / 1,2 / 1,0 | 1,75 / 0,13 / 0,29 / 0,40 | < 1 % | **réfutée** sur 42 |
| altitude p50 (m) | 418 (moy. 1°) | 317-546 | 79 / 53 / 37 / 46 | 50-200 | **réfutée** (2 seeds) |
| altitude p90 (m) | 1 514 | 859-1 201 | 424 / 315 / 264 / 231 | 300-900 | **réfutée** (2 seeds) |
| altitude p99 (m) | 4 744 | 1 371-1 672 | 1 835 / 1 018 / 1 122 / 995 | 1 200-3 000 | **réfutée** (3 seeds) |
| profondeur p50 (m) | ≈ 4 000 | 696-813 | 33-39 | 30-60 | tenue |
| écrêtées à 4 000 m, % des terres | | ≤ 0,008 | 0,21 / 0,004 / 0,036 / 0,058 | 0,05-0,5 | **réfutée** (2 seeds) |
| plaines < 300 m, médiane à 900 m | 0,58° | 1,21-1,30° | 0,69 / 0,52 / 0,36 / 0,47° | 0,3-0,8° | **tenue** |
| plaines, médiane à 90 m | 1,32° | | 1,04 / 0,79 / 0,54 / 0,71° | 0,5-2° | tenue |
| γ 3 / 10 / 30 km (m) | 147 / 236 / 350 | 103-133 / 169-205 / 310-372 | 124-191 / 201-298 / 281-431 | ± 30 % | tenue |
| forêt, % des terres | | 33,3 / 60,4 / 65,0 / 48,3 | 29,6 / 57,3 / 60,3 / 44,6 | ± 5 points | tenue (− 3 à − 5) |
| glaciers / toundra | | 1,8-5,0 / 5,1-7,3 | 1,2-3,4 / 4,0-5,8 | présents | tenue |

**Révélé** :
- **Les terres sont basses et plates, les massifs rares et raides.** Collines (300-1 000 m) : 7-13 % des terres (Terre
  43 %), pente médiane à 900 m 8,7-9,2° (Terre 1,07°) ; montagnes (> 1 000 m) : 1-3 % (Terre 24 %), 24-27° (Terre
  3,45°). Toutes terres : médiane à 900 m 0,46-1,01° (Terre 1,11°), à 90 m 0,69-1,51° (Terre 2,19° ; REL 2,0-2,5°).
- **La cause se lit dans la forme** : le massif vaut amp × 1 460 m, l'altitude suit donc la rugosité **linéairement**
  (exposant 1 ; Terre 0,58) et **sans dispersion** : une terre haute est forcément rugueuse ; les hauts plateaux lisses
  de la Terre (Tibet, Altiplano, plateaux africains) n'ont pas d'équivalent. Leur hauteur vient sur la Terre de la
  grande échelle (isostasie des continents), que la décision ramène. La loi de la Terre, gardée hors de l'ajustement,
  est donc **réfutée en forme** (validation du pré-mortem, point 3).
- Les pentes à 90 m ont baissé partout : la bande côtière (m < 1) a perdu le relief de base (0,1 × A) qui faisait les
  îles de la sonde 1.
- Savane + 3 à + 8 points (plaines plus chaudes : − 300 à − 500 m à la médiane, ≈ + 2 à + 3 °C).

**Cartes** (`out/relc/carte_<seed>_avant_apres.png`, `globe_png` à `cff31d7` et `d6c5ba9`, montrées le 2026-12-18) :
les côtes identiques ; les terres presque toutes vertes (basses), les massifs en taches éparses ; la mer uniforme,
classée « côte » partout (le seuil de − 0,08, voisin à traiter) ; températures des terres un peu plus chaudes.

**Décision de l'utilisateur** (2026-12-18, sur les cartes) : **rendre des plateaux** (étape 1b).

## Étape 1b : les plateaux (plan, 2026-12-18)

**La Terre** (`scripts/relc/plateaux_terre.py`, `out/relc/plateaux_terre.txt`, sur `out/rel/carte_cellules.csv`) :
cellules de 1° intérieures (terre ≥ 99 %) du tercile le plus lisse (γ 9,3 km ≤ 30 m, 3 387 cellules) : altitude
moyenne p1 / p10 / p25 / p50 / p75 / p90 / p99 = 20 / 66 / 123 / 243 / 394 / 581 / 1 185 m. C'est la hauteur des
terres **sans le massif du relief** : une entrée sourcée, pas l'hypsométrie totale. Corrélation de l'altitude entre
cellules intérieures : 0,95 / 0,88 / 0,74 / 0,55 / 0,33 / 0,11 en longitude à 1 / 2 / 4 / 8 / 16 / 32°, plus courte en
latitude (0,92 / 0,81 / 0,60 / 0,28 / 0,05) : 1/e vers 7° ≈ 780 km.

**La forme** : sur terre, e = k (c + a' A (r_L + (1 − m) r_S)) + m [P + a A (q + r_S)], où **P est la hauteur du
plateau** : un bruit fractal de la sphère, indépendant des zones de rugosité (sel propre), ramené à une gaussienne par
son écart type mesuré, puis porté sur les quantiles de la Terre ci-dessus (interpolation linéaire entre quantiles).
Il s'éteint vers la côte avec m, comme le massif : la côte reste celle des continents ; une hauteur P sur une largeur
de côte fait un escarpement (sur la Terre : le Grand Escarpement d'Afrique australe).

**Choix non sourcé, banc aux deux bouts** : la longueur du plateau. **Ramenée** (780 km × 0,048 ≈ 37 km : plusieurs
plateaux par terre, les pentes du plateau × 21 celles de la Terre, la contradiction d'origine) ou **réelle** (780 km,
plus que la taille d'une terre : chaque terre a son niveau, haute ou basse, bordée d'un escarpement). Forme du bruit :
celle des zones (gain 2^(−1/2), 7 octaves), première onde mise à l'échelle de la corrélation voulue.

**Prédictions** (4 seeds, écrites avant ; « fausse si » entre parenthèses) :
- plan au bit près ; terres à ± 2 points de l'étape 1 ; mers intérieures < 1 % sur 3 seeds au moins ;
- **second compteur** : P sur les terres intérieures (m = 1) suit le tableau de la Terre à ± 20 % en p10 / p50 / p90
  (fausse si un écart > 30 %) ;
- hypsométrie des terres : p50 250-450 m, p90 600-1 500 m, p99 1 500-3 500 m (Terre intérieure 455 / 1 610 / 4 820) ;
- collines (300-1 000 m) 25-45 % des terres (Terre 43 %), montagnes 3-12 % (Terre 24 %) ; pente médiane des collines
  à 900 m 1-4° (Terre 1,07° ; étape 1 : 8,7-9,2°) ;
- plaines, pente médiane à 900 m : longueur réelle 0,35-0,8°, ramenée 0,5-1,0° (fausse si > 1,0° à la longueur réelle) ;
- validation hors entrée : corrélation de rang altitude-rugosité (fenêtres de 5 km) 0,2-0,6 (Terre 0,58 en cellules
  de 1°) ;
- plus froid : taïga et toundra + 1 à + 5 points, forêt ± 6 points de l'étape 1 ; écrêtées < 0,5 %.

## Débat (2026-12-18, pré-mortem de l'étape 1b) et sondes

Contradicteur (Opus). Réponses :
1. **Le second compteur ne vérifie que la transformation ; à 780 km, les quantiles d'une seed sont un tirage.**
   **Retenu** : l'écart type du bruit est fixe (mesuré une fois, `globe_taches bruit`, 8 globes), jamais par seed ; le
   second compteur devient **la corrélation de P en fonction de la distance**, comparée à la cible ; P sous p1 et
   au-dessus de p99 relevé.
2. **m vaut-il 1 sur assez de terres ?** **Retenu, mesuré** (`out/relc/sonde3.csv`) : c ≥ 0,4 sur 0,9 / 0 / 0 / 0 % des
   terres, c ≥ 0,2 sur 12-31 %, c médian 0,08-0,14 : **la rampe de 0,4 couvre les terres entières** ; à l'étape 1, m
   médian ≈ 0,1-0,25, le massif atténué presque partout. La rampe se définit désormais en km (ci-dessous).
3. **Biais de l'entrée (tercile lisse ; P indépendant de A).** **Retenu** : écrit ; **l'hypsométrie de base est imposée
   (choix de modèle)** et ne valide rien ; la corrélation altitude-rugosité se compare à la même échelle (fenêtres de
   5 km du globe = cellules de 1° ramenées, l'équivalence de REL-b).
4. **Degrés et km mélangés.** **Retenu, refait** en grand cercle (`plateaux_terre.py`) : corrélation 0,92 / 0,83 /
   0,70 / 0,57 / 0,43 / 0,33 / 0,17 à 100 / 200 / 400 / 600 / 800 / 1 000 / 1 500 km : **1/e vers 930 km** (ramené
   45 km). Bruit (gain 2^(−1/2), 7 octaves) : première onde 193 km → corrélation 0,37 à 43 km, écart type 0,1252 ;
   première onde 3 990 km → 0,47 à 680 km, écart type 0,1098 (`out/relc/bruit45.txt`, `bruit930.txt`).
5. **Prédictions.** **Retenu** : ajoutées ci-dessous.

**La Terre selon la distance à la côte** (`scripts/relc/cote_terre.py`, `out/relc/cote_terre.txt`, cellules de 1°) :

| distance (km) | côte | 0-100 | 100-200 | 200-300 | 300-500 | 500-600 | 600-1 000 | > 1 000 |
|---|---|---|---|---|---|---|---|---|
| altitude p50 (m) | 162 | 312 | 350 | 430 | 433-448 | 463 | 566 | 485 |
| γ 9,3 km p50 (m) | 121 | 112 | 97 | 64 | 52-55 | 48 | 48 | 33 |

**Le relief ne s'atténue pas près des côtes sur la Terre : il y est le plus fort** (côtes actives, fjords, rias) ;
seule l'altitude monte, sur ≈ 250 km (ramené ≈ 12 km). Ma recommandation du point de cap d'ouverture (« comme sur la
Terre, où les basses terres sont lisses ») était fausse sur ce point. **Choix de Claude** (à renverser) : la côte reste
celle des continents (décision de l'utilisateur) par le seul **niveau de base** (les vallées ne descendent pas sous la
mer), sans éteindre le relief ; une rampe courte (2 km) évite la marche à la côte.

## Étape 1b, forme révisée

Sur terre : e = k (c + a' A (r_L + (1 − m_R) r_S)) + m_P P + m_R a' A (q + r_S), avec a' = 0,1 + 0,5 × smoothstep(0,
0,4, c) (le masque de REL, sur lequel le spectre est ajusté : la rugosité reste celle de REL), **d = c / |∇c|** (la
distance à la côte estimée, en km, par la pente locale de c), m_R = smoothstep(0, 2 km, d), m_P = smoothstep(0, W, d).
Deux bouts : **ramené** (corrélation de P 45 km, W = 12 km) et **réel** (930 km, W = 250 km).

**Prédictions** (en plus de celles de l'étape 1b ci-dessus, qui restent ; « fausse si » entre parenthèses) :
- second compteur : corrélation de P à 43 km 0,3-0,45 (ramené), à 680 km 0,4-0,55 (réel) ;
- escarpement (bande 0 < m_P < 1) : pente moyenne due à P ≈ 1-2° (ramené), < 0,1° (réel) ;
- les mers intérieures restent < 1 % (fausse si > 2 % sur une seed : le niveau de base ne tient pas) ;
- les plaines < 300 m à 900 m : ramené 0,5-1,0°, réel 0,35-0,8° (fausse si > 1,0° au bout réel) ;
- coût : l'altitude + 3 évaluations de c (3 octaves) : `globe_taches` + 10 à 30 %.

## Étape 1b mesurée, aux deux bouts (2026-12-18)

Code `a1cf9ef` (bout ramené) et la même constante portée au bout réel (`Plateau` : 3 990 km / 305,6, écart type
0,1098, rampe 250 km ; non commité, la constante seule différait, rappelée ici). Sorties `out/relc/e1b_ramene/`, `out/relc/e1b_reel/` (`mesure1b.sh`) ; carte des
altitudes, 4 seeds × 4 variantes : `out/relc/altitudes_4_variantes.png`.

| | Terre | étape 1 | 1b ramené (45 km) | 1b réel (930 km) |
|---|---|---|---|---|
| plan, empreintes | | identiques | identiques | identiques |
| rampe pleine, % des terres | | | 60-79 | 0,1-0,7 |
| P plein p10 / p50 / p90 (m) | 66 / 243 / 581 | | 53-76 / 218-267 / 474-708 | tirage par seed (p50 302-1 060) |
| corrélation de P à 43 km | (cible 0,37) | | 0,22-0,34 | 0,83-0,90 |
| altitude p50 / p90 / p99 (m) | 455 / 1 610 / 4 820 | 37-79 / 231-424 / 995-1 835 | 288-387 / 747-1 107 / 1 541-2 267 | 96-146 / 407-600 / 1 297-2 027 |
| collines / montagnes, % des terres | 43 / 24 | 7-13 / 1-3 | 39-49 / 5-12 | 14-22 / 2-4 |
| plaines < 300 m, médiane à 900 m | 0,58° | 0,36-0,69° | **1,50-1,61°** | **0,98-1,19°** |
| collines, médiane à 900 m | 1,07° | 8,7-9,2° | 4,0-4,4° | 6,4-7,4° |
| toutes terres, médiane à 900 m / 90 m | 1,11° / 2,19° | 0,46-1,01° / 0,69-1,51° | 2,5-3,1° / 3,2-3,9° | 1,3-1,9° / 2,0-2,7° |
| γ 3 / 10 / 30 km (m) | 147 / 236 / 350 | 124-191 / 201-298 / 281-431 | 180-227 / 313-371 / 452-543 | 155-210 / 254-331 / 362-477 |
| forêt, % des terres | | 29,6-60,3 | 30,9-61,3 | 29,1-59,1 |
| test des plaines (< 1°) | | passe | **échoue** (1,61°) | **échoue** (1,20°) |

**Prédictions** : bout ramené : hypsométrie, collines et montagnes **tenues** ; plaines (0,5-1,0°) **réfutée** ;
collines 1-4° **réfutée** de peu (4,0-4,4°) ; γ ± 30 % **réfutée** à 10-30 km (+ 30 à + 55 %) ; corrélation de P
**réfutée** sur 1337 (0,22) ; taïga et toundra + 1 à + 5 **réfutée** (+ 0 à + 1). Bout réel : la rampe de 250 km ne se
remplit sur aucune terre, P n'y est qu'un tirage par seed (contradicteur, point 1) ; plaines **réfutée** (1,0-1,2°,
fausse au-dessus de 1,0°). Plan au bit près, mers intérieures (< 1 % sur 3 seeds), forêt (± 6) : tenues aux deux bouts.

**Lecture** : toute hauteur réelle posée sur une longueur ramenée raidit les pentes d'un facteur ≈ 21 : la marche
continent-mer (REL), les plateaux de 45 km (1b ramené), et aussi le massif du niveau de base, qui suit les zones de
rugosité de 28 km (ramenées de 580 km) : c'est lui qui relève les plaines au bout réel (1,0-1,2°), où P ne joue
presque pas, alors qu'à l'étape 1 la rampe trop large l'éteignait (m médian 0,1-0,25) et laissait les plaines à
0,4-0,7°. **Sur un globe de 305,6 km de rayon, des plaines à la pente de la Terre et des hauteurs réelles à grande
échelle s'excluent** : il faut choisir laquelle des deux sert de référence (question de vision). *Corrigé par la
contre-lecture : démontré pour une seule forme de bruit (gain 2^(−1/2), 7 octaves, pour P et pour A) ; une autre forme
(octaves tronquées, plateaux en marches) pourrait l'éviter, non mesurée (`PLT`).*

**Tests** (2026-12-18, après la décision) : `les_terres_du_globe_ont_des_hauteurs_de_la_terre` (seed 42, médiane des
terres 200-700 m) **rouge vu** : 115 m avec P neutralisé, passe avec ; `les_plaines_du_globe_ont_la_pente_de_la_terre`
et `la_rugosite_du_globe_varie_comme_sur_la_terre` (p90 / p10 9,3 < 10) marqués `ignore`, avec leur raison : faux par
construction depuis 1b (les plateaux donnent une pente de fond aux terres lisses).

**Voisin : côte et océan** (2026-12-18) : `WorldGen::biome_elevation` reporte la profondeur de la mer du globe à la
Terre (÷ k) avant `Biome::classify` (seuil de − 0,08 = 320 m), dans `WorldGen::biome` et `globe_png` (couleur
d'altitude comprise) ; les terres et le plan sont inchangés ; côte et océan redeviennent ceux d'avant REL-c. Test
`la_mer_du_globe_garde_ses_oceans` (part d'océan dans la mer > 0,5) **rouge vu** : 0,00 sans le report, passe avec.
**À reprendre à J2-d** : `crates/sim/src/chunk.rs` et le client appellent `Biome::classify` sur l'élévation brute
(plan seulement aujourd'hui).
Coût : `globe_taches` 148 s (ramené) et 157 s (réel) contre 153 s à REL : la prédiction de + 10 à 30 % est réfutée
(pas de surcoût mesurable : la grille d'humidité domine).

## Débat (2026-12-18, contre-lecture)

Contradicteur (Opus) sur ce fichier, CONTEXTE.md et le code. Réponses :
1. **« S'excluent » n'est démontré que pour une forme de bruit** : la pente à 900 m vient des dernières octaves de P
   (193 km → 3 km) et de A, que la corrélation sourcée (cellules de 1°, ≈ 5 km ramenés) ne contraint pas ; des P et A
   tronqués à 3-4 octaves, ou des plateaux en marches, garderaient peut-être les plaines basses. **Retenu** : la
   conclusion est corrigée ci-dessus ; la forme des plateaux au registre (`PLT`), avec la pente de P seul et du massif
   seul à 900 m.
2. **Biais de sélection des plaines < 300 m** (P soulève les terres lisses ; ce qui reste dessous est surtout dans la
   rampe) ; pente par décile de A et par distance, pente de l'escarpement, promises, non rapportées. **Retenu comme
   manque** : la pente des plaines là où m_P = 1 au registre avec `PLT`.
3. **Prédictions non relevées** : corrélation de rang altitude-rugosité (la seule validation hors entrée), écrêtées en
   1b (0,02-0,27 % des terres, `pentes900.txt` : relevé ici), P aux bornes p1 et p99 (≈ 2 % des plateaux pleins plats
   à 20 et 1 185 m) ; les plateaux plafonnent à 1 185 m (le Tibet, l'Altiplano, rugueux, exclus du tercile lisse).
   **Retenu** : écrit ; la corrélation de rang au registre (`REL-c2`).
4. **`coast_distance_km` mesure la distance au contour c = 0, pas à la côte vraie** ; la composante radiale du
   gradient est un bruit, pas un biais constant. **Retenu comme limite** : la distance vraie (BFS sur la grille)
   contre d, au registre (`PLT`).
5. **Fragilités** : `ramp_km` en km absolus quand P est en rayons (incohérent si le rayon change) ; q mesuré sur le
   spectre de REL ; **`biome_elevation` divise aussi par k les mares des terres** (c > 0, e < 0 : une mare de 20 m
   devient « océan », 0,06-1,65 % des terres) ; le coût par appel d'`elevation_at` non mesuré. **Retenu** : au registre
   (`J2-d`, `MER` pour les mares).
6. **Voisins non mesurés** : déserts (SEC), pluie de relief (OMB, l'escarpement de 12 km sous la maille ?),
   températures (vues par les biomes seulement), `chunk.rs` et le client. **Retenu** : écrit, au registre.
7. **But servi en partie** : la hauteur des terres oui ; γ hors ± 20 % (+ 30 à + 55 %) déclenchait l'étape 2 (spectre,
   E[A²]), non faite ; σ = 1,16 de REL-b tiré sans P ; les tests ignorés ne protègent rien. **Retenu** : `REL-c2` au
   registre (spectre, E[A²], σ et q réajustés avec P) ; un test qui fige le prix accepté reste à écrire avec REL-c2.

## Ce que j'ai pu manquer

- **La forme du bruit** décide peut-être de tout (contre-lecture, point 1) : la conclusion « plaines et hauteurs
  s'excluent » ne vaut que pour 7 octaves de gain 2^(−1/2) ; `PLT` la tranchera.
- **Le régime** : 4 seeds au rayon de Cairn ; le rapport k et les rampes en km absolus ne suivent pas un autre rayon.
- **Les voisins du climat** (déserts de SEC, pluie de relief d'OMB, températures) ne sont lus qu'à travers la part de
  forêt et de quelques biomes ; un déplacement des déserts passerait inaperçu.

## Clôture (2026-12-18)

- **En service** (`d6c5ba9`, `a1cf9ef`, voisin `biome_elevation`, tests ; globe seul, plan au bit près, empreintes
  `5c48b0f4848b1f56` et `dd70452b806f2614`) : `GLOBE_VERTICAL` (k = R / R_Terre = 0,048 sur la marche continent-mer,
  les octaves de 150 et 75 km et la mer ; massif porté par le niveau de base q = 0,366 ; rampe du massif 2 km) ;
  `Plateau` (hauteur des terres lisses de la Terre, 20 à 1 185 m, corrélation 45 km, rampe 12 km depuis la côte) ;
  `coast_distance_km` (c / |∇c|) ; `Fbm::split_at` ; `WorldGen::biome_elevation` (côte et océan à la profondeur de la
  Terre) ; instruments `globe_taches verticale`, `niveau`, `plateaux` ; scripts `scripts/relc/plateaux_terre.py` et
  `cote_terre.py`.
- **Acquis** (4 seeds) : la marche continent-mer et la mer ramenées, la côte toujours celle des continents (terres
  ± 0,7 point, mers intérieures 0,06-1,65 % des terres) ; des hauteurs de la Terre : altitude p50 / p90 / p99 =
  288-387 / 747-1 107 / 1 541-2 267 m (Terre intérieure 455 / 1 610 / 4 820), collines 39-49 % des terres (43 %) ;
  forêt − 4 à 0 point (− 2,4 / − 1,4 / − 3,7 / + 0,2).
- **Le prix, accepté** (décision de l'utilisateur) : le relief 2 à 3 fois trop raide (plaines 1,50-1,61° à 900 m
  contre 0,58°, toutes terres 2,5-3,1° contre 1,11°), γ + 30 à + 55 % à 10-30 km, dispersion de la rugosité p90 / p10
  9,3 (Terre 24-28) ; deux tests de REL marqués `ignore`.
- **Réfuté et appris** : ramener la seule continentalité laisse le relief tracer la côte (7 400 îles) ; la rampe de
  0,4 en continentalité couvre les terres entières ; sur la Terre le relief ne s'atténue pas près des côtes (γ 121 m
  sur la côte, 33-64 m à l'intérieur) ; l'altitude ne suit la rugosité qu'en exposant 0,58 ; toute hauteur réelle sur
  une longueur ramenée raidit × 21 (pour cette forme de bruit).
- **Au registre** : `PLT` (la forme des plateaux : octaves tronquées ou marches, pente de P seul et du massif seul,
  pente des plaines où m_P = 1, distance vraie à la côte) ; `REL-c2` (spectre, E[A²], σ des zones et q réajustés avec
  P ; corrélation de rang altitude-rugosité ; un test qui fige le prix) ; à J2-d : `Biome::classify` dans `chunk.rs`
  et le client, les mares des terres classées océan, le coût par appel d'`elevation_at`.
