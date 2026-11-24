# Historique — Faune — troupeaux, prédateurs, domaine vital, pistes

Journal daté du domaine, une entrée par jalon (ce qui a été fait, mesuré, décidé), la plus
récente en bas. Remplace, pour ce domaine, `docs/archives/JOURNAL.md` (archive, lue par `grep`).
- 2026-11-06/07 (nuit) : densité de GRP-1b élucidée (géométrie de la boîte, dissolution, croissance) ;
  GRP-1c (une bête vit ou meurt entière, `0473a2d`) ; VEN-1 vent du jour (`6de0a5f`) ; VEN-2
  détection selon le vent (`38d8ca3`) : rencontres fraîches ×7-23, loups vivants à l'an 1 sur 4
  seeds sur 4, ~15-20 cerfs par loup et par an ; insensible au cône (±10 %) ; la borne de vue seule
  fait ×3-5,5, l'odorat au vent le reste. Contre-lecture faite. Run de clôture de CAP 3.3 lancée.
- 2026-11-07 : VEN-3a/3b (le chasseur humain borné par le couvert ; viande de forêt ramenée au réel).
- 2026-11-08 : run de clôture finie (loups vivants 6/6, gibier à 82-84 % du témoin) ; **CAP 3.3 et VEN clos** (décision de l'utilisateur).
- 2026-11-08/09 : **CHA-5 clos** (décision de l'utilisateur, 2026-11-09). Champ par maille (`field.rs`)
  et coût ×2,9 (`fddaa78`) ; B1 maturité selon les réserves (`19f5a9b`) ; B1b naissances par la durée du
  jour (`c2ef91b`) ; B2 (flore) et B3 (faim progressive) lus contre les sources, sans code ;
  validation 5 ans sur 8 runs : bilans fermés, gibier ≥ 1 179 têtes à 10 km, borné par le fourrage
  dès l'an 3 ; fuite mémoire (`Sim::herd_births`) trouvée et retirée (`ef904f0`). Détail :
  `RESULTATS.md`. DEP et NEI ouverts ; les bornes restantes du gibier à ouvrir.
- 2026-11-09 : ordre validé (FOU, chasse sans faim, NEI, …) ; FOU ouvert, deux tours de `sourceur`,
  pré-mortem du contradicteur ; clos sans code le même jour (l'écart venait de la référence : cerfs
  réels tenus par les prédateurs). LCH ouvert : des loups dans les mailles dormantes, avant la chasse
  sans faim. Détail : `RESULTATS.md`.
- 2026-11-09 : LCH suspendu sans code après la mesure des blocs fermés (les loups retardent le gibier, ne le bornent pas) ; PRE-1 clos sans code (sources de Białowieża). Suivant : NEI.
- 2026-11-10 : **RFH clos sans code** (décision de l'utilisateur). Lecture du code : un troupeau sauvage garde son domaine à vie (`Herd.home` posé au premier tour), la part de maille n'entre que dans la satiété. Sources (`SOURCES.md`, « Domaine vital et densité ») : les biches de Rùm restent quand la densité monte, ce sont les mâles qui partent. Suivant : les runs de 50 ans sans humains. Détail : `RESULTATS.md`.
- 2026-11-10 : **L50 mesuré** (8 runs de 50 ans sans humains, grande scène en boîte) : loups et gibier persistent 8/8, plateau dès la décennie 2 ; gibier et loups au-dessus des fourchettes (gibier tenu par le fourrage, loups ~0,1 /km²). Décision à l'utilisateur : runs avec humains ou densité de loups d'abord. Détail : `RESULTATS.md`.
- 2026-11-11 : **L50-H mesuré** (8 runs `longue` de 50 ans avec humains) : 7/8 humains vivants, loups présents ; gibier autour des humains jugé sur un relevé qu'on croyait centré sur le départ (corrigé le même jour : il suit le foyer du plus grand clan) ; tempéré 1337 éteinte par une mort de soif en masse (défaut de comportement probable, consigné en déplacement) ; populations froides en baisse. Détail : `chantiers/L50.md`.
- 2026-11-11 (soir) : **L50, suite** — deux contre-lectures et leurs réponses ; analyses à coût nul (les froides déclinent par la mortalité, la chasse disparaît de l'alimentation sur 5 runs sur 7, deux compteurs de chasse qui ne concordent pas) ; relance tracée de tempéré 1337 : un camp levé à 15 km que la marche n'atteint pas liait la bande (corrigé par CAMP, domaine déplacement) ; boîte ×4 prédite (résultat non consigné). Ordre décidé : analyses, Pi, puis HIV, puis la reproduction selon la condition. Détail : `chantiers/L50.md`.
- 2026-11-13 : **L50 et HIV clos** (décision de l'utilisateur). L50 : boîte ×4 jugée (forêt 42 −51 %, forêt 7 −31 % de loups/km² contre la petite boîte, 0,056 sur les deux seeds : la densité de loups de L50 vient pour une bonne part de la boîte). HIV : l'entretien saisonnier ne passe pas la porte (fourchette −35 à +50 %, statu quo dedans, bouts de signe contraire) ; le cerf adulte à volonté n'a pas d'hiver à a = 0,34 et m = 0,59. Suivant : la reproduction du cerf selon sa condition (REP, à passer par la porte). Détail : `RESULTATS.md`.
- 2026-11-13 à 2026-11-15 : **REP clos** (décision de l'utilisateur, 2026-11-15). Porte (type B) d'abord non passée le 13, puis chantier ouvert sur décision de l'utilisateur ; REP-2 (deux réserves, `9e19490`), REP-3 (ration du faon, `c8616a9`), REP-3a (ingestion de la mère, `k` = 0,65, `a5cdf20`) ; plancher entre variantes neutres (densité ±8 à 14 %, écart des mères ±4 points) ; REP-3a sur 8 seeds × 30 ans : à `k` = 0,9 l'écart de faim des mères baisse de 53 à 65 % sur 6/6, la faim de tous les adultes ne bouge pas (somme nulle). La régulation par la reproduction de Rùm n'est pas reproduite ; comparaison à Froy impossible dans ce modèle. Détail : `RESULTATS.md`.
- 2026-11-16 : **MBA ouvert au registre** (depuis POU-1, décision de l'utilisateur : chantier à part) : la mise bas suit le reverdissement de la saison moyenne, bien avant la pousse réelle du cerf ; non commencé. Détail : `chantiers/MBA.md`.
- 2026-11-24 : **VOA clos** (voie A de la nature du globe, `docs/PLAN.md` §4 point 5). VOA-0 le profil ; VOA-1 à VOA-5b au bit près (T0 identique : `0d8dc28` à `b3f558c`) ; bilan sans instrument ×1,7 (Pi, 10 000 km²) contre ×7 demandé ; contre-lecture et mesures (`f4a689b`) : cadence ≈ 3 %, mémoire hors de la VM. Décision de l'utilisateur : voie B (`docs/CADRAGE.md` §28). Détail : `RESULTATS.md`, `chantiers/VOA.md`.
- 2026-11-24 (AGR-1, le domaine fini) : jalon clos, AGR reste ouvert. Domaine de 200 × 200 km (10 000 mailles) créé au jour 0 en 30 s sur la Pi et rejoué chaque jour (14-35 ms), mer au-delà du bord ; T0 identique 9/9 de `8fedc25` à `add0029` ; contre-lecture : défaut du rejeu par lot (troupeau éteint) corrigé, prédiction d'un écart sur T0 réfutée. Détail : `RESULTATS.md`, `chantiers/AGR.md`, `docs/CADRAGE.md` §31.
