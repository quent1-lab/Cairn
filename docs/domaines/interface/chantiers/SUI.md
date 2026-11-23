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
- [ ] Fusion du premier écran.
- [ ] Pages de J0 (coût, T0), de J1 (chemins, critères) et du journal.
