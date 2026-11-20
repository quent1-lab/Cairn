# SOM — le sommeil suit le jour

Ouvert le 2026-11-19, nuit (décision de nuit, l'utilisateur ayant laissé la main ; à relire). Né de FRD : les passages
sous 32 °C de la rectale ont lieu à la marche avant l'aube, parce que les humains du modèle sont éveillés et actifs en
pleine nuit d'hiver (FRD.md, « L'emploi du temps d'hiver », « Les causes des réveils », « SOM-0 — mesuré »).
**Porte B** : le phénomène est réel et sourcé (Yetish 2015 : endormissement 2,5-4,4 h après le coucher du soleil,
réveil ~1 h avant le lever, longs réveils rares, siestes rares ; `../SOURCES.md`, « Horaire du sommeil ») ; son absence
se lit dans le code (la fatigue seule règle le sommeil) et se mesure (à 3 h l'hiver, 35-40 % dorment ; 21-25 % marchent).

## SOM-0 — un dormeur ne délibère pas (fait, branche `som`, `7401356`)
Voir FRD.md. Le sommeil ne s'interrompt plus (réveils sans cause 76-84 % → 0 %, sommeil 3-4 h → 6-7 h) ; mais il glisse
vers 18-02 h, et la scène froide 42 s'effondre (60 → 29). Pas sur `main` seul.

## SOM-a — un rythme circadien entraîné par la lumière : proposition (avant pré-mortem)
**Mécanisme** (modèle à deux processus, Borbély ; Daan, Beersma & Borbély 1984) :
- **S** = la fatigue existante (inchangée : +1/16 par heure éveillée × endurance, −1/8 par heure de sommeil). Un
  changement, une chose : la forme exponentielle de Borbély (τ 18,2 h et 4,2 h) n'est pas reprise ici.
- **C** = une oscillation de 24 h, **entraînée par la lumière du lieu** : son creux (pression d'éveil minimale) est
  calé sur le milieu de la nuit locale (le soleil, `Climate::sun_elevation_deg`), si bien que la nuit longue de l'hiver
  allonge la fenêtre de sommeil. Amplitude a = 0,10 (Daan 1984), forme sinusoïdale. **Choix à sourcer** : le décalage
  de phase entre le milieu de la nuit et le creux de C (Wright et al. 2013, camping à la lumière naturelle : début de la
  mélatonine vers le coucher du soleil, fin vers le réveil).
- **Seuils** : on s'endort quand S dépasse H⁺ − a·C, on s'éveille quand S passe sous H⁻ − a·C (H⁻ = 0,17, H⁺ entre
  0,35 et 0,85 selon Daan 1984 : les deux bouts). Ce qui remplace : dans le cerveau, le facteur `night_factor` posé
  (0,55 → 1,15) ; dans l'exécution, la fin du sommeil à `fatigue ≤ 0,02`.
- Ce qui ne change pas : les urgences qui réveillent (soif, froid) ; le choix du lieu de sommeil (sur place ou au camp).

**Prédictions** (à écrire chiffrées après le pré-mortem) : la part endormie à 3 h l'hiver, l'heure médiane
d'endormissement par rapport au coucher du soleil (validation : 2,5-4,4 h, pas réglage), la durée l'hiver contre l'été
(validation : +53 à +56 min), et les voisins (`acceptation`, `nourriture`).

## Débat (2026-11-19, nuit, pré-mortem de SOM-a) — réponses
1. *L'effondrement de froid 42 n'est pas prouvé dû à la phase : une cellule sur huit, violence et maladie, soif qui ne
   réveille plus qu'à 0,95 (4 morts de soif nouvelles).* **Retenu, fait d'abord** : 42 rejouée à d'autres jours de départ
   sur `main` et `som` ; soif au réveil à mesurer.
2. *Il n'y a pas de phase qui s'installe : la période libre dépend de l'endurance ; `night_factor` entraîne déjà, au
   crépuscule ; le défaut est un sommeil plus court que la nuit d'hiver et commencé au crépuscule.* **Retenu** : heure
   d'endormissement par rapport au coucher du soleil, par endurance, à mesurer.
3. *Plus petit : ne toucher que la fin du sommeil (SOM-a1), l'endormissement ensuite (SOM-a2).* **Retenu.**
4. *Les seuils de Borbély n'ont de sens que pour son S exponentiel ; avec la fatigue linéaire, un humain peu endurant
   dormirait l'après-midi.* **Retenu** : fonction pure à un agent avant tout banc ; si nécessaire, la forme exponentielle
   d'abord, en un changement séparé.
5. *Caler C sur le milieu de la nuit est un horaire écrit ; nuits polaires indéfinies.* **Retenu** : un oscillateur à
   période propre (~24,2 h) entraîné par la lumière reçue (courbe de réponse de phase), à sourcer.
6. *Yetish ne vaut que pour 2-20° de latitude.* **Retenu** : afficher la latitude des scènes ; valider la seule scène
   tempérée par Yetish ; chercher le sommeil sans électricité aux hautes latitudes.
**Décision de nuit** : l'ordre du contradicteur (tirages et soif, fonction pure, SOM-a1, SOM-a2).

## Tirages de froid 42 (Pi, 2026-11-19, 3 h 26-4 h ; `out/som0t/`)
`acceptation` 1 an, seed 42, départs j120 et j150 : `main` froid 60 → 61 et 60 → 63 ; **`som` 60 → 38 et 60 → 31**
(faim 15 et 8, soif 5 et 1, froid 6 et 0, violence 1 et 22 morts ; `main` : faim 3 et 4, violence 5 et 0). **Ce n'est
pas un tirage** : sous SOM-0, froid 42 perd la moitié de sa population à chaque départ ; la faim domine, la violence
varie. Tempéré 42 : 54 et 51 contre 51 et 51.

## SOM-a, étape 2 — l'horloge et la pression en fonction pure : conception et prédictions (écrites avant le code)
Décision de nuit, après le pré-mortem (points 4 et 5) : `crates/sim/src/circadian.rs`, rien de branché.
- **S** de Borbély, exponentielle (Daan 1984, via Skeldon 2014) : à l'éveil S → 1 avec τ 18,2 h, en sommeil S → 0 avec
  τ 4,2 h. Remplacera la fatigue linéaire **dans une étape séparée** ; ici, seule la fonction pure l'utilise.
- **Horloge réduite à sa phase** ψ (heures depuis le minimum de température centrale) : période propre **24,18 h**
  (Czeisler 1999) ; la lumière **reçue les yeux ouverts** la décale selon une courbe de réponse sinusoïdale à pivot sur
  le minimum (Khalsa 2003 : avant → retard, après → avance), d'amplitude tirée de Khalsa (5,02 h crête à creux pour
  6,7 h à ~10 000 lx, soit 0,43 h par heure de pleine lumière au sommet de la courbe). **Choix de forme** : sinus ; la
  lumière du jour (`daylight`, 0 à 1) prise comme pleine lumière vive. Aucune phase n'est posée : elle sort de
  l'équilibre entre la dérive (24,18 h) et la lumière.
- **Seuils** (Daan 1984) : endormissement quand S ≥ H0⁺ + a·C(ψ), réveil quand S ≤ H0⁻ + a·C(ψ) ; H0⁻ = 0,17,
  H0⁺ ∈ {0,35 ; 0,60 ; 0,85} (les bouts), a = 0,10 ; C = −cos(2πψ/24) (le plus bas au minimum de température).
**Prédictions** (un humain, 60 jours, on lit les 10 derniers), aux latitudes 20°, 45°, 60°, solstices d'hiver et d'été :
- P1. **Entraînement** : à toutes ces latitudes et saisons, l'heure d'endormissement varie de moins de 1 h d'un jour à
  l'autre en fin de série (pas de dérive libre).
- P2. À 20° (le régime de Yetish), H0⁺ = 0,60 : endormissement **2 à 5 h** après le coucher du soleil ; réveil entre
  **2 h avant et 1,5 h après** le lever ; sommeil de **6 à 9 h**. Validation, pas réglage : si hors fourchette, on lit
  la forme, on ne touche pas aux constantes.
- P3. L'hiver allonge le sommeil par rapport à l'été, à 45° comme à 20° (sens seulement ; Yetish +53 à +56 min à basse
  latitude).
- P4. À 70°, l'hiver (nuit polaire) : l'horloge dérive (période ~24,2 h, pas de lumière) ; c'est attendu, pas un défaut.

## SOM-a, étape 2 — mesuré (`circadian::tests::horaires` et `minimum`, fonction pure, 2026-11-19 vers 4 h 30)
Un humain, 70 jours, les 10 derniers ; heures entières.
- **P1 tenue** sauf l'été à 70° (soleil de minuit, attendu) : l'endormissement varie de 0 à 2 h en fin de série.
- **P2 réfutée en partie** (20°, H0⁺ 0,60) : endormissement **+2 h** après le coucher du soleil l'hiver, **+0 h** l'été
  (prédit 2 à 5) ; réveil **4 h avant le lever** l'hiver, 2 h l'été (prédit −2 à +1,5) ; sommeil 8,0-8,5 h (tenu).
  H0⁺ 0,35 : réveil l'après-midi, sommeil 10-10,5 h ; H0⁺ 0,85 : sommeil 5 h. Le bout haut et le bout bas encadrent
  mal : la durée suit surtout S, l'horloge (amplitude 0,10) décale peu.
- **P3 réfutée** : à H0⁺ 0,60, l'hiver ne rallonge presque pas le sommeil (8,5 contre 8,0-8,5 h).
- **Cause lue** (`minimum`) : l'horloge place le **minimum de température vers 0-1 h** (3 h l'été à 60°). Avec une courbe
  de réponse **sinusoïdale**, toute la lumière du jour agit, le midi tombe au pivot avance/retard et le minimum se cale
  vers minuit ; le réel le place vers la fin de la nuit (Wright 2013 : milieu de la mélatonine au milieu de la nuit
  solaire, fin juste après le lever). La forme de la courbe de réponse est un **choix non sourcé**, et c'est lui qui
  décide : la courbe réelle a une longue zone morte au milieu du jour (Khalsa 2003, forme non lue).
**Suite** : la forme réelle de la courbe de réponse (Khalsa 2003, figure ; ou les constantes de Kronauer-Forger, que la
session n'a pas pu lire) avant toute autre étape. Rien n'est branché ; `main` est intact ; la branche `som` porte SOM-0.

## SOM-a, étape 2b — l'horloge de Kronauer-Forger : prédictions (2026-11-19, matin, écrites avant le code)
L'utilisateur n'a pas les articles ; source trouvée : le code ouvert du laboratoire de Forger (`../SOURCES.md`). L'horloge
réduite à sa phase (courbe sinusoïdale, choix) est remplacée par l'oscillateur de Forger 1999, constantes publiées ; la
pression S et les seuils de Daan restent ceux de l'étape 2 ; **C = x** (la variable de température de l'oscillateur, ±1).
**Lumière en lux** (le modèle en a besoin ; le monde n'a que `daylight` 0-1) : **choix** borné par la physique — le jour,
l'éclairement horizontal par ciel clair tiré du direct de `thermal` (1353·0,7^(AM^0,678) W/m², + 20 % de diffus) × 110 lm/W
(efficacité lumineuse du soleil, ordre de grandeur) ; le crépuscule, de ~400 lux au coucher à ~3 lux à −6°, en exponentielle ;
la nuit 0 (les feux, < 5 lux selon Yetish, viendront avec le feu). Les yeux fermés ne reçoivent rien.
**Prédictions** (mêmes lectures que l'étape 2) :
- P5. Le minimum de température tombe **dans la seconde moitié de la nuit** (entre le milieu de la nuit solaire et le lever)
  à 20° et 45°, été comme hiver ; le début de la mélatonine (minimum − 7 h) à **±2 h du coucher du soleil** (Wright 2013).
- P2 (reprise). À 20°, H0⁺ 0,60 : réveil entre 2 h avant et 1,5 h après le lever ; endormissement 2 à 5 h après le coucher.
- P3 (reprise). L'hiver allonge le sommeil d'au moins 30 min à 20° et 45°.
**Mesuré** (`circadian::tests::horaires_forger`, fonction pure) : l'horloge de Forger place le **minimum de température
vers 22 h-0 h** et le **début de la mélatonine au coucher du soleil l'hiver** (−1 à +1 h, à 20°, 45° et 60°), **2 à 4 h
avant** l'été. **P5 réfutée** pour le minimum (milieu de la nuit, pas la seconde moitié), **tenue l'hiver** pour la
mélatonine (Wright : début près du coucher). **P2 réfutée** : à H0⁺ 0,60, endormissement +1 à +2 h après le coucher
(prédit 2 à 5), réveil **4 à 7 h avant le lever** l'hiver (prédit −2 à +1,5), sommeil 8,9-9,0 h ; les bouts 0,35 et 0,85
sont pires (réveil l'après-midi, ou 5 h de sommeil). **P3 réfutée** : l'hiver ne rallonge pas le sommeil (9,0 h partout).
**Lecture** : l'horloge n'est plus en cause, c'est le **couplage du sommeil** qui l'est. La pression S de Daan atteint le
seuil d'endormissement au crépuscule ; l'humain, endormi, ne reçoit plus la lumière du soir qui retarderait son horloge ;
et la descente rapide de S (τ 4,2 h) fixe le réveil ~9 h plus tard, quelle que soit la nuit. Dans le réel, on reste éveillé
~3 h après le coucher du soleil (Yetish), près du feu, à moins de 5 lux. Deux pistes, chacune un choix à sourcer : (a) la
correspondance entre la phase de l'oscillateur et le C de Daan (ici C = x, sans décalage ; Daan ajuste C sur l'horaire
d'un sujet entraîné, pas sur l'oscillateur) ; (b) l'éveil du soir, que porte la vie au camp et le feu, absents du modèle.

## SOM-a, étape 2c — le modèle couplé de Skeldon 2023 : prédictions (2026-11-19, matin, écrites avant le code)
Décision de l'utilisateur : sourcer le couplage horloge-sommeil (piste 1). Source : Skeldon et al. 2023, code ouvert
(`../SOURCES.md`). Le modèle est pris **tel quel**, constantes comprises (horloge, pression, seuils et drive circadien
ajustés ensemble sur des données réelles) ; il remplace le couple « Forger 1999 + seuils de Daan » de l'étape 2b. Seul
choix gardé : l'éclairement extérieur de l'étape 2b (pas de lumière la nuit, ni feu ni lune).
- P2c. À 20°, l'hiver : endormissement **2 à 5 h** après le coucher du soleil ; réveil entre **2 h avant et 1,5 h après**
  le lever ; sommeil **6 à 9 h** (Yetish, même régime de latitude).
- P3c. L'hiver allonge le sommeil d'au moins 30 min à 20° et 45° (Yetish : +53 à +56 min).
- P5c. Début de la mélatonine à ±2 h du coucher du soleil, été comme hiver (Wright).
- Ce qui réfuterait : réveil plus de 3 h avant le lever l'hiver à 20°, comme aux étapes 2 et 2b.
**Mesuré** (`circadian::tests::horaires_skeldon`, fonction pure, heures entières) :

| latitude, saison | soleil | endormi (après le coucher) | réveil (par rapport au lever) | sommeil | mélatonine / coucher |
|---|---|---|---|---|---|
| 0°, hiver = été | 18-6 h | 21 h (+3) | 4 h (−2) | 7,0 h | −1 |
| 20° hiver | 17-7 h | 20 h (+3) | 4 h (−3) | 8,0 h | −1 |
| 20° été | 19-5 h | 21 h (+2) | 4 h (−1) | 7,0 h | −2 |
| 45° hiver | 16-8 h | 20 h (+4) | 3 h (−5) | 7,0 h | 0 |
| 45° été | 20-4 h | 22 h (+2) | 5 h (+1) | 7,0 h | −2 |
| 60° hiver | 15-9 h | 20 h (+5) | 3 h (−6) | 7,0 h | +1 |
| 60° été | 21-3 h | 23 h (+2) | 7 h (+4) | 7,4 h | −2 |

- **P2c** : endormissement **tenu** (+3 h à 20° l'hiver ; Yetish +3,3) ; réveil **réfuté de 1 h** (−3 h, prédit au plus −2) ;
  sommeil **tenu** (8,0 h). À l'équateur, +3 et −2 h, 7 h : le régime de Yetish (+3,3 ; ~−1 ; 5,7-7,1 h).
- **P3c** : **tenue à 20°** (+1,0 h l'hiver ; Yetish +53 à +56 min), **réfutée à 45°** (7,0 h été comme hiver).
- **P5c tenue** : début de la mélatonine de −2 à +1 h du coucher du soleil partout (Wright).
- Ce que les hautes latitudes montrent : l'hiver, réveil 5-6 h avant le lever (nuit de 15-16 h, sommeil de 7 h) ; aucune
  donnée sans électricité pour juger (`../SOURCES.md`, non trouvé). Sans lumière le soir (ni feu ni lune dans le modèle),
  l'horloge reste avancée ; le feu la retarderait.
**Décision de nuit (matin)** : le modèle de Skeldon est retenu pour le sommeil ; l'étape suivante est son branchement dans
la simulation, après pré-mortem.

## Débat (2026-11-19, matin, pré-mortem du branchement de Skeldon) — réponses
1. *Skeldon prédit la vigilance, pas l'activité ; son réveil à 3 h aux hautes latitudes ferait marcher la scène froide
   avant l'aube ; la latitude des scènes n'est toujours pas affichée.* **Retenu** : latitude affichée ; à sourcer, la part
   de l'éveil nocturne passée couchée.
2. *L'état « endormi » serait dédoublé (Skeldon bascule seul, l'activité fait foi ailleurs).* **Retenu** : au branchement,
   `asleep` devient une entrée (l'activité), Skeldon ne donne que H et les seuils ; test des deux compteurs.
3. *Le seuil haut n'est pas une impossibilité physique : on peut rester éveillé (chasse, danger, allaitement).* **Retenu** :
   la distance de H au seuil remplacera la fatigue dans les scores ; seule une porte loin au-delà (endormissement
   involontaire), à sourcer.
4. *SOM-0 et Skeldon sont deux changements ; la faim de SOM-0 n'est pas expliquée.* **Retenu, ordre** : (a) Skeldon **en
   ombre** sur `main` ; (b) expliquer la faim de SOM-0 (heures de fourrage de jour) ; (c) brancher ensuite.
5. *La fatigue mêle somnolence et épuisement (endurance) ; une correspondance H → fatigue serait inventée.* **Retenu** :
   chaque lecteur de `fatigue` sera classé (somnolence ou épuisement), un changement par lecteur.
6. *Soif en dormant, enfants, malades, état initial identique pour tous.* **Retenu** : perte d'eau en dormant à sourcer ;
   enfants exclus faute de source ; lectures après le calage de l'horloge.

## Skeldon en ombre dans le monde (`main` `5a… froid`, Pi, 2026-11-19, 8 h 57-9 h 20 ; `out/somk/`)
Latitudes des foyers : **tempéré 42,8-47,2°**, **froid 50,4-61,7°**. Adultes, 4 seeds, après 30 jours de calage ; part qui dort
selon l'heure, Skeldon (vigilance prédite, sous la lumière de sa position) contre l'activité de la simulation :
- **Hiver, tempéré** : Skeldon 96-100 % de 20 h à 2 h, 70 % à 3 h, **0 % de 4 h à 19 h** ; simulation 38-62 % le soir, 40-45 % la
  nuit, 9-16 % le jour. **Hiver, froid** : Skeldon 97-100 % de 20 h à 2 h, 46 % à 3 h, 0 % ensuite.
- **Été** : Skeldon de 21-22 h à 4-5 h (tempéré), 21 h à 6 h en déclin (froid).
**Lecture** : Skeldon donne un sommeil consolidé de ~7 h, calé sur le crépuscule, **mais le même l'hiver que l'été** : réveil à
3-4 h quand le soleil se lève vers 8 h. Or dans les nuits longues, le réel dort plus longtemps : sous 14 h d'obscurité,
**10,6 h de sommeil** contre 7,6 h en nuit de 8 h, en deux épisodes séparés de 1 à 3 h d'éveil calme au lit (Wehr 1992-1993,
de seconde main) ; chez les Hadza (nuits de ~12 h), 2,4 h d'éveil à l'intérieur d'une période de sommeil de 22 h à 7 h
(Samson 2017). Le modèle de Skeldon a été ajusté sur des sujets à lumière électrique (nuits courtes) : **il ne dit rien de
l'allongement du sommeil dans les nuits longues**, ni de l'éveil passé couché. C'est précisément le régime de l'hiver de
Cairn (nuits de 15-16 h). Brancher Skeldon tel quel ferait encore marcher la scène froide de 3 h à 8 h.

## Étape 1 du plan « nuits longues » (décision de l'utilisateur, 2026-11-19 : le modèle doit être bon, rien de scripté)
Plan écrit dans la réponse à l'utilisateur et ici : (1) sourcer Wehr et un modèle de la durée de la nuit biologique ; valider
en fonction pure qu'un sommeil plus long, en deux épisodes, apparaît dans les nuits de 14-16 h ; (2) brancher assez de
thermique pour que se lever dans le froid coûte ; (3) remplacer la fatigue par le corps (horloge et pression), les options de
nuit chiffrées par leurs coûts, sur une branche, mesuré avant fusion ; (4) le feu comme lumière et chaleur.
**Lecture d'abord, prédiction** (`circadian::tests::deux_populations`, avant le code) : le modèle de Hannay 2019 en lumière
naturelle à 45° ; l'écart de phase entre les populations ventrale et dorsale (en heures) est **plus grand l'hiver que l'été
d'au moins 0,5 h**. Réfuté sinon : le modèle ne porte pas l'effet de la photopériode, et il faut une autre source.
**Mesuré** (`circadian::tests::deux_populations`, 90 jours de lumière naturelle) : écart ventral − dorsal −0,44 / −0,67 h
(20° hiver / été), −0,29 / −0,87 (45°), −0,11 / −1,08 (60°). **Prédiction réfutée** : l'écart est plus grand **l'été**, pas
l'hiver ; l'article ne modélise ni la mélatonine ni le sommeil (`../SOURCES.md`). Aucun modèle publié trouvé ne reproduit
l'allongement du sommeil de Wehr (10,6 h pour 14 h d'obscurité contre 7,6 h pour 8 h).
**Lecture des données de Wehr** : l'obscurité y est imposée, au lit ; le sommeil mesuré (76 % des 14 h) se loge dans un temps
**couché**, en deux épisodes séparés d'éveil calme. Pour le froid, ce qui compte est la posture (couché, abrité) bien plus
que l'étiquette « dort » ou « éveillé calme ». Le levier est donc ce que l'humain éveillé fait dans le noir (étape 3 du plan :
options de nuit chiffrées par leurs coûts), Skeldon donnant la vigilance là où il est validé.

## Décision de l'utilisateur (2026-11-19) — la voie retenue
**Skeldon 2023** pour l'horloge et la vigilance (validé : Yetish, Wright) ; les **nuits longues émergent des conduites** :
l'éveillé dans le noir choisit entre se lever et rester couché selon leurs coûts réels (rien à voir, chaleur perdue dans le
froid, énergie, risque), sans horaire écrit. L'allongement de l'horloge elle-même (mélatonine de Wehr) n'est **pas
modélisé**, faute de modèle publié : à écrire comme limite. Ordre :
1. **Brancher la thermique** (modèle à couches de FRD) assez pour que se lever dans le froid ait un coût lu par le cerveau
   (sensation ou perte de chaleur), en ombre d'abord.
2. **Le corps du sommeil** : l'état de Skeldon remplace la fatigue (`asleep` en entrée = l'activité ; la distance de H au seuil
   remplace la fatigue dans les scores ; chaque lecteur de `fatigue` classé somnolence ou épuisement, un changement par
   lecteur) ; SOM-0 avec lui, sur une branche.
3. **Les options de nuit chiffrées par leurs coûts** ; validation en fonction pure contre Wehr (couché dans le noir 14 h :
   deux épisodes, ~75 % de sommeil) sans régler une constante.
4. Mesure avant fusion : emploi du temps (`froid` avec `FROID_SANS_OMBRE`, Skeldon en ombre), `acceptation` 1 an 4 seeds ×
   2 scènes, faim de SOM-0 expliquée (heures de fourrage de jour).

## SOM-1 — la thermique en ombre dans la simulation : conception et prédictions (2026-11-19, écrites avant le code)
Étape 1 de la voie retenue. **Observation seule** : rien ne lit l'ombre ; la simulation doit rester identique au bit près.
- **L'ombre** : un réglage de `Sim` (désactivé par défaut, activé par les bancs) donne à chaque humain un corps à couches
  (`Layers`, créé à l'équilibre neutre de son corps), avancé d'une heure dans la physiologie (`sim.rs`, à côté de `drift`)
  sur ce qu'il vit : air, activité, marche, posture (couché s'il dort), ciel, sol, soleil, abri (hutte ou `Sheltering`).
  Exposition **identique à celle des ombres à couches** (`out/frdl/`, froid.rs à `9c6ffdb`) : air calme, forêt à ciel
  ouvert, milieu **doux** (nébulosité 0,51, 1 sous la pluie ; sol sec), frisson gardé en dormant, plafond du frisson
  aux deux bouts **{0,8 ; 1,5}** (réglage du banc).
- **Le coût lisible** : chaque heure de nuit (soleil sous l'horizon), pour chaque humain, le corps est copié et avancé
  d'une heure selon deux options : **rester couché** (repos couché, métabolisme du sommeil ×1,0, sol déjà chauffé s'il
  est couché, à l'abri s'il y est) et **se lever et marcher** (4 km/h, debout, hors abri). Pour chacune : variation du
  contenu de chaleur du corps (kJ, Σ capacité × ΔT), rectale minimale de l'heure (pas de 10 min, pour voir la chute à la
  marche), production (kJ). Rien n'est encore lu par le cerveau ; c'est la grandeur qu'il lira à l'étape 3.
