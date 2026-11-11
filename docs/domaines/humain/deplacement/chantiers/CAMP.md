# CAMP — le camp suit la bande (aparté ouvert le 2026-11-11, décision de l'utilisateur)

Origine : L50-H, tempéré 1337 (`docs/domaines/faune/chantiers/L50.md`, « Relance tracée » et « Aparté ») —
un camp levé vers un lieu à 15 km que la marche n'atteint pas (A* borné à ~900 m de détour) ; la bande
marche sur place à 600 m de l'eau, ne peut ni rejoindre le camp ni le lever (aucune heure passée au camp),
et meurt (cause enregistrée : soif). Défaut par construction, trois pièces : camp non vérifié atteignable,
marche bloquée vers le camp sans apprentissage, camp impossible à remettre en cause.

Référence : une bande ne pose pas son camp à distance pour le rejoindre ensuite ; le camp est là où elle
dort. **Décision de l'utilisateur (2026-11-11)** : « le camp suit la bande », parmi trois options (apprendre
du blocage comme pour les sources ; vérifier un chemin complet avant de choisir).

## Le changement (`camp.rs`, `brain.rs`, `social.rs`)

- Lever le camp (`camp::lift`) ne fait plus sauter `Clan::home` : le registre du camp note le lieu choisi
  et la distance qui l'en sépare (`CampLedger::heading`).
- En chemin, le retour au clan vise le lieu choisi (`ClanView::heading`).
- Chaque nuit du trajet (`camp::settle_on_the_way`), le camp est posé à la médiane des positions des adultes ;
  à moins du rayon de résidence (4,5 km) du lieu choisi, il y est posé (arrivée) ; si la nuit n'est pas plus
  proche du lieu choisi que la précédente, la bande s'installe où elle est (abandon). Pas de décision de
  lever le camp pendant le trajet.
- Choix non sourcés : la médiane des adultes comme « là où elle dort » ; « une journée sans rapprochement »
  comme signe que la marche n'atteint pas le lieu.

## Test rouge

`un_camp_hors_d_atteinte_ne_lie_pas_la_bande` (`sim.rs`) : seed 1337, 8 adultes liés à (723 115 ; 937 397),
camp levé vers (718 597 ; 943 305) (le cas réel). Grandeur : distance médiane bande ↔ camp après 10 jours.
**Vu rouge** sur le code d'avant : 15,5 km. Vert après le changement (≤ 4,5 km).

## Prédictions (écrites avant la mesure)

Régime : `longue` 5 ans, tempéré et froid × seeds 42, 7, 1337, 2024, départ j135, Pi ; témoin = binaire
`out/bin/l50h/` (code de `bcb8ca5`), variante = ce changement ; et tempéré 1337 sur 25 ans (le cas réel).
1. **Tempéré 1337, 25 ans** : pas d'effondrement de l'an 22 — aucune fenêtre de 30 jours avec plus de 5 morts
   d'adultes par la soif ; population à l'an 25 au-dessus de 30 (témoin : 6).
2. **8 runs × 5 ans** : population à l'an 5 à ±15 % du témoin en médiane ; morts de soif d'adultes pas plus
   nombreuses que le témoin (somme sur 8 runs) ; levées de camp par an à ±30 % du témoin.
3. Distance de chaque levée (`camps.csv`) : inchangée en médiane (±20 %), puisque le choix du lieu ne change pas.
**Réfuteraient** : un effondrement en tempéré 1337 ; une population à l'an 5 en baisse de plus de 15 % en
médiane ; des morts de soif d'adultes en hausse.
**Non couvert** : la part des trajets qui finissent par un abandon et leur durée (non relevées) ; les bandes
qui se dispersent en chemin (la médiane peut tomber entre deux groupes).

## Mesuré (Pi, variante `0889e05` = `out/bin/camp/`, `out/camp/`, `out/camp/compare.py` ; témoin : les 5 premières années des runs L50-H, binaire `out/bin/l50h/`, même Pi, trajectoires déterministes)

| run (an 5) | population t → v | morts de soif d'adultes | morts de soif, tous âges | levées par an | km par levée |
|---|---|---|---|---|---|
| tempéré 42 | 67 → 63 | 0 → 0 | 0 → 0 | 55 → 45 | 4,9 → 5,0 |
| tempéré 7 | 58 → 53 | 0 → 0 | 0 → 1 | 84 → 101 | 6,2 → 6,4 |
| tempéré 1337 | 64 → 57 | 0 → 0 | 0 → 1 | 46 → 38 | 4,9 → 4,8 |
| tempéré 2024 | 70 → 65 | 0 → 0 | 0 → 1 | 140 → 159 | 5,5 → 5,9 |
| froid 42 | 64 → 95 | 0 → 0 | 3 → 0 | 106 → 191 | 5,5 → 6,0 |
| froid 7 | 64 → 87 | 0 → 0 | 3 → 1 | 106 → 92 | 5,8 → 6,8 |
| froid 1337 | 83 → 84 | 0 → 0 | 4 → 5 | 21 → 29 | 4,9 → 5,0 |
| froid 2024 | 72 → 75 | 0 → 0 | 8 → 4 | 101 → 113 | 5,9 → 5,6 |

Tempéré 1337 sur 25 ans (le cas réel) : population à l'an 20 / 22 / 25 : **65 / 72 / 66** (témoin 74 / 25 / 6) ;
morts de soif d'adultes : **0** (témoin 31, dont 16 dans un même mois).

**Verdict.**
1. Pas d'effondrement en tempéré 1337 : **tenue** (66 humains à l'an 25, aucune mort de soif d'adulte).
2. Population à l'an 5 à ±15 % du témoin en médiane : **tenue** (65,5 → 69, +5 %). Mais pas run par run :
   tempéré −6 à −11 % (4 sur 4 en baisse), froid 42 et 7 +48 % et +36 %. Morts de soif d'adultes : **tenue**
   (0 → 0) ; tous âges 18 → 13. Levées par an à ±30 % : **réfutée sur 2 runs sur 8** (froid 42 +80 %, froid
   1337 +36 %).
3. Distance par levée inchangée (±20 %) : **tenue** (−5 à +17 %).

**Ce que j'ai pu manquer.** Une trajectoire chaotique diverge dès le premier changement : les écarts run par run
(froid 42 +48 %) ne sont pas attribuables au mécanisme sans plus de seeds ; le signe constant en tempéré
(−6 à −11 %, 4 sur 4) est le seul indice d'un effet, à revoir sur un horizon plus long. La part des trajets
finis par un abandon et leur durée ne sont pas relevées. Le nombre de levées du témoin lui-même (21 à 159 par
an, un camp tous les 2 à 17 jours ; Batek : 8,2 jours par camp, ~44 par an) est un voisin à regarder, hors de
ce changement.
