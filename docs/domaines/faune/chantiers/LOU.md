# LOU — les loups loin des humains : la porte B

Ouvert le 2026-11-25 (décision de l'utilisateur, `docs/CADRAGE.md` §33.2 : la porte B des loups avant le rodage DEP-a).
Prolonge LCH (suspendu le 2026-11-09, `LCH.md`) et AGR (« Questions à l'utilisateur », point 2 ; contre-lecture du
2026-11-25, point 3). Type **B** (règle 11) : un mécanisme absent, la prédation dans le champ agrégé.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`, règle de l'utilisateur du 2026-12-07). Seul l'utilisateur
accorde une dérogation ; Claude n'y écrit que ce qu'il a décidé.
- **Statut** : clos le 2026-12-11 (CADRAGE §54 : voie B acquise dans la boîte ; l'île laissée à un chantier à part)
- **Sert** : la voie B des loups et des lions (meutes entières loin des humains), pour une nature qui tienne le coût du
  globe (J2) ; jugée au mécanisme contre le modèle fin (CADRAGE §41), figé en pause comme référence (§50.1).
- **Ouvert le** : 2026-11-25 ; recadré sur la voie B le 2026-12-09 (§50)
- **Échéance** : 2026-12-16 (sans objet : clos le 2026-12-11)
- **Critère de fin** : dans la boîte fermée (4 seeds × 2 tirages), la voie B reproduit la dynamique du modèle fin
  (nombre de prédateurs, réponse numérique dans la tolérance écrite avant B0, prises par prédateur et par an ; acquis à
  `d529f91`, limites écrites, §53) ; puis une run de 60 ans sur l'île tient sans dérive (prédateurs, cerfs, aurochs :
  pente sous 2 % par an aux ans 46-60) et tourne en moins de 24 h sur la Pi (§50.3, seuils §51.3).
- **Chaîne** : voie B (le modèle fin est en pause, ses limites écrites ci-dessous)
- **Profondeur** : 1
- **Profondeur autorisée** : 1
- **Dernier point de cap** : da840c8 (2026-12-11, clôture)
- **Dérogations** : 2026-12-09 (§50.1) : la frontière gardée au bout haut sans tenir la règle des deux bouts.
  2026-12-09 (§52) : 3 prédictions réfutées (M2, B2, montage) ; LOU continue, le gibier passe d'un compte à l'autre
  avant de refaire B0 ; échéance et profondeur inchangées.
  2026-12-09 (ter) : alerte du garde-fou (1 prédiction réfutée, la diffusion ; 2 critères comptés) ; LOU continue,
  B0 refait avec le passage entre comptes ; échéance et profondeur inchangées.
  2026-12-10 : alerte du garde-fou (k réfutée, test de k seul) ; LOU continue, les deux corrections de la taille des
  groupes du compte (scission par k, fusion à la cadence du fin), puis B0 refait ; échéance et profondeur inchangées.
  2026-12-10 (bis) : alerte du garde-fou (4ᵉ B0, 5ᵉ prédiction réfutée) ; décision : contre-lecture par le
  contradicteur avant tout banc, puis nouvelle question à l'utilisateur.
  2026-12-10 (ter) : après la contre-lecture, la voie B close sur un nouveau juge (§53) ; l'île part au plus tard le
  14 ; échéance et profondeur inchangées.
  2026-12-11 : point de cap après l'île (I2 réfutée, critère de fin non atteint) : LOU se clôt ; la coexistence
  des loups et des lions sur l'île devient un chantier à part (§54).

## But et forme

Les loups et les lions loin des humains, en **voie B** : des meutes entières sur tout le domaine, qui vont de maille en
maille et chassent dans le compte de la maille (CADRAGE §34.2, §42), posées selon les proies (§41.3). La voie B se
juge **au mécanisme** contre le modèle fin, sur la même boîte (B0) : réponse fonctionnelle (prises par prédateur selon
la densité de proies) et réponse numérique (jeunes et morts des meutes selon les prises), même instrument des deux
côtés (§41.1). Elle sert la nature du globe (J2, `docs/PLAN.md` §6) : une nature qui tienne son coût.

## Ce qui est acquis (détail et chiffres : `LOU-historique.md`)

- **(a)** Les loups retiennent les cerfs qui dominent de 13-17 %, ne touchent pas les aurochs qui dominent, écrasent
  l'espèce qui perd ; sans loups, cerfs et aurochs ne coexistent pas (→ HAB).
- **(b)** Dans le modèle fin, l'effet des prédateurs dépend du monde : cerfs −60 % sur la seed 42, effet nul sur 7 et
  2024 (§41).
- **(c) (i)** À découvert, une meute affamée trouve 3-11 % des cerfs et 14-40 % des aurochs qu'une rencontre sur gibier
  immobile lui donnerait (§43).
- **(c1)-(c5)**, corrections du modèle fin, chacune testée : rencontre à portée égale, errance dans le territoire,
  marquage (21 jours), installation hors des marques, lutte entre meutes (12 morts pour 121 rencontres). Leur effet sur
  la densité a d'abord été lu dans une phase de croissance (§45).
- **Outil de mesure** : runs jumelles (tirage de la faune séparé du monde), jugement par phases sur 60 ans ; bruit des
  jumelles sur les prédateurs 4-22 % aux ans 46-60, jusqu'à 250 têtes au pic quand loups et lions se disputent la boîte.
- **Le fond sans l'homme moderne** et le **bilan fermé de la boîte** : les prédateurs sortaient surtout par émigration
  (45-55 %), puis par le fond (30-45 %) ; leur nombre venait de la portée, de la part qui disperse et du fond, pas de la
  nourriture (§46).
- **Les dispersants voyagent** et partent **sans lutter avec leur meute** ; dans la **boîte fermée** (§47.3), presque
  tous s'installent à 10-13 km, 8-16 % meurent en route, surtout dans la lutte.
- **Morts entières, solitaires** (§48, banc des trois variantes, 1a27995) : partir seul ne retient pas les prédateurs ;
  départ plus lent, cerfs qui grossissent d'abord, puis tombent quand même (sous 300 têtes aux ans 26-33 contre 23-28) ;
  ensuite loups et lions vivent des aurochs (86-100 % des prises aux ans 46-60). Loups solitaires : installés à 6-10 km,
  16-30 % morts en route, 22-45 % des fixés sans compagnon. Défaut corrigé : un loup rejoignait un lion seul.
  **Lions en groupe** (§49.1, runs (c) refaites, 96c0fa3 ; R0 tenu bit à bit).
- **Territoires** : au plus 8-41 km² par meute dans la boîte, contre 137-1 676 sur le terrain ; 14-32 prédateurs aux
  100 km² aux ans 46-60 ; aurochs à 8-19 têtes /km², hors des fourchettes de terrain (l'amont est peut-être là).

## Limites connues du modèle fin

- Les cerfs disparaissent de la boîte fermée dans toutes les variantes mesurées.
- Prédateurs 5 à 25 fois plus denses que sur le terrain, territoires 5 à 100 fois trop petits.
- Les dispersants s'installent à 6-13 km (terrain : 90-130 km, des mois de route).
- La faim des loups ne monte pas quand les proies baissent (0,15-0,22 mort par loup-an aux ans 46-60).
- Lutte loup-lion et marques partagées entre espèces : règle des loups appliquée telle quelle, non sourcée.
- Constantes de lutte (`STRIFE_ODDS_PER_WOLF`, `STRIFE_DEATH`) non sourcées pour un loup seul face à une meute.
- Avec des lions qui dispersent en groupe, les loups solitaires disparaissent sur 3 seeds sur 4 (96c0fa3) : la
  compétition loup-lion est décidée par une règle de lutte non sourcée.
- La frontière (§49.3-6) n'agit qu'au bout haut ; gardée ainsi par décision (§50.1). Pourquoi les cerfs tiennent alors
  n'est pas mesuré (lutte au pic, repas pris dehors, aurochs qui doublent).

## Runs (c) refaites, lions en groupe : mesuré (96c0fa3, `out/solo2/`, `out/lou/lou_solo2.py`, 2026-12-08)

- **R0 tenu** : seed 42 (sans lions) identique bit à bit à (c) de 1a27995, tirages 0 et 1.
- **R1 tenu en partie** : aucun lion seul ne reçoit de compagnon ; installation des lions à 10,6-13,1 km (b : 9,8-13,8) ;
  morts en route des lions 7-19 % (b : 6-13 %), un peu plus haut.
- **R2 sans objet** : sur les 3 seeds à lions, **les loups disparaissent** (ans 46-60 : 0 loup sur 7 et 1337, 0 et 12
  sur 2024, aux deux tirages), et les lions tiennent la boîte (médiane 187-346). En (b), loups et lions coexistaient
  (loups 61-283). Les loups solitaires (morts en route 18-27 %, presque tous dans la lutte) perdent contre des lions
  qui dispersent en groupe ; la lutte et les marques entre espèces suivent la règle des loups, non sourcée.
- **Conséquence pour le banc de la frontière** (même témoin) : seule la seed 42 a des loups aux ans 46-60 ; les
  prédictions G1-G5 se liront pour les loups sur 42 seulement, et pour les lions sur 7, 1337, 2024. Question pour le
  point de cap : la lutte loup-lion et les marques partagées entre espèces.

## La faim passe la frontière (CADRAGE §49.3-6, deb2905) — fait, en pause avec le modèle fin (§50)

Conception, mesure et verdicts (G0-G5, F5) : `LOU-historique.md`, dernière section. Au niveau 1, les cerfs tiennent sur
4/4 seeds et les domaines vitaux doublent ; au niveau 0,2, presque rien ; gardé au bout haut par décision (§50.1).

## Voie B — conception et tolérance de B0 (écrit avant tout banc, 2026-12-09, `9ebb260`)

**Relu dans le code** (`fauna.rs` `update_packs`, `field.rs`, `sim/champ.rs`, `sim/faune.rs`) : la forme de §42 tient
toujours ; les mécanismes ajoutés depuis (marques, sortie de la faim, solitaires, couple, lutte, morts entières, boîte
fermée) sont tous **dans la meute** et ne lisent pas les troupeaux : ils passent tels quels en voie B. Seule change la
façon dont une meute affamée trouve sa proie. Une maille sans humains n'a pas de troupeaux : un compte par espèce
(`Dormant::herds`), rejoué à minuit jusqu'à la veille.

**Un seul chemin de code** : une meute affamée dont la maille a un compte (`FaunaField::dormant`) le chasse ; sinon elle
regarde les troupeaux discrets, comme aujourd'hui. Près des humains, rien ne change ; T0 identique.
1. **Rencontre dans le compte** (§42) : par tick, `P = 1 − exp(−Σ G_s · A_s)`, `G_s` les groupes de l'espèce par km²
   de la maille (têtes ÷ taille figée ÷ 4 km²), `A_s` l'aire que la meute perçoit en ce lieu (`perceives`) : 0,503 km²
   à découvert, 0,220 sous couvert venté, 0,126 sous couvert calme. Espèce tirée au prorata de `G_s · A_s`. Tirage
   propre à la meute et au tick (aucun flux décalé). Une maille marquée de frais par une autre meute ne se chasse pas
   (même règle `barred`).
2. **Taille figée des groupes** (§42.1), relevée dans la référence (`out/lou/lou_b0tol.py`, ans 46-60, 8 runs) :
   **cerf 3,28, aurochs 4,34** têtes par groupe (découvert / couvert : cerf 3,39 / 2,97, aurochs 4,83 / 3,26 ; une
   taille par espèce, comme décidé). Gazelle et renne : absents de la boîte, à relever dans leur boîte avant l'île.
3. **L'attaque** : inchangée (`attack_success`, une attaque par tick, une bête). La prise retire une tête du compte, jeunes
   et naissances au prorata (`apply_kills`) ; le rejeu du lendemain part du compte diminué.
4. **Errance, marques, sortie, lutte, dispersion, couple** : inchangés. Pas de poursuite ni de proie tenue dans un compte.
5. **La fuite** (ajout à §42, à décider : voir la question) : la mesure du modèle fin (`out/lou/lou_b0ref.py`) montre
   que la rencontre en espérance surestime de **+23 à +101 %** les proies trouvées dans les classes où les meutes
   passent le plus d'heures (découvert 4-6, couvert 4-7) : le gibier qui voit la meute s'enfuit (2 km). Transposée dans
   le compte, avec les seules portées du modèle fin, aucune constante nouvelle :
   - **après une attaque**, les groupes qui voient la meute ont fui : tant qu'elle n'a pas bougé, `A_s` devient
     `A − π · min(alerte_s, vue, 0,4 km)²` (0 à découvert ; 0,094 km² sous couvert venté : le cône d'odeur, où le gibier
     ne la sent pas ; 0 calme) ;
   - **à l'arrivée**, les groupes qui l'ont vue à sa place d'avant (rayon d'alerte de l'espèce, borné par la vue) sont
     partis : `A_s` moins l'intersection avec ce disque (découvert : cerf 0,32 km², aurochs 0,49, renne 0,39,
     gazelle 0,08 ; sous couvert, rien).
6. **La boîte en comptes** (banc seul, `cap_nature`, `CAIRN_VOIE_B`) : la scène posée comme dans le modèle fin, puis
   chaque troupeau sauvage versé dans le compte de sa maille au soir de la veille (`FaunaField::sleep`, fourrage compris) ;
   chaque jour, les comptes sont rejoués jusqu'à la veille (`Sim::fauna_counts`, sans domaine ni humains). Même boîte,
   mêmes meutes au départ, même boîte fermée.
7. **Instrument** : les mêmes lignes `#f` et `#n`. En voie B, la maille de la meute donne ses groupes par le compte ;
   `disque` et `percus` n'ont pas de sens (0) ; `#g` vide.

**Prédiction de la réponse fonctionnelle**, calculée avant sur la référence (aurochs dominants ; proies trouvées par
heure affamée, voie B ÷ fin) :

| vue / classe | découvert 4 | 5 | 6 | 7 | couvert venté 4 | 5 | 6 | 7 | calme 5 | 6 | découvert 2-3 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| rencontre seule (§42) | +36 % | +101 % | +76 % | +45 % | +12 % | +23 % | +27 % | +23 % | +26 % | +38 % | −20 à −68 % |
| avec la fuite | −10 % | +12 % | −10 % | −27 % | −2 % | 0 % | −2 % | −4 % | −3 % | −7 % | −37 à −71 % |

(Avec la fuite, une meute trouve `P / (1 − P_reste + P)` par heure : elle alterne place fraîche et place vidée.) Aux
basses densités, la voie B trouvera moins : dans le modèle fin, la meute d'une maille pauvre perçoit les troupeaux de
la maille voisine et ceux qui se serrent sur la pâture ; le compte ne connaît que la moyenne de sa maille. Ces classes
font 1-5 % des heures affamées.

**Tolérance de B0** (écrite avant, sur le bruit des jumelles de la référence, `lou_b0tol.py`) :
- **Réponse fonctionnelle** : proies trouvées par heure affamée, par (vue, classe) d'au moins 20 000 heures des deux
  côtés. Bruit des jumelles : médiane 2 %, 90ᵉ centile 12 %. **Tolérance ±15 %** ; B0 tient si au moins **80 % des
  heures affamées** sont dans des classes dans la tolérance, sur **4/4 seeds aux deux tirages**. La part des aurochs dans
  les attaques, par classe : ±0,10. Les prises par heure ne servent pas de critère (bruit des jumelles 25-124 % : elles
  suivent la part des cerfs, qui varie d'un tirage à l'autre) ; la réussite par attaque est la même fonction des deux
  côtés.
- **Réponse numérique** : par meute-an résidente (60 prédateurs·jours au moins), selon la viande par prédateur et par
  jour ; dans la classe 4-5 kg (la plupart des meutes-ans) : naissances et dispersants par prédateur-an à ±15 %, morts
  de lutte à ±50 % (bruit 0,11-0,31) ; la médiane de la viande par prédateur-jour à ±10 %.
- **Effet sur les effectifs** : cerfs et aurochs, médiane des ans 46-60, avec ÷ sans prédateurs, dans chaque modèle :
  même signe, sur chaque seed-tirage où l'effet du modèle fin dépasse l'écart des jumelles sans prédateurs.

**Banc B0** (boîte fermée, `foret+prairie`, 4 seeds × 2 tirages, 60 ans, défauts du modèle fin) :
- fin sans prédateurs (le bras manquant ; avec prédateurs : `out/front/f1_*`, même code, rejoué un an pour R0) ;
- voie B avec la rencontre seule, voie B avec la fuite, voie B sans prédateurs.
**Prédictions** : **B1** la rencontre seule sort de la tolérance (moins de 80 % des heures dedans) sur 4/4 ; **B2** avec
la fuite, B0 tient sur 4/4 (réfutée si une seed a moins de 80 % des heures dans ±15 %) ; **B3** réponse numérique dans
la tolérance avec la fuite ; **B4** même signe d'effet sur les aurochs ; sur les cerfs, incertain (le compte ne les
laisse pas choisir leur pâture ni fuir d'une maille à l'autre). **Coût** : un an de voie B mesuré avant le banc ;
attendu sous 10 % du modèle fin.

