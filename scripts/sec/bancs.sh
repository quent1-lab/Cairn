#!/bin/bash
# SEC : la longueur de séchage des terres sur le globe, aux valeurs de λρ (km de Terre) données ; 4 seeds, r = 0,40.
# Usage : scripts/sec/bancs.sh <binaire humidite> <dossier de sortie> <λρ…>   (0 : la pluie de base du plan, statu quo)
# Sorties : pieds_<λ>.txt (désert et humidité des terres par bande), ombres_<λ>.txt, grille_<λ>.txt (coût) ; puis un
# tableau par seed : part de désert des terres, h moyen des terres, part de désert à 25-35°.
B=$(realpath "$1"); O=$2; shift 2; mkdir -p "$O"
S="systemd-run --user --scope -q -p MemoryMax=800M -- nice -n 10"
for L in "$@"; do
  HUM_LAMBDA=$L $S $B pieds 42,7,1337,2024 24 > "$O/pieds_$L.txt" 2>&1 &
  HUM_LAMBDA=$L $S $B ombres 42,7,1337,2024 64 > "$O/ombres_$L.txt" 2>&1 &
  wait
  HUM_LAMBDA=$L $S $B grille 42,7,1337,2024 > "$O/grille_$L.txt" 2>&1
done
python3 "$(dirname "$0")/tableau.py" "$O"
