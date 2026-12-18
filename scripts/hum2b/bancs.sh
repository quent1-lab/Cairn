#!/bin/bash
# HUM-2b : la quadrature de l'année (seed 42, bout haut), l'éteint contre le témoin, puis `vent bandes` sur 4 seeds au
# centre et aux deux bouts. Usage : scripts/hum2b/bancs.sh <binaire vent> <dossier de sortie> [étapes : q e c b]
B=$(realpath "$1"); O=$2; mkdir -p "$O"; E=${3:-"q e c b"}
S="systemd-run --user --scope -q -p MemoryMax=1200M -p MemorySwapMax=1G -- nice -n 10"
for e in $E; do case $e in
  q) SAI_BOUT=haut $S $B saison 42 3 12 > "$O/q3-12.txt" 2>&1
     SAI_BOUT=haut $S $B saison 42 6 12 > "$O/q6-12.txt" 2>&1 ;;
  e) SAI_N=0 $S $B bandes > "$O/eteint.txt" 2>&1 ;;
  c) $S $B bandes > "$O/centre.txt" 2>&1 ;;
  b) SAI_BOUT=bas $S $B bandes > "$O/bas.txt" 2>&1
     SAI_BOUT=haut $S $B bandes > "$O/haut.txt" 2>&1 ;;
esac; done
