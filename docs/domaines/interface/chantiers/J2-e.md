# J2-e — les vues du globe

## Cap
- Statut : ouvert le 2026-12-21 ; piste A choisie le jour même, plan de portage en pré-mortem
- Sert : le critère 6 de J2 (« une démo montrable : le globe vu sur la plateforme »), `docs/CADRAGE.md` §58
- Échéance : à fixer avec l'utilisateur au choix de la maquette
- Critère de fin : le globe d'une vraie seed vu sur la plateforme, de l'orbite au sol, lumière à la latitude vraie,
  cadence mesurée sur les machines de l'utilisateur
- Chaîne et profondeur : J2 → J2-e, profondeur 0 ; profondeur autorisée : 0
- Dernier point de cap : l'ouverture
- Dérogations : aucune

## Ce qui existe (lu le 2026-12-21, `main` à `6289dc48`)
- La 3D pixel-art n'est qu'une maquette WebGL2 (`maquettes/e3d-a.html`, plan, région exportée) ; voie B retenue
  (moteur JavaScript, préparation en Rust : `docs/ARCHITECTURE.md` §7).
- Le globe de DEF est une carte projetée pixel par pixel, sans relief ni soleil.
- `lumiere::sun_at` lit la latitude à x = 0 : faux sur le globe. L'heure est la même partout dans la simulation
  (`hour_of_day`) ; l'heure solaire locale est à J2-d. Un globe éclairé demande le midi qui suit la longitude.
- Le client bâtit un monde plan (`world_of`) ; le `Hello` ne dit pas « globe » (protocole : attend J2-d).

## Le point qui pèse sur la conception
Les grilles de climat d'un globe prennent 26 à 34 s sur la VM (`monde/chantiers/HUM-2b.md`), sans doute plus dans un
navigateur (non mesuré). Piste : les préparer une fois par seed et les servir avec le monde, le client n'évaluant
que l'altitude et le détail. Il faudrait alors lire et écrire ces grilles dans `worldgen` (territoire sim : à demander).

**Mesuré** (VM, `globe_export`, générateur `44e09b4b`, seed 1845444836) : grilles de climat 33,5 s ; ensuite
2 097 152 points du globe (altitude, température, pluie, biome) en 5,3 s sur deux fils. Le coût est dans les grilles.

## Maquette
- `maquettes/j2e-vues.html`, assemblée avec ses données par `maquettes/j2e-assembler.py` (page dans `out/j2e/vues.html`,
  5,1 Mo, hors git). Trois pistes : **A Planète** (réaliste, nuit sombre, descente sans coupure), **B Globe de bureau**
  (relief × 8, gros pixels, nuit claire, tropiques, limite du jour), **C Double vue** (globe et sol côte à côte).
- Soleil : déclinaison ± 23,44° sur 365 jours, midi qui suit la longitude, teintes de `lumiere.rs`.
- Ce qu'elle ne montre pas : les arbres et objets de près (acquis d'E3D) ; du détail hors de la région de 96 km ;
  les positions des clans sont inventées et marquées telles.
- Rendu par lancer de rayons, pour la maquette seulement : sa cadence ne dit rien du moteur final.
- Vérifiée en rendu logiciel, bureau et téléphone : aucune erreur JavaScript, boutons et choix d'un lieu essayés
  (animation réduite) ; ni vrai écran tactile, ni cadence.
- Données réelles : `cargo run --release -p cairn-client --example globe_export` (globe, région de 96 km, 8 km de
  près), seed 1845444836, notée « garder » dans DEF. Le générateur a changé depuis ce lot : ce n'est plus tout à fait
  le même monde.

## Décision (utilisateur, 2026-12-21)
Piste A « Planète », sans tracés (`../CONTEXTE.md`).

## Plan de portage (projet, à contredire avant le code)
Ce que le client doit recevoir : l'altitude et la température sont des fonctions de la seed ; du climat, il ne lit que
la pluie des biomes (`HumidityGrid::precipitation_at`, une grille de 480 × 240, soit 0,9 Mo en f64). Une seule grille
à servir, donc, pas toutes.

| Étape | Ce qu'elle fait | Sortie visible | Dépend de |
|---|---|---|---|
| **e1** l'orbite | page `/globe/` du site, sur des fichiers préparés d'avance pour un monde (altitude, biome, couvert) ; soleil, jour et heure | le globe sur la plateforme | rien |
| **e2** la descente | le WASM engendre des tuiles de terrain à la demande, partout sur le globe, à partir de la seed et de la grille de pluie servie | survol de n'importe quel lieu | lire et écrire la grille de pluie dans `worldgen` (session sim) |
| **e3** le sol | sous ≈ 10 km, le moteur 3D d'E3D (blocs, arbres), raccordé à la vue de survol | promenade au sol | e2 |
| **e4** les vivants | positions, clans, feux | le monde qui tourne | J2-d (protocole) |

Choix proposés :
1. **Lancer de rayons pour l'orbite et le survol** (le code de la maquette), **maillage près du sol** (E3D). Raison :
   aucun maillage de sphère ni jonction de niveaux à écrire. Seuil, celui d'E3D : médiane ≥ 55 images/s et pire
   5 % < 25 ms sur le PC, ≥ 30 images/s au téléphone. Non tenu : maillage par blocs partout.
   Prédiction : tenu au téléphone et sur l'écran du portable, pas sûr sur le grand écran au pixel × 2.
2. **Mesurer cette cadence avant e1**, par un banc ajouté à la maquette, sur les machines de l'utilisateur.
3. **Critère 6 de J2 atteint à e2** ; e3 et e4 pourraient être des chantiers à part, pour ne pas en faire un sans fin.

