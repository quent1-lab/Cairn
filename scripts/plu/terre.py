#!/usr/bin/env python3
"""PLU : la saison des pluies sur les terres de la Terre, par bande de latitude.

Données : GPCP v2.3, moyennes mensuelles 1991-2020 (precip.mon.ltm.1991-2020.nc, mm/jour, 2,5°) et le masque terre/mer
de NCEP-NCAR R1 (land.nc, une maille compte si land > 0,5), ceux de `scripts/hum2b/terre.py`, dans <dossier>.

Par maille de terre (|lat| < 70°), sur les 12 mois :
  - P0 : la moyenne annuelle (mm/jour) ;
  - r1 : l'amplitude relative de l'harmonique annuelle (A1 / P0) ; r2 : celle de l'harmonique semi-annuelle ;
  - SI : l'indice de saisonnalité de Walsh et Lawler (1981), (1 / R) Σ |x_m − R / 12|, R le total annuel
    (< 0,2 très régulier ; 0,4-0,6 une courte saison plus sèche ; 0,6-0,8 saisonnier ; 0,8-1 une longue saison sèche ;
    ≥ 1 la plupart de la pluie en 3 mois ou moins) ;
  - sec : le nombre de mois sous la moitié de la moyenne (P_m < P0 / 2) ;
  - hiver : le maximum de l'harmonique annuelle tombe dans le semestre froid local (octobre-mars au Nord,
    avril-septembre au Sud : la pluie d'hiver, méditerranéenne).
Puis, par bande de 5° de |latitude| et par hémisphère : médianes pondérées par l'aire (cos φ), quartiles de SI, part
des terres à 3 mois secs ou plus et part à pluie d'hiver. Le lissage à 3 moments du modèle (une fonction quadratique
de c = cos 2πt) est donné à part : r1, r2 et SI de la série projetée sur {1, cos 2πt, cos² 2πt} après avoir calé
t = 0 sur le maximum de l'harmonique annuelle (ce que 3 moments symétriques peuvent rendre au mieux).

Usage : terre.py <dossier des fichiers .nc>   (numpy et netCDF4 requis)
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D = sys.argv[1]
g = nc.Dataset(os.path.join(D, "precip.mon.ltm.1991-2020.nc"))
glat, glon = np.array(g["lat"][:]), np.array(g["lon"][:])
P = np.array(g["precip"][:], dtype=float)  # (12, lat, lon), mm/jour
ds = nc.Dataset(os.path.join(D, "land.nc"))
lat, lon = np.array(ds["lat"][:]), np.array(ds["lon"][:])
LAND = np.array(ds["land"][0]) > 0.5
gi = np.array([np.argmin(np.abs(lat - y)) for y in glat])
gk = np.array([np.argmin(np.abs(((lon - x) + 180) % 360 - 180)) for x in glon])
GLAND = LAND[np.ix_(gi, gk)]

m = np.arange(12)
th = 2 * np.pi * (m + 0.5) / 12  # milieu des mois, t = 0 au 1er janvier
P0 = P.mean(axis=0)
c1 = (P * np.cos(th)[:, None, None]).mean(axis=0) * 2
s1 = (P * np.sin(th)[:, None, None]).mean(axis=0) * 2
c2 = (P * np.cos(2 * th)[:, None, None]).mean(axis=0) * 2
s2 = (P * np.sin(2 * th)[:, None, None]).mean(axis=0) * 2
with np.errstate(divide="ignore", invalid="ignore"):
    r1 = np.hypot(c1, s1) / P0
    r2 = np.hypot(c2, s2) / P0
    R = P.sum(axis=0)
    SI = np.abs(P - R / 12).sum(axis=0) / R
dry = (P < P0 / 2).sum(axis=0)
phase = np.arctan2(s1, c1) % (2 * np.pi)  # angle du maximum, t = 0 au 1er janvier
month_max = phase / (2 * np.pi) * 12  # en mois depuis le 1er janvier (0,5 = mi-janvier)
north = glat[:, None] > 0
cold = np.where(north, (month_max >= 9) | (month_max < 3), (month_max >= 3) & (month_max < 9))

# Le lissage à 3 moments : t mesuré depuis le maximum, la série projetée par moindres carrés sur {1, cos, cos²}.
def smooth3(series, ph):
    t = th - ph
    X = np.stack([np.ones(12), np.cos(t), np.cos(t) ** 2], axis=1)
    coef, *_ = np.linalg.lstsq(X, series, rcond=None)
    fit = X @ coef
    a0 = fit.mean()
    f1 = 2 * np.abs((fit * np.cos(t)).mean())
    f2 = 2 * np.abs((fit * np.cos(2 * t)).mean())
    si = np.abs(fit - fit.sum() / 12).sum() / fit.sum()
    return f1 / a0, f2 / a0, si

W = np.cos(np.radians(glat))[:, None] * np.ones_like(P0)


def wq(v, w, q):
    o = np.argsort(v)
    v, w = v[o], w[o]
    c = np.cumsum(w) / w.sum()
    return v[np.searchsorted(c, q)]


print("hem,bande,n,P0,r1,r2,SI_q25,SI,SI_q75,sec3,hiver,r1_3m,r2_3m,SI_3m")
for hem, sel in (("N", glat > 0), ("S", glat < 0)):
    for lo in range(0, 70, 5):
        band = (np.abs(glat) >= lo) & (np.abs(glat) < lo + 5) & sel
        mask = GLAND & band[:, None] & (P0 > 0.05)
        n = int(mask.sum())
        if n < 5:
            continue
        w = W[mask]
        ii, kk = np.nonzero(mask)
        sm = np.array([smooth3(P[:, i, k], phase[i, k]) for i, k in zip(ii, kk)])
        f = lambda v: wq(v, w, 0.5)
        print(
            f"{hem},{lo}-{lo+5},{n},{f(P0[mask]):.2f},{f(r1[mask]):.2f},{f(r2[mask]):.2f},"
            f"{wq(SI[mask], w, 0.25):.2f},{f(SI[mask]):.2f},{wq(SI[mask], w, 0.75):.2f},"
            f"{(w * (dry[mask] >= 3)).sum() / w.sum():.2f},{(w * cold[mask]).sum() / w.sum():.2f},"
            f"{f(sm[:, 0]):.2f},{f(sm[:, 1]):.2f},{f(sm[:, 2]):.2f}"
        )
