# COUT — le coût d'un pas ventilé par modèle (P11, M2 ; demande de la session web, cadrage §19 point 2)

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
