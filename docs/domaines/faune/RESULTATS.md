# Résultats — Faune — troupeaux, prédateurs, domaine vital, pistes

Ce qui est acquis, mesuré : tableau témoin/variante, **régime affiché** (scènes, seeds,
saison, horizon), verdict. Et les acquis négatifs : hypothèses réfutées, corrections
annulées — à ne pas retenter sans raison nouvelle.

## LOU (b) et (c) — la voie B des meutes (clos le 2026-12-11 ; `chantiers/LOU.md`, `chantiers/LOU-historique.md`, `docs/CADRAGE.md` §41-§54)
- **Régime** : boîte fermée de 1 024 km² (`foret+prairie`, le bord est une côte), 60 ans, 4 seeds (42, 7, 1337, 2024) × 2 tirages de faune, sans humains, Pi, 4 runs de front, défauts du modèle fin ; île : domaine fini de 200 km (40 000 km² de terre sur la seed 42), sans humains ni immigration, 60 ans, 4 seeds, Pi, `e552633`. Le modèle fin est **mis en pause** comme référence (CADRAGE §50.1), frontière de la faim gardée au bout haut (`9ebb260`, dérogation à la règle des deux bouts).
- **(b) mesuré (CADRAGE §41)** : l'effet des prédateurs dépend du monde dans le modèle fin : cerfs −60 % sur la seed 42, nul sur 7 et 2024.
- **(c) modèle fin (§43-§49)** : à découvert, une meute affamée trouve 3-11 % des cerfs et 14-40 % des aurochs qu'une rencontre sur gibier immobile lui donnerait ; corrections (c1)-(c5) (rencontre à portée égale, errance dans le territoire, marquage de 21 jours, installation hors des marques, lutte entre meutes : 12 morts pour 121 rencontres). Les prédateurs sortaient de la boîte surtout par émigration (45-55 %), puis par le fond (30-45 %) ; les dispersants voyagent (8-16 % meurent en route) ; morts entières et solitaires (`1a27995`) : partir seul ne retient pas les prédateurs ; lions en groupe (`96c0fa3`) : R0 tenu bit à bit, mais **les loups solitaires disparaissent sur 3 seeds sur 4** (lutte loup-lion non sourcée) ; frontière de la faim (`deb2905`) : cerfs tenus sur 4/4 seeds au niveau 1, rien au niveau 0,2.
- **Voie B, code** (T0 identique hors empreintes des nouveaux champs, `1459039`) : groupes d'un compte (`8c146fb`), rencontre dans le compte et fuite (`a94a807`), passage entre comptes (`6a4b1dd`), taille des groupes par k et e (`d529f91`).
- **Montage** (`5c1b257`, une meute toujours affamée, jours 10-30) : M1 tenue (groupes du compte à +16 à +30 % du fin, 12 cas sur 12) ; **M2 réfutée** (le compte trouve 1,3 à 2,5 fois plus de proies que le fin à 4 et 16 /km²) ; M3 tenue (sans la fuite, 1,9 à 16 fois le fin en prairie). Essai d'un an de la boîte en voie B : 8-9 s contre 155 s au modèle fin (≈ 5 %), R0 tenu (`a94a807`, `c14364b`).
- **B0 sans passage** (`a94a807`) : **B2 réfutée** : 15-62 % des heures dans ±15 % ; à classe égale −17 à +2 % ; le cliquet (mailles vidées jamais repeuplées).
- **B0 avec passage, k et e** (`d529f91`, `out/b0c/`) : 17-71 % des heures dans ±15 % ; prédateurs 110-433 (fin 122-378) ; cerfs −87 à −97 % sur 6 runs sur 8 (fin −89 à −100 %) ; effet sur les aurochs de signe contraire sur 7, 1337 et 2024 ; coût 38-49 min pour 60 ans à 4 de front. Lu par espèce : prises d'aurochs par aurochs-an, fin / voie B, 42 (loups) −6 % ; 7, 2024, 1337 t1 (lions) **−25 à −40 %** : le défaut est la prédation des lions sur les aurochs du compte.
- **Réfutations** (cinq prédictions en deux jours, à ne pas retenter sans raison nouvelle) : M2, B2, la diffusion (`6a4b1dd`), k seul, la rencontre à découvert dense (−17 à −33 % par groupe) ; la contre-lecture a contesté le juge (une copie à ±15 % d'une référence qu'on sait fausse : prédateurs 5-25 fois trop denses, cerfs éteints).
- **Décision de l'utilisateur (2026-12-10, CADRAGE §53)** : la voie B jugée sur sa **dynamique** (nombre de prédateurs, réponse numérique, prises par prédateur et par an), acquise à `d529f91` ; le signe de l'effet sur les effectifs « non jugé » ; limites écrites (prédation des lions sur les aurochs, rencontre à découvert dense, k et e mesurés à 4-8 /km², partage de l'herbe des comptes sans prédateurs, fuite sans coût pour le gibier du compte). Bras sans prédateurs refait avec k et e : cerfs −1,9 à +0,4 %, aurochs +0,4 à +2,1 % (dans le bruit).
- **L'île de 60 ans** (code `a3ba9f1`, lancé à `e552633`, `out/ile/`) : coût 3,4-9,1 h sur la Pi (pic de mémoire 36 Mo ; I1 « 15-30 h » réfutée par le bas, essai d'un an : 210 s, `a3ba9f1`) ; aurochs tenus 4/4 (sous 0,3 %/an aux ans 46-60) ; **prédateurs** +4,5 % (42), +0,3 % (7), −5,8 % (1337), −2,8 %/an (2024) : tenus sur 1 seed sur 4, **I2 réfutée** ; cerfs en baisse sur 4/4 (−4,0 ; 0 dès l'an 1 ; −8,7 ; −28 %/an), éteints ou presque sur 7 et 2024. **Les lions remplacent les loups sur les 4 seeds** (de 4-37 % des prédateurs posés à 93-99 % à l'an 60 ; jusqu'à 10 400 lions sur 40 000 km²).
- **Explication candidate, non mesurée** : le loup du modèle fin ne retient que le cerf, le lion vit de l'aurochs et achève le cerf : une limite du modèle fin, que la boîte (une espèce de prédateur par seed) ne pouvait pas montrer. Réfutée si les prises des lions aux ans 46-60 sont surtout des cerfs, ou si des loups déclinent aussi là où il n'y a pas de lions.
- **Décision de l'utilisateur (2026-12-11, CADRAGE §54)** : **LOU se clôt** ; voie B acquise dans la boîte fermée ; l'île sans dérive (seconde moitié du critère de fin) n'est pas atteinte, limite écrite ; la coexistence des loups et des lions devient un chantier à part (`CHANTIERS.md`).
- **Limites** : l'île n'a pas d'instrument `#f` ; le modèle fin n'a jamais tourné avec les deux espèces sur un même domaine ; territoires des meutes 5 à 100 fois trop petits et prédateurs 5 à 25 fois trop denses dans le modèle fin ; gazelle et renne absents des boîtes (taille des groupes non relevée pour eux).

## HAB — où vivent cerfs et aurochs (rouvert le 2026-11-26 ; (a) mesuré le 2026-11-28, (b) mesuré le 2026-11-30 et gardé au bout bas ; `chantiers/HAB.md`)
- **Régime** : boîte de 1 024 km² (256 mailles, forêt + prairie, ou un seul biome), sans prédateurs ni humains, j135, 4 seeds (42, 7, 1337, 2024), Pi. Étape 2 : 12 ans, `d0c7fef` ; 2b : 12 ans, `c8c8e07` ; 2c et (a) : 30 ans, `c8c8e07` puis `51f2259` (témoin `9e21bff`). Décisions : `docs/CADRAGE.md` §36 (réouverture, vision : ce qui sépare les espèces est leur régime) et §37 (la pâture d'abord, puis le régime ; stocks par type de fourrage pour (b) ; critère : coexistence en boîte mixte et échangée, 4/4 seeds, 30 ans, sans prédateurs, chacun majoritaire dans son biome).
- **Étape 2 (`d0c7fef`, observation seule ; têtes identiques à LOU (a), 864 relevés sur 864)** : H1 (aurochs ≥ 20 % hors habitat sur 4/4, cerfs ≤ 5 %) **réfutée pour les cerfs** (34-70 % hors de la forêt à l'an 12) ; **les deux espèces se répandent sur les deux biomes** ; H2 (la moitié de l'espèce perdante en maille mixte) **réfutée** (4-12 % ; mailles mixtes : 14 à 18 sur 256). La lecture « seule l'espèce chez elle tient quand la charge approche 1 » est **retirée** (contre-lecture : le facteur s'annule en pénurie dans une maille à une espèce, il ne joue qu'en abondance et dans une maille partagée, 1/0,6 = 1,67 fois plus par tête pour l'espèce chez elle).
- **Deux compteurs en désaccord, corrigé (`eb0fcd0`)** : `Herd::obs_off_habitat` (moyenne glissante de 90 jours) donnait 0,1-0,8 % de temps hors habitat des cerfs, contre 48-70 % au point : une fille née d'une scission repartait de 0 et `Herd::absorb` ne moyennait pas le compteur (groupes de 2,7-3,3 têtes qui se scindent et fusionnent sans cesse). Vérifié (seed 7, 2 ans) : au point 15,5 % puis 25 %, compteur d'avant 0,6 % puis 0,9 %, compteur corrigé 10 % puis 23 %. Test `la_fusion_garde_le_temps_hors_habitat_des_deux_groupes` vu échouer avant. **Conséquence** : la suspension de HAB du 2026-11-10 (« les cerfs maigres sont dans leur habitat 98-99 % du temps ») reposait sur ce compteur ; HIV-1b est aussi rouvert (à noter dans `HIV.md`, non fait). T0 refigé à `eb0fcd0`.
- **Étape 2b (`c8c8e07`, un seul biome, deux espèces à parts égales)** : P1 (l'espèce chez elle l'emporte dans les deux biomes) **réfutée en prairie sur 4/4** (cerfs hors habitat, satiété 0,69-0,71, font 77-83 % des têtes à l'an 12 contre aurochs à 1,00) ; en forêt les cerfs l'emportent (95-100 %) : **la démographie domine** (le cerf fait 0,45 jeune par adulte et par an, l'aurochs 0,23). P2 tenue pour l'espèce minoritaire (99-100 % en maille partagée). P3 (satiété hors habitat ≈ 0,5-0,7 de celle de chez soi) **tenue** (cerfs 0,54-0,71, aurochs 0,50-0,63). Tests de `cairn-sim` : 384 verts (`eb0fcd0`).
- **Étape 2c, prairie seule (30 ans)** : Q1 **tenue 4/4** : les cerfs montent jusqu'à la saturation (121-130 /km² à l'an 15 sur 42 et 1337) puis s'effondrent (0-15 % des têtes à l'an 30) ; les aurochs restent seuls à 37-49 /km² (ordre de grandeur du champ, 25-61 /km², `LOU.md`).
- **Étape 2c, boîte mixte (30 ans)** : Q2 : l'espèce qui perd est bien nourrie chez elle (satiété 0,94-1,00) pendant son déclin, tenue 4/4 ; sa satiété hors de chez elle est sous l'entretien pour les aurochs (0,20-0,55), **réfutée pour les cerfs** (0,61-0,70). Les cerfs de 7 et 2024 déclinent chez eux (37 920 → 2 417 et 41 600 → 3 582 têtes, ans 12 à 30) sans avoir faim : cause non départagée (départ des jeunes, reproduction faible à satiété d'entretien, hiver) ; il faudrait relever naissances, morts et passages par espèce.
- **Ce que HAB savait avant (a)** : la coexistence manque par construction : (1) hors habitat, 0,6 de la ration est au-dessus de l'entretien (0,585) : tant qu'il y a à manger, cela ne coûte rien ; (2) le troupeau pâture vers une sonde tirée au hasard ; (3) à saturation, la part commune d'une maille favorise l'espèce chez elle.
- **(a) la pâture choisie (`51f2259` contre `9e21bff` et 2c ; fini le 2026-11-28)** : `wild_pasture` garde, parmi les neuf sondes, celles où le facteur d'habitat est le plus haut (aucune constante nouvelle ; loin d'un bord, tirage identique à avant) ; test `au_bord_de_son_habitat_le_troupeau_pature_chez_lui` ; coût +2 à +8 % de durée par run ; 385 tests verts ; T0 diffère dès le jour 1 sur 9/9 (attendu) : **T0 refigé à `51f2259`**. Critère de §37.3 (chacun majoritaire chez lui à l'an 30) : sans (a) 0/8 ; avec (a) **mixte 2/4** (7 et 2024 ; sur 42 et 1337 les cerfs reculent en prairie, 16 240 → 10 064 et 18 378 → 12 692 des ans 20 à 30, sans croisement à l'an 30), **échangée 4/4** : **6/8, critère non atteint**.
- **Prédictions de (a)** : A1 (la part hors habitat baisse d'au moins un tiers à l'an 12 sur 4/4) **tenue pour les aurochs** (−36 à −64 %, 8/8), **pas pour les cerfs** (mixte −17 à −32 % ; échangée −38 et −32 % sur 42 et 1337, −6 et −9 % sur 7 et 2024) ; A2 (au plus 1 seed sur 4 par boîte) **réfutée** : choisir sa touffe à 40 m fait plus que prévu.
- **Limites et ce que j'ai pu manquer** : 30 ans ne disent pas si la boîte mixte de 42 et 1337 croise ; (a) trie par le mouvement sans donner de coût réel à vivre ailleurs (défaut (1) intact) ; les cerfs gardent 20-72 % de leurs têtes en prairie à l'an 12 là où la forêt est rare ; aucun prédateur ni humain. Sources de (b) minces (R1, brout, Pianka introuvables ; strate herbacée 743-940 kg/ha/an ; isotopes de l'aurochs : `A-CHERCHER.md`).
- **HAB (b) — le régime par type de fourrage (mesuré le 2026-11-30)** : deux stocks par maille (herbe, brout), `share_forage` (chaque espèce son meilleur fourrage, puis l'autre dans sa panse de 1,15 × la ration ; partage au prorata des demandes) ; `habitat_factor` ne sert plus qu'à `wild_pasture` et aux observations. Décisions (CADRAGE §38) : ouvert malgré la porte B (entrées non sourcées), valeur du fourrage le moins adapté 0,45-0,75, part d'herbe de la forêt 0,2-0,5. Régime : boîte de (a), 30 ans, 4 seeds, mixte et échangée, Pi ; B `d222f00` (0,45 ; 0,2), H `2e5f91b` (0,75 ; 0,5), témoin (a) `51f2259` ; boîtes finies le 2026-11-30 à 0 h 25 (heure de Paris).
  - **Critère §37.3** (chacun majoritaire chez lui à l'an 30) : **B 8/8** ; **H 1/8** (mixte 1/4, échangée 0/4) ; (a) seul 6/8 sur ce relevé. Le bout haut tombe **dans les deux sens** : les aurochs prennent la forêt (42, 1337 ; cerfs presque éteints sur 1337 : 59 contre 8 890 en forêt), ou les cerfs prennent la prairie (échangée, 7 et 2024 : 55 270 contre 10 630 sur 7) : à 0,75 chaque espèce vaut presque l'autre sur les deux fourrages.
  - **Le croisement** (boîte mixte de 42 et 1337, 45 ans, sans retour) : **(a) seul l'atteint aussi, à l'an 32** ; B à l'an **27** (42) et **24** (1337). Ce que (b) apporte au critère : avancer le croisement de 5 à 8 ans ; ce qu'il change surtout : la répartition (aurochs ×2 en forêt, cerfs nombreux en prairie là où elle domine) et le régime en sortie.
  - **Prédictions** : B1-B **tenue** (4/4 et 4/4), B1-H **tenue** (au plus 1/4 par boîte) ; **B3 réfutée** (cerfs/aurochs en forêt, ×0,30, ×0,43, ×0,29, ×0,71 du témoin au lieu d'au moins ×1,5 en B ; H sous ×0,5 sur 42 et 1337 : tenue) ; B2 (prairie 0,4-1,0) tenue sauf 2024 mixte (0,38, au-dessus du seuil de réfutation 0,2) ; **B4 réfutée en partie** (part d'herbe des cerfs sous 10 % : 1337 mixte 13,9 %, échangée 7 et 2024 42-45 % ; aurochs 80-100 %, tenue) ; **B5 tenue** (voir plus bas).
  - **Compteurs** : énergie par les kilos × valeur et par les troupeaux (têtes × ration × satiété) égales à 10⁻⁵ près sur les 16 runs.
  - **B5, la nature hors boîte** (`extinctions_champ`, 10 ans, domaine de référence sans humains, seeds 2024, 7, 10, 11, froid et tempéré ; T `845dae7`, B `d222f00`, H `2e5f91b`) : aucune espèce présente dans le témoin ne disparaît (16 runs) ; maximum des têtes sur 10 ans ×0,86 à ×1,00 du témoin ; en B cerfs −7 à −33 % et rennes −9 à −27 % à l'an 10 ; extinctions de maille de 0-54 par run dans le témoin à 0 partout.
  - **Décision de l'utilisateur** (2026-11-29, CADRAGE §39) : (b) **gardé au bout bas**, sous réserve de B5 (tenue) ; le régime trop pur des cerfs de forêt est un chantier à part.
  - **Limites et ce que j'ai pu manquer** : les coins croisés (0,45 ; 0,5) et (0,75 ; 0,2) ne sont pas au banc ; aucun prédateur ni humain ; une boîte par seed ; le gaspillage d'hiver du cerf (corrigé ensuite par HIV-1c) pesait dans la concurrence d'hiver ; la saison de la qualité du brout manque (Dumont 2005) ; l'aurochs prend toujours l'herbe le premier. Le résultat dépend de deux valeurs non sourcées (à 0,75 les cerfs perdent la forêt). Cerf et renne, aurochs et gazelle gardent un régime commun (limite écrite).
- **Reste** : le chantier à part « le régime du cerf quand l'herbe manque » (`CHANTIERS.md`) ; relevé de naissances, morts et passages par espèce ; LOU, repris ensuite à (b) B0, est clos depuis le 2026-12-11 (plus haut).

## LOU (a) — l'effet des prédateurs dans le modèle fin (mesuré le 2026-11-26 ; LOU clos le 2026-12-11, voir plus haut ; `chantiers/LOU.md`)
- **Régime** : boîte mixte forêt + prairie de 1 024 km², sans humains ni immigration, j135, 30 ans, 4 seeds, avec et sans prédateurs, Pi, `748362a` (observation seule, T0 identique 9/9) ; médianes des ans 21-30. La composition décide de l'espèce dominante : cerfs sur 42 et 1337 (95 % des têtes), aurochs sur 7 et 2024 (85-90 %).
- **Mesuré** : effet des prédateurs E sur les cerfs +13 % (42), +17 % (1337), +97 % (7), +91 % (2024) ; sur les aurochs +22 %, +36 %, −4 %, −3 % ; bruit du bras sans prédateurs 3-5 % (aurochs), 7-45 % (cerfs). Prédateurs 0,019-0,089 /km², vivants 4/4. Réussite des attaques sur 30 ans : cerf 18 %, aurochs 2,5-2,8 %. Sur la proie dominante les prédateurs retiennent les cerfs de 13-17 % et ne touchent pas les aurochs (87-103 pris par an pour ≈ 37 000 têtes) : à densité réelle, ils ne tiennent pas les aurochs dominants.
- **Prédictions** : P1 tenue là où le cerf domine, réfutée là où il est minoritaire (91-97 %) ; P2 idem pour l'aurochs (22-36 % minoritaire) ; P3 réfutée sur 7 (37 % des prises) et 2024 (28 %) ; P4 tenue.
- **Sans prédateurs, l'espèce minoritaire décline aussi dans son propre habitat, 4/4** (cerfs de 7 : 23,7 /km² à l'an 10 → 2,4 à l'an 30 ; de 2024 : 37 → 3,5 ; aurochs de 42 : 6,4 → 2,4) : le fait le plus fort de LOU (a) n'est pas un effet des loups mais la coexistence des espèces (→ HAB).
- **Contre-lecture (2026-11-26)** : « dominante » est une issue (au jour 5 les aurochs font 26 / 37 / 75 / 73 %) ; hors habitat, `habitat_factor` (0,6) ≥ `HERD_UPKEEP` (≈ 0,585) et la pâture ignore le biome (vérifié dans le code) ; E des aurochs perdants (22-36 %) **non établi** (−38 à +42 % d'un bloc à l'autre) ; « disparaît » devient « décline, sans plancher visible à 30 ans ».
- **Limites** : une boîte par seed ; la part des attaques compte des attaques, pas des groupes rencontrés ; pas de run jumelle sans prédateurs ; la boîte échangée et les runs jumelles se décideront selon HAB.
- **Décisions de l'utilisateur** (2026-11-26, `docs/CADRAGE.md` §36) : l'habitat d'abord (HAB rouvert), ce qui sépare les espèces est leur régime ; **LOU reprend après HAB, à (b) B0**.

## NIC — les niches par taille (clos sans code le 2026-11-25 ; `chantiers/NIC.md`)
- **Régime** : le champ seul, sans humains ni prédateurs au champ, domaine de la scène de référence, 50 ans (jours 0 à 18 000), `extinctions_champ` sur la Pi ; seeds 2024, 7, 10, 11 en froid et en tempéré, plus tempéré 9 (contrôle). Témoin `ea4c26f` ; code de NIC `5cb74ac` (variantes `45a15e6` Nbas, `1eabe08` Nhaut, `74359c6` C1, `b3e8cb6` C2), retiré par `f516729` (T0 inchangé).
- **Témoin** (`ea4c26f`) : toutes les mailles à gazelles ont aussi des aurochs (`partagees` = `mailles`, 4 scènes, tous les ans) ; sans prédateurs les aurochs quadruplent (ex. froid 2024 : 240 000 → 1 031 000 têtes) et le fourrage du domaine tombe de 10 à 35 fois en 50 ans (froid 2024 : 2,64 → 0,28 Mt).
- **Mesuré** (taux d'extinction des mailles à gazelles, ans 21-50, 8 scènes) : témoin 0,047-0,057 ; N300 (300 / 300 j) 0,047-0,058, à ±0,0004 du témoin ; Nhaut (210 / 300) 0,054-0,069 ; C2 (210 / 150) 0,055-0,069 ; Nbas (80 / 150) et C1 (80 / 300) 0,116-0,179 (gazelles à l'an 10 : 0,11-0,24 × le témoin ; aurochs à l'an 50 : 0,54-0,62 ×). La persistance du jeune décide de tout, celle de l'ancien ne compte pas (faute d'ancien).
- **Recouvrement sur ce qui est mangé** : 0,90-0,92 les ans 1-5 en N300 (0,94-0,98 en Nhaut et C2), **1,00 de l'an 21 à l'an 50 partout** ; l'ancien tombe de 19 % du sur-pied (an 1) à 0-4 % (an 10). Part des ticks partagés où les grands dépassent à eux seuls le sur-pied : 0,19-0,21.
- **Prédictions** : 1 (recouvrement 0,4-0,9) **réfutée** ; 2 (le partage seul ne sauve pas les gazelles) tenue ; 3 (le pic baisse en N300) **réfutée** (identique au témoin) ; 4 (falaise : ration de la gazelle sous 0,5 au reverdissement) tenue, mais elle ne concentre pas les extinctions (26-30 % dans les deux mois, seuil 40 %, 17 % au hasard) ; 5 (bouts et coins ; C1 la plus dure) tenue, ex æquo avec Nbas. Départ : fourrage du domaine −18-22 % de l'an 1 à l'an 5 en N300, −45-55 % en Nbas.
- **Verdict** : le seuil écrit avant (« NIC reste si 1 tient partout ») est appliqué à la lettre après la contre-lecture : 1 réfutée partout, **retrait**. La lecture « NIC ne sépare que dans un pays non surpâturé » était un sauvetage écrit après coup.
- **Deux conclusions retirées** (contre-lecture) : « la vague des gazelles est une exclusion par des aurochs » (le contrôle tempéré 9 compare des biomes, pas la présence d'aurochs : 2 914 → 2 753 mailles, gazelles 720 000 → 14 millions, une seule seed) devient une hypothèse, rivales : survie au jeûne selon l'espèce, biome ; « les aurochs mangent la pousse avant qu'elle ne vieillisse » : non montré (une pénurie d'hiver qui vide les deux compartiments donne le même 1,00), deux explications non départagées. Le point 2 de la contre-lecture d'AGR (« 75-88 % de mailles perdues sans aurochs ») ne tient pas (quelques dizaines de mailles).
- **Limites** : la prédiction 1 était mal posée (Pianka à deux ressources presque hors d'atteinte) ; la falaise n'a pas de témoin (le témoin peut avoir le même creux, ou les extinctions venir de l'arrondi à `HERD_MIN`) ; le taux d'extinction ignore la recolonisation (état absorbant) ; contrôle tempéré 9 : une seule seed, gazelles à 14 millions sans frein visible.
- **Ce que j'ai pu manquer** : le régime (aucun prédateur au champ : le partage ne peut jouer que si quelque chose tient les aurochs) ; la bouchée limitée par la hauteur de l'herbe (Illius & Gordon), ni sourcée ni modélisée.
- **Reste** : à rouvrir après la porte B des loups (grandeur : part d'ancien dans la ration des grands, maille par maille ; seuil en table de tous les cas) ; la persistance de l'herbe de l'année (300 j en place, 80-210 tirés de Hays et de Bork & Irving) est une porte B à part, après les loups (→ fait par HER le 2026-11-26 : 180 j au chaud, 600 j au froid ; fourchette 80-210 retirée, `../flore/chantiers/HER.md`) ; diagnostic non lancé : aurochs retirés des mailles à gazelles, 4 seeds. Ordre : `docs/CADRAGE.md` §33.

## AGR-1 — le domaine fini (jalon d'AGR, clos le 2026-11-24 ; AGR reste ouvert ; `chantiers/AGR.md`)
- **Régime** : `cout_champ` et `verif.sh` (Pi) ; scène de référence, domaine de 100 × 100 mailles (200 km, 10 000 mailles) centré sur la maille du foyer ; seeds 42 et 7 (AGR-1a, carré de 40 km, 30 jours) puis tempéré 42, 7, 1337, 2024 et froid 42 (AGR-1b, 60 jours d'hiver). Décisions : `docs/CADRAGE.md` §30-31 (le bord est la mer, une île ; 200 × 200 km ; un domaine par scène).
- **T0 identique 9/9 à chaque étape** : AGR-1a `8fedc25` (contre `35e2402`), AGR-1b `e0444d1`, AGR-1c `2e19d9e`, correctif `add0029` (`out/j0/v_<commit>/verdict.txt`).
- **Création** (AGR-1a, `8fedc25`, 400 mailles) : 5,9 → **3,1 ms par maille** (les 16 biomes d'échantillon lus une fois) ; création et premier jour ensemble ≈ 8,7 → 3,1 ms (÷ 2,8), prédiction 2,5-3,5 ms tenue. Domaine de 10 000 mailles (AGR-1b, `e0444d1`) : **30,3-30,5 s** sur la Pi (prédiction 25-35 s tenue).
- **Rejeu quotidien** (AGR-1b, `e0444d1`, 60 jours) : **14,1 à 35,3 ms par jour** (1,41 à 3,53 µs par maille-jour ; p99 ≤ 35,7 ms) ; prédiction 15-30 ms tenue en ordre de grandeur, sous le seuil de réfutation de 100 ms ; ≤ 1,5 ms par pas. **Mémoire** : pic résident du processus 7,5 à 11,0 Mo (prédiction < 20 Mo tenue).
- **Ce que coûte le domaine à une scène** : ≈ 30 s au départ sur la Pi (≈ 1 min 10 sur la VM, conversion ×2,1-2,4), plus le rattrapage du jour de départ (≈ 2-5 s), puis ≈ 1 ms par pas.
- **La mer** (AGR-1c, `2e19d9e`) : au-delà du bord, élévation de mer profonde (−0,5), infranchissable et non potable ; l'humidité lit l'altitude brute (un bord, pas un climat, CADRAGE §31.5) ; l'intérieur garde le terrain d'avant (test rouge avant correctif : 40 points sur 40 hors des terres restés terre).
- **Défaut du rejeu par lot, corrigé** (contre-lecture, point 1 ; `add0029`) : un troupeau éteint en cours de rejeu restait dans la maille jusqu'à la fin du lot (il mangeait par ses jeunes et décalait le rang des tirages suivants) ; test `une_extinction_en_cours_de_rejeu_ne_depend_pas_du_lot` rouge avant (fourrage 108 390,62 d'un coup contre 108 388,55 jour par jour), vert après. **Prédiction réfutée** : T0 devait différer sur au moins une scène sur 8 ; il est identique 9/9 (`add0029`) : dans ce régime (forêt et taïga près du foyer, 11 têtes /km² au jour 0, 135 jours), l'extinction en cours de lot est rare. Le défaut est prouvé par le test, son effet sur T0 est nul ; il comptera avec le feu (FNA) et les loups.
- **Limites écrites** : le bord n'est pas encore vécu (T0 dure 90 jours ; tempéré 2024 : camp à 183 km du premier en 50 ans, L50-H `bcb8ca5`) ; −0,5 donne une falaise, sans bande `Coast` ; les tirages d'immigration des meutes tombés en mer sont refusés ; un jour de démographie est perdu à chaque sommeil d'une maille (lu, non mesuré) ; les bancs hors de la scène de référence restent sur le plan infini ; le client ne voit pas la mer (`protocol::Hello` ne porte que la seed).
- **Suite écrite avant FNA** : hachage de tout le domaine dans T0 ; run longue de 50 ans au bord (4 seeds × 2 scènes : distance des camps à la côte, densité par km² de terre, sommeils par maille et par an) ; un état de végétation par maille sur tout le domaine.

## VOA — la voie A de la nature : la même nature partout, moins chère (clos le 2026-11-24 ; `chantiers/VOA.md`)
- **Régime** : `cout_nature` (Pi, été j135, 10 + 20 jours, aucun humain, une meute par 200 km² sauf mention, carrés de 10, 31,6 et 100 km ; 10 000 km² pour les chiffres ci-dessous), seeds 42 et 7 ; cible de `docs/CADRAGE.md` §27.2 : ≤ 4 µs/km²-h sur la Pi (≈ 4,6 selon la contre-lecture). Avant : M3 (`571945f`, `chantiers/COUT.md` du domaine performance).
- **Sur `main`, au bit près** (T0 identique, `verif.sh` 9 empreintes sur 9 à `64b63bf` et `b3f558c`, suite verte) : fusion par vecteur trié (VOA-1, `0d8dc28`), pays dans une table hachée à hachage fixe (VOA-2, `f1393dc`), pistes en vecteur trié (VOA-3, `5486fed`), meutes et menaces par index de cases (VOA-4 `1f77f40`, VOA-4b `35c88f8`, VOA-5 `64b63bf`, VOA-5b `b3f558c`) ; instruments `c54030f`, `e1585a5`.
- **Acquis** :
  - coût réel sans instrument, 10 000 km² : seed 42 22,0 → **13,1** µs/km²-h (200 → 119 ms par pas), seed 7 25,4 → **14,4** (257 → 145 ms) ; ×1,68 et ×1,76 (`c757ebb-np` contre `b3f558c-np`). **Cible non atteinte : il manque ×3,3 à ×3,6** ;
  - les deux termes en aire² (meutes × troupeaux, troupeaux × menaces) sont devenus linéaires ;
  - le profil (VOA-0) a réfuté la répartition prédite : fusion et pistes (39 % à 1 000 km²) pesaient plus que la menace (3 %) ; la sur-linéarité venait des structures dont la taille suit l'aire, pas de la menace ; marche (840 ns) et vie (190) sont plates ; un troupeau-heure coûte ≈ 3 µs quoi qu'on range ;
  - plafond des leviers au bit près restants : **×2,2 à ×2,8 au total, déduit, non mesuré**.
- **Acquis négatif, nouveau (contre-lecture, `f4a689b`, Pi au repos, 10 000 km²)** : **la cadence plafonne à ≈ 3 %** à la densité de meutes de l'équilibre. Un troupeau ne dort 6 h que sans meute à moins de ≈ 10 km ; troupeaux-heures éligibles à 200 km² par meute 24,3 % (seed 42) et 23,3 % (seed 7) → gain ≈ 8 % ; à 60 km² par meute 10,0 % et 9,4 % → ≈ 3 %. Elle ne peut pas donner le ×7, et tombe sans rouvrir l'acquis négatif du LOD temporel (`docs/archives/JOURNAL.md` l. 62). Plus de meutes coûte plus : 60 km² par meute, +11 à +15 % sur le pas.
- **Mémoire** : pic résident 449 Mo (seed 42) et 463 Mo (seed 7) pour 30 000-37 000 troupeaux (60 km² par meute : 443 et 480) ; ≈ 2 Go sur le globe à la densité du banc, 3 à 5 Go à celle de l'équilibre en forêt (ordre de grandeur, décomposition non mesurée) : la nature individuelle du globe ne tient pas dans les 2,9 Go de la VM.
- **Densité d'équilibre lue pour la contre-lecture** (L50, `bcb8ca5`, `out/l50/foret_*.csv` sur la Pi ; bloc forêt de ≈ 1 100 km² peuplés, avec loups, sans humains, 50 ans, moyennes des ans 40-50) : 4,1 / 8,2 / 4,6 / 8,5 troupeaux par km² (seeds 1337, 2024, 42, 7) et une meute pour 50 à 65 km², soit 1,2 à 2,5 fois plus de troupeaux et 3 à 4 fois plus de meutes que le banc (3,4 troupeaux/km², une meute par 200 km²). Taïga, prairie, steppe, désert : non lues.
- **Limites** : une saison (été), 20 jours, deux seeds ; coût de l'hiver (migrations du renne) non mesuré ; banc à 50 meutes et sans humain (le chemin « index » des menaces, au-delà de 64, n'est pas chronométré) ; 10 000 → 340 000 km² est une extrapolation (banc à 100 000 km² à faire avant toute conclusion chiffrée sur le globe) ; l'instrument coûte +17 à +18 % du pas.
- **Décision** : `docs/CADRAGE.md` §28 (voie B) ; chantier AGR au registre.

## REP — la reproduction du cerf selon sa condition (clos le 2026-11-15 ; `chantiers/REP.md`)
- **Régime** : `cap_nature` forêt (cerf seul), boîte de 1 024 km², avec loups, départ j135, Pi ; REP-2 et REP-3 : 4 seeds (1337, 2024, 42, 7), ans 11-20, témoin L50 `bcb8ca5` ; REP-3a : 8 seeds (42, 7, 1337, 2024, 5, 11, 99, 314), 30 ans, ans 11-30, témoin `k` = 0 (`c1ca0a0`) ; médianes annuelles et taux cumulés sur les cohortes rut → mise bas (`rep.py`, `cohorte2.py`).
- **Sur `main`** : REP-2 deux réserves par troupeau, lait des mères au bout bas de la fourchette (`9e19490`) ; REP-3 ration du faon selon sa taille, milieu (`c8616a9`) ; REP-3a ingestion de la mère, `k` = 0,65 (`a5cdf20`). Description : `docs/CODE.md` §1 (Troupeaux).
- **Acquis** :
  - au rut, les mères suitées sont plus maigres et conçoivent moins que les autres, 4/4 (REP-2 : écart de réserves −0,11 à −0,28 au bout bas, −0,25 à −0,55 au bout haut ; conceptions mère ÷ autre 0,67-0,88 et 0,50-0,74) ;
  - REP-3 : la nourriture que les faons ne prennent plus nourrit plus de têtes (densité +1 à +17 % au petit bout, +2 à +8 % au grand, hausse 4/4), la charge effective revient à celle du témoin (0,37-0,86 contre 0,37-0,85), la satiété ne bouge pas (±0,04) ;
  - REP-3a : la mort des mères suit leur ingestion, dans l'ordre de `k` sur 6/6 seeds denses ; à `k` = 0,9, écart de faim mères − autres −53 à −65 %, baisse de 7 à 16 points sur 6/6 (écart final 4,8-11,7) ; conceptions mère ÷ autre en hausse sur 7/8 (+0,08 à +0,17) ; survie des faons à ±5 points sur 7/8, jamais sous 46 % ;
  - **la faim de tous les adultes ne bouge avec aucun des trois mécanismes** (REP-3a, `k` = 0,9 : −0,6 à +1,6 points) : la maille partagée est à somme nulle, seuls changent qui meurt et quand ;
  - témoin `k` = 0 identique au bit près à `c1ca0a0` (forêt 42, 2 ans, 145 lignes).
- **Plancher entre variantes neutres** (`c1ca0a0` contre `9a36bb9`, naissance 7,7 contre 7,7001 kg ; forêt × 4 seeds, 20 ans) : densité ±8 à 14 % ; écart de faim mères − autres ±0,4 à 3,7 points ; faim des adultes ±1 à 3,4 points. Les hausses de densité de REP-3 sont dans le plancher : leur effet sur la densité n'est pas mesuré. Seuils de REP-3a écrits avant son banc : 4 points par seed, même sens sur 7/8.
- **Acceptation** (`acceptation 1 135 42,7,1337,2024 2`, `c1ca0a0`) : 8/8 vivants, croissance +15 à +28 %/an, aucune mort de soif ; débit plancher 15-36 tps.
- **Réfutations et non acquis** :
  - **la régulation « par la reproduction » de Rùm n'est pas reproduite** : REP-2, faim des adultes ni −30 % aux deux bouts ni vers Rùm (bas +10 %, +4 %, ×3,2, −2 % ; haut +42 %, +40 %, ×11, +17 %) ; elle reste de 7 à 14 %/an en forêt dense ;
  - REP-2 : la grandeur des mères mortes est fausse avant REP-3a (faim des mères 1,7 à 37 points de plus que les autres au bout bas, contre 6,5 chez Froy) ;
  - REP-3 : S3 (faim mères − autres), S4, S6 dans le bruit (plancher ~±12 points entre variantes voisines, 4 seeds, 10 ans) ;
  - REP-3a, T3 : la faim des autres monte jusqu'à +4,8 points sur les seeds denses (7, 2024), au-delà de la fourchette prévue ;
  - la comparaison à Froy n'est pas possible dans ce modèle : Froy compare des mères entre elles (faon vivant contre mort), le modèle des mères aux non-mères ; la phrase « aucun `k` ne donne les deux chiffres de Froy » est retirée ;
  - `k` = 0,65 n'a pas tourné au banc (bouts 0,4 et 0,9 seuls) ; acceptation d'un an sur REP-3 : 8/8.
- **Limites écrites, candidates à rouvrir par la porte** : réserve commune des mères (toutes franchissent 0,2 ensemble ; pas de mère qui a perdu son faon) ; la faim du faon lit la réserve des autres, pas sa mère ni le lait (REP-3b : le lait suit l'ingestion de la mère, le faon paie — Froy, Arman, Landete) ; le seuil de faim à 0,2, porte tout ou rien pour toute la faune ; la marche des subadultes à ration entière ; une scène à stock non épuisé jamais passée. Non passés : taïga (renne sans lactation), humains. Plancher de la survie des faons et de la faim des autres : 20 ans, 4 seeds, ±3 points.
- **Clos** le 2026-11-15 (décision de l'utilisateur). Branches de banc laissées : `rep2-haut`, `rep3-petit`, `rep3-grand`, `rep3-neutre`, `rep3a-k0.4`, `rep3a-k0.9`, `rep3a-k0`.

## L50 — 50 ans de nature sans humains (mesuré le 2026-11-10 ; `chantiers/L50.md`)
- **Régime** : `cap_nature` grande scène en boîte (1 024 km²), avec loups, départ j135, 50 ans ; forêt et
  taïga × seeds 42, 7, 1337, 2024 ; Pi, `bcb8ca5`.
- **Tenu** : loups vivants 8/8 ; gibier jamais éteint (min 3,3 /km²) ; plateau dès la décennie 2, sans
  croissance ni amplitude qui grandit ; 17-21 cerfs par loup et par an, stables sur 50 ans.
- **Hors fourchette** : niveau du gibier en décennie 5 : forêt 19-67 /km² (deux forêts à 58-67), taïga
  9-30 ; loups 0,05-0,12 /km² (réel : jusqu'à 0,054). Le gibier est tenu par le fourrage (morts de faim
  massives là où il est riche), le loup suit sans réguler.
- **Ouvert** : densité de loups (boîte fermée sans dispersion, ou territoire non défendu) ; niveau du gibier
  à rejuger avec humains, HIV et les années qui varient.
- **Faim de fin d'hiver** : le gibier est tenu par une faim de fin d'hiver (15-20 % des adultes par an), pas par la reproduction comme à Rùm (clôture, `chantiers/L50.md`).
- **Boîte ×4** (2026-11-13 ; Pi, 15 ans, forêt 42 et 7, `out/l50/box4/`, binaire `out/bin/l50/`) : loups par km² aux ans 11-15, 0,056 sur les deux seeds contre 0,114 (forêt 42, −51 %) et 0,081 (forêt 7, −31 %) dans la boîte de 1 024 km² ; le verdict « la boîte » (seuil écrit avant : −30 %) tient sur forêt 42 sans doute, sur forêt 7 par la règle seulement (−22 % à −42 % selon l'année). Isle Royale : 0,055 /km² (`SOURCES.md`). Le gibier du carré baisse aussi (18,4 contre 25,4 ; 39,1 contre 58,2) : non expliqué.
- **Limites** : 15 ans ; ×16 non mesuré ; taïga non passée en ×4.
- **Clos** le 2026-11-13. Pistes laissées : reproduction du cerf selon sa condition (REP, à passer par la porte), nombre de meutes qui ne suit pas la proie, deux compteurs de chasse de L50-H qui ne concordent pas, chasse absente de l'alimentation (voisin : « la chasse sans faim »).

## L50-H — 50 ans avec humains (mesuré le 2026-11-11 ; `chantiers/L50.md`)
- **Régime** : `longue` 50 ans, tempéré et froid × seeds 42, 7, 1337, 2024, départ j135, Pi, `out/bin/l50h/` = code de `bcb8ca5`.
- **Tenu** : humains vivants à la fin 7/8 ; loups présents 7/7 à 50 ans (18 à 100 actifs) ; chasse de l'ordre de 1 % du gibier du rayon.
- **Constaté sans prédiction** : population en baisse sur 5 runs sur 8 (les 4 froides et tempéré 7) ; tempéré 1337 éteinte (65 morts de soif sur ~300 jours, an 22 puis extinction à l'an 33,7).
- **Relance tracée** (`feb21f4`) : un camp levé à 15 km jour 7 849, que la marche n'atteint pas, liait la bande (57 % des heures de marche sans bouger) ; piège de déplacement, corrigé par CAMP (`docs/domaines/humain/deplacement/RESULTATS.md`).
- **Analyses à coût nul** : le déclin des froides vient de la mortalité (41-152 ‰), pas de la dispersion (94-100 % en clan) ; la chasse disparaît de l'alimentation sur 5 runs sur 7 ; deux compteurs de chasse ne concordent pas (non tranché).
- **Réfuté** : prédiction 3 (gibier stable autour des humains, pentes des ans 30-50 sous ±2 %/an sur 1 run sur 7). La contre-lecture le disait non testable : le relevé suit le foyer du plus grand clan, pas le départ (correction du 2026-11-11).
- **Ouvert** : boîte ×4 (2 seeds forêt × 15 ans, prédiction écrite, résultat non consigné) ; creux du gibier à 0,1-0,5 /km².

## HIV — l'hiver qui ne coûte rien (clos sans entretien saisonnier le 2026-11-13 ; HIV-1c fait et clos le 2026-11-30 ; `chantiers/HIV.md`)
- **Écart de départ** : bilan d'hiver du modèle +41 % de la ration, hors de la fourchette sourcée −20 à +25 % ; chantier de type B (règle 11 révisée).
- **Acquis dans le code** : le bilan d'énergie (HIV-1a, `1814e46`, `9058806`, mesuré `f334513` : pas d'hiver aux deux bouts de m ; m = 0,59 non choisi, non sourcé pour l'adulte) et l'appétit d'hiver du cerf (HIV-1b, `732f011`, banc `6166a0d`, contre-lecture `469c31a` : a = 0,34, Freudenberger 1994). Un hiver n'existe que si a + m > 1 ; au coin (0,50 ; 0,71), a + m = 1,21, 10-32 % des cerfs passent sous 0,5 de réserves en fin d'hiver et au printemps.
- **Résultat** : le cerf adulte à volonté n'a pas d'hiver à a = 0,34 et m = 0,59 (a + m = 0,93 < 1).
- **Condition par troupeau** (`86262de`, `e510b1d`, Pi, 4 ans) : l'usure vient de cerfs (13-19 %) restés sur des mailles partagées à 60-70 % de leur ration toute l'année, pas du facteur d'habitat (98-99 % du temps dans l'habitat) ; l'attribution du débat est réfutée.
- **Entretien saisonnier refusé à la porte** (2026-11-13) : fourchette de l'entretien d'hiver −35 % à +50 % de l'été (`SOURCES.md`, « Thermorégulation et entretien saisonnier du cerf ») ; le statu quo (0 %) est dedans ; bout bas : aucun hiver ; bout haut (m d'hiver 0,89, a + m = 1,23) : au-delà du coin mesuré. Signes contraires aux deux bouts : la condition 2 ne peut pas être remplie. Calcul seul, pas de banc.
- **Ouvert** : l'écart avec Turbill (biches à volonté qui perdent ~10 kg l'hiver) ; les deux mécanismes pourraient se compenser chez le cerf réel ; à rouvrir si Parker & Robbins 1984 ou un entretien adulte mesuré été/hiver devient lisible, ou avec NEI. HIV-2 (persistance du fourrage) non ouvert.
- **HIV-1c — la demande d'hiver du cerf suit son appétit (2026-11-29 / 2026-11-30 ; `chantiers/HIV.md`, « HIV-1c »)** : bug par construction (le cerf retirait sa ration entière l'hiver et n'en profitait qu'à son appétit du jour, jusqu'à un tiers perdu, HIV-1b le notait) ; demande = têtes × ration × `appetite_at(photo_day)` (voie B et champ), ce qui nourrit = satiété × appétit ; renne, aurochs, gazelle inchangés. Test vu échouer avant (5,00 kg retirés en un tick pour 3,30 mangés). Régime : boîtes de HAB (b), 30 ans, 4 seeds, mixte et échangée, Pi ; `e58d29c` contre B `d222f00` ; boîte échangée de 2024 lue à l'an 29 fini.
  - **C3 tenue** : critère §37.3 8/8 ; **C4 tenue** : aurochs en prairie à ±10 % (−5 à +3 %, 8/8) ; **C1 réfutée** (cerfs en forêt +15 % sur au moins 3/4 par boîte : baisse sur 7 et 2024 en échangée ; mixte 2/4 au-dessus de +15 %, une baisse) ; **C2 réfutée** (aurochs en forêt −20 à +35 % : 6/8 ; −25 %, −23 %). Compteurs d'énergie égaux à 5·10⁻⁹ près.
  - **Lecture par mois et sur dix ans** : l'an 30 est un seul relevé d'une grandeur qui oscille ; moyenne des ans 21-29, cerfs en forêt : mixte +23 %, +31 %, +23 %, +12 % ; échangée +26 %, +1 %, +31 %, −9 % ; aurochs en forêt −6 à +23 % sur 8/8. **Effet réel** sur la boîte échangée de 7 et 2024 (cerfs surtout en prairie) : cerfs en prairie −23 % et −16 %, aurochs en prairie +13 % et +9 % ; mécanisme : le partage est proportionnel aux demandes, le cerf qui demande moins en fin d'hiver reçoit moins quand le fourrage manque.
  - **Limite** : la pondération du partage par la demande est un choix de HAB (b), non sourcé ; au creux, un cerf rationné voudrait plus que son appétit d'hiver ne le dit. Aucun prédateur ni humain ; une boîte par seed.
  - **Décision de l'utilisateur** (2026-11-30, CADRAGE §40) : HIV-1c **gardé**, T0 refigé à `e58d29c` (précédent `51f2259`), HIV-1c clos ; le partage au prorata de la demande rejoint le chantier à part du régime du cerf quand l'herbe manque ; prochain pas : LOU.

## RFH — la réponse fonctionnelle de l'herbivore (clos sans code le 2026-11-10 ; `chantiers/RFH.md`)
- **Point de départ** : HIV, « Condition par troupeau » : 13-19 % des cerfs restent dans leur habitat sur
  des mailles partagées où ils ne trouvent que 60-70 % de leur ration, toute l'année.
- **Lecture du code** (`dd486cb`) : la prise `min(demande, stock)` par maille n'est pas en cause (B3,
  `CHA-5.md`) ; `Herd.home` est posé au premier tour et ne bouge plus (seul le renne qui migre le déplace) ;
  la part de maille n'entre que dans la satiété. Un troupeau né sur une maille surchargée y reste à vie.
- **Sources** (`SOURCES.md`, « Domaine vital et densité ») : à forte densité le domaine des femelles est plus
  petit (cerf de Virginie ~1 km² à 12-20 /km² contre ~3,9 km² à 1-3 /km²) ; à Rùm les biches restent et la
  densité agit par la fécondité, l'âge de première reproduction et la survie d'hiver des faons ; ce sont les
  mâles qui dispersent. Rien de chiffré sur un déplacement du domaine d'une année à l'autre.
- **Verdict** : le modèle (rester, maigrir, moins mettre bas) est conforme à Rùm en qualité ; porte de la
  règle 11, type B, condition 1 non passée. Aucun banc lancé, aucun code touché.
- **Limites écrites** : pas de dispersion des jeunes mâles ni d'élargissement graduel du domaine (à rouvrir si
  les runs de 50 ans montrent des carrés surpeuplés à côté de carrés vides dans le même habitat) ; vitesse de
  recolonisation par scission (fille à ~200 m) non mesurée ; domaine fixe à 3 km² à toute densité (le cerf de
  Virginie rétrécit ×0,26) ; commentaire périmé de `fauna.rs` l. 1755 (cheptel ancré seulement).

## LCH et PRE-1 (suspendu et clos sans code le 2026-11-09 ; `chantiers/LCH.md`, `chantiers/PRE.md`)
- **LCH** (bloc fermé de 16 km, avec loups, sans humains, 10 ans, forêt et taïga × 4 seeds, Pi, `fc61f7a`) :
  loups gardés 7/8 (la part sans loups ne croît pas) ; gibier non borné, +10-30 %/an aux ans 7-10, forêt 7
  et 2024 au plafond du fourrage à l'an 10 (63-65 /km², charge 0,96-0,98) avec 0,14-0,17 loup /km².
  Avec loups, le modèle fin **retarde** le gibier, il ne le borne pas.
- **PRE-1** (sources, Okarma et al. 1995, Białowieża 1984-1994) : le loup prend les faons à ×1,37 de leur
  part (mâles ×0,52) ; la chasse humaine retire 4 859 cerfs contre 335 pour les loups ; un hiver de neige
  > 70 cm pendant deux mois tue ~30 % des ongulés, les hivers doux ou moyens ne changent rien. Réussite
  d'une attaque selon l'âge non sourcée : pas de code.

## FOU — le fourrage accessible (clos sans code le 2026-11-09 ; `chantiers/FOU.md`)
- **Acquis négatif** : l'écart de densité 45-67 cerfs/km² (modèle sans loups, mailles dormantes) contre
  10-35 réels comparait un modèle tenu par la nourriture à des cerfs tenus par la chasse ou les
  prédateurs. Contre des cervidés tenus par la nourriture (George Reserve ~29, Anticosti 5-34
  équivalents cerf élaphe /km², calculé par l'ingestion ∝ masse^0,75), le modèle est ×1,5-2,3 au-dessus
  d'un pic de mosaïque. Aucune offre de fourrage en forêt sourcée (brout = résidu après broutage) :
  rien à corriger sans calibrer.
- **Lu sur le témoin boîte de B1b** (`c2ef91b`, avec loups, 4 ans, forêt et taïga × 4 seeds) :
  6,7-17,1 /km² à l'an 4, encore +15-20 %/an ; satiété 0,84-0,98, plate toute l'année (l'hiver ne
  manque de rien). Le gibier en excès autour de la bande vient des mailles dormantes **sans loups** (LCH).
- **Limites** : 5 % de la PPN en forêt et taïga non sourcés ; fourrage persistant 300 j (avant HER, 2026-11-26) quelle que soit
  sa nature ; ration de 3 kg toute l'année (réel : ~2,1 kg l'hiver, ~3,2 l'été).

## CHA-5 — le gibier perçu suit la nature (clos le 2026-11-09 ; `chantiers/CHA-5.md`)
Le gibier qu'un humain perçoit ne dépend plus du périmètre simulé autour de lui. Machines : dev pour
le coût et les essais courts, Pi pour les bancs ; départ j135 ; commits cités par ligne.
- **Champ par maille** (`field.rs`, étape A) : les mailles de 2 km hors de vue dorment (un compte par
  espèce) et sont rejouées jour par jour avec la même fonction et le même fourrage ; une maille jamais
  vue est rejouée depuis le jour 0 ; l'effacement à 16 km et l'immigration de gibier sont retirés.
  A0 (`champ_agregat`, 2 ans, seeds 1-4, `main` 05f9ce7) : l'agrégat suit la somme ; après B1 :
  forêt +0,03 à +0,37 % et −0,16 à −1,01 %, taïga limitante −7 à −24 % sur 7-9 têtes (discrétisation
  à l'extinction, déjà connue d'A0).
- **Coût ×2,9** (`fddaa78` : `World::ground`, les troupeaux lisent le sol à l'échelle du chunk sans
  le charger) : débit des jours 6-30 de 3,3-4,3 tps à 9,6-12,6 tps (profil 30 jours, seed 42 tempéré,
  bord 8 km, dev) ; ×2,1-2,4 sur `peek_tile`. Le banc boîte va ×4,7 à ×5,5 plus vite.
- **B1 — la maturité suit les réserves** (`19f5a9b`, témoin `200bc7b`, `cap_nature` boîte 12 km, avec
  loups, sans humains, 4 ans, forêt et taïga × seeds 42, 7, 1337, 2024, Pi) : une classe de subadultes ;
  λ de cerfs repus 1,375 → 1,278 (calculé). Carré à l'an 4, B1 ÷ témoin 0,79-0,92 (dans 0,75-0,90 sur
  6/8) ; croissance des ans 3-4 plus basse de 4 à 12 points sur 8/8. Le seuil écrit (8/8) n'est pas
  atteint dans sa lettre ; B1 gardé par l'utilisateur. Le banc a mesuré **l'année de retard**, pas la
  dépendance aux réserves (c = 1,00 au reverdissement sur 6 boîtes sur 8).
- **B1b — le calendrier par la durée du jour** (`c2ef91b`, témoin B1 instrumenté `8e42348`, mêmes 8
  boîtes, 4 ans, Pi) : rut à 100 / 115 / 45 j après le solstice (cerf, renne, aurochs), mise bas à 233 /
  228 / 285 j de gestation ; naissances d'une année dans une fenêtre de 30 jours sur 8/8, réserves au
  rut 0,95-1,00. Carré à l'an 4, B1b ÷ B1 : 0,80-1,12 ; Q1, Q2, Q3 réfutées dans leur lettre.
- **Validation 5 ans** (`longue`, seeds 42, 7, 1337, 2024 × tempéré et froid, une bande, Pi, `ef904f0`,
  `out/cha5/val2/`) : bilans des vivants et des dormants fermés à 0,01 % au plus (8/8) ; gibier à 10 km
  du départ ≥ 1 179 têtes (témoin d'avant le champ `f255a73` : 100-300 sur 5 runs sur 8) ; aucune
  extinction de la bande ; **plafonné par le fourrage dès l'an 3** (satiété 0,62-0,77 ; 14-16 000 têtes,
  ~45-67 /km² en forêt tempérée contre 10-35 réels sans loups) ; deux années au-dessus de la borne
  haute (21 131 et 16 600 pour ≤ 16 000) ; 5 ans en moins d'1 h par run.
- **Fuite mémoire** (`ef904f0`) : `Sim::herd_births`, table d'observation jamais vidée (~2 Mo et ~3 500
  blocs par jour) ; retirée ; blocs de 257-512 octets 80 Mo → 10 Mo au jour 120, RSS 803 → 735 Mo,
  trajectoire identique au bit sur 100 jours. Avant : 6 runs sur 8 arrêtées au plafond de 2 500 Mo ;
  après : RSS en plateau à ~1,1 Go (témoin d'avant le champ : 1 090-1 100 Mo).
- **Acquis négatifs** :
  - **B2 (la flore qui se souvient) et B3 (la faim progressive) : aucun écart démontré pour le cerf en
    forêt**. Herbe : la repousse compense à broutage modéré ; rameaux : production peu touchée ; seule
    mémoire forte et chiffrée, le lichen (r ≈ 0,1 /an, K ≈ 7 000 kg/ha). B3 : le taux d'ingestion
    sourcé est celui d'une parcelle, pas d'une maille de 4 km² ; pour le cerf, la marche « ration
    entière puis rien » est proche du type II à cette échelle. Aucun code.
  - **Lectures corrigées de B1b** (contre-lecture) : **pas de cohorte perdue** dans les boîtes à saison
    (têtes après la 1ʳᵉ impulsion à ±5 %) ; le déficit à l'an 4 vient de **la phase** (B1 : 4
    impulsions dans l'horizon, B1b : 3) ; à phase égale, B1b est **plus haut de 5 à 20 %** parce que les
    fusions de B1 privaient de saison (reverdissements refusés), pas par la photopériode ; « l'hiver
    affame forêt 1337 » était faux (c ≈ 0,94 sur la boîte entière) ; le flux manquant de forêt 1337
    est `dissolved` (96-162 têtes par an), le bilan ferme.
- **Limites écrites** : mailles dormantes sans loups ; renne dormant immobile ; cervidés des tropiques
  calés sur le solstice ; rut à la même date à toutes les latitudes d'un hémisphère ; état initial sans
  gestation ni structure d'âge (DEP) ; gibier mesuré autour du point de départ, pas du camp ; une seule
  bande, 5 ans ; mortalité des subadultes = adultes (choix).
- **Rouges connus** à la clôture : `la_chasse_nourrit…`, `les_curieux…` (suite complète à `c2ef91b` :
  323 verts, 2 rouges).

## CAP 3.3 — les prédateurs (clos le 2026-11-08 ; `chantiers/CAP.md`, `GRP.md`, `VEN.md`)
Grande scène boîte (1 024 km²), sans humains, départ j135, Pi ; `main` à `38d8ca3` (+ VEN-3a/3b).
- **Une rencontre, une attaque** (b79e719) : le succès est un taux par rencontre (8-33 % mesuré).
- **Groupes de taille réelle** (GRP-1b, `edaa54a`) : 2,7-3,3 têtes nées de la scission ∝ n² et de la
  fusion horaire à 200 m (réel d'été 2,7) ; rencontres des meutes ×14-40. **GRP-1c** (`0473a2d`) :
  une bête vit ou meurt entière (fuite de 1-3 % du stock supprimée).
- **Le vent** (VEN-2, `38d8ca3`) : odorat au vent (cône 45°, insensible à ±15°), vue bornée à 200 m
  sous le couvert. Rencontres fraîches ×7-23 ; la borne seule ×3-5,5, l'odorat le reste.
- **Clôture** (4-5 ans, forêt 4 seeds + taïga 2, témoins sans loups forêt 42 et 1337) : loups
  vivants 6/6 ; 14-20 cerfs par loup et par an (réel ~18) ; gibier à 82-84 % du témoin à l'an 4 ;
  densité de loups 0,02-0,06 /km² (0,076 sur forêt 42 à l'an 4).
- **Acquis négatif / limite** : pas d'équilibre en 5 ans — le gibier croît de 20-30 %/an avec ou
  sans loups ; les loups le retiennent sans le borner. En milieu ouvert (steppe, toundra), le vent ne
  change rien et la proie voit toujours la première (décision : tel quel, 2026-11-07).
- **VEN-3b** (`4fb201c`) : le chasseur humain borné par le couvert ; viande chassée en forêt
  1,3 → 0,23-0,25 kg/pers/j (réel boréal 0,40) ; milieu ouvert 2,0-2,4 kg (réel 0,7, chantier VIA).

## Gibier né dans l'eau (2026-11-19, question de l'utilisateur sur une capture du serveur)
Mesuré (`fauna::gibier_dans_l_eau::compte`, `scenario::reference` seed 42 tempéré — la scène du serveur —, 60 jours) :
**1 171 groupes nés sur l'eau** (élévation ≤ 0), aucun entré en marchant ; 176 encore dans l'eau au jour 60 (`try_move`
refuse l'eau : ils n'en sortent plus). Seed 7 tempéré et 42 froid : 0 (pas de côte à portée). Cause : **la scission
d'un troupeau** posait la fille à 201 m dans une direction tirée, sans regarder la terre (`73cd763` : on tourne de 45° en
45°, sinon auprès de la mère) ; après correction, 0. Corrigé aussi, sans effet mesuré ici : le réveil d'une maille
gardait le dernier tirage même dans l'eau (`d5bd8df`). **Voisins non corrigés** (même défaut par construction, non
observés) : `Sim::spawn_heads` (groupes posés à 50 m autour du site) et la dispersion des loups (16-40 km, sans regarder
la terre). Effet sur les effectifs : des filles mouraient en mer (biomasse nulle) ; non mesuré sur les bancs.
