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
