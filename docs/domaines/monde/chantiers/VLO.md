# VLO — le vent qui varie avec la longitude

Ouvert le 2026-12-17 (décision de l'utilisateur, `../CONTEXTE.md`, point de cap d'OMB : « ensuite le vent qui varie
avec la longitude, puis HUM-2b, puis J2-b2 »). Le vent du globe est une fonction de la seule latitude
(`wind::WindField::east_poleward(λ)`, `-sin 3πλ`) : tous les trajets d'une bande suivent la même droite oblique ; c'est
la cause 2 des bandes droites (HUM-2, remarque de l'utilisateur du 2026-12-13), que le mélange de HUM-2a floute sans
la défaire ; et la ceinture de subsidence de SUB-2 ne peut être qu'uniforme (pas de côtes est humides).

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-17
- **Sert** : J2 (le globe) : des bords d'humidité et de biomes qui ne sont pas des droites imposées par un vent zonal,
  avant HUM-2b (la saison des vents) et les taches de forêt (J2-b2).
- **Ouvert le** : 2026-12-17
- **Échéance** : 2026-12-21
- **Critère de fin** : la variation en longitude du vent de surface de la Terre mesurée (moyenne annuelle, par bande,
  et sa relation aux terres et aux mers) ; un mécanisme qui la produit à partir des terres et des mers du globe de
  Cairn, ses entrées en fourchette ; test rouge vu qui vise la grandeur ; mesuré aux deux bouts sur 4 seeds (bandes
  droites, déserts, côtes est et ouest, coût) ; le plan au bit près ; cartes des 4 seeds montrées à l'utilisateur.
- **Chaîne** : J2 → J2-b → VLO
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : 0b2fd8b (2026-12-17, second point de cap : clore)
- **Dérogations** : 2026-12-17, point de cap (garde-fou : 4 prédictions réfutées, V1 en grandeur, V2, V4, et le sens
  de V3) : **recadrer** (décision de l'utilisateur, sur la page des cartes des 4 seeds) : le vent stationnaire
  s'efface entre 15° et 5° de latitude, hors du domaine où la loi est mesurée ; l'équateur garde le seul vent zonal ;
  remesurer les 4 seeds et les bouts, puis clore. Échéance gardée au 2026-12-21.
  2026-12-17, second point de cap (garde-fou : W1 et W2 réfutées, une seed chacune) : **clore, le vent stationnaire
  allumé par défaut sur le globe** (décision de l'utilisateur, sur la page des cartes, équateur exclu) ; la sécheresse
  restante à 0-10° (seed 42) et la descente de l'air sur les hautes pressions (SUB-2 lue sur la divergence du vent
  total) au registre ; ensuite HUM-2b.

## Lire (état à l'ouverture, `6b81353`)

- **Le code** : `WindField::wind(x, y)` ignore x (le commentaire le dit : « les raffinements prévus (déviation par le
  relief, moussons) dépendront de la position ») ; `east_poleward(λ)` sert la grille du globe
  (`HumidityGrid::build_with` reçoit `wind: Fn(λ)`), la subsidence (`surface_divergence`, dérivée en latitude seule)
  et `wind_globe` (la remontée par trajets). Le plan (`wind(x, y)`, `sim::weather`) n'est pas concerné : il doit rester
  au bit près.
- **La référence** : sur la Terre, le vent de surface moyen sur l'année varie fortement avec la longitude : les
  anticyclones subtropicaux sur l'est des océans (vent vers l'équateur le long des côtes ouest des continents, air qui
  descend : Atacama, Namib, Sahara atlantique, Californie ; vent vers le pôle sur l'ouest des océans, côtes est
  humides : Floride, Chine du Sud, Brésil), les dépressions d'Islande et des Aléoutiennes. Le moteur est le contraste
  terre-mer (chaleur des continents en été, mousson) et le relief.
- **Le défaut** : un mécanisme absent par construction (règle 11, porte B) : le phénomène est réel et se mesure, son
  absence se lit dans le code (`let _ = x`).

## Mesure 1 — la Terre (référence, avant tout code)

Données : NCEP-NCAR Reanalysis 1, vent au niveau σ = 0,995, moyennes mensuelles 1991-2020
(`uwnd.sig995.mon.ltm.1991-2020.nc`, `vwnd…`, NOAA PSL, `downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/
surface/`), masque des terres `land.nc` ; moyenne annuelle = moyenne des 12 mois ; script `scripts/vlo/terre.py`.
Grandeurs, par bande de 5° de |latitude| (les deux hémisphères, v compté vers le pôle) : la moyenne zonale (ū, v̄), la
part stationnaire u* = u − ū, v* = v − v̄ (écart-type le long de la bande, pondéré par cos φ).

Prédictions (écrites avant le calcul) :
- **E1** : à 20-35°, l'écart-type de v* vaut 1,5 à 3 m/s et dépasse |v̄| de la bande. Réfuterait : < 1 m/s.
- **E2** : à 20-35°, l'écart-type de u* vaut 1,5 à 3 m/s, soit 30 à 80 % de |ū| dans les alizés (10-20°) et plus
  que |ū| à 30° (le calme zonal). Réfuterait : < 1 m/s.
- **E3** : à 15-35°, v* (vers le pôle) est corrélé **négativement** à la pente vers l'est de la part de terres lissée
  à l'échelle d'un océan (une côte ouest de continent, où la terre commence vers l'est, a le vent vers l'équateur) ;
  |r| ≥ 0,3. Réfuterait : |r| < 0,15 ou du signe opposé.
- **E4** : à 45-65°, l'écart-type de v* vaut 1 à 3 m/s, mais le lien aux terres y est plus faible et d'un signe
  différent d'un hémisphère à l'autre (le Sud n'a presque pas de terres) : |r| < 0,3 au Sud.

Ce que la mesure décide : si E1-E3 tiennent, la variation en longitude se modèle par un champ lié aux terres et aux
mers (une loi mesurée sur la Terre, comme f(ω) dans SUB) ; si E3 ne tient pas, le lien terre-mer n'est pas la bonne
entrée et la forme du mécanisme revient à l'utilisateur.

### Résultat (sortie : `out/vlo/terre.txt`, script `scripts/vlo/terre.py` à `6b81353` + ce chantier)

| \|lat\| (les deux hémisphères) | ū | v̄ (vers le pôle) | σ(u*) | σ(v*) | r(v*, pente des terres), L = 10 / 20 / 40° |
|---|---|---|---|---|---|
| 10-15° | −3,37 | −1,52 | 2,73 | 1,70 | −0,14 / −0,17 / −0,28 |
| 15-20° | −3,93 | −1,71 | 2,88 | 1,87 | −0,32 / −0,35 / −0,33 |
| 20-25° | −3,57 | −1,58 | 2,32 | 1,91 | −0,42 / −0,48 / −0,28 |
| 25-30° | −2,18 | −1,00 | 1,68 | 1,84 | −0,43 / −0,49 / −0,25 |
| 30-35° | −0,16 | −0,37 | 1,24 | 1,62 | −0,42 / −0,41 / −0,30 |
| 35-40° | 1,64 | 0,22 | 1,28 | 1,27 | −0,36 / −0,28 / −0,25 |
| 45-50° | 4,42 | 1,18 | 1,71 | 0,85 | 0,03 / 0,13 / 0,17 |
| 50-55° | 4,90 | 1,51 | 1,26 | 0,87 | 0,32 / 0,43 / 0,44 |
| 55-60° | 4,31 | 1,26 | 1,14 | 1,10 | 0,45 / 0,47 / 0,47 |

(m/s ; Nord seul, 15-35° à L = 20° : r = −0,38 à −0,51 ; Sud seul : −0,33 à −0,51.)

- **E1 tient** : σ(v*) = 1,6-1,9 m/s à 20-35°, au-dessus de |v̄| dans chaque bande.
- **E2 tient** (bas de fourchette à 30-35° : 1,24, au-dessus du seuil de réfutation de 1) : σ(u*) = 73-81 % de |ū|
  dans les alizés, huit fois |ū| à 30-35°.
- **E3 tient** : r = −0,35 à −0,49 à 15-35° (L = 20°), dans les deux hémisphères, le Sud n'ayant que 17-24 % de terres.
- **E4 en partie** : σ(v*) = 0,85-1,19 à 45-65° (sous la fourchette à 45-55°) ; le Sud y est sans lien (|r| < 0,2, il
  n'y a pas de terres), mais le Nord a un lien **de signe inverse** (+0,43 à +0,60 à 50-65° : les dépressions d'Islande
  et des Aléoutiennes sur les océans, le vent vers le pôle le long des côtes ouest).
- **Lecture** : la part du vent qui varie avec la longitude est **du même ordre que la moyenne zonale** partout, et
  plus grande qu'elle à 30-40° (les calmes du modèle n'existent pas sur la Terre, moyenne annuelle comprise). Elle suit
  les terres et les mers : sur les océans, des hautes pressions à 15-40°, des basses à 50-65°.

## Mesure 2 — la loi : terres → pression → vent (Terre)

Le mécanisme candidat (choix de Claude, à confirmer par la mesure) : une pression de surface qui s'écarte de sa
moyenne de bande selon la part de terres lissée, p* = A(φ) · terres*, et le vent qui en découle par l'équilibre de
Coriolis, de la pression et du frottement (frottement linéaire : f k × v + r v = −∇p / ρ, soit
v = −(r ∇p − f k × ∇p) / (ρ (r² + f²)) ; à l'équateur, f = 0, le vent descend la pente de pression). Données : la
pression au niveau de la mer de la même réanalyse (`slp.mon.ltm.1991-2020.nc`, même adresse), `scripts/vlo/loi.py`.

Prédictions (écrites avant le calcul) :
- **E5** : A(φ) < 0 à 15-40° (les terres plus basses que les océans) : −4 à −12 hPa par unité de part de terres,
  r(p*, terres*) ≤ −0,4 ; A(φ) > 0 à 50-65° au Nord, r ≥ +0,3. Réfuterait : le signe ou |r| < 0,2 à 15-40°.
- **E6** : le vent tiré de p̂ = A(φ) · terres* seul (r = 1 / jour, ρ = 1,2 kg/m³) retrouve v* observé à 15-35° avec
  une corrélation ≥ 0,4 et un σ entre la moitié et le double du σ(v*) observé. Réfuterait : r < 0,25.
- Ce que la mesure décide : si E5 et E6 tiennent, la loi A(φ) (une table par bande de 5°, mesurée, comme f(ω) dans
  SUB) et le frottement sont les entrées ; leurs fourchettes (L de 10 à 40°, r de 1/2 à 2 / jour) font les deux bouts.

### Résultat (sorties : `out/vlo/loi_L<L>_r<r>.txt`)

Au centre (L = 20°, r = 1 / jour), Nord puis Sud :

| \|lat\| | A Nord (hPa) | r(p*, terres*) | loi : r(v), σ(v̂)/σ(v*) | A Sud | r | loi : r(v), σ |
|---|---|---|---|---|---|---|
| 15-20° | −4,25 | −0,62 | 0,55 ; 0,78 | −1,19 | −0,14 | 0,39 ; 0,37 |
| 20-25° | −6,24 | −0,73 | 0,49 ; 0,77 | −4,54 | −0,49 | 0,46 ; 0,52 |
| 25-30° | −7,27 | −0,79 | 0,52 ; 0,80 | −5,54 | −0,57 | 0,45 ; 0,50 |
| 30-35° | −5,51 | −0,64 | 0,41 ; 0,57 | −6,32 | −0,55 | 0,46 ; 0,55 |
| 35-40° | −1,72 | −0,25 | 0,34 ; 0,28 | −6,14 | −0,45 | 0,32 ; 0,51 |
| 50-55° | 9,36 | 0,86 | 0,59 ; 1,56 | (pas de terres) | | |
| 55-60° | 11,12 | 0,94 | 0,63 ; 1,32 | | | |

- **E5 tient** : A = −4,3 à −7,3 hPa (Nord, 15-35°) et −4,5 à −6,3 (Sud, 20-40°), r = −0,49 à −0,79 ; au Nord à
  50-70°, A = +9 à +11, r = +0,80 à +0,94. À 0-10°, A est faible et positif (+1,2 à +1,5, r ≈ 0,3, les deux
  hémisphères). Au Sud au-delà de 45°, A n'a pas de sens (pas de terres ; l'Antarctique et sa pression ramenée au
  niveau de la mer).
- **E6 tient à 15-35°** : r(v) = 0,41-0,55 (Nord), 0,39-0,46 (Sud) ; σ(v̂) / σ(v*) = 0,57-0,80 au Nord, 0,37-0,55 au
  Sud (le bas de la fourchette, à 15-20° Sud dessous). La loi rend la moitié à huit dixièmes de l'amplitude : le
  reste vient de ce que la part de terres n'explique pas (les mers chaudes et froides, le relief, la saison).
- **Les fourchettes** : L = 10° tient aussi (r(v) = 0,37-0,64, σ 0,43-1,01) ; **L = 40° ne tient pas au Sud**
  (r(v) = −0,09 à 0,15 : les continents du Sud sont étroits). r = 1/2 à 2 / jour change σ(v̂) de 0,5-0,8 à 0,5-1,0,
  peu la corrélation. Fourchettes retenues : **L de 10 à 20°, r de 1/2 à 2 / jour**.
- **Le contrôle** (le même modèle de vent appliqué à la pression observée p*) retrouve v* avec r = 0,37-0,86 hors de
  l'équateur, mais 1,3 à 2,4 fois trop fort : le frottement linéaire ne rend pas tout le freinage de la couche de
  surface. La loi, qui ne voit qu'une partie de p*, tombe en dessous ; les deux défauts se compensent en partie.
- **L'équateur (0-10°) est hors de la loi** : r(u) = −0,54 à 0-5° Nord, σ(v̂) le double de l'observé (f → 0 : le vent
  descend la pente de pression, freiné par le seul frottement). La circulation de Walker y tient aux mers, pas aux
  terres.

## Le mécanisme (choix de Claude, 2026-12-17, à renverser par l'utilisateur s'il veut)

- **Une pression stationnaire tirée des terres du globe**, p* = A(|φ|) · terres*, avec la loi A mesurée sur la Terre
  (table par bande de 5°, celle du Nord : c'est le seul hémisphère qui a des terres à toutes les latitudes ; le Sud la
  confirme à 15-40° à 1,5 hPa près), interpolée linéairement entre les centres des bandes. terres* : la part de terres
  de la maille (altitude > 0, grille de 0,75° de la grille d'humidité), lissée sur ±L° de longitude et ±5° de
  latitude, moins sa moyenne de rangée : le même opérateur que la mesure.
- **Le vent qui en découle** par l'équilibre de Coriolis, de la pression et du frottement linéaire, calculé comme sur
  une Terre qui aurait les terres de Cairn (rayon et rotation de la Terre : l'équivalence d'échelle de SEC garde les
  angles et les durées), puis ramené à l'unité du modèle par le rapport des moyennes du vent zonal :
  k = 0,715 (la moyenne du vent du modèle) / 2,90 m/s (la moyenne du vent zonal de la Terre, sig995, pondérée par la
  surface) = 0,246 par m/s. Il s'ajoute au vent zonal `east_poleward(λ)`, inchangé.
- **L'étalon de vitesse de SEC** (`mean_magnitude`, qui fixe la pluie de base des terres par λρ = 1 600 km) devient la
  moyenne du vent total : sans cela, λρ ne serait plus 1 600 km (sur la Terre, le vent total moyen fait 1,27 fois le
  vent zonal moyen). C'est une conséquence de la même chose (le vent change), pas un second changement.
- **Ce qui ne change pas** : le plan (`wind(x, y)`, la simulation : au bit près) ; la remontée par trajets du globe
  (`wind_globe`, éteinte par défaut depuis HUM-2a : elle garde le vent zonal, noté) ; la subsidence (SUB-2, éteinte :
  elle lit toujours la divergence du vent zonal ; la divergence du vent stationnaire, qui mettrait la descente sur
  les hautes pressions des océans et des côtes ouest, est une autre chose, au registre).
- **Ce qui manque, noté** : l'équateur (hors de la loi), les mers chaudes et froides (les côtes ouest arides de la
  Terre tiennent aussi aux courants froids et à la subsidence : le vent seul **ne les asséchera pas**, il y amène de
  l'air de mer le long de la côte), le relief (pas de blocage des vents par les chaînes), la saison (HUM-2b).

## Mesure 3 — le vent stationnaire sur les terres de Cairn (observation seule, rien de branché)

Code : `crates/worldgen/src/stationary_wind.rs` (le mécanisme ci-dessus, `WindConfig::stationary` éteint), instrument
`crates/worldgen/examples/vent.rs loi` (le calcul de `terre.py` sur la grille du globe), 4 seeds (42, 7, 1337, 2024).

Prédictions (écrites avant) :
- **C1** : à 15-35°, σ(v*) = 0,8 à 2,5 m/s (la loi rend 0,6-0,8 fois les 1,6-1,9 m/s de la Terre à sa part de terres) ;
  r(v*, pente des terres) ≤ −0,5 (ici tout le vent stationnaire vient des terres ; sur la Terre, −0,35 à −0,49). Un
  globe à peu de terres dans une bande y a un σ plus faible.
- **C2** : la magnitude moyenne du vent total vaut 1,05 à 1,30 fois celle du vent zonal (Terre : 1,27).

### Résultat (`out/vlo/loi_cairn_L20_r1.txt`)

| \|lat\| | terres (4 seeds) | σ(v*) m/s | r(v*, pente) | Terre : σ(v*), r |
|---|---|---|---|---|
| 0-5° | 0,13-0,43 | 1,3-2,2 | 0,18-0,28 | 1,6 ; 0,1 |
| 15-20° | 0,23-0,43 | 1,2-1,4 | −0,69 à −0,85 | 1,9 ; −0,35 |
| 25-30° | 0,22-0,44 | 1,0-1,4 | −0,95 à −0,98 | 1,8 ; −0,49 |
| 30-35° | 0,13-0,42 | 0,6-0,95 | −0,86 à −0,95 | 1,6 ; −0,41 |
| 55-60° | 0,22-0,41 | 1,3-1,7 | +0,99 | 1,1 ; +0,47 |

- **C1 tient**, sauf la seed 7 à 30-35° (0,59 m/s, 13 % de terres : le cas prévu). Le vent stationnaire de Cairn a
  l'amplitude de celui de la Terre à 0,6-0,9 près à 15-35°, plus à 50-75° ; il suit les terres presque parfaitement
  (|r| ≈ 0,9-1 : il n'a pas d'autre source).
- **C2 tient** : vent total / vent zonal = 1,18-1,25 (Terre 1,27).

## Témoin (code en service, le vent stationnaire éteint ; `out/vlo/bandes_temoin.txt`)

`vent bandes`, 4 seeds : la **cohérence d'orientation** des contours de h sur les terres de 10-60° (tenseur de
structure de ∇h par bande de 5° de chaque hémisphère ; 1 = tous parallèles, les bandes droites), R² de la latitude
(bandes de 1°) pour p et h, p moyen des terres et part sous 0,25, p moyen des côtes ouest et est.

| seed | cohérence | R²lat(p) | p moyen | p < 0,25 | côtes O / E 10-25° | 25-40° | 40-60° | grille (s) |
|---|---|---|---|---|---|---|---|---|
| 42 | 0,537 | 0,154 | 0,471 | 0,307 | 0,47 / 1,02 | 0,75 / 0,66 | 0,95 / 0,57 | 12,6 |
| 7 | 0,366 | 0,173 | 0,730 | 0,039 | 0,65 / 1,17 | 0,84 / 0,83 | 1,07 / 0,75 | 10,6 |
| 1337 | 0,619 | 0,153 | 0,702 | 0,013 | 0,76 / 1,01 | 0,85 / 0,71 | 0,94 / 0,62 | 10,2 |
| 2024 | 0,624 | 0,329 | 0,594 | 0,173 | 0,63 / 0,98 | 0,79 / 0,68 | 0,94 / 0,73 | 30,1 (machine chargée) |

R² de la latitude est déjà bas (0,15-0,33) : la distance à la mer porte la plupart de la variance ; il mesure mal les
bandes obliques. La cohérence d'orientation les vise : elle est la grandeur du reproche.

## Le changement : le vent stationnaire en service sur le globe

La grille d'humidité (`HumidityGrid::build_with`, nouvel argument `extra(lat, lon)`) ajoute le vent stationnaire au
vent zonal en chaque maille ; l'étalon de vitesse de SEC devient la moyenne du vent total ; `WindConfig::stationary`
allumé par défaut (le plan ne le lit pas). Test `le_vent_ajoute_porte_l_air_de_la_mer` (un vent ajouté de 0,5 vers le
nord porte l'air de la mer sur une terre plate : h décroît de keep^(L / 2 km), à 2 % près) : **rouge vu** en
neutralisant l'ajout (h = 0, attendu 0,67), vert rétabli.

### Prédictions (écrites avant la mesure ; centre L = 20°, r = 1 / jour ; bouts L = 10°, r = 1/2 et 2)

- **V1** (la grandeur du reproche) : la cohérence d'orientation des contours de h baisse d'au moins 0,10 sur chaque
  seed (témoin 0,37-0,62). Réfuterait : une baisse de moins de 0,05 sur deux seeds ou plus.
- **V2** : sans subsidence, les terres subtropicales sont des basses pressions où l'air des océans converge : la part
  des terres sous p = 0,25 baisse de 0,05 à 0,20 sur les seeds 42 et 2024 (0,307, 0,173) ; 7 et 1337 restent sous
  0,05. Réfuterait : une hausse sur l'une des deux.
- **V3** : à 25-40°, le p moyen des deux côtes monte d'au moins 0,05 (l'air diverge des hautes pressions des océans
  vers les terres) ; l'écart côte est − côte ouest reste entre −0,10 et +0,10 (le vent seul ne fait pas les côtes
  ouest arides de la Terre : il y faut la subsidence et les courants froids).
