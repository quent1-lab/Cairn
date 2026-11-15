# REP — la reproduction du cerf selon sa condition

Passé à la porte le 2026-11-13 (règle 11, type B). Point de départ : L50 (`L50.md`, contre-lecture,
point 4) : au plateau, le gibier est tenu par une faim de fin d'hiver qui tue 15-20 % des adultes par an ;
Rùm, tenu par sa nourriture et sans prédateur, régule par la reproduction (~3 %/an de morts d'adultes).

## Lecture du code (`67aaa11`)

`herd_life_tick` (`crates/sim/src/fauna.rs`, l. 1142-1218) : au rut, une part `c` des subadultes mûrit,
et les adultes conçoivent `adultes × 0,45 × c`. La reproduction répond donc deux fois, **linéairement**,
aux réserves du jour du rut ; la faim tue les adultes sous `c` = 0,2 et les jeunes sous 0,5. Aucun seuil :
une biche à 0,8 de réserves conçoit à 80 % du taux d'une biche grasse.

## Porte, type B

1. **Phénomène réel et sourcé ; écart mesuré** — **passe.** Rùm : à forte densité, première mise bas
   retardée de 3 à 4 ans, fécondité et survie d'hiver des faons en baisse (`SOURCES.md`, « Domaine vital
   et densité »). Albon, Mitchell & Staines 1983 : à forte densité, les biches conçoivent à un poids plus
   élevé, les allaitantes plus touchées. Mesuré sur L50 (`out/l50/*.csv`, code de L50, ans 30-49,
   colonne `greenup_c`) : condition au rut moyenne **0,83-0,93 en forêt** (min annuel 0,66-0,84),
   0,84-0,96 en taïga. La reproduction ne freine que de 7 à 17 % par facteur (≈ 15-30 % sur les
   naissances), pendant que la faim de fin d'hiver tue les adultes : le canal de Rùm est presque fermé.
2. **Entrées sourcées en fourchette** — **ne passe pas.** L'entrée du correctif est la forme de la courbe
   « réserves → conception » (et « réserves → maturation ») : un seuil, une pente. `sourceur`
   (2026-11-13) : aucune courbe poids → gestation de biches sauvages, aucun taux de Rùm à deux densités,
   aucun poids seuil, aucune perte de poids d'hiver de biches sauvages pour relier poids et réserves
   `c`. Seuls chiffres : élevage néo-zélandais (gestation 52 % à 60 kg, 90 % à 105 kg ; puberté à 65 kg,
   65-70 % du poids adulte), hors régime (biches nourries) et sans passage du poids à `c`.
3. **Contre le statu quo** — non jugeable sans 2 : on ne sait pas si la droite `c` sort d'une fourchette
   qu'on n'a pas.

**Verdict : la porte ne passe pas** (condition 2). Pistes de sources non lues : Clutton-Brock, Major &
Guinness 1985 ; Clutton-Brock, Albon & Guinness 1987-1988 ; Guinness, Clutton-Brock & Albon 1978
(survie des faons 1971-1976) ; Coulson et al. 1997 (PDF d'Édimbourg) ; Loison & Langvatn 1998 (Norvège) ;
le livre de 1982 (Clutton-Brock, Guinness & Albon).

## Ce que j'ai pu manquer

- La réponse de la reproduction dépend autant de **quand** on lit `c` que de la courbe : au rut, après la
  recharge d'été, les réserves sont hautes même là où l'hiver tue. Si le creux d'hiver et le rut ne se
  voient pas, aucune courbe au rut ne régulera ; le mécanisme manquant pourrait être la **survie d'hiver
  des faons** (premier tué à Rùm après la fécondité), que le modèle lie au même `c` de troupeau que les
  adultes (seuils 0,5 et 0,2).
- Âge à la première mise bas : 2 ans dans le modèle repu (test `repus_les_cerfs…`), 3 ans en général à
  Rùm (habitat pauvre) ; non comparé au plateau de L50, où une part `c` ≈ 0,85 des subadultes mûrit.

## Décision de l'utilisateur (2026-11-13)

Un second tour de `sourceur` ; s'il ne trouve rien, faire le chantier quand même, sur des valeurs
cohérentes simulées aux deux bouts, et tester. Second tour : rien sur la courbe poids → conception ;
seule source lue, Coulson et al. 1997 (`SOURCES.md`) : survie du premier hiver des faons de Rùm 69 %,
0,90-0,92 à faible densité locale contre 0,46-0,66 à forte ; c'est elle, d'après les auteurs, qui régule.

## Témoin (L50, `out/l50/*.csv`, code de `bcb8ca5`, ans 30-48, médianes annuelles, hors prédation)

| run | faim des adultes %/an | fond adultes | faim des faons % | fond faons | faons au pic / adulte | condition au rut |
|---|---|---|---|---|---|---|
| forêt 1337 | 9,6 | 3,0 | 15,5 | 8,2 | 0,34 | 0,87 |
| forêt 2024 | 12,3 | 3,0 | 31,3 | 7,9 | 0,32 | 0,85 |
| forêt 42 | 7,9 | 3,0 | 34,8 | 7,9 | 0,33 | 0,83 |
| forêt 7 | 12,5 | 3,0 | 27,2 | 8,3 | 0,35 | 0,93 |
| taïga 1337 | 12,8 | 3,0 | 19,0 | 8,3 | 0,37 | 0,96 |
| taïga 2024 | 9,3 | 3,7 | 20,9 | 8,5 | 0,36 | 0,84 |
| taïga 42 | 17,2 | 3,1 | 26,7 | 8,6 | 0,36 | 0,92 |
| taïga 7 | 16,1 | 3,9 | 23,6 | 8,4 | 0,33 | 0,90 |

(Faons au pic rapportés aux adultes et subadultes ; plafond du modèle 0,45. Taïga : cerf et renne mêlés.)

**Lecture.** La survie du premier hiver des faons du modèle (57-76 % hors loups) est **dans** la
fourchette de Rùm (46-92 %) : le canal de Coulson existe déjà. Ce qui sort, c'est la **faim des
adultes** : 8-17 %/an contre ~3 % de morts toutes causes à Rùm. La reproduction ne réduit pas la
dépense des mères : **le code n'a pas de coût de la lactation** (`fauna.rs` : l'entretien du troupeau
ne dépend pas des faons ; `grep lact` vide). À Rùm, c'est le lien : les biches qui ont allaité
(« milk hinds ») sont maigres à l'automne et conçoivent moins (Albon 1983, qualitatif) ; une biche
qui perd son faon garde ses réserves et passe l'hiver.

## Trois mécanismes possibles (un seul à la fois)

1. **Une courbe de conception à seuil** au rut. Au rut, la condition est à 0,83-0,93 : une courbe
   « cohérente » (seuil entre 0,5 et 0,7) n'y change rien ; seule une courbe raide vers 0,85-0,9 agirait,
   et ce serait régler la courbe sur le résultat (règle 10). Prédiction : effet faible.
2. **Le coût de la lactation** (mécanisme absent par construction, type B) : une mère qui allaite
   dépense plus de juin à l'automne, arrive maigre au rut et conçoit moins, alors qu'une mère qui a perdu
   son faon se refait. La boucle de Rùm sort de l'usage (règle 10) au lieu d'une courbe posée. Entrée :
   le surcoût d'énergie de la lactation de la biche, à sourcer (l'élevage de cerfs le documente bien).
3. **Les réserves des faons à part** de celles du troupeau. Le canal existe déjà en ordre de
   grandeur ; il n'explique pas la faim des adultes.

**Recommandation** : 2, la lactation, puis la courbe de conception seulement si la boucle ne suffit pas.

## Décision de l'utilisateur (2026-11-13) : la lactation

Le chantier porte sur **le coût de la lactation** (mécanisme 2). Sources : `SOURCES.md`, « Coût de la
lactation de la biche ».

## REP-1 — le coût de la lactation : conception

**Porte, type B.** (1) Le phénomène est réel (« presque deux fois » l'entretien ; Rùm : la lactation coûte,
la gestation peu) ; son absence se lit dans le code. (2) Fourchette : surcoût **+50 à +100 %** de
l'entretien de la mère, sur **116 à 190 jours** (sevrage de septembre, Loudon 1984 ; lactation de 190 j et
plus, Arman 1974). (3) Statu quo : surcoût 0, **hors** de la fourchette : toute valeur dedans est plus
proche du réel. **La porte passe** ; le banc mesure l'impact, il ne décide pas de garder le mécanisme
(sauf pathologie : extinction, ou sens contraire aux deux bouts).

