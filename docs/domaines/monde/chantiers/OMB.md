# OMB — un mélange qui paie le relief

Ouvert le 2026-12-17 (décision de l'utilisateur, registre de `../CHANTIERS.md`, après SUB). Sur la grille du globe
(HUM-2a), l'air qui arrive en un point est la moyenne de quatre échantillons pris à s = √2 σ₁ ≈ 9 km autour de son
point de départ ; seul le pas du vent (4 km) paie la montée. Un saut de diffusion qui gravit une pente ne fait pas
pleuvoir : l'air humide du versant au vent passe la crête par les sauts sans rien perdre.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : J2 (le globe) : des ombres de pluie qui ne dépendent pas de la façon dont l'air passe la chaîne (vent ou
  tourbillons), avant le vent qui varie avec la longitude, HUM-2b et les taches de forêt (J2-b2).
- **Ouvert le** : 2026-12-17
- **Échéance** : 2026-12-21
- **Critère de fin** : l'instrument des ombres refait (W à terre, distance à la mer, vent au point) et le témoin des
  plaines (h selon la distance à la mer et selon le trajet au vent sur terre), mesurés avant le changement ; le mélange
  qui paie le relief, test rouge vu qui vise la grandeur ; ombres, déserts, humidité, pluie et coût mesurés sur 4
  seeds ; le plan au bit près ; cartes des 4 seeds montrées à l'utilisateur.
- **Chaîne** : J2 → J2-b → OMB
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : b928b45 (2026-12-17, ouverture)
- **Dérogations** : aucune

## Lire (état à l'ouverture, `b928b45`)

- **Le code** (`humidity_grid::HumidityGrid::build_with`) : en chaque maille x, départ x₀ = x reculé du vent sur
  4 km × |v| ; `up` = moyenne de h aux quatre échantillons x₀ ± s (est, ouest, nord, sud) ; puis le pas du rejeu
  (`humidity::coefficients`) avec la part de mer et **la montée de x₀ à x seule**. Le commentaire du module le dit :
  « un échantillon de diffusion qui gravit une pente ne fait pas pleuvoir ». C'était un choix de HUM-2a, pour éviter la
  marche aléatoire qui assèche par le tirage (`chantiers/HUM-2a.md`, « la forme ») ; sur la grille, les sauts sont
  fixes et symétriques, et la raison ne tient plus.
- **La référence** : l'air qui franchit une chaîne monte, quel que soit ce qui le porte (le vent moyen ou un
  tourbillon : la conservation de la masse) ; il se refroidit et pleut au vent. Ombres réelles : 30-50 % d'assèchement
  pour une chaîne de 2-3 km (`../SOURCES.md`). Dans le modèle, le vent moyen paie, la part tourbillonnaire non.
- **Ce qu'on en sait** : contre-lecture de HUM-2a, point 3 (non mesuré) ; SEC (`chantiers/SEC.md`) : excès médian des
  chaînes, en service (λρ = 1 600 km) **0,49 / 0,07 / 0,13 / 0,38** (seeds 42 / 7 / 1337 / 2024 ; 91 / 62 / 6 / 5
  chaînes) ; les excès négatifs de la première version venaient du mélange gonflé, pas d'un passage prouvé.
  L'instrument ne filtre ni W en mer ni la distance à la mer (contre-lecture de SEC, point 6). Et **les plaines ne
  sèchent pas le long du vent** sur 80 km (C3 de SEC, non expliqué).
- **Classer** : **modèle** (forme du transport), amont des biomes et des taches de forêt.
- **Porte (règle 11, type B)** : le phénomène est réel (l'ombre de pluie, sourcée ; la montée de l'air qui franchit
  une crête, physique) ; sa forme fausse se lit dans le code ; **aucune entrée nouvelle** : le saut paie la montée avec
  les mêmes `orographic_rainout` et `orographic_threshold` que le pas du vent (sourcés à HUM-1a sur l'assèchement des
  chaînes) ; jugé contre le statu quo (une part tourbillonnaire de l'air qui franchit les chaînes gratuitement).

## Plan

1. **Instrument** (observation seule, un commit) : `humidite ombres` refait — W à terre et loin de la mer, la distance
   à la mer de P et de W, le vent en P, l'excès par classe de vent ; `humidite plaines` : h des terres plates selon la
   distance à la mer (isotrope) et selon le trajet au vent sur terre. Témoin sur le code en service.
2. **Le changement** : chaque saut de diffusion paie la montée sur son trajet, de l'échantillon à x₀, lue au pas du
   modèle ; la pluie qui en tombe compte dans l'indice de pluie (SUB-1 : les biomes la lisent).
3. **Mesures** : ombres, plaines, déserts et forêt, h et p des terres, coût de la grille ; plan au bit près ; cartes.

## Témoin (code en service, `b928b45` plus l'instrument)

Instrument : `humidite ombres` refait (lignes `terre` : tout le trajet de P à W à terre ; `terre_loin` : P et W à au
moins 40 km de toute mer ; puis par vent en P et par hauteur de chaîne ; excès de la pluie p à côté de celui de h) et
`humidite plaines` (h des terres sans montée au vent, par trajet au vent sur terre et distance à la mer). Régime : VM,
globe de Cairn, seeds 42, 7, 1337, 2024, réglage en service (r = 0,40, λρ = 1 600 km, SUB-2 éteinte), `ombres … 64`,
`plaines … 32`.

### Prédictions du témoin (écrites avant la mesure)

- **T1** : la ligne `tout` redonne les excès de SEC au bit près (0,49 / 0,07 / 0,13 / 0,38) : l'instrument n'a pas
  changé pour elle.
- **T2** : sur `terre_loin`, l'excès médian des seeds bien échantillonnées (42, 7) reste du même ordre : 42 : 0,35-0,60 ;
  7 : 0,03-0,25.
- **T3 (là où le mélange fuit)** : l'excès est plus faible sous vent faible (|v| < 0,5, nombre de Péclet de la chaîne
  ≈ 8 |v| : la diffusion y compte) que sous vent fort, sur les deux seeds bien échantillonnées.
