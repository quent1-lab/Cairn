# IDH — l'idée se tire sur les heures éveillées, pas à minuit

Ouvert le 2026-11-20 (décision de l'utilisateur, après le débat sur SOM-2 : `../../humain/corps/chantiers/SOM.md`).
**Porte B** : défaut par construction, lu dans le code. `tech::insight` ne tourne qu'**une fois par jour, au tick de
minuit**, et lit l'état de chaque adulte à cet instant (faim, soif, froid, fatigue < seuils) ; un dormeur peut y avoir
une idée. Le « temps de cerveau » du BRIEF (§5.2) est une durée vécue, pas un instant de l'horloge du jeu. Sur la
branche `som2`, où tous dorment à minuit, plus aucune idée ne naît (SOM-2 mesuré).

## Conception (mesurée sur `main` d'abord, puis reportée sur `som2`)
- Le tirage devient **horaire** : chaque heure, chaque adulte **éveillé** (activité ≠ sommeil) qui a le temps de penser
  (mêmes portes) tire avec **p = BASE_INSIGHT_PER_DAY / 24** × curiosité × compétence × pression. Conversion d'unité :
  aucune constante choisie d'après le résultat. La pression du clan reste mesurée chaque jour.
- Un dormeur n'a pas d'idée (**choix** ; l'autre bout — le sommeil favorise l'idée soudaine, Wagner 2004 — est à sourcer).
- Limite écrite : `BASE_INSIGHT_PER_DAY` est, d'après son propre commentaire, réglé pour que le feu touche un clan sur
  trois en 500 ans : un bouton de calibrage contraire à la règle 10. Décision de l'utilisateur (2026-11-20) : gardé ici
  comme limite écrite ; son remplacement par un mécanisme est un chantier à ouvrir.

## Prédictions (écrites avant ; banc `froid` sans ombre, `main` contre IDH, j135, 1 an, 4 seeds × 2 scènes, Pi)
- Le taux d'idées **monte** sur `main` (la porte s'ouvre sur toutes les heures éveillées au confort, pas sur un instant) :
  scène froide, de 6 découvertes (main : 2 / 2 / 1 / 1) à **8-20** ; tempéré (main : 0 partout) reste à 0-2.
- Les découvertes se répartissent sur les heures éveillées (aucune ne tombe en dormant, par construction ; la moitié
  entre 8 h et 20 h).
- Rien d'autre ne bouge : population à ±5 % de `main` (une idée de plus ne change pas un an).
- **Ce qui réfuterait** : un taux inchangé (la porte n'était pas l'instant) ou multiplié par plus de 5 (le taux horaire
  ouvre une voie que la passe de minuit fermait pour une autre raison) ; dans ce cas, on ne règle pas la constante, on
  revient vers l'utilisateur.

## Mesuré (Pi, 2026-11-20, 8 h 34-9 h 05 ; `out/som2/idh_*`, témoin `out/som2/main_*` du même régime)
Régime : `froid` sans ombre, j135, 1 an, 4 seeds × 2 scènes ; `main` `8502f15` contre IDH `9ccec99`.
- **Idées** : froid 2 / 2 / 1 / 1 → **3 / 3 / 1 / 2** (9 contre 6 : prédit 8-20, bas de fourchette ; en hausse ou égal sur
  les 4 seeds) ; tempéré 0 partout → 0 / 0 / 0 / 2 (prédit 0-2). Techniques : froid cuisson 3, feu 3, conservation 3 ;
  tempéré conservation 2.
- **Population** : tempéré identique ; froid 72 / 70 / 70 / 69 contre 77 / 70 / 70 / 69 : seed 42 −6,5 % (4 morts de
  faim, 0 sur `main`), les trois autres identiques. Prédit ±5 % : réfuté sur une seed, non instruit (une découverte
  plus tôt change le cours d'une seed ; à relire si la tendance revient).
- L'heure de chaque découverte n'est pas encore relevée (le banc n'écrit que le jour).
- Sur la branche `som2` (sommeil de Skeldon), IDH rend des idées : froid 2 / 0 / 1 / 1 (0 sans IDH), tempéré 1.
