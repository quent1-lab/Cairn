# J2-e — les vues du globe

## Cap
- Statut : ouvert le 2026-12-21, **clos le 2026-12-22** ; piste A ; validé par l'utilisateur au téléphone et sur PC, cadence tenue sur les deux ; deux défauts de rendu notés pour plus tard (GLO, en fin de fichier)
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

## Plan de portage (version 2, 2026-12-21, après le pré-mortem)
**Un seul maillage, de l'orbite au sol** (choix de Claude) : les six faces du cube-sphère découpées en tuiles à niveaux
de détail (un quart de tuile par niveau), l'origine de chaque tuile soustraite en f64 côté processeur. Le lancer de
rayons ne reste que dans la maquette ; ses couleurs, sa lumière et son atmosphère passent dans les shaders du maillage.
La version 1 (rayons en altitude, maillage près du sol) est écartée : elle imposait un raccord entre deux géométries,
que la descente sans coupure de la piste A interdit.

| Étape | Ce qu'elle fait | Fini quand | Dépend de |
|---|---|---|---|
| **e0** les mesures | µs par point en WASM ; terrain identique en natif et en WASM sur le globe | chiffres écrits ici | rien |
| **e1** l'orbite | page `/globe/` du site, moteur à tuiles, un monde préparé | critère 6 de J2 ; cadence mesurée chez l'utilisateur | rien |
| **e2** la descente | tuiles engendrées à la demande dans un `Worker`, grossières d'abord ; survol de tout lieu | un lieu net après un délai mesuré, sans figer l'image | paquet de climat (session sim) |
| **e3** le sol | descente jusqu'au sol, sans arbres | critère de fin du Cap | e2 |

À part, après J2-e : les arbres et objets (E3D) sur le globe, puis les vivants (J2-d, protocole).
La neige et les saisons ne sont pas montrées dans J2-e : limite assumée.

**Seuils** : cadence sur l'écran de référence (2 880 × 1 800, pixel × 1, `E3D.md`) : médiane ≥ 55 images/s, pire 5 % < 25 ms ;
téléphone ≥ 30 images/s ; orbite, survol, horizon rasant et descente continue. Lieux d'essai : montagne, côte, pôle,
arête et coin du cube, 4 seeds.

## Débat (2026-12-21, pré-mortem du contradicteur)
1. Finir à e2 contredit « de l'orbite au sol » ; e1 suffit au critère 6. → **Retenu** : fin à e3, sans arbres.
2. Le raccord rayons/maillage à 10 km : la sphère s'abaisse de ≈ 420 m à 16 km, E3D est plan. → **Retenu**, et plus loin
   que proposé : une seule géométrie, plus de raccord.
3. Précision : altitude en `R16F` (marches de 1 m dès 1 024 m), `atan`/`asin` sur la carte graphique. → **Retenu** :
   altitudes en f32 relatives à la tuile, aucune trigonométrie globale près du sol.
4. Le banc de la maquette ne mesure pas le régime d'e2 ; l'écran de référence est 2 880 × 1 800 au pixel × 1 (vérifié).
   → **Retenu** : pas de banc de la maquette ; la cadence se mesure sur le vrai moteur, à e1.
5. La génération à la demande n'a pas de budget. → **Retenu** : e0, `Worker`, tuiles grossières d'abord.
6. La pluie suffit aux biomes (vérifié : `pipeline.rs`, `biome`), pas à la neige ni aux saisons ; `sun_at` passe par
   `Climate::new`, qui bâtit la grille de saison. → **Retenu** : un paquet versionné ; latitude par `Globe::lat_lon`.
7. Le décor tire son bruit de (x, y) de l'atlas (vérifié : `decor.rs`) : bosquets coupés aux arêtes du cube, densité
   faussée par l'aire des tuiles. → **Retenu**, au chantier des arbres ; le couvert affiché dans J2-e est concerné aussi.
8. Rien ne garantit que grille, fichiers et WASM décrivent le même monde. → **Retenu** : seed, commit du générateur et
   empreinte de points témoins dans l'en-tête, vérifiés au chargement.

## e0 — prédictions (écrites avant la mesure)
- WASM (node, VM, un fil) : 8 à 13 µs par point (altitude et température), soit 1,5 à 2,5 fois le natif.
- Terrain identique au bit près entre natif et WASM (fonctions portables, DET-2). Réfuté par une seule empreinte différente.
- **Seuil** : une tuile de 67 × 67 points en 60 ms au plus sur la VM (13 µs par point). Au-delà, les tuiles des
  premiers niveaux sont préparées par le serveur.

