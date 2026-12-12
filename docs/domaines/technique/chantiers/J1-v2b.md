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

### 6.3 Runs courtes (VM, 2026-12-12, `c8a_j1 2 1 730 centre`, 1 graine × forêt et côte)
- **`v` rejoué au bit près** par le code de C1 sans séance (63 lignes de journal, 0 champ différent) : le
  passage du coup par la fonction `seance` ne change rien quand la séance est éteinte.
- **Défaut trouvé et corrigé avant le banc** : le relevé ne vérifiait plus que l'essai est une frappe
  (frotter ou lier un galet sur un rognon comptait un coup) ; test vu rouge, corrigé.
- `v_c1_10s` (251 s, contre 264 s pour `v`) : chaque séance au percuteur lourd donne un éclat (modèle
  et N-H, silex et inventée) ; 1,12 à 1,14 coup par éclat de silex au lourd (prédit 1,0 à 1,2) ; une
  séance au léger frappe presque toujours l'heure entière (≈ 360 coups) sans éclat.

### 6.4 Banc demandé à la session sim (2026-12-12)
Commit `2edd210`, sur la Pi : `c8a_j1 4 8 9125 centre v_c1_10s`, `… defavorable v_c1_10s`, `… centre v_c1_2s`,
`… defavorable v_c1_2s`. Témoin : `v` du banc du pas V (`64ca60e`, `~/Cairn/out/j1c8a-V/`), que ce code
rejoue au bit près (§6.3). Lecture : `scripts/j1_choix.py`, `scripts/j1_coup_vise.py`, rapports.

### 6.5 Lecture du banc C1 (Pi, `2edd210`, `c8a_j1 4 8 9125`, 16 graines de forêt et de côte)
Sorties : `~/Cairn/out/j1c8a-C1/` ; témoin `v` (`~/Cairn/out/j1c8a-V/`). Lu avec `scripts/j1_choix.py`,
`scripts/j1_coup_vise.py` et les rapports.

| Grandeur | `v` | C1, 10 s | C1, 2 s | Prédit | Verdict |
|---|---|---|---|---|---|
| défavorable, éclats de silex au lourd (modèle) | 43 | **5 107** | 5 107 | 400 à 3 000 (faux si < 200) | sens tenu, **au-dessus** de la fourchette |
| défavorable, séances réussies au lourd, silex / inventée | — | 0,24 / 0,65 | idem | 0,20-0,24 / 0,40-0,74 (§5.3) | tenu |
| défavorable, (a) inventée, modèle > N-H, en essais | 16/16, +0,45 | **16/16, +0,20** | idem | ≥ 13/16, +0,15 à +0,45 | tenu |
| défavorable, (b) légers, modèle < N-H | 16/16, −0,22 | 16/16, −0,14 | idem | ≥ 13/16 | tenu |
| centre, coups par éclat de silex au lourd | 1,15 | 1,16 | 1,17 | 1,0 à 1,2 | tenu |
| C8a centre / défavorable | 15 / 22 | 15 / 21 | 15 / 21 | 13-17 / 19-24 | tenu |
| 2 s contre 10 s | — | — | — | ±5 % | **tenu exactement** : mêmes éclats, mêmes choix, au bit près ; seul le nombre de coups compté change |
| durée d'une run (centre) | 23 min | 24 min | — | ≤ ×1,5 | tenu |

**Ce que cela dit :**
- **La séance rend le silex épais taillable sur ses talons les plus minces** : 43 → 5 107 éclats en 25 ans
  (une séance lourde sur quatre réussit). Le modèle y retourne : 21 348 séances de silex au lourd contre
  4 916 coups en `v`. Ma fourchette (400 à 3 000) sous-estimait ce retour : elle supposait que l'effort du
  modèle sur le silex resterait celui de `v`.