- **V4** : le p moyen des terres monte de 0 à 0,10.
- **V5** : le coût de la grille reste à ±20 % (le vent stationnaire se calcule en moins d'une demi-seconde).
- **V6** : aux bouts, chaque grandeur bouge dans le même sens qu'au centre.
- **Seuil de décision** : V1 tenue au centre et aux bouts → le mécanisme se montre à l'utilisateur sur les cartes des
  4 seeds ; V1 réfutée → la cohérence ne vient pas du vent zonal, et la cause des bandes droites est à relire avant
  tout réglage.

### Mesures (VM ; binaire `out/vlo/vent_vlo`, code de ce commit ; `scripts/vlo/bancs.sh`, `out/vlo/bancs/`)

| seed | cohérence témoin → centre (L10, r½, r2) | p < 0,25 témoin → centre (L10, r½, r2) | p moyen | côtes O / E 25-40° | grille (s) |
|---|---|---|---|---|---|
| 42 | 0,537 → 0,443 (0,404, 0,429, 0,455) | 0,307 → 0,484 (0,485, 0,498, 0,434) | 0,471 → 0,356 | 0,75 / 0,66 → 0,75 / 0,72 | 16,9 → 44,0 (machine chargée), 12,1-12,5 aux bouts |
| 7 | 0,366 → 0,329 (0,334, 0,338, 0,312) | 0,039 → 0,206 (0,216, 0,198, 0,184) | 0,730 → 0,547 | 0,84 / 0,83 → 0,82 / 0,88 | 12,4 → 12,7 |
| 1337 | 0,619 → 0,554 (0,490, 0,546, 0,560) | 0,013 → 0,072 (0,086, 0,094, 0,054) | 0,702 → 0,612 | 0,85 / 0,71 → 0,77 / 0,79 | 10,9 → 9,8 |
| 2024 | 0,624 → 0,548 (0,486, 0,533, 0,565) | 0,173 → 0,299 (0,295, 0,318, 0,245) | 0,594 → 0,463 | 0,79 / 0,68 → 0,75 / 0,79 | 13,3 → 12,8 |

- **V1 réfutée en grandeur** : la cohérence baisse sur les 4 seeds et aux 4 réglages, mais de 0,04 à 0,09 au centre
  (0,03 à 0,14 aux bouts, L = 10° le plus fort), pas de 0,10. Le critère de réfutation (moins de 0,05 sur deux seeds)
  n'est pas atteint (la seed 7 seule) : le sens tient, l'ampleur non.
- **V2 réfutée** : le sens est inverse ; la part des terres sous p = 0,25 **monte** de 0,06 à 0,18 sur les 4 seeds
  (42 : 0,31 → 0,48 ; 7 : 0,04 → 0,21), aux 4 réglages.
- **V3 en partie** : à 25-40°, l'écart côte est − côte ouest passe de −0,01 à −0,14 au témoin à +0,02 à +0,06 (dans
  ±0,10, comme prévu ; le sens de la Terre, faible) ; mais les côtes ne montent pas de 0,05 (−0,08 à +0,06).