- **Choix non sourcés** (repris de FRD) : air calme, milieu doux, forêt à ciel ouvert, l'éveillé couché brûle comme le
  dormeur, horizon d'une heure, la marche comme option « se lever » (bout haut : manger, boire, cueillir sont entre deux).
  La sensation n'est pas calculée : JOS-3 n'en donne pas, et sa source (ASHRAE, selon la peau) manque.

**Prédictions** (régime : `main` + ombre, ANO × 0, j135, 1 an, 4 seeds × 2 scènes, Pi ; adultes ; nuits d'hiver = soleil
sous l'horizon, trimestres 0 et 3 ; nuits d'été = trimestres 1 et 2)
- **P0 — observation seule** (test, deux compteurs) : 30 jours d'une scène avec et sans ombre : même empreinte
  (`fingerprint`), mêmes morts, mêmes naissances. Réfuté : l'ombre touche à l'état simulé ; on corrige avant tout.
- **P1 — concordance avec le témoin** : au plafond 1,5, l'ombre de la simulation redonne `out/frdl/` « 1,5 doux » : 100 %
  passés sous 32 °C, air médian au passage +3,6 / +4,2 / +4,8 / +3,4 (froid 42 / 7 / 1337 / 2024), +5,7 / +4,9 / +5,6 /
  +5,8 (tempéré), à 0,1 °C près (même simulation, `main` n'a changé que des fonctions pures depuis `9c6ffdb`). Et, dans la
  même run, la rectale de chaque humain est égale à celle d'un corps tenu à part par le banc (calcul indépendant).
- **P2 — en fonction pure d'abord** (`layers::tests`, corps de 70 kg, plafond 1,5, couché depuis 4 h) : se lever et marcher
  fait **perdre plus de chaleur** que rester couché : estimation à la main, couché à 0 °C ~ −75 W net (convection
  ~3 W/m²K, sol, ciel ; production BMR + frisson), marche ~ −200 W (convection ~9 W/m²K ; 3 BMR) : écart de **200 à
  700 kJ/h** à 0 °C, qui **croît quand l'air baisse** (+5 → −15 °C) et **tombe sous 100 kJ/h à +15 °C** ; rectale :
  se lever la fait descendre de 0,2 à 1 °C de plus que rester couché quand elle part de 34-35 °C (chute à la marche,
  Giesbrecht), de moins de 0,2 °C quand elle part de 37 °C.
- **P3 — dans le monde** (ombre, deux plafonds) : écart de chaleur (se lever − rester couché) médian sur les heures-adultes
  de nuit : hiver **200 à 700 kJ/h** (froid au-dessus de tempéré), été **moins de 150 kJ/h** ; plus grand au plafond 0,8
  qu'à 1,5 (couché, le frisson plafonné compense moins). À côté, le surcoût alimentaire de la marche (2 × BMR sur 1 h,
  ~250-300 kJ pour 70 kg) : même ordre de grandeur, dans toutes les saisons.
