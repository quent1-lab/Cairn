# Chantiers — Monde — terrain, climat, lumière, météo, eau

Registre local : code, état (✔ fait · ▶ en cours · ○ à faire · ? en attente d'une
décision), une ligne, le fichier du chantier. L'ordre global vit dans `docs/PLAN.md` §8.

Codes de ce domaine : D1, D3, PLU, ANO, FNA, J2
| PLU | ○ la pluie a une saison (ouvert au registre le 2026-11-02 depuis CAP, non commencé) | chantiers/PLU.md |
| ANO | ⏸ garée le 2026-11-16 : anomalie du jour codée et mesurée (régionale, bruit rouge, fourchettes continentales) ; × 0 sur `main` car le froid humain éteint la scène froide ; se rallume après FRD | chantiers/ANO.md |
| FNA | ○ le feu naturel par surface, climat et saison (décision de l'utilisateur, 2026-11-24, `docs/CADRAGE.md` §30) : aujourd'hui une chance globale de 0,1 par jour placée près d'un humain tiré au hasard (`fire.rs`) ; après AGR-1, sur le domaine fini ; fréquence des départs par la foudre à sourcer | (à ouvrir) |
| J2 | ▶ le globe (jalon, PLAN §6 ; la session sim y passe le 2026-12-11, CADRAGE §55) : étapes J2-a à J2-e et critères proposés, à valider avec l'utilisateur avant le premier code | chantiers/J2.md |
| J2-a0 | ✔ clos le 2026-12-11 : la géométrie en un seul endroit (`cairn_core::geo`), refactor pur ; T0 9/9 au bit près et tests verts à `2655a74` ; inventaire à zéro hors exceptions écrites | chantiers/J2-a0.md |
| J2-a1 | ✔ clos le 2026-12-11 : la géométrie du cube-sphère seule (`cairn_core::globe`), testée seule, aucun appelant branché ; 13 tests verts à `06e3334` ; suite J2-a2 | chantiers/J2-a1.md |
| J2-a2 | ▶ ouvert le 2026-12-12 : le générateur sur la sphère (bruit 3D au point du globe, latitude vraie, vent et humidité sur la sphère), le plan au bit près, la carte du globe ; part de terres et altitudes plan contre sphère prédites | chantiers/J2-a2.md |
