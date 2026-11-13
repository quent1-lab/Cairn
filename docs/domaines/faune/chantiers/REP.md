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
