#!/bin/bash
# HUM-2b, contre-lecture : points 4 (p > 0,8 et p90, témoin et centre), 3 (VLO éteint, sans et avec saison), 6 (la
# quadrature n = 3 contre 12 sur 4 seeds, |lat| < 15° à part, centre). Usage : contre.sh <binaire vent> <dossier>
B=$(realpath "$1"); O=$2; mkdir -p "$O"
S="systemd-run --user --scope -q -p MemoryMax=1200M -p MemorySwapMax=1G -- nice -n 10"
SAI_N=0 $S $B bandes > "$O/temoin.txt" 2>&1
$S $B bandes > "$O/centre.txt" 2>&1
VLO=0 SAI_N=0 $S $B bandes > "$O/vlo0_temoin.txt" 2>&1
VLO=0 $S $B bandes > "$O/vlo0_centre.txt" 2>&1
for s in 42 7 1337 2024; do $S $B saison $s 3 12 > "$O/q_$s.txt" 2>&1; done
