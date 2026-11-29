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

## HAB (b) — le régime par type de fourrage : lecture et forme proposée (2026-11-28)

**Lu dans le code** (`fauna.rs`, `field.rs`, `sim/champ.rs`) : un seul stock de fourrage par maille
(`Rangeland::stocks`, `Dormant::stock`), une production par biome (`accessible_forage_g_m2_yr`) ; la demande d'un
troupeau vaut `ration × habitat_factor` (biome de sa tuile en voie B, moyenne des seize échantillons en voie A) ; la
part trouvée est commune à toute la maille, et la satiété vaut `part × habitat_factor`. `wild_pasture` (HAB (a)) lit
le facteur sur le sol des sondes.

**Sources** (`SOURCES.md`, « Digestion de l'herbe et du brout selon l'espèce », 2026-11-28) : aucune valeur d'un bovin
et d'un cerf sur les deux fourrages. Qualitatif seulement : le mouton digère mieux l'herbe que le cerf, le cerf un peu
mieux la bruyère ; les bovins digèrent mieux un foin pauvre que le mouton ; la salive des cervidés neutralise mieux
les tanins ; le cerf mulet compense le brout en remplissant davantage sa panse ; l'ingestion des bovins est plafonnée
par l'encombrement sous ≈ 67 % de digestibilité. Les écarts de digestibilité entre espèces sur un même fourrage sont
faibles ; ce qui diffère le plus est l'ingestion (cerf ≈ 2 × mouton ; élaphe 67 contre sambar 36 g/kg^0,75 à
digestibilité égale).

