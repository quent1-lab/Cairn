# Interface — ce que l'observateur voit et comprend

Territoire de la session web (CLAUDE.md, « Cohabitation ») : `crates/client/`, l'affichage
et la diffusion de `crates/server/`, ce domaine, `docs/domaines/STYLE.md` (à créer).

## Modules (lus le 2026-11-18)
- `crates/client/src/lib.rs` (2 069 l.) : mode local, le `Sim` tourne dans l'onglet ;
  caméra pan/zoom (0,0004 à 32 px/tuile), terrain vu de dessus échantillonné dans le
  worldgen et mis en cache, entités en carrés canvas 2D, panneaux HTML (couches, simulation,
  population, clans, miracles, Chronique, inspection d'un humain, paramètres).
- `crates/client/src/live.rs` : mode observateur `?live=1` ; reçoit la seed puis un
  instantané de sa fenêtre à 5 Hz, interpole linéairement les positions.
- `crates/client/src/render.rs`, `palette.rs` : terrain vers tampon RGBA, sans DOM ;
  maillage ancré au monde par paliers de puissance de deux (pas de scintillement).
- `crates/server` : **un monde par processus** (scène de référence, seed, tempéré/froid),
  fil de simulation à 20 ticks/s visés, axum `/ws` + fichiers du client ; aucun point
  d'état HTTP, aucune persistance.
- `crates/protocol` : `Hello`, `WorldSnapshot` (agents : position, sexe, âge, activité,
  clan ; faune **par groupe** ; structures ; météo ; clans ; statut global).

## Faits qui contraignent l'interface
- **1 tick = 1 heure** ; un humain marche jusqu'à 2 000 tuiles (4 km) par tick
  (`WALK_TILES_PER_TICK`), par pas échantillonnés de 8 tuiles. À 20 ticks/s, il traverse
  40 km par seconde réelle. Il n'existe **aucun état simulé sous l'heure**.
- La faune est simulée par troupeau et par meute (une entité, un effectif), pas par bête.
- Le terrain n'est pas transmis : le client le régénère depuis la seed. L'état muté
  (biomasse, feux, chunks) ne transite pas.
- L'observateur reçoit **5 instantanés/s pour 20 ticks/s** : chaque image saute 4 heures,
  et l'interpolation droite traverse l'eau et ignore les détours.
- La marche sous l'heure **est calculable** : pas de 8 tuiles (~14 s), fonction de la
  position, de la cible, des étapes A* et de `worldgen().elevation` (`sim.rs:2350-2411`).
- Machine de service : 2 vCPU, 2,9 Go, partagée ; un monde occupe un cœur.

## Référence
- BRIEF §7 (pixel art 16×16, palette 32-48 couleurs, un atlas, autotiling 47, jour/nuit,
  saisons, météo, overlays ; inspection de première classe), §8.5-8.6 (abonnement par
  région, deltas, interpolation, UI HTML par-dessus le canvas, wgpu ou canvas 2D).

## Décisions de l'utilisateur
- 2026-11-18 : session consacrée au site. D'abord l'interface et la « pré-interface »
  (accueil des simulations en cours, documentation interactive des modèles), puis la passe
  visuelle : 2D isométrique façon premiers RollerCoaster Tycoon, personnages pixel, visuel
  procédural lié au terrain, zoom jusqu'au personnage à l'échelle 1:1, simulation ralentie.
  Site « ultra épuré ». Demande : audit, plan, contradicteur, puis discussion.
- 2026-11-18 (réponse au plan IHM-0) : **le client calcule le maximum de ce qui n'est pas
  la simulation** (rendu, décor procédural, rejeu de la marche, documentation). Voie D
  (rejeu exact de la marche) retenue ; les gestes sont dessinés et marqués comme tels.
  Style défini avec une maquette avant tout visible. **Documentation publique.** Demande
  groupée de protocole à écrire pour la session sim. Voir les bancs longs dans l'accueil :
  souhaité, faisabilité à étudier. Le reste du plan révisé (IHM.md §10) validé.
