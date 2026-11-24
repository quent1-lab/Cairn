# REJ — le client WASM rejoue-t-il le terrain et la marche au bit près du natif ? (2026-11-24)

Demande de la session sim, après la façade `cairn_core::Portable` (DET-2, `main` 8334211) ;
vérification retenue au `docs/ARCHITECTURE.md` §9 : le client WASM est une troisième machine
(32 bits, bibliothèque mathématique de Rust pour `wasm32-unknown-unknown`).

- **État** : ✔ fait (2026-11-24).
- **Mode** : léger (une vérification, aucun comportement simulé touché).
- **Fin** : empreintes natif et WASM comparées, conclusion écrite ici et dans `RESULTATS.md`.

## L'instrument
`crates/client/src/empreinte.rs` : empreintes FNV-1a 64 bits (des bits de chaque `f64`, des
octets de chaque énumération), calculées par le même code Rust en natif (exemple `empreinte`) et
en WASM sous node (export `empreinte_rapport`, feature `empreinte`, absente du bundle servi).
Script : `crates/client/rejeu.sh`, qui écrit les deux rapports dans `out/rej/` et les compare.

- **Terrain**, seeds 42, 1, 2 et 3 : toute la planète (128 × 128 points, pas de 62,5 km), une
  grille locale (128 × 128, pas de 37 tuiles) et un bloc dense (64 × 64 tuiles) autour du
  premier point à terre d'une grille de 100 km (correction de l'instrument, voir Mesure). Une
  empreinte par couche que lit le client : altitude, température moyenne, humidité (la grille du
  client, `HumidityGrid` au pas de 64), biome (`wg.biome` et `Biome::classify` sur la grille),
  roche, gisement, biomasse de base (décor), hauteur du soleil (lumière, 24 h × 12 dates).
- **Marche**, seed 42 : 64 départs à terre × 8 directions, `walk_hour` sans et avec étapes ;
  puis `hour_path` (la loupe) sur chacune, avec le tick suivant à la position rejouée, à 5 et à
  20 tuiles (jugements Replayed et Differ).
- **Témoin positif** : 100 000 entrées par fonction (sin, cos, tan, asin, exp, ln, powf,
  atan2, hypot), par la bibliothèque standard puis par la façade `_p`. Sert à montrer que
  l'instrument voit bien deux machines différentes.

## Prédiction (écrite avant la mesure)
1. Terrain : **identique** sur toutes les couches et les quatre seeds.
2. Marche et loupe : **identiques**.
3. Témoin : façade `_p` identique partout ; bibliothèque standard **différente sur au moins une
   fonction** (glibc en natif, port de musl en WASM).

Ce qui réfuterait 1 ou 2 : une seule empreinte différente (seuil : un bit). Causes à chercher,
couche par couche : un `usize` qui entre dans un hachage ou un tirage (32 bits en WASM), une
fonction transcendante restée hors façade sur le chemin du terrain.
Si 3 ne voit aucune différence de la bibliothèque standard, l'instrument ne distingue pas les
deux machines sur ce qu'il échantillonne : 1 et 2 ne prouveraient alors rien de plus que la
façade elle-même.

## Mesure (2026-11-24, `main` c757ebb + instrument 2f8d481, cette machine, node 20.19.5)
`crates/client/rejeu.sh` ; rapports dans `out/rej/` (non suivi). Natif x86_64 (glibc) contre
`wasm32-unknown-unknown` sous node, tous deux en release.

**Correction de l'instrument avant la conclusion.** La première version centrait le terrain sur
le foyer de référence : pour les seeds 1, 2 et 3 il est en mer (biome, roche et biomasse
constants), et sur 4,7 km la seed 42 ne montrait que 2 biomes. Une couche constante ne prouve
rien. Le rapport affiche désormais son régime (points à terre, biomes vus), et l'échantillon
couvre toute la planète.

