# POU — la saison de pousse

Ouvert au registre le 2026-11-02 depuis CAP (**pas encore travaillé** ; prépare le terrain).

## Ce qu'on sait déjà

- La végétation pousse les jours où la température moyenne du jour dépasse 5 °C
  (`climate::grows`, `GROWTH_THRESHOLD_C`), et seulement alors : ni la lumière (durée du jour) ni
  l'eau n'y entrent. Même règle pour le fourrage des troupeaux (`fauna::Rangeland`, CAP 3.1b) et
  la cueillette (`gathering`, D10).
- Conséquences mesurées dans CAP : des forêts tempérées proches du point de référence (seeds 42,
  1337) ne descendent jamais sous 5 °C et **poussent toute l'année** ; leur gibier se pose à
  1,7 fois la capacité du fourrage (niveau fixé par la part d'entretien, non sourcée). Dans le
  réel, une forêt océanique douce ralentit l'hiver (lumière, durée du jour).
- Scènes de référence (`cap_scene`, CAP, 2026-11-03) : la scène tempérée de seed 42 pousse 360 jours sur 49/49 mailles à 8 km du foyer ; seed 1337, 29/49 ; les autres scènes ont un hiver (154-284 jours de pousse).
- La savane pousse toute l'année faute de saison sèche (voir **PLU**).

## Ce qu'il faudra faire

Lecture : la saison de pousse réelle par biome (température, photopériode, eau), contre la règle
des 5 °C. Dépend de **PLU** pour l'eau.

## POU-1 — la pousse suit la chaleur du jour (ouvert le 2026-11-16, depuis ANO)

**Décision de l'utilisateur (2026-11-16, ANO §13 point 2)** : avant le banc d'ANO, la pousse du jour
cesse d'être « tout ou rien » au-dessus de 5 °C ; chaque jour pèse selon sa chaleur au-dessus du
seuil (degrés-jours), pour le fourrage, la cueillette et la repousse des tuiles ; la production
annuelle reste la NPP en moyenne. Chantier à part, mesuré seul (il change le témoin sans anomalie).

### Sources (sourceur, 2026-11-16 ; détail dans `../SOURCES.md`)
- Base : 4 °C (ray-grass, Peacock 1975, de seconde main ; ModVege, Jouven et al. 2006, `t_0`) ; 0 °C
  pour l'élongation foliaire mesurée (Nagelmüller et al. 2016, lu en entier), linéaire de 5 à 15 °C.
- Forme (ModVege, documentation de deux implémentations lue en entier) : nulle sous 4 °C, linéaire
  de 4 à 10 °C, plateau de 10 à 20 °C, décroissante jusqu'à 0 à 35-40 °C ; entrée = moyenne des 10
  derniers jours. Hunt & Halligan 1981 : maximum vers 20 °C (seconde main).
- Courbes réelles (kg MS/ha/j) : Angleterre (AHDB) janv. 0, févr. 5, mars 10, avr. 25, mai 45, juin 30,
  juil. 20 ; Irlande (PastureBase) pic de mai 75, décembre-janvier 3 à 8. Seconde main.
- La lumière limite la pousse d'hiver (Frontiers 2016, qualitatif) ; ModVege multiplie la
  température par le rayonnement reçu.

### Ce que les chiffres disent (calcul, `scripts/ano/lum.py`)
Pousse relative à mai, Irlande 52° N (températures mensuelles approchées, non sourcées) :

| mois | réel (Irlande, Angleterre) | chaleur seule (ModVege) | lumière × chaleur |
|---|---|---|---|
| déc.-janv. | 0,04-0,1 ; 0 | 0,25-0,33 | 0,05 |
| févr. | ; 0,11 | 0,30 | 0,10 |
| mars | ; 0,22 | 0,50 | 0,27 |
| avr. | ; 0,55 | 0,75 | 0,60 |

**La chaleur seule fait pousser l'hiver 3 à 6 fois trop** ; la lumière (insolation hors atmosphère,
fonction de la latitude et de la date : de l'astronomie, pas un réglage) multipliée par la chaleur
retombe sur les courbes réelles. L'été réel baisse après mai (sécheresse, montaison) : hors de
portée (PLU). Question reposée à l'utilisateur.

**Décisions de l'utilisateur (2026-11-16)** : **lumière × chaleur** ; **seuil gardé à 5 °C** (la
forme d'abord ; le seuil fixe aussi la saison moyenne, donc les naissances).

### Code (2026-11-16)
- `climate::insolation(lat, t)` : ensoleillement du jour hors atmosphère (FAO-56 éq. 21, unités
  relatives, même déclinaison que la lumière de MAR-1) ; `growth_response(T)` : trapèze 5 → 10 °C,
  plein jusqu'à 20 °C, nul à 40 °C ; `expected_growth_response(m, σ)` : son espérance sous la loi
  normale de l'anomalie (somme de rampes, forme fermée).
- `Climate::growth_weight(T moy, x, y, jour)` = insolation × réponse ; `expected_annual_growth_weight`
  = somme attendue sur l'année. Le fourrage (`fauna::Rangeland`) et la cueillette (`gathering`)
  produisent chaque jour NPP × poids / somme attendue (remplace « NPP / jours de pousse » les jours
  au-dessus de 5 °C). `grows_on_average` (saison moyenne : naissances, saison continue) inchangé.
- **POU-1b, laissé** : la repousse des tuiles (`ecology`) est une logistique à taux fixe sans NPP à
  répartir, rattrapée sur plusieurs jours avec la porte du jour d'arrivée ; elle reste « tout ou rien ».
- Tests : `climate::un_hiver_doux_pousse_peu` (lieu du carré forêt 42 : pousse déc.-févr. / mai-juil.
  < 0,2 ; réel Irlande 0,04-0,1) — **porte binaire : 0,651, rouge** ; nouveau : vert.
  `gathering::les_poids_de_pousse_attendus_sont_ceux_qu_on_compte` (deux compteurs, 40 ans) : attendus
  190,0 / 208,8 / 120,6 / 267,9 contre comptés 191,4 / 207,3 / 121,0 / 267,5.
  `fauna::ano_tests::l_anomalie_garde_la_npp_en_moyenne` : 0,998 et 0,994.
- Les bouts de fourchette : la température d'annulation (35-40 °C) ne joue pas en forêt tempérée ;
  le seuil est gardé ; la lumière est de l'astronomie. Le banc tourne donc sur une seule valeur.

### Banc POU-1 — prédictions (écrites avant, 2026-11-16)

Régime : `cap_nature <seed> foret 20 … 16 boite` (cerf, loups, boîte ×4, départ j135), seeds 42, 7,
1337, 2024, ans 11-20, lecture `rep.py 10 20` ; Pi. **Témoin** `ano-neutre` (`5a375d7` : ANO × 0,
porte binaire) ; **variante** `pou1-neutre` (`637297e` : POU-1, ANO × 0). Un seul changement : la
forme de la pousse. Témoin d'abord vérifié au bit près contre `7ae9049` (1 an, seed 42).

Calcul pur (`scripts/ano/pou.py`) : sur un carré sans hiver moyen (seed 42, 16,5 °C),
la pousse de décembre-février passe de 25 % à 8 % de la NPP, le stock sur pied non brouté d'hiver de
−13 % ; sur un carré à hiver (seed 7, 9,3 °C), la pousse d'hiver est déjà nulle, stock −4 %.

- **P1, carrés sans hiver moyen** (42 ; 1337 et 2024 à classer avant la lecture, par leurs jours de
  pousse de saison moyenne) : faim des adultes en hausse **au-delà du plancher** (+3,4 points) et
  densité en baisse au-delà de −14 %. Réfuté si les deux restent dans le plancher : l'hiver doux
  n'était pas ce qui tenait le cerf.
- **P2, carrés à hiver** (7) : densité et faim dans le plancher (la pousse d'hiver y était déjà nulle ;
  seules les intersaisons bougent).
- Seuils : plancher de REP (densité ±14 %, faim des adultes ±3,4 points, écart des mères ±4 points).

### Pré-mortem (contradicteur, second et dernier tour sur ANO/POU, 2026-11-16) et réponses

1. *L'effet prévu est dans le plancher ; calculer une taille sous broutage avant le banc.* **Fait**
   (`scripts/ano/pou_broute.py` : stock jour par jour, persistance τ, demande fixe ; demande la plus
   forte jamais rationnée, en part de la NPP annuelle) :

   | carré | τ 150 j | τ 300 j (modèle) | τ 450 j |
   |---|---|---|---|
   | forêt 42 (sans hiver) | 1,000 → 0,745 (−25 %) | 1,000 → 0,870 (**−13 %**) | 1,000 → 0,913 (−9 %) |
   | forêt 7 (à hiver) | 0,567 → 0,518 (−9 %) | 0,778 → 0,743 (**−4 %**) | 0,852 → 0,827 (−3 %) |

   **Prédiction révisée : la densité du cerf ne sortira pas du plancher (±14 %)** ; le banc cerf de
   20 ans ne tranche pas l'effet sur la densité et n'est pas lancé pour cela. La taille dépend de la
   persistance du fourrage (choix non sourcé pour la forêt, point 8). POU-1 se justifie par le
   mécanisme (règle 11-B3 : la porte binaire fait pousser l'hiver doux 3 à 6 fois trop contre les
   courbes réelles ; le test le démontre) ; le banc mesurerait l'impact, pas l'existence.
2. *P1 sur une seule seed, plancher d'une seule paire.* Accepté ; sans objet si le banc densité
   n'est pas lancé.
3. *La faim des adultes est à somme nulle (REP).* Accepté.
4. *Les naissances tombent quand la pousse est presque nulle.* **Mesuré** : sur la seed 7, la pousse
   des 30 jours qui suivent le reverdissement moyen (jour 65) passe de **13,0 % à 4,8 %** de la NPP.
   Le défaut est antérieur (le cerf réel met bas fin mai-juin, bien après le passage des 5 °C) : la
   porte binaire le masquait en donnant la pleine ration dès le premier jour. Question posée à
   l'utilisateur.
5. *Le test tourne avec ANO à 1, le banc à 0.* Juste : à σ = 0, la porte binaire donne 1,0 (encore
   plus rouge). Le test reste sur `main` (ANO à 1).
6. *Tropiques et steppes chaudes : courbe d'herbe tempérée.* Accepté, écart écrit : au-dessus de
   20 °C la répartition dans l'année change (le total est gardé) ; à sourcer avec PLU.
7. *La cueillette humaine change aussi ; relancer l'acceptation.* Accepté : `acceptation 1 135` 4
   seeds, POU-1 contre témoin.
8. *Le fourrage de forêt n'est pas de l'herbe ; la persistance de 300 j décide de la taille.*
   Accepté, écart écrit (tableau du point 1).

### POU-1 — mesuré et clos (2026-11-16)
Acceptation 1 an (Pi ; `pou1-neutre` `637297e` contre `ano-neutre` `5a375d7`, ANO × 0 dans les deux) :
survie, morts et naissances identiques sur les 8 runs ; « affamé » +3 points sur tempéré 42 et 1337
(les deux foyers sans hiver), ±1 ailleurs : **prédiction tenue**. Le banc cerf de 20 ans n'est pas
lancé (effet prédit −13 % / −4 %, sous le plancher de ±14 %). POU-1 est sur `main` (`23e1fb5` et
suivants). Ce que j'ai pu manquer : la forme est celle d'une herbe tempérée (tropiques, steppes
chaudes : répartition dans l'année à sourcer) ; le fourrage de forêt (rameaux) a une dormance réglée
par le jour ; la persistance du fourrage (300 j, non sourcée en forêt) décide de la taille de l'effet ;
la mise bas tombe désormais dans un creux de pousse (MBA) ; la repousse des tuiles reste binaire (POU-1b).
