#!/usr/bin/env python3
"""NEI-a, A2 : la vitesse nette du transport de la vapeur sur la Terre, |Q| / W.

Q = (1/g) ∫ q (u, v) dp de 1000 à 300 hPa (NCEP-NCAR R1, climatologies mensuelles 1991-2020 de shum, uwnd, vwnd sur
les niveaux de pression ; l'écoulement moyen de chaque mois seulement : le transport par les perturbations, q'v', n'y
est pas) ; W = ∫ q dp / g sur les mêmes niveaux. Les niveaux sous le sol ne sont pas retirés (biais sur les hauts
plateaux : les mailles au-dessus de 1 000 m sont écartées).
Deux lectures : |Q̄| / W̄ (le vecteur moyen de l'année, le transport net) et la moyenne des |Q_m| / W_m des mois.
Sorties par bande de 10° de |latitude| (Nord et Sud confondus), terre et mer : médianes pondérées par l'aire, en m/s.

Usage : transport.py <dossier des .nc>   (shum, uwnd, vwnd .mon.ltm.1991-2020.nc, land.nc, hgt.sfc.nc de NCEP R1)
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D = sys.argv[1]
ds = lambda f: nc.Dataset(os.path.join(D, f))
q = ds("shum.mon.ltm.1991-2020.nc")
lev_q = np.array(q["level"][:], dtype=float)
Q = np.array(q["shum"][:], dtype=float) / 1000.0  # g/kg → kg/kg
U = ds("uwnd.mon.ltm.1991-2020.nc")
V = ds("vwnd.mon.ltm.1991-2020.nc")
lev_u = np.array(U["level"][:], dtype=float)
idx = [int(np.where(lev_u == l)[0][0]) for l in lev_q]
u = np.array(U["uwnd"][:], dtype=float)[:, idx]
v = np.array(V["vwnd"][:], dtype=float)[:, idx]
lat = np.array(q["lat"][:], dtype=float)
land = np.array(ds("land.nc")["land"][0], dtype=float) > 0.5
hgt = np.array(ds("hgt.sfc.nc")["hgt"][0], dtype=float)

# Épaisseurs des couches (Pa) par la règle des trapèzes sur les niveaux 1000 → 300.
p = lev_q * 100.0
dp = np.zeros_like(p)
dp[1:-1] = (p[:-2] - p[2:]) / 2
dp[0] = (p[0] - p[1]) / 2
dp[-1] = (p[-2] - p[-1]) / 2
g = 9.81
w = (Q * dp[None, :, None, None]).sum(1) / g  # (12, lat, lon), kg/m² = mm
qu = (Q * u * dp[None, :, None, None]).sum(1) / g
qv = (Q * v * dp[None, :, None, None]).sum(1) / g
net = np.hypot(qu.mean(0), qv.mean(0)) / w.mean(0)
monthly = (np.hypot(qu, qv) / w).mean(0)
alat = np.repeat(np.abs(lat)[:, None], land.shape[1], 1)
cw = np.cos(np.radians(alat))
ok = hgt < 1000


def wmed(x, wt):
    o = np.argsort(x)
    c = np.cumsum(wt[o])
    return x[o][np.searchsorted(c, 0.5 * c[-1])]


print("bande | W terre mm | net terre | mois terre | net mer | mois mer   (m/s, médianes pondérées)")
for lo in range(0, 70, 10):
    b = (alat >= lo) & (alat < lo + 10)
    mt, mm = b & land & ok, b & ~land
    print(f"{lo:2d}-{lo+10:2d} | {wmed(w.mean(0)[mt], cw[mt]):5.1f} | {wmed(net[mt], cw[mt]):5.2f} | {wmed(monthly[mt], cw[mt]):5.2f} | "
          f"{wmed(net[mm], cw[mm]):5.2f} | {wmed(monthly[mm], cw[mm]):5.2f}")
m = land & ok & (alat < 70)
print(f"terres |lat| < 70° : net {wmed(net[m], cw[m]):.2f} m/s, mois {wmed(monthly[m], cw[m]):.2f} m/s")
# Le pendant de l'étalon du modèle : v̄ est la magnitude moyenne du vent sur la sphère, pondérée par la surface ; la
# vitesse de transport moyenne de toute la Terre (terre et mer), en moyenne pondérée (pas en médiane).
allm = ok | ~land
for nom, x in (("net", net), ("mois", monthly)):
    print(f"Terre entière, moyenne pondérée : {nom} {np.average(x[allm], weights=cw[allm]):.2f} m/s")

# La longueur de recyclage qu'impliquent ces vitesses sur les terres, λρ = W u / E (van der Ent et Savenije 2011),
# E de la chaleur latente de NCEP R1 (grille gaussienne, portée sur la grille de 2,5° par le plus proche), en km.
gs = ds("lhtfl.sfc.mon.ltm.1991-2020.nc")
E_g = np.array(gs["lhtfl"][:], dtype=float).mean(0) / 2.5e6 * 86400.0  # W/m² → mm/jour
lat_g, lon_g = np.array(gs["lat"][:], dtype=float), np.array(gs["lon"][:], dtype=float)
lon = np.array(q["lon"][:], dtype=float)
ii = np.abs(lat_g[:, None] - lat[None, :]).argmin(0)
jj = np.abs(((lon_g[:, None] - lon[None, :]) + 180) % 360 - 180).argmin(0)
E = E_g[np.ix_(ii, jj)]
print("\nbande | E terre mm/j | λρ net km | λρ mois km   (terres, médianes pondérées ; E > 0,2 mm/j)")
for lo in range(0, 70, 10):
    b = (alat >= lo) & (alat < lo + 10) & land & ok & (E > 0.2)
    lam_n = w.mean(0) * net * 86.4 / E
    lam_m = w.mean(0) * monthly * 86.4 / E
    print(f"{lo:2d}-{lo+10:2d} | {wmed(E[b], cw[b]):5.2f} | {wmed(lam_n[b], cw[b]):6.0f} | {wmed(lam_m[b], cw[b]):6.0f}")
b = land & ok & (E > 0.2) & (alat < 70)
print(f"terres |lat| < 70° : λρ net {wmed((w.mean(0) * net * 86.4 / E)[b], cw[b]):.0f} km, mois {wmed((w.mean(0) * monthly * 86.4 / E)[b], cw[b]):.0f} km")
