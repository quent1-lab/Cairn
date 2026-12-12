# J1 v2b — le coût d'un essai, puis le feu entretenu (cadrage, 2026-12-11)

Suite de la v2a ([J1-v2.md](J1-v2.md), close : §6.4 à §7). Mode complet. Ce fichier ne tient que la v2b.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : le maillon de l'essai (`docs/PLAN.md` §5) avant J3 ; rendre jugeable le choix par l'effort
  (C8a), que la v2a n'a pas pu juger parce qu'un essai coûte toujours 1 h.
- **Ouvert le** : 2026-12-11
- **Échéance** : 2026-12-23 (recadrage du 2026-12-12 ; d'abord 2026-12-18)
- **Critère de fin** : (recadré le 2026-12-12, décision de l'utilisateur) la grandeur du chantier est **la
  part des essais par pierre et par percuteur, le modèle contre N-H, apparié par graine** (seuil de signe
  13/16 écrit avant), plus C8a ; (1) cette grandeur mesurée sur les journaux existants (v1c à V), comme
  base ; (2) C1 (la séance) puis C2 (le coût lu), jugés sur elle, la table de la séance avec la règle V
  faite avant le code de C1 ; la physique du coup est gelée (V tel quel, limites au §4.10 et au débat).
  Le feu entretenu et le guide sortent de la v2b (une suite, plus tard).
- **Chaîne** : J1 v1 (clos) → v2a (close) → v2b
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : 211031c (2026-12-12, recadrage sur le choix)
- **Dérogations** : 2026-12-12 : alerte du garde-fou (fichier de 406 lignes) ; décision de l'utilisateur :
  **continuer**, le cadrage du pas C archivé dans `J1-v2b-pasC.md` ; échéance et profondeur inchangées.
  2026-12-12 (second point, après la contre-lecture du pas V : le chantier sert « de moins en moins » son
  but) ; décision de l'utilisateur : **recadrer sur le choix** (critère de fin ci-dessus, physique du coup
  gelée, échéance au 2026-12-23) ; profondeur inchangée.

## 1. L'ordre (décision de l'utilisateur, 2026-12-11, transmise par la session sim)
1. **Avant toute conclusion par pas** : C8a aux bras A et A+B (§2). La v2a n'a mesuré que v1c et A+B+D.
2. **Le pas C d'abord** : la durée d'un essai selon le geste, et son coût. C'est l'ordre que proposait le
   contradicteur (`J1-v2.md` §6.5, point 8). Raison : en v2a, un essai dure 1 h et ne compte qu'un coup ;
   le coût ne départage rien (`J1-v2.md` §5). Tant qu'il en est ainsi, C8a mesure la physique des pierres,
   pas un choix par l'effort (§6.5, point 1).
3. **Le feu entretenu ensuite**, pour juger D, qui n'a eu que 1 à 11 jours de feu naturel en 25 ans. Sa
   première mesure : l'entonnoir (jours de feu → blocs chauffés → ouvrages → essais dessus → crédits de
   chaîne), avant d'ajouter le feu.
4. Puis, dans la liste laissée par la v2a : l'usure d'un tranchant, la pierre de la steppe, la révision du
   guide et le classement par deux agents.

## 2. C8a aux bras A et A+B — fait (détail : [J1-v2b-c8a.md](J1-v2b-c8a.md))
Au défavorable, A seul : 12/24 ; A+B : 22/24. **B fait passer le point 3 par le nombre de coups** (≈ 60
coups légers par pierre et par run avec A, ≈ 380 avec A+B), pas par un choix de la pierre. Deux
prédictions fausses (point 3 et C8a à A, défavorable), les autres tenues. D neutre sans feu (A+B et
A+B+D à une graine près) : **témoin A+B+D**. Le point 3 se lit à nombre de coups égal.

## 3. Le pas C — cadré, en attente de V (détail : [J1-v2b-pasC.md](J1-v2b-pasC.md))
Décisions de l'utilisateur : un essai est une **séance** dans le créneau d'une heure ; le coût d'un essai
jamais fait est la moyenne de ses essais ; durée d'un coup 2 à 10 s (fourchette de travail) ; **l'amont
d'abord**. Pré-mortem retenu : C en deux bras, **C1 la séance** (coût non lu) puis **C2 le coût lu**, jugés
par la part des essais par geste contre N-H, apparié par graine (seuil de signe 13/16). La table de la
chance de détacher (`scripts/j1_p_coup.py`) a montré que la séance est une porte réglée par la vitesse
maximale du coup : d'où le pas V, avant C1.

## 4. Le pas V : la vitesse du coup selon la cible (cadrage, 2026-12-11)

### 4.1 Les sources (passe 17 de `../SOURCES.md`)
- Les experts règlent l'énergie sur l'éclat visé (Nonaka et al. 2010 : Lp = 50,5 + 6,9 Ek, R² 0,51) ; les
  novices non, et frappent deux fois plus fort (10,1 J contre 4,4 J).
