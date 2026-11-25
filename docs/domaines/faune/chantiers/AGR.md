# AGR — la voie B de la nature : agrégée loin des humains, individuelle près d'eux

Ouvert le 2026-11-24 (`docs/CADRAGE.md` §28, `docs/ARCHITECTURE.md` §5, clôture de `VOA.md`).
Type : **coût et modèle** (règle 9 : classer). Le coût d'abord (la cible de §27.2), puis l'écart que l'agrégat
introduit dans ce qu'un humain perçoit (règle 10 : le périmètre de simulation ne doit pas changer ce qu'il perçoit ;
BRIEF §2.5 : ni dépendre de qui regarde — **le regard du spectateur ne réveille rien**).

## Référence et cible
- **Cible** (CADRAGE §27.2) : 1 an simulé par jour réel avec quelques centaines d'humains ; la nature du globe
  (≈ 340 000 km²) en un tiers du pas, **≤ 3,3 s par pas sur la VM** (≈ 1,4-1,6 s sur la Pi, conversion ×2,1-2,4).
- **Règle G.4** (ARCHITECTURE §5) : on ne garde l'individuel que là où l'agrégé fausserait une décision humaine.

## Ce qui existe déjà (lu dans le code, `crates/sim/src/field.rs`, `crates/sim/src/sim/champ.rs`)
La voie B est **à moitié construite** depuis CHA-5 (2026-11-08), pour les herbivores :
- **Le champ par maille de 2 km** : une maille est vivante (troupeaux) ou dormante (un `Herd` par espèce et un stock
  de fourrage), d'un bloc. Réveil quand son centre passe à moins de `wake_radius` = bord de la faune (8 km) + demi-
  diagonale (≈ 9,4 km) d'un humain ; sommeil au-delà de `sleep_radius` = 16 km. Seuls les humains réveillent.
