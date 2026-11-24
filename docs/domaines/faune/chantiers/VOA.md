# VOA — la voie A de la nature : la même nature partout, moins chère

Ouvert le 2026-11-24 (`docs/PLAN.md` §4 point 5, `docs/ARCHITECTURE.md` §5, `docs/CADRAGE.md` §26 et §27.2).
Type : **coût** (règle 9 : classer). Aucun comportement ne doit changer, sauf au levier « cadence » s'il vient, qui
change le modèle (taux de rencontre) et se jugera alors sur les effectifs.

## Référence et cible
- **Décision de l'utilisateur (CADRAGE §27.2)** : le monde public tourne à **1 an simulé par jour réel avec quelques
  centaines d'humains** (≈ 10 s par heure simulée sur la VM). La nature du globe (≈ 340 000 km²) doit coûter **au moins
  7 fois moins cher qu'en M3** : un tiers du pas, 3,3 s, soit **≤ 9,7 µs par km²-heure sur la VM, ≈ 4 µs sur la Pi**.
- **M3** (`docs/domaines/performance/chantiers/COUT.md`, Pi, `571945f`) : 11,1-11,4 µs/km²-h à 100 km², 15,5-16,5 à
  1 000, **22,7-26,3 à 10 000** ; tout est la phase des troupeaux (191 ms sur 207 à 10 000 km²) ; par troupeau-heure
  3,1 → 7,1 µs : **sur-linéaire** (×2,1-2,3 par km² de 100 à 10 000 km²) sans éviction. Le globe est encore 34 fois
  plus grand que le plus grand carré mesuré : la sur-linéarité compte.
- **Acquis négatif à ne pas retenter** (`docs/archives/JOURNAL.md` l. 62, commentaire de `fauna::update_herds`) : le
  **LOD temporel** de la faune, six tentatives en 2026-09, six biais sur les prédateurs (+59 % à +953 %) ; « un couple
  proie-prédateur ne se laisse pas grossir temporellement ». La cadence proposée par l'architecture (un troupeau au
  repos, sans prédateur ni humain proche, ne joue qu'une heure sur six et se réveille sur un événement) en est une
  septième forme ; les tentatives passées tournaient sur un modèle très différent (prédateurs 60 fois trop rapides,
  avant CAP), ce qui ne les rend pas caduques pour autant.

## Ordre proposé
1. **VOA-0, le profil** (observation seule) : où passe un troupeau-heure, et quelle part croît avec l'aire.
2. Les leviers **au bit près** d'abord (index spatial, coûts par troupeau) : ils ne changent pas le modèle, un test de
   rejeu suffit à les valider.
3. La **cadence** seulement si les leviers au bit près n'atteignent pas la cible ; elle passe alors par la porte (type B
   inversé : un mécanisme qu'on retire) et se mesure sur les effectifs, 4 seeds, avec et sans meutes.

## VOA-0 — le profil d'un troupeau-heure