- **Dispersion d'un coup à l'autre : CV 0,52 à 0,57** à tous les niveaux (même source, tableau 7).
- **Frapper trop fort a un prix réel** : l'écrasement du talon, dont la cote croît de ×1,24 par joule ;
  61 % des éclats des novices ont le talon écrasé.
- **Validation** : 1,41 coup par éclat (Nonaka 2010), 1,4 à 2 (Bril 2015) ; énergie à l'impact 1 à 10 J
  selon le niveau.

### 4.2 Un écart trouvé dans le code
**L'humain ne perçoit pas l'épaisseur du talon.** La signature d'un objet (`crates/bac/src/signature.rs`
l. 18-29) garde la matière, la masse, la chauffe, l'arête, la présence d'un talon, les coups reçus ; pas
l'épaisseur. Le plan du pas A le prévoyait (« les signatures suivent la forme au pas de Weber »,
`J1-v2.md` §4.1 A) ; le code ne l'a pas fait. Pour frapper selon la cible, il faut voir la cible. Ajouter
l'épaisseur perçue à la signature change aussi les croyances (elles se partagent par talon) : c'est **un
changement à part (V0)**, mesuré seul, avant V.

### 4.3 Deux questions pour l'utilisateur (2026-12-11)
1. Pourquoi l'humain ne frapperait-il pas toujours au plus fort ? Sans prix pour un coup trop fort, la
   « vitesse selon la cible » revient à frapper toujours à 9 m/s.
