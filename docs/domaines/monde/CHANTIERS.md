# Chantiers — Monde — terrain, climat, lumière, météo, eau

Registre local : code, état (✔ fait · ▶ en cours · ○ à faire · ? en attente d'une
décision), une ligne, le fichier du chantier. L'ordre global vit dans `docs/PLAN.md` §8.

Codes de ce domaine : D1, D3, PLU, ANO, FNA, J2, J2-a0, J2-a1, J2-a2, J2-b1, HUM-0, HUM-1, HUM-2

| Code | Registre | Fichier |
|---|---|---|
| PLU | ○ la pluie a une saison (ouvert au registre le 2026-11-02 depuis CAP, non commencé) | chantiers/PLU.md |
| ANO | ⏸ garée le 2026-11-16 : anomalie du jour codée et mesurée (régionale, bruit rouge, fourchettes continentales) ; × 0 sur `main` car le froid humain éteint la scène froide ; se rallume après FRD | chantiers/ANO.md |
| FNA | ○ le feu naturel par surface, climat et saison (décision de l'utilisateur, 2026-11-24, `docs/CADRAGE.md` §30) : aujourd'hui une chance globale de 0,1 par jour placée près d'un humain tiré au hasard (`fire.rs`) ; après AGR-1, sur le domaine fini ; fréquence des départs par la foudre à sourcer | (à ouvrir) |
| J2 | ▶ le globe (jalon, PLAN §6 ; la session sim y passe le 2026-12-11, CADRAGE §55) : étapes J2-a à J2-e et critères proposés, à valider avec l'utilisateur avant le premier code | chantiers/J2.md |
| J2-a0 | ✔ clos le 2026-12-11 : la géométrie en un seul endroit (`cairn_core::geo`), refactor pur ; T0 9/9 au bit près et tests verts à `2655a74` ; inventaire à zéro hors exceptions écrites | chantiers/J2-a0.md |
| J2-a1 | ✔ clos le 2026-12-11 : la géométrie du cube-sphère seule (`cairn_core::globe`), testée seule, aucun appelant branché ; 13 tests verts à `06e3334` ; suite J2-a2 | chantiers/J2-a1.md |
| J2-a2 | ✔ clos le 2026-12-12 : le générateur sur le globe (bruit 3D, latitude vraie, vent et humidité sur la sphère), plan identique au bit près, tests de couture (rouge vu) et du vent, carte `globe_png` ; P1 réfutée (globes mêlés, 21-32 % de terres : simplex 3D plus étroit), P2 et P3 tiennent ; suite J2-b | chantiers/J2-a2.md |
| HUM-0 | ✔ clos le 2026-12-13 : HUM-0a fait (l'humidité n'a plus de marche : 2 626 sauts isolés sur 19 transects au témoin, 0 après ; `6f3f63a`, `3d98e52` ; T0 refigé à `3d98e52`) ; HUM-0b sans objet sous sa forme (aucune bande calme n'est un désert, mesuré sur 20 seeds) ; la remontée de 64 pas n'a pas convergé (128 pas doublent la forêt du plan) : répondu le 2026-12-13 : HUM-1 (le bilan d'eau des terres) avant J2-b2 | chantiers/HUM-0.md ; RESULTATS.md |
| HUM-1 | ✔ clos le 2026-12-13 : la terre ne rend que 65 % de la pluie (ET/P sourcé 0,62-0,70) et l'air de l'amont part de l'état de l'amont (plafond 1 024 pas) ; déserts de ≈ 0 à 8-38 % (globe) et 33-45 % (plan), ombre des reliefs dans la fourchette réelle ; la porte du calme et des marches sur les lignes de convergence calmes renvoyées à HUM-2 ; coût × 3-10 ; T0 refigé à `71c19c2` | chantiers/HUM-1.md ; RESULTATS.md |
| HUM-2 | ○ ouvert au registre le 2026-12-13 (décision de l'utilisateur, point de cap de HUM-1) : la saison des vents : les ceintures de vent migrent au fil de l'année (amplitude sourcée, ≈ 14° pour la zone de convergence intertropicale), l'humidité moyenne sur l'année ; défait la porte du calme de 30° et des pôles ; avant J2-b2 | (fichier à créer à l'ouverture) ; la porte mesurée : chantiers/HUM-1.md, « Point 1 — mesure » |
| J2-b1 | ✔ clos le 2026-12-13 : l'échelle des continents du globe en rayons (350 km au rayon de Cairn, décision de l'utilisateur) ; 33/40 seeds à au moins 2 terres de 10 000 km² (177/200 sur d'autres seeds), plan au bit près, test des terres rouge vu ; P2-P4 réfutées, H-champ tient ; suite `HUM-0` puis J2-b2 (taches de forêt) | chantiers/J2-b1.md |
