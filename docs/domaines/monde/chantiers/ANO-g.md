# ANO-g — l'anomalie du jour sur le globe

Ouvert le 2026-12-20, morceau de l'étape J2-c (`J2-c.md` : « ANO, PLU, NEI ensuite, une à la fois »), sur la demande
de l'utilisateur (« lance ano »). Reprise d'ANO (`ANO.md`, garée le 2026-11-16) pour le globe ; l'anomalie elle-même
(bruit rouge, fourchettes, σ ∝ demi-amplitude locale) est acquise et ne se rediscute pas ici.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-20 (`e26b81cd`) : (1), (2), (3) tenus ; l'anomalie reste éteinte (choix de Claude)
- **Sert** : J2 (le globe), étape J2-c : l'anomalie du jour (ANO) doit être juste sur le globe que branche J2-d.
  Aujourd'hui elle se calcule sur les coordonnées de l'atlas, à l'échelle de la Terre.
- **Ouvert le** : 2026-12-20
- **Échéance** : 2026-12-21
- **Critère de fin** : (1) sur le globe, l'anomalie est une fonction pure de (seed, point de la sphère, jour),
  continue aux coutures des faces, à la corrélation spatiale de la Terre ramenée (0,5 vers 1 200 km × R / R_Terre) ;
  (2) un test sur le globe qui échoue sans le changement et vise cette corrélation ; (3) le plan au bit près (tests
  d'`anomaly` et de `climate` inchangés, `ANOMALY_SCALE` reste 0, T0 ne peut pas bouger).
- **Chaîne** : J2 → J2-c → ANO-g
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : e26b81cd (2026-12-20, clôture)
- **Dérogations** : aucune.

## Lecture (2026-12-20, `89f1e4d6`)

| Ce que fait le code | Référence | Écart |
|---|---|---|
| `anomaly::unit(seed, x, y, jour)` : nœuds tous les 1 600 km **dans le plan des coordonnées** (x, y), interpolation bilinéaire normalisée ; `Climate::anomaly_at` lui passe la tuile (x, y), plan ou globe | la corrélation de la Terre (0,5 vers 1 200 km, `ANO.md` §5) ramenée au globe par l'équivalence d'échelle (SEC, choix de Claude ; REL, décision de l'utilisateur : « à l'échelle du globe, comme les continents et le climat ») : 1 200 × 305,6 / 6 371 ≈ **58 km** | **par construction** : sur le globe, (x, y) est une tuile de l'atlas (six bandes de 480 km espacées de 960 km en x). Une face entière tient dans une ou deux mailles de 1 600 km : l'anomalie est presque la même sur toute une face, à 58 km comme à 400 km |
| idem | un champ continu sur la sphère | **par construction** : deux tuiles voisines de part et d'autre d'une couture sont à 480 à 5 000 km l'une de l'autre dans l'atlas : l'anomalie y saute |
| σ ∝ A1 local, hiver et été par le retard local (J2-c3) | `ANO.md` §7, J2-c3 | aucun |
| `ANOMALY_SCALE` = 0 sur `main` | décision de l'utilisateur du 2026-11-16 (ANO garée, FRD d'abord) ; FRD est rangé dans J3 (`PLAN.md` §8 : le corps simple, vêtements au départ) | **reste à 0** (choix de Claude ci-dessous) |

Classement : **modèle** (géométrie fausse par construction sur le globe), en amont de tout banc ; aucun coût à
traiter avant que le globe soit branché (J2-d).

**Porte (type B, règle 11)** : (1) la corrélation régionale réelle est sourcée (`ANO.md` §5) et son absence sur le
globe se lit dans le code ; (2) entrée en fourchette : 0,5 vers 1 000-1 400 km sur la Terre, soit 48-67 km ramenés ;
(3) contre le statu quo : la corrélation du code à 58 km est proche de 1 (à mesurer, ci-dessous), hors de la
fourchette ; (4) pas de terrain à valider ici au-delà de la corrélation elle-même (le globe n'est pas simulé).

## Choix de Claude (à renverser par l'utilisateur s'il veut)

- **L'anomalie reste éteinte** (`ANOMALY_SCALE` = 0) : la décision du 2026-11-16 (« FRD d'abord ») tient, et FRD est
  rangé dans J3 ; ANO-g rend le champ juste sur le globe, l'allumage se décide avec le corps de J3.
- **Le champ sur la sphère** : un réseau de nœuds **en 3D** (cube de côté s, en rayons), évalué au point unitaire de la
  sphère du centre de la tuile, interpolation trilinéaire normalisée par √Σw² comme sur le plan. Sans couture (le
  point de la sphère ne connaît pas les faces), pur, mêmes bruits rouges par nœud. s = 1 600 / 6 371 ≈ 0,251 rayon :
  l'équivalence d'échelle du pas du plan. Le plan garde `unit` tel quel (au bit près).

## Prédictions (écrites avant la mesure et le code)

Mesure : test `climate::tests` sur `WorldGen::globe(42, Globe::CAIRN)`, valeur centrée réduite de l'anomalie
(`Climate::anomaly_unit`), 720 jours, 24 paires de tuiles à l'arc voulu, orientations et lieux tirés, dont des paires à
cheval sur une couture.
- **T (témoin, code actuel)** : corrélation à 58 km **≥ 0,95** ; corrélation à 230 km (4 ×) **≥ 0,8** ; tuiles
  voisines de part et d'autre d'une couture : écart moyen |Δ| **≥ 0,3** (sauts). Réfuté si la corrélation à 58 km est
  sous 0,8 : alors l'atlas ne fait pas ce que je lis.