2. Comment apprend-il l'énergie qu'il faut ?
   **Réponses (décision de l'utilisateur, 2026-12-11)** : 1. **l'écrasement du talon** ; 2. **monter
   jusqu'à l'éclat**, en apprenant de chaque pierre et de chaque talon perçus.

### 4.4 Le plan (à relire par la session sim avant tout code)
Deux changements, deux commits, deux bras : **V0** (le talon vu) puis **V** (l'énergie choisie). Témoin
A+B+D (`c070e26`, la base de `web`).
- **V0, le talon vu.** La signature d'un objet à talon prend l'épaisseur du talon au pas de Weber
  (`cran(pd)`, 7 %, Jones 1989), soit environ 14 crans par bout. Rien d'autre ne change. Test rouge : deux
  rognons de même matière et masse, talons de 5 et 7 mm, ont deux signatures (une seule aujourd'hui).
- **V, l'énergie choisie** (L3 cesse de tirer la vitesse au hasard). Pour un coup sur une roche à talon,
  l'humain vise une énergie E_v lue dans **ses** croyances, jamais dans la loi :
  - sa mémoire de l'essai (signature du percuteur, de la pierre et du talon perçus) : la moyenne des
    énergies des coups qui ont détaché, et la plus forte énergie d'un coup qui a échoué ;
  - E_v = le plus grand de (moyenne des réussites) et (plus fort échec × 1,07). Après un échec, il frappe
    au moins un cran de Weber plus fort ; ce n'est pas une constante nouvelle, c'est le plus petit écart
    qu'il sent (Jones 1989) ;
  - essai jamais fait : la moyenne de ses coups réussis (décision 2 du pas C) ; avant tout coup réussi,
    **10,1 J**, l'énergie des novices de Nonaka 2010 ;
  - le coup réel : E = E_v × un tirage lognormal de CV **0,53** (Nonaka 2010, tableau 7), puis
    v = √(2E/m), plafonnée à **9 m/s** (Dapena 2006). Un percuteur léger ne peut donc pas porter
    l'énergie voulue : 0,028 kg plafonne à 1,1 J.
- **L'écrasement** (nouvelle loi de `cairn-matiere`, Nonaka 2010) : un coup qui détache écrase le talon
  avec la probabilité logistique de cote ×1,24 par joule, ancrée à 19 % à 4,4 J (les experts ; l'ordonnée
  n'est pas publiée, elle se déduit de ce point : −2,40). Elle donne 27 % à 6,5 J (7 % mesurés chez les
  intermédiaires) et 44 % à 10,1 J (61 % chez les novices) : l'ordre est bon, le détail non. Talon écrasé :
  l'éclat naît (Nonaka les compte comme éclats), le rognon n'a plus de talon ce jour-là. Hors domaine
  au-delà de 20 J (le haut des mesures).
- **Ce qui change pour N-H et le glouton** : ils frappent aussi avec V (le geste est le même pour tous) ;
  seul le choix de l'essai les distingue.

### 4.5 Prédictions (écrites avant le code ; `c8a_j1 4 8 9125` centre et défavorable, 16 graines)
| Grandeur | Témoin A+B+D | V0 | V0 + V | Fausse si (V0 + V) |
|---|---|---|---|---|
| croyances par humain | mesuré | ×3 à ×14 | comme V0 | — |
| coups par éclat, silex favorable, 0,363 et 0,698 kg | ≈ 1,0 (calcul, `J1-v2b-pasC.md` §3.9) | ≈ 1,0 | **1,2 à 2,0** (validation : 1,4 à 2) | hors de 1,1-2,5 |
| énergie médiane des coups qui détachent, talon favorable | 6 à 20 J (L3) | idem | **2 à 10 J** (Nonaka : 4,4 à 10,1) | hors de 1-15 J |
| part des éclats à talon écrasé, favorable | — | — | 10 à 45 % | hors de 5-60 % |
| silex défavorable : éclats gardés (modèle) | mesuré | ±30 % | en baisse d'au moins moitié (14 à 139 J requis, 28 J au plus ; presque tout coup qui détache écrase) | en hausse |
| C1b | 10/24 | 8 à 12 | 8 à 12 | hors de 6-14 |
| durée d'une run | 1 352 s (centre) | ×1 à ×2 | comme V0 | > ×3 |

**Ce que ce plan a pu manquer** : l'écrasement suit l'énergie absolue, pas l'excès sur le requis (c'est ce
que Nonaka mesure, sur des talons qu'on ne connaît pas) ; la dispersion de 0,53 mêle peut-être le
réglage voulu et l'erreur ; un talon écrasé se reprépare en vrai (ici, il attend le lendemain).

### 4.6 Relecture du plan par la session sim (2026-12-11) et réponses
V0 puis V en deux bras, l'éclat normal sous un talon écrasé : acceptés. Sept points.
1. **L'écrasement suit-il l'énergie totale ou l'excès sur le requis ?** La prédiction la plus nette (silex
   défavorable) en découle entièrement. **Question posée à l'utilisateur ; réponse : les deux, au banc**
   (une conclusion ne compte que si elle tient aux deux). Bras « total » : la loi du §4.4. Bras « excès » :
   la même loi appliquée à E − E_requise + 3,16 J, où 3,16 J est le requis du talon central favorable
   du silex (5,5 mm, k = 2,5) : les deux bras coïncident sur ce talon et divergent sur les talons minces
   et épais. **Hors domaine hors du silex** (Nonaka : silex seul), écrit dans la loi.
2. **Le cliquet du plus fort échec** : des échecs arrivent à toute énergie, donc un maximum des échecs ne
   fait que monter. **Retenu** : la montée ne garde que **le dernier échec depuis la dernière réussite**
   de cette croyance, et repart de zéro à chaque réussite. E_v = le plus grand de (moyenne des
   réussites) et (dernier échec × pas). Test : sur 25 ans au talon favorable, E_v d'une croyance se
   stabilise (pente du dernier tiers nulle à 10 % près).
3. **Ce que l'humain sait de son coup** : **retenu**, la mémoire garde l'énergie **visée** E_v, jamais
   l'énergie du tirage.
4. **10,1 J au départ** est un comportement (règle 10). **Retenu** : un départ physiologique (un geste
   sans effort) ne se trouve pas dans les passes 15 à 17 ; 10,1 J reste le départ, **écrit comme limite**,
   et l'énergie où les novices s'arrêtent n'est plus une validation.
5. **Le pas de montée n'est pas sourcé** (un cran de Weber est le plus petit écart senti, pas le pas
   choisi). **Retenu** : deux bouts, ×1,07 et ×1,5, valeurs écrites avant.
6. **CV 0,53 mêle réglage et erreur** : chez les experts, le résiduel vaut 0,53 × √0,49 ≈ 0,37.
   **Retenu** : deux bouts, 0,37 et 0,53.
7. **Ajouts aux prédictions** : **retenus**, la part des coups plafonnés à 9 m/s, et E_v au fil des essais
   d'une croyance (point 2).

**Bras du banc de V** (au centre : écrasement total, pas ×1,07, CV 0,53 ; un facteur à la fois) : V0 ;
V centre ; V écrasement-excès ; V pas ×1,5 ; V CV 0,37. Cinq bras, environ 30 min de Pi chacun (centre et
défavorable).

**Prédictions ajoutées** (V centre) : part des coups plafonnés à 9 m/s, talon favorable, 0,363 et
0,698 kg : **< 5 %** (fausse si > 20 %) ; au défavorable, silex : **> 50 %** (fausse si < 20 %). E_v
d'une croyance au talon favorable stable sur le dernier tiers (fausse si pente > 10 %). Bras
écrasement-excès contre total : au défavorable, la part des éclats à talon écrasé **plus basse d'au moins
moitié** ; au favorable, **à ±5 points**.

### 4.7 V0 mesuré sur la VM, et retiré des croyances (2026-12-12)
Run courte `c8a_j1 2 1 730 centre temoin` (1 graine × 3 milieux, 2 ans, modèle et 20 N-H), binaire du
pas V sans visée, avec et sans le talon dans la signature :

| | sans V0 | avec V0 (`b576ebe`) |
|---|---|---|
| durée (VM chargée) | 620 s (en partie en concurrence) | **2 888 s** (seul) |
| essais du modèle, côte / forêt / steppe | 28 188 / 29 634 / 6 012 | **54 750 / 54 750** / 7 288 |
| croyances par humain, modèle, côte / forêt | 14 943 / 16 072 | **36 257 / 37 111** |

- **Prédiction fausse** : durée ×1 à ×2 prédite, ×4,7 au moins mesurée (seuil ×3). Croyances ×2,4 (prédit
  ×3 à ×14 : dans l'ordre, sous le bas à 2 ans).
- **Ce que V0 changeait au modèle, non prévu** : 54 750, c'est chaque créneau de chaque humain (le
  plafond). Avec le talon dans la signature, chaque rognon du jour a un talon jamais vu, donc chaque
  frappe sur lui est un essai nouveau, d'espoir a priori positif : l'exploration ne finit jamais. Le
  talon vu partageait les croyances de **valeur** par talon, ce que le plan ne voulait pas (V0 servait
  à viser).
- **Choix de Claude, 2026-12-12** (règle de cohabitation 8) : le talon perçu sort de la signature des
  croyances et ne sert qu'à la mémoire du coup visé, rangée par essai et par talon perçu au pas de
  Weber (`talon_percu`). C'est ce qu'a décidé l'utilisateur (« pour chaque pierre et chaque talon
  perçus, l'énergie des coups qui ont détaché »), sans changer l'exploration. Le bras V0 disparaît du
  banc : V0 ne change plus rien à lui seul.

### 4.8 Première run courte du coup visé (VM, 2026-12-12, `99a2131` + `214b5be`)
`c8a_j1 2 1 730 centre` (1 graine × forêt et côte, 2 ans), lu avec `scripts/j1_coup_vise.py` : témoin
243 s, coup visé 262 s (×1,08). Silex, modèle : 1,10 coup par éclat au percuteur lourd (témoin 1,05) ;
énergie médiane des coups qui détachent 9,5 J ; 40 % des talons écrasés ; 54 % des coups plafonnés (les
percuteurs légers ne portent pas 10 J). **Défaut vu** : la visée ne descendait jamais. Elle part de
10,1 J, bien au-dessus des ≈ 3 J que demande un talon favorable, chaque coup réussit, et la moyenne des
réussites reste à 10 J : le tailleur frappe en novice pour toujours, et l'écrasement, invisible pour
lui, ne lui coûte rien. **Choix de Claude, 2026-12-12** : un talon écrasé se voit, et le coup réussi entre
dans la mémoire un pas plus bas (`64ca60e`, test vu rouge). La visée trouve alors son niveau entre
l'échec (on monte) et l'écrasement (on descend), sans constante nouvelle.
Après `64ca60e` (même run courte, 252 s) : silex, modèle, 1,11 coup par éclat, énergie médiane 8,5 J
(9,5 avant), 42 % de talons écrasés. La descente agit, lentement : la mémoire est la moyenne de toutes
les réussites, rangée par essai et par talon perçu, et un écrasement n'y pèse qu'un pas. Deux ans
d'une graine ne jugent rien : c'est le banc qui le dira, sans retoucher la règle (règle 10). Limite
du relevé : les coups plafonnés ne sont pas séparés entre percuteurs lourds et légers ; la prédiction
« < 5 % au favorable, lourds » ne se lit pas telle quelle.

### 4.9 Banc demandé à la session sim (2026-12-12)
Commit `64ca60e` (code du pas V), sur la Pi : pour chaque variante `temoin`, `v`, `v_exces`, `v_pas15`,
`v_cv037`, `c8a_j1 4 8 9125 centre <variante>` puis `c8a_j1 4 8 9125 defavorable <variante>` ; sorties
dans `out/j1/c8a[_defavorable][_<variante>]/` (le témoin sans suffixe). Durée attendue : 20 à 25 min
par run au centre, 15 à 20 au défavorable, soit 3 à 4 h pour les dix. Lecture :
`scripts/j1_coup_vise.py` et `scripts/j1_c8a_points.py` sur chaque journal.
**Banc lancé** (2026-12-12, 00:59 heure de Paris, session sim) : commit `64ca60e` (branche `j1-pas-v` sur la
Pi, binaire figé `out/bin/c8a-V/`), file `~/cairn/out/q20_c8a_v.sh`, sorties copiées dans
`out/j1c8a-V/` ; fini à 04:18, dix runs, code 0 (23 min au centre, 17 au défavorable).

**Relecture de L13 et du coup visé (`312e5a5`, session sim) : bonne pour l'intégration.** Trois points à
surveiller, sans bloquer :
1. `REQUIS_REFERENCE_J` est figé pour k = 2,5 : si un banc fait varier l'exposant du talon, la forme
   « excès » se décale. À calculer par `l1_eclat::energie_requise_j(5,5, kic, k)` au prochain passage.
2. Un coup visé faible descend sous `VITESSE_COUP_MIN` sans que « L3 » entre dans `hors_domaine` : c'est
   physiquement possible (un coup léger), mais ce n'est plus marqué.
3. Un bloc gardé d'un jour à l'autre (porté, ou l'ouvrage en main du pas D) dont le talon est écrasé
   reste sans talon pour toujours ; seuls les rognons neufs du jour en retrouvent un. Cela va au-delà de
   « ce jour-là » (§4.4). À compter dans le journal du banc (blocs portés sans talon) avant de corriger ;
   la correction naturelle, reprendre un talon, n'est pas sourcée.

### 4.10 Lecture du banc du pas V (Pi, `64ca60e`, `c8a_j1 4 8 9125`, 16 graines de forêt et de côte)
Sorties : `~/Cairn/out/j1c8a-V/`. Le témoin rejoue A+B+D au point près (centre 15/24, N-H 328/480 ;
défavorable 23/24, N-H 181/480) : sans visée, rien ne change. Lu avec `scripts/j1_coup_vise.py` et les
rapports.

| Silex, modèle | témoin | v | v_exces | v_pas15 | v_cv037 |
|---|---|---|---|---|---|
| favorable : coups par éclat (lourd) | 1,05 | 1,15 | 1,16 | **1,40** | 1,09 |
| favorable : énergie médiane qui détache (J) | — | 8,5 | 8,5 | 6,5 | 8,5 |
| favorable : talons écrasés | — | 41 % | 40 % | 31 % | 40 % |
| défavorable : éclats au percuteur lourd (25 ans, 16 graines) | 1 663 | **43** | 53 | 82 | 11 |
| défavorable : coups par éclat | 10,9 | 114 | 99 | 66 | 310 |
| défavorable : talons écrasés | — | **79 %** | **30 %** | 89 % | 82 % |
| C8a centre / défavorable | 15 / 23 | 15 / 22 | 15 / 22 | 15 / 22 | 15 / 23 |

Contre les prédictions (§4.5, §4.6) :
- **Tenues** : énergie médiane au favorable dans 2-10 J (6,5 à 8,5) ; talons écrasés au favorable dans
  10-45 % (31 à 41 %) ; éclats de silex au défavorable en baisse d'au moins moitié (−95 à −99 %, aux
  quatre variantes) ; forme « excès » contre « totale » : au défavorable, écrasés plus bas d'au moins
  moitié (30 % contre 79 %), au favorable à ±5 points (40 contre 41 %) ; durée d'une run ≈ ×1.
- **Hors de la prédiction, dans le seuil** : coups par éclat au favorable, 1,09 à 1,16 (prédit 1,2 à 2,0 ;
  seuil 1,1) ; **la validation (1,4 à 2 coups par éclat) ne tient qu'au bout ×1,5 du pas** (1,40), pas
  au centre : elle ne compte pas (règle 11 B2).
- **Non mesurées** : la part des coups plafonnés au percuteur lourd (relevé non séparé) ; la stabilité
  de la visée d'une croyance (point 2 de la relecture : la visée n'est pas au journal).

