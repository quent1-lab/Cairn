# Résultats — Flore — végétation et ce qui se mange

Ce qui est acquis, mesuré : tableau témoin/variante, **régime affiché** (scènes, seeds,
saison, horizon), verdict. Et les acquis négatifs : hypothèses réfutées, corrections
annulées — à ne pas retenter sans raison nouvelle.

## POU-1 — la pousse du jour suit la lumière et la chaleur (clos le 2026-11-16)

Fichier : `chantiers/POU.md`. Commits : `4459def` (code), sur `main` avec `23e1fb5` et suivants.
Sources : `SOURCES.md`.

**Acquis**
- **Courbes réelles contre le modèle** (calcul `scripts/ano/lum.py`, Irlande 52° N, températures
  mensuelles approchées non sourcées ; pousse relative à mai) : la chaleur seule (ModVege) fait pousser
  l'hiver **3 à 6 fois trop** (déc.-janv. 0,25-0,33 contre 0,04-0,1 réel) ; lumière × chaleur retombe
  dessus (0,05 ; févr. 0,10 contre 0,11 ; mars 0,27 contre 0,22 ; avr. 0,60 contre 0,55).
- **Test rouge puis vert** : `climate::un_hiver_doux_pousse_peu` (carré forêt 42, pousse déc.-févr. /
  mai-juil. < 0,2) : porte binaire **0,651, rouge** ; nouveau, vert. Deux compteurs
  (`gathering::les_poids_de_pousse_attendus_sont_ceux_qu_on_compte`, 40 ans) : attendus 190,0 / 208,8 /
  120,6 / 267,9 contre comptés 191,4 / 207,3 / 121,0 / 267,5 ; NPP en moyenne : 0,998 et 0,994.
- **Banc humain** (acceptation 1 an, j135, 4 seeds × tempéré / froid, Pi ; `pou1-neutre` `637297e`
  contre `ano-neutre` `5a375d7`, ANO × 0 dans les deux ; régime détaillé dans `../monde/RESULTATS.md`) :
  survie, morts et naissances **identiques sur 8 runs** ; part « affamé » **+3 points** sur tempéré 42
  (33 → 36 %) et 1337 (36 → 39 %), ±1 ailleurs. **Prédiction tenue** (hausse sur les deux foyers sans
  hiver, vivants 8/8).
- **Effet prédit sur le cerf** (calcul pur, `scripts/ano/pou_broute.py`, stock jour par jour, persistance
  τ, demande fixe) : fourrage sur pied d'hiver, carré forêt 42 (sans hiver) −25 % (τ 150 j), **−13 %**
  (τ 300 j, modèle), −9 % (τ 450 j) ; forêt 7 (à hiver) −9 %, **−4 %**, −3 %. Sous le plancher de REP
  (densité ±14 %) : **le banc cerf de 20 ans n'est pas lancé** ; il ne trancherait pas l'effet sur la
  densité. POU-1 se justifie par le mécanisme (règle 11-B3).

**Mesuré à côté** : sur la seed 7, la pousse des 30 jours qui suivent le reverdissement moyen (jour 65)
passe de 13,0 % à 4,8 % de la NPP (`scripts/ano/pou_broute.py`) : la mise bas tombe dans un creux de
pousse, défaut antérieur masqué par la porte binaire ; voir MBA (`../faune/chantiers/MBA.md`).

**Limites** : forme d'une herbe tempérée (tropiques et steppes chaudes : répartition dans l'année à
sourcer avec PLU ; l'été réel baisse après mai, hors de portée) ; fourrage de forêt (rameaux) à dormance
réglée par le jour ; persistance du fourrage (300 j ; depuis HER, 180 / 600 j) non sourcée en forêt, elle décide de la taille de
l'effet ; **POU-1b laissé** : la repousse des tuiles (`ecology`) reste « tout ou rien » ; seuil gardé à
5 °C (décision de l'utilisateur) ; les bouts de fourchette ne jouent pas (la température d'annulation de
35-40 °C ne compte pas en forêt tempérée) : le banc tourne sur une seule valeur.

## HER — la persistance du fourrage sur pied à deux vitesses (clos le 2026-11-26)

