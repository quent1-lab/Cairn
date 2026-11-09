# NEI — la neige

Ouvert le 2026-11-08 depuis CHA-5 (« un chantier à part entière, bien fait et réaliste », utilisateur) :
accès au fourrage, coût de la marche ; FOU y a renvoyé la persistance du fourrage par nature, l'ingestion
d'hiver, la taïga et le lichen. Ce fichier tient d'abord la **porte de la règle 11** (2026-11-09).

## Porte (règle 11), 2026-11-09 — code de `main` identique à `ef904f0`

### 1. L'écart mesuré (sorties existantes, aucun banc lancé)

Sources : `out/cha5/b1b/b1b_*.csv` (B1b, 4 ans, `c2ef91b`) et `out/lch/blocs/*.csv` (LCH, 10 ans,
avec loups), `cap_nature` en boîte, forêt tempérée et taïga, seeds 42, 7, 1337, 2024, relevé tous les
5 jours. Hiver = la saison `Winter` du banc (90 j). « Morts hors prises » = −`growth` sur l'hiver
rapporté aux têtes du début d'hiver (pas de naissances l'hiver : mortalité de fond plus faim).
Script : lecture par saison, colonnes `sq_satiation`, `condition`, `growth`, `predation`.

| | satiété été | satiété hiver | condition l'hiver | morts hors prises par hiver |
|---|---|---|---|---|
| b1b forêt (4 seeds × 4 ans) | 0,93 (min 0,86) | 0,92 (min 0,85) | 0,93-1,00 | 0,6-1,8 % |
| b1b taïga | 0,90 (min 0,82) | 0,89 (min 0,80) | 0,97-1,00 (sauf t1337 an 0 : 0,71) | 0,9-1,8 % (t1337 an 0 : 7,4 %) |
| lch forêt (4 × 10 ans) | 0,91 | 0,87 (min 0,47) | 0,79-1,00 | 0,8-2,7 % ; **3,5-5,0 %** sur f2024 et f7 aux ans 8-9 |
| lch taïga | 0,90 | 0,87 (min 0,41) | 0,88-1,00 | 1,2-2,3 % (t1337 an 0 : 13,3 %) |

Mortalité de fond attendue sur un hiver : 0,75 % chez l'adulte de cerf (3 %/an), 2,5 % chez les jeunes
(10 %/an). **L'hiver du modèle ne coûte rien** : satiété et condition y sont celles de l'été, et les
morts d'hiver hors prises valent la mortalité de fond. Les seules exceptions sont l'an 0 de taïga 1337
(départ) et les deux forêts qui atteignent le plafond du fourrage aux ans 8-9 (satiété 0,53-0,61).

**Régime du modèle** : boîtes en **croissance** (charge médiane 0,2-0,65, têtes encore en hausse à l'an
10 sauf f2024 et f7), climat **identique d'une année à l'autre** (`climate.rs` : `seasonal_offset` est
un cosinus pur ; `weather.rs` : averses et sécheresses locales près des humains, ni neige ni hiver
rude), **aucune neige dans le code** (ni état, ni effet).

### 2. La référence, et son régime

Okarma et al. 1995 (`SOURCES.md`) : à Białowieża, l'hiver 1969/70 (neige > 70 cm pendant ~2 mois)
a tué près de 30 % des ongulés ; **les hivers doux à modérés n'affectent pas la mortalité**.
Régime de la référence : un hiver **rare** dans une suite d'années qui varient ; population tenue par
en haut (chasse ×14,5 les loups, PRE-1), donc sous le plafond du fourrage.

Dans le régime du modèle (tous les hivers sont l'hiver moyen), la seule phrase d'Okarma qui
s'applique est « les hivers moyens ne changent rien » — et le modèle la tient. Les 30 % demandent un
hiver hors norme, que le modèle ne peut pas produire : **ce n'est pas le même régime**. Comparer les
30 % au modèle reviendrait à régler la neige de l'hiver moyen pour tuer comme l'hiver de 1969/70.

Autre référence, elle dans le même régime (physiologie, indépendante de la neige) : cerf élaphe captif
nourri à volonté, ingestion d'hiver −34 % ; biches captives, apport d'hiver moins de moitié du pic
d'été ; cerf de Virginie −22 % de masse de février à mai (Minnesota) ; entretien d'hiver −22 %
(Holter). Contre ces chiffres, la condition de 0,95-1,00 tout l'hiver **est un écart mesuré** — mais
ce n'est pas la neige : c'est l'appétit saisonnier et la persistance du fourrage (300 j pour tous les
biomes, feuilles caduques comprises ; point 4 du pré-mortem de FOU).

### 3. Les données d'entrée

| entrée | état |
|---|---|
| épaisseur et durée de la neige selon le climat | **manque l'entrée amont** : le modèle n'a pas de précipitations en mm (`Tile::humidity` 0-255 sans unité, figée) ; fonte par degré-jour et part neige/pluie selon la température : sourçables |
| accès au fourrage selon l'épaisseur | en partie : caribou, accès bloqué au-delà de ~50 cm, creusement surtout sous 20 cm (`SOURCES.md`) ; cerf, chevreuil, aurochs : à chercher (hauteur de poitrail, enfoncement) |
| coût de la marche dans la neige | absent de `SOURCES.md` ; sourçable (humain : coefficient de terrain ; cervidés : coût selon l'enfoncement rapporté au poitrail) |
| lichen | biomasse et accès sourcés (632 kg MS/ha en pinède sèche ; 50 cm) ; croissance annuelle à chercher |
| ingestion d'hiver | sourcée (−34 %, une étude, mâles captifs) |

### Verdict

**La porte ne passe pas pour la neige** : (1) l'écart de mortalité n'existe pas dans le régime du
modèle, (2) la référence des 30 % demande des années qui varient (BRIEF §2.5 : événements corrélés
dans le temps, hivers rudes), absentes du climat, (3) l'épaisseur de neige n'a pas d'entrée amont
(précipitations). **Ce qui passe** : « l'hiver ne coûte rien » — mesuré, référence physiologique hors
régime de population, entrée sourcée — mais c'est l'ingestion d'hiver et la persistance du fourrage,
pas la neige. Et la neige n'aurait d'effet propre qu'une fois l'hiver serré : posée sur un hiver en
excédent, il faudrait la régler pour qu'elle tue, ce que la règle 10 interdit.

**Ce que la vérification a pu manquer** : la colonne `growth` mêle jeunes et adultes ; les morts
d'hiver des faons (Rùm : jusqu'à 65 % un mauvais hiver) peuvent être masquées par un adulte qui ne
meurt pas ; la taïga de la boîte n'a pas été lue par espèce (renne contre cerf).

Question posée à l'utilisateur le 2026-11-09 : quel chemin (voir CHANTIERS.md).
