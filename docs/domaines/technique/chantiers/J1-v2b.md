# J1 v2b — le coût d'un essai, puis le feu entretenu (cadrage, 2026-12-11)

Suite de la v2a ([J1-v2.md](J1-v2.md), close : §6.4 à §7). Mode complet. Ce fichier ne tient que la v2b.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : le maillon de l'essai (`docs/PLAN.md` §5) avant J3 ; rendre jugeable le choix par l'effort
  (C8a), que la v2a n'a pas pu juger parce qu'un essai coûte toujours 1 h.
- **Ouvert le** : 2026-12-11
- **Échéance** : 2026-12-18 (attribution de C8a entre A et B, puis pas C cadré, codé et mesuré) ; le feu
  entretenu reçoit son échéance après le pas C
- **Critère de fin** : (1) C8a mesuré aux bras A et A+B, prédictions du §2 lues (**fait**, §2 et `J1-v2b-c8a.md`) ; (2) le
  pas V (la vitesse du coup selon la cible, §3.9) puis le pas C en deux bras, C1 la séance et C2 le coût
  lu, chacun mesuré contre A+B+D aux deux bouts de la durée d'un coup, jugé par la part des essais par
  geste contre N-H, apparié par graine (§3.8) ; (3) le feu entretenu, pour juger D ; (4) le guide révisé avant tout
  classement. L'usure et la pierre de la steppe restent dans la liste, sans place fixée (§1).
- **Chaîne** : J1 v1 (clos) → v2a (close) → v2b
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : 3012a87 (2026-12-11, ouverture de la v2b ; d5705ac avant le rebase)
- **Dérogations** : aucune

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

## 3. Le pas C : la durée d'un essai selon le geste, et son coût

### 3.1 Ce que fait le code (lu à `d5705ac`, `crates/bac/src/run.rs`)
- Un jour a `heures_libres_par_jour / cout_essai_h` = 4 créneaux d'une heure (l. 458). À chaque créneau,
  l'humain essaie avec la probabilité de son plus grand manque, sinon il se repose (l. 509-521).
- **Un essai, c'est un geste, un coup ou une chauffe, et une heure**, quel que soit le geste
  (`heures_essai += cout_essai_h`, l. 586). Deux gestes seulement ont une loi : frapper et chauffer
  (`GESTES_AVEC_LOI`, l. 42).
- Le choix pèse chaque essai à portée par son **espoir** : le gain cru sur le meilleur objet, ou
  `gain_a_priori` = 0,1 pour un essai pas encore assez cru (l. 167-172). Rien ne pèse le coût.
- Un essai se reconnaît à sa signature : le geste et la signature de chaque objet, forme comprise. Frapper
  avec un percuteur léger ou avec un lourd font donc deux essais distincts.

### 3.2 Le défaut, et ce que C doit changer
- **Référence : la réalité modélisée.** Un coup prend quelques secondes ; une chauffe de silex prend des
  heures. Un percuteur léger qui ne détache qu'un coup sur vingt coûte plus de coups, donc plus de temps et
  d'énergie, qu'un lourd qui détache presque à chaque coup. Dans le modèle, tout essai vaut une heure et
  un coup : le coût ne peut départager ni deux pierres ni deux percuteurs (`J1-v2.md` §5, calcul : le
  temps fait 400 à 600 kJ, un coup moins de 0,4 kJ).
- **Type de chantier : B** (règle 11), un mécanisme faux par construction. Entrées à sourcer en fourchette
  (demande au sourceur du 2026-12-11) : rythme de frappe, coups par éclat, durée d'une chauffe, coût
  métabolique de la taille. Le rendement des bras (0,11) est déjà sourcé (`SOURCES.md` l. 416).
- **Ce qui émerge, ce qui entre** (règle 10) : la durée d'un coup et celle d'une chauffe sont physiques,
  elles entrent comme constantes. **Le nombre de coups d'un essai ne doit pas entrer** : il vient de la loi
  de détachement (L3), qui dit déjà si un coup détache.

