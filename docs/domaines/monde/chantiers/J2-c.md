# J2-c — le climat vrai (étape du jalon J2)

Ouverte le 2026-12-20 (accord de l'utilisateur : « oui » à la recommandation « J2-c maintenant, REL-c3 après J2-d »).
Étape du jalon (`J2.md`, « Les étapes ») : la température et la durée du jour à la latitude vraie, l'année de 365
jours ; ANO, PLU, NEI ensuite, une à la fois. Critère du jalon visé : le 4 (la latitude vraie). Chaque morceau est
un chantier à part, avec son bloc `## Cap`.

## Lecture : le code contre la Terre et l'astronomie (2026-12-20, `ae7b8a33`)

| Ce que fait le code | Référence | Écart |
|---|---|---|
| Déclinaison ±23,44° en cosinus de la phase de l'année, hauteur du soleil heure par heure, insolation du jour hors atmosphère (FAO-56, éq. 21), lumière pour l'œil (`sim/src/climate.rs`) | astronomie (orbite circulaire) | **aucun** si la latitude passée est la vraie : tout est écrit en degrés |
| La simulation lit la latitude du plan (`worldgen::latitude::Latitude`, triangulaire et périodique en y) | la latitude vraie du globe | par construction ; se branche avec la simulation sur le globe (J2-d) |
| Année de 360 jours (`cairn_core::time`, plus des littéraux `360` dans 26 fichiers, surtout tests et bancs) | 365 jours (BRIEF, B.1) | par construction ; **décidé** : 365 au moment où le monde change de toute façon, avec le globe (`CADRAGE.md` §22.1, §24.5) |
| Température moyenne au niveau de la mer 30 − 55 λ², λ = \|latitude\| / 90° sur le globe (`worldgen/src/temperature.rs`) | la Terre, ramenée au niveau de la mer (ci-dessous) | **mesuré** : + 2 à + 5 °C de 40° à 65°, + 3 °C à l'équateur, − 3 à − 4 °C à 80-85° |
| Saison : ± 18 °C × λ partout, terre ou mer, maximum au solstice (`climate::seasonal_offset`) | la Terre (ci-dessous) | **mesuré** : à 50°, 10 °C contre 16,7 sur terre et 4,4 sur mer ; retard 0 contre 26-30 jours sur terre et 55-65 sur mer |

**La Terre** (`scripts/j2c/terre.py`, NCEP-NCAR R1, air à sigma 0,995, climatologie mensuelle 1991-2020 ; sortie
`out/j2c/terre.csv`, non suivie). T0 = moyenne annuelle ramenée au niveau de la mer à 6,5 °C/km (le gradient du
modèle) ; A1 = demi-amplitude de l'harmonique annuelle (elle porte 97-100 % de la variance des mois hors des
tropiques) ; retard = jours du maximum après le solstice d'été local. Médianes par bande, hémisphère Nord (Sud entre
parenthèses quand il diffère) :

| \|lat.\| | T0 terre | T0 mer | modèle | A1 terre | A1 mer | modèle | retard terre | retard mer |
|---|---|---|---|---|---|---|---|---|
| 0-5° | 26,8 | 26,7 | 30,0 | 0,5 | 0,5 | 0,5 | — | — |
| 10-15° | 29,3 (27,5) | 26,8 (25,6) | 28,9 | 3,0 (1,6) | 0,9 (1,3) | 2,5 | — | 54-67 |
| 20-25° | 28,8 (26,7) | 24,7 (22,8) | 26,6 | 8,2 (4,3) | 2,2 (2,4) | 4,5 | 9-21 | 63-65 |
| 30-35° | 24,1 (20,8) | 20,3 (18,6) | 22,8 | 10,6 (6,8) | 4,3 (3,1) | 6,5 | 24-29 | 62-66 |
| 40-45° | 15,5 (14,0) | 13,8 (12,5) | 17,7 | 13,3 (6,7) | 5,5 (2,6) | 8,5 | 30-33 | 61-63 |
| 50-55° | 6,0 | 7,1 (5,3) | 11,3 | 16,7 | 4,4 (1,8) | 10,5 | 26 | 56-60 |
| 60-65° | − 0,4 | 1,8 (− 2,1) | 3,5 | 17,3 | 7,3 (3,6) | 12,5 | 27 | 50-58 |
| 70-75° | − 8,1 | − 6,2 | − 5,7 | 18,2 | 15,1 | 14,5 | 29 | 41 |
| 80-85° | − 12,3 | − 13,6 | − 16,2 | 15,5 | 16,4 | 16,5 | 28 | 31 |

**Biais de découpe** (contre-lecture de J2-c1) : sur la grille de 2,5°, chaque bande de ce tableau ne retient que
les rangées lo et lo + 2,5 ; ses valeurs de la Terre portent sur lo + 1,25°, plus près de l'équateur (≈ 1 °C plus
chaud que le centre de la bande de 40° à 80°). L'écart réel du modèle aux latitudes moyennes est donc plus grand
d'≈ 1 °C. La loi de J2-c1 est tirée de bandes vraies (`J2-c1.md`, « Débat », point 1).