- **Le choix suit le résultat** : la pierre inventée garde l'avantage sur toutes les graines, mais l'écart
  au hasard tombe de +0,45 à +0,20, parce que le silex donne maintenant quelque chose. La grandeur du
  choix est sensible à la physique, dans le sens attendu.
- **La durée d'un coup ne compte pas**, au bit près (§5.3 confirmé au banc) : la fourchette non sourcée
  de 2 à 10 s n'a plus à l'être pour C1. Elle comptera pour C2, où le coût lu dépend du nombre de coups.
- **Rien ne change au centre** : chaque séance au lourd réussit au premier coup, comme un essai de `v`.

**Ce que j'ai pu manquer** : en séance, une séance au léger (galet de 28 g, éclat) frappe l'heure entière
sans rien détacher, et cela n'a aucun prix pour le modèle (le coût n'est pas lu). C'est exactement ce que
C2 doit faire voir ; mais au centre, ce sont surtout des éclats essayés par exploration (§5.2), que le coût
lu fera reculer pour une raison étrangère au choix entre deux pierres. Le juger à part dans C2.

## 7. C2 : le coût lu
### 7.1 La croyance du coût (choix de Claude, 2026-12-12 ; répond au point 8 du pré-mortem, `J1-v2b-pasC.md` §3.7)
- **Le coût observé d'un essai**, en joules : une frappe coûte ses coups, chacun sa durée au MET de la
  taille (× métabolisme de base, Schofield : 77 W homme, 67 W femme, 60 kg) plus l'énergie du coup au
  rendement des bras (0,11, Zinner 2016, passe 14) ; les coups comptés sans être tirés (séance sans
  issue) portent l'énergie du dernier coup, au plafond. Les autres gestes coûtent l'heure entière, sans
  coup. Exact : l'humain sait combien de coups il a donnés (pas de bruit de Weber).
- **Par signature d'essai**, comme la valeur, et non par talon perçu (le talon dans la clé referait de
  chaque rognon un essai neuf, V0) ni par besoin (une séance coûte la même chose quel que soit le besoin).
- **Appris par l'essai propre et par qui le voit faire** (même tirage p_voir, confiance 1 et 0,5, moyenne
  pondérée) ; le récit du soir ne dit que la valeur. Sans seuil de confiance : toute observation passe
  déjà le seuil de la valeur (1 et 0,5 ≥ 0,5).
- **Un essai jamais fait ni vu** : la moyenne des coûts des essais propres (décision 2) ; avant tout
  essai, l'heure d'un geste sans coup.
- **Le choix** : poids = base N-H × espoir ÷ coût cru. N-H et le glouton ne lisent pas le coût.
- **Ce que la structure du choix implique** (lu dans le code, à mesurer) : un essai connu n'a d'espoir que
  s'il promet plus que le meilleur objet porté ; les essais neufs pèsent tous le même a priori. Le coût
  ne peut donc départager que (1) des essais connus d'espoir positif (appris surtout par la vue ou le
  récit, ou après un départ de camp), et (2) ces essais contre l'ensemble des essais neufs, que l'a
  priori pèse en bloc. Il ne départage pas deux essais neufs. D'où un compteur, avant les prédictions :
  la part des séances du modèle tirées sur une croyance retenue (`essais_crus`).

### 7.2 Le plan du code
- `Constantes.cout_lu: Option<CoutLu { met }>` ; demande la séance. Bras aux deux bouts du coût d'un coup
  (durée non sourcée × MET 1,5-2,5) : **`v_c2_bas`** (2 s, MET 1,5) contre le témoin `v_c1_2s`, et
  **`v_c2_haut`** (10 s, MET 2,5) contre `v_c1_10s` ; la conclusion ne compte que si elle tient aux deux.
- Les poids du cache gardent l'espoir ; un second vecteur garde l'inverse du coût cru (0 : inconnu) ;
  l'a priori, qui change à chaque essai, s'applique au tirage. Sans coût lu, le tirage est celui de C1 au
  bit près.
