# Résultats — Monde — terrain, climat, lumière, météo, eau

Ce qui est acquis, mesuré : tableau témoin/variante, **régime affiché** (scènes, seeds,
saison, horizon), verdict. Et les acquis négatifs : hypothèses réfutées, corrections
annulées — à ne pas retenter sans raison nouvelle.

## ANO — le climat varie d'une année à l'autre (garée le 2026-11-16)

Fichier : `chantiers/ANO.md`. Commits : `0a0bb1c` (ouverture), `64aed2c` (code), `23e1fb5`
(fourchettes continentales), `618577e` et `8c7d310` (banc humain), `9244d88` (garée). Sources :
`SOURCES.md`, « Variabilité de la température ».

**Acquis**
- **Le défaut** : la température était périodique d'un an exactement, l'année N et N+1 identiques au bit
  près (code `7ae9049`, `ANO.md` §1).
- **Champ validé contre les séries réelles** (fonction pure, 4 carrés forêt des bancs, seeds 42, 7, 1337,
  2024, 30 ans, code `64aed2c`) : σ de l'hiver / demi-amplitude saisonnière **0,18 · 0,18 · 0,20 · 0,19**
  dans le modèle, 0,20 dans les cinq régions réelles (HadCET, Berkeley Earth) : ordre de grandeur validé
  (`ANO.md` §10). Fourchettes continentales au jour (GHCN-Daily, 4 stations) : hiver 0,43-0,52, été
  0,24-0,36 ; `main` au milieu, 0,475 et 0,30 (`23e1fb5`).
- **Test rouge puis vert** : `climate::l_hiver_change_d_une_annee_a_l_autre` (bande ℓ = 0,5, 4 lieux × 40
  ans) échoue avec l'anomalie × 0 (0,000), passe rétablie. Corrélation à 1 200 km, autocorrélations à
  1, 5, 10, 30, 360 j testées dans les bandes sourcées (`ANO.md` §9).
- **Phénologie (reverdissement)**, carré forêt, 30 ans, fonction pure : avec l'anomalie la porte des 5 °C
  clignote **8,8 à 16,8 fois par an** (seeds 1337, 42, 2024, 7 : 8,8 · 10,4 · 14,1 · 16,8) ; la mise bas
  perd son ancrage. Prédiction « 30 à 60 j d'avance » **réfutée dans le mauvais sens**. Décision de
  l'utilisateur : la mise bas lit le **printemps moyen** (`CONTEXTE.md`).
- **NPP en moyenne** : la NPP annuelle se répartit sur les jours (puis poids) de pousse **attendus** sous
  l'anomalie. Tests : production / NPP **0,962 avec l'ancien partage (rouge)**, 1,000 avec le nouveau
  (maille marginale 1000, 4900) ; 0,997 maille à hiver (1000, 1100).
- **B0** : `ano-neutre` (`5a375d7`) = `avant-ano` (`7ae9049`) au bit près : `cap_nature` 1 an seed 42,
  CSV de 73 lignes identique (`cmp`) ; acceptation 1 an, 4 seeds × 2 scènes, identique hors temps de
  calcul. Coût de l'anomalie calculée × 0 : temps total +6 % (2 087 s contre 1 961 s).
- **Ancrage du banc humain** (`ano_froid`, `23e1fb5`, foyer de la scène, an 1 depuis j135, fonction pure) :
  minimum ressenti sans → avec anomalie de −11,1/−14,1 à −20,9/−30,0 °C en scène froide (heures sous 0 °C :
  tableau dans `ANO.md` §14).

**Réfutations**
- Prédiction « avance de 30 à 60 j du premier reverdissement » : réfutée (clignotement 9-17 fois par an).
- Prédiction « la part transi suit le signe des heures sous 0 °C » : réfutée (hausse aussi sur froid 1337 et
  2024, où les heures froides baissaient) ; ce sont les extrêmes qui comptent.
- Prédiction « aucune extinction nouvelle » : réfutée aux trois réglages.

**Banc humain (B1)** — régime : `acceptation 1 135 42,7,1337,2024 2`, 4 seeds × tempéré / froid, 1 an
depuis j135, Pi, fini le 2026-11-16 ; binaires `avant-ano` `7ae9049`, `ano-neutre` `5a375d7`,
`pou1-neutre` `637297e`, `main` `23e1fb5`, `ano-bas` `2f3bc53` (0,43 ; 0,24), `ano-haut` `3d19a8e`
(0,52 ; 0,36). Survie de la scène froide (départ 60) :

