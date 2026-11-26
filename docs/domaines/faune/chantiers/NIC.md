# NIC — les niches par taille : un fourrage vivant et un fourrage mort

Type : **B, mécanisme absent** (règle 11). Ouvert le 2026-11-25 (CADRAGE §32.1 et §32.3). Né d'AGR (run longue au bord,
vague des gazelles : `AGR.md`, sections du 2026-11-25).

## Référence
- **Le défaut** : dans une maille, toutes les espèces prennent la même part d'un même stock (`field.rs`, `replay` : une
  part `share` commune, pondérée par l'habitat ; vivant : `Rangeland::graze`). Recouvrement de régime de 1 entre toutes
  les espèces, au-dessus de toute valeur mesurée (Pianka 0,42-0,98). Conséquence mesurée : sans prédateurs ni échanges,
  les gazelles s'emballent, s'effondrent et quittent 85-98 % de leurs mailles en 30-45 ans.
- **La réalité** (`../SOURCES.md`, « Niches selon la taille ») : ingestion ∝ M^0,763 ; à régime égal la digestibilité ne
  dépend presque pas de la taille (M^−0,025) ; dans la nature, les petits choisissent un régime plus riche (exemple de
  Clauss : M^−0,17 à M^−0,28) ; une prairie n'a plus rien de vivant en hiver (Hays : 0 g/m² vivant, 197-228 g/m² de mort).