Instrument (feature `profile` seulement, hors du binaire de production) : `fauna::HERD_DETAIL` (pays, marche, vie,
domaine vital) à côté de `HERD_PROF` (menace, choix de pâture, broutage, demande et satiété) ; sous-phases de
`pas_troupeaux` (`4d.1` à `4d.5` : recensements, mise à jour, bilan et boîte, pistes, fusion) ; le banc `cout_nature`
les imprime en ns par troupeau-heure. Régime : celui de M3 (Pi, été j135, 10 + 20 jours, aucun humain, une meute par
200 km², boîte d'aire égale), carrés de 10, 31,6 et 100 km, seeds 42 et 7.

### Prédictions (écrites avant)
- **Témoin** : le banc à 10 km (seed 42) donne les mêmes moyennes (bêtes, troupeaux, chunks) avec et sans
  l'instrument ; le coût de l'instrument est **< 10 %** du pas (≈ 12 lectures d'horloge par troupeau-heure).
- **Répartition** à 1 000 km² (ns par troupeau-heure, sur ≈ 4 400) : menace (vent et `nearest_threat`) 15-30 % ;
  pays (`World::ground`, un `BTreeMap` par chunk de 128 m) 10-20 % ; marche (saison, `try_move` qui relit l'altitude
  du `worldgen` en fBm) 20-40 % ; vie 10-20 % ; pistes et fusion ensemble 10-20 %.
- **Sur-linéarité** : elle vient de ce qui grandit avec l'aire — les menaces (le nombre de meutes croît avec l'aire et
  `nearest_threat` les parcourt toutes), la taille des `BTreeMap` (pays, mailles, fusion). Prédit : **la part
  « menace » croît le plus** de 1 000 à 10 000 km².
- **Ce qui réfuterait** : une sur-linéarité portée par la vie ou la marche (sans dépendance à l'aire dans le code :
  ce serait des effets de mémoire, qu'un index ne corrige pas).
- **Seuil de décision** (écrit avant) : si les parts qu'un index ou un cache au bit près peut réduire (menace, pays,
  fusion, mailles) font **plus de la moitié** du troupeau-heure à 10 000 km², on commence par elles ; sinon, on regarde
  ce que coûte le reste (marche et vie) avant de parler de cadence.

### Mesuré (Pi, 2026-11-24 ; binaires `out/bin/voa/` de `c757ebb` (témoin) et `c54030f` ; sorties `out/voa/` sur la Pi)
- **Témoin** : à 10 km (seed 42), mêmes moyennes avec et sans l'instrument (1 073 bêtes, 347 troupeaux, 50 chunks ; les
  mêmes qu'en M3) ; coût de l'instrument **+10 %** (1,08 → 1,19 ms par pas) : au bord de la prédiction (< 10 %). Les
  ns ci-dessous le contiennent.
- Phase des troupeaux et meutes, **ns par troupeau-heure** (seed 42 ; seed 7 dans ±10 % partout) :

| poste | 100 km² | 1 000 km² | 10 000 km² | ×, de 100 à 10 000 |
|---|---|---|---|---|
| fusion (`4d.5`, `merge_plan` et ses entités) | 820 | 1 290 | **2 370** | ×2,9 |
| demande et satiété (3 `BTreeMap` de mailles, `graze`, `spring`) | 590 | 850 | **1 060** | ×1,8 |
| pistes (`4d.4`, `lay_trails`) | 270 | 520 | **810** | ×3,0 |
| marche (saison, `try_move`) | 800 | 800 | **800** | ×1,0 |
| pays (`World::ground`) | 130 | 300 | **530** | ×4,0 |
| meutes (`4a`, en dehors du tour des troupeaux) | 10 | 130 | **360** | ×36 |
| menace (vent, `nearest_threat`) | 130 | 140 | **220** | ×1,6 |
| vie | 180 | 180 | **190** | ×1,0 |
| reste du tour (horloges, requête, fuite, bord) | ≈ 400 | ≈ 400 | ≈ 430 | — |
| **total** (`4d` + `4a`) | 3 400 | 4 700 | **7 000** | ×2,1 |

- **Répartition prédite à 1 000 km²** : menace 15-30 % (mesuré 3 %, **réfuté**), pays 10-20 % (6 %, réfuté), marche
  20-40 % (17 %, réfuté de peu), vie 10-20 % (4 %, réfuté), pistes et fusion 10-20 % (39 %, **réfuté**). Je n'avais
  pas vu que la fusion et les pistes, hors du tour du troupeau, coûtaient plus que lui.
- **Sur-linéarité** : prédit portée par la menace ; **réfuté** — elle est portée par la **fusion** (+1 550 ns), les
  **pistes** (+540), la **demande** (+470), le **pays** (+400) et les **meutes** (+350) : tous des structures dont la
  taille suit l'aire (`BTreeMap` des cases de fusion, des pistes par troupeau, des mailles, du pays ; meutes × troupeaux).
  La marche et la vie sont plates : la condition de réfutation (« portée par la vie ou la marche ») n'est pas remplie.
- **Seuil de décision : franchi.** Ce qu'un index ou une structure au bit près peut réduire (fusion, demande, pistes,
  pays, meutes, menace) fait **5 350 ns sur 7 000 (76 %)** à 10 000 km² : on commence par eux.
