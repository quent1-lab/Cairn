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
  qui migre de 30 km change de climat comme on passe de Paris à Copenhague (~7 °C) ; au défaut, le climat ne change
  qu'au gré du bruit local.
- **Ce que j'ai pu manquer** : la bande de latitude d'un petit globe ne coupe qu'une étroite lanière des continents
  (échelle fixe de ~3 000 km) : à R = 150, le monde entier tient dans 236 km de latitude et la part de terres dépend du
  tirage (5-45 %) ; l'altitude n'a pas été retirée du résidu ; les saisons (amplitude selon la latitude) ne sont pas
  mesurées ici, seule la moyenne annuelle.