- **Seuil de décision** (écrit avant) : si l'écart de chaleur dépasse 100 kJ/h sur au moins 75 % des heures-adultes de nuit
  d'hiver, dans les deux scènes et aux deux plafonds, **et** si l'écart d'été est au plus la moitié de celui d'hiver, le
  froid donne à rester couché une valeur qui dépend de la nuit : on passe à l'étape 2 (le corps du sommeil). Sinon (écart
  faible, ou pareil été comme hiver), le froid seul ne fait pas les nuits longues d'un humain nu : question de vision à
  l'utilisateur (autres coûts : rien à voir, risque ; ou les techniques d'abord).
- **Ce qui réfuterait l'estimation de P2** : la marche perd moins que le repos couché (la production de la marche couvre la
  convection) ; alors le coût de se lever dans le froid n'est pas thermique dans ce modèle, et P3 suit le même sort.

## Débat (2026-11-19, pré-mortem de SOM-1) — réponses
1. *Les ombres passent toutes sous 32 °C en une soirée : les coûts d'hiver seraient lus sur des corps hypothermes, et
   l'écart été/hiver confondrait l'air et l'état de départ.* **Retenu** : l'ombre est **secourue** (choix, écrit avant) :
   à chaque coucher du soleil, son corps repart de l'équilibre neutre ; chaque heure est classée par rectale de départ
   (≥ 36,5 ; 35-36,5 ; < 35) et le seuil ne se juge que sur la première classe. L'ombre non secourue reste pour P1.
2. *L'air calme est le bout favorable : dès ~1,1 m/s de vent, couché et marcheur ont la même convection.* **Retenu** :
   P2 en fonction pure à 0,1, 2 et 5 m/s. La simulation n'a pas de vitesse de vent : l'ombre reste en air calme, et la
   conclusion porte cette limite.
3. *P1 ne tient pas à 0,1 °C : froid.rs lit l'activité après le pas, la physiologie pendant ; froid.rs de HEAD met tout
   dormeur à l'abri ; un corps « à part » qui appelle `Layers::hour` n'est pas un compteur indépendant.* **Retenu** : P1
   contre le binaire de `9c6ffdb` ; la phase de lecture est écrite (la physiologie lit l'activité de l'heure en cours) ; si
   P1 diffère, on le chiffre et on l'explique par la phase. Second compteur : la fermeture du bilan (Σ production −
   pertes contre Σ C·ΔT) sur toute la run.
4. *Un composant hecs changerait l'archétype, l'ordre des requêtes, le RNG.* **Retenu** : `BTreeMap` dans `Sim` ; le test
   P0 couvre une naissance et une mort.
5. *Des kJ de corps ne sont pas ce que le cerveau doit lire (coque contre noyau), ni des kJ de nourriture.* **Retenu** :
   trois grandeurs séparées, jamais sommées : ΔkJ, rectale minimale, rectale en fin d'heure. Le choix de la grandeur lue
   se fera à l'étape 3, sur ces mesures.
6. *L'horizon réel va jusqu'à l'aube ; la moitié des heures partent d'un humain debout.* **Retenu en partie** : classement
   par posture de départ ; l'horizon « jusqu'au lever du soleil » une fois par nuit seulement (à la troisième heure de
   nuit, instrument), à cause du coût.
7. *Le seuil de 100 kJ/h est franchissable sans le froid (surcoût alimentaire de la marche).* **Retenu** : le seuil compare
   l'écart thermique au surcoût alimentaire de la même heure, par saison.
8. *Enfants (JOS-3 à la seule masse), nourrissons portés, transitoire des nouveau-nés, coût.* **Retenu** : seuls les
   adultes sont lus ; les nouveau-nés exclus 24 h ; le coût est mesuré, et désactivé l'ombre ne coûte rien (test).

**Seuil de décision révisé** (remplace celui de SOM-1) : sur les heures-adultes de nuit à rectale de départ ≥ 36,5 °C
(ombre secourue), si l'écart de chaleur (se lever − rester couché) dépasse le surcoût alimentaire de la marche sur au moins
75 % des heures d'hiver, dans les deux scènes et aux deux plafonds, **et** reste sous la moitié de ce surcoût sur au moins
75 % des heures d'été, le froid change le classement des options selon la saison : étape 2. Sinon : question de vision.
**P2 au vent** (prédiction avant le test) : à 2 m/s, l'écart à 0 °C tombe sous la moitié de celui de l'air calme ; à 5 m/s,
sous 150 kJ/h (le couché perd alors autant par convection que le marcheur).

## SOM-1 — P2 mesuré (fonction pure, `heat_shadow::tests::rester_couche_ou_se_lever`, 2026-11-19 ; non commité)
Corps de 70 kg, BMR 1 700 kcal/j, plafond 1,5, une heure. Départ « chaud » : 4 h couché à découvert dans l'air de l'essai ;
départ « froid » : couché à −10 °C jusqu'à 35 °C de rectale. Écart = chaleur perdue en marchant − chaleur perdue couché
(positif : se lever coûte). Surcoût alimentaire de la marche : 593 kJ/h (2 × BMR).

