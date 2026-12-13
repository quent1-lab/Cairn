# Résultats — Monde — terrain, climat, lumière, météo, eau

Ce qui est acquis, mesuré : tableau témoin/variante, **régime affiché** (scènes, seeds,
saison, horizon), verdict. Et les acquis négatifs : hypothèses réfutées, corrections
annulées — à ne pas retenter sans raison nouvelle.

## ANO — le climat varie d'une année à l'autre (garée le 2026-11-16)

Fichier : `chantiers/ANO.md`. Commits : `0a0bb1c` (ouverture), `64aed2c` (code), `23e1fb5`
(fourchettes continentales), `618577e` et `8c7d310` (banc humain), `9244d88` (garée). Sources :
`SOURCES.md`, « Variabilité de la température ».

**Acquis**
- **Le défaut** : la température était périodique d'un an exactement, l'année N et N+1 identiques au bit
  près (code `7ae9049`, `ANO.md` §1).
- **Champ validé contre les séries réelles** (fonction pure, 4 carrés forêt des bancs, seeds 42, 7, 1337,
  2024, 30 ans, code `64aed2c`) : σ de l'hiver / demi-amplitude saisonnière **0,18 · 0,18 · 0,20 · 0,19**
  dans le modèle, 0,20 dans les cinq régions réelles (HadCET, Berkeley Earth) : ordre de grandeur validé
  (`ANO.md` §10). Fourchettes continentales au jour (GHCN-Daily, 4 stations) : hiver 0,43-0,52, été
  0,24-0,36 ; `main` au milieu, 0,475 et 0,30 (`23e1fb5`).
- **Test rouge puis vert** : `climate::l_hiver_change_d_une_annee_a_l_autre` (bande ℓ = 0,5, 4 lieux × 40
  ans) échoue avec l'anomalie × 0 (0,000), passe rétablie. Corrélation à 1 200 km, autocorrélations à
  1, 5, 10, 30, 360 j testées dans les bandes sourcées (`ANO.md` §9).
- **Phénologie (reverdissement)**, carré forêt, 30 ans, fonction pure : avec l'anomalie la porte des 5 °C
  clignote **8,8 à 16,8 fois par an** (seeds 1337, 42, 2024, 7 : 8,8 · 10,4 · 14,1 · 16,8) ; la mise bas
  perd son ancrage. Prédiction « 30 à 60 j d'avance » **réfutée dans le mauvais sens**. Décision de
  l'utilisateur : la mise bas lit le **printemps moyen** (`CONTEXTE.md`).
- **NPP en moyenne** : la NPP annuelle se répartit sur les jours (puis poids) de pousse **attendus** sous
  l'anomalie. Tests : production / NPP **0,962 avec l'ancien partage (rouge)**, 1,000 avec le nouveau
  (maille marginale 1000, 4900) ; 0,997 maille à hiver (1000, 1100).
- **B0** : `ano-neutre` (`5a375d7`) = `avant-ano` (`7ae9049`) au bit près : `cap_nature` 1 an seed 42,
  CSV de 73 lignes identique (`cmp`) ; acceptation 1 an, 4 seeds × 2 scènes, identique hors temps de
  calcul. Coût de l'anomalie calculée × 0 : temps total +6 % (2 087 s contre 1 961 s).
- **Ancrage du banc humain** (`ano_froid`, `23e1fb5`, foyer de la scène, an 1 depuis j135, fonction pure) :
  minimum ressenti sans → avec anomalie de −11,1/−14,1 à −20,9/−30,0 °C en scène froide (heures sous 0 °C :
  tableau dans `ANO.md` §14).

**Réfutations**
- Prédiction « avance de 30 à 60 j du premier reverdissement » : réfutée (clignotement 9-17 fois par an).
- Prédiction « la part transi suit le signe des heures sous 0 °C » : réfutée (hausse aussi sur froid 1337 et
  2024, où les heures froides baissaient) ; ce sont les extrêmes qui comptent.
