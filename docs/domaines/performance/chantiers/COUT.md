# COUT — le coût d'un pas ventilé par modèle (P11, M2 ; demande de la session web, cadrage §19 point 2)

> **Depuis VOA (2026-11-24)** : les chiffres de M3 (coût de la nature éveillée) sont l'« avant » ; après les leviers au bit près de VOA, la nature à 10 000 km² coûte 13,1-14,4 µs/km²-h sans instrument sur la Pi (M3 : 22,7-26,3). Voir [../../faune/chantiers/VOA.md](../../faune/chantiers/VOA.md) et [../../faune/RESULTATS.md](../../faune/RESULTATS.md).

Mesure sans construction (chantiers gelés, 2026-11-23). Banc `cout` (`--features profile`) : scène de référence
(`scenario::reference_home`, départ j135), N humains posés, 30 jours de mise en route (le démarrage est le plus cher,
P9), puis **60 jours mesurés** ; profil par phase regroupé par modèle : **humains** (instantanés, délibération,
exécution, nourrissons, expéditions, physiologie, échanges, démographie, social, structures, pression, idées, oubli,
foi, commerce ; les instantanés servent aussi la faune : **choix** de les compter aux humains), **faune** (meutes, prises,
menaces, troupeaux, immigration), **flore-sol-climat** (écologie, météo), **feu**, **reste** (horloge du pas moins les
phases chronométrées). Ramené par humain-heure, bête-heure (têtes des troupeaux et des meutes) et km²-heure chargé
(chunks résidents × 0,0164 km²). Machine : la VM de développement (la cible), seule, sous `nice`.
Régime : seed 42 et 7, tempéré, **N = 40 et 160**.

## Prédictions (écrites avant)
- À 40 humains : **60-110 ms par pas** (P9 : 50-113) ; humains 40-60 %, faune 30-45 %, flore-sol-climat < 10 %, feu < 1 %.
- Par humain-heure : **0,5-1,5 ms** ; à 160 humains, le coût humain par tête **reste dans ±50 %** (linéaire) et la
  faune ne bouge guère (même monde) : pas de **150-250 ms**.
- **Seuil** : si le coût humain par humain-heure varie de plus de 50 % entre 40 et 160, le coût n'est pas linéaire en
  humains (interactions, chunks chargés) et le monde cible ne se dimensionne pas par simple produit.