- **V4 réfutée** : le p moyen des terres **baisse** de 0,09 à 0,18.
- **V5 tient** (hors la mesure de la seed 42 au centre, sur une machine chargée : 12,1-12,5 s aux bouts).
- **V6 tient** : aux bouts, tout bouge dans le sens du centre.
- **Lecture** (à vérifier) : deux causes possibles de l'assèchement, mêlées dans ce changement. (1) L'étalon de vitesse
  monte de 18 à 25 % (le vent total), et la pluie de base par pas avec lui, partout ; là où le vent stationnaire
  ralentit le vent zonal (il s'y oppose), l'air sèche plus vite qu'avant sur la même distance. (2) La circulation
  autour des terres : à 30°, f vaut six fois r ; le vent stationnaire tourne autour des continents (cyclonique autour
  des terres basses) plus qu'il n'y entre : de longs trajets sur terre, et le flux vers le pôle le long des côtes est
  remplace en partie l'alizé qui y entrait de face. La mesure suivante sépare (1) : l'étalon gardé au seul vent zonal.

### Séparer l'étalon, et où sèchent les terres (binaire `out/vlo/vent_vlo2`, `out/vlo/bancs2/` ; cartes `out/globe_<seed>_vlo<0|1>_eqr.png`)

Part des terres sous p = 0,25 par bande de 10° de |latitude| (0-10, 10-20, …, 60-70°) :

| seed | témoin | vent stationnaire, étalon gardé au vent zonal | vent stationnaire (centre) |
|---|---|---|---|
| 42 | 0,09 0,27 0,42 0,36 0,41 0,37 0,37 | **0,65** 0,34 0,28 0,31 0,49 0,45 0,46 | **0,70** 0,42 0,35 0,36 0,54 0,49 0,52 |
| 7 | 0,02 0,07 0,07 0,03 0,00 0,00 0,01 | **0,54** 0,18 0,05 0,00 0,00 0,04 0,03 | **0,58** 0,21 0,08 0,00 0,00 0,09 0,06 |
| 1337 | 0,00 0,02 0,02 0,02 0,02 0,02 0,00 | 0,00 0,00 0,07 0,02 0,12 0,06 0,00 | 0,01 0,01 0,09 0,14 0,20 0,12 0,00 |
| 2024 | 0,04 0,15 0,40 0,37 0,10 0,00 0,00 | **0,62** 0,21 0,27 0,24 0,10 0,00 0,00 | **0,64** 0,27 0,37 0,32 0,13 0,00 0,00 |

- **L'assèchement est surtout à l'équateur** (0-10° : de 0,02-0,09 à 0,54-0,70 sur trois seeds), là où la loi ne tient
  pas sur la Terre (mesure 2 : r(u) = −0,54, σ double à 0-5°). À f → 0, le vent stationnaire descend la pente de
  pression : la loi met les terres de l'équateur plus hautes (A = +1,2 à +1,5 hPa), l'air en sort vers la mer et
  l'air de mer n'y entre plus. Sur la Terre, les terres de l'équateur sont sous l'ascendance (forêts) ; leur écart en
  longitude tient aux mers (Walker), que le modèle n'a pas.
- **L'étalon compte peu** : le garder au vent zonal rend 0,04 à 0,08 de terres hors du désert ; l'assèchement de
  l'équateur reste. Hors de 0-10°, le vent stationnaire seul, étalon gardé, assèche à 20-30° un peu moins que le
  témoin (42 : 0,42 → 0,28 ; 2024 : 0,40 → 0,27) et mouille un peu moins 40-70° (42 : 0,37-0,41 → 0,45-0,49).
- **Sur les cartes** (seed 42, couche de l'humidité) : les traînées obliques droites des deux continents de l'ouest
  et du nord ont disparu ; le continent de l'équateur est devenu un désert.

## Après le point de cap : l'équateur exclu (décision de l'utilisateur, 2026-12-17)

Le vent stationnaire est multiplié par w(|φ|) = 0 sous 5°, 1 au-dessus de 15°, linéaire entre les deux : la loi est
mesurée de 15 à 65° (mesure 2) ; sous 10°, elle ne rend pas le vent de la Terre. Les bornes sont un choix de Claude
(la bande où la loi échoue sur la Terre, 0-10°, et la première où elle tient, 15-20°).

### Prédictions (écrites avant la mesure)

- **W1** : à 0-10°, la part des terres sous p = 0,25 revient au témoin à 0,10 près (42 : 0,09 ; 7 : 0,02 ;
  1337 : 0,00 ; 2024 : 0,04). Réfuterait : plus de 0,15 au-dessus du témoin sur une seed.
- **W2** : la baisse de la cohérence d'orientation reste celle du centre à 0,02 près (elle se mesure à 10-60°).
- **W3** : de 20 à 70°, la part sous 0,25 reste celle du centre à 0,05 près, bande par bande.

### Mesures (VM ; binaire `out/vlo/vent_vlo3`, code de ce commit ; `scripts/vlo/bancs.sh`, `out/vlo/bancs3/` ; cartes `out/globe_<seed>_vlo2_eqr.png`)

| seed | cohérence témoin → centre (L10, r½, r2) | p < 0,25 à 0-10° : témoin → centre (avant l'effacement) | p < 0,25 des terres : témoin → centre | p moyen |
|---|---|---|---|---|
| 42 | 0,537 → 0,428 (0,398, 0,429, 0,428) | 0,09 → 0,34 (0,70) | 0,307 → 0,384 | 0,471 → 0,411 |
| 7 | 0,366 → 0,362 (0,377, 0,375, 0,349) | 0,02 → 0,14 (0,58) | 0,039 → 0,094 | 0,730 → 0,630 |
| 1337 | 0,619 → 0,565 (0,498, 0,563, 0,564) | 0,00 → 0,00 (0,01) | 0,013 → 0,064 | 0,702 → 0,632 |
| 2024 | 0,624 → 0,551 (0,499, 0,543, 0,569) | 0,04 → 0,18 (0,64) | 0,173 → 0,198 | 0,594 → 0,524 |

- **W1 réfutée sur la seed 42** (+0,25 à 0-10°, seuil 0,15) ; tient sur les trois autres (+0,00 à +0,14).
  L'effacement rend aux terres de l'équateur la moitié à quatre cinquièmes de ce que le vent stationnaire leur avait
  pris ; le reste vient de l'air qui y arrive de 10-20° par les alizés, après un trajet sous le vent stationnaire, et
  de l'étalon (+18-25 % de pluie de base par pas).
- **W2 réfutée sur la seed 7** (la baisse de cohérence passe de 0,037 à 0,004 ; ses bandes obliques étaient à 10-15°) ;
  tient sur les trois autres (à 0,015 près).
- Test `le_vent_stationnaire_s_efface_a_l_equateur` : **rouge vu** sans le poids (2,45 m/s sous 5°), vert rétabli.
- **W3 tient** : de 20 à 70°, chaque bande reste celle d'avant l'effacement à 0,03 près.
- **Bilan sur les cartes** : les traînées obliques et droites de l'humidité ont disparu sur les quatre seeds ; les
  déserts suivent l'intérieur des continents et les côtes plutôt que des droites. Les terres sèchent un peu
  (p moyen −0,06 à −0,10 ; part sous 0,25 +0,02 à +0,08).

## Ce que j'ai pu manquer (VLO)

- **La loi vient d'un seul hémisphère et d'une seule Terre** : la table A(|φ|) est celle du Nord, dont la forme tient
  à deux grands océans et deux grands continents ; sur un globe dont les terres sont réparties autrement (beaucoup de
  petites îles, un continent polaire), la régression d'une Terre ne dit rien de sûr. La loi n'a été vérifiée qu'à
  partir de ses propres entrées (C1 : |r| ≈ 0,9-1 sur Cairn, il n'y a pas d'autre source).
- **La moyenne annuelle d'une circulation saisonnière** : les anticyclones subtropicaux sont surtout un phénomène
  d'été (moussons), les dépressions subpolaires d'hiver ; la loi annuelle les additionne. HUM-2b (la saison) devra
  remplacer cette moyenne, pas s'y ajouter.
- **La subsidence n'a pas suivi** : SUB-2 lit toujours la divergence du vent zonal ; avec le vent stationnaire, l'air
  diverge sur les hautes pressions des océans et des côtes ouest, où la Terre a ses déserts côtiers. C'est la moitié
  du mécanisme des côtes ouest arides, absente ici (V3 : l'écart est − ouest n'a bougé que de +0,03 à +0,13).
- **La cohérence d'orientation** mesure les contours de h à 10-60° ; elle voit aussi les côtes (un continent allongé
  donne des contours parallèles sans aucun vent) : sa baisse (0,00 à 0,11) sous-estime peut-être ce que les cartes
  montrent (les traînées obliques ont disparu).
- **Les voisins non rebranchés** : la remontée par trajets du globe (`humidity::humidity_globe`, `wind_globe`, éteinte
  par défaut), le second compteur de la grille (`humidity_grid::random_walks`) et les instruments de `humidite.rs`
  (netteté, ombres, plaines) lisent le vent zonal seul ; ils ne concordent plus avec la grille quand le vent
  stationnaire est en service.
- **Le régime** : 4 seeds, la grille de 0,75°, moyenne annuelle ; pas de mesure du coût sur la Pi.

## Contre-lecture (contradicteur, 2026-12-17) et réponses

1. **Le frottement est peut-être trop faible** (r/f ≈ 0,16 à 30°, 9° entre le vent et les isobares : le vent tourne
   autour des continents plus qu'il n'y converge ; le contrôle sort 1,3-2,4 fois trop fort ; la part sous 0,25 baisse
   avec r). **Accepté, mesuré sur la Terre** (`out/vlo/loi_L20_r{2,4,8}.txt`, Nord, 15-55°) : le contrôle (vent tiré de
   la pression observée) rend σ(v*) à 1,43-2,50 fois à r = 2, 1,23-2,44 à r = 4, 0,86-2,10 à r = 8 ; la loi garde
   r(v) = 0,3-0,6 et σ 0,7-1,5 à r = 2-8. Aucun r ne rend l'amplitude partout. L'angle réel entre vent de surface et
   isobares (15-30° sur mer, 30-45° sur terre, à sourcer) donnerait r ≈ 2-4 / jour à 30° : le bas de la fourchette
   retenue (1/2) est sans doute hors du réel, le centre (1) en dessous. Au bout r = 2 déjà mesuré, les déserts sont
   moins étendus qu'au centre (42 : 0,350 contre 0,384 ; 2024 : 0,143 contre 0,198). → **au registre, en tête**
   (`VLO-2`) : sourcer l'angle, puis le frottement selon la surface (mer, terre).
2. **Le second compteur ne concorde plus** (`random_walks`, les instruments de `humidite.rs` lisent le vent zonal).
   **Accepté, noté** (« Ce que j'ai pu manquer ») : au registre avec `VLO-2`, test rouge d'abord.
3. **La cohérence ne prouve pas la disparition des bandes** (toute perturbation la fait baisser ; dominée par les
   côtes). **Accepté** : la conclusion repose sur les cartes, jugées par l'utilisateur ; le placebo (un vent de même σ
   décorrélé des terres) au registre avec `VLO-2`.
4. **Une porte du calme qui renaît** là où les deux vents s'opposent (25-35°). **Noté** : non mesuré ; à l'instrument
   de `VLO-2` (variation de p contre variation de |v|).
5. **Seed 42 à 0-10°, l'étalon non séparé après l'effacement ; une rampe choisie après avoir vu le désert.**
   **Accepté en partie** : la rampe est une décision de l'utilisateur sur une loi mesurée hors de son domaine (pas une
   impossibilité physique, notée comme telle) ; si `VLO-2` donne un frottement plus fort, elle se rejuge.
6. **L'étalon par seed plutôt que fixe** (1,18-1,25 selon les terres). **Noté** : un facteur fixe (1,27, la Terre)
   et le vent de la longueur de recyclage (flux de colonne) se jugent dans `VLO-2`.
7. **Les hautes latitudes** (A à 80-90° tiré de la pression réduite au niveau de la mer, lissage en degrés de
   longitude près du pôle). **Noté** : sans effet sur les biomes (le froid y décide) ; à l'instrument de `VLO-2`. Et
   C1 (|r| ≤ −0,5) est vrai par construction : retiré des preuves.
8. **Le plan au bit près non rejoué ; `wind_globe` reste zonal.** Le plan ne lit ni la grille ni le vent stationnaire
   (`WindField::wind` inchangé) : au bit près par construction, T0 non rejoué ; tests de `cairn-worldgen` verts en
   release à `95c0961` (43 + 6). `wind_globe` zonal : au registre (la simulation du globe, J2-d, devra lire le vent total).

## Bilan de VLO (clos le 2026-12-17)

- **Mesuré sur la Terre** : le vent de surface varie avec la longitude autant que sa moyenne zonale ; une loi « terres
  → pression → vent » (table A(|φ|), frottement linéaire) le retrouve à 15-35° (r = 0,4-0,55, la moitié à huit
  dixièmes de l'amplitude) ; elle ne tient pas à 0-10°.
- **En service sur le globe** : le vent stationnaire s'ajoute au vent zonal dans la grille d'humidité, effacé de 15° à
  5° (décision de l'utilisateur) ; l'étalon de SEC compte le vent total. Les traînées obliques et droites ont disparu
  des cartes des 4 seeds ; la cohérence d'orientation baisse de 0,00 à 0,11 ; les terres sèchent un peu (part sous
  p = 0,25 : +0,02 à +0,08).
- **Réfutations** : V1 (en grandeur), V2 et V4 (les terres sèchent au lieu de se mouiller), W1 (seed 42), W2 (seed 7).
- **Au registre** : `VLO-2` (le frottement sourcé, le second compteur, le placebo, l'étalon fixe, le calme, les
  hautes latitudes) ; la subsidence lue sur la divergence du vent total (avec HUM-2b) ; `wind_globe` (J2-d).
