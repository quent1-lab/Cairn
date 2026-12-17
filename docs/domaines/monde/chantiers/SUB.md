# SUB — la subsidence

Ouvert et clos le 2026-12-17 (décision de l'utilisateur, registre de `../CHANTIERS.md`, après SEC). L'air qui descend entre
15 et 35° de latitude (la branche descendante de la cellule de Hadley) étouffe la convection : il pleut peu sous un air
qui reste pourtant chargé d'eau. C'est la cause réelle des déserts subtropicaux ; le modèle ne l'a pas. Jugé sur les
cartes des 4 seeds.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-17
- **Sert** : J2 (le globe) : un climat dont les déserts naissent aussi de leur cause réelle (la subsidence), lu par
  les biomes sur la bonne grandeur (la pluie), avant le mélange qui paie le relief (OMB), le vent qui varie avec la
  longitude, HUM-2b et les taches de forêt (J2-b2).
- **Ouvert le** : 2026-12-17
- **Échéance** : 2026-12-23
- **Critère de fin** : la grandeur que lisent les biomes décidée et en service (le plan inchangé au bit près) ; la
  subsidence sourcée en fourchette (forme en latitude et force), test rouge vu qui vise la grandeur ; déserts, humidité,
  pluie et coût mesurés aux deux bouts et au milieu sur 4 seeds ; le témoin des plaines (h selon la distance à la mer
  et selon le trajet au vent) ; cartes des 4 seeds montrées à l'utilisateur.
- **Chaîne** : J2 → J2-b → SUB
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : 9c5a18d (2026-12-17, point de cap posé à ce commit, après la contre-lecture ; la décision, clore et SUB-2 éteinte, est enregistrée au commit de clôture qui le suit)
- **Dérogations** : 2026-12-17, point de cap (trois prédictions réfutées en partie : U4, B4 sur toutes les terres,
  B7 ; contre-lecture, points 1 et 3) : **clore SUB, SUB-1 en service, SUB-2 éteinte** (décision de l'utilisateur, sur
  les cartes des 4 seeds) ; la place de la ceinture attend la saison des vents (HUM-2b) et le vent qui varie avec la
  longitude (fait : VLO, 2026-12-17) ; ensuite OMB. Le témoin des plaines, non fait, part avec OMB.

## Lire (état à l'ouverture, `5810394`)

- **Ce que lisent les biomes** : `WorldGen::biome` passe à `Biome::classify` l'humidité h de l'air qui arrive
  (`humidity_grid` sur le globe), une fraction de l'air saturé de la mer. Les seuils (désert sous 0,22-0,25, forêt
  au-dessus de 0,55-0,62) sont lus comme ceux du diagramme de Whittaker, qui est **en pluie annuelle** et en
  température (Whittaker 1975). Aujourd'hui, h et la pluie se confondent sur terre plate : la pluie d'un pas vaut
  h × `base_rainout` (`humidity::coefficients`), proportionnelle à h. Elles se séparent en deux endroits : **la pente au
  vent**, où la pluie orographique s'ajoute (la pluie y vaut jusqu'à plusieurs fois h × `base_rainout`) ; et **la
  subsidence**, qui baisse la pluie à h donné.
- **Le piège** (contre-lecture de SEC, point 4) : une subsidence qui baisse la pluie garde l'eau dans l'air ; h monte
  sous elle et en aval. Si les biomes lisent h, la subsidence fait des terres plus vertes, à l'inverse du réel.
- **Ce qui manque** : aucune grandeur du modèle ne varie avec la latitude dans l'efficacité de la pluie ; le vent seul
  dépend de la latitude (`wind.rs`, enveloppe −sin 3πλ ; les calmes à 30° ne sèchent plus rien depuis HUM-2a).
- **Classer** : **modèle**, amont des biomes, de la flore et des taches de forêt.
- **Porte (règle 11, type B)** : le phénomène est réel et sourcé (à compléter par le sourceur : latitudes et force de la
  descente, pluie et eau précipitable par latitude) ; son absence se lit dans le code ; entrées en fourchette, banc aux
  deux bouts ; jugé contre le statu quo (aucune subsidence, soit une pluie aussi efficace à 25° qu'à l'équateur).