## e0 — mesures (2026-12-21, `crates/client/globe_cout.sh`, 200 000 points, seeds 42, 7, 1337, 1845444836)
- **Terrain identique natif / WASM : réfuté**, 4 seeds sur 4 (empreintes différentes). Cause probable, lue dans le
  code et non encore testée : `worldgen/src/altitude.rs` appelle `f64::exp` (lignes 233 et 375) et `powi` (214 et 222)
  de la plateforme sur le chemin du globe, au lieu de `exp_p` et `powi_p`. Territoire sim : signalé. L'amplitude de l'écart
  n'est pas mesurée (l'empreinte dit « différent », pas de combien) ; attendue au dernier chiffre, donc invisible à
  l'écran, mais un contrôle au bit près entre serveur et navigateur échouerait (en-tête du paquet de climat, PAQ).
- **Coût, première passe** (machine partagée avec les tests de la session sim, à refaire au calme) : WASM 7,4 à
  10,7 µs par point, natif 6,9 à 11,1. Sous le seuil de 13 µs.
- **Coût, seconde passe au calme** (`57945774`) : WASM 4,6 à 5,6 µs par point sur trois seeds, 8,2 sur 1845444836 ; natif 4,1
  à 4,9. **Prédiction (8 à 13 µs, 1,5 à 2,5 × le natif) réfutée par le bas** : 1,0 à 1,7 × le natif. Seuil tenu (13 µs).
  Le 8,2 d'une seule seed n'est pas expliqué (bruit de la machine ou relief). Pluie et couvert non comptés.

## e1 — l'orbite (écrit le 2026-12-21, cadence à mesurer)
- `crates/client/src/tuiles.rs` (découpage, format, tests), exemple `globe_tuiles` (510 tuiles, niveaux 0 à 3, 34 Mo,
  37,8 s après 38,7 s de grilles), page `crates/client/site/globe/` (`globe.js`, moteur WebGL2 à tuiles), lien
  « Globe » sur le site ; `build.sh` recopie `out/globe/monde` s'il existe. Aucun build WASM n'est nécessaire.
- Un point tous les ≈ 0,47 km au plus fin : descente bornée à 120 km. Pixel × 2, comme la piste A (`?px=1` pour comparer).
- Vérifié sur la VM (rendu logiciel, bureau et téléphone) : orbite, survol, vue à 121 km ; aucune erreur JavaScript, aucune
  couture vue ; clic sur un lieu et banc (`?banc`) déroulés. **La cadence de la VM ne dit rien** (pas de carte graphique).
- Non vérifié : gestes au doigt, carte graphique réelle, page servie par `cairn-server` (essayée par un serveur de fichiers).
- Triangles relevés par le banc : 52 k (orbite) à 305 k (descente), au pixel × 8 ; plus au pixel × 2.
- **Terrain identique natif / WASM après le correctif de la session sim** (`c955dfa1`) : 4 seeds sur 4, 200 000 points
  chacune (altitude et température). Cause confirmée. Coût rejoué : WASM 3,8 à 4,2 µs par point, natif 3,6 à 4,4 ; le 8,2
  d'avant était du bruit de machine.
- **Cadence, téléphone de l'utilisateur** (Xclipse 540, 384 × 692, dpr 2,81, pixel × 2, 2026-12-21) : 60 images/s médianes et
  pire 5 % 16,8 ms aux quatre vues (52 k à 479 k triangles). **Seuil tenu (≥ 30)**, au plafond de l'écran : la marge n'est pas
  mesurée. PC : pas accessible à l'utilisateur ce jour, à faire.
- **Retour de l'utilisateur : le grain bouge en déplacement et au zoom.** Cause : la maille du motif des houppiers suivait la
  distance en continu. Corrigé : mailles fixes, doublées d'un palier à l'autre et fondues. Corrélation du motif au centre de
  l'image entre deux zooms à 1 % d'écart (forêt, rendu logiciel, un lieu, une seule mesure) : 0,45 avant, 0,80 après ; des
  tuiles chargeaient encore pendant la mesure. Reste fixe à l'écran, par choix : la trame 4 × 4 des dégradés.

- **Cadence, même téléphone, après le correctif du grain** (`4a37463a`, 2026-12-21) : 60 images/s et pire 5 % 16,7 à 16,8 ms aux
  quatre vues ; aucun coût visible, toujours au plafond de l'écran.

## e2 — la descente (écrit le 2026-12-21, à essayer par l'utilisateur)
- `globe_wasm.rs` (le monde rouvert du paquet de climat de la session sim, `4a44ecd0`), `site/globe/ouvrier.js` (1 à 3 fils de
  fond), `globe.js` : au-delà du niveau 3 les tuiles se font dans le navigateur, jusqu'au niveau 9 (un point tous les ≈ 7 m) ;
  vue jusqu'à 4 km. Si le module ou le paquet manque, la page garde les tuiles du serveur et 120 km.
