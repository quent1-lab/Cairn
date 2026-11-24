# Chantiers — Performance — débit, mémoire, chunks

Registre local : code, état (✔ fait · ▶ en cours · ○ à faire · ? en attente d'une
décision), une ligne, le fichier du chantier. L'ordre global vit dans `docs/PLAN.md` §8.

Codes de ce domaine : PERF, D7, COUT, T0, J0

- ? **PERF-MAR6d** (problème vu, 2026-10-26, décision de l'utilisateur) : sur `main` depuis le report de MAR-6d (6b38f1c), débit
  plancher 19,3 ticks/s (t42, 1 an ; `main` 24-73 en acceptation). Profil : `5 ecologie` 127 s/an
  contre 50 sur `main` (une bande qui reste dans son pays retouche les mêmes chunks : la liste
  `Chunk::touched` à repousser grossit) ; `3t echanges` 35 s (était 81, 2,3 sur `main` : la
  parole échange 256 sources par paire). Pistes : retirer de `touched` une tuile revenue au
  baseline ; ne transmettre que les sources plus récentes que ce que sait l'autre. Détail :
  `docs/domaines/humain/deplacement/chantiers/MAR.md` (MAR-6d, étape 4).
- ✔ **COUT** (P11 M2, P12 M2b-M3, 2026-11-23) : coût d'un pas par modèle, de la nature éveillée, des humains en foyers. `chantiers/COUT.md` ; les chiffres de M3 sont l'« avant » de VOA ([faune](../faune/chantiers/VOA.md), 2026-11-24)
- ✔ **T0** (P12, figé le 2026-11-23 avec la terre) : le témoin de J0, 9 empreintes rejouées au bit près. `chantiers/T0.md`, `chantiers/J0.md`
- ✔ **DET-3** (2026-11-24) : le pistage sans racine, −13 à −16 % par pas sur la Pi ; domaine `serveur`, résultat dans `RESULTATS.md`. `../serveur/chantiers/DET.md`
- ✔ **J0** (2026-11-23/24) : `Sim::step` découpé en pas, à comportement constant ; résultat dans `RESULTATS.md`. `chantiers/J0.md`
