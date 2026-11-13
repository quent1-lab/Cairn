# REP — la reproduction du cerf selon sa condition

Passé à la porte le 2026-11-13 (règle 11, type B). Point de départ : L50 (`L50.md`, contre-lecture,
point 4) : au plateau, le gibier est tenu par une faim de fin d'hiver qui tue 15-20 % des adultes par an ;
Rùm, tenu par sa nourriture et sans prédateur, régule par la reproduction (~3 %/an de morts d'adultes).

## Lecture du code (`67aaa11`)

`herd_life_tick` (`crates/sim/src/fauna.rs`, l. 1142-1218) : au rut, une part `c` des subadultes mûrit,
et les adultes conçoivent `adultes × 0,45 × c`. La reproduction répond donc deux fois, **linéairement**,
aux réserves du jour du rut ; la faim tue les adultes sous `c` = 0,2 et les jeunes sous 0,5. Aucun seuil :
une biche à 0,8 de réserves conçoit à 80 % du taux d'une biche grasse.

## Porte, type B

1. **Phénomène réel et sourcé ; écart mesuré** — **passe.** Rùm : à forte densité, première mise bas
   retardée de 3 à 4 ans, fécondité et survie d'hiver des faons en baisse (`SOURCES.md`, « Domaine vital
   et densité »). Albon, Mitchell & Staines 1983 : à forte densité, les biches conçoivent à un poids plus
   élevé, les allaitantes plus touchées. Mesuré sur L50 (`out/l50/*.csv`, code de L50, ans 30-49,
   colonne `greenup_c`) : condition au rut moyenne **0,83-0,93 en forêt** (min annuel 0,66-0,84),
   0,84-0,96 en taïga. La reproduction ne freine que de 7 à 17 % par facteur (≈ 15-30 % sur les
   naissances), pendant que la faim de fin d'hiver tue les adultes : le canal de Rùm est presque fermé.
2. **Entrées sourcées en fourchette** — **ne passe pas.** L'entrée du correctif est la forme de la courbe
   « réserves → conception » (et « réserves → maturation ») : un seuil, une pente. `sourceur`
   (2026-11-13) : aucune courbe poids → gestation de biches sauvages, aucun taux de Rùm à deux densités,
   aucun poids seuil, aucune perte de poids d'hiver de biches sauvages pour relier poids et réserves
   `c`. Seuls chiffres : élevage néo-zélandais (gestation 52 % à 60 kg, 90 % à 105 kg ; puberté à 65 kg,
   65-70 % du poids adulte), hors régime (biches nourries) et sans passage du poids à `c`.
3. **Contre le statu quo** — non jugeable sans 2 : on ne sait pas si la droite `c` sort d'une fourchette
   qu'on n'a pas.

