# FOU — le fourrage accessible

Ouvert le 2026-11-09 (ordre validé par l'utilisateur ce jour-là : FOU, chasse sans faim, NEI, BAN,
D13 à deux foyers, orphelins et DEP-b, MOR-5c3, MOR-4c, SRV-2 et DEP-a, PERF, VIA ; plus tard PRE et
la maladie de la faune). Né de la clôture de CHA-5 (`CHA-5.md`, « Clôture ») : le gibier est borné
par le fourrage dès l'an 3, mais à un niveau 2 à 5 fois trop haut en forêt tempérée.

## Lecture (2026-11-09, `main` e222d2c)

Référence : la réalité sourcée (`../SOURCES.md`).

Lu : `accessible_forage_g_m2_yr`, `Rangeland` (`production`, `pasture`, `stock`, `graze`),
`grow_one_day`, `FORAGE_PERSISTENCE_DAYS`, `Species::daily_ration_kg`, `Species::habitat_factor`
(`crates/sim/src/fauna.rs`).

- **Le fourrage accessible** d'un biome est une constante en g MS/m²/an : productivité primaire nette
  × part broutable. Forêt tempérée 60 (≈ 1 200 × 5 %), taïga 40 (≈ 800 × 5 %), toundra 28, steppe 100,
  prairie 180, savane 270. Le commentaire du code le dit : « point de départ, pas mesure ». Les 5 % de
  la forêt ne sont pas sourcés ; la recherche du 2026-11-03 n'a rien trouvé (`SOURCES.md`, section
  « Fourrage utilisable »). Seule source proche : prairie de Yellowstone, 45 % de la PPN aérienne
  consommée par le wapiti et le bison.
- **Ce que la constante fixe** : la capacité émerge du rapport production ÷ ration. Forêt tempérée :
  60 000 kg/km²/an ÷ (3 kg × 365) ≈ **55 cerfs/km² à ration entière**, jusqu'à ~93 à la satiété
  d'entretien (0,59). Mesuré à la validation de CHA-5 : 45-67 /km², satiété 0,62-0,77. Réel : cerf
  ~10 en moyenne, 20-30 localement sans loups (Highlands, en grande partie hors forêt) ; 12,7 avec
  loups à Białowieża ; forêts d'Europe 23,6 ongulés/km² toutes espèces (non confirmé).
- **Classement** : défaut de **modèle**, à l'amont de tout ce qui suit (la chasse, les loups et la
  neige se mesurent tous sur ce niveau). Ce n'est pas un plafond : c'est une grandeur physique de la
  végétation (ce qui pousse à portée d'un cerf et qu'il peut manger), donc une entrée légitime si elle
  est sourcée (règle 10). Le chiffre de densité réel **valide**, il n'entre pas.
- **Le défaut aux deux bouts** (règle 10) : trop de fourrage en forêt fermée ; mais la forêt n'est
  pas uniforme — lisières, clairières, chablis portent bien plus de brout que le sous-bois fermé. Si
  la source donne une forêt fermée très pauvre, le modèle (un biome, une valeur) n'a pas de clairières :
  la valeur à retenir serait une moyenne de paysage, pas celle du sous-bois. À trancher sur les sources.

## Ce qui reste à décider avec les sources (en attente du `sourceur`, lancé le 2026-11-09)

Demandé : fourrage disponible en forêt tempérée fermée et ouverte (brout, herbacées, fruits), en
taïga (brout, lichen), capacité nutritionnelle calculée, part de la PPN consommée par biome, biomasse
totale d'ongulés en forêt, ingestion réelle du cerf (vérifier 3 kg MS/j).

Si les sources donnent une valeur : **un changement, une chose** — remplacer la valeur de la forêt
tempérée et de la taïga, rien d'autre. Si elles ne la donnent pas : écrire la limite, ne rien régler,
clore.

## Ce que disent les sources (2026-11-09, `../SOURCES.md` section FOU ; calculé, pas mesuré)

