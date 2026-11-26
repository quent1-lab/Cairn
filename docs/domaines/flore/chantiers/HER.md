# HER — la persistance de l'herbe sur pied

> **Clos le 2026-11-26** : conclusion en fin de fichier (« Clos ») ; résultats dans `../RESULTATS.md`. Les sections
> intermédiaires (sensibilité du modèle réduit, premières prédictions) sont gardées comme trace ; le modèle réduit est
> réfuté par le champ.

Ouvert le 2026-11-25 (décision de l'utilisateur, `docs/CADRAGE.md` §33.3 et §34.1). Domaine `flore`, porte B
(règle 11). Avant LOU : les loups mesureraient sinon dans un fourrage dont la durée de vie n'est pas jugée
(`../../faune/chantiers/LOU.md`, pré-mortem point 6).

## Étape 0 — lu avant
- `RESULTATS.md` (POU-1) : la persistance (300 j) « décide de la taille de l'effet » de POU-1 et n'est pas sourcée en
  forêt.
- `../../faune/chantiers/NIC.md`, étape 2 : fourchette τ_jeune 80-210 j tirée de deux relevés (Hays, Bork & Irving),
  « 300 hors fourchette » ; Nbas (80 j) abaissait les aurochs de 40-50 %. NIC retiré (`f516729`).
- `../../faune/SOURCES.md` l. 49 (CAP 3.1, seconde main) : la source d'origine du 300.

## Étape 1 — lire : le code contre la référence (état avant `3664f84`)

**Le code** (`crates/sim/src/fauna.rs`, à `79c8516`) : un seul compartiment de fourrage sur pied par maille ; chaque
jour `stock = stock × e^(−1/τ) + pousse du jour`, τ = `FORAGE_PERSISTENCE_DAYS` = 300 j (l. 389), **le même tous les
jours de l'année et dans tous les biomes** (herbe, rameaux de forêt, lichen). Lu à quatre endroits, un seul chemin :
`Rangeland::stock` (l. 466), `grow_day` (rejeu des mailles dormantes, l. 493), `fresh_stock` (année vierge, l. 609),
et le test `une_maille_vierge…` (l. 3472). Le champ (`field.rs`, `replay`) passe par `grow_day` : la voie A et la voie
B voient la même persistance.

**L'origine du 300** (commentaire l. 384-388, CAP 3.1b) : « milieu des fourchettes » d'une source de seconde main
(J. Range Manage., `../../faune/SOURCES.md` l. 49) : sur pied −28 à −29 % du pic d'été à l'automne, puis −22 à −50 %
l'hiver ; litière au sol 0,57-0,86 g/(kg·j) l'hiver contre 2,12-2,69 l'été (3 à 4 fois plus lente l'hiver). Les dates
des relevés ne sont pas reportées : le τ qu'on en tire dépend de la durée de chaque saison (−28 % en 60-90 j : τ 180-270 ;
−22 à −50 % en 120-180 j : τ 175-725).

**Relecture de Bork & Irving 2015** (`out/sources/faune/…txt`, l. 205-277, lu) : parcelles **différentes à chaque
mois** (récolte au sol), une année (2009), Alberta. Pic début août, début septembre à 62 % (limon) et 74 % (sable) du
pic. Mais les graminées de saison fraîche, l'essentiel, restent stables (953 → 902 kg/ha, −5 % en un mois : τ ≈ 600 j) ;
la baisse vient des graminées de saison chaude (de 28,7 % à 16,7 % du total), qui reviennent au niveau du début de l'été,
et elle se mêle à l'écart d'une parcelle à l'autre. **Le τ ≈ 80 j de NIC ne tient pas** comme borne : c'est la
fin du cycle d'un groupe d'espèces mesurée sur d'autres parcelles, pas une perte de matière sur pied.

**Ce qui reste** : Hays (τ ≈ 210 j, de la production annuelle au sur-pied de la mi-novembre, un an) ; la source
d'origine (τ 175-725 selon la saison et la durée supposée) ; Bork (graminées fraîches, τ ≈ 600 j sur un mois).
Les sources ne disent pas « 300 est faux » : elles disent plutôt **une forme dans l'année** (perte rapide après la
sénescence, lente au froid), que le modèle n'a pas. Sources complémentaires : `sourceur`, 2026-11-25, ci-dessous et `../SOURCES.md`.

## Sources du `sourceur` (2026-11-25, toutes de seconde main : extraits de recherche, aucun texte lu en entier)
τ calculé ici (e^(−durée/τ) = part restante), durées tirées des dates quand elles sont données, supposées sinon.

