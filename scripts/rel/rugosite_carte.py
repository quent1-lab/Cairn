"""REL — la carte de la rugosité des terres de la Terre, par cellule de 1°, sur ETOPO 2022 à 1 minute d'arc.

Source : ETOPO 2022 v1, 60 arc-s, surface (https://www.ngdc.noaa.gov/mgg/global/relief/ETOPO2022/data/60s/
60s_surface_elev_gtif/ETOPO_2022_v1_60s_N90W180_surface.tif, NOAA NCEI). Pixel ≈ 1,85 km en latitude.

Par cellule de 1° entre 60° S et 60° N : part de terre (> 0 m), altitude moyenne des terres, γ(L) pour L ≈ 3,7 km et
≈ 9,3 km (2 et 5 pixels en latitude ; en longitude, le nombre de pixels le plus proche de la même distance), sur les
paires de terre dont le premier point est dans la cellule. Écrit une ligne par cellule (`out/rel/carte_cellules.csv`),
puis les analyses :
- la distribution de γ à 9,3 km entre cellules, pondérée par la terre (à confronter aux tuiles de Copernicus,
  `rugosite_terre.py`, γ à 10,3 km : deux instruments qui doivent concorder) ;
- la **longueur de corrélation** de log γ : corrélation entre cellules de terre distantes de 1, 2, 4, 8, 16° en
  longitude et en latitude ;
- le lien entre rugosité et altitude moyenne (corrélation de rang, et γ médian par classe d'altitude).

Usage : PYTHONPATH=<pylib> ~/outils/pdfenv/bin/python scripts/rel/rugosite_carte.py <etopo60.tif> <sortie.csv>
(tifffile, imagecodecs, zarr).
"""
import math
import sys

import numpy as np
import tifffile
import zarr

PX = 60  # pixels par degré


def gam(strip, r0, r1, c0, c1, ly, lx):
    """Somme des carrés et paires pour les points de [r0, r1) × [c0, c1) de `strip` (avec marges), lags ly et lx."""
    s, n = 0.0, 0
    a = strip[r0:r1, c0:c1]
    for b in (strip[r0 + ly:r1 + ly, c0:c1], strip[r0:r1, c0 + lx:c1 + lx]):
        m = (a > 0) & (b > 0)
        d = (a - b)[m]
        s += float((d * d).sum())
        n += int(m.sum())
    return s, n


def rank(v):
    o = np.argsort(v)
    r = np.empty(len(v))
    r[o] = np.arange(len(v))
    return r


def main():
    src, out = sys.argv[1], sys.argv[2]
    z = zarr.open(tifffile.TiffFile(src).aszarr(), mode="r")
    rows, cols = z.shape
    assert rows == 180 * PX and cols == 360 * PX, z.shape
    marge = 12
    cells = {}
    with open(out, "w") as f:
        f.write("lat,lon,part_terre,alt_moy_m,gamma_3700m,gamma_9300m\n")
        for lat in range(59, -61, -1):  # lat = bord sud de la cellule ; la ligne 0 est 90° N
            r0 = (90 - (lat + 1)) * PX
            strip = np.asarray(z[r0:min(rows, r0 + PX + marge), :], dtype=np.float64)
            strip = np.concatenate([strip, strip[:, :marge * 4]], axis=1)  # la longitude boucle
            c = math.cos(math.radians(lat + 0.5))
            for lon in range(-180, 180):
                c0 = (lon + 180) * PX
                cell = strip[:PX, c0:c0 + PX]
                land = cell > 0
                pt = land.mean()
                if pt < 0.05:
                    continue
                g = []
                for ly in (2, 5):
                    lx = max(1, round(ly / c))
                    s, n = gam(strip, 0, PX, c0, c0 + PX, ly, lx)
                    g.append(math.sqrt(s / n) if n else float("nan"))
                alt = float(cell[land].mean())
                cells[(lat, lon)] = (pt * c, alt, g[0], g[1])
                f.write(f"{lat},{lon},{pt:.3f},{alt:.0f},{g[0]:.1f},{g[1]:.1f}\n")
    keys = [k for k, v in cells.items() if np.isfinite(v[3]) and v[3] > 0]
    w = np.array([cells[k][0] for k in keys])
    g9 = np.array([cells[k][3] for k in keys])
    g3 = np.array([cells[k][2] for k in keys])
    alt = np.array([cells[k][1] for k in keys])
    o = np.argsort(g9)
    cw = np.cumsum(w[o]) / w.sum()
    q = [float(g9[o][np.searchsorted(cw, x)]) for x in (0.1, 0.25, 0.5, 0.75, 0.9)]
    print(f"# ETOPO 2022 60 s, {len(keys)} cellules de 1° de terre (part de terre ≥ 5 %), 60° S - 60° N, pondérées par l'aire de terre")
    print(f"gamma_9300m entre cellules : p10 {q[0]:.0f} m, p25 {q[1]:.0f}, p50 {q[2]:.0f}, p75 {q[3]:.0f}, p90 {q[4]:.0f} ; p90/p10 {q[4] / q[0]:.1f}")
    o = np.argsort(g3)
    cw = np.cumsum(w[o]) / w.sum()
    q3 = [float(g3[o][np.searchsorted(cw, x)]) for x in (0.1, 0.5, 0.9)]
    print(f"gamma_3700m entre cellules : p10 {q3[0]:.0f} m, p50 {q3[1]:.0f}, p90 {q3[2]:.0f}")
    pooled9 = math.sqrt(float((w * g9 ** 2).sum() / w.sum()))
    print(f"gamma_9300m mis en commun (racine de la moyenne des carrés, pondérée) : {pooled9:.0f} m")
    lg = {k: math.log(cells[k][3]) for k in keys}
    print("distance_deg,axe,paires,correlation_log_gamma")
    for d in (1, 2, 4, 8, 16):
        for axe in ("lon", "lat"):
            a, b = [], []
            for (la, lo) in keys:
                k2 = (la, (lo + d + 180) % 360 - 180) if axe == "lon" else (la + d, lo)
                if k2 in lg:
                    a.append(lg[(la, lo)])
                    b.append(lg[k2])
            if len(a) > 30:
                print(f"{d},{axe},{len(a)},{np.corrcoef(a, b)[0, 1]:.3f}")
    rho = np.corrcoef(rank(alt), rank(g9))[0, 1]
    print(f"# corrélation de rang altitude moyenne - gamma_9300m : {rho:.3f}")
    print("classe_altitude,cellules,gamma_9300m_median")
    for lo_, hi_ in ((0, 300), (300, 1000), (1000, 2000), (2000, 9000)):
        m = (alt > lo_) & (alt <= hi_)
        if m.any():
            print(f"{lo_}-{hi_} m,{int(m.sum())},{np.median(g9[m]):.0f}")


if __name__ == "__main__":
    main()
