# HUM-2b — la saison des vents

Ouvert le 2026-12-18 (décision de l'utilisateur, `../CONTEXTE.md`, second point de cap de VLO : « ensuite HUM-2b » ;
la forme fixée le 2026-12-13 : « les ceintures migrent au fil de l'année (amplitude sourcée), l'humidité est la moyenne
sur l'année »). Seconde partie de `HUM-2.md` (HUM-2a, le mélange, y est clos).

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-18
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
- **Dernier point de cap** : f07a6b0 (2026-12-18, point de cap : clore)
- **Dérogations** : 2026-12-18, point de cap (garde-fou : « 5 prédictions réfutées », le mot compté dans les seuils
  écrits ; une seule l'est, en partie, H5) : **clore, la saison allumée par défaut** (décision de l'utilisateur, sur la
  page des cartes des 4 seeds) ; les moussons (la loi de VLO par mois) au registre (`HUM-2b-2`) ; ensuite J2-b2.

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

## Mesures

Binaires figés : `out/hum2b/bin/vent-temoin` (`bc10e86` plus la ligne « p moyen par bande » de l'instrument,
observation seule), `out/hum2b/bin/vent-saison` (le mécanisme, n = 3 par défaut). Script : `scripts/hum2b/bancs.sh`,
sorties `out/hum2b/`.

**Témoin** (`out/hum2b/temoin.txt`) : l'instrument redonne les chiffres de VLO au centre au chiffre près (cohérence
0,428 / 0,362 / 0,565 / 0,551, p moyen 0,411 / 0,630 / 0,632 / 0,524, part sous 0,25 0,384 / 0,094 / 0,064 / 0,198,
seeds 42 / 7 / 1337 / 2024).

| seed | p moyen par bande de 10° de \|lat\|, 0-10 … 60-70° |
|---|---|
| 42 | 0,408 0,491 0,435 0,403 0,358 0,357 0,327 |
| 7 | 0,501 0,564 0,748 0,753 0,803 0,662 0,607 |
| 1337 | 0,690 0,699 0,689 0,510 0,466 0,607 0,688 |
| 2024 | 0,482 0,532 0,437 0,438 0,643 0,604 0,653 |

**Q1 tenue** (`out/hum2b/bancs/q3-12.txt`, `q6-12.txt` ; seed 42, bout haut, 5 671 tuiles de terre) : n = 3 contre 12 :
|Δp| moyen 0,0014, p99 0,0117, max 0,030, biomes changés 0,42 % ; n = 6 contre 12 : p99 0,0019, 0,07 %. **n = 3 gardé.**

**H2, l'éteint** (`eteint.txt`, `SAI_N=0`) : identique au témoin sur toutes les colonnes (hors temps de calcul) ; par
construction, sans moment de l'année la grille est celle de `build_with`, inchangée.

**Centre et bouts** (`centre.txt`, `bas.txt`, `haut.txt` ; n = 3), seeds 42 / 7 / 1337 / 2024 :

| grandeur | témoin | bas (7,2 ; 3,3 ; 0,5) | centre (9,5 ; 3,9 ; 2,6) | haut (11,7 ; 4,5 ; 4,7) |
|---|---|---|---|---|
| p moyen des terres de 0-10° | 0,408 / 0,501 / 0,690 / 0,482 | 0,425 / 0,526 / 0,709 / 0,495 | 0,436 / 0,540 / 0,721 / 0,502 | 0,446 / 0,552 / 0,733 / 0,509 |
| part des terres sous p = 0,25 | 0,384 / 0,094 / 0,064 / 0,198 | 0,372 / 0,077 / 0,046 / 0,172 | 0,364 / 0,066 / 0,039 / 0,157 | 0,354 / 0,057 / 0,031 / 0,140 |
| R²lat(p) | 0,115 / 0,173 / 0,204 / 0,195 | 0,118 / 0,173 / 0,214 / 0,185 | 0,121 / 0,170 / 0,223 / 0,181 | 0,125 / 0,166 / 0,233 / 0,177 |
| cohérence d'orientation | 0,428 / 0,362 / 0,565 / 0,551 | 0,425 / 0,357 / 0,556 / 0,546 | 0,426 / 0,356 / 0,554 / 0,541 | 0,430 / 0,360 / 0,553 / 0,537 |
| p moyen des terres | 0,411 / 0,630 / 0,632 / 0,524 | 0,415 / 0,635 / 0,639 / 0,532 | 0,417 / 0,637 / 0,643 / 0,537 | 0,420 / 0,640 / 0,648 / 0,542 |
| grille (s, VM) | 11,6 / 9,0 / 9,3 / 18,8 | 32,9 / 43,6 / 25,8 / 28,4 | 33,8 / 26,0 / 26,5 / 27,5 | 32,7 / 26,0 / 25,2 / 27,6 |

