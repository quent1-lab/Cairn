# Sources — Monde — terrain, climat, lumière, météo, eau

Chiffres réels, pour **juger** le modèle, jamais pour régler une constante (règle 10).
Une ligne par chiffre : valeur et unité · population, âge, contexte · lien · date · trouvé
par (moi, sous-agent `sourceur`) · lu en entier ou de seconde main.

## Variabilité de la température (ANO, 2026-11-16)

Calculés par moi sur des séries publiques (`scripts/ano/`), 1901-2000, tendance linéaire retirée.
Séries : Angleterre centrale (HadCET, Met Office, mensuelle et journalière, une région ~300 km) ;
Berkeley Earth, moyennes nationales mensuelles (Allemagne, Pologne, Suède, Finlande ; Canada et
Russie lissés par leur taille, à lire comme bornes basses). Lu en entier (calcul direct).

- σ de la moyenne d'hiver (DJF) d'une année à l'autre : 1,24 (Angleterre) · 1,82 (Allemagne) ·
  2,15 (Pologne) · 2,28 (Suède) · 2,61 °C (Finlande). Rapportée à la demi-amplitude saisonnière
  locale (6,1 · 8,9 · 10,9 · 11,5 · 13,1 °C) : **0,20 dans les cinq**.
- σ de la moyenne d'été (JJA) : 0,76-0,99 °C ; rapportée à la demi-amplitude : 0,07-0,13.
- σ de la moyenne annuelle : 0,49-1,03 °C.
- Autocorrélation d'une année à l'autre de la moyenne annuelle : 0,11-0,21 (Canada, Russie :
  0,03-0,10) ; de l'hiver : 0,10-0,18 ; de l'été : ≈ 0. Erreur type ≈ 0,1 (100 ans).
- Anomalie mensuelle : σ 1,33-2,41 °C ; autocorrélation à 1, 2, 3 mois : 0,22-0,37 · 0,07-0,15 ·
  0,02-0,10.
- Anomalie journalière (Angleterre centrale, climatologie lissée sur 31 j) : σ 2,67 °C (hiver
  3,22 · printemps 2,58 · été 2,25 · automne 2,53) ; autocorrélation à 1, 2, 3, 5, 7, 10, 15,
  30, 60 jours : 0,80 · 0,59 · 0,44 · 0,27 · 0,19 · 0,13 · 0,07 · 0,05 · 0,03 ; à 365 j : 0,00.
- Corrélation des anomalies entre régions (annuelle · hiver · été · mensuelle) : 520 km 0,93 ·
  0,95 · 0,78 · 0,88 ; 900 km 0,81 · 0,86 · 0,72 · 0,76 ; 1000-1100 km 0,71-0,75 · 0,59-0,60 ·
  0,44-0,53 · 0,51-0,53 ; 1400-1500 km 0,65-0,70 · 0,53-0,77 · 0,28-0,38 · 0,39-0,54 ; 1900 km
  0,57 · 0,52 · 0,16 · 0,30. Moyennes de régions : les corrélations ponctuelles sont un peu plus
  basses.
- De seconde main (sourceur) : Hansen & Lebedeff 1987 (JGR 92:13345), corrélation 0,5 à 1200 km
  aux latitudes moyennes et hautes, via https://skepticalscience.com/OfAveragesAndAnomalies_pt_1B.html ;
  Moscou DJF 1949-2017 σ 2,4 °C (Zyulyaeva et al. 2019, JGR Atmos, extrait).
- Anomalie journalière, stations continentales (GHCN-Daily, NOAA, 1960-2020, climatologie lissée
  31 j, détendancée ; `scripts/ano/ghcn.py`) — demi-amplitude · σ hiver (DJF) · σ été (JJA), en °C
  et en part de la demi-amplitude : Varsovie-Okęcie 10,7 · 5,21 (0,49) · 3,23 (0,30) ; Helsinki
  11,6 · 5,75 (0,50) · 2,83 (0,24) ; Rheinfelden 9,4 · 4,09 (0,43) · 3,18 (0,34) ; Moscou 13,6 ·
  6,36 (0,47) · 3,45 (0,25). Autocorrélation à 1, 5, 10, 30 j : 0,80-0,82 · 0,28-0,38 · 0,11-0,21 ·
  0,00-0,09. Avec l'Angleterre centrale (0,52 · 0,36) : **hiver 0,43-0,52, été 0,24-0,36**.

