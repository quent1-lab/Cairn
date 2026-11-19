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
