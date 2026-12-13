# HUM-0 — l'humidité en marches, et les bandes calmes sèches

Ouvert le 2026-12-13 (registre du domaine, contre-lecture de J2-a2, points 4 et 7 ; ordre validé par l'utilisateur,
`../CONTEXTE.md`). Deux défauts de la couche d'humidité (`crates/worldgen/src/humidity.rs`), dans le plan comme sur le
globe, traités l'un après l'autre (un changement, une chose) :

- **HUM-0a, les marches** : l'humidité saute d'environ 10⁻³ d'une tuile à la voisine, tous les 50 tuiles environ
  (vu le long d'une arête du globe à J2-a2) ;
- **HUM-0b, les bandes calmes** : là où le vent du modèle s'annule (équateur, 30°, 60°), l'air ne vient de nulle part
  et les terres sont sèches ; sur Terre, l'équateur et le front polaire sont parmi les bandes les plus arrosées.

Les deux changent le plan, donc T0 (la simulation lit l'humidité aux coins des chunks) : T0 se refige à la clôture.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-13 (`6f3f63a`, `3d98e52` ; T0 refigé à `3d98e52`)
- **Sert** : J2 (le globe) : un climat dont les taches de forêt (J2-b2) se jugent sans artefact (marches) ni désert
  faute de vent à l'équateur.
- **Ouvert le** : 2026-12-13
- **Échéance** : 2026-12-17
- **Critère de fin** : HUM-0a : la cause des marches mesurée, corrigée, test qui vise la grandeur du saut (rouge vu),
  transects remesurés (plan et globe, 4 seeds). HUM-0b : la référence sourcée (`../SOURCES.md`), le mécanisme choisi et
  écrit (choix de Claude ou décision de l'utilisateur), mesuré par bande de latitude sur 4 seeds et plus, test rouge vu.
  T0 refigé sur la Pi ; carte du globe sur 4 seeds.
- **Chaîne** : J2 → J2-b → HUM-0
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : d812bfe (2026-12-13, ouverture)
- **Dérogations** : aucune

## Lire (code à `d812bfe`)

- `humidity::advect` : remontée au vent de 64 pas de 4 km (le pas est proportionnel au vent local), altitude relevée
  à la tuile arrondie de chaque point ; `replay` rejoue les 65 altitudes de l'amont vers le point : sur la mer
  (`e ≤ 0`), recharge de 15 % du déficit ; sur terre, recharge de 1,5 %, puis décharge de 1 % plus
  2,5 × (montée du pas au-delà de 0,01). Cinq trajets parallèles décalés de 4 km perpendiculairement au vent, moyennés.
- `wind` : une seule enveloppe `−sin(3πλ)` pour les deux composantes ; le vent s'annule à λ = 0, 1/3, 2/3, 1.
- **Référence, HUM-0a** : une humidité de l'air est continue à l'échelle de 2 m ; un saut d'une tuile à la voisine est
  un artefact de discrétisation. **Référence, HUM-0b** : la répartition réelle des pluies selon la latitude
  (`../SOURCES.md`, à sourcer).
- **Classer** : HUM-0a est un **bug** de discrétisation (amont : l'humidité nourrit biomes et simulation) ; HUM-0b est
  un **modèle** (mécanisme absent : la convergence des vents).
- **Porte (règle 11)** : HUM-0a, défaut prouvé par construction, se démontre par un test. HUM-0b, type B : le
  phénomène est réel et sourcé (zone de convergence intertropicale), son absence se lit dans le code (portée nulle
  quand le vent s'annule) ; ses entrées se sourcent en fourchette avant le code.

## HUM-0a — les marches

### Témoin

`examples/humidite.rs marches` (binaire figé `out/hum0/humidite_temoin`, code à `d812bfe`, VM) : 6 transects de
20 000 tuiles (40 km) par seed et par monde, le long de x et de y en alternance, seeds 42 / 7 / 1337 / 2024 ; sortie
`out/hum0/temoin_marches.txt`. Un saut est un écart de plus de 10⁻⁴ entre deux tuiles voisines (la pente naturelle de
l'humidité est d'environ 10⁻⁵ par tuile).

**19 transects sur 48 ont des marches** (2 646 sauts au total), jusqu'à 9,5 sauts par km ; le plus grand saut va de
5·10⁻⁴ à **7,4·10⁻²** (globe, seed 2024, 4° de latitude) ; sur un transect qui en a, les sauts portent jusqu'à 100 % de
la variation (la pente entre deux marches est nulle). Plan : 3 seeds sur 4 (rien sur les 6 transects de la seed 7) ;
globe : 4 sur 4. Les transects sans saut sont en pleine mer (humidité 1) ou loin de toute côte au vent.

**Cause, lue sur une série** (`humidite serie plan 42 1622186 510433 20000 y`, `out/hum0/serie_plan42_t5.txt`) :
38 sauts de ±4,6 à ±6,4·10⁻³ sur 40 km, de signes alternés, à des distances quelconques (9 à 1 500 tuiles) : la
signature d'un point du trajet qui passe d'un côté à l'autre d'une côte découpée. Dans `replay`, la côte est une
bascule (`e ≤ 0` : recharge de 15 %, sinon 1,5 % et décharge) ; la montée orographique, elle, est continue (un `max`
est continu), elle ne fait que des coudes : le « seuil orographique » du registre n'est pas une cause de saut.

### Le changement (prévu, écrit avant)

**Le rejeu par pas, et non par point** : chacun des 64 pas du trajet (entre deux points relevés) porte une **part de
mer** lue sur l'interpolation linéaire de l'altitude entre ses deux bouts (`f = a/(a−b)` quand la côte le coupe) ; la
recharge vaut `f · 15 % + (1 − f) · 1,5 %` du déficit, la décharge de base `(1 − f) · 1 %`, la montée orographique
reste celle du pas (bout aval moins bout amont ramené à 0, au-delà de 0,01). Le point de départ, en amont, ne compte
plus pour lui-même (il ne fait que commencer le premier pas). Toutes les grandeurs deviennent continues en la position
de départ : un point qui franchit la côte fait glisser `f` de 0 à 1 sur la longueur d'un pas (4 km), au lieu de
basculer d'un coup. Aucune constante ne change. Ce n'est pas un choix de modèle : c'est l'intégrale du même trajet,
mieux approchée (la règle des rectangles devient celle des trapèzes pour la côte).

### Prédictions (écrites avant)

- **P1** : sur les 48 mêmes transects, **aucun saut de plus de 10⁻⁴** (le plus grand écart entre tuiles voisines sous
  10⁻⁴ partout). Réfutée si un transect garde plus de 0,1 saut par km.
- **P2** : l'humidité change peu ailleurs : sur les terres (grille de `bandes`, 4 seeds, plan et globe), écart moyen
  `|Δh|` sous 0,01 et moins de 2 % des points de terre changent de biome. Réfutée au-delà de 0,02 ou de 5 %.
- **P3** : sur la série de la seed 42, l'humidité des deux bouts du transect bouge de moins de 0,01 : les marches
  deviennent une pente, sans déplacer le niveau.
- **Test** : `l_humidite_est_continue_a_la_tuile` (plan, seed 42, x = 1 622 186, y de 518 600 à 519 200, trois sauts
  au témoin) : le plus grand écart entre tuiles voisines sous 10⁻⁴ ; rouge attendu à ≈ 5·10⁻³.

### Journal

- **Rouge vu** (code à `d812bfe`) : `l_humidite_est_continue_a_la_tuile` échoue, saut de 6,08·10⁻³ en y = 518 676.
- **Premier correctif insuffisant** (le rejeu par pas, part de mer `a/(a−b)`) : le test échoue encore, saut de
  9,65·10⁻⁴ en y = 518 677. Lu trajet par trajet (un test temporaire, retiré) : un seul des cinq trajets bouge ; son
  pas 54-55 a ses deux bouts au ras de l'eau (altitudes −3·10⁻⁶ et 5,3·10⁻⁵, puis −1,1·10⁻⁵ et 4,5·10⁻⁵ à la tuile
  suivante) : la part de mer passe de 0,05 à 0,20 pour 8·10⁻⁶ d'altitude. L'interpolation est continue mais sa pente
  est sans borne quand les deux bouts frôlent zéro (côte plate et découpée).
- **Second correctif** : la côte a une **épaisseur** en altitude (`COAST_THICKNESS` = 0,0025, soit 10 m, l'ordre du
  marnage ; **choix de Claude, non sourcé**, un paramètre de discrétisation) : la part de mer d'un point est une rampe
  de 1 à 0 sur cette épaisseur, et le pas en prend la moyenne exacte (primitive de la rampe). La pente de la part de
  mer est bornée par 1/0,0025. **Test vert** (`humidity::tests`, 4 s en debug).

- **Commit** `6f3f63a` (le rejeu par pas et la côte épaisse, test de la côte). Tests de `cairn-worldgen` verts (27 +
  5 du globe, coutures comprises).
- **P1 réfutée telle qu'écrite** (`humidite marches`, binaire `out/hum0/humidite_apres`, code de `6f3f63a`,
  `out/hum0/apres_marches.txt`) : 45 transects sur 48 n'ont plus aucun écart de plus de 10⁻⁴ ; trois en gardent
  (plan 1337 : 21 ; plan 2024 : 788 ; globe 1337 : 745 ; jusqu'à 6,8·10⁻⁴). Lus en série
  (`serie_plan2024_t5_apres.txt`, `serie_globe1337_t4_apres.txt`) : ce ne sont **pas des marches** mais des **pentes
  lisses** (écarts consécutifs du même signe qui montent et redescendent en cloche sur 150 tuiles ; 0,07 à 0,1 de
  variation sur 300 m à 5 km) : le point d'arrivée qui monte sur un relief fin (la décharge orographique du dernier
  pas). Le critère « aucun écart de plus de 10⁻⁴ » confondait pente et marche ; il est complété (après coup, dit ici)
  par un **saut isolé** : plus de 10⁻⁴ **et** plus de dix fois la médiane des écarts de ses 20 voisines.
- **Une seconde marche, d'une autre cause** : sur le globe (seed 2024, face 1), un saut de **7,2·10⁻²** survit, pile à
  la rangée 120 000, l'équateur de la face. Le vent y change de direction en s'annulant (alizés de nord-est contre
  alizés de sud-est : une convergence, juste au réel) ; les cinq trajets parallèles sont décalés sur la perpendiculaire
  **normalisée** du vent, qui pivote de 53° d'une tuile à l'autre. Les trajets, eux, sont continus (leur longueur tend
  vers zéro). Même défaut au plan (y = 0) : **0,21** entre deux tuiles (seed 42, x = 700 000, une côte à quelques km).
  Le commentaire du code disait déjà l'intention (« en zone de calme les décalages s'effondrent sur un point ») ; la
  normalisation ne la tenait qu'au calme exact.

### HUM-0a2 — l'équateur (écrit avant)

- **Changement** : la perpendiculaire des décalages a la longueur de la vitesse du vent rapportée au vent le plus fort
  (`WindField::max_speed`, √(1² + 0,5²)) : 4 km d'écart sous le vent le plus fort, moins ailleurs, rien dans un calme.
  Les trajets parallèles s'écartent comme le chemin parcouru s'allonge. Aucune constante nouvelle.
- **Test** `l_humidite_est_continue_a_l_equateur` (plan, seed 42, x = 700 000, y de −100 à 100) : **rouge vu**, saut de
  0,209 en y = 0 ; vert après.
- **P4** : sur les 48 transects, **aucun saut isolé** (a1 et a2 ensemble). Réfutée si un seul subsiste.
- **P5** : depuis le témoin, sur les points de terre (4 seeds, plan et globe), `|Δh|` moyen sous 0,02 et moins de 5 %
  des points qui changent de biome (a2 resserre les trajets là où le vent faiblit, sur tout le globe : plus que a1).
  Réfutée au-delà de 0,04 ou de 10 %. **P2** (a1 seul) se mesure à part, sur les mêmes points.

### Mesures après HUM-0a (a1 `6f3f63a`, a2 `4ca6458` ; VM)

- **P4 tient** (`out/hum0/a2_marches.txt`, binaire `humidite_a2`) : **aucun saut isolé** sur les 48 transects (témoin,
  même critère : **2 626 sauts isolés sur 19 transects**, `temoin_marches2.txt` ; après a1 seul : 8, tous sur le
  transect qui coupe l'équateur, `apres_marches2.txt`). Quatre transects gardent des écarts de plus de 10⁻⁴ (jusqu'à
  4,2·10⁻⁴), tous des pentes lisses.
- **P2 tient** (a1 seul contre le témoin, `scripts/hum/compare.py`, 4 seeds, 2 254 à 5 671 points de terre par monde
  et par seed) : `|Δh|` moyen 0,0018-0,0028, au plus 0,07 ; 0,2 à 0,4 % des points changent de biome.
- **P5 tient** (a1 + a2 contre le témoin) : `|Δh|` moyen 0,004-0,005 au plan, 0,009-0,013 sur le globe, mais **jusqu'à
  0,32 en un point** ; 0,5 à 0,9 % des points changent de biome au plan, 2,1 à 3,5 % sur le globe, presque tous dans un
  sens : **forêt tropicale → savane** (317 points du globe contre 15 dans l'autre sens). Lecture : près d'un calme, les
  trajets parallèles ne vont plus chercher l'air humide d'une côte voisine à 8 km ; la tuile ne voit plus que son
  propre trajet, court. Par bande de 5° (`a2_bandes5.txt`, 20 seeds), le profil ne bouge que de 0,011 au plus
  (25-35° : 0,582 → 0,571 ; 0-5° : 0,675 → 0,670) : l'effet est local, au bord des seuils de biome.
- **T0** (Pi, `verif.sh 4ca6458`, `out/j0/v_4ca6458/`) : **9/9 diffèrent dès le jour 1**, attendu (la simulation lit
  l'humidité aux coins des chunks). Effectifs du jour 1 presque inchangés (faune 1 009 contre 986 au plus) ; au jour 90,
  faune et chunks chargés s'écartent **dans les deux sens** selon la seed (faune : 5 hausses, 3 baisses, de −35 % à
  +110 %) : la divergence d'un système chaotique, qu'un T0 ne juge pas. Banc lancé (T0).
- **Test de la faune** `au_bord_de_son_habitat_le_troupeau_pature_chez_lui` : son point de bord forêt / milieu ouvert
  codé en dur (seed 42) ne l'est plus ; déplacé de 2 km (balayage le long de x), `eb75b8b`.

### Acceptation d'un an (prédiction écrite avant)

`acceptation 1 135 42,7,1337,2024 4` sur la Pi, au témoin (`d812bfe`) et après (`4ca6458`). **Prédiction** : aucun
critère du BRIEF ne change de verdict sur plus d'un run sur huit, et les écarts d'effectifs vont dans les deux sens.
**Réfutée** si un critère bascule sur deux runs ou plus dans le même sens. Banc lancé (acceptation).

## HUM-0b — les bandes calmes : lecture avant tout code

### Référence (calculée, `scripts/hum/zonal.py`)

GPCP v2.3, climatologie 1991-2020 (pluie, mm/jour) ; terres selon le masque NCEP ; vent de surface NCEP/NCAR
(sigma 0,995, 1991-2020, m/s, u vers l'est, v vers le nord) ; moyennes pondérées par l'aire, bandes de 10° :

| bande | pluie, toutes surfaces | pluie, terres | u | v |
|---|---|---|---|---|
| 80-90°N | 0,53 | 0,45 | +0,4 | +0,23 |
| 70-80°N | 0,92 | 0,82 | 0,0 | −0,15 |
| 60-70°N | 1,80 | 1,55 | +0,2 | −0,06 |
| 50-60°N | 2,42 | 1,89 | +1,6 | +0,62 |
| 40-50°N | 2,63 | 1,71 | +1,8 | +0,37 |
| 30-40°N | 2,50 | 1,68 | +0,6 | −0,09 |
| 20-30°N | 1,82 | 1,70 | −2,5 | −1,14 |
| 10-20°N | 2,72 | 2,17 | −3,1 | −1,22 |
| 0-10°N | 5,18 | 4,48 | −1,5 | +0,41 |
| 0-10°S | 3,91 | 5,42 | −2,8 | +1,59 |
| 10-20°S | 2,48 | 3,18 | −4,3 | +1,97 |
| 20-30°S | 2,01 | 1,89 | −2,5 | +1,14 |
| 30-40°S | 2,62 | 1,88 | +2,1 | −0,31 |
| 50-60°S | 3,07 | 2,16 | +7,1 | −1,98 |

Sur les terres, l'équateur reçoit **2,5 à 3 fois** la pluie des subtropiques (4,5-5,4 contre 1,7-1,9 mm/jour) ; les
moyennes latitudes des terres restent au niveau des subtropiques (1,7-1,9), les pôles au quart. Le vent d'est **ne
s'annule pas à l'équateur** (−1,5 à −2,8 m/s, soit un tiers à deux tiers des alizés les plus forts) ; il s'annule
vers 30-35° et 60-70°. Terres sèches (indice d'aridité de l'UNEP sous 0,65) : 41 % des terres (FAO,
https://www.fao.org/dryland-assessment/en/ ; recueilli par le sourceur, de seconde main). Qualitatif (Byrne et al.
2018, DOI 10.1007/s40641-018-0110-5) : la zone de convergence intertropicale doit sa pluie à la convergence d'humidité
des alizés, et porte 32 % de la pluie du globe ; Adler et al. 2017 (DOI 10.1007/s10712-017-9416-4) : minima
subtropicaux vers 20°, avec les grands déserts.

### Témoin (`humidite bandes 0..20 96`, binaire `out/hum0/humidite_temoin2`, code à `d812bfe`)

20 seeds, terres seules, bandes de 5° (globe : latitude vraie, 6 × 96 × 96 points pondérés par l'aire ; plan : λ × 90,
96 × 96 points sur 8 000 × 4 000 km) ; sortie `out/hum0/temoin_bandes5.txt`.

- **Plan** : humidité moyenne des terres de **0,48 à 0,52 dans toutes les bandes** ; aucune structure en latitude.
- **Globe** : 0,68 à 0-5°, 0,70-0,72 de 5 à 20°, **creux de 0,57-0,58 à 25-35°**, 0,71-0,72 de 40 à 55°, 0,66 à 60-65°,
  0,54-0,60 au-delà de 80°.
- **Points de terre sous 0,25 : 0 à 1 % dans chaque bande ; déserts (chauds ou froids) : 0 à 1 %**, sur les deux
  mondes et les 20 seeds.

### Lecture

- **Le défaut du registre n'existe pas sous cette forme** : aucune bande calme n'est un désert ; l'équateur du globe
  n'est qu'à −0,04 de ses voisines. Les bandes « désert » de la carte de J2-a2 (`out/globe_7_eqr.png`) sont de la
  **savane** (palette : savane 204-182-92, désert chaud 228-198-132, deux jaunes voisins) ; la phrase de J2-a2
  « l'intérieur du continent est en grande partie désert chaud » vient de la même lecture et est fausse.
- **Pourquoi aucun désert** : sur terre, le rejeu tend vers un équilibre où la recharge (1,5 % du déficit) compense la
  décharge de base (1 %) : `m* = 0,015 × 0,99 / (0,015 + 0,01 − 0,00015) ≈ 0,60`. Parti de 0 dans un calme (le trajet
  replié sur un point), il atteint ≈ 0,48 en 64 pas. Seule la pluie orographique descend plus bas (ombre des reliefs).
  Le plancher de l'humidité des terres est donc ≈ 0,5 partout, loin du seuil du désert (0,25).
- **L'écart réel est autre, et plus grand** : le modèle n'a ni la structure en latitude des pluies (équateur 3 fois
  plus arrosé que les subtropiques sur les terres) ni de déserts (41 % de terres sèches sur Terre). Les déserts réels
  des 20-30° viennent de l'air qui **descend** des cellules de Hadley (sec, il ne pleut pas), sous des alizés forts : le
  vent n'y manque pas. Le modèle n'a pas de mouvement vertical, et sa grandeur est l'humidité de l'**air qui arrive**,
  qu'une pluie appauvrit à l'endroit même où elle tombe (une pente au vent y est plus sèche que la plaine avant elle,
  au rebours du réel).
- **Classer** : modèle (amont : biomes, flore, faune et T0 lisent l'humidité). C'est le domaine de **PLU** (« la pluie
  a une saison », régimes de pluie par latitude, `PLU.md`) et de J2-c (le climat vrai), pas d'un correctif de HUM-0.
- **Le vent à l'équateur** (u nul dans le modèle, −1,5 à −2,8 m/s au réel) est un écart sourcé ; son effet n'est pas
  mesuré (débat, point 8) ; il rejoint la même reprise.

## Débat (2026-12-13, contre-lecture, contradicteur)

1. **Le plancher ≈ 0,5 n'est pas physique** : il vient de l'air parti sec et de la fenêtre de 64 pas (85-90° du globe :
   exactement 0,478 sur 7 seeds sur 20) ; les seuils de forêt (0,55 tropicale, 0,62 tempérée) tombent dessus : la
   forêt tempérée loin des côtes est impossible et le nombre de pas décide de la forêt tropicale. → **Retenu** :
   banc de convergence (64, 128, 256 pas) en observation, avant la question à l'utilisateur ; la correction (l'air de
   l'amont parti de l'état de l'amont, l'évaporation bornée par l'eau reçue) touche le bilan d'eau des terres et se
   décide avec lui.
2. **Le défaut des calmes existe, au seuil de la forêt** et non du désert : a2 a fait passer 317 points de forêt
   tropicale à savane près des calmes. → **Retenu** : part de forêt par bande, témoin et après.
3. **a2 n'est pas la bonne forme continue** : les trajets parallèles tiennent lieu de diffusion transverse ; le trajet
   dure un temps fixe (64 pas), donc l'étalement par diffusion ne dépend pas de la vitesse du vent ; l'étalement
   proportionnel au vent assèche les calmes. Autre forme continue : des décalages de rayon fixe dans toutes les
   directions. → **Retenu** : a2 remplacé (a2′, ci-dessous), jugé sur la continuité et le mécanisme écrits avant.
4. **Le saut isolé laisse passer une marche plus petite que dix fois la pente locale.** → **Retenu comme limite**
   (« ce que j'ai pu manquer ») ; les séries lues à la main confirment la lecture des quatre transects restants.
5. **Régimes non couverts** : λ = 1/3 et 2/3, pôles, coutures, côtes plates ; `elevation_globe` lit la mer hors des
   faces. → **Retenu** : transects ciblés (mode `cibles`).
6. **Les pentes lisses suivent le micro-relief** (l'altitude d'arrivée lue à la tuile ; une pente au vent plus sèche).
   → **Retenu comme voisin** de J2-b2 et du bilan d'eau ; non mesuré ici.
7. **GPCP valide la forme, pas un niveau**, et le modèle a une grandeur de pluie (la décharge du pas) ; le globe de
   305 km n'est pas dans le régime de la Terre. → **Retenu** : la comparaison reste une forme ; la pluie du modèle va à
   PLU.
8. **Ce qui reste déduit** : « le vent à l'équateur seul ne change presque rien » n'est pas mesuré. → **Retenu** : la
   phrase est retirée des conclusions (non mesuré).
- **Le chantier sert-il encore son but ?** HUM-0a oui ; HUM-0b tel qu'écrit non : la question avant J2-b2 est le bilan
  d'eau des terres. → **Retenu** : question à l'utilisateur.

### a2′ — les trajets parallèles aux quatre points cardinaux (écrit avant)

- **Changement** (remplace a2) : les quatre trajets latéraux partent à 8 km (`2 × lateral_step`) au nord, au sud, à
  l'est et à l'ouest **de la grille**, plus le trajet central ; aucune dépendance au vent. L'ensemble est invariant par
  quart de tour, donc continu à travers les coutures du globe (les repères des faces diffèrent d'un quart de tour) et
  près des pôles. Même coût (5 trajets). Choix de Claude : le rayon de 8 km reprend l'écart le plus grand d'avant.
- **Test** : `l_humidite_est_continue_a_l_equateur` reste le juge (rouge vu au témoin) ; les deux tests verts.
- **P6** : aucun saut isolé sur les 48 transects ni sur les transects ciblés. **P7** : par rapport au témoin, `|Δh|`
  moyen sous 0,02 et moins de 5 % de points qui changent de biome, sans sens dominant (au plus deux fois plus de
  points dans un sens que dans l'autre) ; la part de forêt tropicale à 0-5° ne baisse pas de plus d'un point.
  Réfutée si un sens domine (comme a2 : 317 contre 15).

### a2′ — mesures (VM)

- **Première forme, croix sur la grille** (binaire `humidite_a2p`, non commitée) : aucun saut isolé sur les 48
  transects (`a2p_marches.txt`) ni aux latitudes ciblées (`a2p_cibles.txt` : équateur, 30°, 60°, pôles ; le témoin y
  avait **182 sauts isolés à l'équateur du plan, 69 au pôle du plan, 608 à 60° et 243 à l'équateur du globe**,
  `temoin_cibles.txt`) ; mais **22 transects de couture sur 96 gardent un saut d'une tuile**, jusqu'à 3,1·10⁻²,
  pile sur l'arête. Lu à une couture près d'un coin (`humidite couture 2024 2159988 24646 1 0`) : l'altitude passe
  l'arête sans saut (1,6·10⁻⁵), l'humidité saute de 0,514 à 0,545. Ma prémisse (« les repères des faces diffèrent
  d'un quart de tour ») était fausse : le repère de la grille suit les lignes `u` de chaque face, et près d'un coin
  les lignes des deux faces se croisent de biais. Le défaut a2 (perpendiculaire au vent) n'avait pas ce défaut-là
  (indépendant de la face).
- **Forme retenue, croix sur le nord et l'est locaux** (`3d98e52`) : sur le globe, les quatre trajets partent au nord,
  au sud, à l'est et à l'ouest géographiques (au plan, c'est la croix de la grille, inchangée). Test
  `l_humidite_passe_l_arete_sans_saut` (`tests/globe.rs`) : **rouge vu** (3,1·10⁻², nord fixé au repère de la grille),
  vert. Tests de `cairn-worldgen` verts (28 + 6).
- a2′ contre a1, croix sur la grille (`compare.py a1_points.txt a2p_points.txt`) : `|Δh|` moyen 0,002-0,006, 0,3 à
  1,1 % des points changent de biome, **sans sens dominant** (globe : forêt tropicale → savane 65, l'inverse 41 ;
  plan : prairie → steppe 22, l'inverse 17). Contre le témoin, la part dans le sens sec vient de **a1** (plan : 31
  points vers le sec contre 3, `|Δh|` moyen −0,001) : le rejeu par pas compte 64 mises à jour au lieu de 65, et
  l'air des intérieurs, parti sec, monte d'un pas de moins vers son équilibre (le point 1 du débat, la fenêtre).
- **Forme retenue, mesures** (binaire `humidite_a2q`, code de `3d98e52`) :
  - **P6 tient** : aucun saut isolé sur les 48 transects (`a2q_marches.txt` ; quatre gardent des pentes lisses de plus
    de 10⁻⁴) ni sur les 228 transects ciblés (`a2q_cibles.txt` : coutures 0 sur 96, au lieu de 812 au témoin ; pôles du
    globe 0 ; plus grand écart aux coutures 2,5·10⁻⁴).
  - **P7 réfutée sur un point, tenue sur le reste** : contre le témoin, `|Δh|` moyen 0,003-0,004 (plan) et 0,005-0,007
    (globe), 0,2 à 1,1 % des points changent de biome ; mais sur le globe, forêt tropicale → savane 73 contre 32 dans
    l'autre sens (plus de deux fois). Contre a1, a2′ seul est équilibré (51 contre 34 ; plan 22 contre 17) : le sens
    vient de a1 (la fenêtre, ci-dessus). Part de forêt par bande de 5° (20 seeds, `temoin_bandes5f.txt` contre
    `a2q_bandes5.txt`) : **au plus un point d'écart** dans chaque bande, 0-5° du globe compris (0,77 → 0,76).

### La fenêtre de la remontée (débat, point 1 ; observation, `humidite convergence`, code de `3d98e52`)

Plan, grille de 64 × 64 points, terres seules (988 à 1 555 points par seed), 64, 128 et 256 pas de 4 km
(`out/hum0/a2q_convergence.txt`) :

| seed | h moyen 64 / 128 / 256 | part sous 0,55 | part en forêt |
|---|---|---|---|
| 42 | 0,491 / 0,557 / 0,568 | 0,84 / 0,46 / 0,42 | 0,11 / 0,25 / 0,25 |
| 7 | 0,497 / 0,560 / 0,571 | 0,81 / 0,48 / 0,45 | 0,11 / 0,22 / 0,23 |
| 1337 | 0,484 / 0,549 / 0,559 | 0,84 / 0,48 / 0,44 | 0,09 / 0,25 / 0,26 |
| 2024 | 0,490 / 0,561 / 0,572 | 0,84 / 0,44 / 0,39 | 0,10 / 0,20 / 0,22 |

**La remontée de 64 pas n'a pas convergé** : doubler sa longueur fait monter l'humidité des terres de 0,07 et **double
la part de forêt** (9-11 % → 20-25 %) sur les quatre seeds ; 256 pas n'ajoutent plus que 0,01. La forêt du plan est
fixée par la fenêtre numérique, pas par le climat : l'air de l'amont part sec (`moisture = 0`) et les intérieurs
montent vers l'équilibre des terres (≈ 0,6) d'autant plus que le trajet est long. Le commentaire d'origine (« portée
≈ 256 km : distance de pénétration de l'humidité océanique, intérieurs profonds secs ») prend pour un phénomène ce qui
est le bord de la fenêtre. Le globe, aux terres plus petites (côtes à moins de 256 km), y est moins sensible (non
mesuré). **Non corrigé ici** : le remède (l'air de l'amont parti de l'état de l'amont, ou une remontée jusqu'à la mer ;
l'évaporation des terres bornée par l'eau reçue) change le bilan d'eau des terres et double la forêt du monde de la
simulation : question à l'utilisateur, avant J2-b2.

### Acceptation et T0 au code final

- **Acceptation d'un an** (`acceptation 1 135 42,7,1337,2024 4`, Pi ; `out/hum0/acc_d812bfe.txt` contre
  `acc_3d98e52.txt`) : **la prédiction tient**. 8/8 runs vivants ; croissance annuelle de +11,7 à +27,5 % (témoin
  +16,7 à +27,5), écarts dans les deux sens (tempéré 7 et 2024 : −5 points ; tempéré 1337 et froid 1337 : +5 ; froid 42
  −10 ; froid 2024 +1,6). Un seul run bascule par critère : la mortalité devient nulle en tempéré 1337 ; le débit
  plancher passe sous 20 tps en froid 7 (21,2 → 16,2). L'acceptation au premier a2 (`acc_4ca6458.txt`) avait un run
  froid à −8,3 % (seed 42, 16 morts) : une autre trajectoire, sans suite au code final.
- **T0 refigé à `3d98e52`** (Pi, `out/j0/v_3d98e52/` copié dans `out/j0/t0/` ; précédent `out/j0/t0_avant_hum0/`) :
  9/9 diffèrent de l'ancien dès le jour 1, attendu. Tests de `cairn-sim` et `cairn-worldgen` en release sur la Pi :
  verts à `eb75b8b` ; à `3d98e52`, le test de pâture de la faune casse de nouveau (son bord forêt / milieu ouvert codé
  en dur a encore bougé) : déplacé de 400 tuiles, `3154367` ; **tous les tests verts à `3154367`** (418 + 28 + 6).

### Cartes (critère de fin)

`globe_png 42,7,1337,2024 1024` au code de `3d98e52` (VM, 270-400 s par image ; `out/globe_<seed>_eqr.png` et
`_faces.png` ; témoin de J2-b1 dans `out/hum0/temoin_globe_<seed>_eqr.png`). Seed 7 regardée : mêmes terres, mêmes
biomes à l'œil (savanes en bandes obliques le long du vent, forêt tropicale sur les côtes au vent) ; l'image ne départage
rien à 1,9 km par pixel : les tests et les transects jugent.

## Ce que j'ai pu manquer

- **Le saut isolé ne voit pas une marche plus petite que dix fois la pente locale** (débat, point 4) ; le test de
  raffinement (un vrai saut ne diminue pas quand l'échantillonnage s'affine) n'a pas tourné.
- **Les côtes plates** où joue `COAST_THICKNESS` ne sont pas ciblées ; le test de la côte tient de 5 à 20 m sur un seul
  transect.
- **Le pôle exact du globe**, où le nord n'est pas défini, reste un point singulier de la croix (les 16 transects
  polaires n'y voient rien).
- **Les pentes lisses suivent le micro-relief** (débat, point 6) : l'altitude d'arrivée se lit à la tuile et la
  décharge orographique du dernier pas assèche une pente au vent ; des taches de forêt de J2-b2 dessineraient des
  collines de quelques dizaines de mètres. Non mesuré.
- **Le test de pâture de la faune** dépend d'un point codé en dur : chaque changement du monde le casse ; le rendre
  autonome (chercher son bord) coûterait 8 minutes en debug.
- **La convergence n'est mesurée qu'au plan** ; sur le globe, la même fenêtre décide sans doute moins (terres plus
  petites), à mesurer avant J2-b2.

## Clôture (2026-12-13)

- **HUM-0a fait** : l'humidité n'a plus de marche (2 626 sauts isolés sur 19 transects au témoin, 0 après ; 0 sur 228
  transects ciblés, coutures et équateurs compris) ; trois causes trouvées et corrigées (la côte en bascule, la côte
  au ras de l'eau, la croix des trajets parallèles) ; trois tests rouges vus. `6f3f63a`, `3d98e52`.
- **HUM-0b sans objet sous sa forme** : aucune bande calme n'est un désert. L'écart réel au climat de la Terre est
  ailleurs (ni déserts ni structure des pluies en latitude) et, plus en amont, **la forêt du monde dépend de la
  longueur de la remontée** : question à l'utilisateur avant J2-b2.

