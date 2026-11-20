# LOUPE — suivre un humain à 1:1

## Revue d'entrée (2026-11-20)
- Besoin : voir un humain agir de près, en isométrique, alors qu'un marcheur fait 4 km
  par tick et que l'observateur ne reçoit qu'un instantané tous les 4 ticks
  (`PUBLISH_HZ` 5 pour 20 ticks/s, `crates/server/src/main.rs:32`).
- Le monde du serveur est partagé : on ne peut pas le ralentir pour un seul spectateur
  (IHM.md §4, voie B).
- La marche sous l'heure existe dans la sim et elle est jetée (IHM.md §9.1, voie D) :
  avec la cible et les étapes de route, le client peut rejouer la vraie marche.

### Décisions de l'utilisateur (2026-11-20)
- **P1 demandée maintenant** à la session sim, sans attendre le jalon FRD : cible,
  étapes de route et fonction pure de marche (`PROTOCOLE.md`, « P1 avancée »).
- **Bulle temporelle = différé ralenti** : le client garde les dernières heures de
  l'humain suivi et les rejoue au ralenti, avec le retard sur le direct affiché
  (« il y a 2 h ») et un retour au direct. Les gestes (cueillir, chasser) sont dessinés
  et marqués comme tels ; la marche est rejouée par le calcul de la sim.
- Les sprites homme et femme (SPR) viennent après.

### Ce qu'il faut sur le fil
- Pour l'humain suivi, **chaque tick** (et non un sur quatre) : position de début
  d'heure, tâche, cible, étapes de route. Le serveur (`crates/server`, territoire web)
  peut tenir l'anneau des derniers ticks de cet humain ; le message d'abonnement et sa
  réponse sont dans `crates/protocol` (partagé) : demandés avec P1.
