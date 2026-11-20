# Corps — énergie, soif, froid, maladie, enfance, mort

Ce que le code fait aujourd'hui dans ce domaine, la référence (BRIEF ou réalité) et les
décisions de l'utilisateur. Lu dans le code, tenu à jour à chaque jalon.

## Modules
- energy
- agent (physiologie)
- disease
- demography (allaitement
- sevrage)

## Référence
- BRIEF : (citer la section)
- Réalité : voir `SOURCES.md`

## Décisions de l'utilisateur
(datées, les plus récentes en bas)
- 2026-10-17 — **MOR-4b** : « dans la réalité, un orphelin est pris en charge par les
  autres même après le sevrage, jusqu'à ce qu'il soit autonome » → soin d'une proche hors
  lait (eau, nourriture) pour l'orphelin sevré. **MOR-4c** : anticorps et aménorrhée
  proportionnés à la part du lait — « bonne idée ».
- 2026-11-19 — **SOM** : Skeldon 2023 pour l'horloge et la vigilance ; les nuits longues émergent des conduites (rester
  couché ou se lever selon leurs coûts), aucun horaire écrit (`chantiers/SOM.md`, « la voie retenue »).
- 2026-11-20 — **SOM-2** : l'état de Skeldon remplace la fatigue chez l'adulte ; lumière reçue (ciel atténué sous les
  arbres et sous un toit) et période propre par humain avant la fusion ; l'idée se tire sur les heures éveillées (IDH,
  domaine technique).
- 2026-11-20 — **Limite gardée, à se rappeler** : deux constantes de Skeldon, **μ** (montée de la pression de sommeil) et
  **c_A** (amplitude circadienne), ont été choisies par les auteurs pour reproduire le milieu de sommeil (3 h 16) de
  sujets de ~65 ans sous lumière électrique : un réglage sur une habitude moderne (règle 10). Gardées pour l'instant
  (le modèle tient Yetish) ; à remplacer quand une source physiologique se trouvera (`SOURCES.md`, « Lumière reçue et
  horloge »).