- **Le rejeu est paresseux** : une maille dormante est rejouée **à la demande** (réveil, dépôt d'un égaré), jour par
  jour, **tick par tick** (24 par jour), avec `Rangeland::grow_day` et `herd_life_tick` : les mêmes lois que les
  troupeaux vivants, sans déplacement. Une maille jamais vue est créée au jour 0 et rejouée depuis.
- **Écart déjà mesuré sans loups** (CHA-5, A0) : l'agrégat suit la somme des troupeaux en forêt (±1 %), −7 à −24 %
  en taïga limitante sur 7-9 têtes (discrétisation à l'extinction).
- **Limites écrites** : **mailles dormantes sans loups** (décision de l'utilisateur, 2026-11-08 : « un couple
  proie-prédateur ne se grossit pas ») ; renne dormant immobile. Les meutes restent des entités ; l'immigration des
  meutes s'ancre sur un troupeau vivant.

Ce qui manque à la voie B, par rapport à ARCHITECTURE §5 : (1) le coût de l'agrégat et du réveil n'est pas mesuré ;
(2) les prédateurs n'existent pas loin des humains ; (3) la flore partout n'est pas mesurée (le stock de fourrage de
la maille est déjà là).

## Ordre proposé
1. **AGR-0, le coût de la voie B telle qu'elle est** (observation seule, aucun comportement changé) :
   a. le **rejeu d'une maille** : ns par maille-jour, et le **réveil** d'une maille dormante depuis D jours
      (1, 30, 365, 3 650) et d'une maille jamais vue sur un monde de Y ans ;
   b. la **surface individuelle** par bande (mailles vivantes, au départ et après des mois de marche) et le coût
      d'un pas avec 1, 5 et 20 bandes.
2. **AGR-1, l'écart agrégé / individuel avec loups**, sur les blocs de L50 (forêt et taïga, 4 seeds, 50 ans) : le
   gibier de l'agrégat (sans loups) contre celui des troupeaux avec loups (sorties de L50 sur la Pi, `bcb8ca5`) ;
   la grandeur qui compte pour un humain : têtes par km² à son arrivée, et loups rencontrés.
3. Selon AGR-1, **les loups loin des humains** (question de vision, plus bas) — pas avant la mesure.
4. Le banc VOA à 100 000 km² (débat de VOA, point 6) : **proposé à l'abandon** (question plus bas).

## AGR-0 — prédictions (écrites avant)
- **a. Rejeu** : un `herd_life_tick` par espèce présente (1 à 3) et par tick, plus `grow_day`, `spring`,
  `photo_day` une fois par jour : **3 à 20 µs par maille-jour** sur la Pi. Le globe a ≈ 85 000 mailles de 4 km² ;
  rejouées **toutes, chaque jour**, elles coûteraient 0,25 à 1,7 s par jour simulé, soit **11 à 70 ms par pas**
  (≈ 1 à 5 % du budget). Réfuté si > 50 µs par maille-jour.
- **Réveil** : linéaire en D, sans saut : ≈ 0,1 à 0,7 s pour une maille endormie depuis 100 ans (36 500 jours). Une
  bande qui marche en pays neuf réveille ≈ 5 à 20 mailles par jour : sur un monde de 100 ans, **plusieurs secondes
  par jour**, concentrées sur le premier tick du jour. Si c'est vérifié, le rejeu paresseux est le mauvais choix
  sur un monde vieux : un rejeu **quotidien de toutes les mailles** (même fonction, même trajectoire au bit près,
  puisqu'aucun tirage ne dépend du moment du rejeu) coûte moins et lisse le pas.
- **b. Surface individuelle** : ≈ 70 mailles (≈ 280 km²) par bande immobile, jusqu'à ≈ 200 (≈ 800 km²) avec une
  bande qui marche (hystérésis 9,4 → 16 km). À 13-14 µs/km²-h (VOA, Pi) : **4 à 11 ms par pas et par bande** ;
  20 bandes séparées : 80 à 220 ms sur la Pi, **≈ 0,2-0,5 s sur la VM**, sous le budget de 3,3 s. Réfuté si une
  bande garde plus de 400 mailles vivantes ou si le coût par km² vivant dépasse 20 µs/km²-h.
- **Régime** : un an de jeu, été et hiver (le rejeu d'hiver touche moins de naissances) ; forêt tempérée et taïga ;
  seeds 42, 7, 1337, 2024 pour le rejeu (coût, pas effectifs : une seed suffirait, quatre pour la dispersion).
- **Seuil de décision** : si a et b tiennent, **la voie B tient la cible de coût sans rien construire de neuf** et
  le chantier porte ensuite sur l'écart (AGR-1) ; si le réveil dépasse 1 s par jour de jeu sur un monde de 10 ans,
  passer au rejeu quotidien (un changement au bit près, test de rejeu).

## Questions à l'utilisateur (2026-11-24)
1. **Le banc à 100 000 km² de nature individuelle** : dans la voie B, la nature individuelle ne couvre que les
   abords des bandes (≈ 300 à 800 km² chacune) ; le banc mesurerait un régime où le monde ne tournera pas.
   Recommandé : l'abandonner, et mesurer AGR-0 à la place. — **Accepté** (2026-11-24), avec un pré-mortem par le
   contradicteur sur la crainte de l'utilisateur : « le monde et la nature ne vivent qu'à côté des humains ».
2. **Les loups loin des humains** (après AGR-1) : aujourd'hui, aucun ; il faudra choisir entre accepter l'écart,
   des loups agrégés (une septième tentative de grossir le couple, spatiale cette fois), ou des meutes restées
   individuelles qui chassent dans les comptes des mailles dormantes. À trancher sur la mesure, pas maintenant.

## Débat (2026-11-24, pré-mortem, premier tour)
Sur la crainte de l'utilisateur. Références vérifiées dans le code (`field.rs`, `champ.rs`, `fire.rs`).
1. **La crainte est fondée.** Une maille dormante est une boîte fermée : fourrage et démographie seulement ; ni
   déplacement ni échange entre mailles, une espèce éteinte n'y revient jamais (`field.rs:290`), le renne ne migre
   pas, aucun prédateur ; le rejeu étant paresseux, une maille lointaine n'a même pas d'état à jour. Loin des
   humains, la nature est un tableur, pas un paysage. — **Retenu** : question de vision **avant** AGR-0.
2. **Paresseux ou quotidien n'est pas qu'un choix de coût** : l'équivalence au bit près ne tient que parce que les
   mailles n'interagissent pas ; toute vie entre mailles (dispersion, migration, feu, prédateurs) demande un rejeu
   quotidien de tout le globe. — **Retenu** : AGR-0 chronomètre d'emblée le rejeu quotidien du globe.
3. **Le prix d'un rejeu peut être dominé par le monde** : `habitat()` lit 16 biomes à chaque rejeu, `grow_day` lit le
   pâturage chaque jour. — **Retenu** : AGR-0 décompose (monde, fourrage, démographie) et mesure aussi une maille sans
   gibier (l'autre bout).
4. **« Loups rencontrés » vaut zéro par construction dans l'agrégat** ; L50 est une boîte biaisée (×4 : loups −31 à
   −51 %). — **Retenu** : AGR-1 visera le délai et la densité des meutes autour d'une bande arrivée en pays neuf,
   4 seeds, contre une meute pour 50-65 km².
5. **L'écart en taïga (−7 à −24 %) vient de 2 ans** ; sans recolonisation, les habitats pauvres peuvent se vider
   maille par maille sur 100 ans. — **Retenu** : l'agrégat seul, 100 ans, 4 seeds, part des mailles vides par biome.
6. **Le bord ne fuit que dans un sens** (un égaré est versé dans une maille dormante, rien n'en revient). —
   **Retenu** : compteurs `slept` / `woke` au bord, gibier à 6-9 km d'une bande immobile contre une boîte sans bord.
7. **13-14 µs/km²-h est la densité du banc** ; à l'équilibre en forêt, plus dense et plus de meutes. — **Retenu** :
   AGR-0b aussi à la densité de L50.
8. **Le pic au réveil compte plus que la moyenne** (la loupe le subit). — **Retenu** : distribution des temps par
   pas, p99 et maximum.
- **Voisin hors de la voie B** : le feu naturel n'est tiré **qu'autour des humains** (`fire.rs:230-244`, un départ
  près d'un habitant) ; il enfreint déjà « la nature reste la nature » (règle 10). Vaut dans les deux voies.
- **Pistes** : (a) un rendu individuel tiré de la densité pour le spectateur, sans rien simuler (territoire web) ;
  (b) une nature agrégée vivante, rejouée chaque jour, avec des flux entre mailles (dispersion, migration du renne,
  feu par surface et par climat), chacun en chantier séparé, au bit près quand ses flux sont à zéro ; (c) des meutes
  individuelles partout chassant dans les comptes des mailles (≈ 6 000, déduit), avant tout couple agrégé.

## Décisions de l'utilisateur (2026-11-24, après le pré-mortem)
1. **Une nature agrégée vivante** : toutes les mailles du globe rejouées chaque jour, et des échanges entre mailles
   construits un par un, chacun en chantier séparé (dispersion et recolonisation, migration du renne, feu naturel par
   surface et par climat, loups). L'individuel reste près des humains.
2. **Le regard** : loin des humains, le spectateur voit des **bêtes tirées de la densité** de la maille, toujours les
   mêmes pour tous, sans que rien ne remonte dans la simulation (travail de la session web, quand la maille est à
   jour).

## Ordre révisé (2026-11-24)
1. **AGR-0, le coût** (observation seule) : le rejeu **quotidien** de toutes les mailles d'une grande surface,
   décomposé (monde, fourrage, démographie), une maille sans gibier à l'autre bout ; le réveil après D jours ; la
   surface individuelle par bande (densité du banc et de L50) ; la distribution des temps par pas (p99, maximum).
2. **AGR-1, le rejeu quotidien** à la place du paresseux : au bit près (aucun tirage ne dépend du moment du rejeu),
   validé par un test de rejeu ; l'agrégat seul sur 100 ans, 4 seeds, part des mailles vides par biome (point 5) ;
   les flux au bord (point 6).
3. **Les échanges entre mailles**, un chantier chacun, ordre à proposer à l'utilisateur après AGR-1 : dispersion et
   recolonisation, migration du renne, feu naturel (voisin déjà faux dans les deux voies), loups (mesure du point 4).
4. **Le rendu tiré de la densité** : message à la session web quand l'état des mailles est servi.

## AGR-0 — premier essai (Pi, `9df093c`, binaire `out/bin/agr/cout_champ-9df093c` ; seed 42, carré de 20 km, 100 mailles, jours 1-30 depuis le jour 0, hiver)
| | µs par maille-jour |
|---|---|
| rejeu quotidien | **2 811** |
| dont facteur d'habitat (16 biomes lus au monde à chaque rejeu) | **2 807** (≈ 175 µs par biome) |
| dont pousse et saison (pâturage en cache) | 0,5 |
| dont démographie et reste (différence) | 3,3 |
- **Réveil d'une maille jamais vue** : 8,7 ms à 1 et 30 jours (la création : sol, pâturage, habitat), 9,8 ms à
  365 jours, **29 ms à 3 650 jours** (max 117) : ≈ 5,5 µs par jour rejoué au-delà de la création.
- **Lecture** : la prédiction « 3 à 20 µs par maille-jour » tient **pour le modèle** (≈ 3,8) ; elle est réfutée pour
  le rejeu tel qu'écrit, que domine la lecture du monde (pré-mortem point 3). Rejouées chaque jour sans cache, les
  85 000 mailles coûteraient 239 s par jour simulé (10 s par pas) ; le facteur d'habitat est pur de la maille et de
  l'espèce : **le mettre en cache** est un levier au bit près, à faire seul (AGR-0c), avant la série complète.

## AGR-0b — la surface individuelle par bande, lue dans les sorties existantes (L50-H, Pi, code de `bcb8ca5`, `out/l50h/*.err`, lignes `MEM`, un relevé par mois sur 50 ans)
Une bande au départ (devenue un ou plusieurs clans), tempéré et froid × seeds 42, 7, 1337, 2024 ; mêmes rayons de réveil
et de sommeil qu'aujourd'hui.

| run | mailles vivantes : moyenne | min | max |
|---|---|---|---|
| froid 1337 / 2024 / 42 / 7 | 160 / 184 / 182 / 240 | 115-121 | 207 / 320 / 304 / 428 |
| tempéré 1337 / 2024 / 42 / 7 | 187 / 173 / **441** / 157 | 117-164 | 485 / 235 / **685** / 207 |

- **Prédiction réfutée dans sa lettre** : ≈ 70 mailles à l'arrêt, ≈ 200 en marche, réfuté au-delà de 400. Le minimum
  est déjà de 115-164 mailles (460-660 km² : la bande ne reste pas sur un point) ; la moyenne 157-441 (630-1 760 km²) ;
  tempéré 42 dépasse 400 en moyenne et atteint 685 (2 740 km² ; plusieurs clans écartés, à vérifier).
- **Coût** à 13-14 µs/km²-h (VOA, densité du banc, Pi) : **8 à 25 ms par pas et par bande en moyenne, jusqu'à 38 ms** ;
  20 bandes : 0,17-0,5 s sur la Pi, **≈ 0,4-1,2 s sur la VM en moyenne**, sous les 3,3 s, avec une marge qui fond à la
  densité de l'équilibre (point 7 : ×1,2-2,5 en troupeaux) et si les clans se dispersent.
- **Hypothèse non mesurée** : « quelques centaines d'humains » = 10 à 20 bandes séparées ; des bandes voisines partagent
  leurs mailles (le coût baisse).

## AGR-0c — le facteur d'habitat en cache (`26bd256`)
Pur de la maille et de l'espèce, lu une fois. **T0 identique 9/9** (`out/j0/v_26bd256/verdict.txt`, Pi).

## AGR-0 — mesuré (Pi, `c868a63`, binaire `out/bin/agr/cout_champ-c868a63`, sorties `out/agr/s1-*.txt`)
Carré de 100 km autour du foyer tempéré de référence (2 500 mailles), toutes dormantes, rejouées chaque jour du jour 1
au jour 365 (toutes les saisons) ; sans loups, sans échanges entre mailles (le modèle d'aujourd'hui).

| seed | mailles avec gibier | jour 1 (le cache d'habitat se remplit) | jour ordinaire : médiane / p99 | µs par maille-jour (hors jour 1) | globe (85 000 mailles) |
|---|---|---|---|---|---|
| 42 | 2 338 | 6,6 s | 5,6 / 6,1 ms | **2,3** | 192 ms par jour · **8,0 ms par pas** |
| 7 | 2 500 | 9,8 s | 7,3 / 7,6 ms | **3,0** | 251 ms · **10,4 ms** |
| 1337 | 1 231 | 3,5 s | 3,8 / 4,2 ms | **1,5** (3,1 par maille à gibier) | 129 ms · **5,4 ms** |
| 2024 | 2 500 | 7,2 s | 6,2 / 6,3 ms | **2,5** | 210 ms · **8,7 ms** |

- **Rejeu quotidien** : 1,5 à 3,0 µs par maille-jour, ≈ 3 par maille qui porte du gibier, presque tout en démographie
  (pousse et saison 0,6). Le jour ordinaire est plat (p99 ≈ médiane + 8 %) : pas de pic aux naissances. Le globe
  rejoué chaque jour coûte **5 à 10 ms par pas sur la Pi** (≈ 0,3 % du budget de 3,3 s sur la VM), ou 0,13-0,25 s
  d'un coup s'il est rejoué sur un seul pas. Prédiction (3 à 20 µs, 11 à 70 ms par pas) : **réfutée par le bas**.
- **Une fois par monde** : créer les mailles et lire leur habitat, ≈ 8,7 ms par maille, **≈ 12 min pour le globe sur
  la Pi** (la lecture du monde : `worldgen.biome` ≈ 175 µs). À faire à la création du monde ou à garder dans
  l'instantané.
- **Réveil paresseux** d'une maille jamais vue : 8,7 ms (création) + ≈ 2,6 à 5 µs par jour rejoué ; 19 à 26 ms à
  10 ans (max 117 ms). Sur un monde de 100 ans : ≈ 0,1-0,2 s par maille, ≈ 1-4 s par jour pour une bande qui avance.
  **Le rejeu quotidien supprime ce pic** et coûte moins que lui dès qu'une bande réveille quelques mailles par jour :
  la vision (CADRAGE §29) et le coût vont dans le même sens.
- **Effectifs sur un an** (gratuit, sans loups ni échanges) : aucune maille vidée (4/4) ; têtes du carré −3 à +5 %.
  Un an ne dit rien de l'extinction maille par maille (point 5) : à mesurer sur 100 ans en AGR-1.
- **Seuil** (écrit avant) : a et b tiennent ; **la voie B tient la cible de coût** : nature agrégée du globe ≈ 10-25 ms
  par pas sur la VM, nature individuelle de 20 bandes ≈ 0,4-1,2 s (AGR-0b) ; les humains restent l'autre poste.

### Ce que j'ai pu manquer
- **Les échanges entre mailles ne sont pas là** : dispersion, migration, feu, loups ajouteront leur coût au rejeu
  quotidien ; une dispersion vers 4 voisines est de l'ordre d'une démographie, les loups agrégés inconnus.
- **Un seul carré tempéré** autour du foyer de référence ; taïga, toundra, steppe, désert non distingués ; le globe
  réel (J2) aura d'autres proportions de mailles à gibier.
- **La surface individuelle** vient de runs d'une bande ; 10 à 20 bandes est une hypothèse.
- **Contre-lecture** : reportée à la fin d'AGR-1 (le premier jalon qui change le modèle).

## AGR-0d — le champ seul sur 100 ans (pré-mortem point 5) : prédictions (écrites avant)
Banc `cout_champ` (`35e2402`), carré de 40 km (400 mailles), 36 500 jours, tempéré et froid × seeds 42, 7, 1337, 2024 ;
sans loups ni échanges entre mailles (le modèle d'aujourd'hui) ; grandeur : la part des mailles à gibier au jour 0 qui
n'en ont plus, année par année.
- Tempéré : **moins de 2 %** de mailles vidées à 100 ans (gibier tenu par le fourrage, comptes de dizaines de têtes).
- Froid : **0 à 20 %** (comptes de quelques têtes en taïga limitante, A0 : −7 à −24 % sur 7-9 têtes en 2 ans).
- La vidange, si elle existe, **ne se retourne jamais** (aucune recolonisation, par construction) : la courbe est
  monotone.
- **Seuil** : 5 % de mailles vidées dans une scène suffit à mettre la dispersion et la recolonisation **en tête** des
  échanges entre mailles.

## AGR-0d — mesuré (Pi, `35e2402`, binaire `out/bin/agr/cout_champ-35e2402`, sorties `out/agr/c100-*.txt` ; 4 runs en parallèle)
| scène · seed | mailles à gibier, jour 0 → an 100 | têtes /km² de mailles à gibier : an 1 / 10 / 25 / 50 / 100 |
|---|---|---|
| tempéré 42 / 7 / 1337 / 2024 | 396 / 400 / 215 / 400 → **inchangé** | 42 → 71 / 40 → 47 / 40 → 79 / 42 → 52 au pic (an 50) ; an 100 : 53 / 40 / 58 / 44 |
| froid 42 / 7 / 1337 / 2024 | 400 / 400 / 137 / 400 → **inchangé** | 11 → 41 / 11 → 42 / 9 → 31 / 11 → 35 au pic (an 50) ; an 100 : 35 / 36 / 29 / 32 |

- **Prédictions** : tempéré < 2 % tenu (0 %, 4/4) ; froid 0-20 % tenu par le bas (0 %, 4/4). **Seuil non franchi** :
  sans loups, aucune maille ne se vide en 100 ans ; la recolonisation n'est pas urgente **pour ce modèle**.
- **Ce que la grandeur ne voit pas** : le compte est par maille, pas par espèce (une espèce peut disparaître d'une
  maille où une autre reste) ; les loups, quand ils viendront, sont justement ce qui peut vider une maille.
- **Densités de l'agrégat sans loups** (an 50) : tempéré 47-79 têtes /km², froid 31-42 ; L50 avec loups (individuel,
  décennie 5) : forêt 19-67, taïga 9-30. L'agrégat est au haut de la fourchette ou au-dessus : indication pour AGR-1,
  pas une mesure de l'écart (scènes différentes : boîte de forêt contre carré autour d'un foyer).
- **Constaté sans prédiction** : creux communs aux 8 runs aux ans 25 et 100 (relevés à la même date de l'année), pics
  aux ans 50 et 75 ; non expliqué (climat d'une année à l'autre ? à lire si cela compte).
- **Coût** : 2,5 à 5,4 µs par maille-jour sur 100 ans (4 runs en parallèle sur la Pi), contre 1,5-3,0 seul : la
  contention, ou des comptes plus grands ; l'ordre de grandeur tient (globe ≈ 10-20 ms par pas).

## Débat (2026-11-24, contre-lecture d'AGR-0, second tour)
1. **Le globe à 5-10 ms par pas est extrapolé** de 2 500 à 85 000 mailles (caches en `BTreeMap` sans borne, mémoire non
   relevée ; 2,5-5,4 µs en parallèle contre 1,5-3,0 seul, cause non tranchée). — **Retenu** : `cout_champ` à 580 km
   (85 000 mailles), 30 jours, pic de mémoire résidente.
2. **« 20 bandes, 0,4-1,2 s » est sous-estimé trois fois** (surfaces d'avant CAMP, bandes alors bloquées ; densité du
   banc ; 20 bandes supposé), et le pas entier avec 500 humains touche le budget. — **Retenu** : la conclusion devient
   « le champ agrégé tient la cible ; le pas entier, probable, non mesuré » ; relire les mailles vivantes sur des runs
   postérieurs à CAMP.
3. **Le banc n'imprime pas le chiffre de la table** (moyenne avec le jour 1 ; « hors jour 1 » recalculé à la main). —
   **Retenu** : le banc imprimera les deux.
4. **AGR-0d ne pouvait presque pas voir de vidange** (comptes de 30-80 têtes /km², loin des 7-9 de la discrétisation ;
   compte par maille ; ni toundra ni lisière de désert). — **Retenu** : la conclusion se restreint à « ce modèle sans
   loups ne se vide pas » ; grandeur par espèce et par maille, aux deux bouts, avec les loups.
5. **Les creux communs aux ans 25 et 100 ont une autre explication** : les 8 runs partent du même état sans structure
   d'âge (écho de cohorte en phase). — **Retenu, sans urgence** : fourrage annuel d'une maille sur 100 ans et départ
   décalé de 180 jours sur 2 seeds.
6. **Sur un plan infini, l'ensemble des mailles créées dépend du chemin des humains** : tout échange entre mailles
   aurait un bord fixé par qui est passé où (BRIEF §2.5, règle 10). Les deux options posées à l'utilisateur le
   gardent. — **Retenu** : troisième option, **un domaine fini fixé sans les humains** (le « monde de développement »
   du BRIEF §2.2), créé au jour 0 et rejoué chaque jour, bords fermés ; plus de chemin paresseux ; J2 n'en change que
   la forme. Posée à l'utilisateur.
7. **Le feu naturel** : une chance globale par jour (0,1), placée près d'un humain tiré au hasard (`fire.rs:61`,
   `fire.rs:230-244`) ; avec 20 bandes, chacune voit vingt fois moins de feux. Défaut actuel, hors d'AGR. — **Retenu** :
   à corriger seul, en chantier à part ; posé à l'utilisateur.
8. **L'ordre des échanges se règle par contraintes** : la recolonisation au plus tard avec les loups ; les loups avant
   le rendu tiré de la densité (sinon le spectateur voit 47-79 têtes /km² au loin) ; la migration du renne en dernier.
   — **Retenu**.

## Décisions de l'utilisateur (2026-11-24, après la contre-lecture)
1. **Un domaine fini fixe avant J2** : un monde de développement à bords fermés, fixé sans les humains, toutes ses
   mailles créées au jour 0 et rejouées chaque jour ; plus de chemin paresseux ; J2 n'en changera que la forme.
   AGR-1 devient ce domaine.
2. **Le feu naturel** : un chantier séparé (FNA, domaine `monde`), après AGR-1, sur le domaine fini.

## Ordre révisé (2026-11-24, soir)
1. **AGR-1, le domaine fini** : sa règle (taille, forme, où), la création au jour 0, le rejeu quotidien, les bords
   fermés ; le banc à la taille du domaine (points 1 et 3 : 85 000 mailles, mémoire, jour 1 séparé).
2. **FNA**, le feu naturel par surface, climat et saison.
3. **Les loups loin des humains**, avec la recolonisation au plus tard en même temps ; puis le rendu tiré de la
   densité (session web) ; la migration du renne en dernier (contre-lecture, point 8).

## AGR-1 — le domaine fini : ce que disent le code et les sorties (2026-11-24)
- **Le monde est un plan infini** (`world.rs:4`, latitude périodique en y, `latitude.rs:1`) ; le champ crée une maille
  à la première visite (`field.rs`, `dormant_through`). L'océan existe déjà comme tuile : `WATER` sans `FRESH_WATER`,
  infranchissable et non potable (`tile.rs:85-91`).
- **Les deux scènes sont loin l'une de l'autre** : foyers froid et tempéré d'une même seed à 300-700 km (camps de
  L50-H, seed 42 : (1 741, 2 447) km contre (1 499, 2 080) km). Un domaine par scène, pas un pour les deux.
- **Jusqu'où vont les bandes en 50 ans** (L50-H, Pi, code de `bcb8ca5`, `out/l50h/*.camps.csv`, distance maximale d'un
  camp au premier camp) : froid 1337 / 2024 / 42 / 7 : 43 / 30 / 34 / 71 km ; tempéré 1337 / 2024 / 42 / 7 : 80 / **183** /
  84 / 35 km. Mailles créées sur 50 ans (dernière ligne `MEM`, vivantes + dormantes) : 576 à 6 098 (2 300 à 24 400 km²).
  Un carré de 100 km autour du foyer en contient 4 sur 8, de 200 km 7 sur 8 ; sur des siècles, toute bande touchera le
  bord : le bord est un comportement à choisir, pas un cas rare.
- **Coût de création** (AGR-0, Pi) : 8,7 ms par maille, presque tout en lectures de `worldgen.biome` (≈ 175 µs) aux
  mêmes 16 points d'échantillon, lus trois fois (création, fourrage initial, habitat). 10 000 mailles : ≈ 90 s sur la
  Pi, ≈ 3-3,5 min sur la VM, à chaque départ de scène ; en mode débogage (tests), bien plus. Levier au bit près : lire
  les 16 biomes une fois (÷ 3 attendu).
- **Le rejeu quotidien devrait être au bit près** du paresseux : un rejeu ne dépend que de l'état de la maille et du
  jour (tirages par maille et par tick, `zone_rng`) ; le réveil rejoue jusqu'à la veille, le dépôt jusqu'au jour.
  À vérifier par le témoin T0 (`out/j0/verif.sh`).

## Décisions de l'utilisateur (2026-11-24, CADRAGE §31)
Le bord est la mer (une île) ; 200 × 200 km ; un carré aligné sur les mailles ; centré sur le foyer, un domaine par scène.
La mer est un bord, pas un climat : l'intérieur garde le terrain d'aujourd'hui (CADRAGE §31.5).

## AGR-1 — découpe (un changement, une chose)
1. **AGR-1a, les 16 biomes d'une maille lus une fois** (création, fourrage initial, habitat) : coût seul, au bit près ;
   T0 identique attendu ; création ÷ 2,5 à 3,5 attendue (8,7 → 2,5-3,5 ms par maille sur la Pi).
2. **AGR-1b, le domaine et le rejeu quotidien** : un domaine de 100 × 100 mailles centré sur la maille du foyer ;
   toutes ses mailles créées au jour 0 et rejouées chaque jour (le chemin paresseux reste pour un monde sans domaine :
   les tests). Au bit près sur les humains et les troupeaux vivants (T0 identique attendu) ; seule change la date du
   dernier rejeu des mailles lointaines.
3. **AGR-1c, la mer au-delà du bord** : change le monde ; témoins refaits. Question ouverte : la mer humidifie-t-elle
   l'intérieur ? L'humidité remonte le vent sur ≈ 160 km (`humidity.rs`) en lisant l'altitude : une mer posée dans
   l'altitude rend l'île plus humide jusqu'au cœur du domaine (réel, mais tout le terrain et peut-être le foyer changent) ;
   posée seulement dans la classification (eau, biome), elle ne change rien à l'intérieur (un bord, pas un climat).

## AGR-1b — prédictions (écrites avant)
Changement : un domaine de 100 × 100 mailles (200 km) centré sur la maille du foyer, posé par `scenario::reference` ;
toutes ses mailles créées au jour 0, rejouées chaque jour jusqu'à la veille (au début du jour, après la passe du champ).
Le chemin paresseux reste (mailles hors domaine, mondes sans domaine) ; aucune mer encore (AGR-1c).
- **Au bit près** : un rejeu ne dépend que de l'état de la maille et du jour ; le réveil rejoue jusqu'à la veille, le
  dépôt jusqu'au jour. **T0 identique 9/9** (le témoin hache humains, troupeaux et meutes vivants ; une maille réveillée
  dans les 90 jours y entre). Réfuté par une seule différence.
- **Création du domaine** (Pi, après AGR-1a) : 25 à 35 s pour 10 000 mailles (2,5 à 3,5 ms par maille). Réfuté si > 60 s.
- **Rejeu quotidien** : 15 à 30 ms par jour simulé sur la Pi (1,5 à 3 µs par maille-jour, AGR-0), soit ≤ 1,3 ms par pas.
  Réfuté si > 100 ms par jour.
- **Mémoire** du champ et de ses caches pour 10 000 mailles : < 20 Mo. Réfuté si > 50 Mo (pic résident relevé).
- **Seuil** : T0 identique et coûts dans les fourchettes → AGR-1c (la mer). Une différence de T0 → chercher la cause
  avant tout (le rejeu dépendrait du moment).

## AGR-1a — mesuré (Pi, `8fedc25` contre `35e2402`, `out/agr1/a-*.txt` ; seeds 42 et 7, carré de 40 km, 400 mailles, 30 jours)
- **T0 identique 9/9** (`out/j0/v_8fedc25/verdict.txt`).
- **Création** : 5,9 → **3,1 ms par maille** ; le premier jour de rejeu (qui remplissait le cache d'habitat) : 95-108 →
  2,3-2,6 µs par maille-jour en moyenne sur 30 jours. Création et premier jour ensemble : ≈ 8,7 → **3,1 ms** (÷ 2,8) ;
  prédiction (2,5-3,5 ms) **tenue**. Le reste est la lecture des 16 biomes (≈ 2,8 ms) : un domaine de 10 000 mailles
  coûtera ≈ 31 s sur la Pi au départ.

## AGR-1b — mesuré (Pi, `e0444d1`, binaire `out/bin/agr/cout_champ-e0444d1`, sorties `out/agr1/b-*.txt` ; domaine de 200 km, 10 000 mailles, 60 jours, runs l'un après l'autre)
- **T0 identique 9/9** (`out/j0/v_e0444d1/verdict.txt`) ; tests `se_rejoue_au_bit_pres` (2) et `domaine_fini` verts en
  release. Le test `domaine_fini` échoue quand le rejeu quotidien est neutralisé (maille non à jour).

| scène · seed | mailles à gibier | création | jour de rejeu (moyenne / p99 / max) | µs par maille-jour | pic résident du processus |
|---|---|---|---|---|---|
| tempéré 42 | 8 873 | 30,5 s | 22,7 / 23,0 / 25,1 ms | 2,27 | 10,3 Mo |
| tempéré 7 | 10 000 | 30,5 s | 35,3 / 35,7 / 38,9 ms | 3,53 | 11,0 Mo |
| tempéré 1337 | 4 342 | 30,3 s | 14,1 / 14,3 / 15,3 ms | 1,41 | 7,5 Mo |
| tempéré 2024 | 9 473 | 30,5 s | 24,6 / 24,9 / 27,5 ms | 2,46 | 10,6 Mo |
| froid 42 | 10 000 | 30,4 s | 30,0 / 30,4 / 33,3 ms | 3,00 | 11,0 Mo |

- **Prédictions** : création 25-35 s **tenue** (30,3-30,5 s) ; rejeu 15-30 ms par jour **tenu en ordre de grandeur**
  (14-35 ms, sous le seuil de réfutation de 100 ms ; ≤ 1,5 ms par pas) ; mémoire < 20 Mo **tenue** (pic de tout le
  processus ≤ 11 Mo). Le jour 1 ne coûte plus que 10 % de plus (le cache d'habitat se remplit de biomes déjà lus).
- **Ce que coûte le domaine à une scène** : ≈ 30 s au départ sur la Pi (≈ 1 min 10 sur la VM, conversion ×2,1-2,4),
  plus le rattrapage du jour de départ (135 jours × 10 000 mailles × 1,4-3,5 µs ≈ 2-5 s), puis ≈ 1 ms par pas.
- **Tests de la bibliothèque** : en débogage, la création de 10 000 mailles dépassait 14 min pour un seul test ; ils
  prennent un domaine de 10 × 10 mailles (`scenario::reference_in`), même chemin de code.

## AGR-1c — prédictions (écrites avant)
Changement : `WorldGen` reçoit un rectangle de terres (le domaine, en tuiles) ; au-dehors, l'élévation est celle d'une
mer profonde (−0,5) : océan, `WATER` sans `FRESH_WATER`, infranchissable, non potable. L'humidité lit l'altitude brute
(`AltitudeField`), pas `WorldGen::elevation` : **la mer est un bord, pas un climat** (CADRAGE §31.5). Posé par
`Sim::set_domain`, avant toute tuile matérialisée (les caches purs de sources et de sol sont vidés).
- **Test rouge** : une tuile hors du domaine est de l'océan ; dedans, élévation, biome et humidité au bit près du monde
  sans domaine.
- **T0 identique 9/9** : en 90 jours, aucune bande ni aucun troupeau n'approche à moins de 8 km d'un bord à 100 km du
  foyer (L50-H : 30 à 183 km en **50 ans**). Une différence voudrait dire qu'un cache ou une lecture lointaine (sources,
  immigration des meutes) voit la mer : à expliquer avant tout.
- **Ce qu'AGR-1c ne mesure pas** : les bandes au bord, qui n'arrivent qu'après des années (tempéré 2024 : 183 km en
  50 ans) ; à lire dans la prochaine run longue.

## AGR-1c — mesuré (Pi, `2e19d9e`)
- **T0 identique 9/9** (`out/j0/v_2e19d9e/verdict.txt`) : prédiction tenue. Tests verts : `hors_des_terres_la_mer_dedans_le_meme_terrain`
  (worldgen ; il échoue, 40 points sur 40 hors des terres restés terre, quand le masque est neutralisé) et
  `au_dela_du_domaine_la_mer` (la scène de référence : au-delà du bord, ni franchissable ni potable).
- Une meute immigrée tirée en mer est refusée (`is_valid_pack_site` : tuile franchissable), comme un tirage dans un lac.

## AGR-1 — ce que j'ai pu manquer
- **Le bord n'est pas encore vécu** : T0 dure 90 jours ; aucune bande, aucun troupeau n'approche la côte. Ce que font
  les humains et les troupeaux contre une côte droite (fuite bloquée, chemins, camps) ne se lira que dans la prochaine
  run longue (tempéré 2024 : 183 km en 50 ans).
- **Le client ne voit pas la mer** : il refait le terrain depuis la seed (`protocol::Hello` ne porte que la seed) ; il
  montre de la terre là où la simulation a la mer. Il faut ajouter les terres au protocole (partagé : question à
  l'utilisateur), puis la session web les lit.
- **Un défaut voisin, lu sans être mesuré** : une maille endormie au jour T est datée du soir de T (`FaunaField::sleep`)
  alors que ses troupeaux n'ont vécu que jusqu'à la veille : la démographie d'un jour est sautée à chaque sommeil. Un jour
  par sommeil est petit ; à vérifier si les mailles du bord des bandes s'endorment souvent.
- **Les bancs hors de la scène de référence** (`cout`, `contact`, `cout_nature`, tout `populate` sans `reference`)
  restent sur le plan infini et le champ paresseux.
- **Le coût de départ** : ≈ 30 s sur la Pi, ≈ 1 min 10 sur la VM pour chaque scène (acceptation : 8 scènes ; serveur :
  au démarrage). Le reste est la lecture des biomes (humidité remontée au vent) ; un cache sur disque par seed est
  possible si cela gêne.

## Débat (2026-11-24, contre-lecture d'AGR-1)
1. **« Au bit près » faux en cas d'extinction** : dans un rejeu, le troupeau mort restait dans la maille jusqu'à la fin du
   lot (il mangeait par ses jeunes, `forage_heads`, et décalait le rang des tirages suivants). — **Retenu, confirmé** :
   test `une_extinction_en_cours_de_rejeu_ne_depend_pas_du_lot` rouge (fourrage 108 390,62 d'un coup contre 108 388,55
   jour par jour) ; corrigé : le mort quitte la maille au tick de sa mort, comme un troupeau vivant (`update_herds`).
   Prédiction écrite avant T0 : T0 diffère sur au moins une scène sur 8, jamais avant le jour 135, et d'abord dans la
   colonne faune (une maille réveillée dont une espèce s'est éteinte pendant le rattrapage 0 → 134).
2. **T0 ne voit que le vivant sur 90 jours.** — **Retenu** : le test ci-dessus couvre extinction et lot ; un hachage de
   tout le domaine dans T0 est à ajouter avant FNA (le feu multipliera les extinctions).
3. **Des caches non protégés** (`Rangeland`, habitats) **et le second foyer de `longue` cherché après la mer.** —
   **Retenu** : `set_land` vérifie que `Rangeland` est vide ; `longue` pose le domaine après avoir cherché ses foyers.
4. **Une falaise, pas une côte** (−0,5 : océan sans bande `Coast`) ; **l'immigration des meutes** perd ses tirages
   tombés en mer. — **Retenu comme limite écrite** ; à compter dans la prochaine run longue (tirages refusés selon la
   distance à la côte). Sur une île, d'où viennent les meutes : question pour le chantier des loups.
5. **Le bord comptera** : surface à gibier de 4 342 à 10 000 mailles selon la seed (×2,3), densité contre une côte. —
   **Retenu** : run longue de 50 ans, 4 seeds × 2 scènes, distance des camps à la côte et densité par km² de terre.
6. **Coûts hors régime** (60 jours d'hiver, rattrapage de 135 jours estimé) et **tests du serveur** qui créent le
   domaine complet en débogage (`hub.rs:238`, `inspect.rs:261`). — **Retenu** : `cout_champ` sur les jours 135-500 ; la
   session web passe ses tests sur `scenario::reference_in` (son territoire).
7. **Le jour perdu à chaque sommeil.** — **Retenu** : compté dans la run longue (sommeils par maille et par an).
- **Avant FNA** : un état de végétation par maille sur tout le domaine (au moins la date du dernier brûlis), sinon un
  feu loin des humains ne laisse pas de trace. — **Retenu pour le cadrage de FNA.**

## Correctif du point 1 — mesuré (Pi, `add0029`)
- **T0 identique 9/9** (`out/j0/v_add0029/verdict.txt`) : prédiction (« diffère sur au moins une scène ») **réfutée**.
  Aucune maille réveillée dans les 90 jours n'avait perdu une espèce pendant son rattrapage : dans ce régime (forêt et
  taïga près du foyer, 11 têtes /km² au jour 0, 135 jours), l'extinction en cours de lot est rare. Le défaut est prouvé
  par le test, son effet sur T0 est nul ; il comptera avec le feu (FNA) et les loups, qui tueront des troupeaux.

## T0 voit tout le domaine (contre-lecture d'AGR-1, point 2) : prédictions (écrites avant)
Colonne `domaine`, ajoutée en dernier au témoin (`temoin_j0`) : chaque maille dormante (dernier jour rejoué, fourrage,
troupeaux), la liste des mailles vivantes, le fourrage sur pied (`Rangeland::stocks`) et le bilan du champ. Lecture
seule (deux accesseurs, aucun calcul).
- **Au commit de la colonne** : les neuf premières colonnes identiques à T0 sur 9/9 (la colonne ne fait que lire).
  Réfuté par une seule différence : une lecture qui remplit un cache.
- **La colonne casse sans le correctif du point 1** : la colonne ajoutée sur `add0029^` (troupeau éteint gardé jusqu'à
  la fin du lot) et sur `add0029` (corrigé). Le seul lot long est le rattrapage 0 → 135 du premier jour (ensuite, un
  lot d'un jour). Prédiction : `domaine` diffère **dès le jour 1** sur **au moins 4 scènes sur 8** (10 000 mailles,
  hiver et printemps, petites populations en toundra et en lisière de domaine), et les neuf premières colonnes restent
  identiques entre les deux. Réfuté si 0 scène sur 8 diffère : la colonne n'est alors pas montrée sensible par cette
  voie, et l'on compte les extinctions du rattrapage (troupeaux à 0 tête) pour savoir si c'est elle ou le régime.
- **Seuil** : 9/9 au commit de la colonne et au moins une scène qui diffère entre `add0029^` et `add0029` → T0 est figé
  à nouveau avec la colonne (l'ancien gardé dans `out/j0/t0_avant_domaine`).

## T0 voit tout le domaine — mesuré (Pi, `eeee7f1` ; `add0029^` et `add0029` avec la colonne, `out/j0/dom_*`)
- **Au commit de la colonne : 9/9 identiques** sur les neuf premières colonnes (`out/j0/v_eeee7f1`) : prédiction tenue.
- **`add0029^` contre `add0029` : `domaine` identique sur 9/9, tous les jours** ; neuf premières colonnes identiques aussi.
  Prédiction (« au moins 4 scènes sur 8 ») **réfutée**. Lecture du code : l'ancien code gardait le mort jusqu'à la fin
  du rejeu, et un rejeu quotidien est un lot d'un jour ; la différence existe donc **dès qu'un troupeau dormant
  s'éteint, quel que soit le jour**, pas seulement au rattrapage. Ou bien aucune extinction n'a lieu dans le domaine
  sur 225 jours, ou bien la colonne est aveugle.

### Compteur indépendant : prédictions (écrites avant)
`extinctions_champ` : le même domaine (même foyer), rejoué seul jour par jour depuis le jour 0, sans humains ; troupeaux
dormants, couples (maille, espèce) disparus, plus petit effectif. Un troupeau ne meurt que sous `HERD_MIN` = 1 tête,
après un tirage. Prédiction : **0 disparu jusqu'au jour 225** sur les 8 scènes, plus petit effectif au-dessus de
10 têtes. Réfuté par un seul disparu avant le jour 225 dans une maille restée dormante : la colonne serait alors aveugle,
à chercher avant de figer T0.

### Compteur indépendant — mesuré (Pi, `0a5c8cc`, binaire `out/agr/ext/bin-0a5c8cc`, sorties `out/agr/ext/e_*.csv`)
- **0 disparu jusqu'au jour 225 sur les 8 scènes** (639 à 17 585 troupeaux dormants, le même nombre au jour 0 et au jour
  225) : prédiction tenue. Plus petit effectif 2,78 têtes au jour 0, 2,69 au jour 225, partout : la prédiction
  « au-dessus de 10 têtes » est **réfutée**, sans conséquence (le seuil de mort est 1 tête).
- **Conclusion** : la colonne `domaine` ne bouge pas entre `add0029^` et `add0029` parce qu'aucun troupeau dormant ne
  s'éteint en 225 jours dans ce régime (sans feu ni loups), pas parce qu'elle serait aveugle : le défaut du point 1
  est sans effet sur T0, sur tout le domaine comme sur le vivant. La seconde condition du seuil (une scène qui diffère)
  n'est pas remplie faute d'extinction ; T0 est **refigé quand même** avec la colonne (`out/j0/t0`, à `eeee7f1` ;
  l'ancien dans `out/j0/t0_avant_domaine`), parce que les neuf premières colonnes sont identiques et que la colonne
  lit chaque maille par construction.

### Ce que j'ai pu manquer
- **La sensibilité de la colonne n'est pas montrée par une différence** : elle bouge chaque jour (l'état du domaine
  change), mais aucune paire de codes n'a encore produit un domaine différent avec un vivant identique. La première
  occasion est FNA : un feu loin des humains doit changer `domaine` et laisser les neuf autres colonnes intactes tant
  qu'il ne touche aucun être vivant près d'eux ; c'est le premier test à écrire dans FNA.
- **Le plus petit troupeau dormant a 2,7 têtes** et décroît lentement (−0,09 en 225 jours) : sur 50 ans, des
  extinctions viendront sans feu ni loups ; la run longue les comptera (`extinctions_champ` donne la date des premières).

## Run longue au bord (contre-lecture d'AGR-1, points 4, 5, 7) : plan et prédictions (écrites avant)
**Régime** : `longue`, scène de référence dans son domaine de 200 km (une île centrée sur le foyer), seeds 42, 7, 1337,
2024 × tempéré et froid, départ jour 135, **50 ans**, Pi (4 runs à la fois, ≈ 12 h comme L50-H ; le rejeu du domaine
ajoute ≈ 10 min par run). Instruments ajoutés (observation seule, T0 identique exigé avant de lancer) :
- **A. Les camps et le bord** : le domaine écrit en tête du journal ; distance de chaque camp au bord (Tchebychev au
  carré, lue dans `*.camps.csv`), par an : plus petite distance, part des nuits à moins de 10 km.
- **B. Les sommeils** (point 7) : par an, mailles qui passent de vivantes à dormantes, et le plus grand nombre de sommeils
  d'une même maille ; le jour perdu par sommeil en découle (têtes-jours sautées ≈ têtes endormies × 1 jour).
- **C. Les extinctions dormantes** (`extinctions_champ`, ici dans la run) : couples (maille, espèce) disparus d'une
  maille restée dormante, par an.
- **D. Les meutes tirées en mer** (point 4) : tirages d'immigration de meute qui passent la chance du jour, et parmi eux
  ceux tombés hors des terres (au-delà du bord), par an.
- **E. Le gibier contre la côte** (point 5) : têtes par km² de maille à gibier, dormantes et vivantes, par bande de
  distance au bord (0-10, 10-30, 30-100 km), une fois par an.

Prédictions :
1. **A** : L50-H (code de `bcb8ca5`) : un camp à plus de 100 km du premier sur 1 run sur 8 (tempéré 2024, 183 km). Le
   code a changé depuis et le système est chaotique : **1 à 3 runs sur 8** ont un camp à moins de 5 km du bord en 50 ans,
   plus souvent en tempéré qu'en froid ; **aucune** n'y passe plus de 10 % de ses nuits. Réfuté si 0 ou plus de 4.
2. **B** : une maille se réveille et s'endort quand une bande passe ; **moins de 50 sommeils par an et par run** en
   moyenne, et aucune maille au-delà de 12 par an (une par mois). Le jour perdu pèse alors moins de 0,1 % des
   têtes-jours. Réfuté si une maille dépasse 50 sommeils par an (un battement au seuil de réveil).
3. **C** : sans feu ni loups dans les mailles dormantes, l'effectif minimal décroît de 0,09 tête en 225 jours
   (`extinctions_champ`) ; **0 à 10 extinctions dormantes par run sur 50 ans**. Réfuté au-delà de 100 (une dérive
   démographique, pas des cas isolés).
4. **D** : un tirage tombe à 1-4 km (`PREDATOR_IMMIGRATION_*`) d'un troupeau **vivant**, donc près des humains : hors
   des terres seulement quand une bande campe à moins de 4 km + sa portée du bord. **0 tirage en mer** dans les runs
   sans camp au bord ; quelques-uns au plus dans les autres.
5. **E** : les mailles dormantes n'échangent rien entre elles ; la densité par bande ne dépend que des biomes : **pas
   d'effet de bord** sur les dormantes (écart entre bandes du même ordre que l'écart entre biomes). Près des bandes au
   bord, des troupeaux vivants bloqués par la falaise : non prédit, à lire.

## Débat (2026-11-24, pré-mortem de la run longue au bord)
1. **Aucun seuil de décision** : 12 h pour un constat. — **Retenu** : chaque instrument dit ce qu'il déclenche (plus
   bas, « Seuils ») ; un instrument sans conséquence est retiré.
2. **La run ne garde pas ce dont FNA aura besoin** (le combustible : fourrage de chaque maille, broutée sans loups ; le
   feu actuel près des humains n'est pas compté). — **Retenu** : instantané annuel de chaque maille du domaine (fourrage
   au jour du relevé, minimum et maximum de l'année, têtes par espèce) dans `*.domaine.csv` ; feux comptés (départs,
   tuiles brûlées, premier clan qui l'a). La run devient le témoin de FNA.
3. **A mesure une distance, pas un effet.** — **Retenu en suite conditionnelle** : pour les runs qui approchent le bord,
   une run jumelle sans mer rejouée jusqu'au premier jour où elles diffèrent (le premier effet du bord, compteur exact).
   Le domaine sans mer demande un réglage d'observation ; écrit quand une run approche.
4. **B estime par une formule un défaut connu**, et oublie le dépôt. Lu dans le code : `pas_troupeaux` (4d) passe avant
   `pas_champ` (4 bis) ; une maille endormie au premier tick du jour T est datée du soir de T, ses troupeaux n'ont vécu
   que ce premier tick : **23 ticks sur 24 sautés à chaque sommeil**, et de même pour l'égaré déposé (maille rejouée
   jusqu'au soir de T avant qu'il la rejoigne). — **Retenu** : test rouge puis correction, commit séparé, **avant** la
   run (elle sert de témoin au code corrigé). `zones_near` hors du domaine (mailles en mer réveillées) : compté.
5. **T0 (90 jours) ne prouve pas que les relevés annuels sont passifs.** — **Retenu** : une seed, 2 ans, avec et sans
   instruments, colonnes quotidiennes comparées avant le lancement.
6. **E est vrai par construction pour les dormantes ; la bande 0-10 km mêle quatre côtés de climats différents.** —
   **Retenu** : E retiré (se recalcule depuis l'instantané du point 2) ; reste les troupeaux vivants à moins de 2 km
   du bord, avec une prédiction.
7. **D part d'un rayon faux (0,5-2 km, pas 1-4) et n'a pas de dénominateur.** — **Retenu** : tirages, refus en mer, refus
   sur un lac ou un autre sol, refus pour une meute trop proche. Que la mer arrête ou non les meutes venues d'ailleurs :
   question de vision pour le chantier des loups (déjà notée).
8. **Arrêts prématurés, départ en phase, C extrapolé d'une demi-saison.** — **Retenu** : raison d'arrêt dans le tableau,
   run arrêtée = incomplète ; C en cumul et en pente, et l'autre bout (densité maximale par maille sans prédateurs).
- **Accessoire** : `replay_domain` ne tourne que si `allow_fauna_immigration` (`champ.rs:40`) : un banc sans immigration
  fige le domaine sans le dire. — **Retenu comme limite écrite** (la scène de référence l'a).

## Le jour sauté au sommeil et au dépôt (point 4) — corrigé
- **Test rouge** `une_maille_endormie_ou_un_egare_depose_ne_saute_pas_de_jour` (`sim/champ.rs`) : maille endormie datée
  du jour 138 au lieu de 137 (le jour T de la passe). **Correction** : la passe du champ (sommeils, dépôts, réveils,
  `pas_relais`) tourne au premier tick du jour **avant** `pas_troupeaux` ; une maille endormie ou qui reçoit un égaré est
  datée du soir de T − 1 (fourrage pris à T − 1, maille rejouée jusqu'à T − 1 avant le dépôt) ; une maille réveillée
  rend des troupeaux qui vivent le tick entier (avant : un tick perdu). Test vert.
- **Prédiction pour T0 (écrite avant)** : T0 **diffère** sur au moins 6 scènes sur 8, d'abord dans `faune` ou `domaine`,
  au premier jour où une maille s'endort, se réveille ou reçoit un égaré (dès le jour 1 là où un réveil a lieu au
  premier minuit : les troupeaux réveillés vivent désormais le premier tick) ; `humains` suit, jamais avant `faune`.
  Réfuté si T0 reste identique (la passe n'aurait pas bougé) ou si `humains` diffère avant `faune`. T0 refigé au commit
  de la correction.

## Run longue au bord : instruments retenus et seuils de décision (écrits avant, après le pré-mortem)
Instruments (`longue`, `<out>.bord.csv` une ligne par an, `<out>.domaine.csv` chaque maille du domaine chaque an ; le
domaine écrit en tête du journal ; observation seule : `Bord::day` et `Bord::year` ne reçoivent que `&Sim`, ils ne
peuvent rien muter ; les compteurs de meutes vivent dans la simulation, `FaunaFlows::pack_*`, avec le même tirage et
la même lecture de tuile qu'avant, vérifiés par T0) :
- **A** plus petite distance d'un camp au bord, nuits de clan à moins de 10 km ; troupeaux sauvages vivants à moins de
  2 km du bord (moyenne par jour, rapportée à tous les vivants) ;
- **B** sommeils par an (total, plus grand par maille, mailles touchées), mailles vivantes hors du domaine (en mer) ;
- **C** extinctions dans une maille restée dormante d'un jour à l'autre (espèces perdues) ;
- **D** tirages de meute, refus en mer, sur un sol infranchissable, près d'une meute ;
- **feux** (près des humains, le mécanisme d'aujourd'hui) : départs et km² brûlés par an ;
- **domaine** : par maille et par an, vivante ou non, fourrage du jour du relevé, plus petit et plus grand de l'an, têtes
  par espèce. E (densité par bande) se recalcule de là ; la densité maximale par maille sans prédateurs aussi.
Point 5 du pré-mortem (2 ans jumeaux avec et sans instruments) **écarté** : les relevés ne reçoivent qu'une référence
immuable à `Sim` et n'appellent aucune méthode du monde ; la seule partie dans la simulation (D) est couverte par T0.

Prédictions révisées (le reste comme plus haut) : **B** (code corrigé, `41e60f2`) moins de 50 sommeils par an et par run
en moyenne, aucune maille au-delà de 12 par an ; **D** refus en mer = 0 dans les runs dont aucun camp ne passe à moins
de 5 km du bord ; **troupeaux vivants à moins de 2 km du bord** : 0 dans ces mêmes runs, moins de 5 % des vivants dans
les autres.

**Seuils de décision** :
- **A** : un camp à moins de 5 km du bord dans au moins une run → run jumelle sans mer de cette run, rejouée jusqu'au
  premier jour où elles diffèrent (le premier effet du bord, compteur exact), avant les loups ; aucune → le bord ne
  compte pas sur 50 ans, rien à faire avant J2.
- **B** : une maille au-delà de 50 sommeils par an → un battement au seuil de réveil, chantier (hystérésis) avant FNA ;
  sinon rien.
- **C** : plus de 100 extinctions dormantes par run → la recolonisation entre mailles passe **avant** FNA (le feu en
  ajoutera) ; 10 à 100 → avec FNA ; moins de 10 → après les loups.
- **D** : refus en mer au-delà de 10 % des tirages d'une run → question à l'utilisateur pour le chantier des loups (une
  île arrête-t-elle les meutes) ; sinon rien.
- **domaine** et **feux** : sans seuil, c'est le témoin de FNA (même régime, même code).

### Le jour sauté — T0 mesuré (Pi, `41e60f2`, `out/j0/v_41e60f2`)
- **T0 diffère sur 9/9 dès le jour 1** : `humains`, `faune`, `terre`, `n_faune`, `chunks` et `domaine` le même jour,
  `societe` au jour 2 à 5, l'effectif humain au jour 29 à 73 sur 3 scènes. Prédiction tenue (au moins 6 sur 8 ; dès le
  jour 1, par le premier réveil au premier minuit : les troupeaux réveillés vivent maintenant ce tick) ; « `humains`
  jamais avant `faune` » tenue au jour près (le même jour : le témoin ne voit pas l'heure).
- **T0 refigé à `41e60f2`** (`out/j0/t0`) ; le précédent dans `out/j0/t0_avant_relais`.
- **Un test cassé par la correction** : `le_gibier_laisse_au_loin_revient_quand_les_humains_reviennent` (CHA-5) comptait
  les têtes dans les 3 × 3 mailles autour de la maille réveillée après le tick du réveil ; les troupeaux réveillés
  vivent désormais ce tick, et une fusion porte des têtes d'une maille à sa voisine (écart 20,0 au lieu de 28,5-30,5).
  Lu autrement, il révélait aussi du bruit : les 30 cerfs nés vivants décalaient les identifiants de tous les troupeaux
  suivants, donc leurs tirages, et des égarés venus du foyer entraient ou non dans les mailles réveillées (écart des
  têtes réveillées : 25,5 avec le nouvel ordre, −325 avec l'ancien). Réécrit (`134e8cc`) : les cerfs déposés au champ
  au jour 0, l'écart des têtes réveillées (`woke`) comparé au champ seul rejoué hors de la simulation (30,0 en dix jours
  d'hiver, à 0,5 près). Suite `cairn-sim` verte en release (382).

## Run longue au bord — lancée (Pi, `512b57f`, binaire `out/bin/bord/longue-512b57f`, sorties `out/bord/`)
- **T0 identique 9/9** à `512b57f` contre T0 figé à `41e60f2` (`out/j0/v_512b57f`) : compteurs de meutes passifs.
- **Essai d'un an** (tempéré 42, `out/bord/essai.*`, 0,1 h) : domaine x [700 000, 800 000) y [1 000 000, 1 100 000) ;
  camp le plus proche du bord à 77 km ; **537 sommeils sur 380 mailles, au plus 4 par maille** (la prédiction B « moins
  de 50 par an » est déjà réfutée d'un facteur 10 ; aucun battement : seuil de B non atteint) ; 1 extinction dormante ;
  22 tirages de meute (0 en mer, 3 sur un sol infranchissable, 8 près d'une meute) ; **0 feu de l'an**, à vérifier sur
  les autres runs (relevé muet ou feux absents en tempéré 42 la première année).
- 8 runs de 50 ans lancées le 2026-11-25 à 00 h 55 (heure de Paris), 4 à la fois.

## Run longue au bord — mesuré (Pi, `512b57f`, `out/bord/`, synthèse `out/bord/synth.py`, pertes `out/bord/pertes.py`)
Régime : scène de référence dans son île de 200 km, départ jour 135, 50 ans, 8/8 runs à l'horizon (2,6 à 5,8 h).

| run | camp au bord (km, an) | nuits < 10 km | sommeils/an (max maille) | vivantes en mer | extinctions dormantes (an 1-25 / 26-50) | meutes : tirages / mer / sol / meute | troupeaux vivants < 2 km (max d'un an) | feux (km²) |
|---|---|---|---|---|---|---|---|---|
| froid 1337 | 56,1 (32) | 0 % | 370 (18) | 0 | 33 (3 / 30) | 1 039 / 0 / 95 / 389 | 0 % | 0 |
| froid 2024 | 53,3 (40) | 0 % | 2 124 (30) | 0 | **4 509** (814 / 3 695) | 1 119 / 0 / 0 / 428 | 0 % | 1 219 (15,7) |
| froid 42 | 59,7 (24) | 0 % | 2 213 (27) | 0 | **642** (328 / 314) | 1 091 / 0 / 0 / 378 | 0 % | 301 (3,9) |
| froid 7 | 64,3 (13) | 0 % | 2 829 (31) | 0 | **2 089** (231 / 1 858) | 993 / 0 / 0 / 335 | 0 % | 1 169 (15,0) |
| tempéré 1337 | 34,0 (43) | 0 % | 462 (14) | 0 | 73 (71 / 2) | 1 039 / 0 / 35 / 412 | 0 % | 0 |
| tempéré 2024 | **0,1 (50)** | 5,8 % | 905 (16) | 60 | **641** (149 / 492) | 1 119 / 0 / 4 / 433 | 3,3 % | 7 (0,1) |
| tempéré 42 | 17,1 (33) | 0 % | 941 (16) | 0 | **105** (63 / 42) | 1 091 / 0 / 28 / 421 | 0,01 % | 5 (0,1) |
| tempéré 7 | 68,0 (35) | 0 % | 2 414 (18) | **120** | **5 155** (281 / 4 874) | 993 / **3** / 0 / 351 | **10,9 %** | 1 769 (22,8) |

**Prédictions** :
1. A — 1 à 3 runs avec un camp à moins de 5 km : **tenue** (1, tempéré 2024, l'an 50) ; aucune au-delà de 10 % des
   nuits : **tenue** (5,8 %). Mais la grandeur était mal choisie : en tempéré 7, aucun camp n'approche (68 km), et
   pourtant 120 mailles vivantes en mer, 3 meutes tirées en mer et 10,9 % des troupeaux vivants contre la côte une année :
   un humain hors du camp (dispersion maximale 118 km, ans 10-15) est allé au bord. A doit suivre les humains, pas les camps.
2. B — moins de 50 sommeils par an : **réfutée** (370 à 2 829) ; aucune maille au-delà de 12 par an : **réfutée** (14 à
   31). Le seuil de battement (50 par maille) n'est pas atteint : rien à faire. La correction du jour sauté comptait
   donc : avec l'ancien code, des centaines de jours de démographie perdus par an.
3. C — 0 à 10 extinctions dormantes par run : **réfutée** (33 à 5 155 ; plus de 100 dans 6 runs sur 8). Deux phénomènes,
   séparés par la distance au centre de l'île et par l'espèce (`pertes.py`) :
   - **autour des humains** (froid 42, froid 1337) : jusqu'à 70-99 % des espèces perdues à 0-30 km du foyer
     (froid 1337, 20-30 km : 115 sur 116), presque rien au-delà de 50 km ; cerf, aurochs, renne. Le gibier chassé ou
     mangé près des humains ne revient jamais dans une maille endormie : aucune recolonisation, par construction ;
   - **sur toute l'île** (froid 2024, tempéré 7) : 20 à 35 % des espèces perdues **à toutes les distances, jusqu'à
     90-100 km** où personne n'est allé, presque toutes des **gazelles** (3 244 sur 3 763 ; 4 299 sur 4 415), en une
     vague aux **ans 30-40** dans les deux runs, deux seeds différentes. Le climat n'a pas de cycle pluriannuel
     (`climate.rs` : anomalie quotidienne tirée de la seed). Hypothèse non vérifiée : toutes les mailles naissent au jour 0
     dans le même état, sans structure d'âge, et oscillent en phase sans prédateurs (les creux et pics communs d'AGR-0d) ;
     un creux commun fait passer les petites populations de gazelles en marge de leur habitat sous 1 tête, ensemble.
4. D — 0 tirage en mer sans camp au bord : **réfutée en tempéré 7** (3, par l'humain hors du camp) ; 3 sur 993 tirages,
   bien sous le seuil de 10 % : rien à faire.
- Troupeaux vivants contre la côte : moins de 5 % là où un camp approche (tempéré 2024, 3,3 %) : tenue ; 0 ailleurs :
  réfutée par tempéré 7 (10,9 %, même cause que D).
- **Feux** : le relevé n'est pas muet (300 à 1 769 départs en 50 ans dans 3 runs) ; aucun en 1337 (les deux scènes),
  5 à 7 en tempéré 42 et 2024.

**Seuils** : A atteint (tempéré 2024, et tempéré 7 par un humain hors du camp) → run jumelle sans mer avant les loups ;
B non atteint ; **C atteint dans 6 runs sur 8 → la recolonisation entre mailles passe avant FNA** ; D non atteint.

### Ce que j'ai pu manquer
- **La vague des gazelles n'est pas expliquée** : l'écho d'un départ en phase est une hypothèse ; elle se vérifie à
  peu de frais (le champ seul, `extinctions_champ` sur 50 ans, avec et sans un état de départ décalé par maille) avant
  de concevoir la recolonisation : si c'est un artefact du départ, la recolonisation le masquerait.
- **Les extinctions près des humains** mêlent la chasse humaine et les meutes (vivantes près des humains) : non séparées.
- **A suit les camps** ; un humain seul peut aller au bord (tempéré 7). À refaire sur les positions des humains si la
  run jumelle sans mer se lance.

## La vague des gazelles : départ en phase ? — prédictions (écrites avant)
Banc `extinctions_champ` (le champ seul, sans humains, domaine de la scène de référence, jour 0 → 18 000) sur les 8
scènes, **témoin** et **décalé** (au jour 0, les têtes de chaque maille × un facteur log-uniforme entre 1/4 et 4, tiré
par maille ; au moins une tête). Extinctions par an et par espèce.
1. **Le témoin reproduit la vague** loin des humains : en froid 2024 et tempéré 7, plus de 2 000 extinctions de gazelles
   en 50 ans, dont plus de la moitié aux ans 30-40. Réfuté sous 500 : la vague demanderait les humains (mailles
   réveillées puis rendormies), contre la lecture « partout, jusqu'au bord ».
2. **Si le départ en phase en est la cause**, le décalé l'étale : aucune fenêtre de 10 ans ne porte plus de 25 % des
   extinctions de gazelles de la run, et leur total baisse de plus de moitié.
3. **Autres issues** : le total reste du même ordre mais s'étale → les gazelles s'éteignent d'elles-mêmes en marge de
   leur habitat (pas un artefact) ; la vague reste aux mêmes ans malgré le décalage → un forçage calé sur le temps
   (climat, calendrier), à chercher dans le code.
- **Seuil** : issue 2 → l'état de départ par maille passe avant la recolonisation (un départ en phase fausserait aussi
  FNA) ; issue 3a → la recolonisation, telle que prévu ; issue 3b → lire le forçage avant tout.

## La vague des gazelles — mesuré (Pi, `90869a9`, binaire `out/agr/vague/bin-90869a9`, sorties `out/agr/vague/`, synthèse `vague.py` ; têtes par espèce de la run au bord : `out/bord/especes.py`)
Le champ seul, sans humains, domaine de la scène de référence, 50 ans.

| scène | troupeaux j0 → an 50 (témoin) | gazelles éteintes : témoin / décalé | plus forte fenêtre de 10 ans : témoin / décalé |
|---|---|---|---|
| froid 2024 | 17 101 → 12 783 | 3 891 / 3 698 | 60 % (31-40) / 38 % (30-39) |
| froid 7 | 12 056 → 10 166 | 1 841 / 1 718 | 61 % (32-41) / 39 % (36-45) |
| tempéré 2024 | 10 122 → 9 522 | 472 / 442 | 60 % (31-40) / 40 % (28-37) |
| tempéré 7 | 17 585 → 10 501 | 7 084 / 6 510 | 62 % (35-44) / 40 % (36-45) |
| froid 42, froid 1337, tempéré 42, tempéré 1337 | — | 0 à 2 (pas ou presque pas de gazelles) | — |

Autres espèces : 0 à 186 extinctions par run sur 50 ans (cerf, aurochs, renne), identiques à ±5 entre témoin et décalé.

1. **Le témoin reproduit la vague sans aucun humain** (plus de 2 000 gazelles et plus de 50 % aux ans 30-40 en froid 2024
   et tempéré 7) : **tenue**. Elle ne doit rien aux humains.
2. **Le décalé l'étale à peine** : total −5 à −8 %, fenêtre de 60 % à 38-40 %, centrée aux mêmes ans. **Réfutée** : le
   départ en phase n'en est pas la cause.
3. **Ce que montrent les têtes par espèce** (run au bord, `domaine.csv`) : sans prédateurs, les aurochs montent sans
   cesse (tempéré 7 : 266 000 → 745 000 ; froid 2024 : 235 000 → 811 000) ; les gazelles explosent d'abord (×4 à l'an
   10 : 1,19 million ; 697 000), s'effondrent (an 20-25 : 200 000 ; froid 2024 : 38 000 puis 2 900 à l'an 50), et
   disparaissent maille après maille (mailles avec gazelles : 7 587 → 1 194 ; 4 067 → 233). Une maille se vide quand
   la gazelle, effondrée et partageant le fourrage avec des aurochs qui ont triplé, passe sous une tête ; aucune autre
   maille ne la lui rend.
- **Lecture** (issue 3a, avec une cause nommée) : un **effondrement après un emballement** des gazelles, puis leur
  **exclusion par les aurochs** dans des mailles **sans prédateurs ni échanges**. Ce n'est pas un artefact du départ.
  Les deux absences d'aujourd'hui y concourent : pas de loups loin des humains (le champ n'en a pas), pas de
  recolonisation (une maille vidée le reste). Le décalage du départ ne bouge presque pas la date : l'emballement suit
  la croissance commune des aurochs (des années), pas l'effectif initial d'une maille.
- **Seuil** : issue 3a → la recolonisation reste au programme ; mais elle ne suffira pas seule : la même mesure
  désigne les loups loin des humains comme l'autre moitié. L'ordre des deux est à débattre (contre-lecture).

### Ce que j'ai pu manquer
- **Le partage du fourrage entre espèces** (`replay` : une même part `share` pour toutes, pondérée par l'habitat) n'est
  pas lu en détail : l'« exclusion » est déduite des courbes, pas vérifiée dans le code.
- **Le facteur de décalage** ne change que les effectifs, pas la structure d'âge ni le fourrage : un départ décalé
  autrement (âge, fourrage) pourrait étaler davantage ; la conclusion ne repose pas sur lui (la vague existe sans humains
  et suit les aurochs).

## Débat (2026-11-25, contre-lecture de la run au bord et de la vague)
1. **« Pas un départ en phase, issue 3a » relit après coup la règle écrite avant** : « la vague reste aux mêmes ans
   malgré le décalage → un forçage calé sur le temps » (3b), et c'est ce que dit la mesure ; AGR-0d avait vu des creux
   communs à toutes les seeds (ans 25 et 100). — **Retenu, conclusion retirée** : l'issue est 3b jusqu'à preuve du
   contraire. Mesure : le champ seul, même départ, horloge décalée de 7 ans (même saison, autres années) puis de 180
   jours ; la vague suit-elle le calendrier ou le temps écoulé ?
2. **L'« exclusion par les aurochs » est vraie par construction** : une même part de fourrage pour toutes les espèces
   (`share × f`, `field.rs`), la gazelle meurt à 0,33 par an contre 0,05 pour l'aurochs ; elle perd toute maille partagée
   dès que le fourrage manque. La recolonisation ne la sauverait pas ; le partage des ressources selon la taille (Jarman-
   Bell, à sourcer) manque. — **Retenu** : extinctions de gazelles dans les mailles **sans** aurochs (`domaine.csv`,
   gratuit) ; si elles sont nombreuses, l'emballement seul suffit. La question « un fourrage commun ou des niches » est
   une question de vision pour l'utilisateur.
3. **« Les loups, l'autre moitié » compterait la prédation deux fois** : la survie de l'aurochs vient du bison de
   Yellowstone (avec loups), celle du cerf de Rùm (sans), celle de la gazelle n'a pas de source. — **Retenu** : avant la
   porte B des loups, séparer dans les sources mortalité de fond et mortalité par prédation (sourceur).
4. **Une maille de 4 km² est plus petite qu'un domaine vital (10-30 km²)** ; l'extinction près des humains peut venir du
   sommeil qui fige un troupeau réduit, achevé par `HERD_MIN`. — **Retenu** : extinctions dormantes selon l'effectif au
   sommeil, chasse et meutes séparées, au chantier de la recolonisation (échelle du domaine vital).
5. **« Le bord atteint une fois » est une borne basse** (2 sur 8, dont un à l'horizon) ; 120 mailles vivantes en mer
   sont suspectes. — **Retenu** : regarder ces mailles et suivre les humains avant la run jumelle, mise en dernier.
6. **Le seuil C a été franchi surtout par les gazelles.** — **Retenu** : C relu par espèce ; sans gazelles, 1 265
   (froid 2024), 856 (tempéré 7), 642 (froid 42) : il tient encore.
7. **« Des centaines de jours perdus par an » est déduit.** — **Retenu comme limite écrite** : la correction est prouvée
   par le test ; son poids n'est pas mesuré (deux compteurs têtes et fourrage avant et après chaque sommeil : au
   chantier de la recolonisation, qui touchera ces passages).
8. **Le témoin de FNA n'est pas stationnaire** (les aurochs montent encore à l'an 50). — **Retenu comme limite écrite**.
- **Ordre retenu** : (a) points 1 et 2 ; (b) question de vision (fourrage commun ou niches) ; (c) porte B des loups après
  le point 3 ; (d) recolonisation (porte B, dispersion sourcée, échelle du domaine vital) ; (e) FNA ; la run jumelle
  sans mer en dernier.

## Contre-lecture, point 2 — mesuré (`out/bord/sansauroch.py`, run au bord, maille avec gazelles à l'an 1, perdue à l'an 50)
Mailles **avec** aurochs : 86 % (tempéré 7, 6 470 sur 7 547), 95 % (froid 2024), 97 % (froid 7), 98 % (tempéré 2024) ;
**sans** aurochs : 75 % (30 sur 40), 88 % (98 sur 112), 100 % (1 sur 1). L'exclusion n'est pas nécessaire :
l'effondrement suffit, avec ou sans concurrent (effectifs sans aurochs petits).

## Contre-lecture, point 1 : la vague suit-elle le calendrier ? — prédictions (écrites avant)
`extinctions_champ`, champ seul, départ témoin, froid 2024 et tempéré 7, horloge décalée de **2 520 jours** (7 ans : même
saison, autres années) et de **180 jours** (autre saison de départ). Fenêtre de 10 ans la plus chargée en extinctions de
gazelles, comptée depuis le départ ; témoin : 31-40 (froid 2024) et 35-44 (tempéré 7).
- **Transitoire** (le temps écoulé depuis le départ) : la fenêtre reste à ±2 ans avec 7 ans de décalage.
- **Forçage calé sur le calendrier** : elle avance d'environ 7 ans (elle reste aux mêmes années absolues).
- 180 jours : à ±2 ans dans les deux cas ; au-delà, la saison du départ compte.
- **Seuil** : avance de 5 ans ou plus → chercher le forçage dans le code (`climate.rs`, tout ce qui lit le jour) avant
  tout chantier ; 2 ans ou moins → transitoire, l'état de départ (axe 1 du contradicteur : le champ amené à son régime
  propre) passe dans la question de vision.

## Contre-lecture, point 3 — sources (`SOURCES.md`, « Mortalité des adultes : de fond ou par prédation »)
Ce qu'on sait : chez le wapiti à loups (Yellowstone), les loups font 0,07 de mortalité par an sur ≈ 0,20 ; sur 45
populations, ils retirent moins de 2 % de survie (additif). En Finlande, la prédation fait 55 % des morts de rennes.
La gazelle de Mongolie meurt à 36 % par an **avec** loups et chasse (le 0,33 du modèle est donc un taux **avec**
prédateurs et humains, pas de fond). Manquent : la gazelle sans prédateurs, la part des loups chez le bison, le renne
sans prédateurs, la source du 0,03 de Rùm. Pour la porte B des loups (condition 2, entrées en fourchette) : le cerf et
l'aurochs sont plausiblement « de fond » (Rùm sans prédateurs ; l'effet des loups sur le bison non chiffré) ; la gazelle
et le renne sont des taux **avec** prédation, à corriger si les loups entrent au champ.

## Contre-lecture, point 1 — mesuré (Pi, `d5805f0`, `out/agr/horloge/`, synthèse `horloge.py`)
Fenêtre de 10 ans la plus chargée en extinctions de gazelles, depuis le départ :

| scène | témoin | horloge + 180 jours | horloge + 7 ans |
|---|---|---|---|
| froid 2024 | 31-40 (60 %, 3 891) | 30-39 (60 %, 3 909) | 31-40 (61 %, 3 878) |
| tempéré 7 | 35-44 (62 %, 7 084) | 33-42 (61 %, 7 244) | 35-44 (62 %, 7 096) |

- **La vague suit le temps écoulé depuis le départ, pas le calendrier** : avec 7 ans de décalage, la fenêtre ne bouge
  pas (prédiction « transitoire, ±2 ans » **tenue**) ; avec 180 jours, 0 à 2 ans. Pas de forçage caché.
- **Lecture** : un **transitoire commun** né de l'état de départ — toutes les mailles naissent au jour 0 au même état
  type (têtes posées par site, fourrage d'une année de pousse sans broutage), loin de leur régime propre ; sans
  prédateurs ni échanges, les gazelles s'emballent, s'effondrent et s'éteignent en 30 à 45 ans, partout ensemble. Le
  décalage des têtes par maille (×¼ à ×4) ne l'étale pas : la date suit la dynamique du fourrage et des aurochs, pas
  l'effectif initial. Ce que serait le régime propre du champ (gazelles déjà éteintes dans la plupart des mailles ?)
  n'est pas mesuré.
- **Seuil** (écrit avant) : transitoire → l'état de départ entre dans la question de vision, avec le fourrage commun.

## Niches par taille (CADRAGE §32.1) — la porte B (règle 11), 2026-11-25
1. **Phénomène réel et sourcé** : oui, qualitativement (Jarman-Bell, exposants 0,75 contre 1,0 ; recouvrements de
   régime mesurés de 0,42 à 0,98 ; facilitation des gazelles par les grands brouteurs au Serengeti). Son absence se lit
   dans le code (`replay` : une même part `share` pour toutes les espèces) et se mesure (la vague des gazelles).
2. **Entrées en fourchette** : **non remplie**. On a les exposants et des régimes de renne et de cerf (contradictoires
   selon le site) ; il manque ce que le modèle devrait partager : la végétation **en compartiments** (herbe fine ou
   jeune / herbe grossière / ligneux / lichens) avec leurs quantités au fil de la saison, et la qualité choisie selon la
   taille (digestibilité ou protéine par espèce). Rien sur l'aurochs (bison, bovin).
3. **Contre le statu quo** : le fourrage commun est lui aussi un choix ; il donne un recouvrement de 1 entre toutes les
   espèces, au-dessus de toute valeur mesurée (0,42-0,98).
4. Validation en ordre de grandeur : recouvrements de Pianka, coexistence durable des gazelles avec les grands
   herbivores.
**Pas encore un chantier** (condition 2). À lire en entier, si l'utilisateur les trouve : Müller et al. 2013 (exposants),
Gagnon & Chew 2000 (régime selon la masse), Olson et al. 2010 (qualité de la steppe), Campos-Arceiz et al. 2004,
Anderson et al. 2024 (Serengeti) ; et pour la végétation : la part verte ou jeune d'une prairie tempérée au fil de la
saison, et le régime d'un bison ou d'un bovin (herbe, ligneux).

### Niches — la porte B revue avec les sources de l'utilisateur (2026-11-25)
- **Condition 2, en partie remplie** : l'ingestion selon la taille (M^0,763, mesurée) et la digestibilité à régime égal
  (presque plate) sont sourcées ; la qualité choisie selon la taille l'est en fourchette d'exemple (M^−0,17 à M^−0,28,
  Clauss) ; le bison mange largement hors des herbes (ligneux, forbes, légumineuses) ; une prairie n'a **plus rien de
  vivant en hiver** (Hays : 0 g/m² vivant, 197-228 de mort). Lecture : Jarman-Bell, dans la nature, vient du **choix**
  d'une nourriture plus riche par les petits, pas d'une digestion différente.
- **Ce que cela suggère pour le modèle** (à décider) : couper le fourrage d'une maille en **vivant** (vert, riche, pousse
  à la saison) et **mort** (pauvre, reste l'hiver, se dégrade), et donner à chaque espèce une qualité minimale selon sa
  taille ; la gazelle n'aurait que le vivant, l'aurochs les deux. Il manque encore la vitesse à laquelle le vivant
  devient mort et le mort disparaît (série mensuelle de Hays, non obtenue), et les ligneux et lichens.
