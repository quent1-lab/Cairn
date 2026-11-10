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
