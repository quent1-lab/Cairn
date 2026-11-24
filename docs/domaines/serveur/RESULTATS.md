# Résultats — Serveur

Ce qui est acquis, mesuré : régime affiché, commit, verdict. Et les acquis négatifs.

- **SRV-1** (2026-10-24, seed 42 tempérée, 1 100 premiers ticks, témoin en parallèle) :
  20 ticks/s tenus à 40 humains (pas 23-24 ms), publication 0,1-0,8 ms, 1,5 Ko par image du
  monde entier, 5 Hz ; trois observateurs servis. Détail : [chantiers/SRV.md](chantiers/SRV.md).

## DET — le déterminisme entre machines (2026-11-24, [chantiers/DET.md](chantiers/DET.md))
Régime : T0 (scène de référence, seeds 42 et 7 × tempéré/froid, départ j135, 90 jours, capacité 16 384), VM (x86_64,
glibc 2.39) contre Pi (aarch64, glibc 2.41), binaire de `a0bac92`. **Acquis** : les 4 runs divergent avant le jour 90
(humains jour 2 à 24) ; faune, terre, effectifs et chunks restent identiques. Première valeur qui diffère : la distance
d'une bande à son camp, calculée par `hypot` (2584,4821706097614 contre 2584,482170609762). Toutes les fonctions
transcendantes `f64` de la glibc diffèrent entre les deux machines (programme isolé, 2 millions d'entrées) ; la crate
`libm` rend les mêmes bits sur les deux. **Limite** : seeds 1337 et 2024 non lancées (seuil atteint dès la première
divergence). **Corrigé** : la prédiction 2 (terrain plein de fonctions transcendantes) était fausse, `worldgen` n'en a
qu'une.

## DET-2 — la façade `libm` (2026-11-24, [chantiers/DET.md](chantiers/DET.md))
Commits : `a8e4b8d` (façade `cairn_core::Portable`, `libm =0.2.16`, garde clippy), `a6a16bb` (`math-compte`),
`fa3a28e` (calcul jeté de `powi_p`), `f25c8f7` (bits figés de chaque méthode, 26 cas `f64` et `f32`). rustc 1.98.1 sur
les deux machines.
- **Rejeu entre machines : 12 sur 12 identiques** (T0 9 runs, `temoin_j0` 365 jours 42 tempéré et 42 froid, `cap_nature`
  42 forêt 1 an), VM (`15d36c8`) contre Pi (`a8e4b8d`). Sous `math-glibc`, T0 sur la Pi est identique à celui de J0 (9/9) :
  le passage par la façade ne change rien d'autre. Avec la façade, les 9 runs diffèrent de l'ancien T0 dès le jour 1.
- **Distributions** (`acceptation 1 135 42,7,1337,2024 4`, Pi, avant `3741197`, après `a8e4b8d` ; K = 45 grandeurs) :
  aucune ne bouge dans le même sens sur les 8 runs ; deux bougent sur les 4 seeds d'une scène (kcal/j des moins de 3 ans
  en tempéré, +0,4 % ; kcal/j des hommes en froid, −0,4 %). Lu : **aucun effet systématique détectable sur 8 runs d'un
  an**, pas « rien ne bouge ». Base nulle (glibc VM contre Pi) non lancée.
- **Coût** (Pi, `cout` 40 humains, 1 foyer, été, 20 + 20 jours, 4 seeds ; `cout_nature` 31,6 km, seeds 42 et 7 ; binaires
  de `fa3a28e`) : `(gl − gg) ÷ glibc` = +16,9 / +16,7 / +19,3 / +21,9 % pour les humains (seeds 42, 7, 1337, 2024) ; −1,3 et
  −0,6 % pour la faune seule. Sur la VM (un passage, machine partagée) : −3,4 / −6,5 / +11,9 / +0,4 %, +0,6 % en moyenne.
  Le surcoût est propre à la Pi et vient presque tout de `hypot` dans `segment_distance` (0,92 M d'appels par pas).
- **Résultats négatifs ou corrigés** :
  - le premier relevé de coût (`a8e4b8d`, +18,7 à +22,0 %) **mesurait l'instrument** : le calcul jeté de `powi_p`
    passait l'exposant par `black_box`, alors que `powi_p(2)` se réduit à `x*x` dans le vrai binaire ; corrigé en
    `fa3a28e`, il n'a retiré que ≈ 1 ms sur 8 (second relevé : +16,7 à +21,9 %) ;
  - **prédiction 3 réfutée sur la Pi** (coût entre −3 et +3 % par run, refus au-delà de +5 %) pour les humains ; tenue pour
    la faune seule.
- **Décision de l'utilisateur** (`serveur/CONTEXTE.md`) : façade gardée, pistage allégé à part (DET-3).

## DET-3 — le pistage sans racine (2026-11-24, [chantiers/DET.md](chantiers/DET.md))
Commits : `2d6e17f` (`crossed_trail` compare les carrés, `segment_distance2`), `f25c8f7` (trois cas exacts à la portée).
- **Appels** (`math-compte`, VM, seed 42, 40 humains) : `hypot_p` de 0,95 M à 37 k par pas.
- **Monde inchangé : 18 sur 18** (T0 sous `math-glibc` = J0, 9/9 ; T0 `libm` = DET-2, 9/9) ; les témoins d'un an
  (`temoin_j0` 365 j 42 tempéré et froid, `cap_nature`) identiques à DET-2, 3 sur 3.
- **Coût de la façade** `(gl − gg) ÷ glibc` (Pi, `2d6e17f`) : −0,5 / +2,0 / +0,5 / −1,4 % (seeds 42, 7, 1337, 2024), sous le
  seuil de +5 %. Gain du pistage (Pi, `2d6e17f`, glibc, 40 humains) : −13 à −16 % par pas, −22 à −28 % sur la phase des
  humains (tableau dans `chantiers/DET.md`, DET-3).
- **Trajectoire réelle** (Pi, `2d6e17f`, `libm` contre glibc, par humain-heure ; comptes : VM, `2d6e17f` ; tableau dans
  `chantiers/DET.md`) : −13, −0,4, +5,4, +1,5 % (moyenne −1,6 %) ; l'écart du
  seed 2024 est dans la faune (+34 % par bête-heure, 6 % de troupeaux en plus) ; `math-compte` sur ce seed : 1,17 M appels
  par pas en `libm`, 1,14 M en glibc, mêmes lieux.
- **Décision (seuil écrit avant, tenu)** : façade gardée, T0 `libm` figé sur la Pi (`out/j0/t0/`).
- **Limites** : coût à 160 et 500 humains (M2b) non remesuré ; tri grossier par piste (34 k `hypot` par pas) conservé ;
  client WASM non vérifié ; `verif.sh` ne rejoue pas sur la VM ; compilateur non épinglé (rustc 1.98.1 sur les deux).