**Ce que cela dit :**
- **Le silex au talon défavorable devient presque intaillable** : de 1 663 éclats à 11-82 en 25 ans sur
  16 graines. Il faut 14 à 139 J, un percuteur de 0,7 kg en porte 28 au plus, et presque tout coup qui
  réussit écrase le talon (forme totale). C'est ce que la v2a supposait déjà au §6.5 de `J1-v2.md` (« le
  silex ne se taille presque plus »), maintenant par la physique du coup et non par un tirage.
- **C8a ne bouge pas** (15/24 au centre, 22-23/24 au défavorable, aux cinq variantes) : il est porté par
  la pierre inventée, qui reste taillable.
- **Le tailleur reste novice** : l'énergie des coups qui détachent se tient vers 8,5 J (6,5 J au pas
  ×1,5), près des 10,1 J des novices de Nonaka, loin des 4,4 J des experts. La mémoire est la moyenne
  de toutes les réussites : un écrasement n'y retire qu'un pas, et elle ne descend que lentement.
  C'est un résultat du modèle, pas un réglage à faire (règle 10) ; il dit que la règle d'apprentissage
  retenue n'apprend pas la retenue en 25 ans.

**Ce que j'ai pu manquer** : la forme « excès » fait tomber l'écrasement au défavorable de 79 à 30 %,
sans changer C8a ni le nombre d'éclats d'un ordre de grandeur (43 contre 53) : la porte du défavorable
est l'énergie maximale, pas l'écrasement. Le choix entre les deux formes ne pèsera que là où l'énergie
suffit (le favorable, où elles coïncident). Et la visée n'est pas au journal : sa stabilité, point 2 de
la relecture, n'a pas de mesure.