| Relevé | Automne (après le pic) | Hiver | τ automne | τ hiver |
|---|---|---|---|---|
| JRM 5887, « sandy plains », 1960-61 (bouteloue + agropyre) | −28 % du 6 juil. au 2 oct. (88 j) | −7 % du 2 oct. au 16 avr. (196 j) | ≈ 270 j | ≈ 2 700 j |
| idem, stipe | ≈ −60 % (≈ 90 j, supposé) | −12 % (196 j) | ≈ 100 j | ≈ 1 500 j |
| Willms et al. 1996, fétuque, Alberta (3 communautés) | — | −24, −43, −56 % de l'automne au printemps (≈ 190 j, supposé) | — | ≈ 690, 340, 230 j |
| idem, piémont | — | graminées −27 %, autres herbacées −58 % | — | ≈ 600 j ; ≈ 220 j |
| Fétuque élevée reportée (Mississippi, Oregon) | — | −25 à −30 % sur l'hiver (≈ 135 j, supposé) | — | ≈ 380-470 j |
| Wisconsin (vulgarisation, source primaire inconnue) | — | ≈ −50 % d'oct. à mars (≈ 165 j) | — | ≈ 240 j |
| Californie, saison sèche chaude (Larsen et al. 2021) | 7,3-9,7 % par mois | — | ≈ 300-400 j | — |

- Le « −22 à −50 % l'hiver » de `../../faune/SOURCES.md` l. 49 ne se retrouve pas dans l'extrait de JRM 5887 (−7 et −12 %
  l'hiver) ; texte intégral bloqué (« Access Denied »). Série de Hays (ORNL, `hys1_npp.txt`) : compte Earthdata
  probablement nécessaire, non obtenue.
- Non trouvé : un taux de chute de la matière morte sur pied vers la litière (k) ; la persistance des rameaux d'hiver et du
  lichen.

**Fourchettes** : τ d'automne **100-270 j** ; τ d'hiver **230-2 700 j**, le gros entre 340 et 700. La forme est nette
(perte rapide après la sénescence, lente au froid) ; le 300 constant du modèle est **entre les deux**.

## Sensibilité (calcul pur, `scripts/her/her_calc.py`, pas une mesure)

Modèle réduit de POU-1 (`scripts/ano/pou_broute.py`) : une maille, la pousse de POU-1, une demande constante ;
D_max = la plus forte demande jamais rationnée sur un cycle établi, relative à τ = 300 j.

| Climat (réduit) | τ 80 | 120 | 150 | 210 | **300** | 450 | 600 |
|---|---|---|---|---|---|---|---|
| sans hiver (moy. 16,5 °C) | 0,65 | 0,79 | 0,86 | 0,94 | **1** | 1,05 | 1,07 |
| à hiver (moy. 9,3 °C) | 0,33 | 0,57 | 0,70 | 0,86 | **1** | 1,11 | 1,17 |
| froid (moy. 2 °C) | 0,22 | 0,47 | 0,61 | 0,82 | **1** | 1,16 | 1,24 |

Lecture : là où il y a un hiver, la charge que le pays porte suit la **perte pendant la saison sans pousse** ; un τ
divisé par 2 la divise par 1,5 à 2. Le chiffre qui compte est donc la persistance **de l'hiver**, pas une moyenne
de l'année.

**Forme saisonnière** (même calcul, τ_chaud les jours au-dessus de 5 °C, τ_froid en dessous ; la coupure à 5 °C est
un choix, celui du seuil de pousse) :

| Climat (jours ≤ 5 °C) | (100, 240) | (100, 600) | (180, 600) | (270, 600) | (100, 2 700) | (270, 2 700) |
|---|---|---|---|---|---|---|
| sans hiver (0) | 0,73 | 0,73 | 0,90 | 0,98 | 0,73 | 0,98 |
| à hiver (130) | 0,64 | 0,72 | 0,94 | 1,04 | 0,76 | 1,09 |
| froid (200) | 0,65 | 0,80 | 1,01 | 1,11 | 0,89 | 1,22 |

Lecture : là où il y a un hiver, les coins de la fourchette donnent **−36 % à +22 %** de charge portée ; le signe
change d'un bout à l'autre. Le milieu (180, 600) est à −6 % / +1 %. Là où il n'y a pas d'hiver, la forme ne peut que
baisser (−2 à −27 %), mais aucune source ne couvre une herbe chaude et humide (la seule saison chaude sourcée, sèche,
donne τ 300-400 : le modèle).

## Porte B (règle 11) — état
1. Phénomène réel et sourcé : **oui** (l'herbe sur pied se perd ; la perte dépend de la saison). Forme lue dans le code :
   une perte constante, la même l'été et sous la neige, la même pour l'herbe, les rameaux et le lichen.
2. Entrées en fourchette : **oui, mais de seconde main et larges** ; aux deux bouts, la conclusion **ne tient pas**
   (−36 % contre +22 % là où il y a un hiver) : la condition manque.
3. Contre le statu quo : **le 300 n'est pas hors de la fourchette** pour la grandeur qui compte (la perte de l'hiver,
   230-2 700 j). Le « 300 hors de 80-210 » de NIC reposait sur Bork (borne basse qui ne tient pas) et oubliait la source
   d'origine : **retiré**. Le « fourrage gonflé » du pré-mortem de LOU (point 6) n'est pas soutenu non plus : les
   sources d'hiver font durer l'herbe plutôt plus que le modèle.

**Verdict** : la porte B ne passe pas (conditions 2 et 3). Par la règle 11, HER n'est pas un chantier : c'est une
vérification, écrite ici. Ce qui la rouvrirait : le texte intégral de JRM 5887 et la série de Hays (deux saisons, mêmes
parcelles), ou un relevé d'herbe chaude et humide (le cas sans hiver, où le sens est connu).

## Ce que j'ai pu manquer
- **Le modèle réduit** a une demande constante ; les troupeaux du modèle naissent au printemps et jeûnent l'hiver : la
  charge portée n'est qu'un indice, pas une densité.
- **La coupure à 5 °C** entre perte rapide et lente est un choix ; la perte réelle dépend aussi de l'humidité (pluie,
  neige : lessivage) que le calcul ignore.
