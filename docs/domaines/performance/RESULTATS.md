# Résultats — Performance — débit, mémoire, chunks

Ce qui est acquis, mesuré : tableau témoin/variante, **régime affiché** (scènes, seeds,
saison, horizon), verdict. Et les acquis négatifs : hypothèses réfutées, corrections
annulées — à ne pas retenter sans raison nouvelle.

## J0 — la découpe ne change ni le monde ni le coût (2026-11-24, `chantiers/J0.md`)
Régime : témoin T0 (scène de référence, 4 seeds × tempéré/froid, 90 j ; 1 024 chunks, 30 j) et banc `cout` au régime
de M2b (Pi, été, 40/160/500 humains). Les 9 empreintes identiques au bit près après chaque étape ; coût par pas à 0 à
−1,7 % de P12 sur 12 runs. L'exécution des tâches et les troupeaux font 85 à 90 % du pas. Commits : code `a9defff`
→ `a70cd2d`, binaire `cout` de `b7ededf`. T0 porte depuis `fdd686f` l'état mutable de la terre : avec la sonde
d'éviction (1 024 chunks), la terre diverge au jour 4, les êtres au jour 7.

## DET-3 — le pistage compare les carrés (2026-11-24)
Coût d'un pas −13 à −16 % (Pi, 40 humains, glibc), monde inchangé au bit près : chiffres dans
[serveur/RESULTATS.md](../serveur/RESULTATS.md) et [serveur/chantiers/DET.md](../serveur/chantiers/DET.md).
