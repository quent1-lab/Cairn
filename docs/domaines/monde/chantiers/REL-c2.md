# REL-c2 — le spectre du relief fin réajusté avec les plateaux et le massif

Ouvert le 2026-12-19 (demande de l'utilisateur : « Lance REL-c2 »). Au registre depuis la clôture de REL-c
(`REL-c.md`, contre-lecture point 7) ; reçu de PLT (`PLT.md`, « Verdict », « Clôture ») le double comptage à
l'intérieur des terres.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : ouvert
- **Sert** : J2 (le globe), critère des formes de relief réelles ; le reste de l'excès de pente des plaines
  intérieures (0,91-0,96° là où m_P = 1, Terre 0,58°) et de γ à 10-30 km (+ 22 à + 52 %).
- **Ouvert le** : 2026-12-19
- **Échéance** : 2026-12-21
- **Critère de fin** : la contribution de chaque terme (base : continentalité ramenée et plateau ; massif ; chaque
  octave du relief fin) au variogramme des terres mesurée sur 4 seeds, l'additivité vérifiée ; les amplitudes du relief
  fin et le niveau de base q réajustés par le calcul sur le γ(L) de la Terre (E[A²] compris, mesuré) ; la variante
  mesurée sur 4 seeds hors de l'ajustement (pentes par classe à 900 et 90 m, hypsométrie, corrélation de rang
  altitude-rugosité, forêt, γ entre fenêtres) ; verdict écrit sur la coupure des plateaux (4 octaves) ; mise en service
  décidée par l'utilisateur sur les cartes des 4 seeds (alors : plan au bit près, test qui fige le prix, rouge vu).
