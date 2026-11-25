# HER — la persistance de l'herbe sur pied

Ouvert le 2026-11-25 (décision de l'utilisateur, `docs/CADRAGE.md` §33.3 et §34.1). Domaine `flore`, porte B
(règle 11). Avant LOU : les loups mesureraient sinon dans un fourrage dont la durée de vie n'est pas jugée
(`../../faune/chantiers/LOU.md`, pré-mortem point 6).

## Étape 0 — lu avant
- `RESULTATS.md` (POU-1) : la persistance (300 j) « décide de la taille de l'effet » de POU-1 et n'est pas sourcée en
  forêt.
- `../../faune/chantiers/NIC.md`, étape 2 : fourchette τ_jeune 80-210 j tirée de deux relevés (Hays, Bork & Irving),
  « 300 hors fourchette » ; Nbas (80 j) abaissait les aurochs de 40-50 %. NIC retiré (`f516729`).
- `../../faune/SOURCES.md` l. 49 (CAP 3.1, seconde main) : la source d'origine du 300.

## Étape 1 — lire : le code contre la référence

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