- **Ce que la cible demande** : à 3,4 troupeaux par km² de terre peuplée (densité posée par le banc), 4 µs par km²-heure
  sur la Pi font **≈ 1 200 ns par troupeau-heure**. Même ramené partout à son coût de 100 km² (3 400 ns), le troupeau
  reste ×2,8 trop cher : les leviers au bit près doivent aussi baisser le coût **plat** (fusion de base 820, marche
  800, demande de base 590) ; s'ils n'y suffisent pas, la cadence revient sur la table.
- **Ce que j'ai pu manquer** : la **mémoire** — les pistes gardent 48 positions par troupeau (≈ 1,1 Ko) : sur le globe
  (≈ 1,2 million de troupeaux à cette densité) ≈ 1,3 Go pour les seules pistes, que personne ne lit loin des humains ;
  la densité du banc est posée (sur le globe elle viendra des biomes) ; une saison, 20 jours.

## VOA-1 — la fusion sans `BTreeMap` de cases

Lu dans le code : `merge_plan` range chaque heure tous les troupeaux sauvages dans un `BTreeMap<(i64, i64), Vec<usize>>`
de cases de 200 m (une allocation par case habitée, ≈ une par troupeau à cette densité), puis lit 9 cases par troupeau.
Le plan ne dépend que de l'ensemble des voisins à moins de 200 m et du critère (distance, puis identifiant), pas de
l'ordre de parcours des cases.

**Changement** (au bit près) : un vecteur trié par (ligne, colonne) de case, et pour chaque troupeau trois tranches
contiguës (`partition_point`) au lieu de 9 recherches dans l'arbre ; aucune allocation par case.

### Prédictions (écrites avant)
- **Rejeu** : le plan est identique par construction — un test compare `merge_plan` à la comparaison de toutes les
  paires sur des tirages avec ex æquo ; le banc donne les mêmes moyennes (bêtes, troupeaux) qu'en VOA-0.
- **Coût** (Pi, ns par troupeau-heure, poste `4d.5`) : 2 370 → **600-1 200** à 10 000 km² ; 820 → **400-700** à
  100 km² ; la sur-linéarité de la fusion tombe sous ×1,8.
- **Ce qui réfuterait** : la fusion au-dessus de 1 500 ns à 10 000 km² : son coût n'est pas dans les cases mais dans
  les entités (collecte des vues, `get` et `despawn` de `hecs` à chaque fusion).

### Mesuré (Pi, 2026-11-24 ; binaire `out/bin/voa/cout_nature-0d8dc28` ; sorties `out/voa/voa1-*`)
- **Rejeu** : mêmes moyennes qu'en VOA-0 aux trois tailles (1 073 / 347 ; 10 536 / 3 349 ; 101 010 / 31 232 ;
  seed 7 : 111 814 / 37 147) ; test `le_plan_par_cases_est_celui_de_toutes_les_paires` (200 tirages contre toutes
  les paires), vu échouer quand la tranche oublie la colonne de droite.
- **Fusion** (ns par troupeau-heure) : 100 km² 820 → **614** (prédit 400-700 : tenu) ; 1 000 km² 1 290 → 853 ;
  10 000 km² 2 370 → **1 204** (seed 7 : 2 470 → 1 238 ; prédit 600-1 200 : **au bord haut**, seuil de réfutation
  1 500 non franchi). Sur-linéarité ×1,96 (prédit < ×1,8 : réfuté de peu) : ce qui reste croît encore avec l'aire
  (tri des 31 000 troupeaux, collecte des vues, `get` et `despawn` de `hecs`).
- **Le pas** à 10 000 km² : 24,0 → **19,8 µs par km²-heure** (seed 7 : 27,5 → 22,8), −17 %.

