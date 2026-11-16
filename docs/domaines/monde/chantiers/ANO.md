# ANO — le climat varie d'une année à l'autre

Ouvert le 2026-11-16, suite de l'ordre (`docs/CODE.md` §5.2, après REP). Type B (mécanisme
absent par construction, règle 11). Voisins : faune (HIV, NEI, CHA-5), flore (POU), monde (PLU).

## 1. Lecture (code au commit 7ae9049)

- **Température** (`sim/src/climate.rs`) : `daily_mean = tile.temperature + seasonal_offset`, où
  `seasonal_offset = -ℓ · 18 °C · cos(2π · phase)`. Fonction **périodique d'un an exactement** :
  l'année N et l'année N+1 sont identiques au bit près, partout. Aucune anomalie, ni d'année, ni
  de saison, ni de jour (hors cycle diurne).
- **Précipitations** : l'humidité de tuile est une moyenne annuelle figée (worldgen) ; la seule
  variation est `weather.rs` (cellules de 1,5 km, 5 jours, 6 %/jour, **nées près des humains
  seulement**), effet ±40 % sur la capacité végétale (`ecology.rs:129`) et ±70 sur l'humidité
  perçue (feu). Aucune corrélation dans le temps ; pas de pays sans humains qui sèche.
- **Qui lit la température du jour** :
  - `Climate::grows` (porte à 5 °C) → repousse végétale (`ecology.rs:258`, `:375`) et drapeau
    « hiver » de la faune (`fauna.rs:2054`) ;
  - `daily_mean` → sens de la migration (`fauna.rs:1793`) ;
  - `instant` → physiologie humaine (froid ressenti, `sim.rs:1428`).
  La température n'a d'effet sur la pousse que par la porte des 5 °C : une anomalie déplace le
  début et la fin de la saison de pousse, rien d'autre.

## 2. Référence

BRIEF §2.5 : « Événements stochastiques **corrélés dans le temps** (chaînes de Markov ou bruit
rouge), pas des tirages indépendants : sécheresses pluriannuelles, hivers volcaniques, crues,
années fastes. La pression climatique est le principal moteur exogène d'innovation. »
Réel : les températures saisonnières et annuelles varient d'une année à l'autre (écart-type et
autocorrélation à sourcer, par latitude et par saison), avec une échelle spatiale régionale.

## 3. Porte (type B)

1. Phénomène réel et sourcé, absence lue dans le code : **oui** (§1, périodique au bit près).
2. Entrées sourcées en fourchette : **à faire** (sourceur) — écart-type des anomalies
   saisonnières et annuelles par latitude, autocorrélation d'une année à l'autre, échelle
   spatiale de corrélation, idem pour les précipitations si elles entrent.
3. Contre le statu quo : le modèle en place a σ = 0 ; toute valeur sourcée non nulle en est plus
   proche. Tient dès que (2) est sourcé.
4. Terrain qui valide en ordre de grandeur : la variabilité de la mortalité d'hiver du cerf
   d'une année à l'autre (Okarma, déjà cité dans NEI), la variabilité de la faim des adultes
   d'une année à l'autre dans le témoin (REP : 0,5 à 32 % dans un même run, sans climat variable).

**Questions de périmètre posées à l'utilisateur** (2026-11-16) : voir §4.

## 4. Décisions de l'utilisateur

- 2026-11-16 : **température seule** (la pluie attend PLU, qui doit d'abord lui donner une
  saison) ; **échelle régionale** (champ lent dans l'espace, fonction pure de seed, position et
  temps : deux clans voisins vivent la même année, deux clans éloignés non) ; **les extrêmes
  (hivers volcaniques, sécheresses pluriannuelles) plus tard**, dans un chantier à part.

## 5. Sources (2026-11-16)

Le sourceur n'a trouvé que deux chiffres de seconde main (publications en 403). Les fourchettes
sont donc **calculées par moi** sur des séries publiques (HadCET, Berkeley Earth, 1901-2000,
détendancées ; `scripts/ano/`, chiffres dans `../SOURCES.md`). Ce qu'elles disent :

