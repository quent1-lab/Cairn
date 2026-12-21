# EAU — une seule échelle de temps pour l'eau du globe

Ouvert le 2026-12-20 au point de cap de NEI (décision de l'utilisateur, « Suspendre NEI, l'eau d'abord », la
recommandation ; `NEI.md`, « Point de cap »). Type B (règle 11) : la durée de l'eau dans l'air du globe est fausse par
construction et se contredit.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-21 (décision de l'utilisateur au point de cap après EAU-b : b2 gardé, deux mesures, clore ; EAU-c fait, pas de commit sur la pluie de base) ; suite : NEI reprend ; `ORO` et `BIO` au registre
- **Sert** : J2 (le globe), J2-c (le climat vrai) ; la pluie en mm que demandent la neige (NEI), l'eau des sols et les
  rivières.
- **Ouvert le** : 2026-12-20
- **Échéance** : 2026-12-27
- **Critère de fin** : (1) la vitesse du transport de la vapeur |Q| / W sur la Terre, transport par les perturbations
  compris, et la longueur de recyclage qui s'en déduit, mesurées ou sourcées ; (2) la durée du pas et la pluie de base
  du globe tirées de ces mesures (une seule échelle de temps pour le mélange et la pluie), la part de désert et la
  pluie en mm des terres jugées sur 4 seeds contre la Terre (GPCP, bandes), seuils écrits avant ; (3) le réglage
  gardé, plan au bit près, ou le mécanisme manquant nommé et une question « point de cap ».
- **Chaîne** : J2 → J2-c → EAU
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : befdad22 (2026-12-21, après EAU-b ; avant : 9cdce7a8, après EAU-a ; 2aa207e4, ouverture)
- **Dérogations** : 2026-12-21, après EAU-a (garde-fou : prédictions réfutées, C1 à C3), décision de l'utilisateur « Continuer » (la recommandation) : b1 puis b2 mesurés sur 4 seeds, un commit chacun ; garder ou non 1 600 km se tranche ensuite sur les cartes ; échéance et profondeur inchangées. 2026-12-21, après EAU-b (garde-fou : prédictions réfutées, B3, D2, D3 en partie), décision de l'utilisateur « b2, 2 mesures, clore » (la recommandation) : b2 gardé (λρ = 3 392 km mesurée remplace 1 600 km) ; deux mesures sans banc (le temps de vidange effectif des terres, relief compris ; les biomes reclassés sur h ou en mm), un commit si la première confirme le double compte du relief ; puis clore EAU et reprendre NEI ; les déserts vont à BIO et à PLU ; échéance et profondeur inchangées.

## Ce qui est su (NEI-a, 2026-12-20, `b8280c37` ; détail dans `NEI.md`)

- Portée en mm (P = W_mer × `base_rainout` × p / Δt), la pluie des terres du globe vaut **4,7 fois** celle de la Terre
  (2,8 à 10,1 selon la bande ; 20-30° la plus forte) : le globe vide l'eau de l'air des terres en **1,3 jour**, la
  Terre en 6 à 18 jours (W / P) ; le même modèle garde **τ = 8,9 jours** pour le mélange (Δt = τ / 100 = 2,1 h, choix de
  Claude de HUM-2a, non sourcé). Seul le rapport u / λρ est contraint par W / P (identité, contre-lecture de NEI).
- Sur la Terre (NCEP R1, écoulement moyen de chaque mois seul) : |Q| / W ≈ 2,7 m/s sur les terres, 5,0 sur la sphère ;
  λρ = W u / E ≈ 2 800 km sur les terres ; tous deux sans doute trop bas (perturbations absentes, niveaux sous le sol,
  déserts écartés par E > 0,2).
- Les déserts de SEC (λρ = 1 600 km, décision de l'utilisateur) tiennent peut-être à ce désaccord : un mélange par pas
  plus fort (u plus lent, Δt plus long) les effaçait dans la première version de SEC.

## Premières étapes (proposées par la contre-lecture de NEI)

1. Les deux compteurs dans `globe_pluie_mm` : h × W_mer contre W des terres de la Terre, et P contre GPCP, par bande ;
   p / h (la part orographique) ; le vent des terres du modèle (son |v| médian contre la sphère).
2. Le transport complet : q, u, v de R1 à 4 relevés par jour sur un an (quelques Go ; ou le u de van der Ent et
   Savenije 2011 sourcé), W intégré depuis la pression de surface et comparé à `pr_wtr`.
3. Prédictions écrites, puis la part de désert et la pluie en mm sur 4 seeds pour (N = 100, 1 600 km), (N tiré de u,
   1 600 km), (N tiré de u, λρ tiré de la Terre) : un changement par commit.

## EAU-a — les compteurs du modèle (2026-12-20)

### Lecture (code `471a26e6`)

Le modèle a trois grandeurs de l'eau, deux réglées : la durée du pas Δt (`eddy_residence_steps` = 100, Δt = τ / 100),
qui fait la vitesse de l'air (un pas de 4 km du globe, ≈ 83 km de la Terre, au vent de 1) et le mélange par pas
(σ₁ ∝ √Δt) ; la pluie de base `base_rainout` = 4 km × v̄ / (ρ λρ s) (SEC). Le transport par les tourbillons n'est
**pas** dans l'advection : c'est la diffusion D = 1,16·10⁶ m²/s (HUM-2a, sourcée). Le pendant de la vitesse du modèle
sur la Terre est donc **le transport par l'écoulement moyen** (`transport.py`, NEI-a : 5,0 à 5,5 m/s sur la sphère,
2,7 à 3,3 sur les terres), pas le transport complet ; et le temps de vidange T_P = Δt / `base_rainout` = ρ λρ / u ne
dépend pas du partage entre u et λρ (identité de la contre-lecture de NEI : T_P = ρ W / E). **Écart par construction
relevé** : SEC prend v̄ **de la sphère** (choix de Claude) avec un λρ **des terres** (van der Ent et Savenije, W u / E
avec le u des terres) ; sur la Terre, le u des terres vaut 0,54 fois celui de la sphère (2,7 / 5,0). Si le vent des
terres du modèle ne ralentit pas autant, ses terres sèchent sur une longueur plus courte que λρ ne le dit.

### Prédictions (écrites avant la mesure)

- **C1** : l'eau de l'air des terres du modèle portée en mm, h × W_mer(lat), vaut **0,5 à 0,8** fois celle des terres
  de la Terre (`pr_wtr` de R1, terres) dans chaque bande de 0° à 60° (contre-lecture de NEI, point 2, déduit, non
  mesuré). Réfutée si une bande sort de 0,4-1,0.
- **C2** : p / h, la part de la pluie qui vient du relief et du mouvement vertical, médiane **0,9 à 1,4** par bande.
- **C3** : la magnitude du vent total (zonal annuel et stationnaire) sur les terres du modèle, médiane pondérée par
  l'aire, vaut **0,8 à 1,2** fois l'étalon v̄ de SEC (moyenne de la sphère). Réfutée sous 0,7 (le modèle ralentirait
  ses terres comme la Terre, 0,54).
- **Seuil de décision** : si C3 ≥ 0,8, la vitesse de l'air des terres du modèle (7,8 m/s × C3) est 2,5 à 3,5 fois
  celle de la Terre ; EAU-b prend alors Δt de la vitesse de l'écoulement moyen de la sphère (pendant de v̄) et la pluie
  de base de T_P = ρ W / E des terres, mesurées sur R1 et GPCP (une seule échelle de temps), λρ du modèle s'en déduit
  et la question de garder 1 600 km va à l'utilisateur avec les cartes. Si C3 < 0,7, l'écart vient de λρ seul.
- **Régime** : 4 seeds (7, 42, 1337, 2024), réglage en service, vent annuel (c = 0 : la grille moyenne trois moments
  de l'année, l'instrument lit le vent de l'année), mailles de terre de 0,75° sous 70°.

### Mesures (2026-12-20, code `471a26e6` + l'instrument : colonne v et v̄ dans `globe_pluie_mm`)

`scripts/eau/compteurs.py` (sortie `out/eau/compteurs.txt`, non suivie) ; v̄ de SEC (vent total, stationnaire compris) :
0,821 / 0,837 / 0,826 / 0,851 (seeds 7 / 42 / 1337 / 2024). Médianes pondérées par l'aire :

| \|lat.\| | W terres Terre (mm) | h × W_mer (7 / 42 / 1337 / 2024) | C1 | p / h | C3 = v terres / v̄ |
|---|---|---|---|---|---|
| 0-10° | 40,1 | 12,4 / 8,8 / 23,1 / 12,0 | 0,30 | 1,40-1,55 | 0,45-0,58 |
| 10-20° | 29,5 | 12,9 / 8,8 / 19,0 / 15,6 | 0,48 | 1,22-1,39 | 0,60-0,77 |
| 20-30° | 19,7 | 17,6 / 8,2 / 16,2 / 8,6 | 0,63 | 0,95-1,11 | 0,71-0,89 |
| 30-40° | 15,5 | 15,3 / 6,3 / 8,4 / 7,5 | 0,51 | 0,88-1,10 | 0,48-0,61 |
| 40-50° | 13,5 | 8,6 / 2,8 / 4,6 / 8,8 | 0,49 | 1,25-1,53 | 0,48-0,73 |
| 50-60° | 11,8 | 3,8 / 1,7 / 5,3 / 5,0 | 0,37 | 1,45-1,83 | 0,51-0,84 |
| 60-70° | 9,0 | 2,7 / 1,0 / 3,8 / 3,0 | 0,31 | 1,38-1,50 | 0,63-1,01 |

Toutes terres : C3 médiane 0,56-0,69, moyenne pondérée 0,63-0,77.

- **C1 réfutée** : l'air des terres du modèle porte **0,30 à 0,63** fois l'eau de celui de la Terre (prédit 0,5-0,8) ;
  le plus sec à l'équateur (0,30) et au nord (0,31-0,37). Le globe fait pleuvoir trop vite un air **deux à trois fois**
  trop sec.
- **C2 réfutée en partie** : p / h vaut 0,88-1,11 de 20° à 40°, mais 1,22-1,55 sous 20° (l'ascendance) et 1,25-1,83 de
  40° à 70° (le relief) : prédit 0,9-1,4.
- **C3 réfutée** : le vent des terres du modèle vaut **0,56-0,69** fois v̄ (prédit 0,8-1,2) : le modèle ralentit ses
  terres presque comme la Terre (transport de l'écoulement moyen : 3,32 / 5,47 = 0,61 en moyenne des mois, 0,54 en
  vecteur de l'année). L'écart de SEC (v̄ de la sphère, λρ des terres) existe mais vient de la Terre, non du modèle :
  λρ = 1 600 km au v̄ de la sphère fait, au vent des terres, **≈ 1 050 km** de séchage le long du vent (0,66 × 1 600),
  quand la Terre mesure 2 800-3 400 km.
- **La vitesse du modèle, recalculée** : un pas vaut 4 km × R_Terre / R = 83,4 km de la Terre, Δt = 8,9 j / 100 = 2,14 h,
  soit u = 10,8 × v̄ m/s : **9,0 m/s sur la sphère** au v̄ du vent total (les 7,8 m/s de HUM-2a lisaient le v̄ du vent
  zonal seul, 0,715), ≈ 6 m/s sur les terres. La Terre : 5,47 sur la sphère, 3,32 sur les terres (écoulement moyen de
  chaque mois). **Le modèle va 1,65 fois trop vite sur la sphère, 1,8 fois sur les terres** ; il vide ses terres en
  T_P = 1,3 jour quand la Terre met ρ λρ / u = 0,65 × 3 392 km / 3,32 m/s = **7,7 jours** (moyenne des mois ; 7,9 en
  vecteur de l'année ; l'identité donne ρ W / E, sans le partage entre u et λρ).
- **Le transport par les perturbations n'est pas à mesurer pour le modèle** (lecture, ci-dessus) : il y est la
  diffusion D, sourcée à part ; la pluie de base ne dépend que de T_P = ρ W / E. Le critère (1) est tenu par
  l'écoulement moyen (pendant de l'advection du modèle) et par l'identité ; le téléchargement de R1 à 4 relevés par
  jour n'est pas fait (choix de Claude).

### Suite : EAU-b, deux changements, un par commit

- **b1** : la durée du pas tirée de la vitesse de la vapeur de la Terre (5,47 m/s, écoulement moyen de chaque mois, la
  sphère, pendant de v̄) : Δt = 83,4 km × v̄ / 5,47 m/s ≈ 3,5 h, ≈ 61 pas par τ ; σ₁ × 1,28 ; la pluie de base ne change
  pas (elle ne dépend pas de Δt), T_P × 1,65 (≈ 2,2 jours).
- **b2** : la pluie de base tirée de T_P = ρ λρ / u des terres de la Terre (λρ = 3 392 km, u = 3,32 m/s : 7,7 jours) :
  `base_rainout` = Δt / T_P, ≈ 0,019 au lieu de 0,067 ; λρ du modèle au v̄ de la sphère ≈ 5 600 km. **Change la décision
  de l'utilisateur de SEC (1 600 km)** : se tranche au point de cap sur les cartes.

## EAU-b1 — la durée du pas tirée de la vitesse de la vapeur

### Prédictions (écrites avant la mesure ; témoin : `471a26e6` + l'instrument, colonne b du biome)

Le changement : `HumidityConfig::vapour_speed` = 5,47 m/s ; sur le globe, `eddy_residence_steps` = τ / Δt avec
Δt = 83,4 km × v̄ / u, soit N = 50,4 / v̄ ≈ **59 à 61 pas** par τ (100 avant) ; la pluie de base ne bouge pas. Choix non
sourcés : la moyenne des mois plutôt que le vecteur de l'année (4,95 m/s : N ≈ 54-56), le transport de 1 000 à 300 hPa
avec les niveaux sous le sol.
- **B1** : σ₁ passe de 6,4 à **8,2-8,4 km** (× √(100 / N)) ; le test le vise par la vitesse (5,47 m/s au bit près).
- **B2** : la pluie des terres en mm baisse de 1,65 fois par Δt seul ; le rapport médian des bandes au modèle / Terre
  passe de 4,7 à **2,6-3,3** (h bouge peu). Réfutée hors de 2,2-3,8.
- **B3** : la part de désert des terres baisse de **20 à 60 %** (en relatif) sur chaque seed qui en a au moins 5 %
  (un mélange 1,65 fois plus fort par km parcouru) ; h moyen des terres monte de **0,02 à 0,08**. Réfutée si elle monte
  sur une seed, ou baisse de plus de 80 % (le mélange de la première version de SEC, σ₁ = 15 km, les effaçait).
- **Plan au bit près** (le changement ne lit que le globe) : T0 non touché.

**Témoin** (`out/eau/temoin.csv`, colonnes p, h, v identiques à la mesure d'EAU-a ; non suivi) : désert des terres
11,4 / 35,7 / 9,0 / 17,3 % (seeds 7 / 42 / 1337 / 2024), forêt 41,9 / 23,1 / 43,5 / 33,8 %, h moyen des terres 0,437 /
0,283 / 0,475 / 0,404 ; pluie en mm, rapport médian des bandes 4,69 (2,84 à 10,06).

### Mesures (2026-12-21, variante b1 : le code de ce commit ; `out/eau/b1.csv`, `b1_compteurs.txt`, `b1_mm.txt`)

| seed | N (pas par τ) | désert des terres témoin → b1 | forêt | h moyen des terres |
|---|---|---|---|---|
| 7 | 61,4 | 11,4 → 7,9 % (− 31 %) | 41,9 → 47,8 % | 0,437 → 0,446 |
| 42 | 60,3 | 35,7 → 30,5 % (− 15 %) | 23,1 → 26,5 % | 0,283 → 0,287 |
| 1337 | 61,1 | 9,0 → 5,4 % (− 40 %) | 43,5 → 49,6 % | 0,475 → 0,490 |
| 2024 | 59,2 | 17,3 → 13,1 % (− 24 %) | 33,8 → 40,4 % | 0,404 → 0,417 |

Pluie en mm, rapport modèle / Terre par bande : 2,34 / 4,18 / 6,90 / 3,76 / 3,25 / 2,46 / 1,93 (0-10° à 60-70°),
médiane **3,25** (témoin 4,69). p / h monte de 0,1 à 0,2 dans chaque bande ; C1 de 0,02-0,03.

- **B1 tenue** : N = 59,2-61,4, σ₁ = 6,4 × √(100 / 60,3) = **8,2 km** ; le test vise 5,47 m/s au bit près (rouge
  avant : 7,75 m/s au v̄ du vent zonal).
- **B2 tenue** : rapport 3,25 (prédit 2,6-3,3) ; la pluie baisse de 1,44 fois et non 1,65 : p / h monte (le mélange
  plus large fait payer plus de relief aux sauts, OMB), l'eau de l'air à peine.
- **B3 réfutée en partie** : le désert baisse sur les 4 seeds, de 24 à 40 % sur trois, de **15 %** seulement sur la
  plus sèche (42 ; prédit 20-60 %) ; h moyen ne monte que de **0,004-0,015** (prédit 0,02-0,08) : le mélange plus fort
  rend des bords plus doux (forêt + 3 à + 7 points) plus qu'il n'humidifie l'intérieur. C'est la pluie de base (b2),
  non le mélange, qui tient l'eau des terres.
- **Plan** : `globe_config` n'est lu que sur le globe ; **T0 9/9 identique** au commit de b2 (`3163b3aa`, rejoué sur la Pi le 2026-12-21, `~/cairn/out/j0/v_3163b3aa/verdict.txt`).

## EAU-b2 — la pluie de base tirée du temps de vidange des terres de la Terre

### Prédictions (écrites avant la mesure ; témoin : b1, `acb8e409`)

Le changement : λρ lu à la vitesse où il est mesuré. SEC lisait λρ au v̄ de la sphère (`base_rainout` = pas × v̄ /
(ρ λρ s)) ; la Terre le mesure au u des terres. Nouveau champ `HumidityConfig::recycling_speed` (u des terres,
3,32 m/s) et λρ = 3 392 km (les deux de `transport.py`, écoulement moyen de chaque mois, terres sous 1 000 m,
médianes) : `base_rainout` = Δt / T_P, T_P = ρ λρ / u = **7,69 jours**. Choix non sourcés : le rapport des médianes
(non la médiane des rapports), la moyenne des mois. Second compteur : W / P des terres de la Terre (R1 et GPCP) vaut
5,8 à 18,3 jours selon la bande (8,1-8,6 aux latitudes moyennes). **Remplace 1 600 km, décision de l'utilisateur de
SEC** : mesuré pour la trancher (point de cap, dérogation du 2026-12-21).
- **D1** : `base_rainout` ≈ **0,019** (0,067 en b1) ; le test vise T_P = 7,69 jours au bit près.
- **D2** : h moyen des terres monte de **0,15 à 0,35** ; C1 passe à **0,5-0,9** dans chaque bande.
- **D3** : la pluie en mm, rapport médian des bandes **1,0 à 2,0** (b1 : 3,25), la bande 20-30° la plus forte (2 à 3,5).
- **D4** : la part de désert des terres baisse de **60 à 95 %** sur chaque seed (b1 : 7,9 / 30,5 / 5,4 / 13,1 %) ;
  au plus 5 % sur trois seeds (SEC à 5 000 km et 100 pas : 0-5 %).
- **Seuil de décision** : si D3 et D4 tiennent, **la bonne échelle de temps de l'eau et les déserts ne tiennent pas
  ensemble dans le modèle** : les déserts de SEC venaient d'une pluie cinq fois trop rapide ; le mécanisme manquant se
  nomme (les biomes lisent un indice relatif à l'air de la mer, non des mm ; la saison sèche, PLU), et la question va
  à l'utilisateur, cartes à l'appui (b1 contre b2). Si D4 est réfutée (les déserts tiennent), b2 se garde sans débat
  de mécanisme.

### Mesures (2026-12-21, variante b2 : le code de ce commit ; `out/eau/b2.csv`, `b2_compteurs.txt`, `b2_mm.txt`)

| seed | `base_rainout` | désert des terres b1 → b2 | forêt b1 → b2 | h moyen des terres b1 → b2 |
|---|---|---|---|---|
| 7 | 0,0188 | 7,9 → 0,9 % (− 89 %) | 47,8 → 68,8 % | 0,446 → 0,548 |
| 42 | 0,0192 | 30,5 → 11,3 % (− 63 %) | 26,5 → 52,9 % | 0,287 → 0,370 |
| 1337 | 0,0190 | 5,4 → 0,4 % (− 93 %) | 49,6 → 67,4 % | 0,490 → 0,588 |
| 2024 | 0,0195 | 13,1 → 3,1 % (− 76 %) | 40,4 → 65,8 % | 0,417 → 0,522 |

| \|lat.\| | C1 (h × W_mer / W Terre) | p / h | pluie modèle / Terre (mm) | W / P Terre (j) |
|---|---|---|---|---|
| 0-10° | 0,48 | 2,42-3,06 | 1,38 | 8,2 |
| 10-20° | 0,65 | 2,27-3,00 | 2,30 | 10,9 |
| 20-30° | 0,78 | 2,01-2,76 | 4,52 | 18,3 |
| 30-40° | 0,68 | 1,81-2,64 | 2,43 | 8,6 |
| 40-50° | 0,68 | 2,22-3,37 | 1,61 | 8,1 |
| 50-60° | 0,55 | 2,52-3,97 | 1,33 | 6,7 |
| 60-70° | 0,45 | 2,36-2,88 | 1,11 | 5,8 |

- **D1 tenue** : `base_rainout` 0,0188-0,0195 ; le test vise T_P = 7,69 jours au bit près (rouge avant : 2,20 jours).
  Le test de SEC sur la longueur de séchage passe avec λρ lue à sa vitesse (≈ 700 km au globe à l'équateur, 199 avant).
- **D2 réfutée** : h moyen des terres + 0,08 à + 0,11 (prédit + 0,15 à + 0,35) ; C1 0,45-0,78, sous 0,5 à l'équateur
  et au nord (0,48, 0,45). L'air des terres reste plus sec que sur la Terre : la pluie qui le vide n'est plus la pluie
  de base mais **le relief et l'ascendance** (ci-dessous).
- **D3 tenue sur la médiane, réfutée sur la bande 20-30°** : rapport médian 1,61 (prédit 1,0-2,0 ; 1,1-1,6 hors des
  tropiques) ; 20-30° à **4,52** (prédit 2-3,5) : les subtropiques du globe pleuvent comme les autres latitudes,
  quand la Terre y garde son eau 18 jours au lieu de 8.
- **D4 tenue** : le désert baisse de 63 à 93 % ; 0,4 à 3,1 % des terres sur trois seeds, 11,3 % sur la 42 (la plus
  sèche). La forêt passe à 53-69 % des terres (sur la Terre, environ 30 %).
- **p / h passe de 1-2 à 2-4 : la pluie du relief pèse 3,5 fois plus**, par construction : l'indice de pluie vaut
  f + `orographic_rainout` × montée / `base_rainout` ; la pluie orographique est une part de l'eau par montée (sans
  durée), la pluie de base une part par pas (une durée) : quand la pluie de base ralentit, le relief fait la moitié à
  trois quarts de la pluie des terres. Le relief du globe est 2 à 3 fois trop raide (REL-c, prix accepté) : cette
  pluie est sans doute gonflée d'autant. Et les biomes lisent p (un indice rapporté à l'air de la mer), non des mm :
  leurs seuils (`Biome::classify`, BIO au registre) ont été posés quand la pluie de base valait 0,01 puis 0,057.

### Contre-lecture (contradicteur, 2026-12-21, après b2) et réponses

1. **b2 compte deux fois la pluie du relief** : W / P de la Terre comprend toute la pluie ; le modèle y cale sa seule
   pluie de base et ajoute le relief et l'ascendance par-dessus (p / h de 2 à 4) : ses terres se vident encore en
   ≈ 7,69 / 3 ≈ 2,5 jours ; l'excès de 1,6 vient de là (C1 0,65 × p / h ≈ 2,5) plus que d'un mécanisme manquant.
   **Accepté, à mesurer** (EAU-c) : W des terres / P total du modèle, par bande, 4 seeds, contre 7,69 jours.
2. **Le recul du désert est en partie un effet de l'instrument** : l'indice f + oro × montée / `base_rainout` monte de
   3,5 fois sur toute pente sans une goutte de plus ; h ne monte que de 0,08-0,11. **Accepté, à mesurer** (EAU-c) :
   biomes reclassés sur h seul et sur des mm, b1 contre b2, sans banc.
3. **Revenir à 1 600 km pour garder les déserts serait régler un résultat** (règle 10). **Accepté** ; l'utilisateur
   garde b2 (point de cap).
4. **Le pendant de v̄ n'est vérifié qu'en moyenne** (5,47 est pondéré par la vapeur, donc les basses couches et les
   tropiques ; la forme en latitude non regardée). **Accepté, non mesuré** : la vitesse du modèle par bande contre
   |Q| / W de `transport.py` reste à faire (registre).
5. **Le transport complet n'est pas inutile** : l'identité fixe T_P, pas le partage entre u et λρ, et b1 montre que ce
   partage agit (σ₁) ; D (HUM-2a) vient de l'énergie statique humide d'un modèle de bilan d'énergie diffusif, qui
   compte **tous** les tourbillons, stationnaires compris, quand l'écoulement moyen de chaque mois les porte déjà en
   partie (VLO) : double compte possible. **Accepté** : le critère (1) est **tenu en partie**.
6. **20-30° : peut-être la géographie** (les grands intérieurs de la Terre, Sahara, Arabie, Australie, que les
   continents de Cairn n'ont pas, J2-b1) ; la comparaison par bande n'est pas au même régime (règle 11-A2).
   **Accepté** : la pluie selon la distance à la mer en amont, Terre contre modèle, au registre avec PLU.
7. **Médianes contre moyennes** : la pluie est asymétrique ; la moyenne ferme le bilan ; λρ est un rapport de médianes
   et E > 0,2 écarte les déserts. **Accepté, non mesuré** ; les tableaux en moyennes avec EAU-c.
8. **Le chantier sert-il encore son but ?** En partie : la neige (40-70°) est à 1,1-1,6 fois la Terre ; le désert est
   la dette de BIO et de PLU. **Accepté** : EAU se clôt après EAU-c (décision de l'utilisateur).

Cartes (`out/globe_<seed>_eau_b1_eqr.png`, `_eau_b2_eqr.png`, 4 seeds, non suivies).

## EAU-c — les deux mesures avant la clôture (décision de l'utilisateur, point de cap après EAU-b)

### Lecture (2026-12-21)

Dans un pas de terre, la pluie de base prend `base_rainout` × f de l'eau de l'air (une part **par durée**), le relief
`orographic_rainout` × montée (une part **par montée**, sans durée). En mm, P_relief / W = oro × montée / Δt ne dépend
pas de `base_rainout` : b2 a ralenti la pluie de base sans toucher à celle du relief. Si le relief fait la moitié de la
pluie ou plus, caler la pluie de base plus lentement encore (« W / P moins la part du relief ») ne ramène pas le total :
l'excès serait la pluie du relief elle-même (`orographic_rainout` = 2,5, constante du plan non sourcée, sur un relief
2 à 3 fois trop raide, REL-c). Instrument : `globe_pluie_mm` lit des variantes (`HUM_ORO`, `HUM_LAMBDA`,
`HUM_LAMBDA_VITESSE`) et écrit le biome reclassé sur p = h (colonne bh, terre plate) ; `compteurs.py` ajoute les
moyennes pondérées (contre-lecture, point 7).

### Prédictions (écrites avant la mesure ; code b2)

- **E1** : le temps de vidange effectif des terres du modèle, W / P total (h × W_mer sur la pluie en mm), médiane par
  bande, vaut **1,9 à 3,8 jours** dans chaque bande (T_P / (p / h)), contre 5,8-18 sur la Terre.
- **E2** : sans la pluie du relief (`HUM_ORO=0`, même code), la pluie des terres en mm baisse de **45 à 70 %**
  (médiane des bandes, aux mêmes mailles) et le rapport modèle / Terre tombe à **0,6-1,1** hors de 20-30°.
- **E3** : reclassés sur p = h, les biomes de b2 ont au moins **deux fois** plus de désert que sur p, sur chaque seed
  qui en a, et une forêt sous **45 %** des terres.
- **Seuil de décision** : si E1 et E2 tiennent, l'excès vient de la pluie du relief, pas de la pluie de base : **pas
  de commit sur la pluie de base** (il ne ramènerait pas le total) ; la pluie du relief sourcée va au registre (`ORO`,
  avec REL-c3) et EAU se clôt. Si E2 est réfutée (le relief pèse moins de 30 %), le commit prévu se fait.

### Mesures (2026-12-21, code `befdad22` + l'instrument d'EAU-c ; `out/eau/c_*.csv`, `c_*_compteurs.txt`, `c_*_mm.txt`)

Trois passes du même binaire : b2 (colonnes p, h, v, b identiques à `b2.csv`), b2 sans la pluie du relief
(`HUM_ORO=0`), b1 (`HUM_LAMBDA=1600 HUM_LAMBDA_VITESSE=0`, identique à `b1.csv` sur le désert).

Pluie des terres, rapport modèle / Terre (GPCP) par bande, de 0-10° à 60-70° :

| | médianes | moyennes pondérées (ferment le bilan) |
|---|---|---|
| b1 | 2,34 / 4,18 / 6,90 / 3,76 / 3,25 / 2,46 / 1,93 | 2,96 / 4,96 / 5,39 / 3,92 / 3,72 / 2,68 / 2,05 |
| b2 | 1,38 / 2,30 / 4,52 / 2,43 / 1,61 / 1,33 / 1,11 | 2,35 / 3,82 / 4,38 / 3,33 / 2,78 / 1,92 / 1,53 |
| b2 sans relief | 1,01 / 1,46 / 2,02 / 1,26 / 1,19 / 0,90 / 0,66 | **1,01 / 1,45 / 1,22 / 0,97 / 1,08 / 0,83 / 0,61** |

| seed | désert sur p : b1 / b2 / sans relief | désert sur h (bh) : b1 / b2 | forêt sur h : b1 / b2 | h moyen b2 / sans relief |
|---|---|---|---|---|
| 7 | 7,9 / 0,9 / 0 % | 21,9 / 11,3 % | 27,7 / 38,4 % | 0,548 / 0,844 |
| 42 | 30,5 / 11,3 / 0 % | 45,8 / 30,5 % | 12,8 / 19,7 % | 0,370 / 0,720 |
| 1337 | 5,4 / 0,4 / 0 % | 12,2 / 5,4 % | 31,2 / 45,2 % | 0,588 / 0,864 |
| 2024 | 13,1 / 3,1 / 0 % | 26,7 / 11,7 % | 22,5 / 33,5 % | 0,522 / 0,813 |

- **E1 tenue** : W / P total des terres du modèle, médiane des seeds par bande, **2,5 à 3,8 jours** (une seed à 4,26
  à 30-40°), contre 5,8-18 sur la Terre : le modèle a encore deux échelles de temps, celle de sa pluie de base
  (7,69 jours) et celle de sa pluie totale (≈ 3 jours).
- **E2 réfutée sur la grandeur, tenue sur le sens** : sans la pluie du relief, la pluie des terres baisse de 26 à 55 %
  en médiane (prédit 45-70 %), de **57 à 72 % en moyenne** ; mais l'air sans relief garde son eau (h + 0,28 à + 0,35)
  et la rend en pluie de base, si bien que la part du relief, aux mêmes mailles, est sous-estimée par cette
  différence. Le fait qui compte : **sans la pluie du relief, le globe pleut comme la Terre** (moyennes 0,61-1,45,
  médiane des bandes 1,01). La pluie de base de b2 est juste ; **l'excès est la pluie du relief** (seuil : plus de
  30 %, **pas de commit sur la pluie de base**).
- **E3 tenue** (une seed à la limite) : sur p = h, les biomes de b2 ont 2,7 à 13,5 fois plus de désert que sur p, et
  20 à 45,2 % de forêt (prédit sous 45 %). **Entre b1 et b2, l'eau seule (h) retire 33 à 56 % du désert ; l'indice
  du relief fait le reste** (sur p, 63 à 93 %).
- **Sans relief, aucun désert** (0 % sur les 4 seeds, h 0,72-0,86) : le relief fait à la fois la pluie en trop et les
  ombres sèches ; les déserts du globe sont des ombres, non des subtropiques.

## Bilan d'EAU

- **Une seule échelle de temps pour la pluie de base et le mélange** (critère 2) : la durée du pas suit la vitesse de
  la vapeur de la Terre (5,47 m/s, b1), la pluie de base son temps de vidange des terres (T_P = ρ λρ / u = 7,69 jours,
  λρ = 3 392 km mesurée à 3,32 m/s, b2 ; remplace 1 600 km, décision de l'utilisateur). Le globe sans la pluie du
  relief pleut comme la Terre (moyennes, médiane des bandes 1,0).
- **Le critère (1)** est tenu **en partie** : la vitesse de l'écoulement moyen et λρ mesurées (R1), le transport par
  les tourbillons non mesuré (il est la diffusion D du modèle, sourcée à part ; double compte possible des ondes
  stationnaires, contre-lecture, point 5).
- **Le critère (3), le mécanisme manquant nommé** : **la pluie du relief** (`orographic_rainout` = 2,5, constante du
  plan non sourcée, une part de l'eau par montée, sur un relief 2 à 3 fois trop raide) fait 1,5 à 4,4 fois la pluie
  de la Terre en moyenne et tient le temps de vidange effectif à ≈ 3 jours ; **les biomes lisent un indice** gonflé
  par cette pluie et par 1 / `base_rainout` : sur l'eau de l'air seule, b2 a 5 à 31 % de désert et 20 à 45 % de forêt.
  Au registre : **`ORO`** (la pluie du relief sourcée, avec REL-c3) et **`BIO`** (les biomes en mm ou sur une grandeur
  absolue).
- **Pour NEI** : les bandes de la neige (40-70°) pleuvent 1,1-1,6 fois la Terre en médiane, 1,5-2,8 en moyenne ; la
  durée de la neige dépend peu de la pluie (NEI, point 7), son épaisseur sera trop forte de ce facteur tant qu'ORO
  n'est pas fait.

**Ce que j'ai pu manquer** : la part du relief n'est mesurée que par différence (sans relief, l'air garde son eau),
non maille par maille dans le pas ; la pluie de base est jugée par des moyennes de bande sur des continents de 350 km,
non au même régime de distance à la mer que la Terre (contre-lecture, point 6) ; la pluie sans relief tombe à 0,61 à
60-70° (le nord sec : W_mer pris à la même latitude, ou le froid qui n'est pas dans le modèle de l'eau) ; la vitesse
du modèle n'est comparée à la Terre qu'en moyenne de la sphère, pas par bande (point 4).