## Ouverture : ce que lisent les biomes (choix de Claude, à renverser par l'utilisateur s'il veut)

**Les biomes du globe lisent la pluie**, ramenée à l'échelle de h : l'indice de pluie p = pluie du pas /
(`base_rainout` du globe), soit **p = h sur terre plate sans subsidence** (le statu quo, au bit près hors des pentes).
Raisons : Whittaker classe par la pluie ; un désert subtropical garde une colonne d'eau notable (chiffre au sourceur) ;
sans cela, aucune subsidence ne peut faire un désert. Le plan garde h (témoin des bancs et de T0 jusqu'à J2-d) ; la
simulation (sources, flore) lira la même grandeur quand elle passera au globe (J2-d, noté).

Deux changements, un à la fois :
- **SUB-1** : les biomes du globe lisent p. Seule différence avec le statu quo : les pentes au vent, plus arrosées.
- **SUB-2** : la subsidence, un facteur sur l'efficacité de la pluie de base des terres selon la latitude, sourcé en
  fourchette (forme et force).

## Sources demandées (sourceur, 2026-12-17)

1. Eau précipitable des déserts subtropicaux (Sahara, Arabie, Australie intérieure, Kalahari) et des océans voisins ;
   des forêts tropicales et des régions tempérées humides.
2. Pluie et eau précipitable en moyenne zonale par latitude (océans, terres), ou l'efficacité P / W par latitude.
3. La branche descendante de Hadley : latitudes (bornes, maximum) et vitesse verticale (ω à 500 hPa) en moyenne zonale.
4. La vitesse de transport de la vapeur u = |IVT| / W (registre, SEC).

### Sources : premier passage (2026-12-17)

Le sourceur n'a lu aucun chiffre (PDF illisibles, éditeurs fermés) ; `biblio_lire` non plus sur Trenberth 1998 et
Bretherton et al. 2004 (texte non libre). Lu : eau précipitable moyenne des océans 24,9 mm, pluie moyenne 2,63 mm/j
(Howell 2007, thèse CSU, bTPW et CMORPH, 60° S-60° N) ; « les valeurs les plus faibles d'eau précipitable au large des
côtes ouest subtropicales des continents », des « déserts océaniques » (même source, qualitatif) ; « l'eau précipitable
seule n'est pas un indicateur de la pluie : mouvements verticaux et convergence » (même source). Le reste : non trouvé
(détail dans le compte rendu du sourceur : pistes Trenberth 1998, Läderach & Sodemann 2016, Liu & Tang 2005, ERA5).

## SUB-1 : les biomes du globe lisent la pluie

Code : `humidity::rain_index` (1 + `orographic_rainout` × montée / `base_rainout`), `HumidityGrid::precipitation_at`
(p = h × l'indice du pas, interpolé comme h), `WorldGen::precipitation` (le plan et la remontée : h), `WorldGen::biome`
lit p. Test `la_pluie_d_une_pente_au_vent_s_ajoute_a_celle_de_la_plaine` : rouge vu en neutralisant `precipitation_at`
(rapport 1,000 sur la rampe, attendu 1,872), vert ensuite.

### Prédictions (écrites avant la mesure ; 4 seeds, λρ = 1 600 km, r = 0,40, instrument `humidite pluie`)

- **U1** : le plan au bit près (T0 et tests de `cairn-sim` inchangés : `biome` y lit h).
- **U2** : sur terre plate, p = h au bit près ; la part des points de terre où p > 1,01 h : **10-40 %**.
- **U3** : la part de désert des terres baisse d'au plus un quart en relatif (les déserts sont des intérieurs plats) :
  42 : 0,19-0,26 ; 2024 : 0,12-0,16 ; 7 : 0,03-0,04 ; 1337 : 0.
- **U4** : la part de forêt (tempérée et tropicale) des terres monte de 1 à 10 points.
- Réfuterait : un désert qui baisse de plus d'un tiers, ou une forêt qui monte de plus de 15 points : la pluie
  orographique, réglée sur l'assèchement des chaînes (HUM-1a), pèserait plus que la pluie de base sur les biomes.

### Mesures (VM ; binaire `out/sub/humidite_sub1`, `humidite pluie 42,7,1337,2024 24`, `out/sub/pluie_sub1.txt`)

| seed | points de terre | p = h (bit) | p > 1,01 h | p / h moyen (là) | 90ᵉ centile | désert h → p | forêt h → p |
|---|---|---|---|---|---|---|---|
| 42 | 1 420 | 0,746 | 0,202 | 1,35 | 1,81 | 0,256 → 0,251 | 0,239 → 0,264 |
| 7 | 807 | 0,735 | 0,221 | 1,38 | 1,90 | 0,040 → 0,030 | 0,512 → 0,519 |
| 1337 | 743 | 0,785 | 0,168 | 1,27 | 1,66 | 0 → 0 | 0,497 → 0,510 |
| 2024 | 980 | 0,785 | 0,160 | 1,27 | 1,62 | 0,157 → 0,153 | 0,394 → 0,401 |

- **U2 tenue** : p = h au bit près sur 73-79 % des terres ; p > 1,01 h sur 16-22 %.
- **U3 tenue** : le désert baisse de 0,4 à 1 point (42 : 0,251 ; 7 : 0,030 ; 1337 : 0 ; 2024 : 0,153).
- **U4 tenue en partie** : la forêt monte de 2,5 et 1,3 points (42, 1337), de 0,7 seulement (7, 2024), sous le
  plancher d'un point écrit avant : l'effet est plus faible que prévu, dans le même sens.
- Lecture : la lecture de la pluie ne change presque rien aux biomes sans subsidence ; elle prépare SUB-2.

## La force de la subsidence, mesurée sur la Terre (`scripts/sub/climatologie.py`, `out/sub/climatologie.txt`)

Faute de source lisible, la mesure directe : GPCP v2.3 (pluie, 1991-2020) et la réanalyse NCEP-NCAR R1 (eau
précipitable W et vitesse verticale ω à 500 hPa, moyennes 1991-2020, masque des terres), climatologies mensuelles
publiques de la NOAA PSL, grille de 2,5°. L'efficacité de la pluie est P / W (l'inverse du temps de résidence local) ;
moyenne 60° S-60° N : 0,108 /j (9,2 j, accord avec les 8,9 j sourcés).

**Océans 40° S-40° N, P / W selon ω500** (rapport à la moyenne ; positif = l'air descend) :

| ω500 (hPa/j) | < −40 | −40 à −20 | −20 à −10 | −10 à 0 | 0 à 10 | 10 à 20 | 20 à 30 | 30 à 40 | > 40 |
|---|---|---|---|---|---|---|---|---|---|
| P / W (rapport) | 1,49-1,68 | 1,26 | 1,16 | 0,99 | 0,78 | 0,49 | 0,30 | 0,31 | 0,31 |

L'efficacité baisse à peu près linéairement avec la descente et se fige vers 0,3 au-delà de 20-25 hPa/j. Rapportée à
l'air immobile (≈ 0,885 à ω = 0) : **f(ω) = max(0,34 ; 1 − 0,030 ω)** (f(5) = 0,85 mesuré 0,88 ; f(15) = 0,55 mesuré
0,55 ; f(25) = 0,34 mesuré 0,34).

**Moyenne zonale de ω500** (descente maximale) : **+14,2 hPa/j** sur les océans à 25-30°, **+10,4** sur les terres à
25-30° ; descente de 15 à 45° sur les océans. **Régions** (terres) : Sahara W = 14,1 mm, P / W = 0,09 de la moyenne,
ω = +23 ; Arabie 18,1 mm, 0,14 ; Australie intérieure 19,9 mm, 0,42 ; Kalahari-Namib 17,2 mm, 0,47 ; Congo 38,4 mm,
1,10 ; Amazonie 45,4 mm, 1,33 ; **Europe de l'Ouest 15,5 mm, 1,65**. Le Sahara garde autant d'eau dans l'air que
l'Europe de l'Ouest : **un biome ne se lit pas sur l'eau de l'air** (SUB-1 confirmé).

## SUB-2 : la subsidence (choix de Claude, à renverser par l'utilisateur s'il veut)

- **Ce qui descend** : l'air qui diverge à la surface descend d'en haut. La descente du modèle est **la divergence de
  son vent de surface**, D = (1 / R cos φ) ∂(v cos φ)/∂φ (v : la composante vers le pôle) : la même circulation que le
  vent, sans courbe en latitude posée à côté ; quand le vent variera avec la longitude, la descente suivra. Au réglage
  actuel, D > 0 de 15 à 43° (maximum à 30°) et au-delà de 75° (calotte polaire) ; D < 0 à l'équateur et vers 60°.
- **Son échelle** : ω = ω_pic × D / D(30°), ω_pic la descente zonale moyenne au maximum de la ceinture.
- **Son effet** : sur les terres, la pluie de base garde l'efficacité f(ω) (ci-dessus) ; l'eau qui ne tombe pas reste
  dans l'air et part avec le vent (la colonne garde son eau, comme au Sahara). La pluie orographique n'est pas touchée
  (le soulèvement forcé perce l'inversion : les massifs sahariens reçoivent de la pluie). Les zones d'ascendance
  (D < 0) ne sont pas touchées : un autre changement (la convergence intertropicale), au registre s'il le faut.
- **Fourchette de ω_pic** : **10 hPa/j** (moyenne zonale des terres) à **23 hPa/j** (cœur du Sahara) ; **milieu
  14 hPa/j** (moyenne zonale des océans). Statu quo : 0 (aucune descente).

### Prédictions (écrites avant la mesure ; 4 seeds, λρ = 1 600 km, r = 0,40 ; `pieds` et `pluie` à M = 24)

Au milieu, f vaut 0,98 à 15°, 0,77 à 20°, 0,62 à 25°, 0,58 à 30°, 0,66 à 35°, 0,84 à 40°. Sur terre plate, p = f × h ;
mais l'eau gardée fait monter h : un intérieur à e⁻ᵃ de la côte passe de p = e⁻ᵃ à f e⁻ᶠᵃ, plus sec près des côtes,
plus humide au-delà de a = 1 / f quand l'air reste dans la ceinture.
- **B1 (test)** : sur terre plate à 30° au vent par défaut, p / h = f(ω_pic) à 1 % près (0,58 au milieu) ; 1 sans
  subsidence (rouge vu).
- **B2 (le plan)** : identique au bit près (empreinte, tests).
- **B3 (statu quo)** : ω_pic = 0 redonne SUB-1 au bit près.
- **B4 (déserts, milieu)** : part de désert des terres 42 : 0,25-0,35 ; 2024 : 0,15-0,25 ; 7 : 0,03-0,10 ;
  1337 : 0-0,05 ; à 25-35° : 42 et 2024 : 0,35-0,55, 7 et 1337 : 0-0,2. **Réfuterait** : le désert de 25-35° qui
  baisse sur au moins deux seeds (l'eau gardée l'emporterait).
- **B5 (h)** : h moyen des terres à 25-35° monte de 0,03 à 0,15 (l'eau qui ne tombe plus).
- **B6 (aux deux bouts)** : le désert de 25-35° croît de 10 à 23 hPa/j, sur les 4 seeds.
- **B7 (coût)** : la construction de la grille dans ±20 % de SEC (6,5-9,3 s).

### Mesures (VM ; binaire `out/sub/humidite_sub2` ; `scripts/sub/bancs.sh … 0 10 14 23`, `out/sub/bancs/`)

- **B1 tenu** : `sous_la_subsidence_la_pluie_de_base_perd_son_efficacite`, p / h = 0,579 à 29,6° (attendu 0,580) ;
  rouge vu en neutralisant `subsidence_at` (p / h = 1,000).
- **B3 tenu** : ω_pic = 0 redonne SUB-1 au chiffre près (`pluie_0.txt` = `pluie_sub1.txt`).

| ω_pic (hPa/j) | désert des terres (42 / 7 / 1337 / 2024) | h moyen des terres | désert à 25-35° | forêt (lue sur p) | grille : balayages, s |
|---|---|---|---|---|---|
| 0 (SUB-1) | 0,252 / 0,029 / 0 / 0,153 | 0,40 / 0,62 / 0,62 / 0,54 | 0,35 / 0,03 / 0 / 0,38 | 0,26 / 0,52 / 0,51 / 0,40 | 268-385, 7,0-10,4 |
| 10 | 0,233 / 0,024 / 0 / 0,156 | 0,44 / 0,65 / 0,66 / 0,58 | 0,38 / 0,04 / 0 / 0,44 | 0,24 / 0,46 / 0,45 / 0,37 | 312-612 |
| **14** | **0,230 / 0,024 / 0,003 / 0,152** | 0,46 / 0,66 / 0,68 / 0,59 | **0,42 / 0,07 / 0,02 / 0,46** | 0,22 / 0,43 / 0,43 / 0,35 | 336-716, 8,3-17,3 |
| 23 | 0,262 / 0,034 / 0,055 / 0,186 | 0,50 / 0,69 / 0,72 / 0,63 | 0,72 / 0,25 / 0,35 / 0,71 | 0,22 / 0,40 / 0,40 / 0,34 | 396-757, 9,2-18,0 |

- **B4** : à 25-35°, dans les fourchettes (42 : 0,42 ; 2024 : 0,46 ; 7 : 0,07 ; 1337 : 0,02) ; le critère de
  réfutation (le désert de la ceinture qui baisse) n'est atteint sur aucune seed. **Sur toutes les terres, sous la
  fourchette** pour 42 (0,230 pour 0,25-0,35) et 7 (0,024 pour 0,03-0,10) : la subsidence **déplace** les déserts plus
  qu'elle n'en crée.
- **B5 tenu** : h des terres à 25-35° monte de 0,09-0,10 au milieu (42 : 0,36 → 0,45-0,46 ; 2024 : 0,34-0,36 →
  0,43-0,46 ; 7 : 0,60-0,63 → 0,69-0,72).
- **B6 tenu** : le désert de 25-35° croît de 0 à 10, 14 et 23 hPa/j sur les 4 seeds.
- **B7 tenu en partie** : la grille converge en 336-716 balayages au milieu (SUB-1 : 268-385), 8,3-17,3 s ; seeds 7 et
  1337 dans les ±20 %, 42 et 2024 au-delà (+67 %, +28 %) : l'eau gardée allonge la mémoire de l'air.
- **Ce que fait la subsidence** (bandes de 5°, `pieds_*.txt`) : l'eau qui ne tombe plus dans la ceinture part avec les
  alizés vers l'équateur et avec les vents d'ouest vers le pôle ; les déserts de 10-20° et 40-50° reculent (42 : 0,23-0,30
  → 0,17-0,23 à 10-20° ; 0,44 → 0,34 à 40-45°), ceux de 25-35° avancent (0,31-0,39 → 0,37-0,48). **Les déserts se
  rassemblent dans la ceinture subtropicale**, comme sur Terre (15-35°). La forêt des terres recule de 2 à 9 points sur les 4 seeds (lue
  sur p : la ceinture est plus sèche, l'aval plus humide en h mais la forêt y était déjà).
- Au-delà de 75°, la descente polaire (la divergence du vent y double celle de 30°) met f au plancher ; sans effet sur
  les biomes (le froid y décide), h y monte de 0,1-0,2.

## Ce que j'ai pu manquer (SUB)

- **La loi f(ω) vient des océans** (l'évaporation n'y est pas bornée) ; sur les terres, le Sahara tombe à 0,09 de
  l'efficacité moyenne, bien sous le plancher de 0,34 : la pluie rare y rend aussi peu d'eau à l'air (ρ fixe à 0,65
  dans le modèle, 1 au désert sur Terre, Budyko). Le modèle n'a qu'une moitié du mécanisme des déserts de terre.
- **La moyenne zonale efface les côtes est** : sur Terre, les côtes est subtropicales sont humides (moussons, flanc
  ouest des anticyclones) ; le modèle, sans vent qui varie avec la longitude, fait une ceinture uniforme. Les bandes
  droites de désert attendent le vent en longitude (au registre).
- **La forme en latitude dépend de l'enveloppe du vent** (−sin 3πλ) : le pic de descente tombe à 30°, la descente
  s'étend de 15 à 43° ; sur les océans terrestres, le pic est à 25-30° et la descente de 15 à 45°. Le terme en tan φ
  double la divergence au pôle (sans effet sur les biomes aujourd'hui ; à regarder si la flore polaire lit la pluie).
- **L'ascendance n'est pas traitée** : les mesures donnent 1,2-1,7 fois l'efficacité moyenne sous l'air qui monte
  (convergence intertropicale, front polaire) ; le modèle garde 1. Les forêts équatoriales y sont peut-être trop
  sèches ; un autre changement.
- **NCEP R1** est une réanalyse ancienne (ω modélisé, pas mesuré) ; ERA5 donnerait des ω un peu différents. Les
  rapports par classe de ω ne reposent que sur 73-711 mailles par classe et confondent descente et température de
  surface (les classes fortes sont aussi les plus froides).
- **Le coût** : l'eau gardée allonge la mémoire de l'air ; jusqu'à 716 balayages (17 s par monde) au milieu.
- **Le témoin des plaines** (h selon la distance à la mer et selon le trajet au vent, critère de fin) **n'est pas
  fait**.

## Contre-lecture (contradicteur, 2026-12-17) et réponses

Aucune erreur de code relevée (divergence symétrique entre hémisphères, finie au pôle, f évaluée à l'arrivée du pas dans
la grille et dans `random_walks`). Tests : `cairn-worldgen` 37 + 6 verts ; plan au bit près (empreintes
`5c48b0f4848b1f56` (42) et `dd70452b806f2614` (7) au témoin, après SUB-1 et après SUB-2).

1. **La ceinture sèche tombe 5 à 10° trop près du pôle.** **Accepté, mesuré** (`climatologie.py`, dernier tableau) :
   l'efficacité mesurée, rapportée à l'air immobile, est la plus basse à 15-25° (océans 0,64-0,68 ; terres 0,80-0,91)
   et remonte à 30-35° (océans 1,09 ; terres 0,96) alors que ω y vaut encore +12 et +6 ; le modèle met son creux à
   25-35° (0,58-0,61). Autre explication non exclue : la pluie d'hiver des latitudes moyennes à 30-35° (la ceinture
   migre avec les saisons : HUM-2b) et la baisse de W avec la température.
2. **Une loi non linéaire appliquée à une moyenne.** **Mesuré, en partie seulement** : la moyenne de f(ω local) et f(ω
   moyen) diffèrent peu au cœur de la ceinture (océans 0,63 contre 0,63 à 20-25°, 0,63 contre 0,58 à 25-30°) ; l'écart
   relevé tient surtout à ce que **la loi f(ω) ne rend pas l'efficacité mesurée par latitude** (point 1). La borne de
   23 hPa/j (le Sahara, un extrême local dans un modèle zonal) : **acceptée**, hors du régime du modèle.
3. **L'efficacité moyenne du globe baisse** (f ≤ 1 partout, l'ascendance laissée à 1 quand la mesure donne 1,1-1,5).
   **Accepté** : h monte même sur 1337, presque sans désert. La pluie de base, réglée par λρ, est une moyenne qui
   comprend déjà la descente.
4. **« La colonne garde son eau » n'est pas démontré** : rapportée à la saturation, la colonne du Sahara est plus sèche
   que celle de l'Europe. **Accepté** : B5 est une conséquence du modèle, pas une validation ; à mesurer (W / W_sat(T))
   si le chantier continue.
5. **« Elle déplace les déserts » découle de la conservation de l'eau.** **Accepté** : c'est la construction (la mer
   et ρ inchangés), pas un résultat.
6. **Le coût vient peut-être de la calotte polaire** (f au plancher au-delà de 75°, loi extrapolée hors de 40° S-40° N
   quand la Terre y donne une efficacité de 1,5-2,9). **Accepté comme hypothèse**, non mesuré.
7. **Le second compteur** (`random_walks`) n'a pas été relancé avec la subsidence ; le test ne vérifie que 30°.
   **Accepté**, non fait.
8. **Trois prédictions manquées** (U4, B4 sur toutes les terres, B7) : le point de cap est dû (règle 12), le
   garde-fou ne l'a pas vu (« tenu en partie » au lieu de réfuté). **Accepté** : les trois sont **réfutées** en partie ;
   point de cap posé à l'utilisateur, avec les cartes.

## Bilan de SUB (clos le 2026-12-17, `9c5a18d`)

- **En service : SUB-1, les biomes du globe lisent la pluie** (p = h × l'indice de pluie du pas : h sur terre plate,
  au-dessus sur les pentes au vent). Mesuré sur la Terre : le Sahara garde 14,1 mm d'eau précipitable, l'Europe de
  l'Ouest 15,5 mm (NCEP R1) ; seule la pluie les sépare. Effet sur le globe faible (désert −0,4 à −1 point, forêt +0,7 à
  +2,5) ; le plan identique au bit près.
- **Codée, éteinte : SUB-2, la subsidence** (`subsidence_omega_peak` = 0 par défaut ; `HUM_SUB` pour les instruments).
  La descente est la divergence du vent de surface ; l'efficacité de la pluie de base suit f(ω) = max(0,34 ;
  1 − 0,030 ω), **mesurée** sur les océans (GPCP v2.3, NCEP R1, 1991-2020). À 14 hPa/j, elle **rassemble les déserts
  dans la ceinture de 20-35°** (désert à 25-35° : 0,35 / 0,03 / 0 / 0,38 → 0,42 / 0,07 / 0,02 / 0,46) sans en créer
  davantage sur toutes les terres (0,23 / 0,02 / 0 / 0,15) ; la grille coûte jusqu'à 716 balayages (17 s).
