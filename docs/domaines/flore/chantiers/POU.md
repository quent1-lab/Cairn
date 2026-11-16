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
