# FRD — le froid humain

Ouvert au registre le 2026-11-16 depuis ANO (`docs/domaines/monde/chantiers/ANO.md` §15-16).
Décision de l'utilisateur : ANO est garée (× 0 sur `main`) et ce chantier passe avant qu'elle se
rallume. Non commencé.

## Ce qu'on sait
- `agent.rs:354` : le froid s'accumule dès 0 °C ressenti, proportionnellement au déficit
  (saturation en 12 h à −20 °C), et se résorbe au-dessus ; à saturation, il mord la santé
  (`DAMAGE_HYPOTHERMIA`). Ressenti = air (`Climate::instant`) + 4 °C en forêt + 8 °C à l'abri
  (`SHELTER_BONUS_C`) + chaleur des huttes (`structures::hut_warmth`). Aucun vêtement ; le feu ?
  (à lire).
- Sous l'anomalie réelle du jour (ANO, `main` `23e1fb5`, acceptation 1 an), le ressenti minimal au
  foyer froid descend à −22/−30 °C (−11/−14 sans) : 0 survivant sur 60 sur 4 seeds, 196 morts de froid
  sur 237 ; aux deux bouts de la fourchette sourcée, même sens (3/4 et 4/4 éteintes).
- Le défaut est antérieur à ANO : le seuil et la vitesse ont été posés sous un climat sans extrêmes.

## À faire (méthode `chantier`, porte du type B)
Lecture du froid humain contre le réel : thermorégulation (production de chaleur, isolation du
vêtement en clo, température critique inférieure), ethnographie des peuples du froid (vêtement,
feu, abri, activité de nuit) ; sourceur ; deux bouts ; contre le statu quo.

## Décision de l'utilisateur (2026-11-17)
Option (c) : **FRD-a** corrige la physiologie du froid, sans vêtement ; le vêtement viendra comme
technologie émergente dans un chantier séparé (FRD-b). **Consigne** : aucune calibration pour
éviter des morts. Si un corps nu meurt de froid à −20 °C, c'est le réel ; on corrige le
mécanisme, pas le nombre de morts.

## Lecture du code (2026-11-17, `main` `fdf00d5`)
- **Ressenti** (`sim.rs:1428`) : air (`Climate::instant`) + 4 °C en forêt (`FOREST_BONUS_C`)
  + 8 °C si l'agent s'abrite (`SHELTER_BONUS_C`, activité `Sheltering`) + 6 °C près d'une hutte
  du clan (`HUT_WARMTH_C`, rayon 0,3 km). Le vent n'est pas pris en compte (VEN donne le vent du jour).
- **Accumulation** (`agent.rs:352`) : rien au-dessus de 0 °C ressenti (`COLD_THRESHOLD_C`) ;
  en dessous, `cold += déficit/240` par heure (saturation en 12 h à −20 °C, en 24 h à −10 °C).
  Récupération au-dessus de 0 °C : `−min((T−0)/15, 1)/6` par heure.
- **Dommage** : `cold ≥ 1` ⇒ −1/24 de santé par heure (mort en ~24 h de saturation).
- **Thermogenèse** (`energy.rs:112`) : coût en kcal seulement, sous 10 °C ressentis
  (+0,04 BMR/°C, plafond +2 BMR). **Elle ne réchauffe pas** : le coût est payé, mais
  l'accumulation du froid n'en dépend pas. L'activité non plus (marcher ou dormir accumulent pareil).
- **Le feu maîtrisé** (`fire_mastery`, `assets/techs.ron:36`) se découvre sous la pression du froid,
  mais **ne réchauffe personne** : aucun terme de foyer dans le ressenti. Le seul feu de `fire.rs`
  est l'incendie naturel.
- Comportement : la tâche `Shelter` (`sim.rs:2209`) dure jusqu'à `cold ≤ 0,05` ; le sommeil est
  interrompu à `cold > 0,95`.

## Écarts à vérifier contre le réel (en attente du sourceur)
1. Seuil 0 °C pour un corps **nu** : la référence attendue est bien plus haute (la neutralité
   thermique d'un humain nu est autour de 27-28 °C ; à vérifier). Si c'est le cas, le modèle
   est **trop clément** au-dessus de 0 °C et trop simple en dessous. Ce sens compte pour la consigne.
2. Bilan thermique sans production de chaleur : un humain qui marche produit 3 fois son
   métabolisme de base et compense une partie du froid, ce que le modèle ignore.
3. Le feu, absent du bilan. C'est le mécanisme central des peuples quasi nus (Aborigènes,
   Yaghan). **Un changement à la fois** : un chantier distinct de la physiologie (FRD-feu).

## Le modèle contre le réel (2026-11-17, sources dans `../SOURCES.md` § Froid)
Survie d'un corps nu au repos, ressenti constant, santé pleine. Modèle : `240/déficit` h pour
saturer + 24 h de dommage. Réel : Tikuisis 1995.

| air | modèle | réel (Tikuisis) | rapport |
|---|---|---|---|
| 10 °C | ∞ | > 24 h | — |
| 0 °C | ∞ | 9,0 h | ∞ |
| −10 °C | 48 h | 4,1 h | ×12 |
| −20 °C | 36 h | 2,5 h | ×14 |
| −30 °C | 32 h | 1,8 h | ×18 |

**Conclusion de lecture.** La physiologie du modèle est **10 à 20 fois trop clémente** pour un
corps nu, et son seuil (0 °C) est 25 °C sous la neutralité réelle (~28 °C). Les morts de la scène
froide sous ANO ne viennent donc **pas** d'un froid trop sévère. Elles viennent de ce qui manque :
le feu qui chauffe et le vêtement. Les peuples presque nus (Pitjandjara, Alacaluf) ne tenaient
des nuits à 0-5 °C **qu'entre des feux**.

**Conséquence pour l'ordre.** Corriger seule la physiologie (FRD-a, choix (c)) rendrait aussi
mortelles les nuits tempérées (0-10 °C) : sans feu qui chauffe, la mesure n'aurait aucun sens.
Le mécanisme qui manque en amont, c'est la chaleur du feu. Question posée à l'utilisateur.

## Décisions de l'utilisateur (2026-11-17, suite)
- **Ordre validé** : FRD-feu (un clan qui connaît le feu chauffe son foyer), puis FRD-a (bilan
  de chaleur sourcé : production selon l'activité contre pertes), puis FRD-b (vêtement émergent).
- **Scène froide** : les humains arrivent **sans rien** (ni feu ni vêtement), et c'est la réalité
  du modèle. Un peuple nu ne peut sans doute pas apparaître dans une zone froide, et la simulation
  part de là quand même : si la scène froide s'éteint avant d'avoir découvert le feu, c'est un
  résultat assumé, pas un défaut à corriger. Ça rejoint la question du passé supposé (CHA-5 : les
  fondateurs ont déjà des savoir-faire à mi-plafond).
- Contre-lecture par le contradicteur demandée sur l'ensemble (lecture, ordre, décision).

## Débat (2026-11-17, contre-lecture avant code)
1. *La porte `INSIGHT_MAX_COLD = 0,4` (`tech.rs:361,562`) bloque la découverte du feu là où le
   froid presse le plus : une physiologie plus dure fermerait la porte, et l'extinction viendrait
   d'une porte cognitive non sourcée.* **Retenu.** Mesure d'abord : la date de découverte du feu
   par scène sur `main` (4 seeds), comparée au premier gel (arrivée au jour 135), et la part
   d'heures sous 0,4. Changer cette porte en facteur (règle 10), c'est un chantier séparé, à porter au registre.
2. *28 °C est le début de la thermogenèse, pas le début de la perte nette.* **Retenu, ma
   conclusion est corrigée.** Calcul de papier (entrées **à sourcer**) : isolation d'un corps nu
   vasoconstrit ≈ 0,2 m²·K/W (tissus ~0,09 + couche d'air calme ~0,11), donc bilan tenu tant que
   `37 − T ≤ 0,2 × M`. Au repos (M ≈ 58 W/m²), T ≈ 25 °C ; au plafond tenable (~2,5 × BMR,
   ≈ 115 W/m²), T ≈ 14 °C ; en marche (150-200 W/m²), T ≈ 0-7 °C (sans le vent de la marche).
   L'écart du modèle est donc **concentré au repos et la nuit entre 0 et ~14 °C** (le modèle n'y
   perd rien), et dans **l'ampleur** sous 0 °C. Le facteur « 10 à 20 » ne vaut qu'au repos et sous 0 °C.
3. *Tikuisis ne décrit pas le régime des agents (repos constant, non acclimatés, fin à 30 °C
   centraux, modèle spéculatif ; les agents marchent le jour).* **Retenu.** Le tableau reste un
   ordre de grandeur pour le repos. La validation de FRD-a rejouera un cycle de 24 h (activité réelle)
   en fonction pure.
4. *Les bonus +4, +8 et +6 °C ne sont pas sourcés ; dans un bilan, l'abri est une résistance au
   vent et au rayonnement, pas des degrés.* **Retenu.** Sans chiffre sur le gain d'un coupe-vent
   ou d'une hutte, la porte B.2 n'est pas franchie pour ce terme. Action : le sourceur, avant FRD-a.
5. *Le feu en « +X °C » sous une physiologie fausse ne se valide contre rien, et il chaufferait
   gratuitement (pas de bois à ramasser ni à recharger 3 à 10 fois par nuit).* **Retenu.**
   Nouvel ordre proposé : le bilan de chaleur en **fonction pure non branchée**, testée contre
   Tikuisis et les Pitjandjara, puis le feu comme **terme de ce bilan avec son coût en bois**, puis
   le branchement. Question posée à l'utilisateur.
6. *Une scène froide à zéro ne mesure plus rien pour les chantiers suivants ; arriver nu à −25 °C
   n'est pas un état physique.* **Décision de l'utilisateur maintenue** (il l'a prise en connaissant
   ce point). Proposition à lui soumettre : garder la scène par défaut sans rien, et ajouter
   **une variante de banc** où la bande froide arrive avec le feu (`scenario::grant_techs` existe déjà),
   seulement pour garder un signal pendant FRD-b.
7. *Voisins de `cold` : `disease::defense`, `lung_onset_risk`, la tâche Shelter (0,05), le
   sommeil (0,95), `ClanPressure.cold` (`pressure.rs:142`). Relever le seuil rendrait le feu
   trivial en tempéré, l'autre bout de la règle 10.* **Retenu.** Témoin à figer : pression de
   froid moyenne et date du feu, par scène, 4 seeds, avant et après.
8. *Les 196 « morts de froid » sous ANO sont peut-être des corps déjà usés (violence ×7 ; la cause
   retenue est la morsure la plus forte de l'heure).* **Retenu.** `out/pou1/acc_*.txt` ne donne pas
   l'usure par mort : il faut un instrument (cause × `worn` au décès), en commit d'observation seule.

## Décisions de l'utilisateur après le débat (2026-11-17)
- **Ordre révisé, validé** : FRD-0 (vérifications : date du feu, porte 0,4, causes × usure,
  témoin des voisins) → FRD-a (bilan de chaleur en fonction pure non branchée, testée contre
  Tikuisis et Pitjandjara ; isolation sourcée) → FRD-feu (terme du bilan, avec coût en bois) →
  branchement (une mesure par étape) → FRD-b (vêtement).
- **Variante de banc validée** : la scène froide par défaut arrive sans rien ; une variante de
  banc seulement donne le feu à la bande froide, pour garder un signal.
- L'utilisateur me laisse la main pour la nuit du 17 au 18.

## FRD-0 — vérifications (lancées sur la Pi le 2026-11-18 vers 0 h 25, heure de Paris ; binaire `34448a2`, exemple `froid`)
Instrument : `crates/sim/examples/froid.rs`, observation seule (aucun code de simulation touché).
Sorties brutes : `out/frd/` (Pi, puis rapatriées).

**Régimes**
- Q1 : ANO réelle (×1), scène froide, j135, 1 an, seeds 42, 7, 1337, 2024.
- Q2 : `main` (ANO ×0), tempéré et froid, j135, **5 ans**, 4 seeds.
- Q3 : comme Q1, mais la bande froide arrive **avec le feu** (la variante de banc).

**Prédictions (écrites avant)**
- P1 (Q1). Extinction 4/4, comme dans ANO §15 (même scène, même code). Parmi les morts de froid,
  ≥ 80 % ont l'usure de froid dominante et une faim < 0,8 l'heure d'avant : ce sont bien des morts
  de froid. *Réfuté si* > 30 % ont une plaie > 0,5 ou l'usure de faim dominante (le point 8 du
  débat aurait raison).
- P2 (Q2). En hiver dans la scène froide, la part d'heures-adultes sous la porte de l'idée
  (froid < 0,4) est faible. Je n'ai aucun chiffre pour ancrer la prévision, donc c'est un pari :
  < 30 %. **Seuil de décision** : si cette part est < 10 % en hiver alors que la pression de froid
  est > 0,3, la porte bloque l'idée du feu là où elle presse ; on ouvre alors « la porte de l'idée
  en facteur » avant le branchement de FRD-a.
- P3 (Q3). Le feu ne chauffe pas (lecture du code) : extinction 4/4, et le jour d'extinction est
  à ±10 % de Q1 sur chaque seed. *Réfuté si* une seed survit, ou si l'écart dépasse 10 %
  (le feu agirait alors par une autre voie, à trouver).

## FRD-a, première lecture : un modèle publié contre Tikuisis (2026-11-18, nuit ; prototype `out/frd/gagge_proto.py`)
J'ai porté en Python le modèle à deux compartiments de Gagge (Gagge, Fobelets & Berglund 1986,
ASHRAE 55, constantes de `pythermalcomfort/models/two_nodes_gagge.py`, voir SOURCES), pour un
corps nu, debout, air calme (v = 0,1 m/s) ou en marche (v = 1,2 m/s). Durées en heures jusqu'à
35 / 30 °C centraux (∞ : pas atteint en 24 / 48 h).
- **Gagge tel quel** (frisson `19,4·colds·c_cold`, sans plafond) : rien ne se refroidit, même au
  repos à −30 °C (frisson à 4 × le repos, indéfiniment). Il n'y a aucune fatigue du frisson ; le
  modèle n'est pas fait pour le grand froid.
- **Frisson plafonné à +1,5 × BMR** (total ≈ 2,5 × : le frisson tenu 150 min dans les sources) :

| air | sommeil 0,8 met | repos 1,0 met | marche 2,4 met | Tikuisis (repos, → 30 °C) | modèle actuel (mort) |
|---|---|---|---|---|---|
| 0 °C | 5,5 / ∞ | 12,3 / ∞ | ∞ / ∞ | 9,0 | ∞ |
| −10 °C | 2,8 / 6,2 | 3,5 / 8,3 | 6,7 / ∞ | 4,1 | 48 |
| −20 °C | 2,0 / 4,0 | 2,4 / 4,7 | 2,5 / 5,0 | 2,5 | 36 |
| −30 °C | 1,6 / 3,1 | 1,9 / 3,5 | 1,8 / 3,1 | 1,8 | 32 |

- **Frisson plafonné à +3,1 × BMR** (total ≈ 4 ×, près du pic de 4,9 ×) : au repos, rien
  n'atteint 30 °C au-dessus de −30 °C ; en dormant, −20 °C met 9 h pour atteindre 35 °C.

**Lecture.**
1. Avec le frisson **tenable**, Gagge rejoint Tikuisis à un facteur 2 près sous −10 °C. Deux
   modèles indépendants donnent alors quelques heures à −20 °C pour un corps nu, contre 36 h
   dans le modèle actuel.
2. Tout dépend du **frisson tenable sur une nuit**. Avec le pic, le modèle actuel est *dans* la
   fourchette ; avec la valeur tenue 150 min, il est 5 à 10 fois trop clément sous −10 °C. La
   porte B.3 (« contre le statu quo ») n'est donc pas encore tranchée. Sourceur relancé sur le
   frisson tenu 4-24 h et pendant le sommeil.
3. En marche (2,4 met), un corps nu tient jusqu'à environ −5 °C. Le modèle actuel l'ignore :
   l'activité ne réchauffe pas. C'est un écart sûr, dans le **même sens** aux deux bouts : la
   marche protège, le sommeil expose.
4. Le feu reste le mécanisme manquant à coup sûr. Quelle que soit la fourchette, une nuit nue
   à 0 °C n'est tenable qu'en frissonnant, et les Pitjandjara dorment entre des feux sans frissonner.

**Frisson tenu (sources du 2026-11-18).** Sur une nuit ou plus, le frisson tenu va de ~1,8 × RMR
(24 h à 7,5 °C) à 2,5 × (90-120 min) : la fourchette du plafond est donc **+0,8 à +1,5 × BMR**.
Le pic de 5 × ne dure pas. En sommeil profond, il n'y a pas de frisson. Aux deux bouts, Gagge
donne quelques heures à −20 °C au repos, donc le modèle actuel (36 h) est **hors de la
fourchette** sous −10 °C : **la porte B.3 est franchie** pour la physiologie. Validation d'ordre
de grandeur à garder pour les tests : Hammel 1959, témoins nus ou presque, 8 h à ~3 °C, rectale
−0,8 °C et métabolisme +28 %.

### FRD-0, Q1 mesuré (ANO ×1, froid, j135, 1 an ; `34448a2`, Pi ; 4 seeds)
- Extinction aux jours 233, 235, 228 et 198 (seeds 42, 7, 1337, 2024 ; plein hiver), comme ANO §15.
- Morts de froid : 38, 46, 59 et 58. **L'usure de froid est dominante dans
  100 % des cas**, aucune plaie > 0,5, l'usure de faim n'est jamais dominante. **Le point 8 du débat
  est réfuté** : ce sont bien des morts de froid.
- La part « faim < 0,8 l'heure d'avant » est de 4/38, 26/46, 0/59, 2/57 : **ma prédiction P1 est
  réfutée sur ce critère**. Les mourants ont faim, mais l'usure dit que la faim ne mordait pas
  encore (réserves non épuisées). Le froid tue un corps affamé par l'hiver, qui paie aussi la
  thermogenèse en kcal. Mon critère « faim < 0,8 » était mal choisi : c'est l'usure qui tranche.
- **La porte de l'idée ne bloque pas** dans ce régime (par 30 jours, part des heures-adultes avec
  froid < 0,4 / transis / pression de froid / air minimal au foyer) :
  - seed 42 : 89 % / 0 % / 0,55 / −18 °C (j315) ; 27 % / 14 % (j345, effondrement) ;
  - seed 7 : 62 % / 1 % / 0,63 / −18 °C ; 65 % / 5 % / 0,79 / −24 °C ;
  - seed 1337 : 92 % / 1 % / 0,74 / −20 °C ; 77 % / 7 % / −18 °C.
  
  Le seuil de décision (< 10 % avec pression > 0,3) n'est atteint nulle part avant l'effondrement.
  Seed 7 découvre même le feu avant de s'éteindre. **Le point 1 du débat est réfuté dans ce
  régime** ; on attend Q2 (`main`).
- Ce que ça dit du modèle : la mort arrive en quelques **épisodes** de saturation (0-7 % d'heures
  transies par mois), pas par un froid permanent. C'est cohérent avec la lecture « ce sont les
  extrêmes qui tuent » (ANO §15).

## FRD-a — la fonction pure (2026-11-18, `e35cc0f`, non branchée)
`crates/sim/src/thermal.rs` : Gagge à deux compartiments réduit au corps nu, plus le frisson
plafonné (`SHIVER_MAX_BMR` = 2, milieu de +1,5 à +2,5), éteint en sommeil profond et sous 31 °C,
et la marche comptée comme un vent relatif. Sept tests, chacun **aux deux bouts** (+1,5 et +2,5) :
neutralité à 29 °C ; frisson de 24 h à 7,5 °C entre 1,4 et 2,4 × repos (Haman : 1,8) ; 8 h à 3 °C
coûtent < 2 °C (Hammel 1959 : 0,8) ; à −20 °C au repos, 30 °C centraux atteints en 1 à 15 h
(Tikuisis : 2,5 h ; modèle actuel : mort en 36 h) ; témoin : sans plafond, rien ne se refroidit en
48 h ; la marche tient 8 h à −5 °C ; dormir nu à 0 °C refroidit plus vite que veiller ; le vent refroidit.

**Ce qui reste avant de brancher (non fait cette nuit)** :
1. **Du noyau à la santé** : à partir de quelle température centrale le corps s'abîme et meurt
   (stades cliniques : léger 32-35, modéré 28-32, grave < 28 °C ; mort ~24-28 °C), à sourcer.
   La jauge `cold` [0, 1] lue par le cerveau, les maladies (`disease::defense`,
   `lung_onset_risk`), la pression de clan et la porte de l'idée deviendraient une fonction du noyau
   et de la peau.
2. **Abri, forêt, hutte** : les +8, +4 et +6 °C doivent devenir une réduction du vent ou une
   isolation. Aucune source chiffrée n'a été trouvée (deux recherches). Sans chiffre, deux choix :
   garder la porte B.2 fermée pour ce terme, ou borner par la physique (un abri coupe au plus le
   vent jusqu'à l'air calme, 0,1 m/s), ce qui est une borne et non un réglage. **Question à l'utilisateur.**
3. **Faim** : le frisson en W remplace `energy::cold_factor` (+0,04 MB/°C, choix de forme non sourcé).
4. **Coût** : 60 pas par humain et par heure. À mesurer au banc avant de brancher.
5. Le vent du jour existe (VEN) : `wind_ms` le lira.

### FRD-0, Q3 mesuré (la bande froide arrive avec le feu ; ANO ×1, j135 ; `34448a2`, Pi)
Extinction aux jours 232, 239, 228, 198 (seeds 42, 7, 1337, 2024 ; Q1 : 233, 235, 228, 198), morts de froid 39, 46, 59 et 58 (Q1 : 38, 46, 59, 58). **P3 tenue sur 4 seeds** (écart ≤ 4 jours, < 2 %) : **le feu connu ne chauffe pas**, c'est mesuré.
La variante de banc « avec le feu » ne garde donc aucun signal **tant que FRD-feu n'est pas fait**.

**Du noyau à la santé (sources du 2026-11-18).** Stades cliniques sourcés : 35-32 °C on frissonne
et l'on agit encore (maladroitement), 32-28 °C plus de frisson ni de jugement, sous 28 °C
inconscient, sous 24 °C plus de signes vitaux. Mortalité **avec soins** : 5 / 11 / 27 % selon le
stade. Sans secours, rien n'est chiffré. Lecture proposée pour le branchement (à débattre) : la mort
n'est pas un taux, c'est le noyau qui franchit le stade où le corps ne peut plus se réchauffer seul
(< 28 °C, sans frisson). Entre 32 et 28 °C, le corps perd sa capacité d'agir, donc de s'abriter.
Aucune constante de dommage à poser : la physique du bilan fait la durée.

## Débat (2026-11-18, contre-lecture de FRD-a et FRD-0)
1. *Le plafond codé (+1,5 à +2,5 × BMR) ne suit pas ma propre conclusion (+0,8 à +1,5), et les
   unités se mélangent (Haman compte en RMR).* **Retenu, corrigé** : le plafond est maintenant
   exprimé en RMR (1 met), fourchette **+0,8 à +1,5**, milieu 1,15 (`SHIVER_MAX_RMR`).
   **Conséquence mesurée** (tableau `thermal::tests::tableau`) : au bout bas, un corps nu au repos
   à 3 °C perd 3,4 °C en 8 h, et à 7,5 °C il tombe à 34,8 °C en 24 h. C'est **contraire à Hammel
   (−0,8 °C) et à Haman (tenu 24 h)**, sauf si leurs sujets étaient couverts : Hammel dit « à peine
   couverts », la tenue des sujets de Haman n'est pas connue. Ces deux validations ne tournent plus
   qu'au bout haut et au milieu ; le bout bas a un test ignoré qui dit pourquoi. **Ouvert** : sourcer
   la tenue des sujets. Si elle était légère, le bout bas est réfuté par l'observation et la
   fourchette se resserre vers +1,5.
2. *« Pas de frisson en sommeil » contredit Hammel (des dormeurs qui frissonnaient), et le test
   « le sommeil expose » était vrai par construction.* **Retenu** : la suppression est retirée
   (part de sommeil profond d'une nuit froide non sourcée). Le test compare maintenant un dormeur
   (BMR) à un éveillé (1 met) : la différence vient de la production, pas d'un drapeau.
3. *Q1 : le critère a changé après la mesure ; l'usure de froid dominante est presque mécanique
   (même comptabilité) ; seed 2024 manque ; la porte de 0,4 est mesurée sous l'ancienne
   physiologie.* **Retenu.** La confirmation « ce sont des morts de froid » est **affaiblie** au
   rang d'indice. Le vrai test est un contrefactuel (dommage de froid nul : ces corps meurent-ils
   de faim ?), à faire avec le branchement. La porte de l'idée se remesurera après branchement, 4 seeds.
4. *« La mort = noyau < 28 °C » est une porte tout ou rien ; l'incapacité vient vers 32 °C, la mort
   est la physique qui continue jusque sous 24 °C.* **Retenu** pour le branchement : 32 °C, le
   corps n'agit plus ; la mort vient du refroidissement lui-même (HT IV, < 24 °C), sans seuil de
   dommage posé.
5. *Voisins physiques absents : ciel nocturne froid, sol gelé, posture couchée, regroupement,
   corps d'enfant.* **Retenu** comme liste à sourcer avant le branchement. La borne « au plus
   l'air calme » pour l'abri serait sans effet par nuit calme sans eux.
6. *Tests circulaires (plafond choisi parce qu'il rejoint Tikuisis) ; le test de 24 h peut ne
   vérifier qu'une saturation.* **Retenu en partie.** Au milieu et au bout haut, le frisson à 7,5 °C
   ne sature pas (Gagge demande ~54 W/m², le plafond est de 67 ou 87). Au bout bas (47), il sature :
   c'est justement le bout qui échoue. Ajout du test de **réchauffement passif** (0,25-3 °C/h, sources
   cliniques 0,5-2), qui ne dépend pas du plafond.
7. *Une jauge `cold` tirée du noyau réagit trop tard : l'humain réagit à sa peau.* **Retenu** pour le
   branchement : le cerveau lira la peau (inconfort), la santé lira le noyau.
8. *Le frisson coûte ~145 kcal/h toute une nuit et ne dépend pas des réserves.* **Retenu** : avant
   de brancher, comparer les kcal d'une nuit (ancien `cold_factor` contre frisson), aux deux bouts.

### Le plafond du frisson contre des sujets couverts (2026-11-18, nuit)
Les validations « Hammel » et « Haman » ne sont pas des corps nus : les témoins de Scholander et
Hammel dormaient en **sacs de couchage légers**, et la tenue des sujets de Haman (une simulation
de survie) n'est pas connue. Elles donnent pourtant une **borne unilatérale** : un corps nu perd au
moins autant qu'un corps couvert dans le même air. Chute du noyau dans la fonction pure, selon le
plafond (`thermal::tests::chutes`) :

| plafond (× RMR) | 3 °C, 8 h, éveillé 1 met | 3 °C, 8 h, dormeur (BMR) | 7,5 °C, 24 h, 1 met |
|---|---|---|---|
| 0,8 | 3,37 | 5,39 | 1,99 |
| 0,9 | 2,43 | 4,38 | 0,66 |
| 1,0 | 1,53 | 3,41 | 0,22 |
| 1,15 (`main`) | 0,38 | 2,01 | 0,22 |
| 1,3 | 0,24 | 0,76 | 0,22 |
| 1,5 | 0,24 | 0,28 | 0,22 |
| **observé, couverts** | Scholander/Hammel : 0,8 | — | Haman : 0,8 |

Lecture :
- La borne « ≥ 0,8 °C » **réfute le bout haut**. Avec Scholander, le plafond doit rester sous
  ~1,1 (éveillé) ou ~1,3 (dormeur) ; avec Haman, sous ~0,9.
- La fourchette sourcée (+0,8 à +1,5) se resserrerait donc vers **+0,8 à ~+1,1**.
- Ce n'est pas un réglage : l'observation n'élimine qu'un bout, elle ne fixe pas la valeur.
- Je n'ai **pas** changé la constante cette nuit ; c'est une décision pour l'utilisateur.
- Conséquence si on resserre : un corps nu qui dort à 3 °C perd 3,4 à 5,4 °C en 8 h, donc
  hypothermie modérée en une nuit. Les nuits tempérées à 0-5 °C deviennent dangereuses sans feu,
  ce qui correspond à l'ethnographie (Pitjandjara entre leurs feux).
- Le test Haman tombe aussi en partie : à 7,5 °C, la loi de Gagge ne demande pas plus que le
  plafond dès 1,0. La borne y est donc portée par la loi elle-même, pas par le plafond.

### Coût d'une nuit froide en kcal, ancien contre nouveau (débat FRD-a, point 8 ; calcul sur la fonction pure)
Nuit de 8 h à 3 °C, dormeur nu de 70 kg (1,8 m², BMR ≈ 1 700 kcal/j) :
- **ancien** (`energy::cold_factor`) : +0,04 × (10 − 3) = +0,28 BMR, soit **~160 kcal** ;
- **nouveau** (frisson moyen de `thermal::tests::tableau`) : 43 W/m² au bout bas, 67 au bout haut,
  × 1,8 m² × 8 h, soit **~530 à ~830 kcal**.

