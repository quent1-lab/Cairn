# SEC — la longueur de séchage des terres à l'échelle de la planète

Ouvert le 2026-12-17 (décision de l'utilisateur, point de cap de HUM-2a, `../CONTEXTE.md`) : après HUM-2a, le globe
n'a plus aucun désert. Une des deux causes réelles manquantes : la longueur sur laquelle l'air sèche au-dessus des
terres est restée en kilomètres quand les bandes et les continents ont suivi la taille de la planète. Un changement,
jugé sur les cartes ; la subsidence (`SUB`) suit.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-17 ; **λρ = 1 600 km et τ = 100 pas remplacés le 2026-12-21 par EAU-b** (`EAU.md`)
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
- **Dernier point de cap** : d610425 (2026-12-17, second point de cap : garder 1 600 km et clore, après la correction)
- **Dérogations** : 2026-12-17, point de cap après S3 réfutée (et le seuil des 3 réfutations du garde-fou) :
  **garder λρ = 1 600 km et clore SEC** (décision de l'utilisateur, sur les cartes des 4 seeds aux quatre valeurs) ;
  **un mélange qui paie le relief** (les ombres remplies, S5) va au registre, **après SUB** (décision de l'utilisateur).
  2026-12-17, second point de cap (garde-fou : 4 réfutations depuis le premier), après la correction du mélange
  (contre-lecture, point 1) et les cartes corrigées : **garder 1 600 km et clore** (décision de l'utilisateur) ; les
  anneaux de biomes qui suivent les côtes (« bulles ») se jugent sur les cartes de SUB, du vent en longitude et de
  J2-b2.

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
- **Le mélange** (raisonnement de l'ouverture, **faux**, corrigé après la contre-lecture, point 1 : σ₁ ne dépend que
  de la durée du pas, qui ne change pas) : σ₁ = r × (largeur d'une bande) × √`base_rainout` (HUM-2a) **est déjà cette équivalence** :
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

## Prédictions du changement (écrites avant la mesure ; S2 et S3 reposaient sur le raisonnement faux du mélange)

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

## Mesures de la première version, FAUSSES (σ₁ gonflé de 2,4 fois : contre-lecture, point 1 ; les mesures en service sont à « La correction : mesures ») (VM ; code : `29e85b7` ; binaire `out/sec/humidite_sec` ; `scripts/sec/bancs.sh … 0 1600 500 5000`, `out/sec/bancs/`)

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

## Bilan de SEC (réécrit après la correction de la contre-lecture)

- **L'équivalence d'échelle est écrite et en service** : sur le globe, une longueur de la Terre vaut × R / R_Terre ;
  le pas garde sa longueur (4 km au vent de 1) et sa durée (τ = 8,9 j = 100 pas, `eddy_residence_steps`) ; la pluie de
  base des terres vient de la longueur de recyclage λρ = **1 600 km** de Terre (milieu géométrique de la fourchette
  sourcée 500-5 000 km) : `base_rainout` 0,057 au lieu de 0,01, l'air sèche au-dessus des terres sur 143 km au vent
  moyen au lieu de 817. **Le mélange par pas n'en dépend pas** (σ₁ = 6,4 km, celui de HUM-2a). Le plan est identique
  au bit près ; T0 intact.
- **Ce qu'il fait** (4 seeds, r = 0,40) : **les déserts reviennent dans l'intérieur des grandes terres** : 26 / 4 / 0 /
  16 % des terres (statu quo : 0 partout ; sur Terre, environ un tiers) ; l'humidité des terres baisse (0,71-0,88 →
  0,40-0,62) ; les ombres des chaînes ont un excès de 0,07 à 0,49 (réel 30-50 %) ; la grille converge en 6,5-9,3 s
  par monde (témoin 10-26 s).
- **La valeur pèse** : 0-5 % de déserts à 5 000 km, 34-62 % à 500 km. 1 600 km retenus par l'utilisateur sur les
  cartes.
- **L'erreur corrigée** (contre-lecture, point 1) : la première version gardait σ₁ ∝ √`base_rainout` ; le mélange par
  pas gonflait de 2,4 fois (une vitesse de la vapeur implicite de 1,35 m/s) et effaçait les déserts et les ombres. La
  première série de mesures (`out/sec/bancs/`, conclusion « la distance à la mer ne fait pas de déserts ») est
  **fausse** ; elle reste plus haut comme trace.
- **Révélé, à juger sur les cartes des chantiers suivants** : les biomes forment des **anneaux qui suivent les côtes**
  (remarque de l'utilisateur, 2026-12-17 : des « bulles ») ; réalistes en partie (Australie), trop réguliers : mélange
  uniforme et isotrope, vent faible près des calmes, biomes seuils d'un seul champ lisse, subsidence absente. Ils
  relèvent de SUB, du vent en longitude et de J2-b2.
- **Réfutations** : S3 et S4 (en partie) sur la première version, causées par l'erreur ; la prédiction des plaines
  (témoin) et C3 : **les plaines ne sèchent pas le long du vent sur 80 km** (DR ≈ 0), non expliqué.

## Ce que j'ai pu manquer (SEC)

- **La recharge en mer n'a pas suivi l'équivalence** (0,15 par pas, ≈ 27 km au vent de 1, choix de discrétisation
  non sourcé, 15 fois plus rapide que le réel) : un bras de mer de 30 km recharge l'air à 1 ; sur Terre ramenée au
  globe, il faudrait ≈ 230 km. Les côtes et les terres séparées par des détroits sont donc plus humides que
  l'équivalence ne le dirait ; c'est peut-être une part de l'absence de déserts, non mesurée.
- **Un seul λρ pour tous les climats** : sur Terre, λρ va de 500 km (tropiques, relief) à 5 000 km (tempéré) ; le
  modèle n'en fait varier que la part due au vent. Les tropiques du globe sèchent peut-être trop lentement, les
  latitudes moyennes trop vite.
- **Le vent moyen v̄ est celui de la sphère entière**, pas des terres ; un globe dont les terres tombent dans les
  calmes a un vent moyen des terres plus faible, donc des terres qui sèchent sur moins de km.
- **La vitesse de transport de la vapeur n'est pas sourcée** : elle fixe la durée du pas, donc σ₁ ; implicite à
  7,8 m/s (HUM-2a). λρ / T_E sourcés donneraient 1-6 m/s, soit σ₁ de 6 à 13 km : un mélange par pas jusqu'à deux fois
  plus fort, qui ramènerait des anneaux plus lisses et moins de déserts.
- **Les plaines ne sèchent pas le long du vent** (C3) : soit les plaines retenues sont près des calmes, soit le
  champ est façonné par la distance à la côte plus que par le vent (contre-lecture, points 3 et 5) ; l'instrument qui
  trancherait (h selon la distance à la mer et selon le trajet au vent) est le témoin naturel de SUB.
- **Les ombres se mesurent sur peu de chaînes** (5 et 6 sur deux seeds) : l'excès médian de ces seeds ne veut presque
  rien dire ; seule la seed 42 (91 chaînes) et la seed 7 (62) comptent.
- **La part de désert dépend des seuils de `Biome::classify`** (0,22-0,25) : une humidité de 0,26 n'est pas un désert
  mais en est proche ; la carte de l'humidité (en bas à gauche) montre des intérieurs à 0,3-0,4 que la part de désert
  ne voit pas.

## Contre-lecture (contradicteur, 2026-12-17) et réponses

1. **L'équivalence est incohérente** : garder σ₁ = r × bande × √`base_rainout`, c'est tenir T_P = τ = 8,9 j ; avec
   λρ = 1 600 km, elle impose une vitesse de transport de la vapeur u = ρ λρ / τ ≈ **1,35 m/s** (statu quo : 7,8 m/s),
   et gonfle le mélange par pas (15,3 km au lieu de 6,4). **Accepté, c'est une erreur de ma part** : le pas garde sa
   longueur, sa durée Δt est fixée par le vent (Δt = 4 km × v̄ / (u × s)), et σ₁ = √(2 D Δt) × s ne dépend que de u,
   pas de la pluie de base. Mon argument (« l'étalement par temps de vidange reste r × bande ») supposait le temps de
   vidange des terres égal au temps de résidence mondial, quand λρ = 1 600 km dit justement qu'il est plus court.
   Le refus de découpler était le second changement : S2 « tenue » le prouvait (76 km indépendants de λρ : le mélange
   a suivi la pluie). **Corrigé dans SEC** (un changement : la pluie de base seule, comme le registre le demandait) :
   σ₁ reste celui de HUM-2a (r × bande / √100 : τ = 100 pas, u implicite 7,8 m/s au vent moyen) ; u reste à sourcer
   (le sourceur ne l'a pas trouvé ; λρ / T_E sourcés donnent 1-6 m/s, soit σ₁ de 6 à 13 km). Remesuré ci-dessous.
2. **L'échec de S3 était annoncé par S2** (le mélange fixait la longueur de séchage, nombre de Péclet × 2,4). **Accepté**
   : la conclusion « la distance à la mer ne fait pas de déserts » tombe avec le point 1 ; remesurée.
3. **Une prédiction réfutée manque au bilan** : les plaines devaient sécher de 0,1-0,3 sur 160 km ; mesuré ≈ 0 au
   témoin et même à 500 km. **Accepté** : réfutée ; le mélange gonflé effaçait le séchage le long du vent. À relire
   après la correction.
4. **Les biomes lisent l'eau de l'air h, pas la pluie** : un désert subtropical réel garde une colonne d'eau notable ;
   une subsidence qui baisserait la pluie ferait **monter** h. **Accepté pour SUB** : à l'ouverture de SUB, sourcer
   l'eau précipitable des déserts subtropicaux et décider sur quoi `Biome::classify` doit lire (h ou la pluie) avant
   toute force de subsidence.
5. **Les déserts dépendent de la géographie (taille des terres)** : **noté** ; la part de désert en fonction de la
   distance à la mer, toutes seeds ensemble, est l'instrument qui le dirait (non fait).
6. **Les excès négatifs** : W peut être en mer (h = 1), P près d'une autre côte ; h(W) baisse ; dans un champ dominé
   par la diffusion, la ligne de vent n'est plus le chemin de l'air. **Accepté** : l'instrument ne filtre ni W en mer
   ni la distance à la mer ; ses excès négatifs ne prouvent pas un passage par les côtés. À refaire (W à terre,
   distance à la mer) pour le chantier des ombres, après SUB.
7. **Recharge en mer et v̄ des terres** : non mesurés, notés (« Ce que j'ai pu manquer »).
8. **But** : la valeur 1 600 km a été jugée dans un régime où elle ne pesait presque pas (mélange gonflé) : à rejuger
   après la correction.

### Prédictions de la correction (écrites avant la mesure)

σ₁ = 6,4 km par pas (HUM-2a) quelle que soit λρ ; la pénétration du mélange seul dans des terres sans vent tombe de
76 km à **32 km** au milieu (13 km à 500 km, 54 km à 5 000 km). Régime : le même (4 seeds, `pieds … 24`, r = 0,40).

- **C1 (test)** : σ₁ ne dépend plus de λρ (6,4 km à 0, 500, 1 600, 5 000 km) ; rouge vu sur le code de `29e85b7`
  (15,3 km au milieu).
- **C2 (déserts)** : au milieu, des déserts sur **au moins 2 seeds** au-dessus de 5 % des terres (seed 42 : 15-40 % ;
  2024 : 5-30 % ; 1337 : 0-20 % ; 7 : 0-10 %). Repère : HUM-2a à r = 0,21 et pluie de 0,01 donnait 12 / 0 / 0 / 7 %.
  Réfuterait : au plus une seed au-dessus de 2 %.
- **C3 (plaines)** : le DR des plaines à 80 km remonte au-dessus de 0,1 au milieu sur au moins 3 seeds.
- **C4 (statu quo)** : à λρ = 0, rien ne change au bit près (même σ₁, même pluie).

### La correction : mesures (VM ; code : `d610425` ; binaire `out/sec/humidite_sec2` ; `scripts/sec/bancs.sh … 0 1600 500 5000`, `out/sec/bancs2/`)

- **C1 tenue** : `le_melange_par_pas_ne_depend_pas_de_la_pluie_de_base`, rouge vu sur `29e85b7` (σ₁ = 27,4 km à
  500 km, 6,4 au statu quo), vert après ; bibliothèque 35/35, `tests/globe.rs` 6/6. **C4 tenue** : statu quo identique
  au témoin (déserts, ombres) ; plan identique au bit près (seeds 42, 7).

| λρ (km de Terre) | désert des terres (42 / 7 / 1337 / 2024) | h moyen des terres | désert à 25-35° | construction |
|---|---|---|---|---|
| statu quo | 0 / 0 / 0 / 0 | 0,71 / 0,86 / 0,88 / 0,82 | 0 / 0 / 0 / 0 | 10-26 s |
| 5 000 | 0,052 / 0 / 0 / 0 | 0,62 / 0,81 / 0,82 / 0,74 | 0,07 / 0 / 0 / 0 | 9-20 s |
| **1 600** | **0,257 / 0,040 / 0 / 0,157** | 0,40 / 0,62 / 0,62 / 0,54 | 0,35 / 0,05 / 0 / 0,38 | 6,5-9,3 s |
| 500 | 0,623 / 0,366 / 0,338 / 0,451 | 0,20 / 0,35 / 0,37 / 0,31 | 0,72 / 0,31 / 0,43 / 0,76 | 3,4-4,6 s |

- **C2 tenue** : au milieu, deux seeds au-dessus de 5 % (42 : 26 %, 2024 : 16 %), chacune dans sa fourchette prédite
  (7 : 4 %, 1337 : 0). Sur Terre, les déserts chauds et froids couvrent environ un tiers des terres : ordre de grandeur
  tenu pour 42 et 2024, pas pour 7 et 1337 (terres plus petites : point 5 de la contre-lecture).
- **La valeur pèse désormais** : de 0-5 % (5 000 km) à 34-62 % (500 km) de déserts ; le choix dans la fourchette
  n'est plus inoffensif (point 8).
- **Les ombres** (excès médian des chaînes, 42 / 7 / 1337 / 2024) : statu quo 0,21 / 0,06 / 0,04 / 0,12 ; **1 600 :
  0,49 / 0,07 / 0,13 / 0,38** (réel 30-50 % pour 2-3 km) ; plus aucun excès négatif au milieu : ils venaient du mélange
  gonflé.
- **C3 réfutée** : le DR des plaines à 80 km reste ≈ 0 au milieu (0,007 / 0,087 / 0,012 / −0,018). Les terres plates
  ne sèchent pas le long du vent sur 80 km, alors que la mémoire de l'air y vaut 143 km × |v| / v̄. Non expliqué :
  l'instrument choisit des plaines (160 km plats sur terre) qui sont peut-être surtout près des calmes, où le mélange
  l'emporte sur le vent ; à vérifier (|v| des plaines) avant SUB.
- **Coût** : 268-385 balayages, 6,5-9,3 s par monde (témoin 10-26 s).