## Mesuré (`main` + banc `cout`, VM de développement, 2026-11-23, 9 h 05-9 h 40 ; `out/cout/`)
Machine **non calme** : charge 1,9-2,8 pendant la mesure (le serveur de test de la session web, `cairn-server` sur 8090,
à ~16 % d'un cœur, et des sessions Claude) ; les temps absolus sont donc un **haut de fourchette**.

| seed · humains | ms/pas | humains | faune | flore-sol-climat | feu | reste | bêtes (troupeaux) | km² chargés |
|---|---|---|---|---|---|---|---|---|
| 42 · 40 | **83,6** | 52,2 | 28,2 | 3,1 | 0,000 | 0,1 | 11 211 (2 416) | 123 |
| 7 · 40 | **110,0** | 60,0 | 45,2 | 4,7 | 0,05 | 0,1 | 15 623 (3 827) | 138 |
| 42 · 160 | **301,7** | 255,8 | 35,5 | 10,1 | 0,001 | 0,3 | 12 429 (2 840) | 189 |
| 7 · 160 | **419,4** | 327,4 | 77,0 | 14,6 | 0,06 | 0,3 | 18 552 (4 451) | 258 |

**Unitaire** : humains **1,3-1,5 ms par humain-heure à 40, 1,6-2,0 à 160** ; faune **2,5-4,2 µs par bête-heure** (12-17
µs par troupeau-heure) ; flore-sol-climat **25-57 µs par km²-heure chargé** ; feu négligeable (feux naturels).
**Phases principales** (seed 42) : exécution 41,9 → 209,9 ms (×5 pour ×4 humains) ; échanges 2,3 → 22,7 ms (×10) ;
délibération 7,4 → 21,1 ms ; troupeaux 25,3 → 33,6 ms.
- Prédit 60-110 ms à 40 humains : **tenu** ; parts : humains 55-62 % (prédit 40-60 : à la limite haute), faune 34-41 %
  (tenu), flore 4 % (tenu), feu ~0 (tenu).
- Par humain-heure 0,5-1,5 ms : **tenu au bout haut** ; à 160, +22 à +37 % par tête : **dans ±50 %** (le seuil n'est pas
  franchi), mais **le pas à 160 humains est de 302-419 ms**, prédit 150-250 : **réfuté** ; le coût humain croît plus vite
  que les humains (exécution ×5, échanges ×10 : ce qui se joue entre humains) et la faune et la flore suivent la surface
  chargée, qui s'étend avec eux (123-138 → 189-258 km²).
- **Lecture pour le cadrage** : à l'échelle actuelle, un humain coûte ~1,5-2 ms par heure simulée, une bête ~3 µs, un km²
  chargé ~40 µs ; le coût suit d'abord les humains (et leurs interactions, au-delà du linéaire), puis la surface qu'ils
  font charger. Le temps réel d'un pas d'une heure à 160 humains est de ~0,3-0,4 s sur cette machine.
- **Ce que j'ai pu manquer** : une seule saison (j165-225, été et début d'automne ; l'hiver est plus cher, P9 : 80-85 ms) ;
  2 seeds ; la machine chargée ; 160 humains posés d'un coup au même foyer (densité initiale ×4), pas une population
  qui a grandi ; les instantanés comptés aux humains.

## P12 (2026-11-23) — M3 et M2b : prédictions écrites avant

Demande de la session web (`docs/domaines/interface/PROTOCOLE.md`, P12). Sans changement de comportement : deux bancs.
**Machine : la Pi** (calme, 4 cœurs, 7,9 Go ; la VM a 0,6 Go libres avec le serveur de test de la session web), **un banc
à la fois**. Étalonnage Pi → VM : M2 rejoué sur la Pi (seeds 42 et 7, 40 humains, été, 30 + 60 jours), rapport des
ms par pas (attendu ×2-2,6, mémoire `docs/COMMANDES.md` : ×2,4). **Régime visé** : le globe de 300 km, ≈ 340 000 km²
de terres ; le monde de développement à ≈ 150 et ≈ 500 personnes.

### M3 — la nature éveillée, sans humains
Banc `cout_nature` (`--features profile`) : carré de 10, 31,6 et 100 km de côté (100, 1 000, 10 000 km²) autour du
foyer tempéré de référence ; 25 têtes tous les 1,5 km sur l'herbe (comme `cap_nature`), une meute par 200 km², boîte
d'aire égale, aucune immigration, aucun humain : le champ ne s'endort jamais, tout est éveillé. Été (j135), 10 jours
de mise en route, 20 mesurés ; seeds 42 et 7. Capacité du store : celle de la référence (16 384 chunks ≈ 268 km²).
- **Prédiction** : ~12-17 µs par troupeau-heure (M2), ~4 têtes par troupeau après scission, ≈ 11 têtes/km² au départ :
  **30 à 150 µs par km²-heure de terre peuplée** (VM), à peu près linéaire de 100 à 1 000 km².
- À 10 000 km², les troupeaux touchent plus de chunks que la capacité : **évictions en continu** et coût
  sur-linéaire (×1,5-5 par km² par rapport à 1 000 km²).
- **Seuil de décision** (écrit avant) : si le km²-heure éveillé coûte plus de **10 µs** (VM), les 340 000 km² éveillés
  coûtent plus de 3,4 s par pas, et **la nature doit dormir (agrégée par maille) loin des humains et des
  regards**, comme le champ de CHA-5 le fait déjà ; sous 1 µs, on pourrait tout garder éveillé.
- **Ce qui réfuterait** : un coût sous 10 µs par km²-heure, ou un coût qui ne croît pas avec l'aire.

### M2b — les humains au bon régime
Banc `cout` (6ᵉ argument : foyers en grille à 20 km ; 7ᵉ : jour de départ) : 4 seeds (42, 7, 1337, 2024), tempéré,
**40 humains en 1 foyer, 160 en 4, 500 en 12** (~40 par foyer) ; été (départ j135) et hiver (départ j285, mesure vers
j305-325) ; 20 jours de mise en route, 20 mesurés.
- **Prédiction** : la sur-linéarité de M2 (exécution ×5, échanges ×10 pour ×4 humains) vient de la densité d'un seul
  camp ; répartis en foyers de 40, le coût par humain-heure reste **dans ±25 % de celui de 40 humains** (VM : 1,3-1,9 ms).
- L'hiver coûte **+10 à +40 %** par humain-heure (P9).
- La faune et la flore suivent la surface chargée : ×3-4 de 1 à 4 foyers ; à 12 foyers (~1 500 km² parcourus), la
  capacité du store est dépassée : évictions et coût de génération des chunks visibles.
- **Ce qui réfuterait** : 160 humains en 4 foyers à plus de 1,5 × le coût par humain-heure de 40 en 1 foyer : la
  sur-linéarité ne vient pas du camp mais d'une boucle globale (toutes les paires d'humains, tous les troupeaux).

## P12 — mesuré (Pi, 2026-11-23 ; binaires `out/bin/p12/` de `571945f` ; sorties `out/p12/` sur la Pi)
Pi calme, un banc à la fois. **Étalonnage** (M2 rejoué : seeds 42 et 7, 40 humains, été, 30 + 60 jours) : 34,8 et
46,3 ms par pas sur la Pi contre 83,6 et 110,0 sur la VM : **VM = Pi × 2,4** (humains ×2,6-2,8, faune ×2,1). Les deux
machines donnent les **mêmes moyennes** (11 211 et 15 623 bêtes, 123 et 138 km² chargés) : un indice, pas une preuve,
que la trajectoire est la même sur ARM et x86 pour cette scène (cadrage §19.9).

