# HUM-2b — la saison des vents

Ouvert le 2026-12-18 (décision de l'utilisateur, `../CONTEXTE.md`, second point de cap de VLO : « ensuite HUM-2b » ;
la forme fixée le 2026-12-13 : « les ceintures migrent au fil de l'année (amplitude sourcée), l'humidité est la moyenne
sur l'année »). Seconde partie de `HUM-2.md` (HUM-2a, le mélange, y est clos).

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : J2 (le globe) : un climat dont les ceintures ne sont pas des lignes fixes toute l'année, avant les taches
  de forêt (J2-b2) ; la place de la ceinture sèche (SUB-2) s'y rejuge ensuite.
- **Ouvert le** : 2026-12-18
- **Échéance** : 2026-12-21
- **Critère de fin** : la migration saisonnière des lignes de la circulation mesurée sur la Terre (fourchettes) ; le vent
  zonal du globe qui migre selon cette loi, l'humidité et la pluie moyennées sur l'année ; test rouge vu qui vise la
  grandeur (la place des lignes) ; la quadrature de l'année mesurée (convergence) ; mesuré au centre et aux deux bouts
  sur 4 seeds (bandes, déserts, équateur, cohérence, coût) ; le plan au bit près ; cartes des 4 seeds montrées à
  l'utilisateur.
- **Chaîne** : J2 → J2-b → HUM-2b
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : bc10e86 (2026-12-18, ouverture)
- **Dérogations** : aucune

## Lire (code à `bc10e86`)

- **Le code** : `WindField::east_poleward(λ)`, λ = |latitude| / 90°, enveloppe `-sin 3πλ` : calmes **fixes** à 0°, 30°,
  60° et aux pôles, toute l'année. La grille d'humidité du globe (`HumidityGrid::build_with`) calcule **un** état
  stationnaire sous ce vent, plus le vent stationnaire de VLO (moyenne annuelle) ; la subsidence (SUB-2, éteinte) lit le
  même vent zonal. Le plan (`WindField::wind`) n'est pas concerné et doit rester au bit près.
- **Référence** : sur la Terre, les ceintures suivent le soleil avec un retard d'environ un mois et demi. Mesuré ici
  (`scripts/hum2b/terre.py`, NCEP-NCAR R1 vent σ = 0,995 et GPCP v2.3, moyennes mensuelles 1991-2020 ; sortie
  `out/hum2b/terre.txt`), amplitude de l'harmonique annuelle de la latitude de chaque ligne, en degrés :

  | ligne | toutes longitudes | mers | terres | mois du max (vers le nord) |
  |---|---|---|---|---|
  | ITCZ, zéro de v̄ | 11,7 | 10,5 | 18,4 (bruité) | 7,8 |
  | ITCZ, centroïde de la pluie 20° S-20° N | 8,6 | 7,2 | 9,1 | 8,2 |
  | crête subtropicale N (zéro de ū, 15-45°) | 4,5 | 3,3 | 4,8 | 8,2 |
  | crête subtropicale S | 3,8 | 3,8 | 4,2 | 7,5 |
  | zéro de ū subpolaire N (45-75°) | 4,7 | 3,9 | — | — |
  | zéro de ū subpolaire S | 0,5 | 0,6 | — | 5,4 |
  | maximum des vents d'ouest N / S | 5,4 / 0,5 | 4,5 / 0,5 | 8,3 / 0,6 | 8,4 / 12,1 |

  L'amplitude **baisse avec la latitude** (≈ 9-12° à l'ITCZ, ≈ 4° aux crêtes) ; aux hautes latitudes le Sud ne bouge
  presque pas (0,5°), le Nord de 4-5° (ses continents). Toutes les lignes vont **ensemble** vers le nord en été boréal.
- **Défaut** : écart entre le code et la réalité sourcée : un mécanisme absent (les ceintures fixes), statu quo = 0°
  d'amplitude, hors de toute fourchette mesurée. **Classer** : modèle, amont des biomes et des taches de forêt.
- **Porte (règle 11, type B)** : phénomène réel et mesuré ; son absence se lit dans le code ; entrées en fourchette,
  banc aux deux bouts ; jugé contre le statu quo (0°) ; le chiffre de terrain valide en ordre de grandeur.
- **Le temps de la vapeur** (9 jours, SEC) est court devant la saison : à chaque moment de l'année l'humidité est
  proche de l'état stationnaire du vent de ce moment, et **la moyenne annuelle est la moyenne des états
  stationnaires**. Pas besoin d'une humidité qui dépend du temps.

## Le mécanisme (choix de Claude, à renverser par l'utilisateur s'il veut)