- **Mesuré** (VM, node, `paquet_wasm.mjs`) : paquet natif relu en WASM, 36 tuiles sur 36 identiques octet pour octet (une seed) ;
  paquet de 4,6 Mo relu en 30 ms ; 61 à 80 ms par tuile (médianes, niveaux 4, 6 et 9) ; autre graine et paquet tronqué
  refusés. Module de 0,77 Mo.
- Vu (rendu logiciel) : 30 km, 5 km, sommet à 46° N, pôle sud ; aucune erreur. Le coin du cube essayé est en mer : la couture d'un
  coin sur terre reste à voir. Délai pour qu'un lieu soit net : à mesurer sur les machines de l'utilisateur.
- Mer sans trame ni damier (retour de l'utilisateur : la trame semblait bouger).
- **Relevé, territoire sim** : le sommet de 46,0° N, 174,1° O est un plateau plat à exactement 4 000 m, bordé de falaises ; sans doute
  l'altitude plafonnée à 1 par le générateur. Vu sur une image, pas mesuré.
- **Téléphone de l'utilisateur, 2026-12-21** (`7ce31888`) : 60 images/s, pire 5 % 16,8 ms aux quatre vues, 252 k à 627 k triangles. À
  l'œil : première image nette en moins de 1 s, dernière mise au point en moins de 2 s. Plus aucune gêne (grain, mer).
- **Plafond d'altitude du générateur** (l'utilisateur l'a vu aussi ; `crates/client/plafond_globe.py`, graine 1845444836, générateur
  `4a44ecd0`) : 514 km² à 4 000 m, 0,11 % des terres mais 35 % de ce qui dépasse 3 000 m. Écrêtage connu de REL-c
  (`altitude.rs`, `clamp(-1.0, 1.0)`). Décision à l'utilisateur : fidélité du générateur gelée jusqu'après J3.


## e3 — le sol, sans arbres (écrit le 2026-12-21, à essayer par l'utilisateur)
- `globe.js` : tuiles jusqu'au niveau 11 (un point tous les ≈ 1,8 m, la tuile du monde en fait 2), vue jusqu'à 150 m ; l'œil reste
  au-dessus du relief (15 % de sa distance au moins) ; la caméra se redresse sous 5 km pour montrer l'horizon ; le ciel se dessine
  aussi au-dessus de l'horizon (il était noir près du sol).
- Vu (rendu logiciel, téléphone, pixel × 4) : 2 km sur un sommet, 1 km, 600 m de jour et de nuit, 200 m, orbite ; aucune erreur
  JavaScript. Des tuiles chargeaient encore sur les vues proches (10 à 20 en attente) : la netteté finale n'est pas vue.