### M2b — les humains (Pi ; tempéré, 20 + 20 jours ; été = départ j135, hiver = départ j285)
| humains (foyers distincts 42 / 7 / 1337 / 2024) | ms par pas, été | ms par pas, hiver | µs par humain-heure, été | hiver |
|---|---|---|---|---|
| 40 (1 / 1 / 1 / 1) | 44 / 48 / 22 / 42 | 31 / 52 / 21 / 42 | 683 / 598 / 345 / 602 | 440 / 515 / 290 / 508 |
| 160 (3 / 3 / 1 / 4) | 169 / 195 / 74 / 192 | 136 / 197 / 67 / 174 | 740 / 824 / 357 / 792 | 599 / 782 / 339 / 678 |
| 500 (10 / 6 / 1 / 12) | 750 / 936 / 228 / 764 | 602 / 791 / 168 / 694 | 1 128 / 1 374 / 398 / 1 149 | 878 / 1 115 / 313 / 980 |

- **Défaut du banc** : la recherche de foyer (`find_home`, anneaux de 20 km) renvoie parfois le même foyer à deux points
  de la grille ; seed 1337 a **un seul foyer** partout (500 humains au même camp). Les foyers distincts sont donnés.
- À 500 humains, le store est **plein** (16 384 chunks, 268 km²) sur 6 runs sur 8 : la surface parcourue dépasse la
  capacité de la référence.
- **Prédiction « ±25 % de 40 »** : à 160, 160/40 = 1,08 / 1,38 / 1,04 / 1,32 en été : **tenue sur 2 seeds sur 4**, le seuil
  de réfutation (1,5) n'est pas franchi ; à 500 : 1,65 / 2,30 / 1,15 / 1,91 : **réfutée** sur 3 seeds sur 4.
- **La cause n'est pas le camp** : seed 1337, 500 humains dans **un seul** camp, garde le coût de 40 (398 contre
  345 µs). Ce qui suit le coût, c'est le **nombre de troupeaux** de la zone chargée : l'exécution par humain va de
  0,17-0,23 ms (1 300-3 000 troupeaux) à 0,95-1,18 ms (21 000-26 500 troupeaux), sur les 24 runs. Lu dans le code :
  `closest_herd` (exécution, `sim.rs`) et `nearest_herd` (délibération, `brain.rs`) parcourent **tous** les
  troupeaux pour chaque humain : coût en humains × troupeaux. Les troupeaux se multiplient ici avec les foyers parce
  que `populate` en pose autour de chacun.
- **Prédiction « l'hiver coûte +10 à +40 % »** : **réfutée** : l'hiver coûte **5 à 25 % de moins** (sauf seed 7 à 40, +9 %).
- **En VM** (×2,4) : **0,7-1,6 ms par humain-heure à 40, 0,8-2,0 à 160, 0,75-3,3 à 500** ; un pas à 500 humains,
  0,4-2,2 s.

### M3 — la nature éveillée, sans humains (Pi ; été, 10 + 20 jours)
| carré | terre peuplée | troupeaux | ms par pas | µs par km²-heure | µs par troupeau-heure |
|---|---|---|---|---|---|
| 10 km (42 / 7) | 97 / 110 km² | 347 / 389 | 1,07 / 1,26 | 11,1 / 11,4 | 3,1 / 3,2 |
| 31,6 km | 950 / 992 km² | 3 349 / 3 548 | 14,7 / 16,3 | 15,5 / 16,5 | 4,4 / 4,6 |
| 100 km | 9 101 / 10 100 km² | 31 253 / 37 045 | 207 / 266 | **22,7 / 26,3** | 6,5 / 7,1 |

- Tout le coût est la **faune** (la phase des troupeaux : 191 ms sur 207 à 100 km) ; flore, météo et feu ne coûtent
  rien ici, parce qu'ils n'existent que près des humains (météo, feu) ou sur les tuiles touchées (repousse) : les
  troupeaux sans humains ne chargent que 50 à 4 540 chunks.
- **En VM** (×2,4) : **27 à 63 µs par km²-heure** : **prédiction tenue** (30-150, bas de fourchette).
- **Sur-linéaire** : ×2,1-2,3 par km² de 100 à 10 000 km², à densité de troupeaux constante (~3,5 par km²) : le coût
  par troupeau monte (3,1 → 7,1 µs), comme les recherches de voisins (fusion, prédation). Prédit ×1,5-5 par les
  évictions : **la cause prédite est réfutée** (aucune éviction) ; l'ampleur est dans la fourchette.
- **Seuil de décision (10 µs, écrit avant) : franchi.** Les ≈ 340 000 km² du globe éveillés coûteraient au moins
  **7,7 s par pas sur la Pi, 19 s sur la VM** (à 22,7 µs, sans compter la sur-linéarité) : **la nature doit dormir,
  agrégée par maille, loin des humains et des regards** ; c'est ce que fait déjà le champ de CHA-5.
- **Ce que j'ai pu manquer** : une saison, 20 jours, deux seeds ; une flore qui vivrait partout (§13, §14) n'est pas
  mesurée, ni le coût d'une maille **dormante** rejouée au réveil (le chemin qui coûtera sur le globe) ; à 500
  humains, le coût humain × troupeaux mêle la scène (`populate` pose des troupeaux par foyer) et le code.
