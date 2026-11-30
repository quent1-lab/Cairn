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

## HIV-0 — instrument (2026-11-09)

`cap_nature` écrit en plus, par pas de 5 jours (la colonne `season` donne la saison) :
`adults_died`, `adults_starved`, `young_died`, `young_starved` (têtes du pas, toutes espèces : en
forêt, le cerf seul ; en taïga, renne et cerf mêlés) ; `sq_forage`, le fourrage sur pied moyen du
carré (kg/km², lu par `Rangeland::peek_stock`, qui n'écrit rien ; sans humains le champ ne s'endort
pas, toutes les mailles du carré sont vivantes) ; `deer_heads`, `deer_condition`, `deer_satiation`
(le cerf seul, puisque HIV-1 ne touche que lui) ; `deer_f_lt24` … `deer_f_lt71`, la part des têtes de
cerf dont la nourriture du tick est sous 0,24, 0,47, 0,59 et 0,71 (les valeurs de m ci-dessous : ce
sont elles qui perdent des réserves sous chaque hypothèse).

La **condition au rut** existait déjà : `greenup_c` (et `greenup_heads`) est relevée au rut chez les
espèces dont la reproduction suit la durée du jour (CHA-5 B1b) ; en taïga, les ruts du cerf et du renne
tombent à des jours différents, donc sur des lignes différentes.

Ajouté en cours de route : le rejeu de la condition sur la nourriture **moyenne** du témoin ne reproduit
pas ses creux (LCH forêt 2024 : 0,87 rejoué contre 0,59 mesuré ; b1b taïga 1337 : 1,00 contre 0,61).
Les pertes viennent de troupeaux dont la nourriture tombe sous m, que la moyenne cache ; d'où les
colonnes `deer_f_lt*`.

**Vérifié** (ici, `cap_nature 42 foret,taiga 2 … 6 boite`, binaires `out/bin/hiv0-avant/` = `c7cb212` et
`out/bin/hiv0/`, `out/hiv/hiv0/`) : les 37 colonnes du témoin sont **identiques au bit près** sur
288 lignes. Première lecture (une seed, 2 ans, à ne pas généraliser) : en forêt, 3-4 % des têtes de
cerf sont sous 0,47 en toute saison (lt47 = lt59 = lt71 : des cerfs vers 0,35, sur des tuiles hors
herbe) et 1,9 jeune mort de faim en 2 ans ; en taïga, 13-15 % des cerfs entre 0,59 et 0,71 (le
facteur 0,6), aucun sous 0,59, aucune mort de faim. Le facteur d'habitat place donc une part du cerf
juste sous m = 0,71 : c'est la population qu'un bout de la fourchette fera maigrir.

## HIV-1a — prédictions, écrites avant tout banc (2026-11-09)

**Le changement.** Les réserves suivent `énergie ingérée − entretien`, à appétit constant toute
l'année : `dc/dt = (f · EI − MEm) / R`, avec `f` la part de ration trouvée (inchangée), `EI` l'énergie
ingérée à ration entière, `MEm` l'entretien, `R` la réserve pleine. `R` reste définie comme aujourd'hui
(85 jours d'entretien à jeun, renne de Svalbard, choix non sourcé pour le cerf), d'où
**`dc/dt = (f/m − 1) / 85` par jour, avec `m = MEm / EI`**. `HERD_REFILL_DAYS` disparaît : la recharge
de 0 à 1 à ration entière prend `85 · m / (1 − m)` jours. Cerf seulement ; renne, aurochs et gazelle
gardent le bilan actuel.

**Entrées** (`SOURCES.md`, Webster 2000, jeunes mâles captifs) : `EI` d'été 0,95 MJ EM/kg^0,75/j ;
`MEm` 0,45 ± 0,22. **Bouts de la fourchette : m = 0,23/0,95 = 0,24 et m = 0,67/0,95 = 0,71** (centre
0,47). Recharge complète : 27 j à m = 0,24, 208 j à 0,71.

**Ce que la lecture montre avant tout banc.** Le témoin est déjà cette forme : `HERD_UPKEEP` = 0,59
donne `(f − 0,59)(1/85 + 1/120) = (f/0,59 − 1)/85` à l'arrondi près. **HIV-1a au m du témoin est le
témoin**, et 0,59 est **dans** la fourchette sourcée (0,24-0,71). HIV-1a ne corrige donc rien par
lui-même (règle 11, B3 : le statu quo n'est pas hors de la fourchette) ; il pose l'unité dont HIV-1b a
besoin et mesure combien le modèle dépend de m. Ce qui est hors de la fourchette, c'est l'appétit
d'hiver égal à l'appétit d'été (HIV-1b). Conséquence pour HIV-1b, calculée sur les mêmes entrées : le
bilan d'hiver vaut `(1 − a) − m` de l'ingestion d'été, `a` étant la baisse d'appétit (0,14 à 0,50) ;
aux quatre coins : +0,62 (a 0,14, m 0,24), +0,15 (0,14 ; 0,71), +0,26 (0,50 ; 0,24), **−0,21 (0,50 ;
0,71)**. Le cerf à volonté ne perd l'hiver qu'à un seul coin : « le cerf maigrit l'hiver » ne tiendra
probablement pas aux deux bouts (à trancher avant HIV-1b).

**Régimes.** (i) Les 8 boîtes en croissance de B1b (12 km, avec loups, sans humains, départ j135,
4 ans, forêt et taïga × 42, 7, 1337, 2024) : charge 0,17-0,35, satiété moyenne 0,79-0,98, jamais sous
0,71 ; (ii) deux blocs au plafond du fourrage (LCH, 16 km, forêt 7 et 2024, 10 ans) : satiété d'hiver
min 0,47-0,54, condition min 0,54-0,59, condition au rut de l'an 10 0,67-0,86.

**Le calcul.** Un cerf trouve `f` = part de sa maille × facteur d'habitat (1, ou **0,6 hors habitat**,
choix non sourcé). En croissance, la part de la maille est ≈ 1 : un cerf dans son habitat est à `f ≈ 1`,
hors habitat à `f ≈ 0,6`. Il perd si `f < m` :
- m = 0,24 : aucun cerf sous m tant que la maille donne plus de 0,4 ; hors habitat il gagne
  +0,018 /j (`(0,6/0,24 − 1)/85`).
- m = 0,71 : dans l'habitat +0,0048 /j ; **hors habitat −0,0018 /j** (de 1 à 0,5 en 275 j, à 0,2 en
  440 j). Un troupeau perd en moyenne s'il passe plus de 72,5 % de son temps hors habitat
  (`(1 − 0,4 p)/0,71 < 1`) ; au témoin (0,59), jamais. La satiété moyenne du cerf en forêt (0,85-0,98,
  maille ≈ 1) dit 5 à 37 % du temps hors habitat en moyenne : la plupart gagnent.
- Au plafond, à `f` = 0,5, la perte vaut −0,0035 /j à 0,71 contre −0,0018 au témoin (×1,9) et devient
  un gain (+0,0127 /j) à 0,24 ; à `f` = 0,85, la recharge vaut +0,0023 /j à 0,71 contre +0,0052 (×0,45).
  À l'équilibre du plafond, le fourrage trouvé se fixe vers `f ≈ m` : l'effectif plafond suit `1/m`
  (×0,83 à 0,71, ×2,5 à 0,24 par rapport au témoin).

**Prédictions** (grandeurs du cerf : `deer_condition`, `deer_f_lt*` ; morts de faim : forêt seule,
où le cerf est seul) :

| | m = 0,24 | m = 0,71 |
|---|---|---|
| **Q1** condition du cerf en hiver, boîtes en croissance (témoin 0,93-1,00) | ≥ 0,97 sur 8/8 | 0,85-1,00 sur 8/8 |
| **Q2** écart hiver − été de la condition du cerf, boîtes en croissance | ≤ 0,03 (pas d'hiver) | ≤ 0,05 (pas d'hiver) |
| **Q3** morts de faim, boîtes forêt, 4 ans | 0 (≤ témoin) | adultes 0 ; jeunes ≤ 1 % des jeunes par an |
| **Q4** densité du carré an 4 ÷ témoin, boîtes en croissance | 1,00-1,15 | 0,90-1,02 |
| **Q5** blocs plafonnés : condition min ans 8-10 (témoin 0,54-0,59) | ≥ 0,95 | 0,10-0,35, morts de faim des jeunes et des adultes |
| **Q6** blocs plafonnés : densité an 10 ÷ témoin | ≥ 1,10, fourrage sur pied plus bas | 0,75-0,95 |