### Débat pré-mortem (2026-12-09) et forme hors échantillon — archivés

Détail : `LOU-historique.md`. Retenus : basses densités lues à part (ans 1-10) ; rayons d'alerte non sourcés (sourceur
avant l'île) ; même axe des classes des deux côtés ; bras sans prédateurs pour juger le cliquet, critère de signe
illisible s'il échoue ; au moins 4 cas lisibles. Hors échantillon, la taille figée des groupes échouait (§51.2).

### Code de la voie B (2026-12-09) et montage

- `8c146fb` : les groupes d'un compte (`Dormant::groups`, `field::groups_hour`) : scission (`0,008 · n²` par heure, n
  la taille moyenne) et fusion (un voisin en vue à 0,2 km, groupes posés au hasard dans la maille), en espérance, sans
  tirage ; aucun effet sur les têtes. Taille d'équilibre calculée : 2,0 à 0,5-1 /km², 2,9 à 4, 3,7 à 8, 4,6 à 16
  (modèle fin, densité de boîte : cerf 2,0-2,4 / 4,0 / 5,2 / 7,1 ; aurochs 2,0-2,3 / 3,2-3,9 / 3,2-4,0 / 4,8).
- `a94a807` : la rencontre dans le compte et la fuite (`Sim::pack_counts`, éteint par défaut ; `pack_count_flight`),
  la boîte en comptes (`Sim::fauna_to_counts`, `cap_nature` `CAIRN_VOIE_B=1|seule`). Tests : la meute chasse dans un
  compte (rien sans la voie B ; prises = têtes sorties des comptes ; bilan des comptes fermé), la géométrie de la fuite.