- **Le mécanisme décidé** (CADRAGE §32.3) : le fourrage d'une maille en deux compartiments, **vivant** (vert, riche,
  pousse à la saison) et **mort** (pauvre, reste l'hiver, se dégrade) ; chaque espèce a une qualité minimale selon sa
  taille ; la gazelle ne mange que le vivant, l'aurochs les deux.

## La porte B
1. Réel et sourcé : oui (ci-dessus). 2. Entrées en fourchette : les vitesses **vivant → mort** et **disparition du mort**
ne sont pas mesurées ; tirées en fourchette de Hays (mi-janvier 228 g/m² de mort ancien pour 363 g/m²/an produits ;
mi-novembre 197 de mort de l'année, 0 vivant) et de la persistance du modèle (`FORAGE_PERSISTENCE_DAYS` = 300) ; le banc
tourne **aux deux bouts**. 3. Contre le statu quo : le fourrage commun (recouvrement 1) est hors de la fourchette
mesurée. 4. Validation en ordre de grandeur : coexistence durable des gazelles avec les grands herbivores ;
recouvrements de régime entre 0,4 et 1.

## Ordre (à suivre dans une session neuve)
1. **Lire** le fourrage dans le code : `fauna.rs` (`Rangeland`, `fresh_stock`, `grow_one_day`, `graze`,
   `FORAGE_PERSISTENCE_DAYS`, la satiété), `field.rs` (`replay`), ce qui lit le stock (pâturage, satiété, réserves).
   Écrire ici ce qui devra changer, et ce que la qualité minimale veut dire dans le modèle (une part du stock vivant
   accessible ? une satiété moindre sur le mort ?).
2. **Fourchettes** des deux vitesses et des qualités minimales par espèce, écrites ici avant tout code.
3. **Prédictions chiffrées** (gazelles en 50 ans dans le champ seul, aurochs, recouvrement), seuil de décision, puis
   pré-mortem (`contradicteur`).
4. Test rouge, code, T0 (le monde change : témoin refigé), banc `extinctions_champ` aux deux bouts, 4 seeds.
5. Puis le **rodage** avant le jour 0 (CADRAGE §32.2 ; c'est DEP-a du registre, critère déjà écrit : N et 2N années de
   rodage donnent le même minimum et la même médiane sur 4 seeds).

## Étape 1 — le fourrage lu dans le code (2026-11-25, `1a39ef6`)
- **Le stock** : un seul nombre par maille (`fauna.rs`, `Rangeland::stocks`, kg MS sur 4 km²). Chaque jour
  `grow_one_day` : `kg · e^(−1/300) + per_weight · growth_weight(jour)` ; une maille neuve porte une année de pousse
  sans broutage (`fresh_stock`). La production vient du biome (`accessible_forage_g_m2_yr`), répartie selon la lumière
  et la chaleur du jour (POU-1). Rien ne distingue l'âge ni la qualité de l'herbe.
- **Deux chemins qui broutent le même stock** :
  - mailles vivantes (près des humains) : `update_herds` somme la demande de la maille (têtes × ration × habitat),
    `Rangeland::graze` en retire `min(demande, stock)` et rend **une part commune** ; chaque troupeau prend
    `satiété = part × habitat` ;
  - mailles dormantes (le champ) : `field.rs`, `replay`, même calcul tick par tick sur `Dormant.stock`.
  Les deux passent le stock de l'un à l'autre (`take_stock` / `put_stock`, `Field::sleep`).
- **Ce qui lit la satiété** : `herd_life_tick` (réserves, lait, conception, mortalité de faim) ; rien d'autre ne lit le
  stock dans la simulation, hors instruments (`peek_stock`, `sim.rs` tests) et le témoin T0 (`stocks()`).
- **Ce qui devra changer** : le stock devient un couple par maille (jeune, ancien) dans `Rangeland` et `Dormant` ;
  la pousse entre dans le jeune ; une perte par compartiment ; un passage jeune → ancien ; la demande et la part se
  calculent **par compartiment et par espèce** (une `food` par maille et par classe d'accès au lieu d'une part
  commune), dans `update_herds` et dans `replay`, par la même fonction pour que les deux chemins restent identiques
  (test `le_champ_et_le_rejeu_jour_par_jour…` à garder). Le témoin T0 change.

## Sources de l'utilisateur, seconde livraison (2026-11-25, `out/sources/faune/`, classeur et 8 PDF)
- **Règle posée par l'utilisateur** (classeur, onglet « Paramètres retenus ») : **herbe jeune = biomasse de l'année en
  cours**. Bork & Irving 2015 trient la même chose : la litière est « la pousse reportée des années précédentes » (lu).
- Courbe de l'année (Bork & Irving 2015, Alberta, un site, une année) : 43 % du pic en juin, 70 % en juillet, 100 % en
  août (1 584 kg/ha), 68 % en septembre ; rien hors saison ; pas de fraction verte et morte.
- Yellowstone (Littleford-Colquhoun 2024, lu) : l'hiver, les herbes sénescentes restent au régime du bison et du wapiti ;
  l'antilocapre (48 kg) se rabat sur des ligneux et des annuelles d'hiver ; les petits « dépendent d'un sous-ensemble
  de ressources de meilleure qualité » et les épuisent jusqu'à forcer les grands vers des ressources plus abondantes et
  plus variables. C'est le partage que le modèle n'a pas.
- **Lichens** : l'utilisateur attend leur pondération. Pour NIC ils ne changent rien au partage : seuls le renne et le
  cerf vivent en taïga et toundra, et tous deux mangent les deux compartiments ; ils restent dans l'ancien (pérennes,
  lents). Leur part se pèsera avec le renne d'hiver, hors de NIC.

## Étape 2 — fourchettes (écrites avant tout code ; dérivées de deux points, pas mesurées)
- **Perte de l'herbe de l'année** (vers la litière, broutage exclu) : Hays, 363 g/m² produits, 197 restent à la
  mi-novembre, ~130 jours après le milieu de la pousse → τ ≈ 210 j ; Bork & Irving, pic d'août → septembre −32 % en un
  mois sans croissance → τ ≈ 80 j. **Fourchette τ_jeune : 80-210 jours** (le modèle en place : 300, hors fourchette).
- **Perte de l'ancien** : Hays, 228 g/m² d'ancien à la mi-janvier ; ce qui en reste à la mi-novembre suivante est au plus
  ~30-50 g/m² (228 en janvier moins les 197 de l'année) → e^(−300/τ) ≈ 0,13-0,22 → τ ≈ 150-200 j ; borne haute : le
  300 en place. **Fourchette τ_ancien : 150-300 jours.**
- **Passage jeune → ancien** : à la reprise de la pousse (`Spring::GreenUp`) selon la règle de l'utilisateur ; là où
  la pousse ne s'arrête jamais (`Spring::Continuous`), à décider (question à l'utilisateur).
- **Qui mange quoi** (Clauss M^−0,17 à M^−0,28 ; Littleford-Colquhoun) : la gazelle (25 kg) le jeune seul ; cerf
  (120), renne (110), aurochs (700) les deux. La coupure entre 25 et 110 kg est un choix ; aucune espèce du modèle ne
  tombe entre les deux.
- **Décisions de l'utilisateur (2026-11-25)** : bascule au reverdissement, vieillissement de 1/360 par jour là où la
  pousse est continue ; grands au prorata ; un kilo d'ancien vaut un kilo de jeune dans NIC (limite écrite : la
  digestibilité de l'herbe sèche, à sourcer, viendra après). `CONTEXTE.md`, 2026-11-25.

## Témoin (Pi, `ea4c26f`, binaire `out/nic/temoin/bin-ea4c26f`, sorties `out/nic/temoin/`)
`extinctions_champ`, le champ seul, sans humains, domaine de la scène de référence, jours 0 → 18 000. Extinctions de
gazelles identiques à celles de `90869a9` (3 891, 1 841, 472, 7 084) : l'instrument ne change rien.

| scène | gazelles : mailles an 1 → an 50 | têtes de gazelles an 1 / 10 / 50 | aurochs an 1 → 50 | fourrage du domaine an 1 → 50 |
|---|---|---|---|---|
| froid 2024 | 4 024 → 133 | 121 000 / 577 000 / 179 | 240 000 → 1 031 000 | 2,64 → 0,28 Mt |
| froid 7 | 1 911 → 70 | 56 000 / 279 000 / 71 | 383 000 → 1 554 000 | 3,77 → 0,36 Mt |
| tempéré 2024 | 485 → 13 | 14 000 / 68 000 / 13 | 235 000 → 1 048 000 | 2,85 → 0,14 Mt |
| tempéré 7 | 7 585 → 501 | 240 000 / 1 194 000 / 536 | 271 000 → 1 259 000 | 2,81 → 0,08 Mt |

- **Toutes les mailles à gazelles ont aussi des aurochs** (colonne `partagees` = `mailles`, les 4 scènes, tous les ans) :
  la contre-lecture d'AGR (point 2, « 75-88 % perdues sans aurochs ») portait sur quelques dizaines de mailles.
- Sans prédateurs, les aurochs quadruplent et le fourrage sur pied du domaine tombe de 10 à 35 fois en 50 ans.

## Ce que le partage au prorata fait, par construction (lu dans `graze_forage`, 2026-11-25)
Quand le jeune manque à tous, la gazelle trouve Y / (g + b·Y/T) (g, b : demandes de la gazelle et des mangeurs des deux,
Y le jeune, T le sur-pied) ; avec le fourrage commun, T / (g + b). Le premier n'est **jamais plus grand** : égalité
seulement sans ancien. La gazelle gagne au partage seulement quand les grands ne dépassent pas, à eux seuls, ce qui est sur
pied (b < T) : elle a alors toute sa ration là où le fourrage commun rationnait tout le monde. Dans un pays surpâturé
par les aurochs (le témoin à partir de l'an 20-30), elle y perd.

## Prédictions (écrites avant ; variantes au même commit, persistances changées seulement)
Régime : le champ seul, sans humains ni prédateurs au champ, domaine de la scène de référence, 50 ans ; les 4 scènes qui
ont des gazelles (froid 2024, froid 7, tempéré 2024, tempéré 7). Variantes : **N300** (τ jeune = τ ancien = 300 j : isole
le partage, la persistance d'avant) ; **Nbas** (80 / 150) ; **Nhaut** (210 / 300).
1. **Recouvrement** gazelle–grands (Pianka, moyenne annuelle sur les mailles partagées, ligne `#o`) entre **0,4 et 0,9**
   dans toutes les scènes, aux trois variantes, chaque année. Réfuté au-dessus de 0,95 ou sous 0,3.
2. **Le partage seul ne sauve pas les gazelles** (N300) : mailles à gazelles à l'an 50 au plus 2 × le témoin (133, 70,
   13, 501) dans au moins 3 scènes sur 4, et plus de la moitié des mailles de l'an 1 perdues. Réfuté si plus de la
   moitié des mailles de l'an 1 gardent des gazelles à l'an 50 dans au moins 3 scènes.
3. **Le pic des gazelles baisse** (N300) : têtes à l'an 10 au plus 0,8 × le témoin (elles perdent l'ancien). Réfuté si
   égal ou plus haut.
4. **Les grands ne bougent presque pas** (N300) : aurochs à l'an 50 à ±10 % du témoin ; cerfs et rennes (sans gazelles
   à côté) à ±2 % (même dynamique, aux arrondis près).
