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

## 3. Le pas C (à cadrer)
À écrire : sources, questions, prédictions, pré-mortem.