| grandeur | réel (seconde main) | modèle | modèle ÷ réel |
|---|---|---|---|
| brout et sous-étage, forêt tempérée **fermée** | 141 (Ozarks), 147 (Tennessee, été), 225-560 (chênaie du Michigan) kg/ha **sur pied** → 14-56 g/m² | 60 g/m²/an **produits** | 1,1-4,3 |
| même chose, coupe ou éclaircie | 392 (brout préféré, ×5 du témoin), 560-1 120 kg/ha | — | — |
| brout, forêt boréale **mature** | 14-17 kg/ha/an → 1,4-1,7 g/m²/an | 40 g/m²/an | 24-29 |
| brout d'hiver, boréal jeune après perturbation | 198 (1 an), 167 (11 ans), 66 (16 ans), < 10 (> 25 ans) kg/ha | — | — |
| lichen terrestre (renne) | rendement annuel maximal 175 kg/ha (17,5 g/m²) | (même réserve que le brout) | — |
| biomasse d'ongulés, Białowieża primaire, hiver, avec loups | 1 104-3 338 kg/km² (moyenne 2 286) | 45-67 cerfs × 120 kg = 5 400-8 000 sans loups ; ×0,83 avec | 1,6-7 |
| ingestion du cerf de 120 kg (120^0,75 ≈ 36,3) | 59 g/kg^0,75/j l'hiver → 2,1 kg ; 89 l'été → 3,2 kg | 3,0 kg toute l'année | été 0,94 ; hiver 1,4 |

Lecture :
- **Le sens est sûr, le niveau ne l'est pas.** Toutes les routes indépendantes (brout mesuré, biomasse
  d'ongulés, part de la PPN mangée par les grands herbivores : médiane 2 % contre ~3,5 % mangés dans le
  modèle) disent « trop de fourrage en forêt ». Mais les relevés de brout sont des **stocks sur pied**
  (été), pas une production annuelle ; aucune production annuelle de brout tempéré n'est trouvée.
- **La forêt du modèle n'a pas de mosaïque.** Le réel passe de ×1 à ×5 entre forêt fermée et ouverte
  (coupe, chablis, feu), et le boréal de < 10 à 200 kg/ha selon l'âge depuis la perturbation. Une
  valeur par biome est forcément une moyenne de paysage, dont la part d'ouvert n'est pas sourcée.
- **La taïga est un autre problème** : l'écart y va jusqu'à ×25 en forêt mature, il dépend de l'âge
  des peuplements (feu), et la nourriture d'hiver du renne est le lichen (stock à croissance lente,
  B2) — le lien naturel est NEI.
- **Voisin relevé** : l'ingestion d'hiver du cerf est ~30 % plus basse que celle d'été (appétit
  saisonnier, physiologie), le modèle mange 3 kg toute l'année. Ce n'est pas FOU (un changement, une
  chose) : noté pour NEI.

## Proposition (à valider par l'utilisateur après le pré-mortem)

- **FOU-1, forêt tempérée seule** : remplacer 60 par une valeur tirée des relevés de forêt fermée
  (14-56 g/m²). Choix non sourcé : quel point de la fourchette, et le fait de lire un stock d'été comme
  une production annuelle. Proposé : ~30 g/m²/an (milieu géométrique de 14-56). La biomasse de
  Białowieża **valide** ensuite, elle ne fixe rien.
