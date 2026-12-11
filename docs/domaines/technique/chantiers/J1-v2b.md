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
- **Critère de fin** : (1) C8a mesuré aux bras A et A+B, prédictions du §2 lues ; (2) le pas C (la durée
  d'un essai selon le geste, et son coût) codé avec des entrées sourcées, mesuré en bras A+B+C contre A+B,
  C8a refait aux deux bouts ; (3) le feu entretenu, pour juger D ; (4) le guide révisé avant tout
  classement. L'usure et la pierre de la steppe restent dans la liste, sans place fixée (§1).
- **Chaîne** : J1 v1 (clos) → v2a (close) → v2b
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : d5705ac (2026-12-11, ouverture de la v2b)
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

## 2. C8a aux bras A et A+B (Pi, à lancer par la session sim)

**Ce qu'on cherche** : lequel de A (un talon par rognon et par jour) et de B (lever le camp) fait passer
C8a au talon défavorable de 8/24 (v1c) à 23/24 (A+B+D), et le point 1 au centre de 9/16 à 16/16. La
contre-lecture (§6.5, point 1) a montré que l'écart au défavorable vient du point 3 : il désigne A, sans
le prouver.

**Prédictions** (écrites avant les runs ; graines du modèle, forêt et côte, 16 ; C8a sur 24 avec la
steppe, point 4 à 8/8 partout) :

| Bras, point | v1c | A+B+D | Prédiction A | Prédiction A+B | Fausse si |
|---|---|---|---|---|---|
| défavorable, point 3 | 0 | 16 | 16 | 16 | A < 14 |
| défavorable, points 1 et 2 | 11 et 11 | 16 et 15 | 14 à 16 chacun | 14 à 16 chacun | A < 12 sur l'un |
| défavorable, C8a | 8/24 | 23/24 | 21 à 24 | 21 à 24 | A < 19 (alors B ou D fait le verdict) |
| centre, point 1 | 9 | 16 | 7 à 12 | 14 à 16 | A ≥ 14 (alors A, pas B, fait « refaire plus d'éclats de la pierre facile ») |
| centre, point 2 | 9 | 7 | 6 à 10 | 6 à 10 | hors de 4-12 |
| centre, C8a | 15/24 | 15/24 | 12 à 17 | 13 à 17 | ≥ 19 sur l'un |
| A+B contre A+B+D, chaque point | — | — | — | à ±2 graines de A+B+D | un écart > 3 (alors D pèse même sans feu : l'ouvrage en main vaut pour tout ouvrage, pas seulement chauffé) |

**Ce que chaque issue décide** :
- A tient au défavorable (≥ 19) : le verdict de la v2a vient du talon par rognon, donc de la physique
  des pierres (§6.5, point 1). Le pas C se juge contre A+B.
- A ne tient pas au défavorable et A+B tient : B y contribue, et la lecture du point 3 par la seule
  physique est fausse ; à réécrire avant le pas C.
- A+B s'écarte de A+B+D de plus de 3 graines : D n'est pas neutre sans feu ; le témoin du pas C devient
  A+B+D, pas A+B.

**Commandes** (sur la Pi, chaque commit extrait à part, comme pour v1c et A+B+D) :

| Bras | Commit (`j1-bras`) | Commandes | Sorties à ranger dans |
|---|---|---|---|
| A | `1df8a53` | `cargo build --release -p cairn-bac --example c8a_j1`, puis `c8a_j1 4 8 9125 centre` et `c8a_j1 4 8 9125 defavorable` | `out/j1c8a-A/{c8a,c8a_defavorable}/` |
| A+B | `8148055` | les mêmes | `out/j1c8a-AB/{c8a,c8a_defavorable}/` |

Le banc écrit dans `out/j1/c8a/` (centre) et `out/j1/c8a_defavorable/`. `8148055` ne change que les
exemples `banc_j1` et `empreinte_j1` par rapport au pas B (`69c5ca4`) : c'est le bras A+B du banc.

**Durée estimée** : v1c a pris 285 s et 249 s ; A+B+D, 1 352 s et 998 s. A devrait prendre 5 à 15 min par
run, et A+B 15 à 25 min. Comptez **45 à 80 min pour les quatre runs en série**.

**Lecture** : l'en-tête de chaque `rapport.txt` (commit, machine), puis `scripts/j1_c8a_points.py
<journal.jsonl>` pour chaque run (points du modèle et de N-H dans la même unité).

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
  (≈ 100-170 W), un coup de 2 à 10 s coûte 200 à 1 700 J de temps, **10 à 50 fois** l'énergie du coup. Le
  coût d'une séance serait donc presque proportionnel à son nombre de coups. Le rapport des coûts entre
  deux essais de frappe ne dépendrait guère de la durée d'un coup. Celle-ci ne pèserait qu'à deux
  endroits : la fin de l'heure (combien de coups une séance sans succès compte), et la comparaison avec
  une chauffe (palier sous 1 h, cycle de laboratoire de plusieurs heures, Schmidt).
- **MET de la taille** : « légère intensité » (Mateos et al. 2019), sans valeur lue ; voisins d'Ainsworth
  1,5 à 2,5 MET. Si le coût suit le nombre de coups, le MET s'annule aussi dans les rapports.

Suite : prédictions, test rouge et pré-mortem, une fois la durée d'un coup sourcée **en fourchette**
(règle 11 B2), ou après une décision de l'utilisateur sur le calcul ci-dessus.
