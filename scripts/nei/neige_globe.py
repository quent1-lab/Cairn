#!/usr/bin/env python3
"""NEI-b2 : la saison de neige du globe (`globe_neige`) contre les stations de GHCN-Daily (`ghcn_manteau.py`).

Terres sous 1 000 m (comme les stations), |latitude| par bandes de 10° (Nord et Sud ensemble), médianes pondérées
par l'aire. C1 : durée à 1 cm − jours sous 0 °C, mailles à au moins 30 jours de gel, par seed. C2 : hauteur maximale
médiane par bande, contre la médiane des stations de la bande (Amérique du Nord et Europe, 1991-2020).

Usage : neige_globe.py <neige.csv> <ghcn_manteau.csv> [autres neige_*.csv à comparer]
"""
import csv
import sys

import numpy as np


def wmed(x, w):
    if len(x) == 0:
        return float("nan")
    o = np.argsort(x)
    c = np.cumsum(w[o])
    return x[o][np.searchsorted(c, 0.5 * c[-1])]


def load(path):
    r = list(csv.DictReader(open(path)))
    out = {}
    for k in r[0]:
        try:
            out[k] = np.array([float(x[k]) for x in r])
        except ValueError:
            out[k] = np.array([x[k] for x in r])
    return out


st = load(sys.argv[2])
G = load(sys.argv[1])
low = G["alt_m"] < 1000
print(f"{sys.argv[1]} : {len(G['seed'])} mailles de terre, {low.sum()} sous 1 000 m")
print("C1, durée − jours de gel (médiane, mailles à ≥ 30 j de gel, sous 1 000 m) :")
for s in sorted(set(G["seed"])):
    m = (G["seed"] == s) & low & (G["n0"] >= 30)
    dd = G["d1"][m] - G["n0"][m]
    print(f"  seed {s:.0f} : {np.median(dd):+.0f} j (p10 {np.percentile(dd, 10):+.0f}, p90 {np.percentile(dd, 90):+.0f}, "
          f"{m.sum()} mailles)")
print("C2, par bande (globe : médianes pondérées des seeds, puis médiane des seeds ; stations : médiane) :")
print("  bande | hauteur globe (seeds) | stations | rapport | jours 1 / 20 / 50 cm globe | stations | t, a1, p_mm globe | stations N0, P")
for b in range(30, 70, 10):
    sm = (st["lat"] >= b) & (st["lat"] < b + 10)
    hs = np.median(st["o_hmax"][sm])
    per, d = [], []
    for s in sorted(set(G["seed"])):
        m = (G["seed"] == s) & low & (np.abs(G["lat"]) >= b) & (np.abs(G["lat"]) < b + 10)
        w = G["poids"][m]
        per.append(wmed(G["hmax"][m], w))
        d.append([wmed(G[k][m], w) for k in ("d1", "d20", "d50", "t", "a1", "p_mm", "n0")])
    d = np.nanmedian(np.array(d), 0)
    hg = np.nanmedian(per)
    rat = hg / hs if hs > 0 else float("nan")
    print(f"  {b}-{b + 10}° | {hg:.0f} cm ({', '.join(f'{x:.0f}' for x in per)}) | {hs:.0f} cm | {rat:.2f} | "
          f"{d[0]:.0f} / {d[1]:.0f} / {d[2]:.0f} | {np.median(st['o_d1'][sm]):.0f} / {np.median(st['o_d20'][sm]):.0f} / "
          f"{np.median(st['o_d50'][sm]):.0f} | {d[3]:.1f} °C, {d[4]:.1f}, {d[5]:.2f} mm/j (N0 {d[6]:.0f}) | "
          f"N0 {np.median(st['N0'][sm]):.0f}, P oct-avr {np.median(st['P_oct_avr'][sm]):.0f} mm")
# Mailles des stations et du globe au même régime de froid : par classe de jours de gel.
print("Au même froid (jours sous 0 °C ; sous 1 000 m) : hauteur max et durée, médianes, globe / stations :")
for lo, hi in ((60, 120), (120, 180), (180, 240), (240, 366)):
    m = low & (G["n0"] >= lo) & (G["n0"] < hi)
    sm = (st["N0"] >= lo) & (st["N0"] < hi)
    if m.sum() and sm.sum():
        print(f"  {lo}-{hi} j : globe {np.median(G['hmax'][m]):.0f} cm, {np.median(G['d1'][m]):.0f} j, "
              f"pluie {np.median(G['p_mm'][m]):.2f} mm/j ({m.sum()}) | stations {np.median(st['o_hmax'][sm]):.0f} cm, "
              f"{np.median(st['o_d1'][sm]):.0f} j, pluie oct-avr {np.median(st['P_oct_avr'][sm]) / 212:.2f} mm/j ({sm.sum()})")
for other in sys.argv[3:]:
    O = load(other)
    ok = O["alt_m"] < 1000
    m = ok & (O["n0"] >= 30)
    m0 = low & (G["n0"] >= 30)
    print(f"{other} : durée − jours de gel {np.median(O['d1'][m] - O['n0'][m]):+.0f} j "
          f"(base {np.median(G['d1'][m0] - G['n0'][m0]):+.0f}) ; hauteur max médiane des mailles à neige "
          f"{np.median(O['hmax'][m]):.0f} cm (base {np.median(G['hmax'][m0]):.0f})")
