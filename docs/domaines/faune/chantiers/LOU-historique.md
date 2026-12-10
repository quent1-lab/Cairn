# LOU — historique (archive, du 2026-11-25 au 2026-12-07)

Archivé le 2026-12-07 au point de cap (règle 12) : le fichier vivant est `LOU.md`. Rien ici n'est mis à jour ; les
sections sont dans l'ordre où elles ont été écrites.

## Lecture (2026-11-25, `main` `17d8be6`)

Référence : la nature réelle (les ongulés vivent sous leurs prédateurs, `SOURCES.md`) et le statu quo du modèle.

- **Le champ n'a aucun prédateur** (`field.rs`, `replay` : fourrage, part commune `share × f`, `herd_life_tick` ;
  rien d'autre). Les meutes sont des entités, immigrées près des troupeaux vivants (`champ.rs`), donc près des humains.
  Le domaine fini (AGR-1) rend possible ce que LCH n'avait pas : un ensemble de mailles fixe, rejoué chaque jour.
- **Les taux de fond** (`fauna.rs`, `Species::vital`) : cerf 0,03 /an (Rùm, sans prédateurs), renne 0,05 (« avec peu de
  prédateurs »), aurochs 0,05 (bison de Yellowstone, avec loups), gazelle 0,33 (sans source ; la gazelle de Mongolie
  meurt à 0,36 **avec** loups et chasse). Deux de ces taux comptent déjà une prédation : ajouter des loups la compterait
  deux fois (contre-lecture d'AGR, point 3).
- **La réussite d'une attaque** (`attack_success`) : aurochs 0,6 % pour un loup seul, 6 % au plateau de 13 loups (le
  bison, MacNulty 2012) ; les autres 2 % → 20 % dès 4 loups.

## Statu quo mesuré (run au bord, Pi, `512b57f`, `out/bord/*.domaine.csv`)

Régime : domaine de 200 × 200 km, champ sans prédateurs ni échanges, une bande humaine près du foyer, 50 ans, 4 seeds ×
2 climats. Densité moyenne d'une espèce **dans les mailles où elle vit** (têtes /km²) :

| scène | aurochs an 1 → 50 | cerf an 1 → 50 | renne an 1 → 50 | gazelle an 1 → 50 |
|---|---|---|---|---|
| froid 1337 | — | 5,3 → 14,8 | 5,0 → 8,7 | — |
| froid 2024 | 7,7 → 28,4 | 5,0 → 14,5 | 4,9 → 13,2 | 9,6 → 3,1 (4 067 → 233 mailles) |
| froid 42 | 10,2 → 35,3 | 6,1 → 20,0 | 5,1 → 15,0 | — |
| froid 7 | 9,6 → 32,7 | 4,0 → 36,5 | 4,2 → 52,9 | 9,6 → 0,3 (1 911 → 59) |
| tempéré 1337 | 9,9 → 61,1 | 10,4 → 58,1 | — | — |
| tempéré 2024 | 10,1 → 38,0 | 10,1 → 45,4 | 3,9 → 11,4 | 9,5 → 0,3 (485 → 12) |
| tempéré 42 | 9,9 → 28,1 | 10,4 → 47,1 | — | — |
| tempéré 7 | 7,0 → 25,3 | — | — | 10,2 → 116 (7 587 → 1 194) |

Les aurochs (700 kg) finissent à 25-61 têtes /km², soit 18-43 t /km² ; ils sont encore en croissance à l'an 50.

## La porte B (règle 11) — lue le 2026-11-25 (`SOURCES.md`, « Bisons avec et sans loups… »)

1. **Phénomène réel et sourcé** : oui (prédation des loups sur les cervidés, PRE-1, CAP 3.3 ; sur le bison : 31 % des
   bisons adultes et subadultes morts à Slave River, 1975-77). Son absence se lit dans le code (`replay`). **Rempli.**
2. **Entrées en fourchette** :
   - loup : sourcé (besoins, portée, survie, territoires, densité selon la biomasse, réussite des attaques ; CAP 3.3) ;
   - mortalité de fond **sans** prédation, par espèce (bouts à poser avant le banc) :
     - cerf 0,03 : Rùm, sans prédateurs (valeur non vérifiée, supplément non lu) ;
     - aurochs 0,05 : bison de Yellowstone **avec** loups qui le chassent peu ; le fond est au plus 0,05 ;
     - renne 0,05 « avec peu de prédateurs » ; sans prédateurs, rien de propre (Svalbard 1,5-25,7 % de la population,
       site non confirmé ; Géorgie du Sud 33 % avec des chutes de falaise) ;
     - gazelle 0,33 : **aucune** source sans prédateurs ; la gazelle de Mongolie (Olson 2014) : 36 % par an avec loups
       et chasse, durée de vie médiane 8 ans sans chasse (≈ 8 % par an), chiffres incohérents entre eux dans l'extrait.
       Le 0,33 du modèle est au-dessus de tout taux naturel lu.
   **Rempli en fourchette** pour le cerf et l'aurochs ; **large** pour le renne et la gazelle (banc aux deux bouts).
3. **Contre le statu quo** : le modèle sans loups a 25-61 aurochs /km² dans leurs mailles et monte encore ; sous loups
   (et maladies), le bison des bois tient sous 0,83 /km² (Wood Buffalo, un modèle) ; le bison d'Europe vit à 0,4-1,5 /km²
   (populations gérées). Le statu quo est **hors** de tout ce qui est lu. La densité de bisons limités par la seule
   nourriture n'est pas sourcée (Konza : chargement fixé par la gestion, 25 % de la production prélevée). **Rempli.**
4. **Le terrain valide en ordre de grandeur** : densités de loups (Fuller, ∝ biomasse ; Isle Royale 0,055 /km²) et
   d'ongulés sous loups. **Rempli.**

**Verdict** : la porte passe pour le mécanisme. Reste une décision de forme, difficile à défaire, à poser à
l'utilisateur après le pré-mortem.

## Ce qui tient les aurochs : une question avant la porte

Le §33 attend des loups qu'ils tiennent les aurochs (NIC à rouvrir « quand quelque chose tient les aurochs »). Trois
choses déjà écrites vont contre :
- **Sinclair et al. 2003** (Serengeti, 40 ans) : au-dessus de ≈ 150 kg, les ongulés sont limités par la nourriture,
  pas par les prédateurs.
- **Le modèle lui-même** : 6 % de réussite au mieux contre l'aurochs (bison, MacNulty 2012), contre 20 % sur le cerf ;
  une meute qui a le choix prend le cerf (**faux** dans le code : pré-mortem, point 2).
- **L50** : avec loups, « le gibier est tenu par le fourrage, le loup suit sans réguler » (`RESULTATS.md`).

Si les densités réelles de bisons limités par la nourriture sont très en dessous de 25-61 /km², l'écart des aurochs est
**en amont** (la nourriture : fourrage, ration, efficacité, partage) et les loups ne le corrigeront pas sans être
réglés pour (règle 10). À trancher avec les sources.

## La forme : trois voies (à poser à l'utilisateur après le pré-mortem)

Le domaine fini (AGR-1 : 10 000 mailles de 4 km², toutes rejouées chaque jour, bord de mer) change la donne de LCH :
plus de front ni de rejeu à la demande. À 0,02-0,06 loup /km² (Isle Royale 0,055 ; Yellowstone 0,054), le domaine
porte ≈ 800-2 400 loups, soit ≈ 130-400 meutes de 4-8 ; un territoire réel couvre 100-350 km² (25-90 mailles).

- **(A) Une densité de loups par maille**, rejouée avec le gibier (voie A de LCH) : loups, réserve, naissances et morts
  dans chaque maille ; prédation par un taux de rencontre physique. Une meute réelle n'appartient pas à une maille ;
  c'est une septième tentative de grossir le couple (six biais de +59 à +953 % sur les prédateurs, `docs/archives/ETAT.md`).
- **(B) Des meutes entières sur tout le domaine** (recommandée) : les meutes restent des entités avec leurs lois
  actuelles (`pack_tick` : réserve de viande, naissances, morts, dispersion) ; loin des humains, elles se déplacent de
  maille en maille et chassent dans le **compte** de la maille où elles sont : la chance de trouver un troupeau naît de
  la densité de la maille et de la surface balayée (vitesse × portée de détection, VEN), la réussite de
  `attack_success`, la prise est retirée du troupeau du compte. Près des humains, rien ne change. Le prédateur reste
  discret ; seule la position des proies est agrégée (dans 4 km²).
- **(C) Le statu quo** (aucun loup loin des humains) : écarté par la porte (point 3).

Ce qu'il faudra trancher avec (B) : d'où viennent les meutes au jour 0 sur une île (posées au jour 0 selon la biomasse,
ou un rodage) ; la dispersion des jeunes (déjà dans `pack_tick`) qui fonde de nouvelles meutes ; la mortalité de fond
du renne et de la gazelle (fourchette, point 2), changée **dans le même chantier** que l'arrivée des loups ou avant,
en étape séparée (règle 4).

Prédiction, écrite avant : les loups **ne tiendront pas** les aurochs (Sinclair, 6 % de réussite, L50) ; ils
abaisseront cerf, renne et gazelle. Si les aurochs restent au-delà de 10 /km², l'écart des aurochs est à chercher en
amont (la nourriture), sans régler les loups pour.

## Débat (2026-11-25, pré-mortem, premier tour)
1. **La voie B ne fait au mieux que ce que fait le modèle fin, qui retarde le gibier sans le borner** (LCH, L50). —
   **Retenu** : avant tout code, le plafond d'effet des loups dans le modèle fin, (sans − avec) ÷ sans, dans une boîte à
   cerfs et aurochs, 4 seeds, 30 ans (Pi, ≈ 1 h).
2. **« Une meute qui a le choix prend le cerf » est faux dans le code** : la meute prend le troupeau perçu le plus
   proche (`fauna.rs` l. 2978-3001), sans regarder l'espèce. — **Retenu**, vérifié : ma prédiction est retirée ; la part
   des attaques par espèce sera prédite puis relevée. Le choix de la proie selon le gain manque en fin comme au champ :
   porte B à part, peut-être ce qui décide ce que les loups tiennent.
3. **Le point 3 de la porte compare une densité à des populations gérées ou malades** (argument de porte A, sans même
   régime). — **Retenu** : le point 3 se fonde sur le mécanisme : la prédation fait 0 % de la mortalité naturelle au champ,
   contre 31 % (bison, Slave River), 55 % (renne, Finlande), 75 % (Białowieża). La porte tient sans rien promettre sur la
   densité.
4. **L'arithmétique de la prise** : 0,055 loup /km² × 4,5 kg /j ≈ 0,09 t /km² /an, contre 18-43 t /km² d'aurochs qui font
   0,23 jeune par adulte et par an (≈ 6 veaux /km² /an). Même sur le cerf (45 /km², 0,45 faon par adulte : ≈ 20 faons
   /km² /an), les loups à densité réelle mangent ≈ 1 cerf /km² /an (L50 : 17-21 cerfs par loup). — **Retenu** : à densité
   réelle, des loups ne peuvent tenir **aucune** des densités du statu quo ; s'ils les tenaient, c'est qu'ils seraient
   trop nombreux (l'autre bout). Écrit comme borne avant tout banc.
5. **Le seuil de 10 aurochs /km² est sans source et ne regarde qu'un bout.** — **Retenu** : retiré ; table de tous les
   cas à écrire avant le banc ; vérification en amont : biomasse d'herbivores de tout le domaine contre la biomasse
   selon la pluie (Coe et al. 1976, Fritz et Duncan 1994, à sourcer).
6. *(Non soutenu par HER, 2026-11-26 : renvoi en fin de fichier.)* **Les loups avant la persistance de l'herbe mesurent dans un fourrage gonflé** (300 j contre 80-210 sourcés ; Nbas
   abaissait les aurochs de 40-50 %). — **Question à l'utilisateur** (l'ordre est sa décision, §33.2).