- **La loi de migration** : une ligne dont la latitude annuelle est φ₀ se trouve, au moment de facteur de saison
  c ∈ [−1, 1] (c = 1 au plus au nord), à φ₀ + c × s(|φ₀|), avec s linéaire par morceaux entre les lignes du modèle :
  s(0°) = s_E, s(30°) = s_R, s(60°) = s_P, s(90°) = 0 (les pôles ne bougent pas). Le vent au point φ et au moment c est le
  vent annuel de la latitude φ₀ dont il est l'image (`WindField::season_latitude`), sa composante méridienne orientée
  vers le pôle de l'hémisphère de φ₀ (entre l'équateur et l'ITCZ d'été, l'air de l'autre hémisphère traverse
  l'équateur).
- **Les valeurs** : centre s_E = 9,5° (milieu de 7,2-11,7), s_R = 3,9° (3,3-4,5), s_P = 2,6° (0,5-4,7) ; bout bas
  (7,2 ; 3,3 ; 0,5), bout haut (11,7 ; 4,5 ; 4,7). Les deux hémisphères symétriques (la Terre ne l'est pas : son ITCZ
  annuelle est à 3-6° N à cause de ses océans ; non transposable à un globe de seed).
- **L'année** : c(t) = cos(2πt) ; la moyenne sur l'année de g(c) par la quadrature de Gauss-Tchebychev à n nœuds
  c_k = cos((2k − 1)π / 2n), poids égaux (exacte pour un polynôme de degré 2n − 1 en c). Le retard d'un mois et demi ne
  compte pas pour une moyenne annuelle du seul vent zonal.
- **Ce qui ne bouge pas** (un changement, une chose) : le vent stationnaire de VLO reste sa moyenne annuelle, ajouté à
  chaque saison (sa loi saisonnière, les moussons, est un second changement : HUM-2b-2, à décider après les cartes) ;
  l'étalon de vitesse de SEC reste celui du vent annuel (λρ est une moyenne annuelle ; la pluie de base ne varie pas
  avec la saison) ; la subsidence (éteinte) suit la latitude image comme le vent ; les grilles des saisons ne sont pas
  gardées, seule leur moyenne (h et p), la saison de la pluie attend PLU.
- **Limite connue d'avance** : entre l'équateur et l'ITCZ d'été, l'air qui traverse l'équateur garde la composante
  zonale de ses alizés (vers l'ouest) ; sur la Terre il tourne à l'ouest faible en été boréal (ū de +0,2 à +1,2 m/s à
  5-10° N, juillet-août, mesuré ; de −0,1 à −1,5 m/s en été austral) : écart de l'ordre de 1 m/s près du calme, non
  traité.

## Prédictions (écrites avant toute mesure du mécanisme)

Régime : VM, globe de Cairn, seeds 42, 7, 1337, 2024, réglage en service à `bc10e86` (r = 0,40, λρ = 1 600 km,
SUB-1, OMB à 3 tronçons, VLO allumé), instrument `vent bandes` (terres, mailles de 0,75°, |lat| < 70°).

- **Q1 (quadrature)** : sur la seed 42 au bout haut, n = 3 contre n = 12 : p99 de |Δp| sur les terres sous 0,02 et
  biome changé sous 0,5 % des terres ; sinon n = 6. **Seuil** : le plus petit n qui tient, gardé.
- **H1 (le test, la grandeur)** : au moment c = 1, les calmes du vent zonal sont à s_E, 30° + s_R, 60° + s_P (et
  −30° + s_R, −60° + s_P) à 10⁻⁹ près ; c = 0 rend le vent annuel au bit près. Rouge sans le mécanisme.
- **H2 (le plan, l'éteint)** : le plan identique au bit près ; la saison éteinte, la grille identique au bit près.
- **H3 (l'équateur)** : le calme quitte l'équateur une partie de l'année : p moyen des terres de 0-10° monte de 0 à
  +0,15 sur au moins 3 seeds. Réfuté s'il baisse sur 2 seeds ou plus.
- **H4 (les déserts)** : la part des terres sous p = 0,25 bouge de moins de 5 points sur chaque seed (les déserts
  tiennent surtout à la distance à la mer depuis SEC). Réfuté si |Δ| > 5 points sur 2 seeds ou plus.
- **H5 (les bandes)** : la variance de p expliquée par la latitude (R²lat(p), bandes de 1°) baisse sur au moins
  3 seeds (les ceintures s'étalent en latitude) ; la cohérence d'orientation baisse ou reste à ±0,02.
- **H6 (le coût)** : la grille coûte n fois le témoin à ±25 %.
- **H7 (les bouts)** : le sens de H3 et H5 tient aux deux bouts.

Ce qui réfuterait le mécanisme lui-même plutôt qu'une prédiction : des terres qui changent de biome par plaques
au-delà de 15° de latitude au bout bas (s_R = 3,3°, s_P = 0,5° : l'effet doit y être faible).
