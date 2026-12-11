# J1 v2b — C8a aux bras A et A+B (archive du §2 de [J1-v2b.md](J1-v2b.md), 2026-12-11)

## C8a aux bras A et A+B (Pi, à lancer par la session sim)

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

### 2.1 Lecture (2026-12-11 ; Pi, `c8a_j1 4 8 9125` ; sorties `~/Cairn/out/j1c8a-{A,AB}/`)
Durées : A 301 s (centre) et 278 s (défavorable) ; A+B 786 s et 563 s. En-têtes vérifiés (`1df8a53`,
`8148055`, sumerpi).

| Point (modèle, graines) | v1c | A | A+B | A+B+D |
|---|---|---|---|---|
| centre : points 1 / 2 / 3 | 9 / 9 / 16 | 9 / 8 / 16 | 16 / 8 / 16 | 16 / 7 / 16 |
| centre : C8a | 15/24 | 15/24 | 16/24 | 15/24 |
| défavorable : points 1 / 2 / 3 | 11 / 11 / 0 | 16 / 14 / **5** | 16 / 14 / 16 | 16 / 15 / 16 |
| défavorable : C8a | 8/24 | **12/24** | 22/24 | 23/24 |
| défavorable : coups légers, le moindre des deux pierres par run (médiane, modèle / N-H) | — | 60 / 23 | 381 / 128 | — |

Contre les prédictions du §2 :
- **Fausses** : au défavorable, le point 3 à A (5/16, prédit 16, seuil 14) et C8a à A (12/24, prédit
  21 à 24, seuil 19). A seul ne fait pas tenir C8a.
- **Tenues** : au défavorable, les points 1 et 2 à A (16 et 14) ; au centre, le point 1 à A (9, dans 7-12)
  et à A+B (16, dans 14-16), le point 2 (8 et 8), C8a (15 et 16) ; A+B contre A+B+D, chaque point à ±1
  graine.

**Ce que cela dit :**
- **Au défavorable, c'est B qui fait passer le point 3, et par le nombre de coups, pas par le choix.** Un
  coup léger sur la pierre inventée ne détache que rarement (0,00 à 0,02 par coup). Avec A seul, il y a
  environ 60 coups légers par pierre et par run : la part reste souvent 0 sur les deux pierres, ex æquo,
  et le point tombe. Avec B, qui fait refaire après chaque départ, il y en a environ 380 : l'éclat rare
  finit par venir, et le point passe. Le point 3 mesure la taille de l'échantillon autant que la loi. La
  lecture du §6.5 de `J1-v2.md` (« C8a tient par le point 3 seul ») se précise : **le verdict de la v2a au
  défavorable vient du nombre de coups que B ajoute**, pas d'un choix de la pierre.
- **Au centre, B fait le point 1** (9 → 16 : refaire plus d'éclats de la pierre facile après chaque
  départ), comme prévu.
- **D est neutre sans feu** : A+B et A+B+D diffèrent d'une graine au plus sur chaque point. **Témoin du pas
  C : A+B+D** (`c070e26`, la base du code), équivalent à A+B ; objection 7 du débat levée.
- Pour le pas C : le point 3 se lit **à nombre de coups égal** (ou avec un minimum de coups écrit avant,
  `scripts/j1_c8a_points.py` le permet), sinon il compte les essais.
