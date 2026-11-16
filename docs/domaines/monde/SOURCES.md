# Sources — Monde — terrain, climat, lumière, météo, eau

Chiffres réels, pour **juger** le modèle, jamais pour régler une constante (règle 10).
Une ligne par chiffre : valeur et unité · population, âge, contexte · lien · date · trouvé
par (moi, sous-agent `sourceur`) · lu en entier ou de seconde main.

## Variabilité de la température (ANO, 2026-11-16)

Calculés par moi sur des séries publiques (`scripts/ano/`), 1901-2000, tendance linéaire retirée.
Séries : Angleterre centrale (HadCET, Met Office, mensuelle et journalière, une région ~300 km) ;
Berkeley Earth, moyennes nationales mensuelles (Allemagne, Pologne, Suède, Finlande ; Canada et
Russie lissés par leur taille, à lire comme bornes basses). Lu en entier (calcul direct).

- σ de la moyenne d'hiver (DJF) d'une année à l'autre : 1,24 (Angleterre) · 1,82 (Allemagne) ·
  2,15 (Pologne) · 2,28 (Suède) · 2,61 °C (Finlande). Rapportée à la demi-amplitude saisonnière
  locale (6,1 · 8,9 · 10,9 · 11,5 · 13,1 °C) : **0,20 dans les cinq**.
- σ de la moyenne d'été (JJA) : 0,76-0,99 °C ; rapportée à la demi-amplitude : 0,07-0,13.
- σ de la moyenne annuelle : 0,49-1,03 °C.
- Autocorrélation d'une année à l'autre de la moyenne annuelle : 0,11-0,21 (Canada, Russie :
  0,03-0,10) ; de l'hiver : 0,10-0,18 ; de l'été : ≈ 0. Erreur type ≈ 0,1 (100 ans).
- Anomalie mensuelle : σ 1,33-2,41 °C ; autocorrélation à 1, 2, 3 mois : 0,22-0,37 · 0,07-0,15 ·
  0,02-0,10.
- Anomalie journalière (Angleterre centrale, climatologie lissée sur 31 j) : σ 2,67 °C (hiver
  3,22 · printemps 2,58 · été 2,25 · automne 2,53) ; autocorrélation à 1, 2, 3, 5, 7, 10, 15,
  30, 60 jours : 0,80 · 0,59 · 0,44 · 0,27 · 0,19 · 0,13 · 0,07 · 0,05 · 0,03 ; à 365 j : 0,00.
- Corrélation des anomalies entre régions (annuelle · hiver · été · mensuelle) : 520 km 0,93 ·
  0,95 · 0,78 · 0,88 ; 900 km 0,81 · 0,86 · 0,72 · 0,76 ; 1000-1100 km 0,71-0,75 · 0,59-0,60 ·
  0,44-0,53 · 0,51-0,53 ; 1400-1500 km 0,65-0,70 · 0,53-0,77 · 0,28-0,38 · 0,39-0,54 ; 1900 km
  0,57 · 0,52 · 0,16 · 0,30. Moyennes de régions : les corrélations ponctuelles sont un peu plus
  basses.
- De seconde main (sourceur) : Hansen & Lebedeff 1987 (JGR 92:13345), corrélation 0,5 à 1200 km
  aux latitudes moyennes et hautes, via https://skepticalscience.com/OfAveragesAndAnomalies_pt_1B.html ;
  Moscou DJF 1949-2017 σ 2,4 °C (Zyulyaeva et al. 2019, JGR Atmos, extrait).
- Anomalie journalière, stations continentales (GHCN-Daily, NOAA, 1960-2020, climatologie lissée
  31 j, détendancée ; `scripts/ano/ghcn.py`) — demi-amplitude · σ hiver (DJF) · σ été (JJA), en °C
  et en part de la demi-amplitude : Varsovie-Okęcie 10,7 · 5,21 (0,49) · 3,23 (0,30) ; Helsinki
  11,6 · 5,75 (0,50) · 2,83 (0,24) ; Rheinfelden 9,4 · 4,09 (0,43) · 3,18 (0,34) ; Moscou 13,6 ·
  6,36 (0,47) · 3,45 (0,25). Autocorrélation à 1, 5, 10, 30 j : 0,80-0,82 · 0,28-0,38 · 0,11-0,21 ·
  0,00-0,09. Avec l'Angleterre centrale (0,52 · 0,36) : **hiver 0,43-0,52, été 0,24-0,36**.
