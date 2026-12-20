# NEI — la neige du globe (morceau de J2-c)

Ouvert le 2026-12-20 comme dernier morceau de l'étape J2-c (`J2-c.md` : « ANO, PLU, NEI ensuite, une à la fois »), sur
la demande de l'utilisateur (« Lance NEI »). Type B (règle 11) : la neige n'existe pas dans le code (ni état, ni
effet). La porte de 2026-11-09, côté faune (`../../faune/chantiers/NEI.md`), ne passait pas : pas d'années qui
varient, **pas d'entrée amont** (la pluie sans unité). Ici, la neige est **le climat** : où et combien de temps elle
tient, quelle épaisseur ; ses effets sur la faune (accès au fourrage, marche) restent au domaine faune, après J2-d.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : J2 (le globe), critère 4 (le climat à la latitude vraie) et le BRIEF §2 (hivers rudes) : la saison de
  neige que liront la faune (CHA-5, HIV : accès au fourrage) et les humains (froid, marche) quand la simulation vivra
  sur le globe (J2-d).
- **Ouvert le** : 2026-12-20
- **Échéance** : 2026-12-23
- **Critère de fin** : (1) la loi de la neige de la Terre mesurée (durée, épaisseur) et ce qui la commande ; (2) la
  saison de neige du globe en champ du générateur (comme `seasonal_cycle`, lu par rien avant J2-d), sur 4 seeds,
  jugée contre la Terre par bande avec un seuil écrit avant ; plan au bit près, testé ; (3) ou, si l'entrée manque,
  le manque nommé et une question « point de cap ».
- **Chaîne** : J2 → J2-c → NEI → NEI-a
- **Profondeur** : 2
- **Profondeur autorisée** : 2
- **Dernier point de cap** : OUVERTURE (2026-12-20, ouverture et décision de l'utilisateur)
- **Dérogations** : 2026-12-20, profondeur 2 accordée par l'utilisateur (réponse « Pluie en mm d'abord », la recommandation, qui annonçait 2 à 3 morceaux) : NEI-a la pluie en mm, NEI-b le manteau neigeux.

## Lecture : le code contre la Terre (2026-12-20, `f53198e7`)

