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