- **Montage** (`voie_b_montage`, §51.2) : boîte de 4 km de rayon, un biome, une espèce, une meute toujours affamée,
  30 jours (lus aux jours 10-30) ; fin, compte avec la fuite, compte sans. Prédictions, écrites avant : **M1** taille
  des groupes du compte à ±30 % du fin à 1, 4 et 16 têtes /km², 3 cas sur 4 au moins par espèce ; **M2** proies trouvées
  par heure affamée, compte avec la fuite à ±15 % du fin à 4 et 16 /km² en forêt et en prairie ; **M3** sans la fuite,
  +25 % ou plus en prairie à 4 et 16 /km².

### Essai d'un an (`a94a807`) — archivé

Détail : `LOU-historique.md`. Coût d'un an de voie B mesuré avant le banc ; T0 inchangé hors empreintes.

### Montage : mesuré (Pi, `5c1b257`, `out/montage/tout.csv`, 2026-12-09)

Une meute toujours affamée, boîte de 50 km², jours 10-30 ; taille des groupes (fin / compte) et proies trouvées par
heure affamée (fin / compte avec la fuite / rencontre seule) :

| espèce, biome | 1 /km² | 4 /km² | 16 /km² |
|---|---|---|---|
| aurochs, prairie | 1,60 / 2,08 ; 0,006 / 0,048 / 0,121 | 2,25 / 2,91 ; 0,054 / 0,133 / 0,404 | 3,67 / 4,33 ; 0,217 / 0,277 / 0,802 |
| aurochs, forêt | 1,62 / 2,08 ; 0,013 / 0,046 / 0,054 | 2,24 / 2,97 ; 0,042 / 0,117 / 0,223 | 3,58 / 4,35 ; 0,240 / 0,329 / 0,442 |
| cerf, prairie | 1,73 / 2,07 ; 0,000 / 0,019 / 0,058 | 2,31 / 2,90 ; 0,010 / 0,044 / 0,254 | 3,80 / 4,32 ; 0,046 / 0,113 / 0,754 |
| cerf, forêt | 1,64 / 2,06 ; 0,004 / 0,050 / 0,058 | 2,26 / 2,95 ; 0,023 / 0,100 / 0,171 | 3,59 / 4,29 ; 0,188 / 0,308 / 0,415 |

