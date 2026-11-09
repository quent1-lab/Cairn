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
