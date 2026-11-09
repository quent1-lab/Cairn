# HIV — l'hiver qui ne coûte rien

Ouvert le 2026-11-09 (décision de l'utilisateur : chemin A de la porte de NEI). Vient de la porte de
NEI (`NEI.md`) : dans le modèle, satiété et condition du gibier sont les mêmes l'hiver que l'été, et
les morts d'hiver hors prises valent la mortalité de fond. Reprend ce que FOU avait renvoyé :
ingestion d'hiver et persistance du fourrage par nature. Ordre convenu ensuite : la variabilité du
climat d'une année à l'autre (BRIEF §2.5), puis NEI (la neige), qui attend derrière HIV.

## Lecture (2026-11-09, `main` = `108def4`, code de la faune identique à `ef904f0`)

Référence : la physiologie d'hiver des cervidés (`SOURCES.md`, « Entretien, ingestion volontaire,
engraissement »), indépendante de la densité.

Lu dans `crates/sim/src/fauna.rs` :

- **La ration est une quantité, fixe toute l'année** (`Species::daily_ration_kg` : cerf et renne
  3 kg MS, aurochs 12, gazelle 1). La nourriture d'un troupeau est la part de cette ration trouvée dans
  le fourrage de sa maille (`Rangeland::graze`, l. 374), × le facteur d'habitat (l. 1802).
- **Le bilan est en « parts de ration », pas en énergie** : `herd_condition_step` (l. 1013) fait
  `(nourriture − m) / T`, avec `m = HERD_UPKEEP = 120 / (120 + 85) ≈ 0,59` toute l'année.
  `HERD_REFILL_DAYS` = 120 est un choix non sourcé ; `HERD_RESERVE_DAYS` = 85 vient du renne de Svalbard.
- **Un kilo de fourrage vaut un kilo, été comme hiver** : aucune qualité (énergie, digestibilité),
  aucun appétit saisonnier, aucun entretien saisonnier.
- **Le fourrage sur pied se perd avec τ = 300 j pour tous les biomes** (`FORAGE_PERSISTENCE_DAYS`,
  l. 266, choix tiré de la prairie tempérée) : feuilles caduques, rameaux et lichen confondus.
- La faim tue sous 0,2 de condition (adultes) et 0,5 (jeunes), jusqu'à 1/30 par jour (choix).
- `LifeFlows` compte déjà `adults_starved` et `young_starved` ; le banc `cap_nature` ne les écrit pas.

Défaut nommé : **modèle**. Le bilan d'hiver est structurellement excédentaire dès que le fourrage
dépasse 59 % de la ration, ce qui est le cas toute l'année dans les boîtes en croissance. Par
construction, l'appétit d'hiver seul (−34 %) avec un entretien d'hiver à −22 % laisserait encore un
excédent (0,66 contre 0,59 × 0,78 = 0,46) : c'est la **qualité** du fourrage d'hiver (énergie par kilo)
qui, dans le réel, ferme le bilan. L'amont est donc l'unité du bilan (énergie), avant l'offre.

## Porte (règle 11)

1. **Écart mesuré** : oui (`NEI.md`, porte, §1) — condition 0,93-1,00 tout l'hiver sur 8 boîtes en
   croissance (b1b, LCH) ; satiété d'hiver = satiété d'été à 0,01 près.
2. **Même régime** : la référence qui compte est celle d'animaux **nourris à volonté** (le modèle en
   croissance n'est pas limité par le fourrage : charge 0,2-0,65). L'ingestion −34 % est mesurée sur
   des cerfs captifs ; la perte de masse d'hiver de captifs nourris à volonté est **demandée au
   `sourceur`**. DelGiudice (−22 %, Minnesota, sauvages, neige) n'est pas dans ce régime : il ne sert
   qu'à borner. **La phrase d'Okarma « les hivers moyens ne changent rien » devient le garde-fou** :
   après correction, la mortalité adulte d'hiver doit rester celle de fond dans les boîtes en
   croissance.
3. **Entrées** : ingestion d'été et d'hiver (cerf, sourcée, une étude), entretien (cerf, sourcé ; sa
   saison chez le cerf de Virginie seulement), énergie du fourrage selon la saison (**demandée**),
   chute des feuilles (**demandée**).

