"""REL — la rugosité des terres de la Terre par échelle (variogramme), sur le même échantillon que `terre.py`.

Pour chaque tuile de 1° de Copernicus GLO-90 (≈ 90 m) tirée comme dans `terre.py` (même graine, mêmes tuiles) :
γ(L) = racine de la moyenne des carrés des écarts d'altitude entre deux pixels de terre (> 0 m) distants de L, sur les
deux axes, pour L = 1, 3, 10, 33, 111, 333 pixels (≈ 90 m à 30 km). La pente moyenne à la base L est ≈ γ(L) / L ;
l'exposant de Hurst H est la pente de log γ contre log L.

Sortie : γ(L) mis en commun (moyenne des carrés pondérée par le nombre de paires), H entre chaque couple de lags, et la
distribution entre tuiles de γ à 3 km et à 10 km (pondérée par les paires de terre : une tuile côtière compte peu).

Usage : PYTHONPATH=<pylib> ~/outils/pdfenv/bin/python scripts/rel/rugosite_terre.py <dossier temporaire> [n tuiles] [graine]
"""
import math
import os
import sys
import urllib.error
import urllib.request

import numpy as np
import tifffile

from terre import URL, nom

LAGS = [1, 3, 10, 33, 111, 333]


def gamma2(z, lag, dx, dy):
    """Somme des carrés des écarts et nombre de paires de terre au lag (en pixels), en x (dx m/px) et en y."""
    s, n = 0.0, 0
    for a, b in ((z[:, lag:], z[:, :-lag]), (z[lag:, :], z[:-lag, :])):
        m = (a > 0) & (b > 0)
        d = (a - b)[m]
        s += float((d * d).sum())
        n += int(m.sum())
    return s, n


def wquant(v, w, q):
    o = np.argsort(v)
    c = np.cumsum(w[o]) / w.sum()
    return [float(v[o][np.searchsorted(c, x)]) for x in q]


def main():
    tmp = sys.argv[1]
    n_tuiles = int(sys.argv[2]) if len(sys.argv) > 2 else 150
    graine = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    rng = np.random.default_rng(graine)
    tot = {L: [0.0, 0] for L in LAGS}
    par_tuile = []  # (paires au lag 111, γ(33), γ(111))
    faites, essais = 0, 0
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
        rows, cols = z.shape
        # Copernicus resserre les colonnes au-delà de 50° : on garde les lags en pixels de latitude (≈ 92,8 m) et
        # on n'utilise que l'axe y si les pixels ne sont pas carrés à 20 % près.
        dy = 111_320.0 / rows
        dx = 111_320.0 * math.cos(math.radians(lat + 0.5)) / cols
        g, kk = {}, {}
        for L in LAGS:
            if abs(dx / dy - 1) < 0.2:
                s, k = gamma2(z, L, dx, dy)
            else:
                a, b = z[L:, :], z[:-L, :]
                m = (a > 0) & (b > 0)
                d = (a - b)[m]
                s, k = float((d * d).sum()), int(m.sum())
            tot[L][0] += s
            tot[L][1] += k
            g[L] = math.sqrt(s / k) if k else float("nan")
            kk[L] = k
        par_tuile.append((kk[111], g[33], g[111]))
        print(f"# tuile {faites}/{n_tuiles} {n}", file=sys.stderr, flush=True)
    dpx = 111_320.0 / 1200
    print(f"# Copernicus GLO-90, {faites} tuiles de terre (même tirage que terre.py), graine {graine}")
    print("lag_m,paires,gamma_m,pente_moyenne_deg_equiv")
    prev = None
    hs = []
    for L in LAGS:
        g = math.sqrt(tot[L][0] / tot[L][1])
        print(f"{L * dpx:.0f},{tot[L][1]},{g:.2f},{math.degrees(math.atan(g / (L * dpx))):.2f}")
        if prev:
            hs.append((prev[0] * dpx, L * dpx, math.log(g / prev[1]) / math.log(L / prev[0])))
        prev = (L, g)
    print("de_m,a_m,H")
    for a, b, h in hs:
        print(f"{a:.0f},{b:.0f},{h:.3f}")
    w = np.array([p[0] for p in par_tuile], float)
    for i, lab in ((1, "3 km"), (2, "10 km")):
        v = np.array([p[i] for p in par_tuile], float)
        ok = np.isfinite(v) & (w > 0)
        q = wquant(v[ok], w[ok], [0.1, 0.25, 0.5, 0.75, 0.9])
        print(f"# γ à {lab} entre tuiles (pondéré par la terre) : p10 {q[0]:.0f} m, p25 {q[1]:.0f}, p50 {q[2]:.0f}, p75 {q[3]:.0f}, p90 {q[4]:.0f}")


if __name__ == "__main__":
    main()