5. **Les bouts** : Nbas fait moins de fourrage sur pied, donc moins d'aurochs à l'an 50 que N300 (−20 à −50 %) ; Nhaut à
   ±10 % de N300. Les conclusions 1 et 2 tiennent aux deux bouts.
- **Seuil de décision** (écrit avant) : NIC reste dans le code si 1 tient aux deux bouts (recouvrement dans la fourchette
  mesurée, contre 1 en place : porte B, condition 3) ; persistances retenues au milieu des fourchettes (145 / 225 j) si
  les conclusions sont les mêmes aux deux bouts. Si 2 tient (les gazelles ne sont pas sauvées), **aucun réglage** : ce
  qui protège les petits brouteurs des grands dans la réalité (hauteur de la bouchée, prédateurs qui tiennent les
  aurochs, recolonisation) devient une question de vision pour l'utilisateur. Si 2 est réfutée, NIC répond à la vague
  des gazelles et le rodage suit.

## Débat (2026-11-25, pré-mortem, `contradicteur`) — réponses
1. **Pianka sur la composition du stock au soir, pas sur les régimes** ; une gazelle affamée y passe pour une niche
   séparée. — **Retenu** : `graze_forage` rend les kilos de jeune pris par les grands ; le champ compte, dans les mailles
   partagées, les kilos mangés par groupe et par compartiment, et les ticks où la gazelle trouve moins de la moitié de sa
   ration (`FieldFlows`, observation) ; le banc écrit le recouvrement sur ce qui est **mangé** (`#d`). Le critère de
   validation devient la coexistence ; Pianka reste un contrôle d'ordre de grandeur.
