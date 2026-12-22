# J2-d — la simulation sur le globe (étape de J2)

Ouverte le 2026-12-21 sur la décision de l'utilisateur (`docs/CADRAGE.md` §58.1) : J2-d tout de suite, **en commençant
par mesurer le coût** de la nature du globe (critère 1 de J2, réveil d'une maille compris), puis la déclinaison vraie et
les 365 jours. Plan du jalon : `J2.md` (étape J2-d). Type B (règle 11) : le mécanisme manque par construction (la
simulation ne sait vivre que sur le plan) ; le critère 1 est le seul critère de J2 qui peut faire échouer le jalon.

## Cap

Bloc lu par le garde-fou (`.claude/garde/garde.py`). Seul l'utilisateur accorde une dérogation.
- **Statut** : suspendu (2026-12-22, décision de l'utilisateur : la coexistence des prédateurs d'abord, CADRAGE §59)
- **Sert** : J2, critère 1 (le coût : une année de jeu sur le globe entier, nature en voie B, sans humains, au plus
  432 s sur la Pi ; plancher 1 080 s ; CADRAGE §57.4) et le réveil d'une maille (PLAN §10) ; ensuite, le monde qui
  tourne sur le globe (critère 2 côté simulation, critère 4).
- **Ouvert le** : 2026-12-21
- **Échéance** : 2026-12-24 (J2-d1, le coût mesuré ; l'échéance de la suite se fixe à sa clôture)
- **Critère de fin** : (J2-d1) (1) la nature en voie B tourne une année sur les six faces du globe (`Sim` sur
  `WorldGen::globe`, domaine = le globe), sans humains, plan au bit près (T0 9/9) ; (2) le coût d'une année mesuré sur
  la Pi, seule, 4 seeds, aux deux densités de meutes (ci-dessous), régime affiché, avec le surcoût de la géométrie de
  la sphère borné par le compte des appels ; (3) le réveil d'une maille mesuré à part (Pi, plan et globe) ; (4) le
  verdict contre les seuils écrits ci-dessous, et la question à l'utilisateur s'il tombe hors de l'objectif.
- **Chaîne** : J2 → J2-d → J2-d1
- **Profondeur** : 2
- **Profondeur autorisée** : 2
- **Dernier point de cap** : 13bcdce1 (2026-12-21, réponse de l'utilisateur au point de cap)
- **Dérogations** : 2026-12-21, l'utilisateur, au point de cap (trois prédictions de coût réfutées : P1 pour c, P4, P5) :
  « Réduire le coût d'abord » → J2-d continue par **J2-d2** (`J2-d2.md` : trois corrections qui ne changent rien au monde
  simulé) ; la sphère branchée, la déclinaison et les 365 jours attendent.

## Lecture : le code contre la référence (2026-12-21, `bcf0ad98`)

- **La géométrie est prête, rien n'est branché.** `cairn_core::globe` (J2-a1) adresse le globe par un **atlas à
  bandes espacées** : une position reste `(f64, f64)` en tuiles, la face `f` occupe `x ∈ [f·2n, f·2n + n)`, une bande
  vide sépare deux faces. Aucun type de la simulation ne change. `cairn_core::geo` reste plan ; `Globe::delta` coûte
  ≈ 300 ns contre 4 ns (VM), d'où la décision de J2-a1 : **compter les appels par jour simulé avant de brancher**.
- **Le climat lit déjà sa tuile** (J2-c3, `Climate::local`) ; sur le globe, il calcule `lat_lon` à chaque appel.
- **La simulation ne se construit que sur le plan** : `Sim::new` → `World::with_config` → `WorldGen::with_config`
  (plan). `WorldGen::globe` existe et n'a aucun appelant dans `sim`.
- **Le domaine du champ est un carré** (`Sim::set_domain_sized`, `field::Domain::around`), hors duquel la mer
  (AGR-1c). Le globe veut six carrés de 240 × 240 mailles de 2 km (une face = 480 km), la bande vide étant la mer.
- **La voie B est au complet dans `ile_voie_b`** (LOU, §53-54) : tout le gibier en comptes rejoués chaque jour
  (`fauna_counts_replay`), meutes chassant dans les comptes (fuite, passage entre comptes, k et e), côte qui renvoie
  les dispersants. C'est la nature « sans humains » du critère 1.
- **Le témoin du coût, relu dans `out/ile/*.log`** (Pi, 4 runs de front, `a3ba9f1`) : an 1, 90-128 s pour 190-199
  meutes et 4 561-10 000 mailles occupées ; seed 7, ans 41-51, 1 719-1 721 meutes : 650 s/an. D'où, à la louche,
  **≈ 0,36 s par meute et par an** et **≈ 4 ms par maille et par an** pour le reste. Résumé de LOU : l'île (200 × 200 km, 10 000 mailles, 200 meutes posées) coûte **210 s l'an 1 sur la
  VM seule** (`a3ba9f1`) ; sur la Pi, quatre runs de front, **≈ 100 s/an à 200 meutes, ≈ 650 s/an à 1 700** : **le
  coût suit le nombre de meutes**, et les meutes ont crû jusqu'à ×8 en 60 ans sur certaines seeds. Pic 27-36 Mo.
- **Ce que ça dit avant toute mesure** : extrapoler l'île au globe serait un calcul (règle 1) ; il dit seulement que
  l'objectif (432 s) n'est pas acquis et que **la densité de meutes est le régime qui compte** (règle 2) : une année
  depuis la pose du jour 0 mesure le bas de la fourchette, pas l'équilibre.

## Ce que fait J2-d1 (le coût) — version 2, après le pré-mortem (2026-12-21, avant tout code)

1. **Montage** (code, un commit par chose ; le plan au bit près, T0 9/9) :
   - `Sim::with_worldgen` / `World::with_worldgen` : la simulation sur `WorldGen::globe` ; `Sim::new` inchangé.
   - **Le domaine du globe** : les mailles des six faces (mer comprise, comme sur le plan : `create` ne saute pas
     les mailles de mer, elles ont un compte vide) ; la bande vide entre les faces est la mer du générateur. Test :
     toute maille d'une face est dans le domaine, aucune de la bande vide.
   - **La géométrie reste plane dans l'atlas** : un bord de face est une côte (`pack_coast_turn` vers le centre de
     sa face) ; le gibier que `spread_day` pousse vers la bande vide est perdu. Effet sur les effectifs près des
     coutures (≈ 16 % du globe à moins de 16 km), pas seulement sur l'arithmétique : limite écrite.
   - **Instruments à la source** (feature `cout-stats`, sans effet hors feature ; commit d'observation seule) :
     minuteurs par poste et par jour (rejeu des mailles de terre, rejeu des mailles de mer, meutes, diffusion du
     gibier, reste du pas), appels de `geo` par fonction, appels de `Climate::local`. Le surcoût de la sphère :
     appels × (coût sphère − coût plan), fonction par fonction, mesurés sur la Pi par `globe_cout`.
   - **Le réveil séparé de l'immigration** : un drapeau qui fait tourner la passe de réveil et d'endormissement
     (`field_pass`) sans l'immigration des prédateurs (aujourd'hui liés, `champ.rs` l. 70 et 89-136) ; défaut
     inchangé. Minuteurs : le réveil ponctuel d'une maille, la génération des chunks, le jour d'une maille éveillée.
   - Le banc `globe_voie_b [seed] [années] [km² par meute, 0 = sans meutes] [out.csv]` : la copie de `ile_voie_b`
     sur le globe ; une ligne par jour (postes, meutes, prédateurs, têtes par espèce, appels) ; en tête : terre et
     mer en mailles, construction (générateur, mailles) à part, pic de mémoire.
   - **Déterminisme sur le globe** : deux runs de 10 jours, même empreinte de chaque ligne.
2. **Le témoin de l'an 2** (pré-mortem, point 2) : l'île seule sur la Pi, 3 ans, une colonne de temps par jour,
   température et bridage de la Pi relevés (`vcgencmd measure_temp`, `get_throttled`) : l'an 2 qui coûte 1,7 à 2 fois
   l'an 1 dans les runs de LOU vient-il du modèle ou des quatre runs de front ?
3. **Les seeds** : la part de terres de 100 seeds sur la tête de `main` (`globe_formes`) ; on garde 42 et 1337
   (continuité avec l'île) et les seeds de la **médiane** et du **maximum** de la part de terres.
4. **Mesure du coût** (Pi, seule, `nice`, 2 ans depuis le jour 135, jugé sur l'an 2) :
   - **sans meutes**, 4 seeds : le plancher, qui ne dépend pas du modèle de prédateurs ;
   - **avec meutes** posées selon les proies, une par 200 km² de terre, 4 seeds ;
   - **trois densités** (une meute par 200, 100 et 50 km²), une seed, les 30 premiers jours : le coût par meute et
     par jour, et sa linéarité.
   Le verdict est une **fonction mesurée** : a × mailles de terre + b × mailles de mer + c × meutes ; l'effectif de
   meutes de l'équilibre vient d'un modèle de prédateurs qui dérive (§54) : il se lit sur la fonction, il ne fait
   pas le verdict.
5. **Le réveil d'une maille** : une bande posée en N points de terre, drapeau de réveil allumé, sans immigration ;
   les trois minuteurs ; sur le plan (témoin) et sur le globe, Pi.

## Prédictions (version 2, écrites avant toute mesure, 2026-12-21)

Régime : Pi, une run seule, ans 1 et 2 depuis le jour 135, sans humains, géométrie plane dans l'atlas. Témoin : les
logs de l'île (Pi, quatre runs de front, `a3ba9f1`). Version 1 (dans l'historique git) tirée de l'an 1 : remplacée.
- **P1 (les termes)** : **a = 1 à 10 ms par maille de terre et par an** (île : 1,3 ms sur la seed 7, 9-10 ms sur la
  1337 aux ans 20-30, pré-mortem) ; **b = 0,2 à 2 ms par maille de mer** (`grow_day` sur un compte vide) ; **c = 0,2 à
  0,8 s par meute et par an** (île : 0,36-0,40). Fausse hors de ces bornes.
- **P2 (le plancher, sans meutes)**, ramené à 350 000 km² de terre (87 500 mailles) et 260 000 mailles de mer :
  **150 à 1 400 s** ; prédiction large, faute d'un témoin sans meutes.
- **P3 (avec meutes, an 2)**, au même rapport : **600 à 1 800 s** ; **l'objectif de 432 s serait manqué**, le
  plancher incertain.
- **P4 (linéarité)** : le coût par meute et par jour varie de **moins de 30 %** entre 1 meute par 200 et par 50 km².
- **P5 (le globe en propre)** : les appels de `geo`, branchés sur la sphère, coûteraient **5 à 30 %** du jour
  (fausse au-delà de 50 %) ; `Climate::local` sur le globe, **5 à 40 %** du jour.
- **P6 (construction)** : générateur et mailles en **moins de 10 min** sur la Pi ; mémoire **250 à 800 Mo** (mailles
  de mer comprises) ; fausse au-delà de 1,2 Go.
- **P7 (l'an 2 de l'île)** : seule sur la Pi, l'an 2 coûte **1,5 à 2 fois** l'an 1 (le modèle : la dispersion des
  jeunes commence en an 2) ; fausse sous 1,2 (c'étaient les quatre runs de front ou la chaleur).
- **P8 (réveil)** : réveil ponctuel **1 à 50 ms par maille** hors chunks ; avec les chunks, **10 à 500 ms** ; le globe
  au plus 3 fois le plan. Prédiction faible : jamais chronométré.

## Seuils de décision (version 2, écrits avant)

- **Coût de l'année** (an 2 ; la plus chère des 4 seeds, et ramené à 350 000 km² de terre) :
  - **le plancher sans meutes au-dessus de 432 s** : objectif manqué quoi que fassent les prédateurs ; profil par
    poste (déjà dans le banc), question à l'utilisateur.
  - **avec meutes ≤ 432 s** : critère 1 tenu ; J2-d continue (le monde de développement tranché, `geo` sur la
    sphère, puis déclinaison et 365 jours).
  - **432-1 080 s** : plancher tenu, objectif manqué ; question à l'utilisateur, chiffrée par le profil : accepter le
    plancher ou ouvrir un chantier de coût (tabuler par maille ce qui ne dépend que de la maille : latitude, cycle
    de saison, habitat).
  - **> 1 080 s** : point de cap (J2 peut échouer).
  - **Exclus du chiffre, écrit dans le verdict** : la neige et la pluie du jour (`snow_season` coûte ≈ 0,5 ms par
    appel : lu par maille et par jour, ≈ 16 000 s par an, calcul) ; elles devront venir d'une table par maille.
- **Réveil** : J3 vise 150 à 500 personnes (PLAN §7), soit 6 à 20 bandes de 25 ; une bande réveille ≈ 70 mailles à
  l'arrivée et ≈ 10 par 2 km parcourus. Avec 20 bandes, 10 réveils par bande et par jour, et 10 % du budget d'un
  jour simulé à 50 ans par jour réel (4,7 s) : **≤ 2,4 ms par réveil**. Le jour d'une maille éveillée se rapporte au
  budget des humains (3,5 s par jour) : 20 × 70 = 1 400 mailles éveillées ; **≤ 1 ms par maille éveillée et par
  jour** en laisse 60 % aux humains. Choix de Claude, non sourcés ; au-delà, chantier de coût du réveil.

## Choix de Claude (à renverser par l'utilisateur)

- **Géométrie plane dans l'atlas pour la mesure** (le surcoût de la sphère borné par le compte des appels) plutôt que
  brancher `geo` sur la sphère d'abord : le critère 1 est le seul qui peut faire échouer J2 ; brancher la sphère
  touche presque tous les modules et ne se ferait pas pour rien si le coût échoue.
- **4 seeds jugées une à une** (la plus chère décide), dont la seed du maximum de la part de terres sur 100, et le
  coût ramené à 350 000 km² de terre affiché à côté.
- **Le monde de développement** (plan ou petit globe, CADRAGE §57.2) n'entre pas dans J2-d1, qui mesure le globe
  entier ; il se tranche avant de brancher `geo` sur la sphère. Le plan reste le témoin (T0) jusque-là.

## Débat (2026-12-21, pré-mortem de J2-d1)

Contradicteur, sur la version 1 du plan, le code et les logs de l'île. Réponses ici ; le plan ci-dessus est la
version 2.
1. **La mer n'a jamais été mesurée** (l'île n'en a pas ; `create` et `replay` la traitent comme la terre). →
   **Retenu** : minuteurs terre et mer séparés, terme b.
2. **L'an 1 est le moins cher** (l'an 2 coûte 1,7-2 fois l'an 1 sur 3 seeds, à meutes presque égales). → **Retenu** :
   2 ans, jugé sur l'an 2 ; le témoin de l'île seule (P7) ; rapport VM/Pi corrigé (2,1, pas 2,4).
3. **La densité haute posée n'est pas un régime** (famine), le modèle à deux termes n'est pas identifié (4 ms sort
   de l'an 1). → **Retenu** : run sans meutes (le plancher), trois densités sur 30 jours, verdict en fonction.
4. **La sonde du réveil ne réveillerait rien** (`field_pass` ne tourne qu'avec l'immigration ; la différence de deux
   jours se noie dans le bruit). → **Retenu** : drapeau séparé, minuteurs à la source.
5. **Le seuil par bande cache le multiplicateur.** → **Retenu** : seuils par réveil et par maille éveillée, avec le
   nombre de bandes de J3 écrit avant.
6. **Le climat et les entrées à venir ne sont pas comptés** (`Climate::local` au moins 3 fois par maille et par
   jour ; `snow_season`). → **Retenu** : compteur du climat ; neige et pluie exclues, écrites dans le verdict.
7. **Les 4 seeds peuvent rater le pire globe.** → **Retenu** : la seed du maximum de la part de terres sur 100.
8. **Ce que la géométrie plane ne voit pas** (les effectifs près des coutures ; le monde de développement ; le
   déterminisme sur le globe). → **Retenu** en limite écrite, en choix de Claude, et en test de déterminisme.
**Ce chantier sert-il le but ?** Oui, si le plancher se mesure d'abord (point 3) : c'est le premier chiffre attendu.

## Mesures

### P7, l'an 2 de l'île seule (Pi, binaire de LOU `e552633`, `~/cairn/out/j2d/an2/`, 2026-12-21)

Une run à la fois, 3 ans depuis le jour 135, température relevée toutes les 30 s.

| seed | an 1 | an 2 | an 3 | an 2 / an 1 | meutes ans 1 → 3 |
|---|---|---|---|---|---|
| 1337 | 89 s | 168 s | 150 s | 1,89 | 190 → 245 |
| 42 | 100 s | 203 s | 233 s | 2,03 | 199 → 395 |

Pi au plus à 49,4 °C, jamais bridée (`get_throttled` 0x0 sur tout le relevé). Les mêmes temps qu'à quatre de front
(1337 : 90 puis 169 s). **P7 tient** (1,5-2 ; seed 42 au bord haut) : l'an 2 qui coûte le double vient du modèle,
pas de la machine ; sur 1337, les meutes ne gagnent que 24 %, le coût ne suit donc pas seulement les meutes. Le profil
par poste du globe dira lequel.

### L'essai sur la VM (seed 42, 3 jours, `531846f6`, `out/j2d/essai_42.*`)

Construction : générateur 3,3 s, 345 600 mailles 462 s ; le **premier jour vieillit les mailles du jour 0 au jour 135**
(275 s) et se compte avec la construction ; ensuite 2,8-2,9 s par jour (mailles à gibier 1,5, sans gibier 0,5, meutes
0,6, reste du champ 0,3) ; ≈ 982 000 appels de `Climate::local` par jour ; pic 400 Mo. Une fumée, pas une mesure.

### Le banc du coût

**Banc lancé** (Pi, 2026-12-21, `~/cairn/out/j2d/q2.sh`, binaires figés à `531846f6`, une run à la fois, seulement si T0
est 9/9). Part de terres de 99 seeds (`globe_formes terres 1..100`, `out/j2d/terres_100.txt`) : 17 à 42,5 %, médiane 31,4 %.
Seeds : **54** (médiane), **82** (maximum, 42,5 %), **42** (41,2 %), **1337** (continuité, hors du tirage).
- sans meutes et avec une meute par 200 km², 731 jours chacune : le jour 0 est la construction, l'an 1 les jours 1 à
  365, l'an 2 les jours 366 à 730 ;
- seed 54 : 100 et 50 km² par meute sur 30 jours (la linéarité) ; 10 jours rejoués (le déterminisme, contre le début de
  la run longue) ; 30 jours avec le compte de la géométrie (temps non lus : le compteur les gonfle).

**L'aire des mailles, à corriger avant la lecture** : une maille de grille ne fait pas 4 km² sur la sphère mais 3,4 en
moyenne (2,8 à 4,0 ; 1 173 590 km² pour 345 600 mailles). 350 000 km² de terre font donc **≈ 103 000 mailles de terre**
et 242 500 de mer, pas 87 500 et 260 000 comme dans les prédictions ; la simulation, elle, compte encore 4 km² par
maille (l'aire vraie est un travail de J2-d). Le coût ramené se lira sur 103 000 mailles.

### Le coût : mesuré (Pi, `531846f6`, `out/j2d/cout/`, lu par `scripts/j2d/cout.py`)

**T0 9/9 au bit près** à `531846f6` (`~/cairn/out/j0/v_531846f6/`) : le montage n'a pas touché au plan.
Une année = 365 jours de calcul (le calendrier du code en a encore 360) ; le jour 0 est à part.

**Le plancher, sans meutes, seed 54** (31,4 % de terres, 105 936 mailles à gibier, 239 664 vides) :

| an | total | mailles à gibier | mailles vides | reste (diffusion…) | ms par maille à gibier et par an |
|---|---|---|---|---|---|
| 1 | 444 s | 299 s | 111 s | 35 s | 2,7 |
| 2 | 531 s | 383 s | 111 s | 37 s | 3,5 |

Construction 223 s, pic 214 Mo, Pi à 48 °C. **Le seuil écrit est franchi : le plancher dépasse 432 s dès la seed
médiane**, l'objectif de 50 ans par jour est manqué quoi que fassent les prédateurs ; le plancher de 1 080 s se juge avec
les meutes. a = 2,7-3,5 ms et b = 0,46 ms : P1 tenue pour ces deux termes.

**Avec meutes** (une par 200 km² au départ), seed 54 :

| an | total | mailles à gibier | mailles vides | meutes | reste | meutes (moyenne) | ms par meute et par an |
|---|---|---|---|---|---|---|---|
| 1 | 526 s | 298 s | 111 s | 80 s | 36 s | 2 111 | 38 |
| 2 | **731 s** | 380 s | 111 s | 199 s | 40 s | 3 820 | 52 |

Une meute coûte 38 à 52 ms par an, **dix fois moins que sur l'île (0,36 s)** : **P1 réfutée pour c**, par le bas ;
explication candidate, non mesurée : l'humidité du plan se calcule en remontant le vent, celle du globe se lit sur une
grille. Le nombre de meutes se lit à phase égale (plus bas).

**Dans le rejeu** (VM, seed 54 sans meutes, 20 jours, `05b8e600`, `out/j2d/parts_54.log`) : pousse du fourrage
740 ms par jour, dont **≈ 570 dans les mailles sans gibier** (surtout la mer, où rien ne pousse) ; saison et lumière 70 ;
les vingt-quatre heures des bêtes 752. Deux leviers sans changer le monde, à chiffrer s'ils sont retenus : ne plus
rejouer les mailles où rien ne pousse (≈ 111 s par an sur la Pi) ; rejouer les mailles en parallèle (chacune ne lit
qu'elle-même ; la Pi a 4 cœurs, le banc en utilise un).

**Les quatre seeds** (Pi, une run à la fois, 51,6 °C au plus, jamais bridée ; secondes par an) :

| seed | mailles à gibier | sans meutes, an 1 → an 2 | avec meutes, an 1 → an 2 | meutes, jour 360 → jour 720 |
|---|---|---|---|---|
| 1337 | 78 444 | 379 → 443 | 432 → 567 | 3 463 → 4 354 (+26 %) |
| 54 (médiane) | 105 936 | 444 → 531 | 526 → 731 | 4 893 → 5 970 (+22 %) |
| 42 | 138 877 | 548 → 651 | 668 → 915 | 5 689 → 6 784 (+19 %) |
| 82 (maximum) | 143 181 | 563 → 684 | 689 → **958** | 5 642 → 6 923 (+23 %) |

- **Objectif de 432 s manqué sur les quatre seeds, même sans un seul prédateur** (443 à 684 s). **Plancher de 1 080 s
  tenu sur les quatre l'an 2 (567 à 958 s), géométrie de la sphère exclue** ; branchée telle quelle, elle ajouterait
  ≈ 2 800 s par an (plus bas).
- **Les meutes montent encore, de 19 à 26 % par an à phase égale.** Leur nombre est une dent de scie : il double en une nuit
  une fois par an (seed 82 : 2 733 au jour 355, 5 642 au jour 360), puis redescend. L'an 3 n'est pas mesuré.
- Ramené à 350 000 km² de terre (≈ 103 000 mailles, 242 500 de mer) : la seed 54 y est à 3 % près. **P2 tenue** (531 s),
  **P3 tenue** (731 s). **P6 tenue** : construction 219 à 225 s, pic 163 à 378 Mo.
- a = 2,7-3,7 ms par maille et par an (elle monte avec l'an, pas avec la seed) ; b = 0,46 ms.
- **Déterminisme** : dix jours rejoués (seed 54), effectifs identiques au début de la run longue.

**Le coût des meutes n'est pas linéaire** (seed 54, 30 premiers jours) :

| meutes | ms par jour | ms par meute et par jour |
|---|---|---|
| 2 119 | 198 | 0,093 |
| 4 236 | 550 | 0,130 |
| 8 440 | 1 716 | 0,203 |

**P4 réfutée** : ×2,2 entre 200 et 50 km² par meute, contre 30 % au plus. Les trois points tiennent sur
`0,057 N + 1,74·10⁻⁵ N²` ms par jour (calé sur deux, le troisième prédit 0,130, mesuré 0,130). **La cause est lue dans le
code et confirmée par un compteur indépendant** : la lutte entre meutes (LOU (c5), `update_packs`, « La lutte ») compare
toutes les paires de meutes à chaque heure, soit 12 N² par jour ; le compteur de `geo` relève 53,86 millions de
`distance2` par jour pour 2 119 meutes, 11,99 N². C'est **une cause parmi trois** de la hausse de l'an 1 à l'an 2 (seed 54, +205 s : meutes +119, dont ≈ 67 par les paires, gibier +82) ; la loi, calée sur 30 jours, sous-estime ensuite (960 ms prédits au jour 720, 1 237 mesurés).
Invisible sur l'île (200 meutes), ce terme vaut (calcul sur la
loi ci-dessus) ≈ 95 s des 199 s de meutes de la seed 54 l'an 2, ≈ 141 des 275 de la 82, et 635 s par an à 10 000 meutes.

**La géométrie de la sphère** (seed 54, 30 jours, appels par jour ; ns par appel mesurés sur la Pi par `globe_cout`,
`0a01fb57`) : `distance2` 53,86 M × ≈ 143 ns de surcoût = **≈ 7,7 s par jour, quatre fois le jour entier (1,9 s)** ;
`offset_tile` 524 000 (≈ 0,15 s au tarif d'`advance`, 8 % du jour) ; `delta`, `distance`, `offset` : moins de 10 ms
ensemble. **P5 réfutée** (5 à 30 % prédits) à cause des seules paires de meutes ; sans elles, ≈ 8 %, dans la
fourchette. Conséquence : **la lutte se cherche par cases avant de brancher la sphère**, sinon le coût de la sphère écrase le reste.

### Le réveil : l'essai sur le plan (VM, seed 42, 3 sites, 2 jours, `out/j2d/reveil_essai.*`)

90 à 103 mailles réveillées à l'arrivée d'une bande immobile, puis 29 à 64 de plus le lendemain (un égaré réveille sa
maille, `field_pass`). Par maille : le compte 0,03 ms, **la pose 16,5 ms** ; ensuite **≈ 27 à 60 ms par maille éveillée
et par jour** dans le pas des troupeaux (`4d.2 maj`). La nature éveillée de VOA (Pi, 13-14 µs/km²-h, posée depuis 10
jours) ferait ≈ 1,3 ms par maille et par jour sur la Pi, ≈ 3 ms ici : un facteur 10 à 20.
**Hypothèse, écrite avant la mesure sur la Pi** : c'est le premier contact avec le terrain (tuiles lues au générateur,
humidité aux coins des chunks, que le plan calcule en remontant le vent). Elle prédit (1) un coût par maille qui baisse
du jour 0 au jour 2 d'un même site ; (2) **un globe moins cher que le plan** par maille éveillée (son humidité se lit
sur une grille). Fausse si le globe coûte autant ou plus, ou si rien ne baisse avec les jours.
Banc derrière celui du coût : `~/cairn/out/j2d/q3.sh`, 20 sites, 3 jours, plan 42 et globe 54.

### Le réveil : mesuré (Pi, `0a01fb57`, 20 sites, 3 jours, `out/j2d/reveil/`, lu par `scripts/j2d/reveil.py`)

Une bande de 25 immobile, Pi à 47 °C, jamais bridée. Moyennes sur ≈ 3 250 réveils ; médianes des 20 sites pour le reste.

| | plan 42 (témoin) | globe 54 | seuil |
|---|---|---|---|
| un réveil (compte et pose), moyenne | 7,7 ms | **3,3 ms** (médiane 0,07 ; 12 sites-jours sur 58 au-dessus du seuil, jusqu'à 27) | 2,4 ms |
| le jour d'une maille éveillée, jours 0 → 1 → 2 | 32 → 14 → 9,9 ms | **2,7 → 2,5 → 2,5 ms** | 1 ms |
| mailles éveillées par bande, jours 0 → 1 → 2 | 100 → 138 → 160 | 98 → 130 → 166 | (70 supposées) |

- **Les deux seuils du réveil sont dépassés** sur le globe : 1,4 fois pour le réveil en moyenne, 2,5 fois pour le jour
  éveillé. De plus une bande immobile garde plus de mailles éveillées que supposé, et leur nombre croît encore au
  jour 2. Avec 20 bandes à 166 mailles (calcul) : ≈ 8 s par jour simulé, contre 3,5 s pour tout le poste des humains.
  Le seuil écrit renvoie à un chantier de coût du réveil : `REV` au registre, avant J3.
- **L'hypothèse du premier contact ne tient que sur le plan** (32 → 9,9 ms) ; le globe ne baisse pas (2,7 → 2,5), et la
  comparaison mêle seed et géométrie. Sur le globe, le coût suit les troupeaux : ≈ **0,19 ms par troupeau et par jour**.
- **Les humains eux-mêmes** : 25 personnes coûtent 256 ms par jour en médiane (131 à 363) ; vingt bandes feraient ≈ 5 s (calcul),
  déjà plus que les 3,5 s du poste. Versé à `REV`.
- Les réveils chers du globe viennent de 5 sites sur 20 (pose de 15 à 27 ms par maille) ; cause non cherchée.
- **P8 tenue** en moyenne (1 à 50 ms par réveil, globe sous 3 fois le plan). Le réveil chunks compris n'a pas de
  minuteur propre : cette moitié de P8 n'est pas jugée.

### Verdict de J2-d1 (2026-12-21)

Critère 1 : **plancher tenu l'an 2 sur quatre seeds (567 à 958 s) hors géométrie de la sphère, neige du jour et humains ;
objectif manqué partout**. Tenues : P2, P3, P6, P7,
P8 en moyenne. Réfutées : P1 pour c, P4, P5. Exclues du chiffre : la neige et la pluie du jour, la géométrie de la
sphère, les humains.

**Ce que j'ai pu manquer** : l'horizon (les meutes montent encore de 19 à 26 % par an, l'équilibre n'est pas mesuré) ;
le calendrier de 360 jours ; une seule seed pour la linéarité et le réveil du globe ; la VM, cible de déploiement, a deux
processeurs et n'est pas jugée par le critère.

## Journal

- 2026-12-21 : ouverture ; lecture ; montage, prédictions et seuils écrits avant le code ; pré-mortem du
  contradicteur ; plan, prédictions et seuils en version 2 (8 points retenus), toujours avant le code.
- 2026-12-21 : deux alertes du garde-fou sans dépassement réel, levées sans question : le libellé « Critère de fin »
  mal écrit, puis 4 « réfutée » comptés dans les conditions des prédictions (aucune mesure faite) ; formulées « fausse si ».
- 2026-12-21 : **défaut trouvé en route** : `Globe::tile_area` rend des tuiles² (4 m²), `globe_formes` et `globe_taches`
  la lisent en m² : leurs aires en km² sont 4 fois trop petites (seed 42 : 41,2 % de terres = 483 500 km², les deux
  terres listées 120 700). Les parts de terres sont justes. Touche les seuils en km² de J2-b1 et J2-b2 : `AIR` au registre.
- 2026-12-21 : coût et réveil mesurés ; la file du réveil, écrite sans protéger ses variables, attendait un fichier
  impossible : réécrite et relancée. Alerte du garde-fou, réelle ; question posée ; réponse : réduire le coût d'abord.
- 2026-12-21 : contre-lecture de J2-d1 par le contradicteur (réponses dans `J2-d2.md`, « Débat ») : quatre points retenus,
  corrigés ci-dessus ; le « rythme des 30 derniers jours » (1 027 s/an, seed 82) était un artefact de la dent de scie, retiré.
