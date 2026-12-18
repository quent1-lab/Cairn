"""REL-c — l'altitude et la rugosité de la Terre selon la distance à la côte, par cellule de 1°.

Lit `out/rel/carte_cellules.csv` (REL, ETOPO 2022 1′, 60° S - 60° N ; seules les cellules d'au moins 5 % de terre y
sont). Une cellule est côtière si sa part de terre est < 99 % ; la distance d'une cellule intérieure à la côte est
celle, de grand cercle, du centre de la cellule côtière la plus proche. Par classe de distance : nombre de cellules,
altitude moyenne (médiane, p90) et γ à 9,3 km (médiane), pondérés par l'aire de terre.

Usage : ~/outils/pdfenv/bin/python scripts/relc/cote_terre.py [out/rel/carte_cellules.csv]
"""
import csv
import sys

import numpy as np

src = sys.argv[1] if len(sys.argv) > 1 else "out/rel/carte_cellules.csv"
r = list(csv.DictReader(open(src)))
lat = np.radians(np.array([int(x["lat"]) for x in r]) + 0.5)
lon = np.radians(np.array([int(x["lon"]) for x in r]) + 0.5)
pt = np.array([float(x["part_terre"]) for x in r])
a = np.array([float(x["alt_moy_m"]) for x in r])
g = np.array([float(x["gamma_9300m"] or "nan") for x in r])
w = pt * np.cos(lat)
cote = pt < 0.99
xyz = np.stack([np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)], 1)
cx = xyz[cote]
dist = np.zeros(len(r))
for i in np.flatnonzero(~cote):
    dist[i] = 6371.0 * np.arccos(np.clip((cx @ xyz[i]).max(), -1, 1))


def wq(v, ww, q):
    o = np.argsort(v)
    c = np.cumsum(ww[o]) / ww.sum()
    return v[o][min(np.searchsorted(c, q), len(v) - 1)]


print("distance_km,cellules,alt_p50_m,alt_p90_m,gamma9300_p50_m")
bornes = [(-1, 1, "côte")] + [(b, b + 100, f"{b}-{b + 100}") for b in range(0, 600, 100)] + [(600, 1000, "600-1000"), (1000, 4000, ">1000")]
for lo_, hi, nom in bornes:
    s = (dist > lo_) & (dist <= hi) & np.isfinite(g) if nom != "côte" else cote & np.isfinite(g)
    if s.sum() > 20:
        print(f"{nom},{s.sum()},{wq(a[s], w[s], 0.5):.0f},{wq(a[s], w[s], 0.9):.0f},{wq(g[s], w[s], 0.5):.0f}")