- **Chaîne** : J2 → J2-b → REL-c2
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : 2744f1a7 (2026-12-19, premier point de cap : continuer)
- **Dérogations** : 2026-12-19, premier point de cap (garde-fou : 4 prédictions réfutées au témoin ; le massif, pas
  le plateau, dépasse la Terre à 10-30 km) : **continuer**, mesurer la variante réajustée sur 4 seeds ; échéance 21/12
  et profondeur 1 inchangées ; une baisse des hauteurs au-delà de 15 % au p90 revient à l'utilisateur sur les cartes
  (décision de l'utilisateur).

## Lire (code à `34006092`)

Sur terre, e = B + q Q + w r_S (`altitude.rs`, `elevation_vertical`), avec :
- B = k (c + a' A r_L) + m_P P : la continentalité et les deux grandes octaves ramenées (k = 0,048), le plateau ;
- Q = m_R a' A : le massif par unité de niveau de base (q = 0,366, − quantile 0,1 % de r_S sur les terres) ;
- w = a' A (m_R + k (1 − m_R)) : le poids du relief fin ; r_S = Σ_{k=2..11} a_k o_k / norme (octaves de 37 km à 73 m).

Les amplitudes a_k (`GLOBE_RELIEF_AMPLITUDES`) ont été ajustées à REL-a2 pour que **le relief seul, sans plateau ni
massif et avec A ≡ 1**, rende le variogramme de la Terre (Copernicus, 93 m à 31 km). Depuis, trois termes s'y sont
ajoutés sans réajustement : les zones A (REL-b, E[A²] = 0,69-0,91 et non 1), le massif q Q (REL-c) et le plateau P
(REL-c, PLT). **L'écart** : γ à 3 / 10 / 30 km = 137-176 / 288-343 / 443-532 m contre 147 / 236 / 350 (Terre) ; les
plaines intérieures à 0,91-0,96° (Terre 0,58°), où le relief fin seul donne déjà 0,60-0,70°. Référence : la Terre
(variogramme des terres, `out/rel/rugosite_terre.txt` ; pentes, REL ; hypsométrie, REL-c). **Classement** : modèle,
double comptage par construction (porte B : la variance du relief de la Terre à chaque échelle est comptée une fois
dans r_S, une seconde fois dans P et q Q) ; amont du climat (pluie de relief, températures).

**Méthode** : celle de REL-a2, élargie. Le modèle additif γ²(L) ≈ G_B + 2 q G_BQ + q² G_Q + Σ a_k² G_k, chaque G
mesuré sur les paires de terre du globe en service ; q n'est pas libre : il suit l'écart type de r_S (q = z × sd(r_S),
z mesuré). Les amplitudes a_2..a_11 et donc q sont tirées du γ(L) de la Terre (278 m à 31 km ; 93 m en contrôle) ;
l'entrée est une statistique du terrain, pas un comportement simulé ; ce qui valide est hors de l'ajustement (pentes,
hypsométrie, corrélation de rang, forêt).

## Étape 0 : le témoin décomposé (instrument seul)

`globe_taches spectre` (réseau de 2 km et lags de `rugosite`, paires de terre) : par lag, γ² mesuré, G_B, G_BQ, G_Q,
G_k (k = 2..11, octave à amplitude unité, avec son poids w) ; par seed, V_k = moyenne de (o_k / norme)² sur les terres,
le quantile 0,1 % de r_S et sd(r_S) ; second compteur : B + q Q + w r_S contre l'altitude non écrêtée.

**Prédictions** (écrites avant ; « fausse si » entre parenthèses) :
- second compteur au bit près (fausse si un écart > 10⁻¹²) ; γ mesuré = celui de PLT en service à 1 % près (fausse
  sinon : ce n'est pas le même réseau) ;
- modèle additif à ± 8 % du γ² mesuré à chaque lag (fausse si > 15 % : les termes ne sont pas indépendants) ;
- q : quantile 0,1 % de r_S 0,36-0,37 ; z = q / sd(r_S) 2,9-3,3 (gaussien 3,09) ;
- la base (B et q Q, sans r_S) seule : 330-480 m à 30 km (au-dessus de la Terre, 350, sur 2 seeds au moins), 150-260 m
  à 10 km, 50-110 m à 3 km ; r_S porte plus de 60 % de γ² à 3 km et moins (fausse si la base dépasse la Terre à
  10 km sur 2 seeds : le réajustement de r_S ne suffirait pas, il faudrait toucher P ou A).

- la corrélation de rang altitude-rugosité (`globe_taches rang` : fenêtres de 5,3 km, γ à 928 m, ramené comme REL-b ;
  Terre 0,58 en cellules de 1°, γ à 9,3 km), au témoin : 0,3-0,6 (le massif q Q suit A ; le plateau, indépendant de A,
  dilue ; fausse si < 0,2).

**Seuil de décision** : si la base dépasse la Terre à 30 km seulement, le réajustement éteint les octaves de 37 et
18 km et la suite est l'étape 1 ; si elle la dépasse aussi à 10 km, la coupure des plateaux revient en tête (P3 au
lieu de P4, mesuré avant tout réajustement).

## Étape 0 mesurée (2026-12-19)

Code `34006092` plus l'instrument (`globe_taches spectre`, `rang`) ; `out/relc2/e0_spectre.csv`, `e0_rang.csv`
(57 s et 34 s, 4 seeds). γ en m, par seed 42 / 7 / 1337 / 2024 :

| lag | Terre | γ mesuré (écrêté à 4 000 m) | γ non écrêté | modèle additif | B seul | massif q Q (q = 0,366) | relief fin r_S |
|---|---|---|---|---|---|---|---|
| 928 m | 77 | 86 / 65 / 70 / 62 | 100 / 66 / 75 / 67 | 102 / 66 / 73 / 65 | 16-19 | 28-41 | 56-92 |
| 3 km | 147 | 177 / 143 / 152 / 138 | 208 / 145 / 165 / 149 | 216 / 146 / 159 / 145 | 53-62 | 83-127 | 102-164 |
| 10 km | 236 | 343 / 293 / 306 / 288 | 398 / 297 / 332 / 312 | 417 / 303 / 323 / 299 | 146-171 | 203-316 | 135-217 |
| 30 km | 350 | 532 / 442 / 459 / 442 | 595 / 446 / 480 / 470 | 615 / 458 / 485 / 453 | 222-277 | 315-494 | 151-235 |

Second compteur : B + q Q + w r_S = somme des termes à 2 × 10⁻¹⁶ près ; γ mesuré = PLT en service au dixième.
Niveau de base : quantile 0,1 % de r_S 0,364-0,366, sd(r_S) 0,1251-0,1256, z = 2,91. Corrélation de rang
altitude-rugosité : **0,70 / 0,68 / 0,65 / 0,61** (Terre 0,58).

**Prédictions** : second compteur **tenu** ; additivité **réfutée sur la seed 42** pour le γ mesuré (+ 33 à + 48 %),
**tenue** pour l'altitude non écrêtée (0-8 % sur les 4 seeds) : l'écart vient de l'écrêtage à 4 000 m (la seed 42 a
le plus de montagnes ; le γ² est tenu par la queue de A) ; q (0,364-0,366) **tenu**, z (2,91) **tenu** ; base sans r_S
**réfutée** : 30 km 380-580 m (B et massif) et **10 km 250-355 m, au-dessus de la Terre sur les 4 seeds** ; part de r_S à
3 km 50-58 % (**réfutée**, sous 60 %) ; corrélation de rang **réfutée** (au-dessus de 0,6 sur 3 seeds).

**Lecture** :
- **Le terme qui dépasse n'est pas le plateau mais le massif** : q Q = a' A q × 4 000 m varie avec A (log-normale,
  σ = 1,16, ≈ 28 km), de 0 à plus de 2 000 m d'une zone à l'autre ; à 30 km il dépasse seul la Terre sur 2 seeds
  (494 et 383 m contre 350). Le plateau (dans B, 146-171 m à 10 km) reste sous la Terre.
- Mais q n'est pas libre : il suit l'écart type de r_S (z = 2,91). Le seuil de décision s'appliquait à la base à q
  fixe ; **réajusté, q suit r_S** et la base à q réajusté passe sous la Terre à 10 km (227 contre 236 m, ci-dessous) :
  le réajustement de r_S suffit à 10 km, pas à 30 km ; la coupure des plateaux n'est pas en cause (B seul est sous la
  Terre partout). On passe à l'étape 1.

