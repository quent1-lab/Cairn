#!/usr/bin/env python3
"""VLO, mesure 2 : la loi « terres → pression → vent » sur la Terre, moyenne annuelle.

1. Par bande de 5° de latitude (chaque hémisphère), la pente A (hPa par unité de part de terres) de la régression de
   p* (pression au niveau de la mer moins sa moyenne de bande) sur terres* (part de terres lissée sur ±L° de longitude
   et ±5° de latitude, moins sa moyenne de bande), et la corrélation.
2. Le vent tiré d'une pression par l'équilibre Coriolis + pression + frottement linéaire r :
   v = −(r G − f k×G) / (r² + f²), G = ∇p / ρ. Deux pressions : p̂ = A(φ) · terres* (la loi), et p* observée (contrôle
   du modèle de vent). Comparé à v* et u* observés : corrélation et rapport des σ, par bande.

Données : celles de terre.py, plus
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface/slp.mon.ltm.1991-2020.nc
Usage : loi.py <dossier> [L en degrés, 20] [r en 1/jour, 1]
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D = sys.argv[1]
L = float(sys.argv[2]) if len(sys.argv) > 2 else 20.0
RF = (float(sys.argv[3]) if len(sys.argv) > 3 else 1.0) / 86400.0
A_E, OMEGA, RHO = 6.371e6, 7.292e-5, 1.2

U = np.array(nc.Dataset(os.path.join(D, "uwnd.sig995.mon.ltm.1991-2020.nc"))["uwnd"][:]).mean(axis=0)
V = np.array(nc.Dataset(os.path.join(D, "vwnd.sig995.mon.ltm.1991-2020.nc"))["vwnd"][:]).mean(axis=0)
P = np.array(nc.Dataset(os.path.join(D, "slp.mon.ltm.1991-2020.nc"))["slp"][:]).mean(axis=0)  # hPa
ds = nc.Dataset(os.path.join(D, "land.nc"))
lat = np.array(ds["lat"][:])
LAND = (np.array(ds["land"][0]) > 0.5).astype(float)
nlat, nlon = LAND.shape
phi = np.radians(lat)[:, None] * np.ones((1, nlon))
north = phi > 0


def smooth(field, L):
    k = int(round(L / 2.5))
    out = sum(np.roll(field, s, axis=1) for s in range(-k, k + 1)) / (2 * k + 1)
    o2 = np.zeros_like(out)
    for j in range(nlat):
        js = [jj for jj in range(j - 2, j + 3) if 0 <= jj < nlat]
        o2[j] = out[js].mean(axis=0)
    return o2


def star(x):
    return x - x.mean(axis=1, keepdims=True)


Ls = star(smooth(LAND, L))
Ps = star(P)
Us, Vs = star(U), star(V)


def band_rows(a, hemi):
    return [j for j in range(nlat) if (lat[j] > 0) == (hemi == "N") and lat[j] != 0 and a <= abs(lat[j]) < a + 5]


# 1. La loi A(φ) par bande.
A = np.zeros(nlat)
law = []
for hemi in ("N", "S"):
    for a in range(0, 90, 5):
        js = band_rows(a, hemi)
        if not js:
            continue
        w = np.cos(np.radians(lat[js]))[:, None] * np.ones((1, nlon))
        x, y = Ls[js], Ps[js]
        sxx = (w * x * x).sum()
        slope = (w * x * y).sum() / sxx if sxx > 0 else 0.0
        r = (w * x * y).sum() / np.sqrt(sxx * (w * y * y).sum()) if sxx > 0 else float("nan")
        for j in js:
            A[j] = slope
        law.append((hemi, a, slope, r))
PH = A[:, None] * Ls


def wind_from(p):
    """Vent (u, v vers le nord) en m/s tiré d'une pression en hPa."""
    pp = p * 100.0
    dlam = np.radians(2.5)
    dpdx = (np.roll(pp, -1, axis=1) - np.roll(pp, 1, axis=1)) / (2 * dlam * A_E * np.maximum(np.cos(phi), 1e-3))
    dpdy = np.zeros_like(pp)
    dpdy[1:-1] = (pp[:-2] - pp[2:]) / (2 * dlam * A_E)  # lat décroît avec j
    gx, gy = dpdx / RHO, dpdy / RHO
    f = 2 * OMEGA * np.sin(phi)
    den = RF**2 + f**2
    # k × G = (−gy, gx)
    u = -(RF * gx - f * (-gy)) / den
    v = -(RF * gy - f * gx) / den
    return u, v


uh, vh = wind_from(PH)
uo, vo = wind_from(Ps)


def corr_ratio(js, a, b):
    w = np.cos(np.radians(lat[js]))[:, None] * np.ones((1, nlon))
    x, y = a[js] - (w * a[js]).sum() / w.sum(), b[js] - (w * b[js]).sum() / w.sum()
    r = (w * x * y).sum() / np.sqrt((w * x * x).sum() * (w * y * y).sum())
    return r, np.sqrt((w * x * x).sum() / (w * y * y).sum())


print(f"L = {L}°, r = {RF * 86400:.2f} / jour")
print("hémi |lat|   A (hPa)  r(p*,terres*) | loi : r(v), σv/σv*, r(u), σu/σu* | p* observée : r(v), σ, r(u), σ")
for hemi, a, slope, r in law:
    js = band_rows(a, hemi)
    rv, sv = corr_ratio(js, vh, Vs)
    ru, su = corr_ratio(js, uh, Us)
    rvo, svo = corr_ratio(js, vo, Vs)
    ruo, suo = corr_ratio(js, uo, Us)
    print(f"  {hemi}  {a:2d}-{a+5:<2d} {slope:8.2f} {r:7.2f}       | {rv:5.2f} {sv:5.2f} {ru:5.2f} {su:5.2f} | {rvo:5.2f} {svo:5.2f} {ruo:5.2f} {suo:5.2f}")
