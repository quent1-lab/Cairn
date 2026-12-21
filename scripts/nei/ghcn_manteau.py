#!/usr/bin/env python3
"""NEI-b1 : la hauteur de neige des stations GHCN-Daily, et un manteau par degré-jour nourri par la station.

Pour chaque station (liste de `ghcn_choisir.py`, fichiers filtrés `st/<id>.csv` : date, élément, valeur, qualité) et
chaque hiver (1er août → 31 juillet, nommé par l'année de janvier, 1991-2020) complet (≥ 90 % des jours d'octobre à mai
pour SNWD, TMAX, TMIN et PRCP ; valeurs à drapeau de qualité écartées) :
- mesuré : hauteur maximale (cm), jours à au moins 1, 20 et 50 cm (jours mesurés) ;
- B1, le manteau sur la météo de l'hiver : neige si T < T_s, fonte DDF × T si T > 0, T = (TMAX + TMIN) / 2, hauteur =
  équivalent en eau / ρ ; un jour sans air prend la climatologie de la station, un jour sans pluie 0 ;
- B2, le même sur la climatologie de la station (moyenne des hivers jour par jour, lissée sur 15 jours ; pluie lissée
  sur 31 jours) ;
- B2s (non prédit, ce que sait le globe) : la sinusoïde annuelle de l'air (moyenne, harmonique annuelle) et la pluie
  moyenne de l'année, constante.
B2t et B2p (diagnostic) : l'air de la climatologie et la pluie de l'hiver, puis l'inverse ; B6 et B6s (NEI-b1″) : les mêmes sur 30 hivers de météo tirée (`snowpack_drawn`) ; B5 et B5s (NEI-b1′) : le
manteau à météo du jour en espérance (`snowpack_sigma`), sur la climatologie et le σ mesuré de la station, puis sur la
sinusoïde, la pluie constante et σ = A1 × (0,47 en hiver … 0,30 en été).
Médianes des hivers par station ; densité des stations à WESD (équivalent en eau / hauteur, jours à au moins 5 cm).
Écrit un CSV par station et le bilan des prédictions B1-B4 (NEI.md).

Usage : ghcn_manteau.py <dossier ghcn> <sortie.csv> [DDF=3] [rho=0,25] [T_s=0]
"""
import os
import sys
from collections import defaultdict
from datetime import date, timedelta

import numpy as np
from math import erf, exp, pi, sqrt

D, OUT = sys.argv[1], sys.argv[2]
DDF = float(sys.argv[3]) if len(sys.argv) > 3 else 3.0
RHO = float(sys.argv[4]) if len(sys.argv) > 4 else 0.25
TS = float(sys.argv[5]) if len(sys.argv) > 5 else 0.0
NDAY = 365  # un hiver : 365 jours à partir du 1er août (le 29 février écarté)
OCT, JUN = 61, 304  # 1er octobre et 1er juin, en jours depuis le 1er août


def days_of(year):
    """Les dates de l'hiver `year` (1er août year − 1 → 31 juillet year), sans le 29 février."""
    d, out = date(year - 1, 8, 1), []
    while len(out) < NDAY:
        if not (d.month == 2 and d.day == 29):
            out.append(d.strftime("%Y%m%d"))
        d += timedelta(days=1)
    return out


WINTERS = list(range(1991, 2021))
DAYS = {y: days_of(y) for y in WINTERS}


def smooth(x, w):
    """Moyenne glissante circulaire sur w jours."""
    k = np.ones(w) / w
    return np.convolve(np.concatenate([x[-w:], x, x[:w]]), k, mode="same")[w:-w]


def snowpack(t, p):
    """Manteau par degré-jour : équivalent en eau (mm) de chaque jour, une année de mise en route (le manteau d'août
    est nul partout sauf aux neiges éternelles, écartées par la sélection)."""
    swe, out = 0.0, np.empty(len(t))
    for i in range(len(t)):
        if t[i] < TS:
            swe += p[i]
        if t[i] > 0.0:
            swe = max(swe - DDF * t[i], 0.0)
        out[i] = swe
    return out


