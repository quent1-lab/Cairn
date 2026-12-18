# HUM-2 — le mélange par les tourbillons, puis la saison des vents

Ouvert le 2026-12-13 (décision de l'utilisateur, `../CONTEXTE.md`, après la carte de la seed 42 au code de HUM-1 : les
bandes d'humidité sont très linéaires, les biomes vont en bandes). Deux temps, un changement chacun, jugés sur les cartes :

- **HUM-2a, le mélange par les tourbillons** (clos le 2026-12-17 ; détail : `HUM-2a.md`) ;
- **HUM-2b, la saison des vents** (clos le 2026-12-18 ; détail : `HUM-2b.md`) : les ceintures migrent au fil de l'année, l'humidité moyenne sur l'année (la porte
  du calme de 30° et des pôles ; `HUM-1.md`, « Point 1 — mesure »).

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos (HUM-2a clos le 2026-12-17 ; HUM-2b clos le 2026-12-18, `HUM-2b.md`) ; plus aucune partie ouverte
- **Sert** : J2 (le globe) : un climat dont les taches de forêt (J2-b2) se jugent sur des bords d'humidité qui ne sont
  pas des artefacts du transport (bords nets et droits, calme exact).
- **Ouvert le** : 2026-12-13
- **Échéance** : 2026-12-20
- **Critère de fin** : HUM-2a : le mélange sourcé (en fourchette), test rouge vu qui vise la grandeur (l'étalement
  latéral), mesuré aux deux bouts de la fourchette sur 4 seeds (netteté, porte du calme, marches ciblées, coût), cartes
  des 4 seeds montrées à l'utilisateur. HUM-2b : même forme, cadré après HUM-2a.
- **Chaîne** : J2 → J2-b → HUM-2
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : af7d801 (2026-12-17, seconde réponse au point de cap)
- **Dérogations** : 2026-12-13, point de cap après 3 prédictions réfutées (P7 à 16 et à 64 trajets, P2) : **recadrer**
  (décision de l'utilisateur, sur les cartes) : le mélange se calcule sur une **grille précalculée** (advection et
  diffusion sur une grille grossière du globe, calculée une fois par monde), la macro-grille de J2-d avancée ;
  **r = 0,40** ; ensuite, le vent qui varie avec la longitude (la cause 2 des bandes droites). Échéance gardée au
  2026-12-18.
  2026-12-17, point de cap après G1, G2, G3 réfutés : **continuer** (décision de l'utilisateur) : cartes des 4 seeds
  avec la grille, netteté, porte du calme et marches remesurées, clôture de HUM-2a ; échéance reportée au 2026-12-20 ;
  le coût de construction (24-27 s par monde) noté pour J2-d.
  2026-12-17, point de cap après P3 (la ceinture sèche disparue) et G4 (le pôle) : **clore HUM-2a avec la grille et
  le mélange allumés sur le globe**, puis deux chantiers sourcés, un changement chacun, jugés sur les cartes : la
  longueur de séchage des terres ramenée à la taille de la planète, puis la subsidence ; le vent en longitude et
  HUM-2b ensuite (décision de l'utilisateur).

## HUM-2a — bilan (clos le 2026-12-17 ; le détail : `HUM-2a.md`)

- **Le mélange par les tourbillons est une diffusion sourcée** (D ≈ 1,16·10⁶ m²/s, temps de résidence 8,9 j, ramenés à
  la largeur des bandes : r = 0,40), calculée sur **une grille du globe à l'état stationnaire** (4 km, 24-27 s par monde
  sur la VM, une requête = une interpolation) ; un second compteur indépendant (1 024 trajets au hasard par point) la
  retrouve à 0,006 près.
- **Ce qu'il fait** : plus de bords nets (part des terres sur un bord de moins de 50 km : de 6-19 % à 0), plus de
  bandes droites, plus de porte du calme (27-78 % des terres de 25-35° sous 0,02 → 0), plus de marches sur les lignes
  de convergence ni aux coutures.
- **Ce qu'il révèle** : **plus aucun désert** sur les 4 seeds (8-38 % des terres au code de HUM-1). Les déserts du globe
  ne tenaient qu'à l'artefact du calme exact. Deux causes réelles manquent : la longueur de séchage des terres restée
  en km (≈ 1 100 km de mémoire de l'air pour des continents de 350 km) et la subsidence. → deux chantiers (décision de
  l'utilisateur, 2026-12-17).
- **Réfutations** : P2 (le rapport des médianes : les médianes sont la pente de fond, pas les bords) ; P3 en partie
  (la ceinture sèche disparaît) ; P7 à 16 et à 64 trajets (les fantômes de l'éventail) ; G1 (la diffusion numérique
  de la grille s'accumule le long du trajet) ; G2 (l'éventail n'était pas une diffusion) ; G3 (24-27 s au lieu de
  10) ; G4 au pôle (corrigé).

- **Contre-lecture** (`HUM-2a.md`, fin) : le plafond ne joue aucun rôle ; le mélange efface les déserts dès le bas de
  la fourchette (r = 0,21 : 0-12 %) ; le jugement des bords et des bandes reste suspendu jusqu'au retour des déserts
  (SEC, puis SUB, au registre).

## HUM-2b — bilan (clos le 2026-12-18 ; le détail : `HUM-2b.md`)

- Les ceintures du vent zonal migrent avec la saison selon une loi mesurée sur la Terre (NCEP-NCAR R1, GPCP : 9,5° à l'équateur, 3,9° à 30°, 2,6° à 60°) ; l'humidité et la pluie du globe sont la moyenne des états stationnaires de 3 moments de l'année ; allumé par défaut (décision de l'utilisateur) ; plan au bit près.
- Effet faible (équateur +0,02 à +0,04 de pluie, déserts −2 à −4 points), coût × 3 ; H5 réfutée en partie. Les moussons (la loi de VLO par mois) : `HUM-2b-2` au registre (`../CHANTIERS.md`). Commits `8c637a0`, `5e92b5f`, `f07a6b0`, `99c7a13`, `67481fb` ; chiffres et régime : `../RESULTATS.md`.
