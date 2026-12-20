#!/usr/bin/env python3
"""J2-c : le cycle annuel de la température de l'air de la Terre, par latitude, sur terre et sur mer.

Données (NOAA PSL, NCEP-NCAR Reanalysis 1, climatologie mensuelle 1991-2020, à télécharger dans <dossier>) :
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface/air.sig995.mon.ltm.1991-2020.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis/surface/land.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis/surface/hgt.sfc.nc
Grille de 2,5° (nœuds 0° + 2,5° k), air à sigma 0,995 (≈ 40 m au-dessus du sol), °C.

Pour chaque nœud : moyenne annuelle (12 mois), harmonique annuelle (amplitude A1 = demi-écart d'une sinusoïde,
retard du maximum sur le solstice d'été local, en jours ; mois centrés au jour 15 + 30,4 k), part de variance
qu'elle porte. T0 = la moyenne ramenée au niveau de la mer à 6,5 °C/km (le gradient du modèle). Sorties par bande de 5° de |latitude|, Nord et Sud à part, terre (masque > 0,5) et mer :
  T moyenne, T0 (niveau de la mer), altitude médiane, A1 médiane (p10, p90), retard médian, part de variance de l'harmonique annuelle ;
puis, sur terre, A1 contre la continentalité : la part de terres lissée sur un disque de rayon L (500, 1 000,
2 000 km), corrélation de rang par bande.

Usage : terre.py <dossier des fichiers .nc>   (numpy et netCDF4 requis)
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D = sys.argv[1]
T = np.array(nc.Dataset(os.path.join(D, "air.sig995.mon.ltm.1991-2020.nc"))["air"][:], dtype=float)
if T.mean() > 100:  # kelvins
    T -= 273.15
ds = nc.Dataset(os.path.join(D, "land.nc"))
lat = np.array(ds["lat"][:])  # 90 → -90
lon = np.array(ds["lon"][:])
LAND = np.array(ds["land"][0]) > 0.5
nlat, nlon = LAND.shape
Z = np.maximum(np.array(nc.Dataset(os.path.join(D, "hgt.sfc.nc"))["hgt"][0], dtype=float), 0.0)

# Harmonique annuelle : jour du milieu de chaque mois.
day = 15.2 + 30.44 * np.arange(12)
ang = 2 * np.pi * day / 365.25
a = (T * np.cos(ang)[:, None, None]).sum(axis=0) * 2 / 12
b = (T * np.sin(ang)[:, None, None]).sum(axis=0) * 2 / 12
MEAN = T.mean(axis=0)
A1 = np.hypot(a, b)
# Jour du maximum de l'harmonique, puis retard sur le solstice d'été local (172 au Nord, 355 au Sud).
peak = (np.arctan2(b, a) % (2 * np.pi)) * 365.25 / (2 * np.pi)
solstice = np.where(lat > 0, 172.0, 355.0)[:, None]
LAG = (peak - solstice + 182.6) % 365.25 - 182.6
VAR = ((T - MEAN) ** 2).mean(axis=0)
T0 = MEAN + 6.5 * Z / 1000.0
SHARE = np.where(VAR > 0, 0.5 * A1 ** 2 / np.maximum(VAR, 1e-12), np.nan)


def disk_share(L_km):
    """Part de terres dans un disque de rayon L_km autour de chaque nœud (distance sur la sphère)."""
    R = 6371.0
    phi = np.radians(lat)[:, None]
    lam = np.radians(lon)[None, :]
    x, y, z = np.cos(phi) * np.cos(lam), np.cos(phi) * np.sin(lam), np.sin(phi) * np.ones_like(lam)
    P = np.stack([x.ravel(), y.ravel(), z.ravel()], axis=1)
    w = np.cos(phi).repeat(nlon, axis=1).ravel()
    land = LAND.ravel().astype(float)
    cosmax = np.cos(L_km / R)
    out = np.empty(P.shape[0])
    for i in range(P.shape[0]):
        m = P @ P[i] >= cosmax
        out[i] = (w[m] * land[m]).sum() / w[m].sum()
    return out.reshape(nlat, nlon)


def rank(v):
    r = np.empty(len(v))
    r[np.argsort(v)] = np.arange(len(v))
    return r


def q(v, p):
    return np.nanpercentile(v, p) if len(v) else np.nan


print("# Cycle annuel de l'air (NCEP R1, sig995, 1991-2020) ; A1 = demi-amplitude de l'harmonique annuelle (°C)")
print("# retard = jours du maximum après le solstice d'été local ; part = variance portée par l'harmonique annuelle")
print("hem,bande,surface,n,T_moy,T0_moy,z_med,A1_p10,A1_med,A1_p90,retard_med,part_med")
for hem, sel in (("N", lat > 0), ("S", lat < 0)):
    for lo in range(0, 90, 5):
        band = sel & (np.abs(lat) >= lo) & (np.abs(lat) < lo + 5)
        for name, mask in (("terre", LAND), ("mer", ~LAND)):
            m = band[:, None] & mask
            n = int(m.sum())
            if n < 3:
                continue
            print(f"{hem},{lo}-{lo + 5},{name},{n},{MEAN[m].mean():.1f},{T0[m].mean():.1f},{np.median(Z[m]):.0f},{q(A1[m], 10):.1f},{np.median(A1[m]):.1f},"
                  f"{q(A1[m], 90):.1f},{np.median(LAG[m]):.0f},{np.median(SHARE[m]):.2f}")

print()
print("# Sur terre : corrélation de rang de A1 avec la part de terres dans un disque de rayon L (par bande de 10°)")
print("hem,bande,n,r_500,r_1000,r_2000,pente_1000_C_par_part")
shares = {L: disk_share(L) for L in (500, 1000, 2000)}
for hem, sel in (("N", lat > 0), ("S", lat < 0)):
    for lo in range(0, 80, 10):
        band = sel & (np.abs(lat) >= lo) & (np.abs(lat) < lo + 10)
        m = band[:, None] & LAND
        n = int(m.sum())
        if n < 8:
            continue
        rs = []
        for L in (500, 1000, 2000):
            s = shares[L][m]
            rs.append(np.corrcoef(rank(A1[m]), rank(s))[0, 1])
        s = shares[1000][m]
        slope = np.polyfit(s, A1[m], 1)[0] if s.std() > 0 else np.nan
        print(f"{hem},{lo}-{lo + 10},{n},{rs[0]:.2f},{rs[1]:.2f},{rs[2]:.2f},{slope:.1f}")

print()
print("# Loi zonale (J2-c1) : T0 de la bande de 5° centrée sur `centre`, terre et mer ensemble, pondérée par l'aire")
print("# (cos φ) ; rangées de nœuds lo, lo + 2,5, lo + 5 aux poids ½, 1, ½ (trapèze : la bande vraie, centrée) ;")
print("# loi = moyenne des deux hémisphères sous 60° ; à partir de la bande 60-65° (qui touche la côte de l'Antarctique")
print("# à 65° S, 2 500 m, qui ne se ramène pas par 6,5 °C/km), le Nord seul, sans le Groenland (même raison ; terres de")
print("# 59° à 84° N, 75° à 10° O).")
print("bande,centre,T0_N,T0_S,T0_loi,T0_N_sans_Groenland")
W = np.cos(np.radians(lat))[:, None] * np.ones((1, nlon))
lon_w = np.where(lon > 180, lon - 360, lon)
GROEN = LAND & (lat[:, None] >= 59) & (lat[:, None] <= 84) & (lon_w[None, :] >= -75) & (lon_w[None, :] <= -10)


def bande(hem, lo, masque=None):
    num = den = 0.0
    for d, poids in ((0.0, 0.5), (2.5, 1.0), (5.0, 0.5)):
        r = np.where(np.isclose(lat, (lo + d) if hem == "N" else -(lo + d)))[0]
        if len(r) == 0:
            continue
        w = W[r[0]] * poids
        if masque is not None:
            w = w * ~masque[r[0]]
        num += (T0[r[0]] * w).sum()
        den += w.sum()
    return num / den


for lo in range(0, 90, 5):
    n, s_ = bande("N", lo), bande("S", lo)
    ng = bande("N", lo, GROEN)
    law = ng if lo >= 60 else 0.5 * (n + s_)
    print(f"{lo}-{lo + 5},{lo + 2.5},{n:.2f},{s_:.2f},{law:.2f},{ng:.2f}")
