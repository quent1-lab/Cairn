# GLOBE — la taille du globe (P11, M1 ; demande de la session web, cadrage §19 point 1)

Mesure sans construction (chantiers gelés, 2026-11-23). Le générateur actuel, à `planet_period` = π·R (cycle complet
équateur → pôle → équateur ; 2·(π·R/2)) pour R = 150, 300, 600 km, et le défaut (8 000 km, soit 4 000 km de
l'équateur au pôle). La période est donnée à la température **et** au vent (ceintures de vent, donc humidité et biomes).
Le reste du générateur garde ses échelles absolues (continents ~3 000 km, bruit de température ±3 °C sur ~250 km).

## Banc (`cargo run --release -p cairn-worldgen --example globe`)
4 seeds (42, 7, 1337, 2024) ; 8 transects nord-sud de l'équateur au pôle, espacés de 50 km en x ; une tuile par km
(par 2 km pour le défaut). Relevés : pente de la température moyenne annuelle le long de y (régression linéaire, °C/km,
toutes tuiles, et au niveau de la mer sans bruit : référence) ; écart-type du résidu (le bruit local) et **largeur de
domination du bruit** d* = σ_résidu ÷ |pente| ; largeur des bandes de biome sur les terres (suites de tuiles d'un même
biome le long du transect, en km ; médiane et quartiles, par biome et toutes terres).

## Prédictions (écrites avant le banc)
- **Pente** : profil quadratique de 30 à −25 °C ; pente moyenne équateur → pôle 55 °C ÷ (π·R/2) : **0,233 / 0,117 /
  0,058 / 0,014 °C/km** (R = 150 / 300 / 600 / défaut), à ±15 % (l'altitude ajoute du bruit, pas de pente).
- **Bruit** : σ du résidu ~2-4 °C (bruit ±3 °C, plus l'altitude) partout ; d* ≈ σ/pente : **~13 / 26 / 52 / 220 km**.
- **Bandes** : la largeur médiane des bandes suit R tant qu'elle dépasse d* ; quand elle s'en approche (R = 150), les
  bandes se morcellent : médiane de la forêt tempérée **~5-15 km à R = 150**, ~15-30 km à 300, ~30-60 km à 600,
  plusieurs centaines au défaut.
- **Seuil** (écrit avant, l'exemple du cadrage) : un rayon est écarté si la **médiane des bandes de forêt tempérée est
  plus étroite que la portée d'une bande sur une saison** ; portée retenue **30 km** (**choix** : déplacement saisonnier
  d'un groupe de chasseurs-cueilleurs, ordre de grandeur non sourcé ici). Prédiction : R = 150 écarté, R = 300 à la
  limite, R = 600 retenu.
**Premier passage** (8 transects espacés de 50 km) : pentes −0,231 à −0,239 / −0,116 à −0,120 / −0,058 à −0,062 /
−0,012 à −0,015 °C/km (prédit 0,233 / 0,117 / 0,058 / 0,014 : **tenu**) ; mais **2 à 17 % de terres** sur les transects de
plusieurs seeds (le globe tient dans une fraction de continent) : bandes trop peu nombreuses. **Refait avec 40 transects
espacés de 100 km** (x de 0 à 4 000 km), prédictions inchangées.

## Mesuré (`main`, ici, 2026-11-23 ; `out/globe/globe40.csv` ; 40 transects × 4 seeds)

| | R = 150 km | R = 300 km | R = 600 km | défaut (4 000 km éq.-pôle) |
|---|---|---|---|---|
| équateur → pôle | 236 km | 471 km | 942 km | 4 000 km |
| pente de température (°C/km) | −0,232 à −0,237 | −0,116 à −0,121 | −0,058 à −0,060 | −0,0136 à −0,0141 |
| σ du résidu (bruit local, °C) | 4,2-5,1 | 4,2-5,4 | 4,2-5,5 | 4,2-5,5 |
| d* = σ ÷ pente (km) | 18-22 | 36-45 | 72-91 | 300-405 |
| terres sur les transects | 5-45 % | 4-39 % | 2-40 % | 20-49 % |
| bandes de forêt tempérée, médiane (km) | 5 / 5 / 53 / 18 | 24 / 114 / 38 / 52 | 8 / 111 / 60 / — | 56 / 20 / 32 / 34 |
| toutes bandes de terres, médiane (km) | 24 / 18 / 23 / 7 | 42 / 9 / 39 / 12 | 28 / 21 / 30 / 21 | 28 / 28 / 34 / 32 |

(seeds 42 / 7 / 1337 / 2024 ; 7 et 2024 n'ont que 2-7 % de terres sur la bande de latitude des petits globes : leurs
médianes reposent sur 17-37 bandes.)
- **Pente : tenue** (prédit 0,233 / 0,117 / 0,058 / 0,014 °C/km, mesuré dans ±5 %).
- **Bruit : plus fort que prévu** (σ 4,2-5,5 °C, prédit 2-4 ; l'altitude s'ajoute aux ±3 °C) ; d* en proportion.
- **Bandes : prédiction réfutée.** Les bandes de biome **ne suivent pas R** : médiane de toutes les bandes 7-42 km à tous
  les rayons, **28-34 km au défaut** ; forêt tempérée 20-56 km au défaut. Les biomes sont morcelés par l'humidité et le
  relief (échelles absolues : ~150 km de massifs, ~250 km de bruit de température), pas par la latitude ; la latitude ne
  fixe que la pente de température.
- **Seuil** (médiane de la forêt tempérée sous 30 km) : franchi à R = 150 pour 3 seeds sur 4, à R = 300 pour 1 sur 4, à
  R = 600 pour 1 sur 3 — **et au défaut pour 1 sur 4** (seed 7 : 20 km). Le seuil écrit avant **ne départage pas les
  rayons** : la largeur des taches de biome ne dépend pas du globe.
- **Ce qui dépend du rayon** : la température traversée par une bande qui se déplace. Sur 30 km nord-sud, l'écart de
  température annuelle moyenne est de **~7 °C à R = 150, ~3,5 °C à R = 300, ~1,8 °C à R = 600, ~0,4 °C au défaut** ;
  et la latitude domine le bruit local au-delà de d* (18-22 km à R = 150 ; 300-400 km au défaut). À R = 150, une bande
  qui migre de 30 km change de 7 °C de moyenne annuelle ; au défaut, le climat ne change qu'au gré du bruit local.
  *(Corrigé le 2026-11-23, P12 : l'analogie « Paris-Copenhague » était fausse ; voir « M1b ».)*
- **Ce que j'ai pu manquer** : la bande de latitude d'un petit globe ne coupe qu'une étroite lanière des continents
  (échelle fixe de ~3 000 km) : à R = 150, le monde entier tient dans 236 km de latitude et la part de terres dépend du
  tirage (5-45 %) ; l'altitude n'a pas été retirée du résidu ; les saisons (amplitude selon la latitude) ne sont pas
  mesurées ici, seule la moyenne annuelle.

## M1b — les taches de biome en deux dimensions à R = 300 km (P12, 2026-11-23) : prédictions écrites avant

Décision de l'utilisateur (cadrage §23) : **le globe a 300 km de rayon**. Ce banc est le **témoin** du générateur actuel
avant que les échelles d'humidité et de relief deviennent fonction du rayon.

**Corrections de M1** (contre-lecture, cadrage §22.2) :
- **Le défaut n'est pas la Terre** : il met 4 000 km de l'équateur au pôle, la Terre ≈ 10 000 km (le quart de méridien,
  définition historique du mètre). Sa pente de 0,014 °C/km est donc environ deux fois plus raide que celle de la Terre
  (ordre de grandeur, non sourcé ici : ~27 °C à l'équateur, −20 à −50 °C aux pôles en moyenne annuelle, sur 10 000 km).
- **L'analogie « Paris-Copenhague ≈ 7 °C » est retirée** : je ne l'ai pas sourcée, et les deux villes sont trop proches
  pour cet écart. Ce que dit M1 sans analogie : à R = 300, 30 km de latitude font ~3,5 °C de moyenne annuelle ; sur la
  Terre, avec le même ordre de grandeur, c'est ~500 à 700 km de latitude.

**Banc** : `cargo run --release -p cairn-worldgen --example globe2d -- 42,7,1337,2024 2000`. Fenêtre de 2 000 km en x sur
toute la demi-période en y (471 km, de l'équateur au pôle) à R = 300 ; même fenêtre au défaut autour de y = 2 100 km
(le point de référence) ; une tuile par km ; une tache = composante 4-connexe de terre de même biome. Grandeur principale :
l'**aire vue d'un point** (médiane pondérée par l'aire : la tache où tombe un point de terre au hasard).

**Prédictions** :
- Bandes de 7-42 km en transect (M1) et à peu près isotropes : aire médiane des taches de quelques km² (beaucoup de petits
  fragments au bord des seuils de classement), **aire vue d'un point 500 à 5 000 km²** à R = 300 ; au défaut, du même
  ordre ou plus grande (le gradient de latitude ne découpe pas les taches), 1 000 à 20 000 km².
- La plus grande tache à R = 300 : plusieurs milliers à quelques dizaines de milliers de km² (forêt ou toundra).
- Terres : 2 à 45 % de la fenêtre selon la seed (M1).
- **Ce qui réfuterait** : une aire vue d'un point sous 100 km² (le biome serait déjà une mosaïque) ou au-dessus de
  50 000 km² à R = 300 (un biome couvrirait la moitié d'un continent de ce globe).
- **Régime visé** : ≈ 340 000 km² de terres. Une tache de 500-5 000 km² y tiendrait 70 à 700 fois.

## M1b — mesuré (Pi, 2026-11-23 ; `globe2d` de `571945f` ; `out/p12/m1b.csv` sur la Pi)
Régime : fenêtre de 2 000 km (x) × 471 km (y), une tuile par km ; R = 300 de l'équateur au pôle, défaut autour de
y = 2 100 km ; seeds 42, 7, 1337, 2024.

| | seed 42 | 7 | 1337 | 2024 |
|---|---|---|---|---|
| R = 300 : terres de la fenêtre | 16 % | 6 % | 70 % | 8 % |
| R = 300 : aire vue d'un point (km²) | **17 087** | **17 640** | **92 450** | **23 109** |
| R = 300 : plus grande tache (km²) | 71 470 | 22 363 | 148 067 | 35 047 |
| défaut : aire vue d'un point (km²) | 105 450 | 269 699 | 110 218 | 115 815 |

- Biomes dominants à R = 300 (part des terres de la fenêtre, plus grande tache) : 42 savane 48 % (71 470 km²), forêt
  tempérée 19 % (17 087) ; 1337 glacier 23 % (148 067), prairie 16 % (105 630), savane 24 % (92 450) ; 2024 forêt
  tropicale 60 % (35 047).
- **Prédiction réfutée, d'un ordre de grandeur** : l'aire vue d'un point est de **17 000 à 92 000 km²** (prédit 500 à
  5 000) ; elle dépasse le seuil de réfutation (50 000 km²) sur une seed sur quatre. Au défaut, 105 000 à 270 000 km².
- **Lecture** : à R = 300, le générateur fait des **bandes de latitude** larges de quelques dizaines de km (M1) mais
  **longues d'un continent** (l'humidité et le relief sont à l'échelle de 3 000 km) ; une tache est donc une bande
  est-ouest de 10⁴ à 10⁵ km². Sur les ≈ 340 000 km² de terres visées, cela ferait **quelques taches par biome pour tout
  le globe**, et aucune mosaïque sous le biome (§11.4). C'est le témoin d'avant le changement d'échelle.
- **Ce que j'ai pu manquer** : la fenêtre (2 000 km) dépasse le tour du globe à R = 300 (2π·R ≈ 1 885 km) : le générateur
  est plan en x, les plus grandes taches peuvent être coupées par le bord ou au contraire plus longues qu'un tour ;
  l'aire vue d'un point n'en dépend presque pas (elle est sous la largeur de la fenêtre × la largeur d'une bande). Une
  tuile par km fusionne les fragments de moins de 1 km². La forme (allongement) n'est pas mesurée.