1. **La variabilité vit surtout au jour** : anomalie journalière σ ≈ 2,7 °C (Angleterre centrale),
   autocorrélation 0,80 à 1 j, 0,27 à 5 j, 0,13 à 10 j : une composante rapide (τ ≈ 3-4 j) qui
   porte ~93 % de la variance, plus une composante lente faible (0,03-0,05 jusqu'à 60 j).
2. **Elle grandit avec l'amplitude saisonnière** : σ de l'hiver / demi-amplitude locale = 0,20
   dans les cinq régions (6 à 13 °C de demi-amplitude) ; l'été vaut 0,07-0,13 ; l'hiver varie
   ×1,4 (au jour) à ×2,5 (à la saison) plus que l'été.
3. **Presque aucune mémoire d'une année à l'autre** : autocorrélation de la moyenne annuelle
   0,1-0,2 (erreur type 0,1), de l'été ≈ 0. Une année froide n'annonce pas la suivante.
4. **Échelle régionale** : corrélation 0,5 vers 1000-1400 km (mois), plus courte l'été (~1000 km),
   plus longue l'hiver (~1500-1900 km) ; cohérent avec Hansen & Lebedeff (0,5 à 1200 km).

Conséquence pour la vision : la variabilité **ordinaire** de la température ne fait pas de
« sécheresses pluriannuelles » ni de suites d'années fastes (BRIEF §2.5). Ce qui varie d'une
année à l'autre, c'est l'**accumulation** des écarts du jour et du mois sur une saison (une date
de dégel, un hiver dur). La mémoire pluriannuelle viendra de la pluie (PLU) et des extrêmes
(chantier à part).

## 6. Porte : passée (2026-11-16)

Type B : (1) absence lue dans le code ; (2) entrées en fourchette, calculées sur séries réelles ;
(3) statu quo σ = 0, hors de toute fourchette ; (4) terrain de validation : variabilité de la
mortalité d'hiver du cerf (Okarma), dates de dégel.

## 7. Mécanisme proposé (choix soumis à l'utilisateur)

`anomaly(x, y, t)` ajoutée à `daily_mean` (donc à `instant`, `grows`, la migration) :
- **fonction pure** de (seed, position, jour), comme la saison : pas d'état, déterministe, lisible
  partout sans avoir simulé le passé ;
- **espace** : bruit lisse à nœuds de ~1200 km (interpolé) ;
- **temps** : deux composantes de bruit rouge, rapide (τ ≈ 3-4 j) et lente (τ ≈ 1-2 mois) ;
- **amplitude** : σ proportionnel à la demi-amplitude saisonnière locale (ℓ · 18 °C), plus fort
  l'hiver que l'été ; nulle à l'équateur du modèle (le réel y a ~0,5 °C : écart assumé tant que
  les tropiques n'ont pas de saison des pluies, PLU).
Les fourchettes sourcées tournent **aux deux bouts** (règle 11-B2).

- 2026-11-16 (§7) : **jour et mois** (les deux composantes, le réel entier) ; **amplitude
  proportionnelle** à la demi-amplitude saisonnière locale, nulle à l'équateur du modèle (écart
  assumé, les tropiques attendent PLU).

## 8. Lecture, complément : tous les lecteurs de la température du jour

Outre §1 : `gathering::grows(climate, mean_temp, y, day)` (moyenne de maille + saison, sans x),
appelé par la cueillette (`gathering.rs:116`, `:142`) et le pâturage de la faune
(`fauna.rs:405` compte des jours de pousse ; `:512-513` **reverdissement** = pousse aujourd'hui et
pas hier ; `:568` pousse du fourrage). Le reverdissement déclenche **les naissances** de l'espèce
(`fauna.rs:1453`, une fois au moins `BIRTH_INTERVAL_DAYS` = 300 j après les précédentes) et
celles de la meute (`:1554`).

Choix de branchement (miens, à relire) :
- le **compte de jours de pousse** (`growing_days`, production par jour de pousse, saison
  « continue ») reste **climatologique** (sans anomalie) : une année chaude pousse plus de jours,
  donc produit plus ; c'est l'effet voulu ;