**Ce qui réfuterait.** Q1 sous 0,85 à m = 0,71 en croissance : le facteur d'habitat 0,6 (un choix)
deviendrait l'entrée dominante — à lire dans `deer_f_lt71` avant toute autre explication. Q2 dépassée :
un effet de saison que le calcul ne voit pas (part de la maille qui baisse l'hiver). Q4 hors fourchette
alors que la condition au rut reste ≥ 0,95 : un autre chemin que les réserves (la recharge plus rapide
après une mise bas, la maturation). Q5-Q6 à l'envers : le plafond ne se fixe pas à `f ≈ m`.

**Seuil de décision** (écrit avant). Si en croissance les deux bouts restent à moins de 10 % du témoin
en densité an 4 et à moins de 0,05 en condition d'hiver, **m ne compte pas dans ce régime** : HIV-1a
s'intègre comme forme du bilan, et HIV-1b se juge en croissance à m quelconque. Si un bout s'en écarte,
HIV-1b devra tourner aux quatre coins (a × m). Le choix de m par défaut (0,59 du témoin, dans la
fourchette, ou 0,47 du centre sourcé) est une question à l'utilisateur.

**Ce que j'ai pu manquer.** `EI` et `MEm` viennent de jeunes en croissance, pas d'adultes ; la réserve
de 85 jours, prise au renne, fixe la vitesse de tout le reste et n'est pas en fourchette ; le facteur
d'habitat 0,6 devient décisif à m = 0,71 alors qu'il n'a jamais été sourcé.

## HIV-1a — code et banc (2026-11-09)

Décision de l'utilisateur : mesurer aux deux bouts ; m par défaut **non tranché** (« je ne sais pas »),
laissé à 0,59 du témoin jusqu'à la mesure.

Code (`9058806`) : `herd_condition_step(c, f, m)` = `c + (f − m) / (85 · m) · dt` ; `Species::upkeep_share`
(cerf : `DEER_UPKEEP`, les autres : `HERD_UPKEEP`). Test `le_bilan_en_energie_recharge_en_85_m_sur_1_moins_m_jours` :
rouge quand le bilan ignore m (120 j au lieu de 26,8 à m = 0,24), vert après. Tests de la faune : 48 verts.

Banc (Pi, file `out/hiv/hiv1a/`, lancé à 20 h 44, heure de Paris) : quatre binaires figés —
`hiv0` (`1814e46`, témoin), `hiv1a-m059` (`9058806`, même m que le témoin : la seule forme du calcul,
**plancher de bruit** du chaos), `hiv1a-m024` et `hiv1a-m071` (`9058806` + `DEER_UPKEEP` à 0,24 et
0,71). Chacun : 8 boîtes 12 km × 4 ans (forêt et taïga × 42, 7, 1337, 2024) et 2 blocs LCH 16 km ×
10 ans (forêt 7 et 2024). Contrôle : les 37 premières colonnes des blocs `hiv0` doivent égaler celles
de LCH (`fc61f7a`, même Pi).

### HIV-1a — mesuré (Pi, 2026-11-09, file `out/hiv/hiv1a/`, `out/hiv/analyse_hiv1a.py`)

Régimes : (i) 8 boîtes 12 km, avec loups, sans humains, départ j135, 4 ans, forêt et taïga × 42, 7,
1337, 2024 ; (ii) 2 blocs LCH 16 km, 10 ans, forêt 7 et 2024 (ans 8-10). Témoin `hiv0` = `1814e46`,
variantes `9058806` (+ `DEER_UPKEEP`).

**Contrôles.** Les blocs `hiv0` égalent LCH au bit près sur les 37 colonnes communes (même Pi, code
de faune inchangé depuis `fc61f7a`). **`hiv1a-m059` égale `hiv0` au bit près sur les 40 sorties** : la
forme en énergie au m du témoin ne change aucun arrondi visible. Revers : ce banc n'a **pas de plancher
de bruit** du chaos (aucune variante voisine du témoin).

Boîtes (condition du cerf ; morts de faim, toutes espèces, sur 4 ans ; densité médiane du carré an 4) :

| boîte | hiver min T / 0,24 / 0,71 | hiver − été, pire | faim adultes T / 0,24 / 0,71 | an 4 ÷ T, 0,24 / 0,71 |
|---|---|---|---|---|
| forêt 42 | 0,983 / 1,000 / 0,976 | −0,001 | 3,8 / 0 / 30,4 | 0,97 / 1,10 |
| forêt 7 | 1,000 / 1,000 / 0,929 | −0,006 | 0 / 0 / 0 | 1,00 / 1,06 |
| forêt 1337 | 0,920 / 0,964 / 0,927 | −0,010 | 425 / 333 / 443 | **1,31** / 0,99 |
| forêt 2024 | 1,000 / 1,000 / 0,955 | −0,003 | 0 / 0 / 0 | 1,00 / 0,96 |
| taïga 42 | 1,000 / 1,000 / 0,975 | −0,004 | 0 / 0 / 0 | 1,00 / 1,02 |
| taïga 7 | 1,000 / 1,000 / 0,964 | −0,003 | 0 / 0 / 0 | 1,00 / **1,16** |
| taïga 1337 | 0,946 / 0,982 / 0,946 | −0,011 | 786 / 771 / 856 | 1,03 / 0,95 |
| taïga 2024 | 1,000 / 1,000 / 0,954 | −0,004 | 0 / 0 / 0 | 1,00 / 1,05 |

Blocs plafonnés (ans 8-10) :

| bloc | condition min T / 0,24 / 0,71 | faim adultes T / 0,24 / 0,71 | an 10 ÷ T, 0,24 / 0,71 | têtes de cerf sous 0,24, ans 8-10 (hiver) |
|---|---|---|---|---|
| forêt 7 | 0,53 / 0,76 / 0,40 | 962 / 1 009 / 1 264 | 0,99 / **0,81** | 8 % (21 %) |
| forêt 2024 | 0,59 / 0,72 / 0,65 | 1 041 / 1 011 / 104 | 0,99 / **0,79** | 14 % (29 %) |

**Verdict des prédictions.**
- **Q1** : 0,71 tenue (0,93-0,98 sur 8/8) ; 0,24 tenue sur 7/8 (forêt 1337 à 0,964 pour ≥ 0,97).
- **Q2 tenue aux deux bouts** : hiver − été ≤ 0,011 partout. **Le bilan en énergie à appétit constant
  ne crée pas d'hiver**, quel que soit m dans la fourchette sourcée.
- **Q3** : 0,24 tenue (0 ou moins que le témoin) ; 0,71 **réfutée dans sa lettre** : des adultes meurent
  de faim en forêt 42 (30 contre 3,8 au témoin) ; jeunes 1,0 %/an (limite 1 %).
- **Q4 réfutée sur 3/16** (0,24 forêt 1337 : 1,31 ; 0,71 forêt 42 : 1,10, taïga 7 : 1,16), **sans sens
  commun à 0,71** (+10 à −5 %). Sans plancher de bruit, ces écarts ne se jugent pas, sauf forêt 1337 à
  0,24, qui a un mécanisme lisible : 11 % de ses cerfs mangent entre 0,24 et 0,59 (moitié sans saison),
  ils gagnent au lieu de perdre, et la faim baisse de 425 à 333 adultes.
- **Q5 réfutée aux deux bouts** ; **Q6** : 0,24 réfutée (0,99 pour ≥ 1,10), 0,71 tenue (0,79-0,81
  pour 0,75-0,95).

**Ce qui réfute Q5-Q6 : au plafond, la nourriture est bimodale.** 8-15 % des cerfs (21-29 % l'hiver,
jusqu'à 45 %) mangent sous 0,24 — mailles broutées à ras —, les autres au-dessus de 0,59, presque
aucun entre les deux. À f ≈ 0, la perte vaut −1/85 par jour **quel que soit m** : le plafond n'est pas
fixé par m (le calcul « f ≈ m » était faux), mais par les mailles vides. m = 0,71 abaisse l'an 10 de
20 % par un autre chemin : les cerfs hors habitat (f ≈ 0,6, 20-30 %) y perdent, et la croissance des
ans 5-10 ralentit (an 7 : 28,8 contre 35,3 en forêt 2024).

**Seuil de décision** : la condition d'hiver reste à moins de 0,05 du témoin aux deux bouts ; la
densité an 4 sort des 10 % sur 3 boîtes sur 16. Selon la règle écrite avant, **HIV-1b devra tourner
aux quatre coins** (a × m) — à moins qu'un plancher de bruit montre ces 3 écarts dans le bruit.

**Ce que j'ai pu manquer.** (1) Le plancher de bruit, absent : une variante à m = 0,5901 (10 runs,
~15 min de Pi) le donnerait. (2) Les morts de faim sont comptées toutes espèces : en taïga 1337, les
786 adultes du témoin sont surtout des rennes (le cerf y reste à 0,95). (3) Voisin révélé : au plafond,
c'est le broutage à ras par maille (`graze` prend `min(demande, stock)`), pas le bilan, qui fixe la
faim — c'est l'objet de HIV-2 (persistance du fourrage) et de LCH, pas de HIV-1.

Tests : `cairn-sim` complet, 326 verts, 2 rouges, les deux connus (`la_chasse_nourrit…`,
`les_curieux…`).

### Contre-lecture (`contradicteur`, 2026-11-09) et réponses

1. **« −1/85 à f ≈ 0 quel que soit m » vient de la normalisation** (R = 85 jours de MEm, qui grandit
   avec m) ; à réserve fixe en énergie, le jeûne viderait en 70 j à 0,71 et 209 j à 0,24. → **Retenu** :
   la lecture du plafond est conditionnelle à ce choix ; la réserve du cerf en énergie (graisse ×
   densité) est à sourcer avant d'en dire plus.
2. **La bimodalité peut venir de la porte `graze = min(demande, stock)`** (tout ou rien, règle 10)
   plutôt que du monde, ou d'un troupeau qui reste sur une maille vide. → **Retenu comme question** :
   c'est un mécanisme amont, hors de HIV-1 ; le trancher demande la durée sous 0,24 par troupeau et
   l'état des mailles voisines.
3. **Q2 vraie par construction** (appétit constant, maille ≈ 1, condition plafonnée à 1). → **Accepté** :
   Q2 est un contrôle, elle ne dit rien de HIV-1b.
4. **Q4 : écarts sans sens commun ; le seuil n'avait pas de règle de sens.** → **Retenu** : avant HIV-1b,
   un plancher de bruit (m = 0,585 et 0,595 sur les 8 boîtes, ~30 min de Pi), et une règle écrite avant :
   un écart ne compte que hors de l'enveloppe et dans le même sens sur ≥ 4 seeds. La décision « quatre
   coins » est suspendue à ce plancher.
5. **Forêt 1337 et taïga 1337 ne sont pas en croissance** (faim déjà au témoin). → **Accepté** : le 1,31
   vient d'une boîte limitée, une seule seed ; classer les boîtes selon la satiété minimale avant de juger.
6. **Le −20 % de l'an 10 à m = 0,71 mesure le produit (facteur d'habitat 0,6, m).** → **Accepté comme
   limite** écrite.
