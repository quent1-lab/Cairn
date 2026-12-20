#!/usr/bin/env python3
"""NEI : ce qui fixe la neige au sol sur les terres de la Terre — la durée, l'épaisseur.

Données (NOAA PSL, NCEP-NCAR Reanalysis 1, grille gaussienne T62, climatologies 1991-2020, dans <dossier>) :
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface_gauss/weasd.sfc.gauss.day.ltm.1991-2020.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface_gauss/air.2m.gauss.day.ltm.1991-2020.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface_gauss/prate.sfc.mon.ltm.1991-2020.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis/surface_gauss/land.sfc.gauss.nc
weasd : équivalent en eau de la neige au sol (kg/m² = mm d'eau), climatologie journalière (365 jours) ; air : air à
2 m (K), climatologie journalière ; prate : pluie et neige (kg/m²/s), climatologie mensuelle.

Par maille de terre (land > 0,5), hors calottes (neige ≥ 1 mm les 365 jours) :
  D1, D10  : jours de neige au sol (≥ 1 mm, ≥ 10 mm d'eau) ;
  W        : équivalent en eau au maximum de l'année (mm) ;
  N0       : jours de climatologie sous 0 °C ;
  N0s      : la même chose lue sur la sinusoïde de la maille (moyenne + harmonique annuelle : tout ce que le globe sait
             de sa température, J2-c2) ;
  S        : la pluie tombée les jours sous 0 °C (mm ; prate mensuelle portée sur chaque jour du mois).
Sorties : médianes par bande de 10° de |latitude|, Nord et Sud ; corrélations de rang et ajustements D1 ~ N0,
D1 ~ N0s, W ~ S, W ~ N0 sur toutes les mailles à neige.

Usage : terre.py <dossier des fichiers .nc>   (numpy et netCDF4 requis)
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D = sys.argv[1]
rd = lambda f, v: np.array(nc.Dataset(os.path.join(D, f))[v][:], dtype=float)
W_d = rd("weasd.sfc.gauss.day.ltm.1991-2020.nc", "weasd")  # (365, lat, lon), mm
T_d = rd("air.2m.gauss.day.ltm.1991-2020.nc", "air") - 273.15
P_m = rd("prate.sfc.mon.ltm.1991-2020.nc", "prate") * 86400.0  # mm/jour
land = rd("land.sfc.gauss.nc", "land")[0] > 0.5
lat = rd("land.sfc.gauss.nc", "lat")

ndays = W_d.shape[0]
month_of_day = np.minimum((np.arange(ndays) / (ndays / 12.0)).astype(int), 11)
P_d = P_m[month_of_day]  # (365, lat, lon)

D1 = (W_d >= 1.0).sum(0)
D10 = (W_d >= 10.0).sum(0)
Wmax = W_d.max(0)
cold = T_d < 0.0
N0 = cold.sum(0)
S = (P_d * cold).sum(0)

# La sinusoïde de chaque maille : moyenne + harmonique annuelle.
t = 2 * np.pi * (np.arange(ndays) + 0.5) / ndays
c, s = np.cos(t), np.sin(t)
T0 = T_d.mean(0)
a = 2 * np.tensordot(c, T_d, (0, 0)) / ndays
b = 2 * np.tensordot(s, T_d, (0, 0)) / ndays
T_sin = T0[None] + a[None] * c[:, None, None] + b[None] * s[:, None, None]
N0s = (T_sin < 0.0).sum(0)
A1 = np.hypot(a, b)

ice = D1 >= ndays
LAT = np.repeat(lat[:, None], land.shape[1], 1)
keep = land & ~ice


def rank_corr(x, y):
    rx, ry = np.argsort(np.argsort(x)), np.argsort(np.argsort(y))
    return np.corrcoef(rx, ry)[0, 1]


print(f"mailles de terre {land.sum()}, calottes {(land & ice).sum()}, terre hors calottes {keep.sum()}")
print()
print("bande | n | N0 | N0s | D1 | D10 | W mm | S mm | W/S | T0 | A1   (médianes ; Nord puis Sud)")
for hemi, sign in (("N", 1), ("S", -1)):
    for lo in range(0, 90, 10):
        m = keep & (sign * LAT >= lo) & (sign * LAT < lo + 10)
        if m.sum() < 3:
            continue
        snow = m & (Wmax >= 1.0)
        ws = np.median(Wmax[snow] / np.maximum(S[snow], 1e-9)) if snow.sum() >= 3 else float("nan")
        print(f"{hemi} {lo:2d}-{lo+10:2d} | {m.sum():4d} | {np.median(N0[m]):5.0f} | {np.median(N0s[m]):5.0f} | "
              f"{np.median(D1[m]):5.0f} | {np.median(D10[m]):5.0f} | {np.median(Wmax[m]):6.1f} | {np.median(S[m]):6.1f} | "
              f"{ws:5.2f} | {np.median(T0[m]):6.1f} | {np.median(A1[m]):5.1f}")

print()
m = keep & ((N0 > 0) | (D1 > 0))
x, y = N0[m], D1[m]
print(f"mailles à froid ou à neige : {m.sum()}")
print(f"D1 ~ N0  : rang {rank_corr(x, y):.3f}, pente {np.polyfit(x, y, 1)[0]:.3f}, ordonnée {np.polyfit(x, y, 1)[1]:.1f}, "
      f"écart absolu médian {np.median(np.abs(y - x)):.0f} j, D1 - N0 médian {np.median(y - x):+.0f} j (p10 {np.percentile(y - x, 10):+.0f}, p90 {np.percentile(y - x, 90):+.0f})")
x2 = N0s[m]
print(f"D1 ~ N0s : rang {rank_corr(x2, y):.3f}, D1 - N0s médian {np.median(y - x2):+.0f} j (p10 {np.percentile(y - x2, 10):+.0f}, p90 {np.percentile(y - x2, 90):+.0f})")
print(f"N0s - N0 : médian {np.median(x2 - x):+.0f} j (p10 {np.percentile(x2 - x, 10):+.0f}, p90 {np.percentile(x2 - x, 90):+.0f})")
ms = keep & (Wmax >= 1.0) & (S > 0)
print(f"W ~ S    : rang {rank_corr(S[ms], Wmax[ms]):.3f} ; W ~ N0 : rang {rank_corr(N0[ms], Wmax[ms]):.3f} ; "
      f"W/S médian {np.median(Wmax[ms] / S[ms]):.2f} (p10 {np.percentile(Wmax[ms] / S[ms], 10):.2f}, p90 {np.percentile(Wmax[ms] / S[ms], 90):.2f}) ; mailles {ms.sum()}")
# Où la neige ne suit pas le froid : du froid sans neige (sec), de la neige sans froid (montagne, fonte lente).
dry = keep & (N0 >= 60) & (D1 < 0.5 * N0)
print(f"froid ≥ 60 j mais neige < la moitié : {dry.sum()} mailles, S médian {np.median(S[dry]) if dry.sum() else float('nan'):.0f} mm "
      f"(contre {np.median(S[keep & (N0 >= 60) & ~dry]):.0f} mm ailleurs)")