Le frisson coûte donc 3 à 5 fois plus que l'ancien terme : une nuit froide nue coûte un quart à
un tiers du besoin du jour. C'est un **voisin majeur** du branchement (faim d'hiver, réserves,
fécondité) et il va dans le même sens que le froid. À mesurer au banc. Ce n'est pas une raison de
l'adoucir (règle 10).

### FRD-0, Q2 mesuré (`main`, ANO ×0, j135, 5 ans, 4 seeds × 2 scènes ; `34448a2`, Pi, fini vers 3 h 30, heure de Paris)
| scène | seed | pop. fin | feu (1er jour, gardé) | morts de froid | air min. au foyer, an 1 | nuits < 0 °C, an 1 |
|---|---|---|---|---|---|---|
| froid | 42 | 85 | j540, oui | 0 | −13,7 | 207 |
| froid | 7 | 73 | j304, oui | 0 | −12,5 | 205 |
| froid | 1337 | 85 | jamais | 1 | −11,1 | 168 |
| froid | 2024 | 84 | j572, oui | 0 | −14,1 | 226 |
| tempéré | 42 | 60 | jamais | 0 | +3,6 | 0 |
| tempéré | 7 | 59 | jamais | 0 | −4,5 | 117 |
| tempéré | 1337 | 63 | jamais | 0 | +4,3 | 0 |
| tempéré | 2024 | 71 | jamais | 0 | −2,8 | 89 |

- **P2 réfutée dans le bon sens** : la porte de l'idée ne bloque pas. En hiver froid, 74 à 100 %
  des heures-adultes sont sous 0,4, avec une pression de froid de 0,11 à 0,31. Le feu se découvre
  dans 3 scènes froides sur 4, au deuxième ou troisième hiver, et il est gardé ; jamais en tempéré
  (pression de froid ≤ 0,1). **Point 1 du premier débat réfuté sur `main`**, sous l'ancienne physiologie.
- **Témoin des voisins** (pour après branchement) : pression de froid d'hiver 0,11-0,31 en froid,
  < 0,1 en tempéré ; feu au jour 304-572 en froid ; aucune heure transie ; 1 mort de froid en
  20 années-scène.
- **Ce que ça annonce.** Sous l'ancienne physiologie, un hiver à −11/−14 °C est **sans danger**
  pour des humains nus (0 heure transie). Avec la fonction pure, à n'importe quel bout du plafond,
  un corps nu au repos à −10 °C atteint 30 °C en 4 à 15 h. Une fois branchée, la scène froide
  risque de s'éteindre **dès le premier hiver, même sans ANO**, avant le feu (j304 au plus tôt). Et
  en tempéré, les seeds 7 et 2024 ont 89 à 117 nuits sous 0 °C : avec le bout bas, un dormeur nu à
  0 °C passe sous 35 °C en 3 h. **Tout se jouera sur l'abri, la hutte et le regroupement**, qui sont
  justement les termes sans source chiffrée (débat FRD-a, point 5).

## Débat (2026-11-18, matin, contre-lecture avant les décisions de l'utilisateur)
1. *La borne unilatérale ne contraint pas le plafond : les témoins de Hammel produisaient +28 %
   au-dessus du basal, loin de tout plafond. Leur chute de 0,8 °C dit que le corps réel laisse
   filer son noyau au lieu de monter son frisson comme Gagge.* **Retenu, ma proposition de
   resserrer est retirée.** L'écart vient de la **loi** du frisson (son gain `19,4·colds·c_cold`
   et la vitesse à laquelle il démarre), pas du plafond. Action : comparer le métabolisme du modèle
   (un corps couvert, `extra_insulation` = sac léger, à sourcer en clo) aux +28 % mesurés.
2. *Haman réfute la loi de Gagge, pas le plafond : descendre vers 0,9 pour coller, c'est régler le
   seul bouton disponible (règle 10).* **Retenu.** Aucune constante n'est touchée.
3. *Les conditions diffèrent : sous-alimentés (Haman), agités (Scholander), non acclimatés, et
   rectale comparée au noyau (il faut le corps moyen, −1,5 °C).* **Retenu** pour la validation de
   la loi. SOURCES se contredit sur Haman (×1,8 RMR dans la revue de 2017, ×1,3-1,5 dans les
   résumés de 2016) : à trancher sur la source primaire.
4. *Les tests « 8 h à 3 °C < 2 °C » et « 7,5 °C, noyau > 35,5 » posent une borne haute tirée de
   sujets couverts, ce qui est interdit par cette même lecture.* **Retenu, corrigé** : marqués
   « régime couvert », ignorés, gardés comme lecture.
5. *(c) avant tout jugement du plafond, sinon on compte deux fois les mêmes pertes ; mais le ciel
   dépend de la nébulosité et de l'humidité, que le monde ne simule pas, et le sol de la posture et
   de la neige (NEI).* **Retenu** : l'ordre est d'abord les voies de perte, ensuite la loi du frisson.
6. *(b) élargi : un abri ramène au plus le vent à l'air calme et le ciel à la température de
   l'air (les parois rayonnent à peu près à l'air) ; le regroupement se borne par la géométrie (la
   part de surface face à un autre corps). Les +8, +4, +6 °C actuels sont aussi un choix, à juger
   contre le statu quo.* **Retenu comme nouvelle recommandation**, à soumettre à l'utilisateur.
7. *« La scène froide s'éteindra » est une déduction tirée d'un corps au repos sous l'air
   minimal, sans abri, sans marche, sans sommeil de jour (règle 1), et dangereuse si elle pèse sur
   le plafond.* **Retenu, la conclusion est retirée.** Mesure proposée : un **mode ombre**.
   `thermal.rs` tourne en observation sur les expositions horaires réelles des humains (air, vent,
   activité, abri), sans rétroaction, et l'on relève le noyau minimal par adulte et par hiver, aux
   deux bouts, prédictions écrites avant.
8. *Manqués : la nuit d'hiver dure 14-16 h, pas 8 ; le corps d'enfant ; le frisson ne dépend
   pas des réserves (glycogène épuisé vers 20 h, un corps affamé frissonne moins).* **Retenu** :
   le mode ombre couvre la durée réelle ; l'enfant et le lien aux réserves sont à faire avant le branchement.

## Décision de l'utilisateur (2026-11-18, matin)
Ordre validé : **mode ombre** d'abord, puis l'abri en **bornes physiques** (b élargi : vent ramené au
plus à l'air calme, parois à la température de l'air, regroupement borné par la géométrie), puis la
loi du frisson contre les métabolismes mesurés, puis le corps d'enfant et le lien frisson-réserves.

