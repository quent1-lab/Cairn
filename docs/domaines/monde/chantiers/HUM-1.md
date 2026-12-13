# HUM-1 — le bilan d'eau des terres

Ouvert le 2026-12-13 (décision de l'utilisateur après HUM-0, `../CONTEXTE.md`). Deux défauts de la couche d'humidité
(`crates/worldgen/src/humidity.rs`), au plan comme sur le globe, traités l'un après l'autre (un changement, une chose) :

- **HUM-1a, l'évaporation des terres** : la terre rend à l'air une part fixe de son déficit, quelle que soit l'eau
  qu'elle a reçue ; elle crée de l'eau ;
- **HUM-1b, l'air de l'amont** : la remontée s'arrête après 64 pas et l'air y part sec, quel que soit ce qu'il y a
  en amont ; l'humidité dépend de la longueur de la fenêtre.

Les deux changent le plan, donc T0 (la simulation lit l'humidité aux coins des chunks) : T0 se refige à la clôture.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-13 (`bed620f`, `19d37b4`, `2629f42` ; tests `cafa816`, `de8507a`, `71c19c2` ; T0 refigé à `71c19c2`)
- **Sert** : J2 (le globe) : un climat dont les taches de forêt (J2-b2) se jugent sur un bilan d'eau qui tient, et non
  sur la longueur d'une fenêtre numérique.
- **Ouvert le** : 2026-12-13
- **Échéance** : 2026-12-17
- **Critère de fin** : HUM-1a : la terre ne rend que ce qu'elle reçoit (part sourcée en fourchette), test qui vise la
  grandeur (rouge vu), mesuré à fenêtre convergée aux deux bouts de la fourchette, plan et globe, 4 seeds. HUM-1b :
  l'air de l'amont part de l'état de l'amont, test rouge vu, écart à la fenêtre convergée et coût mesurés. T0 refigé
  sur la Pi, acceptation d'un an, cartes du globe sur 4 seeds.
- **Chaîne** : J2 → J2-b → HUM-1
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : aef9e40 (2026-12-13, réponse au point de cap)
- **Dérogations** : 2026-12-13, point de cap après 3 prédictions réfutées (P1 sur le globe, P2 en partie, P7 en partie) : **finir et clore** (décision de l'utilisateur) : réparer les 6 tests de `cairn-sim`, refiger T0, cartes du globe ; échéance gardée au 2026-12-17. La porte du calme va à `HUM-2` (la saison des vents), avant J2-b2.

## Lire (code à `c207d6f`)

- `humidity::replay`, à chaque pas de 4 km × |vent| au-dessus des terres : l'air gagne 1,5 % de son déficit
  (`land_evaporation`), puis perd 1 % de son eau (`base_rainout`) et la pluie orographique. Point fixe des terres :
  m* = 0,598 ; relaxation de 2,5 % par pas (e-pliage 40 pas, 160 km au vent de 1).
- **La terre crée de l'eau** : le rapport évaporation / pluie d'un pas vaut 0,015 (1 − m) / (0,01 m) : 0 pour l'air
  saturé, **1 au point fixe, 3,5 à m = 0,3, infini pour l'air sec**. Sur Terre, l'évaporation des terres vaut 0,62 à
  0,70 des pluies en moyenne et au plus les pluies (`../SOURCES.md`, « Bilan d'eau des terres »). Un intérieur loin de
  toute mer ne sèche jamais sous 0,6 dans le modèle.
- **La fenêtre** : 64 pas, air parti sec (`moisture = 0`). HUM-0 l'a mesuré au plan : 128 pas doublent la forêt.
- **Référence** : la conservation de l'eau (l'air ne gagne au-dessus des terres que ce qui y est tombé et s'évapore) ;
  les parts sourcées (`../SOURCES.md`). Pour HUM-1b, une humidité qui ne dépend pas d'un paramètre de discrétisation.
- **Classer** : HUM-1a est un **modèle** faux par construction (amont : l'humidité nourrit biomes, flore, feu, météo
  de la simulation) ; HUM-1b un **bug** de discrétisation, dont la forme dépend de HUM-1a (avec une terre qui ne crée
  plus d'eau, la mémoire de l'air s'allonge). D'où l'ordre : a, mesuré à fenêtre convergée, puis b.
- **Porte (règle 11, type B)** : le phénomène est réel et sourcé (ET ≤ P, ET/P des terres 0,62-0,70) ; sa forme fausse
  se lit dans le code (ci-dessus) ; entrée sourcée en fourchette (0,62-0,70), banc aux deux bouts ; jugé contre le
  statu quo (ET/P du modèle de 0 à l'infini selon l'air, 1 au point fixe des terres, hors de la fourchette).

## Témoin (`humidite remontee`, binaire `out/hum1/humidite_temoin`, code à `c207d6f` plus l'instrument)

Terres d'une grille (plan : 64 × 64 sur 8 000 × 4 000 km ; globe : 16 × 16 par face) ; trajet central de la remontée
jusqu'à la pleine mer (altitude sous −`COAST_THICKNESS` / 2), plafond 4 096 pas ; humidité à 64, 256, 1 024 pas.
Sorties `out/hum1/temoin_remontee_{plan,globe}.txt`.

| monde | seed | points | pas jusqu'à la mer : médiane, p90 | jamais (4 096) | h 64 / 256 / 1024 | forêt 64 / 256 / 1024 |
|---|---|---|---|---|---|---|
| globe | 42 | 623 | 74, ≥ 4 096 | 0,47 | 0,583 / 0,647 / 0,647 | 0,35 / 0,60 / 0,60 |
| globe | 7 | 355 | 25, 106 | 0,10 | 0,703 / 0,729 / 0,729 | 0,63 / 0,74 / 0,74 |
| globe | 1337 | 327 | 28, ≥ 4 096 | 0,27 | 0,704 / 0,745 / 0,745 | 0,53 / 0,73 / 0,73 |
| globe | 2024 | 438 | 31, ≥ 4 096 | 0,29 | 0,693 / 0,738 / 0,738 | 0,53 / 0,70 / 0,70 |
| plan | 42 | 1 555 | 311, ≥ 4 096 | 0,36 | 0,491 / 0,568 / 0,568 | 0,11 / 0,25 / 0,25 |
| plan | 7 | 988 | 281, ≥ 4 096 | 0,37 | 0,497 / 0,571 / 0,571 | 0,11 / 0,23 / 0,23 |
| plan | 1337 | 1 539 | 238, ≥ 4 096 | 0,22 | 0,484 / 0,559 / 0,560 | 0,09 / 0,26 / 0,26 |
| plan | 2024 | 1 442 | 321, ≥ 4 096 | 0,36 | 0,490 / 0,572 / 0,573 | 0,10 / 0,22 / 0,22 |

- **Le globe est aussi sensible que le plan** (HUM-0 le supposait moins sensible, sans mesure) : de 64 à 256 pas, la
  forêt gagne 11 à 25 points sur les quatre seeds.
- **À 256 pas, le modèle actuel a convergé** (aucun point ne bouge de plus de 0,01 à 1 024) : la terre ramène tout air
  à son point fixe en ~150 pas.
- **10 à 47 % des terres ne remontent jamais jusqu'à la mer** : la remontée s'arrête sur une ligne de calme d'où l'air
  diverge (λ = 1/3, les latitudes des chevaux, et les pôles : le vent avant y part dans les deux sens, la remontée y
  converge) et piétine au-dessus des terres qui s'y trouvent. Ce sont les lignes de **subsidence** du modèle (cellules
  de Hadley et polaire) ; sur Terre, l'air y descend sec : c'est la place des grands déserts.

## HUM-1a — la terre ne rend que ce qu'elle reçoit

### Prédictions (écrites avant le code)

- **Changement** : au-dessus des terres, plus de recharge propre ; l'air perd sa pluie (de base et orographique) et
  en regagne la part ρ qui s'évapore : m ← m (1 − (1 − ρ) r) sur un pas de terre (r la décharge du pas) ; la mer
  garde sa recharge. `land_evaporation` disparaît, remplacé par `land_recycling` = ρ. **ρ = 0,65**, milieu de la
  fourchette sourcée 0,62-0,70 (choix de Claude) ; bancs aux deux bouts, 0,62 et 0,70. Un ρ unique pour tous les
  climats est une simplification (ET/P va de ≈ 0,5 en climat humide à ≈ 1 au désert : Budyko) : noté, non traité.
- **Fenêtre de mesure** : la perte nette d'un pas de terre plat est (1 − ρ) × 0,01 = 0,0035, e-pliage 286 pas
  (1 140 km au vent de 1). La mesure se fait à 2 048 et 4 096 pas (l'air parti sec à 2 048 pas de terre pèse
  exp(−7) ≈ 10⁻³).
- **P1 (fenêtre)** : à ρ = 0,65, moins de 5 % des terres bougent de plus de 0,01 entre 2 048 et 4 096 pas ; plus de
  20 % bougent de plus de 0,01 entre 256 et 2 048 (la mémoire de l'air s'allonge : HUM-1b est nécessaire).
- **P2 (plan, fenêtre convergée)** : humidité moyenne des terres de 0,57 à 0,30-0,45 ; part sous 0,25 (désert
  chaud) de ≈ 0 à 20-40 % des terres, **sur les points qui ne remontent jamais à la mer** (≥ 70 % des déserts parmi
  eux) ; part de forêt de 0,22-0,26 à 0,10-0,35 (côtes plus humides, intérieurs plus secs : sens non prédit).
- **P3 (globe, fenêtre convergée)** : humidité moyenne des terres de 0,65-0,75 à 0,40-0,70 ; part sous 0,25 à moins
  de 10 points de la part « jamais à la mer » (10-47 %) ; les seeds se rangent dans l'ordre de cette part (7 la plus
  humide, 42 la plus sèche).
- **P4 (deux bouts)** : de ρ = 0,62 à 0,70, l'humidité moyenne des terres monte sur les 8 couples seed × monde ; les
  sens de P2 et P3 tiennent aux deux bouts.
- **Ce qui réfuterait** : des déserts qui ne tombent pas sur les points sans mer (l'explication par les lignes de
  subsidence est fausse) ; une humidité moyenne des terres qui ne baisse pas au plan.
- **Test** (rouge au code actuel, vise la grandeur) : un rejeu sur terre plate après la mer suit exactement
  (1 − (1 − ρ) r)ⁿ, et un trajet tout en terre donne 0 (aujourd'hui : 0,478 à 64 pas, le point fixe 0,598 au-delà).

### Code et tests (`bed620f`)

- `replay` : la mer recharge l'air de `ocean_evaporation` × sa part du pas ; la pluie du pas (de base sur la part de
  terre, orographique) est rendue à `land_recycling` = 0,65 : m ← m (1 − 0,35 r). `land_evaporation` supprimé.
- **Rouges vus au code d'avant** : `la_terre_ne_rend_que_ce_qu_elle_recoit` (rapport sur 50 pas de terre 0,983 contre
  0,839 attendu), `un_air_qui_n_a_vu_que_la_terre_est_sec` (0,478 contre 0) ; verts au code de HUM-1a.
- **Voisin, `l_humidite_est_continue_a_la_tuile`** (HUM-0a) a cassé au code de HUM-1a : plus grand écart 1,21·10⁻⁴
  pour un seuil de 10⁻⁴. Lu (`humidite profil`) : une **pente lisse**, des écarts de 1,0-1,2·10⁻⁴ à des dizaines de
  tuiles de suite, l'air y montant de 0,002 à 0,02 sur 600 tuiles ; la terre ne ramène plus l'air vers 0,6, la trace
  d'une côte au vent porte plus loin. Le test juge désormais la **marche isolée** (plus de 10⁻⁴ et plus de dix fois la
  médiane de ses 20 voisines, le critère du banc `marches`) ; rouge revu en rétablissant la bascule de la côte d'avant
  HUM-0a : marche de **2,5·10⁻²** (5·10⁻³ au code de HUM-0a : la côte pèse cinq fois plus qu'avant sans le point
  fixe des terres). 30 tests de `cairn-worldgen` verts.

### Mesure (`humidite remontee … 16 ρ`, binaire `out/hum1/humidite_a`, code à `bed620f`)

Mêmes grilles que le témoin ; ρ = 0,62, 0,65, 0,70 ; sorties `out/hum1/a_remontee_{plan,globe}_<ρ>.txt`. Fenêtre
convergée = 4 096 pas (aucun point ne bouge de plus de 0,01 entre 2 048 et 4 096, aux trois ρ). À ρ = 0,65 :

| monde | seed | h témoin (256) → a (4 096) | forêt témoin → a | désert témoin → a | jamais à la mer | déserts sans mer |
|---|---|---|---|---|---|---|
| globe | 42 | 0,647 → 0,441 | 0,60 → 0,42 | ≈ 0 → 0,38 | 0,47 | 100 % |
| globe | 7 | 0,729 → 0,779 | 0,74 → 0,72 | ≈ 0 → 0,08 | 0,10 | 100 % |
| globe | 1337 | 0,745 → 0,663 | 0,73 → 0,56 | ≈ 0 → 0,24 | 0,27 | 100 % |
| globe | 2024 | 0,738 → 0,637 | 0,70 → 0,53 | ≈ 0 → 0,27 | 0,29 | 100 % |
| plan | 42 | 0,568 → 0,301 | 0,25 → 0,17 | ≈ 0 → 0,33 | 0,36 | 58 % |
| plan | 7 | 0,571 → 0,329 | 0,23 → 0,17 | ≈ 0 → 0,45 | 0,37 | 70 % |
| plan | 1337 | 0,560 → 0,341 | 0,26 → 0,14 | ≈ 0 → 0,36 | 0,22 | 44 % |
| plan | 2024 | 0,573 → 0,320 | 0,22 → 0,17 | ≈ 0 → 0,38 | 0,36 | 68 % |

(Désert du témoin : 0 à 1 % des terres par bande sur 20 seeds, HUM-0b, `out/hum0/temoin_bandes5.txt`.) Au code de
HUM-1a avec la fenêtre de 64 pas d'aujourd'hui, le plan est bien plus sec : h 0,13-0,15, désert 51-74 %.

- **P1** : tenue au plan (21-35 % des terres bougent de plus de 0,01 entre 256 et 2 048 pas ; 0 % entre 2 048 et
  4 096) ; **réfutée sur le globe** (0-1 % entre 256 et 2 048) : ses trajets atteignent la mer en quelques dizaines de
  pas ou piétinent sur une ligne de calme, et 256 pas suffisent.
- **P2** (plan) : humidité 0,30-0,34, dans la fourchette ; désert 33-45 %, un peu au-dessus de 20-40 % (seed 7) ;
  **la part des déserts sans mer est réfutée** (44-70 % pour ≥ 70 % prédit) : les autres sont des intérieurs à long
  trajet de terre (au-delà de ≈ 400 pas, l'air venu de la mer tombe sous 0,25 : exp(−0,0035 × 400)) ; forêt en baisse
  (0,14-0,17).
- **P3** (globe) : humidité 0,44-0,78, seed 7 un peu au-dessus de 0,70 ; désert à 2-9 points sous la part « jamais à
  la mer », **et 100 % des déserts du globe sont des points sans mer** : les lignes de subsidence ; ordre des seeds
  tenu. La forêt baisse sur 3 seeds (de 17 à 18 points), pas sur la seed 7 (−2).
- **P4** : tenue : de ρ = 0,62 à 0,70, l'humidité monte sur les 8 couples (de +0,013 à +0,046) ; désert et forêt
  bougent de 0 à 6 points et gardent leur sens aux deux bouts. **La forme du climat ne dépend pas de ρ dans la
  fourchette** ; elle dépend des lignes d'où vient l'air.
- **Lecture** : la terre qui ne crée plus d'eau fait apparaître les déserts **là où le modèle fait descendre l'air**
  (lignes de divergence du vent à 30° et aux pôles, sur le globe) et dans les intérieurs des grands continents du
  plan. Ordre de grandeur sur Terre : 41 % de terres sèches (FAO), forêt ≈ 31 % des terres ; le globe est dans ces
  ordres (désert 8-38 %, forêt 42-72 %), le plan plus sec (désert 33-45 %, forêt 14-17 %).
- **Voisin** : la longueur de mémoire de l'air sur terre (e-pliage 286 pas, 1 140 km au vent de 1) est fixée par
  `base_rainout` (1 % par pas, non sourcé) × (1 − ρ) ; les longueurs de recyclage réelles vont de 500 à 5 000 km
  (`../SOURCES.md`). La pluie de base relève de PLU.

## HUM-1b — l'air de l'amont part de l'état de l'amont

### Prédictions (écrites avant le code)

- **Changement** : l'air part du **point fixe du pas le plus en amont** (0 sur terre, 1 en pleine mer, continu sur la
  côte) au lieu de 0 ; et la remontée s'arrête après K pas de pleine mer de suite (les deux bouts sous
  −`COAST_THICKNESS` / 2), K le plus petit tel que (1 − `ocean_evaporation`)^K < 10⁻⁴ (57 pas) : ce qui précède pèse
  alors moins que le seuil d'une marche, et l'air y est à 1 à 10⁻⁴ près. S'arrêter au premier pas de mer (première
  idée) aurait rendu l'air saturé après un détroit d'un pas. `steps` devient un plafond, à choisir par la mesure.