## VOA-2 — le pays d'un troupeau dans une table hachée

Lu dans le code : `World::ground` (le sol d'un troupeau, une tuile de baseline par chunk de 128 m) cache ses tuiles dans
un `BTreeMap<ChunkCoord, Tile>` ; un troupeau le lit **deux fois par heure** (demande de sa maille, puis son tour).
À 10 000 km², l'arbre tient des centaines de milliers de chunks : chaque lecture descend plusieurs nœuds hors du cache.

**Changement** (au bit près) : une table hachée à hachage fixe (`cairn_core::hash::MixHashMap`, `splitmix64` par mot,
maison : ≈ 60 lignes, règle 2), consultée seulement (`get`, `insert`, `clear` au même seuil) ; jamais itérée (règle 4).
Le hachage Fx de rustc a été essayé et écarté avant toute mesure : il confond 60 000 coordonnées sur 160 000 d'une
grille (test `une_grille_ne_se_tasse_pas`).

### Prédictions (écrites avant)
- **Rejeu** : la table est un cache d'une fonction pure ; mêmes moyennes du banc qu'en VOA-1.
- **Coût** (Pi, ns par troupeau-heure, 10 000 km²) : pays 530 → **100-200** ; demande et satiété 1 060 → **700-900**
  (sa lecture du pays) ; à 100 km², pays 130 → 60-120. La sur-linéarité du pays tombe sous ×2.
- **Ce qui réfuterait** : le pays au-dessus de 300 ns à 10 000 km² : le coût est dans l'accès à la tuile (mémoire), pas
  dans l'arbre.

### Mesuré (Pi, 2026-11-24 ; binaire `out/bin/voa/cout_nature-f1393dc` ; sorties `out/voa/voa2-*`)
- **Rejeu** : mêmes moyennes qu'en VOA-1 aux trois tailles et sur seed 7 ; suite `cairn-core` et `cairn-sim` en
  release sur la Pi : 374 + 13 tests verts.
- **Pays** (ns par troupeau-heure) : 100 km² 129 → **63** (prédit 60-120 : tenu) ; 10 000 km² 506 → **269** (seed 7 :
  525 → 264 ; prédit 100-200 : **manqué**, sans franchir le seuil de réfutation de 300). Sur-linéarité ×4,3 (prédit
  < ×2 : **réfuté**) : la table hachée garde le coût qui croît avec l'aire, celui de **l'accès mémoire** à une table de
  centaines de milliers de tuiles ; l'arbre n'en était que la moitié.
- **Demande et satiété** : 1 060 → **774** (seed 7 : 746 ; prédit 700-900 : tenu).
- **Le pas** à 10 000 km² : 19,8 → **17,7 µs par km²-heure** (seed 7 : 22,8 → 20,4).
- Piste pour plus tard : le troupeau qui garde la tuile de son chunk (il change de chunk une heure sur deux ou trois)
  ne lirait plus la table qu'à ce moment-là.

## VOA-3 — les pistes dans un vecteur trié

Lu dans le code : `lay_trails` consulte chaque heure un `BTreeMap<FaunaId, VecDeque>` troupeau par troupeau, remplit un
`BTreeSet` des vivants et balaie l'arbre pour effacer les disparus.

**Changement** (au bit près) : les pistes deviennent un vecteur trié par identifiant, refait chaque heure par fusion
avec la liste triée des troupeaux sauvages (les pistes des disparus tombent au passage). `crossed_trail` les lit dans
le même ordre. Test `les_pistes_triees_sont_celles_de_l_arbre` (150 heures de naissances, morts, déplacements et
apprivoisements contre l'arbre d'avant), vu échouer quand les pistes des disparus ne tombent plus.

### Prédictions (écrites avant)
- **Rejeu** : mêmes moyennes du banc qu'en VOA-2.
- **Coût** (Pi, ns par troupeau-heure, poste `4d.4`) : 10 000 km² 810 → **200-400** ; 100 km² 270 → **100-200**. Ce qui
  reste : une écriture dans la piste de chaque troupeau, à une adresse du tas qui n'est pas dans le cache.
- **Ce qui réfuterait** : plus de 450 ns à 10 000 km² : le coût est l'accès aux pistes (1,1 Ko par troupeau), pas l'arbre.

### Mesuré (Pi, 2026-11-24 ; binaire `out/bin/voa/cout_nature-5486fed` ; sorties `out/voa/voa3-*`)
- **Rejeu** : mêmes moyennes qu'en VOA-2 aux trois tailles et sur seed 7 ; 375 + 13 tests verts en release sur la Pi.
- **Pistes** (ns par troupeau-heure) : 100 km² 262 → **92** (prédit 100-200 : tenu, sous la fourchette) ;
  1 000 km² 520 → 190 ; 10 000 km² 810 → **276** (seed 7 : 271 ; prédit 200-400 : tenu). Ce qui croît encore avec
  l'aire (×3) est l'accès aux pistes elles-mêmes, dispersées dans le tas.
- **Le pas** à 10 000 km² : 17,7 → **15,8 µs par km²-heure** (seed 7 : 20,4 → 18,4).

## VOA-4 — la meute ne parcourt plus tous les troupeaux

Lu dans le code : `update_packs` parcourt, pour chaque meute, **tous** les troupeaux du monde trois fois (la proie
testée encore à portée d'odorat, la proie tenue, la plus proche perçue) ; le coût est en meutes × troupeaux, donc en
aire² à densité égale : 10 → 130 → 360 ns par troupeau-heure de 100 à 10 000 km², et ×34 de plus sur le globe.

**Changement** (au bit près) : un index des troupeaux par cases de la portée d'odorat (`CellIndex`, le vecteur trié de
VOA-1 rendu réutilisable) pour la proie la plus proche (`perceives` ne voit rien au-delà de l'odorat), et une table
entité → rang pour la proie testée et la proie tenue. Départage à distance égale par le rang dans la liste, comme le
parcours d'avant.

### Prédictions (écrites avant)
- **Rejeu** : T0 au bit près (`verif.sh`, avec humains et meutes), mêmes moyennes du banc.
- **Coût** (Pi, poste `4a meutes`, ns par troupeau-heure) : 10 000 km² 360 → **20-80** ; 1 000 km² 130 → **15-50** ; la
  croissance avec l'aire disparaît (moins de ×2 de 1 000 à 10 000 km²).
- **Ce qui réfuterait** : plus de 150 ns à 10 000 km² : le coût est ailleurs (le domaine `owns`, qui parcourt toutes
  les meutes pour chaque candidat, les prises, la marche des meutes).

### Mesuré (Pi, 2026-11-24 ; binaire `out/bin/voa/cout_nature-1f77f40` ; sorties `out/voa/voa4-*`)
- **Rejeu** : mêmes moyennes du banc ; T0 au bit près avec VOA-5 (ci-dessous).
- **Meutes** (ns par troupeau-heure) : 10 000 km² 370 → **203** (seed 7 : 740 → 272) ; prédit 20-80 : **réfuté** (seuil
  150 franchi). À 100 et 1 000 km², le poste **monte** (9 → 72 ; 127 → 184). La cause n'est pas celle que la
  réfutation nommait (le domaine, les prises) : c'est **l'index lui-même**, reconstruit chaque heure pour tous les
  troupeaux (un tri et une table hachée de 31 000 entrées, ≈ 6 ms), que les quelques meutes affamées ne remboursent
  pas. Le terme quadratique est parti (le coût est linéaire en troupeaux), mais son prix fixe est trop haut.

## VOA-5 — le troupeau ne parcourt plus toutes les menaces

Lu dans le code : `nearest_threat` parcourt, pour chaque troupeau et chaque heure, toutes les menaces du monde (meutes
et humains) : coût en troupeaux × menaces, en aire² à densité égale (130 → 220 ns de 100 à 10 000 km² ; 1 700 meutes
et quelques centaines d'humains sur le globe).

**Changement** (au bit près) : les menaces indexées par cases de la plus grande portée d'alerte (1 km, la gazelle ;
test que toutes les espèces sont dessous), départage par le rang dans la liste. Test d'équivalence contre le parcours
de toute la liste (400 tirages, vent et calme, couvert ou non), vu échouer avec une case trop petite.

### Prédictions (écrites avant)
- **Rejeu** : T0 au bit près, mêmes moyennes du banc.
- **Coût** (Pi, poste « menace », ns par troupeau-heure) : 10 000 km² 214 → **120-170** ; ce qui reste est le vent du
  lieu (`wind_toward` : le vent du `worldgen`, un `atan2`, un `cos`, un `sin`), plat ; la croissance avec l'aire tombe
  sous ×1,3.
- **Ce qui réfuterait** : plus de 190 ns à 10 000 km² : le coût n'était pas le parcours des menaces.

### Mesuré (Pi, 2026-11-24 ; binaire `out/bin/voa/cout_nature-64b63bf` ; sorties `out/voa/voa5-*`)
- **Rejeu** : **T0 au bit près** (`verif.sh 64b63bf` : 9 empreintes sur 9 identiques, avec humains et meutes, pour VOA-1
  à VOA-5 ensemble) ; mêmes moyennes du banc ; 378 + 13 tests verts en release sur la Pi.
- **Menace** (ns par troupeau-heure) : 10 000 km² 214 → **274** (seed 7 : 236 → 284) : **réfuté, et dans le mauvais
  sens**. Avec 50 menaces, les parcourir coûte ≈ 2 ns chacune ; l'index (trois recherches dichotomiques et un
  itérateur par troupeau) coûte plus. Il ne paie qu'au-delà de quelques dizaines de menaces — le globe en aura
  ≈ 1 700, plus les humains.
- **Le pas** à 10 000 km² : 15,8 → 15,2 (VOA-4) → 15,5 µs par km²-heure (VOA-5) (seed 7 : 18,4 → 16,7 → 16,9).

## VOA-4b — l'index des meutes au besoin, les entités sans table hachée

**Changement** (au bit près) : l'index par cases des troupeaux n'est construit qu'à la première meute qui cherche une
proie dans l'heure ; la table entité → rang devient un tableau indexé par la place de l'entité dans `hecs`, la
génération vérifiée à la lecture.

### Prédictions (écrites avant)
- **Rejeu** : T0 au bit près, mêmes moyennes du banc.
- **Coût** (poste `4a meutes`, ns par troupeau-heure) : 10 000 km² 203 → **40-120** ; 100 km² 72 → **5-30** (retour
  vers les 9 de VOA-0). **Réfuté** si plus de 150 à 10 000 km² : le tri de l'index n'était pas le prix fixe.

### Mesuré (Pi, 2026-11-24 ; binaire `out/bin/voa/cout_nature-35c88f8` ; sorties `out/voa/voa4b-*`)
- **Rejeu** : mêmes moyennes ; T0 au bit près avec VOA-5b (ci-dessous).
- **Meutes** (ns par troupeau-heure) : 100 km² 72 → **12** (prédit 5-30 : tenu) ; 10 000 km² 203 → **180** (seed 7 :
  272 → 251 ; prédit 40-120 : **réfuté**). L'index se construit encore presque chaque heure (une meute affamée suffit) :
  le tri des 31 000 troupeaux reste le prix fixe (≈ 5 ms sur 5,6). Piste : ne ranger que les troupeaux des cases
  voisines d'une meute (un passage sans tri, une table des ≈ 9 × 50 cases) ; gain attendu ≈ 100 ns, pas fait.

## VOA-5b — l'index des menaces seulement quand elles sont nombreuses

**Changement** (au bit près) : sous 64 menaces, `nearest_threat` parcourt toute la liste ; au-delà, l'index de VOA-5.
Constante de coût seulement (les deux chemins rendent la même menace ; le test les compare à chaque cas).

### Prédictions (écrites avant)
- **Rejeu** : T0 au bit près, mêmes moyennes du banc.
- **Coût** (poste « menace », 10 000 km², 50 meutes : le chemin de la liste) : 274 → **200-230** (le niveau de VOA-0).
  Le gain de l'index ne se verra que sur un banc à plus de 64 menaces, pas mesuré ici.

### Mesuré (Pi, 2026-11-24 ; binaire `out/bin/voa/cout_nature-b3f558c` ; sorties `out/voa/voa5b-*`)
- **Rejeu** : **T0 au bit près** (`verif.sh b3f558c` : 9 sur 9) ; mêmes moyennes du banc ; 378 + 13 tests verts.
- **Menace** : 10 000 km² 268 → **225** (seed 7 : 279 → 247 ; prédit 200-230 : tenu sur 42, de peu au-dessus sur 7).
- **La marche** (VOA-0b) : 840 ns, dont **la saison 315** (`Climate::grows` : saison, anomalie du jour par une table
  `HashMap` à SipHash, deux cosinus) et le pas lui-même ≈ 525 (`try_move` relit l'altitude du `worldgen`).

## Bilan des leviers au bit près (VOA-1 à VOA-5b)

**Coût réel, sans instrument** (Pi, 10 000 km², binaires sans `profile` : `out/bin/voa/cout_nature-c757ebb-np` et
`-b3f558c-np`, sorties `out/voa/np-*`) :

| seed | avant (`c757ebb`) | après (`b3f558c`) | gain |
|---|---|---|---|
| 42 | 22,0 µs/km²-h (200 ms par pas) | **13,1** (119 ms) | ×1,68 |
| 7 | 25,4 (257 ms) | **14,4** (145 ms) | ×1,76 |

- **Rejeu** : T0 au bit près à chaque vérification (9 sur 9, `64b63bf` et `b3f558c`), moyennes du banc identiques à
  chaque levier, suite verte.
- **Cible** (CADRAGE §27.2) : ≤ 4 µs/km²-h sur la Pi. **Non atteinte : il manque ×3,3 à ×3,6.**
- **Ce qui est gagné au-delà du chiffre** : les deux termes en aire² (meutes × troupeaux, troupeaux × menaces) sont
  devenus linéaires ; sur le globe (34 fois le plus grand carré), ils auraient pesé ≈ 12 et ≈ 7 µs par troupeau-heure.
- **Ce qui reste** (profil, 10 000 km², ns par troupeau-heure ≈ 3 900) : fusion 1 200, marche 840 (saison 315),
  demande et satiété 770, pays 265, pistes 275, menace 225, vie 190, meutes 180, le reste ≈ 400 (dont l'instrument).
  L'essentiel est **plat** : le même à 100 km² (≈ 2 900). Un troupeau-heure coûte ≈ 3 µs quoi qu'on range.
- **Plafond estimé des leviers au bit près restants** (déduit, non mesuré) : meutes sans tri, saison mise en cache par
  maille, pays gardé par le troupeau, fusion sans recopie : peut-être 1 000 à 1 500 ns de moins, soit **×2,2 à ×2,8**
  au total contre ×7 demandés.

### Ce que j'ai pu manquer
- **La densité du banc** : la cible est en µs par km², mais le coût suit les **troupeaux** ; M3 pose 3,4 troupeaux par
  km² de terre peuplée. La densité moyenne du globe (déserts, glaces, toundra, montagnes) naîtra des biomes avec J2 et
  peut être plusieurs fois plus basse : la même nature coûterait alors plusieurs fois moins par km² de terre.
- **La mémoire** : ≈ 1,2 million de troupeaux sur le globe à cette densité, leurs pistes (≈ 1,1 Ko chacun) ≈ 1,3 Go.
- **Une saison** (été), 20 jours, deux seeds ; le coût de l'hiver (migrations du renne) n'est pas mesuré.
- **Le banc n'a que 50 meutes et aucun humain** : le chemin « index » des menaces (VOA-5) n'est pas mesuré.
