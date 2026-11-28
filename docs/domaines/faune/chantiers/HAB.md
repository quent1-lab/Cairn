# HAB — ce que vaut un habitat médiocre

Ouvert le 2026-11-10 (décision de l'utilisateur), depuis HIV-1b (`HIV.md`, débat, second tour, point 3).
**Porte de la règle 11 à passer** (type B) avant tout code.

## Lecture

Lu dans `crates/sim/src/fauna.rs` : `Species::habitat_factor` multiplie la part de ration trouvée par 1
dans le biome préféré de l'espèce, 0,6 hors de lui là où pousse de l'herbe, 0,35 ailleurs. Le facteur
entre aussi dans la demande et dans le champ par maille, et c'est lui qui cantonne chaque espèce à sa
niche.

Défaut nommé : **modèle, faux par construction** (règle 10) :
- c'est une valeur posée, ni sourcée ni issue de l'usage ;
- c'est une marche au changement de biome (1 ou 0,6) ;
- il retire de l'apport alors que le fourrage reste sur la maille.

Seule source trouvée (`SOURCES.md`, « Entretien du cerf adulte et habitat médiocre »), chez le chevreuil :
en forêt, l'énergie du contenu du rumen vaut 0,87 de celle du milieu agricole, et l'animal compense en
mangeant plus. Le coût d'un milieu médiocre se lit dans la masse et la gestation (biches de lande), pas
dans un apport à 0,6. Le classement de la prairie en « médiocre » pour un brouteur mixte comme l'élaphe
est lui-même à sourcer.

Ce que HIV-1b semblait montrer (au coin (a 0,50 ; m 0,71), le facteur 0,6 freinerait la recharge et ferait
l'usure du cerf) est **réfuté par l'observation par troupeau** (`HIV.md`, 2026-11-10) : les cerfs maigres sont
dans leur habitat 98-99 % du temps, et leur satiété de 0,6-0,7 vient de la part de leur maille. **HAB n'a
donc plus de symptôme mesuré** : il ne reste que le défaut par construction (valeur posée sans source).

## Piste (à passer par la porte)

Remplacer le facteur par la **qualité du fourrage par biome** (énergie par kilo) dans le champ par
maille, avec une ingestion compensatrice bornée par le rumen (capacité, constante physiologique).
Entrées à sourcer en fourchette : la qualité du fourrage par biome pour le cerf, et la capacité du rumen.
Sans elles, la porte ne passe pas.

## Suspendu sans code (2026-11-10, décision de l'utilisateur)

Aucun symptôme mesuré : les cerfs passent 0 à 2 % de leur temps hors habitat. Le rôle réel du facteur est de
décider où vit chaque espèce, ce qui comptera quand les humains chasseront selon les milieux. **À rouvrir**
si une mesure montre une espèce absente d'un milieu où elle devrait vivre, ou présente là où elle ne
devrait pas.

## Rouvert (2026-11-26, `docs/CADRAGE.md` §36)

La condition de réouverture est remplie par LOU (a) (`LOU.md`, « mesuré » et « contre-lecture ») : dans une boîte
forêt + prairie sans prédateurs, l'espèce qui perd décline dans son propre habitat sur 4/4 seeds ; hors habitat, le
facteur 0,6 est **au-dessus** de l'entretien (`HERD_UPKEEP` = 120/205 ≈ 0,585), si bien qu'un troupeau à pleine
ration hors de son biome se maintient (contre le commentaire de `habitat_factor`) ; le gibier pâture vers une sonde
tirée au hasard, sans regarder le biome.

**Vision de l'utilisateur** : ce qui sépare les espèces est leur **régime** (ce que chacune mange), sourcé ; le biome
n'agit qu'à travers ce qu'il fait pousser.

**Étapes** :
1. **Sources** (sourceur) : part de l'herbe et des feuilles et rameaux dans le régime du cerf élaphe selon le milieu,
   de l'aurochs (isotopes, bétail ensauvagé), du renne et de la gazelle ; recouvrement des régimes cerf / bovin ;
   ce que chaque biome fait pousser de chaque fourrage.
2. **Mesurer ce qui se passe** : relevé par espèce et par biome dans `cap_nature` (têtes, demande, temps hors
   habitat) ; mailles à cheval sur deux biomes ; composition du disque de la boîte (contre-lecture, points 2-4) ;
   test d'un troupeau d'aurochs seul en forêt à pleine ration.
3. **La porte B** (règle 11) sur le mécanisme, puis la forme à poser à l'utilisateur : elle touche au stock de
   fourrage, un seul par maille (CADRAGE §35.3).

## Étape 2 — où vivent les deux espèces (relevé, prédictions écrites avant, 2026-11-26)

**Code** (`d0c7fef`, observation seule) : `cap_nature` écrit `deer_off`, `aurochs_off` (têtes sur une tuile hors de
l'habitat de leur espèce) et `deer_mix`, `aurochs_mix` (têtes dans une maille **mixte** : l'habitat du cerf et celui
de l'aurochs y couvrent chacun au moins 8 tuiles sur 64), et imprime la composition de la scène (mailles du disque,
biome de leur centre, mailles mixtes).
**Banc** : `cap_nature <seed> foret+prairie 12 … 16 boite sansloups`, seeds 42, 7, 1337, 2024, Pi (≈ 45 min) ;
le déclin de l'espèce qui perd commence vers les ans 8-10. Deux compteurs (règle 5) : les têtes doivent être
identiques à celles des bras sans prédateurs de LOU (a) (`out/lou/sans_*.csv`).

**Prédictions** (aux ans 8-12, médianes) :
- **H1, l'habitat non gardé** (contre-lecture, point 2) : au moins 20 % des têtes d'aurochs hors de leur habitat
  sur 4/4 seeds ; au plus 5 % des cerfs. Réfutée si moins de 10 % des aurochs sont hors habitat sur 2 seeds.
- **H2, la maille met en commun** (point 3) : au moins la moitié des têtes de l'espèce qui perd vit dans une maille
  mixte. Réfutée sous un quart sur 2 seeds.
- Les deux peuvent tenir ensemble ; si aucune ne tient, l'exclusion vient d'ailleurs (part commune hors des mailles
  mixtes, démographie), à relire dans le code.

## Étape 2 — mesuré (Pi, `d0c7fef`, 2026-11-27 vers 0 h 30, heure de Paris ; `out/hab/sans_*.csv`, `out/hab/hab2.py`)

Régime : boîte mixte de 1 024 km² (256 mailles), sans prédateurs ni humains, j135, 12 ans, 4 seeds. Têtes identiques
au relevé près à celles des bras sans prédateurs de LOU (a) (864 relevés sur 864, 4 seeds : le relevé ne touche
rien). Composition (centres de maille) : forêt 185 / prairie 71 (42), 120 / 81 et 55 de côte (1337), 67 / 189 (7),
65 / 191 (2024) ; **mailles mixtes : 14 à 18 sur 256**.

Part des têtes **hors de l'habitat de leur espèce** (biome de la tuile du troupeau), et dans une maille mixte :

| seed | cerfs hors habitat, an 1 → 5 → 8 → 12 | aurochs hors habitat, an 1 → 5 → 8 → 12 | en maille mixte (cerfs / aurochs) | charge an 12 |
|---|---|---|---|---|
| 42 | 6 → 21 → 25 → 34 % | 14 → 40 → 53 → 21 % | 5-7 / 9-11 % | 1,03 |
| 1337 | 10 → 30 → 35 → 40 % | 15 → 41 → 50 → 24 % | 8-9 / 10-12 % | 1,14 |
| 7 | 16 → 48 → 59 → 70 % | 7 → 19 → 22 → 11 % | 7-12 / 5 % | 0,85 |
| 2024 | 21 → 49 → 59 → 70 % | 6 → 18 → 22 → 12 % | 6-12 / 4-5 % | 0,88 |

**Prédictions.**
- **H1** (aurochs hors habitat ≥ 20 % sur 4/4, cerfs ≤ 5 %) : **réfutée pour les cerfs** (34-70 % hors de la forêt à
  l'an 12) ; pour les aurochs, 21-53 % sur 42 et 1337, 11-22 % sur 7 et 2024 (sous le seuil de réfutation nulle part).
  Ce ne sont pas les aurochs seuls qui ne gardent pas leur habitat : **les deux espèces se répandent sur les deux
  biomes**, et la part hors habitat de celle qui croît le plus vite monte sans cesse.
- **H2** (la moitié de l'espèce perdante en maille mixte) : **réfutée** (4-12 % ; les mailles mixtes sont 6 % de
  la boîte).

**Lecture** *(retirée le 2026-11-27 : le facteur s'annule en pénurie dans une maille à une espèce, contre-lecture, points 1, 3, 5)* : chaque espèce déborde dans le biome de l'autre, où sa satiété vaut 0,6 × la part de sa maille. Tant
que le fourrage abonde (charge < 0,6), 0,6 suffit à l'entretien (0,585) ; quand la charge approche 1, la part de la
maille baisse et seule l'espèce chez elle (facteur 1) tient : l'espèce la plus nombreuse dans le biome majoritaire
de la boîte gagne, et ses têtes hors habitat mangent le fourrage de l'autre dans le biome minoritaire. Sur 7 et 2024,
70 % des cerfs sont en prairie à l'an 12, c'est-à-dire sur le fourrage des aurochs ; ils y meurent de faim d'abord.

**Deux compteurs en désaccord** (règle 5) : le compteur du modèle, `Herd::obs_off_habitat` (moyenne glissante de
90 jours), donne 0,1-0,8 % de temps hors habitat chez les cerfs (`highc_off`, presque tous les cerfs), contre 48-70 %
par le relevé au point. Ce n'est pas la carte : `worldgen.biome` (fourrage et habitat des mailles) et `world.ground`
(habitat d'un troupeau vivant) diffèrent sur 34 points sur 16 384 (seed 42, `2b9eed4`). Cause lue dans le code :
une fille née d'une scission part de `Herd::new` (compteur à 0) et `Herd::absorb` ne moyenne pas le compteur, alors
que les groupes de 2,7-3,3 têtes (GRP-1b, `edaa54a`, 2026-11-06) se scindent et fusionnent sans cesse : le
compteur, ajouté le 2026-11-10 (`d3ed55f`), n'a jamais le temps de monter. Vérifié (Pi, seed 7, 2 ans) : au point, 15,5 % puis 25 % des cerfs
hors habitat sur les deux cartes ; compteur d'avant 0,6 % puis 0,9 %. **Conséquence** : la suspension de HAB du 2026-11-10 (« les cerfs maigres sont
dans leur habitat 98-99 % du temps ») reposait sur ce compteur.

**Correction du compteur** (`eb0fcd0`, observation seule) : `Herd::absorb` moyenne `obs_off_habitat` et `obs_bare`
à proportion des têtes, la fille d'une scission garde ceux de sa mère. Test `la_fusion_garde_le_temps_hors_habitat_des_deux_groupes`
vu échouer avant (0 au lieu de 0,75). Même run (seed 7, 2 ans) : têtes identiques au relevé près ; le compteur donne
10 % puis 23 % hors habitat, contre 15,5 % et 25 % au point (une moyenne glissante de 90 jours suit avec retard une
part qui monte). Rejeu T0 : humains, société, terre et effectifs identiques sur 9/9, empreintes faune et domaine
changées (les champs sont dans la forme `Debug` des troupeaux, jamais relus) : **T0 refigé à `eb0fcd0`**.

## Étape 2 — contre-lecture (contradicteur, 2026-11-27, premier tour)
1. **Le facteur s'annule en pénurie dans une maille à une espèce** : demande `ration × f` (`fauna.rs` l. 2056), part
   `mangé / voulu` (l. 547), satiété `part × f` (l. 2303) ; en pénurie, satiété = stock ÷ (têtes × ration), sans f.
   Le facteur ne joue qu'**en abondance** (satiété plafonnée à 0,6) et **dans une maille partagée** (part commune :
   l'espèce chez elle reçoit 1/0,6 = 1,67 fois plus par tête). — **Retenu, vérifié dans le code** : ma lecture
   (« quand la charge approche 1, seule l'espèce chez elle tient ») inversait le régime où le facteur agit. Le
   mécanisme candidat devient le **partage** de la maille.
2. **H2 est mal posée** : ce qui met en commun, c'est une maille où les deux espèces mangent, pas une maille aux
   tuiles mixtes. — **Retenu** : relever la part des têtes dans une maille où l'autre espèce a de la demande.
3. **Les cerfs se répartissent comme la surface** (70 % hors forêt pour 74-75 % de prairie ; 34-40 % pour 28-32 %) ;
   sur 7 et 2024 ils fondent plus vite dans leur forêt qu'en prairie, contre « ils y meurent de faim d'abord ». —
   **Retenu** : la phrase est retirée ; relever la satiété par espèce et par biome.
4. **La démographie n'est pas exclue** (même entretien ; le cerf croît plus vite, dépasse puis s'effondre). —
   **Retenu** : boîtes d'un seul biome (prairie, puis forêt) avec les deux espèces, 4 seeds, 12 ans. Si la même
   espèce gagne dans les deux, c'est la démographie ; si c'est l'espèce chez elle, c'est le facteur.
5. **`sq_load` est sur le carré** et l'exclusion a lieu à 0,85-0,88. — **Retenu** : la phrase « charge < 0,6 » est
   retirée avec la lecture du point 1.
6. **« Suffit à l'entretien » ne veut pas dire « fait vivre »** (réserves qui ne montent pas, lactation). —
   **Retenu** : la satiété par biome le dira en partie ; naissances par biome plus tard.
7. **La correction du compteur rouvre aussi HIV-1b** (« la satiété de 0,6-0,7 vient de la part de leur maille »). —
   **Retenu** : à noter dans `HIV.md` ; relevé au point des cerfs maigres à refaire.
8. **Pièges de la direction** : (a) des parts fixes de régime font une porte tout ou rien ; le régime est une
   **sortie** (l'habitat le fait varier plus que la saison) ; (b) HER : un seul stock par maille (§35.3), les rameaux
   n'ont pas de perte sourcée ; (c) écrire avant que la coexistence doit tenir sur 4/4 seeds, boîte échangée
   comprise ; le recouvrement réel bovins / cervidés peut approcher 90 % (Putman, daim) ; (d) le champ agrégé, le
   bétail ancré, les défrichements. — **Retenu** : la forme se pose à l'utilisateur avec ces pièges ; la forme
   appuyée par la seule source (chevreuil : 0,87 d'énergie, l'animal compense) est une **valeur par type de fourrage
   selon l'espèce, avec une compensation bornée par la panse**, le régime étant une sortie.

**Axe retenu, un changement, une chose** : avant toute forme nouvelle, savoir si l'exclusion tient au facteur dans
les mailles partagées ou à la démographie (point 4).

## Étape 2b — un seul biome, deux espèces (banc et prédictions écrits avant, 2026-11-27)

**Banc** : `cap_nature <seed> {prairie,foret} 12 … 16 boite sansloups deux` : une boîte d'un seul biome (≥ 75 % des
centres de maille), cerfs et aurochs posés en alternance d'un site à l'autre (25 têtes tous les 1,5 km), sans
prédateurs, 12 ans, seeds 42, 7, 1337, 2024, Pi. Nouvelles colonnes : satiété par espèce chez elle et hors de chez
elle, têtes de chaque espèce dans une maille où l'autre a des têtes (`*_shared`).

**Prédictions** (lecture du point 1 : dans une maille partagée, l'espèce chez elle reçoit 1,67 fois plus par tête) :
- **P1** : en prairie, les aurochs l'emportent sur 4/4 seeds (cerfs < 25 % des têtes à l'an 12 et en baisse aux ans
  10-12) ; en forêt, les cerfs l'emportent sur 4/4. Réfutée si la même espèce gagne dans les deux biomes sur 2 seeds
  ou plus (la démographie domine).
- **P2** : plus de 80 % des têtes de chaque espèce vivent dans une maille partagée aux ans 8-12.
- **P3** : satiété de l'espèce hors de chez elle ≈ 0,6 × celle de l'espèce chez elle (rapport 0,5-0,7).

## Étape 2b — mesuré (Pi, `c8c8e07`, fini le 2026-11-27 à 4 h 38, heure de Paris ; `out/hab2b/`, `hab2b.py`)

Régime : boîte d'un seul biome (prairie : 75-100 % de prairie ou steppe ; forêt : 76-95 % de forêt), cerfs et
aurochs posés à parts égales, sans prédateurs, 12 ans, 4 seeds. Tests de `cairn-sim` : 384 verts, 0 rouge
(`eb0fcd0`, mode debug).

| boîte | seed | part des cerfs an 1 → 4 → 8 → 10 → 12 | satiété ans 8-12, cerfs chez eux / hors | aurochs chez eux / hors | charge ans 8-12 |
|---|---|---|---|---|---|
| prairie | 42 | 50 → 60 → 70 → 77 → 83 % | 1,00 / 0,71 | 1,00 / 0,63 | 0,65 |
| prairie | 7 | 50 → 60 → 69 → 74 → 77 % | — / 0,69 | 1,00 / — | 0,64 |
| prairie | 1337 | 50 → 60 → 70 → 75 → 82 % | 0,87 / 0,71 | 1,00 / 0,50 | 0,69 |
| prairie | 2024 | 50 → 60 → 69 → 74 → 78 % | — / 0,70 | 1,00 / — | 0,59 |
| forêt | 42 | 50 → 61 → 72 → 100 → 100 % | 1,00 / 0,57 | — / 0,60 | 1,12 |
| forêt | 7 | 50 → 61 → 72 → 89 → 95 % | 1,00 / 0,70 | 1,00 / 0,62 | 0,81 |
| forêt | 1337 | 50 → 61 → 72 → 98 → 100 % | 0,99 / 0,54 | — / 0,60 | 1,20 |
| forêt | 2024 | 50 → 61 → 72 → 90 → 95 % | 1,00 / 0,80 | 1,00 / 0,62 | 0,83 |

**Prédictions.**
- **P1** (l'espèce chez elle l'emporte dans les deux biomes) : **réfutée en prairie sur 4/4** : les cerfs, hors de
  leur habitat (satiété 0,69-0,71), y croissent plus vite que les aurochs chez eux (satiété 1,00) et font 77-83 % des
  têtes à l'an 12. En forêt, les cerfs l'emportent (95-100 %). La même espèce mène dans les deux biomes : jusqu'à
  l'an 12, **la démographie domine**. Réserve : la prairie n'est pas saturée (charge 0,59-0,69) ; en forêt, les
  aurochs s'effondrent quand la charge atteint ≈ 1 (ans 8-10).
- **P2** (plus de 80 % des têtes en maille partagée) : tenue pour l'espèce minoritaire (99-100 %) ; les cerfs
  majoritaires de la forêt en sont à 16-80 %.
- **P3** (satiété hors habitat ≈ 0,5-0,7 de celle de chez soi) : **tenue** (cerfs 0,54-0,71, aurochs 0,50-0,63).

**Lecture** : hors de son habitat, une bête trouve 0,6-0,7 de sa ration, au-dessus de l'entretien (0,585) : en
abondance, cela ne lui coûte rien, et le cerf (0,45 jeune par adulte et par an) distance l'aurochs (0,23) partout.
Quand la maille sature, l'arithmétique s'inverse : une bête hors habitat ne s'entretient que si la part commune
reste au-dessus de 0,585 / 0,6 ≈ 0,975, une bête chez elle tient jusqu'à 0,585. Deux défauts, donc, tous deux par
construction : (1) **hors habitat ne coûte rien tant qu'il y a à manger** ; (2) **le troupeau pâture sans regarder
le biome**, si bien que l'habitat minoritaire d'une boîte mixte peut se vider dans le biome majoritaire (source et
puits), ce qui expliquerait le déclin « chez eux » des cerfs de 7 et 2024 (contre-lecture, point 3).

## Étape 2c — à saturation, et la source qui se vide (banc et prédictions écrits avant, 2026-11-27)

**Banc** (`c8c8e07`, Pi, 8 runs, ≈ 5-6 h) : `cap_nature <seed> prairie 30 … 16 boite sansloups deux` et
`cap_nature <seed> foret+prairie 30 … 16 boite sansloups`, seeds 42, 7, 1337, 2024.

**Prédictions** :
- **Q1** (prairie seule, 30 ans) : après la saturation (charge → 1), les cerfs hors habitat s'effondrent et les
  aurochs restent, sur 4/4 : cerfs sous 20 % des têtes à l'an 30. Réfutée si les cerfs dépassent 50 % à l'an 30 sur
  2 seeds ou plus.
- **Q2** (boîte mixte, l'espèce qui perd, ans 15-30) : sa satiété **chez elle** reste ≥ 0,9 pendant qu'elle décline,
  et sa satiété hors de chez elle passe sous 0,585 : l'habitat minoritaire est une source qui se vide dans un puits.
  Réfutée si sa satiété chez elle tombe sous 0,7 pendant le déclin (elle a faim chez elle : c'est la concurrence de
  l'autre espèce dans son propre biome).

## Étape 2c — mesuré, prairie seule (Pi, `c8c8e07`, 2026-11-27 ; `out/hab2c/prairie_*.csv`)

Têtes par km² de boîte, cerfs / aurochs (part des cerfs) :

| seed | an 10 | an 15 | an 20 | an 25 | an 30 |
|---|---|---|---|---|---|
| 42 | 46,9 / 13,7 (77 %) | 121 / 17,5 (87 %) | 45,9 / 24,0 (66 %) | 20,2 / 33,3 (38 %) | 6,4 / 37,4 (15 %) |
| 7 | 44,6 / 15,8 (74 %) | 43,6 / 28,0 (61 %) | 0 / 42,3 | 0 / 44,6 | 0 / 41,8 |
| 1337 | 46,7 / 15,3 (75 %) | 130 / 18,9 (87 %) | 56,5 / 27,2 (67 %) | 20,2 / 37,9 (35 %) | 6,4 / 49,2 (12 %) |
| 2024 | 44,6 / 15,8 (74 %) | 51,1 / 28,7 (64 %) | 0 / 48,3 | 0 / 43,9 | 0 / 48,0 |

**Q1 tenue sur 4/4** (cerfs à 0-15 % des têtes à l'an 30) : les cerfs hors habitat montent jusqu'à la saturation
(121-130 /km² à l'an 15 sur 42 et 1337), puis s'effondrent ; les aurochs restent seuls, à 37-49 /km² (satiété 0,85-1,00,
charge 0,99-1,19). Le facteur n'agit qu'une fois la prairie saturée, comme le dit la contre-lecture (point 1) : avant,
la démographie mène ; après, l'arithmétique du partage. Les 37-49 aurochs /km² d'une prairie pleine sont l'ordre
de grandeur du champ (25-61 /km², `LOU.md`) : ce que tient la nourriture seule.

## Étape 2c — mesuré, boîte mixte (Pi, `c8c8e07`, fini le 2026-11-27 vers 12 h 30, heure de Paris ; `out/hab2c/foret+prairie_*.csv`)

L'espèce qui perd (aurochs sur 42 et 1337, cerfs sur 7 et 2024), têtes et satiété médiane :

| seed | têtes an 12 → 20 → 30 | hors habitat an 12 → 30 | satiété chez elle, ans 12-30 | satiété hors de chez elle, ans 12-30 |
|---|---|---|---|---|
| 42 (aurochs) | 4 146 → 2 972 → 2 420 | 21 → 18 % | 1,00 | 0,38-0,55 |
| 1337 (aurochs) | 5 712 → 4 283 → 3 586 | 24 → 16 % | 0,99-1,00 | 0,20-0,34 |
| 7 (cerfs) | 37 920 → 10 094 → 2 417 | 70 → 23 % | 1,00 | 0,61-0,69 |
| 2024 (cerfs) | 41 600 → 17 053 → 3 582 | 70 → 21 % | 0,94-1,00 | 0,61-0,70 |

**Q2.** Première moitié **tenue sur 4/4** : l'espèce qui perd est bien nourrie chez elle (satiété 0,94-1,00) pendant
tout son déclin ; elle n'a pas faim dans son propre biome. Seconde moitié **tenue pour les aurochs** (0,20-0,55 hors
de chez eux, sous l'entretien) et **réfutée pour les cerfs** (0,61-0,70 hors de chez eux, juste au-dessus de 0,585).
Les cerfs de 7 et 2024 déclinent **chez eux** (≈ 12 500 têtes en forêt à l'an 12, ≈ 2 800 à l'an 30) sans avoir faim
ni chez eux ni ailleurs : ce qui les fait reculer n'est pas la faim du moment. Restent, non départagés : le départ
des jeunes vers la prairie (une source qui se vide), une reproduction faible à une satiété d'entretien (réserves
qui ne remontent pas, conceptions selon la condition), l'hiver. Le relevé qui tranche : naissances, morts et passages
d'un biome à l'autre, par espèce (contre-lecture, points 3 et 6).

**Ce que HAB sait** (2026-11-27) : la coexistence manque par construction. (1) Hors de son habitat, une bête trouve
0,6 de sa ration, au-dessus de son entretien : tant qu'il y a à manger, cela ne lui coûte rien, et le cerf, qui fait
deux fois plus de jeunes, envahit tout (prairie seule : 121-130 cerfs /km² à l'an 15). (2) Le troupeau pâture vers une
sonde tirée au hasard : il ne choisit pas son habitat, et l'espèce minoritaire se répand chez l'autre. (3) À
saturation, la part commune d'une maille favorise l'espèce chez elle (1/0,6) : dans une prairie pleine, l'aurochs
gagne, à 37-49 têtes /km², ce que tient la nourriture seule.

## Questions à l'utilisateur (2026-11-27)
1. **La forme.** Ce qui manque est double : un coût réel à manger hors de son milieu (votre vision : le régime), et un
   troupeau qui choisit où il mange. Ordre proposé, un changement à la fois :
   - **(a) d'abord le choix de la pâture** : le troupeau évalue ses sondes selon ce qu'il peut y manger (au lieu d'en
     tirer une au hasard), avec le facteur actuel ; petit, réversible, et c'est un comportement réel (les ongulés
     choisissent leur habitat). Le banc dira si la coexistence apparaît par cela seul ;
   - **(b) ensuite le régime** : chaque fourrage (herbe, feuilles et rameaux) vaut une énergie par kilo selon
     l'espèce, avec une ingestion compensatrice bornée par la panse (la seule forme qu'appuie une source, le
     chevreuil) ; le régime devient une sortie, comparée aux parts de terrain. Cela demande des stocks par type de
     fourrage dans chaque maille, donc de revenir sur « un seul stock par maille » (CADRAGE §35.3), et les sources
     R1-R4 (`../A-CHERCHER.md`).
2. **Le critère.** Écrit avant tout code : cerfs et aurochs coexistent sur 4/4 seeds dans la boîte mixte, et dans la
   boîte aux espèces échangées, à 30 ans, sans prédateurs ; chacun majoritaire dans son biome.

## Décisions de l'utilisateur (2026-11-27, `docs/CADRAGE.md` §37)
1. **La pâture d'abord** (a), puis le régime (b).
2. **Stocks par type de fourrage** pour (b) (§35.3 revue).
3. **Critère** : coexistence dans la boîte mixte et la boîte échangée, 4/4 seeds, 30 ans, sans prédateurs, chacun
   majoritaire dans son biome.

## HAB (a) — le troupeau choisit sa pâture (code, banc et prédictions écrits avant, 2026-11-27)

**Porte B** (règle 11) : le choix de l'habitat par les ongulés est réel et sourcé qualitativement (`SOURCES.md`,
« Choix de l'habitat des ongulés » : cerf en forêt le jour, en milieu ouvert la nuit ; bovins vers le milieu
ouvert ; aucune part chiffrée) ; son absence se lit dans le code (sonde tirée au hasard). Aucune constante nouvelle :
le troupeau compare ce que vaut chaque sonde avec le facteur d'habitat existant. Le chiffre de terrain manque pour
valider en grandeur ; le critère est celui du CADRAGE §37.3.

**Code** : `wild_pasture` — parmi les neuf sondes (à 40 m), le troupeau sauvage ne garde que celles où son facteur
d'habitat est le plus haut, et le tirage choisit parmi elles ; quand toutes se valent (loin de tout bord), le tirage
choisit exactement comme avant. Test `au_bord_de_son_habitat_le_troupeau_pature_chez_lui` (au bord, 9 tirages sur 9
chez lui ; loin du bord, la même sonde qu'avant), à voir échouer avant.

**Banc** : `cap_nature <seed> foret+prairie 30 … 16 boite sansloups` et `… sansloups echange` (chaque site reçoit
l'espèce de l'autre biome), seeds 42, 7, 1337, 2024 ; témoin : 2c (`c8c8e07`) pour la boîte mixte, et la boîte
échangée au même code sans (a).

**Prédictions** : les sondes ne voient qu'à 40 m et le domaine vital d'un troupeau est posé là où il naît ; le choix
n'agit qu'au bord.
- **A1** : la part des têtes hors habitat baisse d'au moins un tiers à l'an 12 sur 4/4 seeds (2c : cerfs 21-70 %,
  aurochs 11-53 %).
- **A2** : le critère (§37.3 : coexistence, chacun majoritaire dans son biome, boîte mixte et échangée, 4/4) n'est
  **pas** atteint par (a) seul : au plus 1 seed sur 4 dans chaque boîte. Réfutée si 3/4 ou plus.

## HAB (a) — mesuré (Pi, `51f2259` contre le témoin `9e21bff` et 2c `c8c8e07`, fini le 2026-11-28 à 5 h 28, heure de Paris ; `out/haba/`, `out/haba/haba.py`)

Régime : boîte mixte forêt + prairie de 1 024 km², sans prédateurs ni humains, j135, 30 ans, 4 seeds ; boîte
mixte (placement par biome) et boîte **échangée** (chaque site reçoit l'espèce de l'autre biome). Coût : +2 à +8 %
de durée par run (9 sondes lues au lieu d'une). Tests : 385 verts. Rejeu T0 : diffère dès le jour 1 sur 9/9
(comportement changé, attendu) ; **T0 refigé à `51f2259`** (précédent : `out/j0/t0_avant_hab_a/`).

Têtes à l'an 30 par biome, cerfs / aurochs (forêt | prairie), et critère §37.3 (chacun majoritaire chez lui) :

| boîte | seed | sans (a) | avec (a) |
|---|---|---|---|
| mixte | 42 | 62 722 / 431 \| 39 118 / 1 989 ✗ | 43 697 / 1 900 \| **10 064 / 8 444 ✗** |
| mixte | 1337 | 51 238 / 574 \| 45 867 / 3 012 ✗ | 35 146 / 2 170 \| **12 692 / 10 666 ✗** |
| mixte | 7 | 1 869 / 5 620 \| 548 / 30 782 ✗ | 7 674 / 3 282 \| 1 139 / 32 443 ✓ |
| mixte | 2024 | 2 838 / 5 288 \| 744 / 33 074 ✗ | 7 630 / 3 444 \| 1 410 / 34 905 ✓ |
| échangée | 42 | 60 992 / 638 \| 38 178 / 2 739 ✗ | 52 964 / 2 823 \| 6 234 / 10 344 ✓ |
| échangée | 1337 | 50 270 / 760 \| 44 952 / 3 442 ✗ | 36 656 / 2 640 \| 9 259 / 11 694 ✓ |
| échangée | 7 | 18 310 / 1 878 \| 50 221 / 16 308 ✗ | 9 662 / 3 172 \| 2 144 / 32 062 ✓ |
| échangée | 2024 | 15 016 / 1 804 \| 43 950 / 18 832 ✗ | 12 193 / 2 958 \| 2 963 / 34 565 ✓ |

Sur 42 et 1337 (boîte mixte), les cerfs reculent en prairie (16 240 → 10 064 et 18 378 → 12 692 des ans 20 à 30) et
les aurochs y montent (7 396 → 8 444 ; 8 892 → 10 666) : le croisement n'a pas eu lieu à l'an 30.

**Prédictions.**
- **A1** (la part hors habitat baisse d'au moins un tiers à l'an 12, 4/4) : **tenue pour les aurochs** (−36 à
  −64 %, 8/8 runs), **pas pour les cerfs** (mixte −17 à −32 % ; échangée −38 et −32 % sur 42 et 1337, −6 et −9 % sur
  7 et 2024, là où la prairie fait les trois quarts de la boîte).
- **A2** (le critère atteint au plus sur 1 seed sur 4 par boîte) : **réfutée** : 2/4 dans la boîte mixte, 4/4 dans
  la boîte échangée (0/4 et 0/4 sans (a)). Choisir sa touffe à 40 m fait plus que prévu : la sélection répétée à
  chaque pas, au bord, suffit à trier les deux espèces en 30 ans.
- **Critère du CADRAGE §37.3** (4/4 dans les deux boîtes) : **non atteint** (6/8), en approche sur les deux seeds
  qui manquent.

**Ce que j'ai pu manquer** : 30 ans ne disent pas si la boîte mixte de 42 et 1337 croise ou s'arrête juste avant ;
le choix lit le facteur d'habitat, qui reste le défaut (1) (hors habitat ne coûte rien en abondance) : (a) trie les
espèces par le mouvement, sans donner de coût réel à vivre ailleurs ; les cerfs gardent 20-72 % de leurs têtes en
prairie à l'an 12, la sélection des cerfs reste faible là où la forêt est rare ; aucun prédateur ni humain.

**Suite** (CADRAGE §37.1) : (b) le régime par type de fourrage, qui donne un coût réel à manger ailleurs ; ses
sources restent minces (R1, brout, Pianka introuvables ; strate herbacée 743-940 kg/ha/an ; isotopes de l'aurochs).