def snowpack_sigma(mu, sigma, p):
    """Le même manteau, la météo du jour en espérance (NEI-b1′) : chaque jour T ~ N(mu, sigma) ; la part de neige
    Φ((T_s − mu) / sigma), la fonte DDF × E[max(T, 0)] = DDF × (sigma φ(mu/sigma) + mu Φ(mu/sigma))."""
    swe, out = 0.0, np.empty(len(mu))
    for i in range(len(mu)):
        m, s_ = mu[i], max(sigma[i], 1e-6)
        snow = 0.5 * (1.0 + erf((TS - m) / (s_ * sqrt(2.0))))
        z = m / s_
        pos = s_ * exp(-0.5 * z * z) / sqrt(2.0 * pi) + m * 0.5 * (1.0 + erf(z / sqrt(2.0)))
        swe = max(swe + p[i] * snow - DDF * pos, 0.0)
        out[i] = swe
    return out


NDRAW, RHO1 = 30, 0.80
RNG = np.random.default_rng(1)


def snowpack_drawn(mu, sigma, p):
    """NEI-b1″ : le manteau sur NDRAW hivers de météo tirée, une anomalie AR(1) d'autocorrélation RHO1 à un jour et
    d'écart-type sigma (jour par jour) autour de mu ; rend l'équivalent en eau (NDRAW × jours)."""
    a = RNG.standard_normal(NDRAW)
    swe, out = np.zeros(NDRAW), np.empty((NDRAW, len(mu)))
    for i in range(len(mu)):
        a = RHO1 * a + np.sqrt(1.0 - RHO1 * RHO1) * RNG.standard_normal(NDRAW)
        t = mu[i] + sigma[i] * a
        swe = np.where(t < TS, swe + p[i], swe)
        swe = np.maximum(swe - DDF * np.maximum(t, 0.0), 0.0)
        out[:, i] = swe
    return out


def stats(depth_cm, valid=None):
    d = depth_cm if valid is None else depth_cm[valid]
    return np.array([d.max(), (d >= 1).sum(), (d >= 20).sum(), (d >= 50).sum()], dtype=float)


