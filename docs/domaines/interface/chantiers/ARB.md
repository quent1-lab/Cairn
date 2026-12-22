# ARB — les arbres et les rochers près du sol, sur le globe

## Cap
- Statut : ouvert le 2026-12-22 (choix de l'utilisateur après J2-e) ; maquette à trois pistes, choix attendu
- Sert : la vue de près du globe, encore nue (J2, critère 6 : une démo montrable)
- Échéance : à fixer avec l'utilisateur au choix de la piste
- Critère de fin : arbres, buissons et rochers sur tout le globe, à l'approche du sol, cadence tenue sur ses machines
- Chaîne et profondeur : J2 → ARB, profondeur 0 ; profondeur autorisée : 0
- Dernier point de cap : l'ouverture
- Dérogations : aucune

## Ce qui existe
- `decor.rs` : la table des densités par biome (dessin, pas simulation) et des bosquets tirés d'un bruit ; son bruit suit (x, y)
  de l'atlas, donc bosquets coupés aux arêtes du cube et densité faussée par l'aire des tuiles (J2-e, débat, point 7).
- L'essai E3D : sprites face à l'œil. Retours à tenir : plus de netteté, plus de variété, « on sent qu'il y a une fonction
  mathématique » dans les peuplements, pas de grand disque vide devant l'œil.

## Maquette (2026-12-22)
- `maquettes/arb-source.html`, assemblée par `arb-assembler.py` ; trois morceaux de 1,9 km du vrai globe (`arb-lieux.mjs`,
  `arb-lieux.jsonl`, graine 1845444836, générateur `5be45217`) : forêt et prairie, montagne à conifères, savane et forêt dense.
- Mêmes objets aux mêmes places dans les trois : **A Dessinés** (sprites d'E3D, contour, lumière fixe), **B Volumes** (formes à
  facettes, éclairées par le soleil), **C Nuancés** (sprites sans contour, chaque point éclairé selon son orientation).
- Pose : densités de `decor.rs` ; trouées et peuplements encore tirés d'un bruit, mais les arbres suivent aussi les creux et
  quittent les pentes raides, où viennent les rochers ; lisières effilochées. Le facteur du terrain est un choix de dessin.
- Limites : un morceau plat isolé, sans tuiles à charger ; ni le globe entier, ni le raccord avec la vue de loin.

## Prédictions et seuil (écrits avant la mesure de l'utilisateur)
- Téléphone, vue « moyen » : A et C à 60 images/s ; B, trois fois plus de triangles, au moins 45.
- Seuil : la piste choisie tient ≥ 30 images/s et pire 5 % < 34 ms aux trois distances, au réglage de pixels choisi. Sinon,
  portée des arbres réduite avant de changer de piste.