## Répartition des terres de la Terre (J2-b1, 2026-12-12)

Trouvés par le sourceur ; pages Wikipédia lues en partie (extracteur), sources primaires non ouvertes.

- Surface 510 072 000 km² ; terres 148 940 000 km² (29,2 %) · infobox « Earth » (cite Pidwirny 2006) · https://en.wikipedia.org/wiki/Earth · lu en partie.
- Terres par continent (km², part des terres) : Asie 44 614 000 (29,8 %), Afrique 30 365 000 (20,3 %), Amérique du Nord 24 230 000 (16,2 %), Amérique du Sud 17 814 000 (11,9 %), Antarctique 14 200 000 calotte comprise (9,5 %), Europe 10 000 000 (6,7 %), Océanie 8 510 926 (5,7 %) ; total 149 733 926 · https://en.wikipedia.org/wiki/Continent · lu en partie.
- Australie continentale 7 591 608 km² ; îles (km²) : Groenland 2 108 459, Nouvelle-Guinée 773 751, Bornéo 723 154, Madagascar 592 521, Baffin 507 205, Sumatra 428 134, Honshu 228 296, Victoria 219 191, Grande-Bretagne 218 635, Ellesmere 197 790 ; 329 îles de plus de 1 000 km² · https://en.wikipedia.org/wiki/List_of_islands_by_area · lu en partie.
- Calculé par moi, en part de la surface : Afro-Eurasie 16,7 % (57 % des terres), Amériques 8,2 %, Antarctique 2,8 %, Australie 1,49 %, Groenland 0,41 %, Nouvelle-Guinée 0,152 %, Bornéo 0,142 %, Madagascar 0,116 %, Baffin 0,099 % : 4 masses ≥ 1 % de la surface, 8 ≥ 0,1 %.
- Loi de Korčák, N(> A) ∝ A^−K, K ≈ 0,65 (Mandelbrot 1975, de seconde main) ; 131 063 îles de 0,01 à 7,75·10⁵ km² hors du sud de 60° S, loi tenue entre 1 et 10⁵ km², K entre 0,6 et 0,7 · arXiv 2512.16659 · https://arxiv.org/html/2512.16659v1 · lu en partie.
- Pangée (≈ 250-300 Ma) : une seule masse ; aucun chiffre primaire trouvé (sources faibles et discordantes).

## Bilan d'eau des terres (HUM-1, 2026-12-13)

Trouvés par le sourceur (de seconde main, PDF bloqués) sauf mention ; recherches de compléments par moi (`biblio_lire`).

- **Recyclage continental** : 40 % des précipitations des terres viennent de l'évaporation des terres ; 57 % de
  l'évaporation des terres retombe sur les terres · moyenne mondiale, ERA-Interim · van der Ent et al. 2010, WRR 46,
  W09525, doi:10.1029/2010WR009127 · résumé **lu** (moi, `biblio_lire`, PDF libre EPFL). Calculé par moi de ces deux
  chiffres : évaporation / précipitations des terres = 0,40 / 0,57 = **0,70**.
- **Évaporation / précipitations des terres** : P 113 000 km³/an, ET 73 000 km³/an, écoulement 40 000 km³/an, soit
  **0,65** · page de cours Penn State (sans source primaire) · https://courses.ems.psu.edu/meteo7/node/2353 · de
  seconde main. ET ≈ 0,623 P (Hunt et al. 2020, cité dans un extrait) · de seconde main. Déserts : ET/P ≈ 1,
  qualitatif ; borne 0 ≤ E/P ≤ min(1, φ) (Budyko, φ l'indice d'aridité).
- **Amazonie, recyclage** : 25 % (ECMWF), 35 % (GFDL) · Eltahir & Bras 1994, QJRMS 120:861 · de seconde main.
- **Longueur d'échelle du recyclage** (distance sur laquelle l'eau évaporée retombe) : 500-2 000 km sous les tropiques
  et en relief ; 3 000-5 000 km en climat tempéré ; > 7 000 km dans les déserts ; temps 3-20 jours · ERA-Interim
  1999-2008 · van der Ent & Savenije 2011, ACP 11:1853, doi:10.5194/acp-11-1853-2011 · **lu** (SEC, 2026-12-17) : définition λρ = Sₐ u / E (eau précipitable × vent / évaporation), éq. 6-7.
