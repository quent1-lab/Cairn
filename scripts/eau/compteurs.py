#!/usr/bin/env python3
"""EAU-a : les compteurs de l'eau du globe contre la Terre, par bande de 10° de |latitude| (terres, |lat| < 70°).

C1 : l'eau de l'air des terres du modèle en mm, h × W_mer(|lat|), contre W des terres de la Terre (NCEP R1 pr_wtr,
     moyenne annuelle, terres de land.nc) ; W_mer comme `scripts/nei/pluie_mm.py` (médiane des mailles de mer de chaque
     rangée, Nord et Sud confondus).
C2 : p / h, la part de la pluie qui vient du relief et du mouvement vertical (1 : la pluie de base seule).
C3 : la magnitude du vent total de l'année sur les terres du modèle, rapportée à l'étalon v̄ de SEC (moyenne de la
     sphère), par seed.
Parts des terres (si la colonne b, le biome, est là) : désert et forêt, pondérées par l'aire. Médianes pondérées par
l'aire. Le CSV vient de `crates/worldgen/examples/globe_pluie_mm.rs` (colonnes
seed,lat,poids,p,h,v[,b] ; en-tête de seed `# seed s base_rainout b residence_steps n vbar v̄`).

Usage : compteurs.py <dossier des .nc> <pluie_globe.csv>   (pr_wtr.eatm.mon.ltm.1991-2020.nc, land.nc de NCEP R1)
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D, CSV = sys.argv[1], sys.argv[2]
rd = lambda f, v: np.array(nc.Dataset(os.path.join(D, f))[v][:], dtype=float)
W = rd("pr_wtr.eatm.mon.ltm.1991-2020.nc", "pr_wtr").mean(0)
lat = rd("land.nc", "lat")
land = rd("land.nc", "land")[0] > 0.5
alat = np.repeat(np.abs(lat)[:, None], land.shape[1], 1)
cw = np.cos(np.radians(alat))

rows = sorted(set(np.round(np.abs(lat), 3)))
wsea = []
for a in rows:
    m = np.isclose(np.abs(lat), a)
    v = W[m][~land[m]]
    wsea.append(np.median(v) if v.size else np.nan)
rows, wsea = np.array(rows), np.array(wsea)
ok = ~np.isnan(wsea)
w_mer = lambda x: np.interp(x, rows[ok], wsea[ok])


def wmed(x, w):
    o = np.argsort(x)
    c = np.cumsum(w[o])
    return x[o][np.searchsorted(c, 0.5 * c[-1])]


seeds, vbar, meta = {}, {}, {}
for line in open(CSV):
    if line.startswith("#"):
        t = line.split()
        vbar[int(t[2])] = float(t[8])
        meta[int(t[2])] = (float(t[4]), float(t[6]))
    elif not line.startswith("seed"):
        c = line.strip().split(",")
        b = float(c[6]) if len(c) > 6 else np.nan
        bh = float(c[7]) if len(c) > 7 else np.nan
        seeds.setdefault(int(c[0]), []).append(tuple(float(x) for x in c[1:6]) + (b, bh))
seeds = {s: np.array(a) for s, a in seeds.items()}
S = sorted(seeds)
print("v̄ (étalon de SEC) : " + ", ".join(f"{s} {vbar[s]:.3f}" for s in S))
print("bande | W Terre | h·W_mer (seeds)            | C1 méd | p/h (seeds)            | C3 = v terres / v̄ (seeds)")
allv = {s: [] for s in S}
for lo in range(0, 70, 10):
    m = land & (alat >= lo) & (alat < lo + 10)
    we = wmed(W[m], cw[m])
    hw, ph, c3 = [], [], []
    for s in S:
        a = seeds[s]
        mm = (np.abs(a[:, 0]) >= lo) & (np.abs(a[:, 0]) < lo + 10)
        if mm.sum() < 20:
            hw.append(np.nan); ph.append(np.nan); c3.append(np.nan)
            continue
        hw.append(wmed(a[mm, 3] * w_mer(np.abs(a[mm, 0])), a[mm, 1]))
        ph.append(wmed(a[mm, 2] / np.maximum(a[mm, 3], 1e-6), a[mm, 1]))
        c3.append(wmed(a[mm, 4], a[mm, 1]) / vbar[s])
    f = lambda xs, k: " ".join(f"{x:{k}}" for x in xs)
    print(f"{lo:2d}-{lo+10:2d} | {we:5.1f} | {f(hw, '5.1f')} | {np.nanmedian(hw)/we:5.2f} | {f(ph, '5.2f')} | {f(c3, '5.2f')}")
print("toutes terres |lat| < 70° : C3 = " + ", ".join(f"{s} {wmed(seeds[s][:, 4], seeds[s][:, 1]) / vbar[s]:.2f}" for s in S))
print("C3 moyenne pondérée (pendant de la moyenne de v̄) : " + ", ".join(
    f"{s} {np.average(seeds[s][:, 4], weights=seeds[s][:, 1]) / vbar[s]:.2f}" for s in S))
if not np.isnan(seeds[S[0]][0, 5]):
    part = lambda a, k: a[a[:, 5] == k, 1].sum() / a[:, 1].sum()
    print("désert des terres : " + ", ".join(f"{s} {100 * part(seeds[s], 1):.1f} %" for s in S))
    print("forêt des terres : " + ", ".join(f"{s} {100 * part(seeds[s], 2):.1f} %" for s in S))
    print("h moyen des terres : " + ", ".join(f"{s} {np.average(seeds[s][:, 3], weights=seeds[s][:, 1]):.3f}" for s in S))
if not np.isnan(seeds[S[0]][0, 6]):
    part = lambda a, k: a[a[:, 6] == k, 1].sum() / a[:, 1].sum()
    print("désert des terres sur p = h (bh) : " + ", ".join(f"{s} {100 * part(seeds[s], 1):.1f} %" for s in S))
    print("forêt des terres sur p = h (bh) : " + ", ".join(f"{s} {100 * part(seeds[s], 2):.1f} %" for s in S))
# EAU-c, E1 : le temps de vidange effectif des terres, W / P total = Δt / (base_rainout × p / h), en jours.
TAU = 8.9
print("bande | W / P total du modèle, jours (seeds)")
for lo in range(0, 70, 10):
    xs = []
    for s in S:
        a = seeds[s]
        mm = (np.abs(a[:, 0]) >= lo) & (np.abs(a[:, 0]) < lo + 10)
        b, n = meta[s]
        xs.append(wmed(TAU / n / (b * a[mm, 2] / np.maximum(a[mm, 3], 1e-6)), a[mm, 1]) if mm.sum() >= 20 else np.nan)
    print(f"{lo:2d}-{lo+10:2d} | " + " ".join(f"{x:5.2f}" for x in xs))
