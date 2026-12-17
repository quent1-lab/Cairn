#!/usr/bin/env python3
"""SUB : la pluie, l'eau précipitable et la vitesse verticale de la Terre, par latitude et par régime de vitesse verticale.

Données (climatologies mensuelles publiques de la NOAA PSL, à télécharger dans <dossier>) :
- GPCP v2.3, precip.mon.ltm.1991-2020.nc (pluie, mm/j, 2,5°, centres à 1,25° + 2,5° k) ;
- NCEP-NCAR Reanalysis 1, pr_wtr.mon.ltm.nc (eau précipitable, kg/m² = mm), omega.mon.ltm.nc (Pa/s), land.nc (masque) :
  grille de 2,5° aux nœuds 0° + 2,5° k.
La pluie est ramenée sur la grille NCEP par la moyenne des quatre mailles GPCP qui entourent chaque nœud. Moyennes
annuelles = moyenne des 12 mois. Moyennes de bande pondérées par cos(latitude).

Sorties :
1. par bande de 5° de |latitude| (les deux hémisphères ensemble), océans puis terres : P (mm/j), W (mm), P/W (1/j,
   rapport des moyennes) et son rapport à la moyenne mondiale 60° S-60° N, ω500 (hPa/j, positif = descente) ;
2. sur les océans de 40° S-40° N, P/W par classe de ω500 (hPa/j) : l'efficacité de la pluie selon la descente.

Adresses (2026-12-17 ; les chemins « ncep.reanalysis/Monthlies » répondent 403) :
  https://downloads.psl.noaa.gov/Datasets/gpcp/precip.mon.ltm.1991-2020.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface/pr_wtr.mon.ltm.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/pressure/omega.mon.ltm.nc
  https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis/surface/land.nc

Usage : climatologie.py <dossier des fichiers .nc>   (numpy et netCDF4 requis)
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

lat = np.array(w["lat"][:])  # 90 → -90
W = np.array(w["pr_wtr"][:]).mean(axis=0)
lev = list(np.array(o["level"][:]))
OM = np.array(o["omega"][:, lev.index(500.0)]).mean(axis=0) * 86400 / 100  # Pa/s → hPa/j
LAND = np.array(m["land"][0]) > 0.5

# GPCP (lat -88,75 → 88,75 ; lon 1,25 → 358,75) sur les nœuds NCEP : moyenne des 2 × 2 mailles voisines.
gp = np.array(g["precip"][:]).mean(axis=0)
glat = np.array(g["lat"][:])
P = np.full_like(W, np.nan)
for j, la in enumerate(lat):
    if abs(la) > 87.5:
        continue
    js = [int(np.argmin(np.abs(glat - (la - 1.25)))), int(np.argmin(np.abs(glat - (la + 1.25))))]
    for i in range(144):
        is_ = [(i - 1) % 144, i]  # mailles GPCP centrées à lon - 1,25 et lon + 1,25
        P[j, i] = gp[np.ix_(js, is_)].mean()

wt = np.cos(np.radians(lat))[:, None] * np.ones_like(W)
LAT = lat[:, None] * np.ones_like(W)


def moy(x, sel):
    s = sel & np.isfinite(x)
    return (x[s] * wt[s]).sum() / wt[s].sum()


tropo = np.abs(LAT) <= 60
k_mond = moy(P, tropo) / moy(W, tropo)
print(f"# climatologie : GPCP v2.3 1991-2020, NCEP R1 ltm ; P/W moyen 60° S-60° N : {k_mond:.4f} /j "
      f"(résidence {1 / k_mond:.1f} j)")
for nom, surf in (("océans", ~LAND), ("terres", LAND)):
    print(f"## {nom}")
    print("bande\tP_mm/j\tW_mm\tP/W_/j\trapport\tomega500_hPa/j")
    for b in range(0, 60, 5):
        s = surf & (np.abs(LAT) >= b) & (np.abs(LAT) < b + 5)
        if b == 0:
            s = surf & (np.abs(LAT) < 5)
        p, ww, om = moy(P, s), moy(W, s), moy(OM, s)
        print(f"{b}-{b + 5}\t{p:.2f}\t{ww:.1f}\t{p / ww:.4f}\t{p / ww / k_mond:.2f}\t{om:+.1f}")

print("## océans 40° S-40° N : P/W par classe de ω500 (hPa/j, positif = descente)")
print("omega500\tmailles\tP_mm/j\tW_mm\tP/W_/j\trapport")
s0 = ~LAND & (np.abs(LAT) <= 40)
bornes = [-200, -60, -40, -20, -10, 0, 10, 20, 30, 40, 60, 200]
for a, b in zip(bornes[:-1], bornes[1:]):
    s = s0 & (OM >= a) & (OM < b)
    if s.sum() == 0:
        continue
    p, ww = moy(P, s), moy(W, s)
    print(f"[{a},{b})\t{s.sum()}\t{p:.2f}\t{ww:.1f}\t{p / ww:.4f}\t{p / ww / k_mond:.2f}")

print("## régions (terres) : P, W, P/W, ω500")
print("région\tP_mm/j\tW_mm\tP/W_/j\trapport\tomega500_hPa/j")
LON = np.ones_like(W) * np.array(w["lon"][:])[None, :]
LON = np.where(LON > 180, LON - 360, LON)
for nom, (la0, la1, lo0, lo1) in {
    "Sahara 18-30N 10W-30E": (18, 30, -10, 30),
    "Arabie 17-28N 40-55E": (17, 28, 40, 55),
    "Australie 20-30S 120-140E": (-30, -20, 120, 140),
    "Kalahari-Namib 20-28S 14-24E": (-28, -20, 14, 24),
    "Congo 5S-5N 12-28E": (-5, 5, 12, 28),
    "Amazonie 10S-0 50-70W": (-10, 0, -70, -50),
    "Europe O 45-55N 5W-15E": (45, 55, -5, 15),
}.items():
    s = LAND & (LAT >= la0) & (LAT <= la1) & (LON >= lo0) & (LON <= lo1)
    p, ww, om = moy(P, s), moy(W, s), moy(OM, s)
    print(f"{nom}\t{p:.2f}\t{ww:.1f}\t{p / ww:.4f}\t{p / ww / k_mond:.2f}\t{om:+.1f}")

# Contre-lecture de SUB, points 1 et 2 : la loi f(ω) = max(0,34 ; 1 − 0,030 ω) appliquée maille par maille puis moyennée
# en bande (ce que vit la Terre), appliquée à la ω moyenne de la bande (ce que fait un modèle zonal), l'efficacité
# mesurée P/W rapportée à l'air immobile (0,885 de la moyenne), et la f du modèle (ω_pic = 14, divergence du vent
# −sin 3πλ, échelle D(30°)).
def f_loi(om):
    return np.where(om <= 0, 1.0, np.maximum(0.34, 1 - 0.030 * om))


def d_modele(phi):
    lam = np.radians(phi) / (np.pi / 2)
    return -3 * np.cos(3 * np.pi * lam) + 0.5 * np.sin(3 * np.pi * lam) * np.tan(np.radians(phi))


print("## f par bande : moyenne de f(ω local), f(ω moyen), P/W mesuré / 0,885, f du modèle (ω_pic = 14)")
print("bande\toc_moy_f\toc_f_moy\toc_mesure\tte_moy_f\tte_f_moy\tte_mesure\tmodele")
FL = f_loi(OM)
for b in range(0, 60, 5):
    ligne = [f"{b}-{b + 5}"]
    for surf in (~LAND, LAND):
        s = surf & (np.abs(LAT) >= b) & (np.abs(LAT) < b + 5) if b else surf & (np.abs(LAT) < 5)
        ligne += [f"{moy(FL, s):.2f}", f"{float(f_loi(np.array(moy(OM, s)))):.2f}", f"{moy(P, s) / moy(W, s) / k_mond / 0.885:.2f}"]
    dm = d_modele(b + 2.5) / d_modele(30.0)
    ligne.append(f"{float(f_loi(np.array(14 * dm))):.2f}")
    print("\t".join(ligne))