| air calme | +15 | +5 | 0 | −5 | −15 |
|---|---|---|---|---|---|
| écart, départ chaud (kJ) | −324 | +38 | +143 | +468 | +659 |
| écart, départ froid (kJ) | −168 | +10 | +380 | +493 | +694 |
| rectale fin d'heure, chaud : couché / marche | 37,25 / 36,09 | 37,15 / 33,85 | 36,36 / 32,42 | 34,72 / 29,53 | 31,15 / 24,80 |

- **P2 (chaleur) tenue en forme, pas en ampleur** : l'écart croît quand l'air baisse et s'inverse à +15 °C (la marche
  réchauffe) ; à 0 °C, départ chaud, 143 kJ (prédit 200-700). Il ne dépasse le surcoût alimentaire de la marche qu'à
  −15 °C : **en kJ, le froid ne change le classement des options que dans le grand froid.**
- **Au vent, P2 tenue** : à 2 et 5 m/s, l'écart tombe à −8 / +99 kJ (départ froid) ; le couché perd autant que le marcheur.
- **La rectale dit tout autre chose** : se lever après 4 h couché à +5 °C fait tomber la rectale de **3,3 °C en une heure**
  (37,16 → 33,85), de 1,2 °C à +15 °C. Depuis la neutralité, marcher nu une heure ne la bouge presque pas
  (`marcher_nu_depuis_la_neutralite` : +0,5 à 30 °C, −0,1 à 15 °C, −0,6 à 5 °C, cohérent avec la « zone prescriptive »
  de Nielsen 1938). La chute vient donc de la **coque refroidie en position couchée**, vidée dans le noyau à la marche.
  Giesbrecht ne valide que ~1 °C (corps refroidi, puis marche à 22 °C) : **une chute de 3,3 °C en marchant dans l'air
  froid est hors de toute validation**, et elle porte aussi les passages « à la marche de l'aube » de `out/frdl/`.
- **Le second compteur tient** : `layers::tests::le_bilan_des_flux_ferme_sur_le_contenu_de_chaleur` (flux intégrés contre
  contenu de chaleur, 2 % près, cinq milieux) ; il échoue si l'on retire le terme du sol (−409 contre −759 kJ).
- Au vent, couché à découvert 4 h : rectale 32,4 °C à +5 °C (2 m/s) et 18,9 °C à −15 °C : refroidissement jusqu'à
  4,6 °C/h dans l'air, plus vite qu'une immersion ; la simulation n'a pas de vent (0,1 m/s), mais ce bout n'est pas validé.

## Débat (2026-11-19, contre-lecture de SOM-1 P2) — réponses
1. *La seule colonne où l'écart dépasse le surcoût alimentaire (−15 °C) part d'un corps déjà sous 36,5 °C : air et état de
   départ confondus.* **Retenu** : départ commun (neutralité + 1 h couché à l'air de l'essai), rectale de départ affichée.
2. *kJ de corps contre kJ de nourriture : pas de monnaie commune ; ce qui compte est la variation saisonnière.* **Retenu** :
   la conclusion « en kJ, le froid ne change le classement qu'au grand froid » est **retirée** ; le critère sera réécrit sur
   une seule grandeur, avant la mesure suivante.
3. *La rectale (noyau du bassin) reçoit en premier le sang froid des jambes : la chute de 3,3 °C peut être locale.*
   **Retenu, fait d'abord** : noyau de la tête, sang central, thorax à chaque pas de 10 min.
4. *Giesbrecht (réchauffement à 22 °C) ne couvre pas la marche dans l'air froid.* **Retenu** : au sourceur (repos à l'air
   froid puis exercice, rectale et œsophagienne ; température musculaire de la jambe).
5. *Une heure tombe sur le creux.* **Retenu** : horizons 1, 2, 4, 8 h.
6. *La marche hors abri est le bout haut.* **Retenu** : option « éveillé assis sur place » (activité `Idle`, ni sol ni
   marche).
7. *Un seul corps.* **Retenu** : 50 et 85 kg aussi.
8. *3 × BMR pour la marche, à sourcer.* Noté comme limite.

**Prédiction (avant le test `couche_assis_marche`)** : départ chaud à +5 °C, marche 1 h : la rectale chute de ~3 °C, mais
**le noyau de la tête et le sang central de moins de 1 °C** ; si c'est le cas, la chute est locale au bassin, la rectale
n'est pas la grandeur vitale, et les passages de `out/frdl/` sont à recompter sur la tête. Réfuté si la tête chute de plus
de 2 °C : la chute est générale et la question est la validation du modèle (point 4).

## SOM-1 — tête contre bassin, trois options, huit heures (fonction pure, `couche_assis_marche`, 2026-11-19 ; non commité)
Départ commun : neutralité puis 1 h couché à l'air de l'essai. Air calme, à découvert, plafond 1,5. Rectale (bassin) / noyau
de la tête en fin d'horizon, 70 kg :

| air | couché 1 h · 8 h | assis 1 h · 8 h | marche 1 h · 8 h |
|---|---|---|---|
| +15 | 37,29 / 37,12 · 37,25 / 37,07 | 37,02 / 36,84 · 37,06 / 36,87 | 37,10 / 36,94 · 37,28 / 37,04 |
| +5 | 37,20 / 37,00 · 37,14 / 36,95 | 36,37 / 36,07 · 34,55 / 34,33 | 35,34 / 34,97 · 32,89 / 32,62 |
| 0 | 37,15 / 36,93 · 35,33 / 35,10 | 35,78 / 35,38 · 31,54 / 31,28 | 34,44 / 33,93 · 23,20 / 22,68 |
| −5 | 36,69 / 36,38 · 32,66 / 32,40 | 35,15 / 34,65 · 21,95 / 21,41 | 33,52 / 32,86 · 18,08 / 17,57 |

- **Prédiction réfutée** : la tête et le sang central chutent **autant** que le bassin (à +5 °C, marche 1 h : bassin −1,9,
  tête −2,1 °C). La chute n'est pas un artefact du nœud rectal ; elle est générale.
- Ce n'est pas un « afterdrop » qui remonte : à +5 °C, marcher nu 8 h fait tomber la tête à 32,6 °C ; à 0 °C, à 22,7 °C.
  **Dans ce modèle, toute activité dans l'air froid refroidit le noyau, et d'autant plus qu'elle est intense** : à +5 °C,
  couché garde 37 °C huit heures, assis perd 2,7 °C, marcher 4,3 °C. Mêmes formes à 50 et 85 kg (le petit corps plus vite).
- **Écart avec la réalité, à valider** : en air froid, l'exercice protège le noyau (Nielsen 1938 ; c'est dans l'eau que
  l'exercice refroidit, la perfusion musculaire supprimant l'isolation des membres). Et le test au froid classique
  (assis, 5 °C, 2 h, short) donne une rectale qui baisse de quelques dixièmes, frisson à 2-3 × le repos (de mémoire, à
  sourcer) ; le modèle donne −1,3 °C. Deux suspects lus dans le code, non mesurés : (a) le débit du travail et du frisson
  envoyé dans le noyau des membres (`bf_core += extra / 1,163`, membres sans nœud de muscle ni de graisse), qui vide la
  chaleur centrale vers des membres froids ; (b) le plafond du frisson (1,5 × repos, « tenable ») sous le frisson aigu.
- Aussi : la rectale neutre dépend de la masse (36,56 °C à 50 kg, 37,80 à 85), une consigne qui devrait être la même.
- **Conséquence** : le coût de se lever que lirait le cerveau serait aujourd'hui dominé par ce comportement non validé du
  modèle ; et les passages « à la marche de l'aube » de `out/frdl/` en dépendent aussi. **SOM-1 est suspendu** à une
  validation du modèle à couches **nu, au repos et à la marche, dans l'air froid** (FRD).
- **P0 tenue** (`heat_shadow::tests::l_ombre_ne_touche_a_rien`, froid 42, 30 jours) : même état au bit près avec et sans
  ombre ; 13 920 lectures de nuit. **Limite** : ni mort ni naissance dans la fenêtre, l'oubli des morts n'est pas couvert.
  Coût : les deux runs en 828 s ici (l'ombre et ses projections de nuit multiplient la physiologie par ~6).

## SOM-1 repris (décision de l'utilisateur, 2026-11-19, après FRD-v) — banc dans le monde : critère réécrit avant la mesure
Biais connu (FRD-v) : à l'effort dans l'air froid, le modèle est trop froid d'au plus 0,6 °C par heure (Nielsen), dans le
sens « se lever coûte ». Le critère porte sur **une seule grandeur** (débat, point 2) : **Δ = rectale en fin d'heure si l'on
reste couché − rectale en fin d'heure si l'on se lève et marche** (positif : se lever coûte), sur les heures-adultes de
nuit de l'ombre **secourue**, à rectale de départ ≥ 36,5 °C. Hiver = trimestres 0 et 3, été = 1 et 2.
- **Banc** : `froid` avec l'ombre de la simulation (`FROID_OMBRE_SIM`), `main` + instrument, ANO × 0, j135, 1 an,
  4 seeds × 2 scènes, Pi. Ombre secourue aux deux plafonds (0,8 ; 1,5) ; ombre non secourue au plafond 1,5, sans
  lecture de nuit, pour P1.
- **P1** (concordance) : l'ombre non secourue redonne, humain par humain, le premier passage sous 32 °C de `out/frdl/`
  (« 1,5 doux ») : même jour pour au moins 90 % des adultes ; l'écart éventuel s'explique par la phase de lecture (la
  physiologie lit l'activité et l'air de l'heure en cours, froid.rs ceux d'après le pas). Second compteur : |gain net
  intégré − variation du contenu de chaleur| < 2 % sur la run.
- **P3** (prédiction, d'après SOM-1 P2 en fonction pure : à 0-5 °C, se lever fait perdre 1-2 °C de plus que rester
  couché) : Δ médian d'hiver **0,8 à 2,5 °C** en tempéré, plus en froid ; Δ médian d'été **sous 0,4 °C** ; plus grand au
  plafond 0,8.
- **Seuil** (écrit avant) : si le Δ médian d'hiver dépasse **0,6 °C** (la marge du biais) dans les deux scènes et aux deux
  plafonds, **et** si le Δ médian d'été est au plus la moitié de celui d'hiver, le froid donne à « rester couché » une
  valeur qui dépend de la saison, au-delà du biais du modèle : étape 2. Entre 0,3 et 0,6 : non concluant (dans le biais).
  Sous 0,3, ou été comme hiver : question de vision.

## SOM-1 — mesuré dans le monde (`190eb7a`, Pi, 2026-11-19, 15 h 56-20 h 20 ; `out/som1/`, `scripts/som1.py`)
Régime : `main` + ombre, ANO × 0, j135, 1 an, 4 seeds × 2 scènes (tempéré 42,8-47,2°, froid 50,4-61,7°), adultes.
- **P1 — en partie réfutée** : l'ombre non secourue de la simulation fait passer sous 32 °C **les mêmes adultes** que
  `out/frdl/` (100 % des deux côtés, 8 sur 8), à un air médian à 0,4 °C près (tempéré +5,3 / +4,6 / +5,8 / +5,8 contre
  +5,7 / +4,9 / +5,6 / +5,8 ; froid +3,8 / +4,3 / +4,8 / +3,4 contre +3,6 / +4,2 / +4,8 / +3,4) ; mais **le même jour
  pour 51-62 % seulement** (prédit ≥ 90 %), la même heure pour 3-17 %. Explication avancée, non prouvée : la phase de
  lecture (la physiologie lit l'air et l'activité de l'heure en cours, froid.rs ceux d'après le pas), qui décale chaque
  heure d'exposition d'un cran. Le **second compteur tient** : fermeture du bilan 0,001 % sur chaque run.
- **P3** : Δ médian (rectale en fin d'heure couché − levé), heures de nuit à départ ≥ 36,5 °C, ombre secourue :

| | hiver tempéré | été tempéré | hiver froid | été froid |
|---|---|---|---|---|
| plafond 1,5 (42 / 7 / 1337 / 2024) | 1,05 / 1,36 / 1,07 / 1,44 | −0,09 / 0,14 / −0,03 / 0,11 | 2,65 / 2,47 / 2,41 / 2,69 | 1,12 / 1,05 / 0,89 / 1,26 |
| plafond 0,8 | 1,19 / 1,15 / 1,23 / 1,20 | −0,08 / 0,55 / −0,01 / 0,41 | 2,04 / 1,89 / 2,34 / 1,92 | 1,22 / 1,12 / 1,28 / 1,30 |

  Air médian des heures d'hiver retenues : tempéré +8,5 à +13,1 °C, froid −1,0 à +3,6 °C. Prédiction tenue en hiver
  (tempéré 1,05-1,44, dans 0,8-2,5 ; froid au-dessus) ; été tempéré sous 0,4 sauf 7 et 2024 au plafond 0,8 (0,55,
  0,41) ; **été froid 0,89-1,30, réfuté** (prédit < 0,4). Le plafond 0,8 ne grandit pas Δ (prédit) : il est plus petit en
  froid.
- **Seuil** : hiver > 0,6 partout (tenu, au-delà de la marge du biais) ; été ≤ moitié de l'hiver en tempéré aux deux
  plafonds et en froid au plafond 1,5 (rapports 0,33-0,47), **pas en froid au plafond 0,8 (0,55-0,68)**. Lecture : dans
  la scène froide (50-62°), les nuits d'été sont froides aussi, et se lever y coûte toute l'année ; la dépendance à la
  saison n'est franche qu'en tempéré.
- En chaleur (kJ), l'écart a le signe opposé en tempéré l'hiver (se lever gagne 86-152 kJ : la marche produit) et le
  même en froid (+83 à +197) : la rectale et le contenu de chaleur divergent, comme en fonction pure.
- **Biais de sélection** : 50-81 % des heures de nuit partent sous 36,5 °C même avec le secours du soir ; les heures
  retenues sont surtout celles du début de nuit. L'aube (« jusqu'au lever », une fois par nuit) donne des Δ de 3 à 14 °C :
  marcher nu toute la nuit est mortel dans ce modèle, quel que soit le plafond.

## Débat (2026-11-19, soir, contre-lecture de SOM-1 dans le monde) — réponses
1. *La marge de 0,6 °C vient de Nielsen (intérieur, 630 W, départ neutre) ; le régime du monde (2,4 met, ciel, coque
   refroidie couché) n'est pas couvert : le biais peut être tout le Δ.* **Retenu, test** (prédiction avant : à +10 °C
   sous le ciel, Δ depuis « couché 3 h » dépasse de plus de 0,6 °C le Δ depuis la neutralité).
