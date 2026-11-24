# Chantiers — Serveur

Registre local : code, état (✔ fait · ▶ en cours · ○ à faire · ? en attente d'une
décision), une ligne, le fichier du chantier. L'ordre global vit dans `docs/PLAN.md` §8.

Codes de ce domaine : SRV, DET

- ✔ **SRV-1** voir le monde dans le navigateur (serveur, WebSocket, mode observateur) — [chantiers/SRV.md](chantiers/SRV.md)
- ○ **SRV-1b** la Chronique, l'inspection (`inspect(id)`) et les gestes divins sur le fil
- ○ **SRV-2** persistance (snapshots, journal), après D7
- ✔ **DET** (2026-11-24) : le monde se rejoue-t-il entre la VM et la Pi ? Non : la libm de la plateforme diffère sur toutes les fonctions `f64` ; la crate `libm` est identique — [chantiers/DET.md](chantiers/DET.md)
- ✔ **DET-2** (2026-11-24) : la façade `libm` (`cairn_core::Portable`), gardée ; rejeu entre machines 12 sur 12, distributions sans effet détectable ; coût +17 à +22 % sur la Pi avant DET-3 — [chantiers/DET.md](chantiers/DET.md)
- ✔ **DET-3** (2026-11-24) : le pistage compare les carrés des distances (sans `hypot`) ; monde inchangé au bit près, coût de la façade ramené à −1,4 / +2,0 % sur la Pi ; T0 refigé avec la façade — [chantiers/DET.md](chantiers/DET.md)
- ○ **DET-4** le rejeu entre machines dans `verif.sh` : T0 et témoins d'un an rejoués aussi sur la VM, à chaque montée de Rust ou de `libm` (contre-lecture de DET-2, point 8) — [chantiers/DET.md](chantiers/DET.md)
- ○ **DET-5** le coût de la façade à 160 et 500 humains (M2b) et en hiver, avec `math-compte` (non mesuré par DET-2 et DET-3) — [chantiers/DET.md](chantiers/DET.md)
