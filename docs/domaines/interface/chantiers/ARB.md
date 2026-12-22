# ARB — les arbres et les rochers près du sol, sur le globe

## Cap
- Statut : ouvert le 2026-12-22 (choix de l'utilisateur après J2-e) ; plantes de la piste C et rochers de la piste B choisis le jour même ; écrit sur le globe, à essayer par l'utilisateur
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

## Choix de l'utilisateur (2026-12-22)
- « J'aime bien B et C, avec un plus pour la C qui reste dans le style » ; les rochers de C tournent avec la vue et « entrent et
  sortent de la montagne », ceux de B non ; les arbres de B « sont bien » aussi. Retenu : **plantes de C, rochers de B**
  (l'attribution des arbres à C est ma lecture).
- Téléphone (Xclipse 540, 384 × 692, pixels × 1, montagne, deux passes) : 60 images/s, pire 5 % 16,7 à 16,8 ms partout, B compris
  (jusqu'à 521 k triangles). Seuil tenu ; prédiction tenue pour A et C, dépassée pour B.

## Sur le globe (2026-12-22)
- `crates/client/src/objets.rs` : au plus un objet par cellule de 2 × 2 tuiles, densité de `decor.rs` corrigée de l'aire vraie, bruit lu
  sur la sphère ; le couvert vu de loin (`tuiles.rs`) suit les mêmes trouées. `site/globe/objets.js` (dessin), `planche.js`
  (feuillages, dessinés par un fil de fond). Tuiles d'objets de niveau 10, près de l'œil seulement.
- Tests : une tuile et ses quatre filles, 7 947 et 7 948 objets ; pente raide 0 arbre et 1 620 rochers, pente douce 6 830 et 328.
- Coût (VM) : 94 ms pour une tuile d'objets de 348 Kio ; planche 3 s, une fois.
- Choix de Claude : pixels fins sous 4 km et × 2 au-dessus ; finesse du terrain gardée à celle des pixels × 2 ; descente jusqu'à
  40 m, caméra plus haute près du sol ; rotation à deux doigts ; un fil de fond enchaîne sans attendre l'image ; vue « forêt »
  dans le banc.
- Vu (rendu logiciel) : forêt à 150 m, savane à 120 m tout chargé, montagne à 250 m et passage à 1,6 km encore en chargement.
- Pas vérifié : la cadence sur le globe, la rotation à deux doigts, une arête du cube, le raccord loin et près tout chargé,
  objets natifs contre WASM. Connu : pas de touffes d'herbe ; le pied des plantes peut flotter sur un terrain encore grossier.