Fichier : `chantiers/HER.md` (décisions : `docs/CADRAGE.md` §35). Commits : `7e3e2d8` (la même loi aux valeurs
d'avant, 300 / 300 : T0 identique 9 sur 9), `3664f84` (code : 180 j au-dessus de 5 °C, 600 j en dessous), `0fba88d`
(docs). **Ouvert malgré la porte B** (dérogation à la règle 11, décision de l'utilisateur) : la porte lue ne passait pas
(entrées de seconde main, signe qui change d'un bout à l'autre de la fourchette, 300 non hors fourchette).

**Régime** : le champ seul (`extinctions_champ`), sans humains ni prédateurs au champ, domaine de la scène de
référence, 50 ans, seeds 2024, 7, 10, 11 en froid et en tempéré (8 scènes), Pi ; grandeur = médiane des ans 41-50 ;
témoin `ea4c26f`, N `7e3e2d8`, M `3664f84` (180 / 600), B `4e04abf` (100 / 230), H `39de920` (270 / 2 700).

**Acquis**
- **Aurochs** (0,9-1,6 M de têtes) : B 0,72-0,77, **M 0,930-0,933**, H 0,996-1,009 du témoin ; **le même rapport dans
  toutes les classes de jours froids** de la maille : ils ne sentent que la perte d'été (−7 % en M), pas l'hiver.
- **Cerf** en pays à hiver : B 0,69-0,73, M 0,97-1,01, H 1,06-1,16 ; **gazelle** : H > témoin dans 8 scènes sur 8, M <
  témoin dans 7 sur 8 (un résultat, règle 7) ; **renne** à l'envers du cerf (concurrence, lecture à confirmer).
- **Test** `le_fourrage_tient_l_hiver_et_se_perd_vite_l_ete` : rouge à 300 / 300 (0,531 au lieu de 0,729 après 190 jours
  froids en taïga), vert à M ; tests `fauna`, `field`, `climate`, `gathering` verts (77, release). Il fixe la loi, pas la
  justesse de 600.
- **Humains** (acceptation 1 an, j135, 4 seeds × tempéré / froid, 2 fils ; témoin `cceb77e`, M `3664f84`) : survie,
  morts, naissances, « affamé » **identiques sur 8 runs** ; rien en un an.
- **T0 refigé à `3664f84`** (le précédent dans `out/j0/t0_avant_her`, Pi).

**Prédictions** (révisées après le pré-mortem, écrites avant le banc) : 0 (N = témoin au bit près), 1 (M 0,88-1,04),
2 (B 0,70-0,90), 3 (H 0,97-1,15, au bas), 4 (ordre B < M < H, 8/8), 6 (aucune espèce perdue) **tenues** ; **5 (par
classe) réfutée des deux côtés** : classe sans hiver 0,96-0,98 (une scène au-dessus de la fourchette), classe > 180 jours
froids 0,94-0,95 (sous 0,95 dans 7 scènes sur 8). La contre-lecture : 1 et 4 tiennent « pour de mauvaises raisons »
(compensation ; τ_chaud seul) ; le mécanisme d'hiver n'agit pas comme prévu sur les aurochs ; par la lettre de la table M
reste, par l'esprit la question va à l'utilisateur (`HER.md`).

**Réfuté** : (1) le **modèle réduit à demande constante** (`scripts/her/her_calc.py`) fait de l'hiver le goulot ; le
champ le réfute (hausse d'hiver prévue 1,07-1,14, mesurée 1,00) : plus de fourchettes tirées de lui ; (2) la lecture « les
mailles à aurochs sont vides en hiver » : en froid 7 ils occupent 9 905 mailles sur 10 000 et H y ajoute +48 % de fourrage
au jour 360 sans un aurochs de plus ; (3) le **« 300 j hors de la fourchette 80-210 »** de NIC : la borne basse (Bork &
Irving 2015) ne tient pas (parcelles différentes chaque mois, graminées de saison fraîche τ ≈ 600 j) ; fourchette retirée ;
(4) le « fourrage gonflé » du pré-mortem de LOU : les sources d'hiver font durer l'herbe plutôt plus.

**Limites** : champ sans prédateurs (avec loups ou humains tenant les herbivores sous leur plafond, l'effet peut changer de
signe) ; entrées de seconde main (τ d'automne 100-270 j, τ d'hiver 230-2 700 j, `../faune/SOURCES.md`) ; coupure à 5 °C,
rameaux et lichen sans source ; jours chauds sans pousse (> 40 °C, 180 j contre 300-400 j pour la seule source chaude) :
mailles sans hiver du domaine tempéré 2024, fourrage de fin d'année 43 → 7 Mt ; la voie A n'est vue que par l'acceptation
d'un an. **Ouvert** : « les aurochs mangent l'herbe dans le mois » (jours rationnés et morts de faim par espèce et par
mois, N contre H) ; le renne contre le cerf (banc sans cerfs) ; `#fc` à plusieurs dates dans l'année.

**Après la clôture (2026-11-26, banc par mois, `chantiers/HER.md`)** : les aurochs n'ont faim que l'hiver (mois 0-2,
jusqu'à 95 % des têtes·jours rationnés ; jamais de mars à octobre). H leur donne quatre fois plus à manger au cœur de
l'hiver, leurs morts de faim montent de 18-34 %, leur nombre au recensement ne bouge pas : ce qui les tient est dans leur
démographie, pas dans leur ration (question `faune`, avec LOU). Hypothèses réfutées : « rien à garder l'hiver », « ils
mangent dans le mois ». Sources manquantes : `A-CHERCHER.md`.

