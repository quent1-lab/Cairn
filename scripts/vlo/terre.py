#!/usr/bin/env python3
"""VLO : la part du vent de surface de la Terre qui varie avec la longitude, moyenne annuelle, et son lien aux terres.

Données (NOAA PSL, NCEP-NCAR Reanalysis 1, à télécharger dans <dossier>) :
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface/uwnd.sig995.mon.ltm.1991-2020.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface/vwnd.sig995.mon.ltm.1991-2020.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis/surface/land.nc
Grille de 2,5° (nœuds 0° + 2,5° k). Moyenne annuelle = moyenne des 12 mois.

Sorties, par bande de 5° de |latitude| (v compté vers le pôle de l'hémisphère), Nord et Sud à part puis ensemble :
  ū, v̄ (moyennes zonales), σ(u*), σ(v*) (écarts-types le long de la bande des écarts à la moyenne zonale) ;
  r(v*, pente vers l'est de la part de terres lissée sur ±L° de longitude et ±5° de latitude), pour L = 10, 20, 40°.

Usage : terre.py <dossier des fichiers .nc>   (numpy et netCDF4 requis)
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D = sys.argv[1]
U = np.array(nc.Dataset(os.path.join(D, "uwnd.sig995.mon.ltm.1991-2020.nc"))["uwnd"][:]).mean(axis=0)
V = np.array(nc.Dataset(os.path.join(D, "vwnd.sig995.mon.ltm.1991-2020.nc"))["vwnd"][:]).mean(axis=0)
ds = nc.Dataset(os.path.join(D, "land.nc"))
lat = np.array(ds["lat"][:])  # 90 → -90
LAND = (np.array(ds["land"][0]) > 0.5).astype(float)
nlat, nlon = LAND.shape
NORTH = (lat > 0)[:, None]
VP = np.where(NORTH, V, -V)  # vers le pôle


def smooth(field, L):
    """Moyenne glissante sur ±L° de longitude (périodique) et ±5° de latitude."""
    k = int(round(L / 2.5))
    out = np.zeros_like(field)
    for s in range(-k, k + 1):
        out += np.roll(field, s, axis=1)
    out /= 2 * k + 1
    o2 = np.zeros_like(out)
    for j in range(nlat):
        js = [jj for jj in range(j - 2, j + 3) if 0 <= jj < nlat]
        o2[j] = out[js].mean(axis=0)
    return o2


def east_slope(field):
    return (np.roll(field, -1, axis=1) - np.roll(field, 1, axis=1)) / 5.0  # par degré


slopes = {L: east_slope(smooth(LAND, L)) for L in (10, 20, 40)}


def rows(sel):
    return [j for j in range(nlat) if sel(lat[j])]


def band(js):
    w = np.cos(np.radians(lat[js]))
    ub = U[js].mean(axis=1)
    vb = VP[js].mean(axis=1)
    us = U[js] - ub[:, None]
    vs = VP[js] - vb[:, None]
    W = w[:, None] * np.ones((1, nlon))
    su = np.sqrt((W * us**2).sum() / W.sum())
    sv = np.sqrt((W * vs**2).sum() / W.sum())
    rs = []
    for L in (10, 20, 40):
        x = slopes[L][js].ravel()
        y = vs.ravel()
        ww = W.ravel()
        xm, ym = (ww * x).sum() / ww.sum(), (ww * y).sum() / ww.sum()
        cov = (ww * (x - xm) * (y - ym)).sum()
        den = np.sqrt((ww * (x - xm) ** 2).sum() * (ww * (y - ym) ** 2).sum())
        rs.append(cov / den if den > 0 else float("nan"))
    terre = (W * LAND[js]).sum() / W.sum()
    return (w * ub).sum() / w.sum(), (w * vb).sum() / w.sum(), su, sv, rs, terre


for name, hemi in (("Nord", lambda la: la > 0), ("Sud", lambda la: la < 0), ("Les deux", lambda la: la != 0)):
    print(f"\n{name} : |lat|   ū     v̄    σu*   σv*   r10   r20   r40   terres")
    for a in range(0, 90, 5):
        js = rows(lambda la, a=a: hemi(la) and a <= abs(la) < a + 5)
        if not js:
            continue
        ub, vb, su, sv, rs, t = band(js)
        print(f"   {a:2d}-{a+5:<2d} {ub:6.2f} {vb:5.2f} {su:5.2f} {sv:5.2f} " + " ".join(f"{r:5.2f}" for r in rs) + f"  {t:4.2f}")