**Le changement.** Par troupeau, la dépense devient `m · (1 + L · jeunes / effectif)` tant que la saison
des naissances date de moins de `T` jours (`since_birth_season`), puis `m` : une mère par faon vivant,
donc une mère qui perd son faon cesse de payer (« elle se refait »). La taille des réserves (85 jours
d'entretien) ne change pas. Cerf seul (`Species::lactation`, comme `appetite_drop`) ; renne, aurochs et
gazelle sans coût (rien de sourcé).

**Choix non sourcés** (écrits) : surcoût constant sur `T` (le lait réel culmine vers 40 jours puis
décroît ; la constante sur une durée courte et celle sur une durée longue encadrent l'intégrale) ;
**ingestion inchangée** (la biche réelle mange plus en lactation, chiffre introuvable : c'est le bout fort
de l'effet) ; la gestation reste gratuite (faible, Clutton-Brock 1989).

**Bouts** : bas `L` = 0,5, `T` = 116 j ; haut `L` = 1,0, `T` = 190 j.

**Grandeur visée par le test rouge.** Troupeau à la nourriture d'entretien (`f = m`), un faon pour
quatre têtes : sur `T` = 116 j à `L` = 0,5, les réserves baissent de `0,5 × 0,25 × 116 / 85` = **0,17**
(± 0,02) ; sans faon, de 0. Sans le changement, le test échoue (0 au lieu de 0,17).

**Régime du banc.** Celui de L50 : `cap_nature` forêt, grande scène en boîte, avec loups, départ j135,
**20 ans**, seeds 42, 7, 1337, 2024 (forêt : le cerf seul) ; Pi ; témoin = les 20 premières années de L50
(même code de simulation que `main` hors ce changement : déterminisme, vérifié par `cmp` des CSV d'une
année avant la série). Jugé sur les **ans 11-20** (plateau dès la décennie 2), médianes annuelles par
run ; taïga non passée (cerf et renne mêlés, le renne sans coût).

**Prédictions** (écrites avant ; témoin forêt ans 30-48 : faim des adultes 7,9-12,5 %/an, condition au
rut 0,83-0,93, faons au pic par adulte 0,32-0,35 ; le témoin des ans 11-20 se relira avant le banc) :

| grandeur, ans 11-20 | bas (0,5 ; 116 j) | haut (1,0 ; 190 j) | réfuterait |
|---|---|---|---|
| P1 condition au rut | −0,03 à −0,10 contre le témoin, 4/4 | −0,08 à −0,20, 4/4 | baisse < 0,02 au bout haut (le coût ne touche pas le rut) |
| P2 faons au pic par adulte | −5 à −20 %, 4/4 | −15 à −40 %, 4/4 | hausse sur 3/4 |
| P3 faim des adultes %/an | sens **non prédit** : ±30 % | sens non prédit | — (voir ci-dessous) |
| P4 densité médiane du carré | −0 à −20 % | −10 à −40 % | extinction du cerf, ou hausse sur 4/4 |

P3 n'a pas de sens prédit, et c'est l'enjeu : moins de naissances veut dire moins de bouches l'hiver
suivant, mais une condition plus basse en automne veut dire plus de faim en fin d'hiver à densité égale.
**Seuil écrit** : la faim des adultes ne se dit « vers Rùm » que si elle baisse d'au moins 30 % aux deux
bouts sur 3 seeds sur 4 ; elle se dit « contre » si elle monte d'au moins 30 % aux deux bouts sur 3/4 ;
entre les deux, « sans effet lisible ». Dans les trois cas le mécanisme reste (porte passée) ; seul le
sens de la suite change (« contre » ou « sans effet » : la courbe de conception ou les réserves des faons
redeviennent candidates).

## Pré-mortem (contradicteur, 2026-11-13) et réponses

1. **Le faon est compté deux fois — accepté, et il renverse la porte.** Le faon est une tête entière dès
   sa naissance : il broute sa ration (`GRAZE_PER_HEAD × effectif`) et paie l'entretien `m`. La paire mère
   + faon coûte déjà **2 m** au troupeau ; la source donne 45-70 MJ pour la paire contre ~25 pour la biche
   seule, soit **1,8 à 2,8** fois. **Le statu quo est dans la fourchette** : la condition 3 de la porte
   tombe, REP-1 tel qu'écrit ajouterait 2,5 à 3 m. Le coût de la paire existe ; ce que le modèle n'a pas,
   c'est **qui le paie** : le faon mange au troupeau, la mère ne puise pas dans ses réserves.
2. **Coût brut contre statu quo net — accepté.** Sans ingestion des allaitantes, la fourchette nette n'est
   pas connue ; sans objet après le point 1.
3. **Le troupeau moyen dilue le mécanisme — accepté, c'est le fond.** Avec une condition unique par
   troupeau, que la mère paie par son lait ou que le faon broute, la dépense tombe sur la même réserve
   moyenne : les deux écritures sont presque équivalentes. Le « elle se refait » de Rùm repose sur
   l'**hétérogénéité** entre biches suitées et biches sans faon, que le troupeau moyen ne peut pas porter.
4. à 8. **Acceptés** (bouts qui mesurent deux mécanismes, 4/4 et dispersion du témoin, loups compensateurs,
   test à ration pleine, témoin des ans 11-20) ; sans objet tant que le mécanisme n'est pas reposé.

**Verdict.** REP-1 tel qu'écrit ne passe plus la porte (statu quo dans la fourchette, une fois le faon
compté). Le mécanisme manquant est structurel : **deux réserves par troupeau**, celle des mères suitées et
celle des autres (axe du contradicteur), pour que la conception et la faim d'hiver distinguent les biches
qui ont allaité. Décision de l'utilisateur à prendre. Aucun code touché.

## Décision de l'utilisateur (2026-11-13) : deux réserves par troupeau (REP-2)

## REP-2 — les mères suitées ont leurs réserves

**Référence.** Froy et al. 2016 (Rùm, 636 biches, 43 ans, `SOURCES.md`) : élever un faon jusqu'en
octobre coûte **−36,7 % de fécondité** l'année suivante et **−6,5 % de survie d'hiver**. Ces deux
chiffres **valident** (règle 10) ; ils n'entrent pas dans le modèle.

**Porte, type B.** (1) Réel et mesuré à Rùm (Froy) ; absent par construction : une réserve par troupeau,
toutes les biches identiques. (2) L'entrée est la **dépense de lait**, sourcée en fourchette (ci-dessous).
(3) Statu quo : aucune différence entre biches suitées et non suitées, hors de Froy ; toute valeur de
la fourchette crée la différence. **Passe**, sous réserve du pré-mortem.

**Le mécanisme.**
- Deux réserves : `condition` (adultes sans faon, subadultes) et `nursing_condition` (mères suitées et
  leurs faons). `mothers` : nombre de mères suitées.
- À la mise bas, tout le troupeau se fond en une réserve (moyenne pondérée), puis les mères (autant que
  de petits à naître, au plus les adultes) en sortent avec la même valeur.
- Entretien de la réserve des mères, par tête (mère ou faon) : `m · (1 + L(t) · faons / (mères + faons))`.
  Le faon reste une tête qui broute sa ration (statu quo) ; la mère paie en plus le lait. Une mère dont
  le faon meurt cesse de payer (« elle se refait »), mais garde sa réserve jusqu'à la mise bas suivante :
  c'est ce qui porte l'effet jusqu'au rut et à l'hiver.
- Au rut : conceptions `mères · 0,45 · c_mères + (adultes − mères) · 0,45 · c_autres` ; maturation des
  subadultes sur `c_autres`. Faim : mères et faons sur `c_mères` (seuils 0,2 et 0,5), les autres sur
  `c_autres`.
- Scission : la fille reçoit la moitié des mères et les deux réserves ; fusion : moyennes pondérées.
- Cerf seul (`Species::lactation`), comme `appetite_drop`.

**L(t), la dépense de lait en part de l'entretien de la biche.** Lait au pic (jours 0-35) 1,5-2,2 kg/j
(Loudon 1984 ; 2-2,5 L/j, AgResearch), 0,5-1 kg/j au sevrage ; énergie du lait tirée de sa composition
(Arman 1974 : 8,5-13,1 % de lipides, 21-27 % de MS), **5,8-7,8 MJ/kg** (coefficients standard
39,3 / 24,5 / 16,5 kJ/g pour lipides, protéines, lactose ; protéines et lactose non sourcés pour la biche :
7-8 % et 4-5 %, choix) ; rendement de l'EM en lait **0,6-0,7** (valeur des ruminants, à sourcer) ;
entretien d'une biche de 120 kg 24,7 MJ EM/j (DEER NZ). D'où `L` au pic = lait × énergie / rendement /
entretien, puis décroissance linéaire jusqu'au sevrage `T` :

| bout | L au pic | L au sevrage | T | intégrale (m · jours) |
|---|---|---|---|---|
| bas | 0,50 (1,5 kg, 5,8 MJ, 0,7) | 0,17 (0,5 kg) | 116 j | ≈ 38 |
| haut | 1,16 (2,2 kg, 7,8 MJ, 0,6) | 0,53 (1 kg) | 190 j | ≈ 160 |

Contrôle de cohérence (pas une entrée) : la paire mère + faon coûte en moyenne 2,2 à 2,4 m dans le modèle
au pic, contre 1,8-2,8 fois l'entretien de la biche (DEER NZ) : dedans.

**Choix non sourcés** : ingestion de la mère inchangée (la biche réelle mange plus : bout fort de l'effet) ;
le faon broute sa ration entière dès sa naissance (statu quo, limite écrite) ; la gestation reste gratuite ;
la fonte de toutes les réserves à la mise bas.

**Observation d'abord** (commit d'observation seule, témoin reproduit au bit près) : par bout, au rut
`c_mères` et `c_autres`, au 1er décembre et au minimum d'hiver idem ; conceptions par mère et par non-mère
(le rapport est le chiffre de Froy) ; faim des mères et des autres adultes en hiver ; mortalité totale des
adultes par cause (faim, fond, loups) ; faim des faons d'été et d'hiver séparée.

**Régime du banc.** Celui de L50, forêt × 42, 7, 1337, 2024, boîte, avec loups, j135, **20 ans** ; témoin
= la même série au code de `main` (rejouée : les colonnes nouvelles n'existent pas dans L50) ; jugé sur les
ans 11-20, médianes annuelles par run, **4/4 dans le même sens** (règle 7), et contre la dispersion
interannuelle du témoin, relevée avant de fixer les seuils.

**Prédictions** (écrites avant ; à resserrer sur le témoin des ans 11-20) :

| grandeur, ans 11-20 | bas | haut | réfuterait |
|---|---|---|---|
| Q1 `c_mères` − `c_autres` au rut | −0,03 à −0,10 | −0,10 à −0,30 | écart < 0,02 au bout haut |
| Q2 conceptions par mère ÷ par non-mère (Froy : 0,63) | 0,90-0,97 | 0,65-0,90 | ≥ 0,98 au bout haut |
| Q3 faim d'hiver des mères ÷ des autres adultes | > 1 | > 1 | < 1 sur 4/4 |
| Q4 faim des adultes, tous (témoin L50 ans 30-48 : 7,9-12,5 %/an) | sens non prédit | sens non prédit | — |
| Q5 densité médiane du carré | 0 à −15 % | −5 à −30 % | extinction, ou hausse 4/4 |

Q4 garde son seuil écrit : « vers Rùm » si la faim des adultes baisse d'au moins 30 % aux deux bouts sur
4/4, « contre » si elle monte d'autant, sinon « sans effet lisible » ; jugée aussi sur la mortalité totale
des adultes et les prises de loups (une baisse de la faim compensée par les loups n'est pas Rùm).
Le mécanisme reste dans tous les cas (porte), sauf extinction.

## Pré-mortem de REP-2 (contradicteur, second et dernier tour, 2026-11-13) et réponses

1. **`herd_condition_step` divise le lait par `1 + x`** — accepté : le lait se retire à part, au taux
   `1 / (R · m)` (soit `L · faons par mère / 85` par jour). Test rouge écrit (ci-dessous).
2. **Le faon payé deux fois au bout haut** (paire `2 + L` : jusqu'à 3,16 m au pic) — accepté : `L` au pic
   est **borné par la paire** (≤ 2,8 m, DEER NZ), donc ≤ 0,8. Le faon qui boit au lieu de brouter est un
   autre changement (limite écrite, chantier à part).
3. **Le bout haut mêle prairie et forêt** — accepté : le pic sourcé en pâture de colline (1,5 kg) fait le
   bout bas ; le bout haut est tenu par la borne de la paire (0,8). `L` indépendant de la nourriture de la
   mère : choix, bout fort de l'effet (axe : un lait qui suit ce que la mère trouve).
4. **Les faons paient le lait** — accepté : les faons restent sur la réserve des **autres** (statu quo) ;
   seules les mères paient. Q6 ajoutée (survie du premier hiver des faons).
5. **Q2 ≠ Froy** — accepté : relever la part de mères encore suitées au rut ; Q2 juge un produit (écart
   de réserves × pente linéaire non sourcée de la conception) : un Q2 raté réfute l'un ou l'autre.
6. **Scission, champ, gestation** — accepté : les mères suivent la part tirée `f` ; `merge_into`,
   `split` et la remise à l'échelle du champ, `apply_kills`, la bête seule : mêmes règles ; deux gestations
   (`pregnant` des autres, `pregnant_nursing` des mères), chacune ôtée à la mortalité de sa réserve ;
   invariant `mères ≤ adultes` testé.
7. **Les deux bouts testent deux canaux** — accepté, écrit : le bas sèvre 16 j avant le rut (canal :
   conception) ; le haut déborde de 58 j sur l'hiver (canal : conception et entrée en hiver). Q4 se lit par
   bout, le seuil « aux deux bouts » ne vaut que pour un même sens.
8. **Loups par réserve** — les loups ne choisissent pas dans le troupeau (prise à proportion des têtes) :
   sans objet dans ce modèle (limite écrite).
- Intégrales recalculées avec le plateau des jours 0-35 : **45** (bas) et **131** (haut) m·jours.
- Taille de la réserve (85 jours d'entretien contre 10-15 kg de graisse) : axe noté, non traité ici.

**Ce que le calcul dit avant le banc.** À ration pleine (`f` = 1), le troupeau regagne
`(1 − m) / (85 m)` ≈ 0,0082 par jour : plus que le lait du bout bas (≤ 0,0059) et à peine moins que le pic
du haut (0,0094). **Les mères bien nourries ne perdent rien** ; l'effet se concentre sur les troupeaux qui
trouvent moins de ~90 % de leur ration (13-19 % des cerfs sur L50, à 60-70 %) : là, au bout bas, les mères
perdent ~0,38 de réserves d'ici le sevrage. Q1 en moyenne reste donc modeste ; on relève aussi Q1 sur les
seuls troupeaux sous 0,9 de satiété d'été.

**Mécanisme révisé** : mères seules sur `nursing_condition` ; faons, subadultes et adultes sans faon sur
`condition`. `L` : plateau au pic jusqu'au jour 35, puis linéaire jusqu'au sevrage, payé par faon vivant.
À la mise bas, les nouvelles mères prennent la réserve moyenne de celles qui ont conçu (`pregnant_nursing`
au taux `c_mères`, `pregnant` au taux `c_autres`), le reste du troupeau garde le reste (réserve totale
conservée).

| bout | L au pic (j 0-35) | L au sevrage | sevrage | intégrale | canal |
|---|---|---|---|---|---|
| bas | 0,50 | 0,17 | 116 j | 45 m·j | conception |
| haut | 0,80 (borne de la paire) | 0,53 | 190 j | 131 m·j | conception et entrée en hiver |

**Q6** survie du premier hiver des faons (témoin 57-76 % hors loups) : réfute sous 46 % (bas de Coulson)
aux deux bouts.

**Test rouge** (`la_lactation_vide_les_reserves_des_meres_seules`) : 100 cerfs, 25 mères et 25 faons,
réserves 0,8, nourriture d'entretien, 116 jours depuis la saison : `c_mères` baisse de 45 / 85 = 0,53
(± 0,02), `c_autres` de 0 (± 0,01) ; sans faon, les mères ne perdent rien. Neutralisé (pas de lactation),
il doit échouer.

## Témoin des ans 11-20 (L50 forêt, `out/l50/`, code de `bcb8ca5`, lu avant le banc)

Lecture : `rep.py 10 20` (médianes annuelles par run ; faim et fond des adultes en part des adultes et
subadultes, survie des faons hors loups = 1 − (faim + fond) / pic, prédation en têtes par adulte).

| run | faim des adultes | (min-max annuel) | survie des faons | faons au pic / adulte | condition au rut | densité du carré | loups / adulte |
|---|---|---|---|---|---|---|---|
| forêt 1337 | 9,6 % | 6,4-31,1 | 78 % | 0,36 | 0,94 | 21 /km² | 8,9 % |
| forêt 2024 | 13,9 % | 1,0-24,9 | 56 % | 0,32 | 0,86 | 67 | 3,0 % |
| forêt 42 | 1,5 % | 0,5-30,8 | 59 % | 0,31 | 0,83 | 26 | 9,5 % |
| forêt 7 | 13,2 % | 1,6-32,1 | 64 % | 0,35 | 0,90 | 64 | 3,0 % |

La faim des adultes varie de 0,5 à 32 % d'une année à l'autre dans un même run : le seuil de ±30 % sur la
médiane de Q4 est **dans le bruit** ; Q4 se lira sur le sens, 4/4, et comme non concluant sinon.

## Banc REP-2 (lancé le 2026-11-13 à 10 h 45, heure de Paris ; Pi)

Binaires figés : `out/bin/rep2-bas/` = `9e19490` (0,50 → 0,17, 116 j), `out/bin/rep2-haut/` = `6f1a4df`
(branche `rep2-haut`, 0,80 → 0,53, 190 j) ; témoin `out/bin/l50/` (`bcb8ca5`). `cap_nature <seed> foret 20
… 16 boite`, seeds 42, 7, 1337, 2024, 4 en parallèle, scopes 1 700 Mo ; sorties `out/rep/`. Contrôle de
déterminisme : forêt 42, 1 an, binaire du témoin rejoué contre les premières lignes de L50 : **identique au bit près** (73 lignes). Le contrôle
« steppe sans cerf, bit à bit » a été arrêté (la recherche du carré en steppe bloquait la série) : non fait.

## REP-2 — mesuré (Pi, fini le 2026-11-13 à 15 h 15 ; `out/rep/`, lecture `rep.py 10 20`)

Régime : forêt (cerf seul), boîte de 1 024 km², avec loups, départ j135, ans 11-20, médianes annuelles
par run ; témoin = L50 (`bcb8ca5`). Faim et fond en part des adultes et subadultes par an ; la faim des
mères est rapportée à leur effectif moyen (elles se renouvellent à chaque mise bas, d'où des valeurs > 1).

| run | variante | faim des adultes | faim des mères | faim des autres | c au rut mères / autres | conceptions mère ÷ autre | survie des faons | densité |
|---|---|---|---|---|---|---|---|---|
| 1337 | témoin | 9,6 % | — | — | 0,94 | 1 | 78 % | 21 |
| 1337 | bas | 10,6 % | 11,7 % | 10,0 % | 0,82 / 0,93 | 0,88 | 79 % | 15 |
| 1337 | haut | 13,6 % | 20,3 % | 10,0 % | 0,71 / 0,96 | 0,74 | 80 % | 16 |
| 2024 | témoin | 13,9 % | — | — | 0,86 | 1 | 56 % | 67 |
| 2024 | bas | 14,4 % | 42 % | 4,9 % | 0,53 / 0,81 | 0,67 | 63 % | 64 |
| 2024 | haut | 19,5 % | 104 % | 1,4 % | 0,42 / 0,97 | 0,50 | 89 % | 35 |
| 42 | témoin | 1,5 % | — | — | 0,83 | 1 | 59 % | 26 |
| 42 | bas | 4,8 % | 12,6 % | 1,3 % | 0,75 / 0,90 | 0,84 | 75 % | 23 |
| 42 | haut | 17,0 % | 66 % | 1,1 % | 0,51 / 0,93 | 0,57 | 86 % | 24 |
| 7 | témoin | 13,2 % | — | — | 0,90 | 1 | 64 % | 64 |
| 7 | bas | 13,0 % | 20 % | 9,9 % | 0,73 / 0,92 | 0,83 | 67 % | 60 |
| 7 | haut | 15,4 % | 76 % | 0,6 % | 0,56 / 0,98 | 0,68 | 89 % | 32 |

Faons par mère au rut : 0,98-1,02 (bas), 1,00-1,19 (haut : des mères mortes laissent des orphelins).

**Prédictions.**
- **Q1** (écart de réserves au rut) : bas −0,11 à −0,28, haut −0,25 à −0,55, 4/4 — **tenue en sens, plus
  forte que prévu** (prévu −0,03 à −0,10 et −0,10 à −0,30). Le calcul d'avant le banc sous-estimait la
  part des troupeaux sous 90 % de leur ration.
- **Q2** (conceptions mère ÷ autre ; Froy 0,63) : bas 0,67-0,88, haut 0,50-0,74 : **Froy est entre les
  deux bouts** sur 2/4 seulement (2024 et 42 ; sur 1337 et 7, les deux bouts sont au-dessus). Corrigé à la
  contre-lecture : Q2 redit Q1 (conception linéaire en réserves), il ne valide rien d'indépendant.
- **Q3** (faim d'hiver des mères ÷ des autres) : > 1 sur 4/4 aux deux bouts — tenue. Mais la **grandeur**
  est fausse : Froy donne 6,5 points de survie d'hiver en moins pour les mères ; le modèle en donne 1,7 à
  37 points au bout bas, 10 à 100 au bout haut. **Les mères meurent là où les biches de Rùm survivent.**
- **Q4** (faim de tous les adultes, « vers Rùm » si −30 % aux deux bouts sur 4/4) : bas +10 %, +4 %,
  ×3,2, −2 % ; haut +42 %, +40 %, ×11, +17 % : **pas vers Rùm** ; au bout haut, hausse sur 4/4.
- **Q5** (densité) : bas −28 %, −5 %, −11 %, −6 % (prévu 0 à −15 % : 3/4 dedans) ; haut −25 %, −49 %,
  −8 %, −50 % (prévu −5 à −30 % : 2/4) ; aucune extinction.
- **Q6** (survie des faons, réfute sous 46 %) : 63-80 % (bas), 80-89 % (haut) : tenue ; elle monte avec la
  densité qui baisse.

**Lecture.** La conception répond comme à Rùm ; la faim d'hiver, non : le modèle fait payer le lait à la
mère quoi qu'elle trouve, jusqu'à la tuer. Les sources disent l'inverse : une biche restreinte produit
moins de lait (0,97 kg/j contre 1,4-2,0, Arman 1974 ; biches ibériques à 50-60 % des besoins, Wildl. Biol.
2003) — **c'est le faon qui paie** (croissance, survie), pas la mère. Le défaut suivant est donc un lait
indépendant des réserves de la mère (axe 1 du second pré-mortem), choix écrit d'avance comme « bout fort ».

**Ce que j'ai pu manquer.**
- Q4 mêle deux effets de sens contraires (moins de faons à nourrir, plus de mères affamées) ; tant que le
  second est faux par construction, Q4 ne dit rien de la régulation de Rùm.
- Deux pics de rut par an sur 2024 et 7 (deux lignes de rut : latitude des troupeaux) : agrégés.
- Les faons orphelins vivent sans mère sur la réserve des autres : sans effet ici, à regarder si la mort des
  mères reste forte.
- La taïga (renne sans lactation) et les humains ne sont pas passés.

## Contre-lecture de REP-2 (contradicteur, 2026-11-13) et réponses

1. **« Froy entre les bouts sur 4/4 » est faux** — accepté : 2/4 ; Q2 se confond avec Q1 (corrigé
   ci-dessus). La conception ne se dira juste qu'une fois la mort des mères corrigée.
2. **D'autres explications de la mort des mères** :
   - (a) **ration identique, surplus perdu** — accepté, et c'est la plus forte. Sur 2024 haut, jour 5 500 :
     satiété 0,71 (> m = 0,59), autres à 0,997 (plafond), mères à 0,64. Le troupeau trouve plus que son
     entretien ; les pleines n'en font rien, les mères se vident. Le choix « ingestion inchangée » (la biche
     qui allaite ne mange pas plus) en est la cause autant que le lait.
   - (b) **réserve commune sous un seuil** — accepté comme biais nommé, non mesuré : toutes les mères d'un
     troupeau franchissent 0,2 ensemble.
   - (c) **indicateur à 104 %** — accepté ; recalculé par cohorte, comme Froy (`cohorte.py`, rut → mise bas
     suivante ; mères : toutes causes ; autres : faim seule) :

     | run | bas : survie des mères / faim des autres | haut |
     |---|---|---|
     | 1337 | 0,86 / 7 % | 0,82 / 7 % |
     | 2024 | 0,62 / 4 % | 0,32 / 1 % |
     | 42 | 0,84 / 1 % | 0,58 / 1 % |
     | 7 | 0,77 / 10 % | 0,44 / 0 % |

     Écart de survie mères − autres (Froy : −6,5 points) : bas −7 à −34, haut −11 à −67. Le constat tient,
     la grandeur est moindre que « 104 % ».
   - (d) **sevrage tardif du bout haut** — accepté : son lait couvre la fenêtre où meurent les mères.
   - (e) **lait plus grand que la réserve** — accepté : 131 m·j au bout haut contre 85 de réserve.
3. **Fonte à la mise bas** — vérifié : pas de cliquet, la nouvelle cohorte repart à ~0,96.
4. **Garder sur `main`** : les deux réserves, l'observation et le bout bas (plus proche de Froy que le
   statu quo sur 3/4 pour la survie, 4/4 pour la conception) ; le bout haut reste sur sa branche. Le bas
   est un bout, pas une valeur choisie. 2024, le run le plus dense, est l'exception (−34 points).
5. **La suite** — accepté : un lait qui baisse avec les réserves de la mère, sans que personne ne paie,
   rendrait la lactation gratuite dans les troupeaux maigres (faciliter, règle 10). Le faon doit payer :
   sa survie suit le lait reçu. Et l'ingestion de la mère (2a) est à sourcer avant. Prédictions à écrire
   alors : écart de survie à Froy sous 15 points sur 4/4 ; survie des faons en baisse dans les troupeaux
   sous 0,9 de satiété ; réfuté si la survie des faons ne baisse pas.
6. **Régime** — accepté (règle 2) : la satiété du carré est de 0,71-0,80 toute l'année ; tout le carré vit
   sous 0,9, pas 13-19 % des cerfs. Le pari « les mères bien nourries ne perdent rien » visait un régime que
   le banc n'avait pas.

## Décision de l'utilisateur (2026-11-13) : l'ingestion d'abord (REP-3a)

## REP-3a — la mère qui allaite mange plus

**Porte, type B.** (1) Réel : les biches allaitantes pâturent plus longtemps (jusqu'à +2 h/j ; Rùm,
qualitatif), les caribous allaitants mangent plus sans couvrir leur dépense (Barboza & Parker 2006 ;
Denryter 2020) ; absent par construction : la mère demande la même ration que les autres. (2) Fourchette
de la **part du lait couverte par l'ingestion**, `k` : strictement sous 1 (les caribous ne couvrent pas,
les allaitantes perdent de la protéine), au-dessus de ~0,3 (2 h de pâture de plus sur une journée de
pâture de ~10 h, durée non sourcée, ≈ +20 % de ration, soit ~0,6 du lait au pic du bout bas) : **bouts
0,4 et 0,9**. Faible : aucun rapport mesuré chez un cervidé à la même saison (écrit). (3) Statu quo
`k` = 0, hors de la fourchette. **Passe**, faiblement sourcée.

**Le mécanisme.** Par mère suitée et par faon vivant, la demande à la maille monte de `k · lait(t) · m`
rations ; la maille partage son stock à proportion des demandes (comme aujourd'hui) ; la mère mange sa
part × (1 + ce surplus), bornée par son appétit × (1 + ce surplus). Dans le bilan de la mère, la
dépense nette de lait devient `lait · (1 − k · f) / 85` par jour (`f` la part de ration trouvée) : à
ration entière et `k` = 0,9, il reste 10 % du lait à prendre sur les réserves ; à `f` = 0,75, 33 %. Le
surplus de la mère se prend sur la maille partagée : les autres y trouvent un peu moins (jeu à somme
nulle quand le stock est épuisé, le régime mesuré : satiété 0,71-0,80). Lait au bout bas de REP-2
(`main`).

**Régime du banc** : celui de REP-2 (forêt × 4 seeds, 20 ans, boîte, loups, j135) ; témoin = REP-2 bas
(`out/rep/rep2-bas_*`, `9e19490`) ; lecture `rep.py 10 20` et `cohorte.py`.

**Prédictions** (écrites avant ; REP-2 bas : écart de survie mères − autres −7, −34, −15, −13 points ;
conceptions mère ÷ autre 0,88, 0,67, 0,84, 0,83 ; Froy −6,5 points et 0,63) :

| grandeur, ans 11-20 | k = 0,4 | k = 0,9 | réfuterait |
|---|---|---|---|
| R1 écart de survie de cohorte mères − autres | réduit de 20-45 % sur 4/4 | réduit de 50-80 % sur 4/4, dans −2 à −15 points | réduit de moins de 20 % à k = 0,9 |
| R2 conceptions mère ÷ autre | +0,03 à +0,10 | +0,08 à +0,25 (0,85-0,97) | baisse sur 3/4 |
| R3 faim des autres adultes | +0 à +3 points | +0 à +5 points | baisse sur 4/4 aux deux bouts |
| R4 densité du carré | ±10 % | ±15 % | extinction |
| R5 survie des faons | ±5 points | ±5 points | sous 46 % |

R1 ne passe dans −2 à −15 points qu'à `k` = 0,9 ; s'il passe aussi à 0,4, l'ingestion suffit et le lait
selon les réserves (REP-3b) n'est pas nécessaire ; s'il ne passe à aucun bout, REP-3b reste à faire.

## Pré-mortem de REP-3a (contradicteur, 2026-11-13) et réponses

1. **Le faon broute une ration d'adulte dès sa naissance** (demande de la maille = têtes × 3 kg) — accepté,
   et c'est l'amont : en régime épuisé (satiété 0,71-0,80), ces faons fantômes retirent de la maille la
   part des mères ; c'est une autre explication de leur mort que REP-3a n'exclut pas, et REP-3a ajouterait
   une troisième prise. **Ordre proposé : la ration du faon selon son âge (lait puis herbe) avant REP-3a**,
   décision de l'utilisateur.
2. **R1 mêle les causes** (mères toutes causes, autres faim seule) — accepté : une statistique de cohorte
   par cause, recalculée sur REP-2 bas avant tout banc.
3. **Deux réservoirs de demande** (`update_herds`, `field.rs`) — accepté : une seule fonction de demande
   par troupeau, et un test qui casse si le surplus n'est pas ôté du stock.
4. **Fourchette inversée** — accepté : « jusqu'à +2 h » est un plafond ; sur ~10 h de pâture (non
   sourcé), `k` ≈ 0,6-0,7 au pic ; 0,9 est hors source (bout de contrôle), 0,4 sans source.
5. **Choisir `k` d'après Froy serait régler** (règle 10) — accepté : la phrase « si R1 passe à 0,4,
   REP-3b n'est pas nécessaire » est retirée ; la valeur sur `main` sera le milieu de la fourchette
   sourcée, écrit avant le banc.
6. **R2 en somme nulle** — accepté : conceptions par mère et par autre en valeur absolue, satiété d'été
   contre le témoin, et `obs_bare` (déplacements) en voisin.
7. **Clamps et appétit d'automne** — accepté : test à `f` = 1 en automne.
8. **Témoin d'un autre commit** — accepté : un an à `k` = 0 contre rep2-bas, `cmp` avant la série ; `k`
   effectif instrumenté.
- Axe retenu : garder une scène où le stock n'est pas épuisé (l'autre bout de la distribution).

**REP-3a suspendu avant code**, en attente de l'ordre.

## Décision de l'utilisateur (2026-11-13) : la ration du faon d'abord (REP-3)

## REP-3 — le faon boit, puis broute selon sa taille

**Porte, type B.** (1) Réel : un faon naît à 6,5 kg et vit de lait, son rumen croît surtout entre 1 et
3 mois ; il ne broute pas une ration de biche de 120 kg le jour de sa naissance. Absent par construction :
la demande de la maille compte chaque faon pour 3 kg/j dès la naissance (`update_herds`, `field.rs`).
(2) Entrées sourcées en fourchette (`SOURCES.md`, « Croissance et ingestion du faon ») : naissance 6,5
(Rùm) à 8,9 kg (élevage) ; gain jusqu'au sevrage 0,26 à 0,37 kg/j (Loudon 1984), d'où 37 à 52 kg au
sevrage à 116 j (Milne 1987 : 37 et 46 kg) ; biche 120 kg ; échelle en masse^0,75 (Kleiber).
(3) Statu quo : une ration entière dès la naissance, hors de toute la fourchette. **Passe.**

**Le mécanisme.** Demande d'un faon à la maille, en part d'une ration adulte :
`(M(t) / 120)^0,75 × t / T` jusqu'au sevrage `T` (116 j), puis `(M(T) / 120)^0,75` jusqu'à ce qu'il
devienne subadulte à la mise bas suivante, avec `M(t) = M0 + g · t`. Une seule fonction de demande par
troupeau (`Herd::forage_heads`), appelée par `update_herds` et par le champ ; le faon garde la satiété du
troupeau (même part de ce qu'il demande). Cerf seul (avec `Species::lactation`).

**Choix non sourcés** : part du lait qui décroît linéairement de 1 à 0 jusqu'au sevrage ; masse figée
du sevrage au printemps (« perdent du poids en novembre », gain d'hiver faible) ; subadultes à ration
entière ; la dépense de lait de la mère ne suit pas la taille du faon (REP-2 tel quel).

**Bouts** : petit faon (6,5 kg, 0,26 kg/j → 37 kg, ration d'hiver 0,41) ; grand faon (8,9 kg, 0,37 kg/j →
52 kg, ration d'hiver 0,53). **Valeur sur `main` décidée avant le banc** : le milieu (7,7 kg, 0,31 kg/j),
quels que soient les écarts à Froy (règle 10).

**Régime** : celui de REP-2 (forêt × 4 seeds, 20 ans, boîte, loups, j135) ; témoin = REP-2 bas
(`9e19490`). Lecture `rep.py 10 20` ; cohorte par cause : **faim des mères − faim des autres** sur la même
fenêtre rut → mise bas (témoin : 1, 32, 10, 10 points pour 1337, 2024, 42, 7).

**Prédictions** (écrites avant) :

| grandeur, ans 11-20 | petit faon | grand faon | réfuterait |
|---|---|---|---|
| S1 demande de la maille, part ôtée par les faons | −25 % à la naissance, −12 à −15 % l'hiver | −25 %, −10 à −12 % | — (par construction) |
| S2 densité du carré | +5 à +25 % | +3 à +20 % | baisse sur 4/4 |
| S3 écart de faim mères − autres (cohorte) | réduit de 10-50 % | réduit de 5-40 % | hausse sur 4/4 |
| S4 réserves des mères au rut | +0,02 à +0,10 | +0,01 à +0,08 | baisse sur 4/4 |
| S5 survie des faons | ±5 points | ±5 points | sous 46 % |
| S6 faim des adultes | sens non prédit | sens non prédit | — |

La densité se refait sur la nourriture libérée : à l'équilibre, la satiété revient vers celle du témoin,
et l'effet par tête (S3, S4) peut être faible ; S2 est alors la grandeur principale.

## Pré-mortem de REP-3 (contradicteur, 2026-11-13) et réponses

1. **La fourchette varie la masse et fige l'échelle** — accepté : un jeune mange ~1,4 fois plus par
   kg^0,75 qu'un adulte (83,5 contre 59 g MS/kg^0,75/j l'hiver, Webster 2000 et Freudenberger 1994 ;
   deux sources, granulés contre luzerne, à confirmer). **Bouts révisés** : petit faon 6,5 kg, 0,26 kg/j,
   échelle 1,0 → ration d'hiver 0,41 ; grand faon 8,9 kg, 0,37 kg/j, échelle 1,4 → 0,74 (au plus 1).
   Milieu sur `main` : 7,7 kg, 0,31 kg/j, échelle 1,2.
2. **S3 sans mécanisme** (une seule part par maille) — accepté : S3 prédit à 0 ± 3 points en valeur
   absolue ; S2 reste la grandeur principale.
3. **S2 se juge l'hiver** — accepté, recalculé sur REP-2 bas : la part de faons l'hiver est de 0,20-0,22
   (4 seeds) ; la demande d'hiver baisse de 0,21 × (1 − 0,41) ≈ **12 %** (petit) et 0,21 × (1 − 0,74) ≈
   **5,5 %** (grand). **S2 révisé** : densité +5 à +20 % (petit, 4/4 en hausse), 0 à +10 % (grand) ;
   réfuté par une baisse sur 4/4 au petit bout.
4. **`sq_demand` compte têtes × ration** — accepté : colonne laissée telle quelle (comparable au
   témoin), une colonne `sq_load_eff` ajoutée en fin de ligne.
5. **Horloge du faon** — accepté : âge borné au sevrage (`u32::MAX` couvert par un test) ; la mise bas
   étalée sur 30 j vieillit les faons de ~15 j au début (plus de demande, un seul sens) et la fusion prend
   la plus jeune horloge : limites écrites.
6. **La marche des subadultes** (0,41-0,74 → 1 à la mise bas) — accepté : écrit comme le bout « statu
   quo » de ce choix ; S1 relevé sur l'année (colonne `sq_load_eff`).
- Axes notés : une faim du faon qui lit la réserve de sa mère et le lait (aujourd'hui `young_starved` lit
  la réserve des autres) ; une scène à stock non épuisé comme témoin négatif ; un lait qui suit la taille
  du faon.

## Banc REP-3 (lancé le 2026-11-13 à 15 h 47, heure de Paris ; Pi)

Code sur `main` : `c8616a9` (milieu : 7,7 kg, 0,31 kg/j, échelle 1,2). Bouts : `out/bin/rep3-petit/` =
`ff79a50` (6,5 kg, 0,26 kg/j, 1,0), `out/bin/rep3-grand/` = `79e9044` (8,9 kg, 0,37 kg/j, 1,4) ; témoin
REP-2 bas (`out/rep/rep2-bas_*`, `9e19490`). Même régime ; sorties `out/rep3/`. Tests : seuls les deux
rouges connus ; test `le_faon_broute_selon_sa_taille` vu échouer neutralisé (100 têtes au lieu de 75).

## REP-3 — mesuré (Pi, fini le 2026-11-13 à 22 h, heure de Paris ; `out/rep3/`)

Régime de REP-2 ; ans 11-20, médianes annuelles ; cohorte rut → mise bas, faim seule des deux côtés ;
témoin REP-2 bas (`9e19490`). Charge = têtes × ration ÷ production (moyenne ans 10-20) ; charge
effective = demande réelle (faons à leur part).

| run | variante | densité | charge / effective | satiété | faim mères − autres (cohorte) | c au rut mères / autres | survie des faons | faim des adultes |
|---|---|---|---|---|---|---|---|---|
| 1337 | témoin | 15,2 | 0,37 | 0,81 | 1 pt | 0,82 / 0,93 | 79 % | 10,6 % |
| 1337 | petit | 17,5 (+15 %) | 0,44 / 0,37 | 0,79 | 0 | 0,77 / 0,91 | 73 % | 15,1 % |
| 1337 | grand | 16,4 (+8 %) | 0,42 / 0,38 | 0,84 | 1 | 0,88 / 0,95 | 76 % | 13,0 % |
| 2024 | témoin | 63,8 | 0,85 | 0,67 | 32 | 0,53 / 0,81 | 63 % | 14,4 % |
| 2024 | petit | 66,5 (+4 %) | 0,96 / 0,86 | 0,71 | 20 | 0,60 / 0,83 | 64 % | 10,4 % |
| 2024 | grand | 67,2 (+5 %) | 0,92 / 0,86 | 0,69 | 23 | 0,56 / 0,82 | 67 % | 9,7 % |
| 42 | témoin | 23,0 | 0,45 | 0,81 | 10 | 0,75 / 0,90 | 75 % | 4,8 % |
| 42 | petit | 23,3 (+1 %) | 0,45 / 0,39 | 0,81 | 22 | 0,64 / 0,82 | 64 % | 8,6 % |
| 42 | grand | 24,2 (+5 %) | 0,44 / 0,41 | 0,80 | 1 | 0,72 / 0,89 | 78 % | 3,2 % |
| 7 | témoin | 60,1 | 0,83 | 0,80 | 10 | 0,73 / 0,92 | 67 % | 13,0 % |
| 7 | petit | 70,3 (+17 %) | 0,93 / 0,82 | 0,82 | 9 | 0,80 / 0,95 | 65 % | 11,1 % |
| 7 | grand | 61,3 (+2 %) | 0,87 / 0,80 | 0,80 | 9 | 0,76 / 0,95 | 67 % | 12,8 % |

**Prédictions.**
- **S2** (densité) : petit +1 à +17 %, **hausse 4/4** (prévu +5 à +20 % : 2/4 dans la fourchette, deux
  sous +5 %) ; grand +2 à +8 %, hausse 4/4, dans 0 à +10 % sur 4/4. **Tenue en sens**, un peu plus faible
  que prévu au petit bout.
- **Équilibre** (écrit avant : « la densité se refait sur la nourriture libérée ») : **tenu** — la charge
  effective revient à celle du témoin (0,37-0,86 contre 0,37-0,85) ; la satiété ne bouge pas (±0,04).
- **S3** (faim mères − autres, prévu 0 ± 3 points) : petit −1, −12, +12, −1 ; grand 0, −9, −9, −1 :
  **2/4 dans ±3 à chaque bout**, et forêt 42 bouge en sens contraire d'un bout à l'autre. Ce n'est pas un
  effet : c'est le **plancher de bruit** de cette grandeur, ~±12 points entre deux variantes voisines.
- **S4** (réserves des mères au rut, +0,02 à +0,10) : petit 2/4, grand 3/4 en hausse : **non tenue**
  (dans le bruit).
- **S5** (survie des faons ±5 points) : 6/8 ; petit 1337 −6 et 42 −11 ; rien sous 46 %.
- **S6** (faim des adultes) : sans sens (−4,7 à +4,5 points).

**Lecture.** REP-3 fait ce que prévoit le mécanisme au niveau de la population : la nourriture que les
faons ne prennent plus nourrit davantage de têtes (+1 à +17 %), et par tête rien ne change hors du bruit.
Les mères meurent toujours plus que les autres : 9 à 23 points sur 3 seeds sur 4 (Froy : 6,5). **REP-3
reste sur `main` (milieu)** ; REP-3a (l'ingestion de la mère) reste à faire.

**Ce que j'ai pu manquer.**
- Le plancher de bruit de la faim des mères (~±12 points) est du même ordre que l'écart à Froy qu'on veut
  corriger : avec 4 seeds et 10 ans, REP-3a ne sera lisible que s'il déplace l'écart de plus de ~15 points,
  ou avec plus de seeds ou d'années. À fixer avant son banc.
- Les faons demandent moins, mais leur faim lit toujours la réserve des autres : leur survie n'a pas de
  raison de suivre leur taille.
- La marche des subadultes (0,56 → 1 ration à la mise bas) reste un choix non sourcé.

## Contre-lecture de REP-3 (contradicteur, 2026-11-14) et réponses

1. **S2 : le sens, pas la dose** — accepté : hausse 4/4 aux deux bouts, mais le petit bout (−12 % de
   demande d'hiver) ne dépasse le grand (−5,5 %) que sur 2/4 ; le plancher de densité entre deux
   variantes neutres est inconnu. Écrit : « hausse 4/4, ordre des bouts 2/4, plancher inconnu ».
2. **L'équilibre revient sur 3/4** — accepté et mesuré (`cohorte2.py`, morts d'adultes ans 10-20) :
   forêt 42 est la seule où les loups tuent autant d'adultes que la faim (21 000 contre 21 000 ; ailleurs
   la faim domine de ×1,2 à ×4) : un second régime, tenu par les loups, pas du bruit.
3. **S3 : plancher déduit, pas mesuré** — accepté ; relu en **taux cumulés sur les cohortes** (milliers
   de mères par cohorte : le bruit d'échantillonnage est faible, erreur-type par run 0,1-5 points) :

   | run | témoin | petit | grand |
   |---|---|---|---|
   | 1337 | 3,2 | 0,9 | −0,3 |
   | 2024 | 26,9 | 18,2 | 20,2 |
   | 42 | 10,1 | 15,3 | 12,9 |
   | 7 | 10,9 | 8,5 | 7,6 |

   (écart de faim mères − autres, points, rut → mise bas). Le sens est le **même aux deux bouts** sur
   chaque seed : baisse sur 3/4 (−2 à −9 points), hausse sur 42, la seed tenue par les loups. Les
   médianes annuelles de S3 mêlaient les bouts ; la lecture « plancher ±12 » est **retirée**. Le vrai
   plancher entre variantes neutres reste à mesurer.
4. **REP-3 au milieu sur `main`** — tient (type B, statu quo hors fourchette, milieu fixé avant) ; mais
   le milieu n'a pas tourné, et l'acceptation d'un an non plus : **non mesurés**, à faire.
5. **Banc de REP-3a** — accepté : d'abord le plancher (milieu contre milieu + ε) ; puis 8 seeds, 30 ans,
   taux cumulés par cohorte, différence appariée par seed, survie des mères contre Froy, lu par régime
   (tenu par la faim / par les loups).

## Plancher et acceptation (lancés le 2026-11-14 à 11 h 49, heure de Paris ; Pi ; `out/rep3b/`)

`out/bin/rep3-milieu/` = `c1ca0a0` (`main`, milieu) et `out/bin/rep3-neutre/` = `9a36bb9` (naissance
7,7001 kg : variante sans effet biologique) ; forêt × 4 seeds, 20 ans, même régime. Le plancher de chaque
grandeur = l'écart milieu − neutre, seed par seed ; il fixera les seuils de REP-3a avant son banc.
Puis `acceptation 1 135 42,7,1337,2024 2` sur le milieu.

## Plancher et acceptation — mesurés (Pi, fini le 2026-11-14 à 18 h 45 ; `out/rep3b/`)

**Plancher** (milieu `c1ca0a0` contre neutre `9a36bb9`, naissance 7,7 contre 7,7001 kg ; ans 11-20) :

| run | densité milieu / neutre | écart | faim mères − autres, cumulée (pts) | écart | faim des adultes |
|---|---|---|---|---|---|
| 1337 | 24,4 / 21,4 | +14 % | 2,6 / 3,0 | −0,4 | 9,7 / 12,1 % |
| 2024 | 74,3 / 73,4 | +1 % | 21,5 / 17,8 | +3,7 | 11,4 / 11,8 % |
| 42 | 24,4 / 26,4 | −8 % | 18,3 / 17,6 | +0,7 | 7,3 / 8,2 % |
| 7 | 65,8 / 70,7 | −7 % | 9,6 / 10,0 | −0,4 | 15,0 / 11,6 % |

**Conséquences.**
- **Densité : plancher ±8 à 14 %.** Les hausses de REP-3 (+1 à +17 %) sont **dans le plancher** : S2 « en
  hausse 4/4 » ne se distingue pas du chaos. Ce que REP-3 a fait à la densité **n'est pas mesuré**.
- **Écart de faim mères − autres, en taux cumulé : plancher ±0,4 à 3,7 points.** Les baisses de REP-3
  sur 2024 (−7 à −9) et la hausse sur 42 (+3 à +5) en sortent ; 1337 et 7 (−2 à −3) y sont à peine.
- **Faim des adultes** : plancher ±1 à 3,4 points ; S6 (−4,7 à +4,5) y est presque entier.
- Le milieu donne un écart des mères de 2,6 à 21,5 points (Froy : 6,5) : **la mort des mères reste**.

**Acceptation** (`acceptation 1 135 42,7,1337,2024 2`, milieu) : 8/8 vivants, croissance +15 à +28 %/an,
aucune mort de soif ; débit plancher 15-36 tps (sous 20 en froid 42, 7, 2024) ; froid 1337 : 2 705
trajets refusés faute de budget (non comparé à une acceptation antérieure de même régime).

**Seuils pour REP-3a, écrits avant son banc** : un effet sur l'écart des mères ne compte que s'il dépasse
**4 points** par seed et va dans le même sens sur **7/8** seeds ; la densité n'est pas un critère
(plancher ±14 % sur 20 ans).

## Décision de l'utilisateur (2026-11-14) : REP-3a, 8 seeds × 30 ans

## REP-3a — code et banc (écrits avant le lancement)

**Code** : `Lactation::intake_cover` (`k`), `Herd::milk`, `Herd::nursing_extra` ; la demande d'une mère
suitée monte de `k · lait · m` rations dans `forage_heads` (donc dans `update_herds` et le champ, pré-mortem
point 3) ; dans son bilan, elle ne prend sur ses réserves que `lait · (1 − k · f)`, `f` la part de ration
trouvée après l'appétit (point 7). **Valeur sur `main` décidée avant le banc : `k` = 0,65**, la seule
estimation tirée d'une source (≈ +2 h de pâture ; point 5). Test `la_mere_qui_allaite_mange_plus`, valeurs
en dur (réserve des mères 0,48 au sevrage à `f` = m, demande +4,8 rations pour 25 mères au pic) : vu
échouer à `k` = 0 (0,28).

**Banc** : `cap_nature <seed> foret 30 … 16 boite`, seeds 42, 7, 1337, 2024, 5, 11, 99, 314 ; témoin
`k` = 0 (`c1ca0a0`), bouts `k` = 0,4 et 0,9 ; 24 runs, 4 en parallèle sur la Pi (~18-24 h). Jugé sur les
**ans 11-30**, en taux **cumulés** sur les cohortes rut → mise bas (`cohorte2.py`), différence **appariée**
par seed, faim seule des deux côtés ; plancher : ±4 points (écart des mères), densité hors critère (±14 %).

**Prédictions** (`f` ≈ 0,7-0,8 dans ce régime : `k` = 0,4 couvre ~30 % du lait, 0,9 ~68 %) :

| grandeur | k = 0,4 | k = 0,9 | réfuterait |
|---|---|---|---|
| T1 écart de faim mères − autres, seeds dont le témoin dépasse 8 points | −20 à −40 % de l'écart, baisse > 4 points sur toutes | −50 à −80 %, baisse > 4 points sur toutes, écart final 2-10 points | baisse < 4 points sur plus d'une de ces seeds à k = 0,9 |
| T2 même écart, seeds sous 8 points | variation < 4 points | variation < 4 points | hausse > 4 points |
| T3 faim des autres adultes (somme nulle sur la maille) | +0 à +2 points | +0 à +4 points | baisse > 4 points sur 6/8 |
| T4 conceptions mère ÷ autre | +0,02 à +0,08 | +0,05 à +0,15 | baisse sur 6/8 |
| T5 survie des faons | dans ±5 points | dans ±5 points | sous 46 % |

Écrit avant : l'écart à Froy (6,5 points) **ne choisit pas `k`** ; `main` garde 0,65 quel que soit le
résultat, sauf réfutation de T1 (le mécanisme ne fait pas ce qu'il dit) ou pathologie.

Lancé le 2026-11-14 à 20 h 21 (heure de Paris), Pi : `out/bin/rep3-milieu/` (`c1ca0a0`, k = 0),
`out/bin/rep3a-k04/` (`e8183c5`), `out/bin/rep3a-k09/` (`92a4814`) ; `main` = `a5cdf20` (k = 0,65, non
passé au banc) ; sorties `out/rep3a/`, fin attendue le 15 dans la journée. Tests : seuls les deux rouges
connus.

## REP-3a — mesuré (Pi, fini le 2026-11-15 vers 20 h, heure de Paris ; `out/rep3a/`)

Régime : forêt, boîte, loups, j135, **30 ans**, 8 seeds ; témoin `k` = 0 (`c1ca0a0`) ; ans 11-30 ; écart
de faim mères − autres en **taux cumulé** sur les cohortes rut → mise bas (`cohorte2.py`) ; conceptions
mère ÷ autre, survie des faons, faim des autres adultes, densité : médianes annuelles (`rep.py 10 30`).

| seed | écart des mères k = 0 / 0,4 / 0,9 (pts) | conceptions mère ÷ autre | survie des faons | faim des autres (%/an) | densité |
|---|---|---|---|---|---|
| 42 | 15,9 / 14,0 / 7,5 | 0,78 / 0,83 / 0,92 | 68 / 58 / 71 | 1,0 / 1,3 / 0,8 | 24,8 / 23,5 / 23,8 |
| 7 | 11,8 / 6,0 / 4,8 | 0,80 / 0,89 / 0,93 | 67 / 63 / 65 | 6,3 / 11,1 / 11,7 | 65,3 / 74,8 / 69,6 |
| 1337 | 2,7 / 2,8 / 1,7 | 0,88 / 0,91 / 0,96 | 77 / 78 / 80 | 9,8 / 9,1 / 9,7 | 20,3 / 18,7 / 15,2 |
| 2024 | 23,2 / 12,8 / 9,5 | 0,71 / 0,78 / 0,87 | 64 / 61 / 62 | 3,0 / 7,4 / 7,1 | 74,3 / 70,4 / 68,0 |
| 5 | 16,6 / 10,2 / 7,0 | 0,84 / 0,88 / 0,93 | 62 / 66 / 65 | 3,0 / 3,4 / 3,7 | 25,5 / 23,9 / 25,9 |
| 11 | 21,4 / 17,9 / 7,5 | 0,73 / 0,79 / 0,90 | 65 / 59 / 59 | 5,2 / 6,1 / 8,8 | 71,5 / 69,2 / 73,6 |
| 99 | −0,7 / −0,7 / 1,1 | 0,99 / 0,99 / 0,99 | 75 / 73 / 75 | 13,1 / 14,7 / 12,7 | 14,0 / 14,3 / 18,8 |
| 314 | 28,1 / 19,8 / 11,7 | 0,72 / 0,83 / 0,88 | 58 / 62 / 56 | 1,3 / 0,8 / 4,4 | 55,1 / 56,4 / 53,8 |

**Prédictions.**
- **T1** (6 seeds au-dessus de 8 points) : à `k` = 0,9, **−53 à −65 %**, baisse de 7 à 16 points sur
  **6/6**, écart final 4,8-11,7 (prévu 2-10 : 5/6) — **tenue** ; à `k` = 0,4, baisse sur 6/6 (−12 à
  −49 %), au-delà de 4 points sur 4/6 (42 −1,9, 11 −3,5), dans −20 à −40 % sur 2/6 — sens tenu,
  grandeur dispersée.
- **T2** (1337, 99, sous 8 points) : variations de −1,0 à +1,8 : **tenue**.
- **T3** (faim des autres) : en hausse sur 5/8 à 0,4 et 4/8 à 0,9, jusqu'à +4,8 points sur les seeds les
  plus denses (7, 2024 : au-delà de la fourchette prévue) ; aucune baisse > 4 : **non réfutée**, plus forte
  que prévu là où la maille est la plus partagée.
- **T4** (conceptions mère ÷ autre) : hausse sur 7/8 aux deux bouts (99 inchangée), +0,03 à +0,11 et
  +0,08 à +0,17 ; dans la fourchette sur 5/8 à chaque bout, au-dessus sur les autres.
- **T5** (survie des faons) : ±5 points sur 6/8 (0,4) et 7/8 (0,9) ; jamais sous 46 %.
- Densité : hors critère (plancher ±14 %).

**Lecture.** Le mécanisme fait ce qu'il dit : plus la mère couvre son lait en mangeant, moins elle meurt,
seed par seed, au-delà du plancher. `main` garde `k` = 0,65, comme écrit avant le banc.

**Ce que la mesure révèle, sans l'avoir prédit.** Froy donne **deux** coûts de la lactation : −36,7 %
de fécondité et −6,5 points de survie d'hiver. Le modèle les fait bouger ensemble : quand l'écart de
survie descend près de Froy (`k` = 0,9 : 4,8-11,7 points), le coût en fécondité disparaît (conceptions
mère ÷ autre 0,87-0,99, contre 0,63) ; quand le coût en fécondité est proche (`k` = 0 : 0,70-0,88), les
mères meurent trop. Avec une réserve par groupe, une conception linéaire et une faim qui ne frappe que sous
0,2, **aucune valeur de `k` ne donne les deux**. Ce qui le permettrait chez la biche réelle : une
conception plus sensible aux réserves que la survie (seuil de poids au rut, Albon 1983, non chiffré) ; et
des réserves dispersées entre mères (la réserve commune tue tout le groupe à la fois, biais (b) de la
contre-lecture de REP-2).

**Ce que j'ai pu manquer.**
- La faim des autres monte de 4 à 5 points sur les seeds denses : la somme nulle sur la maille transfère
  une part de la mort des mères aux autres ; le total des adultes n'est pas jugé ici.
- Le plancher de la survie des faons et de la faim des autres n'a été mesuré que sur 20 ans et 4 seeds
  (±3 points).
- `k` = 0,65 sur `main` n'a pas tourné lui-même ; on l'attend entre les deux bouts.

## Contre-lecture de REP-3a (contradicteur, 2026-11-15) et réponses

1. **L'écart baisse, mais les mères meurent-elles moins ?** — accepté et mesuré (`scripts/rep/cohorte2.py`,
   taux cumulés rut → mise bas, même unité) :

   | seed | faim des mères k = 0 / 0,4 / 0,9 | faim des autres | faim de tous les adultes |
   |---|---|---|---|
   | 42 | 17,6 / 19,9 / 13,1 | 1,7 / 5,9 / 5,6 | 6,2 / 10,0 / 7,8 |
   | 7 | 22,0 / 17,5 / 16,4 | 10,2 / 11,5 / 11,5 | 13,6 / 13,4 / 13,0 |
   | 2024 | 27,6 / 20,7 / 17,4 | 4,3 / 7,9 / 7,9 | 10,4 / 11,4 / 10,5 |
   | 5 | 22,4 / 16,1 / 15,7 | 5,8 / 5,9 / 8,7 | 11,1 / 9,2 / 10,9 |
   | 11 | 28,2 / 25,0 / 17,6 | 6,8 / 7,0 / 10,0 | 12,9 / 12,1 / 12,3 |
   | 314 | 30,9 / 24,4 / 19,9 | 2,9 / 4,7 / 8,2 | 10,8 / 10,6 / 11,7 |
   | 1337 | 10,8 / 9,6 / 9,4 | 8,1 / 6,8 / 7,7 | 8,9 / 7,7 / 8,3 |
   | 99 | 8,8 / 9,3 / 11,0 | 9,5 / 10,0 / 9,9 | 9,3 / 9,8 / 10,3 |

   À `k` = 0,9 les mères meurent moins en absolu (−4,5 à −11 points sur 6/6 seeds denses), les autres
   davantage (+1,3 à +5,3), et **la faim de tous les adultes ne bouge pas** (−0,6 à +1,6 points). La maille
   partagée est à somme nulle : REP-3a change **qui** meurt, pas combien. C'est ce qu'attend un gibier tenu
   par sa nourriture.
2. **Témoin d'un autre commit** — vérifié : le code de REP-3a à `k` = 0 (`bc5b734`, branche `rep3a-k0`)
   reproduit `c1ca0a0` **au bit près** (forêt 42, 2 ans, 145 lignes, Pi). Le plancher (4 seeds, 20 ans)
   ne couvre pas les seeds 5, 11, 99, 314 ni 30 ans : à `k` = 0,4, 42 et 11 sont dans le bruit ; le sens
   tient par l'ordre en `k` (0 → 0,4 → 0,9 monotone sur 6/6 pour l'écart).
3. **Froy compare-t-il la même chose ? Non** — article lu (`SOURCES.md`) : Froy compare des mères entre
   elles (faon vivant au 1er octobre contre faon mort), sans les biches vides ; relatif ou absolu non dit ;
   GLMM. Le modèle compare les mères (faon vivant ou mort) aux non-mères (vides, subadultes) : **pas la même
   grandeur**. La phrase « aucun `k` ne donne les deux chiffres de Froy » est **retirée** ; la comparaison
   juste demande de distinguer, parmi les mères, celles qui ont perdu leur faon, ce que la réserve commune
   des mères ne permet pas. Froy ajoute deux faits utiles : le coût **ne dépend pas de la densité**, et
   selon les auteurs **le lait s'ajuste à l'ingestion de la mère**, de sorte que le manque frappe les
   faons plutôt que les mères — c'est REP-3b.
4. **Autres lectures du couplage** — écrites sans trancher : le calendrier (une réserve lue au rut après
   la recharge d'été, et en fin d'hiver) ; l'anœstrus de lactation et la mise bas tardive (non modélisés) ;
   le seuil de faim à 0,2, porte tout ou rien sur une réserve commune (règle 10).
5. **Suite** — le contradicteur propose de clore REP avec ces limites ; décision de l'utilisateur.

## Clôture (2026-11-15) — décision de l'utilisateur

**REP clos.** Sur `main` : REP-2 (deux réserves, lait des mères au bout bas, `9e19490`), REP-3 (ration du
faon selon sa taille, milieu, `c8616a9`), REP-3a (ingestion de la mère, `k` = 0,65, `a5cdf20`). Branches
de banc laissées : `rep2-haut`, `rep3-petit`, `rep3-grand`, `rep3-neutre`, `rep3a-k0.4`, `rep3a-k0.9`,
`rep3a-k0`.

**Ce qui est acquis** (forêt, boîte, loups, Pi ; 4 puis 8 seeds, 20 puis 30 ans) :
- au rut, les mères suitées sont plus maigres et conçoivent moins que les autres (4/4, REP-2) ;
- la mort des mères suit leur ingestion, dans l'ordre de `k` sur 6/6 seeds denses (REP-3a) ;
- **la faim de tous les adultes ne bouge avec aucun des trois mécanismes** : le cerf est tenu par sa
  nourriture, la maille partagée est à somme nulle, seuls changent qui meurt et quand ;
- le plancher entre variantes neutres : densité ±14 %, écart de faim mères − autres ±4 points (20 ans,
  4 seeds) ; témoin `k` = 0 identique au bit près au code d'avant.

**Ce qui n'est pas acquis.** La régulation « par la reproduction » de Rùm (point de départ, L50) : la faim
des adultes reste de 7 à 14 %/an en forêt dense. La comparaison à Froy n'est pas possible dans ce modèle
(il compare des mères entre elles). `k` = 0,65 n'a pas tourné au banc (bouts seuls, acceptation d'un an
sur REP-3 : 8/8).

**Limites écrites, candidates à rouvrir par la porte** : réserve commune des mères (toutes franchissent
0,2 ensemble ; pas de mère qui a perdu son faon) ; la faim du faon lit la réserve des autres, pas sa mère ni
le lait (REP-3b : le lait suit l'ingestion de la mère, le faon paie — Froy, Arman, Landete) ; le seuil de
faim à 0,2, porte tout ou rien pour toute la faune ; la marche des subadultes à ration entière ; une scène à
stock non épuisé jamais passée.