- **Les rameaux de forêt et le lichen** ont la même persistance et n'ont aucune source ; la moitié des mailles du
  domaine en dépend peut-être plus que de l'herbe.
- **Les τ sont calculés** de deux points chacun, durées parfois supposées : chacun est un ordre de grandeur.

## Décisions de l'utilisateur (2026-11-25, `docs/CADRAGE.md` §35)
**HER est ouvert malgré la porte B** (dérogation à la règle 11). Deux vitesses de perte (rapide les jours au-dessus de
5 °C, température du jour, anomalie comprise ; lente en dessous) ; valeurs gardées au milieu des fourchettes (≈ 180 /
600 j) après le banc aux deux bouts ; pour tout le fourrage (rameaux et lichen sans source).

## Le changement
Dans `grow_one_day` (`fauna.rs`), la perte du jour devient e^(−1/τ_chaud) si la température du jour (celle de la pousse,
`Climate::growth_weight`, anomalie comprise) dépasse `GROWTH_THRESHOLD_C`, e^(−1/τ_froid) sinon. Un seul chemin (stock,
rejeu du champ, année vierge). **Variantes** (même code, constantes seules) : **M** (180 / 600, gardée), **B** (100 / 230,
bout bas), **H** (270 / 2 700, bout haut). Choix non sourcés : la coupure à 5 °C ; la même loi pour rameaux et lichen.

## Prédictions (écrites avant le code et le banc)
Régime : le champ seul (`extinctions_champ`), sans humains ni prédateurs au champ, domaine de la scène de référence,
50 ans, seeds 2024, 7, 10, 11 en froid et en tempéré (8 scènes) ; témoin = `main` avant HER (τ 300 constant).
Échelle : le modèle réduit (`scripts/her/her_calc.py`) exagère l'effet ; dans NIC, le champ a montré 0,5 à 0,6 fois son
écart (τ 210 : réduit 0,82-0,86, champ 0,90-0,94 ; τ 80 : réduit 0,22-0,33, champ 0,54-0,62). Écarts ci-dessous = écart
réduit × 0,5-0,6.
1. **M** : aurochs de tout le domaine à l'an 50 entre **0,90 et 1,02** × le témoin dans les 8 scènes ; cerfs de même.
   Réfuté hors de **0,85-1,10** dans une scène.
2. **B** : aurochs à l'an 50 entre **0,70 et 0,90** × le témoin. Réfuté au-dessus de 0,95 ou sous 0,6 dans une scène.
3. **H** : aurochs à l'an 50 entre **0,97 et 1,15** × le témoin, plus haut en froid qu'en tempéré dans au moins 3 seeds
   sur 4 (le froid a plus de jours sous 5 °C). Réfuté sous 0,95 dans une scène.
4. **L'ordre B < M < H** sur les aurochs à l'an 50 et sur le fourrage sur pied de fin d'année (`#f`, an 50) dans au
   moins 7 scènes sur 8. Réfuté sinon.
5. **Aucune espèce perdue** : toute espèce présente dans le domaine à l'an 50 du témoin l'est aussi en M.