| variante | froid 42 | froid 7 | froid 1337 | froid 2024 | tempéré (4 seeds) |
|---|---|---|---|---|---|
| pou1-neutre | 77 | 70 | 75 | 69 | 51, 48, 49, 49 |
| ano-bas | 0 | 0 | 0 | 48 | 52, 45, 49, 49 |
| main (milieu) | 0 | 0 | 0 | 0 | 52, 48, 49, 48 |
| ano-haut | 0 | 0 | 0 | 0 | 52, 45, 49, 51 |

- Causes (`main`, 8 runs réunis) : 237 morts de 15-39 ans dont 196 de froid, 32 de violence (900 coups en
  froid contre 128), 9 de maladie ; 4 morts de 40-59 ans, de froid ; témoin : 9 morts. « Transi » :
  54-64 % → 64-71 % en froid sur 4/4 seeds.
- **Lecture** : le froid humain (`agent.rs:354`) a été réglé sous un climat sans extrêmes ; ANO le
  révèle, elle ne le crée pas. Voisin : chantier FRD (`../humain/corps/chantiers/FRD.md`).
- POU-1 seul : voir `../flore/RESULTATS.md`.

**Décision (2026-11-16)** : ANO garée (`ANOMALY_SCALE` = 0 sur `main`, `9244d88`) ; `main` reproduit
`pou1-neutre` au bit près ; FRD avant de rallumer. Tests release : 342 verts ; rouges connus
`les_curieux…` et `la_chasse_nourrit…` (ce dernier passait avec ANO allumée : non expliqué).

**Limites et ce qui reste** : température seule (pluie : PLU) ; extrêmes (hivers volcaniques, sécheresses
pluriannuelles) non faits ; bande équatoriale sans anomalie (écart assumé) ; drapeau « hiver » du renne
qui clignote, repousse des tuiles (POU-1b), violence montée avec le froid : à regarder à la reprise ; le
banc cerf de 20 ans n'a pas été lancé (effet prédit sous le plancher, `../flore/chantiers/POU.md`) ;
fourchette de l'anomalie du jour calculée sur quatre stations continentales et une région maritime.

## J2-a0 — la géométrie en un seul endroit (clos le 2026-12-11)

Fichier : `chantiers/J2-a0.md`. Commits : `fc08c3f` (ouverture), `26b94a1` (premier lot), `2655a74` (commit final), `0ba812e`
(clôture des traces). Refactor pur : aucun comportement ne change ; pas de banc au-delà de T0.

**Acquis**
- **Module** `cairn_core::geo` (`crates/core/src/geo.rs`) : toute opération qui relie deux positions ou en déplace une y passe ;
  implémentation plane. Carte : `docs/CODE.md` §1.0.
- **T0 identique au bit près, 9/9**, sur la Pi (`~/cairn/out/j0/verif.sh`, scène T0, 90 jours de 9 scènes), à `26b94a1` et à
  `2655a74` (`~/cairn/out/j0/v_2655a74/verdict.txt`).
- **Inventaire à zéro** : `scripts/geo_inventaire.sh` compte 0 calcul de position en ligne hors des exceptions écrites
  (`scripts/geo_exceptions.txt`), contre 201 lignes sondées à `fc08c3f` (faux positifs compris).
- **Tests** : `cargo test --release -p cairn-core -p cairn-worldgen -p cairn-sim` verts sur la Pi à `2655a74` (sim : 418 passés,
  42 ignorés ; core : 15 ; worldgen : 26).

**Limites** (`J2-a0.md`, « Ce que j'ai pu manquer »)
- L'inventaire est une sonde par motifs : deux calculs en ligne ont été trouvés à la lecture (la migration, la tuile dans son
  chunk) ; les tests de J2-a1 aux coutures les attraperont.
- T0 ne couvre que 90 jours de 9 scènes : élevage, commerce, divinité et une partie des scénarios ne sont gardés que par la
  lecture et les tests unitaires.
- `Position` reste un couple `(f64, f64)` sans face : J2-a1 décide où vit la face.
- Exceptions laissées en ligne : générateur (J2-a2), carré connu (J2-a1), domaine fini d'AGR-1 (J2-d), migration (J2-c),
  serveur (session web), tests (J2-a1).

