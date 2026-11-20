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

### Décisions de l'utilisateur (2026-11-20)
- Un **panneau dans la vue** (bouton « Techniques » à côté de « Chronique »), le même dessin
  que la documentation ; le monde continue derrière.
- L'arbre montre aussi **ce qui est à portée** : pour chaque clan, les préalables réunis
  (savoirs, matières vues, accès, pression du moment), calculé par le serveur en lecture
  seule.
- Une découverte fait apparaître un **bandeau** cliquable qui mène à l'inventeur ; l'arbre
  s'allume.

## Réalisation (2026-11-20)
- **Serveur** (`techs.rs`, `/api/techniques`) : par technique, `a_portee` pour chaque clan
  qui ne la porte pas — adultes, adultes « prêts » (savoirs, matières vues, accès réunis
  chez le même individu, comme le portail de `tech::insight`), pression du clan (la plus
  forte des pressions listées), et ce qui manque à tout le clan ; `recit` (« la poterie ») ;
  chaque découverte porte son tick, l'humain et le lieu (pour le bandeau). Lecture seule de
  l'état ; l'accès à l'eau et à la forêt se juge sur le sol de la maille de 128 m
  (`World::ground`, sans effet sur la trajectoire) et sur les sources connues, quand la
  simulation lit la tuile exacte : **approximation d'affichage**. Tests : le feu est à
  portée quand bois et silex sont vus sous le froid ; sans le bois, il manque « avoir vu
  bois ».
- **Vue** : bouton « Techniques » (touche T) ; panneau par-dessus la carte, même dessin que
  la documentation (`techniques.js` rendu configurable : éléments hôtes, adresse), un
  nouvel état **à portée d'un clan** (cadre ambre en tirets) ; fiche « À portée ? » par
  clan. La documentation en profite (légende et fiche).
- **Bandeau** : `/api/techniques` relu toutes les 5 s ; une découverte nouvelle affiche
  « Les Atar découvrent la conservation des aliments (Ama, an 0, jour 210). Voir → »,
  qui centre la carte sur le lieu et choisit l'inventeur ; il s'efface après 30 s.
- Vérifié dans le Chromium sans fenêtre (serveur à 20 ticks/s, découverte simulée en
  interceptant la réponse) : panneau, fiche, bandeau, aucune erreur ; page de
  documentation intacte.

## Ce que j'ai pu manquer
- « À portée » ne dit pas la chance du jour (taux de base, curiosité, compétence : le taux
  est une constante privée de la simulation) ; un clan « prêt » peut attendre des années.
- L'accès est approché à la maille de 128 m ; un humain au bord d'une forêt peut être
  compté dedans ou dehors à tort.
- Une découverte survenue pendant qu'aucun onglet n'est ouvert n'a pas de bandeau : on la
  lit dans l'arbre (et la Chronique).
