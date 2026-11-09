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
