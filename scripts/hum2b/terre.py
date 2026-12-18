#!/usr/bin/env python3
"""HUM-2b : la migration saisonnière des ceintures de vent de la Terre.

Données (NOAA PSL, NCEP-NCAR Reanalysis 1, moyennes mensuelles 1991-2020 ; GPCP v2.3) : celles de `scripts/vlo/terre.py`
(uwnd, vwnd σ = 0,995, land.nc) et de `scripts/sub/climatologie.py` (precip.mon.ltm.1991-2020.nc), dans <dossier>.

Pour chaque mois, la latitude des lignes de la circulation, sur la moyenne zonale de toutes les longitudes, des seules
mers et des seules terres (une maille de 2,5° compte si land > 0,5) :
  - ITCZ-v : le zéro de v̄ (convergence méridienne) entre 25° S et 25° N, le plus proche du maximum de pluie ;
  - ITCZ-p : le centroïde de la pluie GPCP entre 20° S et 20° N (pluie au-dessus de sa médiane de la bande) ;
  - R-N, R-S : le zéro de ū (des alizés aux vents d'ouest) entre 15° et 45° ; P-N, P-S : le zéro de ū entre 45° et 75° ;
  - J-N, J-S : le maximum de ū (vents d'ouest) entre 30° et 70°.
Puis, par ligne : la moyenne annuelle, l'amplitude et le mois du maximum de l'harmonique annuelle (1 = janvier),
l'écart max − min des 12 mois, l'amplitude de l'harmonique semi-annuelle (contre-lecture, point 2).

Usage : terre.py <dossier des fichiers .nc>   (numpy et netCDF4 requis)
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D = sys.argv[1]
U = np.array(nc.Dataset(os.path.join(D, "uwnd.sig995.mon.ltm.1991-2020.nc"))["uwnd"][:])  # (12, lat, lon)
V = np.array(nc.Dataset(os.path.join(D, "vwnd.sig995.mon.ltm.1991-2020.nc"))["vwnd"][:])
ds = nc.Dataset(os.path.join(D, "land.nc"))
lat = np.array(ds["lat"][:])  # 90 → -90
LAND = np.array(ds["land"][0]) > 0.5
order = np.argsort(lat)  # croissant
lat = lat[order]
U, V, LAND = U[:, order], V[:, order], LAND[order]

g = nc.Dataset(os.path.join(D, "precip.mon.ltm.1991-2020.nc"))
glat = np.array(g["lat"][:])
P = np.array(g["precip"][:])
go = np.argsort(glat)
glat, P = glat[go], P[:, go]
glon = np.array(g["lon"][:])
# Masque terre/mer de GPCP : la maille NCEP la plus proche (les deux grilles sont de 2,5°).
lon = np.array(ds["lon"][:])
gl_i = np.array([np.argmin(np.abs(lat - y)) for y in glat])
gl_k = np.array([np.argmin(np.abs(((lon - x) + 180) % 360 - 180)) for x in glon])
GLAND = LAND[np.ix_(gl_i, gl_k)]


def zmean(F, mask):
    """Moyenne zonale sur le masque (NaN si aucune maille)."""
    m = mask.astype(float)
    n = m.sum(axis=-1)
    return np.where(n > 0, (F * m).sum(axis=-1) / np.maximum(n, 1), np.nan)


def zero(y, x, lo, hi, prefer=None):
    """Latitude(s) où y change de signe dans [lo, hi] (interpolation linéaire) ; la plus proche de `prefer`."""
    zs = []
    for k in range(len(x) - 1):
        if lo <= x[k] <= hi and lo <= x[k + 1] <= hi and np.isfinite(y[k]) and np.isfinite(y[k + 1]):
            if y[k] == 0 or y[k] * y[k + 1] < 0:
                zs.append(x[k] - y[k] * (x[k + 1] - x[k]) / (y[k + 1] - y[k]))
    if not zs:
        return np.nan
    if prefer is None:
        return zs[0]
    return min(zs, key=lambda z: abs(z - prefer))


def argmax_lat(y, x, lo, hi):
    sel = (x >= lo) & (x <= hi) & np.isfinite(y)
    if not sel.any():
        return np.nan
    k = np.where(sel)[0][np.argmax(y[sel])]
    if 0 < k < len(x) - 1 and np.isfinite(y[k - 1]) and np.isfinite(y[k + 1]):
        a, b, c = y[k - 1], y[k], y[k + 1]
        d = a - 2 * b + c
        if d != 0:
            return x[k] + 0.5 * (a - c) / d * (x[1] - x[0])
    return x[k]


def harmonic(vals):
    m = np.arange(12)
    v = np.array(vals)
    if np.isnan(v).any():
        return np.nan, np.nan, np.nan, np.nan, np.nan
    c = 2 / 12 * (v * np.cos(2 * np.pi * (m + 0.5) / 12)).sum()
    s = 2 / 12 * (v * np.sin(2 * np.pi * (m + 0.5) / 12)).sum()
    amp = np.hypot(c, s)
    month = (np.arctan2(s, c) / (2 * np.pi) * 12 - 0.5) % 12 + 1
    c2 = 2 / 12 * (v * np.cos(4 * np.pi * (m + 0.5) / 12)).sum()
    s2 = 2 / 12 * (v * np.sin(4 * np.pi * (m + 0.5) / 12)).sum()
    return v.mean(), amp, month, v.max() - v.min(), np.hypot(c2, s2)


masks = {"tout": np.ones_like(LAND), "mers": ~LAND, "terres": LAND}
gmasks = {"tout": np.ones_like(GLAND), "mers": ~GLAND, "terres": GLAND}
for name in ("tout", "mers", "terres"):
    lines = {k: [] for k in ("ITCZ-v", "ITCZ-p", "R-S", "R-N", "P-S", "P-N", "J-S", "J-N")}
    for mo in range(12):
        u = zmean(U[mo], masks[name])
        v = zmean(V[mo], masks[name])
        p = zmean(P[mo], gmasks[name])
        sel = (glat >= -20) & (glat <= 20) & np.isfinite(p)
        pw = np.clip(p[sel] - np.median(p[sel]), 0, None)
        ip = (glat[sel] * pw).sum() / pw.sum()
        lines["ITCZ-p"].append(ip)
        lines["ITCZ-v"].append(zero(v, lat, -25, 25, prefer=ip))
        lines["R-S"].append(zero(u, lat, -45, -15))
        lines["R-N"].append(zero(u, lat, 15, 45))
        lines["P-S"].append(zero(u, lat, -75, -45))
        lines["P-N"].append(zero(u, lat, 45, 75))
        lines["J-S"].append(argmax_lat(u, lat, -70, -30))
        lines["J-N"].append(argmax_lat(u, lat, 30, 70))
    print(f"== {name}")
    print(f"{'ligne':8} " + " ".join(f"{m:>6}" for m in range(1, 13)) + "   moy   ampl  mois_max  max-min  ampl2")
    for k, vals in lines.items():
        mean, amp, month, rng, amp2 = harmonic(vals)
        print(f"{k:8} " + " ".join(f"{x:6.1f}" for x in vals) + f" {mean:6.1f} {amp:5.1f} {month:6.1f} {rng:7.1f} {amp2:6.1f}")

# Entre l'équateur et l'ITCZ d'été : le vent zonal moyen (m/s, positif vers l'est) des bandes de 0 à 10° de l'hémisphère
# d'été (juillet-août au Nord, janvier-février au Sud), mers et terres à part : les alizés y tournent-ils à l'ouest ?
print("== ū entre l'équateur et l'ITCZ d'été (m/s, vers l'est)")
for name in ("tout", "mers", "terres"):
    row = []
    for hemi, months, band in (("N", (6, 7), (0, 10)), ("S", (0, 1), (-10, 0))):
        sel = (lat >= band[0]) & (lat <= band[1])
        u = np.nanmean([zmean(U[m], masks[name])[sel] for m in months], axis=0)
        row.append(f"{hemi} " + " ".join(f"{y:+.0f}°:{x:+.1f}" for y, x in zip(lat[sel], u)))
    print(f"{name:7} " + "  |  ".join(row))