- **FOU-2, taïga** : avec NEI (lichen, perturbations, ingestion d'hiver), pas maintenant.
- Les milieux ouverts (prairie, steppe : 30 % ; Yellowstone : 45 % de la PPN aérienne consommée) ne
  sont pas touchés : pas d'écart démontré.

Prédictions chiffrées de FOU-1 (si 30 g/m²/an ; fourrage ÷ 2) : P1 densité médiane des ans 4-5 sans
loups, forêt, 4 seeds : 0,4-0,6 × témoin (≈ 22-34 cerfs/km², 2 700-4 000 kg/km²) ; P2 charge des mailles
à ±15 % du témoin ; P3 loups vivants à 5 ans sur ≥ 3 boîtes sur 4, 7-20 cerfs par loup et par an.

## Banc prévu (à confirmer après les sources et le pré-mortem)

`cap_nature`, boîte, forêt et taïga × seeds 42, 7, 1337, 2024, **avec et sans loups**, 5 ans, Pi ;
témoin `main` à mesurer sur le même commit de base. Jugé sur les têtes totales et la médiane annuelle
de la densité du carré (règle 8 : c'est un réservoir borné, on lit minimum et médiane), **à phase
égale**.

**Forme des prédictions** (les chiffres viendront avec la valeur sourcée, écrits avant le banc) :
- P1 : sans loups, le gibier reste borné par le fourrage (satiété moyenne < 0,8) et sa densité médiane
  des ans 4-5 suit le fourrage : densité variante ÷ témoin dans [0,8 ; 1,2] × (fourrage variante ÷
  fourrage témoin), sur 4/4 seeds par biome. Réfutée si l'écart sort de la fourchette : autre chose
  borne (habitat, saison, persistance du fourrage d'hiver).
- P2 (deuxième compteur) : la charge des mailles (demande ÷ production) reste du même ordre que le
  témoin — elle est sans dimension, elle ne doit pas bouger si seule la production change.
- P3 : avec loups, loups vivants à 5 ans sur combien de boîtes ; risque : une proie plus rare peut
  faire tomber les meutes. Si les loups tombent sur ≥ 2 boîtes, PRE (sélection des proies) remonte
  avant la chasse sans faim (proposé dans la recommandation d'ordre validée le 2026-11-09).

## Décisions de l'utilisateur

- 2026-11-09 : ordre validé ; FOU seul avant la chasse sans faim ; DEP coupé en deux (DEP-a le rodage
  avec SRV-2, DEP-b la bande qui arrive avec les orphelins). Sur la chasse : « ça fonctionne dans le
  réel, donc on n'aura qu'à vérifier que le modèle est bon » — une chasse qui faiblit à la densité
  réelle est un défaut du modèle de chasse à lire, pas une raison de garder trop de gibier.

## Débat (2026-11-09, pré-mortem, contradicteur Opus)

Vérification gratuite faite sur le témoin boîte de B1b (`out/cha5/b1b/`, `c2ef91b`, avec loups, 4 ans,
pas de 5 j) : densité du carré à l'an 4 **6,7-17,1 /km²**, charge 0,15-0,39, satiété **0,84-0,98 et
plate d'un bout de l'année à l'autre** (aucune saison de disette), têtes encore +15-20 %/an sur 7/8
boîtes. Le niveau 45-67 /km² ne vient que de `longue` (mailles dormantes du champ, **sans loups**,
plafonnées par le fourrage dès l'an 3).

1. Le banc boîte mesure une course, pas un plafond. → **Retenu, confirmé par la vérification** : en
   4 ans avec loups, la boîte n'atteint pas le fourrage ; P1 y serait invérifiable. Témoin à refaire
   **sans loups jusqu'au plateau** (~8-10 ans, à estimer sur la Pi), condition d'admissibilité écrite
   avant : satiété médiane < 0,8 et pente des têtes des deux dernières années dans ±5 %/an sur 4/4 seeds.
2. Białowieża est tenue par en haut, le modèle sans loups par la nourriture. → **Retenu** : FOU se
   valide contre une densité **limitée par la nourriture** (forêt sans prédateurs ni chasse) ; demandée
   au `sourceur`. Białowieża reste la cible de PRE.
3. Les relevés sont un résidu après broutage, pas une offre. → **Retenu** : demandé au `sourceur`
   (relevés en exclos contre témoin). Si l'offre vraie est ×1,5, la correction peut être presque nulle.
4. Stock contre production : ±15 % ; la persistance de 300 j est suspecte (feuilles caduques). →
   **Retenu comme voisin** : la satiété plate toute l'année le montre, l'hiver ne manque jamais de
   rien. C'est un mécanisme (persistance par nature du fourrage), lié à NEI ; pas dans FOU-1.
5. 30 est une calibration tant que la règle de choix n'est pas écrite avant. → **Retenu** : ~30 retiré.
   Règle à écrire avec l'utilisateur, avant le banc et sans regarder la densité : ce que la valeur
   représente (forêt fermée ou moyenne de paysage) et quels relevés comptent. Si plusieurs relevés
   restent, le banc passe aux deux bouts et rend une bande.
6. La ration d'hiver (2,1 kg) défera une partie de FOU. → **Retenu, non tranché** : à la charge
   actuelle, la satiété ne montre aucun goulot d'hiver ; à relire sur le témoin au plateau (satiété par
   mois) avant de dire dans quel ordre faire ration d'hiver, persistance et FOU-1.
7. P2 vraie par construction ; P3 trop lâche ; carré pas pure forêt. → **Retenu** : P2 remplacée par la
   satiété médiane et le bilan kg mangés ÷ kg produits ; part de forêt du carré affichée ; P3 réécrite en
   densité de loups (Fuller : ∝ biomasse d'ongulés).
8. Le voisin humain (`la_chasse_nourrit…`, faim en forêt). → **Retenu** : `acceptation` 1 an après
   FOU-1, prédiction écrite avant.
Mosaïque : **question de vision posée à l'utilisateur** (forêt fermée + mosaïque plus tard comme
mécanisme, ou moyenne de paysage maintenant).

## Second tour de sources : l'écart rétrécit (2026-11-09 ; calculé, pas mesuré)

Densités **limitées par la nourriture** (sans prédateurs, peu ou pas de chasse), ramenées en
équivalents cerf élaphe par l'ingestion (∝ masse^0,75 ; cerf de Virginie ~60 kg → 60^0,75 ÷ 120^0,75
≈ 0,60 ; masse d'Anticosti non sourcée, prise à 60 kg aussi) :
- George Reserve (Michigan, mosaïque de chênaie **et de champs**, pic de croissance) : 222 cerfs sur
  4,64 km² → ~48 /km² → **~29 équivalents cerf élaphe /km²** ;
- Anticosti (boréal) : 8-21 /km² sur l'île, 27-56 en densités locales de référence → **5-34 équivalents** ;
- modèle sans loups (mailles dormantes, `longue`) : **45-67 /km²**, satiété 0,62-0,77.
Les 10-35 de la lecture comparaient un modèle tenu par la nourriture à des cerfs tenus par la chasse
ou les prédateurs (objection 2) : l'écart n'est pas ×2-5. Mais en ingestion, le modèle reste
**×1,5-2,3 au-dessus** du pic d'une mosaïque plus riche qu'une forêt fermée. L'écart est réel, plus
petit, et toujours sans valeur sourcée pour le corriger : aucune offre en exclos trouvée (objection 3 ;
tableaux de Horsley 2003 et Kuijper 2010 non lus), les relevés de brout sont des résidus.

**Ce que cela déplace** : l'excès de gibier que rencontre la bande dans `longue` vient surtout de ce
que **les mailles dormantes du champ n'ont pas de loups** (limite Q1a de CHA-5) : autour du camp, le
gibier vit à son plafond de nourriture, alors que dans la boîte avec loups il reste à 7-17 /km² après
4 ans (encore en croissance). C'est ce régime que mesurerait la chasse sans faim. Question posée à
l'utilisateur.

**Ce que j'ai pu manquer** : George Reserve est un pic, pas un équilibre (le plafond durable est plus
bas) ; la masse des cerfs d'Anticosti n'est pas sourcée ; la boîte avec loups n'a pas atteint son
plafond en 4 ans, on ne sait pas encore où les loups la tiennent.

## Clôture (2026-11-09, décision de l'utilisateur)

FOU est clos **sans code**. Acquis négatif : comparé à des cervidés tenus par la nourriture (George
Reserve, Anticosti, en équivalents d'ingestion), le modèle sans loups n'est que ×1,5-2,3 au-dessus d'un
pic de mosaïque, pas ×2-5 ; aucune offre de fourrage en forêt n'est sourcée (relevés de brout = résidus
après broutage) : rien à corriger sans calibrer. Limite écrite : les 5 % de la PPN en forêt et en taïga
restent non sourcés. Renvoyé : persistance du fourrage par nature et ingestion d'hiver (avec NEI) ;
taïga (avec NEI) ; mosaïque forêt fermée / ouverte (plus tard, comme mécanisme). Suivant, décidé le même
jour : **LCH**, des loups dans les mailles dormantes du champ, avant la chasse sans faim.