- **M1 tenue** : la taille des groupes du compte est à +16 à +30 % du fin, 12 cas sur 12 (au bord à 1 et 4 /km²).
- **M2 réfutée** : avec la fuite, le compte trouve 1,3 à 2,5 fois plus de proies que le fin à 4 et 16 /km² (×4 à ×12 à
  1 /km²).
- **M3 tenue** : sans la fuite, 1,9 à 16 fois le fin en prairie.
- **Lecture, non mesurée** : ici la meute a faim à chaque heure (dans la boîte : environ une heure sur cinq). Dans le
  modèle fin, le gibier qui la fuit part à 2 km, hors de sa maille, et son domaine se déplace (CHA-2c) : autour d'une
  meute qui chasse sans relâche, la densité baisse et reste basse. Le compte n'a qu'une heure de mémoire, et son gibier
  ne quitte pas la maille. Dans la boîte, une meute qui digère laisse le gibier revenir, et la classe de densité se lit
  sur la maille de la meute, déjà vidée dans le fin : l'essai d'un an y montrait 0,41 contre 0,44 (découvert, classe 5).
  Seul B0 dit si l'écart du montage compte au régime réel ; s'il compte, la fuite devra faire passer des têtes d'une
  maille à l'autre (question à l'utilisateur).

**Banc lancé** (Pi, 2026-12-09, `out/q_b0.sh`, `a94a807`) : B0. Voie B avec la fuite (4 seeds × 2 tirages), rencontre
seule (seed 42, tirage 0), voie B sans prédateurs (4 × 2), puis modèle fin sans prédateurs (4 × 2) ; boîte fermée,
`foret+prairie`, 60 ans, instrument allumé. Comparaison (`#f`) : chaque modèle classe par les groupes de la maille de
la meute (le compte par ses groupes, `Dormant::groups` ; la taille figée de §42.1 est abandonnée, §51.2). Durée
attendue : voie B ≈ 40 min en tout ; modèle fin sans prédateurs 2 × 5-6 h.

