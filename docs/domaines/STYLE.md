# Style — Cairn (site et client)

Décidé avec l'utilisateur le 2026-11-18 (chantier STY, `docs/domaines/interface/`).
Maquette de référence : `docs/domaines/interface/maquettes/sty-retenu.html`. Dans le code,
les valeurs vivent à **un seul endroit** (variables CSS sur `:root`), qui reprend ce
fichier.

## Intention
- Public : des visiteurs qui veulent explorer et **comprendre** la simulation (comment
  marchent les modèles, comment les humains choisissent), et qui jouent en intervenant.
- Impression : **moderne, léger, avec une touche rétro**. Le pixel est dans la forme
  (coins taillés en escalier, titres, icônes, sprites), pas dans le texte courant.
- Références : premiers RollerCoaster Tycoon pour la vue de jeu isométrique ; la piste A
  « Ardoise » pour le fini.
- Thème : **sombre seulement**.

## Couleurs (jetons)
| Jeton | Valeur | Rôle |
|---|---|---|
| `--fond` | `#12151c` | fond de page |
| `--surface` | `#1b202b` | bandeau, cartes, panneaux |
| `--surface-2` | `#232a37` | blocs dans une carte |
| `--texte` | `#e6e9ee` | texte |
| `--texte-doux` | `#949eb0` | texte secondaire, légendes |
| `--bordure` | `#2c3442` | séparateurs, segments vides |
| `--accent` | `#e7a94b` | marque, action principale, cœur d'une fiche |
| `--accent-texte` | `#1d1406` | texte sur l'accent |
| `--lichen` | `#8dbf6a` | date de Chronique, constat mesuré |
| `--eau` | `#5a9bd8` | liens vers un autre modèle |
| `--encours` | `#d9a441` | barre d'avancement en cours |
| `--fini` | `#6cc28e` | tâche terminée |
| `--ombre-etat` | `#b48ad6` | modèle à l'essai (ombre), pas encore branché |

Règle : deux couleurs à distinguer diffèrent aussi en clarté. Les couleurs d'état
(`--encours`, `--fini`, `--ombre-etat`) ne servent qu'aux états.

## Typographie
- Titres, marque, chiffres mis en avant : **Pixelify Sans** 600 (Google Fonts, à vendoriser
  dans le client), repli Inter puis police système.
  Exception : une durée à lire au chiffre près (le retard de la loupe) est en Inter 600 ;
  dans la police pixel, le 9 se lit comme un S (utilisateur, 2026-11-21).
- Texte courant et interface : **Inter** 400/500/600, repli `system-ui`.
- Tailles : texte 15 px, petit 13 px, légende 12 px ; h3 22 px, h4 16 px, marque 20 px ;
  chiffres en avant 19 px. Chiffres alignés (`tabular-nums`).
- Nombres en français : virgule décimale, espace fine pour les milliers ; dates de jeu
  « an 3, jour 212 ».

## Formes et espacements
- **Coins crénelés** : marches de 2 px sur 4 px (`clip-path`, classe `.cren`) pour les
  blocs ; 6 px pour un cadre de page. Pas de rayon arrondi, pas d'ombre portée.
- Échelle d'espacement : 2, 4, 8, 12, 14, 16, 20 px. Écart entre cartes 14-20 px.
- Barres d'avancement : **20 segments** de 8 px de haut, écart 2 px ; segments pleins
  `--encours`, `--fini` quand c'est terminé, vides `--bordure`.
- Seuil téléphone : 780 px (deux colonnes → une) ; 440 px pour les rangées de chiffres.

## Composants
- Bouton principal : fond `--accent`, texte `--accent-texte`, coins crénelés, icône pixel.
- Pastille d'état : petit carré de la couleur d'état + libellé, fond `--surface-2`.
- **Fiche de suivi** (chantier, pas documentation des modèles) : titre + domaine + pastille d'état ; une phrase qui dit ce qu'il fait ;
  la chaîne « Ce qu'il lit → Ce qu'il calcule → Ce qu'il produit » (le cœur entouré
  d'`--accent`) ; les modèles voisins en liens `--eau` ; un constat mesuré (filet `--lichen`).
- Icônes : **pixel 8×8**, rendues à 16 px en `currentColor` ; jamais d'emoji.

## Vue de jeu
- Isométrique 2:1, tuiles fines (8×4 px à l'échelle de la vignette), **pentes lissées**
  (hauteur par coin de tuile), éclairage par la pente, trame ordonnée 4×4 légère, sprites
  de quelques pixels (arbres, huttes, feu, humains, bêtes). Agrandissement au plus proche
  voisin, sans lissage. À confirmer par ISO-0.

## Ton des textes
- Interface : verbes à l'infinitif, sans tutoyer ni vouvoyer
  (« Regarder », « Ouvrir le modèle »). Dire ce que fait le modèle en mots de tous les
  jours, puis le détail. Skill `style-redaction` pour la documentation publique.

## À éviter
- Police pixel dans le texte courant ; bordures épaisses avec ombre décalée (piste B) ;
  dégradés ; emoji ; vignette isométrique en gros blocs empilés ou en gradins.

## Retours de l'utilisateur
- 2026-11-18 : piste A jugée la plus réussie en rendu, piste B voulue pour l'esprit ;
  isométrique de B « trop gros, pas assez détaillé » ; retenu D2 avec les barres de D1 ;
  croquis isométrique fin approuvé.
- 2026-11-18 : style validé. La fiche « lit → calcule → produit » sert au suivi d'un chantier ; la documentation des modèles est un graphe navigable.
- 2026-12-21 (globe) : un motif ne glisse jamais sur le terrain quand la vue bouge. Le grain des forêts est accroché au
  sol ; la mer n'a pas de trame (fixe à l'écran, elle semblait bouger).
- 2026-12-22 (globe) : la trame de points se garde vue de loin ; elle s'efface sous 120 km et disparaît à 20 km du sol.
- 2026-12-22 (globe, près du sol) : plantes en dessins sans contour, éclairés par le soleil ; rochers en volumes à facettes, qui
  gardent leur orientation dans le monde (un rocher plat tourné vers l'œil sort de la pente).