| | Points | À terre | Biomes vus | Empreintes natif = WASM |
|---|---|---|---|---|
| seed 42 | 36 864 | 27 427 | 11 | 9 / 9 |
| seed 1 | 36 864 | 25 772 | 10 | 9 / 9 |
| seed 2 | 36 864 | 23 536 | 11 | 9 / 9 |
| seed 3 | 36 864 | 25 662 | 11 | 9 / 9 |
| marche (seed 42) | 512 trajets × 2, 3 072 heures de loupe | | | 2 / 2, et les comptes (2 048 rejouées, 1 024 écarts) |

Couches : altitude, température moyenne, humidité de la grille du client, biome (direct et sur
la grille), roche, gisement, biomasse de base, hauteur du soleil.

**Témoin** : la bibliothèque standard diffère entre natif et WASM sur **9 fonctions sur 9**
(sin, cos, tan, asin, exp, ln, powf, atan2, hypot) ; la façade `_p` est identique sur 9 / 9.
L'instrument voit donc bien deux machines. Fait en passant : en WASM, la bibliothèque standard
rend les mêmes bits que la façade pour 8 fonctions, **pas pour `hypot`** (celle de Rust pour
WASM n'est pas celle de `libm` 0.2.16).

**Conclusion** : prédictions 1, 2 et 3 tenues. Le client WASM régénère le terrain et rejoue la
marche au bit près du natif, sur quatre seeds et toute la planète ; aucun `usize` de 32 bits
ni aucune fonction hors façade ne se voit sur ces chemins.

## La loupe passe par la façade (point 3 de la demande)
Des 28 appels transcendants du client, seuls ceux de `loupe.rs` touchent à ce qui est rejoué :
5 `hypot` (jugement rejouée / écart contre `CONCORD_TILES`, coupe du trajet, longueur, point le
long du trajet). Par construction, ils donnaient trois résultats selon la machine (glibc en
natif, la `hypot` de Rust en WASM, `libm` sur le serveur s'il les calculait) ; ils passent par
`hypot_p`. Les autres (niveaux de zoom par `log2` d'une puissance de deux, dessin du relief, de
la météo, des figures, gestes de la souris) sont de l'affichage et restent tels quels.

Prédiction (écrite avant la mesure) : empreintes de la marche et de la loupe inchangées
(`hour_path` e821c9511bb2dd7e), natif = WASM ; les 2 048 / 1 024 jugements identiques. Un
changement indiquerait un jugement posé à un ulp d'un seuil.

Mesure (loupe 5 `hypot_p`, même instrument) : **tenue**. Rapport natif identique à celui
d'avant (`hour_path` e821c9511bb2dd7e, 2 048 rejouées, 1 024 écarts), et natif = WASM. Aucun
jugement de cet échantillon n'était posé à un ulp d'un seuil ; le changement vaut par
construction (une seule `hypot` partout), pas par un écart observé.

`rejeu.sh` juge désormais le rejeu sans les lignes `std_` (qui diffèrent par construction) et
échoue aussi si le témoin ne voit aucune différence : sortie attendue « rejeu identique
(58 empreintes) » et « témoin : 9 fonction(s) … diffèrent ».

## Ce que j'ai pu manquer
- **Un seul navigateur** (le moteur de node, V8). Les autres moteurs exécutent le même WASM et
  IEEE 754 fixe les opérations de base ; le risque restant est le NaN (bits non spécifiés), que
  les couches du terrain ne produisent pas ici.
- **La 3D et le décor** ne sont pas dans l'empreinte : ils ne rejouent rien du serveur
  aujourd'hui. Le jour où une figure ou un bâtiment doit coïncider avec un calcul du serveur,
  l'ajouter au rapport.
- **Rien de la simulation** ne tourne en WASM (le mode local est retiré, LOC) : la question du
  §9 pour J1 ou le laboratoire dans le navigateur reste ouverte ; l'instrument s'y étend
  (une run courte hachée dans `rapport()`).