### B0 sans passage (`a94a807`, `out/b0/`) — archivé, B2 réfutée

Détail : `LOU-historique.md`. 15-62 % des heures dans ±15 % ; à classe égale −17 à +2 % ; cause : le cliquet (mailles
vidées jamais repeuplées, 18-50 % des heures affamées en maille vide, prédateurs divisés par deux). B1 : extinction.

### Passage entre comptes, B0 refait, taille des groupes (2026-12-09/10) — archivés

Détail : `LOU-historique.md`. Diffusion du gibier du fin mesurée (D ≈ 0,02 km²/jour), passage entre comptes (`6a4b1dd`) :
le cliquet levé (256 mailles occupées, 9-12 % d'heures en maille vide). Les comptes sans prédateurs ne partagent pas
l'herbe comme le fin (cerfs +20 à +60 %). Taille des groupes : scission par k = 1,35, fusion à e = 0,52 du hasard
(`d529f91`), juste à 4 têtes/km², +15 à +24 % à 1, −15 à −19 % à 16.

### B0 avec k et e : mesuré (Pi, `d529f91`, `out/b0c/`, 2026-12-10)

- **Proies trouvées** : 17-71 % des heures fin dans ±15 % (avant k et e : 18-78 %) ; 42 recule (78 → 48 %).
- **Ans 1-10, à découvert** : taille des groupes d'aurochs fin / B 2,9-4,2 / 2,8-3,5 (avant : B +30-40 %) ; rencontre par
  tête des aurochs **−10 à −22 %** (avant −27 à −39 %). **Prédiction réfutée** (±15 % : 42 et 1337 t1 seulement). Par
  groupe, à découvert dense (classe 7), le compte reste à −23 à −33 % pour l'aurochs, −17 à −26 % pour le cerf : l'écart
  du découvert prévu à la conception (−27 %), que la taille des groupes masquait en partie.
- **Prédateurs** 110-433 (fin 122-378). **Effet sur les cerfs** : −87 à −97 % sur 6/8 (fin −89 à −100 %) ; 7 t1 −58 %
  (fin −99 %), 2024 t1 −60 % (fin −34 %).
- **Effet sur les aurochs : signe contraire sur 7, 1337 et 2024** (fin −4 à −82 %, voie B +6 à +18 %), le même sur 42.
  **Sur 1337, la base sans prédateurs est juste** (fin 41 192-42 721 cerfs / 17 087-17 390 aurochs, voie B 41 265 /
  16 076) : l'écart n'y vient pas du partage de l'herbe. Les meutes du compte ne font pas baisser les aurochs.
- **Coût** : 38-49 min pour 60 ans à 4 de front.

### Débat (2026-12-10, contre-lecture, premier tour)

1. *Les seeds qui échouent sont les seeds à lions* (42 seule à loups). — **Retenu, lu** : prises d'aurochs par aurochs-an,
   ans 46-60, fin / voie B (`d529f91`) : 42 (loups) 0,058-0,063 / 0,055-0,059 (−6 %) ; 7, 2024, 1337 t1 (lions)
   0,046-0,059 / 0,029-0,040 (**−25 à −40 %**) ; 1337 t0 (fin bistable) 0,147 / 0,040. Par prédateur-an, 3,3-4,6 contre
   3,7-5,0. **Le défaut est la prédation des lions sur les aurochs dans le compte**, pas les aurochs en général.
2. *La compétition, pas la prédation* (le compte mêle cerfs et aurochs dans l'herbe). — **Écarté par la lecture 1** :
   la prédation par tête manque de 25-40 % là où le signe échoue ; la compétition peut s'y ajouter, non mesurée.
3. *La peur coûte au fin, pas au compte* (une fuite prime sur la pâture, `update_herds`). — **Retenu en limite** : le
   compte ne fait pas payer la fuite ; non mesuré.
4. *Lisibilité du signe jugée sur le mauvais bruit.* — **Retenu, lu** : dispersion des jumelles fines **avec**
   prédateurs, aurochs : 42 2 %, 7 3 % (effet −4 à −7 % : illisible), 1337 bistable (3 217 contre 12 244, effet
   négatif des deux côtés), 2024 16 % (effet −19 à −32 %). Trois cas lisibles au plus, sous les 4 du pré-mortem :
   **le critère de signe est « non jugé »** ; le défaut du point 1 reste, mesuré par tête.
5. *Le bras sans prédateurs n'a pas été refait* (`spread_day` passe des groupes entiers, dont le nombre dépend de k et
   e). — **Retenu** : la base sans prédateurs avec k et e est une déduction ; à refaire si la voie B continue (< 1 h).
6. *k et e ajustent ; B0 est jugé dans l'échantillon ; 80 % dans ±15 % copie une référence qu'on sait fausse*
   (prédateurs 5-25 fois trop denses, cerfs éteints, lutte loup-lion non sourcée). — **Question à l'utilisateur** (le
   critère est sa décision, §50.3).