**Verdict : la porte ne passe pas** (condition 2). Pistes de sources non lues : Clutton-Brock, Major &
Guinness 1985 ; Clutton-Brock, Albon & Guinness 1987-1988 ; Guinness, Clutton-Brock & Albon 1978
(survie des faons 1971-1976) ; Coulson et al. 1997 (PDF d'Édimbourg) ; Loison & Langvatn 1998 (Norvège) ;
le livre de 1982 (Clutton-Brock, Guinness & Albon).

## Ce que j'ai pu manquer

- La réponse de la reproduction dépend autant de **quand** on lit `c` que de la courbe : au rut, après la
  recharge d'été, les réserves sont hautes même là où l'hiver tue. Si le creux d'hiver et le rut ne se
  voient pas, aucune courbe au rut ne régulera ; le mécanisme manquant pourrait être la **survie d'hiver
  des faons** (premier tué à Rùm après la fécondité), que le modèle lie au même `c` de troupeau que les
  adultes (seuils 0,5 et 0,2).
- Âge à la première mise bas : 2 ans dans le modèle repu (test `repus_les_cerfs…`), 3 ans en général à
  Rùm (habitat pauvre) ; non comparé au plateau de L50, où une part `c` ≈ 0,85 des subadultes mûrit.

## Décision de l'utilisateur (2026-11-13)

Un second tour de `sourceur` ; s'il ne trouve rien, faire le chantier quand même, sur des valeurs
cohérentes simulées aux deux bouts, et tester. Second tour : rien sur la courbe poids → conception ;
seule source lue, Coulson et al. 1997 (`SOURCES.md`) : survie du premier hiver des faons de Rùm 69 %,
0,90-0,92 à faible densité locale contre 0,46-0,66 à forte ; c'est elle, d'après les auteurs, qui régule.

## Témoin (L50, `out/l50/*.csv`, code de `bcb8ca5`, ans 30-48, médianes annuelles, hors prédation)

| run | faim des adultes %/an | fond adultes | faim des faons % | fond faons | faons au pic / adulte | condition au rut |
|---|---|---|---|---|---|---|
| forêt 1337 | 9,6 | 3,0 | 15,5 | 8,2 | 0,34 | 0,87 |
| forêt 2024 | 12,3 | 3,0 | 31,3 | 7,9 | 0,32 | 0,85 |
| forêt 42 | 7,9 | 3,0 | 34,8 | 7,9 | 0,33 | 0,83 |
| forêt 7 | 12,5 | 3,0 | 27,2 | 8,3 | 0,35 | 0,93 |
| taïga 1337 | 12,8 | 3,0 | 19,0 | 8,3 | 0,37 | 0,96 |
| taïga 2024 | 9,3 | 3,7 | 20,9 | 8,5 | 0,36 | 0,84 |
| taïga 42 | 17,2 | 3,1 | 26,7 | 8,6 | 0,36 | 0,92 |
| taïga 7 | 16,1 | 3,9 | 23,6 | 8,4 | 0,33 | 0,90 |

(Faons au pic rapportés aux adultes et subadultes ; plafond du modèle 0,45. Taïga : cerf et renne mêlés.)

**Lecture.** La survie du premier hiver des faons du modèle (57-76 % hors loups) est **dans** la
fourchette de Rùm (46-92 %) : le canal de Coulson existe déjà. Ce qui sort, c'est la **faim des
adultes** : 8-17 %/an contre ~3 % de morts toutes causes à Rùm. La reproduction ne réduit pas la
dépense des mères : **le code n'a pas de coût de la lactation** (`fauna.rs` : l'entretien du troupeau
ne dépend pas des faons ; `grep lact` vide). À Rùm, c'est le lien : les biches qui ont allaité
(« milk hinds ») sont maigres à l'automne et conçoivent moins (Albon 1983, qualitatif) ; une biche
qui perd son faon garde ses réserves et passe l'hiver.

## Trois mécanismes possibles (un seul à la fois)

1. **Une courbe de conception à seuil** au rut. Au rut, la condition est à 0,83-0,93 : une courbe
   « cohérente » (seuil entre 0,5 et 0,7) n'y change rien ; seule une courbe raide vers 0,85-0,9 agirait,
   et ce serait régler la courbe sur le résultat (règle 10). Prédiction : effet faible.
2. **Le coût de la lactation** (mécanisme absent par construction, type B) : une mère qui allaite
   dépense plus de juin à l'automne, arrive maigre au rut et conçoit moins, alors qu'une mère qui a perdu
   son faon se refait. La boucle de Rùm sort de l'usage (règle 10) au lieu d'une courbe posée. Entrée :
   le surcoût d'énergie de la lactation de la biche, à sourcer (l'élevage de cerfs le documente bien).
3. **Les réserves des faons à part** de celles du troupeau. Le canal existe déjà en ordre de
   grandeur ; il n'explique pas la faim des adultes.

**Recommandation** : 2, la lactation, puis la courbe de conception seulement si la boucle ne suffit pas.
