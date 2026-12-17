#!/bin/bash
# SUB : la subsidence sur le globe, aux valeurs de ω_pic (hPa/j) données ; 4 seeds, λρ = 1 600 km, r = 0,40.
# Usage : scripts/sub/bancs.sh <binaire humidite> <dossier de sortie> <ω_pic…>   (0 : sans subsidence, SUB-1)
# Sorties : pieds_<ω>.txt (désert lu sur la pluie et h des terres par bande de 5°), pluie_<ω>.txt (biomes lus sur h et
# sur p), grille_<ω>.txt (coût) ; puis le tableau de scripts/sec/tableau.py (part de désert des terres, h moyen des
# terres, part de désert à 25-35°).
B=$(realpath "$1"); O=$2; shift 2; mkdir -p "$O"
S="systemd-run --user --scope -q -p MemoryMax=800M -- nice -n 10"
for W in "$@"; do
  HUM_SUB=$W $S $B pieds 42,7,1337,2024 24 > "$O/pieds_$W.txt" 2>&1 &
  HUM_SUB=$W $S $B pluie 42,7,1337,2024 24 > "$O/pluie_$W.txt" 2>&1 &
  wait
  HUM_SUB=$W $S $B grille 42,7,1337,2024 > "$O/grille_$W.txt" 2>&1
done
python3 "$(dirname "$0")/../sec/tableau.py" "$O"