7-8. *Le chantier ne sert son but qu'en changeant de juge ; chaque réfutation a ajouté un mécanisme sans revenir sur le
   critère* (le motif de la règle 12). — **Question à l'utilisateur.** Pour tenir le 16, l'île (jusqu'à 24 h) part le 14.

**Décision de l'utilisateur (2026-12-10, CADRAGE §53)** : la voie B close sur un nouveau juge, sa dynamique (acquise à
`d529f91`) ; limites écrites (§53.2) ; bras sans prédateurs refait avec k et e ; puis l'île, lancée au plus tard le 14.

### L'île en voie B : conception (2026-12-10, écrite avant la run)

**Banc** `ile_voie_b [seed] [années] [out.csv]` : domaine fini de la scène de référence (200 km, `set_domain`), sans
humains ; tout le gibier dans les comptes, voie B complète (fuite, passage, k et e) ; pas d'immigration (§42.2).
**Meutes au jour 0** (§41.3) : une par 200 km² de terre en moyenne, réparties entre blocs de 7 × 7 mailles au prorata
des têtes du bloc (plus forts restes), sur la maille la plus riche du bloc ; espèce selon le biome (§41.2). Seed 42 :
40 000 km², 200 meutes (192 loups, 8 lions), 382 850 têtes au jour 0.
**Côte** (§53.3, `Sim::pack_coast_turn`, éteint par défaut) : un dispersant dont le cap mène en mer à moins d'un km
repart vers le centre du domaine, comme au bord de la boîte fermée. Test : une meute fille à 0,5 km de la côte est,
cap à l'est, repart vers l'ouest (témoin sans la règle : cap gardé). Un lac intérieur renvoie aussi vers le centre :
limite.
**Seuils** (§51.3) : prédateurs, cerfs et aurochs avec une pente sous 2 % par an aux ans 46-60 ; 60 ans en moins de 24 h
sur la Pi. **Prédictions** : **I1** coût, de la boîte (1 024 km², 38-49 min pour 60 ans) à l'île (×39 en surface) :
15-30 h sur la Pi, seule ; le seuil de 24 h est incertain ; **I2** prédateurs et aurochs sous 2 %/an ; **I3** cerfs :
incertain (bas et bruités dans la boîte avec prédateurs). Un an d'essai sur la VM d'abord (coût, mémoire).
**Bras sans prédateurs refait avec k et e** (Pi, `d529f91`, `out/b0c/vb0_*`, ans 46-60, débat point 5) : cerfs −1,9 à
+0,4 %, aurochs +0,4 à +2,1 % contre le bras sans k et e ; dans le bruit. La base des effets de B0 avec k et e tient.
**Essai d'un an** (VM, seule, `a3ba9f1`, `out/ile/essai_42.*`) : **210 s** pour l'an 1, pic de mémoire 27 Mo ; 200 →
199 meutes, prédateurs 1 021 → 1 590 ; cerfs 342 953 → 297 171, aurochs 35 250 → 33 186 ; 8 891 → 9 319 mailles
occupées. **I1 réfutée par le bas** : 60 ans prendraient environ 3,5 h à ce coût, pas 15-30 h ; la boîte coûtait plus
par km² (son centre de recensement, ses quatre bras de front). À relire si les prédateurs croissent.
**Banc lancé** (Pi, 2026-12-10, `out/q_ile.sh`, `e552633`, derrière le bras sans prédateurs `b0c`) : l'île, 60 ans,
seeds 42, 7, 1337, 2024 de front.

