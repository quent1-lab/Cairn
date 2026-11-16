# MBA — la date de mise bas

Ouvert au registre le 2026-11-16 depuis POU-1 (`docs/domaines/flore/chantiers/POU.md`, pré-mortem,
point 4). Décision de l'utilisateur : **chantier à part**, POU-1 gardé tel quel. Non commencé.

## Ce qu'on sait
- La mise bas du cerf (`fauna.rs`, `Spring::GreenUp`) et de la meute (`:1554`) se déclenche au
  reverdissement de la **saison moyenne** (passage de la température moyenne au-dessus de 5 °C ;
  décision ANO du 2026-11-16 : la saison moyenne, pas le temps du jour), au moins 300 j après la
  précédente.
- Le cerf réel met bas fin mai-juin (Rùm), bien après ce passage ; la faonnaison tombe au fort de
  la pousse.
- Avant POU-1, la porte binaire donnait la pleine ration dès le jour du reverdissement et masquait
  l'écart. Avec POU-1 (lumière × chaleur), la pousse des 30 jours qui suivent la naissance passe de
  13,0 % à 4,8 % de la NPP (carré forêt de la seed 7, calcul `scripts/ano/pou_broute.py`).

## À faire (méthode `chantier`)
Dates réelles de mise bas par espèce (sourceur) ; mécanisme : photopériode, ou pic de la pousse de
la saison moyenne ; porte du type B.
