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
- **Suite** : répondu le 2026-12-13 (le bilan d'eau des terres avant J2-b2) : HUM-1, ci-dessous.


## HUM-1 — le bilan d'eau des terres (clos le 2026-12-13)

Fichier : `chantiers/HUM-1.md`. Commits : `fdfb552` (ouverture, témoin), `bed620f` (HUM-1a), `19d37b4` et `2629f42` (HUM-1b), `303237f` (exemple `sites`, mode `pieds`), `cafa816`, `de8507a`, `71c19c2` (tests de `cairn-sim`) ; T0 refigé à `71c19c2`. Régime : témoin au code `c207d6f` ; terres d'une grille (plan 64 × 64 sur 8 000 × 4 000 km, globe 16 × 16 par face), seeds 42 / 7 / 1337 / 2024, VM ; fenêtre convergée = 4 096 pas ; acceptation et tests sur la Pi.

**Acquis**
- **Témoin** (`c207d6f`) : la terre rendait à l'air 1,5 % de son déficit par pas, quelle que soit l'eau reçue : ET/P de 0 à l'infini selon l'air, 1 au point fixe des terres (0,598), contre 0,62-0,70 sur Terre (`SOURCES.md`). À 256 pas le modèle avait convergé ; **le globe est aussi sensible à la fenêtre que le plan** (de 64 à 256 pas, la forêt gagne 11 à 25 points sur 4 seeds) ; **10 à 47 % des terres ne remontent jamais jusqu'à la mer** (lignes de calme, λ = 1/3 et pôles).
- **HUM-1a** (`bed620f`) : la terre ne rend que **ρ = 0,65** de la pluie reçue (`land_recycling`, milieu de 0,62-0,70, choix de Claude ; pluie orographique comprise). Tests rouges vus : `la_terre_ne_rend_que_ce_qu_elle_recoit` (0,983 contre 0,839), `un_air_qui_n_a_vu_que_la_terre_est_sec` (0,478 contre 0). À fenêtre convergée, ρ = 0,65 :

  | monde | humidité des terres, témoin (256 pas) → a | désert témoin → a | forêt témoin → a |
  |---|---|---|---|
  | globe (4 seeds) | 0,65-0,75 → 0,44-0,78 | ≈ 0 → 0,08-0,38 | 0,60-0,74 → 0,42-0,72 |
  | plan (4 seeds) | 0,56-0,57 → 0,30-0,34 | ≈ 0 → 0,33-0,45 | 0,22-0,26 → 0,14-0,17 |

  De ρ = 0,62 à 0,70 l'humidité monte sur les 8 couples (+0,013 à +0,046), désert et forêt bougent de 0 à 6 points : la forme du climat ne dépend pas de ρ **dans cette fourchette**.
- **Ombre des reliefs** (`scripts/hum/assechement.py`, calcul exact sur profil synthétique) : rapport d'assèchement d'une chaîne de 2-3 km **0,33-0,50 au code de HUM-1, 0,37-0,76 avant ; réel 30-50 %** : le code de HUM-1 est dans la fourchette, et l'ombre persiste sous le vent.
- **HUM-1b** (`19d37b4`, `2629f42`) : l'air de l'amont part du point fixe du pas le plus en amont ; arrêt après `sea_memory` = 57 pas de pleine mer (`SEA_MEMORY_TOLERANCE` = 10⁻⁴, choix de Claude) ; test `l_air_de_l_amont_part_de_l_etat_de_l_amont` rouge vu (0,317 contre 0,861). **Plafond 1 024 pas** (seuil écrit avant : moins de 1 % des terres à plus de 0,01 de la remontée de 4 096 pas, aucune à plus de 0,05) :

  | monde | plafond | part > 0,01 (4 seeds) | écart max | µs par requête |
  |---|---|---|---|---|
  | globe | 256 | 0 | 0,000 | 1 200-2 310 |
  | globe | 1 024 | 0 | 0,000 | 2 230-7 430 |
  | plan | 512 | 0,04-0,08 | 0,10-0,15 | 1 670-2 140 |
  | plan | 1 024 | 0 | 0,004-0,005 | 2 530-3 350 |

  Deux compteurs : la moyenne à 4 096 pas égale au millième celle de HUM-1a sur les 8 couples. Coût par requête × 3 à 7,5 sur le globe, × 8 à 10 au plan (contre 64 pas).
- **Débat** : la ceinture sèche du globe tient à une **porte du calme** (`humidite pieds`, 24 × 24 par face, 4 seeds) : à 25-35°, 27 à 78 % des terres sous 0,02 et 4 à 11 % entre 0,02 et 0,25 (bimodal). Le vent s'annule exactement et toute l'année sur la ligne de 30° et aux pôles ; une terre y est à 0 ou 1 selon que le pied de sa remontée est à terre ou en mer. « 100 % des déserts du globe sans mer » est vrai par construction.
- **Mesures longues au code final** (Pi, `303237f`) : acceptation d'un an (`acceptation 1 135 42,7,1337,2024 4`, contre `3d98e52`) : 8/8 vivants, croissance annuelle de +11,7 à +27,5 % au code de HUM-0, de −11,7 à +27,5 % au code de HUM-1 (le plus haut inchangé) ; le run qui décroche est **froid 7, au foyer déplacé** de 108 km (`sites` : 7 foyers sur 8 inchangés) ; violence 0 → 18 morts (froid 7 et 42), lecture d'un tirage ; **débit plancher en baisse sur 5 runs sur 8** (jusqu'à −13 tps, 5 runs sous 20 tps contre 3).
- **Tests de `cairn-sim`** (`cafa816`, `de8507a`, `71c19c2`) : 6 rouges au code final, sur des scènes qui changent de climat (« la première terre » près de l'équateur du plan : savane à h = 0,478 avant, forêt, savane ou désert depuis). Les scènes déclarent leur milieu (`find_land_where`, `scenario_setup_on`) ; le test de pâture cherche lui-même son bord (ligne de 2 km, bissection) ; `un_enfant_suit_sa_mere` mis en attente (`#[ignore]`, **NUI-1**, domaine déplacement : l'enfant de 8 ans rentre dormir seul au camp, sa mère à 2 km). À `71c19c2` (Pi) : tous verts (417 + 31 + 6 ; 43 en attente).
- **T0 refigé à `71c19c2`** (Pi ; précédent `out/j0/t0_avant_hum1/`) : 9/9 diffèrent de l'ancien dès le jour 1, attendu ; identique au bit près au rejeu à `303237f`.
- **Cartes** (`globe_png`, 4 seeds, 512 px ; seed 42 regardée) : les bandes obliques de savane deviennent des bandes de désert aux bords nets et droits, le long du vent depuis les pieds de la ligne de 30° ; la forêt se resserre sur les côtes au vent.

**Réfutations**
- **P1 sur le globe** (256 pas y suffisaient déjà : 0-1 % des terres bougent entre 256 et 2 048 pas) ; tenue au plan (21-35 %).
- **P2 en partie** : déserts du plan sur des points sans mer à 44-70 %, pour ≥ 70 % prédit (les autres : intérieurs à long trajet de terre, au-delà de ≈ 400 pas).
- **P7 en partie** : loin des calmes, l'air sans mer couvre 22 à 57 % des terres à 15-25° et jusqu'à 59 % à 35-50° (seeds 42, 2024) : l'air exactement sec descend le vent sur des centaines de kilomètres.
- **Point 2 du débat écarté** par le calcul (l'ombre n'est pas trop faible : dans la fourchette réelle) ; **banc aux bouts de la longueur de recyclage sourcée écarté** (le modèle n'a pas d'unité de vent).

**Limites** (`HUM-1.md`, « Ce que j'ai pu manquer » et « Continuité »)
- **Marches revenues sur les lignes de convergence calmes** (`humidite cibles`, `2629f42`, marches isolées contre 0 à HUM-0) : marches au total : globe équateur 2 sur 12 transects, 60° 12 sur 12 (0,14), coutures 5 sur 96 ; plan λ = 0 109 sur 24 transects, λ = 2/3 117 sur 24 (5,8-5,9·10⁻³) ; 30° et pôle 0. Régression du critère de HUM-0a, de la même cause que la porte du calme (le vent nul, exact et immobile). **Renvoyées à `HUM-2`** (la saison des vents, avant J2-b2), à mesurer à sa clôture par les mêmes transects. Tests de continuité jugés désormais sur la marche isolée : une pente ou une ondulation de 10⁻⁴ passent.
- Un seul ρ et une pluie de base non sourcée (`base_rainout`, 1 % par pas) : la longueur des intérieurs secs du plan en dépend ; relève de PLU. Ombre des reliefs : un ρ qui baisserait avec l'altitude creuserait l'ombre, non traité.
- Le régime de la simulation non mesuré (flore, faune sous un climat plus sec ou plus humide : 7 foyers sur 8 plus humides) ; violence non expliquée (un an, 4 seeds) ; coût : un plafond par monde (256 sur le globe) ou un arrêt quand la remontée ne bouge plus le réduiraient, J2-d.
- Globe et plan ne sont pas dans le même régime (e-pliage 1 140 km, circonférence 1 920 km) : les intérieurs secs du plan ne se transposent pas au globe.

## HUM-2a — le mélange par les tourbillons (clos le 2026-12-17)

Fichiers : `chantiers/HUM-2.md` (cap, bilan), `chantiers/HUM-2a.md` (le détail). Commits : `c36bb3c` (le mécanisme, éteint), `198e9c4` (la grille), `c06ee32` (le pôle), `a277a9f` (grille et mélange allumés, éventail retiré, test des coutures, bilan), `b2a11a2` (contre-lecture : décomposition des déserts, script), `48f7878` (HUM-2 suspendu). Sources : `SOURCES.md`, « Mélange par les tourbillons ». Régime : globe de Cairn (rayon 305,6 km), seeds 42 / 7 / 1337 / 2024, VM sauf cartes et convergence de l'éventail (Pi, `938cc9f`) ; témoin au code de HUM-1 (`2629f42`, binaire `out/hum2/humidite_temoin`) ; r = 0,40 sauf mention.

**Acquis**
- **Le mélange est une diffusion sourcée** : D ≈ 1,16·10⁶ m²/s, temps de résidence 8,9 j, soit 1 340 km d'étalement pour une bande de 3 340 km, **r = 0,40** (fourchette 0,21-0,57) ; ramené au globe, σ₁ = 6,4 km par pas (3,4 / 9,1 km aux bouts). Une seule équivalence d'échelle : un pas du modèle vaut τ / 100 (choix de Claude) ; le plan n'est pas touché (empreinte identique au bit près, 201 points : T0 intact).
- **Une grille du globe à l'état stationnaire** (0,75°, 4 km à l'équateur, semi-lagrangienne, mélange par quatre échantillons à s = √2 σ₁, relief lu le long du vent seul jusqu'à OMB (`ec8e9f5`), calotte polaire) : 24-27 s de construction par monde sur la VM (seed 42 : 27 s à r = 0, 24 s à r = 0,40), une requête = une interpolation ; une carte de 512 px en 18-68 s (1 300-2 400 s avec l'éventail, Pi).
- **Deux compteurs concordent** (seed 42, 155 points de terre, `hasard 42 8 1024`, 11 min VM) : grille − trajets au hasard du même schéma = **+0,004** en moyenne, |écart| moyen 0,006, p99 0,023, max 0,030 (bruit de 1 024 tirages jusqu'à ≈ 0,015) ; elle valide le solveur, pas le modèle.
- **Netteté** (`nettete`, grille à `198e9c4` + instrument) : p90 de l'écart en travers du vent par 10 km **0,034-0,053** (témoin 0,11-0,30) ; part au-dessus de 0,2 : **0** sur les 4 seeds (témoin 0,06-0,19). Part des terres sur un bord de moins de 50 km : de 6-19 % à 0.
- **Porte du calme levée** : 27-78 % des terres de 25-35° sous 0,02 au témoin → **0 %**.
- **Marches ciblées** (`cibles`) : équateur 2 → 0, 60° 12 → 0, 30° 0, coutures 5 → 0 (plus grand écart 4·10⁻⁵) ; au pôle, 19 marches sur 16 transects (2,8·10⁻³) avant la calotte, **0** après (`c06ee32`, 2,5·10⁻⁶).
- **Plus aucun désert** sur les 4 seeds (témoin 8-38 % des terres ; `pieds`). Décomposition (`scripts/hum/decomposition.sh`, `a277a9f` + `HUM_STEPS`, `pieds … 24`, `out/hum2/decomposition.txt`) : part de désert (et part sous 0,25 à 25-35°) :

  | seed | remontée 1 024 | remontée 4 096 | grille r = 0 | r = 0,21 | r = 0,40 | r = 0,57 |
  |---|---|---|---|---|---|---|
  | 42 | 0,385 (0,81) | 0,385 (0,81) | 0,354 (0,73) | 0,123 (0,18) | 0 (0) | 0 (0) |
  | 7 | 0,079 (0,46) | 0,079 (0,46) | 0,065 (0,36) | 0 (0) | 0 (0) | 0 (0) |
  | 1337 | 0,234 (0,69) | 0,234 (0,69) | 0,183 (0,57) | 0 (0) | 0 (0) | 0 (0) |
  | 2024 | 0,275 (0,80) | 0,275 (0,80) | 0,250 (0,76) | 0,069 (0,20) | 0 (0) | 0 (0) |

  Le plafond de remontée ne joue aucun rôle (identique au bit près) ; la méthode (grille et diffusion numérique) retire 1 à 5 points ; **le mélange efface les déserts dès le bas de la fourchette** (0-12 % à r = 0,21). Les déserts du globe ne tenaient qu'à l'artefact du calme exact. Deux causes réelles manquent : la longueur de séchage des terres restée en km (≈ 1 100 km de mémoire de l'air pour des continents de 350 km) et la subsidence → **SEC** puis **SUB** (décision de l'utilisateur, 2026-12-17 ; `CHANTIERS.md`).
- **Tests** : `le_melange_porte_la_mer_dans_les_terres_sur_la_longueur_d_une_diffusion` (L ≈ 76 km à la pluie de base de 0,01 ; ≈ 32 km depuis SEC ; rouge vu sans le mélange : humidité nulle), `l_humidite_de_la_grille_est_continue_au_pole` (rouge vu sans la calotte : 5,2·10⁻³). Bibliothèque `cairn-worldgen` 33/33 en release (VM) ; `tests/globe.rs` : les coins du test des coutures comparés à leur paire miroir (pire rapport 2,26, vert ; avant 3,10 sur la seed 42). Biais de l'ancien appariement prouvé sur trois champs analytiques sans couture (0,5 + 0,4 × x, y ou z, 24 coins) : 1,50 partout, paire miroir 0,75 à 1,00 ; il n'explique que la moitié du 3,10, le reste est la pente locale.
- **Retiré** : l'éventail de trajets (`fan_offset`, `eddy_paths`, `walk_globe` à écart) ; la remontée du globe revient à la forme de J2-a2 derrière `grid: false`.

**Réfutations** (à ne pas retenter sans raison nouvelle)
- **P7 à 16 trajets** (p99 |h₁₆ − h₆₄| 0,068-0,093, seuil 0,02 ; 1-6 % des terres changent de biome ; `c36bb3c` sans le défaut éteint, VM) et **à 64 trajets** (p99 0,028-0,039 contre 128 ; Pi, `938cc9f`) : l'éventail n'échantillonne pas la bouffée ; ≈ 256 trajets seraient nécessaires.
- **P2** (rapport des médianes travers / long sous 1,5) : 2,24-2,58 sur 3 seeds à 64 trajets, 1,29-2,00 sur la grille ; les médianes sont la pente de fond, pas les bords ; les p90 tombent de 2,8-9,1 à 1,2-1,7.
- **P3 en partie** : la porte du calme est levée, mais la ceinture sèche (part sous 0,25 à 25-35° au-dessus de 20 %) disparaît (0 %, h moyen 0,69-0,87).
- **G1** (grille à r = 0 contre la remontée : |Δh| p99 0,25-0,28 pour un seuil de 0,10, biome changé 3,8-8,3 %) : la diffusion numérique de l'interpolation bilinéaire (≈ 2,7 km² par pas) s'accumule le long du trajet.
- **G2** (grille contre éventail de 128 trajets : biais +0,043 à +0,151, biome changé 6-33 %) : l'éventail n'est pas une diffusion (un trajet reste du même côté d'une côte) ; les deux compteurs ne mesuraient pas le même modèle.
- **G3** (construction sous 10 s) : 24-27 s ; la convergence sur les terres (0,9965ᵏ < 10⁻⁹) demande des milliers de balayages.
- **G4 au pôle** : corrigé par la calotte (`c06ee32`).

**Limites** (`HUM-2a.md`, « Ce que j'ai pu manquer » et contre-lecture)
- **Le jugement des bords et des bandes est suspendu** jusqu'au retour des déserts (SEC, SUB) : P1 tient en partie parce que l'amplitude s'effondre (h de 0,69-0,87 à 25-35°) ; la rectitude n'est pas mesurée ; à refaire avec un gradient rapporté à l'amplitude locale.
- Diffusion numérique de la grille ≈ 7 % de variance à r = 0,40, mesurée sur une seed (+0,004) ; un D uniforme (la diffusivité varie de deux à trois fois, sans doute plus faible sous les hautes pressions subtropicales) ; coût de construction 24-27 s (le client WASM le paiera aux vues du globe, J2-e) ; la simulation ne lit pas le globe avant J2-d (≈ 22 Mo de gabarits à la construction, accès concurrent).
- **Pour SEC et SUB** : σ₁ ∝ √`base_rainout` (découplé par SEC, `d610425`) ; les sauts de diffusion traversaient les chaînes sans payer (mesuré à SEC ; traité à OMB, `ec8e9f5`, voir plus bas) ; une subsidence fonction de la seule latitude redessinerait des bandes droites ; J2-b2 ne part pas d'un globe sans déserts. Vide de sourcing : la transition Sahel (350-450 km, soit 16-22 km au globe) est dix fois plus étroite que les bords prédits (160-270 km) ; renvoyée à PLU, non tranchée.
- Le tirage par bande de latitude du second compteur sur 4 seeds reste à faire si un doute naît. HUM-2 est clos avec HUM-2b (2026-12-18, section plus bas).

## SEC — la longueur de séchage des terres à l'échelle de la planète (clos le 2026-12-17)

Fichier : `chantiers/SEC.md` (cap, mesures, bilan, contre-lecture). Commits : `cf24b15` (l'instrument des ombres, observation seule), `29e85b7` (l'équivalence d'échelle, première version), `d610425` (le mélange découplé de la pluie de base : la version en service ; test rouge vu, contre-lecture, mesures corrigées, bilan, clôture), `c1bad2c` (le raisonnement de l'ouverture marqué faux). Régime : VM, globe de Cairn, seeds 42, 7, 1337, 2024, grille à r = 0,40, `pieds … 24` (terres, bandes de 5°), `ombres … 64`, cartes à 512 px ; la valeur de λρ = 1 600 km est le milieu géométrique de la fourchette sourcée 500-5 000 km.

**Acquis (résultat corrigé, `d610425`)**
- **L'équivalence d'échelle est écrite et en service** (λρ = 1 600 km et τ = 100 pas **remplacés le 2026-12-21 par EAU-b**, 3 392 km lue à 3,32 m/s, ≈ 60 pas) : sur le globe, une longueur de la Terre vaut × R / R_Terre (0,048) ; le pas garde sa longueur (4 km au vent de 1) et sa durée (τ = 8,9 j = 100 pas, `eddy_residence_steps`) ; la pluie de base des terres vient de la longueur de recyclage λρ = **1 600 km** de Terre (van der Ent & Savenije 2011, `SOURCES.md`) : `base_rainout` **0,057** au lieu de 0,01, l'air sèche au-dessus des terres sur 143 km au vent moyen au lieu de 817 (v̄ = 0,715, moyenne de la sphère). Le mélange par pas n'en dépend pas (σ₁ = 6,4 km, celui de HUM-2a). Le plan est identique au bit près (4 seeds, `profil plan`) ; T0 intact.
- **Les déserts reviennent dans l'intérieur des grandes terres** : 26 / 4 / 0 / 16 % des terres (seeds 42 / 7 / 1337 / 2024 ; statu quo : 0 partout ; sur Terre, environ un tiers). Humidité moyenne des terres 0,71-0,88 → 0,40-0,62. Ombres des chaînes : excès médian 0,49 / 0,07 / 0,13 / 0,38 (réel 30-50 % pour 2-3 km), plus aucun excès négatif au milieu. Grille : 268-385 balayages, 6,5-9,3 s par monde (témoin 10-26 s).
- **La valeur pèse** : 0-5 % de déserts à 5 000 km, 34-62 % à 500 km. L'utilisateur a gardé **1 600 km** (remplacé par EAU-b2) sur les cartes des 4 seeds (deux points de cap, `CONTEXTE.md`).
- **Tests** : `les_terres_sechent_sur_la_longueur_du_recyclage_ramenee_au_globe` (L = 199 km à 5 % près ; rouge vu, 1 143 km) et `le_melange_par_pas_ne_depend_pas_de_la_pluie_de_base` (rouge vu sur `29e85b7` : σ₁ = 27,4 km à 500 km) ; bibliothèque 35/35, `tests/globe.rs` 6/6 (release, VM).

**L'erreur de la première version, et ce qu'elle a appris** (contre-lecture, point 1)
- La première version (`29e85b7`) gardait σ₁ ∝ √`base_rainout` : le mélange par pas gonflait de 2,4 fois (une vitesse de transport de la vapeur implicite de 1,35 m/s au lieu de 7,8) et effaçait déserts et ombres. Ses mesures (`out/sec/bancs/`) donnaient S3 réfutée (déserts sur la seule seed 42, 2,6 %) et la conclusion « la distance à la mer ne fait pas de déserts » : **fausse**, restée dans `chantiers/SEC.md` comme trace. Le refus de découpler σ₁ à l'ouverture était un second changement caché : S2 « tenue » (76 km quelle que soit λρ) en était la preuve, le mélange suivait la pluie.
- Appris : σ₁ = √(2 D Δt) × s ne dépend que de la durée du pas ; ne jamais lire un test « vert » sans demander ce qu'il aurait vu si le mécanisme avait suivi à tort.

**Réfutations** (`SEC.md`)
- S3 et S4 (en partie) sur la première version : causées par l'erreur, remesurées (C2 tenue : deux seeds au-dessus de 5 %).
- **C3 : les plaines ne sèchent pas le long du vent sur 80 km** (DR 0,007 / 0,087 / 0,012 / −0,018 au milieu, prédit > 0,1 sur 3 seeds) alors que la mémoire de l'air y vaut 143 km × |v| / v̄ : **non expliqué** (plaines près des calmes, ou champ façonné par la distance à la côte ? à vérifier avant SUB).
- Prédiction du témoin des ombres (r = 0 contre 0,40 : au moins un tiers plus bas) : ni tenue ni réfutée (la référence r = 0 ne vaut rien : DR négatif sur les plaines, diffusion numérique de la grille).

**Limites** (`SEC.md`, « Ce que j'ai pu manquer » et contre-lecture)
- La recharge en mer (0,15 par pas, ≈ 27 km au vent de 1, non sourcée) n'a pas suivi l'équivalence : bras de mer et détroits plus humides qu'ils ne le seraient ; v̄ est celui de la sphère, pas des terres ; un seul λρ pour tous les climats (sur Terre 500 à 5 000 km) ; **la vitesse de transport de la vapeur n'est pas sourcée** (fixe la durée du pas, donc σ₁ ; λρ / T_E donnent 1-6 m/s, σ₁ de 6 à 13 km).
- **Les biomes lisent l'eau de l'air h, pas la pluie** : une subsidence qui baisserait la pluie ferait monter h (voir SUB, `CHANTIERS.md`).
- Seeds 1337 et 2024 : 5 et 6 chaînes seulement, leurs excès ne disent presque rien ; la part de désert dépend des seuils de `Biome::classify` (0,22-0,25), des intérieurs à 0,3-0,4 n'y comptent pas ; les déserts dépendent de la taille des terres (seeds 7 et 1337 : peu ou pas).
- **Révélé, à juger sur les cartes suivantes** : les biomes forment des anneaux qui suivent les côtes (« bulles », remarque de l'utilisateur, 2026-12-17) ; en partie réalistes (Australie), trop réguliers : SUB, vent en longitude, J2-b2.
- Les ombres remplies (excès négatif sur les seeds 7 et 1337 à la première version) : la forme d'un mélange qui paierait le relief : traitée à OMB (`ec8e9f5`, section plus bas ; l'excès remonte sur les 4 seeds).

## SUB — la subsidence (clos le 2026-12-17)

Fichier : `chantiers/SUB.md` (cap, prédictions, mesures, contre-lecture, bilan). Commit : `9c5a18d` (SUB-1 en service, SUB-2 éteinte ; tests rouges vus, contre-lecture, point de cap, clôture). Régime : VM, globe de Cairn, seeds 42, 7, 1337, 2024, λρ = 1 600 km, r = 0,40, instruments `humidite pluie` et `pieds` à M = 24 ; ω_pic = 0, 10, 14, 23 hPa/j (`scripts/sub/bancs.sh`, `out/sub/bancs/`).

**Acquis (`9c5a18d`)**
- **En service : SUB-1, les biomes du globe lisent la pluie** (p = h × l'indice de pluie du pas : h sur terre plate, au-dessus sur les pentes au vent). Le plan est identique au bit près (empreintes `5c48b0f4848b1f56` (42) et `dd70452b806f2614` (7)). Effet faible : désert −0,4 à −1 point, forêt +0,7 à +2,5 points ; p = h au bit près sur 73-79 % des terres. Test `la_pluie_d_une_pente_au_vent_s_ajoute_a_celle_de_la_plaine` (rouge vu : rapport 1,000, attendu 1,872).
- **Codée, éteinte : SUB-2** (`subsidence_omega_peak` = 0 par défaut ; `HUM_SUB` pour les instruments). La descente est la divergence du vent de surface ; l'efficacité de la pluie de base suit f(ω) = max(0,34 ; 1 − 0,030 ω). À 14 hPa/j, les déserts se rassemblent dans la ceinture de 20-35° : désert à 25-35° 0,35 / 0,03 / 0 / 0,38 → 0,42 / 0,07 / 0,02 / 0,46 ; sur toutes les terres 0,252 / 0,029 / 0 / 0,153 → 0,230 / 0,024 / 0,003 / 0,152 : elle **déplace** les déserts plus qu'elle n'en crée. Test `sous_la_subsidence_la_pluie_de_base_perd_son_efficacite` (p / h = 0,579 à 29,6°, attendu 0,580 ; rouge vu : 1,000) ; ω_pic = 0 redonne SUB-1 au chiffre près.
- **Éteinte par décision de l'utilisateur** (cartes des 4 seeds, point de cap) : la ceinture du modèle tombe 5 à 10° trop près du pôle (creux de l'efficacité mesuré à 15-25°, modèle à 25-35°) et la subsidence baisse l'efficacité de tout le globe (ascendance laissée à 1 quand la Terre donne 1,1-1,5).
- **Acquis de la climatologie** (`scripts/sub/climatologie.py`, `out/sub/climatologie.txt` ; GPCP v2.3 et NCEP R1, 1991-2020, NOAA PSL, à retélécharger) : le témoin de toute comparaison du climat du globe à la Terre. P / W moyen 60° S-60° N : 0,108 /j (9,2 j). Océans : l'efficacité baisse à peu près linéairement avec la descente et se fige vers 0,3 au-delà de 20-25 hPa/j. ω500 zonal maximal : +14,2 hPa/j (océans, 25-30°), +10,4 (terres). Le Sahara garde 14,1 mm d'eau précipitable, l'Europe de l'Ouest 15,5 mm : **un biome ne se lit pas sur l'eau de l'air**.

**Réfutations (en partie)** (`SUB.md`) : U4 (forêt de SUB-1 sous le plancher d'un point sur 7 et 2024) ; B4 sur toutes les terres (sous la fourchette pour 42 : 0,230, et 7 : 0,024) ; B7 (grille de 8,3-17,3 s, +67 % et +28 % sur 42 et 2024 contre SEC, jusqu'à 716 balayages). Tenues : U1-U3, B1, B2, B3, B5 (h à 25-35° monte de 0,09-0,10), B6.

**Limites** (`SUB.md`, « Ce que j'ai pu manquer » et contre-lecture)
- f(ω) vient des océans ; sur les terres le Sahara tombe à 0,09 de l'efficacité moyenne (le modèle n'a qu'une moitié du mécanisme : ρ fixe à 0,65). Sans vent qui varie avec la longitude, la ceinture est uniforme (les côtes est humides de la Terre sont absentes).
- L'ascendance n'est pas traitée ; « la colonne garde son eau » n'est pas démontré (rapportée à la saturation, la colonne du Sahara est plus sèche que celle de l'Europe) ; le coût vient peut-être de la calotte polaire (non mesuré) ; le second compteur (`random_walks`) n'a pas été relancé avec la subsidence ; NCEP R1 est une réanalyse ancienne.
- **Le témoin des plaines** (h selon la distance à la mer et selon le trajet au vent), critère de fin, a été fait à OMB (`b928b45` plus l'instrument : h baisse le long du vent près des côtes, surtout avec la distance à la mer sous vent faible ; la section OMB plus bas). La place de la ceinture se rejuge avec HUM-2b.

## OMB — un mélange qui paie le relief (clos le 2026-12-17)

Fichier : `chantiers/OMB.md` (cap, témoin, prédictions, mesures, contre-lecture, bilan). Commits : `8464f36` (l'instrument des ombres refait et le témoin des plaines, observation seule), `ec8e9f5` (le mécanisme en service, test rouge vu, contre-lecture, premier point de cap), `9eb9971` (réglages d'instrument de la découpe et de la pluie des sauts, mesures). Régime : VM, globe de Cairn, seeds 42, 7, 1337, 2024, réglage en service (r = 0,40, λρ = 1 600 km, SUB-2 éteinte), `ombres … 64`, `plaines … 32`, `pieds … 24`, `pluie … 24`, cartes à 512 px ; `scripts/omb/bancs.sh`, `scripts/omb/decoupe.sh`, `out/omb/`.

**Acquis (`ec8e9f5`, réglages d'instrument `9eb9971`)**
- **En service** : sur la grille du globe, chaque saut du mélange (s = 9,1 km) paie la montée de son trajet, lue en **3 tronçons** d'au plus un pas du vent (`humidity_grid::jump_cost`, `HumidityConfig::eddy_pays_relief`), avec les mêmes `orographic_rainout` et `orographic_threshold` que le pas ; sa pluie entre dans l'indice de pluie que lisent les biomes. **Aucune constante nouvelle** ; plan identique au bit près (O2, 4 seeds) ; éteint, la grille est celle de SUB au bit près (O1). Décision de l'utilisateur au second point de cap : allumé à 3 tronçons, clore.
- **Effet** (4 seeds, 42 / 7 / 1337 / 2024) : excès des ombres 0,494 / 0,065 / 0,125 / 0,375 → **0,603 / 0,275 / 0,209 / 0,424** (réel 30-50 % pour 2-3 km ; la seed 42 le dépasse, pour des chaînes de 1-2 km) ; h moyen des terres −0,025 à −0,036 ; désert +0,1 à +1,8 point ; forêt (sur p) +1,8 à +5,4 points ; la part des terres où p > 1,01 h passe de 16-22 % à 72-78 % (≈ +35 % de pluie là où elle tombe, comme avant) ; grille × 1,15-1,43 (10-12 s par monde, 242-344 balayages).
- **Test** `le_melange_paie_la_crete_qu_il_franchit` : rouge vu sans le mécanisme (rapport 1,000), vert avec (0,422 ; prédit sous 0,75). Bibliothèque 38/38, `tests/globe.rs` 6/6 (release). Le test de SUB-2 passe sa terre à 20 m (les sauts depuis la mer paient une falaise de 400 m) sans changer d'objet.
- **Le témoin** (`b928b45` plus l'instrument) : T1 tenue ; **les ombres du globe sont côtières** (0 à 8 chaînes à 40 km de la mer ; 90/91 et 62/62 chaînes ont tout leur trajet à terre : le pied au vent en mer n'était pas la cause des excès négatifs de SEC) ; les chaînes de 2 km et plus de la seed 7 ont un excès négatif (−0,233, remonté à −0,158) ; **C3 de SEC** : les plaines de l'instrument sont surtout des trajets le long d'une côte, nourries par le côté (T5 tenue ; explication à l'état d'hypothèse, contre-lecture point 7).
- **La découpe** (D2, `9eb9971`) : de 2 à 4 tronçons, l'excès bouge de 0,045 (42) et 0,043 (7), la part p > 1,01 h de 21 à 29 points (88 → 58-66 %) : **la pluie des sauts dépend de la découpe** (point 1 de la contre-lecture, tenu) ; le sens et l'ordre de grandeur non (excès +0,09 à +0,23 au-dessus de SUB à toute découpe, forêt +1 à +7 points, désert inchangé). **D3** : la montée payée sans la pluie des sauts dans p (« a seul ») donne le même h au bit près mais une forêt sous SUB de 3 à 5 points et un désert de 2,6 à 7,4 points au-dessus : l'eau retirée à l'air doit tomber quelque part ; (a) et (b) vont ensemble.

**Réfutations** (`OMB.md`)
- **T4** (DR des plaines à 80 km de 0,15-0,35 sous vent fort) : 0,045 / 0,139 / 0,057 / −0,030. **O5** (p > 1,01 h de +5 à +20 points ; forêt ± 3) : +50 à +60 points, forêt jusqu'à +5,4 ; les sauts vont dans quatre directions et franchissent le seuil presque partout. **O7** réfutée par le bas (× 1,15-1,43 au lieu de × 1,5-3). **D3** en partie (forêt et désert bougent). **T3** non jugeable (points d'une même chaîne non indépendants), **T2** non jugeable (0 à 8 chaînes loin de la mer) ; ma première lecture d'O5 (« un peu de pluie presque partout ») était fausse, corrigée par la contre-lecture. Tenues : T1, T5, O1, O2, O3 (en sens, dépassée en grandeur), O4, O6 (DR des plaines à ± 0,008).

**Limites** (`OMB.md`, « Ce que j'ai pu manquer » et contre-lecture)
- La pluie des sauts dépend de leur découpe (58-88 % des terres de 4 à 2 tronçons) ; le coût d'un saut dépend de la résolution (s ∝ √Δt) : la maille et le pas divisés par deux restent à faire. La pluie des sauts est créditée à x, jusqu'à ≈ 13 km du flanc où elle tombe (1 à 3 mailles).
- **Une pompe** : payer chaque montée sans mémoire de l'altitude déjà atteinte fait repleuvoir un air qui va et vient sur un flanc ; la seed 42 dépasse le réel. Le contradicteur recommandait de garder (a) et de sortir (b) : D3 l'infirme (défaut de bilan).
- L'excès peut monter par une taxe sur toutes les pentes plutôt que par la traversée (non mesuré : un témoin sans traversée) ; les crêtes distinctes ne sont pas comptées ; un saut depuis la mer paie la hauteur de la côte (non mesuré à part) ; la forme de la pluie orographique (2,5 × la montée, sans dépendre de l'eau de l'air ni de la température) est peut-être trop simple.
- **Au registre** (`CHANTIERS.md`) : **OMB-2**, la forme « mémoire de l'altitude » (sans pompe ni dépendance au pas ; loi à sourcer), et les mesures laissées ci-dessus.

## VLO — le vent qui varie avec la longitude (clos le 2026-12-17)

Fichier : `chantiers/VLO.md` (cap, mesures de la Terre, loi, témoin, prédictions, contre-lecture, bilan). Commits : `10014d2` (le module `stationary_wind` non branché, l'instrument `vent`, `scripts/vlo/`, mesures de la Terre et témoin : observation seule), `35ff056` (branché dans la grille d'humidité, allumé par défaut, l'étalon de SEC sur le vent total, test rouge vu), `95c0961` (l'effacement entre 15° et 5° de latitude), `0b2fd8b` (contre-lecture, bilan), `4da393f` (statut clos). Régime : la Terre, NCEP-NCAR Reanalysis 1, vent σ = 0,995 et pression au niveau de la mer, moyennes mensuelles 1991-2020, moyenne annuelle (`scripts/vlo/terre.py`, `loi.py`) ; le globe de Cairn, VM, seeds 42, 7, 1337, 2024, grille de 0,75°, lissage des terres ±20° de longitude, frottement 1 / jour au centre, bouts L = 10° et r = 1/2 et 2 / jour (`scripts/vlo/bancs.sh`, `out/vlo/`).

**Acquis**
- **Mesuré sur la Terre** : la part du vent qui varie avec la longitude est du même ordre que sa moyenne zonale : σ(v*) = 1,6-1,9 m/s à 20-35°, σ(u*) = 73-81 % de |ū| dans les alizés ; elle est corrélée aux terres (r = −0,35 à −0,49 à 15-35°, signe inverse au Nord à 50-65° : +0,43 à +0,60). La loi **terres → pression → vent** (p* = A(|φ|) · terres*, A = −4,3 à −7,3 hPa à 15-35° et +9 à +11 à 50-70° au Nord ; équilibre de Coriolis, de la pression et d'un frottement linéaire) retrouve v* à 15-35° avec r = 0,41-0,55 (Nord) et σ de 0,57 à 0,80 fois l'observé ; L de 10 à 20° et r de 1/2 à 2 / jour tiennent, **L = 40° ne tient pas au Sud** ; **l'équateur (0-10°) est hors de la loi** (r(u) = −0,54, σ double).
- **En service** (`35ff056`, `95c0961`) : le vent stationnaire du globe (`stationary_wind::StationaryWind`, tiré des terres du globe, la loi de la Terre, ramené à l'unité du modèle par l'unité = la moyenne du vent du modèle (0,715, SEC) / 2,90 m/s) s'ajoute au vent zonal en chaque maille de la grille d'humidité, **multiplié par un poids nul sous 5°, 1 au-dessus de 15°** (décision de l'utilisateur au point de cap : la loi n'est pas mesurée à 0-10°) ; l'étalon de vitesse de SEC (λρ = 1 600 km) compte le vent total (vent total / vent zonal : 1,18-1,25 sur Cairn, 1,27 sur la Terre). Le plan ne le lit pas : au bit près par construction (`WindField::wind` inchangé ; T0 non rejoué, tests de `cairn-worldgen` verts en release, 43 + 6).
- **Effet** (4 seeds, centre) : la cohérence d'orientation des contours de h baisse de 0,004 à 0,109 (témoin 0,537 / 0,366 / 0,619 / 0,624 → 0,428 / 0,362 / 0,565 / 0,551) ; **les traînées obliques et droites de l'humidité ont disparu des cartes des 4 seeds** (jugé par l'utilisateur) ; les terres sèchent un peu : p moyen 0,471 / 0,730 / 0,702 / 0,594 → 0,411 / 0,630 / 0,632 / 0,524, part sous p = 0,25 : 0,307 / 0,039 / 0,013 / 0,173 → 0,384 / 0,094 / 0,064 / 0,198 ; côte est − côte ouest à 25-40° de −0,01 à −0,14 à +0,02 à +0,06 (avant l'effacement) ; coût de la grille inchangé à ±20 % (V5).
- **L'équateur** : sans l'effacement, le vent stationnaire vidait les terres de 0-10° (part sous 0,25 : 0,02-0,09 → 0,54-0,70 sur trois seeds), la loi y faisant descendre le vent la pente de pression ; l'étalon seul compte peu (0,04 à 0,08 de terres). L'effacement rend la moitié à quatre cinquièmes de ce qui avait été pris.
- **Test** `le_vent_ajoute_porte_l_air_de_la_mer` : rouge vu en neutralisant l'ajout (h = 0, attendu 0,67), vert rétabli ; tests de `stationary_wind` (`le_vent_stationnaire_s_efface_a_l_equateur` compris).

**Réfutations** (`VLO.md`)
- **V1** (baisse de la cohérence d'au moins 0,10) : 0,04 à 0,09 au centre (0,03 à 0,14 aux bouts) : le sens tient, l'ampleur non. **V2** (les terres subtropicales se mouillent) : le sens est inverse, la part sous 0,25 monte de 0,06 à 0,18 sur les 4 seeds. **V4** (p moyen +0 à +0,10) : il baisse de 0,09 à 0,18 avant l'effacement. **V3** en partie (les côtes ne montent pas de 0,05).
- **W1** (0-10° revenu au témoin à 0,10 près) : réfutée sur la seed 42 (+0,25) ; tient sur les trois autres (+0,00 à +0,14). **W2** (baisse de la cohérence gardée à 0,02 près) : réfutée sur la seed 7 (0,037 → 0,004) ; tient sur les trois autres. W3 tient.
- Retiré des preuves après la contre-lecture : C1 (|r| ≥ 0,5) est vrai par construction, le vent stationnaire de Cairn n'ayant d'autre source que les terres.

**Limites** (`VLO.md`, « Ce que j'ai pu manquer » et contre-lecture)
- **Le frottement est peut-être trop faible** : r/f ≈ 0,16 à 30° (9° entre le vent et les isobares, le réel est de 15 à 45°, à sourcer) ; sur la Terre aucun r de 2 à 8 / jour ne rend l'amplitude partout (contrôle : 1,43-2,50 fois à r = 2, 0,86-2,10 à r = 8) ; à r = 2 les déserts sont moins étendus qu'au centre (42 : 0,350 contre 0,384 ; 2024 : 0,143 contre 0,198).
- La loi vient d'un seul hémisphère et d'une seule Terre ; c'est une moyenne annuelle d'une circulation saisonnière (HUM-2b ne l'a pas remplacée : le vent stationnaire reste annuel, sa loi par mois va à `HUM-2b-2`) ; la **subsidence** (SUB-2, éteinte) lit toujours le vent zonal : la moitié du mécanisme des côtes ouest arides manque (le vent seul ne les assèche pas) ; la cohérence d'orientation voit aussi les côtes et ne prouve pas la disparition des bandes (les cartes, oui) ; la rampe de l'équateur est une décision sur une loi hors de son domaine, non une impossibilité physique.
- **Voisins non rebranchés** : le second compteur de la grille (`humidity_grid::random_walks`), les instruments de `humidite.rs` (netteté, ombres, plaines) et `wind_globe` (la remontée par trajets, éteinte par défaut) lisent le vent zonal seul ; le plan au bit près non rejoué sur la Pi.
- **Au registre** (`CHANTIERS.md`) : **VLO-2** (le frottement sourcé en tête, le second compteur, le placebo, l'étalon fixe, le calme où les vents s'opposent, les hautes latitudes) ; la subsidence lue sur la divergence du vent total, de chaque saison depuis HUM-2b (registre, VLO-2).

## HUM-2b — la saison des vents (clos le 2026-12-18)

Fichier : `chantiers/HUM-2b.md` (cap, mesure de la Terre, mécanisme, prédictions, mesures, validation, ce que j'ai pu manquer, contre-lecture et réponses). Commits : `8c637a0` (ouverture, mesure de la Terre, prédictions), `5e92b5f` (le mécanisme en service, test rouge vu, mesures), `f07a6b0` et `99c7a13` (point de cap : clore, saison allumée), `67481fb` (contre-lecture et réponses ; clos). Régime : la Terre, NCEP-NCAR R1 (vent σ = 0,995) et GPCP v2.3, moyennes mensuelles 1991-2020 (`scripts/hum2b/terre.py`, `out/hum2b/terre.txt`) ; le globe de Cairn, VM, seeds 42, 7, 1337, 2024, réglage en service à `bc10e86` (r = 0,40, λρ = 1 600 km, SUB-1, OMB à 3 tronçons, VLO allumé), instrument `vent bandes` (terres, mailles de 0,75°, |lat| < 70°), n = 3 moments de l'année ; `scripts/hum2b/bancs.sh`, `scripts/hum2b/contre.sh`, `out/hum2b/`.

**Acquis**
- **Mesuré sur la Terre** : les lignes de la circulation suivent le soleil, ensemble vers le nord en été boréal ; l'amplitude de l'harmonique annuelle baisse avec la latitude. Zéro de v̄ (ITCZ) 11,7° (toutes longitudes), 10,5° (mers), 18,4° (terres, bruité) ; centroïde de la pluie 8,6° / 7,2° / 9,1° ; crête subtropicale N 4,5° (mers 3,3°), S 3,8° ; zéro de ū subpolaire N 4,7°, **S 0,5°** (le Sud ne bouge presque pas : confirmé en contre-lecture, semi-annuel 0,4-0,9°).
- **En service** (`5e92b5f`) : `WindField::season_latitude` (une ligne de latitude annuelle φ₀ est à φ₀ + c × s(|φ₀|), s linéaire par morceaux : s_E = 9,5° à l'équateur, s_R = 3,9° à 30°, s_P = 2,6° à 60°, 0 aux pôles, milieux des fourchettes mesurées ; hémisphères symétriques), `east_north_season`, `season_nodes` (quadrature de Gauss-Tchebychev, c_k = cos((2k − 1)π / 2n), **n = 3** par défaut), `WindConfig::season_shift_deg` et `season_nodes`, `HumidityGrid::build_season_with` : l'humidité et la pluie du globe sont la **moyenne des états stationnaires** de 3 moments de l'année (la vapeur vit 9 jours, bien moins qu'une saison). Le vent stationnaire de VLO, l'étalon de SEC et la pluie de base restent annuels. Éteinte (`season_nodes` = 0), la grille est celle de `build_with` au bit près ; le plan est identique au bit près (empreintes `5c48b0f4848b1f56` (42) et `dd70452b806f2614` (7), celles de SUB).
- **Effet** (centre, 4 seeds 42 / 7 / 1337 / 2024) : p moyen des terres de 0-10° 0,408 / 0,501 / 0,690 / 0,482 → 0,436 / 0,540 / 0,721 / 0,502 (+0,020 à +0,039) ; part des terres sous p = 0,25 0,384 / 0,094 / 0,064 / 0,198 → 0,364 / 0,066 / 0,039 / 0,157 (−2,0 / −2,8 / −2,5 / −4,1 points) ; cohérence d'orientation −0,002 à −0,011 ; grille × 2,9-3,0 (26-34 s par monde sur la VM). À l'œil, presque rien ne change sur les cartes ; les bords des déserts proches de l'équateur reculent un peu. Mêmes sens aux deux bouts (bas 7,2 / 3,3 / 0,5 ; haut 11,7 / 4,5 / 4,7) ; au-delà de 20° de latitude, p par bande bouge de 0,01 au plus au bout bas.
- **Quadrature** (`q3-12.txt`, seed 42, bout haut) : n = 3 contre 12, |Δp| p99 0,0117, biomes changés 0,42 % ; n = 6 contre 12, p99 0,0019, 0,07 %. n = 3 gardé ; sur les 4 seeds (contre-lecture), toutes terres p99 0,0056-0,0072 et biomes changés 0,10-0,26 %.
- **Test** `wind::tests::les_calmes_migrent_de_l_amplitude_de_leur_ligne` : rouge vu en neutralisant `season_latitude` (« ligne de 0° : image 9.5° renvoie 9.5° »), vert rétabli. Bibliothèque `cairn-worldgen` 44/44, `tests/globe.rs` 6/6 (release, VM).
- **Décision de l'utilisateur** (point de cap, sur les cartes des 4 seeds) : clore, la saison allumée par défaut malgré l'effet faible et le coût × 3 ; les moussons au registre (`HUM-2b-2`) ; ensuite J2-b2 (`CONTEXTE.md`).

**Réfutations** (`HUM-2b.md`)
- **H5 réfutée en partie** : R²lat(p) monte sur 42 et 1337, baisse sur 7 et 2024 (2 seeds sur 4, il en fallait 3) ; la cohérence baisse sur les 4 seeds de 0,002 à 0,011. La saison n'aplatit pas la structure en latitude ; elle retire de l'eau aux contrastes locaux autant qu'aux contrastes entre bandes. Après la contre-lecture, sans sauvetage (« H5 n'a pas de sens à tenir » retiré).
- **Contre-lecture, point 3 : l'hypothèse « l'effet faible vient de VLO » ne tient pas** : VLO éteint, la saison donne +0,016 / +0,018 / +0,020 / +0,005 à 0-10° (avec VLO : +0,028 / +0,039 / +0,031 / +0,020), déserts −1,7 / −1,3 / −0,5 / −2,0 points : l'effet est plus faible sans le vent stationnaire ; la migration du seul vent zonal est faible sur ce globe.
- Tenues : Q1, H1, H2, H3 (fourchette large, dans le bas), H4 (en grandeur, avec un sens net : moins de déserts ; au bout haut la seed 2024 perd 5,8 points), H6, H7 pour H3.

**Limites** (`HUM-2b.md`, « Ce que j'ai pu manquer » et contre-lecture)
- **L'effet est faible** : les grands contrastes saisonniers des terres de la Terre, les moussons (l'air de mer tiré vers les terres chaudes), restent la moyenne annuelle de VLO.
- **L'entrée mêle mécanisme et résultat** (contre-lecture, point 1) : le bas de la fourchette de s_E (7,2°) est le centroïde de la pluie, une sortie du modèle (règle 10) ; le zéro de v̄ toutes longitudes (11,7°) contient la mousson des terres. L'entrée propre est le zéro de v̄ sur les mers seules, 10,5° (le centre en service, 9,5°, est 1° dessous) ; le centroïde de la pluie doit servir de second compteur. Non refait ici.
- **s_P et la symétrie** : 2,6° est le milieu de deux régimes (Sud 0,5, Nord 4,7) ; l'amplitude devrait naître de la part de terres de chaque hémisphère.
- **L'air qui traverse l'équateur** garde ses alizés (vers l'ouest) ; sur la Terre, ū de +0,2 à +1,2 m/s à 5-10° N en juillet-août : écart de l'ordre de 1 m/s près du calme, non traité.
- **p annuel cache la saison sèche** (savane et forêt de même pluie annuelle : PLU) ; les grilles des saisons ne sont pas gardées (≈ 0,9 Mo chacune, à décider avec PLU).
- **L'étalon et la divergence** (point 5, latent) : la magnitude moyenne du vent de chaque saison n'est pas mesurée ; la subsidence (éteinte) lit la divergence du vent annuel à la latitude image sans le facteur dφ₀/dφ.
- **La quadrature** : n = 3 tient sur 4 seeds, de justesse près de l'équateur (|lat| < 15° : p99 0,0087-0,0099, biomes changés 0 / 0,61 / 0 / 0,41 % sur 7 / 1337 / 2024 et 0,92 % sur 42, au-dessus du seuil de 0,5 % écrit pour toutes les terres) ; **le coût × 3** pèse sur le défilé des seeds et sur le client WASM (J2-e).
- **Au registre** (`CHANTIERS.md`) : **HUM-2b-2** (les moussons, la loi de VLO par mois ; en tête l'entrée de la migration tirée des mers seules, 10,5°, et le centroïde de la pluie comme second compteur ; l'amplitude tirée de la part de terres de chaque hémisphère ; n = 6 à remesurer ; les grilles des saisons gardées pour PLU) ; la subsidence relue sur la divergence du vent de chaque saison.

## J2-b2 — les taches de forêt et l'écotone (clos le 2026-12-18)

Fichier : `chantiers/J2-b2.md`. Commits : `462f1b8` (ouverture, témoin), `8c93227` (pentes du globe), `9f555c6` (suspendu pour REL), `c012c45` (mode `exposition`, `scripts/j2b2/exposition.py`), `1108b25` (mode `ligne`), `2a015e0` (mesure du sable, `scripts/j2b2/sol.py`) ; clos le 2026-12-18 par décision de l'utilisateur (« clore, fondu par la vie »). **Aucun code de simulation ni du générateur** : des instruments et des mesures. Régime : globe entier, R = 305,6 km, 4 seeds (42, 7, 1337, 2024), VM ; Terre = Copernicus GLO-90 (149 fenêtres de 46 km, graine 1) et SoilGrids 2.0 (250 m, 148 tuiles de 1°).

**Acquis**
- **Témoin** (`globe_taches`, code à `f8ca41a`, grille 6 × 480 × 480, 175 s) : forêt vue d'un point 3 620-6 257 km² (plus grande tache 6 138-9 170 km²), dans l'ordre de grandeur de la Terre ramenée (≈ 13 000 km² pour l'Amazonie, ordre de grandeur non sourcé) : **critère 3 du jalon J2 tenu pour les grands blocs** ; taches d'une cellule 21-42 %. La transition forêt-milieu ouvert est de **largeur nulle par construction** (une marche de `Biome::classify`), contre un rapport de pluies de 2,5-3 et 2-21 km au rayon de Cairn sur la Terre (`SOURCES.md`, J2-b2).
- **Pentes** (`globe_taches pentes`, code à `462f1b8`, avant REL) : médiane 0,82-0,94° en plaine, aucune pente au-dessus de 5° ; ce qui a ouvert `REL` (le relief de `cff31d7` sert ensuite).
- **Taches d'exposition** (globe `c012c45`, relief de `cff31d7`, 4 seeds × 40 fenêtres contre 149 fenêtres de la Terre) : rapport globe / Terre de l'aire vue d'un point des ubacs 1,33 (180 m, 2°), 0,88 (180 m, 5°), 0,73 (900 m, 2°), 0,58 (900 m, 5°) ; part des ubacs à −18 / +11 % de la Terre ; **mais sans réseau de drainage** (aperçu `scripts/j2b2/apercu.py` : bulles contre vallées ramifiées et crêtes).
- **Rayonnement des versants** (`scripts/j2b2/rayonnement.py`, borne haute, sans diffus ni ombres) : rapport ubac / adret 0,87-0,55 à 45° pour 5-20° de pente sur l'année ; en saison de croissance l'exposition équivaut à un rapport de pluies de ≈ 1,03 à 1,25, contre 2,5-3 pour la forêt-steppe.
- **Ligne de la forêt** (`globe_taches ligne`, `1108b25`, 151 s) : la pluie du globe varie d'un facteur e en **12,2-14,3 km** (tempéré, médiane) et **14,0-16,3 km** (chaud) ; d'où, pour l'exposition, Δ ln p ≈ 3 % (10 % au plus) → fondu ≈ 0,4 à 1,3 km, dans les reliefs seulement.
- **Sol** (SoilGrids, `scripts/j2b2/sol.py`) : écart type du sable 3,8 points (forêt-steppe 4,7), longueur de corrélation à ½ 8,9 km, terres sableuses 4,5 % (0-5 cm) et 2,1 % (60-100 cm) ; en pluie équivalente (Sala et al. 1988), grain fin ± 0,5-0,9 % (fondu 0,1-0,3 km), nappes de sable contre lœss 6-10 % en îles de 400-3 000 km² sur la Terre.
- **Décision** : la transition reste **nette** sur la carte du générateur (< 1,5 km de fondu au mieux) ; la mosaïque réelle de 2-21 km vient, d'après Erdős et al. 2022, du feu, des herbivores et des années sèches, donc de la végétation simulée, jugée ensuite sur la largeur en km de la mosaïque avec ces chiffres comme témoin.

**Réfuté** (prédictions écrites avant)
- Taches d'exposition : part des ubacs de la Terre 17,8 % (prédit 20-40 %) ; rapport 0,5-2 tenu sur toutes les terres mais réfuté dans deux groupes de rugosité à 180 m et 2° (lisses 2,31, moyennes 2,74) ; « plus haute dans les plaines du globe » réfutée (2,6 % des deux côtés).
- Longueur de la pluie sur la ligne : prédite 32-200 km (contradicteur), mesurée ≈ 13 km.
- Sol : écart type du sable 3,8 points (prédit 5-15) ; terres sableuses 2,1 % à 60-100 cm (prédit 3-10 %) ; aire vue d'un point 6 500 km² (prédit 10-500, mers de sable des déserts) ; Naurzum sans tache sableuse dans SoilGrids. L'affirmation faite à l'utilisateur (« un sable retient 2 à 3 fois moins d'eau ») corrigée : en pluie équivalente, ± 5-20 %, non × 2,5-3.
- Trois points de cap (continuer avec l'exposition puis le sol ; continuer avec la mesure du sol ; clore).

**Limites** : fenêtre de 46 km (14-42 % de l'aire des taches touche le bord : rapports tirés vers 1) ; Copernicus est un modèle de surface ; SoilGrids lisse les petites échelles ; l'élasticité de Sala est celle de l'herbe, non de la forêt (l'eau profonde, sens inverse, non sourcée) ; le référent × 2,5-3 couvrait toute l'Eurasie ; exposition et sol à remesurer après `REL-c`.

**Au registre** (`CHANTIERS.md`) : `EXP` (l'exposition ; l'écotone forêt-toundra, température des ubacs), `SOL` (les îles de sable), `MER` (les vallées et crêtes de l'érosion, avec l'hydrologie).

## REL — le relief du globe (clos le 2026-12-18)

Fichier : `chantiers/REL.md` (pentes et rugosité de la Terre, plan, prédictions, mesures, contre-lecture, clôture). Commits : `150cb1d` (REL-a), `226ef9c` et `05ce007` (REL-a2), `362fffc` et `cff31d7` (REL-b), contre-lecture `d1d153a`, clos `36bf0df`. Régime : globe entier, 4 seeds (42, 7, 1337, 2024), VM ; Terre = Copernicus GLO-90 (150 tuiles de 1°, `scripts/rel/terre.py`) et ETOPO 2022 1′ (`scripts/rel/rugosite_carte.py`).

**En service** (`150cb1d`, `05ce007`, `cff31d7` ; globe seul, plan au bit près, empreintes `5c48b0f4848b1f56` et `dd70452b806f2614`) : `GLOBE_RELIEF_AMPLITUDES` (spectre de 12 octaves, de 150 km à 73 m, ajusté sur le variogramme de la Terre) et `GLOBE_RELIEF_ZONES` (amplitude log-normale, σ 1,16, corrélation ≈ 28 km, décision de l'utilisateur : zones à l'échelle du globe).

**Acquis** (code de `cff31d7`)
- Témoin (`462f1b8`) : pente médiane à 900 m 0,91-1,05° (Terre 1,11°), part > 5° 0 % (Terre 20,5 %), aucune queue ; rugosité γ 3 à 8 fois trop faible sous 30 km, dispersion entre fenêtres × 2 contre × 22 sur la Terre.
- Après REL-b : γ 93 m / 928 m / 10 km / 30 km = 10,5-14 / 58-76 / 169-205 / 310-372 m (Terre 13,1 / 77 / 236 / 350). Pente à 90 m : médiane 2,0-2,5° (2,19°), part > 5° 23-30 % (32,8 %), p99 33-42° (38,9°). À 900 m : part > 5° 12,8-18,1 % (20,5 %), p90 6,0-8,1° (10,8°), montagnes médiane 2,8-3,7° (3,45°).
- Terres inchangées (± 0,4 point), écrêtées ≤ 0,008 % ; `globe_taches` 153 s (témoin 175 s).
- Tests rouges vus : `le_relief_du_globe_garde_du_detail_sous_le_kilometre` (0,105 avant, seuil 0,2) et `la_rugosite_du_globe_varie_comme_sur_la_terre` (p90 / p10 4,5 avant, seuil 10 ; Terre 24-28).

**Réfuté** (prédictions écrites avant)
- REL-a (spectre 2^(−H) par octave) : 8 prédictions réfutées ; une octave n'est pas une échelle de lag, γ à 10-30 km tenu par la continentalité (γ_c 287-300 m à 30 km). REL-a2 : γ de la Terre rendu, mais pentes 4 fois trop fortes partout (médiane 3,5-4,75° à 900 m) : le γ est une moyenne des carrés, le contraste manquait.
- REL-b : médiane à 900 m 1,47-1,70° (prédit 0,6-1,4°), plaines 1,21-1,30° (Terre 0,58°), forêt + 4,2 à + 5,8 points (prédit ± 4).

**Limites et débat** (contre-lecture, `REL.md`)
- Les plaines trop rugueuses viennent de la continentalité (médiane 0,80-0,86° à 900 m seule), pas du lien rugosité-altitude : l'échelle verticale du globe, question de vision (`REL-c`).
- E[A²] = 0,69 / 0,86 / 0,91 / 0,85, d'où γ − 16 à − 20 % à 3-10 km. La validation n'est pas indépendante de l'ajustement : seules la médiane, les plaines et la forêt le sont, et elles sont réfutées. La forêt croît avec A (pluie orographique des zones rugueuses), non corrigé.
- Accord à 90 m : canopée de Copernicus et plaines trop rugueuses se compensent peut-être. Zones isotropes (l'orientation des crêtes pour J2-b2 non mesurée).

**Révélé** : les zones rugueuses creusent sous la mer, à l'intérieur des terres : 376-680 « mers intérieures » par seed (6 à 16 de plus de 10 km²), 0,5-2,7 % des terres, témoin 0 à 4 (`globe_taches mers`). Au registre avec les lacs.

## REL-c — l'échelle verticale du globe (clos le 2026-12-18)

Fichier : `chantiers/REL-c.md` (sondes, plans, pré-mortems, mesures, contre-lecture, clôture). Commits : `7fdd37e` (ouverture, sonde 1), `d6c5ba9` (étape 1), `a1cf9ef` (étape 1b, les plateaux), `3074269` (tests), `9cca1c2` (voisin : côte et océan), contre-lecture `7daf9cc`, clos `d959abf`. Régime : globe entier, R = 305,6 km, 4 seeds (42, 7, 1337, 2024), VM, grille 6 × 480 × 480 (cellule ≈ 1 km) ; témoin REL (`cff31d7`, `out/rel/b/`) ; Terre = ETOPO 2022 1′ (`scripts/relc/plateaux_terre.py`, `scripts/relc/cote_terre.py`, cellules de 1° de `out/rel/carte_cellules.csv`). Quatre points de cap, décisions de l'utilisateur (`CONTEXTE.md`, `chantiers/REL-c.md`, « Cap »).

**En service** (`d6c5ba9`, `a1cf9ef`, `9cca1c2` ; globe seul, plan au bit près, empreintes `5c48b0f4848b1f56` et `dd70452b806f2614`) :
- `GLOBE_VERTICAL` : k = R / R_Terre = 0,048 sur la marche continent-mer, les octaves de 150 et 75 km du relief et la mer ; le massif porté par un niveau de base q = 0,366 (− quantile 0,1 % du relief fin sur les terres : 0,364-0,368 sur 4 seeds, `out/relc/sonde2.csv`), rampe de 2 km ;
- `Plateau` : la hauteur des terres lisses de la Terre (20 à 1 185 m, p1 à p99), corrélation 45 km (930 km ramenés), rampe 12 km depuis la côte ; la distance à la côte par c / |∇c| ; `Fbm::split_at` ;
- voisin : `WorldGen::biome_elevation` reporte la profondeur de la mer à la Terre (÷ k) avant `Biome::classify` ;
- instruments `globe_taches verticale`, `niveau`, `plateaux` ; scripts `scripts/relc/`.

**Acquis** (4 seeds, `a1cf9ef`, bout ramené, `out/relc/e1b_ramene/`)
- La côte reste celle des continents : terres ± 0,7 point du témoin (étape 1 : 41,0 / 24,4 / 22,0 / 28,3 % du globe contre 40,5 / 24,1 / 21,6 / 28,0), mers intérieures 0,06-1,65 % des terres.
- Des hauteurs de la Terre : altitude p50 / p90 / p99 = 288-387 / 747-1 107 / 1 541-2 267 m (Terre intérieure 455 / 1 610 / 4 820), collines (300-1 000 m) 39-49 % des terres (Terre 43 %), montagnes 5-12 % (24 %) ; mer à 33-39 m de profondeur médiane à l'étape 1 (témoin 696-813 m) ; forêt − 4 à 0 point (− 2,4 / − 1,4 / − 3,7 / + 0,2).
- Étape 1 (`d6c5ba9`) : plaines (< 300 m) à 0,36-0,69° de pente médiane à 900 m (Terre 0,58°), mais terres basses et plates, massifs rares et raides (altitude p50 37-79 m, collines 7-13 %, montagnes 1-3 %).
- Voisin (`9cca1c2`) : côte et océan redeviennent ceux d'avant REL-c ; test `la_mer_du_globe_garde_ses_oceans` rouge vu (part d'océan dans la mer 0,00 sans le report, > 0,5 avec).
- Test `les_terres_du_globe_ont_des_hauteurs_de_la_terre` (seed 42, médiane des terres 200-700 m) rouge vu : 115 m avec P neutralisé, passe avec.
- Coût : `globe_taches` 148 s (ramené) et 157 s (réel) contre 153 s à REL (la prédiction de + 10 à 30 % réfutée : la grille d'humidité domine).

**Prix accepté** (décision de l'utilisateur, quatrième point de cap : les hauteurs priment) : le relief 2 à 3 fois trop raide (plaines 1,50-1,61° à 900 m contre 0,58°, toutes terres 2,5-3,1° contre 1,11°, collines 4,0-4,4° contre 1,07°) ; γ à 10-30 km + 30 à + 55 % (313-371 / 452-543 m contre 236 / 350) ; dispersion de la rugosité p90 / p10 9,3 (Terre 24-28) ; deux tests de REL marqués `ignore` (`les_plaines_du_globe_ont_la_pente_de_la_terre`, `la_rugosite_du_globe_varie_comme_sur_la_terre`), faux par construction.

**Réfuté** (prédictions écrites avant ; 6 réfutées à l'étape 1, 6 à l'étape 1b)
- Sonde 1 : ramener la seule continentalité (k = 0,048) laisse le relief tracer la côte (7 414-8 140 terres, mers intérieures 8-16 % des terres, `out/relc/sonde1.csv`).
- Étape 1 : mers intérieures < 1 % (1,75 % sur 42), altitude p50 / p90 / p99 hors fourchette (37-79 / 231-424 / 995-1 835 m) ; la loi de la Terre (altitude ≈ 30 m × γ^0,58) réfutée en forme : le massif suit l'amplitude du relief linéairement, sans dispersion, sans hauts plateaux lisses.
- Étape 1b : plaines 0,5-1,0° réfutée au bout ramené (1,50-1,61°) et au bout réel (0,98-1,19°, fausse au-dessus de 1,0°) ; collines 1-4° de peu (4,0-4,4°) ; γ ± 30 % réfutée à 10-30 km ; corrélation de P à 43 km 0,22 sur 1337 (cible 0,37) ; taïga et toundra + 1 à + 5 points (+ 0 à + 1). Au bout réel, la rampe de 250 km ne se remplit sur aucune terre (0,1-0,7 %) : P n'est qu'un tirage par seed.
- Sur la Terre, le relief ne s'atténue pas près des côtes (γ 121 m sur la côte, 33-64 m à l'intérieur, `out/relc/cote_terre.txt`) : la recommandation du point de cap d'ouverture était fausse sur ce point.
- **Lecture, corrigée par la contre-lecture** : toute hauteur réelle posée sur une longueur ramenée raidit les pentes d'un facteur ≈ 21 ; « plaines à la pente de la Terre et hauteurs réelles s'excluent » n'est démontré que pour une forme de bruit (gain 2^(−1/2), 7 octaves, pour P et pour A) ; octaves tronquées ou plateaux en marches non mesurés (`PLT`) : mesurés dans PLT, voir sa section.

**Limites** : 4 seeds au rayon de Cairn (k et les rampes en km absolus ne suivent pas un autre rayon) ; `coast_distance_km` mesure la distance au contour c = 0, non à la côte vraie ; biais de sélection des plaines < 300 m (P soulève les terres lisses) ; corrélation de rang altitude-rugosité, P aux bornes p1 et p99 (≈ 2 % des plateaux pleins plats à 20 et 1 185 m), plateaux plafonnés à 1 185 m (Tibet, Altiplano exclus du tercile lisse) ; σ = 1,16 de REL-b tiré sans P, q mesuré sur le spectre de REL ; `biome_elevation` divise aussi par k les mares des terres (0,06-1,65 % des terres classées océan) ; voisins du climat (déserts de SEC, pluie de relief d'OMB, températures) lus seulement par la forêt et quelques biomes.

**Révélé** : savane + 3 à + 8 points à l'étape 1 (plaines plus chaudes de ≈ 2-3 °C) ; la mer ramenée entière tombe sous le seuil côte / océan de `Biome::classify` (voisin corrigé par `biome_elevation`) ; `Biome::classify` est appelée sur l'élévation brute par `crates/sim/src/chunk.rs` et le client (plan seulement aujourd'hui, à reprendre à J2-d).

**Au registre** (`CHANTIERS.md`, décision de l'utilisateur, 2026-12-18 ; `PLT` mesuré et clos le 2026-12-19, voir sa section) : `PLT` (la forme des plateaux, pente de P seul et du massif seul, pente des plaines où m_P = 1, distance vraie à la côte), `REL-c2` (spectre, E[A²], σ et q réajustés avec P ; corrélation de rang altitude-rugosité ; un test qui fige le prix) ; à J2-d : `Biome::classify` dans `chunk.rs` et le client, les mares classées océan, le coût par appel d'`elevation_at`.

## PLT — la forme des plateaux (clos le 2026-12-19)

Fichier : `chantiers/PLT.md` (décomposition, deux formes, verdict, mise en service, contre-lecture, clôture). Commits : `0aa2366b` (instrument, étape 0, et forme posée par l'environnement), `b575b262` (étape 1), `ea3bc25f` (les marches, mesurées puis retirées), `5b9cbdaa` (mise en service), contre-lecture `1fadf95c`, clôture du fichier `359ae076`. Régime : globe entier, R = 305,6 km, 4 seeds (42, 7, 1337, 2024), VM, pente médiane à 900 m (différences centrées sur la grille 6 × 400 × 400 ; distance à la côte sur 6 × 480 × 480, ≈ 1 km), plaines < 300 m ; témoin REL-c (`out/relc/e1b_ramene/`) ; Terre = ETOPO (REL). Trois points de cap, décisions de l'utilisateur (`CONTEXTE.md`, `chantiers/PLT.md`, « Cap »).

**En service** (`5b9cbdaa` ; globe seul, plan au bit près, empreintes `5c48b0f4848b1f56` et `dd70452b806f2614`) :
- `GLOBE_VERTICAL.plateau` à 4 octaves (écart type 0,1479) et `GLOBE_RELIEF_ZONES` à 4 octaves (0,1498), au lieu de 7 ;
- test `les_plaines_du_globe_n_ont_pas_la_pente_des_octaves_fines` (seed 42, médiane des plaines < 1,2°) rouge vu à 1,61°, 1,02° après ; `la_rugosite_du_globe_varie_comme_sur_la_terre` réactivé (p90 / p10 = 13,3, seuil 10, rouge à 9,3 avant) ;
- instruments : `vertical_terms`, `globe_taches composantes` (pente de chaque terme, distance vraie à la côte), `globe_taches bruit … <bloc_km>`, `examples/commun/forme.rs`.

**Acquis** (4 seeds, `out/plt/service/`)
- Pente à 900 m, REL-c → PLT (Terre) : plaines 1,50-1,61° → 1,02-1,07° (0,58°) ; collines 4,03-4,36° → 2,29-2,63° (1,07°) ; montagnes 6,73-14,23° → 3,42-9,79° (3,45°) ; toutes terres 2,54-3,10° → 1,60-1,87° (1,11°) ; à 90 m 3,15-3,94° → 2,18-2,70° (2,19°). Hypsométrie inchangée (p50 / p90 / p99 = 286-387 / 746-1 102 / 1 518-2 261 m), terres, côtes et mers intérieures inchangées.
- Forêt − 1,3 à − 2,6 points (témoin 30,9 / 59,0 / 61,3 / 48,5 %, en service 29,6 / 56,6 / 58,7 / 46,3 %) ; relue par la contre-lecture : forêt tropicale − 1,0 à − 2,1, savane + 1,6 à + 2,1, déserts − 0,1 à − 0,5 (la forêt cède à la savane ; pluie de relief d'OMB probable, non mesurée).
- γ à 3 / 10 / 30 km (m) : REL-c 180-227 / 313-371 / 452-543, PLT 137-176 / 288-343 / 443-532 (Terre 147 / 236 / 350) ; à 30 km γ ne bouge presque pas (− 1 à − 2 %).
- Décomposition (étape 0, `a3570a70` + instrument ; plaines de REL-c, 1,50-1,61°) : plateau seul 0,79-0,87°, massif 0,56-0,67°, relief fin 0,47-0,59°, continentalité 0,04-0,05° ; aucun retrait seul sous 0,7° : pas de coupable unique ; le relief fin seul donne déjà la pente des plaines de la Terre. Second compteur (somme des termes contre `elevation`) tenu à 2 × 10⁻¹⁶.
- Distance vraie à la côte / c / |∇c| : médiane 1,05-1,13 ; 1,82-1,96 à moins de 2 km, ≈ 1,2 plus loin : d est ≈ 2 fois trop courte au bord.
- Étape 1 (`0aa2366b`, `b575b262` ; tronquer P et A) : plaines P4 A4 1,02-1,07°, P5 A5 1,14-1,19°, P4 seul 1,18-1,24°, A4 seul 1,36-1,43° ; il faut tronquer les deux.
- Coût : `globe_taches` 151 s.

**Verdict sur « s'excluent »** (corrigé par la contre-lecture) : à moitié vrai, et pas pour une seule raison. ≈ 0,5° tenait aux octaves fines de P et de A et se retire sans rien perdre des hauteurs. Le reste (≈ 0,45° au-dessus de la Terre) : à la côte (rampe, 42-62 % des plaines) la montée du plateau, une hauteur de la Terre sur une longueur ramenée (sans T_P, 0,47-0,57°), donc réelle ; à l'intérieur (m_P = 1, 0,91-0,96°) un double comptage de la variance aux échelles de quelques km avec le relief fin (T_r seul 0,60-0,70°), à traiter dans `REL-c2`.

**Choix de Claude, à renverser, non sourcé** (`CONTEXTE.md`) : 4 octaves plutôt que 5 (P5 A5 passe aussi le seuil du test, 1,2°) ; le plus proche de la Terre sur la pente de toutes les classes ; la corrélation de P en blocs de 5,3 km (`out/plt/bruit_blocs_P{4,5,7}.txt`, P4 / P5 / P7 / Terre : 0,962 / 0,946 / 0,942 / ≈ 0,91 à 5,3 km ; 0,873 / 0,852 / 0,847 / ≈ 0,815 à 10,7 km) ne fonde pas les 4 octaves (elle pencherait vers 7) ; « sans source » ne vaut que sous ≈ 5 km. L'argument de mécanisme désignerait plutôt 3 octaves, non mesuré.

**Réfuté** (prédictions écrites avant)
- Étape 0 : distance vraie / d médiane 1,05 et 1,08 sous 1,1 sur 2 seeds ; à moins de 2 km 1,8-2,0 au-dessus de 1,6.
- Étape 1 : P4 A4 plaines 0,6-0,85° (1,02-1,07°) ; T_P 0,15-0,35° (0,40-0,49°) ; P5 A5 plaines (1,14-1,19°, au-dessus de 1,1) ; corrélation de P à 43 km sur 1337 (0,24) et à 10 km de peu.
- Étape 2, plateaux en marches (Δ 100 m, w 0,2 et Δ 250 m, w 0,1 ; `Plateau::terrace`, retiré à `ea3bc25f`) : plaines 1,04-1,11° et 1,02-1,15° (au-dessus de 1,0°), moyenne + 6 à + 8 % et + 15 à + 24 % (p90 en hausse) ; les marches déplacent la pente sans la baisser (intérieur 0,72-1,00° pour M250, rampe 1,20-1,27°, les deux se compensent).
- Mise en service : γ à 3 km sous 150 m sur 7 et 2024 (137-143, à la valeur de la Terre) ; γ à 10 et 30 km au-dessus des prédictions sur 42.

**Limites** : 4 seeds au rayon de Cairn (rampes en km absolus) ; le nombre d'octaves est un choix entre deux bouts (3 non mesuré) ; la rampe du massif (2 km) et d inchangées (les plaines de la rampe, 1,14-1,18°, restent plus raides que l'intérieur) ; le climat n'est lu que par la forêt et les cartes de biomes (pluie de relief non mesurée) ; le test ne garde que le retour aux octaves fines (1,61°), pas le choix entre 4 et 5 octaves ; `les_plaines_du_globe_ont_la_pente_de_la_terre` reste ignoré (1,02° contre seuil 1,0).

**Au registre** : `REL-c2` reçoit de PLT le spectre du relief fin réajusté avec P et q (double comptage à l'intérieur ; décidera de la coupure), les collines à 2,1-2,5 fois la Terre, γ à 10-30 km + 22 à + 52 %, la dispersion de la rugosité (13,3 contre 24-28), les voisins du climat (pluie de relief, forêt qui cède à la savane).

## REL-c2 — le spectre du relief fin avec plateaux et massif (clos le 2026-12-19, sans code du générateur)

Fichier : `chantiers/REL-c2.md` (témoin décomposé, étapes 1 et 2, débat, clôture). Commits : `f4dec5c4` (ouverture, instrument, témoin, ajustement), `87988592` (étape 2, σ des zones par l'environnement), `9b9621d7` (étape 2 mesurée), `60f11c6d` (contre-lecture, clôture). Régime : globe entier, R = 305,6 km, 4 seeds (42, 7, 1337, 2024), VM, γ sur les paires de terre (réseau de 2 km), pentes à 900 m ; témoin PLT en service (`5b9cbdaa`, `out/plt/service/`) ; Terre = Copernicus et ETOPO. Trois points de cap, décisions de l'utilisateur (`CONTEXTE.md`). Le relief en service reste celui de PLT.

**Livré** : `globe_taches spectre` et `rang`, `RELC2_AMPS` / `RELC2_Q` / `RELC2_SIGMA` (`examples/commun/forme.rs`), `scripts/relc2/spectre.py` ; générateur inchangé.

**Acquis** (4 seeds)
- Le massif q Q est le plus gros terme du variogramme à 10-30 km (203-316 m à 10 km, 315-494 m à 30 km) ; B (plateau, continentalité) en porte 40-60 % du γ² de la Terre. Modèle additif à 8 % près hors écrêtage ; l'écrêtage à 4 000 m retire un tiers du γ² de la seed 42.
- Corrélation de rang altitude-rugosité 0,61-0,70 (Terre 0,58) ; dispersion de la rugosité 10,4-12,5 (Terre 24-28).

**Réfuté et appris**
- Le spectre réajusté (λ = 0,3, q = 0,224) rend le variogramme de la Terre (10 km 245 m, 30 km 379 m contre 236 et 350) mais raidit les plaines intérieures (1,01-1,04° contre 0,91-0,96°) et baisse les hauteurs (p90 − 14 à − 17 %) : le variogramme mis en commun ne dit rien des plaines.
- Monter σ (1,45 et 1,75) baisse la rugosité partout sans la disperser (p90 / p10 10-14 aux trois σ) ; à σ = 1,75 les plaines intérieures atteignent 0,58-0,62° mais 90 m tombe à 1,12-1,17° (Terre 2,19°).
- Ce qui fait la dispersion des fenêtres ne suit pas A et n'est pas identifié (verdict corrigé par la contre-lecture).

**Limites** : 4 seeds au rayon de Cairn ; le plancher des fenêtres lisses est déduit, non mesuré ; la dispersion n'est pas comparée dans la même géométrie que la Terre (lag / fenêtre 1/12 contre 1/5,7) ; l'ajustement pèse la seed 42 (sans elle q + 21 %) ; les deux réglages ne sont pas combinés ; aucune carte regardée.

**Au registre** (`REL-c3`) : la rugosité par terme dans les fenêtres (p10, p50, p90) et la part côtière ; E[A²] normalisé sur le bruit réel ; P (amplitude, coupure) dans l'espace ajusté ; la dispersion de Copernicus dans la géométrie du globe ; l'écrêtage à 4 000 m. La coupure à 4 octaves reste un choix de Claude non tranché.

## J2-c1 — la température moyenne du globe par latitude (clos le 2026-12-20)

Fichier : `chantiers/J2-c1.md` (loi retenue, prédictions, mesures, débat) ; étape : `chantiers/J2-c.md`. Commits : `b50906b5` (ouverture de J2-c, lecture contre la Terre), `60c12c90` (la loi en service), `b3c6f97a` (point de cap), `9ac11f21` (table corrigée après la contre-lecture). Régime : globe entier, R = 305,6 km, 4 seeds (42, 7, 1337, 2024), `globe_climat` à M = 160, VM ; témoin `ae7b8a33` ; Terre = NCEP-NCAR R1, air à sigma 0,995, 1991-2020, ramenée au niveau de la mer à 6,5 °C/km (`scripts/j2c/terre.py`). Un point de cap (décision de l'utilisateur, `CONTEXTE.md`, 2026-12-20) : en service, clore.

**Livré** : `EARTH_SEA_LEVEL_C` (18 bandes de 5°, bandes vraies, moyenne des deux hémisphères sous 60°, Nord seul sans le Groenland au-delà) et `zonal_from_table` (interpolation linéaire entre les centres des bandes) dans `temperature.rs` ; `TemperatureConfig::zonal_table` posée par `WorldGen::globe` ; le plan garde la parabole 30 − 55 λ² (témoin de T0) ; l'exemple `globe_climat` ; `scripts/j2c/terre.py` ; le test `la_temperature_du_globe_suit_celle_de_la_terre`.

**Acquis** (4 seeds)
- **P1 tient** : température au niveau de la mer, moyenne des 4 seeds moins la table, de 0,00 à + 0,19 °C en valeur absolue de 0° à 80°, 0,38 et 0,45 °C à 80-90° ; par seed, 0,35 °C au plus de 0° à 75° (`out/j2c/variante_b.csv`).
- **P5 tient** : empreinte du plan identique avant et après sur les 4 seeds, parts des terres par bande identiques, la pluie ne lit pas la température.
- Parts des terres, variante moins témoin (table corrigée) : biomes chauds − 8,1 à − 10,7 points (forêt tropicale − 3,5 à − 5,4, savane − 2,3 à − 4,2, désert chaud − 0,4 à − 3,7) ; tempérés et désert froid + 0,3 à + 4,3 ; taïga + 2,2 à + 3,0 ; toundra + 3,1 à + 4,5 ; glacier + 0,3 à + 1,0. P2 et P4 tiennent.
- Test rouge vu avant le code : 29,80 °C à 2,5° (Terre 26,52), vert après ; les 50 tests du générateur verts (1 ignoré, d'avant).

**Réfuté et appris**
- **P3 en partie réfutée** : taïga tient (+ 2,2 à + 3,0 contre + 1 à + 7) ; toundra réfutée de peu sur 2 seeds (+ 4,4 et + 4,5 contre 0 à + 4) ; glacier réfuté sur les 4 (+ 0,3 à + 1,0 contre − 2 à 0). Lecture, non mesurée : la prédiction ne lisait que les latitudes des seuils au niveau de la mer, or les terres hautes de 65-75° passent plus tôt sous − 4 et − 12 °C ; à ventiler par altitude si cela compte.
- Une première table (avant contre-lecture, `out/j2c/variante.csv`) était décalée d'un demi-pas vers le pôle : la loi baisse de 0,7 à 1,2 °C de 40° à 80° (42,5° : 13,61 → 12,57). La référence au-delà de 65° était incohérente (cassure venue de la côte antarctique dans la bande 60-65° S ; le Groenland ne change le Nord que de 0,4 °C au plus) : règle changée. Les tables de `J2-c.md` (« Lecture ») gardent le décalage : signalé là.
- La Terre contre l'ancienne parabole : à 2,5°, 30,0 → 26,5 °C ; à 62,5°, 3,5 → − 0,4 °C (table corrigée, `EARTH_SEA_LEVEL_C`).

**Limites** : 4 seeds ; une seule réanalyse (NCEP R1) ; le test vérifie que le globe applique la loi, non que la carte des biomes est juste ; la loi est celle de la bande entière, terre et mer ensemble (la continentalité, + 2 à + 4 °C des terres sous 30°, − 1 à − 2 °C de 50° à 65°, relève de J2-c2) ; le bruit de ± 3 °C à 250 km n'est pas ramené au globe (≈ 47° d'arc) ; l'Antarctique écarté (le pôle suit l'Arctique : − 15,6 °C à 87,5°, − 22,2 au Sud) ; les seuils de `Biome::classify` (19, 4, − 4, − 12 °C) ne sont pas sourcés ; le seuil de 19 °C n'a pas été jugé (la forêt tropicale perd 3,5 à 5,4 points là où la moyenne passe dessous, 35-40°).

**Au registre** : `J2-c2` reçoit, en tête, de décomposer la moyenne de la Terre en mer + continentalité (double compte), de juger le bruit de 250 km et une seconde source ; `BIO` (sourcer les seuils de `Biome::classify` et juger le classifieur seul sur le climat réel de la Terre).

## J2-c2 — la saison du globe selon la continentalité (clos le 2026-12-20)

Fichier : `chantiers/J2-c2.md` (loi retenue, prédictions, mesures, débat) ; étape : `chantiers/J2-c.md`. Commits : `ecfaeb2b` (ouverture, mesure sur la Terre), `05eca4bd`, `bc36424b`, `2ca6ff65`, `02e7ad9b` (points de cap), `e95bfee3` (le champ, part de terres dans un disque), `088c7801` (part de terres en amont du vent, calottes hors de la loi, saison éteinte à l'équateur ; en service), `02e7ad9b` (clos). Régime : Terre = NCEP-NCAR R1 1991-2020, air à sigma 0,995, bandes vraies de 5° (`scripts/j2c/saison.py`) ; seconde source GHCN-CAMS 0,5° (stations, terres seules) ; globe entier, R = 305,6 km, 4 seeds (42, 7, 1337, 2024), `globe_saisons` à 1024 × 512, VM. Quatre points de cap (décisions de l'utilisateur, `CONTEXTE.md`, 2026-12-20).

**Livré** : le module `season.rs` (`SeasonGrid`, lois de A1 et du retard par bande de 5°, `amplitude`, `lag_days`) ; `WorldGen::seasonal_cycle` et `season_grid_globe` (le champ du générateur, `None` sur le plan) ; les exemples `globe_saisons` (cartes et médianes par bande) et `saison_terre` (deux compteurs) ; `scripts/j2c/saison.py` ; en service sur le globe ; lu par la simulation depuis J2-c3 (`Climate::local`, ci-dessous).

**Acquis**
- **Loi retenue** : par bande de 5°, A1 = a(φ) + b(φ) c et retard = a'(φ) + b'(φ) c, les deux hémisphères ajustés ensemble, sans calottes ; c = part de terres en amont du vent (`amont_2000`, L = 2 000 km, le seul sans biais de côte : + 0,3 et + 0,8 °C ; `amont_1000` laisse − 1,2 et + 0,7). À 40-45° : ± 3 °C au large, ± 15 °C au cœur d'un continent, retard 63 jours contre 27.
- **Seconde source tient** : sur terre de 15° à 65°, A1 de NCEP et de GHCN-CAMS à 0,5 °C près par bande (0,9-1,4 °C de 60° à 70° N), retards à 2 jours près, pentes de A1 contre c à 1 °C près au Nord.
- **Deux compteurs** (`088c7801`) : l'amont du vent de `SeasonGrid::from_land`, sur le masque et le vent de la Terre ramenés à 0,75° contre le script sur la même grille : écart médian 0, p99 5 × 10⁻⁷, 13 mailles sur 115 200 au-delà de 10⁻⁵ (1,3 × 10⁻³ au plus).
- **Sur le globe** (4 seeds, 40° à 60°, médianes pondérées par l'aire, amont du vent) : terres A1 6,1-15,9 °C (selon la seed), retard 31-54 j ; mers A1 1,9-3,1 °C, retard 59-63 j ; hiver des terres à 50-55°, après − avant : − 4,7 (42), − 1,4 (7), − 4,2 (1337), − 0,6 (2024) ; hiver des mers + 7,3 à + 8,2 °C. Avec le disque (`e95bfee3`) : terres A1 10,3-18,0, hiver − 0,9 à − 6,2. Les terres du globe sont plus maritimes avec l'amont (− 1 à − 8 °C d'A1).
- **G2 tient** (mers A1 2,4-4,0 °C, retard 59-63 j, disque), **G4 tient** (empreinte du plan identique sur 4 seeds, `out/j2c/emp_j2c2.txt`, `emp_j2c2b.txt`), **G5 tient** (grille de la saison 0,9-1,4 s par monde avec le disque, 3,4-3,9 s avec l'amont, vent stationnaire compris).
- **Tests rouges vus avant le code** : `la_saison_du_globe_suit_la_continentalite` (disque, `e95bfee3`, remplacé à `088c7801` ; c neutralisée : A1 = 2,81 °C au cœur du continent, attendu 16,30) ; `la_cote_ouest_est_maritime_sous_le_vent_d_ouest` (trajectoire neutralisée : même A1, 16,13 °C, aux deux côtes ; vert : côte ouest ≈ 6,6 °C).

**Réfuté et appris**
- **T1 réfutée sur son seuil** (le vent compte de + 0,10 de rang) : toutes surfaces, Nord de 35° à 65° : 0,88 contre 0,83 (+ 0,05, rangs moyens après correction des ex æquo) ; mais sur les côtes la mesure tranche autrement : avec le disque de 1 000 km, côtes ouest surestimées de 2,2 °C et côtes est sous-estimées de 4,3 °C (même résidu absolu moyen, 2,0 °C : juste en moyenne, faux côte par côte) ; avec l'amont (`amont_2000`) + 0,3 et + 0,8 °C. Sur les terres du Nord, l'amont gagne + 0,10 à + 0,12 en rang. Décision de l'utilisateur : passer à l'amont.
- **T2 réfutée** (la loi d'un hémisphère rend l'autre à 2 °C près) : la loi du Nord surestime le Sud de 1,2 à 2,5 °C (30° à 55°), celle du Sud sous-estime le Nord de 2,2 à 5,8 °C. Cause : à part de terres égale, la mer du Nord a une saison deux fois plus ample que l'océan Austral (A1 à c = 0 : 4,2-5,0 °C au Nord de 30° à 50°, 2,0-2,9 au Sud). Loi commune retenue (décision de l'utilisateur) : elle laisse sur les mers du Nord loin des terres + 1,7 °C d'A1, aux c intermédiaires ± 1 à 1,6, rien sur les terres du Nord à c > 0,75 (+ 0,03 °C).
- **T3 en partie réfutée** : le retard décroît avec c (63-65 jours à c = 0, 24-27 à c = 1, de 35° à 50°, résidu absolu 3-5 jours) ; **la loi à une inertie est réfutée** : A1 / cos(ω retard) vaut 5,5 °C sur la mer et 17,4 sur les continents à 40-50° ; deux lois linéaires.
- **T4 réfutée au Nord, double compte** : pente de T0 contre c de − 1,8 à − 6,5 °C par unité de 50° à 65° (− 5,5 à − 9,2 avec `amont_2000`), loi commune − 0,0 à + 0,8 ; lecture : l'Atlantique Nord réchauffé (mer du Nord de 50-65° plus chaude de 7 °C que l'océan Austral), que c ne représente pas ; sous 30° + 3 à + 5 °C par unité (attendu + 2 à + 5). La moyenne de J2-c1 reste inchangée pour cette raison, non parce que la pente serait nulle (effet de composition).
- **G1 réfutée en partie** (jugée sur le disque, non rejugée pour l'amont : A1 des terres au-dessus de 15 °C sur 3 seeds, retard jusqu'à 41 j ; la prémisse « terres moins vastes que l'Eurasie » fausse pour la seed 42, c ≈ 1) ; **G3 réfutée pour les terres** (− 0,9 à − 6,2 °C contre 6 à 14 prédits ; borne haute fausse au calcul : 16,7 − 10,5 = 6,2), tenue pour les mers (+ 7,5 à + 7,8).
- **Le disque, juste en moyenne, faux côte par côte** : biais de côtes − 2,2 / + 4,3 °C (ci-dessus), cause du passage à l'amont.
- **Contre-lecture** (`088c7801`) : la loi contenait l'Antarctique (calotte) : hors de l'ajustement, b de 70° à 80° passe de 8,6 et 3,6 à 15,2 et 6,6 °C ; une couture à l'équateur (saut de la phase d'une demi-année, ≈ 2 × 0,76 °C aux solstices) : A1 décroît jusqu'à 0 sous 2,5° ; le commentaire de `season.rs` sur la pente commune corrigé.
- **Bruit de la moyenne** (non traité, un changement, une chose) : après la loi zonale et la pente en c, écart type 1,2 °C (0-10°) à 2,8 °C (50-60°), 3,4-4,7 au-delà de 60° ; corrélation 0,8-0,9 à 500 km, 0,6-0,8 à 1 000 km, 0,2-0,6 à 2 000 km. Le bruit du modèle (± 3 °C à 250 km, ≈ 47° d'arc) a l'amplitude de la Terre mais une échelle 5 à 10 fois trop grande : `NTP` au registre.

**Limites** : une réanalyse (NCEP R1) plus une seconde source pour les seules terres ; 4 seeds ; le vent de la trajectoire est le vent moyen annuel (le vent d'hiver, qui fait l'amplitude des continents, n'a pas été essayé) ; le vent du modèle n'est pas celui de la Terre (panaches sous le vent dans les alizés, retard coupé net à l'équateur, non jugés contre la Terre) ; les mers du Nord gardent l'écart de la loi commune ; sous 15°, le retard (jusqu'à − 150 jours sur terre à 5-10°) est celui de la saison chaude avant les pluies, sans lien avec la pluie du modèle ; l'altitude ne change pas A1 ; au-delà de 70°, la mer polaire du globe porte la saison de la mer sous glace de la Terre (le globe n'a pas de glace de mer). Choix de Claude non sourcés, dans `CONTEXTE.md`. Aucun test ne juge la carte des saisons contre la Terre : il vérifie que le globe applique la loi.

**Au registre** : `NTP` (le bruit de ± 3 °C de la moyenne) ; `J2-c3` complétée (conversion du retard vers la phase de la simulation, `anomaly_sigma` et étiquettes de saison).

## J2-c3 — la simulation lit le climat de sa tuile (clos le 2026-12-20)

Fichier : `chantiers/J2-c3.md` (prédictions, mesures, débat) ; étape : `chantiers/J2-c.md`. Commits : `d54c485c` (les littéraux `360` de l'année passent par `DAYS_PER_YEAR`, 18 fichiers), `e3bd298b` (le climat à la tuile : `Climate::new(&WorldGen)`, `Climate::local(x, y) → Local`, requêtes à la tuile, `climate::day_length_hours`, tests), `bfb7a5ce` (sur le globe, la saison se nomme selon la latitude ; `growth_weight` lit le lieu une fois). Régime : tests `climate::tests`, release, VM ; globe de la seed 42 pour P6 ; géométrie de l'orbite écrite à part (axe incliné de 23,44°, orbite circulaire) ; plan au bit près (T0 9/9 sur la Pi). Décision de l'utilisateur et choix de Claude : `CONTEXTE.md`, 2026-12-20.

**Livré** : `Climate` construit depuis le `WorldGen` ; `Climate::local(x, y)` rend un `Local` (latitude en degrés, demi-amplitude signée par l'hémisphère, retard en part d'année, saison nommable) ; sur le plan, les mêmes opérations qu'avant (`90 ℓ`, `18 ℓ`, retard 0) ; sur le globe, la latitude du centre de la tuile et `SeasonGrid::cycle_at` (retard ÷ 365,2422). L'anomalie du jour (`anomaly_sigma`) suit A1 local, les quarts de saison le retard ; la photopériode reste astronomique. Les deux appels du client (`lumiere.rs`, `empreinte.rs`) retouchés, sans effet sur le plan.

**Prédictions** (écrites avant le code, `e3bd298b`)
- **P1 tenue** : T0 9/9 identiques à `d54c485c` (Pi), plan au bit près.
- **P2 tenue** : `cairn-sim` 420 tests verts, 44 ignorés (43 avant, plus celui du critère 4) ; `cairn-worldgen` 53 et `globe` 6 ; `cairn-client` 42 et 5.
- **P3 tenue au seuil** : hauteur du soleil à 0,256° au plus de la géométrie (−89,5°), au-dessus de la fourchette prédite (0,20-0,25°), sous le seuil de 0,30°. Le chiffre de départ (0,23°) était faux, corrigé par la contre-lecture (calcul exact 0,256° à ≈ 54° de longitude du solstice).
- **P4 réfutée** : la durée du jour s'écarte de 38,6 min à 68,5° (jour 203) et de 4 jours polaires par an (83,5° S). Par bande : 2,2 min jusqu'à 45°, 4,1 jusqu'à 60°, 5,5 jusqu'à 65°, 6,0 jusqu'au cercle polaire, 38 min de 66,5° à 70° (Python, `decl.py`, hors dépôt). Manqué par la prédiction : au-delà du cercle polaire la durée bascule vers 0 ou 24 h et l'écart de déclinaison y pèse sans borne. Les heures vécues (milieu de l'heure au jour) s'écartent de 2 h au plus près des pôles (pas 1).
- **P5 tenue au seuil** : insolation à 1,36 % au plus (pôle), au-dessus du 1 % prédit, sous le seuil de 1,5 %.
- **P6 tenue** (la grandeur) : sur le globe de la seed 42, une terre à 50,00° N (A1 16,98 °C, retard 27,7 j) a son jour le plus froid au jour 27 (attendu 26,8), amplitude ± 16,98 ; une terre à 45,00° S (A1 16,13, retard 27,3 j) au jour 206 (attendu 206,4). **Rouge vu** : la saison du globe neutralisée (± 18 °C × λ, sans retard) donne le jour 0 et ± 10,00 °C.

**Le contrôle par deux compteurs** : avec la même déclinaison linéaire dans la géométrie de référence, l'écart tombe à 0,000°, 1 min (le pas d'intégration), 0 jour polaire, insolation 0. Tout l'écart de P3-P5 est la déclinaison linéaire (`−23,44° × cos 2π phase`, au lieu de `asin(sin ε sin L)`).

**Heures de lumière vécues** (débat, point 6 ; `lum.py`, hors dépôt) : la rampe de ± 6° intégrée à la minute s'écarte de 2,2 min jusqu'à 45°, 4,2 jusqu'à 60°, 7,7 jusqu'au cercle polaire, 11,8 jusqu'à 75°, 16,1 au-delà. Le 38,6 min porte sur une grandeur que la simulation ne lit pas ; le report tient.

**Critère 4 du jalon** : la hauteur du soleil et l'insolation passent ; la durée du jour est rouge (test `la_duree_du_jour_suit_l_orbite`, écrit et ignoré) et attend la déclinaison vraie, un commit à part au début de J2-d, puis les 365 jours (un autre commit, chacun jugé sur son témoin).

**Réfuté ou corrigé par la contre-lecture** : pas de saison nommée sous 2,7 °C d'amplitude (une mer de 50° N, A1 1,92 °C, n'aurait pas eu de saison) : sur le globe aussi, la saison se nomme selon la latitude (13,5°), ses quarts suivent la température (`bfb7a5ce`, test `la_saison_nommee_suit_la_temperature`) ; `growth_weight` lisait le lieu deux fois (corrigé, mêmes opérations).

**Limites** (`J2-c3.md`, « Ce que j'ai pu manquer », débat) : le coût de `Climate::local` sur le globe n'est pas mesuré (J2-d compte les appels, un `Local` par maille ou chunk à décider sur la mesure) ; l'heure solaire locale manque à l'interface (`hour_of_day` est la même partout : un midi solaire tous les 80 km sur le globe) ; la référence ne teste que la déclinaison (même formule de hauteur, sans réfraction ; une table NOAA/USNO à intégrer au test de la déclinaison vraie) ; au bit près pour une échelle d'anomalie de 0 ou 1 seulement (une échelle libre peut différer d'un ulp) ; P6 reprend la formule testée pour la conversion du retard (une station réelle reste le juge indépendant, non fait) ; la mer n'est jugée que par la même formule ; le printemps du globe recule avec le retard, pas la photopériode (le rut) ; tuiles hors des faces non vérifiées ; le client lit la latitude du plan en x = 0 (`lumiere.rs`, à reprendre avec J2-e) ; l'excentricité (± 3,3 % d'insolation) absente ; `Climate::new` construirait la grille de saison dans le client WASM d'un globe (J2-e) ; la feature `fauna-stats` ne compile pas, avant comme après (hors chantier).

**Au registre (J2-d)** : déclinaison vraie puis 365 jours (deux commits), heure solaire locale, coût de `Climate::local` (`chantiers/J2.md`).

## ANO-g — l'anomalie du jour sur le globe (clos le 2026-12-20)

Fichier : `chantiers/ANO-g.md` (lecture, prédictions, mesures) ; étape : `chantiers/J2-c.md`. Commit : `e26b81cd`.

**Livré** : `anomaly::unit_on_sphere(seed, p, jour)`, réseau cubique 3D de pas 1 600 / 6 371 rayon (≈ 77 km), interpolation trilinéaire normalisée par √Σw², mêmes bruits rouges par nœud ; `Climate::anomaly_unit(x, y, jour)` lit `unit` sur le plan et `unit_on_sphere` au point de la sphère du centre de la tuile sur le globe. `anomaly::unit` n'a pas bougé. Avant : le champ se calculait sur les coordonnées de l'atlas, faux par construction (presque constant sur une face, saut aux coutures).

**Régime** : test `climate::tests::sur_le_globe_l_anomalie_a_l_echelle_de_la_terre_ramenee`, globe seed 42 (`WorldGen::globe`, `Globe::CAIRN`), 24 paires par distance, 720 jours ; coutures : 4 tuiles de bord par face × 6 faces × 3 jours. Une seule seed (propriété du bruit, même construction pour toutes).

| grandeur | témoin (`89f1e4d6` + `anomaly_unit` sur `unit`) | après (`e26b81cd`) | prédit |
|---|---|---|---|
| corrélation à 58 km | 0,788 | **0,519** | [0,35 ; 0,65] |
| corrélation à 230 km | 0,679 | **−0,015** | < 0,15 |
| saut moyen aux coutures | 1,165 | **0,0000** | < 10⁻³ |
| moyenne ; écart-type | 0,119 ; 0,975 | 0,049 ; 0,994 | < 0,08 ; 0,9-1,1 |

- Témoin : T réfutée de peu (0,788 sous le seuil de 0,8, les paires à cheval sur une couture tirent la moyenne vers le bas) sans démentir la lecture ; le saut de 1,165 est celui de deux tirages indépendants (≈ 1,13). Test rouge avant le changement.
- P1 à P4 tiennent ; le pas du plan, ramené, donne la corrélation sourcée (0,5 vers 1 200 km × R / R_Terre ≈ 58 km) sans réglage. P4 : tests `anomaly` et `climate` de `cairn-sim` 17 verts, 1 ignoré (durée du jour, connu : J2-c3), aucun seuil changé ; plan et T0 inchangés.
- **`ANOMALY_SCALE` reste 0** (choix de Claude, `CONTEXTE.md`) : l'allumage attend le corps de J3 (FRD, `docs/PLAN.md` §8).

**Limites** (`ANO-g.md`, « Ce que j'ai pu manquer ») : anisotropie du réseau cubique non mesurée par direction ; coût (8 nœuds au lieu de 4) non mesuré, à J2-d ; σ sur mer et à l'équateur non sourcé, à regarder à l'allumage ; une seule seed ; les durées (τ 3,5 j et 45 j) ne sont pas ramenées (l'équivalence d'échelle garde le temps).

## PLU — la pluie a une saison (clos le 2026-12-20)

Fichier : `chantiers/PLU.md` (cap, lecture, la Terre, PLU-a, trois points de cap, PLU-b, PLU-c, Débat). Commits : `94f8f1af` (PLU-a : instrument, observation seule, mesure de la Terre et du globe), `40264ca9` (l'ascendance, éteinte par défaut), `7167bd02` (le mouvement vertical en service : ω_pic = 14 hPa/j, `ascent_slope` = 0,016, mesures), `7712c8c3` (PLU-c : `RainCycle`, `seasonal_precipitation`), `77adec4d` (contre-lecture ; clos). Régime : la Terre, GPCP v2.3 et NCEP R1, 1991-2020 (`scripts/plu/terre.py`, `ascendance.py`, `out/plu/`) ; le globe de Cairn, VM, seeds 42, 7, 1337, 2024, réglage en service de HUM-2b, instrument `globe_pluie` (terres, mailles de 0,75°, |lat| < 70°, 3 moments de l'année, p(c) = p0 + b c + d c² puis 12 mois) ; `scripts/plu/bancs.sh`, `resume.py`, `bandes.py`, `planche.py`.

**Acquis**
- **La Terre** (`PLU.md`, « La Terre ») : de 5° à 25°, saison sèche presque partout (r1 0,87-1,40, SI 0,58-0,94, sec3 0,80-0,97, pluie d'hiver 0-19 % des terres) ; l'équateur est régulier ; 3 moments suffisent à porter la saison (SI perd 0,01 à 0,05). **Ascendance** (`ascendance.py`) : l'efficacité P / W croît linéairement avec la montée, g(ω) = 1 + k |ω|, k = 0,0153 à 0,0166 ; la descente redonne la pente de SUB.
- **Le globe, mesuré (PLU-a, `94f8f1af`)** : r1 de 5-25° = 0,13-0,24, SI 0,10-0,21, sec3 0,01-0,12 sur les 4 seeds ; la pluie culmine en hiver sur 34 à 61 % des terres tropicales. La migration du seul vent zonal ne fait pas de saison sèche (seuil écrit avant : < 0,3). Empreinte de la grille identique avant et après l'instrument (42 : `6dc65bed93e9cda8`, 7 : `6ead40b840eb9ccb`).
- **En service (`7167bd02`)** : `humidity::vertical_efficiency` (sous la descente SUB-2 ; sous l'air qui monte 1 + k |ω|), `HumidityConfig::ascent_slope` = 0,016, `subsidence_omega_peak` = 14 hPa/j (la subsidence de SUB-2, éteinte à SUB, **rallumée** ici avec l'ascendance : décisions de l'utilisateur, `CONTEXTE.md`). Test `sous_l_ascendance_la_pluie_de_base_gagne_en_efficacite` (p / h = 1,224 ; rouge vu : 1,0000).
- **Effet (centre, 4 seeds 42 / 7 / 1337 / 2024)** : r1 de 5-25° 0,23 / 0,22 / 0,13 / 0,24 → 0,25 / 0,28 / 0,15 / 0,24 ; forêt des terres 0,249 / 0,450 / 0,468 / 0,353 → 0,231 / 0,419 / 0,435 / 0,338 ; **forêt de 15-35° 0,352 / 0,663 / 0,618 / 0,386 → 0,288 / 0,544 / 0,495 / 0,328** (− 6 à − 12 points, vers la savane et la steppe, pas vers le désert) ; désert des terres − 1,4 / − 1,3 / + 0,4 / − 0,7 point ; r1 de 45-55° bouge de 0,01 au plus.
- **Gardé en champ (`7712c8c3`, PLU-c)** : `humidity_grid::RainCycle` (l'indice de pluie p de chaque moment de l'année, ≈ 0,9 Mo par moment), `HumidityGrid::build_with_cycle`, `WorldGen::rain_cycle_globe`, `WorldGen::seasonal_precipitation(x, y, c)` (polynôme de Lagrange des moments, borné à 0 ; `None` sur le plan) ; la moyenne des moments est la pluie annuelle à 10⁻⁹ près ; grille au bit près (empreinte avant `9b43feeb` et après : 42 `bce8428e1d08bcf7`, 7 `1f3f16a0732d25d4`) ; `cairn-worldgen` 54/54 (1 ignoré), `tests/globe.rs` 7/7. Test `la_pluie_a_une_saison_dont_la_moyenne_est_la_pluie_de_l_annee` (rouge vu : « moyenne 0,279, annuelle 0,328 »). **Lu par rien avant J2-d, et pas branché** (`CONTEXTE.md`, « choix de Claude » du 2026-12-20).
- **Verdict de PLU-b, corrigé par la contre-lecture** (`PLU.md`, « Débat ») : le mouvement vertical, surtout la subsidence, ramène le maximum vers l'été à 10-25° et vers l'hiver à 30-40° N sur 2 seeds (s'en éloigne sur 2) ; il **ne touche pas la contre-phase de 5-10°, qui vient de h** (h seul culmine en hiver à 5-10° : part 0,62-0,91 sur 42, 1337 N, 2024 ; la convergence du modèle est un calme peu alimenté, h y baisse quand la ceinture passe l'été) ; il ne fait pas de saison sèche (r1 0,15-0,28, SI 0,11-0,21, sec3 0,01-0,12) ; **la subsidence fait presque tout** (k = 0 : forêt des terres 0,224 / 0,405 / 0,421 / 0,330 ; l'ascendance rend 0,7 à 1,4 point) ; son plus gros effet est annuel.

**Réfutations** (`PLU.md`)
- **Q2, Q3, Q4 (désert) réfutées** : la pluie d'hiver des tropiques baisse sur les 4 seeds (− 0,11 à − 0,17) mais n'est sous 0,25 que sur 2 seeds (il en fallait 3) ; celle de 30-40° N monte sur les 4 seeds (+ 0,05 à + 0,09) et passe au-dessus de 0,5 sur 2 seeds (elles y étaient déjà) ; le désert ne gagne pas 2 à 10 points. Trois prédictions réfutées : point de cap (garde-fou).
- **La lecture « addition de phases » est remplacée** (contre-lecture, point 2) : sous la subsidence, l'eau gardée en hiver monte h (part d'hiver de h à 15-20° : 0,18-0,59 → 0,43-0,82) et compense la baisse d'efficacité ; c'est le bilan d'eau qui annule l'effet.
- **Q1 « tenue de justesse » : critère trop large** (point 5) ; la phase de 5-10° n'est pas corrigée (part à pluie d'hiver 0,78 → 0,79 en 42 N, 0,69 → 0,66 en 1337 N, 0,74 → 0,71 et 0,88 → 0,84 en 2024 ; Terre 0,05-0,07).
- **Le chantier ne sert plus son but** (point 8) : la saison sèche n'est pas livrée.

**Limites** (`PLU.md`, « Ce que j'ai pu manquer » et « Débat »)
- **RainCycle ne se branche pas à J2-d** avant que la phase de 5-10° et l'amplitude soient corrigées (HUM-2b-2, le côté de l'offre : l'évaporation de la mer et le vent stationnaire selon la saison) et qu'un retard soit tiré du modèle ; un seul c pour tout le globe, sans retard (« juillet-octobre » serait une constante réglée).
- **La mise en service n'est pas jugée contre le statu quo** : à 30-40° N deux seeds se rapprochent de la Terre (0,46 : 42, 2024), deux s'en éloignent (7, 1337) ; la forêt de 15-35° n'a pas de référence mesurée sur la Terre (au registre : `FOR`).
- **La divergence du vent décalé sans dφ₀/dφ** (≈ 15 % d'ascendance d'été manquante, calcul) : au registre avec HUM-2b-2. Le test de `RainCycle` est en partie tautologique (le polynôme passe par les moments) ; le bornage à 0 est négligeable (0 à 0,6 % des terres de 0-25°).
- r1 et SI sont relatifs (p est un indice, pas des mm) ; l'interpolation par 3 moments suppose p(c) quadratique ; la météo n'est pas touchée (cellules nées près d'un humain, voisin hors de PLU) ; la subsidence **en service** abaisse l'efficacité de tout le globe (SUB) : la ceinture reste 5 à 10° trop près du pôle.
- **Au registre** (`CHANTIERS.md`) : `HUM-2b-2` (reçoit la contre-phase de h, l'offre d'eau selon la saison, dφ₀/dφ, `RainCycle` après), `FOR`.

## EAU — une seule échelle de temps pour l'eau du globe (clos le 2026-12-21)

Fichier : `chantiers/EAU.md` (cap, EAU-a, EAU-b1, EAU-b2, contre-lecture, EAU-c, bilan). Commits : `2aa207e4` (ouverture), `9cdce7a8` (EAU-a, compteurs, instrument sans effet), `acb8e409` (b1 : la durée du pas), `3163b3aa` (b2 : la pluie de base), `3cb47c23` (EAU-c : instrument, mesures, clôture). **Régime** : 4 seeds (7, 42, 1337, 2024), globe de Cairn, réglage en service, vent annuel (c = 0), mailles de terre de 0,75° sous 70° ; la Terre : NCEP R1 (`scripts/nei/transport.py`) et GPCP, `scripts/eau/compteurs.py`, sorties `out/eau/` non suivies. Le plan est inchangé au bit près (`globe_config` ne lit que le globe ; T0 9/9 identique à `3163b3aa` sur la Pi, `EAU.md`).

**Acquis**
- **Les compteurs, avant tout changement** (EAU-a, code `471a26e6` + instrument) : l'air des terres du modèle porte 0,30 à 0,63 fois l'eau de celui de la Terre (C1 réfutée) ; le vent des terres vaut 0,56-0,69 fois v̄ (C3 réfutée : le modèle ralentit ses terres comme la Terre) ; la vapeur du modèle va à 9,0 m/s sur la sphère (≈ 6 sur les terres) contre 5,47 et 3,32 sur la Terre (les 7,8 m/s de HUM-2a lisaient le v̄ du seul vent zonal) ; il vide ses terres en 1,3 jour quand la Terre met 7,7 jours.
- **b1 (`acb8e409`)** : la durée du pas suit la vitesse de la vapeur de la Terre (`HumidityConfig::vapour_speed` = 5,47 m/s, écoulement moyen de chaque mois, la sphère) : N = 59,2-61,4 pas par τ (100 avant), σ₁ de 6,4 à 8,2 km. Pluie des terres, rapport modèle / Terre, médiane des bandes **4,69 → 3,25** ; désert des terres 11,4 / 35,7 / 9,0 / 17,3 % → 7,9 / 30,5 / 5,4 / 13,1 % (seeds 7 / 42 / 1337 / 2024) ; h moyen des terres + 0,004 à + 0,015.
- **b2 (`3163b3aa`)** : la pluie de base suit le temps de vidange des terres de la Terre (`HumidityConfig::recycling_speed` = 3,32 m/s, λρ = 3 392 km lue à cette vitesse : T_P = ρ λρ / u = **7,69 jours**, `base_rainout` 0,0188-0,0195 au lieu de 0,067) ; **remplace λρ = 1 600 km de SEC** (décision de l'utilisateur, point de cap après EAU-b : b2 gardé). Rapport modèle / Terre médian des bandes **3,25 → 1,61**, moyennes pondérées 1,53-4,38 (bande 20-30° la plus forte, 4,52 en médiane) ; désert des terres 7,9 / 30,5 / 5,4 / 13,1 % → 0,9 / 11,3 / 0,4 / 3,1 % ; forêt 47,8 / 26,5 / 49,6 / 40,4 % → 68,8 / 52,9 / 67,4 / 65,8 % ; h moyen + 0,08 à + 0,11. Le test de la longueur de séchage (SEC) lit λρ à sa vitesse (≈ 700 km au globe à l'équateur) ; test du temps de vidange rouge vu (2,20 jours avant).
- **EAU-c (`3cb47c23`), l'excès est la pluie du relief** : sans la pluie du relief (`HUM_ORO=0`, même code) **le globe pleut comme la Terre** (moyennes pondérées 1,01 / 1,45 / 1,22 / 0,97 / 1,08 / 0,83 / 0,61 de 0-10° à 60-70°, médiane des bandes 1,01) ; avec elle, 1,5 à 4,4 fois en moyenne. W / P total des terres du modèle 2,5 à 3,8 jours contre 5,8-18 sur la Terre : deux échelles de temps restent (pluie de base 7,69 jours, pluie totale ≈ 3 jours). **Pas de commit sur la pluie de base** (seuil écrit avant). Les biomes lisent un indice p gonflé par cette pluie et par 1 / `base_rainout` : reclassés sur l'eau de l'air seule (h), b2 a **5 à 31 % de désert** (5,4-30,5 %) et 20 à 45 % de forêt ; entre b1 et b2, l'eau seule retire 33 à 56 % du désert, l'indice du relief le reste (63 à 93 % sur p). Sans relief, 0 % de désert sur les 4 seeds : les déserts du globe sont des ombres du relief, non des subtropiques.
- **Critère (1) tenu en partie** : l'écoulement moyen et λρ mesurés (R1) ; le transport par les tourbillons non mesuré (il est la diffusion D du modèle, sourcée à part).

**Réfutations et acquis négatifs**
- **C1, C2 (en partie), C3 réfutées** (EAU-a) ; **B3 réfutée en partie** (le mélange plus fort adoucit les bords, il n'humidifie pas l'intérieur : c'est la pluie de base qui tient l'eau des terres) ; **D2 réfutée** (h + 0,08 à + 0,11 au lieu de + 0,15 à + 0,35), **D3 réfutée sur 20-30°** (4,52) ; **E2 réfutée sur la grandeur** (26-55 % en médiane, 57-72 % en moyenne ; le sens tient).
- **Revenir à 1 600 km pour garder les déserts serait régler un résultat** (règle 10, contre-lecture, point 3) : accepté, b2 gardé.
- **Caler la pluie de base plus lentement ne ramène pas le total** : en mm, la pluie du relief (oro × montée / Δt) ne dépend pas de `base_rainout` ; l'excès est celui d'`orographic_rainout` = 2,5 (constante du plan non sourcée, sur un relief 2 à 3 fois trop raide, REL-c).
- **Les déserts et la bonne échelle de temps ne tiennent pas ensemble dans le modèle tel que lu par les biomes** : la dette est celle de `BIO` et de `ORO` (et de `PLU` pour la saison sèche), non un réglage à reprendre.

**Limites** (`EAU.md`, contre-lecture et « Ce que j'ai pu manquer »)
- La vitesse du modèle n'est comparée qu'en moyenne de la sphère, non par bande ; le transport par les tourbillons n'est pas mesuré et double compte possible de D avec les ondes stationnaires portées par l'écoulement moyen (VLO) ; la part du relief n'est mesurée que par différence ; la comparaison par bande n'est pas au même régime de distance à la mer (continents de 350 km, sans Sahara ni Australie) ; médianes pour λρ et la pluie, moyennes seulement à EAU-c ; la pluie sans relief tombe à 0,61 à 60-70°.
- **Pour NEI** (lu avant NEI) : les bandes de la neige (40-70°) pleuvent 1,1-1,6 fois la Terre en médiane, 1,5-2,8 en moyenne ; ce que la neige en a fait : section NEI ci-dessous.
- **Au registre** (`CHANTIERS.md`) : `ORO`, `BIO` ; NEI repris puis clos (section suivante).

## NEI — la neige du globe (clos le 2026-12-21)

Fichier : `chantiers/NEI.md` (lecture, NEI-a, point de cap, reprise, NEI-b1 à b1″, NEI-b2, contre-lecture, bilan).
Commits : `d799eb78` (ouverture), `2aa207e4` (suspension), `20720203` (reprise), `25519bda`, `f5ae1894`, `c5ab5412`,
`580a7fd5` (NEI-b1 à b1″), `69060433` (NEI-b2a), `b45b928e` (NEI-b2b), `89e79d7a` (mesures), `9138f2b4`
(contre-lecture). **Régime** : la Terre, 145 stations de GHCN-Daily (NOAA NCEI) sous 1 000 m, au moins 15 hivers
complets de 1991-2020, de 30° à 80° N, Amérique du Nord et Europe (aucune d'Asie : les stations russes et japonaises
n'écrivent la hauteur que les jours de neige), `scripts/nei/ghcn_choisir.py`, `ghcn_manteau.py` ; le globe de Cairn,
4 seeds (7, 42, 1337, 2024), réglage en service, terres sous 70°, mailles de 0,75°, `globe_neige`,
`scripts/nei/neige_globe.py` ; sorties `out/nei/` non suivies. Plan inchangé au bit près (T0 9/9 à `b45b928e`).

**Acquis**
- **La neige de la Terre suit le froid** (NCEP R1 : rang 0,91 entre jours de neige et jours de gel) ; aux stations,
  durée à 1 cm − jours sous 0 °C **− 10 jours** (p10 − 48, p90 + 22) ; hauteur maximale de l'hiver (médianes des
  stations) 30 cm à 40-50°, 29 à 50-60° (Amérique 40, Europe 10), 58 à 60-70°.
- **Un manteau par degré-jour nourri par la météo vraie de la station** (neige sous 1 °C, fonte 3 mm/°C/jour, densité
  0,25) rend la durée à 10 jours près (corrélation 0,98) et la hauteur maximale à × 0,70 (rang 0,85).
- **C'est l'air du jour qui compte** : sur la climatologie de la station, + 27 à + 50 jours et hauteur × 1,2-2,2 ; avec
  l'air vrai et la pluie lissée, + 9 à + 26 jours ; avec l'air lissé et la pluie vraie, comme la climatologie.
- **σ de l'anomalie du jour en hiver : 0,46 A1** aux 145 stations (p10 0,36, p90 0,57), la loi d'ANO retrouvée.
- **La météo tirée** (sinusoïde, σ = A1 × 0,30-0,47, AR(1) à 0,80, pluie de l'année constante, 30 années) tient dans le
  froid continental (+ 15 jours, hauteur × 1,12) ; dans l'entre-deux et les hivers doux, **+ 25 à + 38 jours**, hauteur
  × 1,07-1,18.
- **Sur le globe** (`b45b928e`) : pluie en mm égale au script à 0,06 % ; durée − jours de gel + 21, − 4, + 18, + 24
  jours (seeds), + 24 / + 1 aux deux bouts de la fonte (2 et 6 mm/°C/jour) ; au même froid (lecture après coup)
  hauteur × 1,0-1,25 et durée + 25-30 jours jusqu'à 240 jours de gel. Coût ≈ 0,5 ms par appel (VM).

**Réfutations et acquis négatifs**
- **R1 ne sert pas de référence d'épaisseur** (équivalent en eau 4 à 7 fois trop bas) ; les stations à WESD de GHCN
  donnent 0,100 de densité partout : un équivalent tiré de la hauteur (10 pour 1), non mesuré.
- **Une climatologie ne porte pas la neige** (B2 réfutée) ; **le degré-jour à loi normale en espérance fond trop**
  (B5, − 22 à − 56 jours : les jours doux tombent souvent sur un sol nu ; E[max(S − M, 0)] ≥ max(E[S] − E[M], 0)).
- **La hauteur par bande, globe contre stations, est réfutée à 50-60°** (× 3,18) : les terres du globe y gèlent 171
  jours (R1 : 184-189), les stations de la bande 80 (maritimes, sans la Sibérie) ; 40-50° à × 0,63, sous la fourchette.
- Les terres les plus froides du globe (au-delà de 240 jours de gel) : hauteur × 4,3 et pluie × 4,8 des 7 stations les
  plus froides (pluies non comparables : l'année contre octobre-avril).

**Limites** (`NEI.md`, contre-lecture et « Ce que j'ai pu manquer ») : les jours à 20 et 50 cm, ce que lit la faune,
non jugés ; les médianes effacent les hivers rudes ; densité fixe, pluie constante dans l'année, une seule suite
d'anomalies (tirage et géographie mêlés sur 4 seeds) ; la neige qui ne fond jamais comptée sur un an. Au registre :
**`NEI-c`**.

## J2-d1 — le coût de la nature du globe (étape de J2-d, ouverte ; mesures du 2026-12-21)

Fichier : `chantiers/J2-d.md` (« Le coût : mesuré », « Le réveil : mesuré », « Verdict de J2-d1 »). Commits : `531846f6` (banc
`globe_voie_b`), `0a01fb57` (seed médiane avec meutes, profil du rejeu), `05b8e600` (parts du rejeu, VM). **Régime** : la
nature en voie B sur les six faces du globe (345 600 mailles, mer comprise), **géométrie plane dans l'atlas**, sans humains,
sans la neige du jour, un fil, Pi (une run à la fois, 51,6 °C au plus, jamais bridée), 4 seeds (1337, 54, 42, 82), 2 ans, une
meute par 200 km² à la pose. Réveil : Pi, `0a01fb57`, 20 sites, 3 jours, bande immobile de 25 ; plan 42 contre globe 54. Calendrier du code : 360 jours (la
mesure compte 365 jours de calcul par année). T0 9/9 au bit près à `531846f6`.

**Acquis (avant J2-d2)**
- **Le plancher, sans meutes, seed 54** : 444 s l'an 1, 531 s l'an 2 (2,7 à 3,5 ms par maille à gibier et par an, 0,46 ms par maille
  vide) ; objectif de 432 s manqué sur les quatre seeds, **même sans un seul prédateur** (443 à 684 s l'an 2).
- **Avec meutes, l'an 2** : 567 (1337), 731 (54), 915 (42), **958 s** (82) : plancher de 1 080 s tenu sur les quatre, géométrie de
  la sphère exclue. Construction 219 à 225 s, pic 163 à 378 Mo (P6 tenue). Dix jours rejoués : effectifs identiques.
- **Le coût des meutes n'est pas linéaire** (seed 54, 30 jours) : 0,093 / 0,130 / 0,203 ms par meute et par jour à 2 119 / 4 236 /
  8 440 meutes ; la cause, lue dans le code et confirmée par un compteur indépendant : la lutte compare toutes les paires de
  meutes à chaque heure (53,86 millions de `distance2` par jour pour 2 119 meutes, 11,99 N²). **P4 réfutée** (× 2,2 entre 200 et
  50 km² par meute, contre 30 % au plus).
- **La géométrie de la sphère** (`globe_cout`, `0a01fb57`) : ≈ 143 ns de surcoût par `distance2`, soit ≈ 7,7 s par jour pour
  les paires, quatre fois le jour entier (1,9 s) ; sans elles ≈ 8 % du jour. **P5 réfutée** à cause des seules paires.
- **Le réveil, globe 54** : un réveil 3,3 ms en moyenne (médiane 0,07 ; seuil 2,4) ; le jour d'une maille éveillée 2,7 → 2,5 → 2,5 ms
  (seuil 1) ; 98 → 130 → 166 mailles éveillées par bande ; ≈ 0,19 ms par troupeau et par jour. **Les deux seuils sont dépassés**
  (`REV` au registre) ; 25 personnes coûtent 256 ms par jour en médiane. Sur le plan : 7,7 ms par réveil, 32 → 14 → 9,9 ms.
- Tenues : P2, P3 (la seed 54 ramenée à 350 000 km² à 3 % près : 531 et 731 s), P6, P7, P8 en moyenne.

**Acquis négatifs**
- **P1 réfutée pour c** : une meute coûte 38 à 52 ms par an, dix fois moins que sur l'île (0,36 s) ; explication candidate non mesurée
  (humidité lue sur une grille au lieu d'être remontée).
- **La loi en N² ajustée sur trois points est fausse en extrapolation** : `0,057 N + 1,74·10⁻⁵ N²` ms par jour, calée sur
  30 jours (deux points la calent, le troisième tombe juste), sous-estime ensuite (960 ms prédits au jour 720, 1 237 mesurés) ; les
  paires ne sont qu'une des trois causes de la hausse de l'an 1 à l'an 2 (+205 s : meutes +119, dont ≈ 67 par les paires, gibier +82).
- **« Les meutes croissent encore, 1 027 s par an » (rythme des 30 derniers jours, seed 82) est un artefact de la dent de scie** :
  le nombre de meutes double en une nuit (2 733 au jour 355, 5 642 au jour 360). À phase égale : + 19 à + 26 % par an (retiré de
  `J2-d.md`, contre-lecture).
- **L'hypothèse du premier contact ne tient que sur le plan** : le globe ne baisse pas du jour 0 au jour 2.

**Limites** : horizon (équilibre des meutes non mesuré à ce stade : voir J2-d2) ; calendrier de 360 jours ; une seule seed pour la
linéarité et le réveil du globe ; la VM (cible de déploiement, 2 processeurs) n'est pas jugée par le critère ; la neige et la pluie du
jour (≈ 16 000 s par an si elles étaient lues par maille et par jour, calcul) et les humains exclus du chiffre. La cause des
réveils chers (5 sites sur 20) n'est pas cherchée.

## J2-d2 — réduire le coût de la nature du globe sans changer un bit (clos le 2026-12-22)

Fichier : `chantiers/J2-d2.md`. Commits : `936b666d` (empreinte du globe, témoin), `f416bb65` (la lutte par cases), `993337e9`
(les mailles stériles), `556818ac` (le rejeu sur plusieurs fils), `605fce68` (le domaine avec humains sur plusieurs fils),
`e8bfae5a`, `edf42748`, `eca20986` (mesures), `2b6daa96` (clôture). **Régime** : celui de J2-d1 (plan dans l'atlas, sans neige du
jour ni humains, une meute par 200 km² à la pose), Pi, **trois fils** sauf mention, 4 seeds (1337, 54, 42, 82), `556818ac` pour le
tableau ; empreinte du globe (mailles, meutes et places, contacts, marques, bilans, hachés au bit près tous les 30 jours) : seed 54,
366 jours, témoin à `936b666d` ; seed 82, 731 jours pour les fils.

**Acquis**
- **Même monde, au bit près, à chaque correction** : 13 empreintes sur 13 identiques (lutte, mailles stériles) ; à `556818ac` les 12
  empreintes communes identiques et **T0 9/9** ; à `605fce68` **25 empreintes identiques d'une run à l'autre sur 1, 2 et 3 fils**
  (seed 82, 731 jours) et T0 9/9. Le globe donne la même empreinte (`empreinte_globe`, 4 seeds) sur la VM et sur la Pi à `c955dfa1`.
- **La lutte** (`f416bb65`, P1 tenue) : seed 82, an 2, poste des meutes 275 → **165 s** (110 à 170 prédits), total 958 → 862 s ; le
  coût par meute et par jour ne dépend plus de leur nombre (seed 54, 30 jours : 0,0738 ms à 2 119 meutes, 0,0736 à 8 440 ; avant
  0,093 et 0,203). Les paires faisaient toute la non-linéarité.
- **Les mailles stériles** (`993337e9`, P2 tenue) : seed 54, an 1, mailles sans gibier 119 → **15 s**, total 524 → 423 s ; seed 82, an
  2 : 1,7 ms par jour.
- **Le rejeu parallèle** (`556818ac`, P3 tenue) : poste du champ (temps écoulé, seed 54, 30 jours) 282 s par an sur un fil, 120 sur
  trois (÷ 2,35), 99 sur quatre (÷ 2,85) ; le temps des mailles sommé sur les fils ne bouge presque pas (244 → 251 s).
- **Le coût de l'an 2, avant → après, 3 fils** (P4 tenue) : 1337 567 → **221 s**, 54 731 → **297 s**, 42 915 → **379 s**, 82 958 →
  **396 s** (340 à 510 prédits) ; le coût est divisé par 2,4 à 2,6. **Critère 1 tenu l'an 2 sur les quatre seeds** (432 s), dans
  le régime écrit. Pi au plus à 52,1 °C.
- **Selon le nombre de fils** (seed 82, an 2, `605fce68`) : 1 fil 744 s, **2 fils 483 s**, 3 fils 395 s : sur deux processeurs, comme
  la VM, la seed la plus chère dépasse 432 s dès l'an 2.
- **L'an 3 de la seed 82 : 442 s**, hors objectif : le poste des meutes suit leur nombre, qui monte encore (moyenne 4 677 → 5 690,
  poste 166 → 204 s) ; lions × 1,42 à 1,49 par an.
- **L'équilibre n'est pas atteint en huit ans** (Pi, `c955dfa1`, 3 fils, seeds 82 / 54 ; effectifs à phase égale) : an 1 → an 4 → an 8 :
  meutes 2 733 → 5 954 → **11 418** / 2 041 → 4 735 → **9 372** ; loups 16 987 → 23 312 → 38 614 / 12 468 → 17 172 → 28 176 ; lions
  3 441 → 8 325 → 23 426 / 3 231 → 8 141 → 22 382 ; gibier 5,97 → 7,95 → 10,19 M / 4,57 → 6,01 → 7,49 M ; **coût de l'an
  279 → 482 → 696 s / 202 → 362 → 530 s**. De l'an 7 à l'an 8 : meutes + 16 / + 19 %, loups + 14 %, lions + 25 %, gibier + 3 / + 2 %.
  E1 tenue pour les lions, **réfutée pour les loups** (+ 12 à + 14 % par an, pas sous 10 % dès l'an 6) ; E2 tenue. Le coût suit les meutes
  et rien d'autre (le champ plafonne à 246 / 171 s par an dès l'an 4 ; 33 à 36 ms par meute et par an). L'objectif de 432 s est dépassé
  dès l'an 3 (seed 82) et l'an 6 (seed 54). Ordre de grandeur : 62 000 prédateurs pour ≈ 573 000 km² de terre à gibier (seed 82). Verdict
  selon le seuil écrit : **le coût dépend du modèle des prédateurs, question à l'utilisateur** (CADRAGE §54-55, coexistence).
- **Faits en route** : `SOM` (`1e959f73`, `5be45217`, `CLIMATE_VERSION` 3), `PAQ` (`4a44ecd0`), `Portable` de worldgen (`c955dfa1`, le
  globe change de bits : le témoin `936b666d` ne vaut que pour les commits d'avant) ; leurs mesures sont au registre
  (`CHANTIERS.md`).

**Acquis négatifs**
- **« La moitié du coût des meutes vient des paires » : réfutée par la mesure suivante** (écrit d'abord sur le seul an 1 de la seed 54) ;
  une paire coûte de plus en plus cher quand leur nombre monte (0,8 ns à 2 119 meutes, 1,3 à 8 440).
- **Un test d'égalité sur les fils peut être aveugle** : deux neutralisations (bilan sommé à l'envers ; autre graine sur les fils ajoutés)
  restaient vertes ; durci par des restes de troupeaux sous l'effectif minimal (vu rouge) ; l'ordre de la somme n'est gardé que par
  l'empreinte du globe. Le test du domaine avec humains (`605fce68`) reste vert quand le bilan est sommé dans l'ordre des mailles au lieu de celui du domaine (petit monde : les sommes tombent juste) ; T0 garde cet ordre.
- **Pas de plateau des meutes** : le critère de coût tenu l'an 2 ne dit rien de l'équilibre ; un an 3 de la seed 82 à 442 s suffisait à le montrer.

**Limites** (`J2-d2.md`, « Ce que j'ai pu manquer », contre-lecture) : le prix de la sphère branchée (`offset_tile` ≈ 8 % du jour, calcul)
et le passage des trois index par cases (`CellIndex`, `pairs_within`, `merge_plan`) sur la position 3D, faux sur la sphère (dette
écrite) ; la neige et la pluie du jour ; le réveil et les humains (`REV`) ; la VM à deux processeurs ; un an 3 sur une seule seed ; le
mouvement du gibier vers la mer (`SPM`, non mesuré) ; l'équilibre mesuré sur deux seeds seulement.

## Vérification — la côte rectiligne de la seed 1845444836 (2026-12-18, générateur `9cca1c2d`)

Signalée par le défilé (`docs/domaines/interface/chantiers/DEF.md`, « Notation neutre ») : une côte ouest nord-sud vers 11° E, sur ≈ 40° de latitude, où le désert touche la mer. Sonde jetable (continentalité c, multiplicateur du relief, octaves, le long des parallèles de −25° à 25°, pas de 0,25°) et lecture de la carte `globe_1845444836_eqr.png` ligne par ligne.
- **Pas une couture** : les arêtes des faces équatoriales sont à ±45° de longitude ; 11° E est à l'intérieur de la face 0.
- **Pas un saut** : c est continu à travers la côte (pente ≈ 0,02 par degré à l'équateur) ; la côte de la carte suit son contour c = 0 (10,7° E à l'équateur, 11,4-11,8° vers 11-14° N, 12,5° vers 11-14° S : elle ondule de 2°).
- **Pas une zone calme** (hypothèse réfutée) : le facteur de rugosité sur la côte va de 0,15 à 1,34 selon la latitude ; le relief n'y ondule la côte que de 1-2°, comme ailleurs.
- **Lecture** : une forme de hasard du champ des continents (longueur d'onde ≈ 1,15 rayon, ≈ 66° d'arc), dont un contour peut rester droit sur 40° ; le désert jusqu'à la mer est une côte ouest sous l'alizé, sous le vent du continent (Namib, Sahara atlantique). Le désert chaud jusqu'à l'équateur, second constat de l'agent, relève du climat vrai (J2-c).
- **Ce que la vérification ne couvre pas** : une seule seed ; une tendance des contours de c à s'aligner sur les axes du réseau du simplex (méridiens) n'est pas mesurée sur le lot de 40.
