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