- Prédiction « aucune extinction nouvelle » : réfutée aux trois réglages.

**Banc humain (B1)** — régime : `acceptation 1 135 42,7,1337,2024 2`, 4 seeds × tempéré / froid, 1 an
depuis j135, Pi, fini le 2026-11-16 ; binaires `avant-ano` `7ae9049`, `ano-neutre` `5a375d7`,
`pou1-neutre` `637297e`, `main` `23e1fb5`, `ano-bas` `2f3bc53` (0,43 ; 0,24), `ano-haut` `3d19a8e`
(0,52 ; 0,36). Survie de la scène froide (départ 60) :

| variante | froid 42 | froid 7 | froid 1337 | froid 2024 | tempéré (4 seeds) |
|---|---|---|---|---|---|
| pou1-neutre | 77 | 70 | 75 | 69 | 51, 48, 49, 49 |
| ano-bas | 0 | 0 | 0 | 48 | 52, 45, 49, 49 |
| main (milieu) | 0 | 0 | 0 | 0 | 52, 48, 49, 48 |
| ano-haut | 0 | 0 | 0 | 0 | 52, 45, 49, 51 |

- Causes (`main`, 8 runs réunis) : 237 morts de 15-39 ans dont 196 de froid, 32 de violence (900 coups en
  froid contre 128), 9 de maladie ; 4 morts de 40-59 ans, de froid ; témoin : 9 morts. « Transi » :
  54-64 % → 64-71 % en froid sur 4/4 seeds.
- **Lecture** : le froid humain (`agent.rs:354`) a été réglé sous un climat sans extrêmes ; ANO le
  révèle, elle ne le crée pas. Voisin : chantier FRD (`../humain/corps/chantiers/FRD.md`).
- POU-1 seul : voir `../flore/RESULTATS.md`.

**Décision (2026-11-16)** : ANO garée (`ANOMALY_SCALE` = 0 sur `main`, `9244d88`) ; `main` reproduit
`pou1-neutre` au bit près ; FRD avant de rallumer. Tests release : 342 verts ; rouges connus
`les_curieux…` et `la_chasse_nourrit…` (ce dernier passait avec ANO allumée : non expliqué).

**Limites et ce qui reste** : température seule (pluie : PLU) ; extrêmes (hivers volcaniques, sécheresses
pluriannuelles) non faits ; bande équatoriale sans anomalie (écart assumé) ; drapeau « hiver » du renne
qui clignote, repousse des tuiles (POU-1b), violence montée avec le froid : à regarder à la reprise ; le
banc cerf de 20 ans n'a pas été lancé (effet prédit sous le plancher, `../flore/chantiers/POU.md`) ;
fourchette de l'anomalie du jour calculée sur quatre stations continentales et une région maritime.

## J2-a0 — la géométrie en un seul endroit (clos le 2026-12-11)

Fichier : `chantiers/J2-a0.md`. Commits : `fc08c3f` (ouverture), `26b94a1` (premier lot), `2655a74` (commit final), `0ba812e`
(clôture des traces). Refactor pur : aucun comportement ne change ; pas de banc au-delà de T0.

**Acquis**
- **Module** `cairn_core::geo` (`crates/core/src/geo.rs`) : toute opération qui relie deux positions ou en déplace une y passe ;
  implémentation plane. Carte : `docs/CODE.md` §1.0.
- **T0 identique au bit près, 9/9**, sur la Pi (`~/cairn/out/j0/verif.sh`, scène T0, 90 jours de 9 scènes), à `26b94a1` et à
  `2655a74` (`~/cairn/out/j0/v_2655a74/verdict.txt`).
- **Inventaire à zéro** : `scripts/geo_inventaire.sh` compte 0 calcul de position en ligne hors des exceptions écrites
  (`scripts/geo_exceptions.txt`), contre 201 lignes sondées à `fc08c3f` (faux positifs compris).
