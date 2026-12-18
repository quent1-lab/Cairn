"""REL — la distribution des pentes des terres de la Terre, mesurée sur un modèle numérique de terrain.

Source : Copernicus DEM GLO-90 (3 secondes d'arc, ≈ 90 m), tuiles de 1° × 1° en accès libre
(https://copernicus-dem-90m.s3.amazonaws.com/, licence Copernicus DEM). La mer n'a pas de tuile (réponse 403/404).

Échantillon : des cellules de 1° tirées uniformément en (latitude, longitude) entre 60° S et 60° N (les inlandsis
exclus) ; une cellule sans tuile est de la mer et se retire. Chaque tuile donne autant de pixels que son aire (les
tuiles des hautes latitudes ont moins de colonnes), donc l'ensemble est pondéré par l'aire des terres.

Pente à plusieurs bases (la distance entre les deux points de la différence, comme `globe_taches pentes`) :
- 90 m : différences avant d'un pixel sur les deux axes ;
- 180 m et 900 m : différences centrées de ± 1 et ± 5 pixels.
Classes d'altitude du point, comme le générateur : plaine < 300 m, collines 300-1 000 m, montagne > 1 000 m.
Seuls les pixels au-dessus de 0 m comptent (la mer et les côtes plates à 0 sont retirées).

Usage : PYTHONPATH=<pylib> ~/outils/pdfenv/bin/python scripts/rel/terre.py <dossier temporaire> [n tuiles] [graine]
(tifffile et imagecodecs installés par pip --target dans <pylib>).
"""
import math
import os
import sys
import urllib.error
import urllib.request

import numpy as np
import tifffile

URL = "https://copernicus-dem-90m.s3.amazonaws.com/{n}/{n}.tif"
CLASSES = [("plaine<300m", 0.0, 300.0), ("collines300-1000m", 300.0, 1000.0), ("montagne>1000m", 1000.0, 1e9)]


def nom(lat, lon):
    ns = "N" if lat >= 0 else "S"
    ew = "E" if lon >= 0 else "W"
    return f"Copernicus_DSM_COG_30_{ns}{abs(lat):02d}_00_{ew}{abs(lon):03d}_00_DEM"


def pentes(z, lat_centre):
    """Pentes en degrés de la tuile `z` (lignes du nord au sud), par base : {base_m: (pente, altitude)}."""
    rows, cols = z.shape
    dy = 111_320.0 / rows  # m par pixel en latitude
    dx = 111_320.0 * math.cos(math.radians(lat_centre)) / cols
    out = {}
    # 90 m : différences avant
    gx = (z[:-1, 1:] - z[:-1, :-1]) / dx
    gy = (z[1:, :-1] - z[:-1, :-1]) / dy
    out[90] = (np.degrees(np.arctan(np.hypot(gx, gy))), z[:-1, :-1])
    for k, base in [(1, 180), (5, 900)]:
        gx = (z[k:-k, 2 * k:] - z[k:-k, :-2 * k]) / (2 * k * dx)
        gy = (z[2 * k:, k:-k] - z[:-2 * k, k:-k]) / (2 * k * dy)
        out[base] = (np.degrees(np.arctan(np.hypot(gx, gy))), z[k:-k, k:-k])
    return out


def main():
    tmp = sys.argv[1]
    n_tuiles = int(sys.argv[2]) if len(sys.argv) > 2 else 150
    graine = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    rng = np.random.default_rng(graine)
    gardes = {}  # (base, classe) -> liste de tableaux
    comptes = {}  # (base, classe) -> pixels
    faites, essais, lats = 0, 0, []
    while faites < n_tuiles and essais < 40 * n_tuiles:
        essais += 1
        lat = int(rng.integers(-60, 60))
        lon = int(rng.integers(-180, 180))
        n = nom(lat, lon)
        chemin = os.path.join(tmp, n + ".tif")
        try:
            urllib.request.urlretrieve(URL.format(n=n), chemin)
        except urllib.error.HTTPError:
            continue
        z = tifffile.imread(chemin).astype(np.float64)
        os.remove(chemin)
        if (z > 0).mean() < 0.01:
            continue
        faites += 1
        lats.append(lat)
        for base, (s, alt) in pentes(z, lat + 0.5).items():
            for c, lo, hi in CLASSES + [("toutes", 0.0, 1e9)]:
                m = (alt > lo) & (alt <= hi) if c != "toutes" else alt > 0
                v = s[m]
                comptes[(base, c)] = comptes.get((base, c), 0) + v.size
                v = v[::50].copy()  # (copie : une vue garderait toute la tuile en mémoire) un pixel sur 50, la même part pour toutes les tuiles (pondération par l'aire gardée)
                gardes.setdefault((base, c), []).append(v)
        print(f"# tuile {faites}/{n_tuiles} {n}", file=sys.stderr, flush=True)
    print(f"# Copernicus GLO-90, {faites} tuiles de terre tirées en (lat, lon) uniformes entre 60° S et 60° N, graine {graine}, {essais} tirages")
    print(f"# latitudes des tuiles : médiane {np.median(lats):.0f}, |lat| médiane {np.median(np.abs(lats)):.0f}")
    print("base_m,classe,pixels,part_des_terres_pct,p10_deg,p50_deg,p90_deg,p99_deg,sup5_pct,sup15_pct,sup30_pct,moyenne_deg")
    for base in (90, 180, 900):
        total = comptes.get((base, "toutes"), 1)
        for c, _, _ in CLASSES + [("toutes", 0, 0)]:
            v = np.concatenate(gardes.get((base, c), [np.zeros(0)]))
            if v.size == 0:
                continue
            q = np.percentile(v, [10, 50, 90, 99])
            print(
                f"{base},{c},{comptes[(base, c)]},{100 * comptes[(base, c)] / total:.1f},"
                + ",".join(f"{x:.2f}" for x in q)
                + f",{100 * (v > 5).mean():.1f},{100 * (v > 15).mean():.1f},{100 * (v > 30).mean():.1f},{v.mean():.2f}"
            )


if __name__ == "__main__":
    main()