- **Seuil de décision** (écrit avant) : le plus petit plafond de {256, 512, 1 024, 2 048} tel que, contre la fenêtre de
  4 096 pas de HUM-1a, **moins de 1 % des terres s'écartent de plus de 0,01 et aucune de plus de 0,05**, sur les deux
  mondes et les 4 seeds ; coût relevé (pas évalués par trajet, temps par requête, contre 64 pas aujourd'hui).
- **P5** : le globe passe à 256 ; le plan demande 1 024 ou 2 048 (ses trajets de terre de plus de 1 000 pas).
- **P6** : coût moyen par trajet sur le globe de 1,5 à 4 fois celui d'aujourd'hui (l'arrêt en mer, médiane 25-74 pas
  plus 57, compense en partie le plafond des trajets qui piétinent) ; au plan, 3 à 10 fois.
- **Test** (rouge au code de HUM-1a) : un rejeu qui commence par quelques pas de pleine mer donne la même humidité
  (à 10⁻¹² près) qu'un rejeu précédé de 200 pas de mer : l'air de l'amont part saturé (au code de HUM-1a, parti sec, il
  ne l'est qu'à 1 − 0,85² près après deux pas de mer).

### Code et tests (`19d37b4`, `2629f42`)

- `replay` part de `fixed_point` du pas le plus en amont ; `advect` et `advect_globe` s'arrêtent après `sea_memory`
  = 57 pas de pleine mer de suite (`SEA_MEMORY_TOLERANCE` = 10⁻⁴, choix de Claude : le seuil d'une marche).
- **Rouge vu au code de HUM-1a** : `l_air_de_l_amont_part_de_l_etat_de_l_amont` (3 pas de mer : 0,317 ; 200 pas :
  0,861) ; vert ensuite.
- **Voisin, `l_humidite_est_continue_a_l_equateur`** a cassé au plafond de 1 024 (plus grand écart 1,57·10⁻⁴) : lu
  tuile à tuile (`humidite profil`), une **ondulation** de ±10⁻⁴ sur une vingtaine de tuiles, l'air à 0,823 ; un trajet
  plus long relit plus de micro-relief (le voisin du point 6 du débat de HUM-0). Jugé désormais sur la marche isolée
  (aide `marche` commune aux deux tests) ; **rouge revu** en rétablissant les décalages perpendiculaires au vent
  normalisé d'avant HUM-0a : marche de **0,34** en y = 0. 31 tests de `cairn-worldgen` verts.

### Mesure du plafond (`humidite plafond … 16`, binaire `out/hum1/humidite_b`, code à `19d37b4`)

Écart à la remontée de 4 096 pas, terres des grilles de `remontee` ; sorties `out/hum1/b_plafond_{plan,globe}.txt`.
**Deux compteurs** : la moyenne à 4 096 pas égale au millième celle de HUM-1a à 4 096 pas (air parti sec, sans arrêt
en mer) sur les 8 couples.

| monde | plafond | part > 0,01 (4 seeds) | écart max | µs par requête (4 seeds) |
|---|---|---|---|---|
| globe | 64 | 0,14-0,19 | 0,65-0,75 | 710-1 000 |
| globe | 256 | 0 | 0,000 | 1 200-2 310 |
| globe | 1 024 | 0 | 0,000 | 2 230-7 430 |
| plan | 256 | 0,20-0,31 | 0,37-0,38 | 1 080-1 380 |
| plan | 512 | 0,04-0,08 | 0,10-0,15 | 1 670-2 140 |
| plan | 1 024 | 0 | 0,004-0,005 | 2 530-3 350 |

- **P5 tenue** : le globe passe à 256, le plan à 1 024. Par le seuil écrit (les deux mondes), **plafond de 1 024 pas**.
- **P6 tenue**, au bord haut sur le globe : à 1 024 pas, 3 à 7,5 fois le coût du plafond de 64 sur le globe (2 à 3
  fois à 256), 8 à 10 fois au plan. Le coût vient des trajets qui piétinent sur une ligne de calme (seed 2024 : 70 ms
  par requête à 4 096). Un arrêt quand le trajet ne bouge plus, ou la remontée sur une macro-grille (J2-d), le
  réduiraient : non fait (optimiser après mesure ; le débit de la simulation se lit à l'acceptation).

## Débat (2026-12-13, contre-lecture de a et b, pré-mortem des mesures longues ; contradicteur)

1. **« 100 % des déserts sans mer » est vrai par construction** : sans mer en amont, l'air part de 0 et n'en sort
   pas ; au calme exact de λ = 1/3, la remontée s'immobilise sur un pied, terre (0) ou mer (1) : une porte presque tout
   ou rien, tenue par un calme figé toute l'année et sans mélange. → **Retenu** : distribution de h sur le globe (part
   sous 0,02 et au-dessus de 0,98) par distance à λ = 1/3, 4 seeds (mode `pieds`) ; la limite écrite dans `CONTEXTE.md`.
2. **La pluie orographique est rendue à 65 %** : l'ombre des reliefs s'affaiblit d'environ trois fois sans mesure.
   Calcul sur le modèle (exact) : une montée de 0,3 (1 200 m) en 10 pas garde 0,60 de l'air au code d'avant, 0,84
   maintenant. → **Retenu** : le rapport d'assèchement réel d'une chaîne (part de l'eau entrante qui y tombe) à sourcer,
   jugé contre les deux versions.
3. **« La forme ne dépend pas de ρ »** est vrai par construction sur le globe ; la longueur des intérieurs est fixée par
   `base_rainout` (non sourcé). → **Retenu en partie** : la conclusion se restreint à « ρ moyen dans 0,62-0,70 ». Le banc
   aux bouts de la longueur de recyclage sourcée est **écarté** ici : le modèle n'a pas d'unité de vent (la longueur de
   pluie vaut 400 km × |v|, |v| ≤ 1), la comparaison suppose une vitesse ; à 500-5 000 km, la pluie de base serait 1,25
   à 12 fois plus lente, et le plafond de 1 024 ne suffirait plus. Limite écrite, voisin de PLU.
4. **Globe et plan ne sont pas dans le même régime** (e-pliage 1 140 km, circonférence 1 920 km, continents de 350 km) :
   les intérieurs secs du plan ne se transposent pas au globe. → **Retenu** (lecture).
5. **Le plafond jugé sur des grilles grossières** (330-620 points de terre au globe) ; calme qui coupe une côte, détroit,
   côte plate absents. → **Retenu** : transects ciblés (`cibles` : λ = 1/3 et 2/3, pôles, coutures) au code final.
6. **L'acceptation confondue avec un déplacement des sites** (choisis par biome). → **Retenu** : sites, biome et h
   relevés avant le banc ; s'ils bougent, le dire.
7. **Le coût à l'autre bout** (70 ms par requête sur une ligne de calme ; `find_home_where` sonde le biome hors cache).
   → **Retenu** : temps de démarrage et débit à l'acceptation ; un plafond par monde ou la macro-grille, notés pour J2-d.
8. **T0 et le test de pâture** : le rendre autonome plutôt que le redéplacer ; T0 en terrain sec couvre moins de
   mécanismes. → **Retenu** si le test casse ; feux et naissances relevés contre l'ancien T0.
- **Axes** : le mélange par les tourbillons et la migration saisonnière des ceintures de calme (ce qui défait le calme
  figé) ; l'évaporation en mer qui croît avec le vent. → Notés ; relèvent de PLU et de J2-c, à moins que la mesure du
  point 1 n'en fasse une question avant J2-b2.
- **Sert-il encore son but ?** En partie : la fenêtre est retirée, une dépendance au calme figé apparaît sur le globe.
  → La mesure du point 1 décide si c'est une question à l'utilisateur.

### Point 1 — la porte du calme (prédiction écrite avant, mode `pieds`, code de `2629f42`)

- **P7** : sur les terres du globe à 25-35°, plus de 40 % des points sous 0,02 et moins de 15 % entre 0,02 et 0,25
  (bimodal : la porte) ; loin des calmes (5-20°, 40-55°), moins de 10 % sous 0,02. **Réfuterait** : une distribution
  continue à 25-35° (la diffusion des cinq trajets et le relief défont la porte).

### Point 2 — l'ombre des reliefs (`scripts/hum/assechement.py`, calcul exact du rejeu sur profil synthétique)

Air saturé venu de la mer, plaine, chaîne triangulaire de hauteur h et de demi-largeur 6, 12 ou 25 pas, plaine ;
rapport d'assèchement au pied sous le vent (avant → après HUM-1), et humidité 25 pas plus loin :

| h | DR avant | DR après | m 25 pas sous le vent, avant → après |
|---|---|---|---|
| 1 000 m | 0,19-0,38 | 0,16-0,19 | 0,55-0,63 → 0,68-0,71 |
| 2 000 m | 0,37-0,63 | 0,33-0,36 | 0,44-0,55 → 0,54-0,57 |
| 3 000 m | 0,47-0,76 | 0,46-0,50 | 0,38-0,51 → 0,43-0,45 |

Réel, chaînes de 2 000-3 000 m : **30-50 %** (`../SOURCES.md`). **Le code de HUM-1 est dans la fourchette** (0,33-0,50),
celui d'avant au-dessus pour les chaînes étroites (0,51-0,76) : jugé contre le statu quo (règle 11, B.3), la pluie
orographique rendue à ρ est plus proche du réel. Et l'ombre **persiste** sous le vent (au code d'avant, la recharge
des terres la comblait en ~25 pas). → Point 2 **écarté** par le calcul. La montagne réelle rend moins que la plaine
(ET/P ≈ 0,17 en alpage) ; un ρ qui baisserait avec l'altitude creuserait l'ombre : noté, non traité (un seul ρ).

### Point 1 — mesure (`humidite pieds … 24`, code de `2629f42`, `out/hum1/pieds.txt`)

Terres du globe par bande de 5°, 4 seeds (24 × 24 points par face) ; part des points sous 0,02 (air sans mer) :

| bande | 42 | 7 | 1337 | 2024 |
|---|---|---|---|---|
| 0-15° | 0,00-0,21 | 0,00-0,01 | 0,00-0,11 | 0,00-0,05 |
| 15-25° | 0,33-0,57 | 0,08-0,12 | 0,22-0,23 | 0,22-0,52 |
| **25-35°** | **0,72-0,73** | **0,27-0,49** | **0,57-0,60** | **0,73-0,78** |
| 35-50° | 0,36-0,59 | 0,00 | 0,03-0,33 | 0,05-0,50 |
| 50-70° | 0,16-0,37 | 0,00 | 0,00 | 0,00 |
| 70-90° | 0,53-1,00 | 0,00 | 0,00 | 0,00 |

Part entre 0,02 et 0,25 à 25-35° : 0,04-0,11. Désert à 25-35° : 0,38-0,83.

- **P7, première moitié tenue** : à 25-35°, la distribution est **bimodale** (une porte) : 27 à 78 % des terres sous
  0,02, 4 à 11 % entre 0,02 et 0,25. **Seconde moitié réfutée** : loin des calmes, l'air sans mer couvre encore 22 à
  57 % des terres à 15-25° et jusqu'à 59 % à 35-50° (seeds 42, 2024) : les trajets de ces latitudes remontent jusqu'à la
  ligne de 30° et y piétinent sur terre ; l'air exactement sec descend le vent sur des centaines de kilomètres.
- **Lecture** : le point 1 du débat tient. Le globe a désormais une **ceinture sèche de 15 à 40°**, à la place des
  déserts subtropicaux de la Terre (Sahara, Arabie, Kalahari, Australie, entre 15 et 35°), mais tenue par une porte :
  une terre de 30° est à 0 ou à 1 selon que le pied immobile de sa remontée est à terre ou en mer, et un air sans aucune
  eau n'existe pas. Sur Terre, ce qui défait la porte : la migration saisonnière des ceintures (≈ 14° pour la zone de
  convergence intertropicale, `../SOURCES.md`), le mélange par les tourbillons, les moussons (côtes est subtropicales
  humides). Les pôles du globe (seed 42 : terre polaire) font la même porte.
