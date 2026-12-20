#!/usr/bin/env python3
"""NEI, contre-lecture point 7 : la durée de la neige dépend-elle de la quantité de pluie ?

Un manteau neigeux par degré-jour sur les terres de la Terre (NCEP R1, grille T62, hors calottes) : la climatologie
journalière de l'air à 2 m (365 jours) et la pluie mensuelle de R1 (prate, portée sur chaque jour du mois) ; chaque
jour, la pluie tombe en neige si T < T_s, la neige fond de DDF × (T − 0) si T > 0 ; deux années de mise en route, la
troisième lue. Durée D = jours où la neige au sol ≥ 1 mm d'eau. La même chose avec la pluie × 0,2 et × 5, et DDF aux
bouts de sa fourchette (2 et 6 mm/°C/jour, ordre de grandeur de la littérature, à sourcer). Comparée à D1 de R1
(`terre.py`).

Usage : degre_jour.py <dossier des .nc>
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D = sys.argv[1]
rd = lambda f, v: np.array(nc.Dataset(os.path.join(D, f))[v][:], dtype=float)
T = rd("air.2m.gauss.day.ltm.1991-2020.nc", "air") - 273.15
Wr = rd("weasd.sfc.gauss.day.ltm.1991-2020.nc", "weasd")
P_m = rd("prate.sfc.mon.ltm.1991-2020.nc", "prate") * 86400.0
land = rd("land.sfc.gauss.nc", "land")[0] > 0.5
nd = T.shape[0]
P = P_m[np.minimum((np.arange(nd) / (nd / 12.0)).astype(int), 11)]
D1 = (Wr >= 1.0).sum(0)
keep = land & (D1 < nd) & ((T < 0).any(0))
Tk, Pk, D1k = T[:, keep], P[:, keep], D1[keep]


def run(pf=1.0, ddf=3.0, ts=0.0):
    swe = np.zeros(Tk.shape[1])
    days = np.zeros(Tk.shape[1])
    for year in range(3):
        for d in range(nd):
            t = Tk[d]
            swe += np.where(t < ts, pf * Pk[d], 0.0)
            swe = np.maximum(swe - ddf * np.maximum(t, 0.0), 0.0)
            if year == 2:
                days += swe >= 1.0
    return days


base = run()
print(f"mailles de terre à froid, hors calottes : {keep.sum()}")
print(f"degré-jour (P × 1, DDF 3, neige sous 0 °C) contre D1 de R1 : écart médian {np.median(base - D1k):+.0f} j, "
      f"|écart| médian {np.median(np.abs(base - D1k)):.0f} j, corrélation {np.corrcoef(base, D1k)[0, 1]:.3f}")
for nom, kw in (("P × 0,2", dict(pf=0.2)), ("P × 5", dict(pf=5.0)), ("DDF 2", dict(ddf=2.0)), ("DDF 6", dict(ddf=6.0)),
                ("neige sous + 1 °C", dict(ts=1.0))):
    x = run(**kw)
    dd = x - base
    sel = base >= 30
    print(f"{nom:18s} : durée − base, médiane {np.median(dd[sel]):+.0f} j (p10 {np.percentile(dd[sel], 10):+.0f}, "
          f"p90 {np.percentile(dd[sel], 90):+.0f}) sur les {sel.sum()} mailles à ≥ 30 j de neige")