- toutes les **portes du jour** lisent la température avec l'anomalie ;
- `fresh_stock` rejoue « les 360 jours qui suivent » comme une année type : avec l'anomalie, il
  doit rejouer les 360 jours **qui précèdent** (à corriger dans le même changement, sinon il lit
  l'avenir).

**Voisin prévu, à mesurer avant tout** : le bruit du jour fait **clignoter** la porte des 5 °C
pendant des semaines (pente saisonnière ≈ 0,16 °C/j en pays tempéré, σ du jour ≈ 4 °C). Le
reverdissement, donc la mise bas, se déclencherait au **premier jour doux** après 300 j, en plein
hiver. Prédiction (avant mesure, carré forêt des bancs, seeds 42, 7, 1337, 2024) : sans
anomalie, un reverdissement par an à date fixe ; avec, **plusieurs par an** et le premier jour
doux après 300 j avancé de **30 à 60 jours**. Réfuté si l'avance est < 10 j. Mesure : exemple
court sur le carré, sans simulation (fonction pure).

## 9. Code (2026-11-16, non commité au moment d'écrire)

- `sim/src/anomaly.rs` : champ centré réduit, pur de (seed, x, y, jour), jours négatifs permis.
  Nœuds tous les 1 600 km, interpolation bilinéaire normalisée (√Σw²) ; rapide AR(1) τ 3,5 j
  (noyau tronqué 25 j) ; lente τ 45 j tirée tous les 5 j (60 pas) et interpolée, variance rendue
  à 1 ; part lente 0,07. Cache par fil (clé seed, nœud, jour ; vidé à 65 536 entrées : pur, vider
  ne change rien). Tests : centrée réduite ; autocorrélation à 1, 5, 10, 30, 360 j dans
  [0,70-0,85], [0,18-0,36], [0,06-0,20], [0-0,10], [±0,06] ; corrélation à 1 200 km dans
  [0,35-0,65].
- `Climate::new(latitude, seed)` ; `anomaly_sigma(y, t)` = |ℓ| · 18 · (0,40 + 0,12 · hiver local)
  soit 0,52 × demi-amplitude au cœur de l'hiver, 0,28 au cœur de l'été ; `anomaly(x, y, jour)`.
- `daily_mean`, `instant`, `grows` prennent x et ajoutent l'anomalie ; `gathering::grows` aussi
  (centre de maille) ; `gathering::grows_on_average` (sans anomalie) compte les jours de pousse ;
  `fresh_stock` rejoue `today − 359 ..= today`.
- **Test rouge** `climate::l_hiver_change_d_une_annee_a_l_autre` (bande ℓ = 0,5, 4 lieux × 40 ans) :
  σ de l'hiver / demi-amplitude dans [0,12-0,28], de l'été dans [0,04-0,16], hiver > été. Anomalie
  neutralisée (× 0) : **échoue** (0,000) ; rétablie : passe.
- Témoin neutre attendu **au bit près** : avec l'anomalie × 0, chaque somme reçoit + 0,0 et
  `fresh_stock` rejoue les mêmes jours de l'année dans le même ordre.

## 10. Reverdissement mesuré (exemple `ano_phenologie`, code de §9, 2026-11-16)

Centre du carré forêt des bancs (côté 16 mailles), 30 ans, pure fonction. Arrêté à la limite de
30 min après deux seeds (1337 et 2024 non mesurées : la recherche du carré est lente).

| seed | T moy | demi-ampl. | jours de pousse, saison moyenne | reverdissement moyen | avec anomalie : jours de pousse | reverdissements / an | naissance (jour de l'an) | σ hiver / demi-ampl. |
|---|---|---|---|---|---|---|---|---|
| 42 | 16,5 °C | 9,5 °C | 360 (continue) | aucun | 331 ± 9,6 | 10,4 | 302 ± 57 [6-339] | 0,18 |
| 7 | 9,3 °C | 10,3 °C | 230 | jour 65 | 241 ± 15,3 | 16,8 | 266 ± 50 [10-326] | 0,18 |
| 1337 (Pi, `4459def`) | 16,4 °C | 8,5 °C | 360 (continue) | aucun | 337 ± 11,7 | 8,8 | 288 ± 94 [0-353] | 0,20 |
| 2024 (Pi, `4459def`) | 13,9 °C | 9,4 °C | 324 | jour 18 | 312 ± 18,0 | 14,1 | 286 ± 55 [1-353] | 0,19 |

- Prédiction (« 30 à 60 j d'avance ») **réfutée dans le mauvais sens** : la porte clignote 10 à 17 fois
  par an et la mise bas perd tout ancrage (elle part au premier jour doux 300 j après la précédente,
  puis dérive sur l'année).
- σ de l'hiver / demi-amplitude 0,18 dans le modèle, 0,20 dans le réel : validé en ordre de grandeur.
- **Décision de l'utilisateur (2026-11-16)** : le reverdissement qui déclenche la mise bas lit le
  **printemps moyen** (équivalent de la photopériode réglée sur le printemps moyen du lieu) ; le
  fourrage suit le vrai temps.

## 11. Production moyenne : la NPP répartie sur les jours attendus

Lu en relisant le branchement : la production annuelle (NPP sourcée par biome) était répartie sur
les jours de pousse de la saison moyenne ; l'anomalie retire alors des jours là où la saison
moyenne n'a pas d'hiver (seed 42 : 331 jours au lieu de 360, −8 % de NPP) et en ajoute ailleurs
(seed 7 : +5 %). La NPP mesurée est déjà une moyenne sur des années réelles : elle se répartit
désormais sur les jours **attendus** sous l'anomalie, Σ P(T du jour > 5 °C)
(`gathering::expected_growing_days`, loi normale ; identique au compte de la saison moyenne quand
σ = 0). Tests :
- `gathering::les_jours_de_pousse_attendus_sont_ceux_qu_on_compte` (deux compteurs, 40 ans, 4 lieux) :
  attendus 245,3 / 335,9 / 160,5 / 337,1 contre comptés 243,1 / 336,8 / 160,7 / 336,6.
- `fauna::ano_tests::l_anomalie_garde_la_npp_en_moyenne` : maille sans hiver moyen mais marginale
  (1000, 4900) : production / NPP **0,962 avec l'ancien partage (rouge)**, 1,000 avec le nouveau ;
  maille à hiver (1000, 1100) : 0,997.
- `fauna::une_maille_vierge_porte_une_annee…` réécrit : deux années ne se ressemblent plus (jour 135 :
  173 686 kg, jour 495 : 144 423 kg, −17 %, c'est l'anomalie) ; il compare désormais au rejeu des
  360 jours précédents. Ancien rejeu (« les 360 jours qui suivent ») : rouge (144 423 contre 173 686) ;
  nouveau : vert.

Suite des tests release (`cairn-sim`) : 339 verts ; rouges `les_curieux…` (connu) et l'ancien
`une_maille_vierge…` (réécrit ci-dessus).

**Voisins relevés, non touchés (un changement, une chose)** :
- le drapeau « hiver » de la faune (`fauna.rs`, migration du renne) lit le temps du jour : il
  clignote aussi ; le renne n'est pas dans les bancs forêt, à regarder avant un banc toundra ;
- la repousse des tuiles (`ecology`) suit la porte du jour sans répartition de NPP (logistique vers
  la capacité) : une année chaude y repousse plus de jours ; pas de moyenne à garder, à mesurer ;
- la cueillette (`gathering`) : même répartition sur les jours attendus que le pâturage.

## 12. Banc — prédictions (écrites avant, 2026-11-16 ; code `64aed2c`)

Variantes (branches, un seul nombre change) : **neutre** (`ANOMALY_SCALE` = 0), **milieu** (`main`,
été 0,28), **été-20** et **été-36** (bouts de la fourchette sourcée de l'été ; l'hiver, 0,52, n'a
qu'une valeur). Machine : Pi.

**B0 — témoin au bit près.** Neutre = `7ae9049` (avant ANO) : `cap_nature 42 foret 1 … 16 boite`, CSV
identique ; `acceptation 1 135 42,7,1337,2024`, sorties identiques hors débit. Réfuté par un seul
octet : alors le branchement a changé autre chose que la température, à trouver avant tout banc.

**B1 — humains (acceptation 1 an, j135, 4 seeds × tempéré/froid, neutre contre les trois).** Le
canal le plus direct : la physiologie lit `instant`, et l'hiver du froid gagne des coups de froid
(σ du jour ≈ 0,52 × demi-amplitude ≈ 5-6 °C).
- Tempéré : vivants 4/4 dans toutes les variantes ; morts et « transi » inchangés en ordre de grandeur
  (le tempéré ne gèle pas ou peu).
- Froid : part « transi » **en hausse** sur au moins 3/4 seeds (+2 à +15 points), morts du froid en
  hausse ou égales ; aucune extinction nouvelle. Réfuté si la part transie baisse sur 3/4.
- Débit : baisse ≤ 10 % (coût de l'anomalie, cache par fil). Au-delà : coût à traiter avant de garder.
- Plancher : une seed d'acceptation est un tirage ; ces chiffres jugent un **sens**, pas une taille.

**B2 — cerf (cap_nature forêt, boîte ×4, loups, j135, 20 ans, seeds 42, 7, 1337, 2024 ; lecture
`rep.py 10 20`), neutre contre milieu.** Ce que l'anomalie change au cerf : la NPP annuelle varie de
±3 % (seed 42, 331 ± 10 jours) à ±6 % (seed 7, 241 ± 15) d'une année à l'autre, et un printemps
tardif décale la pousse sous des naissances à date fixe. C'est petit devant le chaos du témoin (faim
des adultes 0,5 à 32 % d'une année à l'autre, densité ±14 % entre variantes neutres).
- Prédiction : densité, faim des adultes, écart des mères **dans le plancher** de REP (±14 %, ±1 à
  3,4 points, ±4 points) sur au moins 3/4 seeds. Réfuté si une grandeur sort du plancher dans le même
  sens sur 4/4 : alors l'anomalie compte pour le cerf et on cherche par où (printemps tardif ?).
- La corrélation, année par année, entre les jours de pousse de l'année au carré et la faim des
  adultes de l'hiver suivant : négative sur 3/4 seeds (moins de pousse, plus de faim). Non concluant
  à |r| < 0,45 (20 ans, erreur type ≈ 0,23).
- Les bouts (été-20, été-36) ne tournent au cerf que si le milieu sort du plancher (l'été ne pèse pas
  sur l'hiver du cerf) ; ils tournent aux humains (B1).

## 13. Pré-mortem (contradicteur, 2026-11-16, premier tour) et réponses

1. *Les bouts testés (l'été) ne touchent pas la grandeur ; 0,52 vient d'une station maritime.*
   **Accepté et fait** : quatre stations continentales au jour (GHCN, `../SOURCES.md`) donnent
   0,43-0,50 l'hiver et 0,24-0,34 l'été ; la proportion à la demi-amplitude tient sur le continent.
   Fourchette : hiver 0,43-0,52, été 0,24-0,36 ; bouts du banc **bas (0,43 ; 0,24)** et **haut
   (0,52 ; 0,36)** ; `main` passera au milieu (0,475 ; 0,30) avec le banc.
2. *La NPP passe aux jours doux d'hiver (production uniforme sur les jours de pousse).* **Accepté,
   mesuré sans simuler** (`scripts/ano/npp.py`, climat du modèle) : part de la NPP annuelle tombée
   hors de la saison moyenne, porte binaire contre pondération par degrés-jours (T − 5)⁺ :

   | lieu | binaire (bas ; haut) | degrés-jours (bas ; haut) |
   |---|---|---|
   | forêt seed 42 (16,5 °C, sans hiver) | 0 % ; 0 % | 0 % ; 0 % |
   | forêt seed 7 (9,3 °C) | 10,8 % ; 12,9 % | 3,0 % ; 4,5 % |
   | frais (4 °C, ℓ 0,6) | 10,2 % ; 13,6 % | 3,5 % ; 5,9 % |
   | froid (0 °C, ℓ 0,7) | 11,8 % ; 16,3 % | 5,2 % ; 8,8 % |

   Le défaut est **antérieur à ANO** (un jour à 5,1 °C produit autant qu'un jour de juin) ; ANO le
   rend visible en donnant de la pousse aux jours doux d'hiver. Question de mécanisme posée à
   l'utilisateur.
3. *La repousse des tuiles brouille B1 (cueillette d'hiver gagnée en même temps que le froid).*
   Accepté : même porte binaire (`ecology.rs`) ; dépend de la réponse au point 2.
4. *B2 presque irréfutable, mal placé.* Accepté : B2 se jugera sur le **fourrage sur pied d'hiver**
   (grandeur directe), seuil écrit d'après le calcul pur, et sur seed 7 et des seeds à saison courte.
5. *B1 sans ancrage.* Accepté : heures sous le seuil de froid au foyer froid, en fonction pure, avant B1.
6. *B0 et le rejeu de `fresh_stock`.* Vérifié : l'ancienne boucle finissait au jour `today + 360`, de
   même phase que `today`, la nouvelle à `today` : même suite de phases, même dernier jour de l'an.
   La conversion u32 → f64 → f32 d'un entier est exacte. B0 tranchera.
7. *Coût non mesuré à la source ; le neutre calcule `unit()`.* Accepté : débit comparé à `7ae9049`.
8. *Autres portes qui clignotent ; décision sur 2 seeds.* Le drapeau « hiver » ne sert qu'au renne
   (`migrates_in_winter`, lu une fois). 1337 et 2024 : à compléter.

## 14. Banc humain (B1) — ancrage et prédictions révisées (2026-11-16, avant lancement)

Décisions et faits depuis §12 : POU-1 (la pousse suit lumière et chaleur) est passé **avant** ANO
(`docs/domaines/flore/chantiers/POU.md`) ; les fourchettes de l'anomalie sont continentales (hiver
0,43-0,52, été 0,24-0,36 ; `main` au milieu 0,475 / 0,30, `23e1fb5`) ; le banc cerf de 20 ans n'est
pas lancé (effet prédit sous le plancher, POU.md) ; la date de mise bas devient le chantier MBA.

**Ancrage** (`examples/ano_froid.rs`, code `23e1fb5`, fonction pure, foyer de la scène, an 1 depuis
j135) — heures sous 0 °C sans → avec anomalie ; minimum ressenti sans → avec :

| scène | T moy | heures < 0 °C | minimum |
|---|---|---|---|
| tempéré 42 | 17,0 | 0 → 60 | 3,6 → −2,6 |
| tempéré 7 | 11,4 | 854 → 1 178 | −4,5 → −19,4 |
| tempéré 1337 | 16,5 | 0 → 66 | 4,3 → −3,0 |
| tempéré 2024 | 12,5 | 524 → 515 | −2,8 → −10,2 |
| froid 42 | 3,7 | 3 270 → 3 535 | −13,7 → −20,9 |
| froid 7 | 4,3 | 2 822 → 2 876 | −12,5 → −30,0 |
| froid 1337 | 4,0 | 3 397 → 2 992 | −11,1 → −26,1 |
| froid 2024 | 2,8 | 3 389 → 2 873 | −14,1 → −22,4 |

**Prédictions B1** (acceptation 1 an, j135, 4 seeds × 2 scènes, Pi). Comparaisons :
POU-1 seul = `pou1-neutre` contre `ano-neutre` ; ANO = `main`, `ano-bas`, `ano-haut` contre
`pou1-neutre`.
- **POU-1** : cueillette d'hiver plus maigre en tempéré sans hiver (42, 1337) : part « affamé » en
  hausse ou égale sur ces deux seeds ; vivants 8/8.
- **ANO, froid** : la part « transi » suit le signe des heures froides de la seed : en hausse sur
  42 et 7, en baisse sur 1337 et 2024, aux trois réglages. Réfuté si le signe s'inverse sur 2 seeds
  ou plus : alors « transi » ne lit pas le froid ressenti.
- **ANO, tempéré** : « transi » apparaît sur 7 (854 → 1 178 h) ; inchangé ailleurs à ±2 points.
- **Morts de froid** : en hausse ou égales sur la majorité des 8 runs (minimums plus bas partout) ;
  aucune extinction nouvelle. Les deux bouts doivent aller dans le même sens que le milieu.
- **Débit** : `main` ≥ 90 % de `pou1-neutre` (coût de l'anomalie ; le neutre la calcule aussi,
  comparé en plus à `avant-ano`).
- **B0** : `ano-neutre` = `avant-ano` au bit près (cap_nature 1 an, seed 42 ; acceptation hors débit). **Mesuré (Pi, 2026-11-16) : CSV cap_nature identique au bit près** (73 lignes, `cmp`).

## 15. Banc humain (B1) — mesuré (Pi, fini le 2026-11-16 vers 18 h 20, heure de Paris ; `out/pou1/acc_*.txt`)

Régime : `acceptation 1 135 42,7,1337,2024 2`, 4 seeds × tempéré / froid, 1 an depuis j135. Binaires :
`avant-ano` `7ae9049`, `ano-neutre` `5a375d7`, `pou1-neutre` `637297e`, `main` `23e1fb5` (hiver 0,475,
été 0,30), `ano-bas` `2f3bc53` (0,43 ; 0,24), `ano-haut` `3d19a8e` (0,52 ; 0,36).

**B0** : `ano-neutre` = `avant-ano` au bit près (toutes lignes hors temps de calcul). Coût de l'anomalie
calculée × 0 : temps total +6 % (2 087 s contre 1 961 s, tempéré 42 dernier fini).

**POU-1 seul** (`pou1-neutre` contre `ano-neutre`) : survie, morts, naissances **identiques** sur les
8 runs ; part « affamé » +3 points sur tempéré 42 (33 → 36 %) et 1337 (36 → 39 %), ±1 ailleurs.
**Prédiction tenue** (hausse sur les deux seeds sans hiver, vivants 8/8).

**ANO** (contre `pou1-neutre`) — survie de la scène froide (départ 60) :

| variante | froid 42 | froid 7 | froid 1337 | froid 2024 | tempéré (4 seeds) |
|---|---|---|---|---|---|
| pou1-neutre | 77 | 70 | 75 | 69 | 51, 48, 49, 49 |
| ano-bas | **0** | **0** | **0** | 48 | 52, 45, 49, 49 |
| main (milieu) | **0** | **0** | **0** | **0** | 52, 48, 49, 48 |
| ano-haut | **0** | **0** | **0** | **0** | 52, 45, 49, 51 |

- Causes (main, 8 runs réunis) : 237 morts de 15-39 ans dont **196 de froid**, 32 de violence (900
  coups en froid contre 128), 9 de maladie ; 4 morts de 40-59 ans, de froid. Témoin : 9 morts.
- « Transi » : 54-64 % → 64-71 % en froid sur **4/4** seeds ; il apparaît en tempéré 7 (59-65 %) et
  2024 (0-25 %).
- **Prédiction « transi suit le signe des heures sous 0 °C » réfutée** (hausse aussi sur 1337 et 2024,
  où les heures froides baissaient) : ce ne sont pas les heures froides qui tuent mais les **extrêmes**
  (minimum ressenti −22 à −30 °C contre −11 à −14 sans anomalie). Prédiction « aucune extinction
  nouvelle » **réfutée**, aux trois réglages.

**Lecture.** Le froid humain (`agent.rs:354`) accumule dès 0 °C ressenti (saturation en 12 h à −20 °C),
avec +4 °C en forêt, +8 °C à l'abri, la chaleur des huttes ; pas de vêtement. Réglé sous un climat sans
extrêmes (minimum −14 °C), il ne laisse pas survivre une semaine réelle à −25 °C, que les
chasseurs-cueilleurs réels traversent (vêtements, feu, abri). ANO ne crée pas ce défaut : elle le
**révèle**, comme la porte binaire de la pousse. Question posée à l'utilisateur.

## 16. Décision de l'utilisateur (2026-11-16) : ANO garée, le froid humain d'abord

`ANOMALY_SCALE` = 0 sur `main` (le code reste ; `Climate::with_anomaly_scale` allume l'anomalie dans
les tests) ; POU-1 reste actif ; `main` reproduit alors `pou1-neutre` au bit près. Chantier **FRD**
(le froid humain, `docs/domaines/humain/corps/chantiers/FRD.md`) avant de rallumer ANO, qui se
remesurera alors (acceptation, puis le cerf). Restent pour la reprise : la scène froide aux deux
bouts, la violence montée avec le froid (900 coups contre 128), le drapeau « hiver » du renne, la
repousse des tuiles (POU-1b).
Tests release après la mise à × 0 : 342 verts ; rouges connus `les_curieux…` et `la_chasse_nourrit…`
(ce dernier passait avec ANO allumée, `64aed2c` : non expliqué, un tirage de plus).
