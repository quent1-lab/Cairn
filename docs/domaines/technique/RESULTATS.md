# Résultats — Technique — savoirs, feu, découverte, oubli

Ce qui est acquis, mesuré : tableau témoin/variante, **régime affiché** (scènes, seeds,
saison, horizon), verdict. Et les acquis négatifs : hypothèses réfutées, corrections
annulées — à ne pas retenter sans raison nouvelle.

## J1 — C8a, le matériau inventé (2026-11-27, `c448d74`)
Point central, VM, 8 graines × 3 milieux provisoires, 25 ans, modèle et 20 N-H. **Réfuté : 11/24**
(seuil 19/24), quelle que soit la règle du point 3 (13/24 au coup lourd, 16/24 sans lui). Le modèle ne
garde pas la pierre facile plus souvent que le hasard : la première roche trouvée reste. En steppe sans
silex, la pierre inventée donne l'éclat sur 8/8. Détail : `chantiers/J1.md` §3.3.
Au talon défavorable (`36530a5`, Pi) : **réfuté, 8/24** ; la nouvelle pierre l'emporte sur 11/16 graines
parce que le silex ne s'y taille souvent pas du tout, et N-H fait de même ; avec le point 3 au coup
lourd (lecture d'origine), 19/24, juste au seuil. Verdict retenu : la règle décidée, réfuté aux deux bouts.

## J1 v1 — rapport (2026-11-28, banc `4bfdc11`, Pi, 8 graines × 3 milieux, 25 ans)
C1b manqué (10/24, CV des aires de N-H 0,016) ; C9 tient (46 grandeurs, aucun saut) ; C7 tient par
construction ; C5 sans verdict, C6 sans X (κ sans objet, 3 unités) ; le bout « silex gâté » n'est pas
exercé (un bloc chauffé n'est jamais gardé). Détail et leçons : `chantiers/J1.md` §3.4.

## J1 v2a — les bras du banc (2026-12-11, Pi, 8 graines × 3 milieux, 25 ans ; `j1-bras`)
Bras v1c `d8195e6` (deux correctifs de la v1 et l'allègement), A `1df8a53` (un talon par rognon et par
jour), A+B `8148055` (lever le camp), A+B+D `c070e26` (l'ouvrage en main).
- **Correction de la v1** : les correctifs ne changent ni C1, ni le premier éclat, ni C1b (10/24, manqué).
  C8a reste réfuté : 8/24 au talon défavorable, inchangé ; 15/24 au centre au lieu de 11/24. L'écart vient
  du code, pas de la machine : le v1 `4bfdc11` rejoué au centre sur la Pi donne 11/24 (points 10, 9, 5,
  8/8), comme sur la VM. Il tient aux commits entre `4bfdc11` et `d8195e6` (les deux correctifs ; le point
  3 passe de 5 à 16).
- **A** : l'éclat est trouvé sur 16/16 graines au talon défavorable (v1 : 5/16).
- **B** : 0,185 h d'essai par humain et par jour ; 9,6 éclats gardés par humain et par an. Mêmes ordres
  de grandeur aux deux bouts de la part emportée (0 et 0,5).
- **D réfutée par le régime** : 0/16 bloc chauffé puis taillé, parce qu'il n'y a que 1 à 11 jours de feu
  naturel en 25 ans. Elle se jugera avec le feu entretenu (v2b). La confiance de chaîne (×0,5, ×2) ne
  change rien de lisible.
- **C8a en A+B+D** : tient au talon défavorable (23/24) et reste réfuté au centre (15/24). Ce sont des
  observations, sans prédiction écrite pour ces bras. **Ce n'est pas un acquis du choix de la pierre** :
  sur les points 1 et 2, N-H fait autant (100 % et 86 % des runs, contre 100 % et 94 %) ; tout l'écart
  est au point 3, celui des percuteurs légers (N-H 7 %).
- **C1b reste manqué** (10/24) alors que B rend le test 6 fois plus fin (CV de N-H 0,0025) : le choix de
  l'essai ne bat pas le hasard. C'est le résultat le plus net de la v2a.
Détail : `chantiers/J1-v2.md` §6-7.

**J1 v2b (close le 2026-12-12 ; `chantiers/J1-v2b.md` §8)** — Pi, `c8a_j1`, 16 graines de forêt et de côte, 25 ans.
- **Pas V** (`64ca60e`) : le tailleur vise l'énergie lue dans sa mémoire, plafonnée à 9 m/s ; le silex au
  talon défavorable devient presque intaillable (1 663 → 11 à 82 éclats) ; C8a inchangé.
- **La grandeur du choix** (part des essais par pierre et par percuteur, modèle contre N-H, apparié par
  graine) : au talon défavorable, le modèle va plus que N-H à la pierre inventée sur 16/16 graines dès A+B.
- **C1, la séance** (`2edd210`) : le silex épais redevient taillable sur ses talons minces (43 → 5 107
  éclats) ; l'écart du choix au hasard suit (+0,45 → +0,20) ; la durée d'un coup ne change rien.
- **C2, le coût lu** (banc à `446ea06`, code de `b2a97a0`) : effet propre contre C1, aux deux bouts du coût d'un coup : la pierre
  inventée +0,12 au défavorable (16/16), le percuteur léger −0,045 au centre (16/16) ; N-H ne bouge pas.
  **Pas un choix par l'effort distinct du résultat** : le coût d'une séance vaut à peu près « part des
  échecs × l'heure » et n'est payé nulle part.
- C8a : 17/24 au centre (réfuté, seuil 19), 20 à 22/24 au talon défavorable (tient).
Détail : `chantiers/J1-v2b.md`, `J1-v2b-pasV.md`, `J1-v2b-C.md`.
