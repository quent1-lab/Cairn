#!/bin/bash
# OMB : le mélange qui paie le relief, éteint (HUM_OMB=0) et allumé (1) ; 4 seeds, réglage en service.
# Usage : scripts/omb/bancs.sh <binaire humidite> <dossier de sortie> <0|1…>
# Sorties : pieds_<v>.txt (désert et humidité par bande), pluie_<v>.txt (désert et forêt lus sur h et p),
# ombres_<v>.txt, plaines_<v>.txt, grille_<v>.txt (coût) ; puis le tableau de SEC (désert, h moyen des terres).
B=$(realpath "$1"); O=$2; shift 2; mkdir -p "$O"
S="systemd-run --user --scope -q -p MemoryMax=800M -- nice -n 10"
for V in "$@"; do
  HUM_OMB=$V $S $B pieds 42,7,1337,2024 24 > "$O/pieds_$V.txt" 2>&1 &
  HUM_OMB=$V $S $B ombres 42,7,1337,2024 64 > "$O/ombres_$V.txt" 2>&1 &
  wait
  HUM_OMB=$V $S $B pluie 42,7,1337,2024 24 > "$O/pluie_$V.txt" 2>&1 &
  HUM_OMB=$V $S $B plaines 42,7,1337,2024 32 > "$O/plaines_$V.txt" 2>&1 &
  wait
  HUM_OMB=$V $S $B grille 42,7,1337,2024 > "$O/grille_$V.txt" 2>&1
done
python3 "$(dirname "$0")/../sec/tableau.py" "$O"
