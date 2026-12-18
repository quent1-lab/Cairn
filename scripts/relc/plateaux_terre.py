"""REL-c — la hauteur des terres lisses de la Terre (les plateaux), par cellule de 1°.

Lit `out/rel/carte_cellules.csv` (REL, `scripts/rel/rugosite_carte.py`, ETOPO 2022 1′, 60° S - 60° N). Cellules
intérieures (terre ≥ 99 %) du tercile le plus lisse (γ à 9,3 km), pondérées par l'aire de terre : quantiles de
l'altitude moyenne (la hauteur des terres sans relief) ; et la corrélation de l'altitude entre cellules intérieures
distantes de 1 à 32° (longueur des plateaux).

Usage : ~/outils/pdfenv/bin/python scripts/relc/plateaux_terre.py [out/rel/carte_cellules.csv]
"""
import csv
import sys

import numpy as np

src = sys.argv[1] if len(sys.argv) > 1 else "out/rel/carte_cellules.csv"
r = list(csv.DictReader(open(src)))
lat = np.array([int(x["lat"]) for x in r])
lon = np.array([int(x["lon"]) for x in r])
pt = np.array([float(x["part_terre"]) for x in r])
a = np.array([float(x["alt_moy_m"]) for x in r])
g = np.array([float(x["gamma_9300m"] or "nan") for x in r])
w = pt * np.cos(np.radians(lat + 0.5))
inn = np.isfinite(g) & (pt >= 0.99)
t = np.quantile(g[inn], 1 / 3)
s = inn & (g <= t)
o = np.argsort(a[s])
c = np.cumsum(w[s][o]) / w[s].sum()
qs = [0.01] + [round(0.05 * i, 2) for i in range(1, 20)] + [0.99]
print(f"# tercile lisse des cellules intérieures : γ 9,3 km ≤ {t:.0f} m, {s.sum()} cellules")
print("quantile,altitude_m")
for q in qs:
    print(f"{q},{a[s][o][np.searchsorted(c, q)]:.0f}")
d = {(la, lo): al for la, lo, al, ii in zip(lat, lon, a, inn) if ii}
print("# corrélation de l'altitude entre cellules intérieures")
print("ecart_deg,sens,paires,correlation")
for L in [1, 2, 4, 8, 16, 32]:
    for nom, dl, dn in [("lon", 0, L), ("lat", L, 0)]:
        x, y = [], []
        for (la, lo), al in d.items():
            k = (la + dl, ((lo + dn + 180) % 360) - 180)
            if k in d:
                x.append(al)
                y.append(d[k])
        print(f"{L},{nom},{len(x)},{np.corrcoef(x, y)[0, 1]:.3f}")
print("# corrélation de l'altitude en distance de grand cercle (classes de ± 50 km ; 3 000 cellules de départ tirées)")
print("distance_km,paires,correlation")
rng = np.random.default_rng(1)
ii = np.flatnonzero(inn)
la = np.radians(lat[ii] + 0.5)
lo = np.radians(lon[ii] + 0.5)
al = a[ii]
xs = {}
for i in rng.choice(len(ii), size=min(3000, len(ii)), replace=False):
    cosd = np.sin(la[i]) * np.sin(la) + np.cos(la[i]) * np.cos(la) * np.cos(lo - lo[i])
    dk = 6371.0 * np.arccos(np.clip(cosd, -1, 1))
    for b in (100, 200, 400, 600, 800, 1000, 1500, 2000, 3000):
        m = (dk > b - 50) & (dk <= b + 50)
        xs.setdefault(b, ([], []))
        xs[b][0].extend([al[i]] * int(m.sum()))
        xs[b][1].extend(al[m])
for b, (x, y) in xs.items():
    print(f"{b},{len(x)},{np.corrcoef(x, y)[0, 1]:.3f}")
