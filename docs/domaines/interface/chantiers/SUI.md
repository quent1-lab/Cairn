# SUI — le suivi sur la plateforme (2026-11-23)

Étape (c) du cadrage (`docs/CADRAGE-COMPILE.md` F.3, F.4) : la maquette de la plateforme, minimum pour J0
et J1 (`PLAN-WEB.md` §2, `docs/PLAN.md` §3). Mode fonctionnalité (`cadrage`).

## Décisions de l'utilisateur (2026-11-23, transmises par la session sim)
1. **`/suivi/`** dans le même site, servi par cairn-server.
2. **Privé** : l'utilisateur seul, sur la machine et par Tailscale ; pas sur le futur serveur public. La
   documentation des modèles reste publique.
3. **Premier écran : la feuille de route d'abord** (J0 à J3 : état, critère, dernier chiffre avec son
   commit), puis les questions qui attendent une décision (lecture seule ; la réponse reste dans la
   conversation), puis les derniers événements du journal.
4. Coût de J0 : une barre empilée par commit (un segment par modèle, µs par pas), un tableau dessous (par
   humain-heure, par km²-heure) ; T0 : une ligne par graine, vert ou rouge, premier jour qui diverge.
5. Pages de J1 : frise des chemins (une ligne par graine, couleur du besoin servi), courbe des découvertes
   contre les deux nuls, tableau des critères C1 à C9 avec verdict.
6. Journal (F.4) : liste chronologique filtrable (type, chantier, commit) ; séries en courbes sur un onglet
   à part.
7. Lisible sur téléphone (une colonne).
8. Maquette en **données fictives, marquées comme telles** ; structure tirée de `docs/PLAN.md`. Le format de
   la source se décide à l'architecture (PLAN §4, point 8).
9. Trois pistes pour le premier écran (A cartes, B feuille de route verticale, C journal d'abord), puis
   une fusion ; **la feuille de route reste en tête** dans les trois.

## Étapes
- [x] Pistes A, B, C du premier écran (`maquettes/sui-pistes.html`, page privée https://claude.ai/artifact/JgoGfRMrC8EUadJy8W8WCH), envoyées à l'utilisateur par la session sim (2026-11-23).
- [x] **Choix de l'utilisateur (2026-11-23)** : la piste **B** (feuille de route verticale) avec la **bande de
  C** (les quatre jalons en une bande) quand on descend dans le journal. La maquette est servie par la VM sur
  Tailscale (`http://100.81.241.91:8091/`), l'artefact n'étant pas lisible depuis la machine de travail
  (autre compte Claude).
- [x] Fusion du premier écran (`maquettes/sui-ecran.html`, servie sur `http://100.81.241.91:8091/sui-ecran.html`), vérifiée dans Chromium (bureau 1280 px, téléphone 400 px, aucun débord, aucune erreur).
- [x] **Premier écran validé par l'utilisateur (2026-11-23).**
- [x] Pages de J0 (témoin T0, coût par modèle), de J1 (critères, chemins, courbe contre les deux nuls) et
  du journal (événements filtrables, séries) : `maquettes/sui-pages.html`, servie sur
  `http://100.81.241.91:8091/sui-pages.html`, liée depuis le premier écran. Vérifiée dans Chromium (bureau
  1280 px, téléphone 400 px, aucun débord, aucune erreur). Palette des séries validée sur `--surface`
  (sept teintes, script du skill `dataviz`) ; **choix fait à ma place** : le coût de J0 donne une couleur
  aux sept modèles les plus chers et regroupe les sept autres en gris (au-delà de sept à huit teintes, les
  couleurs ne se distinguent plus) ; le tableau dessous les donne tous.