**Seuil de décision** (table de tous les cas ; M est gardée par décision de l'utilisateur, le seuil dit quand revenir
vers lui) :
| 1 (M) | 4 (ordre) | 5 (espèces) | Suite |
|---|---|---|---|
| tenue | tenue | tenue | M reste dans le code ; T0 refigé ; clôture |
| réfutée | — | — | M reste en attente ; l'écart va à l'utilisateur avec les chiffres |
| tenue | réfutée | — | le mécanisme n'agit pas comme prévu : lecture de `#f` par mois avant toute décision |
| — | — | réfutée | l'espèce perdue et sa maille vont à l'utilisateur ; M en attente |

## Débat (2026-11-25, pré-mortem, `contradicteur`) — réponses
1. **L'échelle 0,5-0,6 de NIC ne vaut que pour une baisse toute l'année** ; M additionne une baisse d'été et une hausse
   d'hiver. — **Retenu** : décomposé dans le modèle réduit (relatif à τ 300) : (180, 300) **0,87-0,90** ; (300, 600)
   **1,00-1,14** (sans hiver 1,00, à hiver 1,07, froid 1,14) ; M (180, 600) 0,90-1,01. Prédiction 1 élargie, par classe
   de maille (5).
2. **Sous le surpâturage, le τ d'hiver peut n'avoir rien à garder.** — **Retenu** : dans le témoin, le fourrage sur pied
   de fin d'année (an 50) est à **3-13 %** de celui de l'an 1 (`#f`, 8 scènes + tempéré 9) ; H peut donc rester près de
   1. La prédiction 3 garde son bas (0,95) et la lecture se fait par classe.
3. **Le total mêle des mailles qui vont en sens contraires.** — **Retenu** : colonnes `#c` (têtes) et `#fc` (fourrage)
   par classe de jours froids de la maille (0, 1-90, 91-180, > 180 ; `Rangeland::cold_days`, observation), au commit
   `7e3e2d8`.
4. **L'anomalie manque au modèle réduit.** — **Écarté** : `ANOMALY_SCALE` = 0 sur `main` (ANO garée, `climate.rs`) ; le
   code et le calcul lisent la même année moyenne.
5. **Un seul point, au milieu de l'hiver, peut-être en croissance.** — **Retenu** : témoin plat sur les ans 30-50
   (aurochs ±1 % sur 8 scènes ; tempéré 9 −4 %) ; jugement sur la **médiane des ans 41-50**.