- **Distance de recyclage de l'évaporation, en degrés** : jusqu'à 18° ; « several hundreds to thousands of kilometres » · Tuinenburg et al. 2020, ESSD 12:3177 · page HTML lue par le sourceur. **Vitesse de transport de la vapeur** u = |IVT| / PW : **non trouvée** (fixe la durée du pas du globe, donc σ₁ du mélange ; λρ / T_E donnent 1-6 m/s, `chantiers/SEC.md`).
- **Temps de résidence de la vapeur** : 8,9 ± 0,4 j en moyenne mondiale (médiane ≈ 5 j) · van der Ent & Tuinenburg
  2017, HESS 21:779, doi:10.5194/hess-21-779-2017 · résumé seul.
- **Côte et intérieur** : ≈ 912 mm/an à moins de 50 km de la côte, ≈ 727 mm/an à 100-150 km · GPCC V2018, 0,5°,
  1931-2010, toutes côtes · Sci. Rep. 2019 (https://doaj.org/article/c17fb6c4a39d44ef8d4e6c26bec170d7) · de seconde
  main. Longueur de e-pliage côte-intérieur : non trouvée.
- **Rapport d'assèchement des chaînes** (part de l'eau de l'air entrant qui reste sur la chaîne, net) : Sierra Nevada
  et Cascades 48 ± 2 % (paires de radiosondages) ; isotopes sur Cascades, Sierras, Andes du sud, Alpes du Sud :
  **30-50 %** ; DR = 1 − exp(−h / H) · Smith, résumé AMS 19th Mountain Meteorology 2020
  (https://studio.m-anage.com/ams/19Mountain/webprogram/Paper376241.html) · résumé lu (sourceur). Andes du sud
  40-48° S : 0,45-0,50, « le plus haut au monde » (Smith & Evans 2007, cité par HESS 24:2003, 2020) · de seconde main.
  Sierra Nevada 30-40 % (Kirshbaum & Smith, résumé AMS 12th Mesoscale) · résumé lu.
- **Versant au vent et sous le vent** : Alpes du Sud (Nouvelle-Zélande) ≈ 3 000 mm/an à la côte ouest, jusqu'à
  15 000 mm près de la ligne de partage, ≈ 1 000 mm à 30 km à l'est · Wikipédia, Te Ara · de seconde main. Patagonie :
  > 5 000 mm à l'ouest, ≈ 400 mm à l'est (Garreaud et al. 2013, cité) · de seconde main.
- **ET/P en montagne** : alpage à 2 300 m (Grimsel) : 83 % des pluies s'écoulent, ET/P ≈ 0,17 (calcul du sourceur) ·
  https://microsite.geo.uzh.ch/alpecole/static/course/lessons/02/02c.htm · lu. Bassin alpin et subalpin du Colorado :
  ET = 66 % de P · CU Boulder · de seconde main.
- **Migration saisonnière de la zone de convergence intertropicale** : ≈ 8° N (été boréal) à 6° S (été austral),
  ≈ 14° de latitude · source non identifiée (https://par.nsf.gov/servlets/purl/10335458) · de seconde main.

## Mélange par les tourbillons (HUM-2a, 2026-12-13)

- **Diffusivité des tourbillons de l'énergie statique humide** (chaleur sensible et latente, donc l'humidité) dans les
  modèles de bilan d'énergie diffusifs : **D = 1,16·10⁶ m²/s**, réglé pour que la température zonale moyenne suive
  ERA-Interim 1981-2010, « à moins de 10 % de la valeur des études précédentes » (Hwang & Frierson 2010, Rose et al.
  2014, Roe et al. 2015) ; uniforme en latitude · Siler, Roe & Armour 2018, J. Climate 31, « Insights into the
  zonal-mean response of the hydrologic cycle… » · **lu** (moi, `biblio_lire`, PDF libre de l'auteur :
  https://earthweb.ess.washington.edu/roe/GerardWeb/Publications_files/SilerEtal_HydroCycle_JCIim18.pdf).
- **Variation de cette diffusivité** : « de deux à trois fois selon la saison et la latitude », presque invariante d'un
  état du climat à l'autre · résumé PNNL de « Diffusivity of moist static energy and implications for the polar
  amplification response » (2023) · https://www.pnnl.gov/publications/diffusivity-moist-static-energy-and-implications-polar-amplification-response-climate ·
  de seconde main (extrait de recherche).
- Autres valeurs approchantes : k = 1,5·10⁶ m²/s (cours Climate II, Univ. Brême, chaleur) · de seconde main ;
  « un peu sous 2·10⁶ m²/s » (revue GFDL, Held) · OCR abîmé, non confirmé. Aucune valeur propre à la vapeur d'eau,
  ni propre aux tropiques, trouvée (sourceur).
- **Largeur de la transition désert-humide, Sahel** : ≈ 450 km pour la bande 100-600 mm/an
  (https://archive.unu.edu/unupress/unupbooks/80422e/80422E02.htm) ; ≈ 350 km pour 150-600 mm/an (USGS,
  https://www.usgs.gov/centers/eros/science/bioclimatic-regions-map) · de seconde main.
- Vitesse moyenne des alizés et des vents d'ouest qui portent l'humidité : non trouvée (sourceur).
- **Pluie, eau précipitable et vitesse verticale de la Terre, par latitude et par régime** (SUB, 2026-12-17) : GPCP v2.3
  (pluie, 1991-2020) et NCEP-NCAR R1 (eau précipitable, ω à 500 hPa, masque des terres, 1991-2020), climatologies
  mensuelles NOAA PSL, 2,5° · **mesuré** par `scripts/sub/climatologie.py` (adresses dans le script), sortie
  `out/sub/climatologie.txt`. Efficacité P / W moyenne 60° S-60° N : 0,108 /j (9,2 j). Sur les océans de 40° S-40° N,
  P / W rapporté à la moyenne : 0,99 pour ω de −10 à 0 hPa/j, 0,78 de 0 à 10, 0,49 de 10 à 20, 0,30-0,31 au-delà de 20 ;
  1,16-1,68 sous l'ascendance. ω500 zonal maximal : +14,2 hPa/j (océans, 25-30°), +10,4 (terres). Eau précipitable :
  Sahara 14,1 mm, Arabie 18,1, Australie intérieure 19,9, Kalahari-Namib 17,2, Congo 38,4, Amazonie 45,4, Europe de
  l'Ouest 15,5. Détail et lecture : `chantiers/SUB.md`.
- Eau précipitable des déserts, P / W par latitude, ω de Hadley, vitesse de transport de la vapeur |IVT| / W : non
  lus dans la littérature (sourceur et `biblio_lire`, 2026-12-17 : PDF fermés ; pistes Trenberth 1998, Läderach &
  Sodemann 2016, Liu & Tang 2005) ; |IVT| / W reste à sourcer.

## J2-b2 — écotones et taches de forêt (2026-12-18 ; sourceur, puis lecture d'Erdős 2022)

- **Forêt-steppe d'Eurasie** (Erdős et al. 2022, Biol. Rev. 97:2195, doi 10.1111/brv.12889, PMC9804691, section II,
  lue) : pluie annuelle **210 à 600 mm**, température moyenne 1 à 14 °C ; bande longue de 9 000 km, **large de 430 km
  en moyenne**, ≈ 4,7 millions de km² ; la forêt occupe **10 à 70 %** du paysage en mosaïque. Bassin des Carpates
  (III.1) : 500-600 mm, années de moins de 350 et de plus de 800 mm, limite de tolérance des forêts vers 500-550 mm.
  Ce qui fait la mosaïque (III.2-III.5, qualitatif, la fin de l'article lue en résumé seulement) : versants exposés au
  pôle (moins de rayonnement direct, sol plus humide), ravins et dépressions, sable, feu (intervalles sans feu de
  quelques années à deux décennies), herbivores. **Aucun chiffre** sur l'écart entre versants ou entre sols, ni sur
  la taille des îlots.
- **Forêt tropicale et savane** (Staver et al. 2011, Science 334:230, seconde main par le résumé) : couvert arboré
  bimodal pour **1 000 à 2 500 mm** par an et une saison sèche de moins de 7 mois ; le feu sépare les deux états.
  Hirota et al. 2011 (Science 334:232) : trois états (forêt, savane vers 20 % de couvert, sans arbres), sur un indice
  de pluie normalisé (non lu).
- **Aspen parkland** : bande de 40 à 160 km de large en Saskatchewan (Wikipédia, non primaire) ; pluie de
  l'écorégion 375 à ≈ 700 mm (WWF NA0802) ; indice P − ETP : forêt > 0, parkland de 0 à −15 (Hogg 1995, unité non
  lue).
- **Forêt-toundra** : isotherme de juillet de 10 à 12 °C (Montesano et al. 2020, ERL 15:105019, introduction, seconde
  main) ; écotone ≈ 145 km de large dans le nord-ouest du Canada (Wikipédia, non primaire).
- **Fragments de forêt tropicale** (Taubert et al. 2018, Nature 554:519, seconde main par le billet des auteurs) :
  ≈ 130 millions de fragments, loi de puissance d'exposant ≈ 2,05. Haddad et al. 2015 : plus de 70 % de la forêt
  mondiale à moins de 1 km d'une lisière (seconde main).
- **Non trouvé** : taille et espacement des îlots de forêt dans les mosaïques (kolki, savane guinéenne, parkland) ;
  part de forêt selon l'exposition ; écart d'eau entre versants ou entre sols ; largeur des forêts-galeries.
  Europe PMC indisponible ce jour-là (503) : Staver et Hirota à relire en texte intégral.

## REL — les pentes des terres (2026-12-18)

- **Mesuré ici** : Copernicus DEM GLO-90 (≈ 90 m, modèle de surface ; https://copernicus-dem-90m.s3.amazonaws.com/,
  licence Copernicus DEM), 150 tuiles de 1° entre 60° S et 60° N, `scripts/rel/terre.py`, sortie `out/rel/terre.txt` :
  pente médiane des terres 2,19° à 90 m et 1,11° à 900 m ; p90 19,6° et 10,8° ; part au-dessus de 5° : 32,8 % et
  20,5 % ; détail par classe d'altitude dans `chantiers/REL.md`.
- **Littérature** (sourceur) : aucune distribution globale des pentes chiffrée trouvée (Geomorpho90m, Amatulli et al.
  2020, doi 10.1038/s41597-020-0479-6, lu : pas de statistique globale ; HWSD : classes de pente en %, parts non
  trouvées) ; pentes seuils des versants : pas de pente moyenne au-delà de 35-40° (DiBiase et al. 2012, attribué à
  Montgomery et Brandon 2002, seconde main) ; Meybeck et al. 2001 (Mt. Res. Dev. 21:34) : montagnes 33,3, plaines
  33,2, plateaux 16,8 millions de km² des terres non englacées, à 30′ (seconde main).


## J2-b2 — l'exposition des versants (2026-12-18, sourceur et lecture)

- **Rayonnement net entre versants**, prairie à hautes herbes de Konza (Kansas, ≈ 39° N), FIFE : versants nord et sud
  de ≈ 16-22° ; écart de Rn au midi solaire > 150 W/m² (20-30 %) ; en moyenne journalière, 25 W/m² (15 %) en début de
  saison, 60 W/m² (30-50 %) en septembre ; peu d'écart entre est et ouest. NASA NTRS 19910007160 (« A Study of the
  Surface Energy Balance on Slopes in a Tallgrass Prairie »), PDF lu en partie (texte mal extrait), pentes exactes
  à confirmer. https://ntrs.nasa.gov/api/citations/19910007160/downloads/19910007160.pdf
- **Évapotranspiration par exposition**, toundra alpine du Colorado : en deux séquences de séchage, est et ouest 80 %,
  nord 60 % de celle du versant sud ; pente et latitude non trouvées ; seconde main (Arctic and Alpine Research 1986,
  à vérifier). https://informahealthcare.com/doi/abs/10.1080/00040851.1986.12004065
- **Part diffuse annuelle** et **Rn / Rs annuel** : non trouvés (sourceur, 2026-12-18) ; une valeur Rn / Kd ≈ 0,4-0,6
  sur des prairies alpines du plateau tibétain (seconde main, hors régime).
  https://ecologicalprocesses.springeropen.com/articles/10.1186/2192-1709-3-7

## J2-b2 — le sol et la forêt (2026-12-18, sourceur et lecture)

- **Sala et al. 1988** (Ecology 69:40-45), **lu en entier** (texte d'un scan) : 9 498 sites des Grandes Plaines
  centrales (États-Unis), production aérienne des prairies (ANPP, g/m²) ; années moyennes : **ANPP = 32 + 0,45·P −
  352·WHC + 0,95·WHC·P** (R² 0,67 ; P en mm/an, WHC = réserve en eau en proportion de la masse sèche) ; à **370 mm**
  la texture ne change rien ; en dessous, les sols sableux produisent plus, au-dessus, moins (texture inverse) ; la
  plage de WHC des sites n'a pas pu être lue (coupée par une figure).
  https://mountainscholar.org/handle/10217/81175
- **Erdős et al. 2022** (Biol. Rev. 97:2195), relu sur la texture : « une texture grossière peut faire naître la
  forêt-steppe hors de son intervalle de climat » ; Naurzum (Kazakhstan) : une vaste forêt-steppe sur sable entourée de
  steppe pure sur limons et argiles ; dans le bassin des Carpates, le sol des forêts sur sable plus humide que celui des
  steppes ; **aucun chiffre** d'écart en pluie équivalente. doi 10.1111/brv.12889
- **Réserve utile par texture** : sable 8,3 cm/m, limon sableux 12,5, limons et argile 18,3 (UC IPM, lu ; lieu non
  précisé) https://ipm.ucanr.edu/PMG/FIG/pot-f17.html ; fiches de vulgarisation : sable 0,8-1,0 po/pied, limons
  1,5-2,3 (seconde main).
- **Sankaran et al. 2005** (Nature) : couvert ligneux maximal limité par la pluie sous 650 mm/an ; coefficients de
  texture −0,25 (argile), +0,15 (sable), variable non précisée (seconde main, fiche ORNL DAAC).
- **Taille des taches de texture** : introuvable (SoilGrids, SOIL 8:559 2022 non lu) ; « la plupart des variogrammes
  atteignent leur palier sous 100 m à l'échelle du champ » (seconde main, source non identifiée).

## L'eau dans l'air de la Terre : vitesse de la vapeur et longueur de recyclage (NEI-a puis EAU, 2026-12-20 et 2026-12-21)

Calculés par moi sur NCEP-NCAR R1 (climatologies mensuelles 1991-2020 de l'humidité, du vent zonal et méridien sur les
niveaux de pression, masque des terres, hauteur du sol), `scripts/nei/transport.py` ; **l'écoulement moyen de chaque
mois seul** (le transport par les perturbations, q'v', n'y est pas), de 1 000 à 300 hPa, niveaux sous le sol non retirés
(mailles au-dessus de 1 000 m écartées), médianes pondérées par l'aire. Lus en entier (calcul direct). Lecture et
limites : `chantiers/EAU.md`, `chantiers/NEI.md`.
- **Vitesse de transport de la vapeur |Q| / W, sphère** : **5,47 m/s** (moyenne des mois ; 4,95 en vecteur moyen de
  l'année ; 5,0 à 5,5 selon la lecture, NEI-a). Lue par `HumidityConfig::vapour_speed` (EAU-b1, `acb8e409`) pour fixer
  la durée du pas du globe. Pondérée par la vapeur (basses couches et tropiques) ; la forme en latitude n'est pas
  regardée (contre-lecture d'EAU, point 4).
- **Vitesse de transport sur les terres** : **3,32 m/s** (moyenne des mois ; 2,7 en vecteur de l'année, NEI-a) ; rapport
  terres / sphère 0,61 (0,54 en vecteur de l'année).
- **Longueur de recyclage λρ des terres** (λρ = W u / E, E > 0,2 écartant les déserts) : **3 392 km** (rapport de
  médianes, moyenne des mois ; ≈ 2 800 km en première lecture, NEI-a) · lue avec u = 3,32 m/s par
  `HumidityConfig::recycling_length_km` et `recycling_speed` (EAU-b2, `3163b3aa`) : temps de vidange des terres
  T_P = ρ λρ / u = **7,69 jours** (ρ = 0,65 ; 7,9 en vecteur de l'année). Second compteur : W / P des terres de la
  Terre (R1 et GPCP) 5,8 à 18,3 jours selon la bande (8,1-8,6 aux latitudes moyennes). Ce λρ remplace 1 600 km de SEC
  (milieu de la fourchette 500-5 000 km). Le transport complet de R1 à 4 relevés par jour (q'v' compris) n'est pas
  téléchargé.
- Pluie des terres par bande, GPCP, pour le rapport modèle / Terre : `scripts/eau/compteurs.py`.

## La neige : fonte, seuil pluie-neige, densité (NEI-b1, 2026-12-21, sourceur)

Détail et usage : `chantiers/NEI.md`. Les tables de Hock 2003, Sturm et al. 1995 et 2010 n'ont pas été lues (PDF
illisibles) : ce qui en vient ici est de seconde main.
- **Seuil pluie-neige** (Jennings et al. 2018, Nat. Commun. 9:1148, [PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC5861046),
  lu en entier ; 17,8 millions d'observations, 11 924 stations de l'hémisphère Nord, 1978-2007, seuil calculé à 6 883) :
  la neige fait 50 % de la précipitation à **1,0 °C** en moyenne (− 0,4 à 2,4 °C pour 95 % des stations) ; plus chaud
  dans l'air sec et en altitude (4,5 °C à 40-50 % d'humidité, 0,7 °C à 90-100 % ; − 0,3 °C par + 10 kPa), donc dans
  l'intérieur des continents (jusqu'à 3,8 °C dans les Rocheuses, 4,5 °C au Tibet), plus frais au bord de la mer
  (0,6-1,5 °C sur la côte Pacifique) ; la zone mixte (10 à 90 % de neige) est large de 2,6 à 4,6 °C.
- **Facteur de fonte degré-jour** (de seconde main) : 2 à 6 mm/°C/jour « typique » (0,5 à 20 en tout ; revue citant
  Hock 2003, [The Cryosphere 17, 211, 2023](https://tc.copernicus.org/articles/17/211/2023/)) ; forêt ≈ 2,4, terrain
  ouvert ≈ 3,5 (12 et 9 stations à jalons, 1959-1978, région non précisée, [scilit](https://scilit.net/publications/5d43857d682fe2554e6111bca368a227)) ;
  terrain ouvert 4,1, cédraies 2,1-2,9 (Japon, [J-STAGE](https://www.jstage.jst.go.jp/article/jjshwr/31/4/31_292/_article/-char/en)).
- **Densité du manteau** (Sturm et al. 2010, J. Hydrometeorol. 11:1380, DOI 10.1175/2010JHM1202.1 ; coefficients lus
  dans le paquet R nixmass, [swe.st10.R](https://rdrr.io/cran/nixmass/src/R/swe.st10.R), à vérifier contre la table 4) :
  ρ = (ρmax − ρ0)(1 − exp(− k1 h − k2 jour)) + ρ0 (g/cm³, h en cm, jour compté du 1er octobre) ; ρ0 / ρmax : taïga
  0,217 / 0,217 (constante), toundra 0,243 / 0,363, prairie 0,233 / 0,594, maritime 0,258 / 0,598, alpine
  0,224 / 0,598.
- **Classes de Sturm, Holmgren et Liston 1995** (J. Climate 8:1261) : six classes (toundra, taïga, alpine, maritime,
  prairie, éphémère) ; hauteurs et durées par classe **non lues**.

## Les sommets (SOM, 2026-12-22, sourceur)

- **Everest** : 8 848,86 m, mesure conjointe de la Chine et du Népal annoncée le 8 décembre 2020 (presse, de seconde main) :
  https://www.aljazeera.com/news/2020/12/8/mt-everest-nepal-china-announce-revised-height-at-8848-metres
- **Hauteur limite par la résistance des roches** : Weisskopf, V. F. (1975), « Of atoms, mountains, and stars », *Science* 187,
  605-612 : ≈ 44 km pour la Terre selon un résumé (article non lu) ; une dérivation pédagogique du même argument donne ≈ 10 km,
  fourchette 5-50 km (A. Zlokapa, MIT : https://www.mit.edu/~azlokapa/questions/mountain.html, lue).
- **Limite par l'érosion glaciaire** : Egholm et al. (2009), « Glacial effects limiting mountain height », *Nature* 460, 884-887 :
  la hauteur des chaînes suit la ligne des neiges ; « ≈ 1 500 m au-dessus » selon une dépêche (article non lu).
