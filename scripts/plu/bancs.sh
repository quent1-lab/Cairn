#!/bin/bash
# PLU-b : globe_pluie au centre (réglage en service) et aux bouts de ω_pic (10, 23), puis les cartes du globe au centre
# et éteint (le témoin). Usage : scripts/plu/bancs.sh <dossier des binaires> <dossier de sortie> [étapes : c b p]
B=$(realpath "$1"); O=$(realpath -m "$2"); mkdir -p "$O"; E=${3:-"c b p"}
S="systemd-run --user --scope -q -p MemoryMax=1200M -p MemorySwapMax=1G -- nice -n 10"
for e in $E; do case $e in
  c) $S $B/globe_pluie > "$O/centre.csv" 2> "$O/centre.log" ;;
  b) HUM_SUB=10 PLU_SUFFIXE=_10 $S $B/globe_pluie > "$O/bas.csv" 2> "$O/bas.log"
     HUM_SUB=23 PLU_SUFFIXE=_23 $S $B/globe_pluie > "$O/haut.csv" 2> "$O/haut.log" ;;
  p) GLOBE_PNG_EQR_SEUL=1 GLOBE_PNG_SUFFIXE=_plub $S $B/globe_png 42,7,1337,2024 > "$O/png.log" 2>&1
     HUM_SUB=0 HUM_ASC=0 GLOBE_PNG_EQR_SEUL=1 GLOBE_PNG_SUFFIXE=_temoin $S $B/globe_png 42,7,1337,2024 > "$O/png_temoin.log" 2>&1 ;;
esac; done