7. **Voie B à moitié hors du piège** : la formule de rencontre dans un compte fait tout le résultat et efface groupes,
   proie testée, fuite, vent (en LOD, les meutes tuaient 30-38 % de plus, `fauna.rs` l. 3041). — **Retenu** : étape B0
   (même boîte en fin et en voie B, jugée sur l'effet des loups et la pente) ; test rouge d'une meute qui passe du champ à
   la zone vivante ; sort de `daily_predator_immigration` (sinon deux sources de loups).
8. **Mortalité de fond et loups agissent l'un sur l'autre** ; gazelle et renne n'existent que dans 4-5 scènes ; les prises
   sont additives par construction (Brodie : < 2 % sur la survie des femelles). — **Retenu** : les loups d'abord, fond
   inchangé ; la baisse ensuite, en étape séparée ; des seeds porteuses de chaque espèce (tempéré 9).

**Ce qui change** : le §33 attendait des loups qu'ils tiennent les aurochs ; l'arithmétique (point 4) dit qu'à densité
réelle ils ne tiennent rien de ce que le statu quo produit. Ce qui fixe ces densités est en amont (le fourrage et ce
qui le fait durer). Les loups restent un mécanisme réel et absent (la porte passe sur la part des morts), mais ils ne
sont pas ce qui permettra de rouvrir NIC.

## Décisions de l'utilisateur (2026-11-25, `docs/CADRAGE.md` §34)
1. **L'herbe d'abord** *(fait, HER clos le 2026-11-26)* : la persistance de l'herbe de l'année (300 j contre 80-210) en porte B à part (HER, `flore`),
   avant les loups (pré-mortem, point 6).
2. **Meutes entières** (voie B) sur tout le domaine, vérifiées d'abord contre le modèle fin (B0).
- **Reprise de LOU après HER** : (a) plafond d'effet des loups dans le modèle fin (point 1), avec la part des attaques
  par espèce (point 2) et la table de tous les cas écrite avant (point 5) ; (b) B0 ; (c) la voie B ; (d) la mortalité de
  fond du renne et de la gazelle en étape séparée (point 8).

> **2026-11-26, renvoi (HER)** : la persistance du fourrage est jugée (`FORAGE_PERSISTENCE_DAYS` n'existe plus : 180 j au chaud, 600 j au froid) ; la fourchette 80-210 j citée plus haut est **retirée** (`../../flore/chantiers/HER.md`, « Étape 1 » et « Porte B ») ; le 300 n'était pas hors de la fourchette sourcée ; le « fourrage gonflé » du point 6 n'est pas soutenu, et HER est fait (aurochs −7 % au champ, reprise de LOU : ci-dessus).

## LOU (a) — banc et prédictions (écrits avant, 2026-11-26)

**Code** (`748362a`, observation seule) : `HuntFlows::attacks_by` et `kills_by` (attaques et prises par espèce de
la proie) ; `cap_nature` accepte « foret+prairie » (un carré où chaque biome couvre au moins un quart des centres de
maille et les deux les trois quarts : cerfs en forêt, aurochs en prairie) et écrit `aurochs_heads`, `lions`,
`att_*`, `kill_*`. Rejeu T0 identique sur ce commit (9 empreintes sur 9, Pi, `verif.sh 748362a`).

**Banc** : `cap_nature <seed> foret+prairie 30 … 16 boite [sansloups]`, seeds 42, 7, 1337, 2024, avec et sans
prédateurs : 8 runs sur la Pi, 4 en parallèle (≈ 4 h par run d'après REP-3a, ≈ 8 h en tout). Régime : boîte de
1 024 km² dont la faune ne sort pas, sans humains ni immigration, départ j135, une meute par ≈ 200 km² posée au
jour 0 ; en prairie, 40 % des meutes sont des lions des cavernes (`predator_for_biome`) : le banc mesure l'effet
**des prédateurs**, les lions comptés à part.

**Grandeurs** : effet des prédateurs E = (sans − avec) ÷ sans sur les têtes de cerf et d'aurochs, médianes des
relevés des ans 21-30, et par blocs de 5 ans (l'effet croît-il ou fond-il quand le gibier sature ?) ; pente
annuelle des deux bras ; prédateurs par km² ; part des attaques et des prises sur l'aurochs contre sa part des
têtes. **Plancher de bruit** : l'écart-type relatif des médianes annuelles des ans 21-30 du bras sans prédateurs ;
un effet ne compte que s'il le dépasse et va dans le même sens sur 4/4 seeds.

**Prédictions** (la borne du point 4 : à 0,02-0,08 loup /km², quelques cerfs mangés par km² et par an contre
≈ 20 faons) :

| | prédit | réfuterait |
|---|---|---|
| P1 E cerf, ans 21-30 | 0 à 25 %, positif sur 4/4 ; plus faible qu'à l'an 4 (16-18 % en forêt, VEN) : la prise remplace en partie la faim de fin d'hiver | > 40 % sur une seed, ou négatif sur 2/4 |
| P2 E aurochs, ans 21-30 | 0 à 10 %, sous E cerf sur 4/4 (6 % de réussite au mieux) | > 20 %, ou au-dessus de E cerf sur 2/4 |
| P3 prises | part des **attaques** sur l'aurochs proche de sa part des groupes rencontrés (la meute prend le plus proche) ; part des **prises** sur l'aurochs ≈ un tiers de sa part des attaques, sous 15 % sur 4/4 | prises sur l'aurochs > 30 % sur une seed |
| P4 prédateurs | vivants à l'an 30 sur 4/4 ; 0,02-0,08 /km² aux ans 21-30 | éteints sur 2/4, ou > 0,15 /km² |

**Table des cas** (point 5 du pré-mortem ; ce qu'on fait ensuite) :
- **E cerf et E aurochs sous le plancher ou sous 15 %** : les prédateurs ne tiennent rien dans le modèle fin ;
  la voie B est un mécanisme réel qui ne changera pas les densités ; B0 se juge sur l'effet et la pente, et
  l'écart des aurochs (25-61 /km²) se cherche en amont (biomasse selon la pluie, point 5).
- **E cerf ≥ 15 %, E aurochs < 15 %** (le cas prédit à la marge) : la voie B doit rendre l'effet sur le cerf ;
  l'aurochs reste en amont.
- **E aurochs ≥ 15 %** : contre la prédiction ; lire d'abord les prises par espèce et la part des lions, puis la
  densité de prédateurs (l'autre bout : trop nombreux).
- **E négatif** (plus de gibier avec prédateurs) : lire le fourrage du carré (`sq_forage`) ; un effet de
  compensation, pas une faute à corriger.
- **Prédateurs éteints sur 2/4 ou plus** : le plafond n'est pas mesurable dans la boîte ; la question devient la
  persistance des meutes (à poser avant B0).

## LOU (a) — mesuré (Pi, `748362a`, fini le 2026-11-26 à 23 h, heure de Paris ; `out/lou/`, `out/lou/lou_a.py`)

Régime : boîte mixte forêt + prairie de 1 024 km², sans humains ni immigration, j135, 30 ans, 4 seeds, avec et sans
prédateurs ; médianes des relevés (tous les 5 jours). La composition de la boîte décide de l'espèce **dominante** :
cerfs sur 42 et 1337 (95 % des têtes), aurochs sur 7 et 2024 (85-90 %).

| seed | dominante | E cerf, ans 21-30 | E aurochs, ans 21-30 | bruit cerf / aurochs | prédateurs /km² | lions | attaques sur l'aurochs | prises sur l'aurochs | têtes d'aurochs |
|---|---|---|---|---|---|---|---|---|---|
| 42 | cerf | **+13 %** | +22 % | 7,7 / 5,0 % | 0,089 | 0 | 18 % | 3 % | 5 % |
| 1337 | cerf | **+17 %** | +36 % | 7,1 / 4,9 % | 0,082 | 36 sur ≈ 84 | 24 % | 4 % | 6 % |
| 7 | aurochs | +97 % | **−4 %** | 34 / 3,2 % | 0,022 | 0 | 82 % | 37 % | 90 % |
| 2024 | aurochs | +91 % | **−3 %** | 45 / 3,7 % | 0,019 | 0 | 75 % | 28 % | 85 % |

Densités des ans 21-30 (têtes /km² de boîte, avec / sans prédateurs) : cerf dominant 80 / 92 (42), 70 / 84 (1337) ;
aurochs dominant 36 / 35 (7), 38 / 37 (2024) ; l'espèce minoritaire 2,0 / 2,5 et 2,3 / 3,7 (aurochs), 0,1 / 3,4 et
0,5 / 5,4 (cerf). Réussite des attaques sur 30 ans : cerf 18 %, aurochs 2,5-2,8 %.

**Deux régimes, et un troisième fait sans prédateurs** :
1. **Sur la proie dominante**, les prédateurs retiennent les cerfs de 13-17 % (au-dessus du bruit, même sens), sans
   tendance nette d'un bloc de 5 ans à l'autre (42 : 9-29 % ; 1337 : 35 → 14-20 %) ; ils ne touchent pas les aurochs
   (−3 à −4 %, au niveau du bruit), avec 87-103 aurochs pris par an dans la boîte pour ≈ 37 000 têtes.
2. **Sur la proie minoritaire**, l'effet est fort : les cerfs minoritaires tombent à 0,1-0,5 /km² (E 91-97 %, la
   courbe monte de 7-10 % à 93-97 % d'un bloc à l'autre) ; les loups vivent des aurochs (prises sur l'aurochs 28-37 %)
   et chassent les cerfs jusqu'au bout (**compétition apparente**). Les aurochs minoritaires perdent 22-36 %, bruités
   d'un bloc à l'autre (−38 à +42 %) : 26-37 prises par an, ≈ 1 % par an d'une population qui décline déjà.
3. **Sans prédateurs, l'espèce minoritaire disparaît aussi de son propre habitat**, sur 4/4 seeds : les deux espèces
   croissent jusqu'aux ans 8-10 ; quand la dominante sature le fourrage (charge ≈ 1), la minoritaire décline
   (cerfs de 7 : 23,7 /km² à l'an 10 → 2,4 à l'an 30 ; de 2024 : 37 → 3,5 ; aurochs de 42 : 6,4 à l'an 8 → 2,4 ; de
   1337 : 7,2 → 3,5), alors que chaque biome couvre au moins un quart de la boîte. Une **exclusion compétitive** :
   les deux espèces partagent un même fourrage (`share × f`), sans niche propre (le sujet de NIC).

**Prédictions.**
- **P1** (E cerf 0-25 %, positif 4/4) : tenue là où le cerf domine (13 %, 17 %) ; **réfutée** là où il est
  minoritaire (91 %, 97 % > 40 %). « Plus faible qu'à l'an 4 » : 42 oui, 1337 égal.
- **P2** (E aurochs 0-10 %, sous E cerf 4/4) : tenue là où l'aurochs domine (≈ 0) ; **réfutée** là où il est
  minoritaire (22 %, 36 %, au-dessus de E cerf).
- **P3** (prises sur l'aurochs ≈ un tiers des attaques, sous 15 % sur 4/4) : le tiers est un sixième là où le cerf
  domine (3-4 % des prises pour 18-24 % des attaques), près de la moitié là où l'aurochs domine ; **réfutée** sur 7
  (37 % > 30 %) et 2024 (28 %). Les aurochs minoritaires reçoivent 3 à 4 fois leur part des attaques (18-24 % pour 5-6 %
  des têtes) : une prairie ouverte (vue sans borne) contre la forêt (200 m), à vérifier.
- **P4** (prédateurs vivants 4/4, 0,02-0,08 /km²) : vivants 4/4 ; 0,019-0,089, deux seeds juste au-dessus de 0,08 :
  **tenue** (réfutation au-delà de 0,15).

**Table des cas** : le cas « E aurochs ≥ 15 % » est atteint sur 42 et 1337 ; lu comme prévu : pas les lions (42 n'en
a aucun), une densité de prédateurs au haut de la fourchette, et 1 % par an de prises sur une minorité qui décline.
Le cas qui compte n'était pas dans la table : **l'effet des prédateurs dépend de la place de la proie dans la
communauté**, et la communauté elle-même ne tient pas sans eux (point 3).

**Pour la suite de LOU** : (1) à densité réelle, les prédateurs ne tiennent pas les aurochs dominants (prédiction
du 2026-11-25 tenue ; l'écart des aurochs est en amont) ; (2) B0 devra rendre deux effets : 13-17 % sur la proie
dominante et la chute de la minoritaire ; (3) le point 3 est **en amont** des loups : ce que la voie B mesurerait
sur la minoritaire repose sur une exclusion qui ne tient peut-être qu'au fourrage commun.

**Ce que j'ai pu manquer** : une seule boîte par seed, donc le « dominant » se confond avec la seed et la
composition (pas de seed où les deux sont à égalité) ; la part des attaques compte des attaques, pas des groupes
rencontrés (P3 ne départage pas la vue en prairie et la taille des groupes) ; les lions de 1337 chassent-ils autre
chose que les loups ; 30 ans ne disent pas si les aurochs minoritaires de 42 et 1337 s'éteignent ; et l'exclusion
du point 3 peut venir du fourrage commun **ou** d'un habitat que les troupeaux ne gardent pas (un aurochs qui pâture
la forêt), ce que le banc ne départage pas.

## LOU (a) — contre-lecture (contradicteur, 2026-11-26, premier tour)
1. **« Dominante » est une issue, pas une condition** : au jour 5 les aurochs font 26 / 37 / 75 / 73 % des têtes
   (42, 1337, 7, 2024) ; à l'an 10, sur 7 et 2024, les cerfs sont **majoritaires** (23 500 contre 19 600 ; 26 000
   contre 19 900) puis s'effondrent. Classer l'effet des prédateurs par cette étiquette tourne en rond. —
   **Retenu** : on lit « l'espèce qui gagne » et « celle qui perd » ; le départage demande une boîte aux espèces de
   départ échangées (≈ 4 h, Pi).
2. **Les aurochs ne gardent pas leur habitat** : les cerfs restent en forêt (`*_off` 0-0,7 %) ; le gibier pâture vers
   une sonde tirée au hasard, sans regarder le biome (`fauna.rs` l. 2172) ; le domaine de l'aurochs fait 30 km², la
   fille naît contre sa mère ; surtout, **hors habitat `habitat_factor` = 0,6 ≥ `HERD_UPKEEP` = 120/205 ≈ 0,585** :
   un aurochs en forêt à pleine ration se maintient, contre le commentaire (« fond peu à peu et se cantonne à sa
   niche »). — **Retenu, vérifié dans le code** : la borne d'aire « émergente » n'existe pas à pleine ration ; un
   mécanisme faux par construction, en amont des loups et distinct de NIC (des niches par taille). Relevé à ajouter :
   têtes et demande de chaque espèce selon le biome ; test court d'un troupeau d'aurochs seul en forêt.
3. **La maille met en commun** : la demande se compte par maille de 4 km² ; une maille à cheval sur les deux biomes
   fait partager le fourrage sans que personne ne quitte son habitat. — **Retenu** : compter les mailles mixtes du
   disque et la part de l'espèce perdante qui y vit.
4. **La boîte est un disque**, pas le carré vérifié (≈ 10 % des têtes hors du carré ; « un quart de chaque biome » et
   la charge ne sont pas établis pour le disque). — **Retenu**.
5. **E = 22-36 % sur les aurochs perdants est dans le bruit** (−38 à +42 % d'un bloc à l'autre ; 2 seeds par
   régime). — **Retenu** : **non établi** ; un vrai plancher demande deux runs jumelles sans prédateurs.
6. **Les aurochs gagnants vivent sous 4 fois moins de prédateurs** (0,02 contre 0,08-0,09 /km²). — **Retenu** ; la
   conclusion tient par l'arithmétique (≈ 0,25 % des têtes prises par an, même ×4) ; « en amont » nomme aussi le
   facteur 0,6, qui fait entrer la forêt dans la capacité des aurochs au champ (`field::habitat`).
7. **La compétition apparente mesure aussi la règle du plus proche** (aucun choix de proie). — **Retenu, vérifié** :
   les prises par tête de cerf perdant montent de 1 % par an (ans 5-10) à 8-15 % (ans 25-30, seed 7) : la prédation
   pèse de plus en plus sur une proie qui se raréfie.
8. **« Disparaît » est trop fort** (cerfs de 2024 en bon état à l'an 30). — **Retenu en partie** : sans prédateurs, les
   perdants déclinent encore à l'an 30 (cerfs de 7 : 5 850 → 2 420 têtes des ans 21 à 30 ; aurochs de 42 :
   2 840 → 2 420) ; on écrit « décline, sans plancher visible à 30 ans ».

**Ce qui change** : le fait le plus fort de LOU (a) n'est pas un effet des loups ; c'est la coexistence des espèces,
et sa cause la plus probable se lit dans le code (seuil hors habitat au-dessus de l'entretien, pâture aveugle au
biome). L'ordre de la suite est une question à l'utilisateur.

## Décisions de l'utilisateur (2026-11-26, `docs/CADRAGE.md` §36)
1. **L'habitat d'abord** : HAB rouvert (`HAB.md`) avant B0 et la voie B.
2. **Ce qui sépare les espèces est leur régime**, sourcé.
LOU reprend après HAB, à (b) B0 ; la boîte aux espèces échangées et les runs jumelles (contre-lecture, points 1 et 5)
se décideront selon ce que HAB change.

## LOU (b) — la référence de B0 dans le modèle fin (écrit avant, 2026-11-30, `e58d29c`)

**Pourquoi** : B0 juge la voie B contre le modèle fin, sur la même boîte, par l'effet des prédateurs et la pente.
L'effet mesuré en LOU (a) (`748362a`) est périmé : il dépendait de la place de la proie dans une communauté qui ne
tenait pas (exclusion compétitive, point 3). Depuis HAB (a), HAB (b) et HIV-1c, cerfs et aurochs coexistent dans la
boîte sans prédateurs (critère §37.3 8/8, `HIV.md`). La référence se refait sur le modèle en place.

**Banc** : `cap_nature <seed> foret+prairie <années> … 16 boite avecloups [x|echange]`, seeds 42, 7, 1337, 2024,
boîte mixte et échangée, `e58d29c`, le binaire des boîtes de HIV-1c (`out/bin/hiv1c/`) : le bras sans prédateurs existe
au même commit et au même binaire (`out/hiv1c/hiv1c_*.csv`). 30 ans, sauf la boîte échangée de 7 et de 2024, menée à
**45 ans dans les deux bras** (leur transitoire n'est pas fini, pré-mortem point 1) : 10 runs, 4 en parallèle (≈ 14 h).
Régime : celui de LOU (a) (disque de 1 024 km² dont la faune ne sort pas, sans humains ni immigration, j135, une meute
par ≈ 200 km² au jour 0, 40 % de lions en prairie). Les deux boîtes d'une seed partagent le monde et la spirale des
meutes : on compte **4/4 par boîte**, pas 8 boîtes indépendantes (pré-mortem point 4).

**Le bras sans prédateurs, lu avant** (`e58d29c`, ans 21-29) : le rapport cerfs/aurochs **en forêt** est plat sur 42,
7, 1337, 2024 mixte et 42, 1337 échangée (pente du log entre −0,020 et +0,002 par an) ; il **baisse encore** dans la
boîte échangée de 7 (7,9 → 2,3, −0,15 par an) et de 2024 (4,2 → 2,0, −0,10 par an) : les aurochs y gagnent encore la
forêt. En **prairie**, cerfs et aurochs sont presque à égalité sur 42 et 1337 mixte : le critère §37.3 tient à l'an 30
(C3 de HIV-1c), mais pas sur la moyenne des ans 21-29 (cerfs de prairie 9 121 contre 8 464 aurochs sur 42). Le critère
« d'un seul relevé » ne sert donc pas de témoin à L3 (pré-mortem point 2).

**Grandeurs** (`out/lou/lou_b.py`) :
- E = (sans − avec) ÷ sans, par espèce et par biome du sol (`*_off_ground`), sur la moyenne des ans 21-29, par blocs de
  3 ans et, pour les deux boîtes longues, sur les ans 36-44 ;
- les **deux rapports de biome** (cerfs/aurochs en forêt, aurochs/cerfs en prairie), avec et sans, et leur pente ;
- les prédateurs par km² et les lions (part des prédateurs) ;
- le **taux de prise par tête et par an** de chaque espèce (prises ÷ têtes moyennes), qui servira de second compteur à
  B0.

**Plancher de bruit** : l'écart-type relatif des moyennes annuelles des ans 21-29 du bras sans prédateurs, **tendance
retirée** (résidus d'une droite sur le log). Les années sont autocorrélées : ce plancher est un minimum. Règle écrite
avant : un |E| sous **deux fois** le plancher est « non établi » ; une boîte qui en dépend ira, si la décision en
dépend, à deux runs jumelles (cela demande un tirage de faune séparé du monde, absent de `cap_nature` : un ajout et un
rejeu d'abord).

**Prédictions** (4/4 par boîte, sauf mention) :
- **L1** (cerfs, toute la boîte) : E entre **+5 et +30 %**, positif 4/4 dans chaque boîte. Réfutée si E > 50 % sur une
  boîte, ou négatif sur 2 seeds d'une boîte. Issue : E > 30 % → lire la densité de prédateurs (l'autre bout : trop
  nombreux) avant B0.
- **L2** (aurochs, toute la boîte) : E entre **−5 et +15 %**, sous E cerf sur 4/4 par boîte. Réfutée si E > 25 % sur une
  boîte. Issue : lire les prises par espèce et la part des lions.
- **L3** (la coexistence, par les rapports de biome, ans 21-29 ; 36-44 pour les deux boîtes longues) : chaque rapport
  qui est au-dessus de 1 sans prédateurs le reste avec, sur au moins 3/4 par boîte. Les points fragiles : la forêt de 7
  et 2024 mixte (1,6-1,9 sans prédateurs) et la prairie de 42 et 1337 mixte (proche de 1). Réfutée si la forêt bascule
  aux aurochs sur 2 seeds d'une boîte.
- **L4** (prédateurs) : vivants à l'an 30 sur 4/4 par boîte ; 0,02-0,08 /km² aux ans 21-29. Réfutée s'ils s'éteignent
  sur 2 seeds d'une boîte ou dépassent 0,15 /km².
- **L5** (taux de prise par tête et par an) : cerf **2 à 8 %**, aurochs **sous 1 %** (LOU (a) : réussite 18 % contre
  2,5 % ; 87-103 aurochs pris par an pour ≈ 37 000). Réfutée si l'aurochs dépasse 2 % sur une seed.
- **L6** (l'espèce minoritaire de chaque biome : aurochs de forêt, cerfs de prairie ; LOU (a) : E 91-97 % sur la
  minoritaire) : E aurochs de forêt entre **0 et +40 %** ; E cerfs de prairie entre **+10 et +60 %**, plus fort dans la
  boîte échangée de 7 et 2024, où les cerfs vivent surtout en prairie avec les lions. Réfutée si l'une des deux tombe
  de plus de 80 % sur 2 seeds d'une boîte (la chute de LOU (a) revient).

**Seuil de décision** : L3 et L6 tenues → la référence de B0 est fixée ; on passe à la forme de la voie B (questions
à l'utilisateur : meutes au jour 0, dispersion, `daily_predator_immigration`, et les lions dans la voie B). L3 réfutée
ou la chute de L6 revenue (les prédateurs défont la coexistence) → à l'utilisateur avant toute voie B. L1 ou L2
réfutées seules → lire la densité de prédateurs et les prises avant B0, sans rien régler.

**Pré-mortem** (contradicteur, 2026-11-30, un tour) :
1. **Transitoire pas fini dans la fenêtre 21-29 ; la pente manque.** — **Retenu** : pente lue dans le bras sans (plate
   sur 6/8, en baisse sur la boîte échangée de 7 et 2024) ; ces deux boîtes vont à 45 ans dans les deux bras ; pentes
   et blocs de 3 ans dans les grandeurs.
2. **L3 sans témoin sur sa statistique.** — **Retenu** : le critère sur la moyenne ne tient pas sans prédateurs sur 42
   et 1337 mixte ; L3 se juge par rapports de biome, avec contre sans.
3. **Plancher de bruit d'une seule run, autocorrélé.** — **Retenu** : tendance retirée, seuil à deux fois le plancher,
   jumelles si une décision en dépend (le tirage de faune séparé du monde n'existe pas encore).
4. **Témoin valide si binaire identique ; 8 boîtes = 4 mondes.** — **Retenu** : même binaire (aucun ajout avant ce
   banc) ; seuils à 4/4 par boîte.
5. **La minoritaire manque.** — **Retenu** : L6.
6. **Prises par biome du lieu de prise et réponse fonctionnelle par maille.** — **Retenu pour B0, pas pour ce banc** :
   l'instrument sera ajouté avec la voie B, et le bras fin de B0 se refera avec lui (un compteur des deux côtés) ; ici,
   le taux de prise par tête (L5), lisible dans les colonnes actuelles, sans changer de binaire.
7. **Les lions.** — **Retenu** : part des lions relevée par boîte ; la question « la voie B porte-t-elle les lions »
   va à l'utilisateur avec la forme de la voie B.
8. **Prédictions qui ne discriminent pas.** — **Retenu** : L5 devient le taux de prise par tête ; L4 revient à 0,08 ;
   issues écrites pour L1 et L2.

## LOU (b) — référence de B0 mesurée (Pi, `e58d29c`, fini le 2026-12-01 à 5 h 35, heure de Paris ; `out/lou_b/`, `out/lou/lou_b.py`)

Régime : celui écrit plus haut (boîtes de HAB (b), avec prédateurs contre le bras sans de HIV-1c, même binaire ; boîte
échangée de 7 et 2024 à 45 ans dans les deux bras). E = (sans − avec) ÷ sans, moyenne des ans 21-29 (36-44 pour les
deux boîtes longues) ; « aurF » : aurochs de forêt, « cerfP » : cerfs de prairie ; rapports de biome avec / sans.

| boîte | seed | E cerf | E aurochs | bruit cerf / aur | E aurF | E cerfP | forêt cerfs/aurochs | prairie aurochs/cerfs | prédateurs /km² | prises /tête /an, cerf / aur |
|---|---|---|---|---|---|---|---|---|---|---|
| mixte | 42 | **+63 %** | −25 % | 10 / 1 % | **−62 %** | +16 % | **1,26** / 8,47 | 1,19 / 0,93 | 0,072 | 4,7 / 0,99 % |
| mixte | 7 | +6 % | +4 % | 17 / 2 % | −5 % | +2 % | 1,39 / 1,86 | 1,61 / 1,67 | 0,029 | 1,3 / 0,33 % |
| mixte | 1337 | +25 % | +18 % | 6 / 1 % | −11 % | −18 % | 3,22 / 6,75 | **0,61** / 0,98 | 0,108 (42 lions) | 4,9 / 1,59 % |
| mixte | 2024 | −3 % | +2 % | 12 / 1 % | −12 % | −7 % | 1,30 / 1,66 | 1,78 / 1,96 | 0,038 | 2,0 / 0,32 % |
| échangée | 42 | **+60 %** | −20 % | 2 / 1 % | **−69 %** | +5 % | **1,08** / 7,43 | 1,17 / 1,12 | 0,078 | 4,8 / 1,07 % |
| échangée | 7 (36-44) | +1 % | +3 % | 4 / 1 % | −3 % | −3 % | 1,65 / 2,00 | 1,54 / 1,64 | 0,020 | 1,1 / 0,18 % |
| échangée | 1337 | +19 % | +23 % | 7 / 1 % | −11 % | −19 % | 3,77 / 6,78 | **0,56** / 1,01 | 0,103 | 4,6 / 1,49 % |
| échangée | 2024 (36-44) | +11 % | +2 % | 14 / 1 % | −5 % | +8 % | 1,24 / 1,60 | 2,23 / 2,10 | 0,036 | 2,0 / 0,34 % |

(Ans 21-29 pour les deux boîtes longues : 7 : E cerf +16 %, forêt 2,78 / 4,09 ; 2024 : +2 %, 2,97 / 3,17 ; leur rapport de
forêt baisse encore jusqu'à l'an 30, puis se stabilise vers 1,2-2,0.) Prédateurs vivants à la fin sur 8/8.

**Deux régimes, selon la densité de prédateurs, elle-même fixée par la proie** :
1. **Peu de prédateurs** (7, 2024 : 0,02-0,04 /km², là où l'aurochs domine la boîte et ne se laisse presque pas
   prendre, 0,2-0,3 % par tête et par an) : effets sous le bruit ou à peine au-dessus (E cerf −3 à +11 %, E aurochs
   +2 à +4 %).
2. **Beaucoup de prédateurs** (42, 1337 : 0,07-0,11 /km², là où le cerf abonde) : le cerf baisse de 19 à 63 % ; et
   l'autre espèce **gagne le biome du cerf** : les aurochs de forêt **augmentent** de 62-69 % sur 42 (rapport de forêt
   8,5 → 1,26 et 7,4 → 1,08, la forêt au bord du basculement). Sur 1337, ce sont les aurochs de prairie qui baissent
   (−26 à −33 %, prises 1,5-1,6 % par tête et par an), et la prairie bascule aux cerfs (0,98 → 0,61 ; 1,01 → 0,56). Avec
   4,7 % de cerfs pris par an, la baisse de 60 % ne vient pas des seules prises : les aurochs remplissent la forêt que les
   cerfs laissent, et le fourrage manque ensuite aux cerfs (**compétition apparente, puis par le fourrage**).

**Prédictions** :
- **L1** (E cerf +5 à +30 %, positif 4/4 par boîte) : **réfutée** (42 : +63 % et +60 %, au-dessus de 50 % ; 2024 mixte
  −3 %). Issue écrite : la densité de prédateurs est lue : 42 à 0,072-0,078 /km², **dans** la fourchette de terrain ;
  ce n'est pas « trop de loups », c'est le report des aurochs sur la forêt.
- **L2** (E aurochs −5 à +15 %) : hors fourchette sur 42 (−25 %, −20 % : les aurochs **gagnent**) et 1337 (+18 %,
  +23 %), sans franchir la réfutation (25 %) ; sous E cerf sauf 1337 échangée. Pas tenue.
- **L3** (les rapports de biome restent du même côté) : **tenue** en forêt (8/8, mais 1,08 et 1,26 sur 42) ; en prairie,
  la boîte échangée de 1337 bascule (1,01 → 0,56 ; sans prédateurs elle était à égalité) ; 3/4 dans la boîte échangée.
- **L4** (vivants 4/4 ; 0,02-0,08 /km²) : vivants 8/8 ; 1337 au-dessus (0,103-0,108), sous la réfutation (0,15).
- **L5** (prises par tête et par an : cerf 2-8 %, aurochs sous 1 %) : cerf 1,0-4,9 % (sous 2 % sur 7 et 2024) ; aurochs
  au-dessus de 1 % sur 42 et 1337 (1,0-1,6 %), sous la réfutation (2 %). Pas tenue aux deux bouts.
- **L6** (la minoritaire de chaque biome) : la chute de LOU (a) **ne revient pas** (aucune baisse au-delà de 19 %) ; mais
  le sens est faux pour les aurochs de forêt : les prédateurs les **font croître** (−3 à −69 % d'E), au lieu de les
  abaisser de 0 à 40 %.

**Seuil** : L3 tenue (la forêt reste aux cerfs partout), la chute de L6 ne revient pas → la référence de B0 est fixée ;
L1 réfutée → densité et prises lues (ci-dessus), rien n'est réglé. Ce que B0 devra rendre : **les deux régimes** (effet
nul sous 0,04 /km², effet fort et report des aurochs sur la forêt vers 0,07-0,11 /km²), et la densité de prédateurs
fixée par la proie.

**Ce que j'ai pu manquer** : une seule run par seed, et la densité de prédateurs se confond avec la seed (deux seeds de
chaque régime) ; la forêt de 42 à 1,08 est au bord, et 30 ans ne disent pas si elle bascule ; les prises sont comptées
par espèce, pas par biome du lieu de prise ; la boîte mixte de 1337 a des lions (42 en moyenne), l'échangée aucun, et
les deux disent la même chose (les lions ne font pas le résultat) ; le choix de la proie selon le gain manque toujours
(la meute prend le plus proche), ce qui pèse sur la part des aurochs pris.

**Contre-lecture** (contradicteur, 2026-12-01, un tour ; mesures gratuites dans les mêmes CSV, `e58d29c`) :
1. **« La baisse ne vient pas des seules prises » est déduit.** — **Retenu, mesuré** : sur 42, les cerfs avec prédateurs
   sont **moins** nourris (satiété chez eux 0,67 contre 0,74 ; échangée 0,66 contre 0,73) et les aurochs mangent plus en
   forêt (+48 % et +30 % de kilos) : deux compteurs dans le même sens, la compétition par le fourrage joue sur 42. Sur
   1337, satiété égale (0,58 / 0,58), condition un peu meilleure : là, les prises seules suffisent. Mécanisme établi sur
   42, pas sur 1337. La boîte à cerfs seuls (≈ 8 h) n'est pas lancée : les deux compteurs départagent déjà.
2. **« Deux régimes selon la densité » n'est pas monotone** (1337 a plus de prédateurs que 42 et un effet trois fois
   moindre ; les aurochs gagnent sur 42 et perdent sur 1337). — **Retenu** : la lecture devient « l'effet dépend de la
   seed (le monde de la boîte) » ; « deux régimes » est retiré comme loi ; 2 mondes par cas, sous la règle 7.
3. **« Densité fixée par la proie » non isolée du départ.** — **Retenu en partie** : meutes en même état partout
   (condition 0,83-0,87, 1,0-2,1 jours de viande, 10-14 prises par prédateur et par an) ; la différence passe par les
   jeunes (39-59 sur 42 et 1337 contre 10-20 sur 7 et 2024). Compatible avec une densité tenue par la proie ; le départ à
   deux densités (≈ 4 runs) n'est pas lancé.
4. **Bruit et E pas sur la même statistique.** — **Retenu, recalculé** sur le relevé de fin d'an : cerfs 2-12 %, aurochs
   1-4 %. Non établis (sous 2 fois le bruit) : E cerf de 7 mixte (+6 %), 2024 mixte (−3 %), 2024 et 7 échangées (+11 %,
   +1 %). Établis : 42 (cerfs, aurochs), 1337 (cerfs, aurochs).
5. **Ce que B0 devra rendre est mal posé** (états finaux chaotiques, densité de prédateurs non appariée). — **Retenu** :
   B0 se jugera d'abord sur le **mécanisme** (réponse fonctionnelle : prises par prédateur selon la densité de proies par
   maille ; réponse numérique : jeunes et morts des meutes selon les prises), avec l'instrument par maille dans les deux
   modèles ; le signe de E vient ensuite, tolérance écrite avant.
6. **« Le plus proche » ne se traduit pas dans un compte.** — **Retenu** : la règle de choix de la proie de la voie B
   s'écrit avant B0, avec l'écart prédit sur la part des aurochs pris.
7. **La référence repose sur le partage au prorata de la demande**, ouvert (§40.2), qui est le canal de la compétition par
   le fourrage (point 1 : il joue sur 42). — **Retenu** : juger B0 sur le mécanisme (point 5) rend la référence
   indépendante du partage ; l'ordre (voie B ou partage d'abord) va à l'utilisateur.
8. **Horizon** : le rapport de forêt avec prédateurs baisse encore. — **Retenu, mesuré** (blocs de 3 ans, ans 18-29) :
   42 mixte 1,83 → 1,10, 42 échangée ≈ 1,1 plat, 2024 échangée 2,30 → 1,03 à l'an 45 ; ailleurs ≥ 1,2. **L3 tient à un
   fil** : la forêt peut basculer aux aurochs au-delà de l'horizon sur 42 et 2024.

## Décisions de l'utilisateur (2026-12-01, `docs/CADRAGE.md` §41)
1. **La voie B maintenant, jugée au mécanisme** (réponses fonctionnelle et numérique, même instrument dans les deux
   modèles ; le signe de E ensuite, tolérance écrite avant) ; le partage du fourrage et le choix de la proie après.
2. **Loups et lions** dans la voie B.
3. **Meutes au jour 0 posées selon les proies** (une par ≈ 200 km², au prorata du gibier).

**Prochain pas : LOU (c)** — lire le code (`pack_tick`, la chasse, `daily_predator_immigration`, le rejeu du champ
`field.rs`), écrire la forme de la voie B (déplacement de maille en maille, rencontre dans le compte, règle de choix de
la proie et écart prédit sur la part des aurochs, sort de l'immigration, passage d'une meute du champ à la zone
vivante), l'instrument par maille (prises par prédateur selon la densité de proies ; jeunes et morts des meutes) en
commit d'observation seule avec rejeu T0 identique, puis B0.

## LOU (c) — lecture du code et forme de la voie B (2026-12-01, `main` `86e8be7`)

**Ce que fait le code** (`fauna.rs` `update_packs` l. 3087-3330, `pack_tick` l. 1755, `sim/champ.rs`, `field.rs`) :
- Une meute vit partout (rien ne la retire hors des mailles vivantes) ; à chaque tick (une heure), si l'estomac est vide
  et la carcasse finie, elle regarde **en un point** les troupeaux discrets de son territoire (plus proches de son centre
  que de tout autre) : vus à 0,4 km en terrain ouvert, à 0,2 km sous couvert plus 0,4 km dans un cône de 45° sous le vent
  (`perceives`). Le plus proche est attaqué dans le même tick (rayon d'attaque 0,5 km > odorat 0,4 km) : une attaque par
  rencontre, réussie avec `attack_success` (taille de la meute, espèce de la proie), une bête entière. Sinon elle erre à
  0,75 km par tick, ramenée vers son centre au-delà de 8 km. Les lions suivent les mêmes lois que les loups (seule leur
  dangerosité pour l'humain diffère).
- Loin des humains, les mailles dormantes n'ont **pas de troupeaux discrets** : un compte par espèce (`Dormant::herds`),
  rejoué à minuit jusqu'à la veille. Une meute qui y erre ne voit rien et meurt de faim ; les meutes ne naissent que par
  `daily_predator_immigration` (6 % par jour, près d'un troupeau discret, donc près des humains) et par la dispersion.
- **Défaut trouvé** : la dispersion pose les jeunes à 16-40 km sans regarder le sol ; sur l'île, une meute fille posée en
  mer ne peut plus bouger (`pursue` refuse l'eau) et meurt de faim. Le commentaire donne 16-40 km « parce que le monde
  simulé autour des humains est plus petit » (réel : 80-160 km) ; le domaine fait maintenant 200 km.

**Forme proposée** (un seul chemin de code : la meute regarde les troupeaux discrets si sa maille est vivante, le compte
sinon ; près des humains, rien ne change) :
1. **Rencontre dans un compte** : la même vérification en un point que le modèle fin, en espérance. Chaque tick, une meute
   affamée dans une maille dormante de son territoire (centre de la maille plus proche de son centre que de tout autre)
   rencontre au moins un groupe avec la probabilité `1 − exp(−G · A)`, `G` les groupes par km² de la maille (toutes
   espèces), `A` l'aire vue au même instant par `perceives` : π · 0,4² = 0,50 km² à découvert ; π · 0,2² + ¼ de
   l'anneau 0,2-0,4 = 0,22 km² sous couvert un jour de vent, 0,13 km² sans vent. Aucune constante nouvelle sauf la
   taille des groupes (question 1).
2. **Choix de la proie** : le plus proche, sans regarder l'espèce, se traduit par un tirage au prorata des groupes de
   chaque espèce dans la maille. Écart prédit sur la part des aurochs attaqués : nul si les groupes des deux espèces
   sont mêlés dans la maille ; le modèle fin les sépare un peu (chacun pâture chez lui, HAB (a)) ; prédiction : part des
   aurochs en voie B égale à celle du fin à ±5 points dans la boîte mixte.
3. **L'attaque** : inchangée (`attack_success`, une bête, `tested` remplacé par « une attaque par tick »). La prise
   retire une tête du compte (jeunes et naissances à venir au prorata, comme `apply_kills`) ; le compte, au soir de la
   veille, rejoue le jour suivant sans elle.
4. **Errance** : inchangée (cap qui dérive, retour au centre au-delà de 8 km) ; pas de poursuite dans un compte.
5. **Au jour 0** (décision §41.3) : une meute de `PACK_START` par ≈ 200 km² de terre, sites tirés au prorata des têtes
   de gibier des mailles, espèce par `predator_for_biome` (lions à 40 % en prairie, steppe, savane, désert chaud).
6. **Immigration** : retirée quand un domaine est posé (l'île n'a pas d'ailleurs ; jour 0 et dispersion font les
   meutes) ; gardée sans domaine (tests, anciennes scènes) (question 2).
7. **Ordre des étapes** (règle 4) : (i) l'instrument, observation seule, rejeu T0 identique ; (ii) la boîte en comptes
   pour B0 (exemple seulement) ; (iii) la rencontre dans un compte ; B0 ; (iv) l'île : jour 0, immigration, dispersion
   sur la terre (question 3), chacune en commit à part.

**Instrument** (les deux modèles, même calcul) : à chaque tick de meute affamée, la maille où elle est, ses têtes et ses
groupes par km² et par espèce ; rencontre, espèce attaquée, prise. Rangé par classe de densité de groupes : ticks
affamés, rencontres, attaques et prises par espèce (réponse fonctionnelle). Par meute et par an : prises par loup,
naissances, morts de fond et de faim, dispersants (réponse numérique).

**Prédiction, écrite avant** : aux densités de la boîte (≈ 15 groupes de cerfs par km² à découvert, ≈ 4 sous couvert),
la rencontre est presque certaine à chaque tick (`1 − exp(−7,5)`, `1 − exp(−0,8 à −1,9)` sous couvert) : une meute de
cinq attend surtout de digérer (≈ 5 attaques par cerf tué). Les prises par loup et par an en voie B seront donc celles
du fin à ±15 % ; la formule de rencontre (pré-mortem, point 7) ne décide qu'**en dessous d'≈ 2 groupes /km²**, là où le
fin a peu d'échantillons. Ce qui pourra séparer les deux modèles : la fuite et les troupeaux épuisés (repris plusieurs
fois de suite dans le fin), les groupes rassemblés sur la meilleure pâture, la taille des groupes. Réfutée si l'écart
des prises par loup dépasse 25 % sur 2 seeds sur 4.

## Décisions de l'utilisateur (2026-12-01, `docs/CADRAGE.md` §42)
1. **Groupes d'un compte** : la taille moyenne produite par le modèle fin, par espèce, relevée par l'instrument (i) et
   figée avant B0.
2. **Immigration retirée** quand un domaine est posé.
3. **Dispersion sur la terre ferme**, 16-40 km gardés, en étape à part (iv) ; la distance réelle plus tard.

**Prochain pas** : (i) l'instrument, observation seule, T0 identique.

## LOU (c) (i) — l'instrument et la référence du modèle fin (écrit avant, 2026-12-01, `195db98`)

**Code** (`195db98`, observation seule) : `fauna::PackResponse` (`Sim::pack_response`, `None` par défaut, hors T0) ;
réponse fonctionnelle par (vue, classe de densité de groupes de la maille de la meute) : ticks affamés, proie tenue,
proie trouvée ce tick, attaques et prises par espèce, groupes et têtes par km² par espèce ; réponse numérique par
(meute, an) : loups·jours, prises, viande, naissances, morts de fond et de faim, dispersants ; taille des groupes
sauvages par (espèce, couvert). `pack_tick_obs` rend ce que fait `pack_tick` au même calcul. Test
`l_instrument_des_meutes_ne_change_rien_et_concorde` : trajectoire identique allumé ou non, attaques et prises égales à
`HuntFlows`, bilan de chaque meute (début + nés − morts − dispersants = fin) à 10⁻³. Banc : `CAIRN_REPONSE=<préfixe>`
sur `cap_nature`. Rejeu T0 identique 9/9 (Pi, `195db98`).

**Mesure** : les 4 boîtes mixtes de LOU (b) (seeds 42, 7, 1337, 2024, 30 ans ; lancée à `9076221`, voir l'essai), instrument allumé ; Pi, 4 en
parallèle, ≈ 3 h 30-4 h.

**Prédictions** :
- **R0** : le CSV de chaque boîte est identique au bit près à `out/lou_b/loub_mixte_<seed>.csv` (`e58d29c`) ; sinon
  l'instrument touche le monde.
- **R1** (taille des groupes, têtes ÷ groupes, ans 21-29) : cerfs 2,5-4 sous couvert, aurochs 3-6 à découvert. Réfutée
  hors de 2-8.
- **R2** (ce que la rencontre en espérance devra rendre) : parmi les ticks affamés sans proie tenue, la part où une proie
  est trouvée, comparée à `1 − exp(−G · A)` (A = 0,50 km² à découvert, 0,22 sous couvert un jour de vent, 0,13 sans
  vent ; G la moyenne de la classe) : rapport mesuré ÷ formule entre 0,7 et 1,1 dans chaque classe d'au moins 1 000
  ticks ; plus bas sous couvert qu'à découvert (les groupes se rassemblent sur la pâture, la maille n'est pas
  uniforme). Réfutée sous 0,5 dans une classe. Issue : sous 0,7, la rencontre en espérance surestime ; la voie B
  donnerait plus de prises au même gibier, à corriger par la structure (pas par un facteur) avant B0.
- **R3** (réponse numérique) : 10-14 prises par loup et par an (LOU (b) : 10-14) ; naissances par meute et par an ≤ 4,8.

**Essai d'un an** (Pi, `b418b7d`, boîte mixte 42, `out/lou_c/essai/`) : T0 identique 9/9 ; CSV identique avec et sans
instrument, et identique au début de `loub_mixte_42.csv` (R0 en partie) ; surcoût 158 s contre 153 s. (`195db98` lisait
le biome au générateur pour chaque troupeau et chaque heure : 5 825 s pour l'an 1, mesuré ; corrigé en `b418b7d`.)
Premier signal, un an, une seed : parmi les ticks affamés, la part où une proie est trouvée est **0,12-0,34** là où
`1 − exp(−G · A)` donne 0,55-0,97 (rapport 0,15-0,37 dans les classes de plus de 500 ticks) ; jamais de proie tenue
(l'attaque suit la perception dans le même tick) ; groupes : cerfs 2,1 à découvert, 3,0 sous couvert ; aurochs 2,8 à
découvert, 1,8 sous couvert ; 15 prises par loup et par an. Si les 30 ans le confirment, **R2 est réfutée** : la
rencontre en espérance sur une maille uniforme donnerait 3 à 7 fois trop de rencontres. Autres explications à séparer
avant la run longue : les troupeaux fuient la meute (ils la sentent de plus loin qu'elle ne les sent), la meute erre là
où le gibier est rare dans sa maille, le territoire et la proie déjà testée. D'où, ajoutés à l'instrument : par tick
affamé, les troupeaux à moins de 0,4 km et ceux perçus, sans regarder le territoire ni la proie testée.

## LOU (c) (i) — référence du modèle fin mesurée (Pi, `9076221`, fini le 2026-12-01 vers 15 h, heure de Paris ; `out/lou_c/`, `out/lou/lou_c.py`)

Régime : les 4 boîtes mixtes de LOU (b) (1 024 km², sans humains, j135, 30 ans), instrument allumé ; ans 21-29, les 4
seeds sommées (≈ 1,2 M ticks de meute affamée) ; ans 1-5 pour l'autre bout (peu de meutes). Vue : découvert (0),
couvert venté (1), couvert calme (2) ; G : groupes par km² de la maille de la meute.

| vue | G /km² | ticks affamés | trouvé | `1 − exp(−G·A)` | rapport | troupeaux à < 0,4 km | G · π · 0,4² | rapport | trouvé ÷ ≥ 1 perçu |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 1,3 | 28 689 | 0,23 | 0,49 | 0,47 | 0,66 | 0,68 | 0,97 | 0,57 |
| 0 | 2,9 | 43 379 | 0,21 | 0,76 | 0,28 | 0,80 | 1,45 | 0,55 | 0,50 |
| 0 | 6,1 | 146 605 | 0,20 | 0,95 | 0,21 | 0,57 | 3,04 | **0,19** | 0,56 |
| 0 | 10,4 | 160 453 | 0,26 | 0,99 | 0,26 | 0,75 | 5,23 | **0,14** | 0,61 |
| 1 | 2,9 | 129 287 | 0,21 | 0,47 | 0,44 | 1,31 | 1,44 | 0,91 | 0,49 |
| 1 | 5,9 | 272 456 | 0,29 | 0,72 | 0,40 | 1,99 | 2,94 | 0,67 | 0,51 |
| 1 | 10,1 | 178 353 | 0,40 | 0,89 | 0,45 | 3,20 | 5,06 | 0,63 | 0,52 |
| 2 | 5,9 | 18 877 | 0,11 | 0,54 | 0,21 | 2,28 | 2,96 | 0,77 | 0,51 |
| 2 | 10,2 | 13 938 | 0,16 | 0,74 | 0,21 | 3,93 | 5,13 | 0,77 | 0,46 |

- **R0 tenue** : CSV identiques au bit près à `loub_mixte_*.csv` (4/4) ; T0 identique 9/9.
- **R1 tenue en partie** (taille des groupes, ans 21-29) : cerfs 3,7-5,6 sous couvert (au-dessus de 2,5-4 sur 1337 et
  42), 4,3-6,6 à découvert ; aurochs 4,6-5,3 à découvert, 2,9-3,3 sous couvert ; dans 2-8. Ans 1-5 : 2,1-3,4.
- **R2 réfutée** : rapport trouvé ÷ formule 0,21-0,47 dans toutes les classes de G ≥ 1,3 (sous 0,5 dans la plupart).
  Trois causes séparées par l'instrument :
  1. **À découvert, le disque autour de la meute affamée est vide** : 0,6-0,8 troupeau à moins de 0,4 km **quelle que
     soit la densité** (G de 1,3 à 17), contre 0,7 à 8,6 attendus ; le rapport tombe à 0,11-0,19 au-dessus de 6
     groupes /km². Sous couvert, 0,6-0,9. Lecture : les troupeaux sentent la meute de plus loin qu'elle ne les sent
     à découvert (vue au rayon de l'espèce, 0,4-1 km, contre 0,4 km pour la meute) et fuient ; sous couvert, les
     deux portées se valent (200 m). Le gibier fait le vide autour du prédateur, et la réponse fonctionnelle à
     découvert est **plate** : 0,20-0,26 proie trouvée par heure affamée de G = 0,25 à 17.
  2. **La moitié des ticks où un troupeau est perçu ne donnent pas de proie** (0,46-0,61) : troupeau d'une autre meute
     (territoire) ou attaqué à l'instant ; 0,15-0,35 seulement aux ans 1-5, quand les meutes sont peu nombreuses.
  3. Sous couvert un jour calme, l'aire vue est petite (0,13 km²) : ≥ 1 troupeau perçu dans 14-34 % des ticks.
- **R3 tenue** : 10,5-12,9 prises par loup et par an ; 0,6-0,9 naissance par loup et par an. La faim tue plus de loups
  que le fond (0,27-0,52 contre 0,26 par loup et par an).

**Ce que cela change pour la voie B** : une rencontre en espérance sur une maille uniforme donnerait 2 à 5 fois plus de
proies trouvées que le modèle fin au même gibier, surtout à découvert. Ce qui manque au compte, c'est la fuite (le gibier
qui détecte le premier) et le territoire ; les deux sont des mécanismes du modèle fin, pas des facteurs.

## Débat (2026-12-01, contre-lecture de LOU (c) (i), un tour)
1. **« Le gibier sent la meute de plus loin et fuit » : l'aurochs a la même portée que la meute (0,4 km) et il est
   appauvri aussi ; l'ordre des pas donne au troupeau le premier regard** (la meute regarde la photo puis se déplace ;
   les troupeaux réagissent à sa nouvelle position avant qu'elle regarde de nouveau). — **Retenu, mesuré** (gratuit,
   ans 21-29, découvert, classes 4-7, par seed) : attaques par heure affamée ÷ `1 − exp(−g · 0,5)` de l'espèce : cerf
   (rayon d'alerte 0,7 km) **0,03-0,11** au-dessus d'1 groupe /km², aurochs (0,4 km) **0,14-0,40**, même sens 4/4.
   La portée joue (le cerf 3 à 6 fois plus appauvri) **et** l'aurochs, à portée égale, l'est encore : compatible avec
   l'ordre des pas, à démontrer par un test. Les rayons d'alerte (cerf 0,7, aurochs 0,4, gazelle 1 km) sont sans source.
2. **Le disque a un plancher constant (0,5-0,8 troupeau) même dans une maille sans groupe** : G de la maille est la
   mauvaise échelle (débord sur les mailles voisines, troupeaux essoufflés, troupeaux qui arrivent en fuyant). —
   **Retenu** : profil en anneaux autour des meutes affamées, repues et de points au hasard, pour la prochaine mesure.
3. **Les heures affamées surreprésentent les lieux vides** (la meute qui trouve vite sort de la faim ; la meute qui
   digère reste sur place et fait fuir). — **Retenu** : rang du tick dans la série affamée, même mesure que 2.
4. **La moitié perdue tient au territoire, et l'errance bornée à 8 km fixes quelle que soit la densité des meutes
   serait un défaut voisin.** — **Retenu, mesuré** (gratuit) : la part perdue suit le nombre de loups, 4/4 dans le même
   sens (42 : 0,29 à 29 loups·ans → 0,50-0,56 à 80-93 ; 1337 : 0,33 à 40 → 0,55 à 119 ; 2024 : 0,25 à 18 → 0,46 à 42 ;
   7 : 0,20-0,35 à 8-41). Une meute réelle reste dans son territoire, qui rétrécit quand les meutes se serrent.
5. **« 2 à 5 fois plus de proies trouvées » n'est pas « 2 à 5 fois plus de prises »** : la digestion borne les prises
   (R3 tient) ; la rencontre ne joue que par le temps passé affamé et la mort de faim. — **Retenu** : B0 se jugera sur
   les prises et la faim par loup, seed par seed.
6. **Agrégat sur 4 seeds et toutes saisons ; G compte les cerfs de la forêt voisine.** — **Retenu** : tableau par seed
   (fait pour les points 1 et 4) ; régime de la boîte ≠ celui de l'île (densité des meutes).
7. **Le taux de réussite pris au terrain (Mech 1966 : 6 tués sur 77 orignaux testés) contient déjà les fuites de la
   proie** ; la fuite avant rencontre les compte peut-être une seconde fois. — **Question à l'utilisateur.**

**Ce qui change** : la voie B ne peut pas recopier le modèle fin tel quel sans recopier deux défauts probables (le
premier regard donné au troupeau par l'ordre des pas ; l'errance qui sort du territoire). Ce sont des mécanismes en
amont de B0 (règle 9.2).

## Décisions de l'utilisateur (2026-12-01, `docs/CADRAGE.md` §43)
1. **Le modèle fin d'abord** : (c1) la rencontre à portée égale ne dépend plus de l'ordre des pas ; (c2) l'errance reste
   dans le territoire, qui rétrécit quand les meutes se serrent ; chacune avec test vu échouer et mesure ; puis la
   référence refaite (avec le profil en anneaux et le rang du tick affamé, débat points 2-3), puis B0.
2. **La fuite à distance gardée et sourcée** (distances d'alerte face au loup ; rencontres par loup et par jour).

**Prochain pas** : les sources (sourceur) ; puis (c1), lecture fine de l'ordre des pas et test de reproduction.

## LOU (c1) — la rencontre à portée égale (2026-12-01)

**Lecture** (`sim.rs` `step`, `sim/faune.rs`) : la meute cherche sa proie sur la photo du début du tick
(`pas_meutes`), puis se déplace ; `pas_menaces` donnait ensuite aux troupeaux la position des meutes **après** ce pas.
Un troupeau que la meute approche la voit donc à sa nouvelle place avant qu'elle regarde de nouveau, et fuit : à portée
égale (aurochs 0,4 km, meute 0,4 km), le troupeau a toujours le premier regard quand c'est la meute qui s'approche.
**Défaut par construction** (référence : la réalité, où deux portées égales détectent ensemble).

**Correctif** : `pas_menaces` lit les meutes sur la photo du début du tick, celle que la meute a regardée. Les menaces
humaines ne changent pas (même défaut probable pour le chasseur humain, qui agit au pas 2 avant que les troupeaux
réagissent : **voisin à lire**, il touche les prises des humains). Test `a_portee_egale_la_meute_qui_approche_rencontre_l_aurochs`
(sim.rs) : aurochs à 0,7 km d'une meute qui marche droit sur lui, à découvert ; **vu échouer avant** (3 heures
affamées, aucune attaque), passe après. Trouvé au passage : `Rangeland::spring` au jour 0 calcule `day.wrapping_sub(1)`,
qui déborde en debug (en release, un jour faux au seul jour 0) ; préexistant, non corrigé.

**Mesure** (un changement : c1 seul) : les 4 boîtes mixtes, 30 ans, instrument allumé, contre la référence de `9076221`.
**Prédictions** (écrites avant ; ans 21-29, découvert, classes 4-7, par seed) :
- **C1a** : aurochs, attaques par heure affamée ÷ `1 − exp(−g · 0,5)` passe de 0,14-0,40 à **≥ 0,5**, 4/4. Réfutée si
  sous 0,3 sur 2 seeds : il resterait un autre appauvrissement à portée égale (débat, points 2-3).
- **C1b** : cerf (alerte 0,7 km) reste **sous 0,3** : le cerf voit la meute de plus loin, c'est la portée.
- **C1c** : prises par loup et par an à ±15 % de la référence (la digestion borne) ; morts de faim par loup en baisse
  (0,27-0,52 → plus bas) ; prédateurs par km² en hausse de 10 à 50 %.
- **C1d** : la part des aurochs dans les attaques monte, 4/4.

## LOU (c2) — l'errance dans le territoire (2026-12-01)

**Lecture** (`update_packs`, errance) : une meute ne chasse que les troupeaux de son territoire (plus proches de son
centre que de tout autre, `owns`), mais son errance n'était bornée qu'à 8 km de son centre, quel que soit le voisin.
Dans les boîtes (≈ 20 meutes sur 1 024 km², territoires de ≈ 4 km de rayon), elle passait une bonne part de son temps
chez les autres, à ignorer toute proie (part des troupeaux perçus perdue : 0,25-0,35 avec peu de loups, 0,45-0,56 avec
beaucoup, 4/4). **Défaut par construction** (référence : la réalité, où une meute reste dans son territoire et où le
territoire rétrécit quand les ongulés abondent, Jędrzejewski 2007, Kittle 2015, `SOURCES.md`).

**Correctif** : un pas d'errance qui la mènerait hors de son territoire la fait tourner vers son centre, comme au-delà de
8 km ; les 8 km ne bornent plus qu'une meute seule. Aucune constante nouvelle. Test `une_meute_erre_dans_son_territoire`
(deux meutes affamées sans gibier, centres à 6 km) : **31 % des heures chez la voisine avant** ; 9 % avec un retour une
fois dehors (essai : la meute franchit d'un pas puis revient) ; sous 5 % quand le pas est testé avant d'être fait.

**Mesure** (c2 seul, après c1) : les 4 boîtes mixtes, 30 ans, contre (c1). **Prédictions** (ans 21-29, par seed) :
- **C2a** : la part perdue (1 − trouvé ÷ ≥ 1 perçu) tombe sous 0,25 (de 0,45-0,56 sur 42 et 1337), 4/4 ; elle ne suit
  plus le nombre de loups.
- **C2b** : proies trouvées par heure affamée en hausse de 20 à 80 % ; prises par loup à ±15 % (la digestion borne) ;
  morts de faim par loup en baisse ; prédateurs par km² en hausse.
- **C2c** : la taille moyenne d'un territoire (1 024 km² ÷ meutes) reste dans 30-300 km².

## LOU (c1) — mesuré (Pi, `8870a11`, fini le 2026-12-01 vers 22 h, heure de Paris ; `out/lou_c1/`, `out/lou/lou_c_cmp.py`)

T0 diffère dès le jour 1 sur les 9 scènes (attendu : changement de comportement ; à refiger à la clôture). Boîtes
mixtes, ans 21-29, contre la référence (`9076221`, CSV identiques à LOU (b)) :

| seed | trouvé / heure affamée | perdu (territoire) | rapport cerf | rapport aurochs | part des aurochs attaqués | prédateurs /km² | prises / loup / an | faim / loup / an | E cerf | E aurochs |
|---|---|---|---|---|---|---|---|---|---|---|
| 42 | 0,231 → 0,250 | 0,48 → 0,56 | 0,05 → 0,11 | 0,22 → 0,21 | 0,60 → 0,59 | 0,072 → 0,110 | 11,8 → 12,1 | 0,44 → 0,40 | +61 → +60 % | −25 → −12 % |
| 7 | 0,284 → 0,289 | 0,28 → 0,49 | 0,04 → 0,09 | 0,29 → 0,30 | 0,74 → 0,78 | 0,029 → **0,089** | 10,5 → 9,5 | 0,27 → 0,31 | +5 → **+38 %** | +3 → +7 % |
| 1337 | 0,221 → 0,213 | 0,53 → 0,63 | 0,07 → 0,12 | 0,18 → 0,15 | 0,50 → 0,45 | 0,108 → 0,145 | 12,9 → 13,8 | 0,52 → 0,50 | +26 → +34 % | +20 → +46 % |
| 2024 | 0,258 → 0,283 | 0,44 → 0,53 | 0,04 → 0,09 | 0,31 → 0,28 | 0,63 → 0,75 | 0,038 → **0,112** | 11,9 → 9,8 | 0,29 → 0,33 | −1 → **+23 %** | +2 → +5 % |

(« Rapport » : attaques par heure affamée ÷ `1 − exp(−g · 0,5)` de l'espèce, découvert, classes 4-7.)

- **C1a réfutée** : le rapport des aurochs ne bouge pas (0,15-0,30 ; sous 0,3 sur 42 et 1337). L'ordre des pas
  n'était pas ce qui vidait le disque à portée égale : il reste un autre appauvrissement (débat, points 2-3 : où est la
  meute quand elle a faim, le plancher du disque, la maille comme échelle), à lire par le profil en anneaux.
- **C1b tenue** : le cerf reste sous 0,3 (0,09-0,12), mais le rapport **double** 4/4 : pour le cerf, l'ordre des pas
  comptait.
- **C1c réfutée en partie** : prises par loup dans ±15 % sur 3 seeds (2024 : −18 %) ; morts de faim **inchangées**
  (pas de baisse) ; prédateurs **×1,3 à ×3,1** (prédit +10 à +50 %), jusqu'à 0,145 /km² (au-dessus du terrain,
  0,02-0,08 ; sous la réfutation de L4, 0,15).
- **C1d réfutée** : part des aurochs attaqués +0,04 et +0,12 sur 7 et 2024, −0,01 et −0,05 sur 42 et 1337.
- **Ce que (c1) change au monde** : les « deux régimes » de LOU (b) disparaissent ; partout 0,09-0,15 prédateur /km²
  et des cerfs abaissés de 23 à 60 % ; les aurochs de 42 ne gagnent plus que 12 % (25 % avant). Le nombre de prédateurs a
  bondi là où il était bas (7, 2024) : ce sont des lions (ci-dessous). La part perdue au territoire monte avec les meutes (0,49-0,63) : c'est (c2), en cours.

**Les prédateurs en plus sont des lions** (lu dans `#n`, ans 21-29, meutes·ans par espèce) : sur 7 et 2024, aucune
meute de lions dans la référence, 142 et 213 meutes·ans de lions avec (c1) ; sur 42, des loups seulement ; sur 1337,
loups en hausse (157 → 251), lions stables. Par loup, rien ne change (naissances 0,60-0,91, faim 0,27-0,52, viande
3,5-4,1 kg par jour, 4/4 à 10 % près). Le bond de 7 et 2024 est un **effet de fondation** : les lignées de lions
posées au jour 0 survivent au démarrage quand elles trouvent leur proie à portée égale.

**Ce que j'ai pu manquer** : une run par seed (la survie d'une lignée de lions au démarrage est un tirage) ; la densité de 0,145 /km² se compare à des populations de terrain tenues par moins de proies.

## LOU (c2) — mesuré (Pi, `6171f19`, fini le 2026-12-02 vers 2 h, heure de Paris ; `out/lou_c2/`)

Boîtes mixtes, ans 21-29, (c1) → (c2) :

| seed | perdu (territoire) | trouvé / heure affamée | rapport cerf / aurochs | meutes·ans par an | territoire moyen | prédateurs /km² | lions (meutes·ans) | prises / loup / an | faim / loup / an | E cerf | E aurochs |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 42 | 0,56 → 0,17 | 0,250 → 0,272 | 0,11 / 0,21 → 0,18 / 0,27 | 27,9 → 68,2 | **15 km²** | 0,110 → **0,269** | 0 | 12,1 → 14,2 | 0,40 → 0,51 | +60 → +53 % | −12 → +32 % |
| 7 | 0,49 → 0,10 | 0,289 → 0,334 | 0,09 / 0,30 → 0,08 / 0,46 | 23,3 → 78,3 | **13 km²** | 0,089 → **0,293** | 142 → 340 | 9,5 → 6,1 | 0,31 → 0,37 | +38 → **+82 %** | +7 → +4 % |
| 1337 | 0,63 → 0,18 | 0,213 → 0,251 | 0,12 / 0,15 → 0,19 / 0,30 | 38,2 → 89,1 | **11 km²** | 0,145 → **0,338** | 93 → 524 | 13,8 → 12,6 | 0,50 → 0,58 | +34 → +63 % | +46 → +54 % |
| 2024 | 0,53 → 0,14 | 0,283 → 0,321 | 0,09 / 0,28 → 0,11 / 0,39 | 28,0 → 105,6 | **10 km²** | 0,112 → **0,405** | 213 → 361 | 9,8 → 8,8 | 0,33 → 0,38 | +23 → +39 % | +5 → +16 % |

- **C2a tenue** : part perdue 0,10-0,18 (sous 0,25, 4/4).
- **C2b réfutée** : trouvé par heure affamée +6 à +18 % (prédit +20 à +80 %) ; prises par loup hors de ±15 % sur 42
  (+17 %) et 7 (−36 %) ; morts de faim **en hausse** 4/4 (prédit en baisse) ; prédateurs ×2,4 à ×3,6.
- **C2c réfutée** : territoire moyen **10-15 km²** (prédit 30-300 ; terrain 116-310 km² à Białowieża) ; prédateurs
  0,27-0,41 /km², au-dessus de la réfutation de L4 (0,15) et 3 à 8 fois le terrain (0,02-0,08 ; Yellowstone nord au
  plus haut ≈ 0,1).

**Lecture** : (c2) a ôté ce qui espaçait les meutes sans qu'on l'ait écrit. Avant, une meute errait à 8 km de son centre
et passait la moitié de son temps chez les voisines, à ne rien chasser : cette perte bornait le nombre de meutes. Une
fois chacune chez elle, rien n'empêche une meute de s'installer à 2 km d'une autre : le dispersant fonde là où il
tombe (16-40 km, sans regarder si le pays est occupé), et son centre se taille une cellule dans les territoires voisins.
Les territoires rétrécissent jusqu'à ce que la faim borne (morts de faim en hausse, prises par loup en baisse sur 7).
Le réel a deux mécanismes absents ici : **le dispersant s'installe en pays libre** (marquage du territoire, Peters et
Mech 1975, à sourcer) et **les meutes voisines se tuent** (lutte entre meutes, une grande part de la mortalité
naturelle à Yellowstone, à sourcer). Défaut en amont : **la densité des meutes**, dans le modèle fin comme dans la voie B.

Meutes distinctes vues dans l'année (`#n`) : 5 au jour 0, 10-15 à l'an 3, 47-56 à l'an 15, 64-114 aux ans 21-29 ;
plateau sur 42 et 1337 vers l'an 21, encore en hausse sur 7 et 2024 (le « territoire moyen » du tableau est 1 024 km² ÷ meutes·ans par an ; la colonne « meutes » de la première version
du tableau comptait les meutes distinctes des 9 ans ÷ 9, faux, corrigé le 2026-12-02).

**Ce que j'ai pu manquer** : une run par seed ; le plateau n'est pas atteint sur 7 et 2024 ; la boîte de 1 024 km² sans sortie retient les dispersants qui, sur l'île ou au réel, partiraient au
loin ; l'effet sur les proies (E cerf +39 à +82 %) est celui de trop de prédateurs, pas une conclusion sur les loups.

## Débat (2026-12-02, contre-lecture de (c1)-(c2), un tour ; mesures gratuites dans les mêmes sorties)
1. **La boîte fait naître les meutes sur son bord** : disque de 18 km de rayon, dispersion de 16-40 km, la meute fille
   posée dehors est ramenée sur le cercle. — **Retenu, calculé** : 84 % des meutes filles tombent hors du disque (centres
   uniformes, tirage de Monte-Carlo). Une part des 10-15 km² est un effet de la boîte. Le même défaut guette l'île
   (§42.3 : raccourcir jusqu'à la terre empile les meutes sur la côte).
2. **« 3 à 8 fois le terrain » compare deux régimes** : la boîte porte 7-25 t d'ongulés par km² (Białowieża 1,1-3,3).
   — **Retenu, mesuré** : prédateurs pour 100 t de proies : référence 0,13-0,86, (c1) 0,43-1,56, (c2) **1,46-4,83** ;
   terrain ≈ 1,1-1,3 (Białowieża 2,5 loups /100 km² sur 2,3 t ; Yellowstone nord ≈ 5 sur ≈ 4 t, ordre de grandeur).
   Rapporté au gibier, (c1) est dans le réel, (c2) au-dessus de 1,2 à 4 fois. Et la proie de la boîte (25 à 60 têtes
   par km²) est elle-même hors du terrain : défaut en amont, chez les herbivores (déjà connu, NIC).
3. **Les lions brouillent** : — **Retenu, mesuré** : loups seuls en (c2) 0,12-0,27 /km² (42 : 0,27 sans lions ; 7 :
   0,15 ; 1337 : 0,12 ; 2024 : 0,25) ; la hausse touche les deux espèces.
4. **`owns` est une porte tout ou rien** (une meute ne chasse jamais hors de sa cellule ; un nouveau venu prend la
   moitié de la cellule voisine sans coût, le résident ne défend rien). — **Retenu** : c'est le mécanisme à remplacer.
5. **Ce qui fait naître les meutes** : — **Retenu, mesuré** : meutes nouvelles par an ×3 en (c2) (28-42 contre 8-17),
   **survie à un an en baisse** (0,21-0,27 contre 0,30-0,40) ; dispersants par loup inchangés. Ce n'est pas la survie des
   fondatrices qui monte : il y a plus de résidents qui vivent, donc plus de dispersants, et chacun fonde sans regarder.
6. **La meute vide sa petite cellule** : — **Retenu, mesuré** : troupeaux à moins de 0,4 km par heure affamée 2,2-2,4
   en (c1), **0,87-1,00** en (c2), 4/4 ; ≥ 1 perçu 0,57-0,60 → 0,31-0,38. Le gibier fuit et la meute ne sort plus.
7. **Pas d'équilibre sur 7 et 2024 ; une run par seed.** — **Retenu**, écrit plus haut.

**Ce qui change** : (c2) est gardé (revenir à (c1) garderait un défaut parce qu'il donne un chiffre plausible, règle 10).
Ce qui manque, c'est un territoire qui naît de l'usage : le réel a le marquage (2-3 semaines), l'installation des
dispersants hors des territoires marqués, et la lutte aux frontières (deux tiers des morts naturelles ; 12 morts pour
121 rencontres de meutes). La boîte n'est plus le bon banc pour la densité des meutes (bord, proies surabondantes).

## Décisions de l'utilisateur (2026-12-02, `docs/CADRAGE.md` §44)
1. **Territoire né de l'usage** : (c3) le marquage remplace `owns` ; (c4) le dispersant s'installe hors des marques ;
   (c5) la lutte aux frontières. Chacune testée et mesurée à part.
2. **(c2b) d'abord** : dans la boîte, le dispersant qui sort part pour de bon ; la densité des meutes se juge sur l'île.

**Prochain pas** : (c2b), puis (c3) (forme du marquage à écrire avant le code : où se dépose la marque, sur quelle
grille, comment elle s'efface, ce qu'est « la plus fraîche » quand deux meutes marquent la même maille).

## LOU (c2b) — la boîte laisse partir ses dispersants (2026-12-02)

**Correctif** (`sim/faune.rs`, `pas_prises`) : dans la boîte d'un banc (`Sim::fauna_box`), une meute fille posée hors du
disque émigre (`FaunaFlows::predators_emigrated`) au lieu d'être ramenée sur le cercle. Hors des bancs, rien ne change
(T0 identique attendu). Test `une_meute_fille_hors_de_la_boite_emigre`, vu échouer avant.

**Mesure** : les 4 boîtes mixtes, 30 ans, contre (c2). **Prédictions** (ans 21-29) :
- **B1** : meutes nouvelles par an de 28-42 à **≤ 12** ; prédateurs /km² en baisse de 40 à 80 % (de 0,27-0,41) ;
  prédateurs pour 100 t de proies ≤ 2. Réfutée si la baisse est sous 20 % sur 3 seeds : le bord n'était pas la cause,
  le serrement vient de la seule installation sans regard.
- **B2** : le territoire moyen monte au-dessus de 25 km², reste sous 100 (rien ne les espace encore).
- **B3** : E cerf baisse avec les prédateurs, 4/4.

## LOU (c3) — le marquage remplace le partage au centre le plus proche (forme, écrite avant le code, 2026-12-02)

**Grille** : la maille de pâturage (2 km, `range_zone`), celle des comptes de la voie B. Une table
`maille → (meute, jour de la dernière marque)` (`BTreeMap`, déterminisme).
**Marquer** : chaque heure, une meute marque la maille où elle est (sa marque remplace l'ancienne, de quiconque).
**Fraîcheur** : une marque compte `PACK_MARK_DAYS` jours (sourcé 2-3 semaines : `SOURCES.md`, NPS Yellowstone ; porte
B : le banc aux deux bouts, **14 et 21 jours**) ; au-delà, la maille est libre.
**Chasser** (remplace `owns`) : une meute prend un troupeau si la maille du troupeau n'est pas marquée de frais par une
autre (la sienne ou libre). **Errer** (remplace `owns` dans (c2)) : un pas qui entrerait dans une maille marquée de frais
par une autre la fait tourner vers son centre ; les 8 km restent la borne d'une meute seule. La proie déjà tenue suit la
même règle (comme avec `owns`).
**Ce qui n'est pas dans (c3)** : où s'installe un dispersant (c4, il fonde toujours où il tombe) ; la lutte (c5).
**Coût** : une écriture et quelques lectures par meute et par heure ; ≈ 10 000 mailles au plus sur l'île.

**Test d'abord** : deux meutes affamées, centres à 6 km, sans gibier ; on marque d'avance, de frais, les mailles autour
de la meute B ; la meute A ne doit entrer dans aucune maille marquée de frais par B, et y entre dès que la marque a
plus de `PACK_MARK_DAYS` jours. Un troupeau posé dans une maille marquée de frais par B n'est pas pris par A.

**(c3) codé** (2026-12-02) : `fauna::PackMarks` (`Sim::pack_marks`), `PACK_MARK_DAYS` = 21 (`Sim::pack_mark_days`,
banc : `CAIRN_MARQUE_JOURS`) ; `owns` et les centres retirés du partage ; chaque meute marque, après son pas, la maille
où elle est ; les marques du tick s'écrivent après la boucle (ordre d'itération sans effet). Test
`une_meute_garde_le_pays_qu_elle_marque` (une meute seule erre 20 jours, une autre s'installe à 3 km de son centre ; la
première doit passer plus de 15 % de ses heures du côté de la nouvelle) : **0 % avant** (code de `8ed7974`, compilé à
part), passe après. Le test de (c2) est redéfini sur la terre marquée (heures finies sur une maille marquée de frais par
la voisine, sous 5 %).

**Mesure** : les 4 boîtes mixtes, 30 ans, à 14 et à 21 jours (8 runs), contre (c2b). **Prédictions** (ans 21-29) :
- **M1** : la part perdue (troupeaux perçus sur une terre marquée par une autre) reste sous 0,25 ; les meutes nouvelles
  par an baissent encore (une fondatrice posée chez une résidente ne peut errer que sur sa propre maille et meurt de
  faim) ; survie à un an des fondatrices en baisse.
- **M2** : prédateurs pour 100 t de proies plus bas qu'en (c2b), 4/4, aux deux bouts ; à 14 jours plus haut qu'à 21
  (les marques s'effacent plus vite, la terre se libère plus vite). Réfutée si 14 et 21 jours donnent des sens opposés
  sur 2 seeds : la conclusion ne tiendrait pas aux deux bouts (porte B).
- **M3** : le territoire moyen monte au-delà de celui de (c2b), reste sous 200 km² (la lutte manque).

## LOU (c4) — le dispersant s'installe hors des terres marquées (2026-12-02)

**Correctif** (`fauna::dispersal_site`) : le point d'arrivée reste à 16-40 km (§42.3) ; s'il tombe sur une maille marquée
de frais par une meute (la sienne comprise), le dispersant continue dans la même direction, maille par maille, jusqu'à
une terre libre, au plus 200 km (classe des longues dispersions, Scandinavie) ; le bord de la boîte (émigration, (c2b))
ou de l'île arrive avant. Test `le_dispersant_fonde_hors_des_terres_marquees` (toute la terre à 60 km marquée d'hier) :
vu échouer (site sur une terre marquée), passe ; une marque trop vieille ne compte plus. Suite complète verte.

**Mesure** : après (c3), à la valeur de marque que (c3) aura gardée (21 jours, ou les deux bouts si (c3) ne tranche pas).
**Prédictions** (contre (c3), ans 21-29) : meutes nouvelles par an en baisse de plus de moitié (dans la boîte, les
dispersants traversent le pays marqué et sortent) ; survie à un an des fondatrices en hausse ; prédateurs pour 100 t de
proies en baisse, 4/4. Réfutée si les meutes nouvelles ne baissent pas sur 2 seeds.

## LOU (c5) — la lutte entre meutes (forme, écrite avant le code, 2026-12-02)

**Rencontre** : deux meutes à moins de l'odorat (0,4 km) l'une de l'autre sur la photo du début du tick, qui ne
l'étaient pas au tick précédent (une rencontre, une interaction, comme une proie testée ; d'abord `Pack::rival`,
remplacé le 2026-12-03 par l'ensemble des paires au contact, `Sim::pack_contacts`). **Issue** (Cassidy et al. 2015, Yellowstone, `SOURCES.md`) : la plus nombreuse l'emporte avec des cotes
multipliées par 2,4 par loup d'avance (« +140 % ») ; une mort pour **12 interactions sur 121** (0,099), chez la perdante.
Tirage dérivé de la seed, du tick et des deux identifiants (aucun flux aléatoire décalé). Loups et lions s'affrontent de
même (simplification écrite). Aucune densité posée : la lutte naît des rencontres, plus nombreuses quand les meutes se
serrent. **Validation** (pas réglage) : part des morts naturelles des loups due à la lutte, terrain ≈ deux tiers
(Yellowstone).

**Test d'abord** : 200 paires de meutes de 5, chaque paire à 0,2 km, les paires à plus de 2 km les unes des autres ;
un tick ; morts attendues 200 × 0,099 ≈ 20 (8-35 accepté) ; avant (c5), aucune.

**(c5) codé** (2026-12-02) : `Pack::rival`, `STRIFE_DEATH` = 12/121, `STRIFE_ODDS_PER_WOLF` = 2,4 ; rencontres jugées sur
les places du début du tick, paires triées par identifiant ; la perdante perd un adulte (un louveteau s'il n'en a plus) ;
`HuntFlows::strife_meetings`, `strife_deaths` ; `PackYear::died_strife` (`#n`, colonne `morts_lutte`). Test
`deux_meutes_qui_se_rencontrent_se_battent` (200 paires à 0,2 km, jour 250, adultes seuls : là où l'herbe pousse toute
l'année une portée commence au premier tick) : **0 loup tué avant**, dans 8-35 après. Suite complète verte.

**Mesure** : après (c3) et (c4), contre (c4). **Prédictions** (ans 21-29) : morts de lutte 0,05-0,3 par loup et par an ;
part des morts naturelles due à la lutte entre 30 et 80 % (terrain ≈ deux tiers ; valide, ne règle pas) ; prédateurs
pour 100 t de proies en baisse, 4/4. Réfutée si la lutte fait moins de 10 % des morts sur 3 seeds (les meutes ne se
rencontrent pas : marques et territoires les séparent déjà).

## LOU (c2b) — mesuré (Pi, `8ed7974`, fini le 2026-12-02 vers 12 h 30, heure de Paris ; `out/lou_c2b/`)

T0 de `8ed7974` identique 9/9 à celui de `6171f19` (c2b ne touche que la boîte des bancs). Ans 21-29, (c2) → (c2b) :

| seed | meutes nouvelles / an | survie à un an | meutes·ans / an | taille moyenne | prédateurs /km² | pour 100 t de proies | faim / loup / an | prises / loup / an | E cerf |
|---|---|---|---|---|---|---|---|---|---|
| 42 | 28,6 → **4,9** | 0,21 → 0,59 | 68 → 45 | 4,1 → 5,8 | 0,269 → 0,253 | 3,0 → ≈ 2,6 | 0,51 → **0,09** | 14,2 → 16,0 | +53 → +39 % |
| 7 | 31,5 → **3,9** | 0,25 → 0,68 | 78 → 38 | 3,9 → 5,8 | 0,293 → 0,211 | 1,5 → ≈ 1,0 | 0,37 → 0,06 | 6,1 → 6,9 | +82 → +73 % |
| 1337 | 40,5 → **4,4** | 0,22 → 0,69 | 89 → 45 | 3,9 → 6,2 | 0,338 → 0,267 | 4,8 → ≈ 3,2 | 0,58 → 0,07 | 12,6 → 14,3 | +63 → +45 % |
| 2024 | 42,4 → **1,2** | 0,27 → 1,00 | 106 → 14 | 3,9 → 5,8 | 0,405 → **0,076** | 2,0 → ≈ 0,4 | 0,38 → 0,02 | 8,8 → 9,7 | +39 → +32 % |

- **B1 tenue en partie** : meutes nouvelles ≤ 12 (4/4) ; mais les prédateurs ne baissent que de 6 à 28 % sur 3 seeds
  (prédit 40-80 %) ; 2024 −81 %. Pas réfutée (sous 20 % sur une seule seed).
- **B2 mitigée** : territoire moyen 23-27 km² sur 3 seeds (sous 25 sur 42 et 1337), 73 km² sur 2024.
- **B3 tenue** : E cerf en baisse 4/4.
- **Lecture** : le bord fabriquait les meutes (28-42 fondations par an, dont trois sur quatre mouraient dans l'année).
  Sans lui, moins de meutes, plus grandes (≈ 6 loups), qui ne meurent presque plus de faim (0,02-0,09 par loup et par
  an) : le nombre de prédateurs baisse peu sur trois seeds, parce que chaque meute grossit. La densité reste 2 à 3 fois
  le terrain par tonne de proies sur 42 et 1337. Ce qui reste à faire est bien (c3)-(c5).

## LOU (c3) — mesuré (Pi, `4892fed`, 14 et 21 jours, fini le 2026-12-02 vers 20 h, heure de Paris ; `out/lou_c3/`, `out/lou/lou_terr.py`)

T0 diffère (attendu). Ans 21-29 :

| seed | meutes·ans / an (c2b → 21 j / 14 j) | prédateurs /km² | pour 100 t de proies | perdu | E cerf |
|---|---|---|---|---|---|
| 42 | 44,8 → 40,4 / 38,1 | 0,253 → 0,228 / 0,210 | 2,93 → 2,23 / 1,74 | 0,14 → 0,15 / 0,15 | +39 → +39 / +27 % |
| 7 | 37,6 → 47,4 / 29,4 | 0,211 → 0,261 / 0,167 | 0,97 → 1,22 / 0,75 | 0,08 → 0,10 / 0,07 | +73 → +50 / +42 % |
| 1337 | 44,7 → 48,6 / 44,1 | 0,267 → 0,275 / 0,258 | 3,00 → 3,32 / 2,55 | 0,12 → 0,16 / 0,14 | +45 → +50 / +17 % |
| 2024 | 14,0 → 28,8 / 13,9 | 0,076 → 0,155 / 0,076 | 0,31 → 0,66 / 0,31 | 0,05 → 0,08 / 0,05 | +32 → +31 / +21 % |

- **M1 tenue en partie** : part perdue sous 0,25 (4/4, deux bouts) ; meutes nouvelles 1,0-6,8 par an, pas en baisse nette.
- **M2 réfutée** : à 21 jours, les prédateurs par tonne **montent** sur 3 seeds ; à 14 jours, ils baissent sur 3 ; sens
  opposés sur 7 et 1337 : la conclusion ne tient pas aux deux bouts (porte B). Et 14 jours donne **moins** de prédateurs
  que 21 sur 4/4 (prédit l'inverse).
- **M3 non tenue** : territoires 21-35 km² (73 sur 2024 à 14 jours), à peine plus grands qu'en (c2b).
- **Lecture** : le marquage seul ne change pas la densité au-delà de ce qu'une run par seed sépare (les écarts entre
  14 et 21 jours sont du même ordre que ceux avec (c2b)). Attendu en partie : sans (c4), le dispersant fonde toujours
  où il tombe, et sans (c5), une meute posée chez une autre ne paie rien. (c3) est gardé comme base de (c4) et (c5),
  à 21 jours (milieu haut de la fourchette ; les deux bouts ne se distinguent pas du bruit).

**Ce que j'ai pu manquer** : une run par seed ne sépare pas un effet de 20 % ; il faudrait des runs jumelles (tirage
de faune séparé du monde, absent de `cap_nature`) pour juger un mécanisme de cette taille.

## LOU (c4) — mesuré (Pi, `57de116`, marques de 21 jours, fini le 2026-12-03 vers 0 h 30, heure de Paris ; `out/lou_c4/`)

Ans 21-29, (c3, 21 j) → (c4) :

| seed | meutes nouvelles / an | survie à un an | meutes·ans / an | prédateurs /km² | pour 100 t de proies | E cerf | E aurochs |
|---|---|---|---|---|---|---|---|
| 42 | 4,6 → 2,1 | 0,81 → 0,82 | 40,4 → 34,2 | 0,228 → 0,209 | 2,23 → 2,09 | +39 → +33 % | +28 → +34 % |
| 7 | 4,9 → 1,6 | 0,74 → 1,00 | 47,4 → 30,9 | 0,261 → 0,183 | 1,22 → 0,83 | +50 → +56 % | +1 → −3 % |
| 1337 | 6,8 → 3,2 | 0,63 → 0,46 | 48,6 → 37,1 | 0,275 → 0,228 | 3,32 → 1,90 | +50 → +20 % | +48 → +29 % |
| 2024 | 2,6 → 1,8 | 0,86 → 1,00 | 28,8 → 20,4 | 0,155 → 0,108 | 0,66 → 0,43 | +31 → +26 % | +5 → 0 % |

- **Meutes nouvelles** : en baisse 4/4, de plus de moitié sur 3 seeds (2024 : −31 %) ; prédiction tenue (non réfutée).
- **Survie à un an des fondatrices** : en hausse sur 2 seeds, égale sur 1, en baisse sur 1337 ; prédiction non tenue.
- **Prédateurs pour 100 t de proies** : en baisse 4/4 (−6 à −43 %), tenue ; 0,43-2,09, contre ≈ 1,1-1,3 au terrain
  (ordre de grandeur) : dans le réel sur 7 et 2024, ≈ 1,6-1,9 fois sur 42 et 1337.
- Territoires 28-50 km² ; morts de faim 0,01-0,05 par loup et par an.
- **Lecture** : l'installation hors des terres marquées est le premier mécanisme de la série qui abaisse la densité dans
  le même sens sur les 4 seeds. Dans la boîte, un dispersant qui traverse le pays marqué en sort (émigre).

## LOU (c5) — mesuré (Pi, `6251be1`, fini le 2026-12-03 vers 4 h, heure de Paris ; `out/lou_c5/`)

Ans 21-29, (c4) → (c5) :

| seed | meutes·ans / an | prédateurs /km² | pour 100 t | morts de lutte / loup / an | part de la lutte dans les morts | faim | fond | E cerf |
|---|---|---|---|---|---|---|---|---|
| 42 | 34,2 → 30,6 | 0,209 → 0,184 | 2,09 → 1,67 | 0,02 | 4 % | 0,06 | 0,27 | +33 → +47 % |
| 7 | 30,9 → 23,3 | 0,183 → 0,136 | 0,83 → 0,61 | 0,01 | 4 % | 0,01 | 0,27 | +56 → +42 % |
| 1337 | 37,1 → 36,2 | 0,228 → 0,218 | 1,90 → 1,83 | 0,03 | 10 % | 0,03 | 0,27 | +20 → +9 % |
| 2024 | 20,4 → 20,4 | 0,108 → 0,111 | 0,43 → 0,45 | 0,01 | 3 % | 0,01 | 0,27 | +26 → +20 % |

- **Morts de lutte 0,01-0,03 par loup et par an** (prédit 0,05-0,3) ; part des morts naturelles 3-10 %, sous 10 % sur 3
  seeds : **réfutée** (terrain : deux tiers à Yellowstone). Prédateurs par tonne en baisse sur 2 seeds, égaux sur 2.
- **Ce que la réfutation montre** (lu dans les sources déjà rangées) : la mortalité de fond du loup, `WOLF_ADULT_DEATH`
  = 0,22, vient de la survie des adultes de Superior National Forest (0,78), où **malnutrition et luttes font à parts
  égales 58 % des morts d'adultes** (Mech 1977, `SOURCES.md`). Le modèle simule maintenant les deux (la faim par les
  réserves, la lutte par (c5)) **et** les garde dans le fond : il les compte deux fois. Le fond des seules causes non
  simulées serait ≈ 0,22 × 0,42 ≈ 0,09. Avec un fond de 0,27 par loup et par an, la lutte et la faim n'ont presque
  rien à tuer : c'est le fond qui fixe le nombre de loups (défaut par construction, règle 10 : une valeur posée là où
  le mécanisme existe).
- **Rencontres** : 0,01-0,03 mort × 121/12 ≈ 0,6-1,8 rencontre par meute et par an (déduit, non instrumenté ; à
  instrumenter si la suite en dépend). Les 12 morts pour 121 interactions de Cassidy comptent les interactions observées ;
  les deux tiers des morts viennent des loups suivis au collier : les deux chiffres ne se comparent pas directement.

## Débat (2026-12-03, contre-lecture de (c2b)-(c5), un tour)
1. **Les ans 21-29 lisent une croissance, pas un niveau.** — **Retenu, mesuré** (journaux, prédateurs aux ans 10, 15,
   20, 25, 30) : en hausse encore entre l'an 25 et l'an 30 dans 11 runs sur 16 (ex. (c3) seed 7 : 254 → 319 → 400 ;
   (c5) seed 7 : 130 → 156 → 206 ; 2024 dans toutes les variantes) ; plateau sur (c2b) 42, (c4) 42 et 7. Les écarts
   entre variantes peuvent être des croissances décalées : **les classements de (c3), (c4), (c5) ne sont pas établis**
   (règles 8 et 11.A.2).
2. **La lutte manque de rencontres, pas de victimes** : avec un fond de 0,09, sa part resterait 9-20 %. Causes non
   exclues : (c3) détourne les meutes des terres marquées, le contact n'a lieu qu'au liseré ; la portée de contact est
   l'odorat sur une proie ; la photo horaire manque deux meutes qui se croisent. — **Retenu** : exporter
   `strife_meetings` et la distance à la meute la plus proche ; un test de deux meutes qui se croisent à leur vitesse ;
   un taux de terrain d'interactions par meute et par an à sourcer.
3. **Le fond à 0,09 mêle deux échantillons** (survie 0,78 sur 50 ans ; partage de Mech 1977 sur 1968-76, cerfs en
   déclin), et les 42 % restants comprennent des loups tués par l'homme ; la mort en dispersion n'est pas modélisée ;
   fourchette de survie 0,61-0,78 (porte B : deux bouts) ; un fond plus bas risque un dépassement puis un effondrement.
   — **Retenu** : le fond attend les points 1 et 2 ; question à l'utilisateur sur ce que « non simulé » compte.
4. **(c4) abaisse peut-être par une fuite propre à la boîte** (le dispersant qui traverse le pays marqué sort) ; un 4/4
   a une chance sur 16. — **Retenu** : la densité se juge sur l'île (§44.2), pas dans la boîte.
5. **(c3) : 14 jours donne moins de prédateurs que 21 sur 4/4**, contraire à la prédiction, non expliqué ; le bruit n'a
   jamais été mesuré. — **Retenu** (point 1 : peut-être des phases de croissance différentes).
6. **Le contact ne garde qu'une rivale** : trois meutes au contact peuvent se battre chaque heure. — **Retenu** : test à
   trois meutes, une rencontre par paire attendue.

**Ce qui change** : la série (c1)-(c5) a corrigé des défauts par construction, chacun vu échouer puis passer ; mais ce
qu'ils font à la densité n'est pas encore mesuré dans le bon régime. Il manque l'outil : un horizon où les prédateurs
plafonnent, jugé sur un niveau, et des runs jumelles pour connaître le bruit.

## Décisions de l'utilisateur (2026-12-03, `docs/CADRAGE.md` §45)
1. **L'outil de mesure d'abord** (runs jumelles ; 60 ans jugés sur un niveau) ; puis le modèle actuel mesuré (bruit et
   niveau) ; puis le fond, la référence fine, B0.
2. **Le fond sans l'homme moderne** (à sourcer).

**Prochain pas** : lire comment `cap_nature` tire la faune (seed du monde, placement des troupeaux et des meutes, flux
aléatoires de la faune) pour séparer un tirage de faune sans toucher au monde ; observation seule, T0 identique.

## L'outil de mesure : runs jumelles et niveau (2026-12-03, CADRAGE §45)

**Code** : `Sim::fauna_draw` (0 par défaut : rien ne change) et `Sim::fauna_seed` : les tirages de la faune (espèce d'une
meute ou d'un troupeau à la naissance, `update_packs`, `update_herds`) partent de la seed du monde mêlée au tirage ; le
monde (terre, climat, vent) ne change pas. Banc : `CAIRN_FAUNE=<n>`. Test
`une_faune_jumelle_vit_autrement_dans_le_meme_monde`. Lignes `#l` du banc : rencontres entre meutes et morts de lutte
par an (le dernier relevé de 5 jours de l'an compte dans l'an suivant).
**Défaut corrigé au passage** (contre-lecture, point 6) : `Pack::rival` ne gardait qu'une rivale ; trois meutes au
contact faisaient 23 rencontres en un jour au lieu de 3 (test `trois_meutes_au_contact_se_rencontrent_une_fois_par_paire`,
vu échouer) ; remplacé par l'ensemble des paires au contact (`Sim::pack_contacts`).

**Mesure** : le modèle actuel (marques de 21 jours, lutte), 4 seeds × 2 tirages (0 et 1), 60 ans, boîte mixte ; Pi,
4 en parallèle, ≈ 15 h. **Jugement sur un niveau** : ans 46-60, médiane et minimum annuels ; pente du log sur ces
15 ans ; bruit = écart entre jumelles.
**Prédictions** :
- **N1** : les prédateurs plafonnent avant l'an 45 dans au moins 6 runs sur 8 (pente des ans 46-60 sous 2 % par an).
  Sinon : l'horizon ne suffit pas, à lire avant toute conclusion.
- **N2** : l'écart entre jumelles (médiane des prédateurs, ans 46-60) est sous 25 % sur 3 seeds sur 4. Au-dessus : un
  effet de moins de 25 % ne se lit pas avec deux runs par seed.
- **N3** : prédateurs pour 100 t de proies 0,4-2,5 ; morts de lutte sous 10 % des morts (fond inchangé).

## L'outil de mesure — mesuré (Pi, `a999e34`, fini le 2026-12-03 vers minuit, heure de Paris ; `out/bruit/`, `out/lou/lou_bruit.py`)

Boîte mixte, marques de 21 jours, lutte ; 4 seeds × tirages 0 et 1 ; ans 46-60, médianes annuelles :

| seed | tirage | prédateurs méd / min | pente du log / an | prédateurs /km² | pour 100 t de proies | cerfs | aurochs | faim / lutte / fond par loup et par an | part de la lutte | rencontres / an |
|---|---|---|---|---|---|---|---|---|---|---|
| 42 | 0 | 211 / 197 | −0,1 % | 0,206 | 1,70 | 8 377 | 16 284 | 0,04 / 0,02 / 0,27 | 5 % | 33 |
| 42 | 1 | 217 / 208 | 0,0 % | 0,212 | 1,78 | 8 925 | 16 106 | 0,06 / 0,02 / 0,27 | 5 % | 44 |
| 7 | 0 | 211 / 197 | −0,1 % | 0,206 | 0,99 | 78 | 30 513 | 0,03 / 0,02 / 0,26 | 6 % | 39 |
| 7 | 1 | 209 / 174 | +1,9 % | 0,204 | 0,96 | 180 | 31 093 | 0,04 / 0,02 / 0,26 | 7 % | 39 |
| 1337 | 0 | 296 / 277 | 0,0 % | 0,289 | 3,14 | 24 372 | 9 258 | 0,04 / 0,03 / 0,27 | 10 % | 105 |
| 1337 | 1 | 275 / 265 | +0,7 % | 0,269 | 2,32 | 26 369 | 12 393 | 0,02 / 0,04 / 0,27 | 13 % | 113 |
| 2024 | 0 | 160 / 154 | −0,4 % | 0,156 | 0,66 | 507 | 34 616 | 0,03 / 0,02 / 0,26 | 7 % | 23 |
| 2024 | 1 | 192 / 173 | −1,2 % | 0,187 | 0,80 | 729 | 34 335 | 0,02 / 0,02 / 0,26 | 5 % | 32 |

Écart entre jumelles (|t0 − t1| ÷ moyenne des deux), médianes des ans 46-60 : prédateurs 3 % (42), 1 % (7), 7 % (1337),
18 % (2024) ; cerfs 6 %, 79 %, 8 %, 36 % ; aurochs 1 %, 2 %, 29 %, 1 %.

- **N1 tenue, 8/8** : pente sous 2 % par an partout (7 tirage 1 au bord, +1,9 %). Les prédateurs plafonnent entre l'an 35
  et l'an 45 ; le plateau (0,16-0,29 /km²) est au-dessus des ans 21-29 de (c5) (0,11-0,22) : la contre-lecture avait
  raison, les comparaisons de (c3)-(c5) lisaient une croissance.
- **N2 tenue, 4/4** : les prédateurs d'une seed varient de 1-18 % d'un tirage à l'autre. **Seuil retenu pour la suite** :
  un effet sur les prédateurs compte s'il dépasse l'écart des jumelles de sa seed et va dans le même sens sur les 4 seeds
  (au plus ≈ 20 %). Les proies sont bien plus bruitées là où une espèce est rare (cerfs à 78-729 têtes sur 7 et 2024 :
  79 % et 36 %) : un effet sur l'espèce rare ne se lit pas avec deux runs.
- **N3 réfutée en partie** : prédateurs pour 100 t de proies 0,66-3,14, au-dessus de 2,5 sur 1337 tirage 0 (3,14) ;
  part de la lutte 5-13 %, au-dessus de 10 % sur 1337 (les deux tirages). 1337 est la seed où les cerfs dominent
  (24-26 000 têtes) : plus de meutes, plus serrées (105-113 rencontres par an contre 23-44 ailleurs).
- **Le fond fait toujours ≈ 80 % des morts** (0,26-0,27 par loup et par an, contre 0,02-0,06 de faim et 0,02-0,04 de
  lutte) : au plateau aussi, c'est lui qui fixe le nombre de loups. Le défaut du double compte (c5) est confirmé dans le
  bon régime : c'est le pas suivant (CADRAGE §45.2).
- **Cerfs presque éteints sur 7 et 2024** (78-729 têtes dans 1 024 km², aurochs à 30-35 000) : la compétition apparente de
  LOU (a) va jusqu'au bout en 60 ans. À relire après le fond : un fond plus bas donne plus de loups, donc peut-être la même
  extinction plus tôt, sur plus de seeds.

**Ce que j'ai pu manquer** : deux tirages ne donnent qu'un écart, pas une distribution ; l'écart de 2024 (18 %) peut
être le bas d'une dispersion plus large. La boîte fermée laisse émigrer les dispersants : le niveau dépend de sa taille,
et la densité se jugera sur l'île (§44.2). Le plateau des prédateurs coexiste avec une proie rare qui décline encore
(cerfs de 7 et 2024) : un plateau des loups n'est pas un équilibre du système.

**Prochain pas** : la mortalité de fond sans l'homme moderne (part humaine des morts de loups à sourcer, porte B aux deux
bouts de la survie 0,61-0,78), mesurée avec cet outil (60 ans, jumelles, ans 46-60).

## Le fond sans l'homme moderne (2026-12-04, CADRAGE §45.2)

**Défaut par construction** (LOU (c5), confirmé au plateau) : `WOLF_ADULT_DEATH` = 0,22 est toute la mortalité des
adultes de Superior National Forest, faim et luttes comprises, que le modèle simule aussi. **Le fond ne garde que les
causes non simulées hors homme moderne** (maladies, accidents, blessures par les proies, vieillesse).

**Fourchette** (`SOURCES.md`, « morts par cause » ; aucune part chiffrée des maladies ni des accidents n'a été trouvée) :
- **bout haut 0,09** : 0,22 × 0,42 (Superior NF, la part hors faim et luttes ; elle contient encore les morts par
  l'homme, donc c'est un plafond) ;
- **bout bas 0,05** : Gates of the Arctic, mortalité non humaine ≈ 0,11 par an, « surtout » des luttes : le reste est
  sous la moitié. Denali concorde en ordre de grandeur (42 % de morts naturelles inconnues, luttes et faim comprises).
- Statu quo 0,22, hors fourchette : toute valeur dedans est plus proche du réel (règle 11.B.3).
Valeur dans le code : le bout haut (0,09), le plus proche du statu quo, jusqu'à la mesure. Les louveteaux
(`WOLF_PUP_DEATH` = 0,30, un choix) et le lion (même fonction) ne changent pas : un changement, une chose (voisins notés).

**Test** : `une_meute_nourrie_ne_perd_que_ses_morts_non_simulees` — une meute de 6 adultes nourrie à sa ration, sans
naissance ni rivale, perd au plus 0,10 adulte par adulte et par an (0,22 avant : doit échouer).

**Mesure** : `CAIRN_FOND` = 0,05 et 0,09 ; 4 seeds, tirage 0, 60 ans, boîte mixte ; Pi ; jugé sur les ans 46-60 contre
le tirage 0 de l'outil de mesure (`out/bruit/`), bruit = l'écart des jumelles de chaque seed (1-18 %).
**Prédictions** (écrites avant) :
- **F1** : plus de prédateurs aux deux bouts, 4/4, au-delà de l'écart des jumelles ; +20 à +80 % (la faim et la lutte
  compensent en partie). Réfutée si l'effet est sous le bruit sur 2 seeds ou plus : la nourriture et la lutte tenaient
  déjà le nombre, et le fond ne le fixait pas.
- **F2** : la faim et la lutte passent d'environ 20 % des morts (louveteaux compris) à 40 % ou plus, aux deux bouts, 4/4
  (terrain : 58 % des morts d'adultes à Superior NF, deux tiers par les luttes à Yellowstone).
- **F3** : les aurochs baissent au-delà de leur bruit (1-2 %) sur 3 seeds au moins ; les cerfs rares de 7 et 2024 ne se
  relèvent pas.
- **F4** : les prédateurs plafonnent encore (pente des ans 46-60 sous 2 % par an sur 6 runs sur 8), sans effondrement.
  Sinon : dépassement puis chute (contre-lecture, point 3), à lire avant toute conclusion.

**Codé** (`be7cde1`) : `WOLF_ADULT_DEATH` = 0,09, `Sim::pack_adult_death`, banc `CAIRN_FOND` ; test vu échouer (0,220 adulte
par adulte et par an), puis passer ; suite `cairn-sim` verte (398). Lancé sur la Pi le 2026-12-04 vers 3 h, heure de Paris
(`out/q_fond.sh`, `out/fond/`), ≈ 15 h.

## Le fond sans l'homme moderne — mesuré (Pi, `be7cde1`, fini le 2026-12-04 à 18 h 40, heure de Paris ; `out/fond/`, `out/lou/lou_fond.py`)

Ans 46-60, médianes annuelles ; référence : tirage 0 de l'outil de mesure (fond 0,22, `a999e34`) ; Δ contre elle, bruit =
écart des jumelles de la seed. « Fond » par loup et par an compte les louveteaux (`WOLF_PUP_DEATH` 0,30 inchangé).

| seed | fond adulte | prédateurs méd / min | pente / an | Δ prédateurs (bruit) | pour 100 t | cerfs | aurochs (Δ) | faim / lutte / fond | part faim + lutte |
|---|---|---|---|---|---|---|---|---|---|
| 42 | 0,22 | 211 / 197 | −0,1 % | — (3 %) | 1,70 | 8 377 | 16 284 | 0,04 / 0,02 / 0,27 | 19 % |
| 42 | 0,05 | 305 / 271 | +0,8 % | **+44 %** | 2,56 | 10 657 | 15 089 (−7 %) | 0,03 / 0,01 / 0,15 | 23 % |
| 42 | 0,09 | 266 / 246 | +1,2 % | **+26 %** | 2,55 | 12 858 | 12 914 (−21 %) | 0,05 / 0,02 / 0,19 | 27 % |
| 7 | 0,22 | 211 / 197 | −0,1 % | — (1 %) | 0,99 | 78 | 30 513 | 0,03 / 0,02 / 0,26 | 15 % |
| 7 | 0,05 | 489 / 477 | +0,2 % | **+132 %** | 2,57 | 1 132 | 27 013 (−11 %) | 0,02 / 0,01 / 0,15 | 18 % |
| 7 | 0,09 | 315 / 287 | +0,8 % | **+49 %** | 1,46 | 96 | 30 666 (+1 %) | 0,02 / 0,01 / 0,18 | 17 % |
| 1337 | 0,22 | 296 / 277 | 0,0 % | — (7 %) | 3,14 | 24 372 | 9 258 | 0,04 / 0,03 / 0,27 | 22 % |
| 1337 | 0,05 | 286 / 273 | −0,4 % | −3 % | 4,58 | 10 545 | 7 121 (−23 %) | 0,07 / 0,03 / 0,15 | 40 % |
| 1337 | 0,09 | 298 / 268 | −1,4 % | +1 % | 5,98 | 12 646 | 4 936 (−47 %) | 0,08 / 0,03 / 0,19 | 36 % |
| 2024 | 0,22 | 160 / 154 | −0,4 % | — (18 %) | 0,66 | 507 | 34 616 | 0,03 / 0,02 / 0,26 | 15 % |
| 2024 | 0,05 | 424 / 393 | +0,5 % | **+165 %** | 1,95 | 1 272 | 30 708 (−11 %) | 0,03 / 0,01 / 0,15 | 20 % |
| 2024 | 0,09 | 284 / 250 | +0,7 % | **+77 %** | 1,23 | 1 136 | 32 850 (−5 %) | 0,02 / 0,01 / 0,19 | 16 % |

- **F1 tenue sur 3 seeds sur 4, aux deux bouts** : +26 à +165 % sur 42, 7, 2024 (au-delà du bruit) ; **rien sur 1337**
  (−3 %, +1 %, sous 7 %). L'amplitude dépasse +80 % au bout bas sur 7 et 2024. Le fond fixait le nombre de loups là où
  l'aurochs domine ; là où le cerf domine (1337), la nourriture le fixe déjà : la faim y double (0,04 → 0,07-0,08).
- **F2 réfutée** : la faim et la lutte font 16-40 % des morts, pas 40 % ou plus. Explication **déduite** (non
  instrumentée) : le fond par loup (0,15-0,19) est fait aux trois quarts par les louveteaux (0,05 × (1 − p) + 0,30 × p
  = 0,15 donne p ≈ 0,4 de louveteaux dans les loups·ans) ; `WOLF_PUP_DEATH` = 0,30 (un choix) porte le même double compte
  (la faim des louveteaux est simulée par `YOUNG_STARVING_CONDITION`). L'émigration hors de la boîte, autre sortie, n'est
  pas dans les morts.
- **F3 tenue aux deux bouts** (3 seeds sur 4 au-delà du bruit des aurochs : 1 %, 2 %, 29 %, 1 %) : 0,05 : −7, −11, −23 (sous
  le bruit de 1337), −11 % ; 0,09 : −21, +1, −47, −5 %. Les cerfs rares de 7 et 2024 restent rares (96-1 272 têtes).
- **F4 tenue** : pente sous 2 % par an sur 8 runs sur 8, sans effondrement ; maximum à l'an 56-60 sur 4 runs (croissance
  lente non exclue).
- **Prédateurs pour 100 t de proies : 1,2-6,0**, au-dessus du terrain (≈ 1,1-1,3) sur 6 runs sur 8 ; 1337 à 4,6-6,0, ses
  aurochs fondant sous des loups dont le nombre ne bouge pas.

**Valeur gardée** : 0,09 (bout haut, le plus proche du statu quo ; les deux bouts disent le même sens). La sensibilité est
forte (7 : +49 % ou +132 % selon le bout) : le nombre de loups dépend encore d'une constante là où l'aurochs domine.

**Ce que j'ai pu manquer** : un seul tirage par bout ; les louveteaux comptés par déduction, pas instrumentés ; l'émigration
hors de la boîte (`predators_emigrated`) non lue ; 1337 bouge ses aurochs de −23 à −47 % sans changer ses loups : la part
des aurochs dans les prises n'est pas lue ici ; la densité se juge sur l'île (§44.2).

## Débat (2026-12-04, contre-lecture de l'outil de mesure et du fond, un tour)
Décomposition par espèce : `out/lou/lou_espece.py` (lignes `#n`, ans 46-60).
1. **La colonne « prédateurs » mêle loups et lions, et `CAIRN_FOND` a changé le fond des deux** (`update_packs` passe
   `adult_death` à toutes les meutes) ; la composition bascule d'une run à l'autre (7 : 20 loups / 180 lions à 0,22,
   234 / 65 à 0,09 ; 2024 à 0,09 : 28 / 241). — **Retenu en partie** : la phrase « le lion ne change pas » était fausse
   (corrigée ci-dessous) ; le lion a maintenant un fond de 0,09 sans source. **Écarté** comme autre explication de F1 :
   dans le code, le lion est un loup sous un autre nom (mêmes constantes, même `pack_tick_obs`, même chasse ; seule
   `danger()` diffère, inutilisée) ; ses taux par bête sont ceux du loup à 0,01-0,02 près. Le total est donc la grandeur
   du mécanisme ; l'espèce est une étiquette tirée à la naissance. Le lion avec ses propres constantes reste un voisin.
2. **1337 : « la nourriture le fixe » est contredit** : la biomasse de proies est à peu près divisée par deux (cerfs
   −48 à −57 %, aurochs −23 à −47 %) et les prédateurs restent à 286-298. — **Retenu** : la phrase est retirée ; à 1337
   les meutes deviennent moins nombreuses et plus grosses (48 → 36-40 meutes·ans par an, taille 5,9 → 7,1-7,9) ;
   saturation des territoires possible, non mesurée.
3. **Rapport de 4,6-6,0 pour 100 t : une réponse numérique absente** (les prédateurs ne suivent pas leurs proies). —
   **Retenu comme question**, à mesurer (prises par prédateur selon la densité de proies) ; la référence de terrain
   ≈ 1,1-1,3 reste un ordre de grandeur à sourcer.
4. **F2 était mal posée** (morts d'adultes au terrain contre morts louveteaux compris au modèle) et **la dispersion est la
   première sortie** : par bête et par an, naissances 0,47-0,71 ; fond 0,15-0,27 ; faim 0,02-0,08 ; lutte 0,01-0,04 ;
   **dispersion 0,26-0,39**. — **Retenu** : F2 ne prouve rien ; la déduction de p est retirée.
5. **Le nombre de prédateurs sort de constantes** (portée 4,8, dispersion 75 % / 8 %, fond), pas de la nourriture : la faim
   reste à 0,02-0,08 par bête et par an quel que soit le fond. — **Retenu, c'est la conclusion qui compte** : la portée
   et la dispersion sont des taux de terrain posés en entrée (règle 10 : ils valident, ils ne règlent pas). À mesurer
   avant de trancher : bilan fermé par meute (naissances = morts par cause et par classe + dispersants installés,
   émigrés ou morts + variation du stock) et condition des meutes.
6. **La lutte par bête baisse quand les prédateurs augmentent** (0,02 → 0,01 ; rencontres ×1,8 pour prédateurs ×2,3 sur
   7). — **Retenu** comme voisin (densité-dépendance de la lutte, Cubaynes et al. 2014 à chiffrer).
7. **F4 : le seuil de 2 % par an laisse passer une croissance.** — **Retenu, mesuré** : médiane des ans 56-60 contre
   51-55 : −11 à +6 % sur 11 runs sur 12 (dans le bruit des jumelles, −11 à +6 %) ; **42 à 0,09 : +10 %** (bruit 3 %),
   encore en croissance.
8. **Garder 0,09, mais pas au nom de F1.** — **Retenu** : 0,09 reste dans le code comme valeur sourcée (plafond de la
   fourchette), pas comme résultat validé.

**Correction** : la conception disait « les louveteaux et le lion ne changent pas » ; le fond des lions adultes a changé
avec celui des loups (même fonction, même constante).

**Ce qui change** : le fond est corrigé (double compte retiré), mais le nombre de prédateurs dans la boîte reste fixé par
des constantes de démographie (portée, dispersion, fond), pas par ce que les meutes mangent. **Prochain pas** (observation
seule, T0 inchangé) : le bilan fermé par meute et par classe d'âge, et le sort des dispersants ; puis la question à
l'utilisateur sur la portée et la dispersion posées en entrée.

## Bilan fermé de la boîte (2026-12-04, contre-lecture point 5 ; `out/lou/lou_bilan.py`, lignes `#n` déjà écrites)

Par bête et par an, ans 46-60. Installés = effectif de départ des meutes nées dans la boîte ; émigrés = dispersants −
installés ; dissous = reste effacé d'une meute sous `PACK_MIN`. Le bilan (stock de l'an 46 + entrées − sorties − stock de
l'an 60) ferme à 3-12 bêtes près sur 15 ans (pour 2 500-4 500 bêtes·ans) : deux compteurs qui concordent.

| seed | fond | nés | fond | faim | lutte | dissous | installés | **émigrés** | Δ stock / an |
|---|---|---|---|---|---|---|---|---|---|
| 42 | 0,22 / 0,05 / 0,09 | 0,67 / 0,47 / 0,54 | 0,27 / 0,15 / 0,19 | 0,04 / 0,03 / 0,05 | 0,02 / 0,01 / 0,02 | ≤ 0,01 | 0,02-0,03 | **0,33 / 0,25 / 0,26** | +2 à +6 |
| 7 | idem | 0,66 / 0,47 / 0,53 | 0,26 / 0,15 / 0,18 | 0,02-0,03 | 0,01-0,02 | ≤ 0,01 | 0,01-0,02 | **0,33 / 0,28 / 0,29** | +2 à +5 |
| 1337 | idem | 0,69 / 0,50 / 0,56 | 0,27 / 0,15 / 0,19 | 0,04 / 0,07 / 0,08 | 0,03 | 0,01 | 0,03-0,04 | **0,34 / 0,25 / 0,27** | −2 à −7 |
| 2024 | idem | 0,63 / 0,47 / 0,53 | 0,26 / 0,15 / 0,19 | 0,02-0,03 | 0,01-0,02 | ≤ 0,01 | 0,01-0,03 | **0,30 / 0,26 / 0,29** | +1 à +5 |

- **La première sortie de la boîte est l'émigration** : 0,25-0,34 par bête et par an, 45-55 % des sorties ; le fond
  30-45 % ; la faim et la lutte 5-20 %. Presque aucun dispersant ne s'installe dans la boîte (0,01-0,04) : elle est pleine,
  et (c4) envoie les dispersants hors du pays marqué, donc dehors.
- **Le nombre de prédateurs dans la boîte est donc fixé par la portée (4,8 × condition), la part qui part (75 % des
  yearlings, 8 % des adultes) et le fond** : trois constantes, la nourriture n'y entre que par la faim (5-15 % des
  sorties). La boîte ne peut pas juger la régulation des loups par leurs proies : ce qu'elle mesure, c'est une
  production de dispersants qui s'écoule par son bord.
- Sur l'île, l'émigration n'existe pas (pays fini) et la mort en dispersion n'est pas modélisée : les dispersants
  fonderaient des meutes partout où la terre n'est pas marquée, et le nombre de meutes suivrait la surface libre.

**Question à l'utilisateur** (règle 10 : la part qui disperse est un taux de terrain posé en entrée ; la dispersion et sa
mortalité ne sont pas simulées) : voir la réponse du 2026-12-04.

**Décision de l'utilisateur** (2026-12-04, CADRAGE §46) : **la mort en dispersion d'abord** ; la part qui disperse reste
posée pour l'instant. **Prochain pas** : sourcer la survie des dispersants (par jour ou par km de recherche, causes), lire
comment `dispersal_site` et la fission posent la meute fille, puis concevoir la mort en route.

## La mort en dispersion : ce que disent les sources (2026-12-04, `SOURCES.md`, « dispersants »)
- **Hors homme moderne, un dispersant meurt à peu près comme un résident** : survie non différente (Boyd & Pletscher
  1999) ; 90 % de leurs morts sont humaines. À Gates of the Arctic (Adams 2008, lu), les morts naturelles hors loups font
  0,020 par an, inconnues 0,030, tués par des loups 0,063 ; un dispersant reste seul 4-7 mois. Une mortalité de dispersion
  posée en constante, sans homme moderne, ferait ≈ 1-2 % des dispersants : **pas un frein**.
- **Ce qui freine les dispersants au réel est ce qu'ils vivent** : des mois seuls ou à deux, à chasser sans meute, à
  traverser des territoires tenus (les luttes, 0,063 par an à Gates, d'octobre à mars). Le modèle n'en simule rien : les
  dispersants **sautent** d'un coup sur le premier pays libre (`dispersal_site`), en groupe, sans route ni délai.
- **Au passage** : le tableau 5 d'Adams place le fond des causes non simulées à 0,02-0,05 par an ; le code garde 0,09
  (plafond de Superior NF qui contient encore des morts humaines). À reprendre plus tard (un changement à la fois).

## Les dispersants voyagent (2026-12-04, CADRAGE §46.2)

**Défaut par construction** : les dispersants sautaient d'un coup, en groupe, à 16-40 km puis au premier pays libre
(`dispersal_site`) ; ni route, ni délai, ni risque. Au réel, ils passent 1-265 jours en route (4-7 mois seuls à Gates),
chassent sans meute, traversent des territoires tenus (`SOURCES.md`, « dispersants »).
**Code** : `Pack::seeking` ; la meute fille naît là où est sa meute, avec un cap tiré de la position, sans centre ; elle
erre au pas de voyage (cap qui dérive, comme l'errance), aussi quand elle est rassasiée ; elle chasse où elle passe (pas
de territoire), ne marque pas, ne met pas bas ; elle rencontre les meutes comme toute meute (lutte de (c5)). Elle
s'installe (centre posé) sur la première maille que nulle autre meute n'a marquée de frais. Dans la boîte d'un banc, des
dispersants qui en sortent émigrent. `dispersal_site` et son test (c4) sont retirés ; la règle « hors des terres
marquées » vit dans l'installation. Instrument : `#n` gagne `jours_route`, `installes`, `emigres`, `km_installation`.
**Test** : `un_dispersant_voyage_puis_s_installe_hors_des_marques` (disque marqué de 12 km : vu échouer, installés à
0,0 km de leur départ ; passe après).
**Ce qui reste posé** : les dispersants partent ensemble (au réel, surtout seuls) ; la part qui part (75 % / 8 %).

**Mesure** : fond 0,09, 4 seeds, tirage 0, 60 ans, boîte mixte, Pi ; ans 46-60 contre les runs à 0,09 de `be7cde1`
(`out/fond/`) ; bruit = écart des jumelles (prédateurs 1-18 %).
**Prédictions** (écrites avant) :
- **V1** : la boîte retient ses dispersants : installés de 0,01-0,04 à 0,10 ou plus par bête et par an, émigrés de
  0,26-0,29 à moins de 0,20, 4/4 (les terres non marquées entre les territoires sont nombreuses : (c2) mesurait des
  territoires de 10-15 km²).
- **V2** : plus de prédateurs dans la boîte, au-delà du bruit, sur 3 seeds au moins, et la faim plus la lutte prennent une
  part plus grande des morts, 4/4.
- **V3** : la mort en route est faible : faim et lutte des meutes en route sous 10 % des dispersants (sans homme moderne,
  sources).
- **V4** : distance d'installation médiane sous 10 km (première maille libre), contre 90-130 km au terrain. Si elle tient,
  le pays « libre » du modèle est trop facile à trouver : les marques ne couvrent qu'une partie du territoire réel.

**Mesuré** (2026-12-05, `1bfd77b` contre `be7cde1` à fond 0,09, `out/lou/lou_route.py`, sorties `out/route/` et
`out/fond/`) ; ans 46-60, par bête et par an, sauf mention :

| seed | var | préd. méd (min) | Δ préd (bruit) | cerfs | aurochs | installés | émigrés | faim | lutte | fond | part faim+lutte | km install. méd [q1-q3] | préd. an 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 42 | fond | 266 (246) | | 12 858 | 12 914 | 0,026 | 0,257 | 0,05 | 0,02 | 0,19 | 0,27 | | 152 |
| 42 | route | 131 (63) | −51 % (3 %) | 250 | 10 398 | 0,124 | 0,096 | 0,12 | 0,03 | 0,18 | 0,46 | 5,8 [3,0-10,2] | 446 |
| 7 | fond | 315 (287) | | 96 | 30 666 | 0,014 | 0,294 | 0,02 | 0,01 | 0,18 | 0,17 | | 103 |
| 7 | route | 372 (337) | +18 % (1 %) | 142 | 18 990 | 0,080 | 0,172 | 0,08 | 0,05 | 0,18 | 0,43 | 7,9 [3,2-13,2] | 446 |
| 1337 | fond | 298 (268) | | 12 646 | 4 936 | 0,033 | 0,273 | 0,08 | 0,03 | 0,19 | 0,36 | | 244 |
| 1337 | route | 169 (119) | −43 % (7 %) | 83 | 10 884 | 0,172 | 0,093 | 0,11 | 0,07 | 0,18 | 0,50 | 5,7 [3,0-10,9] | 299 |
| 2024 | fond | 284 (250) | | 1 136 | 32 850 | 0,015 | 0,290 | 0,02 | 0,01 | 0,19 | 0,16 | | 119 |
| 2024 | route | 293 (238) | +3 % (18 %) | 49 | 18 307 | 0,108 | 0,129 | 0,11 | 0,04 | 0,18 | 0,45 | 9,6 [4,3-15,2] | 506 |

Série (prédateurs / cerfs, ans 10, 20, 30, 40, 60) : route 42 264/23 632, 446/23 527, 369/10 810, 110/797, 174/49 ;
fond 42 66/48 552, 152/53 980, 206/28 555, 266/17 793, 273/8 778 ; les trois autres seeds ont la même forme (route : pic
de 300-570 prédateurs aux ans 15-25, cerfs à 10-45 têtes à l'an 60 ; fond : montée lente, cerfs à 15-7 822 à l'an 60).
Route en jours : 2,2-4,0 jours-bête de route par dispersant.

**Verdict** :
- **V1 tenue sur 3/4** (seuil écrit : 4/4) : émigrés de 0,26-0,29 à 0,09-0,17 (4/4 sous 0,20) ; installés de 0,01-0,03 à
  0,08-0,17 (au-dessus de 0,10 sur 3/4, la seed 7 à 0,080). La boîte garde ses dispersants ; son bord en laisse encore partir un
  tiers à la moitié.
- **V2 réfutée sur le nombre, confirmée sur les morts** : aux ans 46-60, plus de prédateurs au-delà du bruit sur une seule
  seed (7) ; deux seeds en ont moitié moins (42, 1337). La part faim + lutte passe de 0,16-0,36 à 0,43-0,50 (4/4). La
  prédiction visait le mauvais régime : les prédateurs ne s'installent pas à un niveau plus haut, ils **dépassent** — 2 à
  4 fois le fond aux ans 10-25 (4/4) — mangent les cerfs (10-250 têtes à l'an 60, 4/4) et retombent où ils n'ont plus que
  l'aurochs à chasser. Au fond, les cerfs baissent aussi (4/4), mais lentement ; la route avance leur chute de 20-30 ans.
- **V3 tient** : bornée entre 0,0-0,7 % des dispersants (années passées entières en route) et 20-29 % (toutes les morts
  des années où la meute a été en route, installée ensuite comprise : borne haute grossière). Avec 2-4 jours de route par
  dispersant et 0,3-0,5 mort par bête et par an toutes causes, la mort en route vaut ≈ 0,3 % : négligeable. L'instrument
  ne sépare pas route et résidence dans l'année ; à affiner si la route s'allonge.
- **V4 tient** : installation à 5,7-9,6 km de la meute mère (médiane), après 2-4 jours, contre 90-130 km et 1-265 jours au
  terrain. **Le pays libre est trop facile à trouver** : la première maille sans marque fraîche suffit, et les marques ne
  couvrent qu'une partie du territoire qu'une meute tient au réel. C'est maintenant ce qui fixe le nombre de prédateurs :
  ils remplissent les trous entre les marques jusqu'à ce que les proies cèdent.

**Ce que j'ai pu manquer** :
- La boîte (disque de 1 024 km²) exporte encore 0,09-0,17 par bête et par an ; sur l'île, ce flux resterait et le
  dépassement serait plus fort.
- Le dépassement peut venir de la vitesse d'installation (2-4 jours), pas seulement du nombre installé : une meute fille
  qui se pose à 6 km occupe un pays que ses proies partagent avec sa mère. Une route plus longue étalerait la croissance
  sans forcément baisser le niveau.
- La chute des cerfs existe déjà au fond (4/4) : la route la précipite, elle ne la crée pas. Un banc plus long que 60
  ans dirait si le couple aurochs-prédateurs restant tient.
- Le fond 0,09 reste au-dessus des 0,02-0,05 d'Adams : le baisser ajouterait des prédateurs à un système qui dépasse
  déjà.

## Débat (2026-12-05, contre-lecture des dispersants qui voyagent)
1. **V4 censurée par la boîte** (rayon ≈ 18 km) : les dispersants qui iraient loin sortent et comptent comme émigrés (la
   moitié) ; médiane de distance et jours de route ne portent que sur ceux qui se posent près. **Retenu** : V4 n'est pas
   jugeable dans la boîte ; il faut la distance et la durée de tous, ou l'île (où personne n'émigre).
2. **Autre explication : la boîte ne fuit plus** ; le saut de 16-40 km jetait presque tout dehors, la route a fermé une
   soupape, et le pays fermé remplit toute terre non marquée faute de réponse numérique. **Retenu comme rivale** : les
   chiffres ne la séparent pas de « pays libre trop facile » ; l'île la tranche (le fond y fuit aussi peu que la route).
3. **Les marques sont des pointillés** (une maille de 4 km² par tick, 21 jours ; le dispersant ne teste que sa maille).
   **Retenu, vérifié** (`out/route/`, observation) : 42-54 % des installations se font à moins de 8 km de la position de
   la mère à la fission (`PREDATOR_TERRITORY_TILES`), donc souvent dans les trous de son territoire. Le défaut est la
   couverture des marques autant que la rareté du pays libre. Allonger les marques ou élargir le test serait régler un
   résultat (règle 10) : écarté comme correctif.
4. **V2 « confirmée sur les morts » ne tient pas** : la hausse de faim + lutte vient de la chute des cerfs. **Retenu,
   vérifié** : chez les résidents (années sans route), faim 0,04-0,05 et lutte 0,03-0,04 aux ans 10-25 (pic des
   prédateurs), faim 0,06-0,09 et lutte 0,02-0,03 aux ans 46-60 (cerfs effondrés). V2 est réfutée sur le nombre et sur le
   mécanisme. Au pic, la faim ne monte pas : **la réponse numérique manque**.
5. **V3 tient par construction** : la borne basse est nulle par définition (aucune année entière en route), le 0,3 % est
   déduit d'un risque de résident. **Retenu** : V3 non jugée ; il faut les morts datées et étiquetées « en route ».
6. **Ans 46-60 dans un autre régime** (après l'effondrement ; bruit des jumelles mesuré dans le régime du fond).
   **Retenu** : juger par phases (montée, pic, creux) avec les jumelles de chaque variante.
7. **V1 assouplie a posteriori**. **Retenu** : corrigé en « tenue sur 3/4 ».
8. **Aurochs dans les deux sens** (1337 +120 %, 7 et 2024 −38 à −44 %) : la chute des cerfs libère la place des
   aurochs sur une seed seulement. **Retenu** comme voisin à lire ; « retombent où ils n'ont plus que l'aurochs » vaut
   pour 42 et 1337.
**Prochain pas proposé** : instrumenter (sort, distance et durée des émigrés ; morts en route datées), juger sur l'île ;
si le pays libre reste en cause, faire partir les dispersants **seuls** et fonder une meute à la **rencontre** de deux
solitaires sur une terre sans marque (le nombre de meutes naît des rencontres, de la chasse en solitaire et des morts
qui en découlent ; « partir ensemble » cesse d'être posé). Question de vision posée à l'utilisateur.

**Décision de l'utilisateur** (2026-12-05, CADRAGE §47) : **les dispersants partent seuls et une meute naît de la
rencontre de deux solitaires sur une terre sans marque** ; **la voie B se juge sur l'île**. Ordre : d'abord le témoin
`1bfd77b` sur l'île (4 seeds, il tranche aussi la rivale « la boîte ne fuit plus », point 2), avec l'instrument des morts
en route datées ; puis les solitaires, un changement.

## La boîte fermée : le témoin des solitaires (2026-12-05, CADRAGE §47.3)

**Code** : `Sim::fauna_box_closed` (banc : `CAIRN_BOITE_FERMEE=1`) : le dispersant qui passe le bord y est ramené, cap
vers le centre ; plus d'émigration. Test `dans_la_boite_fermee_le_dispersant_revient_du_bord` (vu échouer : émigré).
Instrument : `#n` gagne `route_fond`, `route_faim`, `route_lutte` (morts des ticks passés en route) et `route_perdus`
(reste effacé d'une meute en route tombée sous `PACK_MIN`) ; il répond aux points 1 et 5 du débat.
**Mesure** : code des dispersants qui voyagent + boîte fermée, fond 0,09, 4 seeds × 2 jumelles (tirages 0 et 1), 60 ans,
Pi. Jugé par phases (montée ans 1-15, pic, ans 46-60) contre la boîte ouverte (`out/route/`) ; le bruit est l'écart
des jumelles de cette variante.
**Prédictions** (écrites avant) :
- **T1** : émigrés nuls (construction) ; installés ≈ dispersants, 0,20-0,30 par bête et par an aux ans 46-60.
- **T2** : le pic des prédateurs est plus haut que dans la boîte ouverte (446-506 aux ans 15-25) sur 4/4 et arrive au
  plus tard au même âge ; cerfs sous 300 têtes à l'an 60, 4/4.
- **T3** : installation médiane encore sous 10 km et sous 7 jours de route (4/4) : si elle tient, la boîte ouverte ne
  censurait pas V4 et le pays libre reste trop facile ; si elle dépasse 20 km, la censure expliquait V4.
- **T4** : morts en route (fond + faim + lutte + perdus) sous 5 % des dispersants (4/4), la route étant courte.

**Mesuré** (2026-12-06, `f7c0b55`, Pi, `out/ferme/`, `out/lou/lou_ferme.py`) ; boîte fermée, tirages 0 / 1, contre la
boîte ouverte (`1bfd77b`, tirage 0) ; flux par bête et par an aux ans 46-60 ; km : médiane sur toute la run :

| seed | var | préd. an 15 | pic (an) | préd. méd 46-60 (min) | cerfs méd 46-60 / an 60 | aurochs | installés | émigrés | morts en route / dispersant | jours de route / dispersant | km |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 42 | ouverte | 411 | 446 (20) | 131 (63) | 250 / 49 | 10 398 | 0,124 | 0,096 | | 2,2 | 9,8 |
| 42 | fermée t0 / t1 | 443 / 391 | 463 (20) / 423 (16) | 168 (126) / 210 (128) | 7 / 6 ; 27 / 4 | 12 983 / 14 214 | 0,197 / 0,209 | 0 | 0,079 / 0,083 | 5,6 / 6,7 | 13,4 / 12,8 |
| 7 | ouverte | 399 | 473 (24) | 372 (337) | 142 / 45 | 18 990 | 0,080 | 0,172 | | 4,0 | 8,7 |
| 7 | fermée t0 / t1 | 479 / 470 | 499 (17) / 492 (18) | 386 (338) / 335 (295) | 0 / 0 ; 0 / 0 | 18 231 / 16 529 | 0,212 / 0,219 | 0 | 0,158 / 0,130 | 12,4 / 11,6 | 13,1 / 12,4 |
| 1337 | ouverte | 233 | 309 (22) | 169 (119) | 83 / 23 | 10 884 | 0,172 | 0,093 | | 2,7 | 7,3 |
| 1337 | fermée t0 / t1 | 231 / 240 | 267 (12) / 275 (14) | 190 (172) / 216 (194) | 2 / 0 ; 15 / 4 | 10 617 / 11 116 | 0,230 / 0,228 | 0 | 0,096 / 0,105 | 7,3 / 8,4 | 10,4 / 10,9 |
| 2024 | ouverte | 402 | 580 (23) | 293 (238) | 49 / 10 | 18 307 | 0,108 | 0,129 | | 3,7 | 8,5 |
| 2024 | fermée t0 / t1 | 463 / 488 | 468 (16) / 562 (17) | 337 (307) / 351 (270) | 0 / 0 ; 2 / 3 | 16 958 / 18 900 | 0,195 / 0,191 | 0 | 0,119 / 0,112 | 10,7 / 10,2 | 12,3 / 11,9 |

Morts en route par cause (part des dispersants) : **lutte 7-14 %**, reste effacé 0,4-1,5 %, fond 0,1-0,3 %, faim
0-0,2 % ; par bête et par an de route, la lutte vaut 3,4-4,7 (résidents : 0,01-0,03). Bruit des jumelles (prédateurs,
médiane 46-60) : 4-22 %.

**Verdict** :
- **T1 tenue sur 5/8 runs** (seuil 0,20-0,30) : émigrés nuls ; installés 0,19-0,23, à peine sous le seuil sur 42 t0 et
  2024 (0,191-0,197). Presque tous les dispersants s'installent.
- **T2 réfutée sur la hauteur du pic, tenue sur son âge et sur les cerfs** : pic plus haut que dans la boîte ouverte sur
  3 runs sur 8 seulement (l'écart des jumelles au pic atteint 40-94 têtes) ; il arrive plus tôt (ans 12-20 contre
  20-24, 8/8) ; cerfs à 0-6 têtes à l'an 60 (8/8, ils disparaissent). Aux ans 46-60, prédateurs de −10 à +60 %
  contre l'ouverte, dans le bruit sur 7 et 2024.
- **T3 réfutée** : installation à 10-13 km (8/8 au-dessus de 10 km), route de 6-12 jours-bête par dispersant contre 2-4.
  La boîte ouverte censurait (point 1 du débat), mais peu : on reste loin des 90-130 km et des mois du terrain. **Le
  pays libre reste trop facile à trouver.**
- **T4 réfutée** : 8-16 % des dispersants meurent en route (seuil 5 %), presque tous **dans la lutte** en traversant les
  territoires. La lutte de (c5) frappe à chaque contact ; un groupe qui traverse un pays plein en croise beaucoup en une
  semaine. Au terrain (Gates, Adams 2008), les tués par des loups font 0,063 par an sur toute la population ; une
  semaine de route en coûte ici 0,07-0,14 par dispersant. Ordre de grandeur à reprendre avec les solitaires (seuls, ils
  perdront chaque lutte : `STRIFE_ODDS_PER_WOLF`).

**Ce que j'ai pu manquer** : la boîte fermée de 1 024 km² est une petite île ; les meutes y sont serrées, et le bord
renvoie vers le centre plein les dispersants qui l'atteignent, ce qui allonge leur route et leurs luttes. Les cerfs
disparaissent avant la fin dans les deux boîtes : la réponse numérique (faim qui ne monte pas au pic) reste l'inconnue
sous le dépassement, et les solitaires ne la toucheront pas directement.

## Les solitaires (2026-12-06, CADRAGE §47.1)

**Sources** (`SOURCES.md`, « couples fondateurs ») : les apparentés s'évitent (2 couples apparentés sur 30 à
Yellowstone, 5,8 % en Scandinavie) ; fonder rapporte 11 fois plus de reproduction que rejoindre. Non trouvé : la part
des meutes fondées par deux dispersants, la part des dispersants partis seuls, la durée et la distance jusqu'au couple.
**Code** :
- `solitaires` : une meute qui disperse fait partir autant de solitaires que de loups entiers, l'effectif continu
  partagé (3,4 → 3 × 1,13) ; caps écartés de l'angle d'or, sans tirage ; chacun porte sa meute natale (`Pack::natal`).
- Fondation, au début du tour (avant la lutte) : deux solitaires de meutes natales différentes, à portée d'odorat l'un
  de l'autre, chacun sur une maille que nulle autre meute n'a marquée de frais, fondent une meute : le plus ancien (id
  le plus bas) reçoit l'autre (effectif, jeunes, viande, estomac ; réserves pondérées) et s'installe là. L'autre sort à
  zéro (aucune mort comptée). Un solitaire seul ne s'installe jamais ; deux frères ne fondent pas ensemble.
- Ce qui reste posé : la part qui disperse (75 % / 8 %) ; un solitaire ne rejoint pas une meute ni un loup territorial
  seul (non trouvé au terrain, à reprendre si les solitaires errent trop) ; deux solitaires se battent encore s'ils se
  croisent sur une terre marquée (la lutte de (c5) ne regarde pas qui elle oppose).
**Tests** (vus échouer avant, sous l'ancienne règle d'installation pour les deux premiers) :
`un_solitaire_seul_ne_s_installe_pas`, `deux_freres_ne_fondent_pas_ensemble`,
`deux_solitaires_de_meutes_differentes_fondent_une_meute`, `la_dispersion_part_en_solitaires`. Le test de §46.2
(`un_dispersant_voyage_puis_s_installe_hors_des_marques`) devient le garde-fou
`en_pays_marque_deux_solitaires_ne_fondent_pas` : deux solitaires lâchés ensemble s'écartent et ne se retrouvent pas
en 15 jours, ce qui est le mécanisme voulu.
**Cas limite vu en écrivant les tests** : l'effectif est continu et une meute sort sous `PACK_MIN` = 1 ; un solitaire
d'exactement 1,0 meurt au premier tick de fond. Un solitaire vit de sa marge au-dessus de 1 (0-1 loup, part de
`dispersers / floor(dispersers)`) : au fond seul (0,09 par an), 0,13 de marge dure ≈ 1,4 an ; une seule mort de lutte
le tue. À lire dans `route_perdus` ; si ce reste effacé domine les morts en route, la mort du solitaire est un artefact
du continu, pas ce qu'il vit.
**Mesure** : boîte fermée, fond 0,09, 4 seeds × tirages 0 et 1, 60 ans, Pi ; contre la boîte fermée (`out/ferme/`) ;
par phases ; bruit = écart des jumelles (4-22 % sur les prédateurs, 40-94 têtes au pic).
**Prédictions** (écrites avant) :
- **S1** : la route s'allonge : jours de route par dispersant au moins triplés (6-12 → 20 ou plus) et installation
  médiane à 15 km ou plus, 4/4.
- **S2** : la route tue : morts en route de 8-16 % à 20-50 % des dispersants, 4/4, surtout dans la lutte (un solitaire
  perd presque toujours contre une meute : `STRIFE_ODDS_PER_WOLF`).
- **S3** : moins de meutes fondées : pic des prédateurs plus bas que la boîte fermée, au-delà de l'écart des jumelles,
  sur 3 seeds au moins, et plus tardif.
- **S4** : les cerfs tombent plus tard (au moins 10 ans de plus avant 300 têtes, 3/4), sans forcément survivre : la
  réponse numérique manque toujours.
- **Ce qui réfuterait le mécanisme** : des solitaires qui s'accumulent sans se trouver (plus de solitaires en route que
  de meutes installées à l'an 30) ou des prédateurs qui s'éteignent ; l'un comme l'autre va à l'utilisateur.

## Débat (2026-12-06, pré-mortem des solitaires)
1. **Les solitaires se battent contre leur meute au départ** : nés sur la place de leur mère, ils sont au contact de
   leur mère et de leurs frères au tick suivant ; la lutte ne regarde ni la parenté ni les marques. Contre une mère de 4,
   un solitaire de 1,1 perd ≈ 92 % des tirages et meurt une fois sur onze dès la première heure ; le témoin (groupes)
   le subit aussi, moins. **Retenu, défaut par construction** (un départ n'est pas une rencontre) : la lutte épargne
   les apparentés (mère et fille, frères), commit à part, avant les solitaires ; le témoin se refait avec.
2. **Le couple fondé peut rester stérile** : une portée exige `adults >= 2.0` ; un couple réduit sous 2 par la route
   garde son territoire ≈ 7,7 ans sans jamais mettre bas. **Retenu** : artefact du continu, comme le point 3. Question
   à l'utilisateur (morts entières, loup par loup).
3. **`route_perdus` ne tranche pas** : toute mort hors lutte finit par l'effacement d'un reste proche de 1 ; un solitaire
   de 1,1 réussit 2 % de ses attaques sur le cerf, 0,6 % sur l'aurochs : la faim mange sa marge, sa vie est réglée par
   elle. **Retenu** : le garde-fou écrit plus haut ne vaut pas ; la mort du solitaire en continu est un artefact.
4. **La rencontre à 0,4 km vue une fois par heure** (pas de 0,75 km : deux solitaires qui se croisent peuvent se
   manquer) ; au terrain, l'appariement passe par les marques et les hurlements d'un loup seul fixé (à sourcer) ; « un
   solitaire seul ne s'installe jamais » est une porte tout ou rien. **Retenu** : question à l'utilisateur (un loup seul
   qui se fixe et marque, que trouve un solitaire de passage).
5. **La boîte fermée plafonne les distances** (rayon ≈ 18 km, le bord renvoie vers le centre). **Retenu** : S1 se lira
   contre des points tirés au hasard sur la terre non marquée de la boîte.
6. **Jours de route tronqués par les morts**. **Retenu** : séparer fondateurs et morts.
7. **Instrument** : `settled_km` ne garde que l'origine de l'aîné ; l'absorbé peut ouvrir une année parasite ; pas de
   compteur des solitaires en route à l'an 30. **Retenu** : une ligne par solitaire (sort : fondé, absorbé, tué, effacé ;
   jours et km), avant le banc.
8. **Le texte dit « lutte en pays marqué », le code la fait partout**. **Retenu** : texte corrigé par le point 1.
Vérifié par le contradicteur : déterminisme de la fondation, bilan fermé de la boîte.
**Décision** : le banc n'est pas lancé tel quel. Ordre proposé : (i) la lutte épargne les apparentés (défaut) ; (ii) les
réponses de l'utilisateur sur le continu et le loup seul ; (iii) l'instrument par solitaire ; (iv) témoin et solitaires
sur le même commit (réglage de banc), 4 seeds × 2 tirages chacun.

## Après le pré-mortem : trois changements, un banc (2026-12-06, CADRAGE §48)

1. **Un départ n'est pas une rencontre** (`0386ad7`, défaut) : les paires mère-fille et frère-frère nées sur place
   comptent comme déjà au contact ; la lutte attend qu'elles se séparent puis se retrouvent. Test
   `des_dispersants_ne_se_battent_pas_en_partant` (vu échouer : 3 rencontres au premier tick).
2. **Les morts loup par loup** (CADRAGE §48.1) : `pack_tick_obs` tire, chaque tick, la mort de chaque loup (la fraction
   restante à son poids) au taux de fond plus faim ; une mort retire un loup entier. Les causes sont comptées en
   proportion de leurs taux. Flux propre à la meute et au tick (aucun tirage décalé). `Sim::pack_whole_deaths`, vrai
   par défaut ; banc : `CAIRN_MORTS_ENTIERES=0` pour le témoin. Les naissances restent en espérance (fractions de
   louveteau) : l'effectif reste à virgule, mais il ne baisse que par loups entiers ; une meute de 1,3 est un loup seul.
   Test `un_loup_meurt_entier` (vu échouer : 0,0008 loup perdu en un tick ; 400 meutes, morts à 10 % de l'espérance).
   La lutte tuait déjà un loup entier.
3. **Les solitaires, révisés** (CADRAGE §47.1, §48.2) : les dispersants partent seuls (`solitaires`) ; un solitaire sur
   une maille que nulle meute n'a marquée de frais s'y fixe seul et marque (la règle d'installation de §46.2, inchangée) ;
   seul, il ne met pas bas (`adults >= 2`). Un solitaire en route sur une maille marquée de frais par un **loup seul**
   (adultes < 2) qui n'est pas de sa parenté (sa meute natale ou un frère) le rejoint : la meute naît. Un loup seul en
   reçoit un par tick au plus. Banc : `CAIRN_SOLITAIRES=0` pour le témoin (dispersants en groupe). Instrument : `#n`
   gagne `rejoints` (effectif reçu) et `absorbe` (effectif donné, sa distance au départ dans `km_installation`).
**Banc** : un commit, trois variantes en boîte fermée, fond 0,09, 4 seeds × tirages 0 et 1, 60 ans, Pi : (a) témoin
(`CAIRN_MORTS_ENTIERES=0 CAIRN_SOLITAIRES=0`, refait la boîte fermée avec le défaut 1 corrigé), (b) morts entières seules
(`CAIRN_SOLITAIRES=0`), (c) les deux. (b) se juge contre (a), (c) contre (b) ; les prédictions S1-S4 valent pour (c)
contre (b), relues pour le loup seul (ci-dessous).
**Tests des solitaires révisés** (vus échouer avant) : `la_dispersion_part_en_solitaires` (1 groupe au lieu de 3),
`un_solitaire_rejoint_un_loup_seul` (le solitaire passait son chemin) ; garde-fou
`un_solitaire_ne_rejoint_ni_un_frere_ni_une_meute`. Les tests de la première version (rencontre de deux errants) sont
retirés avec elle.
**Prédictions** (écrites avant ; jugées par phases, bruit = écart des jumelles de chaque variante) :
- **(b) contre (a)** : **W1** même taux moyen, mais les couples et les loups seuls durent : un loup de 1,3 vit jusqu'à
  une mort entière (≈ 11 ans au fond seul) au lieu de 3 ans de marge ; un couple de 2,5 met bas jusqu'à la mort d'un
  loup au lieu de tomber sous 2 en ≈ 2,5 ans. Plus de portées : pic des prédateurs plus haut au-delà du bruit sur 3/4.
  **W2** : la part des morts dans les morts de faim et de fond inchangée à ±10 % (mêmes taux).
- **(c) contre (b)** : **S1'** installation (seul) aussi proche qu'en (b), à ±30 % (même règle : première maille libre).
  **S2'** une meute naît plus lentement : au moins 30 % des loups seuls fixés meurent ou restent seuls sans avoir
  reçu de compagnon. **S3'** pic des prédateurs plus bas qu'en (b) au-delà du bruit sur 3/4, et plus tardif.
  **S4'** cerfs sous 300 têtes au moins 10 ans plus tard qu'en (b), 3/4. **S5'** morts en route des solitaires sous
  celles des groupes de (b) (route courte, départ sans lutte).

### Banc des trois variantes : mesuré (1a27995, `out/solo/`, `out/lou/lou_solo.py`, 2026-12-07)

Boîte fermée, fond 0,09, 60 ans, 4 seeds ; (a) tirage 0, (b) et (c) tirages 0 et 1 (bruit = écart des jumelles).
Prédateurs : an 15, pic (année), médiane des ans 46-60 ; cerfs : médiane 46-60, an 60, première année sous 300 après le
pic ; morts par loup-an aux ans 46-60 (faim, lutte, fond) et part de la faim dans faim + fond sur toute la run ; route :
morts en route par dispersant (dont lutte) ; km : médiane de l'installation ; (c) : loups seuls fixés, ceux qui ont reçu
un compagnon, ceux encore seuls à l'an 60.

| seed | var | an15 | pic (an) | 46-60 | cerfs 46-60 | an60 | <300 | faim | lutte | fond | part faim | route | dont lutte | km | fixés | reçus | seuls 60 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 42 | a | 397 | 397 (15) | 245 | 22 | 8 | 32 | 0,195 | 0,050 | 0,179 | 0,51 | 0,097 | 0,084 | 12,7 | | | |
| 42 | b0 | 428 | 464 (23) | 180 | 443 | 117 | 55 | 0,170 | 0,037 | 0,165 | 0,53 | 0,114 | 0,103 | 12,2 | | | |
| 42 | b1 | 422 | 422 (15) | 264 | 4 | 0 | 28 | 0,204 | 0,056 | 0,164 | 0,56 | 0,076 | 0,069 | 12,4 | | | |
| 42 | c0 | 343 | 504 (23) | 238 | 1 | 0 | 33 | 0,184 | 0,063 | 0,179 | 0,51 | 0,180 | 0,153 | 8,6 | 1137 | 733 | 9 |
| 42 | c1 | 320 | 454 (23) | 247 | 2 | 0 | 32 | 0,189 | 0,069 | 0,175 | 0,50 | 0,156 | 0,132 | 8,7 | 1088 | 713 | 7 |
| 7 | a | 456 | 500 (20) | 356 | 0 | 0 | 26 | 0,162 | 0,090 | 0,175 | 0,46 | 0,148 | 0,128 | 12,7 | | | |
| 7 | b0 | 519 | 520 (17) | 325 | 0 | 0 | 27 | 0,191 | 0,062 | 0,159 | 0,53 | 0,119 | 0,107 | 12,9 | | | |
| 7 | b1 | 546 | 569 (19) | 397 | 0 | 0 | 24 | 0,186 | 0,076 | 0,171 | 0,51 | 0,137 | 0,122 | 13,5 | | | |
| 7 | c0 | 396 | 803 (23) | 275 | 2 | 0 | 31 | 0,203 | 0,060 | 0,165 | 0,48 | 0,311 | 0,267 | 9,5 | 1381 | 1037 | 6 |
| 7 | c1 | 524 | 748 (20) | 338 | 0 | 0 | 31 | 0,190 | 0,075 | 0,165 | 0,46 | 0,314 | 0,266 | 10,0 | 1440 | 1107 | 10 |
| 1337 | a | 182 | 237 (10) | 204 | 0 | 0 | 22 | 0,160 | 0,083 | 0,170 | 0,50 | 0,069 | 0,061 | 10,3 | | | |
| 1337 | b0 | 274 | 285 (14) | 185 | 0 | 0 | 26 | 0,216 | 0,072 | 0,154 | 0,54 | 0,062 | 0,055 | 11,0 | | | |
| 1337 | b1 | 235 | 282 (13) | 243 | 0 | 0 | 23 | 0,171 | 0,095 | 0,169 | 0,52 | 0,085 | 0,074 | 10,0 | | | |
| 1337 | c0 | 256 | 409 (22) | 142 | 25 | 13 | 33 | 0,168 | 0,069 | 0,169 | 0,49 | 0,218 | 0,186 | 7,4 | 952 | 547 | 2 |
| 1337 | c1 | 345 | 411 (18) | 187 | 123 | 43 | 26 | 0,147 | 0,081 | 0,188 | 0,48 | 0,237 | 0,203 | 6,4 | 841 | 461 | 1 |
| 2024 | a | 457 | 484 (14) | 284 | 0 | 0 | 28 | 0,190 | 0,052 | 0,173 | 0,49 | 0,124 | 0,108 | 12,1 | | | |
| 2024 | b0 | 468 | 482 (13) | 285 | 0 | 0 | 26 | 0,215 | 0,051 | 0,176 | 0,53 | 0,081 | 0,074 | 11,4 | | | |
| 2024 | b1 | 494 | 532 (16) | 283 | 0 | 0 | 28 | 0,211 | 0,043 | 0,168 | 0,52 | 0,106 | 0,095 | 11,9 | | | |
| 2024 | c0 | 263 | 785 (22) | 306 | 3 | 0 | 30 | 0,222 | 0,055 | 0,154 | 0,51 | 0,255 | 0,217 | 8,9 | 1231 | 875 | 12 |
| 2024 | c1 | 141 | 726 (23) | 281 | 1 | 0 | 32 | 0,204 | 0,052 | 0,173 | 0,49 | 0,232 | 0,198 | 9,3 | 1236 | 863 | 9 |

**Verdicts** :
- **W1 réfuté** (pic plus haut au-delà du bruit sur 1/4 seulement : 1337, +45 pour un bruit de 3 ; ailleurs l'écart
  b−a, 0 à +69, reste dans le bruit des jumelles de (b), 42 à 50). Les morts entières ne changent pas le pic de façon
  lisible ; la tendance va vers le haut (b ≥ a sur 8/8 runs au pic).
- **W2 tenu de justesse** : la part de la faim passe de 0,46-0,51 à 0,51-0,56, +4 à +15 % relatifs, au-dessus de ±10 %
  sur seed 7 seulement ; mais le sens est le même sur 8/8 : avec des morts entières, un peu plus de loups meurent de
  faim. Explication possible, non mesurée : les petites meutes vivent plus longtemps et ce sont elles qui ont faim.
- **S1' réfuté vers le bas** : les solitaires s'installent plus près que les groupes, 6,4-10,0 km contre 10,0-13,5,
  −22 à −34 % (2/4 hors de ±30 %). Rien ne les éloigne : ils prennent la première maille libre, et seuls, ils sont
  plus nombreux à en trouver une tôt.
- **S2' tenu sur 2/4, limite sur 1, réfuté sur 1** : la part des loups seuls fixés qui n'ont jamais reçu de compagnon
  est de 36-37 % (42), 23-25 % (7), 43-45 % (1337), 29-30 % (2024). Presque tous meurent seuls : 1 à 12 restent seuls
  à l'an 60 sur 841-1 440.
- **S3' réfuté à l'inverse** : le pic est **plus haut** qu'en (b) au-delà du bruit sur 3/4 (7 : 748-803 contre
  520-569 ; 1337 : 409-411 contre 282-285 ; 2024 : 726-785 contre 482-532 ; 42 dans le bruit), et plus tardif sur 3/4
  (ans 18-23 contre 13-19). Le départ est plus lent sur 2/4 (an 15 : 2024 141-263 contre 468-494), puis le pic monte
  plus haut : chaque solitaire fixé est un territoire, chaque compagnon reçu fait une meute qui met bas.
- **S4' réfuté** : les cerfs passent sous 300 têtes 3 à 7 ans plus tard qu'en (b) (ans 26-33 contre 23-28), pas
  10 ; ils tombent à 0-3 têtes sur 6/8 runs, et seul 1337 en garde 13-43 à l'an 60.
- **S5' réfuté à l'inverse** : 16-31 % des solitaires meurent en route, contre 6-14 % des groupes, et presque tous
  dans la lutte (85 %). Un loup seul perd la lutte qu'un groupe tient, et chaque solitaire fait sa propre route.

**Ce qui ressort** : aucune des trois variantes ne garde les cerfs dans la boîte fermée ; sur la phase 46-60, les
prédateurs sont du même ordre (142-397) et la faim par loup aussi (0,15-0,22 par loup-an). Partir seul fait plus de
territoires, donc plus de meutes, un pic plus haut et plus tardif. Le dépassement ne vient pas de la dispersion en
groupe. Ce qui manque toujours est ce qui freine les loups quand les proies baissent (réponse numérique, déjà noté).

**Ce que j'ai pu manquer** :
- Le bruit de (a) n'est pas mesuré (un seul tirage) : W1 se juge sur le bruit de (b).
- « Fixés » compte toute meute qui s'installe sans avoir été absorbée. En (c), c'est un loup seul ; mais une meute née
  d'un solitaire et d'un compagnon, qui redisperse ensuite, ne compte qu'une fois : le compte est par identité, pas
  par installation.
- La lutte en route des solitaires dépend de `STRIFE_ODDS_PER_WOLF` (2,4), une constante qui n'a pas été sourcée pour
  un loup seul face à une meute. Le chiffre de 16-31 % de morts en route n'est pas comparé au terrain.
- Les cerfs tombent à zéro dans les trois variantes : les comparaisons de pic se font dans un monde où la proie
  principale disparaît, ce qui n'est pas le régime d'un parc réel.

### Contre-lecture (2026-12-07) et trois lectures gratuites

Le contradicteur (premier tour) retient le constat (pic plus haut en (c), 3/4, écart 200-280 pour un bruit de 40-50)
et conteste le mécanisme et la conclusion :
1. la réponse numérique existe (portée `WOLF_LITTER * c`, faim `starvation(c)`) ; ce qui garde 142-397 prédateurs
   aux ans 46-60 sans cerfs peut être l'**aurochs** (compétition apparente) → **retenu**, lecture L1 ;
2. le pays libre n'est borné que par la fraîcheur d'une maille de 4 km² : plafond **géométrique**, pas trophique →
   **retenu**, lecture L2 ;
3. une portée par meute de 2 adultes ou plus : fragmenter en couples multiplie les naissances par adulte → **retenu**
   avec L2 (loups par meute) ;
4. un départ lent laisse grossir les cerfs, qui nourrissent un dépassement plus fort (retard) → **retenu**, L3 ;
5. « le dépassement ne vient pas de la dispersion en groupe » ne vaut que dans la boîte fermée → **retenu**, phrase
   restreinte au régime ;
6. la lutte en route (16-31 %) repose sur des constantes non sourcées pour un loup seul → **retenu** pour plus tard
   (sourceur), le sens tient ;
7. `predators` compte aussi les lions → **retenu**, L4 ;
8. W2 est un effet faible mais systématique (8/8) → **retenu**, relu ainsi.

**Prédictions** (écrites avant la lecture, sur les sorties existantes) :
- **L1** aux ans 46-60, les aurochs font au moins 80 % des prises des loups, 4/4 seeds, toutes variantes.
- **L2** au pic, (c) a au moins 1,5 fois les meutes de (b) et moins de loups par meute, 3/4.
- **L3** l'année du pic, les cerfs de (c) dépassent ceux de (b) d'au moins 30 %, 3/4 (sinon le retard n'explique pas).
- **L4** lions = 0 partout.

**Lectures (mêmes sorties, `out/lou/lou_lire.py`, `out/lou/lou_espece.py`)** :
- **L4 réfuté, et il défait la première lecture** : des lions des cavernes vivent dans la boîte sur 3 seeds sur 4
  (7, 1337, 2024 ; aucun sur 42), et `predators` les compte avec les loups. Les solitaires s'appliquent aux lions aussi
  (le code ne distingue pas l'espèce). Les verdicts W1 et S3' ci-dessus portent donc sur loups + lions. Les deux
  espèces se partagent la boîte, et laquelle domine dépend du tirage : 2024 (b), loups 208 contre 447 et lions 308
  contre 87 entre les jumelles. Les chiffres de la boîte fermée (T1-T4) mêlaient aussi les deux.
- **Loups seuls, (c) contre (b)** : pic 454-504 contre 422-464 (42), 474-529 contre 215-293 (7), 161-253 contre 146-216
  (1337), 177-690 contre 208-447 (2024). Plus haut au-delà du bruit sur 1/4 (7) ; ailleurs dans le bruit, qui atteint
  250 têtes sur 2024. **S3' reste réfuté** (jamais plus bas), mais « pic plus haut » ne tient que pour loups + lions.
- **Ce qui tient par espèce** : loups, installation à 6,3-9,5 km contre 10,0-12,7 (S1' réfuté vers le bas) ; morts en
  route 16-30 % contre 7-15 %, presque toutes dans la lutte (S5' réfuté à l'inverse) ; loups seuls fixés sans compagnon
  36 % (42), 22-24 % (7), 42-45 % (1337), 29-35 % (2024) (S2' tenu sur 2/4). Lions : la même chose (route 21-35 % contre
  6-13 %, 7,0-11,6 km contre 9,8-13,8).
- **L1 tenu** : aux ans 46-60, les aurochs font 86-100 % des prises (loups et lions confondus), 4/4. Les prédateurs
  vivent des aurochs (8 000-19 600 têtes) quand les cerfs ont disparu : compétition apparente.
- **L2 tenu pour les meutes, réfuté pour la taille** : au pic, (c) a 1,4-1,5 fois les meutes de (b) sur 3/4 (42 dans
  le bruit), mais pas moins de bêtes par meute (6,3-6,8 contre 5,9-7,1).
- **L3 tenu** (3/4) : l'année du pic, les cerfs de (c) dépassent ceux de (b) de 70 à 300 % (7 : 5 456-7 519 contre
  1 549-2 488 ; 1337 : 9 025-9 529 contre 4 887-4 905 ; 2024 : 8 641-9 162 contre 5 376-5 559 ; 42 non). À l'an 15,
  ils sont 3 à 5 fois plus nombreux en (c) (sauf 42). Le départ lent laisse les cerfs grossir, et ce stock nourrit
  un pic plus haut et plus tardif : le retard explique au moins une part du pic, avec le nombre de meutes.

**Conclusion relue** : dans la boîte fermée, partir seul ne retient pas les prédateurs ; le départ est plus lent, les
cerfs grossissent d'abord, puis tombent quand même (sous 300 têtes aux ans 26-33 contre 23-28). Après, loups et lions
vivent des aurochs. Ce qui manque ne se réduit pas à la réponse numérique : la proie qui disparaît ne nourrit plus,
mais l'autre proie nourrit les prédateurs qui achèvent la première.
**Ce que j'ai pu manquer** (ajout) : les solitaires des lions n'ont pas été décidés (CADRAGE §47 parle des loups) ; et
la lutte entre loups et lions, si elle existe dans le code, n'a pas été lue.

**Défaut trouvé à la lecture** (c6af4a0) : le bloc du couple ne regardait pas l'espèce ; un lion solitaire rejoignait
un loup seul et l'inverse (2-4 % de l'effectif reçu sur les runs à lions, d'après `rejoints` contre `absorbe` par
espèce). Test `un_lion_ne_rejoint_pas_un_loup_seul`, vu échouer, puis corrigé.
**Décisions de l'utilisateur** (CADRAGE §49) : les lions dispersent en groupe (les runs (c) sont refaites) ; prochain
pas, le territoire selon les proies. Tests (vus échouer avant) : `les_lions_partent_en_groupe`,
`un_lion_ne_rejoint_pas_un_lion_seul`.

### Runs (c) refaites, lions en groupe (96c0fa3, `out/solo2/`)

Même banc que (c) : boîte fermée, morts entières, solitaires, fond 0,09, 60 ans, 4 seeds × tirages 0 et 1 ; plus
(b) seed 7 tirage 0 sur 3 ans, pour vérifier que (b) n'a pas bougé.
**Prédictions** (écrites avant) :
- **R0** seed 42 (aucun lion) : (c) refait est identique bit à bit à (c) de 1a27995, tirages 0 et 1 ; (b) seed 7 sur
  3 ans identique au début de (b) de 1a27995.
- **R1** lions de (c) refait comme les lions de (b) : morts en route 6-13 % des dispersants, installation à 10-14 km,
  aucun lion seul fixé qui reçoive un compagnon.
- **R2** loups de (c) refait contre (b), espèce par espèce : installation plus proche (6-10 km contre 10-13), morts
  en route plus nombreuses (16-30 % contre 7-15 %), pic jamais plus bas au-delà du bruit ; cerfs sous 300 têtes au
  plus 7 ans plus tard qu'en (b), 3/4.

## Le territoire selon les proies (CADRAGE §49.2) : lecture du code et mesure de départ

**Ce que fait le code** (`update_packs`) : une meute marque la maille de 2 km où elle se trouve (marque fraîche
21 jours) ; elle erre autour de son centre, revient au-delà de 8 km (`PREDATOR_TERRITORY_TILES`), et **tourne devant
toute marque fraîche d'une autre meute**, quelle que soit sa faim ; un dispersant s'installe sur **la première maille
sans marque fraîche**. Rien ne lie l'aire à ce qu'elle nourrit : la marque d'un voisin est un mur, et une maille de
4 km² suffit à fonder.
**Mesure de départ** (1a27995, `out/solo/`, loups et lions, la maille a un seul marqueur) : au pic, 44-122 meutes dans
1 024 km², donc **au plus 8-23 km² par meute** ; aux ans 46-60, 25-51 meutes, au plus 20-41 km², et 14-32 prédateurs
aux 100 km². Terrain (SOURCES.md) : 137-323 km² à Białowieża, 259-1 676 en Scandinavie, ≥ 800 à faible biomasse ;
2,5-3 loups aux 100 km² à 40-45° N. Les territoires sont **5 à 100 fois trop petits**, sur une biomasse d'aurochs
(8 000-19 600 têtes, 8-19 /km²) elle-même hors des fourchettes de terrain où ces relations ont été mesurées.
**Ce que disent les sources** : l'aire baisse quand le taux de rencontre des proies monte (Jędrzejewski 2007, Kittle
2015), la taille de meute n'y fait rien ; les loups tués par des loups le sont aux limites (Mech 1994 : 41 % à moins de
1 km) ; aucune équation publiée. La règle 10 interdit de poser une aire : elle doit naître de ce que la meute vit.

### La faim passe la frontière : conception, tests, prédictions (CADRAGE §49.3)

**Conception** : chaque tick, une meute fixée « ose » la terre marquée de frais par une voisine avec la chance
`1 − condition / niveau` (bornée à [0, 1]) ; ce tick-là, la marque ne l'arrête plus : elle y erre, y prend sa proie,
y marque (la maille change de marqueur) ; la lutte se joue à la rencontre, règle en place. Tirage propre à la meute et
au tick. `Sim::pack_hunger_border` (défaut 0 : la marque est un mur, le modèle en place), banc `CAIRN_FRONTIERE`.
**Les deux bouts** (règle 11B : aucune source ne chiffre la propension à franchir) : **0,2**, la frontière ne cède qu'à
la faim qui tue (`HERD_STARVING_CONDITION`) ; **1**, elle cède dès que les réserves baissent (à la condition moyenne de
0,75-0,86 mesurée aux ans 46-60, 14-25 % des ticks). La conclusion ne compte que si elle tient aux deux bouts.
**Tests** (vus échouer avant) : `une_meute_maigre_passe_la_frontiere` (réserves 0,25, niveau 1 : au moins la moitié
des heures passées chez la voisine sans mur ; mesuré 7,7 % contre 7,5 % sans mur, 0 % avant). Ma prédiction écrite
du test, « plus de 15 % », reprenait à tort les 31 % de (c2), qui mesuraient autre chose (le côté de la médiatrice) :
réfutée, test réécrit contre le plafond sans mur mesuré dans le même montage. Garde-fou
`une_meute_grasse_tient_la_frontiere` (réserves 1 au niveau 1, et 0,25 au niveau 0,2 : moins de 5 %).
**Instrument** : `cap_nature` gagne `mailles_marquees` (mailles de 4 km² marquées de frais) et `terr_km2` (leur aire
rapportée aux meutes fixées).
**Banc** : témoin = les runs (c) refaites (96c0fa3, `out/solo2/`) ; à niveau 0, le nouveau commit doit les rendre bit
à bit (seed 42, 1 an, vérifié en tête). Niveaux 0,2 et 1 : boîte fermée, morts entières, solitaires, 4 seeds × tirages
0 et 1, 60 ans.
**Prédictions** (écrites avant ; bruit = écart des jumelles ; jugées sur les loups seuls et sur loups + lions) :
- **F1** niveau 1 : aux ans 46-60, `terr_km2` au moins 1,3 fois le témoin et moins de meutes, 3/4 ; niveau 0,2 : dans
  le bruit (une meute entière sous 0,2 est rare).
- **F2** niveau 1 : morts en lutte des résidents par loup-an au moins +50 % sur le témoin, 3/4 (les limites se
  disputent, Mech 1994).
- **F3** niveau 1 : morts de faim par loup-an plus basses qu'au témoin, 3/4 (la meute maigre trouve des proies chez la
  voisine).
- **F4** dans les deux cas, `terr_km2` reste sous 100 km² : ce mécanisme seul n'atteint pas les 137-1 676 km² du
  terrain, car l'installation sur une maille libre reste permise.
- **F5** les cerfs tombent quand même (sous 300 têtes avant l'an 40) sur 3/4 : les aurochs nourrissent toujours les
  prédateurs.

### Débat (2026-12-07, pré-mortem de « la faim passe la frontière »)

1. `terr_km2` ≈ 1 024 / meutes fixées (la boîte est déjà marquée en entier) : F1 n'est qu'une prédiction, F4 est
   géométrique (la boîte ne tient que 1 à 7 territoires de terrain), et une marque exclusive n'est pas le domaine vital
   des télémétries → **retenu** : `terr_km2` écarté ; instrument à faire, le domaine vital simulé (mailles distinctes
   visitées par meute sur 90 jours et sur un an) et le chevauchement (mailles visitées par deux meutes ou plus).
2. Une audace tirée chaque heure est hachée : au premier tick sans audace, la proie tenue chez la voisine tombe et la
   meute rentre ; le test tourne à 0,75, le banc à 0,14-0,25 → **retenu** : sondes à 0,8, 0,9, 0,95 avant le banc.
3. Le bout 0,2 est sans doute nul (moins de 1 % des heures-meutes sous 0,2 ?) ; le niveau 1 n'est pas « la faim »
   (audace 10 % des heures à 0,9) → **retenu** : mesurer la distribution de la condition des meutes avant de choisir
   les bouts ; écrire avant le banc ce qu'on décide si un bout est nul.
4. Le marqueur unique fait une conquête, pas un chevauchement ; la faim peut se propager d'une meute à l'autre, et les
   zones tampons (Mech 1977) disparaissent → **retenu** : question de conception, à poser à l'utilisateur avec la forme
   de l'audace (point 2).
5. F2-F3 ont d'autres causes (moins de loups, transfert de faim) → **retenu** : relever la part des prises faites sur
   marque étrangère.
6. Les lions osent aussi, sans décision → **retenu** : question à l'utilisateur.
7. Le témoin n'a pas de mesure écrite et le rejeu bit à bit évite les lions → **retenu** : lire R0-R2, ajouter seed 7
   sur un an au niveau 0.
8. F5 n'est pas réfutable et la relation sourcée (aire contre proies) n'est pas testée → **retenu** : corrélation de
   rang par meute-an entre domaine vital et proies qu'il contient, signe négatif prédit, aussi sur la fenêtre du déclin.
**Conséquence** : pas de banc tant que les points 2, 3, 4 et 6 ne sont pas tranchés.
**Sondes du point 2** (montage du test, deux meutes affamées sans gibier ; part des heures chez la voisine, 7,5 % sans
mur) : niveau 1 à réserves 0,8 → 2,3 % ; 0,9 → 2,3 % ; 0,95 → 0,4 % ; niveau 0,2 à réserves 0,1 → 3,3 %. L'audace
tirée chaque heure ne rend qu'un tiers des incursions à 0,8-0,9 : hachée, sans être nulle.

### Après le pré-mortem : la sortie qui dure, l'intruse qui ne marque pas (CADRAGE §49.4-6)

**Décisions de l'utilisateur** : l'audace est une sortie qui dure jusqu'au repas ou au retour sur ses terres ; l'intruse
ne marque pas ; les lions suivent la même règle.
**Code** : `Pack::foray` (0 chez elle, 1 sortie sur ses terres, 2 passée chez une voisine) ; la chance de partir
`1 − condition / niveau` n'est tirée que hors sortie ; en sortie, la marque d'une voisine n'arrête ni l'errance ni la
proie, et la meute ne marque pas sur la terre d'une voisine. Au niveau 0, rien ne change (marquage et murs identiques).
**Tests** (avant / après, montage `chez_la_voisine` ; sans mur, la meute passe 21,9 % de ses heures chez la voisine
depuis que l'intruse ne marque plus, contre 7,5 % quand elle prenait les mailles) :
- `une_meute_maigre_passe_la_frontiere` (réserves 0,25, niveau 1) : 0 → 10,6 % (48 % du sans-mur ; prédit « au moins
  la moitié », **réfuté de peu** ; seuil du test 30 %) ;
- `une_sortie_dure` (réserves 0,9, niveau 1) : tirage chaque heure 0,4 % → sortie 9,0 % (41 % ; prédit 60 %,
  **réfuté** ; seuil 25 %). La sortie finit au retour : la meute revenue tourne vers son centre avant de repartir ;
- `l_intruse_ne_marque_pas` : 11 mailles prises en 20 jours → 0.
**Instruments** (`cap_nature`) : colonnes `pk_c_lt20`, `pk_c_lt50` (part des meutes fixées sous 0,2 et 0,5 de
réserves), `pk_sortie` (en sortie), `repas`, `repas_dehors` (ticks où une meute fixée a tué, dont en sortie chez une
voisine) ; lignes `#v` (meute, an, espèce, jours, mailles visitées dans l'an, moyenne sur 90 jours, proies par km² dans
ces mailles, mailles partagées avec une autre meute dans l'an) : le domaine vital d'un relevé par jour, comme un collier
VHF. `terr_km2` est retiré (≈ 1 024 / meutes fixées, pré-mortem point 1).
**Banc** (révisé) : niveau 0 (tirage 0, avec rejeu bit à bit des colonnes communes contre `out/solo2/`, seeds 42 et 7,
pour le témoin et ses nouveaux instruments ; bruit du témoin pris sur les jumelles de `out/solo2/`), niveaux 0,2 et 1
(tirages 0 et 1), 4 seeds, 60 ans, boîte fermée, morts entières, solitaires : 20 runs.
**Prédictions** (remplacent F1-F5 ; jugées par espèce, bruit = écart des jumelles) :
- **G0** au niveau 0,2, moins de 1 % des jours-meutes sous 0,2 de réserves aux ans 46-60 sur 3/4 ; **décision écrite
  avant** : si c'est le cas, ce bout est nul par construction, la conclusion se lit au niveau 1 seul et on le dit (la
  règle des deux bouts ne peut pas tenir : la propension à sortir n'a pas de bout bas mesurable).
- **G1** niveau 1 : domaine vital annuel médian des loups aux ans 46-60 au moins 1,3 fois le témoin, 3/4.
- **G2** niveau 1 : par meute-an, domaine vital et proies par km² y sont corrélés négativement (rang de Spearman
  < −0,2) sur 4/4 ; au témoin, |ρ| < 0,2 (l'aire y est tenue par les marques, pas par les proies).
- **G3** niveau 1 : 5 à 30 % des repas pris en sortie chez une voisine.
- **G4** niveau 1 : morts en lutte des résidents par loup-an au moins +50 % sur le témoin, 3/4.
- **G5** domaine vital médian sous 137 km² partout : ce mécanisme seul n'atteint pas le terrain.
**Essai de 2 ans** (niveau 1, seed 7, arbre de travail avant la porte de la faim) : 60-80 % des meutes fixées en
sortie, 6,5 % des repas pris chez une voisine, domaine vital 112-144 km² par an (mailles visitées, relevé tous les
5 jours : la ligne du banc est écrite tous les 5 jours, les flux s'y cumulent), 40-56 km² sur 90 jours. La sortie
partait estomac plein et durait jusqu'au repas suivant : presque toute meute était « en sortie ». **Corrigé** : seule la
meute qui a faim (estomac vide, carcasse finie, comme pour chasser) tire sa sortie ; test `une_meute_repue_ne_part_pas`
(réserves 0,5, estomac tenu plein deux jours : aucune sortie ; vu échouer avant). Au niveau 1, une meute affamée à
0,9 de réserves part tout de même en ~10 heures et garde sa sortie jusqu'au repas : ce bout haut lève presque le mur
pour toute meute qui chasse, c'est voulu (le bout « dès que les réserves baissent »).
**R0 tenu** (runs (c) refaites, 96c0fa3) : seed 42 tirage 0 (sans lions) identique bit à bit à (c) de 1a27995, sortie
et lignes `#n` ; (b) seed 7 sur 3 ans identique au début de (b). Le reste de R0-R2 se lit à la fin du banc.
**Banc de la frontière** : `~/cairn/out/q_front.sh` (deb2905) sur la Pi, en file derrière `q_solo2.sh`.

## (Recopié de LOU.md le 2026-12-09) Runs (c) refaites et la faim passe la frontière


Conception, tests, pré-mortem : `LOU-historique.md`, sections « Le territoire selon les proies » et suivantes.
### Après le pré-mortem : la sortie qui dure, l'intruse qui ne marque pas (CADRAGE §49.4-6)

**Décisions de l'utilisateur** : l'audace est une sortie qui dure jusqu'au repas ou au retour sur ses terres ; l'intruse
ne marque pas ; les lions suivent la même règle.
**Code** : `Pack::foray` (0 chez elle, 1 sortie sur ses terres, 2 passée chez une voisine) ; la chance de partir
`1 − condition / niveau` n'est tirée que hors sortie ; en sortie, la marque d'une voisine n'arrête ni l'errance ni la
proie, et la meute ne marque pas sur la terre d'une voisine. Au niveau 0, rien ne change (marquage et murs identiques).
**Tests** (avant / après, montage `chez_la_voisine` ; sans mur, la meute passe 21,9 % de ses heures chez la voisine
depuis que l'intruse ne marque plus, contre 7,5 % quand elle prenait les mailles) :
- `une_meute_maigre_passe_la_frontiere` (réserves 0,25, niveau 1) : 0 → 10,6 % (48 % du sans-mur ; prédit « au moins
  la moitié », **réfuté de peu** ; seuil du test 30 %) ;
- `une_sortie_dure` (réserves 0,9, niveau 1) : tirage chaque heure 0,4 % → sortie 9,0 % (41 % ; prédit 60 %,
  **réfuté** ; seuil 25 %). La sortie finit au retour : la meute revenue tourne vers son centre avant de repartir ;
- `l_intruse_ne_marque_pas` : 11 mailles prises en 20 jours → 0.
**Instruments** (`cap_nature`) : colonnes `pk_c_lt20`, `pk_c_lt50` (part des meutes fixées sous 0,2 et 0,5 de
réserves), `pk_sortie` (en sortie), `repas`, `repas_dehors` (ticks où une meute fixée a tué, dont en sortie chez une
voisine) ; lignes `#v` (meute, an, espèce, jours, mailles visitées dans l'an, moyenne sur 90 jours, proies par km² dans
ces mailles, mailles partagées avec une autre meute dans l'an) : le domaine vital d'un relevé par jour, comme un collier
VHF. `terr_km2` est retiré (≈ 1 024 / meutes fixées, pré-mortem point 1).
**Banc** (révisé) : niveau 0 (tirage 0, avec rejeu bit à bit des colonnes communes contre `out/solo2/`, seeds 42 et 7,
pour le témoin et ses nouveaux instruments ; bruit du témoin pris sur les jumelles de `out/solo2/`), niveaux 0,2 et 1
(tirages 0 et 1), 4 seeds, 60 ans, boîte fermée, morts entières, solitaires : 20 runs.
**Prédictions** (remplacent F1-F5 ; jugées par espèce, bruit = écart des jumelles) :
- **G0** au niveau 0,2, moins de 1 % des jours-meutes sous 0,2 de réserves aux ans 46-60 sur 3/4 ; **décision écrite
  avant** : si c'est le cas, ce bout est nul par construction, la conclusion se lit au niveau 1 seul et on le dit (la
  règle des deux bouts ne peut pas tenir : la propension à sortir n'a pas de bout bas mesurable).
- **G1** niveau 1 : domaine vital annuel médian des loups aux ans 46-60 au moins 1,3 fois le témoin, 3/4.
- **G2** niveau 1 : par meute-an, domaine vital et proies par km² y sont corrélés négativement (rang de Spearman
  < −0,2) sur 4/4 ; au témoin, |ρ| < 0,2 (l'aire y est tenue par les marques, pas par les proies).
- **G3** niveau 1 : 5 à 30 % des repas pris en sortie chez une voisine.
- **G4** niveau 1 : morts en lutte des résidents par loup-an au moins +50 % sur le témoin, 3/4.
- **G5** domaine vital médian sous 137 km² partout : ce mécanisme seul n'atteint pas le terrain.
**Essai de 2 ans** (niveau 1, seed 7, arbre de travail avant la porte de la faim) : 60-80 % des meutes fixées en
sortie, 6,5 % des repas pris chez une voisine, domaine vital 112-144 km² par an (mailles visitées, relevé tous les
5 jours : la ligne du banc est écrite tous les 5 jours, les flux s'y cumulent), 40-56 km² sur 90 jours. La sortie
partait estomac plein et durait jusqu'au repas suivant : presque toute meute était « en sortie ». **Corrigé** : seule la
meute qui a faim (estomac vide, carcasse finie, comme pour chasser) tire sa sortie ; test `une_meute_repue_ne_part_pas`
(réserves 0,5, estomac tenu plein deux jours : aucune sortie ; vu échouer avant). Au niveau 1, une meute affamée à
0,9 de réserves part tout de même en ~10 heures et garde sa sortie jusqu'au repas : ce bout haut lève presque le mur
pour toute meute qui chasse, c'est voulu (le bout « dès que les réserves baissent »).
**R0 tenu** (runs (c) refaites, 96c0fa3) : seed 42 tirage 0 (sans lions) identique bit à bit à (c) de 1a27995, sortie
et lignes `#n` ; (b) seed 7 sur 3 ans identique au début de (b). Le reste de R0-R2 se lit à la fin du banc.
**Banc de la frontière** : `~/cairn/out/q_front.sh` (deb2905) sur la Pi, en file derrière `q_solo2.sh`.

### La faim passe la frontière : mesuré (deb2905, `out/front/`, `out/lou/lou_front.py`, 2026-12-09)

Boîte fermée, morts entières, solitaires, lions en groupe, 60 ans, 4 seeds ; niveau 0 (témoin, tirage 0, identique
bit à bit à `out/solo2/` sur les colonnes communes, 4/4), niveaux 0,2 et 1 (tirages 0 et 1). Loups présents aux ans
46-60 sur la seed 42 seulement (ailleurs, les lions tiennent la boîte, voir plus haut) ; lions sur 7, 1337, 2024.

| seed | niveau | loups 46-60 (pic) | lions 46-60 | cerfs 46-60 (min) | aurochs 46-60 | meutes < 0,2 | repas dehors | dv loups km² | dv lions km² | lutte / faim loups |
|---|---|---|---|---|---|---|---|---|---|---|
| 42 | 0 | 238 (504) | 0 | 1 (0) | 15 060 | 5,7 % | 0 | 36 | — | 0,022 / 0,115 |
| 42 | 0,2 | 220-221 (446-549) | 0 | 13-94 (1-21) | 14 732-15 613 | 3,8-3,9 % | 2,2-2,3 % | 36-40 | — | 0,029-0,035 / 0,080-0,083 |
| 42 | 1 | 236-260 (328-329) | 0 | 903-5 642 (142-2 608) | 16 442-16 990 | 1,3-1,4 % | 34-40 % | 88-96 | — | 0,172-0,202 / 0,007-0,011 |
| 7 | 0 | 0 (29) | 346 | 0 (0) | 14 868 | 5,4 % | 0 | — | 36 | — |
| 7 | 0,2 | 0-124 | 196-341 | 0 (0) | 14 114-14 872 | 4,2-4,3 % | 2,7-2,8 % | — | 36-40 | — |
| 7 | 1 | 0 (25-53) | 299-304 | 185-282 (28-42) | 28 414-28 836 | 0,8 % | 43 % | — | 92-96 | — |
| 1337 | 0 | 0 (76) | 195 | 8 (5) | 9 093 | 5,1 % | 0 | — | 40 | — |
| 1337 | 0,2 | 10-112 | 122-182 | 3 (0) | 8 902-10 804 | 4,0-4,8 % | 2,0-2,6 % | — | 40-48 | — |
| 1337 | 1 | 0-20 | 127-151 | 20-2 561 (7-89) | 3 316-12 390 | 1,7-2,8 % | 30-37 % | — | 92-96 | — |
| 2024 | 0 | 0 (23) | 323 | 2 (0) | 15 753 | 5,2 % | 0 | — | 36 | — |
| 2024 | 0,2 | 0-67 | 194-312 | 0-4 (0-1) | 13 141-15 468 | 3,9-4,4 % | 2,4-3,2 % | — | 40-44 | — |
| 2024 | 1 | 0 | 285-383 | 1 636-10 796 (665-8 200) | 23 418-28 348 | 0,2-0,8 % | 35-41 % | — | 84-92 | — |

(dv : domaine vital médian, mailles visitées dans l'an × 4 km², meutes-ans de 60 jours relevés ou plus, ans 46-60 ;
lutte / faim : morts par loup-an des résidents.)
**Verdicts** :
- **G0 réfuté** : au niveau 0,2, 3,8-4,8 % des jours-meutes sont sous 0,2 de réserves (pas moins de 1 %) ; le bout bas
  n'est pas nul par construction, mais son effet est petit : 2-3 % des repas pris dehors, domaine vital 36-48 km²
  contre 36-40, cerfs aussi bas qu'au témoin.
- **G1 tenu au niveau 1** : domaine vital ×2,4-2,7 (loups, 42) et ×2,3-2,6 (lions, 3/3) ; au niveau 0,2, ×1,0-1,2.
- **G2 réfuté** : la corrélation négative entre domaine vital et proies par km² existe **déjà au témoin** (loups
  ρ = −0,59 ; lions −0,14 à −0,35), et le niveau 1 ne la renforce pas (loups −0,46 à −0,50 ; lions −0,07 à −0,66).
- **G3 réfuté vers le haut** : 30-43 % des repas pris en sortie chez une voisine au niveau 1 (prédit 5-30 %).
- **G4 tenu** : morts en lutte des loups résidents ×8-9 au niveau 1 (0,17-0,20 contre 0,022 par loup-an) ; la faim
  tombe de 0,115 à 0,007-0,011.
- **G5 tenu** : domaine vital médian 84-96 km² au plus, sous les 137 km² du terrain.
- **F5 (gardé des prédictions d'avant) réfuté** : au niveau 1, **les cerfs tiennent** sur 4/4 seeds (médiane des ans
  46-60 : 185 à 10 796 sur 7 runs sur 8 ; seul 1337 tirage 1 tombe à 20), contre 0-8 au témoin et au niveau 0,2. Le pic
  des loups baisse (42 : 328 contre 504). Les aurochs doublent sur 7 et 2024 (23 000-29 000 contre 15 000-16 000). Bruit
  des jumelles énorme (cerfs 42 : 903 contre 5 642 ; 1337 : 2 561 contre 20).
**Règle des deux bouts** : l'effet sur les cerfs et sur l'aire ne tient qu'au niveau 1, pas à 0,2. Par la règle 11 B.2,
la conclusion « la faim qui passe la frontière garde les cerfs » ne compte pas ; elle dit seulement qu'au bout haut
(une meute affamée sort dès que ses réserves baissent), le modèle fin garde ses cerfs et double ses domaines vitaux.
**Ce que j'ai pu manquer** : pourquoi les cerfs tiennent n'est pas mesuré : moins de loups au pic (lutte ×8), proies
prises chez la voisine (zones tampons qui ne sont plus des refuges, mais plus de prédateurs par mur ?), ou aurochs qui
doublent et nourrissent autrement ; les loups ne sont lisibles que sur une seed.


## (Recopié de LOU.md le 2026-12-10) Essai d'un an et premier B0 de la voie B (sans passage)

### Essai d'un an (Pi, `a94a807`, `out/b0essai/`, 2026-12-09)

- **R0 tenu** : le modèle fin d'aujourd'hui (défaut niveau 1) rejoue l'an 1 de `out/front/f1_t0_42.csv` au bit près.
- **Coût** : un an de boîte en voie B 8-9 s, contre 155 s au modèle fin (≈ 5 %) ; 60 ans ≈ 9 min.
- **Premier signal** (seed 42, tirage 0, an 1 seulement ; une run, pas une conclusion) : proies trouvées par heure
  affamée, fin / voie B avec la fuite / rencontre seule. Découvert, classe 5 : 0,44 / 0,41 / 0,78 ; classe 6 : 0,63 /
  0,48 / 0,90 ; classe 4 : 0,30 / 0,36 / 0,62. Couvert venté, classe 5 : 0,38 / 0,38 / 0,47 ; classe 6 : 0,55 / 0,50 /
  0,61. Toutes classes : 0,385 / 0,318 / 0,474 ; prises 647 / 603 / 607. En voie B, 1 159 heures affamées sous couvert
  dans des mailles sans gibier (classe 0 : 294 au fin) : un compte vide le reste, le gibier ne passe pas d'une maille à
  l'autre (le cliquet du pré-mortem, point 5).
- **T0 avec la voie B éteinte** (`9ebb260` contre `a94a807`, 9 scènes, 90 jours) : les empreintes `faune` et `domaine`
  diffèrent dès le jour 1, parce que le témoin hache la forme `Debug` des meutes et des comptes, qui portent deux
  champs nouveaux (`Pack::seen_at`, `Dormant::groups`). Humains, société, terre, effectifs de faune et chunks sont
  identiques au bit près sur les 9 scènes : rien de simulé n'a changé. T0 se refige à la clôture (déjà prévu).

### B0, bras de la voie B : mesuré (Pi, `a94a807`, `out/b0/`, `out/lou/lou_b0.py`, 2026-12-09)

Ans 46-60, contre la référence fine (`out/front/f1_*`). Le bras fin sans prédateurs tourne encore (signe de l'effet).

| seed, tirage | heures fin dans ±15 % | trouvé/h, classes communes | heures voie B en maille vide | mailles occupées fin / B | cerfs fin / B | aurochs fin / B | prédateurs fin / B |
|---|---|---|---|---|---|---|---|
| 42 t0 | 43 % | −10 à −1 % | 49 % | 279 / 117 | 748 / 11 712 | 16 543 / 12 308 | 234 / 114 |
| 42 t1 | 43 % | −3 à +2 % | 50 % | 280 / 117 | 5 065 / 13 111 | 16 942 / 11 863 | 253 / 84 |
| 7 t0 | 62 % | −14 à −3 % | 19 % | 282 / 207 | 258 / 2 741 | 29 520 / 29 542 | 300 / 190 |
| 7 t1 | 62 % | −14 à −2 % | 21 % | 281 / 209 | 168 / 3 453 | 28 621 / 29 373 | 293 / 174 |
| 1337 t0 | 23 % | −7 à −6 % | 45 % | 213 / 94 | 2 159 / 6 593 | 3 217 / 15 870 | 162 / 102 |
| 1337 t1 | 15 % | −17 à −1 % | 46 % | 223 / 104 | 20 / 10 931 | 12 244 / 15 900 | 122 / 130 |
| 2024 t0 | 60 % | −11 à 0 % | 23 % | 282 / 212 | 1 538 / 5 546 | 28 380 / 32 154 | 280 / 193 |
| 2024 t1 | 54 % | −2 à +2 % | 18 % | 283 / 214 | 10 787 / 5 146 | 23 778 / 33 112 | 378 / 148 |

(Médianes des ans 46-60. « Classes communes » : au moins 20 000 heures affamées des deux côtés, découvert 6, couvert
6-7 ; mailles occupées : mailles de 4 km² portant du gibier.)
- **B2 réfutée** : 15 à 62 % des heures fin dans la tolérance (80 % demandés). **Pas par la rencontre** : là où les deux
  modèles passent assez d'heures dans la même classe, la voie B trouve −17 à +2 % du fin. Le fin passe ses heures dans
  les classes 4-6 ; la voie B dans les mailles vides (18-50 %) et pleines (6-7).
- **La cause : le cliquet** (pré-mortem, point 5). Sans prédateurs, la voie B garde ses 256 mailles ; avec, la chasse en
  vide 40 à 160 pour de bon : un compte vidé ne se repeuple pas, le gibier ne passe pas d'une maille à l'autre. Les
  prédateurs tombent de moitié (84-193 contre 234-378), les cerfs restent 3 à 500 fois plus nombreux qu'au fin (sauf
  2024 t1). La part des aurochs dans les attaques sous couvert diverge aussi (fin 0,9, voie B 0,5-0,7 ; classe 7 : 0).
- **B1** (rencontre seule, 42 t0) : les prédateurs s'éteignent (0 aux ans 46-60), 81 mailles occupées : trop de
  rencontres d'abord, puis plus rien à manger.
- **Coût** : 60 ans de boîte en voie B ≈ 31 min (4 runs en parallèle sur la Pi), contre ≈ 5,7 h au fin.
- **Ce que j'ai pu manquer** : les classes communes sont surtout denses (6-7) ; la réponse aux densités basses n'y est
  pas jugée. La part des aurochs dans les attaques sous couvert peut venir du compte (pas de choix de pâture entre
  espèces dans la maille) autant que du cliquet.


## (Recopié de LOU.md le 2026-12-10) Débat pré-mortem de la voie B et forme hors échantillon

### Débat (2026-12-09, pré-mortem de la voie B et de B0, un tour)

1. *Régime* : les 80 % absolvent les basses densités (−37 à −71 %), où vivront l'île et le globe. — **Retenu** : lues à
   part (classes 1-3, et ans 1-10), avec leur propre verdict.
2. *La fuite, jugée sur les données qui l'ont fait naître* : l'appliquer figée à une référence qu'elle n'a pas vue. —
   **Retenu, fait** (ci-dessous). Souffle (3 h), demi-tour au mur et bord de maille manquent au compte : écrits en limites.
3. *Rayons d'alerte non sourcés* (§43.2, `SOURCES.md` « non trouvé ») : la fuite peut se compter deux fois. — **Retenu** :
   en limites ; `sourceur` avant l'île.
4. *L'axe des classes diffère* (groupes réels contre têtes ÷ taille figée). — **Retenu** : la comparaison se fait sur le
   même axe des deux côtés, les têtes de la classe ÷ la taille figée (`RESP_HEADS`).
5. *La boîte en comptes est un cliquet* (rien ne passe d'une maille à l'autre). — **Retenu** : prédiction écrite pour le
   bras sans prédateurs (comptes contre fin), et le critère de signe déclaré illisible si elle échoue.
6. *Le signe peut ne rien juger* (bruit des cerfs énorme). — **Retenu** : au moins 4 cas lisibles, sinon « non jugé » ;
   le rapport d'effet est donné à côté du signe.
7. *Le mélange cerfs-aurochs biaise le trouvé ; qui pondère les 80 %.* — **Retenu** : pondéré par les heures du modèle
   fin ; part prédite hors tolérance calculée avant (ci-dessous).
8. *Coût et échéance* — **Retenu** : un an de voie B d'abord ; puis fuite et sans prédateurs ; rencontre seule sur une
   seed ; fin sans prédateurs en parallèle, mémoire relevée.
- *Le chantier sert-il encore son but ?* Oui, si le critère de fin peut échouer : seuils de coût par pas et de dérive à
  écrire avant B0. — **Retenu** : question à l'utilisateur.

### La forme figée hors échantillon (`out/lou/lou_b0hors.py`, sans retouche, 2026-12-09)

Part des heures affamées (pondérées par le modèle fin) dont la classe tombe à ±15 % de la voie B prédite, même axe des
deux côtés (têtes ÷ taille figée), ans 46-60 :

| référence | 7 (lions, aurochs) | 2024 (lions, aurochs) | 42 (loups, cerfs) | 1337 (lions, cerfs) |
|---|---|---|---|---|
| niveau 1 (dans l'échantillon), fuite | 88-89 % | 76-85 % | 49-53 % | 26-43 % |
| niveau 1, rencontre seule | 8-9 % | 6-9 % | 24-46 % | 22-40 % |
| niveaux 0 et 0,2 (hors échantillon), fuite | 57-79 % | 75-79 % | 61-65 % | 33-45 % |
| niveau 1, ans 1-10 (autre bout), fuite | 72-84 % | 54-89 % | 77-80 % | 42-56 % |

- **La fuite tient hors échantillon** là où les aurochs dominent ; la rencontre seule n'y met que 6-25 % des heures.
- **Ce qui manque ailleurs, c'est le nombre de groupes** : avec la taille réelle des groupes de chaque run (premier
  tableau), la fuite tombe à ±12 % presque partout ; avec la taille figée, les seeds à cerfs sortent (sous couvert,
  −24 à −57 %). Dans le modèle fin, la taille des groupes suit la densité (cerf : 1,5 tête à 0,25 /km², 5-7 à 8-16 /km² ;
  aurochs : 1,8 à 4,8) et le tirage (cerf 1,4 à 4,0 selon la run). Une courbe de taille selon la densité de la boîte,
  appliquée à la maille, fait **pire** (18-75 %) : la densité d'une maille n'est pas celle de la boîte.
- **Basses classes** (3-16 % des heures) : −50 à −64 % avec la taille figée, −29 à −50 % avec la courbe.
- **B2 telle qu'écrite échouerait** sur 42 et 1337 : la conception ne passe pas B0 sans une réponse sur le nombre de
  groupes d'un compte (question à l'utilisateur).


## (Recopié de LOU.md le 2026-12-10) Passage entre comptes, B0 refait, cerfs du compte, taille des groupes (k, e)

### Le gibier passe d'un compte à l'autre (§52) : ce que fait le modèle fin, et la mesure d'abord

**Relu** (`fauna.rs` `update_herds`) : le gibier sauvage du fin ne lit pas la charge des mailles (il ne vise plus la
tuile la plus verte depuis le 2026-11-08). Il bouge par (1) une marche au hasard de 80 m/h dans son domaine vital
(rayon : cerf ≈ 1 km, aurochs ≈ 3,1 km), vers une des sondes du meilleur habitat (HAB (a)) ; (2) la scission : la fille
naît à 0,2 km et fonde son domaine où elle est ; la fusion : l'absorbé prend le domaine de l'absorbeur ; (3) la fuite
de 2 km devant une menace, avec un domaine tiré de 5 % vers où elle mène, puis le retour au pas. La question posée à
l'utilisateur parlait d'une dérive « vers les mailles moins chargées » : c'était faux, le fin ne le fait pas.
**Forme visée** : les têtes d'un compte passent aux mailles voisines par une diffusion dont le coefficient D est celui
du gibier du fin, mesuré ; le biais d'habitat et le transfert par la fuite, ensuite, un à la fois.
**Mesure** (`voie_b_montage lacher`, VM) : sans meute, gibier posé dans le disque central de 1 km d'une boîte de 12 km,
120 jours ; variance des positions pondérée par les têtes, pente = 4 D. **Prédiction** (ordre de grandeur, calculée
sur les lois : une scission par groupe toutes les ~15 h, un domaine refondé à ~R) : D ≈ 0,2 km²/jour pour le cerf,
≈ 2 km²/jour pour l'aurochs ; réfutée hors d'un facteur 5.
**Mesuré** (VM, `0d08e48` ; `out/lacher/`, 200 têtes posées, seed 42) : variance des
positions 0,7-0,8 km² au jour 1, 10,4-11,2 km² au jour 120, presque linéaire. **D = 0,028-0,035 km²/jour aux jours
5-30, 0,016-0,019 aux jours 30-120**, le même pour le cerf et l'aurochs, en forêt et en prairie. **Prédiction réfutée**
(10 à 100 fois trop haute) : le domaine vital ne porte pas le gibier loin ; la scission (fille à 0,2 km) et la marche de
80 m/h font la diffusion, pareilles pour les deux espèces. Sur un an, le gibier du fin s'étale d'environ 5 km.
**Le passage entre comptes** (forme) : chaque jour, après le rejeu de toutes les mailles (domaine ou boîte, toutes à la
même date), chaque groupe d'un compte passe à une maille voisine (4 voisines, comptes dormants seulement) avec la
probabilité `D / L²` par voisine et par jour (L = 2 km ; D = 0,02 km²/jour, la pente des jours 30-120 : un groupe sur
cinquante part chaque jour). Par **groupes entiers** (un groupe porte la taille moyenne du compte) : une fraction de bête
mourrait sous `HERD_MIN`. Tirage par maille, espèce et jour (aucun flux décalé) ; transferts calculés sur l'état du
début du jour, appliqués ensuite. Le biais d'habitat et la fuite qui déplace viennent après, un à la fois.
**Code** (`6a4b1dd`) : `FaunaField::spread_day` (`COUNT_SPREAD_KM2_DAY` = 0,02), `Sim::count_spread` (éteint par défaut ;
la boîte en comptes l'allume, `CAIRN_PASSAGE=0` pour le témoin). Test : une maille vidée entourée de quatre comptes se
repeuple en 60 jours, sans créer ni perdre de têtes (vu échouer : la fonction n'existait pas, un compte vide le restait).
**Prédictions** (B0 refait, écrites avant) : **P1** les mailles occupées aux ans 46-60 remontent à 230 au moins sur 4/4
seeds (fin : 213-283 ; voie B sans passage : 94-214) ; **P2** les heures affamées en maille vide tombent sous 10 % ;
**P3** B0 (80 % des heures fin dans ±15 %) tient sur au moins 3 seeds sur 4 ; réfutée sinon.
**Banc lancé** (Pi, 2026-12-09, `out/q_b0b.sh`, `6a4b1dd`, en file derrière le bras fin sans prédateurs) : voie B avec
passage, 4 seeds × 2 tirages, et sans prédateurs (4 seeds) ; un premier run sur la VM (seed 42, tirage 0, `out/b0b_vm/`).
**Premier run** (VM, `6a4b1dd`, seed 42 tirage 0, `out/b0b_vm/` ; une run, signal) : **78 %** des heures fin dans ±15 %
(sans passage : 43 %) ; heures affamées en maille vide 9 % (49 %) ; 256 mailles occupées (117). Médianes des ans 46-60,
fin / voie B : prédateurs 234 / 233, aurochs 16 543 / 16 939, **cerfs 748 / 7 572**. Classes : découvert 6 −11 %,
découvert 7 −29 %, couvert 4 +13 %, 5 +1 %, 6 −6 %, calme 5 −2 %. Part des aurochs dans les attaques plus basse
(0,67-0,94 contre 0,87-0,99) : la voie B garde dix fois trop de cerfs. **Coût** : 6 078 s pour 60 ans sur la VM, seule
(sans passage, 1 874 s sur la Pi à 4 de front) : la boîte pleine nourrit plus de meutes ; à mesurer sur la Pi.

### B0 refait, avec le passage : mesuré (Pi, `6a4b1dd`, `out/b0b/`, bras fin sans prédateurs `out/b0/fin0_*`, 2026-12-10)

Ans 46-60. Heures fin dans ±15 % / heures en maille vide / médianes fin et voie B (cerfs, aurochs, prédateurs) / effet
des prédateurs (avec ÷ sans − 1) sur cerfs et aurochs, fin et voie B :

| seed t | ±15 % | vide | cerfs fin / B | aurochs fin / B | prédateurs fin / B | effet cerfs fin / B | effet aurochs fin / B |
|---|---|---|---|---|---|---|---|
| 42 0 | 78 % | 9 % | 748 / 7 572 | 16 543 / 16 939 | 234 / 233 | −98 / −86 % | +9 / +36 % |
| 42 1 | 71 % | 9 % | 5 065 / 7 443 | 16 942 / 16 932 | 253 / 235 | −89 / −86 % | +13 / +36 % |
| 7 0 | 71 % | 10 % | 258 / 13 334 | 29 520 / 28 374 | 300 / 300 | −99 / −62 % | −4 / +6 % |
| 7 1 | 18 % | 10 % | 168 / 19 988 | 28 621 / 27 527 | 293 / 344 | −99 / −43 % | −7 / +3 % |
| 1337 0 | 45 % | 12 % | 2 159 / 724 | 3 217 / 19 216 | 162 / 138 | −95 / (en cours) | −82 / (en cours) |
| 1337 1 | 39 % | 12 % | 20 / 4 302 | 12 244 / 18 680 | 122 / 178 | −100 / (en cours) | −28 / (en cours) |
| 2024 0 | 68 % | 10 % | 1 538 / 15 864 | 28 380 / 30 939 | 280 / 287 | −91 / −56 % | −19 / +5 % |
| 2024 1 | 51 % | 10 % | 10 787 / 18 688 | 23 778 / 30 473 | 378 / 328 | −34 / −48 % | −32 / +4 % |

- **P1 tenue** (256 mailles occupées sur 4/4). **P2 tenue de justesse** (9-12 % des heures en maille vide).
- **P3 réfutée** : 18-78 % des heures dans ±15 %, aucune seed à 80 %. L'écart est **systématique à découvert, aux
  densités hautes** : classe 6 −5 à −19 %, classe 7 −25 à −35 % (prédit à la conception : −27 %) ; sous couvert, −12 à
  +16 %. Plusieurs seeds sortent pour un point (7 t1 : découvert 6 à −15 %).
- **Prédateurs justes** : 122-378 au fin, 138-344 en voie B, écart de 0 à 46 %, dans le bruit des jumelles sur 3 seeds.
- **Réponse numérique dans la tolérance presque partout** (classe 4-5 kg) : naissances 0,56-0,70 / 0,59-0,66 (7 t1 :
  +18 %), dispersants à ±4 %, viande médiane −8 à +5 % ; lutte +50 à +67 % sur 7, −55 % sur 1337 t0.
- **Effet sur les effectifs** : cerfs, même signe 6/6 (bras sans prédateurs de 1337 en cours). **Aurochs, signe contraire
  sur 7 et 2024** (fin −4 à −32 %, voie B +3 à +6 %), le même sur 42. Bruit des jumelles sans prédateurs : 0-2 %,
  tous les cas sont lisibles. **Le critère de signe échoue pour les aurochs.**
- **Lecture** : en voie B, les cerfs résistent aux prédateurs (−43 à −86 % contre −89 à −100 % au fin) ; les meutes en
  tuent donc davantage (part des aurochs dans les attaques 0,6-0,8 contre 0,8-1,0), et les aurochs, moins chassés et
  sans concurrent, gagnent. Ce qui protège les cerfs du compte : lu ci-dessous.
- **Coût** : 60 ans de boîte en voie B, 33-51 min sur la Pi à 4 de front (fin : 8,3-9,6 h pour le bras sans prédateurs).

### Pourquoi les cerfs du compte résistent : lecture des sorties (2026-12-10, `6a4b1dd`, `out/lou/lou_b0cerf*.py`)

Décidé par l'utilisateur : chercher la cause dans les sorties déjà là, le critère inchangé.
1. **Sans prédateurs, les comptes ne tiennent déjà pas le partage du modèle fin.** Médianes par tranche de 4 ans, fin /
   voie B sans prédateurs : identiques aux ans 0-7, puis, dès que l'herbe manque (ans 8-11), **cerfs +20 à +60 %,
   aurochs −12 à −20 %** (seeds 42, 7, 2024 ; 1337 en cours) ; bruit des jumelles fines sans prédateurs : 2-13 %.
   La voie B part donc d'une autre base, sans meute. Le pré-mortem (point 5) déclarait alors le critère de signe
   illisible ; B4 l'avait prévu pour les cerfs (le compte ne laisse pas le troupeau choisir sa pâture, HAB (a)).
2. **La rencontre par groupe est juste, mais les groupes du compte sont trop gros.** À vue et classe égales, ans 1-10 :
   par groupe, cerf −16 à +7 %, aurochs −5 à +2 % sous couvert, −15 à −29 % à découvert dense ; la **taille des groupes**
   du compte dépasse celle du fin de **30-40 % pour l'aurochs** partout (4,2 contre 3,0 à découvert) et de 10-45 % pour le
   cerf sous couvert. **Par tête, la rencontre manque de 18-43 % pour l'aurochs, de 4-40 % pour le cerf.** M1 (±30 %,
   jugée au montage, une espèce, groupes posés de 5) tenait ; dans la boîte, elle sort.
   **Cause probable, non mesurée** : le compte scinde à la taille moyenne (`0,008 · n̄²` par groupe), le fin à la taille
   de chaque troupeau ; la scission croît comme n², et la moyenne de n² dépasse le carré de la moyenne dès que les
   tailles varient (deux fois pour des tailles géométriques). Le compte scinde donc trop peu.
3. **Lecture** : les meutes du compte trouvent moins d'aurochs par tête (groupes gros, surtout à découvert) ; elles en
   vivent moins, la pression qui tenait les cerfs à quelques centaines au fin retombe, et les cerfs, déjà avantagés
   sans prédateurs (1), restent par milliers. Les deux écarts de B0 (découvert dense, signe des aurochs) en découlent.

### La scission du compte à la taille moyenne (décision de l'utilisateur, 2026-12-10 : les groupes d'abord)

L'écart (1) des comptes sans prédateurs devient une limite écrite ; le critère de signe reste « illisible » tant qu'elle
tient. **Vérification d'abord** (`voie_b_montage fin`, VM) : k = E[n²] ÷ E[n]² des troupeaux du modèle fin. À l'équilibre
du compte, scission (∝ k · n̄²) = fusion ; un compte qui pose k = 1 garde des groupes plus gros d'environ √k.
**Prédiction** : k = 1,5-2,0 (les +30-40 % de la boîte) ; **réfutée si k < 1,2** (la moyenne n'est pas la cause).
**Mesuré** (VM, `16566f7`, `out/k/`, montage fin, jours 10-30) : **k = 1,28-1,42** (aurochs prairie 1,28 / 1,36 / 1,42 à 2 / 4 /
8 têtes/km² ; forêt 1,35 ; cerf 1,32-1,33) ; il croît avec la densité. **Prédiction réfutée** (k < 1,5) sans tomber
sous 1,2 : la scission à la moyenne explique √k ≈ +13 à +19 % de taille, environ la moitié de l'écart du montage (+16 à
+30 %) et moins de la moitié de celui de la boîte (+30-40 %). Le reste n'est pas expliqué.
**Correction, une chose** : le compte scinde à `0,008 · k · n̄²` par groupe, k = 1,35 mesuré dans le modèle fin (comme D,
une propriété du modèle de référence, pas un résultat visé). Test : la taille stationnaire d'un compte de 16 aurochs sur
4 km² passe sous 2,6 (fin 2,25 au montage ; avant, ≈ 2,9). Puis montage refait (taille) et B0 refait.
**Test vu échouer** (avant : 2,88 têtes par groupe) ; **avec k seul : 2,62**, le test (sous 2,6, écrit avant) échoue
encore : k ferme un tiers de l'écart.
**La fusion** (VM, montage fin sur 90 jours, `CAIRN_JOURS=90`, lu aux jours 10-90, `out/k/f90_*`) : troupeaux stables
(87 → 88, 138 → 131, 82 → 76), donc fusions ≈ scissions. Scission du fin **0,041-0,078** par troupeau-heure ; fusion que
le compte prédit à pose uniforme, au même nombre de groupes, **0,083-0,140** : **les troupeaux du fin fusionnent 1,8 à
2,0 fois moins** qu'au hasard (aurochs prairie 4 et 8 /km², cerf forêt 4 /km²). Ils sont plus espacés qu'au hasard ;
la cause n'est pas cherchée (décision de l'utilisateur ci-dessous).
**Point de cap (2026-12-10)** : alerte du garde-fou (3 réfutations) ; décision de l'utilisateur : **les deux
corrections**, deux propriétés du modèle fin mesurées comme D (§52), puis B0 refait. **Correction 2** : le compte
fusionne à `e · ½ · seen`, e = 0,52 (le rapport mesuré, 0,50-0,56). **Prédiction** : test sous 2,6 ; montage, taille du
compte à ±10 % du fin aux 12 cas ; réfutée sinon.
**Mesuré** (VM, `61c1d30` + k et e, `out/k2/`, montage compte, jours 10-30 ; fin : tableau du montage, `5c1b257`) :
taille des groupes du compte / du fin : **1 /km² 1,95-1,99 / 1,60-1,73 (+15 à +24 %) ; 4 /km² 2,20-2,24 / 2,24-2,31 (−2 à
0 %) ; 16 /km² 3,05-3,08 / 3,58-3,80 (−15 à −19 %)**. Avant : +16 à +30 % partout. Test de k tenu (2,6 → sous 2,6) ;
borne à 16 /km² de l'ancien test (3,5, une plausibilité) remplacée par le fin ±15 % (3,0-4,4). **Prédiction réfutée**
(±10 % aux 12 cas : 4 sur 12) : k et e, mesurés à 4-8 /km², ne valent qu'autour de cette densité ; la taille du compte
croît moins vite avec la densité que celle du fin. Les deux constantes ajustent, elles ne copient pas le mécanisme.
**Banc lancé** (Pi, 2026-12-10, `out/q_b0c.sh`, `d529f91`) : B0, voie B avec k et e, 4 seeds × 2 tirages ; le bras sans
prédateurs ne change pas (les groupes ne servent qu'aux meutes : `out/b0b/vb0_*`). **Prédiction** : aux ans 1-10, la
rencontre par tête des aurochs à découvert revient à ±15 % du fin (avant : −27 à −39 %) ; aux ans 46-60, le signe de
l'effet sur les aurochs suit le fin sur 7 et 2024 ; réfutée sinon.

