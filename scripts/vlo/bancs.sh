#!/bin/bash
# VLO : `vent bandes` sur 4 seeds, au témoin (VLO=0), au centre et aux bouts des fourchettes (L = 10°, r = 1/2 et 2).
# Usage : scripts/vlo/bancs.sh <binaire vent> <dossier de sortie>
B=$(realpath "$1"); O=$2; mkdir -p "$O"
S="systemd-run --user --scope -q -p MemoryMax=1200M -p MemorySwapMax=1G -- nice -n 10"
VLO=0 $S $B bandes > "$O/temoin.txt" 2>&1
VLO=1 $S $B bandes > "$O/centre.txt" 2>&1
VLO=1 VLO_L=10 $S $B bandes > "$O/L10.txt" 2>&1
VLO=1 VLO_R=0.5 $S $B bandes > "$O/r05.txt" 2>&1
VLO=1 VLO_R=2 $S $B bandes > "$O/r2.txt" 2>&1
