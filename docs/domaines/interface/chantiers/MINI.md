# MINI — la mini-carte au zoom

Demande de l'utilisateur (2026-11-19) : quand on zoome, une mini-carte qui montre le monde
global et la zone regardée, s'adapte au zoom, et dont on fait glisser le cadre pour
déplacer la vue.

## Revue d'entrée (2026-11-19, à valider)

### Ce que le code offre
- Le monde est **infini** : « le monde global » doit être borné. Le client sait déjà
  calculer la boîte des humains (`population_bounds`, à défaut celle du gibier) ; la vue
  de dessus (`render::render_to_buffer`) sait peindre n'importe quelle région, avec un
  budget d'échantillons fixe (coût borné quel que soit le zoom).
- La vue isométrique regarde un **losange** au sol : sur une mini-carte nord en haut, la
  zone vue est un losange ; sur une mini-carte tournée comme la vue, c'est un rectangle.
- Deux modes : local (simulation dans l'onglet) et observation du serveur (`?live=1`).

### Proposition
- **Quand** : dès que la vue fait moins de ~8 km de large (vue de dessus rapprochée et
  isométrique) ; masquable.
- **Ce qu'elle montre** : les biomes, les humains (points), les campements, les
  troupeaux en points discrets ; le cadre de la zone vue en `--accent`.
- **Étendue, qui s'adapte au zoom** : la région habitée (boîte de la population + marge)
  si le cadre y reste lisible, sinon ~8 fois la largeur de la vue, centrée sur elle ; la
  mini-carte se recentre quand le cadre approche de son bord. Le cadre ne devient jamais
  un point.
- **Gestes** : glisser le cadre déplace la vue en continu ; cliquer ailleurs y saute ;
  la molette sur la mini-carte zoome la vue. Glisser lâche le suivi de la population.
- **Place** : coin bas-droit, ~220 px, coins crénelés, bordure `--bordure` ; sur
  téléphone, 140 px repliable.
- **Coût** : peinte au plus une fois par seconde (ou quand le cadre sort de la région
  peinte), dans un canevas à part.

### Maquettes
`out/mini_a.png` (nord en haut, cadre en losange), `out/mini_b.png` (tournée comme la vue,
cadre rectangulaire) — `crates/client/examples/mini_maquette.rs`, sur 12 km de côté :
la vue (405 m) y est un point, ce qui montre pourquoi l'étendue doit suivre le zoom.
Constat : la vue de dessus du client classe les biomes avec une humidité « rapide »
(32 pas, sans échantillons latéraux) et peut montrer un autre biome que la simulation
(désert au lieu de forêt au point du peuple, seed 42) ; la mini-carte doit lire le monde
de la simulation.

### Questions
1. Orientation : A (nord en haut, comme la vue de dessus) ou B (comme la vue isométrique) ?
2. Étendue : la région habitée, ou toujours un multiple de la vue ?
3. Dès quel zoom, et en observation du serveur aussi ?
