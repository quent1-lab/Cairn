# Performance — débit, mémoire, chunks

Ce que le code fait aujourd'hui dans ce domaine, la référence (BRIEF ou réalité) et les
décisions de l'utilisateur. Lu dans le code, tenu à jour à chaque jalon.

## Modules
- sim (`Sim::step`, liste des pas) et `sim/<pas>.rs` (un fichier par pas, J0) ; vue (`Terrain` pour le cerveau, `Geste` pour l'exécution)
- temoin_j0 (banc) et `World::mutable_land` : le témoin de J0
- chunk
- world (LRU)
- pathfind ; voir docs/archives/CARTE.md

## Référence
- BRIEF : (citer la section)
- Réalité : voir `SOURCES.md`

## Décisions de l'utilisateur
(datées, les plus récentes en bas)
- 2026-11-23 : J0 commence dès le plan validé, avant l'architecture (`docs/CADRAGE.md` §24.4).