Au-delà de 20° de latitude, p moyen par bande de 10° bouge de 0,01 au plus au bout bas, de 0,03 au plus au centre (seed
1337, 30-40°) ; la part sous 0,25 par bande baisse surtout à 0-30°. Les temps de la grille varient avec la charge de la
machine (le même calcul sans saison : 39,6 / 8,5 / 8,9 / 9,2 s dans `eteint.txt`) ; rapportés aux plus bas, × 2,9 à 3,0.

**Le plan** : empreintes `5c48b0f4848b1f56` (42) et `dd70452b806f2614` (7), celles de SUB : identiques.

## Valider

- **Q1 tenue** : n = 3.
- **H1 tenue** : `wind::tests::les_calmes_migrent_de_l_amplitude_de_leur_ligne` ; rouge vu en neutralisant
  `season_latitude` (« ligne de 0° : image 9.5° renvoie 9.5° »), vert rétabli.
- **H2 tenue** : le plan au bit près (empreintes), la saison éteinte égale au témoin.
- **H3 tenue** : p moyen des terres de 0-10° monte sur les 4 seeds, de +0,020 à +0,039 au centre (bas : +0,013 à +0,025 ;
  haut : +0,027 à +0,051). Dans la fourchette prédite, vers son bas.
- **H4 tenue** au centre (−2,0 / −2,8 / −2,5 / −4,1 points) ; mais dans le même sens sur les 4 seeds : la saison retire
  des déserts, surtout à 0-30° ; au bout haut la seed 2024 perd 5,8 points.
- **H5 réfutée en partie** : R²lat(p) monte sur 42 et 1337, baisse sur 7 et 2024 (2 seeds sur 4, il en fallait 3) ;
  la cohérence baisse sur les 4 seeds de 0,002 à 0,011 (dans ±0,02). La saison n'aplatit pas la structure en latitude
  au sens de la variance expliquée ; elle retire de l'eau aux contrastes locaux autant qu'aux contrastes entre bandes.
