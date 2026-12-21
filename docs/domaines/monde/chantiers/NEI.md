# NEI — la neige du globe (morceau de J2-c)

Ouvert le 2026-12-20 comme dernier morceau de l'étape J2-c (`J2-c.md` : « ANO, PLU, NEI ensuite, une à la fois »), sur
la demande de l'utilisateur (« Lance NEI »). Type B (règle 11) : la neige n'existe pas dans le code (ni état, ni
effet). La porte de 2026-11-09, côté faune (`../../faune/chantiers/NEI.md`), ne passait pas : pas d'années qui
varient, **pas d'entrée amont** (la pluie sans unité). Ici, la neige est **le climat** : où et combien de temps elle
tient, quelle épaisseur ; ses effets sur la faune (accès au fourrage, marche) restent au domaine faune, après J2-d.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : **clos le 2026-12-21** (point de cap, décision de l'utilisateur : « Clore, manques au registre ») ; repris le même jour après EAU ; suspendu le 2026-12-20 (l'eau d'abord)
- **Sert** : J2 (le globe), critère 4 (le climat à la latitude vraie) et le BRIEF §2 (hivers rudes) : la saison de
  neige que liront la faune (CHA-5, HIV : accès au fourrage) et les humains (froid, marche) quand la simulation vivra
  sur le globe (J2-d).
- **Ouvert le** : 2026-12-20
- **Échéance** : 2026-12-23
- **Critère de fin** : (1) la loi de la neige de la Terre mesurée (durée, épaisseur) et ce qui la commande ; (2) la
  saison de neige du globe en champ du générateur (comme `seasonal_cycle`, lu par rien avant J2-d), sur 4 seeds,
  jugée contre la Terre par bande avec un seuil écrit avant ; plan au bit près, testé ; (3) ou, si l'entrée manque,
  le manque nommé et une question « point de cap ».
- **Chaîne** : J2 → J2-c → NEI → NEI-b (NEI-a clos)
- **Profondeur** : 2
- **Profondeur autorisée** : 2
- **Dernier point de cap** : le commit de clôture (2026-12-21) ; avant : 2aa207e4 (2026-12-20, suspension), d799eb78 (ouverture)
- **Dérogations** : 2026-12-21, après NEI-b2 (seuil écrit avant : C2 réfutée hors du sens du relief), décision de l'utilisateur « Clore, manques au registre (Recommandé) » : NEI clos, le champ gardé, `NEI-c` au registre, J2-d ensuite. 2026-12-20, après NEI-a (garde-fou : prédictions réfutées), décision de l'utilisateur « Suspendre NEI, l'eau d'abord » (la recommandation) : NEI suspendu, `EAU` ouvert à part (une seule échelle de temps de l'eau du globe). 2026-12-20, profondeur 2 accordée par l'utilisateur (réponse « Pluie en mm d'abord », la recommandation, qui annonçait 2 à 3 morceaux) : NEI-a la pluie en mm, NEI-b le manteau neigeux.

## Lecture : le code contre la Terre (2026-12-20, `f53198e7`)

- **Le code** : aucune neige (`grep -i snow\|neige crates` : une couleur de carte, deux commentaires de la faune).
  Ce que sait le globe de son climat : la température moyenne au niveau de la mer (J2-c1), la demi-amplitude A1 et le
  retard de la saison (J2-c2), la pente de 6,5 °C/km ; la pluie est un **indice sans unité** (p = h × indice du pas,
  h ∈ [0, 1] relatif à l'air de la mer, SUB-1), sa saison gardée en champ (`RainCycle`, PLU) mais non branchée.
- **La Terre** (`scripts/nei/terre.py`, NCEP-NCAR R1, grille T62, climatologies journalières 1991-2020 ; sortie
  `out/nei/terre.txt`, non suivie) : par maille de terre hors calottes (3 970 mailles ; 1 944 de calottes), jours de
  neige au sol D1 (≥ 1 mm d'eau) contre jours sous 0 °C N0 (air à 2 m) :

| \|lat.\| Nord | N0 | N0 sinusoïde | D1 | D10 | T moyenne | A1 |
|---|---|---|---|---|---|---|
| 30-40° | 18 | 0 | 70 | 0 | 13,5 | 12,7 |
| 40-50° | 133 | 131 | 163 | 98 | 6,5 | 15,9 |
| 50-60° | 189 | 184 | 220 | 180 | − 0,3 | 17,6 |
| 60-70° | 241 | 230 | 284 | 238 | − 7,6 | 18,8 |
| 70-80° | 273 | 263 | 319 | 271 | − 12,4 | 19,3 |

  Sur les 2 318 mailles à froid ou à neige : **la durée suit le froid** (corrélation de rang D1 ~ N0 0,905 ; pente
  0,94) ; la neige tient **39 jours de plus** que le froid (médiane ; p10 + 10, p90 + 81 : la fonte prend du temps, la
  neige tombe aussi par 0 à + 2 °C). **La sinusoïde suffit** : N0 lu sur la moyenne et l'harmonique annuelle de la
  maille (tout ce que sait le globe) ne s'écarte du vrai que de − 5 jours (p10 − 16, p90 + 5) ; D1 ~ N0 sinusoïde 0,891.
  Le froid sans neige (≥ 60 jours sous 0 °C, neige moins de la moitié) : 11 mailles seulement (pluie froide 96 mm
  contre 176) : la sécheresse ne prive presque nulle part de neige.
- **L'épaisseur** : l'équivalent en eau au maximum de R1 vaut 21-29 mm de 40° à 80° N (médianes), corrélé au froid
  (rang 0,64) plus qu'à la pluie tombée sous 0 °C (0,51 ; rapport 0,14). **Non retenu comme référence** : la forêt
  boréale porte couramment 100 à 200 mm d'eau au maximum (ordre de grandeur connu, **à sourcer**), R1 paraît 4 à 7 fois
  trop bas. Une référence d'épaisseur (GlobSnow, ERA5-Land, réseau de stations) reste à trouver.

## Ce qui manque

1. **La durée** a une entrée : la température du globe (moyenne, A1, retard). Le mécanisme (accumuler sous 0 °C, fondre
   au degré-jour) a besoin d'une pluie en mm pour dire **quand** la fonte finit ; la loi de la Terre (D1 ≈ N0 + 39 j)
   n'en a pas besoin, mais elle est un résultat pris pour une entrée (règle 10, « les valeurs naissent de l'usage »).
2. **L'épaisseur** (ce que lit la faune : creusement sous 20 cm, accès bloqué au-delà de 50 cm, `faune/SOURCES.md`)
   demande la pluie en mm, que le globe n'a pas, et une référence de la Terre, que R1 ne donne pas.

## Décision (2026-12-20, utilisateur, sur la recommandation)

**La pluie en mm d'abord** (NEI-a), puis le manteau neigeux par degré-jour sur la saison du globe (NEI-b) : durée et
épaisseur sortent du même mécanisme ; la loi de la Terre (D1 ≈ N0 + 39 j) sert de second compteur. Écartés : la durée
seule par la loi (un résultat pris pour une entrée), NEI renvoyé à J2-d.

## NEI-a — la pluie du globe en mm

*Lu sur le modèle d'avant EAU (λρ = 1 600 km au v̄ de la sphère, 100 pas par τ) ; la pluie du globe depuis EAU : `EAU.md`, « Bilan ».*

### Lecture (2026-12-20)

Le modèle dit déjà ce qui tombe, en part de l'eau de l'air : à chaque pas sur terre, l'air (humidité h, en part de
l'air de la mer) perd `base_rainout` × l'indice de pluie (p = h × indice, `HumidityGrid::precipitation_at` ; la part ρ
rendue à l'air n'enlève rien à la pluie brute). Pour des mm, il manque deux choses :

1. **L'eau de l'air de la mer** W_mer (mm d'eau précipitable), selon la latitude et la saison : à lire sur la Terre
   (NCEP R1 `pr_wtr`, mailles de mer), ramenée tel quel (l'équivalence d'échelle garde les durées et les colonnes
   d'air).
2. **La durée d'un pas** Δt : P = W_mer × `base_rainout` × p / Δt. Aujourd'hui Δt = τ / 100 = 2,1 h (choix de Claude
   de SEC, non sourcé), d'où une vitesse de transport implicite de 7,8 m/s (`humidity.rs`) et, au globe de Cairn
   (`base_rainout` = 0,057), un temps de vidange des terres T_P = Δt / `base_rainout` ≈ 1,6 jour. Sur la Terre, W / P
   sur les terres vaut de l'ordre de 10 jours (W ≈ 25 mm, P ≈ 2,2 mm/j, ordre de grandeur à mesurer). **Écart
   attendu par construction** : la vitesse qui fixe λρ (van der Ent et Savenije 2011, λρ = W u / E) est la vitesse
   **nette** du transport de la vapeur |Q| / W, que le registre de SEC demande de sourcer ; 7,8 m/s est une vitesse de
   vent.

### Prédictions (écrites avant la mesure)

- **A1** (témoin, Δt actuel) : la pluie des terres du globe en mm, médiane par bande de 10° sur 4 seeds, vaut **3 à
  8 fois** celle des terres de la Terre (GPCP v2.3, `scripts/plu/terre.py`) dans chaque bande de 0° à 60°. Réfutée si
  le rapport médian des bandes tombe sous 2 ou au-dessus de 12, ou s'il varie de plus d'un facteur 3 entre bandes (alors
  c'est la forme en latitude, pas Δt, qui manque).
- **A2** : la vitesse nette du transport de la vapeur |Q| / W sur la Terre (mesurée sur NCEP R1, colonnes de q, u, v,
  ou sourcée) vaut **1 à 3 m/s** en moyenne sur les terres ; Δt qui s'en déduit rapproche le rapport de A1 de 1 à un
  facteur 2 près.
- **Seuil de décision** : si A1 et A2 tiennent, NEI-a remplace la durée du pas par celle que donne la vitesse sourcée
  (un changement, une chose), avec ce qu'il fait au mélange par pas (σ₁ dépend de Δt) mesuré à part ; sinon, le
  mécanisme manquant est nommé et la question va à l'utilisateur.
- **Ce qui est un choix non sourcé** : la pluie brute (ρ compris) comparée à GPCP, qui mesure la pluie brute ; W_mer
  pris à la même latitude que la terre (l'air vient de la mer en amont, pas toujours à la même latitude).

### Mesures (2026-12-20, code `c49ff81a` + l'instrument `globe_pluie_mm`)

**A1, le témoin** (`globe_pluie_mm`, 4 seeds, réglage en service ; `scripts/nei/pluie_mm.py` ; sorties
`out/nei/pluie_globe.csv`, `out/nei/pluie_mm.txt`, non suivies). W_mer de la Terre (NCEP R1 `pr_wtr`, mer, annuel) :
42 mm à l'équateur, 32 à 20°, 26 à 30°, 20 à 40°, 15 à 50°, 10 à 60°. Au globe, `base_rainout` 0,066-0,068, Δt = 2,14 h,
d'où un temps de vidange des terres T_P = 1,30-1,35 jour. Pluie des terres, médianes pondérées par l'aire, mm/jour :

| \|lat.\| | Terre (GPCP) | W terre | W / P Terre (j) | seed 7 | 42 | 1337 | 2024 | rapport |
|---|---|---|---|---|---|---|---|---|
| 0-10° | 4,89 | 39,3 | 8,2 | 17,7 | 11,8 | 25,6 | 14,5 | 3,3 |
| 10-20° | 2,60 | 27,6 | 10,9 | 15,3 | 9,4 | 19,6 | 16,3 | 6,1 |
| 20-30° | 1,05 | 18,8 | 18,3 | 12,6 | 7,8 | 12,1 | 9,0 | 10,1 |
| 30-40° | 1,34 | 15,0 | 8,6 | 10,2 | 5,5 | 7,9 | 6,5 | 5,4 |
| 40-50° | 1,57 | 13,2 | 8,1 | 9,3 | 3,5 | 5,4 | 9,9 | 4,7 |
| 50-60° | 1,74 | 11,3 | 6,7 | 5,9 | 2,3 | 6,3 | 6,7 | 3,5 |
| 60-70° | 1,28 | 8,1 | 5,8 | 3,3 | 1,0 | 4,4 | 4,0 | 2,8 |

Rapport médian des bandes **4,7** (dans 3-8), mais de 2,8 à 10,1 : **max / min 3,55 > 3, A1 réfutée sur sa forme**. Le
pic est la bande des déserts (20-30°), où la Terre sèche (W / P = 18 jours) et le globe non : le défaut connu de PLU
(pas de saison sèche, subtropiques trop humides), pas la durée du pas.

**A2, la vitesse du transport** (`scripts/nei/transport.py`, NCEP R1, q, u, v de 1000 à 300 hPa, écoulement moyen
de chaque mois, sans le transport par les perturbations ; sortie `out/nei/transport.txt`) : |Q| / W sur les terres
(sous 1 000 m) **2,7 m/s** (vecteur de l'année ; 3,3 en moyenne des mois), 1,9-4,2 selon la bande ; sur toute la
Terre, en moyenne pondérée par l'aire (le pendant de v̄, le vent moyen de la sphère du modèle) **5,0 m/s** (5,5). Le
modèle suppose 7,8 m/s au vent moyen. Au pendant exact (la sphère), Δt ne s'allonge que de 1,4 à 1,6 : le rapport de
A1 tomberait à ≈ 3, **A2 réfutée** (le facteur 2 n'est pas atteint). Aux vitesses des terres, il tomberait à ≈ 1,6.

**La longueur de recyclage qu'impliquent ces mesures** (même script ; E de la chaleur latente de NCEP R1) : λρ = W u / E
sur les terres vaut **2 800 km** (vecteur de l'année ; 3 400 en moyenne des mois), 2 200 à 3 500 selon la bande, plus
encore avec le transport par les perturbations (absent). Le modèle a λρ = 1 600 km (SEC, décision de l'utilisateur,
dans la fourchette sourcée de van der Ent et Savenije 2011, 500-2 000 km sous les tropiques, 3 000-5 000 en climat
tempéré). **Le jeu cohérent de la Terre** : u ≈ 2,7 m/s, λρ ≈ 2 800 km, ρ = 0,65 donnent T_P = ρ λρ / u ≈ 7,8 jours,
celui que mesure W / P (6-18 jours). **Le modèle** : u implicite 7,8 m/s, λρ = 1 600 km, T_P ≈ 1,3 jour. La pluie du
globe en mm est 5 fois trop forte parce que **les deux** s'écartent de la Terre dans le même sens : la vapeur y va
trois fois trop vite et y tombe sur une longueur deux fois trop courte.

### Contre-lecture (contradicteur, 2026-12-20, après A1 et A2 réfutées) et réponses

1. **« Le jeu cohérent de la Terre » est une identité** (λρ = W u / E donne T_P = ρ λρ / u = ρ W / E = W / P) : seul
   le rapport u / λρ est contraint ; u sans les perturbations (q'v') est biaisé vers le bas, λρ avec lui. **Accepté** :
   la phrase « les deux s'écartent dans le même sens » ne tient pas ; ce qui tient : **le modèle fait pleuvoir ses
   terres en 1,3 jour quand la Terre met 6 à 18 jours** (W / P), et il tient en même temps τ = 8,9 jours pour le
   mélange : **il se contredit lui-même** sur l'échelle de temps de l'eau. Le partage entre u et λρ demande le
   transport complet (R1 à 4 relevés par jour, quelques Go) ou le u de van der Ent et Savenije.
2. **Le facteur 5 n'est pas un scalaire** (déduit du tableau, p ≈ h : l'eau de l'air du modèle vaut 0,55-0,75 fois
   celle des terres de la Terre ; il fait pleuvoir 6 à 14 fois trop vite un air 25-45 % trop sec) ; ramener T_P seul
   rendrait 0-10° et 40-70° trop secs (0,5-0,8) avant que h ne remonte. **Accepté**, non mesuré (les colonnes sont
   dans `pluie_globe.csv`).
3. **La conversion est juste dans sa forme** ; Δt n'entre dans la dynamique que par σ₁ (les 7,8 m/s ne sont que le
   choix N = 100). Risques de facteur : la pluie orographique gonflée par le relief trop raide (REL-c), GPCP lissé à
   2,5°, W_mer et h qui varient ensemble dans l'année. **Accepté**, non mesuré.
4. **Biais de `transport.py`** : niveaux extrapolés sous le sol, E > 0,2 écarte les déserts, le vecteur de l'année
   annule les moussons, le biais de E de R1 à sourcer ; u et λρ sans doute trop bas tous deux. **Accepté.**
5. **Les déserts de SEC** : u seul (N ≈ 290) multiplie σ₁ par ≈ 1,7 (≈ 11 km ; la première version de SEC, à 15 km,
   effaçait les déserts) ; u et λρ ensemble les effacent davantage ; une conversion à part (T_P pris sur W / P de
   GPCP) est un résultat pris pour une entrée (règle 10) et ferait une neige que le bilan d'eau ne connaît pas. Autre
   explication : les déserts de SEC compensent peut-être une erreur (λρ court, N arbitraire) qui cache la saison
   sèche manquante (PLU). **Accepté** : la pluie en mm touche le cycle de l'eau entier.
6. **A1 n'est réfutée que par la bande 20-30°** (sans elle, max / min 2,2) ; la bande de la neige (40-70°) va de 2,8 à
   4,7. **Accepté.**
7. **NEI-a est devenu une refonte du cycle de l'eau** (SEC, σ₁, déserts) : une profondeur 3 de fait. Pour la durée, la
   pluie compte peu ; pour l'épaisseur, aucune référence de la Terre (R1 écarté). **Accepté, et mesuré** (ci-dessous).
8. **Le pendant de 7,8 m/s pour la pluie des terres est le vent des terres du modèle**, non mesuré. **Accepté.**

**Mesure du point 7** (`scripts/nei/degre_jour.py`, NCEP R1 : air à 2 m journalier, pluie mensuelle ; manteau par
degré-jour, neige sous 0 °C, fonte DDF = 3 mm/°C/jour, deux ans de mise en route ; 2 107 mailles de terre à froid,
hors calottes ; sortie `out/nei/degre_jour.txt`) : contre D1 de R1, écart médian − 19 jours (|écart| 21 j, corrélation
0,89). Sur les 2 047 mailles à au moins 30 jours de neige, la durée bouge de **− 16 jours** (p10 − 26, p90 − 12) avec
la pluie × 0,2, de **+ 27 jours** (+ 16 à + 47) avec la pluie × 5 ; de + 5 / − 6 jours avec DDF 2 / 6 ; de + 1 jour avec
la neige sous + 1 °C. **La pluie du globe telle qu'elle est (≈ × 4,7) allongerait la durée de 3 à 4 semaines** ; son
épaisseur serait fausse d'un facteur de cet ordre.

## Point de cap (2026-12-20, décision de l'utilisateur, sur la recommandation)

**NEI suspendu, l'eau d'abord** : un chantier à part, `EAU` (`EAU.md`), donne au globe une seule échelle de temps de
l'eau (le transport complet de la vapeur mesuré sur la Terre, puis la part de désert sous plusieurs réglages, 4 seeds).
NEI reprend ensuite : NEI-a se relit sur la pluie d'EAU (l'instrument `globe_pluie_mm` et `scripts/nei/pluie_mm.py`
restent), NEI-b (le manteau par degré-jour) après une référence d'épaisseur sourcée (ERA5-Land, GlobSnow, réseau de
stations). Écartés : la durée tout de suite avec la pluie telle qu'elle est (+ 3 à 4 semaines), la refonte de l'eau
gardée dans NEI.

**Ce que j'ai pu manquer** : la mesure du degré-jour lit la pluie de R1 (prate), elle-même un produit de modèle ; la
sensibilité de la durée a été mesurée sur la Terre, pas sur le globe, dont les hivers (J2-c2) et les terres diffèrent ;
le seuil de 1 mm d'eau fait la durée la plus longue possible (10 mm la raccourcit d'un mois aux latitudes moyennes,
`terre.py`).

## Reprise (2026-12-21, après EAU, `03a44191`)

**NEI-a clos sur la pluie d'EAU** (`EAU.md`, EAU-c) : les bandes de la neige (40-70°) pleuvent 1,1-1,6 fois la Terre
en médiane, 1,5-2,8 en moyenne ; l'excès est la pluie du relief (`ORO` au registre). La conversion en mm reste dans
`scripts/nei/pluie_mm.py` (W_mer de la Terre × `base_rainout` × p / Δt) : le générateur n'a pas encore de pluie en mm,
NEI-b2 la lui donnera s'il en a besoin. La durée de la neige dépend peu de la pluie (− 16 / + 27 jours pour × 0,2 / × 5,
point 7) ; l'épaisseur en dépend au premier ordre.

## NEI-b1 — la référence d'épaisseur : les stations de la Terre

### Lecture (2026-12-21)

Ce que lit la faune est une **hauteur** de neige (creusement sous 20 cm, accès bloqué au-delà de 50 cm,
`faune/SOURCES.md`). R1 est écarté (équivalent en eau 4 à 7 fois trop bas). **GHCN-Daily** (NOAA NCEI) mesure la
hauteur de neige au sol chaque jour (SNWD, mm) avec l'air (TMAX, TMIN) et la pluie (PRCP) **à la même station** :
9 974 stations de 30° à 80° N ont SNWD jusqu'en 2020 sur au moins 20 ans (6 406 aux États-Unis, 690 au Canada, 588 en
Russie, 503 en Allemagne, 448 en Suède). Il sert deux fois : la référence par bande (hauteur maximale de l'hiver, jours
au-dessus de 1, 20 et 50 cm), et le juge du mécanisme (un manteau par degré-jour nourri par l'air et la pluie de la
station, contre la hauteur mesurée : deux compteurs indépendants). Les stations qui mesurent aussi l'équivalent en eau
(WESD, surtout aux États-Unis) donnent la densité du manteau, mesurée plutôt que posée.

Échantillon : stations sous 1 000 m (comme les terres de la comparaison par bande), hivers 1991-2020 complets (≥ 90 %
des jours d'octobre à mai pour SNWD, TMAX, TMIN, PRCP), au moins 15 hivers ; tirage stratifié par bande de 5° et par
continent (Amérique du Nord, Europe, Asie), au plus 25 stations par case, au hasard d'une graine fixée. Le globe n'a
qu'une climatologie (moyenne, A1, retard ; pas de météo du jour, l'anomalie est éteinte jusqu'à J3) : le manteau est
donc aussi nourri par la **climatologie de la station** (moyenne des hivers, jour par jour), pour mesurer ce que perd
le globe.

### Prédictions (écrites avant la mesure)

Modèle : neige si T < 0 °C (T = (TMAX + TMIN) / 2), fonte DDF × T si T > 0 avec DDF = 3 mm/°C/jour (choix ; fourchette
2-6 de `degre_jour.py`, à sourcer), hauteur = équivalent en eau / ρ avec ρ = 0,25 (choix, à juger contre la densité
mesurée). Durée : jours à au moins 1 cm.

- **B1** (mécanisme, météo réelle de chaque hiver) : contre la hauteur mesurée, médiane des hivers de chaque station,
  la durée s'écarte de **moins de 20 jours** en médiane (corrélation entre stations ≥ 0,85) ; la hauteur maximale
  modèle / mesure vaut **0,6 à 1,6** en médiane (corrélation de rang ≥ 0,6). Réfutée hors de 0,5-2 ou sous 0,5 de
  corrélation.
- **B2** (climatologie de la station) : dans le froid continental (≥ 120 jours sous 0 °C), la durée reste à 20 jours de
  B1 et la hauteur maximale à 0,6-1,6 fois la mesure ; dans les hivers doux (< 60 jours sous 0 °C), l'erreur dépasse
  un facteur 2 dans un sens ou l'autre (tout neige ou tout pluie autour de 0 °C).
- **B3** (la loi de la Terre, mesurée) : médiane par bande de la hauteur maximale de l'hiver : 30-40° **< 5 cm**,
  40-50° **10-30 cm**, 50-60° **30-60 cm**, 60-70° **50-90 cm** ; jours à au moins 20 cm : 40-50° 0-40, 50-60° 60-130,
  60-70° 120-190.
- **B4** (densité, stations à WESD) : densité moyenne de l'hiver, médiane **0,20-0,30**.
- **Seuil de décision** : si B1 tient, le degré-jour est retenu pour le globe ; si B2 tient dans le froid
  continental, le globe peut le porter sur sa climatologie (NEI-b2) ; sinon, ce qui manque (la météo du jour : `NTP`,
  l'anomalie éteinte) est nommé et la question va à l'utilisateur.
- **Ce qui est un choix non sourcé** : le seuil de 0 °C (une fourchette 0-2 °C dans la littérature, à sourcer ; + 1 °C
  ne change la durée que d'un jour, point 7), DDF, ρ fixe (le manteau se tasse), la moyenne (TMAX + TMIN) / 2.
- **Régime** : stations de plaine de l'hémisphère Nord, 1991-2020, surtout États-Unis, Canada, Europe, Russie ; la
  forêt et la toundra mêlées (le vent tasse et emporte la neige de la toundra : Sturm et al. 1995, à sourcer).

### Mesures (2026-12-21, `25519bda` ; `scripts/nei/ghcn_choisir.py`, `scripts/nei/ghcn_manteau.py` ; sorties `out/nei/ghcn_manteau_ts{0,1}.{csv,txt}`, non suivies)

583 stations tirées (25 par bande de 5° et continent), **145 retenues** (au moins 15 hivers complets) : 35 de 30-40°,
46 de 40-50°, 35 de 50-60°, 25 de 60-70°, 4 de 70-80° ; **aucune d'Asie** : les stations russes et japonaises de GHCN
n'écrivent la hauteur de neige que les jours où il y en a (absente = nulle ou non mesurée, indiscernables). Le régime
est celui de l'Amérique du Nord et de l'Europe ; l'intérieur de la Sibérie manque. Neige sous 0 °C (prédit) et sous
1 °C (le seuil moyen sourcé depuis, Jennings et al. 2018, `SOURCES.md`) :

| | durée − mesure (médiane, \|écart\|, corrélation) | hauteur max modèle / mesure (médiane, p25-p75, rang) |
|---|---|---|
| B1, météo de l'hiver, 0 °C | − 4 j, 10 j, 0,971 | 0,58 (0,43-0,76), 0,847 |
| B1, 1 °C | + 1 j, 10 j, 0,976 | 0,70 (0,51-0,94), 0,851 |
| B2, climatologie de la station, 0 °C | + 27 j, 32 j, 0,902 | 1,31 (0,62-2,31), 0,638 |
| B2s, sinusoïde et pluie constante (ce que sait le globe), 0 °C | + 36 j, 36 j, 0,907 | 1,95 (1,17-3,14), 0,691 |

Par régime (0 °C ; durée, hauteur) : froid continental (≥ 120 jours sous 0 °C, 47 stations) B1 − 2 j × 0,63, B2 + 25 j
× 1,24, B2s + 29 j × 1,87 ; entre-deux (60-120 j, 32) B1 − 4 j × 0,57, B2 + 50 j × 2,17, B2s + 60 j × 3,00 ; hiver doux
(< 60 j, 66) B1 − 10 j × 0,47, B2 et B2s × 0 (à 1 °C : × 1,28 et × 1,61).

La mesure par bande (médianes des stations) : 30-40° 0 cm (p75 10) ; 40-50° **30 cm** (15-39 ; Amérique 32, Europe 17),
62 jours à 1 cm, 9 à 20 cm ; 50-60° **29 cm** (13-46 ; Amérique 40, Europe 10), 75 / 13 jours ; 60-70° **58 cm**
(49-89), 186 / 152 jours, 20 jours à 50 cm ; 70-80° (4 stations) 32 cm, 244 / 123 jours.

- **B1 tenue** : la durée à 10 jours près (corrélation 0,97) ; la hauteur 0,58 à 0 °C (sous 0,6, au-dessus du seuil de
  réfutation 0,5), **0,70 au seuil sourcé de 1 °C**, rang 0,85. Le modèle est bas, comme on l'attend de la pluie des
  pluviomètres, qui perdent une part de la neige au vent (à sourcer), et d'une densité constante, quand la neige
  fraîche est plus légère.
- **B2 réfutée sur la durée** : dans le froid continental, la climatologie ajoute 27 jours à B1 (prédit moins de 20) ;
  la hauteur y tient (× 1,24). Entre-deux, + 50 jours et × 2,2 ; dans les hivers doux, tout ou rien (prédit). **Sur une
  climatologie, chaque jour d'hiver gèle** : ni redoux qui fond, ni pluie froide ; la sinusoïde du globe (B2s) fait pire,
  + 29 à + 60 jours et × 1,9 à 3.
- **B3 tenue sauf à 50-60°** : 30 cm (prédit 30-60) et 13 jours à 20 cm (prédit 60-130) : la bande est européenne et
  maritime à 50-60° (Pays-Bas, Allemagne, sud de la Suède : 10 cm) ; l'Amérique y a 40 cm. Le régime, pas la loi.
- **B4 non mesurée** : les 8 stations à WESD donnent une densité de 0,100 au p10 comme à la médiane : un équivalent
  tiré de la hauteur par la règle de 10 pour 1, non mesuré. ρ reste un choix (Sturm 2010 : 0,22-0,26 au départ).
- **Seuil** : le degré-jour est retenu ; **le globe ne peut pas le porter sur sa seule climatologie** (+ 29 à + 60
  jours, hauteur × 2 à 3). Ce qui manque : **la météo du jour** (l'écart de chaque jour à la moyenne).

### NEI-b1′ — la météo du jour en espérance (prédictions écrites avant la mesure)

Ce que le globe sait déjà de la météo du jour : l'écart-type de l'anomalie journalière, **0,43-0,52 fois la
demi-amplitude A1 en hiver, 0,24-0,36 en été** (cinq stations, `SOURCES.md`, ANO). Le manteau peut lire la météo en
**espérance** (le degré-jour positif à loi normale des modèles de calotte, Reeh 1991, Calov et Greve 2005, à sourcer) :
chaque jour, T suit une loi normale N(μ, σ) ; la part de neige vaut Φ((T_s − μ) / σ), la fonte DDF × E[max(T, 0)]
= DDF × (σ φ(μ/σ) + μ Φ(μ/σ)). Sans tirage, une fonction de la climatologie et de σ. Variantes :

- **B2t** (diagnostic) : l'air de la climatologie, la pluie de chaque hiver ; **B2p** : l'air de chaque hiver, la pluie
  de la climatologie. Prédit : B2p à 5 jours et 20 % de B1 ; B2t à 10 jours et 30 % de B2 (c'est l'air qui compte).
- **B5** (climatologie de la station et son σ mesuré, jour par jour) : durée − mesure **à 15 jours** en médiane dans le
  froid continental et l'entre-deux, **à 20** dans les hivers doux ; hauteur **0,5 à 1,3** fois la mesure dans chaque
  régime (B1 est à 0,5-0,7 : B5 ne fera pas mieux que la météo vraie, mais ne doit pas faire plus de 2 fois mieux).
- **B5s** (ce que saura le globe : la sinusoïde, σ = A1 × 0,47 au cœur de l'hiver et 0,30 au cœur de l'été, entre les
  deux selon la saison, la pluie de l'année constante) : durée − mesure à **25 jours** en médiane dans chaque régime,
  hauteur **0,5 à 2**.
- **Seuil de décision** : si B5s tient, NEI-b2 porte ce manteau sur le globe (champ du générateur, la loi de σ en
  entrée, sourcée) ; si B5 tient et B5s non, ce qui manque est la saison de la pluie (`RainCycle`, PLU) ou la forme
  de l'air ; si B5 non plus, la météo du jour doit être tirée (l'anomalie d'ANO, éteinte jusqu'à J3) : question à
  l'utilisateur. Neige sous 1 °C (sourcé) et 0 °C, DDF 3, ρ 0,25 comme B1.

### Mesures de NEI-b1′ (2026-12-21, `ghcn_manteau.py` à ce commit ; mêmes sorties)

Durée − mesure et hauteur / mesure, médianes ; froid continental / entre-deux / hiver doux ; neige sous 1 °C (0 °C entre
parenthèses quand il diffère) :

| | froid continental | entre-deux | hiver doux |
|---|---|---|---|
| B1 (météo vraie) | + 4 j × 0,68 | + 5 j × 0,72 | − 2 j × 0,68 |
| B2t (air de la climatologie, pluie vraie) | + 25 j × 1,17 | + 51 j × 2,25 | + 19 j × 1,26 (× 0) |
| B2p (air vrai, pluie de la climatologie) | + 9 j × 0,70 | + 26 j × 0,78 | + 22 j × 0,97 |
| B5 (en espérance, σ de la station) | − 31 j × 0,33 | − 56 j × 0 | − 22 j × 0 |
| B5s (en espérance, ce que sait le globe) | − 33 j × 0,73 | − 50 j × 0 | − 22 j × 0 |

σ de l'anomalie du jour en décembre-février, mesuré aux 145 stations : **0,46 A1** (p10 0,36, p90 0,57), la loi
sourcée d'ANO (0,43-0,52) retrouvée.

- **B2t tenue** (à 4 jours et 15 % de B2) : **c'est l'air du jour qui compte**. **B2p tenue sur la hauteur, réfutée sur
  la durée** (+ 9 à + 26 jours de B1 contre 5 prédits) : la pluie du jour compte un peu (une pluie lissée tombe aussi
  les jours de redoux, qu'une vraie pluie évite ou non).
- **B5 et B5s réfutées** (− 22 à − 56 jours, hauteur nulle hors du froid) : **le manteau en espérance fond trop**. La
  fonte en espérance s'applique chaque jour à un manteau moyen, alors que les jours chauds tombent souvent sur un sol
  sans neige où ils ne fondent rien (E[max(S − M, 0)] ≥ max(E[S] − E[M], 0)) ; le degré-jour à loi normale des calottes
  se somme sur l'année, il ne suit pas un manteau jour par jour. Le seuil renvoie à la météo tirée.

### NEI-b1″ — la météo du jour tirée (prédictions écrites avant la mesure)

Ce que saurait faire le générateur sans l'anomalie d'ANO (éteinte jusqu'à J3) : tirer, à graine fixée, une anomalie du
jour **AR(1)** pour chaque lieu : σ = la loi sourcée (A1 × 0,47 au cœur de l'hiver, 0,30 au cœur de l'été),
autocorrélation à un jour **0,80** (sourcée, ANO : 0,80-0,82 ; elle donne 0,33 à 5 jours et 0,11 à 10, sourcés
0,27-0,38 et 0,11-0,21) ; 30 hivers tirés, la médiane des hivers. La saison de neige est alors une statistique de
climat, fonction de la graine et du lieu, que le générateur peut tenir en champ. La corrélation entre lieux voisins ne
change pas une médiane par lieu : elle n'est pas tirée.

- **B6s** (ce que saura le globe : la sinusoïde, σ de la loi, pluie de l'année constante) : durée − mesure **à 20
  jours** en médiane dans chaque régime ; hauteur **0,5 à 1,5** fois la mesure (la pluie constante met trop de pluie en
  hiver dans le continental, où elle culmine l'été : plutôt haute).
- **B6** (diagnostic : la climatologie de la station, son σ mesuré, sa pluie lissée) : durée à **15 jours de B1** dans
  chaque régime, hauteur à 30 % de B1.
- **Seuil de décision** : si B6s tient, NEI-b2 porte ce manteau à météo tirée dans le générateur (champ de la saison
  de neige, la loi de σ et l'autocorrélation en entrée, sourcées) ; s'il ne tient que dans le froid, le champ est porté
  avec le manque écrit (les hivers doux) ; sinon, question à l'utilisateur.

### Mesures de NEI-b1″ (2026-12-21, `ghcn_manteau.py` à ce commit ; 30 hivers tirés, graine 1)

| neige sous 1 °C (0 °C) | froid continental | entre-deux | hiver doux | toutes (rang de la hauteur) |
|---|---|---|---|---|
| B1 (météo vraie) | + 4 j × 0,68 | + 5 j × 0,72 | − 2 j × 0,68 | + 1 j × 0,70 (0,85) |
| B6 (station, météo tirée) | + 8 j × 0,67 | + 33 j × 0,96 | + 26 j × 1,09 | + 20 j × 0,86 (0,78) |
| **B6s (ce que saura le globe)** | **+ 15 j × 1,12** (+ 10 j × 1,10) | **+ 38 j × 1,07** (+ 34 j × 1,01) | **+ 25 j × 1,18** (+ 19 j × 1,03) | + 28 j × 1,16 (0,79) |

Par bande, hauteur maximale B6s contre la mesure : 40-50° 34 / 30 cm, 50-60° 44 / 29 (Amérique 40, Europe 10), 60-70°
52 / 58 ; jours à 20 cm 19 / 9, 68 / 13, 114 / 152.

- **B6s tenue dans le froid continental** (+ 15 jours, × 1,12) **et sur la hauteur partout** (× 1,0-1,2) ; **réfutée
  sur la durée dans l'entre-deux** (+ 34 à + 38 jours) et à la limite dans les hivers doux (+ 19 à + 25).
- **B6 réfutée hors du froid** (+ 26 à + 33 jours de la mesure, au lieu de 15 de B1) : avec le σ de la station, la
  météo tirée garde un mois de trop dans l'entre-deux. C'est l'excès de B2p (l'air vrai, la pluie lissée : + 22 à + 26
  jours) : **la pluie tirée sans lien avec l'air** tombe autant les jours froids que les jours doux, quand la vraie
  pluie des hivers doux vient surtout avec l'air doux de la mer (une autre explication que les mêmes chiffres
  n'excluent pas : l'asymétrie des anomalies d'hiver, que la loi normale ignore).
- La hauteur de B6s (× 1,1) est au-dessus de B1 (× 0,7) : deux erreurs qui se compensent en partie (la neige en trop
  de la pluie sans lien, la neige en moins du pluviomètre et de la densité fixe).
- **Seuil** : B6s ne tient que dans le froid : **le champ est porté** (NEI-b2), avec le manque écrit — dans les hivers
  doux et l'entre-deux, la saison dure un mois de trop, faute du lien entre la pluie et l'air du jour (au registre,
  `NEI-c`). Neige sous **1 °C** (le seuil sourcé). Second compteur de la loi aux stations (hors du régime de R1, qui
  compte 1 mm d'eau) : durée à 1 cm − jours sous 0 °C **− 10 jours** en médiane (p10 − 48, p90 + 22 ; 90 stations à au
  moins 30 jours de gel).

## NEI-b2 — la saison de neige du globe

### Lecture (2026-12-21) et plan

Le générateur sait de chaque lieu du globe : l'air moyen à son altitude (`WorldGen::mean_temperature`, J2-c1), la
demi-amplitude A1 et le retard de la saison (`seasonal_cycle`, J2-c2), la pluie de l'année en part de l'eau de l'air
(`precipitation`). Il manque **la pluie en mm**, qui ne vit que dans `scripts/nei/pluie_mm.py` (P = W_mer(|lat|) ×
`base_rainout` × p / Δt). Deux commits, un par chose :

1. **NEI-b2a, la pluie en mm** : `WorldGen::precipitation_mm(x, y)` (globe seul ; W_mer de la Terre en table par
   latitude, NCEP R1, celle du script) ; jugée contre `pluie_mm.py` aux mêmes mailles (même chiffre à 1 % près : deux
   compteurs, un seul calcul).
2. **NEI-b2b, la saison de neige** : `WorldGen::snow_season(x, y)` (globe seul, `None` sur le plan), le manteau de
   B6s : la sinusoïde du lieu, σ = A1 × (0,385 − 0,085 cos) (0,47 au cœur de l'hiver, 0,30 au cœur de l'été),
   anomalie AR(1) à 0,80, neige sous 1 °C, fonte 3 mm/°C/jour, densité 0,25 ; 30 années tirées de la graine du monde,
   **une seule suite d'anomalies réduites pour tout le globe** (chaque lieu la porte à son σ : le champ est lisse,
   une fonction de la moyenne, de A1 et de la pluie ; une suite par lieu ferait des taches de tirage) ; rend les
   médianes des années : durée à 1 cm, hauteur maximale, jours à 20 et 50 cm. Coût attendu : 30 × 730 pas, quelques
   dizaines de µs par appel : sans grille (J2-d décidera du cache).

### Prédictions (écrites avant la mesure)

Globe de Cairn, 4 seeds (7, 42, 1337, 2024), réglage en service, terres sous 1 000 m (comme les stations) de 30° à 70°,
mailles de 0,75° :

- **C0** (NEI-b2a) : la pluie en mm de `precipitation_mm` égale celle de `pluie_mm.py` aux mêmes mailles à 1 % près.
- **C1** (la loi, second compteur) : durée à 1 cm − jours sous 0 °C (sur la sinusoïde du lieu), médiane des mailles à
  au moins 30 jours de gel, **entre − 10 et + 30 jours** sur chaque seed (stations − 10, B6s y ajoute 15 à 38 jours).
- **C2** (par bande, contre la mesure des stations) : hauteur maximale médiane **0,7 à 2,5 fois** celle des stations
  dans 40-50°, 50-60° et 60-70° (B6s × 1,0-1,2, la pluie du globe 1,1-1,6 fois la Terre en médiane) ; 30-40° sous 10 cm.
  Réfutée si une bande sort de 0,5-3.
- **C3** : le plan inchangé au bit près (`snow_season` et `precipitation_mm` rendent `None` sur le plan ; rien ne les lit).
- **Seuil de décision** : si C0 à C3 tiennent, le champ est gardé (lu par rien avant J2-d) et NEI se clôt ; si C2 est
  réfutée par excès dans le sens de la pluie du relief, le manque est nommé (`ORO`) et NEI se clôt de même ; sinon,
  point de cap.
- **Ce qui est un choix non sourcé** : la densité fixe (Sturm 2010 : 0,22-0,26 au départ, plus lourde au printemps), DDF
  3 (fourchette 2-6), la suite unique d'anomalies, la pluie constante dans l'année (`RainCycle` non branché, PLU).

### Mesures (2026-12-21, `69060433` (b2a), `b45b928e` (b2b) ; `globe_pluie_mm`, `globe_neige`, `scripts/nei/neige_globe.py` ; sorties `out/nei/b2/`, non suivies)

- **C0 tenue** : `precipitation_mm` égale `pluie_mm.py` à **0,06 %** près (médiane 0,009 %) aux 104 335 mailles de
  terre des 4 seeds (l'arrondi de la table à 0,01 mm).
- **C1 tenue** : durée à 1 cm − jours sous 0 °C, terres sous 1 000 m à au moins 30 jours de gel : **+ 21, − 4, + 18,
  + 24 jours** (seeds 7, 42, 1337, 2024 ; prédit − 10 à + 30) ; aux deux bouts de la fonte (toutes seeds) : + 24 jours
  à DDF 2, + 1 à DDF 6 (+ 14 à 3) ; la hauteur médiane des mailles à neige 70 / 61 cm (67 à 3) : **la conclusion tient
  aux deux bouts**.
- **C2 réfutée à 50-60° par le régime de l'échantillon** : par bande, hauteur maximale globe / stations 30-40° 1 cm
  (prédit sous 10), 40-50° **19 / 30 cm (0,63)**, 50-60° **92 / 29 cm (3,18)**, 60-70° **93 / 58 cm (1,60)**. Mais les
  terres du globe à 50-60° gèlent 171 jours (air moyen 1,2 °C), les stations de la bande 80 (Pays-Bas, Allemagne, sud
  de la Suède, maritimes) ; les terres de R1 à 50-60° gèlent 184-189 jours (`terre.txt`) : **le globe suit la Terre,
  l'échantillon des stations non** (sans l'Asie, règle 11-A2). **Au même froid** (jours sous 0 °C, globe / stations) :

| jours de gel | hauteur max | durée à 1 cm | pluie (globe : l'année ; stations : octobre-avril) |
|---|---|---|---|
| 60-120 | 30 / 30 cm | 96 / 66 j | 2,06 / 1,90 mm/j |
| 120-180 | 62 / 50 cm | 169 / 139 j | 1,72 / 1,47 |
| 180-240 | 71 / 62 cm | 218 / 193 j | 1,11 / 0,62 |
| 240-366 | 156 / 36 cm | 292 / 245 j | 1,82 / 0,38 (7 stations) |

  Jusqu'à 240 jours de gel, **la hauteur à × 1,0-1,25 et la durée à + 25-30 jours** (le mois de trop de B6s hors du
  froid continental) ; au-delà, × 4,3 de hauteur avec × 4,8 de pluie : les terres les plus froides du globe pleuvent
  comme des terres tempérées (1,8 mm/jour), celles de la Terre sont sèches (arctique, intérieur des continents ; 7
  stations seulement).
- **C3** : le plan n'a ni pluie en mm ni neige (test `le_plan_n_a_pas_de_saison_de_neige`) ; T0 rejoué sur la Pi au
  commit `b45b928e` : **9/9 identiques** (C3 tenue).
- **Coût** : `snow_season` ≈ 0,5 ms par appel sur la VM (36 191 mailles en 8,7 s sur 2 fils ; la plupart hors du
  manteau : élévation, pluie, saison) ; J2-d choisira un cache par chunk ou une grille.

### Contre-lecture (contradicteur, 2026-12-21, après NEI-b2) et réponses

1. **Le seuil écrit avant n'est pas appliqué** : l'excès de 50-60° est attribué à l'échantillon, pas au relief ; 40-50°
   (0,63) est **sous** la fourchette prédite (0,7-2,5) ; la comparaison « au même froid » vient après C2 : elle déplace
   le critère, et le critère de fin (2) (« par bande, seuil écrit avant ») n'est pas rempli. **Accepté** : c'est la
   branche « sinon, point de cap » ; la comparaison au même froid est une lecture, pas un verdict.
2. **Les deux pluies du tableau au même froid ne se comparent pas** (globe : l'année ; stations : octobre-avril) ; le
   × 4,8 mêle `ORO`, la pluie constante dans l'année (un choix de NEI) et 7 stations. **Accepté, non mesuré** : la pluie
   de l'année aux stations, et B6 aux stations avec la pluie de l'année lissée (la part du cycle).
3. **Ce que lit la faune (jours à 20 et 50 cm) n'est pas jugé** ; la hauteur tient par compensation (de B6 à B6s, la
   pluie constante et la sinusoïde font passer le froid continental de × 0,67 à × 1,12, ce qui rattrape aux stations
   le pluviomètre et la densité fixe ; le globe n'a pas de pluviomètre). **Accepté, non mesuré** : jours à 20 et 50 cm
   globe / stations par classe de froid, densité aux deux bouts (0,22 et 0,35, à sourcer).
4. **Les 4 seeds mêlent la géographie et le tirage de la météo** (une suite par monde) : le − 4 de la seed 42 peut
   venir du tirage. **Accepté, non mesuré** : un monde, 10 sels de neige, l'écart de C1 et des jours à 50 cm.
5. **D'autres explications du mois de trop** : l'intermittence (une pluie lissée remet chaque jour froid quelques
   millimètres, assez pour repasser 1 cm après un redoux), les pouces des stations américaines (le « 1 cm » mesuré est
   peut-être 2,5 cm, une trace compte 0), le côté de la saison (arrivée trop tôt ou fonte trop tard). **Accepté, non
   mesuré** : B6 à pluie intermittente sans lien avec l'air, seuil de 2,5 cm des deux côtés, dates de la première et
   de la dernière neige.
6. **Le × 4,3 des terres les plus froides vient peut-être de la neige qui ne fond pas** (le manteau repart de zéro
   chaque année, le maximum est toute l'accumulation ; ni le vent qui tasse et emporte, ni la sublimation ; W_mer pris
   sur la mer à la même latitude, quand un intérieur d'hiver est plus sec). **Accepté, non mesuré** : la part des
   mailles qui gardent de la neige au dernier jour, leur pluie contre une climatologie arctique sourcée.
7. **Le classement par jours de gel n'est pas comparable** (sinusoïde contre climatologie aplatie des stations ;
   médiane non pondérée qui mêle les seeds) ; aux stations américaines seules, 50-60° donne 40 cm, rapport 2,3, dans
   la fourchette : **le sous-échantillon fait le verdict**. **Accepté** : classer par la température de décembre-février,
   verdict par continent.
8. **Les médianes effacent les hivers rudes** (BRIEF §2 ; la porte de 50 cm n'est pas linéaire). **Accepté, non
   mesuré** : le 90ᵉ centile des jours à 50 cm, globe et stations ; la forme du champ pour J2-d (médiane seule, ou
   centiles, ou l'année tirée elle-même) est à décider avec J2-d.

**Le chantier sert-il encore son but ?** Pour le froid continental, oui : le champ existe, C1 tient aux deux bouts de
la fonte. Le critère de fin (2) n'est pas rempli par bande ; la question « point de cap » va à l'utilisateur.

## Point de cap et clôture (2026-12-21, décision de l'utilisateur, sur la recommandation)

**NEI clos, le champ gardé, les manques au registre (`NEI-c`)** ; J2-d ensuite. Écartés : une étape de plus (juger les
jours à 20 et 50 cm et les vérifications peu coûteuses de la contre-lecture), la suspension.

## Bilan de NEI

- **Critère (1), la loi de la Terre** : tenu pour la durée (R1 : elle suit le froid, rang 0,91 ; stations : durée à
  1 cm − jours de gel − 10 jours, p10 − 48, p90 + 22) ; pour la hauteur, une référence mesurée (145 stations de
  GHCN-Daily, Amérique du Nord et Europe, sous 1 000 m, 1991-2020 : 30 cm à 40-50°, 29 à 50-60°, 58 à 60-70°), sans
  l'Asie. Ce qui la commande : **l'air du jour** (sur une climatologie, + 27 à + 50 jours, hauteur × 1,2-2,2 ; avec
  l'air vrai et la pluie lissée, + 9 à + 26 jours), la pluie au premier ordre pour la hauteur.
- **Critère (2), le champ du globe** : `WorldGen::precipitation_mm` (NEI-b2a, `69060433`) et `WorldGen::snow_season`
  (NEI-b2b, `b45b928e`), lus par rien avant J2-d ; plan au bit près (T0 9/9). Jugé par bande : **réfuté à 50-60°**
  (3,18) par un échantillon de stations maritimes, sous la fourchette à 40-50° (0,63), tenu à 60-70° (1,60) ; la loi
  (C1) tient sur 4 seeds et aux deux bouts de la fonte. Lu au même froid (après coup, une lecture, non un verdict) :
  hauteur × 1,0-1,25 jusqu'à 240 jours de gel, durée + 25-30 jours.
- **Ce qui manque** (`NEI-c`, `CHANTIERS.md`) : les jours à 20 et 50 cm (ce que lit la faune) non jugés ; un mois de
  neige de trop dans les hivers doux et l'entre-deux (la pluie tombe chaque jour, sans lien avec l'air) ; les terres
  les plus froides du globe pleuvent 4,8 fois plus que les stations les plus froides (neige qui ne fond pas, comptée
  sur un an ; W_mer de la même latitude ; `ORO`) ; une référence qui couvre l'Asie ; les médianes effacent les hivers
  rudes (BRIEF §2) ; tirage et géographie mêlés sur les 4 seeds.

**Ce que j'ai pu manquer** : la densité fixe (0,25) fait la hauteur à elle seule (une neige tassée de fin d'hiver à
0,35 la baisse de 30 %) et n'a pas été tournée aux deux bouts ; le seuil de 1 cm des stations américaines est
peut-être 2,5 cm (pouces) ; la pluie constante dans l'année fait la moitié de la hauteur de B6s dans le continental,
et le globe, qui n'a pas de pluviomètre, n'a pas la perte qu'elle compensait aux stations : la hauteur du globe est
peut-être 1,5 fois trop forte au même froid sans qu'aucune mesure ici ne le montre.
