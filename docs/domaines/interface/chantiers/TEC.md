# TEC — l'arbre technologique qui suit les découvertes du monde observé

Demande de l'utilisateur (2026-11-20) : voir, depuis la vue du monde, l'arbre
technologique qui suit les découvertes de la simulation.

## Revue d'entrée (2026-11-20)

### Ce qui existe (lu dans le code)
- `cairn-sim` charge l'arbre en données (`assets/techs.ron`, `tech.rs`). Une technique se
  **découvre** par un individu, avec une probabilité qui dépend de sa curiosité, de sa
  compétence, de ce qu'il a vu (expositions : silex, argile, feu…), de ce à quoi il a
  accès (eau douce, forêt) et d'une pression sur son clan (faim, froid, menace, nombre).
  Elle se diffuse et peut s'oublier.
- Le serveur sert `/api/techniques` (`crates/server/src/techs.rs`) : pour chaque
  technique, ce que l'arbre déclare (âge, préalables, matières, accès, pressions,
  compétence) et ce que **ce monde** en a fait : découvertes et oublis (tirés de la
  Chronique : qui, clan, date), clans qui la portent aujourd'hui.
- La documentation (DOC-4, `site/doc/techniques/techniques.js`) dessine cet arbre de
  gauche à droite (colonnes selon la chaîne de préalables), avec trois états : portée,
  perdue, jamais trouvée ; une fiche par technique.
- Rien dans la vue du monde : seul l'âge du clan (« Paléolithique ») apparaît dans la barre.
- Ce que personne ne sert encore : **ce qui est à portée** (pour un clan, quels préalables
  sont réunis : techniques connues, matières vues par ses membres, accès, pression du
  moment). C'est lisible dans l'état de la simulation (savoirs et expositions des humains),
  le serveur pourrait le calculer en lecture seule ; aucun champ du protocole n'est
  nécessaire si cela passe par `/api/techniques`.
