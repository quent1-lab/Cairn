#!/usr/bin/env python3
"""PLU-b : l'efficacité de la pluie sous l'air qui monte, et la force de l'ascendance de la Terre.

Données : celles de `scripts/sub/climatologie.py` (GPCP v2.3 1991-2020, NCEP R1 pr_wtr, omega, land), dans <dossier>.
La même méthode que SUB (pluie GPCP ramenée aux nœuds NCEP, P / W l'efficacité), mais **par mois** (le modèle lit
l'ascendance de chaque moment de l'année), sur les océans de 40° S à 40° N :
1. P / W par classe de ω500 (hPa/j, négatif = l'air monte), ω moyen de la classe, rapport à l'air immobile
   (|ω| < 2,5) ;
2. l'ajustement g(ω) = 1 + k |ω| sous l'air qui monte, par moindres carrés pondérés par les mailles, de 0 à −20, −30,
   −40 et −60 hPa/j ;
3. la moyenne zonale de ω500 sur les océans par mois : le minimum (l'ascendance de la convergence intertropicale) et
   sa latitude, le maximum de descente de 15° à 40° de chaque hémisphère ; les mêmes sur la moyenne annuelle.

Usage : ascendance.py <dossier des fichiers .nc>   (numpy et netCDF4 requis)
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D = sys.argv[1]
g = nc.Dataset(os.path.join(D, "precip.mon.ltm.1991-2020.nc"))
w = nc.Dataset(os.path.join(D, "pr_wtr.mon.ltm.nc"))
o = nc.Dataset(os.path.join(D, "omega.mon.ltm.nc"))
m = nc.Dataset(os.path.join(D, "land.nc"))
lat = np.array(w["lat"][:])
W = np.array(w["pr_wtr"][:])  # (12, lat, lon)
lev = list(np.array(o["level"][:]))
OM = np.array(o["omega"][:, lev.index(500.0)]) * 86400 / 100
LAND = np.array(m["land"][0]) > 0.5
gp = np.array(g["precip"][:])
glat = np.array(g["lat"][:])
P = np.full_like(W, np.nan)
for j, la in enumerate(lat):
    if abs(la) > 87.5:
        continue
    js = [int(np.argmin(np.abs(glat - (la - 1.25)))), int(np.argmin(np.abs(glat - (la + 1.25))))]
    for i in range(144):
        P[:, j, i] = gp[:, js][:, :, [(i - 1) % 144, i]].mean(axis=(1, 2))
wt = np.broadcast_to(np.cos(np.radians(lat))[None, :, None], W.shape)
LAT = np.broadcast_to(lat[None, :, None], W.shape)
SEA = np.broadcast_to(~LAND[None], W.shape)

def moy(x, sel):
    s = sel & np.isfinite(x)
    return (x[s] * wt[s]).sum() / wt[s].sum()

s0 = SEA & (np.abs(LAT) <= 40)
calme = s0 & (np.abs(OM) < 2.5)
k0 = moy(P, calme) / moy(W, calme)
print(f"# océans 40° S-40° N, mois par mois ; P/W à l'air immobile (|ω| < 2,5) : {k0:.4f} /j")
print("classe\tmailles\tomega_moy\tP/W_/j\trapport_immobile")
bornes = [-200, -80, -60, -50, -40, -30, -25, -20, -15, -10, -5, -2.5, 2.5, 5, 10, 15, 20]
pts = []
for a, b in zip(bornes[:-1], bornes[1:]):
    s = s0 & (OM >= a) & (OM < b)
    if s.sum() == 0:
        continue
    r = moy(P, s) / moy(W, s) / k0
    om = moy(OM, s)
    print(f"[{a},{b})\t{s.sum()}\t{om:+.1f}\t{moy(P, s) / moy(W, s):.4f}\t{r:.2f}")
    if b <= 0:
        pts.append((om, r, s.sum()))
print("# g(ω) = 1 + k |ω| sous l'air qui monte (moindres carrés pondérés par les mailles, ω moyen de chaque classe)")
for lim in (-20, -30, -40, -60):
    q = [(abs(om), r - 1, n) for om, r, n in pts if om >= lim]
    x, y, n = map(np.array, zip(*q))
    k = (n * x * y).sum() / (n * x * x).sum()
    print(f"jusqu'à {lim} hPa/j : k = {k:.4f} ; g({lim}) = {1 + k * abs(lim):.2f}")

print("# moyenne zonale de ω500 sur les océans, par mois (hPa/j)")
print("mois\tmin\tlat_min\tdescente_N_max\tlat\tdescente_S_max\tlat")
def zonal(F):
    z = np.array([F[j][~LAND[j]].mean() if (~LAND[j]).sum() > 10 else np.nan for j in range(len(lat))])
    return z
rows = []
for mo in range(12):
    z = zonal(OM[mo])
    tr = np.abs(lat) <= 25
    jm = np.nanargmin(np.where(tr, z, np.nan))
    nN = (lat >= 15) & (lat <= 40)
    nS = (lat <= -15) & (lat >= -40)
    jn = np.nanargmax(np.where(nN, z, np.nan))
    js_ = np.nanargmax(np.where(nS, z, np.nan))
    rows.append((z[jm], lat[jm], z[jn], lat[jn], z[js_], lat[js_]))
    print(f"{mo + 1}\t{z[jm]:+.1f}\t{lat[jm]:+.1f}\t{z[jn]:+.1f}\t{lat[jn]:+.1f}\t{z[js_]:+.1f}\t{lat[js_]:+.1f}")
z = zonal(OM.mean(axis=0))
tr = np.abs(lat) <= 25
jm = np.nanargmin(np.where(tr, z, np.nan))
print(f"annuel\t{z[jm]:+.1f}\t{lat[jm]:+.1f}\tdescente max 15-40° N {np.nanmax(np.where((lat>=15)&(lat<=40), z, np.nan)):+.1f}"
      f"\t15-40° S {np.nanmax(np.where((lat<=-15)&(lat>=-40), z, np.nan)):+.1f}")
print("lat\tomega_annuel_oceans")
for j in range(len(lat)):
    if abs(lat[j]) <= 40:
        print(f"{lat[j]:+.1f}\t{z[j]:+.1f}")