7. **`forage_sample` et `potential_sum` comparent à `HERD_UPKEEP`.** → Sans effet sur ce banc :
   `cap_nature` ne les lit pas (diagnostics de `derive`). À aligner sur `upkeep_share` si `derive` sert à
   juger le cerf.
8. **0,47 vient de jeunes (m adulte probablement plus haut) ; 0,59 n'a pas de statut propre.** → **Retenu** :
   m par défaut reste 0,59, écrit « dans la fourchette, non choisi » ; un tour de `sourceur` sur MEm/EI
   de l'adulte le trancherait.

### Plancher de bruit (décision de l'utilisateur, 2026-11-09) — écrit avant

Variantes `hiv1a-m0585` et `hiv1a-m0595` (`9058806` + `DEER_UPKEEP` à 0,585 et 0,595), mêmes 8 boîtes,
Pi. **Enveloppe** d'une boîte = le plus grand |écart au témoin| des deux variantes (densité an 4,
condition d'hiver min). **Règle** : un écart de m = 0,24 ou 0,71 ne compte que s'il sort de l'enveloppe
de sa boîte **et** va dans le même sens sur ≥ 4 boîtes. Prédiction : enveloppe de la densité an 4 de
5 à 15 % (le chaos d'un changement minime) ; forêt 1337 à 0,24 (1,31) en sort, forêt 42 et taïga 7 à
0,71 (1,10 ; 1,16) y restent ; aucun sens commun ne passe la règle → HIV-1b n'a pas besoin des quatre
coins pour la densité, seulement des deux bouts de a (à m par défaut) et du coin (a 0,50 ; m 0,71).
Réfuterait : enveloppe < 5 % partout (les écarts de 0,71 seraient alors réels).

### Plancher de bruit — mesuré (Pi, `hiv1a-m0585`, `hiv1a-m0595`, `out/hiv/hiv1a/`)

| boîte | bruit densité an 4 (0,585 / 0,595) | 0,24 : densité, c hiver min | 0,71 : densité, c hiver min |
|---|---|---|---|
| forêt 42 | 0 / +0,024 | −0,030, +0,017 | +0,098, −0,007 |
| forêt 7 | 0 / 0 | 0, 0 | +0,057, **−0,071** |
| forêt 1337 | −0,135 / −0,022 | **+0,306**, +0,044 | −0,010, +0,007 |
| forêt 2024 | 0 / 0 | 0, 0 | −0,042, −0,045 |
| taïga 42 | 0 / 0 | 0, 0 | +0,019, −0,025 |
| taïga 7 | 0 / 0 | 0, 0 | +0,163, −0,036 |
| taïga 1337 | −0,009 / −0,020 | +0,028, +0,036 | −0,051, 0 |
| taïga 2024 | 0 / 0 | 0, 0 | +0,049, −0,046 |

**Prédiction réfutée, et le plancher est mal conçu** : l'enveloppe est **nulle sur 5 boîtes sur 8**, car
aucun cerf n'y mange entre 0,585 et 0,595 ; le changement ne touche aucun troupeau, la trajectoire
reste identique. Une perturbation qui ne touche personne ne mesure pas le chaos. Là où des cerfs
mangent sous 0,59 (forêt 42, forêt 1337, taïga 1337), le bruit atteint 2 à 13,5 %.

**Lecture.** m = 0,71 touche toujours les cerfs nourris à 0,6 (hors habitat), donc chaque boîte. La
condition d'hiver baisse sur 7/8 (−0,007 à −0,071) : **effet réel, de même sens**, au-delà de 0,05 en
forêt 7. La densité bouge de −5 à +16 % **dans les deux sens** (5 hausses, 3 baisses) : c'est le chaos
d'une trajectoire déviée, pas un effet de m ; la règle « ≥ 4 boîtes de même sens » passe à la lettre
(5 hausses) mais pas dans son esprit. m = 0,24 ne touche que les 3 boîtes où des cerfs mangent sous
0,59 ; il y relève densité et condition (même sens sur 3/3, sous le seuil de 4).

**Décision tirée de la règle écrite** : la condition d'hiver dépasse 0,05 à un bout → **HIV-1b tourne
aux quatre coins** (a 0,14 / 0,50 × m 0,24 / 0,71), ~50 min de Pi. La densité se juge au sens sur les
seeds, pas à l'enveloppe. Le bon plancher de bruit, s'il en faut un, perturbe tous les troupeaux sans
toucher à la physique (placement initial décalé d'une tuile, par exemple).

## HIV-1b — l'appétit d'hiver du cerf : forme et prédictions, écrites avant tout code (2026-11-09)

**Le changement (une chose).** Le cerf mange au plus son appétit du jour : la part de ration qui entre
dans le bilan devient `min(f, A(pd))`, où `f` est la part trouvée (maille × facteur d'habitat,
inchangée) et `A` l'appétit, en part de la ration d'été. Le bilan reste celui de HIV-1a :
`dc/dt = (min(f, A) − m) / (85 · m)`, entretien constant toute l'année. Renne, aurochs et gazelle :
`A = 1` (inchangés). Le prélèvement sur la maille ne bouge pas (la demande reste la ration entière :
c'est HIV-1c, à décider à part) ; `satiation` reste l'offre, ce qui garde les colonnes `deer_f_lt*`
comparables à HIV-1a.

**La forme.** `A(pd) = 1 − a · (1 − cos(2π · pd / 360)) / 2`, `pd` = `photo_day` (jours depuis le
solstice d'été de la latitude, déjà lu par le rut). Appétit plein au solstice d'été, minimal
(`1 − a`) au solstice d'hiver, moyenne annuelle `1 − a/2`. La durée du jour est elle-même une
sinusoïde en `pd` : l'appétit suit la durée du jour, sans retard.

**Ce qui est sourcé** : l'existence de la baisse, même à volonté, et son amplitude en fourchette,
`a` = 0,14 (Webster 2000, EM ingérée des jeunes mâles) à 0,50 (Arnold 2019, « de moitié » ; Kay :
×2-3 chez les mâles, < ×2 chez les femelles) ; le signal, la durée du jour (photopériode, comme le rut).
**Ce qui reste un choix non sourcé** : (1) la sinusoïde plutôt que des paliers ou une courbe plus
plate en été ; (2) l'absence de retard de phase (le creux réel de l'ingestion tombe plutôt en fin
d'hiver qu'au solstice ; aucune date sourcée) ; (3) l'appétit qui **plafonne** ce que le cerf trouve
(`min`) plutôt qu'il ne le multiplie (`A · f`) : le facteur d'habitat est une adéquation du biome,
pas un appétit, et un cerf hors habitat qui trouve 0,6 n'a pas de raison de manger moins s'il a faim
de 0,86 ; (4) l'entretien constant (le −22 % du pré-mortem, point 2, n'est pas dans ce jalon : un
changement, une chose) ; (5) la même courbe pour tous les âges et les deux sexes (troupeau sans sexe ;
les jeunes de Webster gagnent l'hiver).

**Calcul, des seules entrées** (`out/hiv/hiv1b_pred.py`, intégré au pas d'une heure sur huit ans
jusqu'au cycle stable ; `f = 1` dans l'habitat, `0,6` hors habitat, `p` la part du temps passée hors
habitat ; seuil de faim des adultes 0,2, des jeunes 0,5, intacts ; jeunes nés de `pd` 333 à 363,
exposés jusqu'à la mise bas suivante) :

- Le cerf perd des réserves dans l'habitat si `1 − a < m` : **un seul coin**, (0,50 ; 0,71), où
  l'appétit est sous l'entretien 161 jours par an (de `pd` 99 à 261). Aux trois autres, `A_min`
  (0,86 ou 0,50) reste au-dessus de `m` (0,24 ou 0,71 ; 0,86 > 0,71) : aucun hiver dans l'habitat.
- Hors habitat (`f` = 0,6), l'appétit ne change rien tant que `A ≥ 0,6` : à `a` = 0,14, jamais
  atteint ; à `a` = 0,50, l'apport tombe sous 0,6 de `pd` 133 à 227.
- Un troupeau perd en moyenne sur l'année, donc s'use d'hiver en hiver, au-delà d'une part `p` du
  temps hors habitat de **24 %** au coin (0,50 ; 0,71) (contre 72,5 % à appétit constant, HIV-1a ; 67 %
  à (0,14 ; 0,71) ; 95 % au défaut (0,50 ; 0,59)). **À ce coin, le facteur d'habitat 0,6 (choix non
  sourcé) devient l'entrée qui décide** : la satiété moyenne du cerf en forêt (HIV-1a) dit 5 à 37 % du
  temps hors habitat.

| coin (a ; m) | condition min, `p` = 0 / 0,2 / 0,3 | date du min (`pd`) | retour à 1 (`pd`) | condition au rut (`pd` 100) | à la mise bas (`pd` 333) | morts de faim des jeunes / an |
|---|---|---|---|---|---|---|
| 0,14 ; 0,24 | 1 / 1 / 1 | — | — | 1 | 1 | 0 |
| 0,14 ; 0,71 | 1 / 1 / 1 | — | — | 1 | 1 | 0 (comme HIV-1a à 0,71) |
| 0,50 ; 0,24 | 1 / 1 / 1 | — | — | 1 | 1 | 0 |
| **0,50 ; 0,71** | **0,64 / 0,63 / 0,17** | 261-272 (≈ 80-90 j après le solstice d'hiver) | 13 / 57 / jamais | 1,00 / 1,00 / 0,55 | 0,81 / 0,74 / 0,25 | 0 / 0 / 0,97 |
| défaut 0,50 ; 0,59 (pour mémoire) | 0,88 / 0,88 / 0,88 | 230 | 285-294 | 1 | 1 | 0 |

Pour l'ordre de grandeur (jamais pour régler) : au coin (0,50 ; 0,71), la perte de 0,36 des réserves
en un hiver se compare aux ~13 % de masse de Turbill (biches à volonté) ; aux trois autres coins, le
cerf à volonté ne maigrit pas, ce que Webster dit des jeunes (ils gagnent l'hiver).

**Prédictions** (régimes et binaires de HIV-1a ; chaque coin se compare à HIV-1a **au même m**,
`hiv1a-m024` ou `hiv1a-m071`, déjà mesurés : seule l'appétit change ; grandeurs du cerf :
`deer_condition`, `greenup_c` au rut du cerf ; morts de faim : forêt seule, où le cerf est seul) :

| | (0,14 ; 0,24) | (0,14 ; 0,71) | (0,50 ; 0,24) | (0,50 ; 0,71) |
|---|---|---|---|---|
| **R1** condition du cerf, min d'hiver, boîtes | HIV-1a ± 0,03 | HIV-1a ± 0,03 | HIV-1a ± 0,03 | **0,50-0,70** sur ≥ 6/8 |
| **R2** creux hiver − été de la condition, boîtes | ≤ 0,03 | ≤ 0,03 | ≤ 0,03 | **≥ 0,20** sur 8/8 |
| **R3** date du min, puis du retour à ≥ 0,95 (moyenne du carré) | — | — | — | min `pd` 250-280 ; retour `pd` 0-60 |
| **R4** condition au rut (`greenup_c` du cerf) | ≥ 0,95 | ≥ 0,95 | ≥ 0,95 | ≥ 0,90 en forêt ; taïga 0,6-0,95 |
| **P4** morts de faim des jeunes, forêt, 4 ans | ≤ HIV-1a | ≤ HIV-1a | ≤ HIV-1a | > HIV-1a sur ≥ 3/4 seeds, venus des troupeaux hors habitat |
| **R5** densité an 4 ÷ HIV-1a même m, boîtes | pas de sens commun (≤ 2/4 seeds par biome) | idem | idem | **< 1 sur ≥ 3/4 seeds par biome** |
| **R6** blocs plafonnés, ans 8-10 : condition min, faim des adultes, an 10 ÷ HIV-1a | ± 0,05, ± 15 %, 0,9-1,1 | idem | idem | plus basse, plus de faim, < 1 sur 2/2 |

Pourquoi P4 monte au coin (0,50 ; 0,71) alors que le calcul à `p` ≤ 0,2 donne 0 : les jeunes nés en
fin de printemps passent leur premier hiver à la condition de leur troupeau, et un troupeau qui passe
plus de 24 % du temps hors habitat descend sous 0,5 dès son deuxième hiver ; en taïga (13-15 % des cerfs
à 0,6 en HIV-0), plus encore.

**Ce qui réfuterait.** R1-R2 hors fourchette aux trois coins « sans hiver » : un effet que le calcul ne
voit pas (la recharge d'été plus lente parce que `min(1, A) < 1` dès la fin de l'été, qui pourrait
abaisser le rut ou la densité sans créer d'hiver). R2 < 0,20 au coin (0,50 ; 0,71) : le changement
ne touche pas le bilan (ou la part du temps hors habitat est plus grande et les troupeaux sont déjà
au plancher). Des **adultes** morts de faim au coin (0,50 ; 0,71) dans une boîte en croissance, plus
qu'en HIV-1a à 0,71 sur ≥ 3/4 seeds d'un biome : le garde-fou d'Okarma tombe — la cause à lire d'abord
dans `deer_f_lt71` (facteur d'habitat) avant toute autre.

**Seuil de décision** (écrit avant). La conclusion ne compte que si elle tient aux quatre coins.
1. Si R1-R2 tiennent aux quatre coins, **« le cerf à volonté maigrit l'hiver » ne se décide pas avec
   les entrées sourcées** : il ne maigrit qu'à un coin sur quatre. Le mécanisme s'intègre quand même
   (règle 11, B3 : le statu quo `a` = 0 est hors de la fourchette 0,14-0,50) ; la valeur de `a` par
   défaut, et celle de `m`, sont des questions à l'utilisateur, avec ce tableau.
2. Si le coin (0,50 ; 0,71) fait mourir de faim des adultes ou des jeunes en croissance (P4, garde-fou),
   on ne touche ni à 0,5 ni à 0,2 : la cause est le facteur d'habitat 0,6 (choix), à trancher avant
   d'intégrer ce coin ; c'est une question à l'utilisateur, pas un réglage.
3. La densité se juge **au sens sur les seeds** (≥ 3/4 par biome), pas à une enveloppe.

**Ce que j'ai pu manquer.** Le creux sans retard de phase place la perte avant le printemps réel ; un
retard d'un ou deux mois (fin d'hiver) déplacerait le min vers la mise bas et toucherait les naissances
plus que le rut. Le `min` fait que l'appétit d'été (`A` < 1 dès que `pd` > 0) ralentit aussi la
recharge d'automne, même aux coins sans hiver. La réserve de 85 jours (renne) fixe encore la vitesse de
tout.

## HIV-1b — code (2026-11-09)

`appetite(drop, pd)`, `eaten(food, drop, pd) = min(food, appetite)` et `Species::appetite_drop` (cerf :
`DEER_APPETITE_DROP`, les autres 0) ; `herd_life_tick` passe la nourriture par `eaten` avant le bilan.
`DEER_APPETITE_DROP` = 0 par défaut (en attente de la décision après le banc) : à 0, `eaten` rend la
nourriture telle quelle, la trajectoire est celle de `9058806` par construction. Test
`un_cerf_a_volonte_maigrit_l_hiver_seulement_si_l_appetit_passe_sous_l_entretien` : rouge quand `eaten`
ignore l'appétit (creux 1,000 au coin (0,50 ; 0,71)), vert après (creux dans 0,60-0,68, calcul 0,64 ;
aucune perte au coin (0,14 ; 0,24)). Tests de la faune : 49 verts.

## HIV-1b — banc (Pi, lancé le 2026-11-09 à 23 h 43, heure de Paris ; file `out/hiv/hiv1b/`, `out/hiv/analyse_hiv1b.py`)

Cinq binaires figés, `732f011` + (`DEER_APPETITE_DROP` ; `DEER_UPKEEP`) : `hiv1b-a14-m024`, `hiv1b-a14-m071`,
`hiv1b-a50-m024`, `hiv1b-a50-m071` (8 boîtes + 2 blocs chacun) et `hiv1b-a50-m059` (le m par défaut,
8 boîtes ; décision de l'utilisateur). Bases : `hiv1a-m024`, `hiv1a-m071`, `hiv1a-m059` (= témoin au
bit près), même Pi. 48 runs, 4 en parallèle, durée estimée 85-100 min.

### HIV-1b — mesuré (Pi, 2026-11-10, 48 runs sans erreur, `out/hiv/hiv1b/`, `out/hiv/analyse_hiv1b.py`)

Régimes de HIV-1a (8 boîtes 12 km × 4 ans, départ j135, avec loups, sans humains ; 2 blocs LCH 16 km ×
10 ans, ans 8-10). Variantes `732f011` + (a ; m), chacune contre HIV-1a au même m, même Pi. Dates en
`pd` (jours depuis le solstice d'été, nord).

**Boîtes, par coin** (condition du cerf ; morts de faim sur 4 ans, base entre parenthèses ; densité
an 4 ÷ base) :

| coin | R1 hiver min | R2 creux (été − min) | R3 min ; retour ≥ 0,95 | R4 rut min | P4 faim jeunes, forêt 42/7/1337/2024 | R5 densité, forêt ; taïga |
|---|---|---|---|---|---|---|
| (0,14 ; 0,24) | = base à 0,004 près | ≤ 0,017 | — | ≥ 0,966 | 0/0/118/0 (0/0/117/0) | 1,00 1,00 1,02 1,00 ; 1,00 1,00 1,01 1,00 |
| (0,14 ; 0,71) | base − 0,012 au plus | ≤ 0,064 (base ≤ 0,060) | — | ≥ 0,945 (base ≥ 0,928) | 26/0/168/0 (16/0/158/0) | **0,91 0,94 0,96 1,00 ; 0,95 0,85 1,01 0,96** |
| (0,50 ; 0,24) | base ± 0,006 | ≤ 0,021 | — | ≥ 0,974 | 0/0/77/0 (0/0/117/0) | 1,00 1,00 0,88 1,00 ; 1,00 1,00 1,00 1,00 |
| **(0,50 ; 0,71)** | **0,54-0,65** (base 0,93-0,98) | **0,36-0,41** | **`pd` 255-270** ; 15-70, ou jamais (5/8) | forêt **0,85**-0,97 ; taïga 0,91-0,96 | **98/264/170/324** (16/0/158/0) | **0,94 0,82 0,85 0,89 ; 0,92 0,82 0,96 0,90** |
| (0,50 ; 0,59), défaut | 0,80-0,89 (base 0,92-1,00) | 0,110 (5 boîtes intouchées) ; 0,13-0,20 | `pd` 225-235 ; 275-285 | ≥ 0,935, 1,00 sur 5/8 | 22/0/170/0 (6/0/164/0) | 0,93 1,00 0,92 1,00 ; 1,00 1,00 0,97 1,10 |

Faim des **adultes**, coin (0,50 ; 0,71), forêt : 100 / 0 / 494 / 10,5 (base 30 / 0 / 443 / 0).

**Au coin (0,50 ; 0,71), le cerf s'use d'année en année** (forêt 7, de même en forêt 2024 et taïga 42) :
condition max 1,00 / 0,91 / 0,86 / 0,88 et min 0,61 / 0,54 / 0,49 / 0,51 aux ans 1-4 ; 20-26 % des
jeunes morts de faim par an dès l'an 3 (0 en base) ; satiété d'hiver (offre) 0,92-0,94, la même qu'en
base. La base à 0,71 s'use déjà, lentement (max 0,94-0,97, jamais 1 après l'an 1).

**Blocs plafonnés** (ans 8-10 ; condition min, faim adultes / jeunes, an 10 ÷ base) : (0,14 ; 0,24) et
(0,50 ; 0,24) : condition min **0,64-0,69 contre 0,72-0,76**, faim des jeunes **+5 à +50 %**, densité
1,00-1,01 ; (0,14 ; 0,71) : 0,36 / 0,71 contre 0,40 / 0,65, sens opposés selon la seed, densité 1,04 /
0,93 ; **(0,50 ; 0,71) : 0,22 / 0,51 contre 0,40 / 0,65, faim des adultes +20 % / ×2, des jeunes ×2 /
×5, densité an 10 0,65 / 0,54**.

**Verdict des prédictions.**
- **Le calcul tient aux quatre coins pour la forme** : aucun hiver aux trois coins où `1 − a > m` (R1 à
  0,012 de la base au plus, R2 au niveau de la base) ; un hiver au seul coin (0,50 ; 0,71), creux
  0,36-0,41 (calcul 0,36), min à `pd` 255-270 (calcul 261-272). Au défaut (0,50 ; 0,59), creux 0,110
  à `pd` 225-235, retour à `pd` 275-285 (calcul 0,12, 230, 285) : le calcul se lit à 0,01 près.
- **R1, R2, R3 (date du min) tenues ; R3 (retour) réfutée au coin maigre** : pas de retour à 0,95 sur
  5/8 boîtes (calcul : `pd` 13-57). **R4 réfutée en forêt** (0,85 et 0,86 pour ≥ 0,90).
- **P4 tombe** (prévue) : jeunes morts de faim plus nombreux que la base sur 4/4 seeds de forêt au coin
  maigre. **Le garde-fou d'Okarma tombe aussi** : adultes morts de faim au-dessus de la base sur 3/4
  seeds de forêt (dont deux boîtes déjà affamées en base).
- **R5** : coin maigre tenu (< 1 sur 4/4 seeds dans les deux biomes, −4 à −18 %). **Réfutée au coin
  (0,14 ; 0,71)**, sans hiver : densité plus basse sur 4/4 seeds de forêt et 3/4 de taïga (−4 à −15 %).
- **R6** : coin maigre tenu, nettement (−35 à −46 %). **Réfutée à m = 0,24** : sans hiver, condition min
  et faim des jeunes empirent au plafond (densité inchangée).

**Ce qui réfute R3-R4 et R5 à (0,14 ; 0,71) : l'appétit plafonne aussi la recharge.** `min(f, A)` avec
`A < 1` dès que `pd > 0` ralentit le regain d'été et d'automne de tout troupeau qui n'est pas plein —
c'est le point noté dans « ce que j'ai pu manquer ». À m = 0,71, où la base ne revient déjà plus à 1, le
regain d'été tombe de (1 − 0,71) à (A − 0,71) : le troupeau entre plus bas dans chaque hiver, et l'usure
s'accumule (coin maigre), ou freine la croissance sans creux visible (0,14 ; 0,71). Au plafond, les
troupeaux vidés par les mailles broutées à ras se refont plus lentement, même à m = 0,24. Le calcul
supposait des troupeaux qui repartent pleins chaque été : faux dès que la base ne l'est pas.

**Cause de l'usure au coin maigre : probable, non démontrée.** La satiété d'hiver (0,92-0,94) dit en
moyenne 15-20 % du temps hors habitat, sous le seuil de 24 % où un troupeau perd sur l'année ; la
moyenne cache des troupeaux au-dessus (ils s'usent) et la recharge plafonnée fait le reste. Le facteur
d'habitat 0,6 (choix) y est donc décisif, mais le banc n'a pas la condition par troupeau pour le prouver.

**Seuil de décision appliqué** (écrit avant) :
1. **« Le cerf à volonté maigrit l'hiver » ne se décide pas avec les entrées sourcées** : un coin sur
   quatre (et le défaut (0,50 ; 0,59), qui perd 0,11, sans mort de faim de plus en croissance hors
   forêt 42).
2. **Le coin (0,50 ; 0,71) fait mourir de faim des jeunes (4/4) et des adultes (3/4) en croissance** : on
   ne touche ni à 0,5 ni à 0,2 ; le facteur d'habitat 0,6 est à trancher avant d'intégrer ce coin — question
   à l'utilisateur.
3. Le mécanisme s'intègre (le statu quo `a` = 0 est hors de la fourchette) ; `a` et `m` par défaut sont
   des questions à l'utilisateur. Turbill (~13 % de masse) se compare en ordre de grandeur au creux de
   0,11 (défaut) à 0,38 (coin maigre) des réserves.

**Ce que j'ai pu manquer.** (1) Le `min` est un choix (`A · f` en était un autre) et il porte à lui seul
la réfutation de R5 : avec `A · f`, un troupeau hors habitat mangerait aussi moins l'hiver, et l'effet
sur la recharge serait le même. (2) Quatre ans ne montrent pas où s'arrête l'usure du coin maigre (an 3
et an 4 voisins : 0,49 et 0,51) ; le plancher pourrait être un nouvel équilibre ou une lente descente.
(3) Les morts de faim restent comptées toutes espèces en taïga ; en forêt, les adultes affamés de 42 et
1337 l'étaient déjà en base : le garde-fou tombe surtout par forêt 42 (×3,3).

### Débat (2026-11-10, contre-lecture de HIV-1b, `contradicteur`) et réponses

Vérifications faites sur les CSV existants (`deer_heads` à la place de `sq_density`, `greenup_c` moyen par
boîte, part d'hiver à 0,6 = `deer_f_lt71 − deer_f_lt59`, part sur maille rase = `deer_f_lt59`, condition
min du cerf par an dans les blocs).

1. **« L'appétit plafonne la recharge » n'explique pas R5 à (0,14 ; 0,71) : le rut n'est pas plus bas.**
   → **Retenu, l'explication est retirée.** `greenup_c` moyen par boîte = base à 0,008 près sur 8/8. Les
   cerfs seuls à l'an 4 ÷ base : forêt 0,91 / 0,92 / 0,98 / 0,99, taïga 0,98 / 0,97 / 1,00 / 1,00. Deux
   baisses nettes, sans chemin par les réserves : probablement la trajectoire déviée. Ce n'est pas démontré
   tant qu'il n'y a pas de vrai plancher de bruit. **R5 à (0,14 ; 0,71) : non concluante** (au lieu de
   réfutée).
2. **R6 à m = 0,24 : même résultat à a = 0,14 et 0,50, donc aucun écart selon la dose.** → **Retenu.** Les
   minimums par an sont identiques jusqu'à l'an 8 et ne s'écartent qu'aux ans 9-10, au plafond. Effet non
   attribué ; l'explication par la recharge est retirée.
3. **La satiété mêle hors habitat et mailles rases.** → **Retenu et vérifié.** Les boîtes qui s'usent au coin
   maigre (forêt 7 et 2024, taïga 42, 7 et 2024) ont 10-21 % de cerfs à 0,6 l'hiver et **aucun** sur une
   maille rase. Forêt 42 n'a aucun cerf à 0,6 et 4 % sur maille rase : elle ne s'use pas (min 0,60 / 0,60 /
   0,59 / 0,59, max 0,97-0,98), ce qui est le calcul à `p` = 0 (0,64). **Le facteur d'habitat 0,6 est le
   chemin de l'usure, par comparaison entre boîtes ; ce n'est pas encore une preuve par variante.** Une
   variante au facteur 1 trancherait (8 boîtes, ~50 min de Pi, prédiction à écrire avant).
4. **Le garde-fou visait les boîtes en croissance ; forêt 42 et 1337 n'en sont pas.** → **Retenu.** Adultes
   affamés en croissance, forêt : 1 boîte sur 2 (2024 : 10,5 contre 0). Taïga 2024 en a 18 contre 0, mais
   toutes espèces confondues. Ce qui tombe proprement, ce sont les jeunes (P4 : forêt 7 à 264 contre 0,
   forêt 2024 à 324 contre 0).
5. **Le critère est `a + m > 1` ; le défaut (0,50 ; 0,59) a aussi un hiver.** → **Retenu.** Avec `a` dans
   0,14-0,50, l'hiver dépend surtout de `m` (de l'adulte, non sourcé). Le tableau pour l'utilisateur suit
   `a + m`.
6. **`sq_density` et la faim comptent toutes les espèces.** → **Retenu.** Cerfs seuls à l'an 4 au coin maigre :
   forêt 0,95 / 0,77 / 0,83 / 0,86, taïga 0,93 / 0,95 / 0,96 / 0,87. R5 y tient sur 4/4 dans les deux biomes.
   Rut moyen plus bas sur 6/8 (jusqu'à 0,90 contre 0,97).
7. **R5 réfutée au bout bas empêche de conclure aux deux bouts.** → **Retenu sous la forme du point 1** : au
   bout bas, R5 est non concluante, pas réfutée. Le mécanisme ne change rien quand `a + m ≤ 1`, hormis cet
   écart non attribué.
8. **Turbill : masse contre réserves, unités différentes ; l'horizon de l'usure.** → **Retenu.** La comparaison
   à Turbill est retirée jusqu'à ce que la conversion soit sourcée (fraction grasse, énergie). Horizon, dans
   les blocs au coin maigre : la condition min se stabilise à **0,52-0,54 des ans 2 à 8** (forêt 2024 jusqu'à
   l'an 10). C'est un nouvel équilibre, juste au-dessus du seuil des jeunes (0,5). En forêt 7, le plafond
   du fourrage l'abaisse aux ans 9-10 (0,37 puis 0,21).

Axes retenus, sans les ouvrir : la condition par troupeau (temps hors habitat, temps sur maille rase), un
plancher de bruit par départ décalé, les variantes `A · f` et creux en fin d'hiver (chacune seule, écrite
avant).

**Conclusions révisées de HIV-1b.** (1) Le mécanisme fait ce que le calcul dit : un hiver si et seulement si
`a + m > 1`, à 0,01 près de la forme calculée. (2) Quand il y a un hiver, ses conséquences passent par le
facteur d'habitat 0,6 (choix). À 0,6, un cerf qui passe ~15-20 % de l'hiver hors habitat s'use jusqu'à un
équilibre de 0,52-0,54, et 20-26 % des jeunes meurent de faim chaque année. Sans 0,6, la condition min
reste à 0,6. (3) `a` et `m` par défaut, et le sort du facteur d'habitat : questions à l'utilisateur.

### Débat, second tour (2026-11-10, sur les questions de fin de HIV-1b) — `sourceur` puis `contradicteur`

`sourceur` (`SOURCES.md`, « Entretien du cerf adulte et habitat médiocre ») : **ni MEm ni MEm/EI de
l'adulte**, ni rapport d'apport entre habitats pour l'élaphe. Seuls des jeunes : MEm 0,41-0,52 MJ
EM/kg^0,75/j, soit m ≈ 0,43-0,55 avec l'EI d'été de Webster. Corson : entretien d'hiver +50 % dehors
contre en bâtiment. Chevreuil : EM du rumen 0,87 en forêt, compensée par l'ingestion. Lande : gestation
plus basse. Pistes non lues : Fennessy 1981, Freudenberger 1994.

Calculs (`out/hiv/hiv1b_pred.py`, modifié pour séparer les fenêtres) :

| m (a = 0,50) | 0,43 | 0,50 | 0,52 | 0,55 | 0,59 |
|---|---|---|---|---|---|
| creux d'hiver (p = 0 et 0,2) | 0 | 0 | 0,014 | 0,052 | 0,119 |

Au coin (0,50 ; 0,71), p = 0,3 : facteur 0,6 seulement au creux (`pd` 133-227) → min 0,64, rut 1,00, comme
sans facteur ; seulement aux épaules → min 0,17, rut 0,55, comme partout.

1. **Le facteur 0,6 ne joue pas au creux** (où `A` < 0,6) **mais aux épaules, sur la recharge.** → **Retenu,
   démontré par le calcul** : l'usure vient d'un troupeau qui ne se refait pas en automne et au printemps,
   pas d'un hiver plus dur hors habitat. La conclusion révisée 2 se corrige ainsi.
2. **La variante facteur = 1 change la carte** (le facteur entre dans la demande, le champ, et cantonne le
   cerf à sa niche), pas une seule chose. → **Retenu : variante A écartée.** À la place : la condition par
   troupeau, croisée avec son temps hors habitat et sur maille rase, sur les binaires existants
   (observation seule, ~50 min de Pi).
3. **Le facteur d'habitat est faux par construction** (valeur posée, une marche selon le biome, ni de
   l'usage ni sourcée ; seule source : qualité 0,87 compensée par l'ingestion, chez le chevreuil). → **Retenu
   comme question à l'utilisateur** : chantier de type B à part (qualité du fourrage par biome, ingestion
   compensatrice bornée par le rumen).
4. **Un troupeau à 0,6 qui a faim quitte-t-il son lieu ?** → Retenu : à lire dans le même passage instrumenté.
5. **Les coins mêlent des populations** : jeunes (a 0,14, m 0,43-0,55) — aucun hiver, ce que Webster
   observe ; adultes, a ≈ 0,50, m inconnu. → **Retenu.**
6. **m constant toute l'année est mal posé** (Corson +50 % contre Arnold en baisse) ; ne pas choisir m d'après
   l'hiver qu'il produit (règle 10). → **Retenu.** Recommandation : intégrer a = 0,50 (adultes), m inchangé
   et déclaré non sourcé, en attendant un `sourceur` sur Fennessy 1981 et Freudenberger 1994.
7. **Avec m de 0,43-0,55, l'hiver est au plus marginal.** → **Retenu, calculé** : creux 0 à 0,05.
8. **Turbill reste retiré.** → Accepté.

Axe retenu : l'entretien saisonnier (froid, marche dans la neige), changement seul, écrit avant ; c'est
probablement là que vit l'hiver réel, plus que dans l'appétit à m constant.

### Décision (utilisateur, 2026-11-10)

`a` = 0,50 intégré (valeur des adultes) ; m reste 0,59, non sourcé. Le test
`a_moitie_de_reserves_la_maturite_recule` tenait les réserves à 0,5 en nourrissant à l'entretien, ce qui
ne marche plus quand l'appétit d'hiver passe sous m : il tient maintenant la condition explicitement
(son objet, la maturité à réserves fixées, ne change pas). `cairn-sim` complet avant ce correctif : 326 verts, 3 rouges (celui-ci et les 2 connus) ; après : faune 49 verts.
Facteur d'habitat : chantier à part, HAB (`HAB.md`). Suite de HIV, dans cet ordre : `sourceur` sur
l'entretien de l'adulte (Fennessy 1981, Freudenberger 1994), condition par troupeau (observation seule),
entretien saisonnier.

### `sourceur` sur l'entretien de l'adulte (2026-11-10) — la prémisse de « a = 0,50, valeur des adultes » tombe

Retour (`SOURCES.md`, « second tour ») : le 89/59 g MS/kg^0,75/j vient de **Freudenberger 1994, six mâles
adultes castrés, luzerne à volonté**, digestibilité de l'énergie **0,60 en toute saison**. Même régime,
même digestibilité : le rapport d'énergie ingérée est celui de la matière sèche, **a adulte = 1 − 59/89 =
0,34** (une étude, des castrats). Le 0,50 venait d'une revue (Arnold 2019, « de moitié »), sans doute
arrondie de la même famille d'études ; Kay (×2-3 chez les mâles) reste de seconde main.

L'énergie de la luzerne n'est pas dans le résumé ; avec 8,5-10,5 MJ EM/kg MS (fourchette de régimes,
non sourcée pour ce foin) et MEm 0,45-0,57 (jeunes), **m adulte ≈ 0,48-0,75** — pas plus étroit
qu'avant. Toujours aucun MEm adulte.

Conséquence, par le seul calcul : à a = 0,34, le cerf ne perd l'hiver que si m > 0,66. **Au m en place
(0,59), aucun hiver** (il en avait un de 0,11 à a = 0,50). « Le cerf adulte à volonté maigrit l'hiver »
reste indécidable : tout tient au m adulte. Question à l'utilisateur : garder 0,50 (revue) ou passer à
0,34 (la mesure sur adultes). Le code reste à 0,50 en attendant.

**Décision (utilisateur, 2026-11-10)** : a = **0,34** (mesure sur adultes) ; « si la suite ne donne pas ce
qu'il faut, on en rediscutera ». Au m en place (0,59), le cerf à volonté n'a pas d'hiver : c'est
l'entretien saisonnier qui le dira.

## Condition par troupeau — observation (2026-11-10)

Instrument (`d3ed55f`, `86262de`, observation seule) : `Herd.obs_off_habitat` et `Herd.obs_bare`, moyennes
glissantes sur 90 j du temps passé hors du biome préféré et sur une maille rase (part de maille sous
0,24) ; dans `cap_nature`, `deer_c_lt20/50/80` (part des têtes de cerf sous 0,2, 0,5, 0,8 de réserves),
`lowc_off`, `lowc_bare` (troupeaux sous 0,5), `highc_off`, `highc_bare` (troupeaux à 0,8 ou plus),
`mid_sat_off` (temps hors habitat des cerfs dont la satiété est entre 0,59 et 0,71). **Vérifié** (Pi,
`cap_nature 42 foret|taiga 2 … 6 boite`, `822d1c6` contre `d3ed55f`) : les 49 colonnes communes sont
identiques au bit près (144 lignes par biome).

**Premier signe, qui met en doute l'attribution du débat.** Au défaut (a 0,34 ; m 0,59), les troupeaux gras
passent 0,1-0,4 % de leur temps hors habitat, en forêt comme en taïga, et **le cerf a la taïga dans son
habitat préféré**. Les 13-21 % de cerfs « à 0,6 » (`deer_f_lt71 − deer_f_lt59`) que HIV-0 et le débat
lisaient comme hors habitat pourraient être des cerfs dans leur habitat, sur une maille dont la part vaut
0,6-0,7. Dans ce cas, c'est le partage de la maille qui freine la recharge, pas le facteur d'habitat.

**Prédiction, écrite avant** (Pi, `86262de`, 4 ans : défaut forêt 42 et taïga 42 ; coin (0,50 ; 0,71) forêt 7
et taïga 42) : `mid_sat_off` ≤ 0,1 partout, donc la bande 0,59-0,71 vient de la maille. Au coin maigre,
`lowc_off` ≤ 0,2 et `lowc_bare` ≤ 0,1, donc les troupeaux maigres sont dans leur habitat, sur des mailles
partagées. **Réfuterait** : `mid_sat_off` ≥ 0,5, c'est-à-dire bien le facteur d'habitat, et l'attribution
du débat tiendrait.

### Condition par troupeau — mesuré (Pi, `86262de`, 4 ans, `out/hiv/obs/obs2*.csv`, ans 2-4, moyennes par saison)

| run | cerfs à satiété 0,59-0,71 | leur temps hors habitat | cerfs sous 0,5 (hiver / printemps) | troupeaux < 0,5 : hors habitat, maille rase |
|---|---|---|---|---|
| défaut, forêt 42 | 0 | — | 0,3 % | 22-40 %, 0 (une poignée de têtes) |
| défaut, taïga 42 | 14-15 % | **1,5 %** | 0 | — |
| (0,50 ; 0,71), forêt 7 | 19 % | **1 %** | 10 % / 32 % | **1 %, 0** |
| (0,50 ; 0,71), taïga 42 | 13-14 % | **2 %** | 10 % / 22 % | **1-2 %, 0** |

**Prédiction tenue.** La bande 0,59-0,71 n'est pas le facteur d'habitat : ces cerfs sont dans leur habitat
98-99 % du temps. Au coin maigre, les troupeaux maigres aussi (1-2 % hors habitat), et jamais sur une maille
rase. Leur satiété de 0,6-0,7 vient de **la part de la maille**, `eaten / want` de `Rangeland::graze` : une
maille dont le fourrage du tick ne couvre que 60-70 % de la demande des troupeaux qui y paissent, et cela
**toute l'année** (même part en été et en hiver).

**L'attribution du débat (points 1 et 3, conclusion révisée 2) est fausse.** Elle lisait `deer_f_lt71 −
deer_f_lt59` comme « à 0,6 = hors habitat » sans le mesurer, et le cerf a la taïga dans son habitat. Ce qui
freine la recharge et fait l'usure au coin maigre, c'est **une part des cerfs (13-19 %) qui reste sur des
mailles partagées où elle ne trouve que 60-70 % de sa ration toute l'année**. C'est exactement la question
écrite pour le chantier suivant : « écarter d'abord le troupeau qui reste sur une maille vide » (réponse
fonctionnelle de l'herbivore), et le point 2 de la contre-lecture de HIV-1a (fidélité au domaine vital).
Le calcul « facteur aux épaules » reste juste, mais il s'applique à toute nourriture de 0,6, quelle qu'en
soit la cause.

**Ce que j'ai pu manquer.** Une seed par biome et par variante ; la part de maille par troupeau n'est pas
écrite : « 60-70 % toute l'année » se lit dans la satiété des troupeaux qui sont dans leur habitat, pas
directement. Pourquoi ces troupeaux restent sur ces mailles (domaine vital, voisines aussi chargées) n'est
pas mesuré.

## Entretien saisonnier — porte (règle 11, type B), 2026-11-13

Sources : `SOURCES.md`, « Thermorégulation et entretien saisonnier du cerf ». L'entretien saisonnier se
décompose en deux mécanismes réels, qui tirent en sens contraires :

1. **Le métabolisme propre baisse l'hiver** : wapiti −35 % (473 contre 728 kJ/kg^0,75/j, biches en enclos) ;
   fréquence cardiaque de l'élaphe −30 % (Turbill) à −60 % (Arnold 2004) ; mais Sibbald 1993 : semblable
   toute l'année une fois corrigé de l'ingestion.
2. **Le froid coûte sous la température critique** : LCT de 8,9 °C (jeunes élaphes à ration d'entretien,
   NZ) à −20 °C opératifs (wapiti) ; Corson : +50 % dehors contre en bâtiment, conditions inconnues.

Fourchette de l'entretien d'hiver rapporté à l'été : **−35 % à +50 %**. Le statu quo (0 %, m = 0,59 toute
l'année) est **dans** la fourchette : la condition 3 de la porte ne donne pas d'avantage à une valeur sur le
modèle en place. Aux deux bouts, par le seul calcul (a = 0,34, ingestion d'hiver 0,66 de la ration) :
- bout bas : m d'hiver 0,38, **aucun hiver** (le cerf à volonté engraisse) ;
- bout haut : m d'hiver 0,89, a + m = 1,23, au-delà du coin (0,50 ; 0,71) mesuré en HIV-1b (a + m = 1,21),
  où 10-32 % des cerfs passaient sous 0,5 de réserves en fin d'hiver et au printemps.
Les deux bouts donnent des conclusions de signe contraire : la condition 2 (« la conclusion ne compte que si
elle tient aux deux ») ne peut pas être remplie. Pour le froid seul, même constat : avec une LCT de −20 °C le
coût est nul presque partout dans le modèle ; avec 8,9 °C et +16 % sur 15 °C, il pèse tout l'hiver tempéré.

**Verdict de la porte : ce n'est pas un chantier en l'état**, c'est une vérification (celle-ci). Ce qui la
rouvrirait : le texte de Parker & Robbins 1984 (pente sous la LCT, wapiti adulte) ou un entretien mesuré
d'élaphes adultes été et hiver par calorimétrie, et, pour la marche, NEI (coût dans la neige, mieux
documenté). Décision de clore HIV posée à l'utilisateur.

**Ce que j'ai pu manquer** : les deux mécanismes pourraient se compenser chez le cerf réel (hypométabolisme
qui existe pour payer le froid) ; c'est une autre explication du « pas de perte à volonté » de Webster,
mais les chiffres ne permettent pas de la tester. Turbill (≈ 10 kg perdus par des biches à volonté) dit
qu'un hiver existe ; dans le modèle, à a = 0,34 et m = 0,59, il n'y en a pas : l'écart reste ouvert.

## Clôture (décision de l'utilisateur, 2026-11-13)

**HIV clos sans entretien saisonnier.** Acquis dans le code : le bilan en énergie (HIV-1a, m = 0,59, non
sourcé pour l'adulte) et l'appétit d'hiver du cerf (HIV-1b, a = 0,34, Freudenberger 1994). Le cerf adulte à
volonté n'a pas d'hiver (a + m = 0,93 < 1). L'entretien saisonnier ne passe pas la porte (fourchette −35 à
+50 %, statu quo dedans, bouts de signe contraire). Reste ouvert : l'écart avec Turbill (biches à volonté
qui perdent ~10 kg l'hiver) ; rouvrir si Parker & Robbins 1984 ou un entretien adulte mesuré été/hiver
devient lisible, ou avec NEI (coût de la marche dans la neige). HIV-2 (persistance du fourrage par nature)
n'a pas été ouvert ; il repasse par la porte s'il revient.

> **2026-11-27, renvoi (HAB)** : le compteur `obs_off_habitat` sur lequel reposait l'observation du 2026-11-10
> (« les cerfs maigres sont dans leur habitat 98-99 % du temps ») restait près de zéro : remis à zéro à chaque
> scission, jamais moyenné à la fusion (corrigé en `eb0fcd0`, `../chantiers/HAB.md`, étape 2). La conclusion « la
> satiété de 0,6-0,7 vient de la part de leur maille » est donc **à revérifier** au point.

## HIV-1c — la demande d'hiver du cerf suit son appétit (ouvert le 2026-11-29, décision de l'utilisateur, CADRAGE §39)

**Lecture** (`fauna.rs`, `update_herds` ; `field.rs`, `FaunaField::replay`) : la demande d'un troupeau à sa maille est
`têtes × ration`, toute l'année ; HIV-1b plafonne ce qui entre dans le bilan du cerf à son appétit du jour (`eaten` :
`min(f, A)`, `A` = 0,66 au solstice d'hiver), sans toucher à ce qu'il retire (HIV-1b le notait : « c'est HIV-1c, à
décider à part »). Écart à la référence : un cerf qui mange moins l'hiver (Freudenberger 1994, ingestion à volonté) ne
retire pas plus que ce qu'il mange ; aujourd'hui il gaspille jusqu'à un tiers de ce qu'il prend, au moment où le
fourrage d'hiver est un réservoir disputé (HAB (b), intégrateur : les deux espèces sont tenues par l'hiver). **Classe :
bug** (incohérence entre deux mécanismes en place), par construction ; aucune valeur nouvelle.

**Changement** : la demande du cerf devient `têtes × ration × A(photo_day)` (voie B et champ) ; la part qui entre dans le
bilan devient `satiété × A` (la satiété rendue par `share_forage` est relative à la demande). Quand la maille suffit,
rien ne change pour le cerf (`A`, comme avant) ; seul ce qu'il retire baisse. Renne, aurochs, gazelle : `A` = 1,
inchangés.

**Test** (à voir échouer avant) : un troupeau de cerfs seul, au solstice d'hiver de sa latitude, devant un fourrage
abondant, retire `40 × 3 × 0,66 / 24` kg de brout en un tick (avant : `40 × 3 / 24`).

**Test** : vu échouer avant le correctif (5,00 kg retirés en un tick pour 3,30 mangés) ; vert après. Deux tests de HAB (b)
au jour 135 (`un_troupeau_ne_retire_que_ce_qu_il_mange`, `…prennent_d_abord_le_brout`) attendent maintenant l'appétit du
jour du cerf (0,71 au jour 135 à cette latitude). Suite complète verte.

**Intégrateur à une maille** (`hab_maille`, coin B de HAB (b), 30 ans, `out/habb/hiv1c_*.csv`), cerfs / aurochs à
l'an 30, avant → après : forêt 42 135/21 → 182/20 ; 7 186/7 → 185/7 ; 1337 162/23 → 218/22 ; 2024 117/9 → 241/12 ;
prairie : cerfs +5 à +19 %, aurochs 0 à +12 % ; mixte : 42 88 → 99, 1337 31 → 40, 2024 164 → 192 cerfs, mais 7 213 → 146.

**Prédictions** (banc des boîtes de HAB (b), même régime, 30 ans, 4 seeds, mixte et échangée, contre `d222f00`) :
- **C1** : cerfs en forêt à l'an 30 **au moins +15 %** sur au moins 3 seeds sur 4 dans chaque boîte. Réfutée s'ils
  baissent sur 2 seeds ou plus dans une boîte.
- **C2** : aurochs en forêt à l'an 30 **entre −20 % et +35 %** sur 4/4 (l'aurochs ne change pas de demande ; il ne
  perd que le fourrage que le cerf ne gaspille plus). Réfutée hors.
- **C3** : le critère du CADRAGE §37.3 reste tenu sur **8/8**. Réfutée s'il manque une boîte.
- **C4** : aurochs en prairie à l'an 30 **à ±10 %** sur 4/4 (le cerf y prend peu).
- Les compteurs d'énergie concordent (la demande et la satiété changent ensemble).

**Seuil** : C1 et C3 tenues → gardé, T0 refigé ; C3 réfutée → à l'utilisateur ; C1 réfutée → lecture par mois avant
toute décision.

**Mesuré** (Pi, `e58d29c` contre B `d222f00`, boîtes de HAB (b), 30 ans, finies le 2026-11-30 à 10 h 46,
heure de Paris ; `out/hiv1c/`, `out/hiv1c/hiv1c.py`). Cerfs / aurochs en forêt, puis
aurochs en prairie, à l'an 30, écart à B :

| boîte | 42 | 7 | 1337 | 2024 |
|---|---|---|---|---|
| mixte | −16 % / −25 % ; +1 % | +52 % / +5 % ; −3 % | +67 % / +33 % ; +3 % | +11 % / −5 % ; −1 % |
| échangée | +54 % / +21 % ; −3 % | −16 % / −23 % ; −1 % | +26 % / +1 % ; −5 % | −6 % / +8 % ; +2 % |

- **C1** : **réfutée dans la boîte échangée** (baisse sur 7 et 2024) ; mixte 2/4 au-dessus de +15 %, une baisse (42).
- **C2** : **réfutée** (6/8 dans la fourchette ; −25 %, −23 %).
- **C3** : **tenue, 8/8** (le critère du CADRAGE §37.3 reste atteint partout).
- **C4** : **tenue, 8/8** (−5 à +3 %).
- Compteurs d'énergie : égaux à 5·10⁻⁹ près.

**Lecture par mois et sur dix ans** (seuil : C1 réfutée). L'an 30 est un seul relevé d'une grandeur qui oscille (règle
8) : sur 42 mixte et 7 échangée, cerfs et aurochs de forêt baissent ensemble, signe d'une phase. Moyenne des ans 21-29,
écart à B, cerfs en forêt : mixte +23 %, +31 %, +23 %, +12 % ; échangée +26 %, +1 %, +31 %, −9 % ; aurochs en forêt
entre −6 % et +23 % sur 8/8. **Ce qui reste** est un effet réel sur la boîte échangée de 7 et de 2024, celles où les cerfs
vivent surtout en prairie, au contact des aurochs sur l'herbe : cerfs en prairie −23 % et −16 %, aurochs en prairie +13 %
et +9 %. Par mois (ans 21-29), au creux de la fin d'hiver, la satiété des aurochs chez eux monte (7 : 0,42 → 0,50 et
0,24 → 0,30 ; 2024 : 0,50 → 0,55) et ce qui nourrit les cerfs en prairie baisse (0,39 → 0,36, 0,30 → 0,27). Le mécanisme :
le partage est **proportionnel aux demandes** (HAB (b)) ; quand le fourrage manque, le cerf qui demande moins reçoit une
part moindre, et l'aurochs, dont la demande ne change pas, prend la différence. Avant HIV-1c, le cerf d'hiver tirait de
son gaspillage un poids dans le partage.

**Ce que j'ai pu manquer** : la pondération du partage par la demande est un choix de HAB (b), non sourcé ; au creux, un
cerf rationné voudrait plus que son appétit d'hiver ne le dit, ce que la demande ne voit pas. C'est le même voisin que
« l'aurochs prend l'herbe le premier » (le régime du cerf quand l'herbe manque, chantier à part, CADRAGE §39). Aucun
prédateur ni humain ; une seule boîte par seed.

**Décision de l'utilisateur** (2026-11-30, CADRAGE §40) : HIV-1c gardé ; T0 refigé à `e58d29c` (rejeu : diffère dès le jour 1 sur 9/9, attendu ; précédent
`out/j0/t0_avant_hab_b/`, `51f2259`) ; le partage au prorata
de la demande rejoint le chantier du régime du cerf quand l'herbe manque. HIV-1c clos.