### L'île en voie B : mesurée (Pi, code `a3ba9f1`, lancé à `e552633`, `out/ile/`, 2026-12-11)

Quatre runs de front, 60 ans ; pentes des moyennes annuelles (log) aux ans 46-60, `out/ile/pentes.py`.

| seed | meutes posées (loups/lions) | prédateurs | loups | lions | cerfs | aurochs | durée |
|---|---|---|---|---|---|---|---|
| 42 | 192/8 | **+4,5 %/an** (4 428 → 9 564) | −3,4 % | +4,8 % | **−4,0 %** | +0,2 % | 5,1 h |
| 7 | 126/74 | +0,3 % (8 943 → 10 323) | −5,3 % | +0,4 % | **0** dès l'an 1 ; gazelles 293 k → 26 | −0,2 % | 9,1 h |
| 1337 | 186/14 | **−5,8 %/an** (7 011 → 2 947) | −5,2 % | −5,9 % | **−8,7 %** | +0,3 % | 3,4 h |
| 2024 | 156/44 | **−2,8 %/an** (10 023 → 7 831) | −3,0 % | −2,8 % | **−28 %** (377 k → 3 k) | −0,2 % | 8,7 h |

**Verdict contre les seuils (§51.3)** : **coût tenu** (3,4-9,1 h pour 60 ans, quatre runs de front ; le coût suit le
nombre de meutes, ~100 s/an à 200 meutes, ~650 s/an à 1 700 ; pic 36 Mo) ; **aurochs tenus** 4/4 (sous 0,3 %/an) ;
**prédateurs** tenus sur 1 seed sur 4 : **I2 réfutée** ; **cerfs** en baisse sur 4/4, éteints ou presque sur 7 et
2024 (I3 « incertain » : tranchée vers le bas). **Le critère de fin n'est pas atteint.**
**Fait nouveau, que la boîte ne pouvait pas montrer** (une espèce de prédateur par seed) : **les lions remplacent les
loups sur les 4 seeds**, de 4-37 % des prédateurs posés à 93-99 % à l'an 60 ; les loups baissent de 3 à 5 % par an
aux ans 46-60 partout. Densité finale : jusqu'à 10 400 lions sur 40 000 km² (0,26/km²), loups 0,002-0,02/km².
**Explication candidate, non mesurée** : le loup du modèle ne retient que le cerf (LOU (a) : il ne touche pas le nombre
des aurochs) ; le lion prend l'aurochs, qui tient au plafond de sa nourriture et ne bouge pas, et le cerf en plus. Après
la chute des cerfs (an 10-20 sur 42, 1337, 2024), le loup n'a plus rien ; le lion vit de l'aurochs, garde le cerf
bas et le fait disparaître (compétition apparente). Ce serait une limite du modèle fin (le loup réel prend le bison),
pas de la voie B. Ce qui la réfuterait : les prises des lions aux ans 46-60 surtout en cerfs, ou des loups qui
déclinent aussi là où il n'y a pas de lions. L'île n'a pas d'instrument `#f` : à mesurer si on poursuit.
**Ce que j'ai pu manquer** : le modèle fin n'a jamais tourné avec les deux espèces sur le même domaine ; rien ne dit
qu'il ferait autrement. Le lion des pays tempérés (lion des cavernes) est une question de vision, pas de calibrage.
**Correction (2026-12-11, contre-lecture)** : la phrase précédente est fausse ; les runs (c) (`96c0fa3`, « R2 sans objet »)
montrent déjà les lions éliminer les loups dans la boîte fine (3 seeds sur 4). Et le lion du modèle n'a pas de régime
propre (même réussite d'attaque, mêmes constantes, même lutte que le loup) : voir `coexistence-predateurs.md`.

### T0 refigé à la clôture (Pi, `b8b5d53`, 2026-12-11)

Rejeu de T0 au commit de clôture (`out/j0/v_b8b5d53/`) : contre l'ancien T0 (`e58d29c`), 9/9 diffèrent dès le jour 1,
attendu (le modèle fin corrigé par LOU (c)) ; contre `a94a807`, seule l'empreinte `domaine` diffère, sur 9/9 (la
taille des groupes du compte, k et e, `d529f91`) : humains, faune, société, terre, effectifs et chunks identiques au bit
près ; le retrait des témoins de banc (`9981bd1`) ne change rien de simulé. **T0 refigé à `b8b5d53`** ; précédent :
`out/j0/t0_avant_lou/`.