rows = []
stations = [l.split() for l in open(os.path.join(D, "stations.txt")) if not l.startswith("#")]
for sid, lat, lon, alt, cont in stations:
    f = os.path.join(D, "st", sid + ".csv")
    if not os.path.exists(f) or os.path.getsize(f) == 0:
        continue
    v = defaultdict(dict)
    for line in open(f):
        d, el, val, q = line.rstrip("\n").split(",")
        if q == "":
            v[el][d] = float(val)
    # Les hivers complets.
    ok = []
    for y in WINTERS:
        win = DAYS[y][OCT:JUN]
        if all(sum(d in v[el] for d in win) >= 0.9 * len(win) for el in ("SNWD", "TMAX", "TMIN", "PRCP")):
            ok.append(y)
    if len(ok) < 15:
        continue
    T = np.full((len(ok), NDAY), np.nan)
    P = np.zeros((len(ok), NDAY))
    S = np.full((len(ok), NDAY), np.nan)
    W = np.full((len(ok), NDAY), np.nan)
    for i, y in enumerate(ok):
        for j, d in enumerate(DAYS[y]):
            if d in v["TMAX"] and d in v["TMIN"]:
                T[i, j] = (v["TMAX"][d] + v["TMIN"][d]) / 20.0
            P[i, j] = v["PRCP"].get(d, 0.0) / 10.0
            if d in v["SNWD"]:
                S[i, j] = v["SNWD"][d] / 10.0  # cm
            if d in v["WESD"]:
                W[i, j] = v["WESD"][d] / 10.0  # mm
    tc = np.nanmean(T, 0)
    if np.isnan(tc).any():
        continue
    tc_s = smooth(tc, 15)
    pc_s = smooth(P.mean(0), 31)
    # La sinusoïde de l'air (moyenne et harmonique annuelle) et la pluie moyenne.
    ph = 2 * np.pi * np.arange(NDAY) / NDAY
    a0, ac, as_ = tc.mean(), 2 * (tc * np.cos(ph)).mean(), 2 * (tc * np.sin(ph)).mean()
    tsin = a0 + ac * np.cos(ph) + as_ * np.sin(ph)
    psin = np.full(NDAY, P.mean())
    # σ de l'anomalie du jour de la station, jour par jour (lissé sur 31 jours) ; la loi sourcée pour le globe :
    # A1 × 0,47 au cœur de l'hiver, 0,30 au cœur de l'été (ANO, SOURCES.md).
    sig_st = smooth(np.sqrt(np.nanmean((T - tc) ** 2, 0)), 31)
    amp = np.hypot(ac, as_)
    sig_law = 0.385 * amp - 0.085 * (tsin - a0)
    pc_y = smooth(P.mean(0), 31)
    obs, b1, b2t, b2p = [], [], [], []
    for i in range(len(ok)):
        valid = ~np.isnan(S[i])
        obs.append(stats(np.nan_to_num(S[i]), valid))
        t = np.where(np.isnan(T[i]), tc, T[i])
        b1.append(stats(snowpack(t, P[i]) / RHO / 10.0))
        b2t.append(stats(snowpack(tc_s, P[i]) / RHO / 10.0))
        b2p.append(stats(snowpack(t, pc_y) / RHO / 10.0))
    b2 = stats(snowpack(np.tile(tc_s, 2), np.tile(pc_s, 2))[NDAY:] / RHO / 10.0)
    b2s = stats(snowpack(np.tile(tsin, 2), np.tile(psin, 2))[NDAY:] / RHO / 10.0)
    b5 = stats(snowpack_sigma(np.tile(tc_s, 2), np.tile(sig_st, 2), np.tile(pc_s, 2))[NDAY:] / RHO / 10.0)
    b5s = stats(snowpack_sigma(np.tile(tsin, 2), np.tile(sig_law, 2), np.tile(psin, 2))[NDAY:] / RHO / 10.0)
    b6 = np.median([stats(x / RHO / 10.0) for x in snowpack_drawn(tc_s, sig_st, pc_s)], 0)
    b6s = np.median([stats(x / RHO / 10.0) for x in snowpack_drawn(tsin, sig_law, psin)], 0)
    dens = np.nan
    m = (S >= 5) & (W > 0)
    if m.sum() >= 50:
        dens = np.median(W[m] / (S[m] * 10.0))
    rows.append([sid, float(lat), float(lon), float(alt), cont, len(ok), int((tc < 0).sum()), a0, np.hypot(ac, as_),
                 P[:, OCT:OCT + 212].sum(1).mean(),  # octobre à avril
                 *np.median(obs, 0), *np.median(b1, 0), *b2, *b2s, *np.median(b2t, 0), *np.median(b2p, 0), *b5, *b5s, *b6, *b6s,
                 np.median(sig_st[OCT + 61:OCT + 151]), amp, dens])

cols = ("id lat lon alt cont hivers N0 T A1 P_oct_avr "
        "o_hmax o_d1 o_d20 o_d50 b1_hmax b1_d1 b1_d20 b1_d50 b2_hmax b2_d1 b2_d20 b2_d50 "
        "b2s_hmax b2s_d1 b2s_d20 b2s_d50 b2t_hmax b2t_d1 b2t_d20 b2t_d50 b2p_hmax b2p_d1 b2p_d20 b2p_d50 "
        "b5_hmax b5_d1 b5_d20 b5_d50 b5s_hmax b5s_d1 b5s_d20 b5s_d50 b6_hmax b6_d1 b6_d20 b6_d50 b6s_hmax b6s_d1 b6s_d20 b6s_d50 sigma_djf A1s densite").split()
with open(OUT, "w") as fo:
    fo.write(",".join(cols) + "\n")
    for r in rows:
        fo.write(",".join(x if isinstance(x, str) else f"{x:.4g}" for x in r) + "\n")

# Le bilan.
R = {c: np.array([r[i] for r in rows]) for i, c in enumerate(cols)}


def rank(x):
    return np.argsort(np.argsort(x)).astype(float)


def spear(a, b):
    return np.corrcoef(rank(a), rank(b))[0, 1]