- **H6 tenue** : × 2,9-3,0 contre le témoin le plus rapide (26-34 s par monde sur la VM).
- **H7 tenue** pour H3 (les deux bouts dans le même sens, la grandeur croît avec l'amplitude) ; H5 n'a pas de sens à
  tenir (R²lat bouge de façon monotone avec l'amplitude, dans un sens différent selon la seed).
- **Le mécanisme n'est pas réfuté** : au bout bas, au-delà de 20°, p par bande bouge de 0,01 au plus.

## Ce que j'ai pu manquer

- **L'effet est faible** (+0,02 à +0,04 de p à l'équateur, −2 à −4 points de déserts) : la saison du vent zonal seule
  ne déplace que les calmes ; ce qui fait les grands contrastes saisonniers sur les terres de la Terre, **les moussons**
  (le vent stationnaire de l'été, l'air de mer tiré vers les terres chaudes), reste la moyenne annuelle de VLO. Cela
  relève d'un second changement (HUM-2b-2, la loi de VLO par mois), à décider sur les cartes.
- **L'air qui traverse l'équateur** garde ses alizés (vers l'ouest) ; sur la Terre il tourne à l'ouest faible en été
  boréal : non traité, l'écart vaut environ 1 m/s près du calme.
- **La moyenne annuelle de p cache la saison sèche** : les biomes lisent p annuel ; une savane et une forêt de même
  pluie annuelle diffèrent par la longueur de la saison sèche (PLU). Les grilles des saisons ne sont pas gardées.
- **L'étalon de vitesse** reste celui du vent annuel ; la magnitude moyenne du vent de chaque saison n'est pas mesurée
  (les bandes se déplacent sur une sphère : la part de surface sous chaque régime change un peu).
- **R²lat(p)** ne distingue pas un étalement des ceintures d'une baisse des contrastes locaux ; H5 se jugera sur les
  cartes. Une seule seed pour la quadrature (au bout haut, le cas le plus dur).
- **Le coût × 3** (26-34 s par monde sur la VM) pèse sur le défilé des seeds et sur le client WASM (J2-e).

**Tests** (`out/hum2b/tests.txt`, release, VM) : bibliothèque `cairn-worldgen` 44/44, `tests/globe.rs` 6/6. **Cartes**
(512 px, `out/globe_<seed>_sai0_eqr.png` et `_sai1_`, page `out/hum2b_comparaison.html`) : à l'œil, presque rien ne
change ; les bords des déserts proches de l'équateur reculent un peu.

**Garde-fou** (2026-12-18) : alerte « 4 prédictions réfutées » (5 après le commit `5e92b5f`) ; le compte lit le mot dans les seuils écrits des
prédictions ; une seule l'est en vérité, en partie (H5). Point de cap posé à l'utilisateur.

## Contre-lecture (contradicteur, 2026-12-18) et réponses

Pas d'erreur de signe ni de sommation trouvée (passage de l'équateur cohérent, moyenne pondérée juste). Points, le plus
important d'abord, et réponses :

1. **L'entrée mêle mécanisme et résultat** : le bas de la fourchette de s_E (7,2) est le centroïde de la pluie GPCP,
   une sortie que le modèle devrait produire (règle 10) ; et le zéro de v̄ « toutes longitudes » (11,7) contient la
   mousson des terres, que HUM-2b-2 compterait deux fois. **Tenu.** L'entrée propre est le zéro de v̄ sur les mers
   seules, 10,5° (le centre en service, 9,5°, est à 1° en dessous) ; le centroïde de la pluie doit servir de **second
   compteur** (la migration de la pluie du modèle sur les 3 grilles, comparée aux 7,2-9,1° mesurés), jamais d'entrée.
   Non refait ici (chantier clos) : **à faire en tête de HUM-2b-2**, qui doit de toute façon séparer mers et terres.
2. **s_P et la symétrie** : 2,6° est le milieu de deux régimes (Sud 0,5, Nord 4,7). Vérifié (`terre.py`, harmonique
   semi-annuelle ajoutée) : au Sud le zéro subpolaire bouge de 0,4-0,9° en semi-annuel, de 1,9-4,0° en écart extrême :
   **le Sud ne bouge presque pas, confirmé** ; au Nord, semi-annuel 3,6°, écart extrême 13-16° (bruité). La valeur
   symétrique est une moyenne de deux hémisphères qui diffèrent par leurs continents : l'amplitude devrait naître de la
   part de terres de chaque hémisphère (axe d'amélioration, avec HUM-2b-2).
3. **L'effet faible vient-il de VLO** (le vent stationnaire reste à ses latitudes annuelles et casse le calme déplacé) ?
   Mesuré ci-dessous (VLO éteint, avec et sans saison).
4. **L'autre bout de la distribution** : si la part des terres très humides baisse aussi, la saison lisse au lieu
   d'apporter de l'eau. Mesuré ci-dessous.
5. **L'étalon et la divergence** : la magnitude moyenne du vent change avec la saison (étirement de φ₀(φ)) ; la
   subsidence lit la divergence du vent annuel à la latitude image sans le facteur dφ₀/dφ. **Tenu, latent** : SUB-2 est
   éteinte ; le jour où la subsidence est relue (sur la divergence du vent total, au registre), elle doit lire la
   divergence du vent de chaque saison, test par différence finie d'abord. Noté au registre.
6. **La quadrature sur une seule seed** : mesurée ci-dessous sur les 4 seeds, |lat| < 15° à part.
7. **Verdicts indulgents** : H3 (0 à +0,15) n'excluait presque rien ; H4 « tenue » alors que l'effet va dans le même
   sens partout ; « H5 n'a pas de sens à tenir » est un sauvetage après coup ; les bouts déplacent les trois amplitudes
   ensemble. **Tenu** : H4 se lit « tenue en grandeur, avec un sens net (moins de déserts) » ; H5 reste **réfutée en
   partie**, sans sauvetage ; des seuils plus serrés et des bouts croisés (s_E bas avec s_P haut) pour HUM-2b-2.
8. **Le but servi en partie** : la place de SUB-2 ne s'est pas rejugée ; les grilles des saisons sont jetées alors
   qu'elles serviraient à PLU (la saison sèche). **Tenu** : la place de la ceinture se rejuge avec la subsidence relue
   (point 5), pas avec la seule migration ; garder les grilles de p des saisons (480 × 240 × 8 octets ≈ 0,9 Mo chacune)
   est à décider avec PLU.

**Mesures de la contre-lecture** (`scripts/hum2b/contre.sh`, binaire `out/hum2b/bin/vent-contre` = `99c7a13` plus deux
lignes d'instrument ; sorties `out/hum2b/contre/` ; seeds 42 / 7 / 1337 / 2024) :

- **Point 3 : l'hypothèse ne tient pas.** VLO éteint, la saison donne à 0-10° +0,016 / +0,018 / +0,020 / +0,005 (avec
  VLO : +0,028 / +0,039 / +0,031 / +0,020) ; déserts −1,7 / −1,3 / −0,5 / −2,0 points. L'effet est plus faible sans le
  vent stationnaire, il n'est pas masqué par lui : la migration du seul vent zonal est faible sur ce globe.
- **Point 4 : surtout un gain du côté sec, un peu de lissage.** Part des terres au-dessus de p = 0,8 : 0,117 / 0,262 /
  0,249 / 0,187 → 0,116 / 0,253 / 0,251 / 0,180 (−0,1 à −0,9 point, +0,2 sur 1337) ; p90 de −0,007 à +0,001. La queue
  sèche perd 2 à 4 points, la queue humide 1 au plus : p moyen monte (+0,004 à +0,013).
- **Point 6 : n = 3 tient sur les 4 seeds, de justesse près de l'équateur.** Toutes terres : p99 |Δp| 0,0056-0,0072,
  biomes changés 0,10-0,26 % ; |lat| < 15° : p99 0,0087-0,0099 (le tiers de l'effet à l'équateur), biomes changés 0 /
  0,61 / 0 / 0,41 % sur 7 / 1337 / 2024 et **0,92 % sur 42** (au-dessus du seuil de 0,5 %, écrit pour toutes les
  terres). Pour HUM-2b-2 (des moussons, des contrastes plus forts) : n = 6 à remesurer.

**Bilan de la contre-lecture** : le mécanisme et son code tiennent ; l'effet est faible pour une raison propre à la
migration zonale, pas à cause de VLO ; ce qui reste à faire va au registre avec HUM-2b-2 : l'entrée tirée des mers
seules (10,5°) et le centroïde de la pluie comme second compteur (point 1), l'amplitude tirée de la part de terres de
chaque hémisphère (point 2), la divergence du vent de chaque saison pour la subsidence (point 5), n = 6, les grilles des
saisons gardées pour PLU (point 8).