Retour du `sourceur` (2026-11-09, `SOURCES.md`, « Bilan d'hiver des cervidés ») :

- **(a) trouvé, lu, même régime** : 15 biches captives nourries à volonté (Turbill 2011, Vienne)
  passent de ~155 kg au printemps à ~135 kg l'hiver, ~10 kg perdus de décembre à février ; l'ingestion
  d'hiver baisse de moitié même à volonté (revue de 2019). Cerf de Virginie captif : la graisse monte
  à 25 % en décembre puis baisse jusqu'en mars. **L'écart est donc démontré dans le régime du modèle** :
  à volonté, le cerf réel perd ~13 % de sa masse l'hiver ; celui du modèle n'en perd rien.
- **(b) en partie** : sur un même fourrage, la digestibilité du cerf **ne dépend pas de la saison**
  (luzerne, 0,60) — l'appétit suffit, à qualité égale, à faire perdre l'hiver. L'énergie du régime
  sauvage d'hiver (rameaux, ronce) n'est **pas trouvée**.
- **Le renne contredit le cerf** : nourri à volonté l'hiver, il **gagne** 12 % (Fauchald 2004) ;
  entretien d'hiver −25 à −34 % selon deux sources, inchangé selon une troisième.

**Verdict de la porte** :

- **HIV-1 (l'appétit d'hiver du cerf, à qualité de fourrage constante) passe** : écart mesuré (condition
  0,93-1,00), référence dans le même régime (à volonté), entrées sourcées (ingestion 89/59 g/kg^0,75,
  entretien 567 kJ EM/kg^0,75 ; Turbill pour valider, pas pour régler).
- **La qualité du régime sauvage d'hiver ne passe pas** (entrée introuvable) : hors de HIV-1, notée.
- **Le renne ne passe pas** (sources contradictoires) : il garde son bilan actuel ; aurochs et
  gazelle aussi (aucune source). Limite écrite.
- **HIV-2 (persistance du fourrage) ne passe pas encore** : l'offre d'hiver n'est pas mesurée dans le
  modèle, et la part du brout caduc n'est pas trouvée.

## Jalons proposés (avant tout code, à valider par l'utilisateur)

- **HIV-0 — instrument et témoin** (commit d'observation seule, trajectoire identique bit à bit) :
  colonnes `adults_starved`, `young_starved`, fourrage sur pied moyen du carré, condition par classe
  si elle existe. Témoin : les sorties b1b existantes suffisent si l'instrument ne change rien ; sinon
  `cap_nature` boîte 4 ans, forêt et taïga, 4 seeds, sur la Pi.
- **HIV-1 — le bilan en énergie** : la ration devient une ingestion volontaire (capacité, selon la
  durée du jour, comme le rut : `photo_day`) d'un fourrage dont l'énergie dépend de la saison ; les
  réserves suivent `énergie ingérée − entretien` (entretien selon la saison si sourcé). Constantes
  physiologiques seulement (règle 10) ; `HERD_REFILL_DAYS` (choix) disparaît au profit d'un taux tiré
  de l'énergie. Test rouge : un cerf nourri à volonté perd des réserves l'hiver (grandeur visée : la
  perte de masse des captifs, en fraction des réserves).
- **HIV-2 — la persistance du fourrage par nature** (porte à repasser après HIV-0, qui mesure le stock
  d'hiver) : feuilles caduques perdues à l'automne, rameaux et sempervirents persistants, lichen à
  croissance lente (taïga, renne).
- Puis : variabilité du climat d'une année à l'autre (à ouvrir), puis NEI.

HIV-1 se restreint au **cerf** (seule espèce sourcée). Ce qui reste un choix non sourcé : la forme de
la courbe d'appétit entre l'été et l'hiver (sinusoïde sur la durée du jour, ou paliers) ; la
traduction d'une perte de masse en fraction des réserves (`condition`).

Prédictions de HIV-1 (écrites avant le banc ; régime : boîtes en croissance, charge 0,2-0,65, forêt
et taïga, 4 seeds, 4 ans) :

- P1 : condition moyenne du cerf en fin d'hiver **0,4-0,7** (témoin 0,93-1,00) ; ~13 % de masse perdue
  sur une graisse d'automne de ~25 % de la masse donne environ la moitié des réserves.
- P2 : mortalité d'hiver des **adultes** hors prises ≤ fond + 0,5 point (Okarma : un hiver moyen ne
  change rien).
- P3 : remontée complète de la condition avant le rut (le réel regagne en été).
- Réfuteraient : condition de fin d'hiver > 0,85 (le changement ne touche pas le bilan) ; adultes qui
  meurent de faim dans une boîte en croissance (modèle trop dur) ; P3 manquée (le gibier s'use d'année
  en année sans manquer de fourrage).
- Cas limite déjà visible : le seuil de faim des **jeunes** est à 0,5 (choix). Si P1 tombe sous 0,5,
  les faons meurent chaque hiver moyen par construction, alors que les captifs à volonté n'en perdent
  pas : ce seuil, choisi quand l'hiver ne coûtait rien, deviendrait l'effet dominant. À trancher avant
  le banc (pré-mortem).

## Pré-mortem (`contradicteur`, 2026-11-09) et réponses

1. **Le signe du bilan d'hiver tient à l'énergie par kilo du fourrage, absente.** 59 × EM − 567 est
   nul à EM ≈ 9,6 MJ/kg MS ; à 9 le cerf perd ~5 %, à 11 il gagne. → **Retenu, bloquant** : la porte
   de HIV-1 ne passe que si l'EM des régimes de l'étude 89/59 g (mêmes mâles, même aliment) est
   trouvée ; demandée au `sourceur`. Sinon HIV-1 redevient une vérification.
2. **Entretien constant = choix qui pousse vers la perte** (Turbill −30 % de fréquence cardiaque,
   Holter −22 %). → **Retenu** : entretien saisonnier du cerf demandé ; P1 s'écrit sous les deux
   hypothèses (constant, −22 %), et la conclusion ne compte que si elle tient sous les deux.
3. **P1 dérivée de Turbill = cible déguisée** (graisse de 25 % prise au cerf de Virginie ; la masse
   perdue n'est pas que de la graisse ; réserve de 85 j tirée du renne). → **Retenu** : P1 se calcule
   des seules entrées (déficit × 90 j ÷ (85 j × entretien)) ; Turbill valide en ordre de grandeur,
   jamais pour réajuster.
4. **P2 vraie d'avance ; le vrai risque est la condition unique du troupeau** : jeunes sous 0,5 →
   ~25 % des faons morts par hiver chez des animaux à volonté. → **Retenu** : P2 retirée comme
   critère, gardée comme garde-fou ; **P4 ajoutée** : morts de faim des jeunes par hiver, prédite avant.
   Si elle tombe, on ne touche pas à 0,5 : chantier à part (réserves propres aux jeunes). La
   « condition par classe » de HIV-0 n'existe pas dans le code : retirée de HIV-0.
5. **Un seul bout de la distribution** : ajouter le plafond du fourrage (lch f2024 et f7, ans 8-9) et
   le cerf hors habitat (`habitat_factor` 0,6, au seuil de 0,59). → **Retenu** : 10 ans sur 2 seeds
   plafonnées (une nuit sur la Pi) et un test court hors habitat.
6. **HIV-1 fait trois choses** : (a) l'unité en énergie (supprime `HERD_REFILL_DAYS`, change la
   recharge d'été, donc la condition au rut, la fécondité et la maturation) ; (b) l'appétit
   saisonnier ; (c) la ration retirée du fourrage. → **Retenu** : HIV-1a énergie à appétit constant,
   mesurée contre le témoin ; HIV-1b appétit saisonnier ; HIV-1c (ration retirée qui suit l'appétit)
   décidée à part.
7. **P3 presque gratuite** (clamp à 1). → **Retenu** : relever la date du retour à 1 et la condition
   au rut par seed.
8. **Turbill : 15 biches, un site, granulés riches ; −34 % sur des mâles, masse sur des femelles ;
   troupeau du modèle sans sexe.** → **Retenu comme limite** : comparaison en ordre de grandeur.

Axes notés (pas dans HIV-1) : condition par classe ; réserve en énergie (graisse × densité, à sourcer
pour le cerf) plutôt qu'en jours de renne ; dans le banc, `adults_starved` et `young_starved` par
espèce et par saison, et condition au rut (deux compteurs indépendants, règle 5) — ce dernier entre
dans HIV-0.

## Second tour du `sourceur` et verdict (2026-11-09)

Ce qui est trouvé (`SOURCES.md`) : Webster 2000, **jeunes** mâles captifs : l'EM ingérée ne dépend pas
de la densité du régime (le cerf mange pour une énergie, pas pour des kilos — ce qui lève le point 1
du pré-mortem **pour les jeunes**), elle baisse de 14 % l'hiver (0,82 contre 0,95 MJ/kg^0,75/j), et
les jeunes **gagnent** encore l'hiver (+161 g/j) ; MEm = 0,45 ± 0,22 (incertitude de 50 %). Amplitude
annuelle de l'ingestion ×2-3 chez les mâles, < ×2 chez les femelles (Kay, seconde main).

Ce qui ne ferme pas : pour les **adultes**, ni l'EM ingérée l'hiver et l'été, ni l'entretien selon la
saison, ni la graisse d'automne ne sont trouvés. Avec ce qui est sourcé, le signe du bilan d'hiver de
l'adulte reste libre : une ingestion d'hiver « réduite de moitié » contre un entretien de 0,45 ± 0,22
donne un bilan de 0,475 − (0,23 à 0,67) MJ/kg^0,75/j, soit de −20 % à +25 % de l'ingestion d'été (≈ 0 à la valeur centrale). Faire perdre au cerf les ~13 % de
Turbill demanderait de **choisir** l'entretien ou l'appétit dans cette fourchette pour atteindre ce
chiffre : c'est un réglage vers un résultat (règle 10).

**Verdict : la porte ne passe pas pour HIV-1** (condition 3 : l'entrée qui fixe le signe n'est pas
sourcée, et l'on ne sait pas qu'elle se trouve après deux tours). HIV est **suspendu sans code**, comme
LCH. L'écart reste mesuré et écrit (`NEI.md`) ; Turbill reste la validation, prête.

Ce qui rouvrirait HIV : l'EM ingérée par des cerfs **adultes** à volonté l'hiver et l'été (Suttie,
Loudon, Fennessy ; PDF scannés illisibles cette fois), ou leur entretien selon la saison.

Ce que j'ai pu manquer : les 89/59 g/kg^0,75 viennent d'une étude non retrouvée (pas Webster 2000) ;
s'il s'agit d'adultes avec la densité du régime donnée, la porte se rouvre. Et Webster mesure des
jeunes en croissance, dont l'entretien et la priorité de croissance ne sont pas ceux d'un adulte.

## Rouvert le 2026-11-09 (règle 11 révisée, décision de l'utilisateur)

La suspension ci-dessus était une erreur de porte : elle jugeait la correction contre la perfection.
Le modèle en place est lui aussi un choix — appétit d'hiver = appétit d'été, entretien 0,59 de la
ration, soit un bilan d'hiver de **+41 %** de la ration — et il est **hors** de la fourchette sourcée
(−20 à +25 %). HIV est un chantier de **type B** (mécanisme faux par construction) :

1. phénomène réel et sourcé : l'appétit du cerf baisse l'hiver même à volonté (Webster 2000 −14 %
   d'EM chez les jeunes ; Arnold 2019 « de moitié » ; Kay : amplitude ×2-3 chez les mâles, < ×2 chez
   les femelles), et les adultes à volonté perdent de la masse (Turbill 2011, ~13 %) ;
2. entrées en fourchette, banc aux deux bouts, valeurs écrites avant : baisse d'appétit d'hiver
   **14 % et 50 %** ; entretien **0,45 MJ EM/kg^0,75/j** (Webster), constant puis −22 % (pré-mortem,
   point 2) — les bornes exactes s'écrivent dans HIV-1a/1b avant tout banc ;
3. jugé contre le statu quo (le témoin b1b/LCH) ;
4. Turbill valide en ordre de grandeur, ne règle rien.

Ordre validé : **HIV-0** (instrument et témoin), HIV-1a (énergie, appétit constant), HIV-1b (appétit
saisonnier, cerf), HIV-1c à décider ; puis la variabilité du climat d'une année à l'autre, puis NEI,
puis la chasse sans faim (à repasser par la porte). Le pré-mortem ci-dessus s'applique tel quel.
