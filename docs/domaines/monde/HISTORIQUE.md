# Historique — Monde — terrain, climat, lumière, météo, eau

Journal daté du domaine, une entrée par jalon (ce qui a été fait, mesuré, décidé), la plus
récente en bas. Remplace, pour ce domaine, `docs/archives/JOURNAL.md` (archive, lue par `grep`).

- 2026-11-16 : **ANO ouvert** (`0a0bb1c`) : porte du type B passée, fourchettes calculées sur séries réelles (HadCET, Berkeley Earth), décisions de périmètre. Détail : `chantiers/ANO.md`.
- 2026-11-16 : **ANO codée** (`64aed2c`) : anomalie de température du jour, régionale, en bruit rouge à deux échelles ; reverdissement mesuré (10 à 17 par an avec anomalie : la mise bas lit désormais le printemps moyen). `RESULTATS.md`.
- 2026-11-16 : **ANO, écart-type au milieu des fourchettes continentales** (`23e1fb5`, hiver 0,475, été 0,30) ; ancrage du banc humain (`618577e`, B0 au bit près).
- 2026-11-16 : **ANO garée** (`8c7d310`, `9244d88`) : sur le banc humain la scène froide s'éteint aux trois réglages (morts de froid aux extrêmes) ; × 0 sur `main` ; FRD et MBA au registre. Suivant : FRD. `RESULTATS.md`.
- 2026-12-11 : **J2-a0 clos** (`2655a74`) : la géométrie passe par `cairn_core::geo` (plan, refactor pur) ; T0 9/9 au bit près sur la Pi, tests verts, inventaire à zéro hors exceptions écrites. J2 ouvert (rayon 305,6 km, CADRAGE §56-57) ; suivant : J2-a1. `RESULTATS.md`, `chantiers/J2-a0.md`.

- 2026-12-11 : **J2-a1 clos** (`06e3334`) : la géométrie du cube-sphère (`cairn_core::globe`, atlas à bandes espacées, métrique vraie) testée seule, aucun appelant branché ; 13 tests verts, rapport des aires 1,4142, `delta` sphère 309-330 ns (seuil de coût dépassé : J2-d compte les appels avant de brancher). Suite : J2-a2.
- 2026-12-12 : **J2-a2 clos** (`b4964ee`) : le générateur sur le globe (bruit 3D, latitude vraie, vent à l'est et au pôle locaux, humidité remontée sur les grands cercles), plan identique au bit près (4 seeds), tests de pureté, de couture (rouge vu) et du vent ; carte `globe_png`. Contre-lecture (même jour) : le globe était centré sur un zéro du bruit (bug, `6c4771d`, centre tiré de la seed) ; après correctif, globes tout ou rien (200 seeds : 88 sous 10 % de terres, 38 au-dessus de 60 %), jamais deux terres ; l'explication par le simplex 3D est retirée. Suite : J2-b sur l'échelle des continents ; `HUM-0` au registre. `RESULTATS.md`.