2. **Une falaise au reverdissement** : tout le jeune passe à l'ancien le jour où la pousse reprend à peine, le jour des
   naissances ; tout l'hiver, la gazelle vit de l'herbe de l'année déjà morte. Les compartiments suivent l'âge, pas le
   vivant et le mort. — **Retenu comme mesure** : part de ration trouvée par la gazelle et ses extinctions, mois par mois
   (`#m`). La règle (herbe jeune = herbe de l'année) est celle de l'utilisateur ; si la falaise tue, c'est une question
   pour lui (passage phénologique), pas un réglage.
3. **Deux calendriers** (la pousse suit le temps du jour, la bascule la saison moyenne) ; `spring()` déborde au jour 0
   (`wrapping_sub`). — **Limite écrite** : la bascule sur la saison moyenne est la même règle que les naissances (CAP 3.2,
   ANO) ; un printemps précoce verse quelques jours de pousse à l'ancien. Le débordement de `spring()` au jour 0 est
   antérieur à NIC (le champ ne rejoue jamais le jour 0, les scènes partent au jour 135) : noté pour un correctif à part
   (règle 4), hors de NIC.
4. **Le régime décide déjà de la prédiction 2** (b > T dès l'an 20-30) ; « mailles à l'an 50 » ne peut que baisser. —
   **Retenu** : la statistique devient le **taux d'extinction des mailles à gazelles par an** (extinctions / mailles
   vivantes au début de l'an), et la part des ticks partagés où b > T (`#d`). Le point 2 d'AGR (« 75-88 % sans
   aurochs ») est déjà corrigé par le témoin : toutes les mailles à gazelles ont des aurochs.
5. **Les bons coins sont le rapport des deux persistances** : 80/300 (jeune rare, ancien abondant) et 210/150. —
   **Retenu** : cinq variantes (N300, Nbas 80/150, Nhaut 210/300, C1 80/300, C2 210/150).
6. **Quatre scènes, deux seeds par climat** ; zones grises sans verdict. — **Retenu** : seeds à gazelles cherchées
   (1 à 21) ; quatre seeds par climat si on les trouve, verdict seulement s'il va dans le même sens partout ; zones
   grises écrites ci-dessous.
7. **La prédiction 4 est un test de code** — **Retenu** : test `sans_gazelle_les_deux_compartiments_suivent_le_fourrage_commun`
   (trois ans, taïga, écart relatif < 10⁻⁴ à persistances égales) ; retirée du banc.
8. **L'état de départ diffère selon la variante** (`fresh_stock` ne porte qu'une année d'ancien). — **Retenu comme
   lecture** : pente de `#f` sur les ans 1-5 par variante ; le rodage (DEP-a) traitera le départ.

## Prédictions révisées (remplacent les précédentes ; écrites avant toute variante)
Même régime ; variantes ci-dessus ; scènes : les seeds à gazelles retenues (au moins 2024 et 7, froid et tempéré).
1. **Recouvrement sur ce qui est mangé** (`#d`, médiane des ans 1-50) entre **0,4 et 0,9** dans toutes les scènes et
   variantes. Zones grises 0,3-0,4 et 0,9-0,95 : non tranché. Réfuté au-delà.
2. **Le partage seul ne sauve pas les gazelles** : taux d'extinction moyen des mailles à gazelles sur les ans 21-50 au
   moins la moitié de celui du témoin, dans toutes les scènes, en N300. Réfuté s'il tombe sous la moitié partout ;
   entre les deux (selon la scène) : non tranché.
3. **Le pic baisse** : têtes de gazelles à l'an 10 au plus 0,8 × le témoin, partout, en N300.
4. **La falaise** : en froid, la part de ration trouvée par la gazelle le mois du reverdissement est sous 0,5 en N300 ;
   si plus de 40 % de ses extinctions tombent dans les deux mois qui suivent le reverdissement (17 % au hasard), la
   falaise tue et la question du passage phénologique va à l'utilisateur.
5. **Les bouts et les coins** : les conclusions 1 et 2 tiennent aux cinq variantes ; C1 (80/300) est la plus dure pour
   la gazelle (taux d'extinction le plus haut des cinq).
- **Seuil** : inchangé (NIC reste si 1 tient partout ; persistances au milieu des fourchettes si les conclusions sont
  les mêmes partout ; si 2 tient, aucune constante réglée, question de vision).

## Mesuré (Pi, `5cb74ac` et variantes `45a15e6` Nbas, `1eabe08` Nhaut, `74359c6` C1, `b3e8cb6` C2 ; témoin `ea4c26f` ; binaires et sorties `out/nic/var2/`, synthèse `out/nic/synth.py`)
Le champ seul, sans humains ni prédateurs au champ, domaine de la scène de référence, 50 ans, seeds 2024, 7, 10, 11 en
froid et en tempéré, plus tempéré 9 (contrôle : 2 914 mailles à gazelles, dont 365 seulement avec des aurochs). Tests :
`la_gazelle_ne_mange_pas_l_ancien`, `les_grands_mangent_au_prorata_du_sur_pied`,
`le_jeune_qui_manque_se_partage_et_l_aurochs_complete_dans_l_ancien` (rouges sans le changement, verts avec),
`sans_gazelle_les_deux_compartiments_suivent_le_fourrage_commun` (vert, écart < 10⁻⁴), tests du champ verts.

| variante (jeune / ancien, j) | taux d'extinction des mailles à gazelles, ans 21-50 (8 scènes) | gazelles à l'an 10, rapport au témoin | aurochs à l'an 50, rapport au témoin |
|---|---|---|---|
| témoin (fourrage commun, 300) | 0,047-0,057 | 1 | 1 |
| N300 (300 / 300) | 0,047-0,058 (à ±0,0004 du témoin) | 1,00 | 1,00 |
| Nhaut (210 / 300) | 0,054-0,069 | 0,87-0,90 | 0,90-0,94 |
| C2 (210 / 150) | 0,055-0,069 | 0,87-0,90 | 0,90-0,94 |
| Nbas (80 / 150) | 0,116-0,179 | 0,11-0,24 | 0,54-0,62 |
| C1 (80 / 300) | 0,116-0,179 | 0,11-0,24 | 0,54-0,62 |

- **Recouvrement sur ce qui est mangé** (`#d`) : 0,90-0,92 les ans 1-5 en N300 (0,94-0,98 en Nhaut et C2), puis **1,00 de
  l'an 21 à l'an 50 partout**. L'ancien tombe de 19 % du sur-pied à l'an 1 à 0-4 % à l'an 10 : les aurochs, sans
  prédateurs, quadruplent et mangent toute la pousse de l'année avant qu'elle ne devienne ancienne ; il n'y a plus
  qu'un fourrage, et le partage n'a plus rien à partager. La part des ticks partagés où les grands dépassent à eux seuls
  le sur-pied : 0,19-0,21 (médiane annuelle), partout.
- **Contrôle tempéré 9** (gazelles presque seules) : 2 914 → 2 753 mailles, taux d'extinction 0,0007 par an (80 fois
  moins), gazelles 720 000 → 14 millions, dans les six variantes. **Sans aurochs, il n'y a pas de vague** : la vague des
  gazelles est une exclusion par des aurochs qui croissent sans borne. Le point 2 de la contre-lecture d'AGR (« 75-88 %
  de mailles perdues sans aurochs », sur quelques dizaines de mailles) ne tient pas.
- **La falaise du reverdissement** (N300, froid et tempéré) : part de ration trouvée par la gazelle 0,23-0,30 le mois qui
  suit le reverdissement (jours 30-59), 0,28-0,59 le suivant, 0,41-0,80 le mois d'avant ; 1,00 de mai à octobre. Ses
  extinctions des deux mois qui suivent le reverdissement : 26-30 % (17 % au hasard), sous le seuil de 40 %.
- **Départ** (pré-mortem, point 8) : le fourrage du domaine baisse de 18-22 % de l'an 1 à l'an 5 en N300, de 45-55 % en
  Nbas ; le départ n'est pas à son régime, comme avant NIC.

### Prédictions
1. Recouvrement 0,4-0,9 : **réfutée** (0,90-0,98 les premières années, 1,00 ensuite) ; le partage n'existe que tant
   qu'il reste de l'ancien, et le surpâturage l'efface.
2. Le partage seul ne sauve pas les gazelles : **tenue** (N300 = témoin à ±1 %, partout ; aux autres variantes, plus
   d'extinctions encore).
3. Le pic baisse en N300 : **réfutée** (identique au témoin) : à l'an 1-10 l'ancien ne fait que 2-19 % du sur-pied, la
   gazelle ne manque pas de ce qu'elle perd.
4. La falaise : part sous 0,5 le mois du reverdissement **tenue** ; elle ne concentre pas les extinctions (26-30 % < 40 %).
5. Les bouts et les coins : la persistance du jeune décide de tout (Nbas = C1, Nhaut = C2 à quelques unités près) ; celle
   de l'ancien ne compte pas, faute d'ancien. C1 la plus dure : tenue, ex æquo avec Nbas.
- **Seuil** (écrit avant) : la condition 1 manque. NIC ne sépare les niches que dans un pays que les grands ne
  surpâturent pas ; dans le champ sans prédateurs, il n'y en a pas. Ce qui tient les aurochs, et la persistance du jeune
  (300 en place, hors de la fourchette sourcée 80-210, qui fait baisser tous les herbivores), sont des questions pour
  l'utilisateur.

### Ce que j'ai pu manquer
- **Le régime** : tout est mesuré sans prédateurs au champ ; un pays où les loups tiennent les aurochs (porte B des loups,
  prochain chantier) est le seul où le partage peut jouer. Rien ici ne dit qu'il y jouerait.
- **L'aurochs mange au prorata, sans limite de bouchée** : dans la réalité, ce qui protège les petits brouteurs est aussi
  que les grands tondent mal une herbe rase (hauteur de la bouchée, Illius & Gordon) ; ce mécanisme n'est ni sourcé ni
  dans le modèle.
- **Le taux d'extinction** ignore la recolonisation (absente) : un état absorbant.
- **Le contrôle tempéré 9** est une seule seed ; les gazelles y montent à 14 millions sans frein visible (autre défaut
  possible : la gazelle seule vide son fourrage, 0-3 Mt à l'an 50, et ne s'effondre pas).

## Débat (2026-11-25, contre-lecture du mesuré, `contradicteur`) — réponses
1. **Le seuil n'a pas été appliqué** : il disait « NIC reste si 1 tient partout » ; 1 est réfutée partout, sa lettre
   conduit au **retrait**. La lecture « NIC ne sépare que dans un pays non surpâturé » est un sauvetage écrit après coup ;
   le cas « 1 réfutée, 2 tenue » n'était pas prévu. — **Retenu** : la lettre du seuil est le retrait ; y déroger est à
   l'utilisateur et se note. Les seuils suivants s'écrivent en table de tous les cas.
2. **Pianka à deux ressources était presque hors d'atteinte** (0,9 demande un tiers d'ancien dans la ration des
   aurochs, l'ancien faisait 2-19 % du sur-pied) et la somme sur le domaine pèse les mailles chargées. — **Retenu** : la
   prédiction 1 était mal posée ; la bonne grandeur est la part d'ancien dans la ration des grands, maille par maille.
3. **« Ils mangent la pousse avant qu'elle ne vieillisse » n'est pas montré** : une pénurie d'hiver qui vide les deux
   compartiments (b > T dans 20 % des ticks, les grands complètent dans l'ancien) donne le même 1,00. `#f` est relevé au
   jour 0 de l'an (avant le reverdissement, jours 30-60) : l'ancien y est le reste de l'an passé. — **Retenu, lecture
   retirée** : deux explications, non départagées.
4. **Le contrôle tempéré 9 compare des biomes, pas la présence d'aurochs** (2 549 mailles sans aurochs, d'un autre
   biome, peut-être sans saison ; la gazelle seule vide son fourrage et ne s'effondre pas, celle qui partage meurt à
   ration égale ; les aurochs ne sont peut-être pas « sans borne » mais tenus par la nourriture). — **Retenu,
   conclusion retirée** : « la vague est une exclusion par les aurochs » devient une hypothèse ; ses rivales : la survie
   au jeûne selon l'espèce (`herd_life_tick`, à ration égale), le biome. Diagnostic possible (non lancé) : aurochs
   retirés des mailles à gazelles, 4 seeds.
5. **La falaise n'a pas de témoin** et N300 = témoin malgré une ration de 0,23-0,30 au reverdissement : soit le témoin a
   le même creux, soit les extinctions viennent de l'arrondi à `HERD_MIN` (état absorbant). — **Retenu comme limite** :
   la conclusion « la falaise ne tue pas » ne repose que sur la répartition des extinctions par mois.
6. **La question de vision** : trois décisions séparées (ce qui tient les aurochs ; la persistance du jeune, porte B à
   part, règle 4 ; garder ou retirer NIC). — **Retenu.**

## Clos sans code le 2026-11-25 (décisions de l'utilisateur)
- **Code retiré** (`f516729`, retour à `ea4c26f` pour `crates/` ; T0 inchangé) : le seuil écrit avant est appliqué.
  Ce qui reste : ce fichier, les tests et le code dans l'historique (`37f7d9c`, `5cb74ac`), le banc
  `extinctions_champ` avec ses colonnes `tetes`, `mailles`, `partagees` et `#f`.
- **À rouvrir** quand quelque chose tient les aurochs (porte B des loups), avec la part d'ancien dans la ration des
  grands maille par maille comme grandeur, et un seuil écrit en table de tous les cas.
- **Ordre** : la porte B des loups passe **avant** le rodage (un rodage sans prédateurs atteindrait un régime
  surpâturé) ; densités d'aurochs ou de bisons sous prédation à sourcer.
- *(Fait par HER le 2026-11-26 ; renvoi en fin de fichier.)* **La persistance de l'herbe de l'année** (300 j en place, 80-210 tirés de deux relevés) : porte B à part, plus tard,
  après les loups, avec des sources sur la perte de l'herbe sèche contre le passage du vert au sec.

> **2026-11-26, renvoi (HER)** : la persistance du fourrage est jugée (`FORAGE_PERSISTENCE_DAYS` n'existe plus : 180 j au chaud, 600 j au froid) ; la fourchette 80-210 j citée plus haut est **retirée** (`../../flore/chantiers/HER.md`, « Étape 1 » et « Porte B ») ; le 300 n'était pas hors de la fourchette sourcée.
