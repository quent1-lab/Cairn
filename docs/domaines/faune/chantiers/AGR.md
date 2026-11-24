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