- **P1 (après)** : corrélation à 58 km dans **[0,35 ; 0,65]** (la bande du test du plan) ; à 230 km **< 0,15**.
- **P2** : tuiles voisines à une couture : |Δ| **< 10⁻³** (comme un pas d'une tuile sur le plan).
- **P3** : centrée réduite sur la sphère : moyenne |m| < 0,08, écart-type 0,9-1,1.
- **P4** : le plan au bit près : les tests d'`anomaly` et de `climate` passent sans changer un seuil.
- **Seuil** : P1 à P4 tiennent → commit, clôture. Si P1 sort de la bande, la corrélation d'une interpolation 3D lue
  sur une sphère n'est pas celle du plan : on ajuste **s** pour rendre la corrélation sourcée (une entrée, pas un
  résultat du comportement simulé : règle 10), et on l'écrit.

## Témoin mesuré (code `89f1e4d6` + `Climate::anomaly_unit` qui appelle `anomaly::unit` comme avant)

Test `climate::tests::sur_le_globe_l_anomalie_a_l_echelle_de_la_terre_ramenee`, globe seed 42, 24 paires par distance,
720 jours ; coutures : 4 tuiles de bord par face × 6 faces × 3 jours.

| grandeur | témoin | prédit (T) |
|---|---|---|
| corrélation à 58 km | **0,788** | ≥ 0,95 |
| corrélation à 230 km | 0,679 | ≥ 0,8 |
| saut moyen aux coutures | **1,165** | ≥ 0,3 |
| moyenne ; écart-type | 0,119 ; 0,975 | |

T est **réfutée de peu** (0,788 sous le seuil de 0,8) mais pas dans le sens qui démentirait la lecture : les paires
qui franchissent une couture tombent loin l'une de l'autre dans l'atlas et ne se ressemblent plus, ce qui tire la
moyenne vers le bas ; les autres valent presque 1. Le saut de 1,165 aux coutures est celui de deux tirages
indépendants (E|X − Y| = 2/√π ≈ 1,13). Le test est **rouge** sur le témoin.

## Code (2026-12-20)

- `anomaly::unit_on_sphere(seed, p, jour)` : réseau cubique 3D de pas `SPHERE_NODE_SPACING_RADII` = 1 600 / 6 371
  rayon (≈ 77 km), trilinéaire normalisée par √Σw², mêmes bruits rouges par nœud (`node_value`), la troisième
  coordonnée du nœud dans sa graine. `anomaly::unit` (le plan) inchangé.
- `Climate::anomaly_unit(x, y, jour)` : le plan lit `unit` aux coordonnées de la tuile ; le globe lit
  `unit_on_sphere` au point de la sphère du centre de la tuile. `anomaly_at` passe par elle.

## Mesuré (après)

| grandeur | après | prédit |
|---|---|---|
| corrélation à 58 km | **0,519** | P1 : [0,35 ; 0,65] |
| corrélation à 230 km | **−0,015** | P1 : < 0,15 |
| saut moyen aux coutures | **0,0000** | P2 : < 10⁻³ |
| moyenne ; écart-type | 0,049 ; 0,994 | P3 : < 0,08 ; 0,9-1,1 |

- P1, P2, P3 **tiennent** ; le pas du plan, ramené, donne la corrélation sourcée sans réglage.
- P4 **tient** : tests `anomaly` et `climate` de `cairn-sim` 17 verts, 1 ignoré (la durée du jour, connu : J2-c3),
  aucun seuil changé ; `anomaly::unit` n'a pas bougé et `ANOMALY_SCALE` vaut 0 : le plan et T0 ne peuvent pas bouger.

## Ce que j'ai pu manquer

- **L'anisotropie du réseau cubique** : la corrélation à 58 km est une moyenne sur 24 orientations ; le long d'un axe
  du réseau elle décroît moins vite qu'en diagonale. Sur le plan, le même défaut existait (réseau carré) ; non mesuré
  par direction.
- **Le coût** : 8 nœuds au lieu de 4, et `unit` se calcule même à l'échelle 0 (+6 % du temps total sur le plan,
  `ANO.md` §15) ; sur le globe, probablement le double. À mesurer avec le coût de `Climate::local` au branchement (J2-d).
- **L'écart-type sur mer et à l'équateur** : σ ∝ A1 local ; le globe donne une petite A1 à la mer (moins de 2,7 °C à
  50° N) et près de l'équateur ; les fourchettes de σ / A1 viennent de stations continentales et d'Angleterre. Une mer
  de 50° varie-t-elle d'un jour à l'autre plus que 0,3-0,5 × A1 ? Non sourcé ; à regarder quand l'anomalie s'allumera.
- **Une seule seed** pour la corrélation : c'est une propriété du bruit (même construction pour toutes les seeds), pas
  d'un effectif ; 24 paires × 720 jours.
- **Les durées ne sont pas ramenées** (τ 3,5 j et 45 j) : l'équivalence d'échelle garde le temps (SEC) ; un système de
  58 km qui dure 3,5 jours est un choix de cette équivalence, pas une mesure.