- Pas vérifié : la cadence près du sol (le banc de la page s'arrête à 20 km), le bureau, la page servie par `cairn-server`,
  `build.sh`, un coin du cube sur terre.
- **Quadrillage près du sol** (vu par l'utilisateur, `782d3ae8`, 435 m, 56,2° N) : au niveau 11 les points sont à 1,83 m, l'altitude se
  lisait à la tuile de 2 m la plus proche ; un point sur douze environ répétait son voisin et la pente s'y annulait. Corrigé dans
  `tuiles.rs` : altitude interpolée entre les centres des tuiles au-delà du niveau 3. Test rouge avant (marche la plus faible à
  0,71 de ses voisines au niveau 9, arrêt là), vert après (0,89, 0,88 et 0,92 aux niveaux 9, 10 et 11 ; seuil 0,8). Ombrage de
  quatre tuiles de niveau 11 dessiné avant et après : la grille disparaît. Tuiles du serveur inchangées (36 sur 36).
  Coût relevé 67 à 100 ms par tuile (61 à 80 avant, une passe chacune). Pas vu dans la page : le rendu logiciel ne charge pas
  les tuiles fines à temps. Reste : sur les douze arêtes du cube, le point garde sa tuile la plus proche.
- **Sommets plats** : l'utilisateur a choisi de les corriger (« Oui corrige les sommet », 2026-12-22, heure de Paris) ; demandé
  à la session sim. Tuiles et paquet de climat à régénérer à sa livraison.
- **Reflet du soleil sur la mer** (l'utilisateur : « un cercle lumineux qui bouge ») : le disque à bord visible devient une lueur
  large et faible, plus chaude quand le soleil est bas ; `?reflet=sans` l'enlève. Choix entre les deux à l'utilisateur ;
  l'option de l'adresse disparaît ensuite.
- **Sommets corrigés** (générateur `5be45217`, limite douce de la session sim) : graine 1845444836 régénérée (tuiles, paquet, module).
  Mesuré (`plafond_globe.py`, un point tous les 470 m environ) : plus haut point 4 000 → 8 024 m ; à 4 000 m pile (± 0,5 m)
  514 → 0,6 km² ; terres au-dessus de 1 000 à 3 000 m inchangées. Natif et WASM : 36 tuiles sur 36 identiques. Vu à 46,0° N,
  174,1° O : le plateau est devenu un massif à crêtes. La page affiche jusqu'à 8 849 m à l'horizon (elle était réglée pour 4 000).
- **Retours de l'utilisateur** (2026-12-22, `b7d37bde`) : hauteur et forme des sommets validées (beaucoup de pointes peu lisses, pas
  choquant ; la comparaison avec de vraies montagnes n'est pas faite) ; reflet adouci validé, option `?reflet=sans` retirée ;
  encore « beaucoup de quadrillage » au zoom maximum, avec le module corrigé (vu dans le journal du serveur).
- **Quadrillage, seconde cause probable** : la trame 4 × 4 du style, fixe à l'écran, seule visible sur un sol uni. Elle s'efface entre
  120 et 20 km, ciel compris. Neige à 150 m : écart moyen entre pixels voisins 4,40 → 0,07 niveaux sur 255. Le relief du niveau 11,
  recalculé hors écran, est lisse. La page n'a pas été vue avec toutes ses tuiles fines : à confirmer par l'utilisateur.
- **Quadrillage réglé**, confirmé par l'utilisateur au téléphone (2026-12-22, `dc9a3d0b`).

## Essai avant intégration (2026-12-22, `dc9a3d0b`)
- `build.sh` (site de 40 Mo, tuiles comprises) puis `cairn-server` : `/globe/` et ses fichiers servis avec le bon type, lien de
  l'accueil, descente à 25 km ; `/monde/` s'ouvre encore ; aucune erreur JavaScript, aucun débordement.
- Tests de `cairn-client` : 50 réussis. Clippy : aucun avertissement dans les fichiers du globe (`--no-deps` : sans lui, il s'arrête
  sur `crates/sim/src/field.rs:200`, `f32::exp` interdit, territoire sim).
- Pas vérifié : la page à côté d'un monde qui tourne (le monde n'était pas prêt au bout de l'essai, ≈ 100 s) ; la cadence sur PC
  et sous 20 km ; un coin du cube sur terre. Les tuiles et le paquet ne sont pas dans git : `globe_tuiles` les refait (≈ 1 min).

## Mesure sur PC et clôture (2026-12-22)
PC de l'utilisateur (Intel HD Graphics, Direct3D11, 1440 × 714, dpr 2, pixels × 1 près et × 2 loin), arbres et rochers d'ARB compris :

| Vue | Images/s | Pire 5 % | Triangles |
|---|---|---|---|
| orbite | 90 | 11,1 ms | 165 k |
| survol | 90 | 11,1 ms | 766 k |
| rasant | 90 | 11,1 ms | 1 271 k |
| descente | 90 | 11,1 ms | 1 245 k |
| forêt | 90 | 11,1 ms | 2 291 k |
| sans arbre | 90 | 11,1 ms | 2 392 k |

« Sur PC ça rend très bien. » 90 paraît être le plafond de l'écran : la marge est inconnue. « Sans arbre » dépasse encore « forêt » en
triangles : page gardée en cache d'avant la correction du banc, ou correction incomplète, à regarder.

## GLO — à reprendre, noté par l'utilisateur (2026-12-22, Cairn mis en pause)
Rien n'est commencé ; les pistes viennent d'une lecture du code, pas d'une mesure.
1. **Quadrillage en vue de globe**, sur les terres et dans l'espace, qui scintille légèrement au déplacement. Piste : la trame de Bayer
   de `sortie()` (`globe.js`), pleine au-dessus de 120 km, sur le sol et sur le ciel ; elle est fixée à l'écran, donc les couleurs
   glissent dessous. À essayer : l'effacer partout, comme déjà près du sol et sur la mer (les bandes de couleur peuvent revenir).
2. **Montagne : lignes à altitude fixe** entre neige, roche et le reste, qui la rendent moins réaliste. Piste : la limite ne dépend
   que de l'altitude (par la température) dans le biome affiché. À essayer, dans le dessin seulement : la faire varier avec la
   pente, l'exposition au soleil, les creux et un bruit. Les biomes simulés appartiennent à la session sim.
3. **Rochers dans la neige tout gris** : ils devraient être en partie couverts de neige. Piste : dans `objets.js`, blanchir les faces
   tournées vers le haut (comme la mousse) là où le sol est enneigé ; `objets.rs` doit alors transmettre la neige du lieu.
