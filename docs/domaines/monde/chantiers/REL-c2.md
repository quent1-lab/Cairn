# REL-c2 — le spectre du relief fin réajusté avec les plateaux et le massif

Ouvert le 2026-12-19 (demande de l'utilisateur : « Lance REL-c2 »). Au registre depuis la clôture de REL-c
(`REL-c.md`, contre-lecture point 7) ; reçu de PLT (`PLT.md`, « Verdict », « Clôture ») le double comptage à
l'intérieur des terres.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : clos le 2026-12-19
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
- **Dernier point de cap** : 75738e1b (2026-12-19, troisième point de cap : clore)
- **Dérogations** : 2026-12-19, premier point de cap (garde-fou : 4 prédictions réfutées au témoin ; le massif, pas
  le plateau, dépasse la Terre à 10-30 km) : **continuer**, mesurer la variante réajustée sur 4 seeds ; échéance 21/12
  et profondeur 1 inchangées ; une baisse des hauteurs au-delà de 15 % au p90 revient à l'utilisateur sur les cartes
  (décision de l'utilisateur).
  2026-12-19, second point de cap (garde-fou : 5 prédictions réfutées de l'étape 1 ; le spectre réajusté rend le
  variogramme mais raidit les plaines) : **étape 2, la dispersion** : le spectre en service gardé (le réajustement
  n'est pas mis en service), σ des zones de rugosité mesuré plus grand ; échéance 21/12 inchangée (décision de
  l'utilisateur).
  2026-12-19, troisième point de cap (garde-fou : 5 prédictions réfutées de l'étape 2 ; monter σ baisse la rugosité
  partout sans la disperser) : **clore, verdict écrit**, relief en service inchangé ; au registre, un bruit des zones à
  queue vraie et E[A²] normalisé, avec le plancher mesuré (décision de l'utilisateur).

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

### Étape 1 mesurée (2026-12-19)

Binaire `out/relc2/globe_taches_e0b` (code `f4dec5c4`), variante par l'environnement (`out/relc2/e1.sh`, 537 s) ;
sorties `out/relc2/e1/` ; témoin : PLT en service (`out/plt/service/`, même code du générateur).

| | Terre | témoin (en service) | variante réajustée |
|---|---|---|---|
| γ mis en commun 278 m / 928 m / 3 km | 33 / 77 / 147 | 30 / 73 / 157 | 34 / 71 / 127 |
| γ mis en commun 10 km / 30 km | 236 / 350 | 314 / 482 | 245 / 379 |
| γ 93 m (contrôle) | 13,1 | 12,3 | 14,6 |
| plaines < 300 m, 900 m | 0,58° | 1,02-1,07° | 1,06-1,09° |
| plaines où m_P = 1, 900 m | | 0,91-0,96° | 1,01-1,04° |
| plaines de la rampe, 900 m | | 1,14-1,18° | 1,12-1,15° |
| collines 300-1 000 m, 900 m | 1,07° | 2,29-2,63° | 2,20-2,59° |
| montagnes > 1 000 m, 900 m | 3,45° | 6,32-9,79° | 2,38-7,40° |
| toutes terres, 900 m / 90 m | 1,11° / 2,19° | 1,60-1,87° / 2,18-2,70° | 1,50-1,75° / 2,30-2,91° |
| plaines, 90 m | | 1,34-1,44° | 1,58-1,70° |
| altitude p50 / p90 / p99 (m) | 455 / 1 610 / 4 820 | 286-387 / 746-1 102 / 1 518-2 261 | 253-341 / 627-951 / 1 270-1 619 |
| corrélation de rang | 0,58 | 0,61-0,70 | 0,57-0,65 |
| forêt, part des terres | | 29,6 / 56,6 / 58,7 / 46,3 % | 29,1 / 56,5 / 58,2 / 46,0 % |

Plaines intérieures décomposées (m_P = 1) : T_r seul 0,60-0,70° → **0,70-0,81°**, T_q 0,27-0,33° → 0,21-0,25°, T_P
inchangé. Les plaines < 300 m comptent 10-17 % de points de plus (des terres rugueuses, dont le massif a baissé,
passent sous 300 m).

**Prédictions** : γ à ± 12 % du γ prédit **tenue** (à 4 % près à chaque lag mis en commun) ; plaines **réfutée**
(plus raides, intérieur + 0,08 à + 0,10°) ; collines **réfutée** (à peine moins) ; montagnes **réfutée** (− 24 à
− 62 %, hors de − 25 à − 40 % sur 2 seeds) ; 90 m **réfutée** (plus raide) ; hypsométrie **tenue** (p50 − 12 à − 14 %,
p90 − 14 à − 17 %, p99 − 19 à − 28 %) ; corrélation de rang **tenue** (0,57-0,65, sous le témoin) ; forêt **réfutée**
(− 0,1 à − 0,5 point, moins que prévu) ; dispersion de la rugosité non mesurée.

**Lecture** :
- **Le réajustement rend la Terre à l'entrée (le variogramme mis en commun) et l'éloigne hors de l'entrée** : plaines
  et pente à 90 m plus raides, hauteurs plus basses ; seules la corrélation de rang et les montagnes vont vers la
  Terre. Le seuil (γ à ± 15 % sur 3 seeds et plaines en baisse) n'est pas atteint.
- **Le variogramme mis en commun ne dit rien des plaines** : il est tenu par les terres rugueuses (REL-a2 l'avait vu).
  En baissant les grandes octaves, l'ajustement remonte celles de 1 à 2 km pour garder γ à 928 m et 3 km, et ce sont
  elles qui font la pente à 900 m ; partout, donc dans les plaines.
- **Ce qui fait la pente des plaines est la distribution de la rugosité**, pas le spectre : la Terre a des plaines bien
  plus lisses et des montagnes bien plus rugueuses à variogramme moyen égal (dispersion p90 / p10 24-28 entre cellules,
  le globe 13,3). C'est σ des zones (REL-b, 1,16, tiré sans plateau ni massif), l'autre entrée du critère de fin.

## Étape 2 : la dispersion de la rugosité (prédictions, 2026-12-19)

**Lire** : A = exp(σ n / écart type − σ²) (REL-b) ; σ = 1,16 a été tiré de la Terre (p90 / p10 = 28 entre cellules de
1°, σ = 1,30) moins le masque de la continentalité (0,59), avant le plateau et le massif. Mesuré sur le globe en
service : p90 / p10 = 13,3 (seed 42, test), soit un σ total de 1,01 seulement : le plancher de pente des plateaux et
le bruit borné (aplatissement 2,7) resserrent la distribution. **Forme** : σ seul change (`RELC2_SIGMA`), spectre et q
en service ; deux bouts, **σ = 1,45 et 1,75**, contre le témoin 1,16. Choix non sourcé : aucun ; la valeur à retenir
est celle qui rend la dispersion de la Terre (24-28), une statistique du terrain (comme REL-b), et ce qui valide est
hors d'elle (pentes par classe, hypsométrie, corrélation de rang, forêt). La correction de E[A²] (< 1, bruit borné)
n'est pas faite ici (un changement à la fois) : elle baisse γ quand σ monte.

Instrument : `globe_taches rang` élargi (10 × 10 points par fenêtre de 5,3 km, toutes les fenêtres, 4 seeds) rend
aussi p90 / p10 de γ à 928 m entre fenêtres (la statistique du test, sur tout le globe).

**Prédictions** (« fausse si ») :
- dispersion p90 / p10 : témoin 11-15 ; σ 1,45 : 16-22 ; σ 1,75 : 22-32 (fausse si elle ne monte pas de 25 % de 1,16
  à 1,45) ;
- plaines < 300 m à 900 m : témoin 1,02-1,07° ; 1,45 : 0,85-0,98° ; 1,75 : 0,70-0,90° ; plaines où m_P = 1 : 0,91-0,96°
  → 0,70-0,85° → 0,55-0,75° (fausse si l'intérieur ne baisse pas de 0,08° à 1,75) ;
- montagnes plus raides, collines à ± 15 % ;
- hypsométrie : p50 − 5 à − 15 % (1,45), − 10 à − 25 % (1,75) (le massif médian suit e^(−σ²)) ; p99 à ± 15 % ;
- γ mis en commun à 3 km : − 5 à − 20 % (E[A²] baisse) ;
- corrélation de rang 0,65-0,80 (monte : le massif, qui suit A, fait plus de l'altitude) ;
- forêt ± 2 points.

**Seuil de décision** : le σ qui met la dispersion dans 24-28 va aux cartes si les plaines intérieures baissent et si
l'altitude médiane perd moins de 15 % ; sinon la question revient à l'utilisateur (les hauteurs priment, REL-c).

### Étape 2 mesurée (2026-12-19)

Binaire `out/relc2/globe_taches_e2` (code `87988592`), `out/relc2/e2.sh` (1 562 s) ; sorties `out/relc2/e2/s{1.16,1.45,
1.75}/` ; témoin des pentes et de l'hypsométrie : PLT en service (`out/plt/service/`).

| | Terre | σ = 1,16 (en service) | σ = 1,45 | σ = 1,75 |
|---|---|---|---|---|
| dispersion p90 / p10 (γ 928 m, fenêtres de 5,3 km) | 24-28 | 10,4-12,5 | 11,2-13,7 | 10,5-13,6 |
| γ 928 m entre fenêtres, p10 / p90 (m) | | 7,5-8,5 / 78-106 | 5,6-5,8 / 62-80 | 4,2-4,6 / 48-58 |
| γ mis en commun 928 m / 3 km / 10 km | 77 / 147 / 236 | 73 / 157 / 314 | 63 / 141 / 295 | 51 / 121 / 263 |
| plaines < 300 m, 900 m | 0,58° | 1,02-1,07° | 0,80-0,89° | 0,65-0,76° |
| plaines où m_P = 1 | | 0,91-0,96° | 0,71-0,75° | 0,58-0,62° |
| collines / montagnes, 900 m | 1,07° / 3,45° | 2,29-2,63° / 3,42-9,79° | 1,76-2,00° / 2,18-8,85° | 1,40-1,53° / 1,49-5,08° |
| toutes terres, 900 m / 90 m | 1,11° / 2,19° | 1,60-1,87° / 2,18-2,70° | 1,22-1,32° / 1,50-1,69° | 0,98-1,01° / 1,12-1,17° |
| altitude p50 / p99 (m) | 455 / 4 820 | 286-387 / 1 518-2 261 | 249-335 / 1 363-1 973 | 221-295 / 1 243-1 564 |
| corrélation de rang | 0,58 | 0,61-0,70 | 0,56-0,66 | 0,52-0,62 |
| forêt, part des terres | | 29,6 / 56,6 / 58,7 / 46,3 % | 28,6 / 54,9 / 56,8 / 45,4 % | 27,9 / 53,8 / 55,7 / 44,9 % |

**Prédictions** : dispersion **réfutée** (elle ne bouge pas : 10-14 aux trois σ) ; plaines **tenue** (intérieur 0,71-0,75°
puis 0,58-0,62°) ; montagnes plus raides **réfutée** (elles baissent) ; hypsométrie : p50 **tenue**, p99 **réfutée** à
1,75 (− 25 à − 31 %) ; γ à 3 km **tenue** à 1,45 (− 10 %), **réfutée** à 1,75 (− 23 %) ; corrélation de rang **réfutée**
(elle baisse) ; forêt **tenue** (− 0,7 à − 2,9 points).

**Lecture** :
- **Monter σ ne disperse pas la rugosité, il la baisse partout.** Le p10 et le p90 des fenêtres baissent ensemble :
  en bas, un **plancher** (γ ≈ 4-8 m à 928 m dans les fenêtres lisses, la pente du plateau et de la continentalité,
  qui ne suivent pas A) ; en haut, le terme − σ² de A n'est pas rendu par la queue du bruit, borné (aplatissement 2,7) :
  E[A²] baisse (γ mis en commun − 14 à − 30 % à 928 m). σ agit comme une amplitude globale.
- Les plaines rejoignent la Terre à σ = 1,75 (intérieur 0,58-0,62° contre 0,58°) mais **en même temps que tout le
  reste devient trop lisse** (toutes terres 0,98-1,01°, 90 m 1,12-1,17° contre 2,19°) : ce n'est pas la distribution de
  la Terre, c'est la même distribution plus basse.
- ~~Ce qui borne la dispersion est donc le plancher (le plateau) et la queue du bruit.~~ Corrigé par la contre-lecture
  (point 1, ci-dessous) : la queue bornée explique la baisse du niveau (E[A²]), pas une dispersion inchangée ; **ce qui
  fait la dispersion des fenêtres n'est pas identifié** ; les chiffres désignent un terme qui ne suit pas A (B, le
  plateau, ou la rampe côtière), non mesuré.

## Ce que j'ai pu manquer

- **Le plancher n'est pas mesuré, il est déduit** : γ ≈ 4-8 m à 928 m dans les fenêtres lisses est attribué au
  plateau et à la continentalité parce qu'il ne suit pas σ ; une mesure du γ de B seul dans les mêmes fenêtres
  trancherait (autre explication que les chiffres n'excluent pas : la rampe du massif m_R, ou a', qui ne suivent pas
  A non plus).
- **La statistique de dispersion n'est pas celle de la Terre** : γ à 928 m dans 5,3 km (≈ 100 paires) contre γ à
  9,3 km dans des cellules de 111 km sur ETOPO (mise à l'échelle de REL-b) ; le bruit d'estimation d'une petite
  fenêtre élargit la distribution, celui de la Terre aussi, pas du même montant.
- **Les deux réglages n'ont pas été combinés** (spectre réajusté et σ) : un changement à la fois ; l'étape 1 ajustait
  sur σ = 1,16.
- **Le régime** : 4 seeds au rayon de Cairn ; la seed 42 est écrêtée à 4 000 m sur une part qui tient un tiers de son
  γ² (les autres non) ; aucune carte n'a été regardée (aucune variante n'allait en service).

## Débat (2026-12-19, contre-lecture)

Contradicteur (Opus), sur ce fichier, le code et `out/relc2/`. Réponses :
1. **La queue bornée du bruit ne peut pas expliquer une dispersion inchangée** (p90 / p10 ne voit pas un facteur
   global ; A devrait passer de p90 / p10 ≈ 19 à ≈ 88 de σ = 1,16 à 1,75). **Retenu, relu par moitiés**
   (`e2/s*/rang.csv`) : p50 / p10 = 2,9-3,2 et p90 / p50 = 3,3-3,9 à σ = 1,16 ; 2,8-3,2 et 3,6-4,3 à σ = 1,75 : les deux
   moitiés ne bougent pas, et la médiane baisse de 2 fois quand celui de A baisse de 5,6 (e^(−(1,75² − 1,16²))) : la
   distribution des fenêtres est tenue par un terme qui ne suit pas A, sur toute sa largeur, pas seulement au p10. Le
   verdict est corrigé (« non identifié ») ; la mesure par terme dans les fenêtres au registre.
2. **Le plancher a d'autres suspects** : les fenêtres côtières (gardées à moitié de terre ; sur la rampe de 2 km, le
   relief fin est × k), a' qui croît vers l'intérieur. **Retenu comme hypothèse** : au registre avec la mesure par
   terme [T_k, T_P, T_q, T_r] et la part de fenêtres à moins de 2 km de la côte.
3. **« Le massif, pas le plateau » sur un mauvais critère** (un terme seul sous la Terre n'est pas innocenté : B prend
   38-52 % du γ² de la Terre à 10 km, 40-63 % à 30 km ; la base réajustée fait encore 369 m à 30 km, P n'était pas dans
   l'espace ajusté ; le verdict sur la coupure à 4 octaves n'est pas rendu). **Retenu** : la lecture de l'étape 0 se
   lit « le massif est le plus gros terme à 10-30 km ; B en porte 40-60 % » ; la coupure des plateaux reste un choix
   de Claude non tranché ; P (amplitude, coupure) dans l'espace ajusté au registre. La tension (l'étape 0 accuse ce qui
   suit A, l'étape 2 voulait disperser A) est juste : l'excès du massif vient de la variance de A autant que de q.
4. **L'ajustement pèse la seed 42** (la plus de paires, la plus écrêtée). **Retenu, mesuré**
   (`out/relc2/e1_ponderations.txt`) : poids égal par seed, q = 0,236 et amplitudes à 7 % près ; sans la seed 42,
   q = 0,271 (+ 21 %) et les octaves de 37 km à 2 km + 18 à + 24 % : l'étape 1 dépend du tirage à 20 % près, le sens
   (grandes octaves ÷ 2,5-3, q en baisse, base à 367-369 m à 30 km) tient.
5. **La dispersion n'est pas comparée dans la même géométrie** (Terre : lag / fenêtre ≈ 1 / 12 ; globe ≈ 1 / 5,7 ; la
   corrélation de rang aussi). **Retenu comme limite** ; la même statistique sur Copernicus (γ à 928 m dans 5,3 km)
   au registre.
6. **L'écrêtage à 4 000 m est une porte tout ou rien sous le p99 de la Terre** (4 820 m), qui coupe un tiers du γ² de la
   seed 42. **Retenu** : au registre (voisin).
Le chantier a servi en partie : l'instrument (additif à 8 % hors écrêtage) et la réfutation « le spectre ne fait pas
les plaines » sont acquis ; ni les plaines ni γ à 10-30 km ne sont corrigés.

## Clôture (2026-12-19)

- **Aucun code du générateur** ; le relief en service est celui de PLT (`5b9cbdaa`). Livré : instruments
  `globe_taches spectre` (la contribution de chaque terme au variogramme des terres, γ² non écrêté, niveau de base) et
  `globe_taches rang` (corrélation de rang altitude-rugosité, dispersion de la rugosité entre fenêtres de 5,3 km) ;
  `RELC2_AMPS`, `RELC2_Q`, `RELC2_SIGMA` dans `examples/commun/forme.rs` ; `scripts/relc2/spectre.py` (l'ajustement
  du relief fin avec plateau et massif, q lié à r_S, pondération par seed).
- **Acquis** (4 seeds) : au globe en service, le massif q Q est le plus gros terme du variogramme à 10-30 km (203-316 m
  à 10 km, 315-494 m à 30 km), B (plateau, continentalité) en porte 40-60 % du γ² de la Terre ; additivité à 8 % près
  hors écrêtage, l'écrêtage à 4 000 m retire un tiers du γ² de la seed 42 ; corrélation de rang 0,61-0,70 (Terre 0,58),
  dispersion 10,4-12,5 (Terre 24-28).
- **Réfuté et appris** : le spectre réajusté avec plateau et massif rend le variogramme de la Terre (10 km 245 m,
  30 km 379 m contre 236 et 350) mais raidit les plaines (intérieur 1,01-1,04° contre 0,91-0,96°) et baisse les
  hauteurs (p90 − 14 à − 17 %) : le variogramme mis en commun ne dit rien des plaines ; monter σ baisse la rugosité
  partout sans la disperser (σ = 1,75 : plaines intérieures 0,58-0,62°, mais 90 m 1,1° contre 2,2°) ; ce qui fait la
  dispersion des fenêtres ne suit pas A et n'est pas identifié.
- **Au registre** (`REL-c3`) : mesurer par terme la rugosité des fenêtres (p10, p50, p90) et la part côtière, avant
  tout changement de forme ; E[A²] normalisé sur le bruit réel, à part ; P (amplitude, coupure) dans l'espace ajusté ;
  la dispersion de Copernicus dans la géométrie du globe ; l'écrêtage à 4 000 m.
