"""REL-a2 — le spectre du relief du globe qui rend le variogramme de la Terre.

Entrées :
- `out/rel/a/octaves.csv` (`globe_taches octaves`, 4 seeds) : par lag, G_c (continentalité) et G_k (octave k du relief
  à amplitude unité), sur les paires de terre ; γ²_modèle ≈ G_c + Σ a_k² G_k ;
- `out/rel/rugosite_terre.txt` (`rugosite_terre.py`) : γ(L) de la Terre mis en commun.

Ajustement : a_k ≥ 0 (θ_k = ln a_k) minimisant Σ_L (ln γ²_modèle − ln γ²_Terre)² sur les lags d'ajustement, plus un
terme de lissage λ Σ (θ_{k−1} − 2 θ_k + θ_{k+1})² (le spectre de la Terre est lisse ; sans lui, 10 inconnues pour
5 lags). Les octaves 0 et 1 (150 et 75 km, au-dessus de l'échelle mesurée) gardent leur amplitude (1 et 0,5). Le lag de
93 m n'entre pas dans l'ajustement (canopée de Copernicus) : il sert de contrôle.

Les G sont mis en commun sur les 4 seeds (pondérés par les paires). Sortie : amplitudes, γ prédit contre Terre.

Usage : ~/outils/pdfenv/bin/python scripts/rel/spectre.py [octaves.csv] [rugosite_terre.txt] [lambda]
"""
import sys

import numpy as np

oct_path = sys.argv[1] if len(sys.argv) > 1 else "out/rel/a/octaves.csv"
terre_path = sys.argv[2] if len(sys.argv) > 2 else "out/rel/rugosite_terre.txt"
lam = float(sys.argv[3]) if len(sys.argv) > 3 else 0.3

rows = [l.strip().split(",") for l in open(oct_path) if l[0].isdigit()]
lags = sorted({float(r[1]) for r in rows})
nk = len(rows[0]) - 6
Gc = np.zeros(len(lags))
G = np.zeros((len(lags), nk))
W = np.zeros(len(lags))
for r in rows:
    i = lags.index(float(r[1]))
    n = float(r[2])
    W[i] += n
    Gc[i] += n * float(r[5])
    G[i] += n * np.array([float(x) for x in r[6:]])
Gc /= W
G /= W[:, None]

terre = {}
for l in open(terre_path):
    p = l.strip().split(",")
    if len(p) == 4 and p[0].isdigit():
        terre[float(p[0])] = float(p[2])
tl = sorted(terre)
gE = np.array([terre[min(tl, key=lambda t: abs(t - L))] for L in lags])

fit = np.array([L > 150 for L in lags])  # 93 m exclu
fixed = {0: 0.0, 1: np.log(0.5)}
theta = np.log(np.array([0.5 ** k for k in range(nk)]))


def loss(th):
    a2 = np.exp(2 * th)
    m = Gc + G @ a2
    r = np.log(m[fit]) - np.log(gE[fit] ** 2)
    d2 = th[:-2] - 2 * th[1:-1] + th[2:]
    return float((r ** 2).sum() + lam * (d2 ** 2).sum()), m


def grad(th, h=1e-6):
    g = np.zeros_like(th)
    f0, _ = loss(th)
    for k in range(nk):
        if k in fixed:
            continue
        t = th.copy()
        t[k] += h
        g[k] = (loss(t)[0] - f0) / h
    return g


for k, v in fixed.items():
    theta[k] = v
step = 0.05
f, _ = loss(theta)
for it in range(20000):
    g = grad(theta)
    t2 = theta - step * g
    f2, _ = loss(t2)
    if f2 < f:
        theta, f = t2, f2
        step *= 1.2
    else:
        step *= 0.5
    if step < 1e-10:
        break
f, m = loss(theta)
a = np.exp(theta)
print(f"# ajustement : lambda {lam}, perte {f:.5f}, {it} itérations")
print("octave,longueur_d_onde_km,amplitude,amplitude_REL-a")
ref = [1.0]
for h in [1.0, 1.0, 0.357, 0.394, 0.394, 0.535, 0.535, 0.703, 0.703, 0.844, 0.844][: nk - 1]:
    ref.append(ref[-1] * 2 ** -h)
for k in range(nk):
    print(f"{k},{150 / 2 ** k:.3f},{a[k]:.5f},{ref[k]:.5f}")
print("lag_m,gamma_Terre,gamma_ajuste,gamma_REL-a_additif,ajuste")
ma = Gc + G @ np.array(ref) ** 2
for i, L in enumerate(lags):
    print(f"{L:.0f},{gE[i]:.1f},{np.sqrt(m[i]):.1f},{np.sqrt(ma[i]):.1f},{'oui' if fit[i] else 'contrôle'}")
print("# rust : [" + ", ".join(f"{x:.5}" for x in a) + "]")