2. *Rectale et contenu de chaleur se contredisent (se lever gagne des kJ et fait baisser la rectale) : redistribution
   propre à JOS-3, pas un coût.* **Retenu** : la grandeur lue par le cerveau sera fixée sur une source, sinon écrite
   provisoire.
3. *Le filtre ≥ 36,5 °C trie par la masse (la rectale neutre en dépend).* **Retenu, non fait** : la masse n'est pas
   exportée ; à refaire contre la neutralité de chaque corps.
4. *La « saison » est l'air.* **Retenu, vérifié** (`out/som1/`, Δ médian par tranche d'air, départ ≥ 36,5) : tempéré,
   plafond 1,5 : [4, 8[ °C 3,05 (hiver) / 3,01 (été) ; [8, 12[ 1,25 / 1,75 ; [12, 16[ 0,18 / 0,45 ; [16, 20[ 0,03 /
   0,07 ; ≥ 20 °C −0,14 à −0,48. **Δ suit l'air, pas la saison** ; à air égal, l'été n'est pas moins cher. La
   « dépendance à la saison » de la section précédente est retirée.
5. *« Se lever » mêle marcher, se tenir debout et quitter l'abri.* **Retenu** : découpage par abri et posture, option
   assise ; une nouvelle série, à décider.
6. *P1 : la phase n'est qu'une hypothèse.* **Vérifié en partie** : |jour sim − jour frdl| = 0 pour 289 adultes, 1 pour 54,
   2-9 pour 106, ≥ 10 pour 28 (sur 477) : la phase ne suffit pas à tout expliquer ; empreinte des binaires à comparer.
7. *La fermeture du bilan ne vérifie pas l'exposition.* **Retenu** : compteur d'heures par activité et abri, à faire.
8. *L'aube (Δ 3-14 °C) montre la limite du modèle.* **Retenu** : horizon lu borné à 1 h tant que FRD-v n'a pas de
   mécanisme.
**Point 1 mesuré** (`heat_shadow::tests::delta_selon_le_depart`, 70 kg, ciel nocturne, plafond 1,5) — **prédiction tenue** :
Δ depuis la neutralité 0,35 / 0,11 / 0,02 °C à 6 / 10 / 14 °C ; depuis « couché 3 h » **2,82 / 2,00 / 1,16 °C** (la
rectale du levé tombe à 34,35 / 35,21 / 36,09). Presque tout le Δ du monde vient de **se lever après être resté couché
au frais** : la coque refroidie couchée se vide dans le noyau à la marche. Ce transitoire n'est validé qu'à ~1 °C et à
22 °C (Giesbrecht) ; une chute de 2 °C en une heure en se levant d'une nuit à +10 °C ferait d'un réveil de campeur une
hypothermie modérée, ce qui n'est pas ce qu'on observe. **Le coût de se lever mesuré par SOM-1 est dominé par un
comportement non validé du modèle à couches** ; il n'est pas lisible par le cerveau en l'état.
**Conclusion de SOM-1** : l'ombre thermique est en place et vérifiée (P0, fermeture du bilan) ; le coût thermique de se
lever qu'elle donne n'est pas établi. L'étape 2 de la voie retenue (l'état de Skeldon remplace la fatigue) n'en dépend
pas ; l'étape 3 (options de nuit chiffrées) en dépend.

## SOM-2 — l'état de Skeldon remplace la fatigue (décision de l'utilisateur, 2026-11-19, soir) : conception et prédictions
**Inventaire des lecteurs de `fatigue`** (lu dans le code) : la fatigue ne monte qu'avec le temps éveillé
(+1/16 h × (1,25 − 0,5 × endurance)) et ne descend qu'en dormant ; **aucune dépense physique ne la nourrit**. Tous ses
lecteurs sont donc de la **somnolence** ; l'épuisement n'existe pas dans le modèle (à noter, pas à créer ici) :
1. `brain.rs` : score du sommeil `fatigue^2,5 × night_factor` (night_factor 0,55 → 1,15 selon la lumière) ;
2. `sim.rs`, fin du sommeil : `fatigue ≤ 0,02` (ou soif, froid > 0,95) ;
3. `brain.rs`, confort d'explorer : `1 − max(faim, soif, fatigue, froid) > 0,5` ;
4. `sim.rs`, détresse d'un envoyé : `fatigue > 0,8` ;
5. `tech.rs`, porte de l'idée : `fatigue ≥ INSIGHT_MAX_FATIGUE`.
**Mécanisme** : chaque humain porte l'état de Skeldon (horloge x, xc, n ; pression H) dans sa physiologie, avancé chaque
heure sous la lumière extérieure de sa position (`outdoor_lux`, reçue éveillé), **avec l'activité de la simulation pour
état veille-sommeil** (Skeldon ne bascule plus seul ; pré-mortem du branchement, point 2). La somnolence est la position
de H dans la bande d'hystérésis de Skeldon : **s = (H − H_réveil(c)) / (H_endormissement(c) − H_réveil(c))**, 0 au seuil
de réveil, 1 au seuil d'endormissement (H₀ ± Δ/2 + c_A·C). Elle remplace `fatigue` dans chaque lecteur, **un commit par
lecteur**, sur la branche `som2` (partie de `main`) :
- a. l'état de Skeldon dans la physiologie, **non lu** (même empreinte qu'avant : test) ;
- b. lecteur 1 : score du sommeil `s^2,5` (courbe gardée ; **night_factor retiré** : C le contient) ;
- c. lecteur 2 : fin du sommeil à s ≤ 0 (urgences gardées) ;
- d. SOM-0 (un dormeur ne délibère pas), repris de la branche `som` ;
- e. lecteurs 3-5 (s à la place de fatigue, mêmes seuils : **choix**, la somnolence n'a pas d'échelle sourcée).
**Choix non sourcés** : la courbe `s^2,5` (reprise de l'ancien score), la lumière extérieure même sous un toit, l'état
initial (celui du laboratoire à minuit, puis calage dans le monde), les **enfants** (pas de source sur leur sommeil :
même modèle que l'adulte, à écrire comme limite), le trait d'**endurance** qui ne joue plus sur le sommeil (une pression
héritée disparaît).
**Prédictions** (banc `froid` sans ombre, `FROID_SANS_OMBRE`, `main` contre chaque étape, j135, 1 an, 4 seeds × 2 scènes,
Pi ; part des adultes qui dorment selon l'heure, trimestres d'hiver ; mortalité et population par cause) :
- après b : le sommeil commence plus tard et plus groupé (pic d'endormissement entre 20 h et 23 h, contre 18-21 h),
  mais les réveils de la redélibération (76-84 % sans cause) restent : sommeil médian ≤ 4 h, comme `main` ;
- après c : peu de changement seul (la redélibération réveille toujours avant s ≤ 0) ;
- après d : sommeil consolidé ~20 h-3 h l'hiver, comme Skeldon en ombre (≥ 90 % des adultes endormis de 21 h à 2 h,
  < 20 % de 5 h à 18 h) ; sommeil médian 6-8 h ; **réveil à 3-4 h l'hiver, éveillés dans le noir jusqu'à l'aube**
  (l'étape 3 y répondra) ; la faim de SOM-0 (froid 42 : 60 → 29-38) **disparaît ou recule de moitié**, le sommeil ne
  mordant plus sur le jour ;
- après e : `acceptation` 1 an 4 seeds × 2 scènes dans ±10 % de `main` sur la population ; les rouges connus seuls.
**Ce qui réfuterait** : après d, un sommeil qui glisse encore hors de la nuit (horloge non entraînée dans le monde), ou
une faim qui reste à −40 % en froid 42 (la cause de la faim de SOM-0 n'est pas l'horaire).

## Débat (2026-11-19, soir, pré-mortem de SOM-2) — réponses
1. *s ne reste dans [0, 1] que quelques heures ; les seuils de la fatigue (0,5 ; 0,7 ; 0,8) changeraient de sens.*
   **Retenu, mesuré** (`circadian::tests::somnolence_selon_l_heure`, Skeldon libre, 45°) : s vaut **−0,6 à −1,3 de 5-6 h
   à 17 h**, passe de 0 à 1 entre 18 h et 20 h (hiver) ou 20 h et 22 h (été), monte à 2 dans le sommeil. La somnolence
   réelle a cette forme (basse le jour, montée le soir) ; c'est la fatigue linéaire qui ne l'a pas. Conséquence à
   prédire, pas à corriger : les lecteurs 3-5 ne bloquent plus le jour ; **prédiction ajoutée** : exploration et idées
   par an **en hausse** (pas en baisse) après e.
2. *b et c ne verront rien ; d reproduit Skeldon par construction.* **Retenu** : ordre changé — **SOM-0 seul d'abord**
   (sur `fatigue`), mesuré contre `main` ; puis b, c, d ensemble contre SOM-0. Critères : les écarts au modèle (réveils
   par soif ou froid, endormissements à s < 0,3, durée des épisodes), pas la part endormie qui reproduit Skeldon.
3. *Plus d'hystérésis à l'endormissement : micro-sommeils possibles ; phase de lecture.* **Retenu** : sortie de la
   durée des épisodes ; l'état de Skeldon avance dans la physiologie, avec l'activité de l'heure (même phase que la
   fatigue aujourd'hui).
4. *La faim de SOM-0 jugée sur une seule seed.* **Retenu** : 4 seeds, morts de faim et kcal par heure d'horloge.
   Seuil écrit avant : la faim est expliquée si les morts de faim de SOM-0 + Skeldon reviennent dans ±50 % de `main` sur
   au moins 3 seeds sur 4 de chaque scène.
5. *État initial commun ; nouveau-nés déphasés ; pas de dispersion individuelle.* **Retenu en partie** : calage à la
   naissance de l'agent (30 jours de Skeldon libre sous la lumière de son lieu) ; le nouveau-né reçoit l'état de sa mère
   (**choix**, il dort avec elle) ; la dispersion de la période propre est à sourcer (Czeisler 1999), plus tard.
6. *Enfants : même modèle que l'adulte, non sourcé.* **Retenu** : les moins de 12 ans gardent la fatigue.
7. *L'endurance disparaît du sommeil ; l'envoyé.* **Retenu** : durée et aboutissement des expéditions mesurés.
8. *Régime, coût.* **Retenu** : latitude et saison affichées ; temps par tick mesuré avant et après a.

## SOM-2 — mesuré (Pi, 2026-11-19, 22 h 02-23 h 50 ; `out/som2/`, `scripts/som2.py`)
Régime : `froid` sans ombre, j135, 1 an, 4 seeds × 2 scènes (tempéré 42,8-47,2°, froid 50,4-61,7°) ; `main` `8502f15`,
SOM-0 seul `a6126d5`, SOM-2 complet `24a3ecd` (branche `som2`). Part des adultes endormis l'hiver (trimestres 0 et 3) :

| | 21 h | 22 h | 23 h | 0-5 h | 6 h | 7 h | 8-20 h | sommeil médian | réveils |
|---|---|---|---|---|---|---|---|---|---|
| tempéré main | 63 | 58 | 52 | 40-45 | 41 | 39 | 10-52 | 3 h | 76 % sans cause |
| tempéré SOM-0 | 72 | 74 | 74 | 28-70 | 27 | 28 | 15-67 | 6 h | fatigue 97 % |
| tempéré SOM-2 | 8 | 47 | 82 | **95-100** | 47 | 6 | **2-5** | **8 h** | horloge 95 % |
| froid SOM-2 | 10 | 52 | 85 | **95-100** | 41 | 4 | **1-4** | **8 h** | horloge 95 % |

- **Sommeil consolidé de 22-23 h à 6 h**, l'hiver, dans les deux scènes ; le jour, 1-5 % dorment. La cueillette nocturne
  disparaît (0-3 % de 0 h à 5 h, contre 13-17 % sur `main`) : **on ne marche plus dans le noir avant l'aube**.
- **Prédiction « réveil à 3-4 h » réfutée** (dans le bon sens) : le réveil est à 6 h. L'endormissement, prédit 20-23 h,
  vient plus tard (22-23 h) qu'en Skeldon libre (20 h) : le sommeil y entre au softmax contre les autres tâches. Réel
  (Yetish, 2-20° : endormissement 3,3 h après le coucher du soleil, réveil ~1 h avant le lever) : à 45° l'hiver, ~20 h et
  ~6 h 40 ; le modèle s'endort ~2 h trop tard, se réveille à l'heure.
- **La faim de SOM-0 disparaît** (seuil écrit avant tenu) : morts de faim 0 (SOM-0 : 15 en froid) ; population à 1 an
  tempéré 53 / 48 / 47 / 51 (main 52 / 48 / 47 / 49), froid 78 / 68 / 69 / 73 (main 77 / 70 / 70 / 69 ; SOM-0 29 / 60 /
  73 / 67). Morts : tempéré 1 (main 4), froid 11 (main 12).
- **Idées : prédiction réfutée, 0 partout** (main froid : 2 / 2 / 1 / 1, préservation et feu). Cause lue dans le code :
  `tech::insight` ne tourne qu'**à minuit**, et ne retient que les adultes dont la somnolence est sous 0,7 ; avec SOM-2,
  à minuit tous dorment (somnolence 1). Sur `main`, l'idée venait d'un adulte éveillé — ou endormi peu fatigué — à
  minuit. **Voisin révélé** : l'instant fixe de l'idée est un artefact ; à décider (chantier du domaine des techniques).
- **Micro-sommeils** (pré-mortem, point 3, tenu) : 21-25 % des endormissements ont lieu à s < 0,3, presque tous autour
  de s ≈ −2 (le jour) : le softmax tire parfois « dormir » à score nul, et le sommeil finit à l'heure suivante (s ≤ 0).
  Une heure de sieste de jour, 1-5 % des heures.
- Test `les_curieux_explorent_plus_loin` (rouge sur `main`) vert sur `som2` : le confort d'explorer ne baisse plus au
  fil du jour.

## Débat (2026-11-19, nuit, contre-lecture de SOM-2) — réponses
1. *Idées à 0 : cause lue, non mesurée ; à minuit s = 0,9-1,7, même un éveillé est écarté ; moins d'expositions possible.*
   **Retenu** : compteur des refus par porte de `insight`, `main` contre `som2` (banc à faire).
2. *Fusionner som2 = plus aucune technique sur main.* **Retenu** : **pas de fusion** avant que l'idée sorte de minuit, dans
   un chantier du domaine des techniques, mesuré sur `main` d'abord ; la forme est une décision de l'utilisateur.
3. *Prédictions non relevées (acceptation, exploration, expéditions, coût par tick, kcal par heure).* **Retenu** : à faire
   avant la fusion.
4. *Endormissement tardif : horloge du monde retardée de ~2 h, et délai de délibération (4 h).* **Retenu** : à mesurer
   (heure où s passe 0 dans le monde contre Skeldon libre ; écart endormissement − dernière délibération).
5. *Micro-sommeils aussi à 19-20 h ; une sieste peut retarder le coucher.* **Retenu** : relier siestes et coucher ; ne
   pas retirer « dormir » à s ≤ 0 sans décision (ce serait une porte).
6. *Hiver seulement.* **Vérifié** (trimestres 1-2) : l'été, sommeil de 0-1 h à 7-8 h, 74-99 % endormis de 1 h à 7 h,
   1-4 % de 9 h à 21 h, consolidé aussi ; réveil 2-3 h plus tard que le réel (Yetish : ~1 h avant le lever, ~5 h).
7. *Le dormeur ne se réveille que par soif ou froid > 0,95 ; ANO éteinte.* **Retenu** : banc ANO rallumée avant le
   branchement de la thermique.
8. *Enfants sur la fatigue, peut-être éveillés seuls la nuit.* **Retenu** : part des enfants endormis selon l'heure.

## Débat demandé par l'utilisateur (2026-11-20, nuit) : résultats de SOM-2, la piste de l'idée, l'horloge est-elle un script ?
**Résultats.**
- a. *La faim disparue n'est pas attribuée : b-e empilés, dont le confort d'explorer (lecteur 3).* **Retenu** : variante
  SOM-0 + b + c sans d-e, et kcal par heure d'horloge, avant d'écrire la cause.
- b. *Idées à 0 vrai par construction (somnolence bornée à 1 à minuit, porte à 0,7).* **Retenu** : un test rouge le
  montrera, à la place d'un banc.
- c. *Les « micro-sommeils » viennent du softmax (score nul tiré), pas d'une sieste.* **Retenu** : relevé à deux
  températures du softmax, sans réglage.
- d. *Le décalage d'horaire (~2 h) : délai de délibération ou horloge retardée, non séparés.* **Retenu** : relevé de
  l'heure où s passe 0 dans le monde contre Skeldon libre.
**La piste de l'idée.**
- e. *`BASE_INSIGHT_PER_DAY` est déjà, d'après son commentaire (`tech.rs`), « le bouton de calibrage » réglé pour que le
  feu touche un clan sur trois : la règle 10 est déjà enfreinte ; comparer le nouveau taux à celui de `main` serait
  recalibrer contre une sortie calibrée.* **Retenu, à l'utilisateur.**
- *Forme la moins arbitraire : un risque par heure éveillée « avec le temps de penser » (taux du jour / 24 : conversion
  d'unité) ; le tirage par délibération lie la découverte à une cadence de calcul (4 h).* **Retenu** : la piste devient
  le risque horaire, pas la délibération. Prédiction à écrire avant : hausse du taux sur `main` (porte ouverte plus
  d'heures) ; idées réparties sur le jour. Le sommeil favorisant l'idée (Wagner 2004) est l'autre bout, à sourcer.
**L'horloge est-elle un script ? Conclusion du contradicteur : en partie.**
- *Physiologie, pas script* : l'oscillateur, la réponse à la lumière, la pression H (comme la capacité d'un estomac).
- *Horaire déguisé* : (f) la seule entrée est le soleil ; feu, abri, couvert ne changent pas la lumière reçue, donc aucune
  conduite ne peut déplacer le sommeil : l'heure du coucher est une fonction de la latitude et de la date ; (horloge)
  identique pour tous, sans dispersion de la période propre ; (réveil) une porte sèche s ≤ 0.
- (g) *Les seuils H₀, Δ, c_A : ajustés sur des heures de coucher observées (habitudes : un résultat) ou sur des protocoles
  de laboratoire (physiologie) ?* **Retenu** : lire Skeldon 2023 pour chaque paramètre.
- (h) *Les fondateurs partent de l'horaire de Skeldon libre (`settled`).* **Retenu** : test de recalage depuis un état
  déphasé de 6 h.
- **Pour que ce soit défendable** : la lumière réellement reçue (feu, abri, couvert) en entrée ; une dispersion de la
  période propre (Czeisler 1999, à sourcer) ; le réveil spontané en risque (bruit, froid, lumière) plutôt qu'un seuil.
  Test proposé, rouge aujourd'hui : un feu le soir retarde le sommeil (Wright 2013).
**Point (g) vérifié** (`../SOURCES.md`, « Lumière reçue et horloge ») : C, χ, Δ, H₀ viennent du laboratoire ou du modèle
neuronal ; **μ (montée de la pression) et c_A (amplitude circadienne) ont été choisis pour reproduire le milieu de
sommeil (3 h 16) de sujets de ~65 ans vivant sous lumière électrique** : deux constantes réglées sur une habitude
moderne. Question de vision posée à l'utilisateur.

## SOM-2f-g — période propre et lumière reçue (2026-11-20, décisions de l'utilisateur) : prédictions avant le banc
- f : période propre par humain, tirée selon le sexe (Duffy 2011 : 24,09 / 24,19 ± 0,2 h) ; le nouveau-né garde la
  phase de sa mère mais a sa période.
- g : sous les arbres (biomes forestiers) ou sous un toit (abri, hutte), l'œil reçoit une part de la lumière du ciel :
  sous-bois fermé 1-9 % (sourcé) ; sous un toit, non sourcé, pris égal. Le feu n'éclaire pas encore (aucun foyer allumé
  dans le modèle ; ~3 lux à 2 m, sans effet attendu). Banc aux deux bouts : 1 % et 9 %.
**Prédictions** (banc `froid` sans ombre, som2 + IDH + f-g, j135, 1 an, 4 seeds × 2 scènes, contre som2 + IDH) :
- moins de lumière le jour pour qui vit en forêt : l'horloge, de période > 24 h, est moins avancée par le matin ;
  **endormissement et réveil plus tardifs**, de 0 à 1 h à 9 %, de 0,5 à 2 h à 1 % ;
- la dispersion des périodes élargit les heures d'endormissement entre individus (écart interquartile en hausse) ;
- le sommeil reste consolidé : ≥ 80 % endormis à 2 h l'hiver aux deux bouts. **Réfuté si** sous 1 % la nuit se
  fragmente (horloge non entraînée sous forêt dense : à confronter au réel, pas à corriger d'office).

## SOM-2f-g — mesuré (`50ce595`, Pi, 2026-11-20, 9 h 09-9 h 45 ; `out/som2/lum*`)
Régime : `froid` sans ombre, j135, 1 an, 4 seeds × 2 scènes ; témoin som2 + IDH (`b7057bf`). Part endormie l'hiver :
- tempéré, 2 h : 100 % (témoin) / 98 % (1 %) / 100 % (9 %) ; 21 h : 8 / 18 / 17 % ; 7 h : 7 / 16 / 11 % ;
- froid, 2 h : 100 / 96 / 99 % ; 21 h : 10 / 21 / 20 % ; 7 h : 4 / 17 / 11 %. Sommeil médian 7-8 h partout.
- **Prédiction « plus tard » réfutée** : le sommeil ne se décale pas, il **s'étale** des deux côtés (plus d'endormis à
  21 h et plus encore à 7 h), davantage à 1 % qu'à 9 %. **Consolidation tenue** (≥ 92 % à 2 h aux deux bouts).
- **Limite de la mesure** : f (périodes propres) et g (ombre) entrent ensemble contre le témoin ; seul l'écart 1 % / 9 %
  isole g (léger : 1-6 points). L'étalement peut venir surtout de la dispersion des périodes (f).
- Population : tempéré 54 / 47 / 49 / 44 (1 %) et 53 / 47 / 52 / 52 (9 %) contre 53 / 48 / 47 / 48 ; froid 76 / 72 /
  71 / 72 et 77 / 73 / 66 / 73 contre 78 / 68 / 68 / 73. Idées en froid : 5 et 7 (témoin 4).
**Décision de l'utilisateur (2026-11-20)** : μ et c_A gardés pour l'instant, notés comme limite (`../CONTEXTE.md`).

## Vérifications avant fusion (`4977e4a` contre `main` `8887870`, Pi, 2026-11-20, 13 h 04-15 h 30 ; `out/som2/fin*`, `main_ano*`, `acc_*`)
- **Enfants** (moins de 12 ans, sur la fatigue) : ils dorment avec les adultes, 92-99 % de 0 h à 5 h l'hiver, 1-3 % le
  jour. Pas d'enfants éveillés seuls la nuit.
- **f contre g** : part endormie à 21 h l'hiver (tempéré) : témoin 8 %, périodes propres sans ombre 15 %, avec ombre
  (3 %) 17 % ; à 7 h : 7 / 10 / 12 %. **L'étalement vient surtout des périodes propres** ; l'ombre ajoute peu.
- **Acceptation 1 an** (population départ → fin) : tempéré 50 / 47 / 49 / 52 (main 52 / 48 / 47 / 49) ; froid **53** /
  71 / 75 / 69 (main 72 / 70 / 70 / 69). Le banc `froid` de la même variante : froid 42 à 53, **15 morts de faim**.
  **La faim de SOM-0 revient sur froid 42** : pas avec l'ombre à 1 % (76) ou 9 % (77), ni sans ombre (67, mais 25 morts
  violentes), ni sur som2 + IDH (78). Une seed, un tirage sur quatre réglages d'ombre : le critère « ±10 % de main »
  échoue sur froid 42, et la fragilité de cette seed sous les variantes du sommeil n'est pas expliquée (règle 7 : une
  seed ; mais c'est la même seed que SOM-0).
- **ANO rallumée** (anomalie du jour × 1) : froid **éteint** sur 3 seeds sur 4 (main : 4 sur 4), 193 morts de froid
  (main : 201) ; tempéré 50 / 44 / 49 / 50 (main 53 / 42 / 46 / 50). Le froid nu tue toujours la scène froide, avec ou
  sans SOM-2 : c'est FRD, pas SOM.
**Conclusion** : fusion **pas encore** : la faim de froid 42 doit être expliquée (kcal par heure d'horloge, heures de
cueillette, ce qui meurt et quand) avant.

## La faim de froid 42 sous SOM-2 : prédiction (2026-11-20, écrite avant le banc)
Lu dans les sorties : les 15 morts de faim (som2, ombre 3 %) sont des adultes de 19 à 39 ans, morts entre les jours 242
et 261 du banc (mi-hiver, j17-36 de l'an 1) ; la population tient 60 jusqu'au jour 210, puis tombe à 40. `main` et les
autres réglages n'ont aucune mort de faim. Froid 42 est à 55,4° (pas la plus haute : 1337 à 61,7° tient).
**Hypothèse** : sur `main`, une part des vivres d'hiver est acquise **la nuit** (13-17 % des adultes cueillent de 0 h à
5 h) ; SOM-2 la supprime ; près d'un seuil, une seed bascule selon le tirage.
**Prédictions** (banc `froid` sans ombre, j135, 1 an, froid 4 seeds ; `main` + instrument `3f23535`, som2 `eaf9748` à
ombre 3 % et 1 %) : sur `main`, **plus de 15 %** des kcal d'hiver acquises entre 22 h et 6 h ; sur som2, moins de 3 %,
et les kcal par jour d'hiver plus basses que sur `main` de **10 à 30 %** dans les quatre seeds. **Réfuté si** les kcal
d'hiver par jour sont égales (±5 %) : la faim vient alors de la répartition (qui mange) ou du stock, pas de l'acquisition.
**Mesuré** (Pi, 2026-11-20, 17 h 27-18 h 30 ; `out/som2/viv_*`) — **hypothèse réfutée** :
| | part des kcal d'hiver de 22 h à 6 h | kcal/jour d'hiver | réserves moyennes min. | morts de faim | pop |
|---|---|---|---|---|---|
| main + IDH, froid 42 / 7 / 1337 / 2024 | 0,8 / 0,6 / 0,9 / 0,7 % | 180 / 251 / 192 / 242 k | 14 / 31 / 21 / 26 k | 4 / 0 / 0 / 0 | 72 / 70 / 70 / 69 |
| som2 ombre 3 % | 0,4 / 0,3 / 0,6 / 0,3 % | 215 / 281 / 211 / 238 k | **4,7** / 36 / 37 / 28 k | **15** / 0 / 0 / 0 | 53 / 71 / 75 / 69 |
| som2 ombre 1 % | 0,4 / 0,3 / 0,6 / 0,6 % | 217 / 296 / 192 / 169 k | 36 / 38 / 33 / 38 k | 0 / 0 / 0 / 0 | 76 / 72 / 71 / 72 |
- La cueillette nocturne de `main` ne rapporte presque rien (< 1 % des kcal d'hiver) : ce n'est pas elle que SOM-2 retire.
- Sur froid 42, som2 **acquiert plus** que `main` (215 k contre 180 k par jour d'hiver) et meurt de faim quand même :
  **la faim vient de la répartition** (qui mange ce qui est acquis), pas de l'acquisition. Les réserves moyennes
  tombent à 4,7 k (les autres : 28-38 k).
- **Froid 42 est fragile aussi sur `main` + IDH** : 4 morts de faim, réserves au plus bas des quatre seeds (14 k).
  SOM-2 n'est pas seul en cause ; il pousse une seed déjà au bord.
**Suite** : qui meurt (clan, distance au camp, part des kcal acquises par personne, partage) sur froid 42 ; un défaut de
partage serait un voisin hors de SOM.

## Débat (2026-11-20, soir, sur la faim de froid 42) — réponses
1. *Le feu est le meilleur suspect : seuls les runs où le feu est connu avant ~j210 ont des morts de faim.* **Vérifié en
   partie** : sur 56 runs froids, feu connu à j186-204 → 4, 4, 15, 15 morts de faim (et 1 à j197, ANO) ; feu à j242-305
   ou jamais → 0 ; **mais SOM-0 froid 42 a 15 morts de faim sans feu**. Et `fire_mastery` **n'a aucun effet de
   comportement dans le code** (lu : seuls préservation, agriculture et cuivre sont lus hors de `tech.rs`). Le feu est un
   **corrélat**, pas une cause ; cause commune candidate : la pression de froid du clan, qui ouvre l'idée du feu et
   pousse à s'abriter (ancienne jauge `cold`). **Retenu** : heures d'abri et de cueillette par adulte dans la fenêtre de
   mortalité.
2. *Moyenne de kcal sur une série en blocs (prises rares) : règle 8.* **Retenu** : médiane, cueillette et chasse séparées,
   par adulte, sur la fenêtre de mortalité (j222-255 : som2 cueille 28-54 k/j contre 37-98 k pour `main`). La phrase
   « som2 acquiert plus » est **retirée**.
3. *`Yields.kcal` est l'acquis brut ; entre l'acquis et la bouche : pourriture du stock, pillage, expéditions, mort du
   porteur.* **Retenu** : bilan fermé par la feature `food-stats` (deux compteurs), pertes ajoutées.
4. *Un seul clan de 60 : aire de cueillette épuisée.* **Lu** : som2 froid 42 passe à 1 clan dès j150 ; mais froid 7 et
   1337 vivent aussi à 1 clan sans faim. Non décisif ; biomasse autour du camp à relever.
5. *Morts de 19-39 ans : dépense (marche, froid, grossesse, allaitement) plutôt que partage.* **Retenu** : une fiche par
   mort et par témoin vivant (sexe, grossesse, clan, distance au camp, kcal acquises et reçues, réserves au j200, abri).
6. *Le tableau mêle `main` (`8502f15`, sans IDH, 0 mort de faim) et `main` + IDH (4 morts, pop 54 à j270, 72 à j360 par
   les naissances).* **Retenu** : variantes et périmètres écrits à chaque tableau.
7. *Bloquer la fusion sur une seed qui bascule au tirage juge le hasard.* **Retenu, critère proposé à l'utilisateur** :
   froid 42 sur 4 tirages (départs j130, j135, j140, j145) et 4 seeds froides de plus, `main` + IDH contre som2 ; fusion
   si la fréquence des morts de faim de som2 n'est pas plus haute que celle de `main` et si l'écart de population ne va
   pas contre som2 sur au moins 4 seeds ; si la cause est la pression de froid (point 1), c'est FRD, pas SOM.

## Critère de fusion (accord de l'utilisateur, 2026-11-20, soir) et prédictions, écrits avant la série de nuit
Série : `main` + IDH + instrument (`ed437b1`, branche `instr-main`) contre som2 (`1ed3453`), `froid` sans ombre, scène
froide, 1 an : froid 42 aux départs j130, j135, j140, j145 ; seeds 7, 1337, 2024, 11, 99, 314, 777 à j135 (22 runs, Pi).
Sorties ajoutées : fiches par mort et par vivant (sexe, grossesse, clan, distance au camp, kcal et heures de cueillette
et de chasse, réserves au j200 et à la mort, heures d'abri), bilan d'alimentation par source (`food-stats`).
- **Fusion** si (1) la fréquence des runs avec morts de faim de som2 n'est pas plus haute que celle de `main`, et (2)
  l'écart de population à 1 an ne va pas contre som2 sur au moins 4 seeds (froid 42 compté une fois, médiane de ses
  tirages). Si les fiches montrent que la faim suit la pression de froid (abri), elle relève de FRD et ne bloque pas.
- **Prédiction** : froid 42 a des morts de faim dans 1 à 3 tirages sur 4 **dans les deux variantes** ; les autres
  seeds, 0 ou presque ; les morts de faim sont des adultes à plus d'heures d'abri et moins d'heures de cueillette que
  les vivants du même run.

## Série de fusion — mesuré (Pi, 2026-11-20, 18 h 40-21 h 20 ; `out/som2n/`)
`main` + IDH + instrument (`ed437b1`) contre som2 (`1ed3453`), froid sans ombre, scène froide, 1 an. Population à 1 an,
morts de faim, jour de découverte du feu :

| seed (départ) | main : pop / faim / feu | som2 : pop / faim / feu |
|---|---|---|
| 42 (j130 / j135 / j140 / j145) | 41 / 72 / 52 / 67 ; faim 15 / 4 / 15 / 3 | 57 / 53 / 77 / 73 ; faim 3 / 15 / 0 / 0 |
| 7 / 1337 / 2024 | 70 / 70 / 69 ; 0 | 71 / 75 / 69 ; 0 |
| 11 / 314 / 777 | 63 / 66 / 55 ; faim 0 / 0 / 11 | 76 / 61 / 68 ; faim 0 / 2 / 4 |
| 99 | **éteinte** (48 morts de froid, 9 de faim) | **éteinte** (39 de froid, 13 de faim) |

- **Critère (1) tenu** : runs avec morts de faim, `main` 6 sur 11, som2 5 sur 11.
- **Critère (2) tenu** : l'écart de population va contre som2 sur **une seule** seed (314 : −5) ; pour som2 sur 11, 1337,
  42 (médiane des tirages 65 contre 59,5), 7, 777 ; égal sur 2024 et 99.
- **Prédiction tenue** : froid 42 a faim dans les deux variantes (main 4 tirages sur 4, som2 2 sur 4) : **la fragilité de
  froid 42 est dans `main`**, pas dans SOM-2. 
- **Fiches** (morts de faim contre adultes vivants du même run) : 39-40 % des morts de faim sont des **femmes
  enceintes** ; ils meurent à **1,6-1,8 km du camp** ; réserves au j200 égales aux vivants. La prédiction « plus
  d'heures d'abri » n'est **pas jugeable** : les heures sont cumulées sur une vie plus courte (biais de durée ; il
  faudrait des taux par jour vécu). Voisin à ouvrir (hors SOM) : la faim des femmes enceintes loin du camp en hiver.
- **Seed 99** : éteinte dans les deux variantes, surtout de froid avant j226 : FRD.
**Décision (critère écrit avant, tenu) : som2 est fusionné dans `main`.**

## Débat (2026-11-20, nuit, contre-lecture de la fusion) — réponses
Pas de retour en arrière demandé (population et morts de faim totales penchent vers som2 : 57 sur `main` contre 37).
1. *Le critère (1) ne tient qu'à la pondération par run ; à la seed (comme le (2)), som2 a faim sur 4 seeds sur 8 contre
   3.* **Retenu** : (1) est tenu **par run seulement**, écrit ici ; série complémentaire : 314 et 777 à 4 tirages (j130,
   j135, j140, j145) dans les deux variantes ; seuil écrit avant : som2 n'a pas de morts de faim dans plus de tirages
   que `main`, sur l'ensemble 314 + 777.
2. *Réserves au j200 saturées (réserve pleine pour tous) : pas une information ; c'est une famine du clan entier.*
   **Retenu** : la phrase « réserves égales aux vivants » est retirée.
3. *« Femmes enceintes loin du camp » ne tient pas : toutes les femmes mortes de faim étaient enceintes mais la majorité
   des morts sont des hommes ; vivants relevés au printemps, morts en hiver.* **Retenu** : le voisin est
   **l'effondrement des vivres du clan en hiver**, pas la grossesse ; coupe des vivants aux dates des morts à faire.
4. *« Hors SOM » prématuré.* **Vérifié** (`alim.csv`, j220-255, heures de cueillette par jour, `main` / som2) : froid 42
   46 / 78, 69 / 64, 96 / 66, 165 / 182 ; 314 **187 / 70** ; 777 52 / 77 ; 7 35 / 48. Aucun sens commun ; seule 314
   (faim sous som2 seulement) montre som2 cueillant bien moins. Non tranché ; la série 314 tirages en dira plus.
5. *L'endormissement ~2 h trop tard donne ~2 h d'activité de plus le soir d'hiver.* **Prédiction écrite pour le
   correctif de l'horloge** : avancer l'endormissement de 2 h peut faire revenir la faim d'hiver de froid 42 ; elle sera
   un seuil de ce correctif.
6. *Exploration, expéditions, coût par tick promis avant la fusion, non relevés.* **Retenu** : coût par tick dans le
   profil P9 (en cours, la machine de déploiement est chargée par la session web : à refaire au calme) ; exploration et
   expéditions par `acceptation` 3 ans.
7. *Un seul hiver.* **Retenu** : `acceptation` 3 ans, 4 seeds × 2 scènes, `main` avant (`8887870`) et après la fusion.
8. *Trois famines à exactement 15 morts.* **Retenu** : composition des clans au premier mort, à lire.
**Point 8 lu** (`out/som2n`, `nm_42_j130`, `nm_42_j140`, `ns_42_j135`) : les 15 morts de faim sont **toutes du même et
seul clan** (clan 0, 53-57 membres au premier mort), hommes 8-11, femmes 4-7, en 17-20 jours (j220-261). La famine
s'arrête quand le clan revient à ~40 : piste, une capacité d'hiver de l'aire du camp (~40 personnes) que froid 42
dépasse quand il ne forme qu'un clan. À mesurer (biomasse et rendement autour du camp) dans le chantier du voisin.

## Série complémentaire 314 et 777 à 4 tirages — mesuré (Pi, 2026-11-20, 19 h 52-21 h 50 ; `out/som2n/`)
| | 314 (j130 / j135 / j140 / j145) | 777 (j130 / j135 / j140 / j145) |
|---|---|---|
| `main` + IDH : pop ; morts de faim | 70 / 66 / 71 / 62 ; 0 / 0 / 0 / 0 | 61 / 55 / 65 / 62 ; 1 / 11 / 0 / 6 |
| som2 : pop ; morts de faim | 71 / 61 / 65 / 73 ; 0 / 2 / 0 / 0 | 71 / 68 / 64 / 55 ; 0 / 4 / 4 / 13 |
- **Seuil écrit avant : échoué d'un tirage** : tirages avec morts de faim, som2 4 sur 8, `main` 3 sur 8 ; morts de faim
  totales 23 contre 18. Population médiane : 314 68 / 68, 777 66 / 61,5.
- Sur l'ensemble des tirages appariés de la nuit (42 ×4, 314 ×4, 777 ×4, 7, 1337, 2024, 11, 99) : runs avec faim
  `main` 8 sur 19, som2 7 sur 19 ; morts de faim 75 contre 60.
**Contre-lecture (2026-11-20, nuit)** : garder la fusion **sous réserve**, l'échec écrit tel quel. Lecture : l'échec
tient en un run (som2 314 j135, 2 morts), déjà vu quand le seuil a été écrit ; sur les 6 tirages neufs, 2 contre 2 ;
un seuil sans marge sur 3 paires discordantes n'avait pas de puissance (non écrit avant : c'est la faute du critère).
Les totaux (60 contre 75 morts) ne sont pas une raison non plus (règle 8, après coup). Défaire donnerait un état jamais
mesuré (IDH, P1, P8 sont venus après). **Suite décidée** : (A) le bruit du modèle contre lui-même — `main` + IDH aux
départs j125, j150, j155, j160 sur 42, 314, 777, comparé aux départs déjà mesurés : fréquence des paires discordantes,
écrite avant toute nouvelle série ; (B) puis une série neuve appariée main/som2 (nouveaux départs, 2 seeds froides
jamais vues) avec un seuil sur les paires discordantes fixé d'après (A), proposé à l'utilisateur ; (C) le mécanisme :
capacité d'hiver de l'aire du camp.

## Acceptation 3 ans, avant (`8887870`) et après la fusion (`db2b597`) — mesuré (Pi, 2026-11-20, nuit ; `out/som2n/acc3_*`)
Population après 3 ans (départ 40 tempéré, 60 froid) : tempéré 58 / 53 / 56 / 62 → **52 / 56 / 57 / 58** ; froid 70 / 78
/ 75 / 76 → **56** / 77 / 77 / 79 (seeds 42 / 7 / 1337 / 2024). Total 528 → 512 (−3 %). Découvertes 11 → 9 ; clans
ayant le feu à la fin 6 sur 13 → 2 sur 9 (moins de clans : les scissions sont plus rares, à relever). Même sens que la
série de fusion : froid 42 pire, le reste dans ±10 %. **Voisin à relever** : SOM-2 réduit le nombre de clans à 3 ans
(13 → 9), ce qui peut porter la famine des clans trop gros (froid 42) et la diffusion du feu.

## (A) Le bruit du modèle contre lui-même — mesuré (Pi, 2026-11-20/21, nuit ; `out/som2n/nm_*_j1{25,50,55,60}`)
`main` + IDH (`ed437b1`), scène froide, 1 an, 8 départs (j125 à j160) ; morts de faim par départ :
- 42 : 0 / 15 / 4 / 15 / 3 / 5 / 24 / 1 (faim 7 sur 8) ; som2 (j130-145) : 3 / 15 / 0 / 0 (2 sur 4) ;
- 314 : 0 ×7, puis **1 à j160** (faim 1 sur 8) ; som2 : 0 / 2 / 0 / 0 (1 sur 4) ;
- 777 : 8 / 1 / 11 / 0 / 6 / 3 / 6 / 12 (faim 7 sur 8) ; som2 : 0 / 4 / 4 / 13 (3 sur 4).
- **Plancher de bruit** : deux départs de `main` sur la même seed diffèrent sur « faim ou pas » dans **25 %** des paires
  (21 sur 84). Fréquence de la faim : `main` 15 sur 24 (62 %), som2 6 sur 12 (50 %).
- **Lecture** : l'échec d'un tirage (4/8 contre 3/8) est dans le bruit ; 314 a faim aussi sur `main`. **La fusion
  tient**, réserve levée sur ce point. Le voisin réel est la famine d'hiver des clans trop gros, présente sur `main`.
- **Seuil proposé pour une série B, s'il en faut une** (à valider par l'utilisateur) : 20 paires `main`/som2 neuves ;
  test de signe sur les paires discordantes (attendues ~10) ; défaire si les paires « faim sous som2 seul » dépassent
  « faim sous `main` seul » d'au moins 6 (p ≈ 0,05).
