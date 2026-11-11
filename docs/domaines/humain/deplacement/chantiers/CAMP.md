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
