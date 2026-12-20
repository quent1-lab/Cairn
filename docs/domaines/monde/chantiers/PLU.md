# PLU — la pluie a une saison

Ouvert le 2026-12-20 comme morceau de l'étape J2-c (`J2-c.md`, « Découpage proposé » : PLU, NEI ensuite, une à la
fois), sur la demande de l'utilisateur (« Lance plu »). Type B (règle 11) : la pluie que lira la simulation n'a pas de
saison (mécanisme absent).

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-20 (`7167bd02` mouvement vertical en service, `7712c8c3` RainCycle, contre-lecture `77adec4d`) : (1) et (2) tenus ; (3) le champ gardé, plan et grille au bit près, testé, mais **non branché à J2-d** avant HUM-2b-2 (débat, point 8) ; la saison sèche n'est pas livrée
- **Sert** : J2 (le globe), critère 4 (le climat à la latitude vraie) et le BRIEF §2 (« précipitations modulées » dans
  l'année) : la saison sèche des savanes et des steppes, que la flore (POU) et la faune (CAP) attendent.
- **Ouvert le** : 2026-12-20
- **Échéance** : 2026-12-22
- **Critère de fin** : (1) la saison des pluies des terres de la Terre mesurée par bande (GPCP) et celle du globe sur
  4 seeds, avec la même lecture (r1, SI, mois secs, part à pluie d'hiver) ; (2) un verdict écrit contre le seuil
  fixé avant la mesure ; (3) selon le verdict : soit le cycle de la pluie gardé en champ du générateur (comme
  `seasonal_cycle`, lu par rien avant J2-d), plan au bit près, testé ; soit le mécanisme manquant nommé et une
  question « point de cap » à l'utilisateur.
- **Chaîne** : J2 → J2-c → PLU → PLU-c
- **Profondeur** : 2
- **Profondeur autorisée** : 2
- **Dernier point de cap** : a03dac23 (2026-12-20, après PLU-b)
- **Dérogations** : 2026-12-20, après PLU-b (garde-fou : 3 prédictions réfutées, Q2, Q3, Q4 désert), décision de l'utilisateur « Garder, clore » : le mouvement vertical reste en service, PLU-c (le cycle de la pluie en champ pour J2-d), puis contre-lecture et clôture ; la saison sèche renvoyée à la forme de la circulation (HUM-2b-2). 2026-12-20, profondeur 2 accordée par l'utilisateur (point de cap après PLU-a : « Ascendance seule », la recommandation) : PLU-b, l'ascendance sous la saison des vents, la subsidence éteinte.

## Lecture (2026-12-20, `090582dd`)

- **Ce que lit la simulation** : `Tile::humidity` (fixe, l'humidité annuelle du générateur, `chunk.rs`) pour les
  biomes, les sources, le feu, l'amplitude du jour ; la pousse (`Climate::growth_weight`) = insolation × réponse à la
  température du jour : **aucun terme d'eau dans l'année**. La météo (`weather.rs`) : cellules de 1,5 km, 5 jours,
  6 % par jour, nées près d'un humain seulement (écart à la règle 10 : un pays vide n'a jamais de sécheresse ; voisin,
  hors de PLU).
- **Ce que calcule déjà le générateur** (HUM-2b, `5e92b5f`) : sur la grille du globe, l'humidité et la pluie de
  **3 moments de l'année** (c = cos 2πt = + 0,87, 0, − 0,87 ; les ceintures du vent zonal migrent de ± 9,5° à
  l'équateur, ± 3,9° à 30°, ± 2,6° à 60°), puis leur moyenne ; les grilles des moments sont jetées. Le vent
  stationnaire (VLO), l'étalon (SEC) et la pluie de base restent annuels ; la subsidence (SUB-2) est éteinte : ni
  mousson (l'air de mer tiré vers les terres chaudes) ni été sec méditerranéen n'ont de mécanisme.
- **Référence** : la saison des pluies doit sortir du déplacement des ceintures (pas de calendrier écrit, règle 1).

## La Terre (`scripts/plu/terre.py`, GPCP v2.3 1991-2020, terres de NCEP R1 ; sortie `out/plu/terre.csv`)

Par maille de terre (|lat| < 70°) : r1 = amplitude relative de l'harmonique annuelle, SI = indice de saisonnalité de
Walsh et Lawler (1981 ; < 0,2 régulier, 0,6-0,8 saisonnier, ≥ 1 l'essentiel en 3 mois), sec3 = part des terres à
3 mois ou plus sous la moitié de la moyenne, hiver = part à maximum dans le semestre froid. Les colonnes « 3m » :
la même série réduite à ce que 3 moments symétriques peuvent rendre au mieux (projection sur 1, cos, cos² calée sur
le maximum). Médianes pondérées par l'aire, Nord (Sud) :

| \|lat.\| | P0 mm/j | r1 | SI (q25-q75) | sec3 | hiver | r1 3m | SI 3m |
|---|---|---|---|---|---|---|---|
| 0-5° | 5,2 (5,6) | 0,37 (0,47) | 0,39 (0,35) | 0,42 | 0,27 | 0,37 | 0,34 |
| 5-10° | 3,7 (4,6) | 0,89 (0,87) | 0,63 (0,58) | 0,87 (0,80) | 0,07 | 0,89 | 0,58 |
| 10-15° | 2,4 (3,3) | 1,40 (1,15) | 0,94 (0,77) 0,70-1,11 | 0,95 | 0,02 | 1,40 | 0,92 |
| 15-20° | 0,7 (2,6) | 1,34 (1,26) | 0,94 (0,85) | 0,94 (0,97) | 0,06 (0) | 1,34 | 0,91 |
| 20-25° | 1,2 (1,4) | 1,05 (1,06) | 0,73 (0,72) | 0,90 | 0,19 (0) | 1,05 | 0,71 |
| 25-30° | 0,9 (1,1) | 1,01 (0,61) | 0,71 (0,43) | 0,79 (0,48) | 0,42 (0,02) | 1,01 | 0,70 |
| 30-35° | 1,2 (1,3) | 0,84 (0,31) | 0,58 (0,24) | 0,70 (0,20) | 0,46 (0,22) | 0,84 | 0,57 |
| 35-40° | 1,4 (2,3) | 0,73 (0,29) | 0,49 (0,18) | 0,63 (0,14) | 0,46 (0,48) | 0,73 | 0,47 |
| 40-45° | 1,6 | 0,55 | 0,39 0,20-0,64 | 0,45 | 0,38 | 0,55 | 0,36 |
| 45-55° | 1,7-1,8 | 0,34-0,37 | 0,24-0,27 | 0,29-0,32 | 0,28-0,34 | 0,34-0,37 | 0,22-0,25 |
| 55-70° | 1,0-1,7 | 0,42-0,56 | 0,28-0,39 | 0,19-0,22 | 0,23-0,26 | 0,42-0,56 | 0,27-0,37 |

- Les tropiques de 5° à 25° ont une saison sèche presque partout (sec3 0,8-0,97, SI 0,6-0,95) : la pluie d'été qui
  suit la convergence ; l'équateur (0-5°) est régulier (deux passages, r2 ≈ r1).
- La pluie d'hiver (méditerranéenne) ne domine nulle part en médiane : 40-48 % des terres de 25° à 40° au Nord.
- **3 moments suffisent** à porter la saison : r1 est rendu exactement (par construction), SI perd 0,01 à 0,05.


## Ouverture au registre (2026-11-02)

Ouvert au registre le 2026-11-02 depuis CAP (décision de l'utilisateur : **pas encore
travaillé** ; on finit CAP, ce fichier prépare le terrain). Rien n'est lu en détail ici.

## Ce qu'on sait déjà (vu en passant, pendant CAP)

- L'humidité d'une tuile est une **moyenne annuelle figée** (`worldgen/src/humidity.rs` :
  advection le long du vent, recharge sur l'océan, décharge sur le relief). Aucune saison.
- Le BRIEF (§2, « Cycle saisonnier annuel (température et précipitations modulées) ») veut des
  précipitations modulées dans l'année ; seule la température l'est (`climate::seasonal_offset`).
- La météo (`weather.rs`) : cellules d'averse ou de sécheresse de 1,5 km, 5 jours, 6 % par jour,
  **nées à 0,5-4 km d'un humain seulement** — un pays sans humains n'a jamais de sécheresse,
  contre la règle « la nature reste la nature » (CLAUDE.md, règle 10).
- Conséquence côté faune (CAP) : pas de saison sèche, donc la savane, la steppe et les déserts
  n'ont pas de saison maigre (réel : la mortalité des veaux de gnou en saison sèche borne la
  population, Serengeti) ; CAP n'y juge rien.

## Ce qu'il faudra faire (à la reprise, méthode `chantier`)

Étape 1, lecture seule : le modèle de l'eau (humidité, vent, sources, météo) contre le réel —
régimes de pluie par latitude (zone de convergence intertropicale, été sec méditerranéen,
mousson), sans calendrier écrit : la saison des pluies doit sortir du déplacement des ceintures
de vent avec la saison. Voisins : la flore (**POU**, la saison de pousse) et la faune (CAP,
étape 4 à refaire hors des biomes tempérés et froids).

## PLU-a : la saison des pluies du globe, mesurée (prédictions écrites avant, 2026-12-20)

**Instrument** (commit d'observation seule) : `HumidityGrid::build_seasons` rend les grilles des moments, dont
`build` fait la moyenne comme avant (même ordre des opérations : grille au bit près, vérifiée par l'exemple
`empreinte_globe`, avant et après) ; `WorldGen::humidity_season_grids_globe` ; l'exemple `globe_pluie` lit la pluie p
(`precipitation_at`) des 3 grilles sur les terres (|lat| < 70°, mailles de 0,75°), en tire p(c) = p0 + b c + d c²
(l'interpolation par les 3 moments), les 12 mois (c = cos 2π(m + ½)/12, p bornée à 0), et la même lecture que la
Terre (r1, r2, SI, sec3, hiver : maximum dans le semestre froid local, c = 1 étant l'été du Nord), par bande de 5° et
par hémisphère ; 4 seeds (42, 7, 1337, 2024), réglage en service.

**Prédictions** (le mécanisme : seul le vent zonal migre ; HUM-2b n'a déplacé la pluie annuelle de 0-10° que de
+ 0,02 à + 0,04 sur une moyenne de 0,4-0,7) :
- **P1** : aux tropiques (5-25°), r1 du modèle **0,05 à 0,3**, contre 0,9-1,4 sur la Terre ; SI 0,05-0,25 contre
  0,6-0,95 ; sec3 < 0,1 contre 0,8-0,97. Réfutée si r1 ≥ 0,5 sur 3 seeds au moins.
- **P2** : aux latitudes moyennes (35-55°), r1 **0,02 à 0,15** contre 0,34-0,73.
- **P3** : la part à pluie d'hiver n'a pas de structure en latitude (pas de subsidence) : 25-40° Nord dans la même
  fourchette que 45-55°, à ± 0,15.
- **P4** : la grille de la moyenne au bit près avant et après l'instrument (empreinte identique, seeds 42 et 7).

**Seuil de décision** (écrit avant) : médiane de r1 sur 5-25°, 4 seeds :
- **< 0,3** : le déplacement du seul vent zonal ne fait pas de saison sèche ; garder le champ tel quel donnerait à la
  simulation une saison des pluies presque nulle. Nommer le mécanisme manquant (la pluie de convergence qui suit
  l'ITCZ, la mousson de HUM-2b-2) et poser une question « point de cap ».
- **0,3 à 0,6** : un tiers à deux tiers de la Terre : le champ gardé (PLU-b), l'écart écrit et renvoyé au mécanisme.
- **≥ 0,6** : le champ gardé (PLU-b), lu par la simulation à J2-d.

## PLU-a : mesures (2026-12-20, instrument au commit qui suit `090582dd` ; VM, réglage en service)

Sorties : `out/plu/modele.csv`, `out/plu/r1_<seed>.png`, `out/plu/empreinte_{avant,apres}.txt` (non suivies) ; les
3 grilles d'un monde en 30-58 s sur la VM.

Médianes des bandes de 5-25° (Nord et Sud, 8 bandes) et de 35-55°, par seed :

| seed | r1 5-25° | SI 5-25° | sec3 5-25° | hiver 5-25° | r1 35-55° (min-max des bandes) |
|---|---|---|---|---|---|
| 42 | 0,23 | 0,17 | 0,12 | 0,53 | 0,15 (0,05-0,25) |
| 7 | 0,22 | 0,17 | 0,10 | 0,34 | 0,06 (0,04-0,17) |
| 1337 | 0,13 | 0,10 | 0,01 | 0,40 | 0,14 (0,04-0,32) |
| 2024 | 0,24 | 0,21 | 0,01 | 0,61 | 0,08 (0,03-0,39) |
| **Terre** | **0,87-1,40** | **0,58-0,94** | **0,80-0,97** | **0-0,19** | **0,29-0,73** |

- **P4 tenue** : empreinte de l'humidité et de la pluie du globe identique avant et après l'instrument
  (42 : `6dc65bed93e9cda8`, 7 : `6ead40b840eb9ccb`).
- **P1 tenue** : r1 0,13-0,24 aux tropiques (prédit 0,05-0,3 ; Terre 0,87-1,40), SI 0,10-0,21, sec3 0,01-0,12.
- **P2 tenue en médiane** (0,06-0,15), dépassée par des bandes isolées (0,25-0,39 sur 42, 1337, 2024).
- **P3 tenue sur 3 seeds** (42, 1337, 2024 : 25-40° N et 45-55° N à 0,15 près), non sur 7 (0,05 à 0,93 d'une bande à
  l'autre) : la phase est du bruit, pas une structure.
- **Ce que la mesure ajoute** : aux tropiques, **la pluie du modèle culmine en hiver sur 34 à 61 % des terres**
  (Terre : 0 à 19 %) ; la carte de r1 (42) montre la saison dans les intérieurs secs (un petit p qui varie un peu
  donne un grand r1), pas en ceinture qui suit le soleil.

**Verdict** (seuil écrit avant) : r1 de 5-25° **< 0,3 sur les 4 seeds** : la migration du seul vent zonal ne fait
pas de saison sèche, et ce qu'elle fait n'a pas la phase de la Terre. Garder le champ tel quel donnerait à la
simulation une saison des pluies presque nulle et souvent à contre-saison.

**Le mécanisme manquant**, déjà nommé et mesuré par SUB (`SUB.md`, « Limites ») : **le mouvement vertical de l'air**.
Sur la Terre, la pluie des tropiques tombe sous la branche ascendante de la circulation (la convergence
intertropicale), qui suit le soleil : 1,2 à 1,7 fois l'efficacité moyenne sous l'air qui monte ; la subsidence
(SUB-2, codée, loi f(ω) mesurée, **éteinte** par décision de l'utilisateur, ceinture 5 à 10° trop près du pôle) en
est l'autre moitié. Le modèle ne lit ni l'une ni l'autre ; sous la saison des vents de HUM-2b, la divergence du vent
de chaque moment ferait migrer les deux. Aux latitudes moyennes, la saison de la Terre vient en plus des moussons
des terres (HUM-2b-2) et de la migration des trajectoires des dépressions.

## Ce que j'ai pu manquer (PLU-a)

- **r1 et SI sont relatifs** et p est un indice, pas des mm : dans un intérieur sec, une petite variation donne un
  grand r1 (les taches rouges de la carte) ; les médianes de bande les comptent. La lecture absolue (mm par mois)
  attend que p ait une unité.
- **L'interpolation par 3 moments** extrapole au-delà de |c| = 0,87 (les mois des solstices) ; sur la Terre, la même
  réduction ne perd presque rien (colonnes « 3m »), mais rien ne dit que le p(c) du modèle est quadratique.
- **Le modèle n'a pas de retard** de la saison des pluies sur le soleil (c = cos 2πt) ; la Terre culmine 1 à 2 mois
  après le solstice. Sans effet sur r1 et SI, il compte pour le champ que lira la simulation.
- **Autre explication non exclue** de la contre-phase tropicale : la migration de ± 9,5° déplace les alizés de la
  ceinture sèche sur des terres qui, l'été, reçoivent moins d'air de mer (VLO reste annuel) ; non vérifié.

## Point de cap (2026-12-20, après PLU-a)

Question posée (verdict sous le seuil) : ascendance seule, ascendance et subsidence, garder le champ faible, suspendre.
**Réponse de l'utilisateur : « Ascendance seule »** (la recommandation). PLU-b : la pluie de base plus efficace sous
l'air qui monte, lue sur la divergence du vent de chaque moment de l'année (HUM-2b) ; la subsidence reste éteinte ;
puis le cycle de la pluie gardé en champ pour J2-d.

## Second point de cap (2026-12-20, avant tout code de PLU-b)

**L'ascendance de la Terre** (`scripts/plu/ascendance.py`, `out/plu/ascendance.txt` ; GPCP et NCEP R1, mois par mois,
océans de 40° S à 40° N) : rapportée à l'air immobile (|ω| < 2,5 hPa/j), l'efficacité P / W vaut 1,07 à − 3,7 hPa/j,
1,20 à − 12,4, 1,37 à − 22,5, 1,59 à − 34,8, 1,94 à − 54,2 ; **g(ω) = 1 + k |ω|, k = 0,0153 à 0,0166** selon la plage
(0 à − 20 jusqu'à 0 à − 60), linéaire. La descente, mois par mois, redonne la pente de SUB (0,63 à + 12,5). **La force
de l'ascendance** : la moyenne zonale de ω500 sur les océans va de − 15 (mars) à − 33 hPa/j (août) au cœur de la
convergence, − 21 en moyenne annuelle à 7,5° N ; la descente subtropicale annuelle + 13 (N) et + 16 (S).

**Le modèle**, ω = 14 × D / D(30°) (enveloppe − sin 3πλ) : − 14,0 à l'équateur, − 12 à 5°, − 6,6 à 10°, 0 à 15° ;
+ 14 à 30° ; − 14 à 55-60°. Son ascendance est **large et faible** (rapport ascendance / descente 1,0 contre 1,4-1,6
en moyenne annuelle et jusqu'à 2 en saison sur la Terre). **Calcul** de l'efficacité seule sur 12 mois (la migration
de HUM-2b, ω_pic = 14, k = 0,016) : l'ascendance seule donne r1 = 0,04 / 0,10 / 0,10 / 0,04 à 2,5 / 7,5 / 12,5 /
17,5° (maximum en été) et 0 de 20 à 40° ; avec la subsidence : 0,04 / 0,10 / 0,19 / 0,26 / 0,24 à 2,5-22,5°, 0,08 à
27,5°, puis **maximum en hiver** à 32,5-37,5° (r1 0,09-0,17 : la pluie d'hiver méditerranéenne).

Question reposée à l'utilisateur avec ce calcul. **Réponse : « Les deux moitiés »** (la recommandation) : ascendance
et subsidence lues sur le vent de chaque moment ; le biais de la ceinture écrit, jugé sur les cartes des 4 seeds.

## PLU-b : le mouvement vertical sous la saison des vents (prédictions écrites avant, 2026-12-20)

**Le mécanisme** : `HumidityConfig::ascent_slope` (k), `humidity::vertical_efficiency` : sous l'air qui monte (ω < 0),
la pluie de base a l'efficacité 1 + k |ω| ; sous la descente, f(ω) de SUB-2 ; ω = ω_pic × D / D(30°) inchangé, lu à
la latitude image de chaque moment de l'année (HUM-2b). Éteint (k = 0, le défaut au premier commit) : SUB-2 au bit
près. **Le réglage mis en service** (second commit) : ω_pic = 14 hPa/j (le milieu de SUB : la descente zonale des
océans), k = 0,016 (le milieu des ajustements). **Bouts** : ω_pic = 10 (moyenne zonale des terres) et 23 (cœur du
Sahara) ; la fourchette de k (0,0153-0,0166) est trop étroite pour un bout. **Test** :
`sous_l_ascendance_la_pluie_de_base_gagne_en_efficacite` (équateur, p / h = 1,224) ; rouge vu, efficacité neutralisée
(« p / h = 1.0000, attendu 1.224 »).

**Témoin** : PLU-a (`out/plu/modele.csv`, réglage en service : ni subsidence ni ascendance). Banc : `globe_pluie`,
4 seeds, VM ; les parts de désert et de forêt des terres en plus (ligne `biomes`).

**Prédictions** (centre, 4 seeds ; médianes des 8 bandes de 5-25°) :
- **Q1** : r1 de 5-25° passe de 0,13-0,24 à **0,22-0,45**. Réfutée s'il baisse sur 2 seeds ou plus.
- **Q2** : la part des terres de 5-25° à pluie d'hiver passe de 0,34-0,61 à **≤ 0,25** sur 3 seeds au moins.
- **Q3** : à 30-40° Nord (2 bandes), la part à pluie d'hiver passe **au-dessus de 0,5** sur 3 seeds au moins.
- **Q4** : désert des terres **+ 2 à + 10 points**, forêt **− 1 à − 6 points** (SUB, la subsidence seule sur le vent
  annuel : forêt − 2 à − 9 ; l'ascendance en rend une part).
- **Q5** : à 45-55°, r1 bouge de moins de 0,05 (l'ascendance de 50-60° y est la même à chaque moment).
- **Bouts** : mêmes sens à 10 et 23 ; r1 de 5-25° croît avec ω_pic.

**Seuil de décision** (écrit avant) : r1 de 5-25° ≥ 0,3 sur 3 seeds : le cycle de la pluie gardé en champ (PLU-c) ;
< 0,3 : le champ gardé quand même si l'utilisateur garde le mécanisme sur les cartes, l'écart écrit et renvoyé à la
forme de la circulation (HUM-2b-2) ; dans les deux cas, les cartes des 4 seeds à l'utilisateur (le biais de la
ceinture).

## PLU-b : mesures (2026-12-20 ; mécanisme `40264ca9`, mis en service au commit qui suit ; VM)

Sorties (non suivies) : `out/plu/b/{temoin,centre,bas,haut}.{csv,log}`, résumés par `scripts/plu/resume.py` ; banc
`scripts/plu/bancs.sh` ; planches `out/plu/biomes_temoin_plub.png` (biomes, témoin à gauche) et
`out/plu/r1_temoin_centre.png` (r1, même disposition), par `scripts/plu/planche.py`. **Second compteur** : le témoin
rejoué avec le nouveau binaire (ω_pic = 0, k = 0) rend le CSV de PLU-a à l'identique.

| seed | r1 5-25° T → C (bas / haut) | hiver 5-25° T → C | hiver 30-40° N T → C | r1 45-55° T → C | désert terres T → C | forêt terres T → C | forêt 15-35° T → C |
|---|---|---|---|---|---|---|---|
| 42 | 0,23 → 0,25 (0,24 / 0,35) | 0,53 → 0,42 | 0,35 → 0,44 | 0,12 → 0,13 | 0,371 → 0,357 | 0,249 → 0,231 | 0,352 → 0,288 |
| 7 | 0,22 → 0,28 (0,24 / 0,34) | 0,34 → 0,21 | 0,60 → 0,66 | 0,09 → 0,10 | 0,127 → 0,114 | 0,450 → 0,419 | 0,663 → 0,544 |
| 1337 | 0,13 → 0,15 (0,14 / 0,22) | 0,40 → 0,23 | 0,60 → 0,68 | 0,09 → 0,09 | 0,087 → 0,091 | 0,468 → 0,435 | 0,618 → 0,495 |
| 2024 | 0,24 → 0,24 (0,23 / 0,28) | 0,61 → 0,49 | 0,33 → 0,38 | 0,05 → 0,06 | 0,180 → 0,173 | 0,353 → 0,338 | 0,386 → 0,328 |

- **Q1 tenue de justesse** : r1 ne baisse nulle part ; 0,24-0,28 sur 3 seeds (dans 0,22-0,45), 0,15 sur 1337 ; le
  gain n'est que de 0 à + 0,06 au centre, + 0,04 à + 0,12 au bout haut.
- **Q2 réfutée** : la pluie d'hiver des tropiques baisse sur les 4 seeds (− 0,11 à − 0,17), sous 0,25 sur 2 seeds
  seulement (7, 1337) ; il en fallait 3.
- **Q3 réfutée** : la pluie d'hiver de 30-40° N monte sur les 4 seeds (+ 0,05 à + 0,09), au-dessus de 0,5 sur 2 seeds
  (7, 1337 ; elles y étaient déjà).
- **Q4 réfutée pour le désert** (− 1,4 / − 1,3 / + 0,4 / − 0,7 point, prédit + 2 à + 10), **tenue pour la forêt**
  (− 1,8 / − 3,1 / − 3,3 / − 1,5). La forêt de 15-35° recule de 6 à 12 points ; elle passe à la savane et à la
  steppe, pas au désert (l'eau qui ne tombe pas dans la ceinture tombe plus loin, SUB).
- **Q5 tenue** (r1 de 45-55° bouge de 0,01 au plus). **Bouts** : mêmes sens ; r1 croît avec ω_pic (bas ≤ centre ≤
  haut sur les 4 seeds).
- **Cartes** : à l'œil, biomes et r1 presque identiques au témoin.

**Verdict** (seuil écrit avant) : r1 de 5-25° **< 0,3 sur les 4 seeds** au centre (≥ 0,3 au bout haut sur 2). Le
mouvement vertical corrige un peu **la phase** (le maximum revient vers l'été aux tropiques, vers l'hiver à 30-40° N,
sur les 4 seeds) mais **ne fait pas la saison sèche**.

**Pourquoi le gain de r1 est si petit** (lecture, non mesurée) : la saison du témoin est une composante de phase
quelconque (les intérieurs secs, où un petit p varie un peu) ; le mouvement vertical y ajoute une composante de
phase fixe de 0,1 à 0,25 (le calcul). Deux sinusoïdes de phases sans lien s'ajoutent en norme, pas en somme :
√(0,2² + 0,15²) ≈ 0,25. La baisse de la part à pluie d'hiver (la phase) en est le signe ; l'amplitude cohérente
reste celle d'une circulation large et faible (− 14 hPa/j contre − 30 en saison sur la Terre).

**Trois prédictions réfutées** (Q2, Q3, Q4 désert) : le seuil du garde-fou ; point de cap.

## Ce que j'ai pu manquer (PLU-b)

- **La phase n'est pas mesurée directement** : la part à pluie d'hiver est un seuil sur le signe ; la moyenne
  vectorielle de la composante annuelle par bande (amplitude cohérente) dirait combien de la saison suit le soleil.
- **La forêt de 15-35° qui recule de 6 à 12 points** est le plus gros effet du changement, et il vient de la
  subsidence (SUB l'avait mesuré sur le vent annuel) ; la Terre a peu de forêt à 15-35° hors des côtes est
  (moussons), mais la référence n'est pas mesurée ici.
- **L'eau qui ne tombe pas** sous la descente monte h en aval : la carte de h n'est pas regardée.
- **Autre explication non exclue** du faible effet : la pluie de base n'est qu'une part de la pluie (l'orographique
  et celle des sauts du mélange n'ont pas l'efficacité verticale) ; dans les reliefs, le mouvement vertical pèse peu.

## Troisième point de cap (2026-12-20, après PLU-b)

Question (garde-fou, 3 prédictions réfutées ; cartes des 4 seeds montrées) : garder et clore avec le champ, garder
sans champ, revenir au témoin, creuser la circulation. **Réponse de l'utilisateur : « Garder, clore »** (la
recommandation) : le mouvement vertical en service ; **PLU-c**, le cycle de la pluie gardé en champ du générateur pour
J2-d (plan et grille moyenne au bit près) ; contre-lecture ; clôture. La saison sèche attend la forme de la
circulation (HUM-2b-2 : une convergence étroite et forte qui suit le soleil).

## PLU-c : le cycle de la pluie, champ du générateur (2026-12-20)

- **Ce qui est gardé** : `humidity_grid::RainCycle` (l'indice de pluie p de chaque moment de l'année sur la grille,
  ≈ 0,9 Mo par moment), calculé avec la grille moyenne (`HumidityGrid::build_with_cycle`, la grille au bit près :
  empreinte ci-dessous) ; `WorldGen::rain_cycle_globe`, `WorldGen::seasonal_precipitation(x, y, c)` : p au facteur de
  saison c = cos 2πt par le polynôme de Lagrange des moments (degré 2 ; la quadrature de Gauss-Tchebychev à 3 nœuds
  est exacte jusqu'au degré 5 : sa moyenne sur l'année est la pluie annuelle), borné à 0 ; `None` sur le plan, hors
  des faces, sans la grille. Lu par rien avant J2-d.
- **Pour J2-d** : c = 1 quand les ceintures du vent sont au plus au nord ; la simulation place ce moment dans son
  calendrier (sur la Terre, la convergence intertropicale est au plus au nord de juillet à octobre, `ascendance.txt`) ;
  p est un indice (l'échelle de h), pas des mm.
- **Test** : `tests/globe.rs::la_pluie_a_une_saison_dont_la_moyenne_est_la_pluie_de_l_annee` (seed 42, terres de
  5-25°) : la moyenne des moments est la pluie annuelle à 10⁻⁹ près, l'écart relatif des moments extrêmes est entre
  0,1 et 1,5 ; rouge vu en neutralisant le cycle (p du moment du milieu à toute saison : « moyenne 0,279, annuelle
  0,328 »).
- **Mesures** : empreinte de l'humidité et de la pluie du globe identique avant (`9b43feeb`) et après (42 :
  `bce8428e1d08bcf7`, 7 : `1f3f16a0732d25d4`) ; `cairn-worldgen` 54/54 (1 ignoré), `tests/globe.rs` 7/7 ; tests du
  globe de `cairn-sim` (`sur_le_globe`) 2/2 ; l'espace de travail compile (`cargo check --workspace --tests`).

## Débat (2026-12-20, contre-lecture)

Contradicteur (Opus) sur ce fichier, le code et les sorties. Mesures de réponse : `globe_pluie` augmenté (r1 et part
d'hiver de h seul, part des terres où p(c) passe sous 0), témoin / subsidence seule (k = 0) / centre, 4 seeds,
`out/plu/d/` ; lecture par bande, `scripts/plu/bandes.py`.

1. **La phase n'est pas corrigée à 5-10°, là où la saison du modèle est la plus forte** → **retenu, mesuré, conclusion
   changée**. Part à pluie d'hiver à 5-10° : 0,78 → 0,79 (42 N), 0,62 → 0,61 (42 S), 0,69 → 0,66 (1337 N), 0,74 → 0,71
   et 0,88 → 0,84 (2024), ≈ 0,45 (7) ; la Terre 0,05-0,07. La baisse de la médiane vient de 10-25° (15-20° : − 0,17 à
   − 0,28). **Cause mesurée** : h seul culmine en hiver à 5-10° (part 0,62-0,91 sur 42, 1337 N, 2024 ; r1 de h 0,29-0,52) :
   la convergence du modèle est un calme peu alimenté, h y baisse quand la ceinture passe l'été. Le champ RainCycle
   donnerait à J2-d **une saison humide en hiver à 5-10°** sur 3 seeds.
2. **« L'addition de phases » est une lecture** → **retenu, la lecture est remplacée par la mesure** : sous la
   subsidence, l'eau gardée en hiver monte h (part d'hiver de h à 15-20° : 0,18-0,59 → 0,43-0,82 sur les 4 seeds) et
   compense la baisse d'efficacité : c'est le bilan d'eau qui annule l'effet, pas des phases sans lien. Le calcul du
   second point de cap l'ignorait.
3. **La mise en service n'est pas jugée contre le statu quo** → **retenu pour l'écrit** : à 30-40° N, deux seeds se
   rapprochent de la Terre (0,46 : 42, 2024), deux s'en éloignent (7, 1337) ; r1 reste hors de la fourchette avant et
   après ; la forêt de 15-35° (− 6 à − 12 points) n'a pas de référence mesurée. La décision de l'utilisateur (garder,
   sur les cartes) est prise avec ces chiffres ; le verdict de PLU-b est corrigé ci-dessous. La référence de la forêt
   de 15-35° au registre.
4. **Deux changements à la fois** → **retenu, mesuré** : la subsidence seule (k = 0) fait presque tout : forêt des
   terres 0,224 / 0,405 / 0,421 / 0,330 (centre 0,231 / 0,419 / 0,435 / 0,338 : l'ascendance rend 0,7 à 1,4 point) ;
   pluie d'hiver de 5-25° 0,42 / 0,26 / 0,28 / 0,53 (centre 0,42 / 0,21 / 0,23 / 0,49). L'ascendance n'ajoute qu'une
   petite part. Le couplage de `ascent_slope` à `subsidence_omega_peak` (même échelle de la circulation) est écrit dans
   le code ; un drapeau séparé n'est pas ajouté (écarté : sans usage tant que la subsidence est en service).
5. **Q1 « tenue de justesse » est complaisant ; SI et mois secs absents** → **retenu** : Q1 est dite tenue au critère
   écrit, mais le critère était trop large ; SI 5-25° 0,11-0,21 (Terre 0,58-0,94), sec3 0,01-0,12 (Terre 0,80-0,97) :
   écrits dans le verdict.
6. **Le test de RainCycle est en partie tautologique** → **retenu en partie** : la moyenne des moments égale la grille
   par construction ; le test vérifie que le polynôme passe par les moments (rouge vu en le neutralisant), pas une
   grandeur physique ; le seuil d'écart passerait au témoin. Le bornage est mesuré : p(c) passe sous 0 un mois au
   moins sur 0 à 0,6 % des terres de 0-25° : négligeable.
7. **La phase du champ est mal posée pour J2-d** (un seul c pour tout le globe, sans retard ; « juillet-octobre » serait
   une constante réglée) → **retenu** : écrit comme condition du branchement (ci-dessous).
8. **Le chantier ne sert plus son but** (la saison sèche n'est pas livrée) → **retenu** : PLU se clôt sans la saison
   sèche ; **RainCycle ne se branche pas à J2-d** avant que la phase de 5-10° et l'amplitude soient corrigées
   (HUM-2b-2, le côté de l'offre : l'évaporation de la mer et le vent stationnaire selon la saison) — choix de Claude,
   `CONTEXTE.md`.
- **Axe 3, la divergence du vent décalé sans dφ₀/dφ** (≈ 15 % d'ascendance d'été manquante, calcul) : au registre avec
  HUM-2b-2 (déjà noté à HUM-2b, point 5).

**Verdict de PLU-b, corrigé** : le mouvement vertical, surtout la subsidence, ramène le maximum vers l'été à 10-25° et
vers l'hiver à 30-40° N sur 2 seeds (s'en éloigne sur 2) ; il ne touche pas la contre-phase de 5-10°, qui vient de h ;
il ne fait pas de saison sèche (r1 0,15-0,28, SI 0,11-0,21, sec3 0,01-0,12 aux tropiques) ; son plus gros effet est
annuel (forêt de 15-35° − 6 à − 12 points).