- **Tests** : `cargo test --release -p cairn-core -p cairn-worldgen -p cairn-sim` verts sur la Pi à `2655a74` (sim : 418 passés,
  42 ignorés ; core : 15 ; worldgen : 26).

**Limites** (`J2-a0.md`, « Ce que j'ai pu manquer »)
- L'inventaire est une sonde par motifs : deux calculs en ligne ont été trouvés à la lecture (la migration, la tuile dans son
  chunk) ; les tests de `globe.rs` (J2-a1) aux coutures ne les attrapent pas : J2-a1 ne branche rien, c'est J2-d qui les verra.
- T0 ne couvre que 90 jours de 9 scènes : élevage, commerce, divinité et une partie des scénarios ne sont gardés que par la
  lecture et les tests unitaires.
- `Position` reste un couple `(f64, f64)` sans face : J2-a1 a décidé que la face vit dans l'atlas à bandes espacées (`chantiers/J2-a1.md`, décision 1), sans changer le type.
- Exceptions laissées en ligne : générateur (J2-a2), carré connu (J2-d), domaine fini d'AGR-1 (J2-d), migration (J2-c),
  serveur (session web), tests (J2-d).


## J2-a1 — la géométrie du cube-sphère (clos le 2026-12-11)

Fichier : `chantiers/J2-a1.md`. Commits : `f8ff87d` (ouverture), `06e3334` (code et tests, clôture). Module testé seul : aucun appelant
branché, T0 non touché. Mesures : tests de `globe.rs` et `globe_cout`, sur la VM (2 vCPU), pas sur la Pi.

**Acquis**
- **Module** `cairn_core::globe` (`crates/core/src/globe.rs`) : atlas à bandes espacées (la face vit dans la coordonnée, `Pos` inchangé), projection
  équi-angulaire, métrique vraie (`delta`, `advance` avec cap transporté, `north`, aire vraie). Carte : `docs/CODE.md` §1.0.
- **Tests** : 13 verts (`cargo test -p cairn-core`, 28 en tout), lint propre, critères du fichier tenus.
- **Aires** : centre d'une face 4,0006 m², milieu d'arête 2,8289 m², coin 3,0797 m² ; rapport 1,4142 (prédit 1,414). Côté de tuile au centre 2,0003 m.
- **Le test a trouvé deux défauts** avant la mesure : la forme close de l'aire perdait 2e-6 (remplacée par l'intégrale) ; un point exactement au coin
  tombait hors de sa bande.
- **Marcheur incliné au pas d'une tuile** (960 070 pas, un tour) : écart 0,7149 tuile (cap `f64`) ; **119,8 tuiles (240 m) avec le cap en `f32`** (prédit ≈ 115) ;
  sur 10 km, 0,023 tuile.
- **Coût par appel** (2 × 2 000 000 appels, paires de 1 à 300 tuiles) : `delta` plan 3,6-5,1 ns, sphère 309-330 ns ; `distance` sphère 254-257 ns ; `offset` plan 3 ns,
  `advance` sphère 442-511 ns ; `to_sphere` 110-144 ns. Prédit : `delta` 150-300 ns, `advance` 200-400 ns : dépassé de 10 à 25 %, dans les bornes de
  réfutation. Seuil écrit (> 100 ns) franchi : J2-d compte les appels par jour simulé avant de brancher et prévoit une voie rapide.

**Question ouverte à l'utilisateur** : 8 000 n'est pas multiple de 256 (8 000 / 256 = 31,25) ; avec une face de 240 000 tuiles, la cellule de mémoire ne divise pas la face
(937,5). Trois voies à J2-d (cellule coupée au bord, cellule de 250 tuiles, autre rayon) : `J2-a1.md`.

