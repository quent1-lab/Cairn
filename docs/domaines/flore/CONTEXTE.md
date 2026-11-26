# Flore — végétation et ce qui se mange

Ce que le code fait aujourd'hui dans ce domaine, la référence (BRIEF ou réalité) et les
décisions de l'utilisateur. Lu dans le code, tenu à jour à chaque jalon.

## Modules
- ecology (repousse)
- gathering (stock comestible par maille ; poids de pousse et jours attendus, POU-1)
- climate (`growth_weight`, `insolation`, `growth_response` : voir `../monde/CONTEXTE.md` ; HER : `day_temperature`, `growth_weight_at`, la température du jour que lisent la pousse et la perte du fourrage)
- fauna (domaine faune) : la **perte du fourrage sur pied à deux vitesses** (HER, 2026-11-26) : `forage_keep`, `FORAGE_PERSISTENCE_WARM_DAYS` = 180 j (jours au-dessus de `GROWTH_THRESHOLD_C`) et `FORAGE_PERSISTENCE_COLD_DAYS` = 600 j ; `Rangeland::cold_days` (observation)

## Référence
- BRIEF : (citer la section)
- Réalité : voir `SOURCES.md`

## Décisions de l'utilisateur
(datées, les plus récentes en bas)
- 2026-11-16 (POU-1) : la pousse du jour suit **lumière × chaleur** (la chaleur seule fait pousser l'hiver 3 à 6 fois trop) ; **seuil gardé à 5 °C** (la forme d'abord ; le seuil fixe aussi la saison moyenne, donc les naissances). Détail : `chantiers/POU.md`.
- 2026-11-16 (POU-1) : **MBA chantier à part**, POU-1 gardé tel quel (la date de mise bas, domaine faune).
- 2026-11-25 (HER) : **ouvert malgré la porte B** ; perte du fourrage sur pied à **deux vitesses** (rapide au-dessus de 5 °C, lente en dessous), valeurs au **milieu des fourchettes** (≈ 180 / 600 j) après le banc aux deux bouts, pour **tout le fourrage** (`docs/CADRAGE.md` §35, `chantiers/HER.md`).
