# REL — le relief du globe

Ouvert le 2026-12-18 (décision de l'utilisateur, `../CONTEXTE.md` : « le relief d'abord », J2-b2 suspendu). L'autre
moitié de J2-b (`J2.md`, CADRAGE-COMPILE B.4 et I.3 : « un générateur à plusieurs échelles, avec des formes de relief
réelles, mesuré contre des cartes réelles (distribution des pentes, taille des taches de forêt) »).

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-18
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
- **Dernier point de cap** : 9af4dd1 (2026-12-18, troisième point de cap : clore)
- **Dérogations** : 2026-12-18, point de cap (garde-fou : 8 prédictions réfutées de REL-a) : **continuer**, ajuster le
  spectre par le calcul (REL-a2 : la contribution de chaque octave mesurée, le spectre qui rend le γ(L) de la Terre),
  puis REL-b (décision de l'utilisateur).
  2026-12-18, second point de cap (garde-fou : 5 prédictions réfutées de REL-a2, pentes 4 fois trop fortes partout) :
  **continuer avec REL-b** (décision de l'utilisateur).
  2026-12-18, troisième point de cap (garde-fou : 3 prédictions réfutées de REL-b, plaines deux fois trop rugueuses,
  forêt + 4 à + 6 points) : **clore REL** après les cartes des 4 seeds et la contre-lecture ; le lien entre rugosité et
  altitude au registre (`REL-c`) ; ensuite la reprise de J2-b2 (décision de l'utilisateur).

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

## La rugosité par échelle (variogramme), Terre et globe (2026-12-18)

γ(L) = racine de la moyenne des carrés des écarts d'altitude entre deux points de terre distants de L (deux axes) ;
la pente moyenne à la base L est ≈ γ(L) / L, l'exposant de Hurst H la pente de log γ contre log L. **Terre** :
`scripts/rel/rugosite_terre.py` (mêmes 150 tuiles que `terre.py`, sortie `out/rel/rugosite_terre.txt`). **Globe** :
`globe_taches rugosite` (fenêtres de 120 km, 4 × 4 par face, réseau de 2 km ; sortie `out/rel/globe_rugosite.txt` ;
code de `b1428fa` plus ce mode, générateur inchangé).

| L | Terre γ (m) | globe γ (m), 4 seeds | Terre H (vers le L suivant) | globe H |
|---|---|---|---|---|
| 93 m | 13,1 | 1,4-1,7 | 0,84 | 0,96-0,97 |
| 278 m | 33,2 | 4,1-4,7 | 0,70 | 0,96-0,97 |
| 928 m | 77,4 | 13-15 | 0,54 | 0,94-0,96 |
| 3,1 km | 147 | 41-48 | 0,39 | 0,92-0,94 |
| 10,3 km | 236 | 129-149 | 0,36 | 0,81-0,83 |
| 30,9 km | 350 | 314-368 | | |

| γ à 10 km entre fenêtres (pondéré par la terre) | p10 | p25 | p50 | p75 | p90 |
|---|---|---|---|---|---|
| Terre (tuiles de 1°) | 18 | 27 | 51 | 250 | 399 |
| globe (fenêtres de 120 km, 4 seeds) | 71-95 | 93-108 | 121-137 | 148-171 | 169-189 |

- **À 30 km, le globe a la rugosité de la Terre** (350 m) ; en dessous, il en a de moins en moins : 3 fois moins à
  3 km, 5 fois à 1 km, 8 fois à 90 m. **D2 confirmé et chiffré** : le spectre de la Terre n'est pas une loi de
  puissance unique (H de 0,36 entre 3 et 30 km à 0,84 sous 300 m : les versants lisses sous ≈ 1 km) ; celui du globe
  est presque linéaire (H ≈ 0,95, le gain 0,5).
- **D1 confirmé et chiffré** : d'une fenêtre à l'autre, la rugosité de la Terre varie d'un facteur 22 (p90 / p10 à
  10 km), celle du globe d'un facteur 2. La fenêtre médiane du globe est **plus rugueuse** que celle de la Terre (130
  contre 51 m) ; ses fenêtres les plus rugueuses le sont 2 fois moins (180 contre 400 m). La Terre est faite de
  plaines presque lisses et de chaînes très rugueuses ; le globe d'une rugosité moyenne partout.
- **Ce que j'ai pu manquer** : la canopée de Copernicus gonfle γ au plus petit lag (90 m), moins au-delà ; les tuiles
  de 1° mesurent l'amplitude sur 111 km, les fenêtres du globe sur 120 km (comparables) ; le globe n'a qu'un réseau de
  2 km (γ à 93 m mesuré sur des paires isolées, sans biais attendu).

## La carte de la rugosité de la Terre (ETOPO 2022, 1′ ; 2026-12-18)

`scripts/rel/rugosite_carte.py`, ETOPO 2022 v1 60 s (NOAA NCEI), cellules de 1° entre 60° S et 60° N avec au moins
5 % de terre (12 904 cellules, pondérées par l'aire de terre) ; sorties `out/rel/rugosite_carte.txt` et
`out/rel/carte_cellules.csv`.

- **Deux instruments qui concordent** : γ à 9,3 km entre cellules p10 / p50 / p90 = 12 / 58 / 326 m (p90 / p10 = 28),
  mis en commun 191 m ; Copernicus (150 tuiles, γ à 10,3 km) : 18 / 51 / 399 m, 236 m.
- **La taille des zones de rugosité** : corrélation de log γ entre cellules distantes de 1° : 0,84-0,87 ; 2° :
  0,67-0,71 ; 4° : 0,45-0,50 ; 8° : 0,24-0,29 ; 16° : 0,03-0,18. Elle tombe à 1/e vers 5-6°, **≈ 550-650 km**.
- **La rugosité suit l'altitude** : corrélation de rang 0,58 ; γ médian à 9,3 km : 30 m sous 300 m d'altitude
  moyenne, 77 m de 300 à 1 000 m, 199 m de 1 000 à 2 000 m, 367 m au-dessus.
- **Question d'échelle** : au rayon de Cairn, ramenées par l'équivalence de SEC (× 0,048), les zones de rugosité
  feraient ≈ 25-30 km ; à la taille de la Terre, ≈ 600 km, soit le tiers du tour du globe (1 920 km).

## Décision et plan (2026-12-18)

- **Décision de l'utilisateur** : les zones de montagnes **à l'échelle du globe** (≈ 600 km × R / R_Terre ≈ 29 km),
  comme les continents (J2-b1) et le climat (SEC) ; les pentes et le spectre local du relief restent ceux de la Terre.
- **Deux changements, mesurés chacun seul** (règle 4) :
  - **REL-a, le spectre (D2)** : sur le globe seulement, le gain de chaque octave du relief est 2^(−H), H l'exposant
    mesuré sur la Terre à l'échelle de l'octave (0,36 de 10 à 30 km, 0,39 de 3 à 10 km, 0,54 de 0,9 à 3 km, 0,70 de
    0,3 à 0,9 km, 0,84 sous 0,3 km) ; au-dessus de 30 km, le gain 0,5 d'aujourd'hui (non mesuré) ; 12 octaves au lieu
    de 10 (jusqu'à 73 m) ; la normalisation reste celle d'aujourd'hui (les grandes octaves inchangées, γ à 30 km
    gardé). **Aucune constante réglée** : pas de facteur ajusté sur une pente.
  - **REL-b, les zones (D1)** : l'amplitude du relief tirée d'un champ log-normal à corrélation de ≈ 29 km, son écart
    type des log mesuré sur la Terre (p90 / p10 = 28 : σ = ln 28 / 2,563 = 1,30), à la place du masque tiré de la
    continentalité. Prédictions écrites après la mesure de REL-a.
- **Le plan reste au bit près** (le relief du plan n'est pas touché).

## REL-a — prédictions (écrites avant le code)

Régime : le globe entier, 4 seeds (42, 7, 1337, 2024), mêmes instruments (`globe_taches rugosite` et `pentes`).
- **γ mis en commun** (Terre entre parenthèses) : 30 km : 314-368 → 300-420 (350) ; 10 km : 129-149 → 180-320 (236) ;
  3 km : 41-48 → 90-200 (147) ; 928 m : 13-15 → 40-120 (77) ; 93 m : 1,4-1,7 → 6-22 (13). **Réfuterait** : γ à 928 m
  ou à 93 m hors d'un facteur 2 de la Terre.
- **H du globe** : 0,3-0,5 de 3 à 30 km, 0,6-0,9 sous 1 km.
- **Pentes** (le relief est rugueux partout, D1 n'est pas traité : un excès attendu en plaine) : médiane à 900 m
  1,0 → 2,5-5° (Terre 1,1°) ; part > 5° à 900 m 0 → 10-45 % (Terre 20,5 %) ; médiane à 90 m 1,1 → 4-9° (Terre 2,2°).
- **Voisins** : part de terres ± 3 points ; 2 à 10 % des terres changent de biome ; le coût d'une altitude + 15 à 30 %
  (12 octaves au lieu de 10).

## REL-a — mesuré (code de ce commit, VM, 2026-12-18 ; `out/rel/a/`)

`GLOBE_RELIEF_HURST` dans `altitude.rs`, `Fbm::with_spectrum` ; le globe seul. **Test rouge vu** :
`le_relief_du_globe_garde_du_detail_sous_le_kilometre` (rapport γ 928 m / γ 10,3 km sur les terres du globe, seed 42 :
0,105 avant, seuil 0,2, Terre 0,33) ; vert après. **Plan au bit près** (empreintes `5c48b0f4848b1f56` (42) et
`dd70452b806f2614` (7)).

| | témoin | REL-a (4 seeds) | Terre | prédit | verdict |
|---|---|---|---|---|---|
| γ 30 km (m) | 314-368 | 318-372 | 350 | 300-420 | tenue |
| γ 10 km | 129-149 | 137-157 | 236 | 180-320 | **réfutée** |
| γ 3 km | 41-48 | 54-66 | 147 | 90-200 | **réfutée** |
| γ 928 m | 13-15 | 24-32 | 77 | 40-120 | **réfutée** (facteur 2,4-3,2) |
| γ 93 m | 1,4-1,7 | 5,3-7,1 | 13 | 6-22 | **réfutée** en partie (3 seeds sur 4 sous 6) |
| H 3-30 km | 0,81-0,94 | 0,70-0,79 | 0,36-0,39 | 0,3-0,5 | **réfutée** |
| H < 1 km | 0,96 | 0,63-0,70 | 0,70-0,84 | 0,6-0,9 | tenue |
| pente médiane 900 m | 0,9-1,05° | 1,47-1,84° | 1,11° | 2,5-5° | **réfutée** |
| part > 5° à 900 m | 0 % | 2,6-7,7 % | 20,5 % | 10-45 % | **réfutée** |
| pente médiane 90 m | 1,0-1,1° | 2,8-3,8° | 2,19° | 4-9° | **réfutée** |
| part > 5° à 90 m | 0 % | 22-37 % | 32,8 % | | |
| montagnes, médiane 900 m (p90) | 1,4-1,7° (2,5-2,9) | 3,0-3,6° (5,9-6,6) | 3,45° (19,7) | | |
| plaines, médiane 900 m | 0,8-0,9° | 1,14-1,23° | 0,58° | | |

- **Voisins** : terres inchangées (points de terre −0,02 %) ; forêt +1,7 à +2,8 points ; taches de forêt 2,5 à 4 fois
  plus nombreuses (les limites se découpent), aire vue d'un point −25 % à +10 % ; glaciers, toundra, déserts à
  0,3 point près ; `globe_taches` 154 s contre 175 s (pas plus cher, à la précision d'une mesure).
- **Lecture** : le gain 2^(−H) d'une octave ne fait pas le H du variogramme à son échelle. γ à 10-30 km sur le globe
  est tenu par **les grandes octaves et la continentalité** (350 km, en régime linéaire : H proche de 1), qui ne
  bougent pas ; plus d'énergie sous 10 km ne baisse pas assez H. Ma prédiction supposait une octave = une échelle de
  lag. À 90 m, le globe ressemble maintenant à la Terre (médiane 2,8-3,8° contre 2,2°, part > 5° 22-37 % contre 33 %),
  les montagnes aussi à 900 m (médiane 3,0-3,6° contre 3,45°) ; la queue à 900 m manque encore (p90 3,3-4,6° contre
  10,8°) et les plaines sont deux fois trop rugueuses : c'est D1, le contraste, que REL-b doit faire.
- **Ce que j'ai pu manquer** : la canopée de Copernicus gonfle la Terre à 90 m (le globe y paraît donc plus proche
  qu'il n'est) ; la normalisation gardée laisse la somme sortir de [−1, 1] (part écrêtée non mesurée).
- **Suite proposée** : ajuster l'amplitude de chaque octave par le calcul (la contribution de chaque octave au
  variogramme du globe, mesurée, puis le spectre qui rend le γ(L) de la Terre), le γ(L) de la Terre étant l'entrée ;
  ou garder REL-a tel quel et passer à REL-b (le contraste), dont dépend la queue.

## REL-a2 — le spectre ajusté (2026-12-18)

- **Instrument** (`globe_taches octaves`, code de REL-a, 4 seeds ; `out/rel/a/octaves.csv`) : la contribution de chaque
  morceau de l'altitude au variogramme des terres. Le modèle additif γ² ≈ G_c + Σ a_k² G_k rend le γ mesuré à 1-12 %
  près (les morceaux sont presque indépendants). **La continentalité tient la rugosité aux grandes échelles** : γ_c =
  287-300 m à 30 km, 104-120 m à 10 km, 32-37 m à 3 km (la Terre : 350, 236, 147).
- **Ajustement** (`scripts/rel/spectre.py`, lissage λ = 0,3 ; octaves 150 et 75 km gardées à 1 et 0,5, non mesurées ;
  93 m hors ajustement, contrôle) : amplitudes 1 / 0,5 / 0,408 / 0,432 / 0,455 / 0,392 / 0,261 / 0,147 / 0,0765 /
  0,0391 / 0,0199 / 0,0101 (de 150 km à 73 m ; REL-a : 1 / 0,5 / 0,25 / 0,195 / 0,149 / 0,113 / 0,078 / 0,054 / 0,033
  / 0,020 / 0,011 / 0,006). Le résultat bouge peu avec λ (0,1 à 1 : amplitudes à 10-25 % près). γ prédit (additif)
  contre Terre : 278 m 33,7 / 33,2 ; 928 m 77,7 / 77,3 ; 3 km 142 / 147 ; 10 km 223 / 236 ; 30 km 386 / 350 ;
  **93 m (contrôle) 14,1 / 13,1**.
- **Ce n'est pas un réglage sur le critère** : l'entrée est le variogramme de la Terre (une statistique du terrain,
  qui n'est pas un comportement simulé) ; ce qui valide est ce qui n'est pas ajusté : la distribution des pentes
  (médiane, queue, classes), le lag de 93 m, les terres, les biomes.

### REL-a2 — prédictions (écrites avant de brancher les amplitudes)

- γ mis en commun à ± 15 % de la Terre aux lags ajustés (l'additivité tient) ; 93 m : 10-18 m.
- Pentes à 900 m : médiane 1,5-3° (Terre 1,1° ; les plaines restent trop rugueuses, D1) ; part > 5° : 10-30 %
  (Terre 20,5 %) ; à 90 m : médiane 3-6° (2,2°), part > 5° 30-55 % (32,8 %).
- Voisins : part de terres + 0 à 5 points (plus d'îles : le relief de la mer est aussi amplifié) ; glaciers et
  toundra + 1 à 5 points (plus de hauteurs) ; part des terres écrêtée à 4 000 m sous 1 %.

### REL-a2 — mesuré (code de ce commit, VM, 2026-12-18 ; `out/rel/a2/`)

`GLOBE_RELIEF_AMPLITUDES` (`altitude.rs`), `Fbm::with_spectrum` prend les amplitudes. Tests de `cairn-worldgen` verts
(45) ; plan au bit près (`5c48b0f4848b1f56`, `dd70452b806f2614`) ; aucune terre écrêtée à 4 000 m.

| | REL-a | REL-a2 (4 seeds) | Terre | prédit | verdict |
|---|---|---|---|---|---|
| γ 93 m (contrôle) | 5,3-7,1 | 12,1-16,5 | 13,1 | 10-18 | tenue |
| γ 278 m / 928 m | 11-15 / 24-32 | 29-39 / 67-91 | 33 / 77 | ± 15 % | tenue |
| γ 3 km / 10 km | 54-66 / 137-157 | 124-165 / 200-249 | 147 / 236 | ± 15 % | tenue |
| γ 30 km | 318-372 | 355-417 | 350 | ± 15 % | réfutée sur 2 seeds (+18-19 %) |
| pente médiane 900 m | 1,5-1,8° | 3,5-4,75° | 1,11° | 1,5-3° | **réfutée** |
| part > 5° à 900 m | 2,6-7,7 % | 31-48 % | 20,5 % | 10-30 % | **réfutée** |
| pente médiane 90 m | 2,8-3,8° | 6,3-8,5° | 2,19° | 3-6° | **réfutée** |
| part > 5° à 90 m | 22-37 % | 62-73 % | 32,8 % | 30-55 % | **réfutée** |
| plaines, médiane 900 m (part > 5°) | 1,14-1,23° | 2,6-2,7° (10-12 %) | 0,58° | | |
| montagnes, médiane 900 m (p90) | 3,0-3,6° | 8,3-9,9° (16-18°) | 3,45° (19,7°) | | |

- **Voisins** : terres inchangées (40,9 / 23,2 / 21,6 / 28,4 % du globe) ; **forêt + 7,7 à + 9,4 points** (la savane
  − 5,5 à − 8 points, la prairie − 1 à − 2) : la pluie des pentes au vent (SUB-1, OMB) croît avec le relief ; taches
  de forêt 10 à 20 fois plus nombreuses (≈ 1 000 par seed), aire vue d'un point − 16 % à + 26 % ; glaciers, toundra,
  taïga à 1 point près ; `globe_taches` 115 s (175 au témoin, mesure bruitée).
- **Lecture** : le variogramme de la Terre est rendu à toutes les échelles, mais **le γ mis en commun est une moyenne
  des carrés, tenue par les montagnes** : sur la Terre, la moitié des terres est bien plus lisse que ce γ, et l'autre
  bout bien plus rugueux. Donner à tout le globe la rugosité moyenne des carrés fait des pentes trop fortes partout
  (médiane 4 fois celle de la Terre). C'est D1 : le contraste est ce qui fait la médiane, pas un détail de la queue.
  Mes prédictions supposaient l'inverse (des pentes proches de la Terre dès le spectre juste).
- **Attendu de REL-b** : une amplitude log-normale d'écart type σ = 1,30 et de moyenne des carrés 1 garde le γ mis en
  commun et a une médiane de e^(−σ²) = 0,18 : la pente médiane divisée par ≈ 5 (vers 0,7-0,9° à 900 m, Terre 1,1°).

## REL-b — les zones de rugosité (D1)

### Entrées (2026-12-18)

- **Écart type** : sur la Terre, le log de γ varie entre cellules de 1° avec p90 / p10 = 28 (σ = 1,30) ; le masque du
  code (0,1 + 0,5 × montagnes) en donne déjà p90 / p10 ≈ 2,5 entre fenêtres de 120 km (σ ≈ 0,36, REL-a2). Le champ
  des zones porte le reste : **σ_A = √(1,30² − 0,36²) = 1,25** (les deux log-écarts supposés indépendants).
- **Forme et taille** (`globe_taches bruit`, 8 seeds × 20 000 points de la sphère) : sur la Terre, la corrélation de
  log γ est exponentielle, de longueur ≈ 580 km, soit **≈ 28 km au rayon de Cairn** (décision de l'utilisateur : à
  l'échelle du globe) ; ramenée, 0,85 / 0,69 / 0,48 / 0,26 / 0,10 à 5,3 / 10,7 / 21 / 43 / 85 km. Un bruit de gain 0,5
  ne fait pas cette forme (il décroche trop vite puis s'annule : 60 km, 3 octaves : 0,89 / 0,66 / 0,26 / −0,06 / 0) ;
  un gain 2^(−1/2) (le spectre d'une covariance exponentielle) avec une première onde de **120 km et 7 octaves** donne
  0,855 / 0,716 / 0,487 / 0,161 / −0,03 (écart type du bruit 0,1268) : juste jusqu'à 21 km, traîne trop courte
  au-delà. 120 km = 0,393 rayon.
- **Correction avant le code** (test rouge, ci-dessous) : à l'échelle ramenée de la cellule de 1° (fenêtres de 5 km),
  le masque donne p90 / p10 = 4,5 (σ = 0,59), pas 2,5 : **σ_A = √(1,30² − 0,59²) = 1,16**.
- **Le champ** : A = exp(σ_A × n / 0,1268 − σ_A²), de moyenne des carrés 1 si n / 0,1268 est gaussien (le γ mis en
  commun gardé), multiplie le masque du relief ; sur le globe seul.

### Prédictions (écrites avant le code)

Régime : 4 seeds, mêmes instruments ; Terre entre parenthèses.
- γ mis en commun à ± 20 % de REL-a2 à chaque lag (la moyenne des carrés de A vaut 1).
- Pentes à 900 m : médiane 0,6-1,4° (1,11°) ; part > 5° 12-30 % (20,5 %) ; > 15° 3-10 % (6,1 %) ; p90 6-14° (10,8°).
- Pentes à 90 m : médiane 1,2-3° (2,19°) ; part > 5° 20-40 % (32,8 %) ; p99 30-50° (38,9°).
- Classes à 900 m : plaines médiane 0,4-1,0° (0,58°) ; montagnes médiane 2-6° (3,45°).
- Voisins : forêt à ± 4 points du témoin de J2-b2 (le surplus de REL-a2 venait des pentes partout) ; terres ± 1 point ;
  terres écrêtées < 0,5 %.
- **Réfuterait** : la médiane à 900 m hors de 0,5-2° ou la part > 5° hors de 8-35 %.

### REL-b — mesuré (code de ce commit, VM, 2026-12-18 ; `out/rel/b/`)

`ReliefZones`, `GLOBE_RELIEF_ZONES`, `AltitudeField::with_zones` (`altitude.rs`), sel `RELIEF_ZONES` ; le globe seul.
**Test rouge vu** : `la_rugosite_du_globe_varie_comme_sur_la_terre` (γ à 928 m dans des fenêtres de 5 km, p90 / p10,
seed 42 : 4,5 avant, seuil 10, Terre 24-28) ; vert après. **Plan au bit près** (`5c48b0f4848b1f56`,
`dd70452b806f2614`).

| | REL-a2 | REL-b (4 seeds) | Terre | prédit | verdict |
|---|---|---|---|---|---|
| γ 93 / 928 m | 12-16,5 / 67-91 | 10,5-14 / 58-76 | 13,1 / 77 | ± 20 % de REL-a2 | tenue |
| γ 3 / 10 / 30 km | 124-165 / 200-249 / 355-417 | 103-133 / 169-205 / 310-372 | 147 / 236 / 350 | ± 20 % | tenue (− 16 à − 20 % à 3-10 km) |
| pente médiane 900 m | 3,5-4,75° | 1,47-1,70° | 1,11° | 0,6-1,4° | **réfutée** (sous le seuil de « réfuterait », 2°) |
| part > 5° à 900 m | 31-48 % | 12,8-18,1 % | 20,5 % | 12-30 % | tenue |
| p90 à 900 m | 9,3-13° | 6,0-8,1° | 10,8° | 6-14° | tenue |
| pente médiane 90 m | 6,3-8,5° | 2,0-2,5° | 2,19° | 1,2-3° | tenue |
| part > 5° à 90 m | 62-73 % | 23-30 % | 32,8 % | 20-40 % | tenue |
| p99 à 90 m | 30-37° | 33-42° | 38,9° | 30-50° | tenue |
| plaines, médiane 900 m | 2,6-2,7° | 1,21-1,30° | 0,58° | 0,4-1,0° | **réfutée** |
| montagnes, médiane 900 m (p90) | 8,3-9,9° | 2,8-3,7° (13,7-17°) | 3,45° (19,7°) | 2-6° | tenue |

- **Voisins** : terres 40,5 / 23,3 / 21,6 / 28,1 % du globe (± 0,4 point) ; écrêtées ≤ 0,008 % ; **forêt + 4,2 à + 5,8
  points sur le témoin de J2-b2** (prédit ± 4 : **réfutée** ; la savane − 2 à − 5 points) ; taches de forêt 5 à 15 fois
  plus nombreuses (510-710 par seed), aire vue d'un point − 30 % à + 30 % ; glaciers + 0 à + 0,5, toundra ± 0,5 ;
  `globe_taches` 153 s (témoin 175 s).
- **Lecture** : le relief du globe est maintenant **dans l'ordre de grandeur de la Terre à toutes les bases et sur
  toute la distribution** : à 90 m, médiane, queue et part au-dessus de 5° à quelques points près ; à 900 m, la part
  au-dessus de 5° (13-18 % contre 20,5 %) et les montagnes (médiane 2,8-3,7° contre 3,45°). Reste un écart : **les
  plaines sont deux fois trop rugueuses** (médiane 1,2-1,3° contre 0,58°), la médiane générale un peu haute : sur la
  Terre, la rugosité suit l'altitude (corrélation de rang 0,58 : les basses terres sont des bassins lisses) ; ici les
  zones sont tirées indépendamment de l'altitude.

## Débat (2026-12-18, contre-lecture)

Contradicteur (Opus) sur ce fichier, le code et les sorties ; vérifications par `globe_taches verif` et `mers`
(`out/rel/b/verif.txt`, code de `5c9f067` plus ces modes).

1. **Les plaines trop rugueuses viennent peut-être de la continentalité, pas du lien rugosité-altitude** (ses
   longueurs ramenées au globe, pas sa hauteur ±4 000 m). **Retenu, vérifié** : la seule continentalité donne aux
   plaines une pente médiane de **0,80-0,86° à 900 m** (4 seeds), déjà au-dessus de toutes les plaines de la Terre
   (0,58°). La cause est l'échelle verticale des continents ; `REL-c` (lier les zones à l'altitude) ne la corrigerait
   pas. **REL-c reformulé** : l'échelle verticale du globe (quand une longueur est ramenée × R / R_Terre, ce qui suit
   pour la hauteur), une question de vision, au registre.
2. **La validation n'est pas indépendante** (la moyenne quadratique de la pente est γ(L) / L, ajusté ; 93 m est
   voisin de 278 m ; σ est ajusté). **Retenu** : les seules sorties non ajustées sont la médiane, les plaines et la
   forêt, et les trois sont réfutées ; la conclusion devient « le relief rend le variogramme et la dispersion de la
   Terre, qu'on lui a donnés ; la médiane et les plaines n'y sont pas ». Des statistiques tenues hors de l'ajustement
   (hypsométrie, courbure, taille des taches d'exposition) au registre, à déclarer avant toute suite.
3. **E[A²] ≠ 1** (bruit borné, pas gaussien). **Retenu, vérifié** : E[A²] = 0,69 / 0,86 / 0,91 / 0,85 ; écart type
   de ln A 1,11-1,20 (visé 1,16), aplatissement 2,70-2,80 (gaussien 3). La baisse de γ de 16-20 % à 3-10 km en vient.
   Correction (normaliser par E[A²] mesuré) au registre avec REL-c : elle touche l'ajustement du spectre.
4. **Le test du contraste ne mesure pas la statistique de la Terre** (γ à 928 m dans 5 km contre γ à 9,3 km dans
   111 km ; le σ du masque contient du bruit d'estimation). **Retenu en partie** : la mise à l'échelle est écrite et
   assumée (décision de l'utilisateur) ; le bruit d'estimation sous-estime σ_A (sens connu). La mesure sur Copernicus
   à la même fenêtre (≈ 1 h) au registre.
5. **L'accord à 90 m peut venir de deux erreurs qui se compensent** (canopée de Copernicus, plaines trop rugueuses).
   **Retenu comme limite** : écrit ; un modèle de sol nu (FABDEM) au registre.
6. **Distribution comprimée** (médiane haute, queue basse sur les 4 seeds) ; pas d'intervalle sur la Terre.
   **Retenu** : expliqué par 1 et 3 ; le bootstrap des tuiles au registre (`terre.py` ne garde pas les tuiles).
7. **Zones isotropes** ; sur la Terre, des chaînes allongées, et l'orientation des crêtes fait la mosaïque
   d'exposition. **Retenu pour J2-b2** : la corrélation moyenne de la Terre est isotrope (en longitude 0,50, en
   latitude 0,45 à 4°) mais l'allongement local n'est pas mesuré ; J2-b2 mesurera d'abord la taille des taches
   d'exposition homogène, Terre contre globe.
8. **La forêt en plus vient-elle des pentes ou des blocs de 28 km ?** **Vérifié** : la part de forêt croît avec A
   (déciles de A, du plus lisse au plus rugueux, seed 42 : 26 → 56 % ; 7 : 47 → 85 % ; 1337 : 65 → 84 % ; 2024 :
   38 → 72 %), à peu près plate sur les 5 premiers déciles : la pluie orographique des zones rugueuses (SUB-1, OMB).
   Sur la Terre, les montagnes reçoivent plus de pluie ; la fourchette ±4 n'était pas sourcée. Écrit, non corrigé.
- **Sert-il encore son but ?** Oui pour l'ordre 2 du relief ; « des formes réelles » (vallées, crêtes, drainage) n'y
  sont pas, et l'exposition utile à J2-b2 n'est pas encore mesurée. Clore, comme décidé.

**Révélé sur les cartes** (`out/rel/cartes/`) : les zones rugueuses creusent sous le niveau de la mer, à
l'intérieur des terres, de petits creux classés océan ou côte : 376 à 680 « mers intérieures » par seed (6 à 16 de
plus de 10 km²), 0,5 à 2,7 % des terres ; témoin d'avant REL : 0 à 4 (`globe_taches mers`, signe −0 pour le témoin,
reproduit au bit près). Ce seraient des lacs ou des creux secs ; le globe n'a pas d'hydrologie (J2-a2) : au registre
avec les lacs.

## Clôture (2026-12-18)

- **En service** (`150cb1d`, `05ce007`, `cff31d7`, globe seul, plan au bit près) : `GLOBE_RELIEF_AMPLITUDES` (le
  spectre du relief ajusté sur le variogramme de la Terre, 12 octaves de 150 km à 73 m), `GLOBE_RELIEF_ZONES` (zones
  de rugosité log-normales, σ 1,16, corrélation ≈ 28 km), `Fbm::with_spectrum`, `AltitudeField::with_zones`,
  `parts_at`, `WorldGen::relief_parts` ; tests `le_relief_du_globe_garde_du_detail_sous_le_kilometre` et
  `la_rugosite_du_globe_varie_comme_sur_la_terre` (rouges vus).
- **Acquis** : le relief du globe rend la rugosité de la Terre de 93 m à 30 km et sa dispersion entre lieux ; pentes à
  90 m dans l'ordre de grandeur de la Terre (médiane 2,0-2,5° contre 2,2°, p99 33-42° contre 39°), montagnes à 900 m
  (médiane 2,8-3,7° contre 3,45°). Réfuté et non corrigé : plaines deux fois trop rugueuses (la hauteur des
  continents, non ramenée), médiane générale un peu haute, forêt + 4 à + 6 points (pluie des zones rugueuses), petites
  mers intérieures (0,5-2,7 % des terres).
- **Au registre** : `REL-c` (l'échelle verticale du globe, question de vision ; avec la normalisation de E[A²] et
  un nouvel ajustement du spectre) ; les creux sous la mer à l'intérieur des terres (avec les lacs, hydrologie du
  globe) ; validations hors ajustement (hypsométrie, courbure, sol nu FABDEM, bootstrap des tuiles, fenêtre de 5 km
  sur Copernicus).
- **Suite** : reprise de J2-b2 (décision de l'utilisateur), en mesurant d'abord la taille des taches d'exposition
  homogène, Terre contre globe.