**Limites** (`J2-a1.md`, « Ce que j'ai pu manquer »)
- Coût mesuré ici, pas sur la Pi, et sans le nombre d'appels par jour simulé.
- Les tuiles des coins sont des losanges (lignes de grille à 60° et 120°) : le chemin à 8 voisins y comptera faux ; testé seulement : les voisins existent et se répondent.
- Un cap `f32` transporté dérive (240 m par tour) ; une meute qui garde son cap en traversant une arête tournera d'un coup si J2-d oublie le transport.
- Non couvert : le générateur sur la sphère (J2-a2), le protocole et le client (bandes vides), la précision loin dans l'atlas (un ulp 5e-10 tuile).
- Pour J2-d : géométrie branchée, métrique séparée de l'adressage, caps, aire vraie, clé de store canonique, cellule de mémoire.

## J2-a2 — le générateur sur la sphère, la carte (clos le 2026-12-12)

Fichier : `chantiers/J2-a2.md`. Commits : `82d3aed` (empreinte du plan, témoin à `49220ae`), `ee00917` (le générateur sur le globe, tests), `33fcbeb` (part de terres et altitudes),
`29dc917` (palettes partagées), `b4964ee` (carte, clôture). Régime : `Globe::CAIRN` (rayon 305,6 km), seeds 42, 7, 1337, 2024, VM (2 vCPU) ; plan de 12 000 km au pas de 20 km, globe échantillonné
uniformément en aire (200 000 points).

**Acquis**
- **Plan au bit près** : empreintes `5bd6e0b9a272dbd4` (42), `978462d9edf3d396` (7), `11e2fb69ac5c1397` (1337), `6823f5331a2f3dae` (2024), identiques avant et après le code du globe (`examples/empreinte_monde.rs`). Carte : `docs/CODE.md` §1.1.
- **Critères 1, 3, 4 tenus** (`cargo test -p cairn-worldgen --test globe`, 3 tests, 32 s en debug, `ee00917`) : au 90ᵉ centile des écarts, altitude 4,0-5,5·10⁻⁶ aux coutures contre 3,8-5,5·10⁻⁶ à l'intérieur ;
  humidité 9·10⁻¹⁰ à 9,9·10⁻⁷ contre 7·10⁻¹⁰ à 2,3·10⁻⁷. **Rouge vu** (vent laissé dans le repère de la grille) : humidité 6,2·10⁻⁴ aux coutures contre 1,7·10⁻⁷ (seed 42), et le test du vent échoue.
- **Critère 3 révisé avant de conclure** : la moyenne des écarts échouait sur la seed 7 (deux paires sur 168) ; les trajets étaient continus, le saut de 9·10⁻⁴ est un front du modèle (seuil de la pluie orographique ou de la côte) ; le critère passe au 90ᵉ centile.
- **Prédictions** (`33fcbeb`, `globe_terres`, 4 s) :

  | seed | terres plan | terres globe | écart type plan | écart type globe | rapport | fenêtres du plan hors [10, 60 %] |
  |---|---|---|---|---|---|---|
  | 42 | 35,9 % | 31,2 % | 0,249 | 0,161 | 0,65 | 58 % |
  | 7 | 36,3 % | 29,0 % | 0,270 | 0,151 | 0,56 | 61 % |
  | 1337 | 38,8 % | 20,8 % | 0,262 | 0,093 | 0,35 | 59 % |
  | 2024 | 34,6 % | 32,2 % | 0,250 | 0,168 | 0,67 | 48 % |

- Première lecture (à `33fcbeb`, **annulée**) : P1 réfutée (21 à 32 % de terres sur 4 seeds), expliquée par un simplex 3D plus étroit que le 2D (0,183 contre 0,253). La contre-lecture l'a fait tomber : des fenêtres planes de 611 km sont tout mer ou tout terre en 3D comme en 2D (75-81 %).
- **Bug trouvé et corrigé** (`6c4771d`) : le globe était centré sur l'origine du bruit, un sommet du réseau où le bruit de gradient vaut 0 pour toutes les seeds ; la continentalité y restait presque nulle, d'où des globes toujours mêlés, jamais au-dessus de 40 % de terres (200 seeds). Centre tiré de la seed ; test de reproduction rouge puis vert ; plan au bit près.
- **Après correctif** : seeds 42 / 7 / 1337 / 2024 : terres **0 / 43 / 0 / 0 %** ; sur 200 seeds, **88 sous 10 %, 38 au-dessus de 60 %** ; sur 20 seeds, **jamais deux terres** de plus de 10 000 km² (15 en ont une, 5 aucune). **P1 tient** : l'échelle des continents (3 000 km, plus que le tour de 1 920 km) fait des globes tout ou rien, à une seule terre. Le BRIEF (plusieurs terres séparées par des mers) n'est tenu sur aucune seed.
- **Décision** (seuil écrit) : **J2-b s'ouvre sur l'échelle des continents**, le nombre de terres comme critère, avant les taches de forêt.
- **Coutures** : test arête par arête (12 arêtes, 40 paires, plancher 10⁻¹²), pire rapport 1,67 ; rouge vu sur une seule face (10⁶).
- **La carte** (`examples/globe_png.rs`, 512 px) : seed 7 (`out/globe_7_eqr.png`, 162 s ; faces 74 s) : un continent autour de l'antiméridien, un archipel, une île australe ; bandes jaunes dans les calmes de l'équateur et de 60° (lues « désert » à l'époque ; savane, corrigé par HUM-0) ; langues d'humidité à bords nets le long du vent. Coût ≈ 0,2 ms par tuile pour les quatre couches.
- **Défaut relevé, hors J2-a2** : l'humidité en marches (`HUM-0`, plan et globe : confirmé et corrigé) et les bandes calmes sèches (`HUM-0` : sans objet, mesuré sur 20 seeds, aucune bande calme n'est un désert ; les bandes jaunes de la carte sont de la savane).

**Limites** (`J2-a2.md`, « Ce que j'ai pu manquer »)
- Une seule seed pour la carte.
- Fronts d'humidité de 10⁻³ tous les 50 tuiles environ, non mesurés dans le plan ; l'interpolation aux coins d'un chunk reste à J2-d.
- Valeurs de repli hors des faces non testées ; la simulation lit toujours la latitude du plan (J2-c) ; le coût de l'humidité rend la macro-grille nécessaire avant J2-d.


## J2-b1 — l'échelle des continents (clos le 2026-12-13)

Fichier : `chantiers/J2-b1.md`. Commits : `31ec398` (balayage), `a84f790` (diagnostic), `901556e` (test des coutures, statistique changée), `7577c39` (le changement),
`bf6b986` (contre-lecture, prédictions des vérifications), `8b0db7d` (test resserré, vérifications). Régime : `Globe::CAIRN` (rayon 305,6 km), VM, balayage sur 40 seeds (0 à 39),
grille de 4 km (6 × 120 × 120), altitude seule ; vérifications de la contre-lecture sur les seeds 1 000 à 1 199.

**Acquis**
- **Écart de départ** (`6c4771d`) : la longueur d'onde des continents (3 000 km) dépasse le tour du globe ; sur 20 seeds, jamais deux terres de plus de 10 000 km². Balayage de 3 000 à 250 km (`31ec398`) : à 3 000 km, 0/40 seeds à au moins 2 terres ≥ 1 % de la surface ; à 350 km, 29/40 ; plateau à 250 km (30/40).
- **Prédictions** (écrites avant) : P1 (part de terres 25-35 %) tient (26,7 à 31,3 % pour λ ≤ 1 000 km) ; P2 (3 à 6 terres ≥ 1 % à 500 km), P3 (57 % de la plus grande entre 500 et 1 000 km) et P4 (8 terres ≥ 0,1 % entre 350 et 700 km) **réfutées** : le nombre de terres ≥ 1 % plafonne à 2 (p90 : 3) de 500 à 250 km, les 57 % tombent entre 350 et 500 km, les 8 terres ≥ 0,1 % entre 250 et 350 km. Seuil de décision : branche « aucun λ ».
- **Diagnostic** (`a84f790`, dérogation du 2026-12-12) : H-relief et H-octaves réfutées (sans relief tout bouge d'une unité au plus ; en une octave, médiane ≥ 1 % toujours 2) ; **H-champ tient** : un champ seuillé à 30 % fait une ou deux terres de plus de 1 % et des terres moyennes, la Terre (4) est au-delà du 90ᵉ centile.
- **Décision de l'utilisateur** (sur la planche des globes) : **350 km au rayon de Cairn, en rayons** (`GLOBE_CONTINENT_WAVELENGTH_RADII` = 350 / 305,6, `altitude.rs`, lu par `WorldGen::globe`, `7577c39`) ; l'archipel (250 km) et un mécanisme de plaques écartés. Le plan est inchangé au bit près (`5bd6e0b9a272dbd4`, `978462d9edf3d396`, `11e2fb69ac5c1397`, `6823f5331a2f3dae`, 4 seeds).
- **Après le changement** (`7577c39`, `globe_formes terres`, 40 seeds) : terres 10 à 40 % sur toutes les seeds ; **33/40 seeds à au moins 2 terres de 10 000 km²** (témoin 0/20) ; plus grande terre ≥ 80 % des terres sur 4/40 (témoin 136/200) ; la part de terres par seed concorde avec le balayage à 350 km au dixième près. Cartes `globe_png` sur 4 seeds : plusieurs terres séparées par des mers, biomes cohérents.
- **Test** `le_globe_a_plusieurs_terres` (`tests/globe.rs`, grille de 8 km, seeds 0 à 7) : rouge vu à 3 000 km (2/8 et 0/8) ; après la contre-lecture (`8b0db7d`) au moins 4 terres ≥ 0,1 % sur 6/8 seeds, rouge vu à 500 km (4/8, 2/8), vert à 350 km.
- **Test des coutures** : statistique passée du 90ᵉ centile à la **médiane** par arête, plancher 10⁻⁸ (`901556e`) ; vert sur l'ancien code (pire 2,48) et le nouveau (2,19), rouge revu au vent méridien inversé sur une face (10⁶). Contre-lecture (`coutures_stats`) : un défaut partiel (× 10 sur 30 % des paires) n'est vu par **aucune** statistique, à aucun N (40, 80, 400) ; le 90ᵉ centile de J2-a2 non plus ; la médiane garde le défaut total sans faux rouge.
- **Vérifications de la contre-lecture** (`8b0db7d`, VM) : H-champ tient pour les spectres essayés (`large`, première octave à 3λ : se comporte comme λ ≈ 1 000 km ; une octave à part de terres égale, 30,1 % : médiane ≥ 1 % à 2, p90 3 ; seuil de remise en question non atteint) ; la **forme tient de 152 à 611 km de rayon** (R/2, R, 2R : médiane 2 terres ≥ 1 %, 6 terres ≥ 0,1 %, plus grande 47, 47, 52 %) ; **seeds 1 000 à 1 199 : 177/200 à au moins 2 terres de 10 000 km²**, aucune sans terre, terres de 10 à 50 %, plus grande ≥ 80 % sur 18/200.

**Limites** (`J2-b1.md`, « Ce que j'ai pu manquer » et « Débat »)
- Critère jugé sur une grille de 4 à 8 km : petites îles et détroits de moins d'une maille non vus ; largeur des détroits (navigation) non mesurée.
- Projection équirectangulaire : terres polaires grossies sur les cartes sur lesquelles l'utilisateur a jugé.
- La Terre (4 grandes masses) est au-delà du 90ᵉ centile du modèle ; une géographie à grandes masses voisines demanderait un autre mécanisme (plaques), écarté ; un spectre plus plat (gain plus haut) n'est pas essayé.
- 7/40 seeds du choix n'ont qu'une terre de 10 000 km² (23/200 sur les autres seeds).
- Le test des coutures ne voit qu'un défaut touchant la plupart des paires d'une arête ; un défaut des seuls fronts (côtes) lui échappe : à garder pour `HUM-0`.
- Voisins non mesurés : histogramme des altitudes sur les terres, roches (500 km) plus larges que certaines terres. Les « déserts des bandes calmes » n'existent pas : savane, pas désert (corrigé par `HUM-0`, ci-dessous).


## HUM-0 — l'humidité en marches, et les bandes calmes (clos le 2026-12-13)

Fichier : `chantiers/HUM-0.md`. Commits : `6f3f63a` (la côte : rejeu par pas, côte épaisse de 10 m, choix de Claude non sourcé), `4ca6458` (premier a2, écart proportionnel au vent, **remplacé**), `3d98e52` (a2′ : la croix des trajets parallèles au nord, sud, est et ouest locaux à 8 km ; test de l'arête du globe), `eb75b8b` et `3154367` (test de pâture de la faune, point de bord déplacé). Régime : VM, `humidite marches` sur 6 transects de 20 000 tuiles (40 km) par seed et par monde (plan et globe), seeds 42 / 7 / 1337 / 2024 (48 transects), témoin à `d812bfe` ; bandes sur 20 seeds, terres seules ; convergence au plan, 64 × 64 points, 4 seeds.

**Acquis**
- **HUM-0a, les marches** : au témoin (`d812bfe`), 19 transects sur 48 ont des marches, **2 626 sauts isolés** (plus de 10⁻⁴ et plus de dix fois la médiane des 20 voisines), jusqu'à 9,5 par km, le plus grand de 7,4·10⁻² (globe, seed 2024). Trois causes trouvées : la côte en bascule (`e ≤ 0`), la côte au ras de l'eau, les trajets parallèles décalés sur la perpendiculaire normalisée du vent (saut de 0,21 entre deux tuiles à l'équateur du plan), puis la croix sur la grille qui sautait aux coutures du globe (3,1·10⁻²). **Après (`3d98e52`) : 0 saut isolé sur 48 transects ; 0 sur 228 transects ciblés** (équateurs, 30°, 60°, pôles, coutures ; le témoin y avait 182 sauts à l'équateur du plan, 69 au pôle du plan, 608 à 60°, 243 à l'équateur du globe, 812 aux coutures) ; plus grand écart aux coutures 2,5·10⁻⁴. Quatre transects gardent des pentes lisses de plus de 10⁻⁴ (jusqu'à 4,2·10⁻⁴), qui ne sont pas des marches.
- **Tests, rouges vus** : `l_humidite_est_continue_a_la_tuile` (saut 6,08·10⁻³, puis 9,65·10⁻⁴ avec la première côte), `l_humidite_est_continue_a_l_equateur` (0,209), `l_humidite_passe_l_arete_sans_saut` (`tests/globe.rs`, 3,1·10⁻²) ; verts à `3d98e52` (28 + 6 tests de `cairn-worldgen`).
- **Effet sur le monde** (a2′, `3d98e52`, contre le témoin) : `|Δh|` moyen 0,003-0,004 (plan), 0,005-0,007 (globe) ; 0,2 à 1,1 % des points changent de biome ; part de forêt par bande de 5° à au plus un point près (20 seeds). **P7 réfutée sur un point** : sur le globe, forêt tropicale → savane 73 points contre 32 dans l'autre sens ; contre a1 seul, a2′ est équilibré (51 contre 34) : le sens vient de a1 (le rejeu par pas, 64 mises à jour au lieu de 65, donc la fenêtre de la remontée, ci-dessous). Le premier a2 (`4ca6458`) en donnait 317 contre 15 : abandonné.
- **HUM-0b, les bandes calmes sèches : sans objet sous cette forme.** Au témoin (`d812bfe`, 20 seeds, bandes de 5°, terres seules) : humidité moyenne des terres de 0,48 à 0,52 dans toutes les bandes du plan ; sur le globe 0,68 à 0-5°, creux de 0,57-0,58 à 25-35° ; **0 à 1 % de points de terre sous 0,25 dans chaque bande**, sur les deux mondes. **Aucune bande calme n'est un désert** ; les bandes jaunes des cartes de J2-a2 et J2-b1 étaient de la savane (deux jaunes voisins dans la palette). Le plancher des terres vient de l'équilibre du rejeu (≈ 0,60 ; ≈ 0,48 en 64 pas depuis l'air sec).
- **L'écart réel est ailleurs** : le modèle n'a ni structure des pluies en latitude (au réel, sur les terres, 4,5-5,4 mm/jour à l'équateur contre 1,7-1,9 aux subtropiques, GPCP v2.3 1991-2020, `scripts/hum/zonal.py`) ni déserts (41 % de terres sèches sur Terre, FAO, seconde main) ni mouvement vertical ; le vent d'est ne s'annule pas à l'équateur au réel (NCEP/NCAR) : c'est le domaine de PLU et de J2-c.
- **La fenêtre de la remontée** (`humidite convergence`, `3d98e52`, `out/hum0/a2q_convergence.txt`, plan, terres seules, 988 à 1 555 points par seed) : de 64 à 128 pas de 4 km, l'humidité moyenne des terres monte de 0,07 (seed 42 : 0,491 → 0,557) et **la part de forêt double** (0,09-0,11 → 0,20-0,25 sur 4 seeds) ; 256 pas n'ajoutent que 0,01. **La remontée de 64 pas n'a pas convergé** : la forêt du plan est fixée par la fenêtre numérique, pas par le climat. **Non corrigé** (il change le bilan d'eau des terres et double la forêt du monde de la simulation).
- **Acceptation d'un an** (`acceptation 1 135 42,7,1337,2024 4`, Pi, `d812bfe` contre `3d98e52`) : la prédiction tient ; 8/8 runs vivants, croissance annuelle +11,7 à +27,5 % (témoin +16,7 à +27,5), écarts dans les deux sens ; un run bascule par critère (mortalité nulle en tempéré 1337 ; débit plancher sous 20 tps en froid 7 : 21,2 → 16,2).
- **T0 refigé à `3d98e52`** (Pi ; précédent `out/j0/t0_avant_hum0/`) : 9/9 diffèrent dès le jour 1, attendu. Au premier a2 (`4ca6458`) : faune au jour 90 de −35 % à +110 % selon la seed, dans les deux sens. Le test de pâture de la faune (point de bord codé en dur, seed 42) a dû être déplacé (`eb75b8b`, `3154367`).

**Limites** (`HUM-0.md`, « Ce que j'ai pu manquer »)
- Le saut isolé ne voit pas une marche de moins de dix fois la pente locale ; le test de raffinement n'a pas tourné.
- Les côtes plates (`COAST_THICKNESS`) ne sont pas ciblées ; le test de la côte tient de 5 à 20 m sur un seul transect. Le pôle exact du globe reste un point singulier de la croix.
- Les pentes lisses suivent le micro-relief (non mesuré, voisin de J2-b2). La convergence n'est mesurée qu'au plan, pas sur le globe.
- Le test de pâture dépend d'un point codé en dur : chaque changement du monde le casse.
- **Ouvert** : question à l'utilisateur avant J2-b2 (remontée jusqu'à la mer ou air de l'amont parti de l'état de l'amont ; l'évaporation des terres bornée par l'eau reçue).
