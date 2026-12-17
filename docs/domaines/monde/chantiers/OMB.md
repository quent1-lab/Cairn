# OMB — un mélange qui paie le relief

Ouvert le 2026-12-17 (décision de l'utilisateur, registre de `../CHANTIERS.md`, après SUB). Sur la grille du globe
(HUM-2a), l'air qui arrive en un point est la moyenne de quatre échantillons pris à s = √2 σ₁ ≈ 9 km autour de son
point de départ ; seul le pas du vent (4 km) paie la montée. Un saut de diffusion qui gravit une pente ne fait pas
pleuvoir : l'air humide du versant au vent passe la crête par les sauts sans rien perdre.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-17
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
- **Dernier point de cap** : ec8e9f5 (2026-12-17, premier point) ; le second (clore) est enregistré au commit de clôture d'OMB
- **Dérogations** : 2026-12-17, point de cap (garde-fou : 4 prédictions réfutées, T3, T4, O5, O7) : **continuer**
  (décision de l'utilisateur, sur la page des biomes des 4 seeds) : contre-lecture, puis la mesure de la découpe des
  sauts (2 et 4 tronçons) pour savoir si la pluie sur 75 % des terres en vient ; clore ensuite, le mécanisme allumé si
  cela tient.
  2026-12-17, second point de cap (le seuil de la découpe franchi, D2) : **mécanisme allumé à 3 tronçons (au plus un
  pas du vent chacun), clore** (décision de l'utilisateur) ; la dépendance à la découpe notée ; la forme « mémoire de
  l'altitude » (l'air ne pleut qu'au-dessus de la hauteur où il a déjà plu) au registre ; ensuite le vent qui varie
  avec la longitude.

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
- **T3 non jugeable** (contre-lecture, point 5 ; lue d'abord comme réfutée sur la seule seed qui a les deux classes, 42 : excès 0,565 sous vent faible, 0,392 sous vent fort, l'inverse de la
  prédiction ; mais ce sont des points d'une ou deux chaînes) ; les autres seeds n'ont presque aucune chaîne sous vent faible.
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
- **Un voisin** : le test de SUB-2 (`sous_la_subsidence_la_pluie_de_base_perd_son_efficacite`) posait une terre plate
  à 0,1 (400 m) au bord de la mer ; les sauts partis de la mer paient désormais cette falaise et ajoutent leur pluie à
  p. Sa terre passe à 0,005 (20 m, sous le seuil) : il garde son objet (la subsidence sur terre plate). Bibliothèque
  38/38, `tests/globe.rs` 6/6 (release).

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

### Mesures du changement (VM ; code de ce commit ; binaire `out/omb/humidite_omb` ; `scripts/omb/bancs.sh … 0 1`, `out/omb/bancs/`, `out/omb/bancs_tableau.txt`)

| seed | excès des ombres (terre) | h moyen des terres | désert des terres | forêt (sur p) | p > 1,01 h | grille |
|---|---|---|---|---|---|---|
| 42 | 0,494 → **0,603** | 0,401 → 0,369 | 0,252 → 0,270 | 0,264 → 0,289 | 0,20 → 0,77 | 10,8 → 12,4 s ; 385 → 344 balayages |
| 7 | 0,065 → **0,275** | 0,618 → 0,582 | 0,029 → 0,035 | 0,519 → 0,556 | 0,22 → 0,78 | 7,7 → 10,5 s ; 268 → 242 |
| 1337 | 0,125 → 0,209 (6 chaînes) | 0,624 → 0,597 | 0 → 0,006 | 0,510 → 0,564 | 0,17 → 0,73 | 7,1 → 10,2 s ; 268 → 251 |
| 2024 | 0,375 → 0,424 (3 chaînes) | 0,543 → 0,518 | 0,153 → 0,154 | 0,401 → 0,419 | 0,16 → 0,72 | 9,9 → 11,3 s ; 374 → 317 |

(Désert des terres : `pieds`, part de la classification ; forêt et p > 1,01 h : `pluie`.)

- **O1 tenue** : éteint, `ombres` et `plaines` identiques au témoin octet pour octet ; `pluie` redonne SUB-1 au chiffre
  près.
- **O2 tenue** : le plan identique au bit près (`profil plan <seed> 0 1000000 2000000 10000`, 4 seeds, même empreinte
  au témoin et au changement).
- **O3 tenue en sens, dépassée en grandeur** : l'excès monte sur les 4 seeds ; 42 : +0,109 (prédit +0,01 à +0,10) ;
  7 : +0,210 (prédit +0,02 à +0,15) ; les chaînes de 2 km de la seed 7 : −0,233 → −0,158 (vers 0, tenu). La part de
  l'air qui passait les chaînes par le mélange était plus grande que le nombre de Péclet ne le disait : sous vent fort
  aussi (42, vent ≥ 0,5 : 0,392 → 0,461 ; vent < 0,5 : 0,565 → 0,659). **La seed 42 dépasse maintenant le réel** :
  0,60 d'excès pour des chaînes de 1 à 2 km, quand le réel donne 30-50 % pour 2-3 km.
- **O4 tenue** : h moyen des terres −0,025 à −0,036 ; désert +0,1 à +1,8 point.
- **O5 réfutée** : la part des terres où p > 1,01 h passe de 16-22 % à **72-78 %** (prédit +5 à +20 points) ; la forêt
  monte de 1,8 à 5,4 points (prédit ± 3 : dépassé sur 7 et 1337). Les sauts vont dans les quatre directions : en
  presque tout point de terre l'un d'eux monte de plus que le seuil (40 m sur 3 km) et fait pleuvoir ; p / h moyen là
  où p > 1,01 h reste 1,28-1,38 (inchangé), et son 90ᵉ centile aussi (42 : 1,81 → 1,82) : **les terres touchées
  pour la première fois reçoivent autant de pluie en plus (≈ +35 %) que les anciennes** (contre-lecture, point 2 ; ma
  première lecture, « un peu de pluie presque partout », était fausse).
- **O6 tenue** : le DR des plaines à 80 km bouge de 0,008 au plus.
- **O7 réfutée par le bas** : la construction coûte × 1,15 à 1,43 (prédit × 1,5 à 3) ; les balayages baissent de 6 à
  15 % (prédit ± 10 %).

## Ce que j'ai pu manquer (OMB)

- **La pluie des sauts dépend de la découpe** : le seuil orographique (0,01, 40 m) vaut par tronçon, et les tronçons
  d'un saut font 3 km dans les quatre directions quel que soit le vent, quand le pas du vent fait 4 |v| km dans une
  seule. Les 72-78 % de terres où les sauts font pleuvoir viennent peut-être autant de cette découpe que de la
  physique : un seuil par km de pente (13 m/km) ne serait pas franchi aux mêmes endroits. Non mesuré (une découpe en 2
  ou 4 tronçons le dirait).
- **La pluie orographique a été réglée pour le seul pas du vent** (HUM-1a, profil synthétique : 0,33-0,50 pour une
  chaîne de 2-3 km) ; le mélange paie désormais en plus. La seed 42 dépasse le réel (0,60 pour 1-2 km). Ce n'est pas
  une raison de baisser `orographic_rainout` (règle 10 : le chiffre de terrain valide l'ordre de grandeur) ; c'est
  peut-être le signe que la forme du coût (la montée de 0,01 pleut 2,5 × sa hauteur, sans dépendre de l'eau de l'air
  ni de la température) est trop simple.
- **Les ombres du globe sont côtières** (témoin) : l'excès d'une chaîne mêle l'ombre et la distance à la mer des deux
  versants ; seules 2 seeds ont assez de chaînes.
- **Un saut depuis la mer paie la hauteur de la côte**, comme le pas du vent : sur une côte haute, la bande côtière
  reçoit l'eau de la mer par le mélange moins facilement qu'avant ; non mesuré à part.
- **La subsidence** (éteinte) ne touche pas la pluie des sauts, comme elle ne touche pas la pluie orographique du pas.
- Après la contre-lecture et la découpe : la pompe (un air qui va et vient sur un flanc repleut à chaque montée) et
  la dépendance à la découpe, mesurée (D2) ; voir « Contre-lecture » et « Bilan ».

## Contre-lecture (contradicteur, 2026-12-17) et réponses

1. **Le coût des sauts dépend de la résolution** : un saut est un déplacement de diffusion (s ∝ √Δt) ; un pas deux
   fois plus court donne deux sauts √2 fois plus courts, et la montée payée par unité de temps croît de √2 ; de même
   avec plus de tronçons. Le dépassement d'O3 et le 0,422 du test peuvent n'être que cela. **Accepté comme risque
   principal** : la découpe (2, 3, 4 tronçons) se mesure maintenant (décision de l'utilisateur) ; la maille et le pas
   divisés par deux, plus lourds (la maille est une constante), restent à faire si la découpe pèse.
2. **O5 se lit à l'envers** : les terres nouvellement touchées reçoivent ≈ +35 % de pluie, comme les anciennes.
   **Accepté**, corrigé plus haut. Une montée de 80 m sur 3 km franchit le seuil, et la pluie des sauts est rapportée à
   `base_rainout` (0,057) : la même sensibilité que le pas du vent depuis SUB-1, mais dans quatre directions.
3. **Deux changements en un commit** : (a) les sauts paient la montée (h) ; (b) leur pluie entre dans p (les biomes).
   **Accepté** (règle 4) : un banc avec (a) seul se fait avec la découpe.
4. **La pluie des sauts est créditée à x**, jusqu'à ≈ 13 km du flanc où elle tombe ; et le terme du pas est à l'échelle
   de h après la pluie, celui des sauts de l'eau avant. **Accepté, noté** : à l'échelle de la maille (4 km) l'écart est
   de 1 à 3 mailles ; le dépôt par tronçon se fait si (b) est gardé.
5. **Les points d'une chaîne ne sont pas indépendants** (P tous les 7,5 km : les 90 « chaînes » de la seed 42 sont
   peut-être deux ou trois reliefs) ; T3 serait non jugeable plutôt que réfutée. **Accepté** : T3 passe à « non
   jugeable » (33 contre 57 points, sans compte des crêtes distinctes) ; « tenue en sens » d'O3 vaut pour quatre
   seeds, chacune de peu de reliefs.
6. **L'excès monte peut-être par une taxe sur toutes les pentes**, pas par la traversée. **Accepté comme autre
   explication** ; non mesuré (un témoin sans traversée, W' au vent de W sans crête entre eux, le trancherait).
7. **C3 par les trajets côtiers n'est pas établi** (T5 compare des points différents). **Accepté** : l'explication
   reste une hypothèse ; le DR le long du chemin selon la distance à la mer des deux bouts la trancherait (instrument).
8. **La forme ne bat pas encore le statu quo** : payer chaque montée sans mémoire de l'altitude déjà atteinte fait une
   pompe (un air qui va et vient sur un flanc repleut à chaque montée) ; axes fixes ; tourbillons qui contournent le
   relief. **Accepté comme limite de la forme** ; l'axe proposé (l'air garde la hauteur où il a déjà plu, et ne pleut
   qu'au-dessus) supprimerait la pompe et la dépendance au pas, mais demande une loi sourcée : chantier à part si la
   découpe pèse.
- **Sert-il son but ?** En partie (le contradicteur) : la fuite par le mélange est fermée sur h ; la pluie de p est
   suspecte. Sa recommandation : garder (a), sortir (b) jusqu'aux points 1, 2 et 4. À trancher sur la mesure qui suit.

## La découpe des sauts et la pluie des sauts (après le point de cap)

Réglages d'instrument : `eddy_jump_pieces` (0 = au plus un pas par tronçon : 3 au globe de Cairn), `eddy_jump_rain`
(la pluie des sauts dans p). `scripts/omb/decoupe.sh` : 2, 3, 4 tronçons ; 3 tronçons sans la pluie des sauts dans p
(« a seul », contre-lecture, point 3). Régime : le même (4 seeds, `pluie … 24`, `ombres … 64`, `pieds … 24`).

### Prédictions (écrites avant la mesure)

- **D1 (3 tronçons)** : redonne les mesures du changement au chiffre près.
- **D2 (la découpe)** : deux effets en sens contraires (plus de tronçons : chacun monte moins et passe plus souvent
  sous le seuil ; mais la somme des montées voit plus de bosses) ; sens non prédit. **Seuil de décision écrit** : si,
  de 2 à 4 tronçons, l'excès des ombres (42, 7) bouge de moins de 0,03 et la part p > 1,01 h de moins de 10 points,
  la forme tient contre sa découpe ; sinon le point 1 de la contre-lecture tient, et la pluie des sauts dépend d'un
  choix numérique.
- **D3 (a seul)** : h identique au réglage complet au bit près (excès des ombres sur h identique) ; p > 1,01 h revient
  à 16-25 % ; la forêt revient à ± 1 point de SUB ; le désert garde l'effet d'O4 (+0 à +2 points).

### Mesures (VM ; binaire `out/omb/humidite_decoupe` ; `scripts/omb/decoupe.sh`, `out/omb/decoupe/`)

| seed | excès des ombres (h) 2 / 3 / 4 tronçons | p > 1,01 h 2 / 3 / 4 | h moyen des terres 2 / 3 / 4 | forêt (p) 2 / 3 / 4 · a seul | désert · a seul |
|---|---|---|---|---|---|
| 42 | 0,627 / 0,603 / 0,582 | 0,87 / 0,77 / 0,66 | 0,355 / 0,369 / 0,380 | 0,302 / 0,289 / 0,278 · 0,231 | 0,270 · 0,326 |
| 7 | 0,292 / 0,275 / 0,249 | 0,88 / 0,78 / 0,66 | 0,564 / 0,582 / 0,595 | 0,563 / 0,556 / 0,548 · 0,465 | 0,035 · 0,068 |
| 1337 | 0,221 / 0,209 / 0,196 | 0,87 / 0,73 / 0,58 | 0,581 / 0,597 / 0,609 | 0,583 / 0,564 / 0,544 · 0,471 | 0,006 · 0,026 |
| 2024 | 0,449 / 0,424 / 0,407 | 0,86 / 0,72 / 0,58 | 0,504 / 0,518 / 0,528 | 0,436 / 0,419 / 0,411 · 0,370 | 0,154 · 0,192 |

(Témoin SUB, sans OMB : excès 0,494 / 0,065 / 0,125 / 0,375 ; p > 1,01 h 0,16-0,22 ; forêt 0,264 / 0,519 / 0,510 /
0,401 ; désert 0,252 / 0,029 / 0 / 0,153. Désert : `pieds`, à 3 tronçons, la découpe le bouge d'au plus 0,5 point.)

- **D1 tenue** : 3 tronçons redonnent les mesures du changement.
- **D2 : le seuil de décision est franchi** : de 2 à 4 tronçons, l'excès bouge de 0,045 (42) et 0,043 (7), la part
  p > 1,01 h de 21 à 29 points. **Le point 1 de la contre-lecture tient** : la pluie des sauts, et un peu l'ombre,
  dépendent de la découpe. Ce qui ne dépend pas d'elle : le sens et l'ordre de grandeur. À toute découpe, l'excès des
  ombres monte nettement au-dessus du statu quo (42 : +0,09 à +0,13 ; 7 : +0,18 à +0,23), la pluie des sauts touche
  58-88 % des terres (statu quo 16-22 %), la forêt monte de 1 à 7 points, le désert ne bouge pas.
- **D3 réfutée en partie** : h identique au bit près (tenu) ; p > 1,01 h revient exactement à SUB (tenu) ; mais la forêt
  **baisse** de 3 à 5 points sous SUB et le désert **monte** de 2,6 à 7,4 points (prédit ± 1 et 0 à 2). Sans sa pluie,
  le mélange qui paie le relief retire de l'eau à l'air sans qu'elle tombe nulle part pour les biomes : (a) seul n'est
  pas un modèle cohérent (l'eau perdue doit pleuvoir quelque part). La recommandation du contradicteur (garder (a),
  sortir (b)) donnerait un globe plus sec par un défaut de bilan ; les deux vont ensemble.

## Bilan d'OMB

- **En service** (`ec8e9f5`, réglages d'instrument `9eb9971`) : sur la grille du globe, chaque saut du mélange
  (9,1 km) paie la montée de son trajet en 3 tronçons, avec la pluie orographique du pas du vent, et sa pluie entre
  dans l'indice de pluie que lisent les biomes. Aucune constante nouvelle. Le plan identique au bit près ; T0 intact.
- **Ce qu'il fait** (4 seeds) : l'air ne franchit plus les chaînes gratuitement ; l'excès des ombres passe de 0,49 /
  0,07 / 0,13 / 0,38 à 0,60 / 0,28 / 0,21 / 0,42 (réel 30-50 % pour 2-3 km : la seed 42 le dépasse, pour des chaînes de
  1-2 km) ; h des terres −0,03 ; désert +0 à +2 points ; forêt +2 à +5 points ; la pluie des sauts touche 72-78 % des
  terres (16-22 % avant), avec ≈ +35 % là où elle tombe ; la montagne est arrosée de tous côtés ; les biomes un peu
  moins en anneaux. Coût de la grille × 1,15-1,43 (10-12 s par monde).
- **Sa limite** (contre-lecture, point 1, mesurée) : la pluie des sauts dépend de leur découpe (58-88 % des terres de 4
  à 2 tronçons) ; le sens et l'ordre de grandeur non. La montée payée sans sa pluie n'est pas un modèle cohérent (D3).
- **Le témoin** : les ombres du globe sont côtières (0 à 8 chaînes à 40 km de la mer) ; le pied au vent en mer n'était
  pas la cause des excès négatifs de SEC ; les plaines de SEC (C3) sont surtout des trajets le long d'une côte,
  nourris par le côté (hypothèse, contre-lecture point 7).
- **Au registre** : la forme « mémoire de l'altitude » (sans pompe ni dépendance au pas ; loi à sourcer) ; la pluie des
  sauts déposée sur la maille du flanc (point 4) ; un témoin sans traversée (point 6) ; les crêtes distinctes comptées
  (point 5) ; la maille et le pas divisés par deux (point 1, au-delà de la découpe).
