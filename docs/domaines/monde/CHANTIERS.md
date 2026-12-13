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
| J2-a2 | ✔ clos le 2026-12-12 : le générateur sur le globe (bruit 3D, latitude vraie, vent et humidité sur la sphère), plan identique au bit près, tests de couture (rouge vu) et du vent, carte `globe_png` ; P1 réfutée (globes mêlés, 21-32 % de terres : simplex 3D plus étroit), P2 et P3 tiennent ; suite J2-b | chantiers/J2-a2.md |
| HUM-0 | ○ ouvert au registre le 2026-12-12 (contre-lecture de J2-a2, point 4) : l'humidité en marches : le rejeu de l'advection bascule sur la côte (`e ≤ 0`) et le seuil orographique en des points pris tous les 4 km, d'où des sauts de 10⁻³ environ tous les 100 m, dans le plan comme sur le globe ; le corriger change le plan et T0 ; avec lui, les bandes calmes sèches (point 7, à sourcer : convergence intertropicale) | chantiers/J2-a2.md (« Débat ») |
| J2-b1 | ✔ clos le 2026-12-13 : l'échelle des continents du globe en rayons (350 km au rayon de Cairn, décision de l'utilisateur) ; 33/40 seeds à au moins 2 terres de 10 000 km² (177/200 sur d'autres seeds), plan au bit près, test des terres rouge vu ; P2-P4 réfutées, H-champ tient ; suite `HUM-0` puis J2-b2 (taches de forêt) | chantiers/J2-b1.md |