6. **Trous de la table** (B, H, cerfs ; `#f` ambigu). — **Retenu** : table réécrite ci-dessous ; l'ordre de `#f` n'est
   plus un critère (plus d'aurochs mangent plus), seulement une lecture.
7. **Le découpage du code n'est pas séparé du mécanisme** (T0). — **Retenu** : commit `7e3e2d8` = la loi aux valeurs
   d'avant (300 / 300) ; contrôle nul **N** au banc (2 scènes, lignes du témoin identiques au bit près), puis T0 refigé
   sur M seulement. Le test vise une constante qu'on lui donne : il dit que l'hiver garde e^(−n/600), pas que 600 est
   juste.
8. **Régimes non éclairés** : jours chauds sans pousse (> 40 °C, saison sèche : la seule source chaude donne 300-400,
   pas 180) ; le lichen, qui perd à 180 l'été ; la voie A. — **Retenu comme limites** ; classe 0 lue à part ;
   acceptation d'un an après le banc.

## Prédictions révisées (remplacent les précédentes ; écrites avant le banc)
Régime inchangé (champ seul, 50 ans, 8 scènes). Grandeur : **médiane des ans 41-50** des têtes d'aurochs, rapportée au
témoin (`ea4c26f`, même machine, mêmes sorties que NIC). Variantes : N `7e3e2d8` (300 / 300), M `3664f84` (180 / 600),
B `4e04abf` (100 / 230), H `39de920` (270 / 2 700).
0. **N** : lignes `an,espece,…` et `#f` identiques au témoin au bit près (froid 2024, tempéré 7).
1. **M** : aurochs **0,88-1,04** du témoin dans chaque scène. Réfuté hors de 0,85-1,10.
2. **B** : **0,70-0,90**. Réfuté au-dessus de 0,95 ou sous 0,60.
3. **H** : **0,97-1,15**. Réfuté sous 0,95.
4. **Ordre B < M < H** sur les aurochs dans au moins 7 scènes sur 8.
5. **Par classe (M)** : mailles sans hiver (classe 0) **sous** le témoin (0,85-0,97) ; mailles de plus de 180 jours
   froids (classe 3) **au-dessus ou égales** (0,98-1,12). Réfuté si la classe 0 monte, ou si la classe 3 baisse sous 0,95.
6. **Aucune espèce perdue** en M (présente à l'an 50 du témoin, présente en M).
- Cerfs, rennes, gazelles : lus dans le même sens, sans fourchette.

**Seuil de décision** (tous les cas ; M est gardée par décision de l'utilisateur, le seuil dit quand revenir vers lui) :
| Cas | Suite |
|---|---|
| 0 réfuté (N ≠ témoin) | arrêt : le découpage change la trajectoire ; corriger avant de lire quoi que ce soit |
| 0, 1, 4, 5, 6 tenus | M reste ; T0 refigé à M ; acceptation d'un an ; clôture |
| 1 réfuté | M en attente ; l'écart, par classe, va à l'utilisateur |
| 2 ou 3 réfuté (1 tenu) | l'échelle du modèle réduit ne vaut pas aux bouts : écrit ; M reste |
| 4 réfuté | le mécanisme n'agit pas comme prévu : lecture par classe et par mois avant toute décision ; M en attente |
| 5 réfuté (1 tenu) | les mailles compensent autrement que prévu : écrit et lu ; M reste |
| 6 réfuté | l'espèce perdue et ses mailles vont à l'utilisateur ; M en attente |

## Mesuré (Pi, 2026-11-25 ; N `7e3e2d8`, M `3664f84`, B `4e04abf`, H `39de920` ; témoin `ea4c26f`, sorties de NIC ; sorties `out/her/`, synthèse `scripts/her/synth.py`)
Le champ seul, sans humains ni prédateurs au champ, domaine de la scène de référence, 50 ans (18 000 jours), seeds 2024,
7, 10, 11 en froid et en tempéré. Médiane des ans 41-50, rapport au témoin. Test `le_fourrage_tient_l_hiver_et_se_perd_vite_l_ete`
rouge à 300 / 300 (il reste 0,531 au lieu de 0,729 après 190 jours froids en taïga), vert à M ; tests `fauna`, `field`,
`climate`, `gathering` verts (77, release).

| Espèce (scènes où elle compte) | B (100 / 230) | M (180 / 600) | H (270 / 2 700) |
|---|---|---|---|
| Aurochs (8 scènes, 0,9-1,6 M de têtes) | 0,72-0,77 | **0,930-0,933** | 0,996-1,009 |
| Cerf (5 scènes à hivers, 13-170 k) | 0,69-0,73 | 0,97-1,01 | 1,06-1,16 |
| Cerf (tempéré 2024, 940 k, mailles sans hiver) | 1,06 | 1,05 | 1,01 |
| Renne (6 scènes) | 0,90-0,96 | 0,98-1,05 | 0,86-0,93 |
| Gazelle (8 scènes, 40-1 500 têtes) | 0,05-0,21 | 0,61-1,21 | 1,9-11,6 |

**Par classe de jours froids de la maille** (aurochs, rapport à N ; classes 0 / 1-90 / 91-180 / > 180 jours) : M 0,96-0,97
/ 0,93-0,94 / 0,93 / 0,94-0,95 ; B 0,89-0,92 / 0,78-0,80 / 0,72-0,75 / 0,71 ; H 0,99-1,00 / 0,99 / 1,00-1,01 / 1,00-1,02.
Cerf, classe > 180 jours (froid) : M 0,97-1,01, H 1,12-1,16, B 0,66-0,70. Fourrage de fin d'année : mailles sans hiver
(tempéré 2024) 43 → 7 Mt en M ; mailles froides −4 à −27 % (corrigé à la contre-lecture, point 6).

### Prédictions
0. N identique au témoin, lignes et `#f` au bit près (froid 2024, tempéré 7) : **tenue**.
1. M, aurochs 0,88-1,04 : **tenue** (0,930-0,933, les 8 scènes).
2. B 0,70-0,90 : **tenue** (0,72-0,77).
3. H 0,97-1,15 : **tenue**, au bas (0,996-1,009).
4. Ordre B < M < H : **tenu**, 8 scènes sur 8.
5. Par classe : **réfutée des deux côtés** (corrigé à la contre-lecture, point 5) : classe 0 sous le témoin, 0,959 / 0,962
   / 0,975 (tempéré 2024 au-dessus de 0,97) ; classe > 180 jours au-dessus ou égale, sous 0,95 dans 7 scènes sur 8
   (0,94-0,95).
6. Aucune espèce perdue à l'an 50 en M : **tenue** (gazelles présentes partout, 13 à 504 têtes).
- **Seuil** (table) : cas « 5 réfuté, 1 tenu » : M reste ; écrit et lu ci-dessous (la contre-lecture, point 4, le juge plus près de « 4 réfuté »).

### Lecture
- **Les aurochs ne sentent que la perte d'été.** Le même rapport dans toutes les classes, quel que soit le nombre de jours
  froids (M 0,93, B 0,71-0,80) ; H, qui garde l'hiver 2 700 jours, ne leur donne rien (1,00). Le modèle réduit prévoyait
  la hausse d'hiver (1,07-1,14 pour 300 / 600) ; elle n'arrive pas aux aurochs. Deux explications que ce banc ne
  départage pas : (a) les mailles à aurochs sont vides en hiver (surpâturage, le pré-mortem, point 2) et le fourrage
  d'hiver des classes froides (100-300 Mt) est dans d'autres mailles (cerfs, rennes, sans herbivores) ; (b) les aurochs
  sont tenus par une saison chaude, pas par l'hiver. Mesure qui trancherait : le fourrage des seules mailles à aurochs
  au jour du reverdissement.
- **Les cerfs et les gazelles sentent l'hiver** : cerf en pays froid +12-16 % en H, −30 % en B, égal en M ; les gazelles
  suivent le sens de H très fort (petits effectifs : un ×11 sur 400 têtes est un tirage, pas une tendance).
- **Les rennes vont à l'envers** des cerfs (H 0,86-0,93) : mêmes mailles froides, le cerf gagne l'hiver plus que le renne.
- **Les voisins** : en tempéré 2024 (mailles sans hiver), les cerfs montent de 5 % en M alors que leur fourrage baisse :
  les aurochs, −7 %, leur laissent la place.

### T0
- N (`7e3e2d8`, la loi aux valeurs d'avant) : **T0 identique 9 sur 9** (`out/j0/v_7e3e2d8` sur la Pi) ; le découpage du code
  ne change rien.
- M (`3664f84`) : T0 diffère dès le jour 1 sur 9 sur 9 (les stocks de l'année vierge changent) ; **T0 refigé à
  `3664f84`** (`out/j0/t0`, le précédent dans `out/j0/t0_avant_her`).

### Ce que j'ai pu manquer
- **Les mailles à aurochs ne sont pas isolées** : le fourrage par classe somme toutes les mailles ; « les aurochs vident
  leurs mailles avant l'hiver » reste une hypothèse (lecture, a).
- **Le régime** : champ sans prédateurs, aurochs au plafond de leur nourriture. Là où les loups ou les humains tiennent les
  herbivores sous ce plafond, plus d'herbe passe l'automne et la perte d'hiver pèse davantage : l'effet de M peut y être
  autre, y compris de signe.
- **Les jours chauds sans pousse** (au-dessus de 40 °C, saisons sèches) perdent à 180 j ; la seule source chaude donne
  300-400 j. Les mailles sans hiver du domaine (tempéré 2024 : 2 461 mailles) en portent l'effet le plus fort
  (fourrage 43 → 7 Mt) sur une forme qui n'y est pas sourcée.
- **Rameaux et lichen** suivent la loi de l'herbe sans source ; le renne (lichen) baisse en H.
- **La voie A** n'est vue que par l'acceptation d'un an.

### Acceptation d'un an (Pi, j135, 4 seeds × tempéré / froid, 2 fils ; témoin `cceb77e`, M `3664f84` ; `out/her/acc/`)
Survie, morts, naissances, part « affamé » **identiques sur les 8 runs** ; assoiffé ±1 point (2 runs) ; feu en froid 42
2/2 clans contre 1/2 (une trajectoire qui diverge, pas une tendance). Les humains ne voient pas HER en un an.

## Débat (2026-11-26, contre-lecture du mesuré, `contradicteur`) — réponses
1. **La lecture (a) est fausse** : en froid 7, les aurochs occupent 9 905 mailles sur 10 000, et H met +48 % de fourrage
   au jour 360 dans la classe 91-180 j (froid 10 : 197 → 293 Mt ; froid 7 : 322 → 473 Mt) sans un aurochs de plus.
   L'herbe d'hiver est dans leurs mailles, et ils ne s'en servent pas. Autre lecture, chiffrée : ils mangent l'herbe
   environ un mois après sa pousse, et seule la perte des jours chauds compte ; rapport ≈ e^(−k(1/τ_chaud − 1/300)),
   k ≈ 33 j, ce qui donne M 0,93, H 0,99 et B 0,80 (mesuré 0,72-0,77). — **Retenu** : (a) retirée ; la lecture « un mois »
   est une hypothèse qui tient sur M et H, un peu moins sur B. Ce qui trancherait : par espèce et par mois, les jours
   rationnés et les morts de faim, N contre H (observation, 2 scènes).
2. **Les gazelles ne sont pas un tirage** : à l'an 50, H > N dans 8 scènes sur 8 et M < N dans 7 sur 8. — **Retenu** :
   c'est un résultat (règle 7). Elles vivent dans les classes froides, où le fourrage se partage au prorata : le terme
   d'hiver agit sur l'espèce à la marge, pas sur celle qui fait la biomasse.
3. **Le renne n'est pas monotone** (B > H) et varie à l'inverse du cerf : c'est la signature d'une concurrence, pas d'une
   sensibilité propre. — **Retenu** : lecture corrigée ; le trancher demande un banc sans cerfs (froid, N et H, 4 seeds).
4. **Les prédictions 1 et 4 tiennent pour de mauvaises raisons** : la 4 tient par τ_chaud seul (100 < 180 < 270) et ne
   pouvait pas voir que le terme d'hiver n'agit pas ; la 1 tient par compensation (été 0,93 au lieu de 0,87-0,90, hiver
   1,00 au lieu de 1,07-1,14). Ce qu'on voit est plus près de la case « 4 réfuté » que de « 5 réfuté ». — **Retenu** :
   écrit. Par la lettre de la table, M reste ; par l'esprit, le mécanisme n'agit pas comme prévu sur les aurochs : cela va
   à l'utilisateur.
5. **Classe 0 à deux décimales** : à trois, 0,975 / 0,959 / 0,962 ; tempéré 2024 est au-dessus de 0,97. — **Retenu** :
   la prédiction 5 est **réfutée des deux côtés** (classe 0 au-dessus de la fourchette dans une scène, classe > 180 sous
   0,95 dans 7). L'ordre des classes est l'inverse du modèle réduit (0,90 sans hiver et 1,01 au froid prévus ; 0,96-0,98
   et 0,94-0,95 mesurés). `synth.py` imprime désormais trois décimales.
6. **« Mailles froides −4 à −10 % » est faux** (tempéré 2024, classe 91-180 : −27 % ; tempéré 10 : −16 %), et le jour 360
   est le plus froid de l'année : en plein hiver, M garde moins d'herbe que N malgré τ_froid 600, c'est la perte
   d'automne qui pèse. — **Retenu** : corrigé plus haut ; une seule date dans l'année ne voit ni la fin de l'été ni le
   reverdissement (`#fc` à quatre dates : observation à ajouter si l'on continue).
7. **Classe 0 de tempéré 2024** : fourrage 43 → 7 Mt en M, 0 en B, aurochs −3 à −8 % ; ces mailles sont au bord du
   rationnement, sous une loi chaude sans source. — **Retenu comme limite** (déjà notée).
- **Axe retenu pour la suite** : ne plus tirer de fourchettes du modèle réduit à demande constante ; sa **forme** est
  réfutée (il fait de l'hiver le goulot), pas seulement son échelle.

**Ce qui change** : dans ce régime (champ sans prédateurs), τ_froid n'a aucun effet mesurable sur les aurochs, qui font
l'essentiel de la biomasse ; pour eux, HER revient à −7 % par la perte d'été, la même partout. L'hiver agit sur les
gazelles et sur le cerf en pays froid. « Le chiffre qui compte est la persistance de l'hiver » venait du modèle réduit :
le champ le réfute ici.

## Clos le 2026-11-26
- **Dans le code** : `3664f84` (perte à deux vitesses, 180 / 600 j, `forage_keep`, `Climate::day_temperature`), après
  `7e3e2d8` (la même loi aux valeurs d'avant, T0 identique ; `Rangeland::cold_days` et colonnes `#zc`, `#c`, `#fc` du
  banc `extinctions_champ`, observation). Variantes des bouts sur les branches locales `her-var` (`4e04abf`, B) et
  `her-var-h` (`39de920`, H). T0 refigé à `3664f84`.
- **Acquis** : au champ sans prédateurs, 50 ans, 8 scènes, aurochs **−7 %** (0,930-0,933), le même rapport dans toutes les
  classes de jours froids : ils ne sentent que la perte d'été ; l'hiver agit sur les gazelles (8 scènes sur 8) et sur le
  cerf en pays froid. Humains : rien en un an.
- **Réfuté** : le modèle réduit à demande constante (l'hiver comme goulot) ; ne plus en tirer de fourchettes.
- **Ouvert** : l'hypothèse « les aurochs mangent l'herbe dans le mois » (jours rationnés et morts de faim par espèce et par
  mois, N contre H) ; le renne contre le cerf (banc sans cerfs) ; la perte des jours chauds sans pousse (180 j sans
  source, 300-400 j pour la seule saison chaude sourcée) ; rameaux et lichen sans source.

## Après la clôture — pourquoi les aurochs ne sentent pas l'hiver (banc demandé par l'utilisateur, 2026-11-26)
Observation `3ff1543` (`FaunaField::months`, `CAIRN_MOIS=1` : par espèce et par mois, têtes·jours, part rationnée = part
des têtes·jours où le fourrage de la maille manque à la demande, part du fourrage moyenne, facteur d'habitat moyen,
adultes morts de faim ; hors T0). Variantes sur ce commit : N `b49bdbb` (300 / 300), M `3ff1543` (180 / 600), H `d4ca0bf`
(270 / 2 700). Régime : le champ seul, 50 ans, froid 7 (presque tout en classe 91-180 j) et tempéré 2024 (les quatre
classes). Lecture sur les ans 41-50, mois 0 = cœur de l'hiver.

**Prédictions (écrites avant)** — hypothèse : les aurochs ne manquent jamais de fourrage l'hiver ; ce qui les tient est
une saison chaude où la pousse est mangée à mesure, et la perte d'été en retire une part.
1. En N, la part rationnée des aurochs est **plus haute dans les mois chauds** (3-8) que dans les mois froids (0-2,
   9-11), dans les deux scènes. Réfuté si elle est égale ou plus haute l'hiver.
2. En N, **plus de la moitié** des aurochs morts de faim meurent dans les mois chauds. Réfuté sinon.
3. H contre N : la part rationnée des aurochs l'hiver ne bouge pas de plus de 2 points (il n'y a rien à garder) ; celle
   des gazelles l'hiver baisse (elles montent en H).
- Si 1 et 2 sont réfutées (les aurochs manquent l'hiver), l'herbe d'hiver en plus de H leur arrive et ne les fait pas
  monter : ce qui les tient serait ailleurs que dans la ration (habitat, survie au jeûne). C'est la lecture par l'habitat
  qui le dira.

**Mesuré** (Pi ; N `b49bdbb`, M `3ff1543`, H `d4ca0bf` ; T0 identique 9 sur 9 à `3ff1543` ; sorties `out/her/mois/`,
lecture `scripts/her/mois.py` ; ans 41-50). Part rationnée par mois (%, mois 0 à 11) et morts de faim des adultes :

| Scène | Espèce | N | H |
|---|---|---|---|
| froid 7 | aurochs | 42 / 95 / 86 / 8, puis 0 de mars à octobre ; part du fourrage au mois 1 : 0,05 ; 687 k morts de faim, 48 % en mois chauds | 36 / 77 / 80 / 8 ; part au mois 1 : 0,23 ; **917 k** morts de faim |
| froid 7 | gazelle | 55 / 98 / 78 / 3 | 41 / 84 / 80 / 4 |
| froid 7 | cerf | 27 / 45 / 50 / 14 | 24 / 34 / 32 / 8 |
| tempéré 2024 | aurochs | 88 / 94 / 38 / 1, et 24 au mois 11 ; 364 k morts de faim, 4 % en mois chauds | 84 / 92 / 38 / 1 ; **428 k** morts de faim |

Facteur d'habitat moyen des aurochs : 1,00 partout. Aucune espèce n'est rationnée de mars à octobre.

1. Rationnés plus l'été que l'hiver : **réfutée** ; c'est l'inverse, les aurochs n'ont faim que l'hiver (mois 0-2,
   jusqu'à 95 % des têtes·jours), jamais l'été.
2. Plus de la moitié des morts de faim l'été : **réfutée** (48 % en froid 7, morts au sortir de l'hiver ; 4 % en tempéré
   2024).
3. H ne change pas la faim d'hiver des aurochs : **réfutée** : H la baisse (froid 7, mois 1 : 95 → 77 %, part 0,05 →
   0,23). Gazelles : la faim d'hiver baisse, comme prévu.

**Lecture** : l'herbe d'hiver en plus de H **arrive aux aurochs** (ils en mangent quatre fois plus au cœur de l'hiver), et
pourtant leur nombre au recensement (jour 360, juste avant la faim) ne bouge pas ; leurs morts de faim montent de 34 %
(froid 7) et 18 % (tempéré 2024). À recensement égal, plus de morts veut dire plus d'entrées (naissances) ou moins
d'autres morts : non mesuré ici. Ni « l'hiver n'a rien à garder » (pré-mortem, point 2), ni « ils mangent dans le mois »
(contre-lecture, point 1), ni l'habitat (1,00) : **ce qui tient le nombre d'aurochs est dans leur démographie** (naissances
selon la condition, survie des jeunes, survie au jeûne), pas dans leur ration. Le cerf, lui, profite de l'hiver (sa faim
baisse, il monte de 12-16 %). C'est une question du domaine `faune`, à reprendre avec LOU : là, ce qui tient les aurochs
décide de ce que les loups peuvent faire.
