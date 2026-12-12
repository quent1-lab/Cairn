# J1 v2b — le coût d'un essai (ouverte le 2026-12-11, close le 2026-12-12)

Suite de la v2a ([J1-v2.md](J1-v2.md), close : §6.4 à §7). Mode complet. Ce fichier ne tient que la v2b.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos (2026-12-12)
- **Sert** : le maillon de l'essai (`docs/PLAN.md` §5) avant J3 ; rendre jugeable le choix par l'effort
  (C8a), que la v2a n'a pas pu juger parce qu'un essai coûte toujours 1 h.
- **Ouvert le** : 2026-12-11
- **Échéance** : 2026-12-23 (recadrage du 2026-12-12 ; d'abord 2026-12-18)
- **Critère de fin** : (recadré le 2026-12-12, décision de l'utilisateur) la grandeur du chantier est **la
  part des essais par pierre et par percuteur, le modèle contre N-H, apparié par graine** (seuil de signe
  13/16 écrit avant), plus C8a ; (1) cette grandeur mesurée sur les journaux existants (v1c à V), comme
  base ; (2) C1 (la séance) puis C2 (le coût lu), jugés sur elle, la table de la séance avec la règle V
  faite avant le code de C1 ; la physique du coup est gelée (V tel quel, limites dans `J1-v2b-pasV.md` §4.10 et son débat).
  Le feu entretenu et le guide sortent de la v2b (une suite, plus tard).
- **Chaîne** : J1 v1 (clos) → v2a (close) → v2b
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : 2593b87 (2026-12-12, archivage du pas V)
- **Dérogations** : 2026-12-12 : alerte du garde-fou (fichier de 406 lignes) ; décision de l'utilisateur :
  **continuer**, le cadrage du pas C archivé dans `J1-v2b-pasC.md` ; échéance et profondeur inchangées.
  2026-12-12 (second point, après la contre-lecture du pas V : le chantier sert « de moins en moins » son
  but) ; décision de l'utilisateur : **recadrer sur le choix** (critère de fin ci-dessus, physique du coup
  gelée, échéance au 2026-12-23) ; profondeur inchangée.
  2026-12-12 (troisième point, fichier de 417 lignes) ; décision de l'utilisateur : **continuer**, le pas V
  archivé dans `J1-v2b-pasV.md` ; échéance et profondeur inchangées.
  2026-12-12 (quatrième point, fichier de 406 lignes, critère de fin atteint, après la contre-lecture de C1
  et C2) ; décision de l'utilisateur : **clore la v2b** ; C1 et C2 archivés dans `J1-v2b-C.md`.

## 1. L'ordre (décision de l'utilisateur, 2026-12-11, transmise par la session sim)
Supplanté par le recadrage du 2026-12-12 (bloc Cap) et la clôture (§8) : le feu entretenu et le guide sont sortis de la v2b.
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

## 3. Le pas C — cadré, fait en deux bras, C1 et C2 (§6, §7 ; détail : [J1-v2b-pasC.md](J1-v2b-pasC.md))
Décisions de l'utilisateur : un essai est une **séance** dans le créneau d'une heure ; le coût d'un essai
jamais fait est la moyenne de ses essais ; durée d'un coup 2 à 10 s (fourchette de travail) ; **l'amont
d'abord**. Pré-mortem retenu : C en deux bras, **C1 la séance** (coût non lu) puis **C2 le coût lu**, jugés
par la part des essais par geste contre N-H, apparié par graine (seuil de signe 13/16). La table de la
chance de détacher (`scripts/j1_p_coup.py`) a montré que la séance est une porte réglée par la vitesse
maximale du coup : d'où le pas V, avant C1.

## 4. Le pas V — fait et intégré (détail : [J1-v2b-pasV.md](J1-v2b-pasV.md))
Le tailleur vise l'énergie lue dans sa mémoire (par essai et par talon perçu), monte d'un pas après un
échec, descend d'un pas quand le talon s'écrase (L13, Nonaka 2010) ; le coup est plafonné à 9 m/s.
Banc (Pi, `64ca60e`, intégré dans `main` à `632a295`) : le silex au talon défavorable devient presque
intaillable (1 663 → 11 à 82 éclats en 25 ans), C8a ne bouge pas (par construction), l'énergie des coups
qui détachent reste vers 8,5 J. Contre-lecture : la lecture « novice » est trop forte (trois causes
mêlées), le pas sert à la montée et à la descente, et la physique du coup est gelée depuis le recadrage.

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
  (≈ 0,3 par coup, `J1-v2b-pasC.md` §3.9). Tranché au §5.2 : de l'exploration.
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

## 6. C1 : la séance — fait (détail : [J1-v2b-C.md](J1-v2b-C.md) §6)
Un essai de frappe se répète jusqu'au premier éclat, ou jusqu'à la fin de l'heure (`2edd210`). Banc
(Pi, 16 graines de forêt et de côte, 25 ans) : le silex épais redevient taillable sur ses talons minces
(43 → 5 107 éclats au défavorable) ; l'écart du choix au hasard suit, (a) +0,45 → +0,20 ; la durée d'un
coup (2 ou 10 s) ne change rien au bit près ; C8a 15/24 au centre, 21/24 au défavorable.

## 7. C2 : le coût lu — fait (détail : [J1-v2b-C.md](J1-v2b-C.md) §7 et débat)
Le modèle pèse l'espoir d'un essai par son coût cru (`b2a97a0` ; croyance : choix de Claude,
`../CONTEXTE.md`). Banc (Pi, `446ea06`, code de `b2a97a0`), effet propre apparié par graine contre C1, aux deux bouts du coût
d'un coup : **au défavorable, la pierre inventée +0,12 (16/16)** ; **au centre, le percuteur léger −0,045
(16/16)** ; rien sur la pierre au centre, où les deux détachent au premier coup ; N-H ne bouge pas. C8a
17/24 et 20-22/24. Une prédiction réfutée (la part des séances tirées sur une croyance ne monte pas).

## 8. Clôture (2026-12-12, décision de l'utilisateur au point de cap)
**Ce que la v2b établit** : la grandeur du choix (part des essais par pierre et par percuteur, modèle
contre N-H, apparié par graine) est mesurable et sensible à la physique et au coût dans le sens attendu ;
le choix de la pierre bat le hasard sur toutes les graines au talon défavorable dès A+B, et le coût lu
l'aiguise. **Ce qu'elle n'établit pas** : un choix par l'effort distinct du choix par le résultat. Le
coût d'une séance vaut à peu près « part des échecs × l'heure » (l'heure comptée entière, décision 1) et
n'est payé nulle part : le modèle compte surtout deux fois la chance de réussir. C8a reste réfuté au
centre (17/24, seuil 19).

**Pistes d'une suite** (non ouvertes) : une règle d'abandon sourcée (quand un tailleur renonce à un
nucléus) à la place de l'heure comptée entière ; un coût payé (le temps gagné réutilisable, ou l'énergie
dans un besoin) ; des durées sourcées pour lier, frotter, chauffer ; un compteur des coups légers galet
contre éclat ; le feu entretenu et le guide, sortis de la v2b au recadrage ; l'usure, la pierre de la
steppe, la révision du classement (`J1-v2.md` §7).

**Ce que j'ai pu manquer** : la steppe (0,84 de séances crues) est hors de la grandeur ; la lecture
agrège 25 ans alors que les séances crues doublent entre 2 et 25 ans ; le coût vu peut rendre lourd un
essai neuf (`J1-v2b-C.md`, débat, point 5) ; la hausse de C8a au centre (15 → 17) n'est pas expliquée.
