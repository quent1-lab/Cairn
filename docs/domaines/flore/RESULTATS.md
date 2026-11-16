# Résultats — Flore — végétation et ce qui se mange

Ce qui est acquis, mesuré : tableau témoin/variante, **régime affiché** (scènes, seeds,
saison, horizon), verdict. Et les acquis négatifs : hypothèses réfutées, corrections
annulées — à ne pas retenter sans raison nouvelle.

## POU-1 — la pousse du jour suit la lumière et la chaleur (clos le 2026-11-16)

Fichier : `chantiers/POU.md`. Commits : `4459def` (code), sur `main` avec `23e1fb5` et suivants.
Sources : `SOURCES.md`.

**Acquis**
- **Courbes réelles contre le modèle** (calcul `scripts/ano/lum.py`, Irlande 52° N, températures
  mensuelles approchées non sourcées ; pousse relative à mai) : la chaleur seule (ModVege) fait pousser
  l'hiver **3 à 6 fois trop** (déc.-janv. 0,25-0,33 contre 0,04-0,1 réel) ; lumière × chaleur retombe
  dessus (0,05 ; févr. 0,10 contre 0,11 ; mars 0,27 contre 0,22 ; avr. 0,60 contre 0,55).
- **Test rouge puis vert** : `climate::un_hiver_doux_pousse_peu` (carré forêt 42, pousse déc.-févr. /
  mai-juil. < 0,2) : porte binaire **0,651, rouge** ; nouveau, vert. Deux compteurs
  (`gathering::les_poids_de_pousse_attendus_sont_ceux_qu_on_compte`, 40 ans) : attendus 190,0 / 208,8 /
  120,6 / 267,9 contre comptés 191,4 / 207,3 / 121,0 / 267,5 ; NPP en moyenne : 0,998 et 0,994.
- **Banc humain** (acceptation 1 an, j135, 4 seeds × tempéré / froid, Pi ; `pou1-neutre` `637297e`
  contre `ano-neutre` `5a375d7`, ANO × 0 dans les deux ; régime détaillé dans `../monde/RESULTATS.md`) :
  survie, morts et naissances **identiques sur 8 runs** ; part « affamé » **+3 points** sur tempéré 42
  (33 → 36 %) et 1337 (36 → 39 %), ±1 ailleurs. **Prédiction tenue** (hausse sur les deux foyers sans
  hiver, vivants 8/8).
- **Effet prédit sur le cerf** (calcul pur, `scripts/ano/pou_broute.py`, stock jour par jour, persistance
  τ, demande fixe) : fourrage sur pied d'hiver, carré forêt 42 (sans hiver) −25 % (τ 150 j), **−13 %**
  (τ 300 j, modèle), −9 % (τ 450 j) ; forêt 7 (à hiver) −9 %, **−4 %**, −3 %. Sous le plancher de REP
  (densité ±14 %) : **le banc cerf de 20 ans n'est pas lancé** ; il ne trancherait pas l'effet sur la
  densité. POU-1 se justifie par le mécanisme (règle 11-B3).

**Mesuré à côté** : sur la seed 7, la pousse des 30 jours qui suivent le reverdissement moyen (jour 65)
passe de 13,0 % à 4,8 % de la NPP (`scripts/ano/pou_broute.py`) : la mise bas tombe dans un creux de
pousse, défaut antérieur masqué par la porte binaire ; voir MBA (`../faune/chantiers/MBA.md`).

**Limites** : forme d'une herbe tempérée (tropiques et steppes chaudes : répartition dans l'année à
sourcer avec PLU ; l'été réel baisse après mai, hors de portée) ; fourrage de forêt (rameaux) à dormance
réglée par le jour ; persistance du fourrage (300 j) non sourcée en forêt, elle décide de la taille de
l'effet ; **POU-1b laissé** : la repousse des tuiles (`ecology`) reste « tout ou rien » ; seuil gardé à
5 °C (décision de l'utilisateur) ; les bouts de fourchette ne jouent pas (la température d'annulation de
35-40 °C ne compte pas en forêt tempérée) : le banc tourne sur une seule valeur.
