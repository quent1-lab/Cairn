# Monde — terrain, climat, lumière, météo, eau

Ce que le code fait aujourd'hui dans ce domaine, la référence (BRIEF ou réalité) et les
décisions de l'utilisateur. Lu dans le code, tenu à jour à chaque jalon.

## Modules
- worldgen
- climate (lumière de MAR-1 ; `insolation`, `growth_response`, `growth_weight` de POU-1 ; `anomaly_sigma`, `anomaly`, `ANOMALY_SCALE` d'ANO)
- anomaly (champ d'anomalie de température du jour, ANO ; garé, × 0 sur `main`)
- weather
- hydrologie
- `cairn_core::geo` (J2-a0, 2026-12-11 : écarts, distances, déplacements et adressages de la simulation, en plan aujourd'hui ; le cube-sphère à J2-a1 ; `chantiers/J2-a0.md`)
- `cairn-worldgen` sur le globe (J2-a2, 2026-12-12 : `WorldGen::globe`, bruit 3D au point de la sphère, vent et humidité sur la sphère ; le plan reste à côté ; `chantiers/J2-a2.md`)

## Référence
- BRIEF : (citer la section)
- Réalité : voir `SOURCES.md`

## Décisions de l'utilisateur
(datées, les plus récentes en bas)
- 2026-11-16 (ANO) : **température seule** (la pluie attend PLU, qui doit d'abord lui donner une saison) ; **échelle régionale** (champ lent dans l'espace, fonction pure de seed, position et temps) ; **les extrêmes (hivers volcaniques, sécheresses pluriannuelles) plus tard**, dans un chantier à part. Détail : `chantiers/ANO.md` §4.
- 2026-11-16 (ANO) : **jour et mois** (les deux composantes du bruit rouge) ; **amplitude proportionnelle** à la demi-amplitude saisonnière locale, nulle à l'équateur du modèle (écart assumé, les tropiques attendent PLU). `chantiers/ANO.md` §7.
- 2026-11-16 (ANO) : la **mise bas** (reverdissement qui déclenche les naissances) lit le **printemps moyen**, équivalent de la photopériode réglée sur le printemps moyen du lieu ; le fourrage suit le vrai temps. `chantiers/ANO.md` §10. La date de mise bas devient un chantier à part (MBA, domaine faune).
- 2026-11-16 (ANO, POU-1) : la pousse passe de la porte binaire aux **degrés-jours puis à lumière × chaleur** ; **seuil gardé à 5 °C**. Détail : `../flore/chantiers/POU.md`.
- 2026-11-16 (ANO) : **ANO garée** (`ANOMALY_SCALE` = 0 sur `main`) et **FRD d'abord** : le froid humain se lit avant que l'anomalie se rallume. `chantiers/ANO.md` §16.
- 2026-12-11 (J2, `docs/CADRAGE.md` §57) : **rayon 305,6 km** (une face du cube de 480 km = 30 × 16 km, multiple commun des chunks, des mailles de 2 km et des cellules de mémoire ; ≈ 350 000 km² de terres à 30 %).
- 2026-12-11 (J2, §57) : **le monde plan est gardé jusqu'à J2-d**, à côté du globe (témoin du refactor J2-a0 et des bancs de faune) ; le monde de développement (plan ou petit globe) se tranche avant J2-d.
- 2026-12-11 (J2, §57) : **vitesse visée 50 ans de jeu par jour réel**, mesurée sur la Pi ; **plancher 20 ans par jour** ; un monde ne finit pas, on vise 10 000 ans en quelques mois réels. La nature du globe entier au plus un quart du budget : choix de Claude, non sourcé.
- 2026-12-11 (J2, §56) : **ordre des étapes** : J2-a d'abord (la géométrie : le générateur actuel sur le cube-sphère, échelles inchangées, carte en PNG), redécoupé après le pré-mortem en **a0** (refactor `geo`, plan), **a1** (géométrie du cube-sphère), **a2** (générateur sur la sphère et carte), puis J2-b à J2-e (`chantiers/J2.md`) ; la session web fait J1 v2 d'abord, puis les vues du globe.
- 2026-12-11 (J2-a1, choix de Claude, à renverser par l'utilisateur s'il veut) : **le rayon reste 305,6 km** bien que la cellule de mémoire (256 tuiles) ne divise pas une face (240 000 / 256 = 937,5 ; le « multiple commun » du §57 était faux pour elle) : à J2-d, la dernière cellule de chaque rangée d'une face est une demi-cellule (une sur 938). `chantiers/J2-a1.md`.
- 2026-12-12 (J2-a2, choix de Claude, à renverser par l'utilisateur s'il veut) : **le générateur garde son API en tuiles**, le globe derrière (une tuile de l'atlas s'évalue au centre de sa tuile sur la sphère ; hors des bandes, la mer) ; **bruit 3D au point de la sphère, même fréquence en 1/tuiles** que le plan ; **λ = |latitude| / 90°** dans les formules actuelles (le climat vrai à J2-c) ; **vent zonal à l'est local, méridien vers le pôle**, humidité remontée par `Globe::advance` ; l'hydrologie, la latitude de la simulation et l'humidité aux coins des chunks hors du périmètre. `chantiers/J2-a2.md`.
- 2026-12-12 (J2-a2, contre-lecture, choix de Claude, à renverser par l'utilisateur s'il veut) : **J2-b commence par l'échelle des continents** (le nombre de terres comme critère : aucune seed n'a deux terres), puis **`HUM-0` et les bandes calmes sèches avant les taches de forêt** (une tache de forêt se juge sur un climat où l'équateur n'est pas un désert faute de vent ; la convergence intertropicale se source d'abord) ; la glace de mer reste notée, sans chantier. `chantiers/J2-a2.md`, « Débat ».
- 2026-12-12 (J2, décision de l'utilisateur) : **l'ordre de la suite après J2-a2 est validé** (échelle des continents, puis `HUM-0` et les bandes calmes, puis les taches de forêt) ; **une fois les taches de forêt faites, le générateur se branche sur une interface qui fait défiler de nombreuses seeds tirées au hasard, que l'utilisateur classe** (à cadrer à ce moment, skill `cadrage` ; l'interface relève sans doute de la session web). `chantiers/J2.md`.
- 2026-12-12 (J2-b1, décision de l'utilisateur, sur la planche des globes) : **l'échelle des continents du globe est de 350 km au rayon de Cairn, exprimée en rayons** (`GLOBE_CONTINENT_WAVELENGTH_RADII` = 350 / 305,6) : plusieurs terres de tailles mêlées séparées par des mers, la plus grande portant environ la moitié des terres ; l'archipel (250 km) et un mécanisme de plaques (quelques grandes terres de taille voisine, comme sur Terre) écartés. Les autres échelles restent absolues. `chantiers/J2-b1.md`.
- 2026-12-12 (J2-b1, choix de Claude, à renverser par l'utilisateur s'il veut) : le test des coutures du globe juge la **médiane** des écarts par arête (plancher 10⁻⁸), et non plus le 90ᵉ centile, instable quand les fronts d'humidité se multiplient ; rouge revu au vent tourné. `chantiers/J2-b1.md`.
- 2026-12-13 (HUM-0a, choix de Claude, à renverser par l'utilisateur s'il veut) : **la côte a une épaisseur de 10 m** dans le rejeu de l'humidité (`humidity::COAST_THICKNESS` = 0,0025, l'ordre du marnage, non sourcé) : un paramètre de discrétisation qui borne la sensibilité de la part de mer d'un pas à l'altitude ; le test des marches tient de 5 à 20 m. **Les quatre trajets parallèles de l'humidité partent aux points cardinaux** (nord et est locaux sur le globe, la grille au plan), à 8 km, sans dépendre du vent : ils tiennent lieu d'une diffusion (après contre-lecture : un écart proportionnel au vent asséchait les calmes ; une croix sur la grille sautait aux coutures près des coins). `chantiers/HUM-0.md`.
- 2026-12-13 (HUM-0b, lecture, choix de Claude) : **pas de correctif des « bandes calmes sèches »** : mesurées sur 20 seeds, aucune bande n'est un désert (les bandes jaunes des cartes de J2-a2 sont de la savane) ; l'écart réel au climat de la Terre (ni déserts ni structure des pluies en latitude) relève de **PLU** et de J2-c ; plus en amont, **la remontée de 64 pas n'a pas convergé** (128 pas doublent la forêt du plan) : le bilan d'eau des terres avant ou après les taches de forêt (J2-b2) est une question à l'utilisateur. `chantiers/HUM-0.md`.