**Porte B** (règle 11) : (1) le phénomène est réel et sourcé qualitativement (cerf : concentrés 50-75 % ; bovins : surtout
de l'herbe ; isotopes : partage cervidés / aurochs) ; son absence se lit dans le code (un seul stock). (2) **Les entrées
ne sont pas sourcées en fourchette** : ni la valeur de chaque fourrage selon l'espèce, ni la panse, ni la part d'herbe
de chaque biome. La porte ne passe pas sur (2) ; l'ouvrir est une dérogation, comme HER (CADRAGE §35).

**Ce que le mécanisme change, lu par construction** (avant tout banc) :
- **Le partage des ressources** : dans une maille mêlée, le cerf mange d'abord le brout, l'aurochs d'abord l'herbe ;
  aujourd'hui ils se disputent un seul stock, si bien qu'une maille ne garde qu'un vainqueur. Deux espèces limitées
  par deux ressources différentes, chacune meilleure sur la sienne : c'est la forme classique de la coexistence.
- **Le coût de manger ailleurs**, seul, à faible densité : la part de ses besoins couverte panse pleine, `P × a`
  (`a` la valeur du fourrage le moins adapté, `P` la panse en multiple de la ration). Au-dessus de l'entretien
  (0,585), une espèce seule sur le mauvais fourrage se maintient, comme avec le facteur 0,6 d'aujourd'hui.
- **À saturation**, la part commune est proportionnelle à la demande en kilos : si la panse ne plafonne pas
  (`P × a ≥ 1`), l'espèce moins adaptée demande plus de kilos et reçoit **la même énergie** que l'autre ; l'avantage
  de l'espèce adaptée n'existe que si `P × a < 1`.

**Forme proposée** (à décider avec l'utilisateur) :
1. Deux stocks par maille : **herbe** (graminées, laîches) et **brout** (dicotylédones : feuilles, rameaux, herbacées à
   larges feuilles ; le lichen y va faute d'un troisième stock). La production totale de chaque biome ne change pas
   (un changement, une chose) ; seule la part d'herbe se pose par biome.
2. Pour chaque espèce, son fourrage vaut 1 et l'autre `a` (énergie par kilo relative) ; ingestion jusqu'à `P` fois
   la ration ; le troupeau mange d'abord ce qui lui rapporte le plus, puis l'autre dans ce qui reste de sa panse ;
   chaque passe partage le stock au prorata des demandes ; satiété = énergie ingérée ÷ besoin. Le régime (kilos de
   chaque fourrage) est une sortie.
3. `habitat_factor` disparaît du calcul (et le 0,35 des déserts avec lui) ; `wild_pasture` lit ce que la sonde vaut
   pour l'espèce : `part d'herbe × valeur de l'herbe + part de brout × valeur du brout` du biome de la sonde.
4. Banc aux deux bouts de chaque fourchette posée, boîte mixte et échangée, 4 seeds, 30 ans, critère du CADRAGE §37.3.

## HAB (b) — décisions, code, banc et prédictions (écrits avant le code, 2026-11-28)

**Décisions de l'utilisateur** (CADRAGE §38) : ouvert malgré la porte B ; fourrage le moins adapté à 0,45-0,75 ; part
d'herbe de la forêt tempérée 0,2-0,5, les autres biomes à une valeur posée.

**Code** (un mécanisme : le régime ; tout ce qui lisait `habitat_factor` pour manger le quitte) :
- `Rangeland` : deux stocks par maille (`[herbe, brout]`), même loi de pousse et de perte (HER) pour les deux ; la
  production d'un biome se partage selon sa part d'herbe (`grass_share`) ; le total ne change pas.
- `share_forage` (une fonction pure, voie B et champ) : chaque espèce de la maille demande d'abord son meilleur
  fourrage, `ration` kilos, au prorata des demandes ; puis, pour ce qui manque d'énergie, l'autre fourrage, dans ce
  qui reste de sa panse (`PANSE` = 1,15 × la ration ; choix : le chevreuil compense un fourrage 0,87 fois moins riche,
  1/0,87 ≈ 1,15) ; satiété = énergie ÷ besoin.
- `wild_pasture` lit la valeur du mélange du biome de la sonde pour l'espèce (`part d'herbe × valeur + part de brout ×
  valeur`, 0 sans fourrage) ; l'ordre forêt / prairie de chaque espèce est celui de (a).
- `habitat_factor` ne reste qu'en observation (`obs_off_habitat`, mois du champ).
- Observation : kilos d'herbe et de brout mangés par espèce (`Rangeland::diet`), lus par `cap_nature`.
- Choix non sourcés en plus des décisions : forêt tropicale comme la forêt tempérée ; lichen dans le brout ; l'ordre
  strict (l'espèce dont c'est le fourrage se sert avant celle qui y vient en second, à chaque tick).

**Variantes** : **B** (valeur 0,45, forêt 0,2 : les régimes les plus séparés) et **H** (0,75 ; 0,5 : les moins
séparés). Les coins croisés (0,45 ; 0,5) et (0,75 ; 0,2) ne sont pas mesurés.

**Banc** : `cap_nature <seed> foret+prairie 30 … 16 boite sansloups [echange]`, seeds 42, 7, 1337, 2024, sur la Pi ;
témoin : HAB (a) (`51f2259`, tableau ci-dessus).

**Lu par construction** (à saturation, chaque maille d'un seul biome, l'espèce dont c'est le fourrage se servant
d'abord) : les têtes que nourrit un biome valent `part du fourrage ÷ ration`. Prairie : aurochs 0,85/12 ≈ 0,071,
cerfs (brout seul) 0,15/3 = 0,050, rapport cerfs/aurochs ≈ **0,7** aux deux bouts ; forêt : cerfs/aurochs ≈ (0,8/3) ÷
(0,2/12) = **16** (B), (0,5/3) ÷ (0,5/12) = **4** (H). La valeur `a` n'agit qu'hors saturation ; à saturation, l'ordre
strict donne le fourrage à son spécialiste.

**Prédictions** :
- **B1** (critère §37.3) : atteint sur **4/4 seeds dans les deux boîtes, aux deux bouts**. Réfutée si une seule run
  manque (16 runs).
- **B2** (prairie) : cerfs/aurochs à l'an 30 entre **0,4 et 1,0** sur les 16 runs. Réfutée au-dessus de 1,0 (le
  critère tombe) ou sous 0,2 (les cerfs ne vivraient pas du brout de la prairie).
- **B3** (forêt) : cerfs/aurochs à l'an 30 **≥ 8 en B**, **entre 2 et 8 en H**. Réfutée sous 1 ou si H ≥ B sur une
  seed.
- **B4** (le régime en sortie, ans 10-30, toute la boîte) : la part d'herbe des cerfs **sous 15 %** aux deux bouts,
  sous la fourchette de terrain (29-50 %, `SOURCES.md`) ; celle des aurochs **au-dessus de 90 %**. Ce serait la trace
  de l'ordre strict et de l'absence de saison dans la qualité du brout (Dumont 2005 : le cerf passe à l'herbe l'hiver).
  Réfutée si la part d'herbe des cerfs entre dans 29-50 %.
- **B5** (la nature hors boîte ne casse pas) : sur le banc `extinctions_champ` (domaine de référence, 4 seeds, froid et
  tempéré, 10 ans), aucune espèce présente dans le témoin ne disparaît en B ni en H.

**Seuil de décision** :
| B1 | B4 | Suite |
|---|---|---|
| tenue aux deux bouts | — | (b) reste ; valeur gardée à décider avec l'utilisateur (milieu ou un bout) ; T0 refigé |
| tenue à un bout | — | l'écart va à l'utilisateur avec les chiffres ; rien n'est gardé seul |
| réfutée aux deux bouts | — | lecture par maille et par mois avant toute décision |
| — | tenue (régime trop pur) | à l'utilisateur : la saison de la qualité du brout, ou un ordre moins strict, est un autre chantier |

**Correction de la lecture par construction, avant tout banc** (2026-11-28, vue en écrivant le test) : la préséance du
spécialiste ne vaut **que dans le tick**. La pousse arrive une fois par jour ; dès que son fourrage du jour manque, une
espèce se rabat sur l'autre (dans sa panse) et peut le vider pour les ticks suivants. Ce qui donne l'avantage au
spécialiste sur la journée est son rendement : tant qu'un fourrage dure, l'autre espèce n'en tire au plus que
`P × a` de ses besoins par tick (0,52 en B, 0,86 en H), lui 1. À l'équilibre (satiété du spécialiste ≈ l'entretien,
0,585), l'autre n'en tire que ≈ 0,585 × `P × a` (0,30 en B, 0,50 en H), sous l'entretien : il est exclu du fourrage où
il rend moins, aux deux bouts. Les rapports de têtes de B2 et B3 restent l'ordre attendu ; « l'ordre strict donne le
fourrage à son spécialiste » était faux. **B4 révisée** (avant le banc) : les cerfs se rabattent sur l'herbe chaque
jour où leur brout manque, et les aurochs sont rares en forêt : part d'herbe des cerfs **entre 5 et 40 %**, des aurochs
**au-dessus de 75 %** ; réfutée hors de ces fourchettes. La B4 d'origine (cerfs sous 15 %) reposait sur l'ordre strict.

## HAB (b) — pré-mortem (contradicteur, 2026-11-28, premier tour) et réponses
1. **B1 tout ou rien à l'an 30 sur une tendance qui va déjà dans le bon sens** (42 et 1337 convergeaient sous (a)). —
   **Retenu** : on juge aussi l'année du croisement et la pente de la part minoritaire des ans 20 à 30, seed par seed
   contre le témoin ; la boîte mixte de 42 et 1337 est prolongée à 45 ans pour le témoin (a), B et H (6 runs).
2. **B2 et B3 non recalculées après la correction du tick** ; en H, la coexistence dans une même maille est possible ;
   la fenêtre 2-8 de B3 (H) est déjà remplie par le témoin sur 7 et 2024. — **Retenu** : un intégrateur à une maille
   (`share_forage`, pousse du jour, démographie des troupeaux ; exemple `hab_maille`) donne B2 et B3 par variante avant
   le banc ; elles sont réécrites en écart au témoin, seed par seed.
3. **Équilibre stationnaire dans un régime saisonnier** (règle 1). — **Retenu** : l'intégrateur relève la satiété par
   mois et par espèce.
4. **`wild_pasture` est un second changement** (`biome_value` ignore la quantité ; le désert vaut 0,835 pour le cerf en
   B, la taïga passe devant la forêt en H). — **Retenu** : `wild_pasture` garde le facteur d'habitat dans (b) (un
   changement, une chose) ; une sonde qui lirait ce qu'elle porte (quantité et valeur) est un autre mécanisme, à cadrer
   avec l'utilisateur. Noté aussi : en abondance, une bête hors de son biome trouve maintenant toute sa ration (le
   coût de vivre ailleurs n'existe plus qu'à saturation) ; c'est la vision du CADRAGE §36.2 (le biome n'agit que par ce
   qu'il fait pousser), à dire à l'utilisateur.
5. **Deux entrées bougent ensemble.** — **Retenu** : l'intégrateur sépare les quatre coins ; si un seul bout échoue au
   banc, les deux coins croisés tournent sur la boîte en échec (8 runs).
6. **B5 ne regarde qu'un bout** (les disparitions) ; cerf et renne, aurochs et gazelle gardent un régime commun. —
   **Retenu** : B5 relève aussi le maximum de chaque espèce et son rapport au témoin. Les paires au même régime sont
   une limite écrite (elles se disputent un stock, comme avant).
7. **Le régime n'est compté qu'en voie B et mêle où vivent les cerfs et ce qu'ils mangent** ; pas de second compteur ;
   le test du tick vérifie un cas extrême. — **Retenu** : régime séparé entre mailles surtout herbeuses et surtout
   ligneuses ; second compteur (énergie par les kilos et leur valeur, contre têtes × ration × satiété lue sur chaque
   troupeau) ; un test de grandeur sur `share_forage` (non-spécialiste à `P × a` quand son fourrage manque). Le champ
   (voie A) ne compte pas le régime : la boîte est toute en voie B (limite écrite).
8. **Cas limites** : précision des f32 sur les gros stocks (≈ 0,03 kg au pas pour 4·10⁵ kg ; un petit troupeau retire
   0,6 kg par tick) ; la baisse d'appétit d'hiver du cerf n'entre pas dans sa demande (il retire sa ration entière).
   — **Noté** : la précision touche le compteur, pas la satiété ; l'appétit d'hiver hors de la demande est antérieur à
   HAB (voisin à relever, pas changé ici).

## HAB (b) — intégrateur à une maille (VM, arbre de travail avant le commit du banc, 2026-11-28 ; `out/habb/maille_*.csv`, exemple `hab_maille`)

Régime : une maille de forêt tempérée et une de prairie (≥ 15/16 échantillons) près du point de référence, et un mélange
moitié-moitié ; cerfs et aurochs à 44 têtes chacun au jour 135, sans déplacement ni prédateurs, 30 ans ; partage et
démographie de la simulation ; quatre coins (valeur `a` 0,45 / 0,75 ; part d'herbe de la forêt `g` 0,2 / 0,5).

Têtes à l'an 30, cerfs / aurochs :

| seed | forêt (0,45 ; 0,2) | forêt (0,45 ; 0,5) | forêt (0,75 ; 0,2) | forêt (0,75 ; 0,5) | prairie (0,45) | prairie (0,75) |
|---|---|---|---|---|---|---|
| 42 | 135 / 21 | 18 / 51 | **0** / 58 | **0** / 63 | 34 / 157 | 30 / 159 |
| 7 | 186 / 7 | 73 / 18 | 70 / 10 | 78 / 19 | 77 / 114 | **250 / 67** |
| 1337 | 162 / 23 | 23 / 55 | **0** / 65 | **0** / 71 | 0 / 211 | 0 / 222 |
| 2024 | 117 / 9 | 120 / 31 | 62 / 35 | 44 / 46 | 64 / 126 | 86 / 137 |

- Seul le coin (0,45 ; 0,2) donne chaque espèce majoritaire chez elle sur 4/4 seeds. Une forêt plus herbeuse (0,5) ou
  un brout qui vaut plus pour l'aurochs (0,75) lui donne la forêt sur 42 et 1337 ; au coin H, les cerfs s'y éteignent.
- **Pourquoi** (satiété par mois, seed 42, forêt) : les deux espèces sont tenues par l'hiver (satiété 0,15-0,21 au cœur
  de l'hiver, le stock sur pied est un réservoir) ; l'aurochs a l'herbe à lui seul (il la prend en premier, les cerfs
  n'en ont presque jamais : 0-5 % de leur régime) et le brout en second ; le cerf n'a que le brout. Sur 7 et 2024, où
  l'hiver pèse moins, les cerfs gardent la forêt aux quatre coins.
- **Voisin relevé, antérieur à HAB** : le cerf retire sa ration entière l'hiver mais n'en profite qu'à son appétit du
  jour (`eaten`, baisse de 0,34 au solstice) : il gaspille un tiers de ce qu'il prend au cœur de l'hiver, au moment où la
  concurrence se joue. Non corrigé ici (un changement, une chose) ; à proposer à l'utilisateur.

**Prédictions révisées par l'intégrateur** (avant le banc ; remplacent B1-B4 là où elles diffèrent) :
- **B1-B** (bout B, 0,45 ; 0,2) : critère tenu sur **au moins 3/4** dans chaque boîte (le mouvement et la lenteur de 42
  et 1337 sous (a) peuvent coûter une seed). Réfutée sous 3/4.
- **B1-H** (bout H, 0,75 ; 0,5) : critère tenu sur **au plus 1/4** dans chaque boîte ; sur 42 et 1337, les aurochs
  majoritaires en forêt à l'an 30. Réfutée si 2/4 ou plus.
- **B3** : cerfs/aurochs en forêt à l'an 30, rapport au témoin (a) **au moins ×1,5** en B sur 4/4 ; **sous ×0,5** en H sur
  42 et 1337.
- **B4** : part d'herbe des cerfs (ans 10-30, boîte) **sous 10 %** aux deux bouts, sous la fourchette de terrain
  (29-50 %) : la marque de l'ordre des passes ; aurochs au-dessus de 75 %.
- B2 (prairie) et B5 inchangées ; B5 relève aussi le maximum par espèce.

## HAB (b) — mesuré (Pi, B `d222f00`, H `2e5f91b`, témoin (a) `51f2259` ; boîtes finies le 2026-11-30 à 0 h 25, heure de Paris ; `out/habb/`, `out/habb/habb.py`)

Régime : celui de (a) (boîte forêt + prairie de 1 024 km², sans prédateurs ni humains, j135, 4 seeds, mixte et échangée) ;
boîte mixte de 42 et 1337 prolongée à 45 ans pour (a) et B. Lecture : dernier relevé de l'an, biome du sol des troupeaux
(`*_off_ground`) pour (a) comme pour (b) ; les chiffres de (a) diffèrent de quelques pour cent du tableau de (a)
ci-dessus (autre relevé de l'an), sans changer un verdict.

Têtes à l'an 30, cerfs / aurochs (forêt | prairie), et critère §37.3 :

| boîte | seed | (a) | B (0,45 ; 0,2) | H (0,75 ; 0,5) |
|---|---|---|---|---|
| mixte | 42 | 42 215 / 1 929 \| 8 114 / 7 924 ✗ | 29 604 / 4 523 \| 8 121 / 8 817 ✓ | 15 792 / 7 792 \| 4 745 / 10 280 ✓ |
| mixte | 7 | 6 103 / 2 314 \| 574 / 27 673 ✓ | 1 784 / 1 581 \| 11 830 / 24 737 ✓ | 375 / 2 317 \| 4 646 / 26 486 ✗ |
| mixte | 1337 | 30 061 / 1 695 \| 10 327 / 9 780 ✗ | 15 249 / 2 999 \| 9 098 / 11 310 ✓ | 59 / 8 890 \| 761 / 15 553 ✗ |
| mixte | 2024 | 6 765 / 3 654 \| 1 326 / 29 495 ✓ | 4 200 / 3 217 \| 10 360 / 27 198 ✓ | 313 / 4 465 \| 2 984 / 29 673 ✗ |
| échangée | 42 | 33 340 / 1 553 \| 5 119 / 9 328 ✓ | 20 065 / 3 440 \| 6 411 / 9 567 ✓ | 1 418 / 10 300 \| 978 / 11 281 ✗ |
| échangée | 7 | 6 851 / 1 417 \| 932 / 27 756 ✓ | 5 697 / 2 385 \| 16 052 / 23 443 ✓ | 16 932 / 834 \| 55 270 / 10 630 ✗ |
| échangée | 1337 | 27 412 / 1 853 \| 7 322 / 10 645 ✓ | 19 400 / 4 180 \| 8 405 / 12 300 ✓ | 49 / 9 035 \| 446 / 15 428 ✗ |
| échangée | 2024 | 8 604 / 1 984 \| 1 307 / 30 385 ✓ | 6 592 / 2 965 \| 16 278 / 26 130 ✓ | 6 425 / 1 268 \| 46 746 / 17 748 ✗ |

**Le croisement** (boîte mixte, critère tenu sans retour jusqu'à l'an 45) : (a) dès l'an **32** sur 42 et sur 1337 ; B dès
l'an **27** (42) et **24** (1337). À l'an 45, (a) et B tiennent tous deux le critère sur ces deux seeds.

**Régime** (kilos des ans 10 à 30, toute la boîte) : herbe des cerfs, B : mixte 0,3-13,9 %, échangée 1,6-8,8 % (42,
1337) et 42-45 % (7, 2024, où les cerfs vivent en prairie) ; H : 0-20 % et 63-65 % ; aurochs 80-100 % d'herbe.
**Compteurs** : énergie par les kilos × valeur et par les troupeaux (têtes × ration × satiété) égales à 10⁻⁵ près
dans les 16 runs.

**Prédictions** :
- **B1-B** (critère au moins 3/4 par boîte) : **tenue**, **4/4 et 4/4** à l'an 30 (le critère du CADRAGE §37.3 est
  atteint au bout B).
- **B1-H** (au plus 1/4 par boîte) : **tenue** (mixte 1/4, échangée 0/4). L'échec va **dans les deux sens** selon la
  seed : sur 42 et 1337 (et 7, 2024 en mixte), les aurochs prennent la forêt, les cerfs presque éteints sur 1337 ; dans
  la boîte échangée de 7 et 2024, ce sont les cerfs qui prennent la prairie (55 270 contre 10 630 sur 7) : à 0,75, chaque
  espèce vaut presque l'autre sur les deux fourrages, et celle qui part devant gagne les deux biomes.
- **B3** (cerfs/aurochs en forêt, au moins ×1,5 le témoin en B) : **réfutée** : ×0,30 (42), ×0,43 (7), ×0,29 (1337), ×0,71
  (2024) ; les aurochs doublent en forêt (ils y ont l'herbe à eux et le brout en second), les cerfs passent en prairie
  quand la prairie domine la boîte (7 : 574 → 11 830 ; 2024 : 1 326 → 10 360). En H, sous ×0,5 sur 42 et 1337 : tenue.
- **B2** (prairie, cerfs/aurochs entre 0,4 et 1,0) : tenue sauf 2024 mixte (0,38, au-dessus du seuil de réfutation 0,2).
- **B4** (herbe des cerfs sous 10 %) : **réfutée en partie** : 1337 mixte 13,9 %, échangée 7 et 2024 42-45 % ; ailleurs
  sous 10 % ; là où les cerfs vivent en forêt, ils ne mangent presque pas d'herbe, sous la fourchette de terrain
  (29-50 %). Aurochs au-dessus de 75 % : tenue.
- **B5** (le champ hors boîte ; `extinctions_champ`, 10 ans, domaine de référence sans humains, seeds 2024, 7, 10, 11,
  froid et tempéré ; T `845dae7`, B `d222f00`, H `2e5f91b` ; `out/habb/ext_*.csv`, `out/habb/b5.py`) : **tenue**. Aucune
  espèce présente dans le témoin ne disparaît, ni en B ni en H (16 runs). Maximum des têtes sur 10 ans, rapport au
  témoin : ×0,86 à ×1,00, aucune espèce n'explose. Têtes à l'an 10 : aurochs et gazelles à 1-5 % du témoin ; en B, cerfs
  −7 à −33 % et rennes −9 à −27 % (les brouteurs perdent une part de leur herbe, qui ne vaut plus que 0,45 pour eux) ;
  en H, cerfs et rennes à ±15 %. Les extinctions de maille passent de 0-54 par run dans le témoin à **0 partout** en B
  et en H (les mailles occupées croissent de quelques unités, ce qui concorde) : le second fourrage, pris dans la
  limite de la panse, retient les troupeaux au bord de leur habitat.

**Lecture** : le critère tient au bout B et tombe au bout H, comme l'intégrateur l'avait dit. Mais **(a) seul l'atteint
aussi, trois ans plus tard** (an 32 sur 42 et 1337) : ce que (b) apporte au critère est d'avancer le croisement de 5 à 8
ans ; ce qu'il change surtout est la répartition (aurochs ×2 en forêt, cerfs nombreux en prairie là où elle domine) et
le régime, qui devient une sortie. Le résultat dépend fortement de deux valeurs non sourcées : à 0,75, les cerfs
perdent la forêt. Seuil de décision : « tenue à un bout » → à l'utilisateur, rien n'est gardé seul.

**Ce que j'ai pu manquer** : le coin croisé (0,45 ; 0,5) n'est pas au banc (l'intégrateur l'y voit échouer sur 42 et
1337) ; aucun prédateur ni humain ; une boîte par seed ; le gaspillage d'hiver du cerf (voisin antérieur) pèse dans la
concurrence d'hiver et n'est pas séparé ; la saison de la qualité du brout manque (Dumont 2005) ; l'ordre des passes
fait que l'aurochs prend toujours l'herbe le premier, ce qui retire l'herbe aux cerfs de forêt.

**Décisions de l'utilisateur** (2026-11-29, CADRAGE §39) : (b) gardé au bout bas, sous réserve de B5 (tenue, voir plus haut) ; prochain pas : la
demande d'hiver du cerf suit son appétit, avant LOU.
