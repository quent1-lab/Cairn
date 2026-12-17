#!/bin/bash
# HUM-2a, contre-lecture point 1 : la part de déserts des terres du globe selon la méthode et le mélange, 4 seeds.
# Usage : scripts/hum/decomposition.sh <binaire humidite> <dossier de sortie>
# Configurations : remontée au plafond 1 024 et 4 096 ; grille à r = 0, 0,21, 0,40, 0,57. Sortie : un tableau
# (configuration, seed, part de désert des terres, part sous 0,25 à 25-35°, h moyen à 25-35°).
B=$(realpath "$1"); O=$2; mkdir -p "$O"
S="systemd-run --user --scope -q -p MemoryMax=800M -- nice -n 10"
run() { env $2 $S $B pieds 42,7,1337,2024 24 > "$O/pieds_$1.txt" 2>&1; }
run remontee1024 "HUM_REMONTEE=1 HUM_STEPS=1024" & run remontee4096 "HUM_REMONTEE=1 HUM_STEPS=4096" & wait
run grille_r0 "HUM_R=0" & run grille_r21 "HUM_R=0.21" & wait
run grille_r40 "HUM_R=0.40" & run grille_r57 "HUM_R=0.57" & wait
python3 - "$O" <<'PY'
import sys, glob, os
from collections import defaultdict
print("config\tseed\tdesert_terres\tpart<0.25_25-35\th_moy_25-35")
for f in sorted(glob.glob(os.path.join(sys.argv[1], "pieds_*.txt"))):
    c = os.path.basename(f)[6:-4]
    d = defaultdict(lambda: [0, 0, 0, 0, 0])
    for l in open(f):
        x = l.rstrip("\n").split("\t")
        if len(x) != 8 or x[0] in ("seed",) or x[0].startswith("#"):
            continue
        s, b, n = x[0], x[1], int(x[2])
        r = d[s]
        r[0] += n; r[1] += n * float(x[7])
        if b in ("25-30", "30-35"):
            r[2] += n; r[3] += n * (float(x[4]) + float(x[6])); r[4] += n * float(x[3])
    for s, r in d.items():
        print(f"{c}\t{s}\t{r[1]/r[0]:.3f}\t{r[3]/max(r[2],1):.3f}\t{r[4]/max(r[2],1):.3f}")
PY