## Étape 1 : le spectre réajusté (2026-12-19)

`scripts/relc2/spectre.py out/relc2/e0_spectre.csv` (λ = 0,3 ; `out/relc2/e1_ajustement.txt`) : amplitudes de 37 km à
73 m **0,123 / 0,176 / 0,243 / 0,293 / 0,265 / 0,174 / 0,0945 / 0,0486 / 0,0247 / 0,0125** (en service 0,408 / 0,432 /
0,455 / 0,392 / 0,261 / 0,147 / 0,0765 / 0,0391 / 0,0199 / 0,0101) et **q = 0,224** (0,366). Les grandes octaves du
relief fin baissent de 2 à 3 fois, celles de 2 km et moins montent de 1 à 25 %. γ prédit par le modèle additif (non
écrêté, mis en commun) contre la Terre : 278 m 34,6 / 33,2 ; 928 m 73,5 / 77,3 ; 3 km 131 / 147 ; 10 km 253 / 236 ;
30 km 388 / 350 (la base seule y fait 369) ; 93 m (contrôle) 15,1 / 13,1. Avec λ = 0,1 et 1 : q 0,219-0,232, les
octaves de 37 et 18 km 0,07-0,23, celles de 5-2 km à 10 % près ; λ change surtout les octaves fines (contrôle de 93 m).

**Prédictions** pour la variante (λ = 0,3, `RELC2_AMPS`, `RELC2_Q` par l'environnement ; « fausse si ») :
- γ mesuré à ± 12 % du γ prédit à chaque lag mis en commun (fausse si > 20 %) ; écrêtage moindre (q plus bas) ;
- pentes médianes à 900 m : plaines 0,85-1,0° (1,02-1,07°), plaines où m_P = 1 0,70-0,85° (0,91-0,96°), collines
  1,7-2,2° (2,29-2,63°), montagnes − 25 à − 40 %, toutes terres 1,3-1,6° (1,60-1,87°) ; à 90 m 2,1-2,7° (2,18-2,70°)
  (fausse si les plaines où m_P = 1 ne baissent pas de 0,08° au moins) ;
- **hypsométrie en baisse** (le massif × 0,61) : p50 − 5 à − 20 %, p90 − 15 à − 35 %, p99 − 20 à − 40 % (fausse si
  p90 baisse de moins de 10 %) ;
- corrélation de rang 0,45-0,65 (sous le témoin sur chaque seed) ;
- dispersion de la rugosité p90 / p10 (test, 13,3, seuil 10) : 11-15 (fausse si < 10) ;
- forêt − 0,5 à − 3 points (moins de pluie de relief).

**Seuil de décision** : la variante va aux cartes si γ tient la Terre à ± 15 % de 278 m à 10 km sur 3 seeds au moins
et si les plaines intérieures baissent ; une baisse de l'hypsométrie au-delà de 15 % au p90 est un prix contre la
décision « les hauteurs priment » (REL-c) : elle se pose à l'utilisateur sur les cartes.
