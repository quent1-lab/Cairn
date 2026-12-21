#!/usr/bin/env python3
"""NEI-b2a : la table de l'eau précipitable de l'air de la mer de la Terre selon |latitude|, pour le générateur.

La même que `pluie_mm.py` : NCEP R1 pr_wtr, moyenne annuelle 1991-2020, médiane des mailles de mer de chaque rangée
(land.nc > 0,5 écarté), Nord et Sud ensemble ; rangées de 2,5° de 0 à 90°. Écrit la table Rust (mm).

Usage : w_mer_table.py <dossier des .nc>
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D = sys.argv[1]
rd = lambda f, v: np.array(nc.Dataset(os.path.join(D, f))[v][:], dtype=float)
W = rd("pr_wtr.eatm.mon.ltm.1991-2020.nc", "pr_wtr").mean(0)
lat = rd("pr_wtr.eatm.mon.ltm.1991-2020.nc", "lat")
land = rd("land.nc", "land")[0] > 0.5
rows = sorted(set(np.round(np.abs(lat), 3)))
vals = []
for a in rows:
    m = np.isclose(np.abs(lat), a)
    v = W[m][~land[m]]
    vals.append(np.median(v) if v.size else float("nan"))
print(f"// |lat| de 0 à 90° par 2,5° ({len(rows)} valeurs) ; NaN : aucune maille de mer")
print("[" + ", ".join(f"{v:.2f}" for v in vals) + "]")