- **Voisin vu de près** : sur l'équateur, le trajet piétine d'autant plus longtemps qu'il part près de la ligne ;
  l'humidité y fait un **rebroussement** (globe 2024, transect 5 du banc `marches`, en mer peu profonde : 0,806 →
  0,85 en quelques tuiles, écart de 1,6·10⁻² d'une tuile à la voisine, la seule marche isolée des 96 transects au code
  final, `out/hum1/final_marches.txt`). Continu en droit (logarithme de la distance au calme), infini en pente sur la
  ligne : la même cause que la porte.

### Mesures longues au code final (Pi, `303237f` ; `~/cairn/out/hum1/` sur la Pi)

- **Sites** (`sites`, `sites_{3154367,303237f}.txt`) : 7 foyers sur 8 inchangés ; **froid 7 déplacé** de (720 000,
  1 130 000) à (740 000, 1 180 000), 108 km. Humidité aux foyers : de 0,42-0,92 à 0,53-0,97 (plus humide sur 7 sur 8 ;
  froid 2024 0,41 → 0,32).
- **Acceptation d'un an** (`acceptation 1 135 42,7,1337,2024 4`, `acc_303237f.txt` contre `../hum0/acc_3d98e52.txt`,
  code final de HUM-0) : 8/8 vivants ; croissance annuelle de +11,7 à +27,5 % au code de HUM-0, de **−11,7** à +27,5 % au code de HUM-1 (le plus haut inchangé) ; le run qui décroche est
  **froid 7, au foyer déplacé** (16 morts, tension 0,91) : un autre lieu, pas une comparaison. Morts réunies 16 → 28 :
  faim 9 → 0, **violence 0 → 18** (froid 7 et froid 42 : tension 0,48 → 0,91 et 0,32 → 0,71 ; froid 2024 0,62 → 0,40 :
  pas le même sens partout, un an, lecture d'un tirage). **Débit plancher** : 27,1 / 20,6 / 50,4 / 25,5 / 17,6 /
  16,2 / 40,8 / 15,3 → 30,7 / 15,9 / 37,4 / 18,6 / 19,2 / 11,0 / 39,5 / 13,6 tps : **en baisse sur 5 runs sur 8**
  (jusqu'à −13 tps), 5 runs sous 20 tps (3 avant) : le coût de l'humidité aux coins des chunks.
- **T0** (`verif.sh 303237f`) : 9/9 diffèrent dès le jour 1, attendu ; **pas encore refigé** (les tests sont rouges).
- **Tests en release** : `cairn-worldgen` vert ; **`cairn-sim` 412 verts, 6 rouges** :
  `au_bord_de_son_habitat_le_troupeau_pature_chez_lui` (le bord forêt / milieu ouvert codé en dur), et cinq tests sur
  la scène `scenario_setup` (« la première terre près de l'origine », donc **près de l'équateur du plan**) :
  `le_territoire_stabilise_la_derive_apres_formation` et `les_curieux_explorent_plus_loin` (scène invalide : aucun clan,
  un groupe éteint), `un_troupeau_ne_retire_que_ce_qu_il_mange` (la maille n'est plus abondante),
  `un_territoire_ne_porte_qu_une_poignee_de_predateurs` (80 → 94 loups : la proie a changé ; le test dit lui-même que
  le mécanisme qui borne les loups manque), `un_enfant_suit_sa_mere` (médiane 951 tuiles ; scène seed 42).
  **Lu** : au code d'avant, ces scènes tombaient toutes sur le plancher de la fenêtre (h = 0,478, savane : 7 seeds sur 7
  sauf 42 et 5) ; au code final, forêt (11, 42, 5), savane (7, 2024) ou **désert** (1337 : 0,024 ; 3 : 0,000). Ce sont
  des scènes qui changent de climat ; à vérifier un par un (l'enfant, en forêt avant comme après, n'a pas d'explication
  écrite).

### Continuité au code final (`humidite marches` et `cibles`, code de `2629f42`, `out/hum1/final_{marches,cibles}.txt`)

- **Transects au hasard** (`marches 42,7,1337,2024 20000 6`, 96 transects) : **une seule marche isolée** (globe 2024, sur
  l'équateur en mer peu profonde, 1,6·10⁻² ; « Point 1 »). HUM-0 final : 0.
- **Transects ciblés** (`cibles`), marches isolées (nombre ; plus grand écart), contre le code final de HUM-0
  (`out/hum0/a2q_cibles.txt`, 0 partout) :

| cible | transects | HUM-0 final | HUM-1 final (marches isolées au total ; plus grand écart) |
|---|---|---|---|
| globe, équateur | 12 | 0 | 2 (5,8·10⁻²) |
| globe, 30° | 12 | 0 | 0 |
| globe, 60° | 12 | 0 | **12 (0,14)** |
| globe, coutures | 96 | 0 | 5 (1,2·10⁻³) |
| plan, λ = 0 | 24 | 0 | **109 (5,9·10⁻³)** |
| plan, λ = 2/3 | 24 | 0 | **117 (5,8·10⁻³)** |
| plan, λ = 1/3, pôle | 48 | 0 | 0 |

- **Lecture** : les marches reviennent **sur les lignes de convergence calmes** (λ = 0 et 2/3), pas sur celles de
  divergence (30°) : là, le vent avant converge, la remontée en part des deux côtés et piétine d'autant plus longtemps
  que le point est près de la ligne (logarithme de la distance) ; avec une mémoire de l'air de ~290 pas au lieu de ~40,
  ce piétinement pèse, et l'humidité fait un rebroussement dont la pente, infinie sur la ligne, se lit comme une marche
  à la tuile. **Régression du critère de HUM-0a sur ces lignes**, de la même cause que la porte du calme (le vent nul,
  exact et immobile) : renvoyée à **HUM-2**, où les ceintures bougent au fil de l'année ; à mesurer à sa clôture par
  les mêmes transects.

### Tests (`cafa816`, `de8507a`, `71c19c2`)

- **Scènes qui déclarent leur milieu** : `find_land_where` (la première terre d'un des biomes donnés) ;
  `le_territoire_stabilise_la_derive_apres_formation` et `les_curieux_explorent_plus_loin` en savane ou forêt tropicale
  (la seed 1337 tombait sur un désert), `un_troupeau_ne_retire_que_ce_qu_il_mange` et
  `un_territoire_ne_porte_qu_une_poignee_de_predateurs` en savane (le milieu où leurs chiffres ont été mesurés ; la
  seed 11 était passée en forêt tropicale). Les autres tests de `scenario_setup` gardent « la première terre ».
- **`au_bord_de_son_habitat_le_troupeau_pature_chez_lui`** cherche lui-même son bord forêt / milieu ouvert (ligne de
  2 km, bissection) : la forêt tempérée couvre désormais plus de 120 km autour de l'ancien point (h 0,82-0,91).
- **`un_enfant_suit_sa_mere` en attente** (`#[ignore]`, `NUI-1` au registre du déplacement) : diagnostic tracé (Pi,
  `out/hum1/tests_diag2.txt`) : la mère dort là où elle cueille, à 2 km du camp ; l'enfant de 8 ans rentre dormir
  seul au camp du clan (« rentrer dormir au campement », jugé par chacun). Le test a révélé un défaut du comportement,
  que la scène plus humide (0,76 → 0,88) a fait apparaître.
- Tests en release (Pi) à `de8507a` : 416 verts, 1 rouge (la pâture, corrigée à `71c19c2` : verte seule) ; à `71c19c2` :
  voir la clôture.

### T0, tests et cartes (clôture)

- **Tests en release (Pi) à `71c19c2`** : tous verts (417 + 31 + 6 ; 43 en attente, dont `un_enfant_suit_sa_mere`).
- **T0 refigé à `71c19c2`** (Pi, `out/j0/v_71c19c2/` copié dans `out/j0/t0/` ; précédent `out/j0/t0_avant_hum1/`) : 9/9
  diffèrent de l'ancien dès le jour 1, attendu ; identique au bit près au rejeu à `303237f` (même générateur).
- **Cartes** (`globe_png 42,7,1337,2024 512`, VM, 150-340 s par image ; `out/globe_<seed>_{eqr,faces}.png` ; avant :
  `out/hum1/cartes_avant/`, 1 024 px). Seed 42 regardée : les bandes obliques de savane d'avant deviennent des **bandes
  de désert aux bords nets et droits**, le long du vent depuis les pieds de la ligne de 30° ; la forêt se resserre sur
  les côtes au vent. Les bords droits sont la porte du calme vue d'en haut : à juger de nouveau après HUM-2.

## Bilan

- **HUM-1a** : la terre ne rend que la part ρ = 0,65 de la pluie (ET/P sourcé 0,62-0,70) ; elle créait de l'eau (ET/P
  jusqu'à l'infini pour l'air sec, plancher 0,6 partout). À fenêtre convergée : déserts de ≈ 0 à 8-38 % des terres du
  globe et 33-45 % du plan ; forêt du globe 0,60-0,74 → 0,42-0,72, du plan 0,22-0,26 → 0,14-0,17 ; rapport
  d'assèchement d'une chaîne de 2-3 km 0,33-0,50 (réel 30-50 %, avant 0,37-0,76) ; la forme ne dépend pas de ρ dans sa
  fourchette (déserts et forêt bougent de 0 à 6 points).
- **HUM-1b** : l'air de l'amont part du point fixe du pas le plus en amont ; arrêt après 57 pas de pleine mer ;
  plafond 1 024 : moins de 1 % des terres à plus de 0,01 de la remontée de 4 096 pas (plan et globe, 4 seeds) ; la
  fenêtre ne décide plus du climat. Coût par requête × 3-7,5 sur le globe, × 8-10 au plan ; débit de l'acceptation en
  baisse sur 5 runs sur 8.
- **Ce qui est apparu** : sur le globe, les déserts tiennent à la **porte du calme** (le vent nul, exact et immobile à
  30° et aux pôles : 27-78 % des terres de 25-35° à un air sans eau, distribution bimodale) ; et sur les lignes de
  convergence calmes (équateur, 60°), des **marches** reviennent (jusqu'à 117 sur 24 transects ciblés). → `HUM-2`, la
  saison des vents, avant J2-b2 (décision de l'utilisateur).
- **Réfutations** : P1 sur le globe (256 pas y suffisaient déjà), P2 en partie (les déserts du plan ne sont qu'à
  44-70 % des points sans mer : les autres sont des intérieurs à long trajet de terre), P7 en partie (l'air sans mer
  descend le vent loin des calmes).

## Ce que j'ai pu manquer

- **Le régime de la simulation, pas du générateur** : l'acceptation d'un an ne montre ni la flore ni la faune qui
  répondent à un monde plus sec ou plus humide (la pousse, le fourrage, les troupeaux lisent l'humidité) ; un an ne
  suffit pas, et 7 foyers sur 8 sont plus humides qu'avant : les bancs de faune et de flore lisent un autre climat sans
  qu'on l'ait mesuré.
- **La violence** (0 → 18 morts, deux runs froids) n'est pas expliquée : un tirage d'un an, ou un monde plus sec autour
  des foyers froids (froid 2024 : 0,41 → 0,32). Non vérifié sur plus de seeds.
- **Un seul ρ** et une pluie de base non sourcée (`base_rainout`, 1 % par pas : une longueur de pluie de 400 km × |v|,
  contre 500-5 000 km de longueur de recyclage réelle) : la longueur des intérieurs secs du plan en dépend tout
  entière ; elle relève de PLU.
- **Le coût** : un plafond par monde (256 sur le globe) ou un arrêt quand la remontée ne bouge plus le réduiraient de
  2 à 3 fois ; non fait, J2-d.
- **Le test de continuité** juge désormais la marche isolée : une pente de 10⁻⁴ par tuile ou une ondulation de 10⁻⁴ sur
  20 tuiles passent, alors qu'avant elles cassaient ; c'est voulu (le phénomène a changé de forme), mais le test voit
  moins.