### 3.3 Deux questions pour l'utilisateur (2026-12-11) — réponses : 1 (a) et 2 (a), sur la recommandation (`../CONTEXTE.md`)
1. **Qu'est-ce qu'un essai ?**
   - (a) **Une séance dans le créneau d'une heure** (recommandé). On répète le geste jusqu'au premier
     résultat (un éclat détaché) ou jusqu'à la fin de l'heure. La durée vient des coups qu'il a fallu, et le
     coût de cette durée et de ces coups. Le reste de l'heure est perdu. Le nombre d'essais par jour ne
     change pas, ni la durée des runs. Seul le choix change : un essai qu'on croit long ou coûteux est
     moins tiré.
   - (b) **Une séance, et le temps gagné sert à un autre essai.** C'est plus réel : un éclat obtenu en deux
     minutes laisse 58 minutes pour autre chose. Mais le nombre d'essais par jour peut être multiplié par
     10 à 50, et la durée des runs avec lui (aujourd'hui 4 à 23 min par run C8a). Il change aussi le temps
     d'essai, donc B. Ce sont deux changements à la fois.
   - (c) **Un coup = un essai**, d'une durée de quelques secondes. C'est le plus fin, mais il est hors de
     portée : environ 1 000 fois plus d'essais.
2. **Combien coûte un essai jamais fait ?** L'humain ne connaît pas la physique : le coût d'un essai, il
   l'apprend comme sa valeur, par la moyenne de ce qu'il a observé. Pour un essai nouveau, il faut un a
   priori, comme `gain_a_priori` pour le gain.
   - (a) **La moyenne des coûts de ses essais déjà faits** (recommandé). Rien de nouveau à régler, et ce
     coût évolue avec ce qu'il sait faire.
   - (b) **Une heure entière**, le pire cas. Il freine l'exploration : un essai connu et rapide l'emporte
     toujours sur un essai nouveau.
   - (c) **Le coût réel, connu d'avance.** C'est le plus simple, mais l'humain saurait alors ce qu'il n'a
     jamais vécu, ce qui contredit l'émergence.

### 3.4 Les entrées (passe 15 de `../SOURCES.md`) et ce qu'elles changent
- **Coups par éclat** : 1,4 à 2 coups sur un nucléus préparé, au percuteur de 600 g (Bril et al. 2015).
  Ce chiffre **valide** la loi L3, il n'y entre pas : le nombre de coups d'une séance vient de la loi.
- **Énergie d'un coup** : 1 à 3,6 J à l'impact (même source), soit 10 à 35 J métaboliques au rendement
  0,11.
- **Durée d'un coup : introuvable.** Calcul d'ordre de grandeur, à vérifier : à 1,5-2,5 MET pour 60 kg
  (≈ 100-170 W), un coup de 2 à 10 s coûte 200 à 1 700 J de temps, **6 à 170 fois** l'énergie du coup. Le
  coût d'une séance serait donc presque proportionnel à son nombre de coups. Le rapport des coûts entre
  deux essais de frappe ne dépendrait guère de la durée d'un coup. Celle-ci ne pèserait qu'à deux
  endroits : la fin de l'heure (combien de coups une séance sans succès compte), et la comparaison avec
  une chauffe (palier sous 1 h, cycle de laboratoire de plusieurs heures, Schmidt).
- **MET de la taille** : « légère intensité » (Mateos et al. 2019), sans valeur lue ; voisins d'Ainsworth
  1,5 à 2,5 MET. Si le coût suit le nombre de coups, le MET s'annule aussi dans les rapports.

- **Durée d'un coup, décision de l'utilisateur (2026-12-11)** : le sourceur n'a rien trouvé (passe 16) ;
  **fourchette de travail non sourcée, 2 à 10 s**, écrite comme telle ; le banc tourne aux deux bouts et
  une conclusion ne compte que si elle tient aux deux.

### 3.5 Le plan du code
Lu dans `crates/matiere/src/gestes.rs` : un coup détache si son énergie ½ m v² atteint l'énergie requise
par le talon (L1), la vitesse étant tirée uniformément entre 4,28 et 9 m/s (L3). La chance qu'un coup
détache se calcule donc d'avance : p = part de [4,28 ; 9] au-dessus de la vitesse requise.
- **La séance.** Frapper une roche à talon : on répète le coup jusqu'au premier éclat, ou jusqu'à
  N = 3 600 s / durée d'un coup (360 à 1 800 coups). Le nombre de coups suit une loi géométrique de
  paramètre p, tirée **en un seul nombre** (pas 1 800 appels à la physique) ; la vitesse du coup qui
  détache est tirée dans la part utile de l'intervalle. Frapper un os long : on répète jusqu'à l'ouvrir
  (L6, les coups s'additionnent déjà), ou jusqu'à N. Chauffer, frotter, humidifier, lier : l'heure
  entière (une chauffe dépasse l'heure, et les trois autres gestes n'ont pas de loi).
- **Le coût observé** d'une séance, en kJ : coups × durée d'un coup × MET × métabolisme de base, plus
  coups × énergie du coup / 0,11. MET 2 (1,5 à 2,5, Ainsworth, voisins) ; métabolisme de base 60 kg.
- **La croyance du coût** : la moyenne des coûts observés de cet essai, comme la valeur. Un essai jamais
  fait coûte la moyenne des coûts de ses essais déjà faits (décision 2). Avant le premier essai,
  l'heure entière d'un geste sans coup (un seul nombre, le même pour tous).
- **Le choix** : poids = espoir / coût cru. N-H et le glouton ne lisent pas le coût.
- **Ce qui ne change pas** : 4 créneaux par jour, la probabilité d'essayer, la valeur d'un objet, les
  croyances de valeur. Le témoin est A+B+D (`c070e26`), puisque C se construit dessus ; si le §2 trouve D
  non neutre sans feu, on le dira dans la lecture.
- **Test rouge** : (1) deux essais de même espoir, l'un deux fois plus coûteux cru : le moins cher est
  tiré deux fois plus souvent ; (2) une séance de frappe à p = 0 compte N coups et coûte l'heure ; (3) à
  p = 1, un coup ; (4) la moyenne du nombre de coups tirés suit 1/p à 2 % près sur 10 000 tirages.

### 3.6 Prédictions (écrites avant le code ; régime : `c8a_j1 4 8 9125`, centre et défavorable, 16
graines de forêt et de côte, témoin A+B+D ; chaque ligne vaut aux deux bouts de la durée d'un coup, 2 et
10 s)
| Grandeur | A+B+D | Prédiction A+B+D+C | Fausse si |
|---|---|---|---|
| coups par éclat gardé, modèle contre N-H, défavorable | non mesuré | modèle au moins 20 % sous N-H | écart < 10 % |
| même chose, centre | non mesuré | écart < 10 % (au percuteur lourd, les deux pierres détachent au premier coup) | écart > 20 % |
| part des séances de frappe au percuteur léger (< 0,3 kg), modèle | non mesuré | en baisse (un léger détache rarement, il coûte des heures) | en hausse |
| C8a au centre | 15/24 | toujours sous le seuil, 13 à 17/24 | ≥ 19/24 |
| C8a au défavorable | 23/24 | 21 à 24/24 | < 19/24 |
| C1b | 10/24 | inchangé à ±2 | hors de 8-12 |
| durée d'une run C8a | 1 352 s (centre) | à ±30 % | > ×1,5 |
| N-0 (physique neutre) | 0/24 | 0/24 | > 0 |

Le test d'écart au hasard (axe retenu de la contre-lecture, `J1-v2.md` §6.5) : pour chaque point, la part
des graines du modèle contre la part des runs de N-H, avec un écart d'au moins 20 points pour dire que
le modèle choisit mieux que le hasard ; écrit ici, avant la mesure.

### 3.7 Ce que ce plan a pu manquer
- **La vitesse des coups du modèle (L3, 4,28 à 9 m/s) est au-dessus de celle mesurée par Bril et al.**
  (2,4 à 4,0 m/s à l'impact, 3,5 à 5,2 au maximum). À 600 g, le modèle frappe à 5,5 à 24 J ; les
  tailleurs de Bril, à 1 à 3,6 J. Un voisin à relever, hors du pas C : à vérifier contre la source de L3
  avant de lire les coups par éclat.
- Le coût observé est exact : l'humain sait combien de coups il a donnés. Le bruit de Weber, appliqué à
  la valeur, ne l'est pas au coût. C'est un choix, à dire.
- L'a priori d'avant tout essai (l'heure entière) pèse sur les premiers jours, donc sur le point 2 de
  C8a (le premier éclat gardé).
- Le reste de l'heure est perdu : une bande qui réussit vite n'essaie pas plus. C'est la décision 1 ; la
  réutilisation du temps serait un second chantier.

Suite : pré-mortem par le contradicteur, puis le code.

## Débat (2026-12-11, pré-mortem du pas C, contradicteur, un tour)
1. **Deux changements en un** : la séance change la physique de chaque essai (succès 1 − (1 − p)^N au lieu
   de p ; à N = 360, tout p ≥ 0,013 réussit à 99 %), pour le modèle comme pour N-H, B, l'os et C1b.
   **Retenu** : C se coupe en deux bras, **C1 la séance, coût non lu**, puis **C2 le coût lu**, chacun avec
   ses prédictions (règle 4).
2. **C8a ne peut presque pas bouger par le coût** : le point 3 est un rapport par coup (physique) ; les
   points 1 et 2 sont déjà à 16 et 15/16 au défavorable, le point 1 à 16/16 au centre ; le point 2 au
   centre se joue avant toute observation de coût. Et avec la décision 1 (a), un coût épargné ne sert à
   rien : C rend jugeable une préférence, pas un arbitrage. **Retenu** : C8a n'est plus la grandeur du
   pas C ; la grandeur est la part des séances par geste et par classe de p, le modèle apparié à N-H par
   graine. Le point 3 compte les coups de la séance. Question de vision posée (§3.8).
3. **« Le rapport des coûts ne dépend guère de la durée d'un coup » est faux là où cela compte** : une
   séance à p = 0 coûte l'heure, soit 360 à 1 800 fois une frappe réussie ; chauffer, frotter, humidifier
   et lier aussi. Chauffer disparaîtrait presque, ce qui tue d'avance D et le feu entretenu. **Retenu** :
   §3.4 corrigé ici ; compteur de la part des essais par geste, aux deux bouts.
4. **Sur 1 800 coups, la loi devient une porte réglée par `VITESSE_COUP_MAX`** : le maximum des vitesses
   tirées vaut ≈ 9 m/s, et la séance réussit si et seulement si ½ m 81 atteint l'énergie requise. Or L3
   prend 4,28 m/s (Bril, intermédiaire, cité par Li 2025) à 9,0 m/s (Dapena 2006), et Bril et al. 2015
   mesurent 2,4 à 4,0 m/s à l'impact (experts les plus lents). La moyenne tronquée vaut
   (1 − (1 − p)^N)/p, pas 1/p. **Retenu** : la fourchette des vitesses est l'amont du pas C ; table
   analytique de p (percuteur × roche × bout du talon) à v_max = 9 et ≈ 5,2 m/s avant tout code ; test 4
   corrigé.
5. **La prédiction « coups par éclat, 20 % » se juge par construction** (N-H tire des légers sur le silex :
   séances de N coups sans éclat, l'écart est fait par N) ; et « un coup au centre » est sous les 1,41
   coups des experts de Bril. **Retenu** : grandeur restreinte aux séances à p > 0, valeur attendue de N-H
   calculée d'avance ; validation de la loi : 1,4 à 2 coups par éclat sur un nucléus préparé.
6. **Seuil de 20 points faible** (16 graines, écart-type ≈ 12,5 points ; N-H en grappes de 20 runs).
   **Retenu** : test apparié par graine, seuil de signe 13/16 dans le même sens, écrit avant.
7. **Le témoin se contredit** (§2 : A+B ; §3.5 : A+B+D ; Cap : A+B). **Retenu** : le témoin se tranche à la
   lecture du §2, par écrit, avant le code.
8. **La croyance du coût est mal définie** (par séance ou par signature ; par besoin ou non ; seuil de
   confiance). **Retenu** : à écrire avec le plan de C2, et l'a priori tracé sur une run de la VM.

### 3.8 Question de vision (2026-12-11, après le pré-mortem)
Le pas C, tel que cadré, rend jugeable une préférence (choisir l'essai le moins coûteux), pas un
arbitrage : avec le reste de l'heure perdu, rien ne se paie. Et le pré-mortem montre que l'amont du pas
est la vitesse des coups (L3), dont les sources divergent du simple au double. Question posée à
l'utilisateur : l'ordre du travail du pas C. **Réponse : l'amont d'abord** (décision de l'utilisateur,
2026-12-11) : (1) la fourchette des vitesses de L3 revue avec Bril et al. 2015, et la table analytique de
p (percuteur × roche × bout du talon) à 9 et ≈ 5 m/s, sans banc ; (2) le bras C1, la séance, coût non
lu ; (3) le bras C2, le coût lu, jugé par la part des essais par geste contre N-H, apparié par graine.

### 3.9 L'amont : la chance qu'un coup détache (2026-12-11, `scripts/j1_p_coup.py`, sans banc)
Calcul fait avec les lois de `crates/matiere` (L1, L3, talons, galets de 0,028, 0,363 et 0,698 kg), k = 2,5.
p : chance par coup, moyenne sur le talon ; séance : part des séances qui obtiennent un éclat en 360 ou
1 800 coups (identiques à 0,001 près partout : **la séance est une porte**, N ne compte pas).

| Vitesses (m/s) | favorable, silex, 0,698 kg : p (coups par éclat) | défavorable, silex, 0,698 kg : p / séance | défavorable, inventée, 0,698 kg : p / séance |
|---|---|---|---|
| L3 actuelle, 4,28-9,0 | 0,99 (1,0) | 0,061 / 0,21 | 0,42 / 0,72 |
| toutes les sources, 2,4-9,0 | 0,88 (1,1) | 0,043 / 0,21 | 0,31 / 0,72 |
| plafond abaissé, 4,28-5,2 | 0,96 (1,0) | 0 / 0 | 0,17 / 0,23 |
| Bril et al. 2015 à l'impact, 2,4-4,0 | 0,55 (**1,8**) | 0 / 0 | 0,008 / 0,06 |

- **Validation** (1,4 à 2 coups par éclat sur un nucléus préparé, Bril 2015, percuteur de 600 g) : seule
  la fourchette de Bril la tient (1,8) ; L3 actuelle donne 1,0.
- **Les deux sources ne mesurent pas le même travail** : Dapena (1 tailleur, 2 essais, 625 g, 8,3-9,0 m/s)
  réduit un gros galet ; Bril (19 sujets, 600 g, 2,4-4,0 m/s à l'impact) détache de petits éclats d'un
  nucléus préparé, les experts le plus doucement. La vitesse réelle dépend de ce qu'on frappe ; L3 la
  tire au hasard, sans rapport avec le talon.
- **Ce qui décide une séance, c'est la vitesse maximale** : 21 % des séances réussissent sur le silex
  défavorable à 9 m/s, aucune à 5,2 m/s ni avec Bril. La validation par coup (Bril) et la porte de la
  séance (le maximum, Dapena) tirent la vitesse dans deux sens.
- Question posée à l'utilisateur (2026-12-11) : que faire de L3 avant C1.
  **Réponse : la vitesse selon la cible** (décision de l'utilisateur, 2026-12-11). Le tailleur frappe un
  peu au-dessus de ce qu'il croit nécessaire, jusqu'à son maximum (9 m/s, Dapena), avec une dispersion de
  visée à sourcer. C'est un nouveau mécanisme de L3, à faire **avant C1**, comme un pas de la v2b (pas V),
  pas comme un chantier emboîté (profondeur autorisée 1). À cadrer : ce que l'humain croit nécessaire (il
  ne connaît pas L1 : il l'apprend du talon, par sa forme perçue), la dispersion, la validation (1,4 à 2
  coups par éclat sur un talon favorable, Bril 2015 ; 8,3 à 9 m/s sur un gros galet, Dapena 2006).
  Sources demandées : le contrôle de l'énergie du coup selon l'éclat visé (Nonaka, Bril et Rein 2010 ;
  Rein, Bril et Nonaka 2013 ; Bril et al. 2010).

  **Relecture par la session sim, en deux temps** (L3 est une loi de `cairn-matiere`, partagée à J3) :
  (1) avant le code, le plan du pas V, ses prédictions et la fourchette sourcée de la dispersion ; elle
  vérifie que « ce qu'il croit nécessaire » se lit dans ce que l'humain connaît (son estimation de la
  pierre et du talon), jamais dans la propriété vraie ; (2) avant l'intégration, le diff et le test qui
  casse avant le correctif.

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
| coups par éclat, silex favorable, 0,363 et 0,698 kg | ≈ 1,0 (calcul §3.9) | ≈ 1,0 | **1,2 à 2,0** (validation : 1,4 à 2) | hors de 1,1-2,5 |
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
**Banc lancé** (2026-12-12, 01:59 heure de Paris, session sim) : commit `64ca60e` (branche `j1-pas-v` sur la
Pi, binaire figé `out/bin/c8a-V/`), file `~/cairn/out/q20_c8a_v.sh`, sorties copiées dans
`out/j1c8a-V/` ; fin prévue entre 5 h et 6 h.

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
