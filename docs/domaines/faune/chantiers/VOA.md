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