**Commits après le rebase sur `main` (2026-12-12)** : `e5b430b` (V0), `2f1c59e` (L13 et le coup visé, ex
`312e5a5`), `5d9e83d` (mémoire du coup, ex `99a2131`), `2d246c0` (talon hors des croyances, ex
`214b5be`), `be4dda1` (la descente, ex `64ca60e`). Le code de `be4dda1` est celui de `64ca60e`, le commit
du banc (`git diff` vide sur `crates/`).

## Débat (2026-12-12, contre-lecture du pas V, contradicteur, un tour)
1. **« Le tailleur reste novice » n'est pas la règle mais sa vitesse** : la moyenne cumulée ne descend
   qu'en log(n) ; la mémoire est fragmentée par talon (chaque éclat tire un talon neuf, donc une clé
   neuve, qui lit l'a priori global quasi figé) ; les coups plafonnés inscrivent l'énergie visée, pas
   celle portée. **Retenu** : ma lecture du §4.10 est trop forte ; trois causes possibles, non séparées.
   Mesure proposée (compteurs, départ à 4,4 J) : en attente du point de cap.
2. **`pas` sert à la montée et à la descente** depuis `64ca60e` : le bras ×1,5 change les deux, et les
   prédictions du §4.5 visaient un modèle sans descente. **Retenu** : la ligne « validation au bout
   ×1,5 » ne vaut rien ; les « tenues » du §4.10 portent sur un modèle que les prédictions ne décrivaient
   pas. Et le 1,4-2 de Bril est sur nucléus préparé, au percuteur de 600 g.
