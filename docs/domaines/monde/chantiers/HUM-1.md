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
- **Statut** : ouvert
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
- **Dernier point de cap** : c207d6f (2026-12-13, ouverture)
- **Dérogations** : aucune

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