- **T4 (les plaines, C3 de SEC)** : sous vent fort (|v| ≥ 0,5), le DR des plaines à 80 km vaut **0,15-0,35** (la
  mémoire de l'air y est de 200 |v| km, la diffusion seule de 32 km) ; sous vent faible, moins. Réfuterait : un DR sous
  0,05 sous vent fort sur au moins 3 seeds : le trajet de l'instrument ne serait pas celui de l'air (repère du vent à
  vérifier) ou le champ serait façonné par autre chose que le vent.
- **T5 (le témoin des plaines)** : sous vent fort, h baisse le long d'une ligne (trajet au vent croissant à distance à
  la mer fixe) plus que le long d'une colonne ; sous vent faible, l'inverse.

### Témoin : mesures (VM ; `b928b45` plus l'instrument ; binaire `out/omb/humidite_temoin` ; `out/omb/ombres_temoin.txt`, `out/omb/plaines_temoin.txt`)

Ombres, excès médian (nombre de chaînes) :

| seed | tout | terre | à ≥ 20 km de la mer | vent < 0,5 | vent ≥ 0,5 | chaîne < 2 km | ≥ 2 km |
|---|---|---|---|---|---|---|---|
| 42 | 0,494 (91) | 0,494 (90) | −0,005 (22) | 0,565 (33) | 0,392 (57) | 0,494 (90) | — |
| 7 | 0,065 (62) | 0,065 (62) | 0,097 (21) | 0,082 (2) | 0,064 (60) | 0,097 (48) | −0,233 (14) |
| 1337 | 0,125 (6) | 0,125 (6) | 0,292 (1) | — | 0,125 (6) | 0,125 (6) | — |
| 2024 | 0,375 (5) | 0,375 (3) | — | 0,375 (2) | 0,372 (1) | 0,375 (3) | — |

DR des plaines à 80 km (toutes ; vent < 0,5 ; vent ≥ 0,5) : 42 : 0,007 ; 0,000 ; 0,045 · 7 : 0,087 ; 0,010 ; 0,139 ·
1337 : 0,012 ; −0,012 ; 0,057 · 2024 : −0,018 ; −0,015 ; −0,030.

- **T1 tenue** : la ligne `tout` redonne SEC (0,494 / 0,065 / 0,125 / 0,375).
- **Le pied au vent en mer n'était pas la cause** (contre-lecture de SEC, point 6) : 90 chaînes sur 91, 62 sur 62 ont
  tout leur trajet à terre. **Presque aucune chaîne n'est loin de la mer** : 0 à 22 à 20 km, 0 à 8 à 40 km. Sur la
  seed 42, les chaînes à 20 km de la mer sont dans l'intérieur sec (h(W) = 0,04) : rien à ombrer. Les ombres du globe
  sont des ombres côtières.
- **T2 non jugeable** (0 à 8 chaînes à 40 km de la mer).
- **T3 réfutée sur la seule seed qui a les deux classes** (42 : excès 0,565 sous vent faible, 0,392 sous vent fort,
  l'inverse de la prédiction) ; les autres seeds n'ont presque aucune chaîne sous vent faible.
- **Les chaînes de 2 km et plus de la seed 7** (14) ont un excès négatif (−0,23) : leur versant sous le vent est plus
  humide que le pied au vent. Non expliqué ici (le pied au vent dans un intérieur sec, le versant près d'une autre
  côte ?) ; à relire après le changement.
- **T4 réfutée** (fourchette 0,15-0,35 sous vent fort) : 0,045 / 0,139 / 0,057 / −0,030 ; le critère d'alerte (sous
  0,05 sur 3 seeds) n'est atteint que sur 2.