3. **« C8a ne bouge pas » est vrai par construction** (steppe 8/8 ; points 1 et 3 à 16/16 ; le point 2 se
   joue sur le rang du premier gardé, identique entre témoin et V). **Retenu** : ce n'est pas une
   information. Ce qui a bougé : les légers sur la pierre inventée détachent 2,5 fois plus au centre.
4. **Les légers frappent maintenant toujours à 9 m/s** (visée ≈ 8,5 J, au-dessus de ce qu'ils portent) :
   la porte de la vitesse maximale revient par ce côté. **Retenu** ; ce que l'humain retient d'un coup
   plafonné (effort, vitesse sentie, énergie visée) est une question de modèle.
5. **« Le silex défavorable devient intaillable »** tient au plafond de 9 m/s (un tailleur, deux essais),
   à la queue de la lognormale et à L13 hors domaine (> 20 J), et ne vaut qu'à un coup par heure.
   **Retenu** : conclusion bornée à ce régime.
6. **Pour C1** : en séance, chaque échec monte la visée d'un pas ; ≈ 15 échecs mènent au plafond, et la
   séance redevient la porte du §3.9. **Retenu** : table de `j1_p_coup.py` avec la règle V en séance,
   sans banc, avant tout code de C1.
7. **N-H frappe avec une mémoire faite de ses tirages** : « seul le choix les distingue » (§4.4) est faux ;
   l'écart modèle contre N-H mêlera choix et savoir-faire. **Retenu** : à mesurer (énergies visées,
   N-H contre modèle, par graine) avant C1.
8. **Sommes sur 16 graines, sans étendue ni sens par graine** (règle 7). **Retenu.**

**Le chantier sert-il encore son but ?** Le contradicteur répond : de moins en moins ; C8a ne peut pas
bouger par le coût (pré-mortem du pas C), V le confirme, et le risque est un sous-pas « V' » (mémoire,
coups plafonnés). L'échéance du 2026-12-18 n'est pas tenable avec C1, C2, le feu et le guide. Question
de point de cap posée à l'utilisateur (2026-12-12).

## 5. La grandeur du choix, mesurée sur les journaux existants (recadrage du 2026-12-12)
**Grandeur** (`scripts/j1_choix.py`) : pour chaque graine de forêt et de côte, (a) la part des coups de
percuteur de pierre portés sur la pierre inventée plutôt que sur le silex, (b) la part de ces coups au
percuteur léger (< 0,3 kg) ; le modèle (une run) contre la moyenne des 20 N-H de la même graine.
**Verdict par signe** : le modèle choisit autrement que le hasard si l'écart va dans le même sens sur
au moins **13 graines sur 16** (seuil écrit avant, §3).

**Prédictions** (écrites avant la lecture ; journaux v1c, A, A+B, A+B+D, V centre) :
| Bras, point | (a) inventée : modèle > N-H | (b) légers : modèle < N-H |
|---|---|---|
| défavorable, tous bras | ≥ 13/16 (la pierre facile donne des éclats, le silex non) | ≥ 13/16 (un léger ne détache pas) |
| centre, tous bras | 5 à 11/16 (les deux pierres détachent au lourd : pas de préférence) | 5 à 11/16 |
| V contre A+B+D, défavorable | au moins autant de graines | au moins autant |
Fausse si : une ligne « ≥ 13/16 » sous 13, ou une ligne « 5 à 11 » hors de cet intervalle.

### 5.1 Lecture (2026-12-12, `scripts/j1_choix.py`, journaux `~/Cairn/out/j1c8a-*`)
Graines où le modèle s'écarte de N-H dans le sens dit (sur 16), écart médian entre parenthèses :