## Mode ombre (FRD-o) — conception et prédictions (écrites avant le banc)
**Instrument** (`froid.rs`, observation seule) : chaque heure, pour chaque adulte, `thermal::Thermal`
avance sur ce que l'humain vit vraiment dans la simulation, sans rien lui rendre :
- air au point de l'humain (`Climate::instant`) ; rayonnement à la température de l'air ;
- activité : `energy::activity_factor` × son BMR (Schofield), en W/m² (thermogenèse du froid exclue,
  puisque c'est le frisson qui la remplace) ; marche à 4 km/h, soit 1,11 m/s de vent relatif ;
- surface : 1,8 m² × (masse/70)^(2/3). **Choix non sourcé** (mise à l'échelle géométrique).
  Les adultes du modèle pèsent 43-51 kg, soit 1,39 à 1,55 m² ;
- **le vent n'a pas de vitesse dans le monde** (VEN donne une direction et le calme). Deux bouts :
  « calme » (0,1 m/s partout) et « 3 m/s » dehors les jours non calmes (choix d'ordre de grandeur,
  pas une source) ;
- abri en borne (b) : s'abriter, être en forêt ou à portée d'une hutte du clan ramène le vent à
  0,1 m/s ;
- plafond du frisson aux deux bouts : 0,8 et 1,5 × RMR.

Quatre états d'ombre par adulte : {0,8 ; 1,5} × {calme ; 3 m/s}. Relevés par adulte et par hiver :
le noyau minimal, les heures sous 35 °C et sous 32 °C, et la jauge `cold` de l'ancien modèle aux
mêmes heures.

**Régime** : `main` (ANO × 0), départ j135, 1 an (un hiver), 4 seeds × 2 scènes, Pi.

**Prédictions**
- O1. Scène froide, bout dur (0,8 ; 3 m/s) : sur ≥ 3 seeds sur 4, plus de 50 % des adultes passent
  au moins une fois sous 32 °C pendant l'hiver. *Réfuté si* < 20 %.
- O2. L'écart entre les bouts est grand : la médiane du noyau minimal au bout doux (1,5 ; calme)
  dépasse celle du bout dur d'au moins 2 °C, dans les deux scènes.
- O3. Tempéré : seeds 42 et 1337 (aucune nuit sous 0 °C) n'ont aucun adulte sous 32 °C, même au bout
  dur. Seeds 7 et 2024 (89-117 nuits de gel) en ont plus de 10 % au bout dur.
- O4. L'ancien modèle compte 0 heure transie (Q2) là où l'ombre descend sous 35 °C : les deux
  compteurs divergent (règle 5).

**Seuils de décision**
- Si, au **bout doux**, plus de 50 % des adultes de la scène froide passent sous 32 °C, la nouvelle
  physique éteint la scène froide sans feu quel que soit le paramètre incertain. FRD-feu passe alors
  avant tout branchement, faute de quoi la scène froide ne mesure plus rien.
- Si, au **bout dur**, le tempéré 42 ou 1337 passe sous 32 °C, le modèle est suspect (trop dur sans
  aucun gel) : on relit la physique avant d'aller plus loin.

## Mode ombre — mesuré (`bf64181`, Pi, 2026-11-18, 14 h 12-14 h 30, heure de Paris ; `out/frdo/`)
Régime : `main` (ANO × 0), j135, 1 an, 4 seeds × 2 scènes. Adultes suivis plus de 200 jours
(n = 58-60 en froid, 39-40 en tempéré). Par cellule : médiane du noyau minimal de l'ombre, et part
des adultes passés sous 32 °C.

| scène, seed | ancien : heures transies | 0,8 calme | 0,8 vent 3 m/s | 1,5 calme | 1,5 vent 3 m/s |
|---|---|---|---|---|---|
| froid 42 | 0 | 4,7 / 100 % | −1,0 / 100 % | 4,7 / 100 % | −1,0 / 100 % |
| froid 7 | 0 | 6,0 / 100 % | −0,9 / 100 % | 6,0 / 100 % | −0,9 / 100 % |
| froid 1337 | 0 | 4,8 / 100 % | 4,8 / 100 % | 4,8 / 100 % | 4,8 / 100 % |
| froid 2024 | 0 | 4,9 / 100 % | −1,3 / 100 % | 4,9 / 100 % | −1,3 / 100 % |
| tempéré 42 (air min +3,6) | 0 | 25,2 / 100 % | 25,2 / 100 % | 36,0 / 0 % | 36,0 / 0 % |
| tempéré 7 (117 nuits de gel) | 0 | 14,9 / 100 % | 6,9 / 100 % | 32,6 / 18 % | 7,2 / 100 % |
| tempéré 1337 (air min +4,3) | 0 | 26,3 / 100 % | 26,3 / 100 % | 36,0 / 0 % | 36,0 / 0 % |
| tempéré 2024 (89 nuits de gel) | 0 | 14,3 / 100 % | 7,4 / 100 % | 33,1 / 0 % | 7,4 / 100 % |

Le noyau minimal n'a plus de sens sous ~31 °C : l'ombre ne meurt pas, et sans frisson elle
descend jusqu'à l'air. Ce qui compte, c'est la part d'adultes passés sous 32 °C.

**Prédictions**
- **O1 tenue** : 100 % des adultes de la scène froide passent sous 32 °C, sur 4 seeds sur 4, à
  tous les bouts.
- **O2 réfutée en froid** : aucun écart entre les bouts, car tout le monde y passe. Tenue en tempéré.
- **O3 réfutée** : au bout dur, le tempéré 42 et 1337, **sans une seule nuit de gel** (air minimal
  +3,6 et +4,3 °C), voit 100 % des adultes passer sous 32 °C.
- **O4 tenue** : l'ancien modèle compte 0 heure transie partout où l'ombre passe sous 32 °C.

**Les deux seuils de décision, écrits avant, sont franchis.**
1. Au bout doux, la scène froide passe tout entière sous 32 °C. La nouvelle physique l'éteint donc
   sans feu, quel que soit le paramètre incertain. **FRD-feu passe avant tout branchement.**
2. Au bout dur, le tempéré passe sous 32 °C sans gel. **Le modèle est suspect** : la physique est à
   relire avant d'aller plus loin. Lecture rapide (à vérifier) : un dormeur nu à 3-4 °C, air calme,
   produit ~37 W/m² (BMR) + 47 de frisson au bout bas, et perd ~100 à la peau. Il refroidit donc
   d'environ 0,8 °C/h sur une nuit d'hiver de 14 h. La physique en elle-même est plausible. Ce qui
   manque, ce sont les moyens **non techniques** qu'un humain nu prend la nuit :
   - se serrer les uns contre les autres ;
   - se coucher sur et sous de la végétation (litière, herbe) ;
   - ne pas dormir à découvert.

   La loi du frisson de Gagge reste aussi à juger contre les métabolismes mesurés (débat, point 1).
   Les Pitjandjara, eux, tenaient des nuits à 0-5 °C avec le feu.

## Débat (2026-11-18, après-midi, contre-lecture du mode ombre)
1. *Les deux seuils se contredisent : si le modèle est suspect (seuil 2), le seuil 1 repose sur lui.*
   **Retenu.** La conclusion du seuil 1 (« FRD-feu avant tout branchement ») est **gelée** jusqu'à la
   relecture de la physique.
2. *« Quel que soit le paramètre incertain » est faux : seuls le plafond du frisson et le vent ont
   varié ; l'isolation des tissus, la posture, le sol, l'abri sans parois, le soleil sont fixes.*
   **Retenu** : la phrase devient « sur les deux paramètres variés ».
3. *Le « bout dur » du tempéré 42 est sans vent : la forêt compte comme abri, donc calme et vent
   donnent les mêmes chiffres (aussi en froid 1337). Tout l'écart vient du plafond (noyau minimal
   ~23 °C à 0,8 contre ~36 °C à 1,5).* **Retenu** : le seuil 2 se lit « tempéré sans gel, air calme,
   plafond 0,8 ». C'est une question sur la loi et le plafond du frisson, pas sur toute la physique.
4. *L'ombre reste piégée sous 31 °C (plus de frisson, ni soleil ni réveil), ce qui gonfle `h32` et
   le noyau minimal.* **Retenu** : seul le **premier passage** compte (la part d'adultes reste juste).
   Le noyau minimal et les heures sous 32 °C de mon tableau ne valent rien sous 31 °C.
5. *L'ombre vit le comportement de l'ancien modèle (jauge ≤ 0,63 : ni abri, ni mouvement, ni réveil).*
   **Retenu** : « 100 % » mesure la nouvelle physique sous l'ancien comportement, pas un humain
   branché. Seul le branchement peut trancher ce point.
6. *L'abri de l'ombre n'est que de l'air calme, sans parois ni air intérieur ; le sol froid manque.*
   **Retenu** : relever, au premier passage, s'il a lieu en hutte, en forêt, en train de s'abriter ou à découvert.
7. *« La physique est plausible » est déduit (calcul à la main), sans référence de terrain d'un
   dormeur nu à 0-5 °C sans feu.* **Retenu** : sourceur.
8. *La durée de la nuit : si l'agent dort tant qu'il fait noir (14 h en hiver), il refroidit plus
   longtemps qu'une nuit réelle entrecoupée de réveils.* **Retenu** : relever la plus longue suite de
   sommeil avant le premier passage ; la durée de sommeil des chasseurs-cueilleurs est à sourcer.
9. *Le plafond est en multiples de 58,2 W/m² (1 met), pas du RMR propre d'un corps de 43-51 kg
   (~40 W/m²) : à 0,8, c'est 1,2 × son RMR, donc le bout dur est plus généreux qu'annoncé.* **Noté** :
   c'est un choix d'unité, celle de Haman (sujets de ~75 kg). Le rapporter au RMR propre durcirait
   encore le bout bas. À trancher avec la loi du frisson.

**Conclusion révisée du mode ombre.** Sur les deux paramètres variés, et sous l'ancien
comportement, la nouvelle physique fait passer tous les adultes de la scène froide sous 32 °C. Au
plafond bas, en air calme, elle y fait passer aussi ceux du tempéré sans gel. Avant toute décision,
on mesure le **premier passage** (quand, où, en faisant quoi, après combien d'heures de sommeil),
et on cherche une référence d'un dormeur nu sans feu.

## Premier passage sous 32 °C — prédictions (écrites avant le banc ; même régime que le mode ombre)
L'instrument relève, par adulte et par ombre, le jour et l'heure du premier passage, l'air,
l'activité, l'abri (s'abriter, hutte, forêt, à découvert) et la plus longue suite de sommeil
jusque-là (`<préfixe>.passages.csv`).
- F1. En tempéré, plafond 0,8, air calme : ≥ 80 % des premiers passages ont lieu **en dormant**,
  la nuit. *Réfuté si* < 50 % : le refroidissement ne viendrait pas d'abord du sommeil.
- F2. Au premier passage, l'abri est « forêt » ou « à découvert » dans la majorité des cas, et
  « hutte » ou « s'abriter » dans moins de 20 %. *Si* hutte et s'abriter dépassent 50 %, c'est le
  défaut d'abri de l'ombre (air calme sans parois) qui est en cause (débat, point 6).
- F3. Scène froide : ≥ 75 % des premiers passages ont lieu avant le jour 150 (automne, premières
  nuits sous −5 °C), aux deux plafonds.
- F4. La plus longue suite de sommeil avant le passage a une médiane ≥ 10 h : de longues nuits
  d'hiver sans réveil (débat, point 8).

## Premier passage sous 32 °C — mesuré (`870765e`, Pi, 2026-11-18, 14 h 35-15 h, heure de Paris ; `out/frdo2/`)
Ombres en air calme (le vent ne change rien, voir le débat, point 3). Par scène et seed : nombre
d'adultes passés, jour médian depuis j135 et étendue, air médian au passage, abri au passage.

| scène, seed | plafond 0,8 | plafond 1,5 |
|---|---|---|
| froid 42 | 59 ; j103 [0-116] ; +5,6 °C ; découvert 38, forêt 21 | 59 ; j159 [141-170] ; −4,6 °C ; découvert 42, forêt 17 |
| froid 7 | 59 ; j96 [0-109] ; +6,0 ; découvert 55, forêt 4 | 59 ; j157 [145-173] ; −4,6 ; découvert 58, forêt 1 |
| froid 1337 | 60 ; j117 [104-125] ; +6,0 ; forêt 60 | 60 ; j165 [156-175] ; −4,5 ; forêt 60 |
| froid 2024 | 60 ; j1 [0-115] ; +4,2 ; forêt 58, découvert 2 | 59 ; j152 [140-167] ; −4,3 ; découvert 28, forêt 31 |
| tempéré 42 | 40 ; j196 [177-213] ; +6,0 ; forêt 40 | aucun |
| tempéré 7 | 39 ; j135 [126-148] ; +6,3 ; découvert 39 | 7 ; j219 [199-232] ; −2,9 ; découvert 7 |
| tempéré 1337 | 39 ; j194 [175-204] ; +6,2 ; forêt 39 | aucun |
| tempéré 2024 | 40 ; j148 [134-163] ; +6,2 ; découvert 35, forêt 5 | aucun |

- **F1 tenue** : 100 % des premiers passages ont lieu **en dormant**, entre 4 h et 7 h du matin.
- **F2 tenue** : à découvert ou en forêt, **jamais** en hutte ni en s'abritant. Le défaut d'abri de
  l'ombre n'est donc pas en cause, puisque personne ne dort dans un abri.
- **F3 tenue au plafond 0,8** (100 % avant j150), **réfutée au plafond 1,5** (0 à 34 %, passages
  vers j152-165).
- **F4 réfutée** : la plus longue suite de sommeil a une médiane de 9 h (5 h en froid 2024 au
  plafond 0,8), pas ≥ 10 h. Au passage, l'humain dort depuis 3-4 h. Ce n'est pas la longueur des
  nuits qui fait le passage (les Hadza dorment 6,25 h sur une nuit plus longue, avec 2,4 h
  d'éveil ; SOURCES).

**Lecture.** L'incertitude se résume à une seule grandeur : **l'air dans lequel un dormeur nu, à
découvert, passe sous 32 °C avant le matin**. Elle vaut ~+5-6 °C au plafond bas et ~−4,5 °C au
plafond haut ; c'est toute l'étendue de la loi du frisson. Dans les deux cas, ce qui manque au
modèle n'est pas un chiffre de physiologie mais des **conduites nocturnes** : les humains de la
simulation dorment à découvert ou sous les arbres, jamais dans un abri, sans se serrer, sans
litière, sans feu, sans se réveiller pour bouger. L'ancien modèle ne les y poussait pas, puisque
sa jauge restait sous 0,63. Aucune source chiffrée n'existe pour un dormeur nu sans feu entre
0 et 15 °C (deux recherches).

## Décision de l'utilisateur (2026-11-18, après-midi)
- Ordre : **(b) les conduites nocturnes sans technique**, puis **(a) FRD-feu**. Le cerveau réagit
  au froid de sa peau : dormir à l'abri ou dans la hutte, se serrer contre les autres (borné par la
  géométrie), se réveiller pour bouger. L'abri suit les bornes physiques.
- Ajout de l'utilisateur : la lutte contre le froid doit aussi pouvoir venir de **nouvelles
  techniques**, « comme nous ». Les vêtements de peau (FRD-b), mais aussi la litière, le
  coupe-vent et l'abri construit, le feu entretenu la nuit. Elles se découvrent sous la pression
  du froid, comme le feu aujourd'hui, et chacune entre dans le bilan comme un terme physique
  (isolation, vent, rayonnement), jamais comme un bonus en degrés.

## FRD-n — les conduites nocturnes : plan (2026-11-18, avant pré-mortem)
La jauge `cold` [0, 1] est lue par 9 fichiers : `agent`, `brain` (s'abriter, confort), `disease`
(défenses, poumons), `energy` (thermogenèse), `pressure` (pression de clan, donc l'idée), `scenario`,
`sim` (réveil, fin de l'abri), `structures`, `tech` (porte de l'idée). Brancher `thermal`, c'est
changer la grandeur que tous lisent. Étapes, **chacune mesurée seule**, sur une branche `frd-n`
(`main` reste intact jusqu'à ce que l'ensemble soit mesuré) :

1. **n1 — brancher la physique, comportement inchangé.** `Thermal` devient l'état du corps.
   - La jauge `cold` est lue sur la **peau** : l'inconfort que ressent l'humain (débat FRD-a,
     point 7). Il faudra sourcer la sensation selon la peau (échelles ASHRAE).
   - La santé est lue sur le **noyau** : sous 32 °C, le corps n'agit plus (HT II) ; la mort vient
     de la physique qui continue, sans seuil de dommage posé.
   - Le frisson remplace `energy::cold_factor` (en kcal).
   - L'abri, la forêt et la hutte passent aux bornes physiques (le vent ramené à l'air calme), au
     lieu des +8, +4, +6 °C.
   - Mesure : acceptation 1 an, 4 seeds × 2 scènes. C'est le témoin « physique seule ».
2. **n2 — dormir à l'abri.** Le cerveau choisit son lieu de sommeil selon le froid de sa peau :
   hutte du clan, couvert, abri. Les options existent déjà (`Shelter`, dormir au camp) ; elles
   deviennent réponse au froid ressenti.
3. **n3 — se serrer.** Les dormeurs proches réduisent leur surface exposée, bornée par la géométrie
   (aucune source humaine ; animaux 29-39 % ; à borner sur des formes, pas à régler).
4. **n4 — se réveiller pour bouger.** Une peau trop froide réveille (le sommeil réel est entrecoupé
   de 2,4 h d'éveil chez les Hadza) ; marcher réchauffe.
5. Ensuite **FRD-feu**, puis les techniques contre le froid (litière, coupe-vent, vêtement de peau),
   découvertes sous la pression du froid, chacune comme terme physique.

Mesure de chaque étape : acceptation 1 an (4 seeds × 2 scènes), le mode ombre devenu réel
(premier passage sous 32 °C), et les voisins (pression de froid, date du feu, faim d'hiver, maladie).

## Débat (2026-11-18, pré-mortem de FRD-n)
1. *n2 ne peut rien gagner par construction : le monde n'a pas de vitesse de vent, le rayonnement
   est pris à l'air (ni ciel froid ni toit), il n'y a ni sol ni parois. Dormir à l'abri vaut 0 W/m²,
   et n2 serait lu à tort comme « les conduites ne suffisent pas ».* **Retenu, c'est le point
   décisif.** D'abord le **bilan d'échanges complet** en fonction pure : ciel nocturne, soleil le
   jour, sol, parois d'un abri. Chaque terme sourcé, et un test « dormeur à l'abri contre à
   découvert, +5 °C, air calme », rouge aujourd'hui.
2. *n1 ne garde pas le comportement : réveil, fin de l'abri, confort, porte de l'idée lisent `cold`.*
   **Retenu** : brancher d'abord ce que ressent le cerveau, la santé ensuite.
3. *n1 seul, c'est le mode ombre avec des morts.* **Retenu** : nouveau découpage, une chose par étape.
   Les conduites (n2, n4) d'abord **en ombre** : le cerveau lit la sensation de l'ombre, la santé
   reste l'ancienne. La mort par le noyau se branche en dernier.
4. *Le plafond du frisson n'est pas tranché ; la porte B exige les deux bouts à chaque étape
   (16 runs).* **Retenu** : écrit dans le plan ; chaque banc tourne aux deux plafonds.
5. *Enfants et nourrissons jamais regardés (surface/masse ; un nourrisson porté n'a pas de contact
   thermique avec sa mère).* **Retenu** : l'ombre sur les moins de 12 ans avant tout branchement.
6. *Les lecteurs de `cold` ont été réglés sur une jauge à mémoire (12 h pour saturer) ; la peau réagit
   en minutes et serait haute presque chaque nuit, ce qui bouge la maladie, la pression de clan et
   la porte de l'idée pour une raison de forme.* **Retenu** : calculer en ombre la sensation (TSENS de
   Gagge, peau et noyau, sourçable) à côté de l'ancienne jauge, en distribution horaire, avant tout
   branchement.
7. *« La mort vient de la physique qui continue » : l'ombre ne meurt jamais.* **Retenu** : sourcer
   l'arrêt cardiaque selon le noyau et le domaine de validité de Gagge. Un test d'un corps à 0 °C
   dont l'heure de mort tombe dans la fourchette sourcée.
8. *Coût, déterminisme : ne jamais comparer des chiffres de la Pi avec ceux de la machine de
   développement.* **Retenu.** La variante « avec le feu » se titre « monde sans feu chauffant ».
9. *Manqué : le jour ne réchauffe pas (pas de soleil), donc après un premier passage personne ne
   remonte.* **Retenu** : c'est le terme « soleil » du point 1.

## FRD-n — plan révisé (2026-11-18, après le pré-mortem)
0. **Bilan d'échanges complet, en fonction pure** (`thermal`) : ciel nocturne (selon la nébulosité,
   à lire dans la météo du monde si elle existe), soleil le jour, conduction au sol (couché),
   parois d'un abri (rayonnement à la température intérieure, vent coupé). Le sourceur pour chaque
   terme, des tests aux deux bouts, et le test rouge « abri contre découvert ».
1. **Ombres complètes** : adultes et moins de 12 ans, sensation (TSENS) à côté de l'ancienne jauge,
   aux deux plafonds. On mesure, on ne branche rien.
2. **Les conduites en ombre** : le cerveau lit la sensation de l'ombre (dormir à l'abri, se serrer,
   se réveiller pour bouger), la santé reste l'ancienne.
3. **La santé par le noyau** (arrêt cardiaque sourcé), en dernier.
4. Puis FRD-feu (terme rayonné avec coût en bois) et les techniques contre le froid.

## FRD-n0 — le bilan d'échanges : conception et prédictions (2026-11-18, soir, écrites avant le code)
Sources : `../SOURCES.md`, « Échanges de chaleur ». Témoin : `bf6b676` (les surfaces deviennent une
entrée réglée sur l'air ; tableaux identiques).

**Termes** (fonction pure, rien de branché) :
1. **Rayonnement** : la peau voit le ciel (part `sky_view`) et le sol ou les parois (le reste) ; la
   température moyenne de rayonnement est la moyenne des T⁴, et la perte sèche suit la température
   opérative. **Ciel clair** : ε de Swinbank (9,2e-6·Ta²) et d'Idso-Jackson, les deux bouts ; T_ciel =
   ε^¼·Ta. **Nuages** : ε = ε0 + (1 − ε0)·N, N la fraction couverte (forme de Martin-Berdahl, nuages
   bas pris noirs : borne haute de leur effet). Le monde n'a pas de nébulosité : la fonction la prend
   en entrée.
2. **Facteur de vue du ciel** — non sourcé, **borné par la géométrie** : une surface verticale voit
   exactement la moitié du ciel (debout : 0,5) ; couché, la face supérieure voit tout le ciel, les flancs
   la moitié, la face inférieure qui ne touche pas voit le sol : de 0,5 (cylindre) à 0,7 (corps aplati).
   Les deux bouts.
3. **Sol, couché** : la part `contact` de la peau ne rayonne pas ; elle perd du noyau vers le sol à
   travers les tissus (conductance de Gagge, 5,28 + 1,163 × débit cutané), la litière (`bedding_r`) et
   le sol pris comme un solide semi-infini qui se réchauffe sous le corps (résistance √(πt)/e, t le temps
   couché, e l'effusivité). e : sol sec ~600 (k 0,25, ρc 1,3 MJ/m³K) à humide ~2 500 (k 2,1, ρc 3) ;
   les deux bouts. **Fraction de contact non sourcée** : choix 0,1 à 0,25 (dos, fesses, mollets,
   talons, tête sur sol dur), les deux bouts. Sol à la température de l'air, et sol à air − 16 °C (le
   maximum sourcé) : les deux bouts.
4. **Soleil** : SolarCal (f_eff 0,725, fp selon la hauteur, debout), direct par ciel clair
   1353·0,7^(AM^0,678), diffus 0,2 × direct (défaut de pythermalcomfort), réfléchi du sol ρ 0,6 ;
   absorptivité 0,57 à 0,84, les deux bouts. Couché : choix, fp debout (non sourcé).
5. **Abri** : le ciel est remplacé par des parois à la température de l'air (un abri léger sans source
   de chaleur ; borne, pas réglage) et le vent ramené à l'air calme (0,1 m/s). Grotte : parois à la
   moyenne annuelle (sourcé), via `ground_c`.

**Prédictions** (calcul à la main, avant le code ; dormeur au BMR, 70 kg, 1,8 m², air calme) :
- P1 : à +5 °C, ciel clair, la T de rayonnement d'un découvert tombe de **9 à 16 °C** sous l'air
  (calcul : −11 °C pour une vue 0,5 à Swinbank). La perte sèche de la première heure dépasse celle de
  l'abri de **25 à 55 W/m²**. Réfuté hors de cette fourchette.
- P2 (le test rouge « abri contre découvert, +5 °C ») : aux deux plafonds du frisson, après 8 h, le
  noyau de l'abrité est **plus haut** que celui du découvert ; aujourd'hui (`bf6b676`) les deux sont
  identiques, donc le test échoue.
- P3 : le sol à l'air, contact 0,1-0,25, sol sec à humide : la perte par contact de la 1ʳᵉ heure vaut
  **5 à 40 W/m² de peau**, et décroît d'au moins un tiers entre la 1ʳᵉ et la 8ᵉ heure (le sol se
  réchauffe). Réfuté si elle croît ou dépasse 60.
- P4 : soleil à 45°, ciel clair, debout : **30 à 70 W/m²** de peau absorbés (≈ ΔMRT de 10 à 20 °C).
  Un corps refroidi à 34,5 °C au soleil à +5 °C se réchauffe plus vite qu'à l'ombre.
- P5 : nuage N = 1 : la T de ciel rejoint l'air (à 0,5 °C près) et l'abri ne gagne plus rien sur le
  rayonnement.
- Seuil de décision : si P1 ou P3 sortent de leur fourchette, la forme est revue avant les ombres
  (étape 1 du plan révisé).

## FRD-n0 — mesuré (fonction pure, `thermal::tests::echanges` ; dormeur au BMR, 70 kg, air calme)
- **P1 tenue pour la T de rayonnement, réfutée de peu pour la perte** : à +5 °C, ciel clair, la T de
  rayonnement du découvert tombe à −4,4/−10,2 °C (9,4 à 15,2 °C sous l'air ; ciel −14,8/−17,7 °C).
  L'écart de perte sèche de la 1ʳᵉ heure contre l'abri : **24,6 à 38,8 W/m²** (prédit 25-55). Le calcul à
  la main oubliait que la peau du découvert se refroidit déjà dans l'heure.
- **P2 tenue** (test rouge sans le terme du ciel, vert avec) : après 8 h à +5 °C, l'abrité a le noyau le
  plus haut aux deux plafonds et aux quatre bouts du ciel. Mais l'effet change de nature selon le plafond :
  au plafond 0,8, **découvert 23,1-26,8 °C contre abri 32,6 °C** (la nuit claire tue là où l'abri laisse
  en hypothermie légère) ; au plafond 1,5, 35,5-36,5 contre 36,5, et l'écart passe dans le frisson
  (**73-76 W/m² contre 62**). Le plafond du frisson reste l'incertitude qui décide de tout.
- **P3 tenue pour la forme, réfutée au coin haut** : la perte par contact décroît d'environ moitié entre
  la 1ʳᵉ et la 8ᵉ heure (le sol se réchauffe) ; 1ʳᵉ heure de 13,5 (contact 0,1, sol sec) à **50,8 W/m²**
  (0,25, sol humide), prédit 5-40. Rien ne mesure ce flux (non trouvé) : le coin haut cumule les deux
  choix les plus forts (contact 0,25 non sourcé, sol humide). Sur sol humide, couché à découvert, le
  contact remplace une peau qui rayonnerait vers un ciel plus froid : le noyau finit à peine plus bas,
  voire plus haut (plafond 1,5 : 36,5 contre 36,3).
- **P4 réfutée** (prédiction fausse, pas la physique) : SolarCal donne **168 à 348 W/m²** à 45°, debout
  (absorptivité 0,57-0,84, albédo 0,2-0,6), contre 30-70 prédits ; contrôle : ~0,46 m² projetés × 862 W/m²
  direct ≈ 400 W, plus diffus et réfléchi, × 0,6 absorbés ≈ 200 W/m². Le soleil réchauffe bien un corps
  refroidi (tenue). Albédo 0,6 = défaut de pythermalcomfort pour un sol intérieur ; dehors, 0,2 (non sourcé).
- **P5 tenue** : ciel couvert à moins de 0,5 °C de l'air.
- **Validation ajoutée** : couché au sol, le coefficient de rayonnement effectif (1 − contact) × 0,73 ×
  4εσT³ vaut 2,8-3,4 W/(m²·K), contre 3,235 mesuré sur un mannequin (J Physiol Anthropol 13(1)) : à 13 %
  près aux deux bouts.
- **Seuil de décision** : P1 et P3 sortent de leur fourchette, de 0,4 W/m² pour P1 et au seul coin
  (0,25 × humide) pour P3. La forme n'est pas revue : les deux écarts tiennent à mes calculs à la main, pas
  à un terme qui contredirait une mesure. Les fourchettes ne sont pas élargies dans les tests ; ceux-ci
  gardent la part tenue (forme, ordre), les chiffres sont ici.

**Ce que j'ai pu manquer** : (1) le sol est pris à la température de l'air ; une nuit claire le refroidit
(jusqu'à 16 °C sous l'air, un maximum), et le rayonnement du sol vers la peau baisserait d'autant ; non
testé à ce bout. (2) La part de vue du ciel couché (0,5-0,7) et la fraction de contact (0,1-0,25) sont des
bornes géométriques, pas des mesures ; à elles deux elles font varier le noyau de 3,7 °C au plafond bas.
(3) Les parois de l'abri sont à l'air : un abri occupé (corps, ou la tente à +6,7 °C) serait plus chaud ;
c'est une borne basse de l'abri. (4) Le soleil ignore les nuages (Kasten non confirmé) et la posture couchée.
(5) Le contact garde la capacité thermique de toute la peau ; à vérifier si la peau sous contact devait
être un nœud à part.

## Débat (2026-11-18, soir, contre-lecture de FRD-n0)
1. *23-27 °C de noyau en 8 h à +5 °C au plafond bas, c'est la vitesse d'une immersion ; les dormeurs de
   Hammel 1959 tiennent 0-5 °C. Ce n'est pas « le plafond incertain », c'est peut-être l'assemblage qui
   est réfuté. Seule une validation de l'ensemble (rejouer Hammel et Scholander 1958 dans la fonction
   pure) peut trancher le plafond.* **Retenu, décisif** : à faire avant les ombres (question à l'utilisateur).
2. *Le contact est retranché de toute la peau rayonnante, vue du ciel fixe : la peau posée au sol est
   prise en partie sur la face qui voit le ciel ; « le sol protège » est peut-être ce biais.* **Retenu,
   corrigé** (`sky_view` rapporté à tout le corps, renormalisé par 1 − contact) : le biais disparaît. Sur
   sol humide, contact 0,25, à découvert à +5 °C : 36,11-36,33 °C contre 36,31-36,48 sans sol (plafond 1,5),
   21,6-24,5 contre 23,1-26,8 (plafond 0,8). Le sol coûte, il ne protège plus.
3. *Les parois à l'air ne sont pas une borne basse : une paroi mince sous ciel clair passe sous l'air
   (givre du double-toit) ; sans occupant c'est une borne haute.* **Retenu** : la docstring de
   `sheltered` dit « borne » sans sens ; un nœud de paroi (ciel, air, corps) est à faire, comparé à la
   tente de l'Oregon.
4. *Un seul `ground_c` pour la surface qui rayonne, le sol qui conduit et les parois.* **Retenu, séparé**
   (`soil_c` pour le contact ; témoin identique). Les valeurs du sol profond restent à sourcer.
5. *Pas de retournement : un dormeur change de posture et retrouve un sol froid.* **Retenu**, à sourcer
   (fréquence des changements de posture), avec un nœud « peau comprimée ». Pas avant la validation (1).
6. *Les bornes géométriques déplacent le noyau de 3,7 °C, et la posture fixe confisque se recroqueviller
   et se serrer, les conduites les moins chères.* **Retenu** : une entrée « part exposée » selon la
   posture, prévue avant les conduites en ombre.
7. *Soleil : l'albédo 0,6 et la vue 1 gonflent P4 ; surtout, sans nuages, chaque nuit est claire et
   chaque jour ensoleillé au maximum.* **Retenu** : sourcer la part de nuits claires par climat ; les
   ombres tournent à N = 0 et à la valeur climatologique.
8. *Le test rouge prouve le câblage, pas la grandeur.* **Retenu en partie** : la grandeur (écart de perte
   24,6-38,8 W/m²) est écrite ici ; l'ériger en test après l'avoir vue serait régler le test sur le résultat.
   Elle le deviendra quand une mesure de dormeur (point 1) la confrontera.
**Axe retenu** : avant de tenir sept entrées aux deux bouts (128 combinaisons), un balayage un facteur à la
fois sur le noyau à 8 h, puis ne garder aux deux bouts que les entrées décisives.

## Validation de l'ensemble contre des dormeurs réels (2026-11-18, soir) : bloquée
Décision de l'utilisateur : valider l'ensemble avant les ombres (débat FRD-n0, point 1). Le sourceur
n'a trouvé **aucun chiffre** des nuits de Scholander 1958 et Hammel 1959 : articles d'origine
inaccessibles (`../SOURCES.md`, « Dormeurs au froid »). Le seul repère qualitatif (Pitjandjara à ~4 °C,
peu couverts, sans abri, mais avec des feux) ne s'applique pas à un dormeur nu sans feu. La validation
attend les articles (J Appl Physiol 13:211, 14:605, 13:219).
**Débloquée en partie (même soir)** : la revue de Leppäluoto & Hassi 1991 (`../SOURCES.md`) donne les
conditions de l'épreuve de Scholander : sac d'environ 2 clo, air 0-6 °C, toute la nuit ; les témoins blancs
non acclimatés frissonnent et **gardent une rectale constante**. Validation qualitative de l'ensemble.

**Prédiction (écrite avant de faire tourner)** : dormeur au BMR, 8 h, isolation ajoutée 2 clo
(0,31 m²·K/W), sans contact (le sac isole aussi le dessous), air à 0 °C et à 6 °C, rayonnement à l'air
(abri inconnu ; et ciel clair vue 0,5 en second bout). « Constante » lue comme une chute du noyau
**< 1 °C en 8 h** (Hammel 1959 : −0,8 °C chez des témoins à peine couverts), avec un frisson > 0.
- Au plafond 1,5 : tenue (chute < 0,5 °C).
- Au plafond 0,8 : **réfutée à 0 °C** (chute > 1 °C) ; c'est ce que dit déjà le test ignoré
  `bout_bas_contre_haman_et_hammel` pour un corps sans sac.
- Ce qui réfuterait : chute > 1 °C au plafond 1,5, ou < 1 °C au plafond 0,8 partout.
- Décision : si le plafond 0,8 fait chuter de plus de 1 °C un témoin en sac de 2 clo, le bout bas du
  frisson est réfuté par une épreuve d'ensemble ; on resserre la fourchette sur le plus bas plafond qui
  tient (une borne tirée d'une mesure, pas un réglage), à confirmer par l'utilisateur.

**Mesuré** (`thermal::tests::nuit_froide`, fonction pure) : à tous les plafonds de 0,8 à 1,5, chute du noyau
**0,21 à 0,25 °C** en 8 h et frisson moyen **17 à 32 W/m²** (+0,3 à +0,55 met), à 0 et 6 °C, à l'abri ou
sous ciel clair. **L'ensemble tient** (rectale constante, métabolisme accru, comme les témoins de Scholander).
**Prédiction réfutée pour le plafond 0,8** : dans un sac de 2 clo, le frisson demandé (≤ 32 W/m²) reste
sous le plus bas plafond (0,8 × 58 = 47 W/m²), qui ne mord donc jamais. Je n'avais pas calculé cette
demande avant de prédire. **L'épreuve ne tranche pas le plafond** : elle valide l'assemblage dans le régime
couvert et laisse entière l'incertitude du corps nu, où le plafond décide tout (23-27 °C contre 36 °C à
+5 °C). Pour la trancher, il faudrait une épreuve où le frisson demandé dépasse 47 W/m² : un corps nu ou
peu couvert, au-dessous d'environ 10 °C, avec la rectale mesurée (Aborigènes peu couverts près des feux ;
Hammel 1959 « à peine couverts », −0,8 °C, conditions exactes non lues).

## FRD-n0 — sensibilités, un facteur à la fois (2026-11-18, soir ; `thermal::tests::sensibilites`)
Dormeur nu au BMR, 8 h, air calme ; médian : plafond 1,15, Swinbank, vue 0,6, contact 0,175, e 1 500,
sol à l'air, ciel clair. Écart du noyau à 8 h entre les deux bouts de chaque entrée :

| entrée | +15 °C | +5 °C | −5 °C |
|---|---|---|---|
| plafond du frisson 0,8 / 1,5 | 1,09 | **11,60** | **14,29** |
| nuages 0 / 1 | 0,01 | **2,95** | **10,27** |
| effusivité du sol 600 / 2 500 | 0,04 | **2,21** | **5,51** |
| vue du ciel 0,5 / 0,7 | 0 | 1,08 | 2,10 |
| surface du sol air / air − 16 | 0 | 0,91 | 1,45 |
| ciel Swinbank / Idso | 0 | 0,36 | 1,53 |
| contact 0,1 / 0,25 | 0,02 | 0,42 | 0,13 |

(Médian : 36,57 / 33,16 / 17,27 °C. Sous ~24 °C le noyau sort du domaine de Gagge : ce sont des morts.)

**Décision** : trois entrées décident — le plafond du frisson (non tranché, aux deux bouts), la
**nébulosité** et l'**humidité du sol**. Les deux dernières se lisent ou se sourcent : la nébulosité par
climat (le monde n'en a pas : à sourcer, ombres à N = 0 et à la valeur du climat) ; l'humidité de la tuile
existe dans le monde, l'effusivité en découlera (sec 0,25-0,5, humide 1,0-2,1 W/(m·K), sourcés). Les
quatre autres restent au médian dans les ombres.

## Ombres complètes (étape 1 du plan révisé) — conception et prédictions (2026-11-18, soir, écrites avant le banc)
Décision de l'utilisateur : continuer sans les articles de Hammel et Scholander.

**Instrument** (`froid.rs`, observation seule ; reprend FRD-o) : chaque heure, pour **chaque humain**
(adultes et moins de 12 ans), le bilan `thermal` complet :
- air calme partout (le vent ne changeait rien, débat FRD-o point 3) ;
- **posture** : qui dort est couché (vue du ciel 0,6, contact 0,175 : médians, peu décisifs d'après les
  sensibilités) ; les autres sont debout (vue 0,5, sans contact) ;
- **ciel** : Swinbank (médian) ; nébulosité N à deux bouts, **0** (toutes les nuits claires) et **0,51**
  (médiane mondiale, de jour : la seule chiffrée ; aucune par climat) ; sous une cellule de pluie, N = 1 ;
- **sol** : effusivité aux deux bouts, 600 (sec) et 2 500 (humide) ; surface et sol profond à l'air ;
- **soleil** : SolarCal, debout, absorptivité 0,7 (défaut sourcé), albédo 0,2 (**choix** : dehors ;
  la valeur sourcée 0,6 est celle d'un sol intérieur), × (1 − N) (**choix**, Kasten non confirmé) ;
- **abri** (s'abriter, hutte du clan) : parois à l'air à la place du ciel. **La forêt reste à ciel ouvert**
  (vue sous couvert non sourcée) : c'est le bout pessimiste ; la part des heures en forêt est relevée ;
- plafond du frisson aux deux bouts, 0,8 et 1,5. Huit ombres par humain : {0,8 ; 1,5} × {N 0 ; 0,51} ×
  {sol sec ; humide} ;
- **sensation** (TSENS de Gagge) à côté de l'ancienne jauge `cold`, en distribution horaire (débat FRD-n,
  point 6), adultes et enfants séparés.
- Enfants : masse et BMR du modèle (`energy::Body`), surface selon la taille (en attente du sourceur).

**Régime** : `main`, ANO × 0, départ j135, 1 an, 4 seeds × 2 scènes, Pi. Comparable à FRD-o (`out/frdo2/`).

**Prédictions**
- C1. Le ciel clair avance le passage sous 32 °C : au plafond 1,5, N 0, l'air médian au premier passage
  monte de **4 à 8 °C** au-dessus de FRD-o (−4,5 °C), soit de −0,5 à +3,5 °C ; au plafond 0,8, de +5-6 à
  **+9 à +14 °C**. Réfuté si l'écart à FRD-o est < 2 °C ou > 10 °C.
- C2. Tempéré 42 et 1337 (air minimal +3,6 et +4,3 °C, aucun passage en FRD-o au plafond 1,5) : au plafond
  1,5, N 0, **plus de la moitié** des adultes passent sous 32 °C. Réfuté si < 20 %.
- C3. Le sol humide avance le passage par rapport au sol sec, et N 0,51 le retarde par rapport à N 0, dans
  toutes les cellules où il y a des passages.
- C4. Les moins de 12 ans passent sous 32 °C **plus tôt** que les adultes (jour médian du premier passage
  plus précoce) dans chaque cellule où les deux passent.
- C5. Les deux jauges divergent : parmi les heures de sommeil d'hiver où l'ancienne jauge est sous la porte
  de l'idée (`cold` < 0,4), plus de la moitié ont une sensation TSENS < −2 (« froid ») au plafond 1,5, N 0.
- **Seuil de décision** : si, au bout le plus doux (plafond 1,5, N 0,51, sol sec), le tempéré 42 et 1337
  passe sous 32 °C pour plus de la moitié des adultes, un dormeur nu à découvert ne passe pas un hiver
  tempéré sans conduite : les conduites nocturnes (étape 2) passent avant toute autre mesure.

## Ombres complètes — mesuré (`a038aec`, Pi, 2026-11-18, 19 h 04-19 h 24, heure de Paris ; `out/frdc/`)
Régime : `main`, ANO × 0, j135, 1 an, 4 seeds × 2 scènes ; adultes suivis ≥ 200 jours (58-60 en
froid, 39-40 en tempéré). Par ombre (plafond_nébulosité_sol) : adultes passés sous 32 °C, air
médian au premier passage. Tous les premiers passages ont lieu **en dormant**, à découvert ou en forêt.

| scène, seed (forêt) | 0,8_0_sec | 0,8_0_hum. | 0,8_0,51_sec | 1,5_0_sec | 1,5_0_hum. | 1,5_0,51_sec | 1,5_0,51_hum. |
|---|---|---|---|---|---|---|---|
| froid 42 (34 %) | 100 % j1 +5,6 | 100 % j1 +5,8 | 100 % j85 +5,4 | 100 % −1,5 | 100 % +0,8 | 100 % −3,6 | 100 % −1,0 |
| froid 7 (2 %) | 100 % j1 +5,2 | 100 % j1 +5,5 | 100 % j2 +5,2 | 100 % −1,4 | 100 % +0,9 | 100 % −3,1 | 100 % −0,8 |
| froid 1337 (92 %) | 100 % +8,7 | 100 % +10,3 | 100 % +6,5 | 100 % −1,2 | 100 % +1,4 | 100 % −3,0 | 100 % −0,5 |
| froid 2024 (31 %) | 100 % j1 +3,8 | 100 % j1 +4,2 | 100 % j1 +3,6 | 100 % −1,7 | 100 % +0,9 | 100 % −3,4 | 100 % −1,0 |
| tempéré 42 (100 %) | 100 % +9,9 | 100 % +11,4 | 100 % +7,7 | 0 % | 0 % | 0 % | 0 % |
| tempéré 7 (0 %) | 100 % +8,2 | 100 % +9,7 | 100 % +6,2 | 100 % −0,9 | 100 % +2,0 | 82 % −2,5 | 100 % −0,4 |
| tempéré 1337 (100 %) | 100 % +9,5 | 100 % +11,4 | 100 % +7,4 | 0 % | 0 % | 0 % | 0 % |
| tempéré 2024 (4 %) | 100 % +9,1 | 100 % +10,8 | 100 % +7,1 | 100 % −0,2 | 100 % +2,2 | 35 % −1,6 | 100 % +0,3 |

(« j1 » : le passage a lieu dès la première nuit ; l'air au passage est alors celui de cette nuit, pas un
seuil.) FRD-o, dans le même régime sans ciel ni sol : +4,2 à +6,3 °C au plafond 0,8, −2,9 à −4,6 °C au
plafond 1,5, et aucun adulte du tempéré 42, 1337 et 2024 au plafond 1,5.

**Prédictions**
- **C1 tenue en partie** : au plafond 1,5, le seuil d'air du passage monte de **+3,0 °C** (sol sec, N 0 :
  −1,5 à −0,2 contre −4,5) à **+5,4 °C** (sol humide) ; prédit +4 à +8 : réfuté au sol sec, tenu au sol
  humide. Au plafond 0,8, tempéré : +8,2 à +11,4 °C, prédit +9 à +14 : tenu au sol humide, 3 seeds sur 4
  au sol sec. En froid, le plafond 0,8 fait passer tout le monde **dès la première nuit** : là, il n'y a
  plus de seuil à lire.
- **C2 réfutée** : tempéré 42 et 1337 (air minimal +3,6 et +4,3 °C) ne voient **aucun** adulte passer au
  plafond 1,5, dans les quatre états de ciel et de sol. Le seuil (−1,5 à +2,2 °C) reste sous leur air minimal.
- **C3 tenue** : le sol humide avance le passage (air +2,3 à +3 °C plus haut), N 0,51 le retarde (−1,6 à
  −2,2 °C), dans toutes les cellules où il y a des passages.
- **C4 non mesurable** : le scénario de référence ne contient aucun enfant de 1 à 12 ans ; les seuls
  « enfants » sont des nouveau-nés de l'année (0 an, suivis 44-72 jours), simulés seuls et nus, alors qu'un
  nourrisson est porté contre sa mère. Gagge n'est pas valable pour un corps de 3 kg, et la thermogenèse
  sans frisson du nourrisson n'est pas sourcée. À reprendre avec le portage.
- **C5 tenue** (écart : sur toutes les heures de sommeil de l'année, pas seulement l'hiver) : parmi les
  heures de sommeil où l'ancienne jauge est sous la porte de l'idée, **59 à 89 %** ont une sensation
  TSENS < −2 (adultes et nouveau-nés, toutes ombres). L'ancienne jauge et la sensation ne disent pas du
  tout la même chose : le froid ressenti la nuit est la règle, pas l'exception.
- **Seuil de décision non franchi** : au bout le plus doux (1,5_0,51_sec), tempéré 42 et 1337 : 0 %.
  Mais ce bout doux fait passer 100 % des adultes de la scène froide, 82 % du tempéré 7 et 35 % du
  tempéré 2024.

**Lecture** : le ciel et le sol déplacent le seuil d'air du passage de 3 à 5 °C vers le chaud ; le
plafond du frisson le déplace de ~10 °C. La scène froide reste éteinte sans conduite à tous les bouts ;
en tempéré, tout dépend encore du plafond. Ce qui manque reste les conduites nocturnes (étape 2) : dans
les huit ombres, personne ne passe en hutte ni en s'abritant, parce que personne n'y dort.

**Ce que j'ai pu manquer** : (1) la forêt est à ciel ouvert, alors que 92-100 % des heures de tempéré 42,
1337 et froid 1337 s'y passent ; si le couvert coupe une part du ciel, ces seeds passeraient plus tard.
(2) Les nouveau-nés n'ont ni portage ni domaine de validité. (3) C5 compte toute l'année ; un découpage
par saison reste à faire. (4) Le soleil du jour ne change rien aux passages (tous la nuit) : il n'a pas été
vérifié qu'il ramène le noyau au-dessus de 35 °C dans la journée.

## Débat (2026-11-18, soir, contre-lecture des ombres complètes)
1. *Le dormeur de l'ombre ne se réveille jamais : peut-être que la longueur du sommeil fixe le seuil.*
   **Vérifié, réfuté** sur `out/frdc/` : au premier passage, sommeil en cours médian **2-3 h** (p90 ≤ 6 h),
   plus longue suite médiane 9 h. Mais cela dit autre chose : passer sous 32 °C après 2-3 h de sommeil,
   c'est que le noyau était déjà bas au coucher (point 6).
2. *Le seuil de décision n'avait pas de branche « non franchi » ; le plafond (~10 °C) commande, et des
   conduites mesurées aux deux plafonds redonneront deux mondes.* **Retenu.** Les deux branches s'écriront
   désormais. Recherche d'une épreuve à > 47 W/m² de frisson : études existent (2 h à 5 °C, peu vêtus),
   non lues.
3. *Le bout haut n'est peut-être pas un bout ; le sommeil atténue le frisson.* **Retenu, et c'est le plus
   important** : le pic éveillé atteint ~4,9 × le repos (Eyolfson 2001), mais **en sommeil léger le
   frisson n'est qu'occasionnel** à 21 °C chez des hommes presque nus (Haskell 1981). Pour un **dormeur**,
   le plafond pourrait être sous 0,8 ; la défense physiologique du dormeur serait alors le **réveil**, et
   le frisson viendrait à l'éveil. Le modèle frissonne autant endormi qu'éveillé (choix de FRD-a, faute de
   source à l'époque).
4. *La pluie réchauffe le dormeur (N = 1 sans mouillure), et l'air ne dépend pas du ciel.* **Retenu** :
   heures de pluie relevées au passage (banc `2cf5ca1`) ; pas de source pour une peau nue mouillée.
5. *C5 mêle des ombres mortes et des nouveau-nés.* **Retenu** : les ombres s'arrêtent sous 24 °C, C5 se
   relit sur le noyau > 35 °C, adultes, par trimestre (banc `2cf5ca1`).
6. *Le soleil du jour n'est pas vérifié ; le passage peut venir de plusieurs nuits.* **Retenu** : noyau
   maximal des 24 h d'avant et heures depuis le dernier ≥ 35 °C, relevés au passage (banc `2cf5ca1`).
**Axe retenu** : n4 (se réveiller par le froid) avant n2 (choisir son lieu) ; il découle du point 3.

## Ombres complètes — vérifications de la contre-lecture (`2cf5ca1`, Pi, 2026-11-18, 19 h 27-19 h 47 ; `out/frdc2/`)
Même régime ; les chiffres de passage sont identiques à `out/frdc/` (l'instrument ajouté ne change rien).
- **Point 6, réfuté** : au premier passage, le noyau maximal des 24 h d'avant vaut **36,9-37,1 °C** (p10 ≥
  36,8) et le noyau était encore ≥ 35 °C **3 h avant** (p90 ≤ 6 h), à tous les bouts. Le passage n'est pas
  une accumulation de nuits : c'est **une seule soirée**, de ~37 °C à moins de 32 °C en quelques heures,
  dont 2-3 h de sommeil. Le jour (soleil, activité) remonte le noyau.
- **Point 4, faible** : pluie dans les 24 h d'avant le passage pour 0 à 8 passages sur 46-236.
- **Point 5, C5 relue** (adultes, noyau > 35 °C, heures sous la porte de l'idée, part de TSENS < −2 par
  trimestre) : en dormant, **37-96 %** selon la saison (≥ 77 % au trimestre le plus froid) ; éveillé, 10-90 %.
  C5 tient pour le sommeil d'hiver ; l'été, la nuit reste fraîche (37-64 %).

**Lecture** : la chute d'une soirée est rapide (> 1 °C/h), et le dormeur du modèle frissonne autant
qu'éveillé, alors que le frisson n'est qu'occasionnel en sommeil léger (Haskell 1981). Les deux vont dans le
même sens : la défense réelle d'un dormeur nu est de **se réveiller** (puis frissonner, bouger, se
rapprocher). C'est n4. Deux choses manquent pour le coder : la température de peau ou la sensation qui
réveille (non trouvée), et la part de frisson gardée en dormant (qualitative seulement).

## Décision de l'utilisateur (2026-11-18, soir)
n4 (se réveiller par le froid) avant n2. Deux choix faute de chiffres : le frisson en dormant aux deux bouts
(0 et le plafond éveillé) ; le réveil sur un seuil de sensation de Gagge aux deux bouts (−2 « froid » et
−3 « très froid »).

## n4 en ombre — conception et prédictions (2026-11-18, soir, écrites avant le banc)
**Instrument** (`froid.rs`, observation seule ; la simulation ne change pas) : l'ombre d'un dormeur se
**réveille** quand sa sensation passe sous le seuil. Éveillée, elle est au repos assis (activité `Idle` du
modèle, 1,4 × BMR), debout ou accroupie (vue du ciel 0,5, sans contact : **choix**), frisson plein ; elle reste
éveillée au moins une heure, et se rendort quand sa sensation remonte au-dessus du seuil, tant que l'humain
de la simulation dort. Les heures éveillées sont comptées (le sommeil perdu n'a pas encore de coût).
Ombres : plafond {0,8 ; 1,5} × frisson en dormant {0 ; plein} × réveil {jamais ; −2 ; −3} = 12. Milieu
**dur** pour toutes : ciel clair (N 0) et sol humide. Si le réveil suffit là, il suffit partout ; s'il ne
suffit pas, il faudra regarder le bout doux.

**Régime** : `main`, ANO × 0, j135, 1 an, 4 seeds × 2 scènes, Pi ; adultes suivis ≥ 200 jours.

**Prédictions**
- W1. Tempéré, plafond 1,5, réveil à −2 ou −3 : **moins de 10 %** des adultes passent sous 32 °C, dans les
  quatre seeds (éveillé au repos, le plafond haut tient −5 °C ; FRD-a). Plafond 0,8 : tempéré 42 et 1337
  (air minimal +3,6 et +4,3) sous 10 % ; tempéré 7 et 2024 (nuits à −5 °C) **plus de 50 %**.
- W2. Scène froide (nuits vers −20 °C) : le réveil ne sauve pas ; **plus de 90 %** passent sous 32 °C
  dans toutes les ombres.
- W3. Sans réveil, le frisson en dormant à 0 avance le passage : l'air au passage est **+1 à +4 °C** plus
  haut qu'avec le frisson plein.
- W4. Tempéré, réveil à −2 : au trimestre le plus froid, **2 à 6 h** éveillées par nuit en médiane (ordre de
  grandeur de validation : les Hadza passent 2,4 h éveillés par nuit ; pas un réglage).
- **Seuil de décision**, les deux branches :
  - si le réveil garde le tempéré sous 10 % au plafond 1,5 mais pas au plafond 0,8, le plafond reste la
    charnière ; on passe à n2 (dormir à l'abri) puis n3 (se serrer), qui agissent aux deux plafonds ;
  - si le réveil ne garde pas le tempéré sous 10 % même au plafond 1,5, le réveil seul ne protège pas
    d'une nuit tempérée : n2 et n3 deviennent urgents, et le coût du sommeil perdu reste à poser ;
  - si le réveil garde le tempéré sous 10 % aux deux plafonds, n4 suffit en tempéré et la scène froide
    demande le feu (FRD-feu).

## n4 en ombre — mesuré (`b6c1767`, Pi, 2026-11-18, 20 h 02-20 h 25, heure de Paris ; `out/frdw/`)
Régime : `main`, ANO × 0, j135, 1 an, 4 seeds × 2 scènes ; milieu dur (ciel clair, sol humide) ; adultes
suivis ≥ 200 jours. Part passée sous 32 °C (air médian au passage) ; heures éveillées par nuit au
trimestre le plus éveillé (médiane des adultes). fd = frisson gardé en dormant.

| ombre | froid (4 seeds) | tempéré 42 / 7 / 1337 / 2024 |
|---|---|---|
| 0,8 fd0, jamais | 100 % (+4,8 à +10,9) | 100 % (+20,4 / +12,3 / +19,4 / +14,4) |
| 0,8 fd0, réveil −2 | 100 % (+3,9 à +10,3) ; 0,1-2,5 h | 100 % (+11,4 à +12,9) ; 2,7-3,6 h |
| 0,8 fd1, jamais | 100 % (+4,2 à +10,3) | 100 % (+9,7 à +11,4) |
| 0,8 fd1, réveil −2 | 100 % (+3,6 à +7,2) ; 2,3-3,1 h | 100 % (+7,0 à +8,3) ; 3,3-3,5 h |
| 1,5 fd0, jamais | 100 % (+5,2 à +10,9) | 100 % (+12,3 à +20,4) |
| 1,5 fd1, jamais | 100 % (+0,8 à +1,4) | 0 % / 100 % (+2,0) / 0 % / 100 % (+2,2) |
| 1,5 fd1, réveil −2 | 100 % (−1,9 à −1,0) ; 3,5-3,9 h | 0 % / 100 % (−0,8) / 0 % / 100 % (−0,6) ; 3,3-5,5 h |
| 1,5 fd1, réveil −3 | comme −2 ; 3,2-3,7 h | comme −2 ; 3,2-5,2 h |

**Prédictions**
- **W1 réfutée** : le réveil ne garde pas le tempéré sous 10 % au plafond 1,5 (7 et 2024 : 100 %) ; il ne
  déplace le passage que de **~2,8 °C** d'air (+2,0 → −0,8). 42 et 1337 restent à 0 %, comme sans réveil.
- **W2 tenue** : scène froide, 100 % partout.
- **W3 réfutée en grandeur** : sans frisson en dormant, le passage avance de **+7 à +12 °C** d'air, pas de
  +1 à +4 ; un dormeur nu passe alors sous 32 °C par +12 à +20 °C d'air.
- **W4 tenue** : 2 à 5,5 h éveillées par nuit au trimestre le plus froid (Hadza : 2,4 h).
- Seuils −2 et −3 : presque identiques.

**Le bout « frisson nul en dormant » est contredit par sa propre source** (`thermal::tests::haskell_21`) :
un dormeur nu au BMR, 8 h en chambre à 21 °C, finit à **33,8 °C** de noyau sans frisson, 36,4 avec la
moitié du frisson, 36,6 avec tout. Chez Haskell 1981, à 21 °C, des hommes presque nus dormaient et leur
consommation d'O₂ **montait** en sommeil : la production de chaleur ne s'éteint pas. Le bout 0 est écarté ;
le frisson en dormant est entre la moitié et le tout (les deux donnent le même noyau à 21 °C).

**Où se fait le passage avec réveil** : 85-95 % des passages ont lieu **après le rendormissement**, 2 h
après le dernier noyau ≥ 35 °C. Deux artefacts de l'instrument, à corriger avant de conclure :
1. **le sol oublie** : `lying_s` repart de zéro à chaque recoucher, comme si l'on se couchait sur un sol
   neuf et froid ; on se recouche au même endroit, sur le sol qu'on a chauffé ;
2. **on se rendort trop tôt** : la sensation de Gagge, dominée par la peau quand le sang se retire, remonte
   en une heure debout alors que le noyau est encore bas ; l'ombre se recouche refroidie.
Le seuil de décision (« le réveil ne protège pas même au plafond 1,5 ») est donc **suspendu** : ce qu'il
mesure est en partie l'instrument.

## n4 en ombre, deuxième passage — conception et prédictions (2026-11-18, soir, écrites avant le banc)
L'utilisateur n'a pas tranché la règle de rendormissement : les deux candidates sont des bouts. Correction
`aa5c435` : le sol chauffé se refroidit au même rythme qu'il s'est chauffé (choix de forme ; test rouge
avant, vert après). Ombres : plafond {0,8 ; 1,5} × frisson gardé en dormant {0,5 ; 1} (0 écarté par Haskell)
× rendormissement {sensation ≥ −2 (l'ancienne règle, pour isoler le sol) ; sensation ≥ −1 ; noyau ≥ 36 °C},
réveil à −2. Même milieu dur, même régime que `out/frdw/`.

**Prédictions**
- R1 (le sol seul : ancienne règle, fd 1, contre `out/frdw/` réveil −2) : l'air au passage baisse de **0,5 à
  2 °C**. Réfuté sous 0,3 ou au-dessus de 4.
- R2 (rendormir à −1) : tempéré, plafond 1,5, fd 1 : l'air au passage baisse encore d'au moins 2 °C ; 7 et
  2024 sous **50 %**.
- R3 (rendormir au noyau ≥ 36 °C) : tempéré, plafond 1,5 : 7 et 2024 sous **10 %** ; plafond 0,8 : plus de
  50 % ; au plus **8 h** éveillées par nuit au trimestre le plus froid.
- R4 : scène froide, plus de 90 % partout.
- R5 : fd 0,5 et fd 1 à moins de 2 °C d'air l'un de l'autre.
- **Seuil de décision** : (a) si R3 garde le tempéré sous 10 % au plafond 1,5 mais pas à 0,8 : le plafond
  reste la charnière, n2 et n3 ensuite ; (b) si même R3 ne garde pas le tempéré au plafond 1,5 : n2 et n3
  urgents ; (c) si R3 le garde aux deux plafonds : n4 suffit en tempéré, et la scène froide demande le feu.

## n4, deuxième passage — mesuré, et ce qu'il révèle (`6af08aa`, Pi, 20 h 40-21 h 05 ; `out/frdw2/`)
Les trois règles de rendormissement et la mémoire du sol **ne changent rien** à l'air au passage : les
chiffres sont identiques à `out/frdw/` au dixième près (tempéré 7 et 2024, plafond 1,5, fd 1 : −0,8 et
−0,6 °C ; scène froide 100 % partout ; fd 0,5 : +3,6 à +5,4 °C, 95-100 %). Seules changent les heures
éveillées (2,1-5,5 h par nuit). R1, R2, R3 réfutées ; R4 tenue ; R5 réfutée (fd 0,5 contre 1 : 4-6 °C).

**Trace d'un humain, heure par heure** (`FROID_TRACE`, tempéré 7, id 0, ombre 1,5_fd1_n36, j184-187 ;
`out/frdt/t.log`) : le noyau de l'ombre **saute de 2 à 4 °C en une heure** selon l'activité de la
simulation. Debout au repos à −2 °C : 36,7 → 34,8 ; couché ensuite : → 32,0 ; en marchant l'heure
d'après : 32,4 → 36,7. La peau moyenne est à 9-12 °C toute la nuit.

**Le défaut est dans le modèle, pas dans les conduites** : dans le Gagge à deux compartiments, la part de
masse rangée dans la « peau » vaut α = 0,04 + 0,745/(débit + 0,585). Vasoconstrictée (débit ~0,5), α ≈ 0,73 :
le « noyau » ne pèse plus que ~27 % du corps (12-13 kg pour un adulte du modèle), et un écart de 16 W/m²
entre production et pertes le déplace de ~2 °C/h ; la « coque » de 73 % du corps est à 10 °C. Or le noyau
réel ne bouge pas ainsi : le réchauffement passif d'une hypothermie légère va de **0,5 à 2 °C/h** (sourcé),
et la marche fait ici **+4,3 °C/h**. Ce modèle de confort est hors de son domaine dans le grand froid nu :
ses « passages sous 32 °C » mesurent la labilité de son noyau, pas une hypothermie. **Tous les seuils d'air
au passage de FRD-o, des ombres complètes et de n4 en dépendent** ; les comparaisons relatives (le ciel, le
sol, le plafond déplacent le passage) restent qualitatives. (Par ailleurs, le changement de α d'une minute à
l'autre redistribue la masse sans redistribuer la chaleur : à vérifier.)

## Décision de l'utilisateur (2026-11-18, soir)
Remplacer le Gagge à deux compartiments par un **modèle à plusieurs couches** (noyau, muscle, graisse, peau,
à masses fixes ; famille Stolwijk, Fiala). Sources d'abord.

## FRD-m — le modèle à couches : conception et prédictions (2026-11-18, nuit, écrites avant le code)
**Modèle** (`crates/sim/src/layers.rs`, fonction pure, non branchée) : JOS-3 réduit, constantes recopiées.
- Les 17 segments de JOS-3, chacun un noyau et une peau à **masses fixes** ; muscle et graisse à la tête
  et au bassin ; un **sang central** qui perfuse chaque nœud (1,067 Wh/(L·K) × débit). **Choix** : pas de
  nœuds artère, veine et veine superficielle, donc **pas d'échange à contre-courant** dans les membres
  (il économise la chaleur dans le froid : le modèle réduit perdra plutôt trop).
- Régulation de JOS-3 : frisson, vasomotricité, sueur, sur les erreurs de noyau (tête) et de peau
  (récepteurs). Le frisson total garde le plafond tenable (deux bouts) et la part gardée en dormant.
- Échanges avec le milieu : ceux de `thermal` (température opérative, ciel, sol, soleil), appliqués à chaque
  segment selon sa surface ; respiration au noyau du thorax ; contact au sol réparti sur toutes les peaux.
- Mise à l'échelle au corps du modèle (masse et surface de Costeff), comme JOS-3.
- Pas de temps : 30 s (le plus petit nœud, la peau d'une main, a une constante ~2 min).

**Test rouge d'abord** (le défaut trouvé, une grandeur) : un corps refroidi la nuit, qui passe d'une heure de
repos à une heure de marche, ne doit pas voir son noyau bouger de plus de **2 °C/h** (réchauffement passif
d'une hypothermie légère 0,5-2 °C/h, sourcé). Le Gagge actuel doit y échouer (+4,3 °C/h dans la trace).

**Prédictions**
- M1. Neutralité : nu au repos à 29 °C, le noyau de la tête reste à ±0,3 °C de 37 °C en 8 h.
- M2. Le test rouge passe : |Δnoyau| ≤ 2 °C/h en changeant d'activité, aux deux plafonds.
- M3. À −20 °C nu au repos, 30 °C centraux en **1 à 15 h** (Tikuisis 2,5 h, prédiction spéculative).
- M4. Réchauffement passif depuis 34,5 °C à 28 °C d'air : 0,25 à 3 °C/h.
- M5. Les extrémités refroidissent les premières : après 2 h à 5 °C, la peau des mains et des pieds est
  plus froide d'au moins 5 °C que celle du thorax.
- Ce qui réfuterait le modèle réduit : M1 ou M2 échoue ; alors l'absence de contre-courant ou une erreur de
  recopie est en cause, et l'on relit avant d'aller plus loin.

## FRD-m — mesuré (2026-11-18, nuit ; `layers::tests`, fonction pure)
Test rouge écrit d'abord sur le Gagge (`thermal::tests::le_noyau_ne_saute_pas…`, ignoré) : **32,24 → 34,97 °C
en une heure** (plafond 0,8). Sur le modèle à couches réduit (sans vaisseaux ni contre-courant) :
- **M1 tenue** : neutralité à 29 °C, tête 36,96, rectale 36,92 °C sur 8 h, peau 34,4.
- **M3 tenue** : à −20 °C, rectale sous 30 °C entre la 2ᵉ et la 3ᵉ heure (Tikuisis 2,5 h).
- **M4 tenue** : réchauffement passif dans la fourchette.
- **M2 réfutée** : au plafond 0,8, après le froid, 32,08 → 27,85 °C en une heure ; à −20 °C, −3 à −4 °C/h
  dès que le frisson s'éteint sous 31 °C ; plus vite que la moyenne de Tikuisis (2,8 °C/h).
- **M5 réfutée** : après 2 h à 5 °C, thorax 23,4 °C, main 19,8, pied 16,9 (écart ≥ 5 °C prédit).
- Hors prédiction, mais grave : nu au repos à +5 °C, plafond 1,15, la rectale perd **4,4 °C en 8 h** (32,5)
  et la perte sèche reste à 115-150 W/m², contre une baisse de 0,8 °C chez les témoins peu couverts de
  Hammel à 3 °C. La conductance noyau-peau recopiée vaut ~16,6 W/(m²·K) au total, trois fois le minimum de
  Gagge (5,28) ; la peau du tronc reste chaude et perd beaucoup.
**Seuil écrit avant** : M2 réfutée, donc on relit avant d'aller plus loin. Deux causes possibles, une à la
fois : (1) une erreur de recopie ou d'unité dans les conductances (lues une ou deux fois par un outil, pas
comparées à l'original) ; (2) l'absence du contre-courant et des veines superficielles, qui sont dans JOS-3
justement ce qui garde la chaleur dans le froid. Ordre : relire d'abord la source (moins cher), puis les
vaisseaux.

## FRD-m, deuxième version : la circulation complète de JOS-3 (2026-11-18, nuit)
Lecture directe du code (`curl` des fichiers bruts de pythermalcomfort) : **les constantes recopiées étaient
justes** (conductances, bandes de graisse, mise à l'échelle par wr et bsar identiques). Deux écarts avec
JOS-3 corrigés : la **circulation** (artère, veine, veine superficielle, contre-courant, anastomoses des
mains et des pieds, sang central : 85 nœuds, schéma implicite par Gauss-Seidel) et les **consignes** par
segment tirées d'un équilibre passif à la neutralité (29 °C opératifs, choix ; JOS-3 la tire du PMV).
Mesuré (`layers::tests`) : neutralité stable (tête 37,45 → 37,38 °C en 8 h ; la prédiction M1 « ±0,3 de 37 »
est réfutée par la définition même des consignes : l'équilibre neutre est à 37,4) ; M3 tenue (−20 °C : 30 °C
rectaux vers 2,9 h, Tikuisis 2,5 h) ; M4 tenue ; **M5 tenue** (main et pied ≥ 5 °C sous le thorax à 5 °C) ;
**M2 réfutée** autrement : le noyau ne remonte plus en marchant (le saut de Gagge a disparu), mais une
heure de repos assis à −1 °C sous ciel clair le fait chuter de 3-4 °C (le surplus d'activité est rangé par
JOS-3 dans les membres, dont le débit sanguin monte : du sang chaud traverse des membres froids). Un essai
(ranger le surplus du repos avec le métabolisme de base) déplace les consignes et fait chuter la marche de
5,5 °C/h : abandonné, ce n'est pas un mécanisme sourcé.

**Validation habillée, prédiction écrite avant** (Horvath 1946, `../SOURCES.md`) : assis 3 h, 1 met,
isolation ajoutée 4 clo (0,62 m²·K/W), air calme, à −17,8 et −40 °C, corps de 67,6 kg et 1,79 m². Le modèle
tient si : chute rectale à 3 h **≤ 1,2 °C** (mesuré 0,7-1,0, témoin à 22 °C 0,8) ; métabolisme de la 3ᵉ heure
**+20 à +100 %** ; peau moyenne à 3 h **22 à 30 °C** ; aux deux plafonds. Les deux modèles (Gagge et couches)
passent la même épreuve.
**Mesuré** (`layers::tests::horvath`) : à −17,8 et −40 °C, aux deux plafonds, couches : rectale −0,28 et
−0,37 °C, métabolisme +38 % et +80 %, peau 30,9 et 28,3 °C ; Gagge : −0,15 et −0,23 °C, +25 % et +59 %,
peau 28,0 et 25,1. Mesuré chez Horvath : −0,7 et −0,7 °C, +28 % et +74 %, peau 27,2 et 24,5. **Les deux tiennent**
la chute rectale et le métabolisme ; la peau des couches est trop chaude de 3-4 °C (30,9 sort de 22-30). Le plafond
du frisson ne mord pas sous 4 clo. **Habillés, les deux modèles s'accordent ; nus, ils divergent** (Gagge : la
marche réchauffe et le noyau saute ; couches : la marche et le repos nus à −1 °C refroidissent de 3-4 °C/h). Sans
mesure sur des corps nus, rien ne départage les deux dans le régime qui compte pour Cairn.

**Validation en marche, prédiction écrite avant** (Horvath & Golden 1947, `../SOURCES.md`) : 1 h à 1,34 m/s,
256 W/m² de production, 1,5 clo (0,23 m²·K/W, milieu de 1-2), corps 64 kg et 1,71 m², à −16,1, −27,2 et −46,7 °C.
Le modèle tient si la rectale **monte** (Δ ≥ 0, mesuré +0,2 à +0,6) et si la peau moyenne finit à ±4 °C de la
mesure (29,2 / 25,9 / 25,1), aux deux plafonds. Le Gagge et les couches passent la même épreuve.
**Mesuré** (`layers::tests::horvath_marche`), aux deux plafonds (le frisson ne joue pas) — rectale Δ, peau moyenne
après 1 h, à −16,1 / −27,2 / −46,7 °C : **couches** +1,09 / +0,83 / +0,12 °C, peau 28,5 / 25,7 / 22,1 ; **Gagge**
+0,44 / +0,42 / +0,31, peau 30,0 / 27,0 / 19,0 ; **mesuré** +0,5 / +0,6 / +0,2, peau 29,2 / 25,9 / 25,1. Les couches
tiennent les deux critères partout (la rectale monte un peu trop au moins froid) ; le Gagge tient la rectale mais sa
peau sort de ±4 °C à −46,7 (19,0 contre 25,1). **En marche soutenue sous 1-2 clo, le modèle à couches est le
meilleur des deux.** Il reste sans validation le corps nu au repos ou en marche lente, le régime de Cairn :
Adolph & Molnar 1946 (presque nus dehors) est la référence citée ; son téléchargement chez l'éditeur a été
refusé par la session (accès payant).

## Décision de l'utilisateur (2026-11-18, nuit)
**On adopte le modèle à couches** (`layers.rs`), validé habillé (Horvath 1946 et 1947), le corps nu au repos restant
sans validation. Suite : refaire les ombres avec lui.

## Ombres à couches (FRD-o refait) — conception et prédictions (2026-11-18, nuit, écrites avant le banc)
**Instrument** (`froid.rs`, observation seule) : chaque humain porte quatre ombres `Layers` (créées à l'équilibre
neutre de son corps, Costeff, BMR du modèle) ; même exposition que les ombres complètes (posture, ciel, sol,
soleil, abri, forêt à ciel ouvert, air calme), frisson gardé en dormant. Ombres : plafond {0,8 ; 1,5} × milieu
{**dur** : N 0, sol humide ; **doux** : N 0,51, sol sec}. Pas de réveil. Grandeur : premier passage de la
**rectale** sous 32 °C. Coût mesuré : 1,1 ms par heure de corps ici.

**Régime** : `main`, ANO × 0, j135, 1 an, 4 seeds × 2 scènes, Pi ; adultes suivis ≥ 200 jours.

**Prédictions** (comparées aux ombres complètes de Gagge, `out/frdc/`, mêmes milieux)
- L1. Le modèle à couches refroidit plus vite au repos nu (trace : −3 °C en 8 h à +5 °C sans ciel, contre ~0 pour
  le Gagge) : au plafond 1,5, milieu dur, l'air au premier passage monte de **+3 à +8 °C** par rapport au Gagge
  (−1,5 à +2,2) ; tempéré 42 et 1337 (aucun passage au Gagge) : **plus de 50 %** passent.
- L2. Le plafond pèse moins qu'au Gagge (où il déplaçait le seuil de ~10 °C) : écart d'air au passage entre 0,8 et
  1,5 **sous 6 °C**, parce que le frisson n'est plus seul à porter le noyau.
- L3. Des passages ont lieu **éveillé** (repos, cueillette) : au moins 20 % (Gagge : presque tous en dormant).
- Seuil de décision (deux branches) : si le milieu doux au plafond 1,5 fait passer plus de la moitié des adultes du
  tempéré 42 et 1337, un humain nu ne tient pas un hiver tempéré sans conduite ni technique : les conduites
  nocturnes (abri, se serrer) et le feu deviennent la suite, avant tout branchement ; sinon, le branchement de la
  santé sur la rectale peut se préparer avant les conduites.

## Ombres à couches — mesuré (`9c6ffdb`, Pi, 2026-11-18, 22 h 14-23 h 14, heure de Paris ; `out/frdl/`)
Régime : `main`, ANO × 0, j135, 1 an, 4 seeds × 2 scènes ; adultes suivis ≥ 200 jours. Part passée sous 32 °C de
rectale ; air médian au premier passage.

| scène | 0,8 dur | 0,8 doux | 1,5 dur | 1,5 doux |
|---|---|---|---|---|
| froid 42 / 7 / 1337 / 2024 | 100 % ; +5,5 / +4,9 / +10,4 / +3,2 | 100 % ; +5,5 / +5,1 / +10,1 / +3,3 | 100 % ; +5,6 / +5,2 / +8,1 / +3,4 | 100 % ; +3,6 / +4,2 / +4,8 / +3,4 |
| tempéré 42 / 7 / 1337 / 2024 | 100 % ; +14,5 / +11,8 / +14,2 / +13,5 | 100 % ; +11,3 / +10,2 / +11,2 / +11,4 | 100 % ; +9,1 / +7,9 / +8,9 / +8,7 | 100 % ; +5,7 / +4,9 / +5,6 / +5,8 |

- **L1 tenue** : au plafond 1,5, milieu dur, le passage arrive par +7,9 à +9,1 °C d'air en tempéré (Gagge : +2,0 et +2,2
  pour 7 et 2024, soit +5,9 et +6,5 °C ; prédit +3 à +8) ; tempéré 42 et 1337 : 100 % (aucun au Gagge ; prédit > 50 %).
- **L2 tenue** : l'écart entre plafonds est de 5,4-5,6 °C en tempéré (prédit < 6 ; Gagge ~10).
- **L3 tenue, et bien au-delà** : 85-100 % des passages ont lieu **éveillé**, et presque tous **en marchant**
  (tempéré, 1,5 doux : 155 sur 158), **à l'aube** (heure médiane 3-5 h), 3 à 5 h après la dernière rectale ≥ 35 °C,
  la rectale ayant été à ~37,4 °C dans les 24 h. Scénario : la nuit nue refroidit le corps jusque vers 33-34 °C, puis
  la marche du matin envoie le sang chaud dans des jambes froides et la rectale chute sous 32 °C.
- **Seuil de décision franchi** (branche écrite avant) : au bout doux (1,5, nébulosité 0,51, sol sec), tempéré 42 et
  1337 passent à 100 %. **Un humain nu ne tient pas une nuit d'hiver tempéré sans conduite ni technique** : conduites
  nocturnes (abri, se serrer) et feu avant tout branchement.

**Ce que j'ai pu manquer** : le passage tient à la **chute de la rectale en marchant après une nuit froide**, un
mécanisme réel (le sang refroidi des membres revient au tronc, « afterdrop ») mais dont **l'ampleur n'est pas validée**
dans ce modèle : JOS-3 augmente le débit des membres de 1 L/h par 1,163 W de travail, et la marche nue à −1 °C y
fait perdre 3-4 °C/h. Si l'ampleur réelle est plus faible, les passages viennent plus tard et par un air plus froid.
À sourcer : la chute rectale quand un sujet refroidi se met à marcher (Giesbrecht et al., exercice après immersion).

## La chute à la marche contre Giesbrecht — prédiction (2026-11-18, nuit, écrite avant)
Protocole rejoué (`layers::tests::afterdrop`) : corps de 70 kg nu refroidi à l'air à −20 °C jusqu'à 35,3 °C rectaux
(l'eau n'est pas modélisée : refroidissement rapide comme une immersion), puis 2 h à 22 °C, 0,5 clo (**choix** : la
tenue n'est pas lue), soit en exercice (3,5 met, 1,1 m/s), soit au repos (frisson). Le modèle tient si la chute
supplémentaire en exercice est de **0,3 à 1,6 °C** (0,65-1,1 ± 0,4 mesurés), plus grande qu'au repos, et si la
rectale **remonte** au-dessus de 35,3 °C dans les 2 h. Réfuté si la chute en exercice dépasse 2 °C ou si la rectale
ne remonte pas : alors le débit sanguin du travail de JOS-3 surestime la chute, et les passages à la marche de l'aube
sont à revoir.
**Mesuré** (`layers::tests::afterdrop`, pas d'une minute) : refroidi en 71-92 min à 35,3 °C rectaux, puis à 22 °C :
**exercice** chute de **0,97-1,04 °C**, au plus bas à 16-17 min, puis remontée (~3,6 °C/h ; 38,2 °C à 2 h) ; **repos**
chute de 0,34 (plafond 1,5) à 0,66 °C (plafond 0,8). Mesuré par Giesbrecht : 0,65-1,1 °C en exercice, 0,35-0,41 au
frisson, remontée 3,45 °C/h. **Prédiction tenue** : la chute à la marche du modèle a la bonne ampleur, la bonne durée
et le bon signe (plus forte en exercice qu'au repos). Les passages à l'aube des ombres à couches reposent donc sur un
mécanisme validé en ampleur : la nuit nue amène la rectale vers 33-34 °C, la marche y ajoute ~1 °C de chute. (Réserve :
Giesbrecht mesure l'œsophage, le modèle donne la rectale ; refroidissement dans l'eau, rejoué à l'air.)

## Conduites nocturnes en ombre (n2-n3, plafond de ce qu'elles peuvent) — conception et prédictions (2026-11-18, nuit)
Décision de l'utilisateur : on continue (conduites, puis feu). Avant de toucher au cerveau, l'instrument mesure le
**plafond** de ce que les conduites peuvent apporter : l'ombre de chaque humain fait la conduite **chaque fois qu'il
dort**, quoi que fasse la simulation (contrefactuel ; aucune décision simulée).
- **Abri** : en dormant, parois à l'air à la place du ciel (borne `sheltered`), sol inchangé (humide ou sec selon le
  milieu), contact 0,175.
- **Se serrer** : une part `huddle` de la peau qui ne touche pas le sol est couverte par d'autres corps et ne perd rien
  (borne : le voisin est à la même température de peau). **Non sourcé chez l'humain** ; animaux : surface exposée
  réduite de 29 à 39 % (`../SOURCES.md`). Deux bouts : **0,15 et 0,30**.
- Ombres : plafond {0,8 ; 1,5} × conduite {abri ; abri + serrés 0,15 ; abri + serrés 0,30}, **milieu doux** (celui du
  seuil de décision). Témoin : `out/frdl/` (sans conduite, mêmes milieux).

**Prédictions** (régime de `out/frdl/` : `main`, ANO × 0, j135, 1 an, 4 seeds × 2 scènes, Pi)
- C1. L'abri seul retarde le passage : en tempéré, plafond 1,5, l'air au passage baisse de **2 à 5 °C** (de +5,7 vers
  0 à +4) ; la part passée reste au-dessus de 50 % (le sol et l'air nu suffisent à refroidir la nuit).
- C2. Abri + serrés 0,30, plafond 1,5 : en tempéré, **moins de 50 %** passent sous 32 °C ; en froid, encore plus de
  90 %.
- C3. Les passages restent surtout **à la marche de l'aube** (≥ 70 %).
- **Seuil de décision**, deux branches : si C2 tient (les conduites sauvent le tempéré au plafond haut), on code les
  conduites dans le cerveau (lieu de sommeil, regroupement) et le feu suit pour la scène froide ; si même abri + serrés
  0,30 laisse passer plus de la moitié du tempéré, les conduites ne suffisent pas sans technique : on passe d'abord au
  feu et à la litière (techniques), les conduites venant ensuite.

## Conduites nocturnes en ombre — mesuré (`e2dddac`, Pi, 2026-11-19, 0 h 02-1 h 37, heure de Paris ; `out/frdn/`)
Milieu doux, adultes suivis ≥ 200 jours. Part passée sous 32 °C (air médian au passage) :
- **Tempéré, plafond 1,5** : abri 100 % (+4,9 à +5,1 °C) ; abri + serrés 0,15 : 97-100 % (+4,7 à +5,0) ; abri + serrés
  0,30 : **87-100 %** (+4,3 à +4,9). Sans conduite (`out/frdl/`) : 100 % (+4,9 à +5,8).
- Tempéré, plafond 0,8 : 100 % partout (+8,8 à +10,7). Froid : 100 % partout (+3,1 à +9,8).
- **C1 réfutée** : l'abri ne déplace le passage que de 0,4-0,8 °C d'air (prédit 2 à 5). **C2 réfutée** : abri + serrés
  0,30 laisse passer 87-100 % du tempéré (prédit < 50 %). **C3 tenue** : 95-100 % des passages ont lieu **éveillé, en
  marchant** (tempéré, 1,5, serrés 0,30 : 140 sur 150), entre 3 et 5 h du matin.
- Le seuil écrit avant dirait « techniques d'abord (feu, litière) ». **Suspendu** : les conduites de sommeil n'agissent
  pas parce que le passage n'a pas lieu en dormant. La trace d'un humain (`out/frdt/`, tempéré 7, j184-187) montre un
  **emploi du temps d'hiver inversé** : sommeil 22 h-minuit, éveil et marche dans le noir de 1 h à 6 h, sommeil de 7 h à
  midi au soleil. Hypothèse : l'ancienne jauge `cold` réveille la nuit (`sim`, réveil par le froid) et le sommeil revient
  quand il fait chaud. À mesurer sur toute la population avant de conclure (décision de nuit).

## L'emploi du temps d'hiver — mesuré (`froid` sans ombres, Pi, 2026-11-19, 1 h 38-1 h 57 ; `out/frdh/`)
Adultes, 4 seeds × 2 scènes, 1 an, part qui dort selon l'heure (trimestres T0 et T3 = les plus froids) :
- tempéré T0 : 41-45 % de 0 h à 6 h, **9-15 % de 10 h à 16 h**, pic 61-62 % à 20-21 h ; froid T0 : 32-40 % de 1 h à 7 h,
  pic 61 % à 20 h. Même forme l'été (pic 63 % à 22-23 h, 30-36 % à 5-6 h).
- Entre 2 h et 5 h (hiver, tempéré) : dort 41 %, **marche 22 %, mange 17 %, boit 13 %**, inactif 7 % ; froid : marche 21 %,
  s'abrite 16 %, mange 11 %, boit 9 %.
**Lecture** : le sommeil du modèle n'est réglé que par la fatigue (+1/16 par heure éveillée, −1/8 par heure de sommeil :
8 h de sommeil après 16 h d'éveil) ; la nuit ne fait que multiplier l'envie de dormir par ~2 (`night_factor` 0,55 → 1,15).
Rien n'accroche le sommeil à la nuit, et l'éveillé nocturne n'a pas d'option « rester au camp » : il marche, mange et
boit dans le noir, et c'est là qu'il refroidit. Le réel (`../SOURCES.md`, « Sommeil ») : endormissement 3,3 h après le
coucher du soleil, 5,7-7,1 h de sommeil et ~2,4 h d'éveil **au lit** (Yetish 2015, Samson 2017). Ce défaut est en amont
du froid : tant qu'il existe, aucune conduite de sommeil ne peut agir (abri et serrés n'y font rien, mesuré).

**Proposition (décision de nuit, à contester)** : un chantier **SOM — le sommeil suit le jour**, porte B (mécanisme
absent) : (1) le modèle à deux processus de Borbély (pression de sommeil S, rythme circadien C entraîné par la lumière),
paramètres à sourcer en fourchette ; (2) l'éveillé de nuit **se repose au camp** (une option « se reposer » dont la
valeur suit l'obscurité, comme les autres suivent `sight`), sans horaire écrit. FRD attend SOM : les conduites contre le
froid n'ont de prise qu'une fois les nuits passées au camp.

## Débat (2026-11-19, nuit, pré-mortem de SOM) — réponses
1. *Rien ne mesure que SOM sauverait FRD ; l'abri et les serrés n'ont été appliqués qu'en dormant, la moitié de la nuit.*
   **Retenu** : une ombre « nuit au camp » (du coucher au lever du soleil : repos, abri, serrés) avant tout code de SOM.
2. *Deux explications concurrentes : le réveil à 4-5 h vient de la fatigue (8 h après un coucher à 20-21 h), et des marches
   nocturnes peuvent viser la forêt pour s'abriter sur l'ancienne jauge.* **Retenu, fait d'abord** : compter la cause de
   chaque réveil et la tâche de chaque marche nocturne.
3. *On mesure sous un comportement mené par l'ancienne jauge.* **Retenu** : si le point 2 attribue réveils ou marches au
   froid, brancher d'abord la sensation (en ombre) ; SOM après.
4. *« Se reposer selon l'obscurité » est un script ; Borbély est un mécanisme.* **Retenu** : SOM-a (rythme circadien seul,
   sourcé aux deux bouts) séparé de SOM-b (l'inaction vaut ce qu'elle épargne : chaleur, énergie, risque ; pas une courbe
   posée sur l'obscurité). Les chiffres de Yetish valident, ils ne règlent pas.
5. *La part endormie à 3 h chez des chasseurs-cueilleurs n'est pas sourcée.* **Retenu** : au sourceur.
6. *Rien n'est prédit de ce que SOM casserait (soif sans `sight`, faim d'hiver, liens, chasse).* **Retenu** : prédictions
   sur `acceptation` et `nourriture` avant tout code.
**Décision de nuit** : l'ordre du contradicteur (2, puis 1, puis selon les résultats : sensation, SOM-a ou le feu).

## Les causes des réveils — mesuré (`froid`, Pi, 2026-11-19, 2 h 01-2 h 20 ; `out/frdr/`)
Hiver (trimestres 0 et 3), 4 seeds : **76 % (tempéré) et 84 % (froid) des réveils n'ont ni la fatigue, ni la soif, ni
le froid pour cause** ; sommeil médian **3 h** (tempéré) et **4 h** (froid) ; réveils étalés sur toute la nuit (4-7 %
par heure). Le froid de l'ancienne jauge ne réveille personne (0 %). Éveillés de 0 à 6 h : boire 23 %, manger 18 %,
inactif 12 %, cueillir 9 %, rentrer au camp 7 % (froid : s'abriter 21 %, sur l'ancienne jauge). **Cause** : toutes les
4 h, le cerveau redélibère (`DELIBERATION_PERIOD`), **même pendant le sommeil** ; le score du sommeil (fatigue^2,5 × nuit)
est alors bas (fatigue à demi récupérée) et boire, manger, rentrer l'emportent. Le code contredit son propre commentaire
(« On dort jusqu'à récupération — sauf urgence qui réveille »). Le point 3 du pré-mortem (l'ancienne jauge) est écarté
pour le sommeil ; il tient pour l'abri du froid (21 % de la nuit en scène froide).

## SOM-0 — un dormeur ne délibère pas (branche `som`, décision de nuit)
Défaut classé **bug** (écart entre le code et son intention écrite), correction d'un mécanisme : le sommeil finit à la
récupération ou sur une urgence (soif > 0,95, froid > 0,95), jamais au tour de délibération. Test rouge écrit d'abord
(`un_dormeur_ne_se_leve_pas_au_tour_de_deliberation` : levé et marchant dès la 1re heure), vert après. **Prédictions**
(régime de `out/frdr/` ; écrites avant le banc) :
- S1. Réveils d'hiver « autre » **sous 10 %** ; sommeil médian **6 à 9 h**.
- S2. À 3 h l'hiver, **au moins 70 %** dorment (contre 33-45 %).
- S3. Marche entre 2 et 5 h l'hiver **sous 10 %** (contre 21-28 %).
- S4. Le jour (10-16 h), le sommeil reste sous 20 % (le modèle n'a pas de rythme circadien : le sommeil peut glisser).
- S5. Voisins (`acceptation` 1 an, 4 seeds × 2 scènes, `main` contre `som`, même machine) : population à 1 an à ±15 %
  de `main` dans au moins 6 cellules sur 8 ; pas de hausse des morts de soif ou de faim de plus de moitié.

## SOM-0 — mesuré (`som` `7401356` contre `main` `487b6d5`, Pi, 2026-11-19, 2 h 29-3 h 23 ; `out/som0/`)
Emploi du temps (froid sans ombres, hiver, 4 seeds), `main` → `som` :
- **S1 tenue** : réveils « autre » 76-84 % → **0 %** (fatigue 93-97 %) ; sommeil médian 3-4 h → **6-7 h**.
- **S2 réfutée** : dort à 3 h : 40 / 35 % → 40 / 36 %. Le sommeil glisse plus tôt : pic 73-80 % de 20 h à 23 h (contre
  58-62 %), réveil en masse de 1 h à 4 h. **S3 réfutée** : marche de 2 à 5 h, 23-25 % (contre 21-23). **S4 tenue** :
  sommeil de 10 à 16 h, 15-17 %.
- **S5 réfutée** (`acceptation` 1 an) : tempéré inchangé (fin 47-53 contre 48-51) ; froid 1337 72 contre 75, froid 7
  60 contre 70 ; **froid 42 s'effondre : 60 → 29** (contre 60 → 77), avec 15 morts de faim, 4 de soif, 3 de froid, 15
  de maladie et 22 de violence (contre 0, 0, 0, 7, 2). Boire l'assoiffé tombe de 23-33 % à 12-16 % (le sommeil ne
  s'interrompt plus pour boire). `les_curieux_explorent_plus_loin`, rouge sur `main`, passe sur `som`.
**Lecture** : le sommeil ne s'interrompt plus, mais rien ne le cale sur la nuit : une fatigue seule (16 h d'éveil,
8 h de sommeil) tourne en 24 h à **n'importe quelle phase**, et la phase qui s'installe met l'éveil en pleine nuit
d'hiver, où rien ne nourrit. **SOM-0 ne va pas seul sur `main`** (décision de nuit) : la branche `som` attend le
rythme circadien (SOM-a), et l'ensemble sera mesuré avant l'avance rapide.

## FRD-v — le modèle à couches nu dans l'air froid : validation (2026-11-19, décision de l'utilisateur)
Né de SOM-1 (`SOM.md`, « tête contre bassin ») : dans le modèle, s'asseoir ou marcher nu dans l'air froid refroidit le
noyau bien plus que rester couché (à +5 °C, 8 h : couché 37,1 °C, assis 34,6, marche 32,9), contre Nielsen 1938.
**Diagnostic, un facteur à la fois** (`heat_shadow::tests::couche_contre_assis_un_facteur`, 2 h à +5 °C depuis la
neutralité, 70 kg, plafond 1,5) : la différence couché/assis vient **toute** du métabolisme d'activité (assis 1,4 × BMR,
couché 1,0) ; ni le contact au sol, ni la part de ciel n'y font rien. **Paradoxe** : l'assis produit plus (288 contre
222 W), son bilan net est meilleur (−34 contre −59 W), et son noyau est **plus froid** (36,80 contre 37,20 °C). Le
surcroît d'activité est déposé dans le noyau des membres (`WORK_F` : 60 % aux jambes) avec un débit de sang de
1 L/h par 1,163 W (`bf_core += extra / 1,163`, membres sans couche de muscle ni de graisse) : la chaleur va aux membres et
s'y perd par la peau, le tronc se refroidit. C'est la forme de JOS-3 (et du 65MN dont il dérive), pas une erreur de recopie
présumée ; JOS-3 a été validé habillé.
**Validation bloquée** : le sourceur n'a trouvé aucun chiffre lisible (articles bloqués) ni pour le test au froid nu au
repos (Young 1986, 5 °C) ni pour l'exercice nu dans l'air froid (`../SOURCES.md`). Sans référence, le diagnostic ne
peut dire si le paradoxe est un défaut ou une réalité (l'exercice supprime l'isolation des muscles : vrai dans l'eau).

### FRD-v — validation contre Oksa 1997 et Nielsen 1938 : prédictions (2026-11-19, écrites avant le test)
Sources lues en entier (`../SOURCES.md`). Protocoles rejoués en fonction pure (`layers::tests::oksa_nielsen`), corps nu
(short et chaussures ignorés), départ à l'équilibre neutre du modèle, pas d'une minute, plafond du frisson aux deux bouts.
- **V1 — Oksa** : 72 kg, assis immobile (1,0 met, 58 W/m² : **choix**, ASHRAE), air calme 0,1 m/s, 60 min à 27, 20, 15,
  10 °C. Réel : rectale **inchangée** (37,0 ± 0,1) ; peau moyenne 32,6 / 28,1 / 27,5 / 25,8 ; muscle du mollet à 3 cm
  29,5 °C à 10 °C. **Prédiction** (d'après SOM-1 : assis à +5 °C, −0,9 °C en 1 h) : le modèle fait baisser la rectale de
  **0,3 à 0,9 °C à 10 °C** et de 0,1 à 0,4 à 15 °C ; la peau moyenne tombe dans ±2 °C du réel.
- **V2 — Nielsen** : 72 kg, vélo, 630 W métaboliques dont 147 W mécaniques (chaleur 483 W, travail aux jambes), air
  0,3 m/s (**choix** : hélice au plafond), 60 min à 5, 7, 23 °C. Réel : rectale à 60 min la même aux trois airs (+1,0 °C ;
  écart < 0,15 °C). **Prédiction** : le modèle la place **plus bas à 5 °C qu'à 23 °C, de 0,5 à 1,5 °C**.
- **Seuil** (écrit avant) : le modèle tient si, à 10 °C, la rectale d'Oksa varie de moins de 0,2 °C, et si l'écart de
  Nielsen entre 5 et 23 °C est sous 0,3 °C, aux deux plafonds. Sinon le défaut est établi contre deux sources
  indépendantes, et l'on cherche son mécanisme (débit du travail et du frisson dans les membres, vasoconstriction, frisson),
  un facteur à la fois, sans régler une constante sur ces chiffres (ils valident).

### FRD-v — mesuré (`layers::tests::oksa_nielsen` et `nielsen_sans_debit_du_travail_aux_membres`, 2026-11-19)
72 kg, nu, départ neutre (rectale du modèle 37,59 °C ; réel au repos ~37,0), air intérieur (rayonnement à l'air).
- **V1 Oksa — prédiction réfutée, le modèle tient** : rectale −0,21 / −0,18 / −0,18 / −0,23 °C à 27 / 20 / 15 / 10 °C ;
  la dérive est la même à 27 °C (neutre) qu'à 10 °C : l'effet de l'air est de −0,02 °C (réel 0,0). La dérive commune
  (−0,2 °C) vient de l'état de départ (neutralité calculée à 29 °C). Peau moyenne 34,1 / 30,9 / 28,9 / 27,1 °C : **plus
  chaude que le réel de 1,3 à 2,8 °C** (32,6 / 28,1 / 27,5 / 25,8). Noyau de la jambe 34,4 °C à 10 °C (muscle à 3 cm :
  29,5 ; nœuds non comparables). Le frisson ne se déclenche pas : les deux plafonds donnent le même résultat.
- **V2 Nielsen — prédiction tenue, seuil franchi** : rectale à 60 min +1,01 °C à 23 °C (réel +1,0 : tenu), **+0,57 à
  7 °C et +0,40 à 5 °C** (réel +1,0) ; écart 5/23 °C **0,61 °C** (seuil 0,3). Le modèle sous-estime la montée centrale
  de l'effort dans l'air froid.
- **Suspect du débit de travail aux membres réfuté** : sans ce débit, l'écart reste 0,42 °C (et le noyau des jambes
  monte à 41-44 °C). Autre explication, celle de Nielsen lui-même : pendant l'effort, la température centrale est
  **régulée** à un niveau fixé par l'intensité, quel que soit l'air ; JOS-3 régule autour des consignes de repos et n'a
  pas ce mécanisme. Non tranché.
- **Ce que cela dit de SOM-1** : à l'intérieur, le modèle ne fait pas chuter le noyau d'un humain assis (Oksa) et ne le
  fait pas chuter à l'effort (Nielsen : il monte moins). Les chutes de SOM-1 (marche à +5 °C : −1,9 °C/h) ajoutent ce que
  ces validations ne couvrent pas : le ciel nocturne, le vent relatif de la marche (1,1 m/s), une intensité faible
  (~2,4 met ; Nielsen : plus l'effort est faible, plus la limite basse d'air est haute) et une coque déjà refroidie. Le
  biais mesuré (≤ 0,6 °C/h à l'effort au froid) pousse dans le sens « se lever coûte » : toute conclusion de SOM-1 devra
  tenir avec cette marge.

## FRD-t — le transitoire du lever : validation (2026-11-21)
Né de SOM-1 (`SOM.md`, point 1 mesuré) : se lever et marcher après 3 h couché nu sous le ciel fait tomber la rectale à
34,35 / 35,21 / 36,09 °C en une heure à 6 / 10 / 14 °C d'air ; c'est ce transitoire qui domine le coût de se lever.
**Source directe : introuvable** (`../SOURCES.md`, « Chute centrale au lever » : ni Oksa 1997, sans marche, ni Nielsen
1938, dormeurs habillés dans la salle, ni les études de dormeurs nus d'Australie et du Kalahari, non chiffrées).
**Décomposition** (au lieu d'une source unique) : la chute se sépare en deux parts, chacune comparée à ce qui est validé.
- **Part « afterdrop »** : même départ (couché 3 h à l'air de l'essai), marche 1 h à **22 °C** : chute jusqu'au minimum.
  Validée en ampleur par Giesbrecht rejoué (`layers::tests::afterdrop`, 0,97-1,04 °C contre 0,65-1,1 mesurés) depuis
  une coque bien plus froide (35,3 °C rectaux après refroidissement rapide).
- **Part « air froid »** : rectale en fin d'heure de marche à 22 °C − la même à l'air de l'essai. Ce qui la borne : le
  biais mesuré de Nielsen (le modèle trop froid d'au plus 0,6 °C à l'effort dans l'air froid, depuis la neutralité).
**Prédictions** (test `heat_shadow::tests::transitoire_decompose`, 70 kg, ciel nocturne, plafond 1,5 ; écrites avant) :
- afterdrop de **0,3 à 1,0 °C** à 6, 10 et 14 °C (coque moins froide que chez Giesbrecht : au plus sa chute) ;
- part « air froid » de **1,0 à 2,0 °C** à 6 °C et de 0,5 à 1,5 à 10 °C : au-dessus du biais de Nielsen depuis la
  neutralité (`marcher_nu_depuis_la_neutralite` : −0,1 à 15 °C, −0,6 à 5 °C), parce que la coque refroidie ne se
  réchauffe pas en marchant dans l'air froid.
- **Seuil** (écrit avant) : si l'afterdrop reste sous 1,1 °C **et** la part « air froid » sous 0,6 °C à 10 °C, le
  transitoire est fait de pièces validées ou dans le biais connu : le coût de se lever est lisible, avec une marge de
  0,6 °C. Si la part « air froid » dépasse 0,6 °C, c'est **la marche nue dans l'air froid d'une coque refroidie** qui
  n'est pas validée : le cerveau ne doit pas lire la rectale projetée de la marche ; il lira le bilan de l'heure
  (couché), moins exposé au défaut (pré-mortem, point 4 : non validé non plus).

### FRD-t — mesuré (`heat_shadow::tests::transitoire_decompose`, 2026-11-21, fonction pure)
70 kg, nu, couché 3 h sous le ciel nocturne, plafond 1,5, puis une heure :

| air | rectale au lever | peau moyenne | marche à 22 °C : min (afterdrop) · fin | marche à l'air : fin (part « air froid ») | couché : fin |
|---|---|---|---|---|---|
| 6 °C | 37,18 | 22,7 | 35,61 (**1,57**) · 36,53 | 34,35 (**2,19**) | 37,17 |
| 10 °C | 37,22 | 24,3 | 35,92 (**1,30**) · 36,80 | 35,21 (**1,59**) | 37,21 |
| 14 °C | 37,26 | 26,0 | 36,19 (**1,07**) · 37,02 | 36,09 (**0,93**) | 37,25 |

- **Afterdrop : prédiction réfutée** (prédit 0,3-1,0) : 1,07-1,57 °C, **plus que Giesbrecht** (0,65-1,1) et plus que le
  modèle rejouant Giesbrecht (0,97-1,04), depuis une rectale de 37,2 °C et non 35,3. Lecture : couché 3 h, le noyau du
  tronc reste chaud (vasoconstriction) pendant que les membres refroidissent lentement ; l'écart tronc-membres au lever
  est plus grand qu'après le refroidissement rapide de Giesbrecht. Mécanisme plausible, ampleur hors de la validation
  (départ chaud, refroidissement lent : non couvert).
- **Part « air froid » : prédiction tenue** (1,59 à 10 °C, prédit 0,5-1,5 : un peu au-dessus ; 2,19 à 6 °C dans 1-2),
  et **au-dessus du seuil de 0,6 °C** : la marche nue dans l'air froid d'une coque refroidie n'est pas validée.
- **Seuil franchi, branche écrite avant** : le cerveau **ne lit pas la rectale projetée de la marche**. Couché, la
  rectale ne bouge pas (37,17-37,25 en fin d'heure), comme Oksa assis 1 h ; la nuit nue couchée n'est pas validée.
- **Conséquence pour les passages sous 32 °C** des ombres (`out/frdl/`, presque tous à la marche de l'aube) : ils
  reposent sur ces deux parts non validées ; un humain nu n'y meurt peut-être pas aussi vite. Le branchement de la
  santé par le noyau ne peut pas se faire sur la marche du modèle telle qu'elle est.
- **Ce que j'ai pu manquer** : la jambe n'a pas de nœud de muscle (JOS-3 : noyau et peau seulement aux membres) ; le
  muscle qui travaille se chauffe lui-même en minutes, ce que le modèle répartit dans tout le noyau de la jambe et
  emporte par le sang. Autre explication de la part « air froid » : la consigne de repos de JOS-3 (Nielsen : à l'effort,
  le noyau se régule à un niveau fixé par l'intensité), déjà relevée par FRD-v et non tranchée.

## FRD-B — brancher le corps à couches à la place de `cold` : conception (2026-11-21, avant pré-mortem)
**Ce que lit l'ancienne jauge** (`agent::drift`, ressenti = air + forêt 4 + abri 8 + hutte ; s'accumule sous 0 °C de
ressenti, sature en 12 h à −20) et **qui la lit** : santé (dommage d'hypothermie à 1, soin bloqué au-dessus de 0,8) ;
cerveau (s'abriter = 1,2 × `cold`, confort, exploration) ; `sim` (détresse d'expédition > 0,5, réveil > 0,95, fin de
l'abri ≤ 0,05) ; maladie (poumons, défenses) ; pression de clan → idée (feu, vêtement) ; porte de l'idée ; huttes ;
`energy::cold_factor` (kcal). **FHC** : l'hiver froid, l'abri prend 7-10 h par jour parce que le ressenti abrité
(air + 12) reste sous 0 °C : la jauge ne redescend jamais, l'abri ne finit pas.
**Contraintes établies** : (1) un humain nu passe sous 32 °C dans toutes les ombres, presque toujours à la marche de
l'aube, sur deux parts non validées (FRD-t) : **la santé par le noyau ne peut pas se brancher en premier** ; (2) le
cerveau ne peut pas lire la rectale projetée de la marche (FRD-t) ; (3) physiquement, l'abri d'une forêt ou d'un
`Shelter` ne vaut que 0,4-0,8 °C d'air (conduites en ombre, `out/frdn/`), contre +8 à +12 °C dans l'ancienne jauge.
**Étape B1 proposée — le cerveau lit le corps, la santé reste l'ancienne** (un changement, une chose) :
- chaque humain porte son corps à couches (l'ombre devient l'état ; sans les projections de nuit) ;
- une **sensation** sourcée, TSENS de Gagge (`../SOURCES.md`, « Sensation »), calculée sur la peau moyenne et la
  rectale du corps à couches ; `chill = clamp(−TSENS / 4, 0, 1)` (**choix** : −4 « très froid » → 1) ;
- `chill` remplace `cold` pour les seuls lecteurs du cerveau et de `sim` (abri, confort, exploration, expédition,
  réveil, fin de l'abri) ; santé, maladie, pression, idée, huttes, kcal gardent l'ancienne jauge.
**Prédictions B1** (régime : `main` + B1 contre `main`, ANO × 0, j135, 1 an, 4 seeds × 2 scènes, Pi, plafond 1,5) :
- **Q1** heures d'abri par adulte et par jour, hiver froid : de 7-10 h à **plus encore** (10-14 h) : la sensation est
  froide presque toute la nuit d'hiver (59-89 % des heures de sommeil sous TSENS −2, ombres complètes) et l'abri n'y
  change presque rien, donc l'abri ne finit pas ; en tempéré, de ~0 à 3-8 h.
- **Q2** famines d'hiver (FHC) : pas moins fréquentes ; morts de froid de l'ancienne jauge : moins (on ne lit plus
  l'ancienne jauge pour fuir, mais l'abri de l'ancienne jauge vaut toujours +8).
- **Q3** coût du pas : +20 à +60 % (60 pas de corps par humain et par heure ; P9, cible 50 ms).
- **Réfutation** : si Q1 tombe (moins d'abri), la sensation finit l'abri par le jour (soleil, marche) et B1 améliore
  FHC par un mécanisme ; si Q1 tient, **B1 seul aggrave FHC** : brancher la sensation sur une réponse (`Shelter`) dont
  l'effet physique est presque nul revient à un script, et la réponse au froid doit d'abord valoir ce qu'elle épargne
  (SOM-3, options chiffrées), ce qui demande un corps à la marche validé (FRD-t).
**Question ouverte** (vision, à poser après le pré-mortem) : brancher la sensation sur les réponses existantes (B1), ou
d'abord valider la marche (muscle aux membres ou régulation à l'effort, porte B) pour que les options se valent par
leur effet sur le corps.

## Débat (2026-11-21, pré-mortem de FRD-t et FRD-B) — réponses
1. *B1 fait lire au cerveau la marche non validée par un autre chemin : l'état du corps passe sous 32 puis 24 °C
   pendant que la santé (ancienne jauge) dit « sain » ; `chill` reste à 1.* **Retenu** : B1 ne peut pas se brancher sur
   un corps qui meurt sans mourir ; à décider avant tout banc (voir la question à l'utilisateur).
2. *La décomposition ne s'additionne pas (1,30 + 1,59 ≠ 2,01) : minimum contre fin d'heure.* **Retenu, refait au même
   instant** (`transitoire_meme_instant_et_debit_des_membres`) : marche 1 h à l'air, depuis la neutralité −0,55 / −0,28 /
   −0,15 °C, depuis « couché 3 h » −2,84 / −2,01 / −1,17 (6 / 10 / 14 °C) : **l'écart dû au départ couché est 2,29 /
   1,73 / 1,02 °C**, au-dessus du biais de Nielsen (0,6) à 6 et 10 °C. La conclusion de FRD-t tient sous cette forme.
3. *L'afterdrop n'est pas une pièce validée, c'est le défaut ; tester l'interrupteur du débit des membres depuis une
   coque refroidie.* **Retenu, fait** : sans le débit que le travail et le frisson ajoutent au noyau des membres
   (`bf_core += extra / 1,163`), le transitoire **disparaît entièrement** (afterdrop 0,00 ; écart dû au départ −0,02 à
   −0,11 °C). **Mais Giesbrecht rejoué le réfute** (`layers::tests::afterdrop_sans_debit_des_membres`) : la chute en
   exercice tombe à 0,07-0,22 °C (mesuré 0,65-1,1) et devient plus faible qu'au repos (0,13-0,38), à l'inverse du réel.
   **Lecture** : tout le transitoire tient à **un seul terme**, nécessaire pour Giesbrecht (refroidissement rapide, 71-157
   min) ; depuis un refroidissement lent (tronc chaud, membres froids), il donne 1,1-2,8 °C, sans aucune mesure pour
   juger. Le défaut probable est la forme de ce terme aux membres (pas de nœud de muscle : la chaleur du travail chauffe
   tout le membre froid et part dans le sang), pas sa présence. Non validable avec les sources disponibles.
4. *« Couché est validé » va trop loin (Oksa : 1 h assis ; Horvath : habillés) ; peau du modèle trop chaude de 1,3-2,8 °C.*
   **Retenu** : la phrase devient « couché, le modèle ne fait pas bouger la rectale, comme Oksa assis 1 h » ; la nuit nue
   couchée n'est pas validée (dormeurs, bloqué). La sensation de B1 tournerait aussi avec la peau corrigée du biais d'Oksa.
5. *TSENS transplanté sur JOS-3, dont la neutralité dépend de la masse (36,56 à 50 kg, 37,80 à 85) : petits corps froids.*
   **Retenu** : TSENS à la neutralité de 5 à 85 kg avant B1 (doit rester près de 0).
6. *Prédiction manquante : le sommeil (réveil à TSENS ≤ −3,8 ; risque de défaire SOM-2).* **Retenu** : prédiction et
   emploi du temps (`out/frdh/`) dans la même run.
7. *B1 change six lecteurs d'un coup, d'une jauge à mémoire à une sensation instantanée.* **Retenu** : le seul couple
   « s'abriter / fin de l'abri » d'abord.
8. *Q3 déduit.* **Retenu** : chronométrer l'ombre sans projections sur 30 jours.
- **Script ?** *La gêne est réelle ; la réponse (`Shelter`, +8 °C sur l'ancienne jauge, 0,4-0,8 °C pour le corps) ne se
  lit pas dans le même monde.* **Retenu.**
- **Axe : le feu avant B1** (rayonnement dans `exposure`, `radiant_w_m2` à 0 aujourd'hui) : la seule réponse qui pèse sur
  le corps ; c'était déjà le seuil 1 du mode ombre (« FRD-feu avant tout branchement »), gelé. **Question à l'utilisateur.**

## FRD-feu — le feu qui chauffe (décision de l'utilisateur, 2026-11-21 : le feu avant tout branchement)
**Défaut** (porte B, mécanisme absent) : `fire_mastery` se découvre mais ne chauffe personne (FRD-0, Q3 mesuré) ; le
terme `radiant_w_m2` du corps à couches vaut toujours 0. Réel sourcé (qualitatif) : les Pitjandjara nus tiennent des
nuits à ~0 °C, sans vent, **entre leurs feux** (Scholander 1958). Entrées en fourchette (`../SOURCES.md`, « Feu de
camp ») : pouvoir calorifique 13-16 MJ/kg (bois de feu, net), part rayonnée 0,15-0,41, foyer ouvert 2 kg de bûches →
2-3,7 kW utiles (BSRIA). Statu quo : 0 W, hors de toute fourchette.
**Physique** (choix de forme, écrits) : flamme ponctuelle ; puissance rayonnée P = ṁ · PCI · χ ; éclairement à d mètres
E = P / (4π d²) ; absorbé, moyenné sur la surface du corps, α · f_p · E, avec α = 0,95 (peau, infrarouge) et f_p la part
projetée du corps vers le feu (**choix non sourcé : 0,2-0,3**). Deux feux (un de chaque côté) : la somme. Le feu ne
chauffe ni l'air ni le sol (bout prudent). **ṁ, le bois brûlé, n'est pas une constante** : il naîtra du bois ramassé
(règle 10) ; ici, on le cherche.
**FRD-feu-0 (fonction pure)** : dormeur nu de 70 kg, couché, ciel nocturne, air calme, 10 h à 0 °C et à +5 °C, plafond
du frisson 1,5 ; on cherche le bois ṁ (kg/h) qui garde la rectale ≥ 36,5 °C en fin de nuit, à 0,5 / 1 / 1,5 m, un feu ou
deux, aux deux bouts du produit PCI · χ · f_p (13 · 0,15 · 0,2 et 16 · 0,41 · 0,3).
**Prédictions** (écrites avant ; calcul à la main : il manque ~100 W à un dormeur nu à 0 °C) :
- à 1 m, un feu, bout haut : **1,5 à 3 kg/h par dormeur** ; bout bas : 8 à 25 kg/h ; ×4 à 0,5 m (÷4), ×2,25 à 1,5 m ;
- à +5 °C, environ deux tiers du bois de 0 °C ;
- **contre l'usage sourcé** (3 500-8 000 MJ/personne/an, soit 0,6-1,5 kg/personne/jour, cuisine comprise) : à 1 m, le
  bois qu'il faudrait dépasse l'usage d'un facteur 10 à 50 ; seul le bout haut, à 0,5 m et entre deux feux, s'en approche
  (facteur 1 à 3).
- **Ce qui réfuterait** : un ṁ du bout haut à 1 m sous 1 kg/h (le feu suffit facilement : l'usage sourcé tient le
  dormeur) ou un ṁ du bout haut à 0,5 m et deux feux au-dessus de 3 kg/h (aucun feu de camp ne tient un dormeur nu :
  le corps du modèle perd trop, ou la flamme ponctuelle sous-estime le feu proche).
- **Seuil de décision** : si le bout haut, à ≤ 1 m, entre deux feux, demande moins de 3 fois l'usage sourcé par nuit
  d'hiver, le feu est un mécanisme suffisant et l'on passe au feu dans l'ombre (qui dort près d'un feu, qui ramasse le
  bois) ; sinon, la forme du feu (flamme étendue, sol et air chauffés) est à reprendre avant, sans régler ṁ.

### FRD-feu-0 — mesuré (`heat_shadow::tests::feu_bois_pour_tenir_la_nuit`, 2026-11-21, fonction pure)
Dormeur nu de 70 kg, couché depuis la neutralité, ciel nocturne, air calme, plafond 1,5, 10 h. Sans feu : rectale en fin
de nuit **35,14 °C à 0 °C**, **37,14 °C à +5 °C** (aucun feu nécessaire à +5 °C). À 0 °C, il suffit de **19 W/m²
absorbés** (~35 W pour le corps) pour finir à 36,5 °C. Bois qu'il faut (kg/h, total des feux) :

| à 0 °C | 0,5 m | 1 m | 1,5 m |
|---|---|---|---|
| bout bas, un feu · deux feux | 0,58 · 0,29 × 2 | 2,31 · 1,15 × 2 | 5,19 · 2,59 × 2 |
| bout haut, un feu · deux feux | 0,11 · 0,06 × 2 | 0,46 · 0,23 × 2 | 1,03 · 0,51 × 2 |

- **Prédiction réfutée, dans le sens « le feu suffit facilement »** : à 1 m, bout haut, 0,46 kg/h (prédit 1,5-3 ; seuil de
  réfutation 1 kg/h) ; bout bas 2,3 (prédit 8-25). Mon calcul à la main supposait ~100 W manquants ; le modèle couché
  n'en perd que ~35 de trop à 0 °C. Deux feux à 1 m brûlent au total autant qu'un seul : seule la distance compte.
- **Contre l'usage sourcé** : une nuit de 10 h à 1 m = 4,6 kg (bout haut) à 23 kg (bas) par feu. Autour d'un feu à 1 m
  tiennent ~3-4 dormeurs couchés le long du cercle (2π m pour 1,7 m de corps ; **géométrie, non sourcée**) : **1,2-1,5 kg
  par dormeur et par nuit au bout haut** (usage sourcé : 0,6-1,5 kg/personne/jour, cuisine comprise), 6-8 kg au bout bas
  (×4 à ×13). **Seuil franchi** : au bout haut, à 1 m, le feu tient un dormeur nu à 0 °C avec le bois que brûlent les
  chasseurs-cueilleurs ; au bout bas, il faut 0,5 m. Le feu est un mécanisme suffisant : on passe au feu dans l'ombre.
- **Ce que j'ai pu manquer** : le départ neutre (un dormeur qui se couche déjà refroidi demande plus) ; la flamme
  ponctuelle à 0,5 m (flamme de taille comparable : hors domaine) ; le feu qui ne chauffe ni l'air ni le sol (bout
  prudent) ; le dormeur ne tourne pas le dos au feu (la part projetée change toute la nuit) ; les passages sous 32 °C des
  ombres se font à la marche de l'aube (FRD-t) : le feu agit en amont, sur la coque refroidie de la nuit.

## FRD-feu-1 — le feu dans l'ombre : conception et prédictions (2026-11-21, écrites avant le code)
**Observation seule** (comme SOM-1) : rien ne lit l'ombre ; la simulation reste identique au bit près.
- **Qui a un feu** (réglage du banc, `ShadowConfig::fire`) : un humain **qui dort**, qui **connaît le feu**, à moins de
  `reach` tuiles du foyer de son clan, reçoit `campfire_w_m2` à 1 m. Le banc donne le feu à tous (`grant_techs`, la
  variante « avec le feu » de FRD-0). Deux portées : **60 tuiles** (120 m : le cercle des rencontres du soir, D10) et
  **250** (tout le camp : plafond). Le feu ne brûle que pour qui dort (bout prudent : ni veillée ni aube près du feu).
- **Bois** : ṁ = 0,5 kg/h par feu (l'usage sourcé à 3,5 dormeurs par feu, FRD-feu-0 ; **entrée tirée de l'usage, pour
  l'ombre seulement** : au branchement, il naîtra du bois ramassé). Aux deux bouts de PCI · χ · part projetée.
- **Relevés** : premier passage sous 32 °C (part des adultes, air médian, activité), heures-dormeur au feu, part des
  heures de sommeil à moins de 60 tuiles du foyer, bois implicite par adulte et par nuit (heures au feu × ṁ / 3,5).
- Régime : `main` + instrument, ANO × 0, j135, 1 an, 4 seeds × 2 scènes, plafond 1,5, ombre **non secourue**, milieu doux.
  Témoin : la même ombre sans feu (SOM-1 « non secourue » : 100 % passent, air médian +3,4 à +5,8 °C).
**Prédictions** :
- **F1** (portée 250, bout haut : 26 W/m² à 1 m pour 0,5 kg/h) : en tempéré, les passages tombent **sous 30 %** des
  adultes, et ceux qui restent ont lieu éveillé (marche, ailleurs qu'au feu) ; en froid, **50-90 %** passent encore (nuits
  à −5/−15 °C : 26 W/m² ne couvrent que ~0 °C).
- **F2** (bout bas : 5 W/m²) : presque aucun effet ; passages ≥ 90 % partout.
- **F3** (portée 60 contre 250) : la part des heures de sommeil à moins de 120 m du foyer est **sous 50 %** (on dort
  « sur place », brain.rs) ; F1 à portée 60 se rapproche du témoin.
- **F4** : le bois implicite au bout haut, portée 250, reste ≤ 1,5 kg par adulte et par nuit (par construction de ṁ).
- **Seuil** (écrit avant) : si F1 tient (tempéré < 30 %) et F3 aussi, le feu sauve le dormeur à condition de dormir
  près de lui : l'étape suivante est le branchement du feu (dormir au feu, ramasser le bois) ; si même la portée 250 au
  bout haut laisse ≥ 50 % des adultes du tempéré passer, le feu de nuit ne suffit pas contre la marche de l'aube
  (FRD-t), et c'est la marche qu'il faut reprendre d'abord.

## Débat (2026-11-21, pré-mortem de FRD-feu-1) — réponses, et plan révisé
1. *Le premier passage sur un an est un cliquet : une nuit loin du feu suffit.* **Retenu** : ombre **secourue** au
   crépuscule ; grandeur : **part des nuits-adulte** qui mènent sous 32 °C, ventilée par activité et distance au foyer.
2. *Le banc lirait surtout le terme non validé de la marche.* **Retenu** : relevés qui n'en dépendent pas — rectale en
   fin de sommeil, peau moyenne et noyau moyen des jambes **au réveil** ; la part de nuits n'est qu'un second regard.
3. *« Le feu ne brûle que pour qui dort » favorise la branche « reprendre la marche ».* **Noté** : variante « une heure
   au feu après le réveil » seulement si les points 1-2 ne tranchent pas.
4. *L'abri est exclu du feu (7-10 h d'abri l'hiver froid).* **Retenu** : le feu chauffe qui dort **ou s'abrite** à portée
   du foyer ; heures et passages en `Sheltering` relevés.
5. *ṁ = 0,5 kg/h tiré du haut de l'usage : calibration déguisée ; F4 vrai par construction.* **Retenu** : la variable de
   banc est le **flux absorbé**, trois niveaux écrits avant autour du besoin de FRD-feu-0 à 0 °C (19 W/m²) : **5, 15,
   26 W/m²** (sous, près, au-dessus) ; F4 retirée ; dormeurs par foyer comptés (même tuile de foyer, même heure).
6. *Une run au lieu de 40 : plusieurs ombres appariées dans la même run.* **Retenu** : `Sim::heat_shadows` devient une
   liste ; bras : **témoin** (sans feu), **5**, **15**, **26** à portée 250, **26 à portée 60** ; 8 runs.
7. *La portée 250 n'est pas un plafond physique ; F3 sans base.* **Retenu** : histogramme des distances au foyer pendant
   le sommeil, lu sur le témoin ; F3 réécrite après lecture (aucun chiffre prédit pour elle).
8. *Cas limites ; `open` réduit peut-être deux fois le flux.* **Retenu** : adultes, enfants comptés à part ; sans-clan :
   pas de foyer, pas de feu ; heures de l'ombre morte exclues. `open` (1 − contact au sol) : la part au sol ne voit pas
   le feu ; réduction de 17,5 % couché, gardée (prudente, la même qu'en FRD-feu-0).
**Prédictions révisées** (hiver = trimestres 0 et 3, adultes, ombre secourue, plafond 1,5) :
- **G1** rectale médiane en fin de sommeil d'hiver : témoin tempéré 35-36,5 °C ; bras 26 : ≥ 36,5 °C en tempéré ; en
  froid, +0,5 à +1,5 °C sur le témoin.
- **G2** peau moyenne au réveil d'hiver : bras 26 au-dessus du témoin de **2 à 5 °C** (tempéré), bras 5 de moins de 1 °C.
- **G3** part des nuits-adulte d'hiver menant sous 32 °C : bras 26 la réduit d'**au moins 70 %** (relatif) en tempéré,
  40 % en froid ; bras 5 de moins de 20 %.
- **Seuil** : si G1 et G2 tiennent au bras 26, le feu réchauffe la coque là où il brûle : prochaine étape, le
  branchement du feu (aller dormir au feu, ramasser le bois). Si G3 reste sous 30 % alors que G2 tient, la marche de
  l'aube domine même une coque chaude : la marche d'abord (FRD-t). Si G2 ne tient pas, la physique du feu est à revoir.

## FRD-feu-1 — mesuré (`03166f4`, Pi, 2026-11-21, 17 h 12-20 h 30, heure de Paris ; `out/feu1/`, `scripts/feu1.py`)
Régime : `main` + instrument, feu donné à tous, ANO × 0, j135, 1 an, 4 seeds × 2 scènes ; ombres secourues au
crépuscule, plafond 1,5 ; **hiver (trimestres 0 et 3), adultes**. Bras appariés dans la même run (flux absorbé W/m² :
portée en tuiles). Réveil = fin de la dernière heure de sommeil (médianes T0 / T3).

| tempéré 42 / 7 / 1337 / 2024 | témoin | 5:250 | 15:250 | 26:250 | 26:60 |
|---|---|---|---|---|---|
| nuits menant sous 32 °C (%) | 14,1 / 72,5 / 17,4 / 76,5 | 13,2 / 71,1 / 16,1 / 74,8 | 12,3 / 68,4 / 14,4 / 72,2 | 11,8 / 66,6 / 13,5 / 69,7 | 12,2 / 67,4 / 13,9 / 70,5 |
| rectale au réveil (T0) | 36,93 / 35,21 / 36,76 / 35,24 | | | 37,00 / 35,99 / 36,89 / 35,91 | |
| peau moyenne au réveil (T0) | 23,3 / 20,0 / 22,7 / 20,3 | 23,4 / 20,3 / 22,9 / 20,7 | | 24,1 / 21,6 / 23,6 / 22,0 | |

| froid 42 / 7 / 1337 / 2024 | témoin | 26:250 |
|---|---|---|
| nuits menant sous 32 °C (%) | 100 / 99,9 / 99,9 / 100 | 99,6 / 99,2 / 99,1 / 99,9 |
| rectale au réveil (T0 / T3) | 23,9-26,4 / 25,1-28,0 | 25,6-30,9 / 28,4-31,4 |
| peau moyenne au réveil (T0) | 11,3-14,0 | 12,5-16,0 |

- **Où l'on dort** (témoin, sommeil des adultes l'hiver) : **46-57 % à moins de 20 m du foyer, 30-40 % à plus de 500 m**,
  presque rien entre les deux ; sans foyer 0-10 %. D'où **53-68 % du sommeil au feu** à portée 250 et 49-62 % à portée
  60 : la portée ne change presque rien (F3 sans objet). Chauffés par foyer et par heure : 10-13 (la géométrie de
  3,5 dormeurs par feu à 1 m n'est pas tenue : il faudrait 3-4 feux par clan).
- **G1 réfutée en tempéré pour 7 et 2024** (35,9-36,0 °C au réveil au bras 26, prédit ≥ 36,5 ; 42 et 1337 y sont déjà sans
  feu) ; **en froid, +1,7 à +4,5 °C** (prédit +0,5-1,5), mais la rectale au réveil reste à **24-31 °C** : le corps nu
  de l'ombre ne tient pas une nuit d'hiver froid, même secouru au crépuscule, même au feu de 26 W/m².
- **G2 réfutée** : peau au réveil +0,8 à +1,7 °C en tempéré (prédit 2-5), +1,1 à +2,7 en froid ; bras 5 : +0,1 à +0,4
  (prédit < 1 : tenue). **Le relevé mêle** les réveils au feu et loin du feu (un tiers des sommeils) : l'effet au feu est
  de l'ordre de 1,5 fois ces écarts, non mesuré séparément (défaut de l'instrument).
- **G3 réfutée** : le bras 26 réduit les nuits sous 32 °C de **8-22 %** en tempéré (prédit ≥ 70 %) et de **≤ 1 %** en
  froid (prédit 40 %). En tempéré, les passages ont lieu **éveillé** : marche 55-75 %, boire, manger, inactif ; en
  dormant 1-4 %. Les seeds 7 et 2024 (72-77 % des nuits !) sont celles où l'on boit et mange la nuit (1 000-1 200 passages
  en buvant).
- **Seuil** : G2 ne tient pas au sens écrit, mais à cause du mélange des réveils ; G3 reste sous 30 %. Lecture : **même au
  feu, ce n'est pas le sommeil qui passe sous 32 °C, c'est l'éveil nocturne** (marcher, boire, manger dans le noir), soit
  le terme non validé de FRD-t ; et en scène froide, le corps nu meurt chaque nuit avec ou sans feu de 26 W/m².

## Débat (2026-11-21, soir, contre-lecture de FRD-feu-1) — réponses
1. *La rectale au réveil de 24-28 °C en froid vient de l'instrument : un corps mort (< 24 °C) n'écrit plus d'heures, et
   l'heure qui suit le secours enregistre un « réveil » au moment de la mort.* **Retenu** : les morts de l'ombre sont
   comptés par nuit et par bras ; les réveils ne se lisent que sur les corps vivants. Les chiffres de rectale au réveil
   en froid de la section précédente sont **retirés**.
2. *La « nuit » de midi à midi compte des passages de l'après-midi.* **Retenu** : la fenêtre va d'un crépuscule (secours)
   au suivant ; chaque passage porte son heure, les heures écoulées depuis le secours et l'activité.
3. *« C'est l'éveil, pas le sommeil » confond le déclencheur et la cause : 7 et 2024 se réveillent à 35,2 °C.* **Retenu** :
   rectale au réveil des nuits qui passent contre celles qui ne passent pas. La lecture « éveil nocturne » est suspendue.
4. *Le partage 14-17 % contre 72-77 % selon la seed n'est pas expliqué.* **Retenu** : air médian des nuits et heures
   éveillées de 22 h à 6 h, par seed.
5. *Le feu ne brûle que pour qui dort ; les heures éveillées de la soirée près du foyer n'en reçoivent rien.* **Retenu** :
   un bras de plus, le feu pour toute activité à portée tant que le soleil est couché.
6. *« Feu ou pas, le corps nu meurt » ne vaut qu'à 26 W/m².* **Retenu** : flux qui tient la nuit à −5, −10, −15 °C en
   fonction pure.
7. *G2 « réfutée à cause du mélange » : déduit.* **Retenu** : réveils au feu et loin du feu séparés.
8. *Le même flux pour 10-13 dormeurs par foyer surestime le feu.* **Noté** : l'effet mesuré est un plafond ; le nombre de
   dormeurs par feu est à sourcer.
- *Domaine d'invalidité de l'ombre (un corps sous 30-32 °C ne marche pas).* **Noté** pour le branchement : c'est la santé
  par le noyau.
**Point 6 mesuré** (`heat_shadow::tests::feu_flux_pour_tenir_la_nuit_froide`, fonction pure, 70 kg, dormeur nu, départ
neutre) : flux absorbé qui garde 36,5 °C de rectale après 10 h / 14 h : **0 °C 19 / 22 W/m² ; −5 °C 55 / 57 ; −10 °C 89 /
91 ; −15 °C 123 / 124** ; bois au bout haut, un feu à 1 m : 0,5 / 1,3 / 2,2 / 3,0 kg/h. Les hivers de la scène froide
(air minimal au foyer, médiane −7,5 à −11,1 °C ; `out/feu1/*.jours.csv`) demandent ~2,2 kg/h par feu à 1 m, soit **~9 kg
par dormeur et par nuit de 14 h (3,5 par feu), 6 à 15 fois l'usage sourcé** ; à 0,5 m, 1,5 à 4 fois.
**Point 4 en partie** : l'air minimal d'hiver au foyer sépare les seeds tempérées (médiane 42 +6,3, 1337 +6,8 ; 7 −1,8,
2024 0,0 °C) : les seeds à 72-77 % de nuits sous 32 °C sont les deux à hiver froid.
**Série refaite** (instrument corrigé, `froid.rs` : nuit de crépuscule à crépuscule, morts comptés, réveils des vivants au
feu et loin du feu, réveils des nuits qui passent contre celles qui ne passent pas, heure du passage) ; bras : témoin,
26:250, **26:250 éveillé** (le feu pour toute activité à portée, soleil couché), **90:250 éveillé** (le flux de −10 °C).
**Prédictions** (avant la série) : en tempéré, le bras 26 éveillé réduit les nuits sous 32 °C de **30 à 60 %** (contre
8-22 % pour 26 au seul sommeil) ; les nuits qui passent ont une rectale au réveil **plus basse d'au moins 0,5 °C** que
celles qui ne passent pas ; réveils au feu : peau **+2 à +4 °C** sur le témoin. En froid, le bras 90 éveillé ramène les
nuits sous 32 °C **sous 50 %** ; le bras 26 éveillé reste au-dessus de 90 %.

### FRD-feu-1, série refaite — mesuré (`6dd4cd7`, Pi, 2026-11-21, 20 h 00-23 h 10, heure de Paris ; `out/feu2/`)
Même régime ; hiver, adultes ; nuit = de crépuscule à crépuscule ; réveils des vivants (≥ 30 °C) ; « e » : le feu
chauffe aussi qui est éveillé à portée la nuit.

| tempéré 42 / 7 / 1337 / 2024 | témoin | 26:250 | 26:250e | 90:250e |
|---|---|---|---|---|
| nuits menant sous 32 °C (%) | 13,9 / 72,3 / 17,0 / 76,1 | 11,2 / 64,9 / 12,5 / 68,4 | 8,0 / 60,5 / 6,4 / 61,2 | 6,8 / 34,3 / 3,6 / 30,8 |
| nuits où l'ombre meurt (< 24 °C) | 24 / 2 564 / 7 / 2 822 | 19 / 1 875 / 4 / 2 070 | 13 / 1 473 / 0 / 1 632 | 9 / 727 / 0 / 763 |
| rectale au réveil au feu (T0) | (loin : 36,93 / 35,43 / 36,82 / 35,43) | 37,27 / 36,35 / 36,74 / 36,03 | 37,27 / 36,36 / 36,88 / 36,07 | 37,36 / 37,20 / 37,32 / 36,42 |
| peau au réveil au feu (T0) | (loin : 23,2 / 20,0 / 22,7 / 20,4) | 25,0 / 22,3 / 24,0 / 22,4 | 25,0 / 22,4 / 24,1 / 22,4 | 28,7 / 26,1 / 27,8 / 26,1 |

| froid 42 / 7 / 1337 / 2024 | témoin | 26:250e | 90:250e |
|---|---|---|---|
| nuits menant sous 32 °C (%) | 99,9 / 99,8 / 99,8 / 100 | 99,4 / 98,1 / 98,0 / 99,6 | 83,2 / 83,6 / 89,8 / 87,2 |
| nuits où l'ombre meurt (% des nuits) | 93 / 88 / 93 / 95 | 88 / 83 / 89 / 90 | 64 / 62 / 77 / 69 |
| rectale au réveil au feu (T0) | (loin : 32,9 / 33,5 / 33,7 / 33,1) | 34,1 / 34,2 / 34,6 / 34,1 | 36,4 / 36,3 / 36,0 / 35,9 |

- **Le passage a lieu ~13 h après le crépuscule en tempéré** (à l'aube et après : marche, boire, manger) et **3-5 h après
  en froid** (la soirée, avant ou au début du sommeil).
- **Rectale au réveil, nuits qui passent contre nuits qui ne passent pas** : tempéré 35,9 contre 37,2 °C (42, 1337), 34,2-
  34,7 contre 36,7-36,9 (7, 2024) : **prédiction tenue** (écart ≥ 0,5 °C ; mesuré 1,3-2,5). Le point 3 de la contre-lecture
  se confirme : la nuit refroidit le corps, et c'est le réveil refroidi qui passe ensuite en marchant.
- **Bras 26 éveillé, tempéré** : −42 % (42) et −62 % (1337) des nuits sous 32 °C, prédit 30-60 % : **tenue** ; −16 % (7)
  et −20 % (2024) : **réfutée**, aux deux seeds à hiver froid (air minimal médian −1,8 et 0 °C).
- **Peau au réveil au feu** (bras 26) : +1,3 à +2,4 °C sur le réveil loin du feu du témoin (prédit +2 à +4) : bas de la
  fourchette ; bras 90 : +5 à +6.
- **Froid : bras 90 éveillé** (le flux qui tient un dormeur à −10 °C en fonction pure) : 83-90 % des nuits passent encore
  (prédit < 50 % : **réfutée**) ; bras 26 éveillé > 90 % (prédit : **tenue**). Le sommeil au feu n'est que de 59-80 % ; le
  passage vient dans la soirée, éveillé ; l'ombre meurt encore 62-77 % des nuits.
- **Lecture** : là où il brûle, le feu tient le corps qui dort (rectale au réveil au feu 36-37,4 °C en tempéré, 36 °C en
  froid au bras 90). Ce qui fait passer sous 32 °C et mourir l'ombre, ce sont **les heures éveillées dans l'air froid**,
  nu : marcher, boire, manger, à l'aube en tempéré, le soir en froid. C'est la partie du modèle qui n'est pas validée et
  qui va contre Nielsen (FRD-v : à l'effort, le modèle est trop froid ; FRD-t : un seul terme, le débit du travail aux
  membres). Et un tiers du sommeil se fait à plus de 500 m du foyer. **Le seuil écrit avant (G3 sous 30 % alors que G2
  tient) mène à « la marche d'abord ».** En scène froide, un humain nu demande en plus ~90 W/m² de feu en continu, 6 à
  15 fois le bois sourcé : sans vêtement, le feu seul n'y suffit pas.
- **Ce que j'ai pu manquer** : la peau au réveil « au feu » mêle des dormeurs arrivés au feu tard ; le flux est le même
  pour 10-13 chauffés par foyer (plafond) ; le corps des enfants n'est pas lu ; une seule année, départ j135.

## Décision de l'utilisateur (2026-11-21, nuit)
1. **La marche d'abord** : corriger le corps à couches à l'effort dans l'air froid avant de brancher le feu.
2. **Scène froide** : le vêtement (FRD-b, isolation sourcée, découvert sous la pression du froid) viendra avec le feu,
   après la marche.

## FRD-w — la marche dans l'air froid : porte et plan (2026-11-21, nuit)
**Porte B** : (1) phénomène réel et sourcé : à l'effort, la rectale à 60 min ne dépend pas de l'air de 5 à 36 °C
(Nielsen 1938) ; dans le modèle, la marche nue dans l'air froid refroidit le noyau sans arrêt (FRD-v : −0,6 °C à 5 °C
contre 23 °C ; SOM-1 : 8 h de marche à +5 °C → 32,6 °C) ; (2) mécanisme absent, lu dans le code : les membres n'ont ni
muscle ni graisse (noyau et peau seulement, comme JOS-3) ; le travail chauffe tout le noyau du membre et le sang l'emporte
(`bf_core += extra / 1,163`) ; retiré, ce terme fait disparaître le transitoire mais casse Giesbrecht (FRD-t) ; (3) statu
quo : hors de Nielsen de 0,6 °C/h au moins. **Correction proposée** : des membres à quatre couches (os, muscle, graisse,
peau), constantes du modèle à 25 nœuds de Stolwijk (1971, NASA CR-1855), dont JOS-3 dérive ; le travail et le frisson
déposés dans le muscle ; aucune constante réglée. **Validation aux deux bouts** : Nielsen (5, 7, 23 °C, écart à 60 min
< 0,3 °C), Giesbrecht rejoué (chute 0,65-1,1 °C à l'exercice, plus qu'au frisson), Oksa (assis 1 h à 10 °C : rectale
inchangée ; muscle du mollet à 3 cm 29,5 °C), Horvath 1946-1947 (habillés) qui tient déjà. Sources : au sourceur.
**Ce que Nielsen valide, et pas plus** (relu, `out/pdf/nielsen1938.pdf`, p. 222-224) : la régulation à l'effort tient
la rectale « indépendante de l'air » à **900 kgm/min (~630 W)** jusqu'à 5 °C sans courant d'air ; à 8 °C sous deux
ventilateurs très forts, la limite est franchie (37,8 au lieu de 38,3 °C). « Cette limite basse est atteinte à un air
d'autant plus **haut** que l'effort est **faible** » ; au repos nu, elle est à 28-29 °C (Hardy & DuBois 1937). Pour la
marche à 4 km/h (~2,5-3 met, ~300 W), **aucun chiffre** : que le marcheur nu se refroidisse à 0-5 °C n'est donc pas faux
en soi. Ce qui est établi contre le modèle : à 630 W, 0,4-0,6 °C de trop à 5-7 °C (FRD-v), et la forme du transitoire
après un refroidissement lent (FRD-t), sans référence.

### FRD-w — Stolwijk 1971 lu, et le bilan d'énergie du transitoire (2026-11-21, nuit)
**Stolwijk 1971** (NASA CR-1855, scan lu page par page, `out/pdf/stolwijk1971.pdf` ; `../SOURCES.md`) : six segments à
quatre couches ; jambes : noyau (os, tissu conjonctif) 6,94 kg, **muscle 10,19 kg**, graisse 2,38, peau 1,20 ; travail
de vélo réparti 0,60 aux jambes, 0,30 au tronc, 0,08 aux bras (WORKM) ; frisson selon la masse musculaire (CHILM) ;
**débit du muscle : BF = BFB + (Q − QB), 1 litre de sang par kcal de chaleur produite** (justifié : le muscle qui
travaille est à ~1 °C au-dessus du sang artériel). C'est **la même loi** que le terme de JOS-3 mis en cause par FRD-t
(1 L/h par 1,163 W). Des membres à quatre couches ne changeraient donc pas la loi, seulement la masse que le sang
réchauffe (le muscle sans l'os).
**Bilan d'énergie** (`heat_shadow::tests::transitoire_bilan_d_energie`, 70 kg, couché 3 h nu sous le ciel, puis marche) :

| air | déficit au lever : noyaux des membres · du tronc | cuisse · jambe au lever | 10 min de marche : membres · tronc · rectale | 60 min |
|---|---|---|---|---|
| 6 °C | 663 · 38 kJ | 28,7 · 25,0 °C | +265 · −164 kJ · −1,10 | +370 · −261 · −2,84 |
| 10 °C | 589 · 35 kJ | 29,6 · 26,2 °C | +246 · −139 kJ · −0,95 | +379 · −178 · −2,01 |
| 14 °C | 509 · 31 kJ | 30,5 · 27,5 °C | +224 · −113 kJ · −0,80 | +384 · −95 · −1,17 |

- Couché, le corps garde le tronc (35 kJ de déficit) et laisse refroidir les membres (~600 kJ). En marchant, les membres
  reprennent ~250 kJ en 10 min, dont ~60 kJ de leur propre travail (~100 W aux jambes) : **le reste vient du tronc**, et
  la rectale tombe d'environ 1 °C. C'est de la physique de stockage, pas un artefact de nœud.
- **Les membres du modèle ne sont pas trop froids** : 1 h assis à 10 °C en short, le mollet réel est à **29,5 °C** à 3 cm
  (Oksa) ; le modèle y met le noyau de la jambe à 34,4 °C (FRD-v) ; après 3 h couché à 10 °C, 26,2 °C. Si les membres
  réels refroidissent au moins autant, le froid stocké est au moins aussi grand.
- **Le débit du modèle n'est pas trop fort** : 1 L/kcal donne ~30 L/h à une cuisse qui marche ; le débit réel d'une jambe
  en marche est plutôt de l'ordre de 1 L/min (de mémoire, à sourcer) : le réel réchaufferait les membres **plus vite**,
  au prix d'une chute du tronc au moins aussi rapide.
- **Lecture** : le transitoire du lever est l'ordre de grandeur attendu d'un corps nu dont les membres ont refroidi de
  6 à 10 °C ; il n'est pas validé, mais rien de ce qu'on sait ne le dit faux. Et pour la marche prolongée à faible
  intensité dans l'air froid, Nielsen dit que la limite basse monte quand l'effort baisse (aucun chiffre). **La prémisse
  de FRD-w (« la marche du modèle est fausse ») ne tient plus** ; des membres à quatre couches ne sont pas justifiés par
  un écart mesuré. Ce qui reste établi contre le modèle : 0,4-0,6 °C de trop à 630 W à 5-7 °C (FRD-v).
- **Conséquence** : ce que FRD-feu-1 montre serait alors le réel d'un humain nu : la nuit refroidit les membres, la
  marche du matin le paie. Les humains réels font autre chose : ils se réchauffent au feu avant de partir, et ils
  s'habillent. Ce sont des conduites et des techniques, pas une correction du corps.

## Débat (2026-11-21, nuit, contre-lecture du bilan d'énergie) — réponses
1. *Le bilan n'est pas fermé (noyaux seulement ; 41 kJ sans origine) ; la rectale reçoit d'abord le retour veineux des
   jambes.* **Retenu pour le bilan** (à fermer sur les 85 nœuds) ; **déjà mesuré pour la sonde** : la tête et le sang
   central chutent autant que le bassin (SOM-1, « tête contre bassin »).
2. *Le défaut établi (Nielsen) et le transitoire ne sont pas indépendants : une consigne centrale fixée par l'effort
   jouerait aussi sur la marche.* **Retenu : c'est le nouveau FRD-w.**
3. *« L'ordre de grandeur attendu » est une rationalisation après coup ; le seuil écrit avant disait « non validé ».*
   **Retenu** : la lecture « la prémisse de FRD-w ne tient plus » et la « conséquence » qui suit sont **retirées**. Le
   transitoire reste **non validé**, au-dessus de la validation (Giesbrecht).
4. *La généralisation à FRD-feu-1 ne couvre pas tous ses régimes (froid : passage le soir ; 7 et 2024 : la nuit couchée
   refroidit ; SOM-1 : dérive continue).* **Retenu** : passages de `out/feu2/` à classer selon le temps depuis le sommeil.
5. *Mollet d'Oksa contre noyau de la jambe : comparaison que FRD-v jugeait impossible.* **Retenu** : l'argument est retiré.
6. *« ~1 L/min » de mémoire.* **Retenu** : retiré.
7. *Frisson pendant la marche ?* **Vérifié** : `layers.rs` ne coupe pas le frisson à l'effort.
8. *La règle 11.B.3 joue contre « des conduites, pas une correction du corps ».* **Retenu.**

## FRD-w recentré — la consigne centrale fixée par l'effort (2026-11-21, nuit)
**Défaut établi** (FRD-v) : à 630 W, la rectale du modèle à 60 min est plus basse à 5-7 °C qu'à 23 °C de 0,44-0,61 °C,
contre < 0,15 °C chez Nielsen. **Mécanisme réel et sourcé** (Nielsen 1938) : à l'effort, la température centrale est
**régulée** à un niveau fixé par l'intensité (rectale à 60 min linéaire en O₂, Abb. 5), indépendant de l'air ; JOS-3
régule autour des consignes de repos. **Correction** : la consigne centrale monte avec la production d'activité, pente
lue dans Nielsen (Abb. 5), aucune constante réglée sur l'écart. **Validation** : Nielsen 5/7/23 °C (écart < 0,3 °C) ;
Oksa (repos : inchangé par construction) ; Giesbrecht (chute à l'exercice 0,65-1,1 °C) ; puis le transitoire relu.
**Pente lue** (Nielsen 1938, Abb. 5, p. 200, figure lue à l'œil : 3 sujets, rectale à 60 min contre O₂) : de ~37,0 °C
vers 0,7 L/min à 38,0-38,7 vers 2 L/min et 39,0-39,4 vers 2,7 : **0,6 à 1,0 °C par L/min d'O₂** (1 L/min ≈ 335 W), soit
**k = 0,0018 à 0,0030 °C par W** de production au-dessus du repos (lecture de figure : fourchette, deux bouts).
**Essai en fonction pure** (`layers::tests::nielsen_consigne_selon_l_effort`) : consigne centrale de chaque segment +
k × (production d'activité − métabolisme de base), protocole de FRD-v (630 W, 147 W mécaniques, 0,3 m/s, 60 min).
**Prédictions** (avant le test) : à 23 °C, le modèle tenait déjà (+1,01, réel +1,0) parce que la sueur, commandée par
l'erreur, équilibre ; avec la consigne déplacée (+0,9 à +1,6 °C), la sueur démarre plus tard : **+1,3 à +1,8 °C à 23 °C
(dépassement)** ; à 5 °C, la vasoconstriction et le frisson plus forts portent la montée à +0,7 à +1,1. Écart 5/23 °C :
**pas meilleur que 0,3** (il change de signe ou reste grand). **Réfuté** si l'écart tombe sous 0,3 aux deux bouts de k
avec 23 °C entre +0,85 et +1,15 : la consigne d'effort est alors le mécanisme manquant.
**Consigne d'effort mesurée** (`layers::tests::nielsen_consigne_selon_l_effort`) — **prédiction tenue** : k = 0,0018 /
0,0030 °C/W relève toutes les rectales (23 °C : +1,53 / +1,88, réel +1,0 : dépassement) et laisse l'écart 23 − 5 °C à
0,58 / 0,55 (sans : 0,62). **Ce n'est pas le mécanisme manquant.**
**Perte sèche contre Nielsen** (`nielsen_perte_seche_selon_l_air`) : à 5 °C, seconde demi-heure, le modèle perd **413 W**
par convection et rayonnement, **contre ~314 W mesurés** (270 kcal/h, Abb. 18 ; Nielsen note que ce chiffre est un peu
sous-estimé) : **30 % de trop** ; la vitesse d'air (0,1 à 0,3 m/s) n'y change rien. Cause lue dans le code
(`layers.rs` l. 353-357) : h_c = max(3 ; 8,6·v^0,53 ; **5,66·(met − 0,85)^0,39**) ; à 630 W (5,8 met) le terme d'activité
de Gagge donne 10,6 W/m²K alors que les sujets pédalent **sur place**. ISO 7933 (`../SOURCES.md`, couche d'air selon la
marche), pour un corps immobile à 0,3 m/s : Ia = 0,097 m²K/W, soit ~330 W à 5 °C.
**Prédiction** (avant le test `nielsen_sans_convection_d_activite`, terme d'activité retiré, rejeu de Nielsen seul) :
perte sèche à 5 °C **300-350 W** ; écart 23 − 5 °C **sous 0,3 °C** ; 23 °C entre +0,9 et +1,15. Si oui, le « défaut de
Nielsen » de FRD-v était **un artefact du rejeu** (formule de convection d'une marche appliquée à un vélo), et rien ne
reste établi contre le corps à l'effort. Réfuté si l'écart reste au-dessus de 0,3.
**Mesuré** (`layers::tests::nielsen_sans_convection_d_activite`) : sans le terme d'activité, perte sèche à 5 °C **300 W
(0,1 m/s) / 335 W (0,3 m/s)**, comme Nielsen (~314) : **tenu** ; mais rectale à 60 min +1,18 / +1,22 à 5 °C et +0,83 /
+0,77 à 23 °C (réel +1,0 partout) : écart 23 − 5 °C **−0,35 / −0,45**, le signe s'inverse : **réfuté** (prédit < 0,3).
Peau moyenne à 5 °C 27-29 °C (Nielsen, haut du corps à 9,3 °C sous ventilateur : 22,8).
**Lecture** : selon la formule de convection, le modèle place la rectale de Nielsen à 5 °C 0,6 °C **trop bas** (avec le
terme d'activité) ou 0,4 °C **trop haut** (sans) ; le réel est entre les deux. **Le « défaut de Nielsen » de FRD-v est
dans l'incertitude du rejeu** (coefficient de convection d'un cycliste immobile sous une hélice, non mesuré) : il n'est
plus établi contre le corps. Il ne reste **aucun écart établi** du corps à couches à l'effort ; le transitoire du lever et
la marche prolongée nue dans l'air froid restent **non validés** (aucune source chiffrée). Par la règle 11 (porte B, condition 1 :
« son absence ou sa forme fausse se lit dans le code ou se mesure »), FRD-w n'a plus d'objet tant qu'une source ne
chiffre pas un humain nu qui marche dans l'air froid ou qui se lève d'une nuit froide.
**Sources qui trancheraient** (articles payants, J Appl Physiol, introuvables par le sourceur) : Scholander et al. 1958
(13:211, Pitjandjara nus entre leurs feux, rectale et pied toutes les 30 min), Hammel et al. 1959 (14:605, Aborigènes et
témoins blancs, nuit à 3 °C), Wyndham & Morrison 1958 (Kalahari). L'accès de l'utilisateur (Nielsen 1938 a été obtenu par
l'École des Mines d'Alès) pourrait les ouvrir.

## Décision de l'utilisateur (2026-11-22, nuit) : brancher le feu sur ce corps, en attendant les sources
Le corps à couches est tenu pour **non validé mais pas contredit** ; les articles Scholander 1958, Hammel 1959, Wyndham
1958 sont demandés à l'utilisateur. On branche le feu et les conduites qui vont avec.

## FRD-FB — brancher le feu : plan (2026-11-22, avant pré-mortem)
Un changement, une chose ; chaque étape mesurée seule (4 seeds × 2 scènes, 1 an, j135), sur une branche `fb` :
- **FB-0 (ombre)** : ce que les conduites peuvent sauver, avant de les coder. Bras d'ombre (même run, comme FRD-feu-1) :
  témoin ; feu 26 W/m² à qui est à portée, éveillé ou endormi (« 26e », déjà mesuré) ; **26e + une heure au feu au réveil**
  (l'ombre reçoit le feu la première heure après le sommeil, où qu'elle soit : contrefactuel « se réchauffer avant de
  partir ») ; **26e + tout le sommeil au feu** (contrefactuel « aller dormir au feu ») ; **les deux**. Grandeur : nuits
  menant sous 32 °C et morts de l'ombre, hiver, adultes ; réveils au feu.
- **FB-1 (le feu existe)** : un clan qui connaît le feu entretient un foyer au camp ; le bois se ramasse (tâche, coût en
  temps, biomasse de la tuile), se stocke au clan, brûle la nuit ; le flux reçu naît du bois brûlé et du nombre de
  chauffés (`campfire_w_m2`, ṁ partagé). Le corps reste en ombre ; seul le temps de ramassage change le monde.
- **FB-2 (les conduites)** : le cerveau lit le corps à couches (sensation), dort au feu, s'y réchauffe avant de partir ;
  l'ancienne jauge garde la santé.
- **FB-3 (la santé par le noyau)** : la mort et l'incapacité viennent du noyau ; l'ancienne jauge disparaît.
**Prédictions FB-0** (tempéré 42 / 7 / 1337 / 2024 ; « 26e » mesuré : 8,0 / 60,5 / 6,4 / 61,2 % des nuits sous 32 °C) :
- une heure au feu au réveil : 7 et 2024 tombent à **30-45 %** (le réveil refroidi est la cause, `out/feu2/`) ; 42 et 1337
  sous 4 % ;
- tout le sommeil au feu : 7 et 2024 à **40-55 %** (un tiers du sommeil est loin du foyer) ;
- les deux : **sous 25 %** en tempéré ; en froid, au-dessus de 80 % (26 W/m² ne couvrent que ~0 °C).
- **Seuil** : si « les deux » laisse plus de 25 % des nuits d'hiver tempéré sous 32 °C pour 7 ou 2024, les conduites au
  feu ne suffisent pas à un humain nu par 0 °C : **FB-3 ne se branche pas sans le vêtement (FRD-b)** ; FB-1 et FB-2
  peuvent se faire, la santé reste l'ancienne.

## Débat (2026-11-22, nuit, pré-mortem de FRD-FB) — réponses, et plan révisé
1. *« Une heure au feu au réveil » garde l'activité vécue (la marche) sous le feu et retire l'heure qui fait passer.*
   **Retenu** : l'heure au feu est **insérée** (repos assis au feu), puis l'heure vécue est rejouée telle quelle.
2. *« Tout le sommeil au feu » téléporte des dormeurs à 500 m et plus.* **Retenu** : au début du sommeil, l'ombre marche
   d'abord jusqu'au foyer (distance ÷ 4 km/h, dans l'air de la nuit) ; au-delà de 2 h de marche, elle dort sur place, sans feu.
3. *FB-1 avant FB-2 crée une tâche sans motif (règle 10).* **Retenu** : FB-1 devient **une ombre du budget de bois**
   (biomasse, temps, distance), sans toucher au monde ; ramasser ne deviendra réel qu'avec son motif (FB-2).
4. *FB-2 relance le corps mort qui dirige un vivant ; trois choses d'un coup ; TSENS de 5 à 85 kg non fait.* **Retenu** :
   FB-2 sera découpé (abri et fin de l'abri d'abord) ; part des heures à sensation saturée et TSENS selon la masse avant.
5. *Les prédictions de FB-0 reposent sur une lecture suspendue (« le réveil refroidi est la cause ») ; 1 000-1 200
   passages en buvant.* **Retenu** : chaque passage est classé par heures depuis le réveil ; les prédictions de FB-0
   ci-dessus restent écrites, mais leur lecture attendra ce classement.
6. *26 W/m² est un plafond (10-13 chauffés par foyer).* **Retenu** : les bras de conduite aussi à **8 W/m²** (le feu de
   3,5 dormeurs partagé par 12).
7. *Le secours au crépuscule efface le cumul.* **Retenu** : un bras « les deux » non secouru.
8. *Bois, enfants, lecteurs de l'ancienne jauge, coût, FHC.* **Noté** pour FB-1 à FB-3 ; le coût se lit sur cette série.
- *Rejouer la nuit de Scholander en fonction pure, prédictions avant.* **Retenu**, pour l'arrivée de l'article.
**Bras de FB-0** (une run, appariés) : témoin ; 26e ; 26e + réveil ; 26e + sommeil au feu ; 26e + les deux ; 8e + les deux ;
26e + les deux, non secouru. Prédictions : celles du plan (26 W/m²) ; à 8 W/m², les deux conduites réduisent les nuits sous
32 °C de **moins de moitié** de ce qu'elles font à 26 ; non secouru : plus de nuits sous 32 °C qu'avec secours (cumul).

### FB-0 — mesuré, tempéré (`838f71f`, Pi, 2026-11-21/22, 23 h 29-1 h 20, heure de Paris ; `out/fb0/`)
Hiver, adultes ; nuits de crépuscule à crépuscule ; bras appariés ; « e » feu à qui est éveillé à portée, « r » une heure
assise au feu insérée au réveil, « s » marcher jusqu'au foyer et y dormir, « n » non secouru.

| tempéré 42 / 7 / 1337 / 2024 : nuits sous 32 °C (%) · morts de l'ombre | |
|---|---|
| témoin | 13,9 / 72,3 / 17,0 / 76,1 · 24 / 2 564 / 7 / 2 822 |
| 26e | 8,0 / 60,5 / 6,4 / 61,2 · 13 / 1 473 / 0 / 1 632 |
| 26e + réveil (r) | 6,2 / 59,7 / 4,3 / 60,4 · 8 / 1 767 / 0 / 1 841 |
| 26e + dormir au feu (s) | 5,8 / 57,0 / 4,3 / 58,3 · 10 / 1 198 / 0 / 1 411 |
| **26e + les deux (rs)** | **4,6 / 56,9 / 3,2 / 58,0** · 9 / 1 415 / 0 / 1 594 |
| 8e + les deux | 9,1 / 68,2 / 10,9 / 71,2 · 20 / 2 771 / 4 / 2 909 |

- **Sommeil au feu** : 94-100 % avec « s » (la marche jusqu'au foyer est faite) ; rectale au réveil au feu 36,0-37,3 °C.
- **Quand passe-t-on** : dans 7 et 2024, **64-88 % des passages ont lieu dans l'heure même du réveil** (« reveil_0h »),
  9-32 % une à deux heures après ; en dormant 1-4 %. L'heure au feu insérée au réveil (r) n'y change presque rien
  (−0,1 à −1 point) : 26 W/m² assis une heure n'apportent ~170 kJ, quand les membres ont ~600 kJ de déficit (bilan FRD-w).
- **Prédictions** : « les deux » sous 25 % pour 7 et 2024 : **réfutée** (57-58 %) ; 42 et 1337 sous 4 % : tenue pour 1337
  (3,2), presque pour 42 (4,6) ; à 8 W/m², moins de la moitié de l'effet de 26 : **tenue** (27-52 % de l'effet). Le bras non
  secouru meurt tôt (les nuits comptées tombent à 1 680-2 017 pour 7 et 2024) : non lisible tel quel.
- **Seuil écrit avant franchi** : « les deux » laisse 57-58 % des nuits d'hiver tempéré sous 32 °C pour 7 et 2024 (air
  minimal médian −1,8 et 0 °C) : **sur ce corps, aucune conduite au feu ne tient un humain nu qui sort par 0 °C** ; c'est
  la sortie du matin qui passe, pas la nuit. **FB-3 (la santé par le noyau) ne se branche pas sans le vêtement (FRD-b).**
  FB-1 (ombre du bois) et FB-2 (conduites) restent possibles, la santé gardant l'ancienne jauge.
- **Scène froide de FB-0** (même série, fin 4 h 30) : nuits sous 32 °C témoin 99,8-100 % ; « 26e + les deux » **97,2-99,5 %** ;
  morts de l'ombre 86-92 % des nuits avec ou sans conduite. Passage médian **3-5 h après le crépuscule** ; 20-25 % en
  dormant (1337 : 5 %), 20-30 % dans l'heure du réveil, le reste 3 h et plus après le réveil. Rectale au réveil au feu
  33,9-34,6 °C. Les conduites au feu à 26 W/m² n'y font rien : il y faudrait ~90 W/m² (FRD-feu-0) et le vêtement.

## Débat (2026-11-22, contre-lecture de FB-0, demandée par l'utilisateur) — réponses
1. *La conclusion contredit la source d'ouverture : les Pitjandjara nus tiennent des nuits à ~0 °C entre leurs feux.*
   **Retenu** : « aucune conduite au feu ne tient un humain nu par 0 °C ; FB-3 attend le vêtement » est **suspendu**. Le
   chiffre de terrain réfute soit le corps, soit les conduites testées ; il ne prouve pas le besoin du vêtement.
2. *Réveillé au feu à 36-37 °C, puis sous 32 °C dans l'heure : 4 °C ou plus en une heure, hors de Giesbrecht (~1 °C).*
   **Retenu** : à lire dans les sorties (chute réveil → passage, nuits qui passent, bras « rs ») ; un relevé de domaine
   (chute horaire au-delà de la plage validée) s'ajoute à l'instrument.
3. *« r » teste une dose (1 h, 26 W/m², 1 m), pas une conduite ; la conclusion était acquise.* **Retenu** : la conduite
   s'écrit avec une règle d'arrêt naturelle : rester au feu **jusqu'au lever du soleil**, à 0,5 m.
4. *L'heure insérée ajoute du froid (morts 1 473 → 1 767 à 7, 1 632 → 1 841 à 2024) et décale l'ombre de l'air réel.*
   **Retenu** : le bras « r » est retiré tel quel.
5. *« s » refait la marche jusqu'au foyer à chaque reprise du sommeil (réveils pour boire, micro-sommeils).* **Retenu,
   défaut de l'instrument** : la marche ne doit se faire qu'une fois par nuit.
6. *La sortie du matin est décidée par un cerveau aveugle au corps : c'est la conduite absente.* **Retenu** : bras
   « l'éveillé de nuit reste au feu jusqu'au soleil » (boire et manger reportés), contrefactuel.
7. *Le seuil ne tient qu'à 2 seeds.* **Retenu** : nuits classées par l'air au passage, toutes seeds.
8. *La scène froide confirme le vêtement, à un seul flux.* **Noté.**
- *Ce que j'ai manqué* : « reveil_0h » compte à la fois l'heure insérée et l'heure vécue. **Retenu.**
**Suite proposée** (avant de choisir entre vêtement et conduites) : lire les sorties existantes (points 2, 4, 7), corriger
l'instrument (5), puis une série avec les bras « au feu jusqu'au soleil, 0,5 m » et « l'éveillé reste au feu jusqu'au
soleil ». Si l'humain nu tient alors comme les Pitjandjara, la suite est la conduite (« ne pas sortir avant le jour »,
lue sur le corps, FB-2) et FB-3 n'attend pas le vêtement ; sinon, le corps est à revoir avant le vêtement.

## FB-0b — conduites à règle d'arrêt naturelle : prédictions (2026-11-22, avant la série)
Instrument corrigé : la marche jusqu'au foyer se fait **une fois par nuit** (remise à zéro au crépuscule) ; chaque heure
relève la baisse de rectale (heures « hors domaine » : baisse > 1,1 °C, le haut de Giesbrecht) ; chaque passage porte
l'air de l'heure et la baisse de l'heure. Bras : témoin ; **26es** (dormir au feu, corrigé) ; **26esj** (et la nuit,
qui ne dort pas reste assis au foyer à 0,5 m, 4 × 26 W/m², jusqu'au lever du soleil ; boire, manger, marcher reportés) ;
**8esj** (le même, feu partagé). Le bras « r » est retiré (débat, point 4).
**Prédictions** (hiver, adultes) :
- **26esj, tempéré** : nuits sous 32 °C **sous 10 %** pour 7 et 2024 (contre 57-58 % pour « rs ») ; les passages restants
  ont lieu **le jour**, plus de 2 h après le lever du soleil. Si oui, c'est la sortie nocturne qui tuait, et la conduite
  « ne pas sortir avant le jour » suffit à un humain nu par ~0 °C, comme les Pitjandjara.
- **26esj, froid** : encore **au-dessus de 60 %** (air −7 à −11 °C : 104 W/m² assis à 0,5 m couvrent à peine la nuit, et
  le jour reste froid).
- **Heures hors domaine** (baisse > 1,1 °C/h) : témoin tempéré 7 et 2024, plus de 3 % des heures vécues d'hiver ;
  26esj, moins de 1 %.
- **Seuil** : si 26esj tient (< 10 % en tempéré pour 7 et 2024), la suite est la conduite lue sur le corps (FB-2), et la
  santé par le noyau (FB-3) ne dépend pas du vêtement en tempéré ; la scène froide attend le vêtement. Sinon, le corps
  hors domaine (chute > 1,1 °C/h) est à revoir avant tout.

### FB-0b — mesuré, tempéré (`78ef6fc`, Pi, 2026-11-22, 12 h 15-13 h 30, heure de Paris ; `out/fb0b/`)
Hiver, adultes. « es » : dormir au feu (une marche par nuit) ; « esj » : et la nuit, l'éveillé reste assis au foyer à 0,5 m
jusqu'au jour.

| tempéré 42 / 7 / 1337 / 2024 | nuits sous 32 °C (%) | morts de l'ombre | heures hors domaine (baisse > 1,1 °C/h) |
|---|---|---|---|
| témoin | 13,9 / 72,3 / 17,0 / 76,1 | 24 / 2 564 / 7 / 2 822 | 5,4 / 11,9 / 5,8 / 13,0 % |
| 26es | 5,8 / 56,9 / 4,3 / 58,2 | 9 / 1 172 / 0 / 1 396 | 4,5 / 10,4 / 4,6 / 11,1 % |
| **26esj** | **0 / 6,1 / 0 / 4,0** | 0 / 156 / 0 / 74 | 1,1 / 5,4 / 1,4 / 5,3 % |
| 8esj | 0 / 54,0 / 0 / 53,0 | 0 / 741 / 0 / 962 | 3,7 / 8,0 / 4,0 / 8,7 % |

- **Prédiction tenue** : 26esj ramène 7 et 2024 **sous 10 %** (6,1 et 4,0 %, contre 57-58 % pour « es ») ; 42 et 1337 à 0.
  **C'était la sortie nocturne** (boire, manger, marcher dans le noir) qui faisait passer : un humain nu qui reste au feu
  jusqu'au jour tient un hiver à ~0 °C, comme les Pitjandjara. Avec le feu partagé (8 W/m², 32 à 0,5 m), non : 53-54 %.
- **Les passages restants ont lieu 13-14 h après le crépuscule** (à l'aube et peu après), 51-75 % dans l'heure du réveil
  (prédit : le jour, plus de 2 h après le lever : **réfutée en partie**).
- **Relevé de domaine** : **la plupart des passages se font par une baisse de plus de 3 °C en une heure** (témoin 7 :
  4 338 sur 5 204 ; 2024 : 4 310 sur 5 381), bien au-delà de toute validation (Giesbrecht : ~1 °C). Heures hors domaine
  témoin 5-13 % des heures vécues d'hiver ; 26esj 1,1-5,4 % (prédit < 1 % : **réfutée**). **Là où le corps tue, il est
  hors de son domaine validé.**
- **Seuil** : 26esj tient en tempéré : la suite est la conduite lue sur le corps (FB-2 : « ne pas sortir de nuit, rester au
  feu ») ; la santé par le noyau (FB-3) ne dépend pas du vêtement en tempéré, **mais** elle tuerait par des chutes hors
  domaine : avant FB-3, une règle sur le domaine (ou la validation attendue de Scholander/Hammel).
- **Scène froide** (même série, fin 14 h 45) : nuits sous 32 °C témoin 99,8-100 % ; 26es 97,7-99,7 % ; **26esj 85,7-97,2 %**
  (prédit au-dessus de 60 % : **tenue**) ; 8esj 98-99,9 %. Avec « esj », le passage recule à **12 h après le crépuscule**
  et **44-49 % des passages ont lieu en dormant au feu** (26 W/m² à 1 m couvrent ~0 °C, l'air est à −5/−15 °C). Heures hors
  domaine : témoin **38-53 %** des heures vécues d'hiver, esj 16-18 %. Sans vêtement, aucune conduite au feu ne tient la
  scène froide ; et le corps y passe la moitié de l'hiver hors de son domaine validé.
**Conclusion de FB-0b** : en tempéré, la conduite « la nuit, rester au feu jusqu'au jour » (avec un feu à soi, ~26 W/m²
à 1 m et 0,5 m éveillé) tient l'humain nu ; la sortie nocturne tuait. En froid, il faut le vêtement. Partout, les passages
sous 32 °C se font surtout par des chutes de plus de 3 °C/h, hors de toute validation : **FB-3 (la santé par le noyau)
demande d'abord une règle de domaine ou la validation de Scholander/Hammel**. La suite possible sans attendre : FB-1
(ombre du bois : le feu à soi coûte-t-il un bois que le clan peut ramasser ?) et FB-2 (la conduite « rester au feu la nuit »
lue sur le corps, santé inchangée).

## FB-1 — l'ombre du bois : conception et prédictions (2026-11-22, écrites avant le code)
**Question** : un feu à soi (FB-0b : ~26 W/m² à 1 m, ou 104 W/m² à 0,5 m éveillé) coûte-t-il un bois qu'un clan peut
ramasser sans prendre sur la subsistance (FHC : 1-3 h de cueillette l'hiver) ? **Observation seule** (`froid.rs`, rien
du monde ne change).
- **Demande** : chaque nuit où l'air de minuit au camp est sous +5 °C (FRD-feu-0 : au-dessus, pas besoin de feu), les
  feux brûlent toute la nuit (heures de soleil couché) ; un feu pour 3,5 membres (géométrie, non sourcée) ; ṁ = **0,46 à
  2,3 kg/h** par feu (26 W/m² à 1 m, bouts haut et bas de FRD-feu-0).
- **Offre** : bois mort par biome (`../SOURCES.md`, « Bois mort ») : forêt tempérée **7-50 t/ha** (tC × 2), taïga **27-55
  t/ha** (m³ × 0,4), savane 3,9, forêt tropicale comme tempérée (**non sourcé**), prairie, steppe, toundra, déserts **0**
  (pas d'arbres) ; part ramassable à la main **0,2-1** (**choix**, non sourcé). Apport ignoré (≤ 0,7 t/ha/an).
- **Épuisement** : le clan ramasse au plus près ; le rayon épuisé est celui du disque dont le stock égale le bois brûlé
  depuis que le camp est là (remis à zéro quand le camp bouge de plus de 100 m) ; stock lu sur les tuiles du monde
  (une sur 16) autour du camp.
- **Portage** : charges de **20 kg** (sous les 25-50 kg sourcés), aller-retour au rayon épuisé à 4 km/h, **15 min** de
  ramassage par charge (**choix**) ; heures par adulte et par jour.
- Deux bouts : bas = (ṁ 2,3 ; stock bas ; part 0,2), haut = (ṁ 0,46 ; stock haut ; part 1).
**Prédictions** (hiver, camps en forêt tempérée ou taïga) : bout haut, rayon épuisé en fin d'hiver **sous 150 m**,
portage **sous 15 min** par adulte et par jour ; bout bas, rayon **500 m à 1,5 km**, portage **0,5 à 2 h**. Camps hors
forêt : stock nul, feu impossible sans aller loin (le banc le dit).
**Seuil** : si, au bout bas, le portage reste sous 1 h par adulte et par jour dans les camps en forêt, le bois ne lie pas :
FB-2 peut se faire avec un feu que l'on suppose alimenté ; au-delà de 2 h, le bois concurrence la subsistance (FHC), et le
ramassage doit exister avant la conduite.
Banc : `froid` avec `FROID_BOIS=1`, sans ombre thermique (~40 min pour 8 runs, relançable à peu de frais) : la
contre-lecture suit la mesure au lieu d'un pré-mortem. Second compteur : `jours.csv` doit être identique à celui de
`out/fb0b/` (même binaire de simulation, même seed : l'ombre du bois ne touche à rien).

### FB-1 — mesuré (`1c13fb5`, Pi, 2026-11-22, 14 h 55-15 h 40 ; `out/fb1/`, `scripts/fb1.py`)
Hiver (trimestres 0 et 3), un camp-jour par clan. **Second compteur tenu** : les 8 `jours.csv` sont identiques au bit
près à ceux de `out/fb0b/` (l'ombre du bois ne touche à rien).
- **Camps près d'une forêt** (forêt tempérée ou taïga dans 1,5 km : 170-707 ha) : bout bas (2,3 kg/h par feu, 7-27 t/ha,
  part 0,2) : 9,7-11,3 kg par membre et par nuit, rayon épuisé médian **75-100 m** (max 350 m ; 925-1 325 m dans les camps
  de froid 2024 et 42 à peu de forêt), portage **0,15-0,17 h par membre et par jour** (90e centile 0,24-0,38) ; bout haut
  (0,46 kg/h, 50-55 t/ha, part 1) : 1,9-2,3 kg par membre et par nuit, rayon 25 m, **2 min par jour**. Prédit : rayon
  bas 500 m-1,5 km, portage 0,5-2 h : **réfuté, le bois est moins cher que prévu** ; bout haut : tenu.
- **Mais les camps où le feu compte n'ont pas de bois** : tempéré 7 et 2024 (les deux hivers à ~0 °C) et froid 7 : **aucune
  forêt dans 1,5 km**, tous les camps-jours d'hiver ; froid 42 : 116 camps-jours sur 180 ; froid 2024 : 59 sur 180.
  Tempéré 42 : aucune nuit sous +5 °C à minuit (pas de feu) ; 1337 : 13 nuits.
- **Seuil** : dans les camps en forêt, le portage reste sous 1 h (0,2-0,4 h au 90e centile au bout bas) : **le bois ne lie
  pas** ; mais, avec le stock posé à 0 hors forêt, **le feu est impossible là où il sauverait** sans changer de camp.
- **Ce que j'ai pu manquer** : le stock nul en prairie et en steppe est un **choix** (« pas d'arbres ») : arbres des cours
  d'eau, buissons, bouses séchées (combustible réel des steppes) n'existent pas dans le monde ; c'est lui qui décide la
  conclusion pour 7 et 2024. Le portage ne compte que le bois, ni la nuit froide pour aller le chercher, ni la hache.
  L'apport (≤ 0,7 t/ha/an) est ignoré, sans effet à l'échelle d'un hiver.
**Conséquence pour FB-2** : la conduite au feu demande d'abord **un combustible là où l'on vit** ; soit le camp va vers
le bois (le choix du camp lit la valeur du feu), soit les combustibles des pays ouverts sont à sourcer (bois des rives,
buissons, bouses).

## Débat (2026-11-22, contre-lecture de FB-1) — réponses
1. *Le portage ne mesure presque que `PICK_H` (0,25 h par charge de 20 kg = 80 kg/h, non sourcé), le même aux deux bouts.*
   **Retenu** : redépouillé ci-dessous à 20 et 80 kg/h.
2. *Divisé par tous les membres, enfants compris ; le seuil est par adulte.* **Retenu** : part d'adultes lue dans `jours.csv`.
3. *L'épuisement remis à zéro à chaque petit déplacement (50 tuiles, pas 100 m) ; un an seulement.* **Retenu** : une carte
   d'épuisement par tuile, persistante, à faire si le bois devient un champ du monde.
4. *« Pas de bois » peut tenir à la fenêtre de 1,5 km (trajets sourcés jusqu'à 5-10 km).* **Retenu** : distance à la forêt
   jusqu'à 10 km à mesurer.
5. *Corrélation structurelle forêt-froid ; 4 seeds pas dans le même sens.* **Retenu** : le constat ne vaut que pour 3 runs
   sur 8 (tempéré 7, 2024 ; froid 7) entièrement, 2 en partie.
6. *Stock nul hors forêt : porte tout ou rien sans impossibilité physique.* **Retenu** : combustibles des pays ouverts au sourceur.
7. *Neige et bois debout en taïga.* **Retenu** : part au sol contre debout à sourcer.
8. *Demande du bout bas 7-14 fois l'usage malien.* **Noté.**
**Redépouillement, prédiction (avant)** : portage par adulte = (kg ÷ vitesse de ramassage + charges × aller-retour) ÷
adultes. À 20 kg/h, bout bas, camps en forêt : **0,8 à 1,3 h** par adulte et par jour (médiane) ; à 80 kg/h : 0,25-0,4 h ;
bout haut sous 0,25 h dans les deux cas. Seuil inchangé (1 h ; 2 h).
**Redépouillé** (camps-jours d'hiver en forêt avec feu ; adultes = heures-adultes ÷ 24 ÷ population du jour) : bout bas,
20 kg/h : **0,54-0,60 h par adulte et par jour** (médiane ; 90e centile 0,60-0,78) ; 80 kg/h : 0,15-0,17 (0,18-0,37) ;
bout haut : 0,11 h à 20 kg/h, 0,03 à 80. Prédit 0,8-1,3 h au bout bas lent : **réfuté (plus bas)**. **La conclusion tient
aux quatre bouts** : en forêt, le bois reste sous 1 h par adulte et par jour ; au bout le plus lent (2,3 kg/h par feu,
stock bas, part 0,2, 20 kg/h), il prend toutefois ~0,6 h, à mettre en regard des 1-3 h de cueillette d'hiver (FHC).
Le constat « pas de bois là où le feu compte » reste limité à la fenêtre de 1,5 km et au stock nul hors forêt (points 4 et 6).

## FB-1b — la forêt la plus proche, jusqu'à 10 km : prédiction (2026-11-22, avant le banc)
Banc : celui de FB-1, plus la distance du camp à la tuile de forêt (tempérée, tropicale, taïga) ou de savane la plus
proche (anneaux de 50 m, une tuile tous les 25 m, jusqu'à 10 km) et le biome du foyer de départ. Second compteur :
`jours.csv` identiques à `out/fb1/`.
**Prédiction** : pour tempéré 7, 2024 et froid 7 (aucune forêt dans 1,5 km), la forêt la plus proche est à **2-8 km**
(médiane d'hiver) ; aucune run sans forêt dans 10 km. Si oui, un trajet de bois au rayon sourcé (5-10 km) est possible
mais coûte 1-4 h aller-retour : le camp « va vers le bois » devient une question de choix du camp, pas d'absence.

### FB-1b — mesuré (`94a7782`, Pi, 2026-11-22, 22 h 11-23 h ; `out/fb1b/`)
Second compteur tenu : `jours.csv` identiques à `out/fb1/`. Biome du foyer de départ : tempéré 42 et 1337 forêt tempérée,
**tempéré 7 et 2024 prairie**, froid 42, 2024 et 1337 taïga, **froid 7 prairie**.
Forêt (ou savane) la plus proche du camp, hiver : tempéré 42 et 1337 : 0 m ; froid 1337 : 0 ; froid 2024 : médiane
800 m (max 4,9 km) ; froid 42 : 2,95 km (max 5,4) ; froid 7 : **7,2 km**, au-delà de 10 km 51 jours sur 180 ;
tempéré 2024 : **au-delà de 10 km 150 jours sur 180** (sinon 6,5-9,5 km) ; tempéré 7 : **aucune forêt dans 10 km, tout
l'hiver**. Prédit « 2-8 km, aucune run sans forêt dans 10 km » : **réfuté** pour tempéré 7 et 2024.
**Lecture** : les trois runs dont les hivers demandent le feu partent en prairie et y restent ; le bois le plus proche
est hors de portée d'un trajet quotidien (sources : 4-10 km par trajet chez des sédentaires). Dans ces pays, le feu
demande un autre combustible (bouses : 15-17 MJ/kg sèches, quantité au sol non sourcée ; arbres des rives : non sourcés)
ou un camp qui se rapproche du bois.

## Décision de l'utilisateur (2026-11-22, soir) : ne pas s'éparpiller
« Accepter pour l'instant que le feu puisse être créé sans trop de difficulté. » Puis : une action **récupérer du bois**,
donnée du sol ou des arbres (bois mort au sol, petites branches cassées), un **stock de bois du clan**, et le feu qui
brûle ce stock. Le temps que ce processus soit créé, **le feu sort un peu de nulle part** ; la bouse ou d'autres
combustibles viendront plus tard.

## FRD-FW — le feu, puis le bois : plan (2026-11-22, soir, avant pré-mortem)
1. **FW-1, le foyer existe (combustible libre)** : un clan qui connaît le feu a un foyer à son camp, allumé de la nuit
   tombée au jour ; aucun coût. Son effet : le flux d'un feu à soi (`campfire_w_m2`, 26 W/m² à 1 m pour qui dort ou se
   tient à portée du foyer). Il agit sur le corps à couches (ombre) et, **tant que le corps n'est pas branché**, sur
   l'ancienne jauge `cold` par la température opérative équivalente (flux absorbé ÷ coefficient d'échange, ~+3 °C pour
   26 W/m²), au même titre que la chaleur des huttes. Mesure : acceptation 1 an, 4 seeds × 2 scènes, contre `main` ;
   heures d'abri l'hiver (FHC), morts de froid, date et effet du feu.
2. **FW-2, le bois est une donnée du monde** : un stock de bois mort par tuile (fourchettes sourcées par biome :
   `../SOURCES.md`, « Bois mort »), les petites branches des arbres vivants en plus (à sourcer), un apport annuel
   (0,15-0,66 t/ha/an) ; observation d'abord (le stock autour des camps, comme FB-1).
3. **FW-3, récupérer du bois** : une tâche (`GatherWood`), un stock de bois du clan ; le foyer brûle ce stock la nuit
   (ṁ selon le flux voulu) ; stock vide, pas de feu. La tâche naît de son motif (le froid ressenti, la valeur du feu),
   comme la cueillette naît de la faim.
4. **Plus tard** : la bouse des troupeaux simulés, les os ; la conduite « rester au feu la nuit » lue sur le corps (FB-2) ;
   la santé par le noyau (FB-3), après une règle de domaine ou la validation de Scholander/Hammel.

## Débat (2026-11-22, soir, pré-mortem de FRD-FW, demandé par l'utilisateur) — réponses
1. *FW-1 sans prédiction ni seuil ; +3 °C pèse moins que forêt (+4), hutte (+6), abri (+8) : un effet nul se lirait « le
   feu ne sert à rien ».* **Retenu** : prédiction chiffrée en fonction pure de `drift` avant le banc.
2. *Pont acceptable, pas un script, mais il teste une dose : c'est rester au feu la nuit à 0,5 m qui sauve (FB-0b), et
   l'ancien cerveau ne le fait pas.* **Retenu** : FW-1 aux deux bouts (8 et 26 W/m², ~+1 et +3 °C), présenté comme une borne.
3. *« À portée du foyer » non défini ; le flux tombe en 1/d².* **Retenu** : la portée est celle où l'on dort au camp :
   46-57 % du sommeil d'hiver à moins de 20 m du foyer (FRD-feu-1) ; portée 10 tuiles, pas les 300 m des huttes.
4. *Pression technique : moins de `cold` ouvre la porte de l'idée mais baisse la pression de froid (huttes, vêtement).*
   **Retenu** : découvertes par pression, heures sous la porte, huttes désirées, dans la même série.
5. *FW-1 donne le feu en prairie, où FW-3 l'enlèvera (FB-1b).* **Retenu** : aucune décision sur FHC ne s'appuie sur FW-1.
6. *FW-2 n'est pas une chose ; le stock par tuile doit survivre à l'éviction des chunks (sinon le bois repousse plein et
   dépend du cache).* **Retenu** : FW-2a = la couche persistante (les deltas d'éviction gardent déjà biomasse et
   fertilité) et son test rouge (épuiser, évincer, relire) ; FW-2b = le stock de bois mort par biome ; les arbres vivants
   une fois sourcés ; pré-mortem dédié avant le code.
7. *Le froid se ressent la nuit, le bois se ramasse le jour : sans anticipation, stock à sec ; une réserve fixée serait
   un plafond posé.* **Retenu** : question ouverte pour FW-3 (relevé en ombre : heure du ramassage contre heure du besoin).
8. *Qui entretient le foyer (savoir individuel, foyer du clan) ; les enfants ?* **Retenu** : porteurs du savoir par clan
   et flux reçu selon l'âge relevés.
- *Axe : FB-2 (rester au feu la nuit) a seul un effet montré.* **Noté** : à proposer à l'utilisateur.

## Décision de l'utilisateur (2026-11-22, soir) : « rester au feu la nuit » d'abord (FB-2)

## FB-2 — rester au feu la nuit : conception et prédictions (2026-11-22, avant pré-mortem)
Variante (`Sim::fire_conduct`, désactivée par défaut : `main` inchangé ; banc sur une branche `fb2`). Une chose :
**une conduite nouvelle lue sur la peau** ; la santé, l'abri, le réveil restent sur l'ancienne jauge.
- **Le corps** : chaque humain porte son corps à couches (l'ombre devient l'état lu par le cerveau ; non secourue).
- **Le foyer** : un clan dont au moins un membre connaît le feu a un foyer **allumé la nuit à son camp**, sans
  combustible (décision de l'utilisateur ; le bois viendra avec FW). Il chauffe qui dort à moins de 10 tuiles (26 W/m²,
  1 m) et qui s'y tient éveillé (104 W/m², 0,5 m), comme les bras « esj » de FB-0b.
- **La sensation** : `chill` ∈ [0, 1], le signal de froid cutané du corps lui-même (JOS-3 : écart moyen des peaux sous
  leurs consignes, pondéré par les récepteurs), divisé par **8 °C** (**choix** ; bouts 5 et 10 °C).
- **La conduite** : une tâche nouvelle **`StayAtFire`** (aller au foyer et s'y tenir, activité de repos), proposée la nuit
  quand le foyer du clan est allumé, score = `chill` (courbe linéaire comme l'abri) ; et, la nuit, le sommeil se prend
  **au foyer** plutôt que sur place quand `chill` > 0 et que le foyer est à moins de 2 h de marche. Boire et manger la nuit
  ne sont pas interdits : ils perdent quand `chill` l'emporte sur la soif et la faim.
**Prédictions** (j135, 1 an, 4 seeds × 2 scènes, Pi ; feu donné ; hiver, adultes) :
- **P1** nuits menant sous 32 °C (corps non secouru) : tempéré 7 et 2024 de ~72-76 % (sans la conduite, même corps) à
  **10-30 %** ; 42 et 1337 sous 5 % ; froid au-dessus de 80 % (il y faudrait le vêtement).
- **P2** heures au foyer éveillé par adulte et par nuit d'hiver : **2 à 6 h** en tempéré.
- **P3** subsistance (FHC) : heures de cueillette et de chasse d'hiver **pas plus de 20 % plus basses** que sans la
  conduite (la nuit au feu prend surtout sur boire, manger et marcher dans le noir).
- **P4** coût du pas : **+20 à +60 %** (un corps à couches par humain et par heure).
- **Seuil** : si P1 tient en tempéré sans que P3 casse, la conduite reste et l'on passe au bois (FW) ; si P1 tient mais
  P3 casse, le feu nocturne vole le temps de subsistance : question à l'utilisateur ; si P1 ne tient pas, la conduite ne
  prend pas (score, sensation) : on lit pourquoi avant de régler quoi que ce soit.

## Débat (2026-11-22, soir, pré-mortem de FB-2) — réponses
1. *La sensation s'éteint au feu : au réveil au foyer (36-37 °C), `chill` ≈ 0 et la sortie pour boire gagne ; le froid
   vient après la décision. Dans « esj », la règle d'arrêt était le lever du soleil, pas la sensation.* **Retenu, point
   décisif** : une conduite qui ne lit que la peau du moment se défait d'elle-même. Il faut un **froid anticipé** :
   question de vision à l'utilisateur (voir plus bas).
2. *P1 compare un corps non secouru à un témoin secouru ; un corps sous 24 °C reste saturé tout l'hiver.* **Retenu** :
   témoin non secouru dans la même série, nuits comptées et heures à `chill` = 1 relevées.
3. *26 W/m² pour tout le clan : un feu sans limite.* **Retenu** : bout 8 W/m² dans la même série.
4. *Deux capteurs : l'abri reste sur l'ancienne jauge et vise la forêt.* **Retenu** : part des nuits en abri contre au feu,
   par biome du camp.
5. *Le diviseur de 8 °C pèse dans le softmax.* **Retenu** : bouts 5 et 10 °C ; un échec à 8 n'autorise pas à essayer 5.
6. *« `chill` > 0 » et « moins de 2 h de marche » sont des portes.* **Retenu** : la part des sommeils au feu selon `chill`
   relevée ; au-dessus de 95 %, la porte décide seule.
7. *Le sommeil : oscillation éveillé au feu / sommeil, déficit de Skeldon.* **Retenu** : heures dormies relevées.
8. *Enfants, nourrissons, sans-clan, porteur unique ; déterminisme ; coût.* **Retenu** : P1 par classe d'âge et statut ;
   deux runs identiques ; coût lu sur la série.
- *Axe : la règle de domaine avant que le cerveau lise la peau.* **Noté** : à poser à l'utilisateur avec le point 1.

## Décision de l'utilisateur (2026-11-22, soir) : l'anticipation vient de l'expérience
Le cerveau garde le froid ressenti dans les deux heures qui suivent son dernier départ du foyer (`exit_chill`, moyenne
glissante de moitié) ; rester au feu et dormir au foyer valent max(froid ressenti, froid retenu).

## FB-2 — banc (`fb2` `9af32ca`, Pi, lancé le 2026-11-22 à 23 h 37 ; `out/fb2/`)
Par seed et scène (j135, 1 an, feu donné, corps non secouru `0:0n` = le corps lu par le cerveau) : **26:0** (foyer à
26 W/m², sans la conduite : le témoin), **26:8** (la conduite, saturation 8 °C), **8:8** (feu partagé) ; tempéré 7 et
2024 aussi **26:5** et **26:10** (bouts de la saturation ; un échec à 8 n'autorise pas à retenter 5). Contrôle : tempéré 42
sans variante, `jours.csv` à comparer à `out/fb1b/tempere_42.jours.csv` (la branche ne change rien sans variante).
Prédictions : celles de la conception (P1-P4), contre le témoin 26:0 du même corps non secouru ; plus : sommeils au
foyer selon `chill` (porte si > 95 %), heures à sensation saturée, heures dormies, P1 par âge.
**Contrôle tenu** : sans variante, la branche `fb2` redonne `jours.csv` de tempéré 42 identique au bit près à `out/fb1b/`.
**Série arrêtée et relancée** (2026-11-23, 0 h 07, `42b4344`) : dans la première, le corps lu par le cerveau se **figeait**
sous 24 °C (règle de l'ombre d'observation) et sa sensation restait saturée tout l'hiver (tempéré 7, 26:8 : 100 % des
heures-adultes du trimestre 0) ; c'était le « corps mort qui dirige un vivant ». Correction : `freeze_dead` (faux pour ce
corps, bras « v ») : sa physique continue et le feu peut le réchauffer. Les sorties de la première série sont jetées.

### FB-2 — mesuré (`fb2` `42b4344`, Pi, 2026-11-23, 0 h 07-2 h 45 ; `out/fb2/`, `scripts/fb2.py`)
Hiver, adultes ; corps lu par le cerveau (non secouru, ne se fige pas). Variantes « flux:saturation » ; 26:0 = foyer sans
la conduite (témoin).

| tempéré 42 / 7 / 1337 / 2024 | 26:0 | 26:8 | 8:8 |
|---|---|---|---|
| nuits sous 32 °C (%) | 13,6 / 66,3 / 16,5 / 70,9 | 0,7 / 54,5 / 0,1 / 53,7 | 1,5 / 67,9 / 4,2 / 63,5 |
| sensation saturée (% des heures-adultes) | — | 21 / 67 / 20 / 67 | 33 / 81 / 36 / 78 |
| tâche « au feu » (h par adulte et par jour) | 0 | 9,5 / 7,4 / 9,0 / 7,2 | 9,7 / 7,3 / 8,0 / 7,0 |
| subsistance (h par membre et par jour) | 4,6 / 4,0 / 3,8 / 4,3 | 2,1 / 1,8 / 2,4 / 1,7 | 2,2 / 1,6 / 2,4 / 1,6 |
| sommeil (h par membre et par jour) | 8,0 / 8,2 / 8,0 / 8,2 | 6,2 / 6,3 / 6,2 / 6,4 | 6,2 / 6,3 / 6,3 / 6,4 |

Saturation 5 et 10 °C (7 / 2024) : nuits sous 32 °C 55,9 / 55,0 et 53,5 / 45,2 % ; mêmes heures au feu (6,6-9,0 h).
Froid : nuits sous 32 °C 96-100 % partout ; sensation saturée 98-100 % ; tâche au feu 7,6-10,5 h ; subsistance de 3,1-4,7 à
1,4-2,0 h ; morts de soif 9 (froid 1337, 26:8), morts violentes en hausse (2-8 contre 0-1).
- **P1** : 42 et 1337 sous 1 % (prédit < 5 % : **tenue**) ; 7 et 2024 de 66-71 % à **54 %** (prédit 10-30 % : **réfutée**,
  aux trois saturations) ; froid > 96 % (**tenue**).
- **P2** : 7-10 h par adulte et par jour en tâche au feu (prédit 2-6 h : **réfutée, bien plus**).
- **P3** : subsistance **−40 à −60 %** (prédit au plus −20 % : **réfutée**) ; sommeil −1,8 h.
- **Pourquoi** (lecture, pas de réglage) : (1) la sensation est **saturée** 67-100 % des heures d'hiver dans les runs
  froides : le corps lu, non secouru, reste loin sous 32 °C pendant que la santé (l'ancienne jauge) le dit vivant ; le
  cerveau lit un corps qui n'est pas physiologique (le « corps mort qui dirige un vivant », sous une autre forme) ; (2)
  « rester au feu » (1,2 × froid) bat le sommeil (≤ 1) : on veille au feu au lieu d'y dormir, et l'on y passe le temps de
  la cueillette.
- **Seuil écrit avant** : P1 ne tient pas pour 7 et 2024 et P3 casse : la conduite ne prend pas comme prévu, et sa cause
  est en amont : **le cerveau ne peut lire la peau d'un corps que la santé ne suit pas**. Le corps et la santé doivent être
  cohérents (FB-3, ou une règle de domaine) avant que la conduite lise la peau ; c'était l'axe du pré-mortem.

## Débat (2026-11-23, contre-lecture de FB-2) — réponses
1. *42 et 1337 ont un corps cohérent avec la santé (0,1-0,7 % des nuits sous 32 °C) et sur-allouent autant (9-9,5 h au
   feu, subsistance −50 %, sommeil 6,2 h).* **Retenu, décisif** : la lecture « le cerveau ne peut lire la peau d'un corps
   que la santé ne suit pas » est **retirée** comme cause de P2-P3.
2. *Rester au feu (1,2 × pull) bat toujours le sommeil au foyer (≤ 1 × pull) : structurel.* **Retenu** : c'est un défaut
   de ma conception du score (pente copiée de l'abri), à trancher par une question de vision (veiller ou dormir au feu).
3. *`exit_chill` est un cliquet : appris au départ de l'aube (pic ~1), il garde pull ≈ 1 toute la nuit, même au chaud ;
   d'où les mêmes heures au feu aux saturations 5, 8, 10.* **Retenu** : une mémoire qui oublie.
4. *La saturation du signal cutané peut être physiologique (peau froide, noyau normal) ; non relevée dans le témoin.*
   **Retenu** : croisement saturation × noyau à relever.
5-7. *P1 de 7 et 2024 hors du feu ? Engagements du pré-mortem non rendus ; d'où vient la subsistance perdue ?* **Retenu** :
   trace heure par heure d'adultes (`chill`, `exit_chill`, scores en tête, tâche, noyau, distance au foyer) avant toute
   correction ; prédiction : `exit_chill` > 0,8 sur plus de 80 % des heures au feu, et `StayAtFire` en tête de plus de
   90 % des délibérations nocturnes, aussi à 42 et 1337.
8. *La conclusion repose sur 2 seeds.* **Retenu.**

## Gel (2026-11-23, décision de l'utilisateur : les chantiers sont gelés pour le cadrage, `docs/CADRAGE.md` de la branche `web`)
État au gel : FB-2 sur la branche **`fb2`** (non fusionnée ; la tâche `StayAtFire` touche un type lu par le client).
Question ouverte à la reprise : la conduite visée (dormir au feu comme forme normale, veille au feu sans priorité sur le
sommeil, mémoire du froid qui oublie), précédée d'une trace heure par heure (`chill`, `exit_chill`, scores en tête,
tâche, noyau, distance au foyer). En attente aussi : Scholander 1958, Hammel 1959, Wyndham 1958 ; le bois (FW).
