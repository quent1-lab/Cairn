#!/usr/bin/env python3
"""SEC : tableau des sorties `pieds_<λ>.txt` d'un dossier : par λρ et par seed, part de désert des terres, h moyen des
terres, part de désert à 25-35°. Usage : tableau.py <dossier>"""
import glob, os, sys
from collections import defaultdict

print("lambda\tseed\tdesert_terres\th_moy_terres\tdesert_25-35")
for f in sorted(glob.glob(os.path.join(sys.argv[1], "pieds_*.txt")), key=lambda f: float(os.path.basename(f)[6:-4])):
    lam = os.path.basename(f)[6:-4]
    d = defaultdict(lambda: [0, 0.0, 0.0, 0, 0.0])
    for l in open(f):
        x = l.rstrip("\n").split("\t")
        if len(x) != 8 or x[0] == "seed" or x[0].startswith("#"):
            continue
        s, b, n = x[0], x[1], int(x[2])
        r = d[s]
        r[0] += n; r[1] += n * float(x[7]); r[2] += n * float(x[3])
        if b in ("25-30", "30-35"):
            r[3] += n; r[4] += n * float(x[7])
    for s, r in d.items():
        print(f"{lam}\t{s}\t{r[1]/r[0]:.3f}\t{r[2]/r[0]:.3f}\t{r[4]/max(r[3],1):.3f}")
