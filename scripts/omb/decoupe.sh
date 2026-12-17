#!/bin/bash
# OMB : la découpe des sauts (HUM_OMB_TRONCONS = 2, 3, 4) et la pluie des sauts hors de p (HUM_OMB_PLUIE=0, 3 tronçons).
# Usage : scripts/omb/decoupe.sh <binaire humidite> <dossier de sortie>
# Sorties : pluie_<v>.txt, ombres_<v>.txt, pieds_<v>.txt, v ∈ {t2, t3, t4, a}.
B=$(realpath "$1"); O=$2; mkdir -p "$O"
S="systemd-run --user --scope -q -p MemoryMax=800M -- nice -n 10"
run() { V=$1; shift
  env "$@" $S $B pluie 42,7,1337,2024 24 > "$O/pluie_$V.txt" 2>&1 &
  env "$@" $S $B ombres 42,7,1337,2024 64 > "$O/ombres_$V.txt" 2>&1 &
  wait
  env "$@" $S $B pieds 42,7,1337,2024 24 > "$O/pieds_$V.txt" 2>&1
}
run t2 HUM_OMB_TRONCONS=2
run t3 HUM_OMB_TRONCONS=3
run t4 HUM_OMB_TRONCONS=4
run a HUM_OMB_PLUIE=0