- **Tests rouges** (vus rouges le 2026-12-12, le coût retiré du tirage puis l'énergie retirée du coût) :
  (1) deux essais de même espoir, l'un cru deux fois plus cher, pèsent dans le rapport inverse ; un coût
  vu compte à 0,5 et n'entre pas dans l'a priori ; avant tout essai, l'a priori est l'heure ; sans coût
  lu, les poids au bit près ; (2) une séance sans issue coûte l'heure plus 360 coups au plafond, un coup
  qui détache 300 fois moins ; chauffer ou frotter coûtent l'heure.

### 7.3 Avant les prédictions : où le coût peut agir (VM, 2026-12-12, C1 + compteur `essais_crus`, `c8a_j1 2 1 730 … v_c1_10s`, 1 graine, 2 ans)
Part des séances du modèle tirées sur une croyance retenue (donc d'espoir positif) : au centre, 0,17 à
0,24 (silex) et 0,24 à 0,26 (inventée) ; au défavorable, 0,20 (silex) et **0,51 à 0,60** (inventée) ; la
steppe, 0,84. Le coût lu a donc une prise : un cinquième à la moitié des séances.

Grandeur de C1 (banc, `j1_choix.py`) : centre (a) 16/16 +0,02, (b) 0/16 +0,16 (le modèle frappe plus au
léger que N-H : l'exploration, §5.2) ; défavorable (a) 16/16 +0,20, (b) 16/16 −0,14.

### 7.4 Prédictions (écrites avant toute run de C2 ; `c8a_j1 4 8 9125`, 16 graines de forêt et de côte ; chaque ligne vaut aux deux bouts, `v_c2_bas` contre `v_c1_2s` et `v_c2_haut` contre `v_c1_10s`)
Raisonnement : une séance qui échoue coûte l'heure ; une séance lourde qui réussit au premier coup,
1/360 à 1/1 800 du temps de l'heure. L'a priori (la moyenne de ses essais, dont la plupart des gestes
coûtent l'heure) reste proche de l'heure : un essai connu, bon marché et d'espoir positif l'emporte de
loin sur chaque essai neuf. Le coût lu fait donc reculer l'exploration au profit des séances lourdes
connues, surtout sur la pierre qui réussit.

| Grandeur | C1 | Prédiction C2 | Fausse si |
|---|---|---|---|
| part des séances crues du modèle, centre (deux pierres) | ≈ 0,2 (VM) | ≥ 0,35 | < 0,30 |
| défavorable, (a) inventée, modèle > N-H | 16/16, +0,20 | ≥ 13/16, médiane +0,25 à +0,45 | < 13/16, ou médiane ≤ +0,20 |
| défavorable, (b) légers, modèle < N-H | 16/16, −0,14 | ≥ 13/16, médiane < −0,14 | < 13/16, ou médiane ≥ −0,14 |
| centre, (b) légers, écart modèle − N-H | +0,16 (0/16 sous N-H) | médiane < +0,10 (l'exploration à l'éclat recule) | médiane ≥ +0,13 |
| centre, (a) inventée, écart modèle − N-H | +0,02 | médiane de −0,05 à +0,10 (les deux pierres coûtent pareil au lourd) | hors |
| C8a centre / défavorable | 15 / 21 | 13-17 / 19-24 | hors |
| durée d'une run (Pi, centre) | 24 min | ≤ ×1,3 | > ×1,5 |

Une conclusion ne compte que si les deux bouts vont dans le même sens. **La lecture à part demandée au
§6.5** : la part des coups légers du modèle portés à l'éclat, au centre, témoin contre C2 (prédite en
baisse) : un recul du léger qui ne vient que de l'éclat est un recul de l'exploration, pas un choix entre
deux percuteurs.

### 7.5 Runs courtes (VM, 2026-12-12, `b2a97a0`, `c8a_j1 2 1 730`, 1 graine × forêt et côte, 2 ans)
- **Sans coût lu, C1 rejoué au bit près** (`v_c1_10s`, 63 lignes, 0 champ différent).
- Durées : 273 s au centre (`v_c2_haut` et `v_c2_bas`), contre 295 s pour le témoin.
- Lu avec `j1_choix.py` (2 graines : un diagnostic, pas un verdict) :

| | C1 (`v_c1_10s`) | `v_c2_haut` | `v_c2_bas` |
|---|---|---|---|
| centre, séances crues du modèle | 0,25 | 0,24 | 0,24 |
| centre, (b) écart modèle − N-H | +0,20 | +0,15 | +0,14 |
| centre, coups légers à l'éclat | 0,85 | 0,87 | 0,83 |
| défavorable, (a) écart | +0,14 | +0,21 | — |
| défavorable, séances crues | 0,45 | 0,39 | — |

- **La première ligne du §7.4 (séances crues ≥ 0,35 au centre) est probablement fausse** : elle ne monte
  pas. Diagnostic (instrumentation temporaire, non commitée ; 1 graine, 1 an, `v_c2_haut`) : la part du
  poids de tirage portée par les essais au coût connu passe de 0,37 à 0,43-0,45 (forêt, côte) ; mais le
  coût moyen de ces essais, pondéré par leur poids, est de **0,97 h**, au-dessus de l'a priori (0,57 à
  0,61 h). **Les essais connus d'espoir positif sont surtout des essais chers** : des gestes sans loi de
  durée (lier, frotter, chauffer), qui coûtent l'heure par construction, et des séances qui échouent.
  Ma prédiction supposait des séances lourdes réussies (10 s) ; ce n'en est qu'une petite part.
- **Ce que cela dit** : au centre, le coût lu pèse surtout entre les gestes, pas entre les pierres ni
  entre les percuteurs. Il pénalise les gestes à l'heure (lier, frotter, chauffer) par rapport à la
  frappe. Or « l'heure entière » pour ces gestes est une hypothèse du plan (`J1-v2b-pasC.md` §3.5), pas
  une mesure : sous C2, elle devient un facteur du choix. À dire à la lecture du banc ; hors de la
  grandeur du chantier (la part des essais **de frappe** par pierre et par percuteur).
- Le banc reste utile : le défavorable (a) monte en run courte (+0,14 → +0,21), dans le sens prédit.

### 7.6 Banc demandé à la session sim (2026-12-12)
Commit de tête de `web` (code de `b2a97a0`), sur la Pi, `c8a_j1 4 8 9125` : `centre v_c2_bas`, `centre v_c2_haut`,
`defavorable v_c2_bas`, `defavorable v_c2_haut`, et les témoins avec le nouveau compteur `centre v_c1_10s`,
`defavorable v_c1_10s` (rejouent C1 au bit près, plus `essais_crus`). Lecture : `scripts/j1_choix.py`.

### 7.7 Lecture du banc C2 (Pi, `446ea06`, `c8a_j1 4 8 9125`, 16 graines de forêt et de côte, 2026-12-12)
Sorties : `~/Cairn/out/j1c8a-C2/` ; journaux de la file : `~/Cairn/out/c8av2b-C2/`. Témoin `v_c1_10s`
rejoué avec le compteur (mêmes N-H que C1 : 326 et 287 sur 480). Lu avec `scripts/j1_choix.py`.

| Grandeur | C1 (témoin) | `v_c2_bas` | `v_c2_haut` | Prédit | Verdict |
|---|---|---|---|---|---|
| centre, séances crues du modèle | **0,52** | 0,50 | 0,50 | ≥ 0,35, en hausse depuis ≈ 0,2 (VM, 2 ans) | **réfutée** : pas de hausse ; la base de 0,2 venait d'une run de 2 ans, le témoin de 25 ans est à 0,52 |
| défavorable, (a) inventée, modèle > N-H | 16/16, +0,20 | **16/16, +0,32** | **16/16, +0,32** | ≥ 13/16, +0,25 à +0,45 | **tenu** aux deux bouts |
| défavorable, (b) légers, modèle < N-H | 16/16, −0,137 | 16/16, −0,143 | 16/16, −0,142 | ≥ 13/16, médiane < −0,14 | tenu à la lettre ; effet nul (0,005) |
| centre, (b) légers, écart | +0,155 | +0,111 | +0,109 | < +0,10 (fausse si ≥ +0,13) | entre les deux : sens tenu, ampleur en dessous |
| centre, (a) inventée, écart | +0,023 | +0,019 | +0,022 | −0,05 à +0,10 | tenu |
| C8a centre / défavorable | 15 / 21 | 17 / 22 | 17 / 20 | 13-17 / 19-24 | tenu (centre : point 2 de 7 à 9/16) |
| durée d'une run, centre | 24 min 15 | 24 min 27 | 24 min 22 | ≤ ×1,3 | tenu (×1,0) |

**Ce que cela dit :**
- **Le coût lu aiguise le choix de la pierre là où les deux pierres ne coûtent pas pareil.** Au talon
  défavorable, une séance lourde réussit 0,65 fois sur la pierre inventée et 0,24 fois sur le silex (§6.5) :
  la séance de silex coûte le plus souvent l'heure. L'écart au hasard passe de +0,20 à +0,32, sur toutes
  les graines, **identique aux deux bouts** du coût d'un coup (2 s au MET 1,5 et 10 s au MET 2,5). Au
  centre, où les deux pierres détachent au premier coup, (a) ne bouge pas : c'est ce qu'on attend d'un
  choix par l'effort, et non d'une préférence pour une pierre.
- **La durée d'un coup et le MET ne comptent pas** : le coût d'un essai se joue entre « réussi en
  quelques coups » et « l'heure perdue », pas sur le prix d'un coup.
- **Le choix du percuteur ne bouge presque pas** : (b) inchangé au défavorable, en léger recul au centre
  (+0,16 → +0,11), où le modèle frappe toujours plus au léger que N-H (exploration à l'éclat, §5.2).
- **La lecture à part du §6.5 n'est pas possible avec ce compteur** : `coups_eclat` compte les coups
  portés avec un éclat quelle que soit sa masse, et le rapport aux coups légers dépasse 1 au défavorable
  (1,17 à 1,21) : des éclats lourds servent de percuteurs. Le rapport monte au centre (0,86 → 0,94) ; on
  ne peut pas dire si le recul du léger vient des galets ou des éclats sans un compteur par classe.

**Ce que j'ai pu manquer :**
- **Une autre explication du +0,32** : puisque le coût d'une séance vaut à peu près « la part des
  échecs × l'heure », le coût lu compte une seconde fois ce que la valeur moyenne d'un essai contient déjà
  (la chance de réussir). Le modèle pèse donc la réussite au carré, plus qu'il ne lit un effort distinct.
  Les mêmes chiffres ne permettent pas de séparer les deux ; un essai où la réussite et le coût divergent
  (une pierre qui réussit souvent mais en beaucoup de coups) le ferait, et la physique gelée n'en produit pas.
- L'heure entière pour lier, frotter, chauffer et humidifier (§7.5) pèse sur le choix entre gestes ; hors
  de la grandeur, non mesuré.
- Le témoin de 25 ans a deux fois plus de séances crues que la run de 2 ans : un diagnostic sur 2 ans
  ne fixe pas la base d'une prédiction à 25 ans (prédiction réfutée pour cette raison).

## Débat (2026-12-12, contre-lecture de fin de jalon, C1 et C2, tour 1)
1. **Le +0,32 peut venir du comptage de l'heure, pas d'un effort** : une séance sans issue est facturée
   jusqu'au bout de l'heure, alors qu'un tailleur qui voit son coup au plafond échouer peut s'arrêter ; le
   coût vaut alors « part des échecs × l'heure », la réussite comptée deux fois. **Retenu comme limite**
   (déjà au §7.7) : la règle d'abandon touche la décision 1 de l'utilisateur ; hors du recadrage, piste
   d'une suite (sourcer quand un tailleur renonce à un nucléus).
2. **« Identique aux deux bouts » est vrai par construction** (un échec coûte 3 600 s quelle que soit la
   durée d'un coup). **Retenu** : les deux bouts ne testent que le prix d'un coup réussi ; les paramètres
   qui comptent (règle d'abandon, l'heure de lier, frotter, chauffer) ne sont pas couverts. Écrit ici.
3. **Le coût lu n'est payé nulle part** (le créneau est consommé quoi qu'il arrive). **Retenu comme
   limite**, déjà vue au pré-mortem (`J1-v2b-pasC.md` §3.8 : « une préférence, pas un arbitrage ») ;
   l'énergie dépensée n'entre dans aucun besoin du bac. Un coût payé est une suite.
4. **Le 16/16 contre N-H était acquis par C1** ; l'effet propre se lit en C2 − C1, apparié par graine.
   **Retenu et fait** (`j1_choix.py --apparier`, banc C2) :

| | `v_c2_bas` − C1 | `v_c2_haut` − C1 | N-H, bras − C1 |
|---|---|---|---|
| défavorable, (a) inventée, modèle | **16/16 en hausse, +0,121** | **16/16, +0,112** | ±0,001 |
| défavorable, (b) légers, modèle | 14/16 en baisse, −0,005 | 14/16, −0,004 | ±0,002 |
| centre, (a) inventée, modèle | 6/16 en hausse, −0,004 | 7/16, −0,001 | ±0,001 |
| centre, (b) légers, modèle | **16/16 en baisse, −0,046** | **16/16, −0,043** | 0,000 |

   L'effet propre de C2 passe le seuil de 13/16 sur deux lignes, aux deux bouts : la pierre au
   défavorable, le percuteur léger au centre. N-H ne bouge pas : l'effet est celui du choix.
5. **Le coût vu est tiré à part de la valeur vue** : un témoin peut connaître le coût d'un essai dont il
   ne croit pas la valeur, qui reste neuf mais pèse sur son propre coût. **Retenu** : le §7.1 (« il ne
   départage pas deux essais neufs ») est faux pour ces essais-là ; on peut le défendre (il a vu la
   durée, pas jugé l'objet pour ce besoin), mais ce n'était pas l'intention écrite. Fréquence non mesurée.
6. **Une frappe hors séance coûte un coup** (cible sans talon ni os), 360 à 1 800 fois moins qu'un autre
   geste, et abaisse l'a priori. **Retenu comme limite** ; non mesuré.
7. **C8a au centre, 15 → 17 (point 2 : 7 → 9/16)**, probablement par le choix entre gestes. **Retenu** :
   non expliqué ; la part des essais par geste n'est pas relevée.
8. **Régimes** : steppe exclue de la grandeur, 8 graines × 2 milieux, 25 ans agrégés. **Écarté pour la
   clôture** : la grandeur a été définie ainsi avant les mesures (recadrage) ; la lecture par période
   demande un relevé par période, absent.
- **Le critère de fin** : atteint à la lettre ; (a) tranché au défavorable (effet propre 16/16 aux deux
  bouts) ; (b) en partie (au centre, 16/16 mais mêlé d'exploration à l'éclat, sans compteur par classe).
- **Le chantier sert-il encore son but ?** En partie : C8a et la grandeur sont jugeables, mais avec la
  physique gelée, le choix par l'effort ne se sépare pas du choix par le résultat. Le contradicteur
  recommande de clore plutôt que de prolonger ; **retenu**.
