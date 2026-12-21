#!/usr/bin/env python3
"""NEI-a : la pluie des terres du globe en mm/jour, contre celle des terres de la Terre.

Le modèle (`crates/worldgen/examples/globe_pluie_mm.rs`) fait tomber par pas la part `base_rainout` × p de l'eau de
l'air de la mer ; en mm/jour :  P = W_mer(|lat|) × base_rainout × p / Δt,  Δt = τ / n (τ = 8,9 j, n pas par temps de
résidence, lu dans le CSV ; ou `--dt <jours>`).
W_mer : l'eau précipitable de l'air de la mer de la Terre (NCEP R1 pr_wtr, moyenne annuelle, mailles de mer de
land.nc), médiane par rangée de latitude, Nord et Sud confondus, interpolée en |lat|.
La Terre : GPCP v2.3 (moyenne annuelle 1991-2020, mm/jour) sur les terres de NCEP R1 (land > 0,5), et W des terres.
Sorties par bande de 10° de |latitude| (Nord et Sud confondus, |lat| < 70°) : médianes pondérées par l'aire ; la
Terre (P, W, W/P), le modèle par seed (P), le rapport modèle / Terre.

Usage : pluie_mm.py <dossier des .nc> <pluie_globe.csv> [--dt <jours>]
  .nc : pr_wtr.eatm.mon.ltm.1991-2020.nc, precip.mon.ltm.1991-2020.nc (GPCP), land.nc (NCEP R1 2,5°)
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D, CSV = sys.argv[1], sys.argv[2]
DT = float(sys.argv[sys.argv.index("--dt") + 1]) if "--dt" in sys.argv else None
TAU = 8.9

rd = lambda f, v: np.array(nc.Dataset(os.path.join(D, f))[v][:], dtype=float)
W = rd("pr_wtr.eatm.mon.ltm.1991-2020.nc", "pr_wtr").mean(0)
latW = rd("pr_wtr.eatm.mon.ltm.1991-2020.nc", "lat")
land = rd("land.nc", "land")[0] > 0.5
latL = rd("land.nc", "lat")
assert np.allclose(latW, latL)
G = rd("precip.mon.ltm.1991-2020.nc", "precip").mean(0)
latG = rd("precip.mon.ltm.1991-2020.nc", "lat")
lonG = rd("precip.mon.ltm.1991-2020.nc", "lon")
lonL = rd("land.nc", "lon")
# GPCP : centres à ±1,25° ; NCEP : nœuds à 0, 2,5°. Le masque est porté sur les centres de GPCP par le plus proche.
ii = np.abs(latL[:, None] - latG[None, :]).argmin(0)
jj = np.abs(((lonL[:, None] - lonG[None, :]) + 180) % 360 - 180).argmin(0)
landG = land[np.ix_(ii, jj)]
Wg = W[np.ix_(ii, jj)]

# W_mer par |lat| : médiane des mailles de mer de chaque rangée, puis Nord et Sud moyennés.
rows = sorted(set(np.round(np.abs(latL), 3)))
wsea = []
for a in rows:
    m = np.isclose(np.abs(latL), a)
    v = W[m][~land[m]]
    wsea.append(np.median(v) if v.size else np.nan)
rows, wsea = np.array(rows), np.array(wsea)
ok = ~np.isnan(wsea)
w_mer = lambda alat: np.interp(alat, rows[ok], wsea[ok])


def wmed(x, w):
    o = np.argsort(x)
    c = np.cumsum(w[o])
    return x[o][np.searchsorted(c, 0.5 * c[-1])]


# Le modèle.
seeds, meta = {}, {}
for line in open(CSV):
    if line.startswith("#"):
        t = line.split()
        meta[int(t[2])] = (float(t[4]), float(t[6]))
    elif not line.startswith("seed"):
        s, lat, pw, p, h = line.split(",")[:5]
        seeds.setdefault(int(s), []).append((float(lat), float(pw), float(p)))

alatG = np.repeat(np.abs(latG)[:, None], len(lonG), 1)
cosG = np.cos(np.radians(alatG))
bands = [(lo, lo + 10) for lo in range(0, 70, 10)]
print("W_mer (mm) par |lat| : " + ", ".join(f"{a:.0f}° {w_mer(a):.1f}" for a in (0, 10, 20, 30, 40, 50, 60)))
for s, (b, n) in sorted(meta.items()):
    dt = DT if DT else TAU / n
    print(f"seed {s} : base_rainout {b:.4f}, Δt {dt:.4f} j ({dt*24:.2f} h), vidange T_P = Δt / b = {dt/b:.2f} j")
print()
hdr = "bande | Terre P | W terre | W/P j | " + " | ".join(f"P {s}" for s in sorted(seeds)) + " | rapport (médiane des seeds)"
print(hdr)
ratios = []
for lo, hi in bands:
    m = landG & (alatG >= lo) & (alatG < hi)
    pe = wmed(G[m], cosG[m])
    we = wmed(Wg[m], cosG[m])
    tp = wmed(Wg[m] / np.maximum(G[m], 1e-3), cosG[m])
    ps = []
    for s in sorted(seeds):
        a = np.array(seeds[s])
        mm = (np.abs(a[:, 0]) >= lo) & (np.abs(a[:, 0]) < hi)
        if mm.sum() < 20:
            ps.append(np.nan)
            continue
        b, n = meta[s]
        dt = DT if DT else TAU / n
        P = w_mer(np.abs(a[mm, 0])) * b * a[mm, 2] / dt
        ps.append(wmed(P, a[mm, 1]))
    r = np.nanmedian(ps) / pe
    ratios.append(r)
    print(f"{lo:2d}-{hi:2d} | {pe:5.2f} | {we:5.1f} | {tp:5.1f} | " + " | ".join(f"{p:6.2f}" for p in ps) + f" | {r:5.2f}")
ratios = np.array(ratios)
print(f"\nrapport modèle / Terre : médiane des bandes {np.nanmedian(ratios):.2f}, min {np.nanmin(ratios):.2f}, max {np.nanmax(ratios):.2f}, max/min {np.nanmax(ratios)/np.nanmin(ratios):.2f}")

# EAU-c (contre-lecture d'EAU-b, point 7) : les moyennes pondérées par l'aire, qui ferment le bilan d'eau.
print("\nmoyennes pondérées | Terre P | modèle P (médiane des seeds) | rapport")
for lo, hi in bands:
    m = landG & (alatG >= lo) & (alatG < hi)
    pe = np.average(G[m], weights=cosG[m])
    ps = []
    for s in sorted(seeds):
        a = np.array(seeds[s])
        mm = (np.abs(a[:, 0]) >= lo) & (np.abs(a[:, 0]) < hi)
        b, n = meta[s]
        dt = DT if DT else TAU / n
        ps.append(np.average(w_mer(np.abs(a[mm, 0])) * b * a[mm, 2] / dt, weights=a[mm, 1]) if mm.sum() >= 20 else np.nan)
    print(f"{lo:2d}-{hi:2d} | {pe:5.2f} | {np.nanmedian(ps):5.2f} | {np.nanmedian(ps) / pe:5.2f}")