- **Le code** : aucune neige (`grep -i snow\|neige crates` : une couleur de carte, deux commentaires de la faune).
  Ce que sait le globe de son climat : la température moyenne au niveau de la mer (J2-c1), la demi-amplitude A1 et le
  retard de la saison (J2-c2), la pente de 6,5 °C/km ; la pluie est un **indice sans unité** (p = h × indice du pas,
  h ∈ [0, 1] relatif à l'air de la mer, SUB-1), sa saison gardée en champ (`RainCycle`, PLU) mais non branchée.
- **La Terre** (`scripts/nei/terre.py`, NCEP-NCAR R1, grille T62, climatologies journalières 1991-2020 ; sortie
  `out/nei/terre.txt`, non suivie) : par maille de terre hors calottes (3 970 mailles ; 1 944 de calottes), jours de
  neige au sol D1 (≥ 1 mm d'eau) contre jours sous 0 °C N0 (air à 2 m) :

| \|lat.\| Nord | N0 | N0 sinusoïde | D1 | D10 | T moyenne | A1 |
|---|---|---|---|---|---|---|
| 30-40° | 18 | 0 | 70 | 0 | 13,5 | 12,7 |
| 40-50° | 133 | 131 | 163 | 98 | 6,5 | 15,9 |
| 50-60° | 189 | 184 | 220 | 180 | − 0,3 | 17,6 |
| 60-70° | 241 | 230 | 284 | 238 | − 7,6 | 18,8 |
| 70-80° | 273 | 263 | 319 | 271 | − 12,4 | 19,3 |

  Sur les 2 318 mailles à froid ou à neige : **la durée suit le froid** (corrélation de rang D1 ~ N0 0,905 ; pente
  0,94) ; la neige tient **39 jours de plus** que le froid (médiane ; p10 + 10, p90 + 81 : la fonte prend du temps, la
  neige tombe aussi par 0 à + 2 °C). **La sinusoïde suffit** : N0 lu sur la moyenne et l'harmonique annuelle de la
  maille (tout ce que sait le globe) ne s'écarte du vrai que de − 5 jours (p10 − 16, p90 + 5) ; D1 ~ N0 sinusoïde 0,891.
  Le froid sans neige (≥ 60 jours sous 0 °C, neige moins de la moitié) : 11 mailles seulement (pluie froide 96 mm
  contre 176) : la sécheresse ne prive presque nulle part de neige.
- **L'épaisseur** : l'équivalent en eau au maximum de R1 vaut 21-29 mm de 40° à 80° N (médianes), corrélé au froid
  (rang 0,64) plus qu'à la pluie tombée sous 0 °C (0,51 ; rapport 0,14). **Non retenu comme référence** : la forêt
  boréale porte couramment 100 à 200 mm d'eau au maximum (ordre de grandeur connu, **à sourcer**), R1 paraît 4 à 7 fois
  trop bas. Une référence d'épaisseur (GlobSnow, ERA5-Land, réseau de stations) reste à trouver.

## Ce qui manque

1. **La durée** a une entrée : la température du globe (moyenne, A1, retard). Le mécanisme (accumuler sous 0 °C, fondre
   au degré-jour) a besoin d'une pluie en mm pour dire **quand** la fonte finit ; la loi de la Terre (D1 ≈ N0 + 39 j)
   n'en a pas besoin, mais elle est un résultat pris pour une entrée (règle 10, « les valeurs naissent de l'usage »).
2. **L'épaisseur** (ce que lit la faune : creusement sous 20 cm, accès bloqué au-delà de 50 cm, `faune/SOURCES.md`)
   demande la pluie en mm, que le globe n'a pas, et une référence de la Terre, que R1 ne donne pas.

## Décision (2026-12-20, utilisateur, sur la recommandation)

**La pluie en mm d'abord** (NEI-a), puis le manteau neigeux par degré-jour sur la saison du globe (NEI-b) : durée et
épaisseur sortent du même mécanisme ; la loi de la Terre (D1 ≈ N0 + 39 j) sert de second compteur. Écartés : la durée
seule par la loi (un résultat pris pour une entrée), NEI renvoyé à J2-d.

## NEI-a — la pluie du globe en mm

### Lecture (2026-12-20)

Le modèle dit déjà ce qui tombe, en part de l'eau de l'air : à chaque pas sur terre, l'air (humidité h, en part de
l'air de la mer) perd `base_rainout` × l'indice de pluie (p = h × indice, `HumidityGrid::precipitation_at` ; la part ρ
rendue à l'air n'enlève rien à la pluie brute). Pour des mm, il manque deux choses :

1. **L'eau de l'air de la mer** W_mer (mm d'eau précipitable), selon la latitude et la saison : à lire sur la Terre
   (NCEP R1 `pr_wtr`, mailles de mer), ramenée tel quel (l'équivalence d'échelle garde les durées et les colonnes
   d'air).
2. **La durée d'un pas** Δt : P = W_mer × `base_rainout` × p / Δt. Aujourd'hui Δt = τ / 100 = 2,1 h (choix de Claude
   de SEC, non sourcé), d'où une vitesse de transport implicite de 7,8 m/s (`humidity.rs`) et, au globe de Cairn
   (`base_rainout` = 0,057), un temps de vidange des terres T_P = Δt / `base_rainout` ≈ 1,6 jour. Sur la Terre, W / P
   sur les terres vaut de l'ordre de 10 jours (W ≈ 25 mm, P ≈ 2,2 mm/j, ordre de grandeur à mesurer). **Écart
   attendu par construction** : la vitesse qui fixe λρ (van der Ent et Savenije 2011, λρ = W u / E) est la vitesse
   **nette** du transport de la vapeur |Q| / W, que le registre de SEC demande de sourcer ; 7,8 m/s est une vitesse de
   vent.

### Prédictions (écrites avant la mesure)

- **A1** (témoin, Δt actuel) : la pluie des terres du globe en mm, médiane par bande de 10° sur 4 seeds, vaut **3 à
  8 fois** celle des terres de la Terre (GPCP v2.3, `scripts/plu/terre.py`) dans chaque bande de 0° à 60°. Réfutée si
  le rapport médian des bandes tombe sous 2 ou au-dessus de 12, ou s'il varie de plus d'un facteur 3 entre bandes (alors
  c'est la forme en latitude, pas Δt, qui manque).
- **A2** : la vitesse nette du transport de la vapeur |Q| / W sur la Terre (mesurée sur NCEP R1, colonnes de q, u, v,
  ou sourcée) vaut **1 à 3 m/s** en moyenne sur les terres ; Δt qui s'en déduit rapproche le rapport de A1 de 1 à un
  facteur 2 près.
- **Seuil de décision** : si A1 et A2 tiennent, NEI-a remplace la durée du pas par celle que donne la vitesse sourcée
  (un changement, une chose), avec ce qu'il fait au mélange par pas (σ₁ dépend de Δt) mesuré à part ; sinon, le
  mécanisme manquant est nommé et la question va à l'utilisateur.
- **Ce qui est un choix non sourcé** : la pluie brute (ρ compris) comparée à GPCP, qui mesure la pluie brute ; W_mer
  pris à la même latitude que la terre (l'air vient de la mer en amont, pas toujours à la même latitude).