- **Pourquoi éteinte** (décision de l'utilisateur) : la ceinture du modèle tombe 5 à 10° trop près du pôle (creux de
  l'efficacité mesuré à 15-25°, modèle à 25-35°), et la subsidence baisse l'efficacité de tout le globe (l'ascendance
  laissée à 1 quand la Terre donne 1,1-1,5). La place de la ceinture tient sans doute à la saison (HUM-2b) et à
  l'absence de vent qui varie avec la longitude.
- **Acquis à garder** : la climatologie de la Terre par latitude et par régime de vitesse verticale
  (`scripts/sub/climatologie.py`, `out/sub/climatologie.txt` ; données publiques NOAA PSL à retélécharger) : le témoin
  de toute comparaison du climat du globe à la Terre.
- **Les « bulles »** (anneaux de biomes qui suivent les côtes, à juger sur les cartes de SUB, décision de SEC) : pas
  jugées à part sur ces cartes ; SUB-2 éteinte ne les change pas ; elles se jugent sur les cartes du vent en longitude et
  de J2-b2.
- **Réfutations** (en partie) : U4 (la forêt de SUB-1 sous le plancher sur deux seeds), B4 sur toutes les terres
  (sous la fourchette pour 42 et 7), B7 (coût au-delà de ±20 % pour 42 et 2024).