| Bras | centre (a) inventée ↑ | centre (b) légers ↓ | défavorable (a) inventée ↑ | défavorable (b) légers ↓ |
|---|---|---|---|---|
| v1c | 10 (+0,02) | 1 (+0,02) | 11 (+0,03) | 8 (0,00) |
| A | 10 (+0,01) | **0 (+0,09)** | 15 (+0,03) | **0 (+0,09)** |
| A+B | 16 (+0,02) | **0 (+0,14)** | **16 (+0,32)** | **16 (−0,19)** |
| A+B+D | 16 (+0,02) | **0 (+0,13)** | **16 (+0,33)** | **16 (−0,19)** |
| V | 16 (+0,03) | **0 (+0,15)** | **16 (+0,45)** | **16 (−0,22)** |

Contre les prédictions du §5 : **tenues** au défavorable dès A+B (a et b, 16/16), V au moins autant que
A+B+D (écart +0,45 contre +0,33). **Fausses** : au défavorable, v1c (11 et 8) et A (b : 0/16, dans
l'autre sens) ; au centre, (a) à 16/16 dès A+B (prédit 5 à 11 ; l'écart reste petit, +0,02) et (b) à 0 ou
1/16 partout (prédit 5 à 11) : **au centre, le modèle frappe plus souvent au percuteur léger que le
hasard**, sur chaque graine (+0,09 à +0,15).

**Ce que cela dit :**
- **Le modèle choisit, et C8a ne le voyait pas.** Au talon défavorable, dès que la bande refait ses
  outils (B), il porte 32 à 45 points de plus de ses coups sur la pierre facile que le hasard, et 19 à 22
  points de moins au percuteur léger, sur les 16 graines. C'est un choix par le résultat (ce qui a
  donné un éclat), pas encore par l'effort.
- **B le rend visible** : sans refaire (v1c, A), le choix n'a pas l'occasion de se répéter.
- **Le goût du modèle pour les légers au centre** est à expliquer avant C1 : un « percuteur léger » est
  aussi un éclat tenu (`Taille`, doc des champs), et au centre un léger sur la pierre inventée détache
  (≈ 0,3 par coup, `J1-v2b-pasC.md` §3.9). Lecture à faire, pas encore une conclusion.
- **Pour C1 et C2** : la base existe, et elle est déjà nette au défavorable. Le pas C se jugera sur ce
  qu'il ajoute à ces écarts, graine par graine.

### 5.2 Le goût du modèle pour les légers au centre : hypothèse avant la mesure (2026-12-12)
Lu dans les journaux (A+B, centre, par run de forêt ou de côte) : le modèle porte 1 000 coups légers sur
la pierre inventée (réussite 0,10) et 863 sur le silex (0,00) ; N-H 183 (0,27) et 181 (0,02). Le modèle
frappe donc plus souvent au léger **et** y réussit moins que le hasard : ce n'est pas un choix par le
résultat. **Hypothèse** : c'est l'exploration. Une fois ses outils bons, tout essai connu promet un gain
nul (`espoir` : valeur − meilleur, borné à 0) et tout essai jamais vu promet le gain a priori (0,1) ; un
**éclat** pris comme percuteur a une signature presque toujours neuve (masse, arête, talon perçus), et le
modèle frappe avec. **Prédiction** (run courte VM, `c8a_j1 2 1 730 centre`, témoin) : au moins 70 % des
coups légers du modèle sont portés avec un éclat, contre moins de 50 % pour N-H. **Fausse si** le modèle
est sous 50 %, ou si l'écart modèle − N-H est sous 20 points. Mesure : un compteur des coups portés avec
un éclat (`coups_eclat`, relevé seul, lu par personne dans la run).
**Mesure** (VM, 2026-12-12, compteur `coups_eclat` sur `1a9131a`+, témoin A+B+D, 1 graine × forêt et
côte, 2 ans, 371 s) : **76 et 78 %** des coups légers du modèle (inventée, silex) sont portés avec un
éclat, contre **21 %** pour N-H ; ces coups détachent 0,02 et 0,00 fois. **Prédiction tenue** (≥ 70 %
contre < 50 %, écart > 20 points). Une graine et deux ans : c'est un diagnostic du mécanisme, pas un
chiffre de C8a. **Ce que cela dit** : le goût du modèle pour les légers au centre est de l'exploration,
pas un choix par l'effort. Tout essai connu promet zéro une fois les outils bons, et un éclat pris comme
percuteur se présente presque toujours comme un essai neuf. Conséquence pour la grandeur du §5 : (b), la
part des légers, mêle exploration et choix ; **au centre, elle se lit sans les coups à l'éclat** (galets
seuls), ce que le compteur permet dès le prochain banc.

