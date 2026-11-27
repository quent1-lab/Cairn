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

**Lecture** : chaque espèce déborde dans le biome de l'autre, où sa satiété vaut 0,6 × la part de sa maille. Tant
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