- **T5 tenue** (`plaines`) : sous vent fort, h baisse surtout avec le trajet au vent (42, à moins de 20 km de la mer :
  0,88 → 0,68 → 0,48 → 0,38 de moins de 40 km à plus de 400 km de trajet ; 2024 : 0,90 → 0,49) ; sous vent faible,
  surtout avec la distance à la mer (42, trajet de plus de 400 km : 0,56 → 0,37 → 0,20 → 0,04 de moins de 20 km à
  80-160 km de la mer ; 2024 : 0,55 → 0,20). **C3 de SEC s'explique** : les plaines de l'instrument (160 km de terre
  plate au vent) sont en majorité des trajets le long d'une côte, à moins de 40 km de la mer (colonne < 20 km de la
  ligne « ≥ 400 km ») : le mélange les nourrit par le côté, et h n'y baisse pas le long du vent. Le vent de
  l'instrument est bien celui de l'air (h baisse le long du trajet près des côtes).

## Le changement (choix de Claude, à renverser par l'utilisateur s'il veut)

`humidity_grid::jump_cost`, `HumidityConfig::eddy_pays_relief` (allumé) : chaque saut de diffusion (s = √2 σ₁ = 9,1 km)
est lu en **3 tronçons** (au plus un pas de 4 km chacun), de l'échantillon vers le départ x₀ ; chaque tronçon paie sa
montée comme le pas du vent (`orographic_rainout`, `orographic_threshold`, la part ρ rendue), sans la pluie de base ni
la recharge (elles sont du pas). La pluie des sauts s'ajoute à l'indice de pluie (p = h × indice du pas + pluie des
sauts / `base_rainout`). Aucune constante nouvelle. Éteint, la grille est celle de SUB au bit près.

- **Ce que cela fait aussi** : un saut qui part de la mer vers une côte haute paie la montée de la côte (comme le pas
  du vent) ; sur un relief accidenté, les sauts qui montent paient et ceux qui descendent ne rendent rien : l'air
  sèche plus vite sur toute la montagne, et la montagne est plus arrosée de tous côtés, pas seulement au vent.
- **Test** `le_melange_paie_la_crete_qu_il_franchit` (air calme, crête de 2 000 m entre 10 et 22 km de la côte,
  h à 34 km rapporté à la même terre sans crête) : **rouge vu** au réglage allumé sans le mécanisme (rapport 1,000) ;
  vert avec (**0,422** ; prédit sous 0,75, ≈ 0,65 pour une traversée sans retour : les allers-retours sur les flancs
  paient aussi). Sans crête, h à 34 km passe de 0,257 à 0,232 : la côte du test est à 400 m, les sauts depuis la mer la
  paient.

### Prédictions du changement (écrites avant la mesure)

Régime : VM, globe de Cairn, seeds 42, 7, 1337, 2024, réglage en service ; `scripts/omb/bancs.sh` (`ombres … 64`,
`plaines … 32`, `pieds … 24`, `pluie … 24`, `grille`), éteint (`HUM_OMB=0`) et allumé ; cartes à 512 px.

- **O1 (statu quo)** : éteint, toutes les sorties identiques au témoin (au bit près sur les fichiers).
- **O2 (plan)** : identique au bit près (`profil plan`, 4 seeds).
- **O3 (ombres)** : l'excès médian des chaînes à terre **monte** sur les deux seeds bien échantillonnées : 42 : +0,01 à
  +0,10 ; 7 : +0,02 à +0,15 ; l'excès des chaînes de 2 km de la seed 7 remonte vers 0. Réfuterait : une baisse sur 42
  ou 7. (Nombre de Péclet d'une chaîne de 40 km ≈ 8 |v| : la part de l'air qui passe par le mélange est de l'ordre de
  10-30 %, et elle paie désormais ≈ un tiers.)
- **O4 (humidité et déserts)** : h moyen des terres baisse de 0,01 à 0,05 ; la part de désert monte de 0 à 5 points
  (l'air sèche plus vite sur les montagnes, et en aval). Réfuterait : plus de 10 points sur une seed.
- **O5 (pluie)** : la forêt (lue sur p) change de ± 3 points ; la part des terres où p > 1,01 h monte (16-22 % au
  témoin de SUB) de 5 à 20 points (les montagnes arrosées de tous côtés).
- **O6 (plaines)** : DR des plaines à 80 km inchangé à ± 0,02 (sans relief, les sauts ne paient rien).
- **O7 (coût)** : 12 évaluations du relief de plus par maille : construction × 1,5 à 3 (témoin 6,5-9,3 s) ; balayages
  à ± 10 %.