### 5.3 La séance avec la règle V, calculée avant C1 (2026-12-12, `scripts/j1_seance_v.py`, sans banc)
Séance = un essai de frappe répété jusqu'au premier éclat, ou jusqu'à 360 coups (10 s) ou 1 800 (2 s) ;
la visée suit la règle V (montée d'un pas par échec), plafonnée à 9 m/s. k = 2,5, 2 000 tirages :

| bout, roche, percuteur | séance réussie, 360 et 1 800 coups | coups de la séance réussie (médiane) |
|---|---|---|
| favorable, silex ou inventée, 0,363 et 0,698 kg | 1,00 | 1 |
| défavorable, silex, 0,363 | 0,01 | 3 à 14 |
| défavorable, silex, 0,698 | **0,20 à 0,24** | 3 à 20 |
| défavorable, inventée, 0,363 | 0,39 à 0,42 | 1 à 7 |
| défavorable, inventée, 0,698 | **0,71 à 0,74** | 2 à 14 |

Le même aux trois réglages (pas ×1,07 ou ×1,5, CV 0,37 ou 0,53), au départ du novice (10,1 J) comme de
l'expert (4,4 J). **Ce que cela dit** : la séance réussit en moins de 20 coups, ou jamais. La visée atteint
le plafond en une quinzaine d'échecs, et passé ce point, chaque coup porte ½ m (9 m/s)² : il détache si le
talon le permet, sinon jamais. **La durée d'un coup (2 ou 10 s) ne change rien** : la porte est l'énergie
maximale d'un percuteur, pas le nombre de coups. Point 6 de la contre-lecture confirmé, et les valeurs
rejoignent celles du §3.9 de l'archive (0,21 et 0,72 à 9 m/s, sans visée).

## 6. C1 : la séance (coût non lu)
### 6.1 Le plan du code
- **La séance** (`Constantes.seance`, durée d'un coup aux bouts 2 et 10 s) : un essai de frappe sur une
  roche à talon ou sur un os long se répète, chaque coup par la physique (`physique_visee`), la visée
  relue dans la mémoire après chaque coup, jusqu'au premier éclat (ou l'os ouvert), ou jusqu'à N = 3 600 s
  ÷ durée d'un coup. Les autres essais : un appel, comme avant. L'heure est comptée entière (décision 1).
- **Arrêt exact** : un coup **plafonné** qui échoue sur une roche à talon dit que tout coup suivant échoue
  aussi (l'énergie ne dépasse jamais le plafond, et le talon n'a pas changé) ; de même un coup sans issue
  physique (pas de coup visé rendu : silex gâté, propriété absente). Les coups restants sont comptés
  dans le relevé sans être tirés. La mémoire ne retient que les coups tirés : la suite ne ferait que
  monter une visée déjà au plafond.
- **Le relevé** compte chaque coup (coups par éclat : par séance, désormais), et compte à part les
  séances par roche et par classe de percuteur (`essais_lourds`, `essais_legers`), pour lire la grandeur
  du §5 en essais, comme le témoin.
- **N-H** fait les mêmes séances (la physique vaut pour tous) ; ne diffère que le choix.
- **Témoin** : `v` (A+B+D et le coup visé, `64ca60e`, banc déjà fait). Bras : `v_c1_10s` et `v_c1_2s`.
- **Tests rouges** : (1) un talon favorable au percuteur lourd : une séance d'un coup, un éclat ; (2) un
  talon trop épais pour le plafond : pas d'éclat, N coups comptés, la physique appelée au plus 60 fois ;
  (3) un os long s'ouvre dans la séance.

### 6.2 Prédictions (écrites avant le code ; `c8a_j1 4 8 9125`, 16 graines de forêt et de côte, contre `v` ;
chaque ligne vaut aux deux bouts, 2 et 10 s)
| Grandeur | `v` | Prédiction C1 | Fausse si |
|---|---|---|---|
| défavorable, éclats de silex au lourd (modèle, 25 ans) | 43 | 400 à 3 000 (séance à 0,2 au lieu d'un coup à ≈ 0,01) | < 200 |
| défavorable, (a) inventée, modèle > N-H, en essais | 16/16, +0,45 | ≥ 13/16, écart médian de +0,15 à +0,45 (le silex épais rend un peu) | < 13/16, ou > +0,45 |
| défavorable, (b) légers, modèle < N-H, en essais | 16/16 | ≥ 13/16 | < 13/16 |
| centre, coups par éclat au lourd (silex) | 1,15 | 1,0 à 1,2 (la séance réussit au premier coup) | > 1,3 |
| C8a centre / défavorable | 15 / 22 | 13-17 / 19-24 | hors |
| 2 s contre 10 s | — | même valeur à ±5 % sur chaque ligne (la porte est l'énergie, §5.3) | écart > 10 % |
| durée d'une run (Pi, centre) | 23 min | ≤ ×1,5 | > ×2 |

Non prédit, relevé : C1b (l'os s'ouvre dans la séance) et la part des essais par geste.
