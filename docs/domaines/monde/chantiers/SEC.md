# SEC — la longueur de séchage des terres à l'échelle de la planète

Ouvert le 2026-12-17 (décision de l'utilisateur, point de cap de HUM-2a, `../CONTEXTE.md`) : après HUM-2a, le globe
n'a plus aucun désert. Une des deux causes réelles manquantes : la longueur sur laquelle l'air sèche au-dessus des
terres est restée en kilomètres quand les bandes et les continents ont suivi la taille de la planète. Un changement,
jugé sur les cartes ; la subsidence (`SUB`) suit.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : J2 (le globe) : un climat dont l'intérieur des terres sèche à l'échelle de ses continents, pour que les
  déserts et les bords d'humidité se jugent (HUM-2a suspendu) avant la subsidence et les taches de forêt (J2-b2).
- **Ouvert le** : 2026-12-17
- **Échéance** : 2026-12-21
- **Critère de fin** : l'équivalence d'échelle écrite ; la longueur de recyclage des terres sourcée en fourchette et
  portée sur le globe par cette équivalence (le plan inchangé au bit près) ; test qui vise la longueur de séchage,
  rouge vu ; ombres des reliefs mesurées avant et après ; déserts, humidité et coût mesurés aux deux bouts et au milieu
  sur 4 seeds ; cartes des 4 seeds montrées à l'utilisateur.
- **Chaîne** : J2 → J2-b → SEC
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : 1b67eca (2026-12-17, ouverture)
- **Dérogations** : 2026-12-17, point de cap après S3 réfutée (et le seuil des 3 réfutations du garde-fou) :
  **garder λρ = 1 600 km et clore SEC** (décision de l'utilisateur, sur les cartes des 4 seeds aux quatre valeurs) ;
  **un mélange qui paie le relief** (les ombres remplies, S5) va au registre, **après SUB** (décision de l'utilisateur).

## Lire (code à `1b67eca`)

- `humidity::coefficients` : au-dessus des terres, chaque pas l'air perd `base_rainout` = 1 % de son eau en pluie de
  base, et la terre en rend ρ = 0,65 (`land_recycling`, HUM-1a) : il garde 1 − 0,35 × 0,01 par pas. Un pas fait
  4 km × |v| (`step_tiles`, vent de magnitude ≲ 1,12 ; moyenne sur la sphère, pondérée par la surface :
  **v̄ = 0,715**). La mémoire de l'air au-dessus des terres (e-pliage) vaut donc 286 pas, **817 km au vent moyen**,
  1 143 km au vent de 1. Ces chiffres sont les mêmes au plan et sur le globe : ils sont en kilomètres.
- Or sur le globe, les bandes de circulation (λ = |latitude| / 90°, 160 km de large) et les continents (350 km de
  longueur d'onde, `GLOBE_CONTINENT_WAVELENGTH_RADII`, J2-b1) sont la Terre **réduite à la taille de la planète**,
  s = 305,6 / 6 371 = **0,048**. Rapportée à la même réduction, la mémoire de l'air vaut 817 / 0,048 ≈ **17 000 km**
  de Terre : un air qui traverserait deux fois l'Eurasie sans sécher.
- **Référence** : la longueur d'échelle du recyclage des précipitations λρ = Sₐ u / E (eau précipitable × vent /
  évaporation : la distance sur laquelle l'air renouvelle son eau par l'évaporation locale ; van der Ent & Savenije
  2011, ACP 11:1853, éq. 6-7, **lu**) : **500-2 000 km** sous les tropiques et en relief, **3 000-5 000 km** en climat
  tempéré, **> 7 000 km** dans les déserts (ERA-Interim 1999-2008, `../SOURCES.md`). Dans le modèle,
  λρ = 4 km × |v| / (ρ × `base_rainout`) = **440 km au vent moyen**, soit **9 200 km** de Terre : une valeur de désert,
  sur des terres qui rendent 65 % de leur pluie.
- **Classer** : **modèle** (une échelle restée absolue quand ses voisines sont devenues relatives), amont des biomes,
  de la flore, des taches de forêt.
- **Porte (règle 11, type B)** : le phénomène est réel et sourcé (l'air sèche au-dessus des terres sur une longueur
  mesurée, λρ) ; sa forme fausse se lit dans le code (une longueur en km sur un globe dont les autres longueurs sont
  en rayons) ; l'entrée est sourcée en fourchette (500-5 000 km hors des déserts, dont la longueur est un résultat :
  E y est faible, quand le modèle fixe E = ρ P) ; banc aux deux bouts ; jugé contre le statu quo, **hors de la
  fourchette** (9 200 km, presque deux fois le haut) : toute valeur dedans est plus proche du réel.

## L'équivalence d'échelle (choix de Claude, à renverser par l'utilisateur s'il veut)

Demandée à l'ouverture (contre-lecture de HUM-2a, point 2) : une seule règle, d'où découlent la pluie de base, le
mélange et le vent.

- **Les longueurs** : une longueur de la Terre vaut × s = R / R_Terre sur le globe (bandes, continents, et désormais
  λρ et l'étalement du mélange).
- **Le temps** : le pas est l'unité de temps du modèle, Δt. La pluie de base est la part d'eau que l'air perd en Δt,
  `base_rainout` = Δt / T_P (T_P = Sₐ / P, le temps de vidange) ; le mélange étale l'air de σ₁ = √(2 D Δt) × s par
  pas ; le vent moyen avance de u Δt × s par pas.
- **Le pas reste de 4 km de trajet au vent de 1** (la maille de la grille, la résolution des chaînes : choix de
  Claude). C'est donc Δt qui s'ajuste : 4 km × v̄ = u Δt × s.
- **D'où** : λρ du modèle = 4 km × v̄ / (ρ × `base_rainout`) doit valoir λρ_Terre × s, soit
  **`base_rainout` (globe) = 4 km × v̄ / (ρ × λρ_Terre × s)**. Au milieu retenu (ci-dessous), 1 600 km : **0,057**
  (statu quo 0,01).
- **Le mélange** : σ₁ = r × (largeur d'une bande) × √`base_rainout` (HUM-2a) **est déjà cette équivalence** :
  l'étalement pendant un temps de vidange (100 pas aujourd'hui, 17 au milieu) reste r × bande = 0,40 × 160 km, le
  sourcé ; σ₁ par pas croît (6,4 → 15,3 km au milieu) parce que le pas dure plus longtemps. Le contradicteur demandait
  de **découpler** σ₁ de `base_rainout` avant d'y toucher : ce serait un second changement (l'étalement par temps de
  vidange tomberait de r = 0,40 à 0,17 au milieu, hors de la fourchette sourcée 0,21-0,57). Preuve que le mélange ne
  bouge pas : la longueur sur laquelle il porte la mer dans des terres sans vent vaut r × bande / √(2 (1 − ρ)) ≈
  **76 km quelle que soit** `base_rainout` (le test de HUM-2a doit rester vert sans retouche de sa grandeur).
- **Ce qui ne suit pas l'équivalence, et reste** : la recharge en mer (`ocean_evaporation` = 0,15 par pas, ≈ 27 km au
  vent de 1, non sourcée, 15 fois plus rapide que le réel : un réglage de discrétisation, l'air du large à 1) ; la
  pluie orographique (par montée, pas par temps) ; le plan (`base_rainout` = 0,01 : il reste le témoin des bancs
  jusqu'à J2-d, T0 intact) ; la remontée par requête du globe (`grid: false`, bancs historiques).
- **v̄** : la magnitude du vent moyennée sur la sphère, pondérée par la surface, calculée du champ de vent (0,715 au
  réglage par défaut). λρ varie donc avec le vent local comme sur Terre (λρ ∝ u), et vaut λρ_Terre × s au vent moyen.
- **La valeur** : λρ_Terre = **1 600 km**, le milieu géométrique de la fourchette 500-5 000 km (choix de Claude : les
  terres du globe sont tropicales et tempérées ; la moyenne arithmétique des milieux des deux climats, 2 600 km, sera
  lue sur les cartes avec les bouts).

## Témoin et instrument

- Témoin des déserts, de l'humidité et de la netteté : HUM-2a à r = 0,40 (`a277a9f`, le code de la clôture ; depuis,
  la documentation seule a changé) : **0 % de désert** sur les terres des 4 seeds, h moyen 0,69-0,87 à 25-35°
  (`out/hum2/decomposition.txt`).
- **Les ombres des reliefs** (contre-lecture de HUM-2a, point 3 : les sauts de diffusion traversent les chaînes sans
  payer) : nouvel instrument `humidite ombres` (observation seule), à mesurer sur le code actuel à r = 0 et 0,40, puis
  après le changement.


### Prédictions du témoin des ombres (écrites avant la mesure)

- À r = 0 (sans mélange) : DR médian des chaînes **0,15-0,45** (HUM-1, profil synthétique : 0,33-0,50 pour 2-3 km ;
  ici, toutes les chaînes d'au moins 1 000 m).
- À r = 0,40 : DR médian **plus bas d'au moins un tiers** qu'à r = 0 (la diffusion porte l'air du versant au vent
  par-dessus la crête sans payer la montée). Réfuterait : un DR à r = 0,40 au moins égal aux deux tiers de celui de
  r = 0 sur 3 seeds sur 4.
- Plaines (160 km sans relief) : DR médian 0,1-0,3 aux deux r (1 − exp(−160 × |v| / 817 km)).
- Instrument affiné après une première passe à M = 32, arrêtée à la première seed (seed 42 : 30 chaînes seulement ;
  DR médian 0,31 à r = 0, 0,22 à r = 0,40 ; des chaînes de distances variées comparées à des plaines de 160 km) : M = 64, et l'**excès** d'une chaîne sur les plaines de même
  distance P-W (la part de l'assèchement due au relief). Les prédictions ci-dessus valent pour l'excès : à r = 0,
  0,15-0,45 ; à r = 0,40, au moins un tiers plus bas.

## Prédictions du changement (écrites avant la mesure)

Régime : globe de Cairn, seeds 42, 7, 1337, 2024, grille à r = 0,40 ; `pieds … 24` (terres, bandes de 5°),
`ombres … 64`, `grille` (coût), cartes à 512 px. Valeurs : λρ = **1 600 km** (milieu), **500** et **5 000 km**
(bouts) ; `base_rainout` du globe 0,184 / 0,057 / 0,018 (statu quo 0,01). Mémoire de l'air au-dessus des terres au
vent moyen, L = λρ × s × ρ / (1 − ρ) : **45 / 143 / 445 km** (statu quo 817) ; la pénétration par le mélange seul
reste ≈ 76 km.

- **S1 (le test)** : vent uniforme de 1, sans mélange : L = 199 km à 5 % près (rouge vu avant : 1 143 km).
- **S2 (le mélange ne bouge pas)** : le test du mélange de HUM-2a reste vert sans retouche de sa grandeur (L ≈ 76 km
  à 3 % près de 0,01 à 0,18).
- **S3 (les déserts reviennent par l'intérieur)** : part de désert des terres, témoin **0** sur les 4 seeds. Milieu :
  **3-25 %**, non nulle sur au moins 3 seeds ; bout 5 000 km : **0-5 %** ; bout 500 km : **25-70 %**. Réfuterait : 0 %
  sur au moins 3 seeds au milieu (la longueur de séchage ne suffit pas, tout revient à la subsidence), ou plus de 40 %
  au milieu.
- **S4 (l'humidité des terres)** : h moyen des terres, monotone en λρ sur chaque seed ; au milieu, **0,35-0,60**
  (témoin ≈ 0,7-0,85 à 25-35°).
- **S5 (les ombres)** : l'excès des chaînes **croît** au milieu par rapport au témoin r = 0,40 (le pas dure plus
  longtemps, la pluie de base pèse plus) mais le mélange par km d'avance croît aussi (σ₁ × 2,4) : sens incertain ;
  seuil écrit : un excès médian sous **0,05** au milieu dit que le mélange remplit les ombres, à traiter avant SUB.
- **S6 (le coût)** : l'air sèche plus vite, la grille converge en moins de balayages : **moins de 400** (témoin
  1 155) et une construction **sous 15 s** sur la VM (témoin 24 s).
- **S7 (le plan)** : identique au bit près (`profil plan 42 …`, empreinte).

Seuil de décision : la valeur retenue est le milieu si S3 tient ; sinon point de cap (règle 12) avec les cartes des
trois valeurs.

### Témoin des ombres : mesures (VM, `cf24b15`, binaire `out/sec/humidite_temoin`, `ombres 42,7,1337,2024 64` ; `out/sec/ombres_temoin_r{0,40}.txt`)

| seed | chaînes | dist. P-W | DR méd. r = 0 | DR méd. r = 0,40 | excès méd. r = 0,40 (p25-p75) | DR plaines 80 km, r = 0 / 0,40 |
|---|---|---|---|---|---|---|
| 42 | 91 | 108 km | 0,283 | 0,217 | 0,213 (0,032-0,236) | −0,64 / 0,003 |
| 7 | 62 | 92 km | −0,172 | 0,080 | 0,055 (0,021-0,080) | −0,05 / 0,020 |
| 1337 | 6 | 104 km | 0,247 | 0,048 | 0,044 (0,012-0,083) | −0,45 / 0,003 |
| 2024 | 5 | 92 km | 0,218 | 0,120 | 0,122 (0,115-0,126) | −0,45 / −0,002 |

- **Le globe a peu de chaînes** de 1 000 m : 5 à 91 par seed sur 24 576 points ; les seeds 1337 et 2024 ne disent
  presque rien (5-6 chaînes).
- **La référence r = 0 ne vaut rien** : sur les plaines, le DR à 80 km est négatif (−0,05 à −0,64 : le point est plus
  humide que l'amont). Sans mélange physique, la grille garde sa diffusion numérique (HUM-2a, G1), qui domine près
  des calmes. L'excès à r = 0 n'est pas lisible ; la prédiction du tiers se lit sur le DR brut : plus bas d'au moins un
  tiers sur 1337 et 2024 (6 et 5 chaînes), de 23 % sur 42, de signe changé sur 7 : **ni tenue ni réfutée** (critère :
  réfutée sur 3 seeds sur 4 ; 2 sur 4).
- **Ce qui sert à SEC** : à r = 0,40, l'excès médian des chaînes vaut **0,04-0,21** (seed 42, la seule bien
  échantillonnée : 0,21), sous les 30-50 % réels des chaînes de 2-3 km ; les plaines ne sèchent pas sur 80 km
  (DR ≈ 0). C'est le témoin de S5.

## Mesures (VM ; code : `cf24b15` + l'équivalence, non commité ; binaire `out/sec/humidite_sec` ; `scripts/sec/bancs.sh … 0 1600 500 5000`, `out/sec/bancs/`)

- **S1 tenue** : le test de la longueur de séchage, rouge vu mécanisme neutralisé (rapport 0,840 : L = 1 143 km), vert
  rétabli (e⁻¹ à 5 % près, L = 199 km). **S2 tenue** : le test du mélange (76 km) vert sans retouche de sa grandeur.
  Bibliothèque 34/34, `tests/globe.rs` 6/6 (release).
- **S7 tenue** : le plan identique au bit près (`profil plan <seed> 0 1000000 2000000 10000`, 201 points, 4 seeds,
  même empreinte au témoin et au code changé). Le statu quo (λρ = 0) redonne le témoin à l'identique (déserts,
  ombres).

| λρ (km de Terre) | `base_rainout` | désert des terres (42 / 7 / 1337 / 2024) | h moyen des terres | balayages, construction |
|---|---|---|---|---|
| statu quo (≈ 9 200) | 0,010 | 0 / 0 / 0 / 0 | 0,71 / 0,86 / 0,88 / 0,82 | 458-1 155, 10-61 s |
| 5 000 | 0,018 | 0 / 0 / 0 / 0 | 0,66 / 0,83 / 0,85 / 0,79 | 302-689, 11-15 s |
| **1 600** | **0,057** | **0,026** / 0 / 0 / 0 | 0,55 / 0,74 / 0,77 / 0,71 | 158-270, 3,9-6,7 s |
| 500 | 0,184 | 0,110 / 0 / 0 / 0 | 0,42 / 0,63 / 0,67 / 0,59 | 78-104, 2,3-3,3 s |

- **S3 réfutée** : au milieu, des déserts sur la seule seed 42 (2,6 % des terres) ; **même au bas de la fourchette
  (500 km), trois seeds sur quatre n'ont aucun désert**. Le critère de réfutation écrit (0 % sur au moins 3 seeds au
  milieu) est atteint. Lecture : la pluie de base ne fixe plus l'intérieur des terres ; c'est **le mélange** qui y
  porte la mer, sur ≈ 76 km quelle que soit λρ (S2), et peu de terres du globe sont à plus de 100-150 km de toute mer
  (continents de 350 km de longueur d'onde). La longueur de séchage seule ne fait pas de déserts, à aucune valeur
  sourcée ; ce qui reste à essayer est la subsidence (SUB).
- **S4 réfutée en partie** : monotone en λρ sur les 4 seeds (tenu) ; au milieu, 0,55-0,77, au-dessus de la fourchette
  prédite 0,35-0,60 sauf la seed 42 (même cause).
- **S6 tenue** : 158-270 balayages (prédit < 400), 3,9-6,7 s par monde (prédit < 15 ; témoin 10-61 s, le 61 s de la
  seed 2024 sous la charge de la machine).
- **S5, les ombres** : l'excès médian des chaînes (seed 42 / 7 / 1337 / 2024 ; 91 / 62 / 6 / 5 chaînes) :

  | λρ | excès médian |
  |---|---|
  | statu quo | 0,213 / 0,055 / 0,044 / 0,122 |
  | 5 000 | 0,221 / 0,013 / −0,018 / 0,128 |
  | 1 600 | 0,223 / **−0,125** / **−0,175** / 0,162 |
  | 500 | 0,228 / **−0,287** / **−0,300** / 0,236 |

  Sur les seeds 7 et 1337, **le versant sous le vent est plus humide que le pied au vent**, d'autant plus que λρ est
  courte. Le seuil écrit (excès médian sous 0,05 : le mélange remplit les ombres, à traiter avant SUB) est franchi sur
  2 seeds sur 4, dès le statu quo pour 1337, et SEC l'aggrave : à pluie de base forte, le pied au vent (W) sèche
  davantage le long de sa propre remontée, et le mélange (σ₁ ≈ 15 km par pas au milieu) apporte au versant sous le
  vent l'air de côtés que le trajet au vent ne voit pas. Un excès négatif n'est pas une ombre remplie : c'est la
  référence (le pied au vent) qui n'est plus l'amont de l'air. La forme d'un mélange qui paierait le relief est une
  autre question que SEC (contre-lecture de HUM-2a, point 3).