print(f"réglage : DDF {DDF}, ρ {RHO}, neige sous {TS} °C ; {len(rows)} stations à au moins 15 hivers complets")
snow = R["o_d1"] >= 10
deep = R["o_hmax"] >= 5
for k in ("b1", "b2", "b2s", "b2t", "b2p", "b5", "b5s", "b6", "b6s"):
    dd = R[f"{k}_d1"][snow] - R["o_d1"][snow]
    rat = R[f"{k}_hmax"][deep] / R["o_hmax"][deep]
    print(f"{k:4s} : durée − mesure médiane {np.median(dd):+.0f} j (|écart| {np.median(np.abs(dd)):.0f}, "
          f"corrélation {np.corrcoef(R[f'{k}_d1'][snow], R['o_d1'][snow])[0, 1]:.3f}, {snow.sum()} stations à ≥ 10 j) ; "
          f"hauteur max modèle / mesure médiane {np.median(rat):.2f} (p25 {np.percentile(rat, 25):.2f}, "
          f"p75 {np.percentile(rat, 75):.2f}, rang {spear(R[f'{k}_hmax'][deep], R['o_hmax'][deep]):.3f}, "
          f"{deep.sum()} stations à ≥ 5 cm)")
for nom, sel in (("froid continental, N0 ≥ 120 j", R["N0"] >= 120), ("entre-deux, 60-120 j", (R["N0"] >= 60) & (R["N0"] < 120)),
                 ("hiver doux, N0 < 60 j", R["N0"] < 60)):
    s1, s2 = sel & snow, sel & deep
    out = [f"{nom} ({sel.sum()} stations)"]
    for k in ("b1", "b2", "b2s", "b2t", "b2p", "b5", "b5s", "b6", "b6s"):
        if s1.sum() and s2.sum():
            out.append(f"{k} durée {np.median(R[f'{k}_d1'][s1] - R['o_d1'][s1]):+.0f} j, "
                       f"hauteur × {np.median(R[f'{k}_hmax'][s2] / R['o_hmax'][s2]):.2f}")
    print("  " + " ; ".join(out))
print("B3, la mesure par bande de 10° (médianes des stations ; hauteur max cm, jours ≥ 1 / 20 / 50 cm, N0, P oct-avr mm) :")
for b in range(30, 80, 10):
    sel = (R["lat"] >= b) & (R["lat"] < b + 10)
    if not sel.any():
        continue
    per = " ".join(f"{c} {np.median(R['o_hmax'][sel & (R['cont'] == c)]):.0f}"
                   for c in ("AN", "EU", "AS") if (sel & (R["cont"] == c)).sum() >= 3)
    print(f"  {b}-{b + 10}° ({sel.sum()}) : hauteur {np.median(R['o_hmax'][sel]):.0f} cm (p25 "
          f"{np.percentile(R['o_hmax'][sel], 25):.0f}, p75 {np.percentile(R['o_hmax'][sel], 75):.0f} ; {per}), "
          f"jours {np.median(R['o_d1'][sel]):.0f} / {np.median(R['o_d20'][sel]):.0f} / {np.median(R['o_d50'][sel]):.0f}, "
          f"N0 {np.median(R['N0'][sel]):.0f}, P {np.median(R['P_oct_avr'][sel]):.0f} ; "
          f"modèle B1 {np.median(R['b1_hmax'][sel]):.0f} cm, B2s {np.median(R['b2s_hmax'][sel]):.0f}, "
          f"B5 {np.median(R['b5_hmax'][sel]):.0f}, B5s {np.median(R['b5s_hmax'][sel]):.0f}, "
          f"B6 {np.median(R['b6_hmax'][sel]):.0f}, B6s {np.median(R['b6s_hmax'][sel]):.0f} cm ; "
          f"jours ≥ 20 cm B6s {np.median(R['b6s_d20'][sel]):.0f}")
print(f"σ de l'anomalie du jour, décembre-février / A1 : médiane {np.median(R['sigma_djf'] / R['A1s']):.2f} "
      f"(p10 {np.percentile(R['sigma_djf'] / R['A1s'], 10):.2f}, p90 {np.percentile(R['sigma_djf'] / R['A1s'], 90):.2f})")
d = R["densite"][~np.isnan(R["densite"])]
if len(d):
    print(f"B4, densité (stations à WESD, {len(d)}) : médiane {np.median(d):.3f} (p10 {np.percentile(d, 10):.3f}, "
          f"p90 {np.percentile(d, 90):.3f})")