Le modèle donne la moyenne terrestre à la valeur de l'équateur et la valeur au niveau de la mer ; A1 et retard du
modèle sont ceux de `seasonal_offset` au milieu de la bande. Sous 15° sur terre, le retard n'a pas de sens
(l'harmonique annuelle y est faible, la saison des pluies la commande). Au-delà de 70°, la mer est en partie
couverte de glace et suit la terre.

**Continentalité** (même script, seconde table) : sur terre, l'amplitude croît avec la part de terres dans un disque
de 500 à 2 000 km (corrélation de rang 0,33 à 0,53 au Nord de 10° à 70°, 0,71 à 0,87 au Sud de 30° à 50° et en
Antarctique ; + 11 à + 14 °C d'amplitude par unité de part de terres à 1 000 km au-delà de 40° N). Les tropiques
du Sud ne la montrent pas (0 à − 0,1).

## Ce qui est faux par construction

1. **La saison ne connaît ni la terre ni la mer** et culmine au solstice : les hivers continentaux sont deux fois
   trop doux, les hivers maritimes deux fois trop rudes, les étés trop tôt d'un à deux mois. C'est l'écart le plus
   gros, et celui que vivront les êtres (le froid de l'hiver, la saison de pousse).
2. **La moyenne est trop chaude aux latitudes moyennes** (+ 2 à + 5 °C de 40° à 65°, le plus à 50-55°) : la ligne de la taïga et de la
   forêt tempérée est déplacée vers le pôle sur la carte des biomes.
3. **360 jours** et **la latitude du plan** : décidés, se branchent avec la simulation sur le globe.

## Découpage proposé (choix de Claude, 2026-12-20, à renverser par l'utilisateur s'il veut)

| Code | Ce qu'il fait | Type (règle 11) | Sortie visible |
|---|---|---|---|
| **J2-c1** | ✔ clos le 2026-12-20 (`J2-c1.md`) : la température moyenne du globe par latitude, la loi zonale de la Terre au niveau de la mer à la place de 30 − 55 λ² ; plan au bit près | A, écart mesuré (ci-dessus) | courbe par latitude, carte des biomes |
| **J2-c2** | ✔ clos le 2026-12-20 (`088c7801`, `J2-c2.md`) : l'amplitude des saisons et leur retard selon la latitude et la part de terres en amont du vent (loi mesurée sur la Terre), champ du générateur sur le globe ; plan au bit près | B, mécanisme absent | carte de l'hiver et de l'été, courbes par latitude |
| **J2-c3** | ✔ clos le 2026-12-20 (`d54c485c`, `e3bd298b`, `bfb7a5ce`, `J2-c3.md`) : la simulation lit la latitude en degrés et le climat de sa tuile (moyenne, amplitude, retard) : l'interface que branche J2-d ; les littéraux `360` passent par `DAYS_PER_YEAR` ; critère 4 du jalon en test (hauteur du soleil et insolation passent, durée du jour rouge : déclinaison vraie à J2-d) ; plan au bit près, T0 intact | refactor (T0 témoin) | — |
| **365 jours** | la constante basculée en un commit à part, au début de J2-d, quand le monde change de toute façon (`CADRAGE.md` §22.1) | décidé | — |
| **ANO-g** | ✔ clos le 2026-12-20 (`e26b81cd`, `ANO-g.md`) : l'anomalie du jour se lit sur la sphère, à l'échelle de la Terre ramenée ; plan au bit près, `ANOMALY_SCALE` reste 0 | B, mécanisme faux par construction | — |
| **PLU** | ✔ clos le 2026-12-20 (`7167bd02`, `7712c8c3`, contre-lecture `77adec4d`, `PLU.md`) : le mouvement vertical en service, le cycle de la pluie gardé en champ (`RainCycle`), plan au bit près ; la saison sèche n'est pas livrée, `RainCycle` non branché avant HUM-2b-2 | B, mécanisme absent | — |
| NEI | ✔ clos le 2026-12-21 (`69060433`, `b45b928e` ; `NEI.md`) : la pluie du globe en mm et la saison de neige (manteau par degré-jour sur une météo tirée), lues par rien avant J2-d ; un mois de trop dans les hivers doux ; `NEI-c` au registre | B, mécanisme absent | `globe_neige` (CSV par maille), `scripts/nei/neige_globe.py` |
| EAU | ✔ clos le 2026-12-21 (`acb8e409`, `3163b3aa`, `3cb47c23` ; `EAU.md`) : une seule échelle de temps pour l'eau du globe | B, mécanisme faux par construction | pluie en mm, part de désert |

**Pourquoi la moyenne d'abord** : elle seule change la carte des biomes du générateur (`Biome::classify` lit la
moyenne annuelle), et l'amplitude se mesure en écart à elle. L'amplitude ne pèse que sur la simulation, qui ne vit
pas encore sur le globe.

**État (2026-12-21)** : **J2-c close** : J2-c1, J2-c2, J2-c3, ANO-g, PLU et NEI (`b45b928e`) sont clos ; la déclinaison vraie et les 365 jours au début de J2-d (`J2-c3.md`).
