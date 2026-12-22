# Résultats — Interface

## ISO-0 — relief et coût de cuisson (2026-11-19, avant intégration au navigateur)

Mesuré par `examples/relief` et `examples/iso_preview` (natif, release, cette machine
2 vCPU partagée, sous `nice`), seed 42, scène tempérée, base `b0f4637` + `iso.rs`.

**Relief du worldgen à l'échelle de la vue isométrique** (altitude = élévation × 4 000 m) :
| Lieu | Altitude | Amplitude sur 360 m | Amplitude sur 2 km |
|---|---|---|---|
| là où vit le peuple (749 860, 1 049 860) | 6 m | 2,6 m | 7,6 m |
| rive du lac (757 800, 1 047 400) | 0 m | 0,8 m | 3,2 m |
| le plus vallonné à moins de 40 km (748 860, 1 059 860) | 135 m | 6,8 m | 49 m |
| idem, autre départ (743 800, 1 058 400) | 159 m | 8,9 m | 47 m |

Rendu : relief invisible à ×1, à peine une ombre à ×4 et ×10 (aperçus `out/iso_42_8_x*.png`).
Le terrain où vivent les humains est une plaine ; le worldgen n'a pas de relief à
l'échelle de la centaine de mètres. Une seule seed : à vérifier sur d'autres.

**Coût de cuisson d'un bloc** (natif ; le WASM sera plus lent, non mesuré) :
| Tuile | Bloc | ms par bloc | Blocs pour un écran 1440×900 (marge comprise) | Mémoire |
|---|---|---|---|---|
| 8 px | 32 tuiles | 4,2-4,7 | 158-253 | 22-34 Mo |
| 16 px | 16 tuiles | 2,0-2,7 | 253 | 34-35 Mo |
| 32 px | 16 tuiles | 3,6-3,8 | 105 | 56-57 Mo |
Un premier écran coûte donc de 0,4 à 1 s de cuisson en natif : il faudra cuire
progressivement (quelques blocs par image) et resserrer la marge.

**Près d'une montagne** (même mesure, `examples/sommet` pour trouver le point le plus haut) :
| Lieu | Altitude | Sur 360 m | Sur 2 km | Rendu (tuile 4 px, vue ~700 m) |
|---|---|---|---|---|
| plus haut à moins de 300 km (900 360, 1 179 696), à 398 km du peuple | 699 m | 5,1 m | 19,9 m | prairie unie ; ×4 : larges ondulations à peine marquées |
| plus haut à moins de 1 500 km (1 395 200, 1 291 956), à 1 379 km | 3 244 m | 10,6 m | 43,1 m | glacier blanc ; ×4 : larges ondulations |
Les montagnes du worldgen sont des dômes de centaines de kilomètres : à moins de 2 km de
large, même un sommet de 3 244 m est une pente douce. Le relief n'existe qu'aux grandes
échelles (vue de dessus).

## ISO-0 — dans le navigateur (2026-11-19)

Banc `?iso=1&banc=1` (mode local, la simulation tourne dans l'onglet), 1920×1080,
**navigateur sans écran de cette machine (rendu logiciel, sans carte graphique, 2 vCPU
partagés) : non représentatif d'un PC**, seulement le témoin que le banc tourne.
| Tuile | Relief | Images/s (médiane) | Pire 5 % | ms par bloc (WASM) | Blocs en cache | Mo |
|---|---|---|---|---|---|---|
| 4 px | ×1 | 7 | 2 | 17,7 | 265 | 36 |
| 8 px | ×1 | 7 | 2 | 6,4 | 530 | 72 |
| 16 px | ×1 | 6 | 1 | 3,5 | 795 | 108 |
| 32 px | ×1 | 2 | 1 | 7,3 | 884 | 160 |
| 8 px | ×4 | 3 | 2 | 6,4 | 873 | 160 |
| 16 px | ×4 | 6 | 2 | 3,6 | 864 | 160 |
Cuisson en WASM ≈ 1,3 à 4 fois le natif (17,7 contre ~10,6 ms à 4 px ; 3,5 contre 2,0-2,7
à 16 px). Le cache plafonne à 160 Mo (les blocs des vues précédentes y restent).
**À mesurer sur la machine de référence** (portable à GPU intégré, 1920×1080) avant de
trancher canvas 2D ou WebGL2 (seuil : 30 images/s).

## REJ — le WASM rejoue au bit près du natif (2026-11-24, `main` c757ebb, instrument 2f8d481)

`crates/client/rejeu.sh`, natif x86_64 contre `wasm32-unknown-unknown` sous node 20.19.5,
release. Terrain des seeds 42, 1, 2, 3 (36 864 points chacune, 23 500 à 27 400 à terre, 10 ou
11 biomes ; altitude, température, humidité de la grille, biome direct et sur la grille, roche,
gisement, biomasse, soleil) : **36 empreintes sur 36 identiques**. Marche et loupe (seed 42,
1 024 trajets, 3 072 heures jugées) : identiques. Témoin : la bibliothèque standard diffère sur
9 fonctions sur 9, la façade `Portable` est identique sur 9 / 9. Inchangé après le passage de la
loupe à `hypot_p`. Détail : [chantiers/REJ.md](chantiers/REJ.md).

## COTE — le client voit la mer de l'île (2026-11-24, seed 42, exemple `cote`)
Avec `Hello::land` (protocole 6) et `world_of`, l'élévation du client égale celle de la
simulation au bit près sur 29 160 points d'une croix qui traverse les quatre bords ; hors des
terres, 580 / 580 points en mer (un client sans bord les peignait tous en terre). Côte droite à
100,0 km du foyer. Détail : [chantiers/COTE.md](chantiers/COTE.md).

## DEF — le défilé des seeds (2026-12-19)
Lot de 40 seeds sur le générateur de REL-c (`9cca1c2d`, lot `2026-12-18_2218_89ee52fa`, 32 à 67 s par monde,
26 min) : l'utilisateur garde 24, en met 16 en bof, n'en écarte aucun. Un agent neutre, en aveugle sur des
vues en globe et noté sur réalisme, répartition et jouabilité : 33 / 6 / 1 ; kappa de Cohen 0,04 (accord brut
57 %, hasard 55 %) : pas d'accord au-delà du hasard, et ses critères ne séparent pas les deux notes de
l'utilisateur. La côte rectiligne qu'il a écartée n'est pas un artefact (session sim, `a0b5ec2f`). Détail :
[chantiers/DEF.md](chantiers/DEF.md).

## ARB — arbres et rochers sur le globe (2026-12-22)
Téléphone de l'utilisateur, `ce9fbc0b` : 60 images/s sur les six vues, pire 5 % 16,8 ms au plus. Le scintillement venait du sol : 239
images sur 240 redevenaient en partie grossières quand la vue tournait, 0 après correction (VM). Détail :
[chantiers/ARB.md](chantiers/ARB.md).
