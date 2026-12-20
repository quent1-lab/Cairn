#!/usr/bin/env python3
"""J2-c2 : l'amplitude et le retard de la saison de la Terre contre la continentalité.

Données (NOAA PSL, climatologies mensuelles 1991-2020), dans <dossier NCEP> :
  air.sig995.mon.ltm.1991-2020.nc, land.nc, hgt.sfc.nc   (adresses : scripts/j2c/terre.py)
  uwnd.sig995.mon.ltm.1991-2020.nc, vwnd.sig995.mon.ltm.1991-2020.nc
    https://downloads.psl.noaa.gov/Datasets/ncep.reanalysis.derived/surface/<fichier>
et, seconde source (stations, terres seules, 0,5°), <fichier GHCN-CAMS> :
  https://downloads.psl.noaa.gov/Datasets/ghcncams/Derived/air.mon.ltm.1991-2020.nc

Pour chaque nœud de la grille NCEP (2,5°) : A1 (demi-amplitude de l'harmonique annuelle, °C), retard (jours du
maximum après le solstice d'été local), T0 (moyenne ramenée au niveau de la mer à 6,5 °C/km), et deux mesures de
continentalité c :
  disque_L : part de terres dans un disque de rayon L km ;
  amont_L  : part de terres le long de la trajectoire remontée dans le vent moyen annuel de surface (σ = 0,995),
             pondérée par exp(− s / L), s la distance parcourue (pas de 50 km, jusqu'à 4 L).
Bandes de 5° de |latitude| : rangées de nœuds lo, lo + 2,5, lo + 5 aux poids ½, 1, ½, fois cos φ (bandes vraies).

Sorties (texte) : corrélations de rang ; loi linéaire A1 = a + b c et retard = a' + b' c par bande et par hémisphère,
validation croisée (loi du Nord appliquée au Sud et réciproquement) ; test de la loi à une inertie
(A1 / cos(ω retard) indépendant de c) ; pente de T0 contre c ; résidus de T0 (écart type, longueur de corrélation) ;
terres de NCEP contre GHCN-CAMS.

Usage : saison.py <dossier NCEP> <fichier GHCN-CAMS>   (numpy et netCDF4 requis)
"""
import os
import sys

import netCDF4 as nc
import numpy as np

D, GHCN = sys.argv[1], sys.argv[2]
R = 6371.0
OMEGA_Y = 2 * np.pi / 365.25


def load(name, var):
    x = np.array(nc.Dataset(os.path.join(D, name))[var][:], dtype=float)
    return x


T = load("air.sig995.mon.ltm.1991-2020.nc", "air")
if T.mean() > 100:
    T -= 273.15
ds = nc.Dataset(os.path.join(D, "land.nc"))
lat = np.array(ds["lat"][:], dtype=float)
lon = np.array(ds["lon"][:], dtype=float)
LAND = np.array(ds["land"][0]) > 0.5
nlat, nlon = LAND.shape
Z = np.maximum(load("hgt.sfc.nc", "hgt")[0], 0.0)
U = load("uwnd.sig995.mon.ltm.1991-2020.nc", "uwnd").mean(axis=0)
V = load("vwnd.sig995.mon.ltm.1991-2020.nc", "vwnd").mean(axis=0)


def harmonic(T, lat_deg):
    """(moyenne, A1, retard en jours) d'une climatologie de 12 mois (jour du milieu de chaque mois)."""
    day = 15.2 + 30.44 * np.arange(12)
    ang = 2 * np.pi * day / 365.25
    a = np.tensordot(np.cos(ang), T, axes=(0, 0)) * 2 / 12
    b = np.tensordot(np.sin(ang), T, axes=(0, 0)) * 2 / 12
    peak = (np.arctan2(b, a) % (2 * np.pi)) * 365.25 / (2 * np.pi)
    solstice = np.where(lat_deg > 0, 172.0, 355.0)
    lag = (peak - solstice + 182.6) % 365.25 - 182.6
    return T.mean(axis=0), np.hypot(a, b), lag


MEAN, A1, LAG = harmonic(T, lat[:, None] * np.ones((1, nlon)))
T0 = MEAN + 6.5 * Z / 1000.0

PHI = np.radians(lat)[:, None] * np.ones((1, nlon))
LAM = np.radians(lon)[None, :] * np.ones((nlat, 1))


def xyz(phi, lam):
    return np.stack([np.cos(phi) * np.cos(lam), np.cos(phi) * np.sin(lam), np.sin(phi)], axis=-1)


def disk_share(L_km):
    P = xyz(PHI, LAM).reshape(-1, 3)
    w = np.cos(PHI).ravel()
    land = LAND.ravel().astype(float)
    cosmax = np.cos(L_km / R)
    out = np.empty(P.shape[0])
    for i in range(P.shape[0]):
        m = P @ P[i] >= cosmax
        out[i] = (w[m] * land[m]).sum() / w[m].sum()
    return out.reshape(nlat, nlon)


def nearest(phi, lam):
    j = np.clip(np.rint((90.0 - np.degrees(phi)) / 2.5).astype(int), 0, nlat - 1)
    i = np.rint((np.degrees(lam) % 360.0) / 2.5).astype(int) % nlon
    return j, i


def upwind_share(L_km, ds_km=50.0):
    """Part de terres le long de la trajectoire remontée dans le vent moyen, pondérée par exp(− s / L)."""
    phi, lam = PHI.ravel().copy(), LAM.ravel().copy()
    num = np.zeros(phi.size)
    den = 0.0
    s = 0.0
    while s <= 4 * L_km:
        j, i = nearest(phi, lam)
        w = np.exp(-s / L_km)
        num += w * LAND[j, i]
        den += w
        u, v = U[j, i], V[j, i]
        sp = np.hypot(u, v)
        sp = np.where(sp > 1e-6, sp, 1e-6)
        d = ds_km / R
        # Un pas contre le vent : − (u, v) / |v| × d (radians d'arc).
        phi = phi - (v / sp) * d
        lam = lam - (u / sp) * d / np.maximum(np.cos(phi), 1e-3)
        over = phi > np.pi / 2
        phi = np.where(over, np.pi - phi, phi)
        lam = np.where(over, lam + np.pi, lam)
        under = phi < -np.pi / 2
        phi = np.where(under, -np.pi - phi, phi)
        lam = np.where(under, lam + np.pi, lam)
        s += ds_km
    return (num / den).reshape(nlat, nlon)


def band_weights(hem, lo):
    """Poids des nœuds de la bande vraie [lo, lo + 5] de l'hémisphère `hem` (cos φ × trapèze)."""
    W = np.zeros((nlat, nlon))
    for d, p in ((0.0, 0.5), (2.5, 1.0), (5.0, 0.5)):
        r = np.where(np.isclose(lat, (lo + d) if hem == "N" else -(lo + d)))[0]
        if len(r):
            W[r[0]] = p * np.cos(np.radians(lat[r[0]]))
    return W


def rank(v):
    """Rangs, les ex æquo au rang moyen (la haute mer vaut exactement 0 pour le disque)."""
    o = np.argsort(v, kind="stable")
    sv = v[o]
    r = np.empty(len(v))
    i = 0
    while i < len(v):
        j = i
        while j + 1 < len(v) and sv[j + 1] == sv[i]:
            j += 1
        r[o[i:j + 1]] = 0.5 * (i + j)
        i = j + 1
    return r


def spearman(x, y):
    if len(x) < 8 or x.std() == 0 or y.std() == 0:
        return np.nan
    return np.corrcoef(rank(x), rank(y))[0, 1]


def wfit(x, y, w):
    """Droite y = a + b x, moindres carrés pondérés."""
    W = w.sum()
    mx, my = (w * x).sum() / W, (w * y).sum() / W
    vx = (w * (x - mx) ** 2).sum()
    if vx < 1e-12:
        return my, 0.0
    b = (w * (x - mx) * (y - my)).sum() / vx
    return my - b * mx, b


def wmedian(v, w):
    o = np.argsort(v)
    c = np.cumsum(w[o])
    return v[o][np.searchsorted(c, 0.5 * c[-1])]


print("# J2-c2 : la saison de la Terre contre la continentalité (NCEP R1 1991-2020, σ = 0,995 ; bandes vraies)")
C = {}
for L in (500, 1000, 2000):
    C[f"disque_{L}"] = disk_share(L)
for L in (500, 1000, 2000, 3000):
    C[f"amont_{L}"] = upwind_share(L)
names = list(C)
BANDS = range(0, 90, 5)

print()
print("## 1. Corrélation de rang de A1 avec c, toutes surfaces (puis terres seules), par bande")
print("hem,bande," + ",".join(names) + "," + ",".join(n + "_terre" for n in names))
for hem in ("N", "S"):
    for lo in BANDS:
        W = band_weights(hem, lo)
        m = W > 0
        if m.sum() < 8:
            continue
        row = [spearman(C[n][m], A1[m]) for n in names]
        ml = m & LAND
        row += [spearman(C[n][ml], A1[ml]) if ml.sum() >= 8 else np.nan for n in names]
        print(f"{hem},{lo}-{lo + 5}," + ",".join(f"{r:.2f}" for r in row))

print()
print("## 1b. Moyenne simple des corrélations par bande de 35° à 65°, toutes surfaces et terres seules")
for hem in ("N", "S"):
    out = []
    for n in names:
        rs, rl = [], []
        for lo in range(35, 65, 5):
            W = band_weights(hem, lo)
            m = W > 0
            rs.append(spearman(C[n][m], A1[m]))
            ml = m & LAND
            if ml.sum() >= 8:
                rl.append(spearman(C[n][ml], A1[ml]))
        out.append(f"{n}={np.nanmean(rs):.2f}/{np.nanmean(rl) if rl else np.nan:.2f}")
    print(hem, " ".join(out))


def law_report(cname, Y, label):
    c = C[cname]
    print()
    print(f"## {label} = a + b c, c = {cname} ; ajustée par hémisphère ; validation croisée")
    print("bande,a_N,b_N,a_S,b_S,a_NS,b_NS,cN_p10,cN_p90,cS_p10,cS_p90,res_S_par_N_med,res_S_par_N_abs,res_N_par_S_med,res_N_par_S_abs,res_NS_N_abs,res_NS_S_abs")
    table = []
    for lo in BANDS:
        Wn, Ws = band_weights("N", lo), band_weights("S", lo)
        mn, ms = Wn > 0, Ws > 0
        an, bn = wfit(c[mn], Y[mn], Wn[mn])
        as_, bs = wfit(c[ms], Y[ms], Ws[ms])
        cc = np.concatenate([c[mn], c[ms]])
        yy = np.concatenate([Y[mn], Y[ms]])
        ww = np.concatenate([Wn[mn], Ws[ms]])
        ab, bb = wfit(cc, yy, ww)
        rsn = an + bn * c[ms] - Y[ms]
        rns = as_ + bs * c[mn] - Y[mn]
        rbn = ab + bb * c[mn] - Y[mn]
        rbs = ab + bb * c[ms] - Y[ms]
        q = lambda v, p, w: np.percentile(v, p)
        print(f"{lo}-{lo + 5},{an:.2f},{bn:.2f},{as_:.2f},{bs:.2f},{ab:.2f},{bb:.2f},"
              f"{q(c[mn], 10, 0):.2f},{q(c[mn], 90, 0):.2f},{q(c[ms], 10, 0):.2f},{q(c[ms], 90, 0):.2f},"
              f"{wmedian(rsn, Ws[ms]):.2f},{wmedian(np.abs(rsn), Ws[ms]):.2f},{wmedian(rns, Wn[mn]):.2f},{wmedian(np.abs(rns), Wn[mn]):.2f},"
              f"{wmedian(np.abs(rbn), Wn[mn]):.2f},{wmedian(np.abs(rbs), Ws[ms]):.2f}")
        table.append((ab, bb))
    return table


def best_name():
    """La mesure de c la mieux corrélée à A1 de 35° à 65°, toutes surfaces, moyenne des deux hémisphères."""
    score = {}
    for n in names:
        rs = []
        for hem in ("N", "S"):
            for lo in range(35, 65, 5):
                W = band_weights(hem, lo)
                m = W > 0
                rs.append(spearman(C[n][m], A1[m]))
        score[n] = np.nanmean(rs)
    return max(score, key=score.get), score


best, score = best_name()
print()
print("## Mesure retenue (meilleure corrélation moyenne de 35° à 65°, deux hémisphères) :", best,
      " ".join(f"{k}={v:.2f}" for k, v in score.items()))
for n in sorted({best, "disque_1000"}):
    law_report(n, A1, "2. A1 (°C)")
    law_report(n, LAG, "3. retard (jours)")
    law_report(n, T0, "5. T0 (°C)")

print()
print("## 4. Loi à une inertie : A1 / cos(ω retard) par classe de c (disque_1000), bandes de 10°, deux hémisphères")
print("bande,classe_c,n,A1_med,retard_med,A1_sur_cos_med")
c = C["disque_1000"]
for lo in range(20, 80, 10):
    for c0 in (0.0, 0.25, 0.5, 0.75):
        m = (np.abs(lat)[:, None] >= lo) & (np.abs(lat)[:, None] < lo + 10) & (c >= c0) & (c < c0 + 0.25 + 1e-9 * (c0 == 0.75))
        if m.sum() < 5:
            continue
        lagm = np.clip(LAG[m], 0.0, 90.0)
        print(f"{lo}-{lo + 10},{c0:.2f}-{c0 + 0.25:.2f},{int(m.sum())},{np.median(A1[m]):.1f},{np.median(LAG[m]):.0f},"
              f"{np.median(A1[m] / np.cos(OMEGA_Y * lagm)):.1f}")

print()
print(f"## 6. Résidus de T0 après la loi zonale par bande et la pente en c ({best}) : écart type et longueur de corrélation")
print("bande,ecart_type_C,correlation_a_500km,a_1000km,a_2000km,a_4000km")
res = np.full((nlat, nlon), np.nan)
for hem in ("N", "S"):
    for lo in BANDS:
        W = band_weights(hem, lo)
        m = W > 0
        a, b = wfit(c[m], T0[m], W[m])
        rows = np.where(m.any(axis=1))[0]
        for r in rows:
            if np.isnan(res[r]).all():
                res[r] = T0[r] - (a + b * c[r])
for lo in range(0, 80, 10):
    sel = (np.abs(lat) >= lo) & (np.abs(lat) < lo + 10)
    rows = np.where(sel)[0]
    sd = np.sqrt(np.nanmean(res[rows] ** 2))
    cors = []
    for dkm in (500, 1000, 2000, 4000):
        num = den1 = den2 = 0.0
        for r in rows:
            k = max(1, int(round(dkm / (R * np.radians(2.5) * np.cos(np.radians(lat[r]))))))
            if k >= nlon // 2:
                continue
            x, y = res[r], np.roll(res[r], -k)
            num += (x * y).sum()
            den1 += (x * x).sum()
            den2 += (y * y).sum()
        cors.append(num / np.sqrt(den1 * den2) if den1 > 0 else np.nan)
    print(f"{lo}-{lo + 10},{sd:.2f}," + ",".join(f"{v:.2f}" for v in cors))

# Seconde source : GHCN-CAMS (terres, 0,5°), ramenée sur les nœuds NCEP de terre (moyenne des cellules à ± 1,25°).
g = nc.Dataset(GHCN)
GT = np.ma.filled(np.ma.masked_invalid(np.ma.array(g["air"][:], dtype=float)), np.nan)
GT[np.abs(GT) > 1e3] = np.nan
if np.nanmean(GT) > 100:
    GT -= 273.15
glat = np.array(g["lat"][:], dtype=float)
glon = np.array(g["lon"][:], dtype=float) % 360.0
gm, gA1, gLAG = harmonic(GT, glat[:, None] * np.ones((1, len(glon))))
A1g = np.full((nlat, nlon), np.nan)
LAGg = np.full((nlat, nlon), np.nan)
for j in range(nlat):
    rj = np.abs(glat - lat[j]) <= 1.25
    if not rj.any():
        continue
    for i in range(nlon):
        if not LAND[j, i]:
            continue
        dl = np.abs((glon - lon[i] + 180.0) % 360.0 - 180.0) <= 1.25
        blk = gA1[np.ix_(rj, dl)]
        if np.isfinite(blk).sum() >= 4:
            A1g[j, i] = np.nanmean(blk)
            LAGg[j, i] = np.nanmedian(gLAG[np.ix_(rj, dl)])
print()
print(f"## 7. Terres : NCEP contre GHCN-CAMS par bande ; pente b de A1 contre c ({best}) sur les terres, chaque source")
print("hem,bande,n,A1_ncep_med,A1_ghcn_med,ecart_med,retard_ncep_med,retard_ghcn_med,b_ncep,b_ghcn")
for hem in ("N", "S"):
    for lo in BANDS:
        W = band_weights(hem, lo)
        m = (W > 0) & LAND & np.isfinite(A1g)
        if m.sum() < 5:
            continue
        an, bn = wfit(c[m], A1[m], W[m])
        ag, bg = wfit(c[m], A1g[m], W[m])
        print(f"{hem},{lo}-{lo + 5},{int(m.sum())},{np.median(A1[m]):.1f},{np.median(A1g[m]):.1f},{np.median(A1[m] - A1g[m]):.1f},"
              f"{np.median(LAG[m]):.0f},{np.median(LAGg[m]):.0f},{bn:.1f},{bg:.1f}")

# ---- Contre-lecture de J2-c2 (points 1, 2, 4, 6) ----
c = C["disque_1000"]
lon_w = np.where(lon > 180, lon - 360, lon)
GROENLAND = LAND & (lat[:, None] >= 59) & (lat[:, None] <= 84) & (lon_w[None, :] >= -75) & (lon_w[None, :] <= -10)
# Les calottes (Antarctique, Groenland : 2-3 km de glace) hors de la loi, comme dans J2-c1.
ANTARCTIQUE = (LAND & (lat[:, None] <= -60)) | GROENLAND
print()
print("## 8. Loi retenue : disque_1000, deux hémisphères ensemble, sans les calottes (Antarctique, Groenland : 2-3 km,")
print("## comme J2-c1) ; puis une constante par hémisphère et une pente commune (a_N, a_S, b)")
print("bande,A1_a,A1_b,retard_a,retard_b,A1_aN_hem,A1_aS_hem,A1_b_hem,n_calottes_exclues")
LAW = {}
for lo in BANDS:
    Wn, Ws = band_weights("N", lo), band_weights("S", lo)
    Ws = Ws * ~ANTARCTIQUE
    Wn = Wn * ~ANTARCTIQUE
    mn, ms = Wn > 0, Ws > 0
    cc = np.concatenate([c[mn], c[ms]]); ww = np.concatenate([Wn[mn], Ws[ms]])
    a1a, a1b = wfit(cc, np.concatenate([A1[mn], A1[ms]]), ww)
    la, lb = wfit(cc, np.concatenate([LAG[mn], LAG[ms]]), ww)
    LAW[lo] = (a1a, a1b, la, lb)
    # Constante par hémisphère, pente commune : y = a_h + b c (moindres carrés pondérés, centrés par hémisphère).
    if ms.sum() >= 3:
        xn, yn, wn_ = c[mn], A1[mn], Wn[mn]
        xs, ys, ws_ = c[ms], A1[ms], Ws[ms]
        mxn, myn = (wn_ * xn).sum() / wn_.sum(), (wn_ * yn).sum() / wn_.sum()
        mxs, mys = (ws_ * xs).sum() / ws_.sum(), (ws_ * ys).sum() / ws_.sum()
        vx = (wn_ * (xn - mxn) ** 2).sum() + (ws_ * (xs - mxs) ** 2).sum()
        b = ((wn_ * (xn - mxn) * (yn - myn)).sum() + (ws_ * (xs - mxs) * (ys - mys)).sum()) / vx if vx > 0 else 0.0
        an_, as__ = myn - b * mxn, mys - b * mxs
    else:
        an_ = as__ = b = np.nan
    nx = int(((band_weights("S", lo) > 0) | (band_weights("N", lo) > 0))[ANTARCTIQUE].sum())
    print(f"{lo}-{lo + 5},{a1a:.2f},{a1b:.2f},{la:.2f},{lb:.2f},{an_:.2f},{as__:.2f},{b:.2f},{nx}")

def law_a1(lat_abs, cv):
    i = np.clip((lat_abs - 2.5) / 5.0, 0, 17)
    k = np.minimum(i.astype(int), 16); t = i - k
    tab = np.array([LAW[lo] for lo in BANDS])
    a = tab[k, 0] * (1 - t) + tab[k + 1, 0] * t
    b = tab[k, 1] * (1 - t) + tab[k + 1, 1] * t
    return a + b * cv

RES = A1 - law_a1(np.abs(lat)[:, None] * np.ones((1, nlon)), c)
print()
print("## 9. Résidus de A1 (Terre − loi du point 8), médiane pondérée par l'aire, par surface et classe de c, 35-60° N puis S")
print("hem,surface,classe_c,n,res_med,res_abs_med")
for hem, sel in (("N", lat > 0), ("S", lat < 0)):
    rows = sel & (np.abs(lat) >= 35) & (np.abs(lat) <= 60)
    for nom, surf in (("terre", LAND), ("mer", ~LAND)):
        for c0 in (0.0, 0.25, 0.5, 0.75):
            m = rows[:, None] & surf & (c >= c0) & ((c < c0 + 0.25) | (c0 == 0.75)) & ~ANTARCTIQUE
            if m.sum() < 5:
                continue
            w = np.cos(PHI[m])
            print(f"{hem},{nom},{c0:.2f}-{c0 + 0.25:.2f},{int(m.sum())},{wmedian(RES[m], w):.2f},{wmedian(np.abs(RES[m]), w):.2f}")

# Côtes ouest et côtes est : part de terres d'un disque de 1 000 km centré 1 500 km à l'ouest, et à l'est.
def shifted_share(dkm):
    """Part de terres du disque de 1 000 km centré à dkm km vers l'est (négatif : l'ouest) de chaque nœud."""
    out = np.empty((nlat, nlon))
    for j in range(nlat):
        cosl = max(np.cos(np.radians(lat[j])), 0.05)
        k = int(round(dkm / (R * np.radians(2.5) * cosl)))
        out[j] = np.roll(c[j], -k)
    return out
W_ = shifted_share(-1500.0); E_ = shifted_share(1500.0)
print()
print("## 10. Terres de 35° à 60° N à 0,2 < c < 0,8 : résidu de A1 (Terre − loi) sur les côtes ouest (mer à l'ouest)")
print("## et les côtes est (mer à l'est) ; c à l'ouest et à l'est : disques de 1 000 km centrés à 1 500 km")
print("groupe,n,c_med,res_med,res_p25,res_p75")
base = LAND & (lat[:, None] >= 35) & (lat[:, None] <= 60) & (c > 0.2) & (c < 0.8)
for nom, m in (("cote_ouest", base & (W_ < E_ - 0.3)), ("cote_est", base & (E_ < W_ - 0.3)), ("autres", base & (np.abs(W_ - E_) <= 0.3))):
    if m.sum() < 5:
        continue
    print(f"{nom},{int(m.sum())},{np.median(c[m]):.2f},{np.median(RES[m]):.2f},{np.percentile(RES[m], 25):.2f},{np.percentile(RES[m], 75):.2f}")

# Deux compteurs (point 6) : le masque des terres de la Terre ramené sur la grille de 0,75° du globe (plus proche
# nœud NCEP), et la part de terres de référence aux nœuds NCEP calculée sur ce masque par la distance vraie.
if len(sys.argv) > 3:
    OUT = sys.argv[3]
    CELL = 0.75
    nl, nL = int(360 / CELL), int(180 / CELL)
    clat = -90 + (np.arange(nL) + 0.5) * CELL
    clon = -180 + (np.arange(nl) + 0.5) * CELL
    jj = np.clip(np.rint((90.0 - clat) / 2.5).astype(int), 0, nlat - 1)
    ii = np.rint((clon % 360.0) / 2.5).astype(int) % nlon
    M = LAND[jj[:, None], ii[None, :]].astype(np.uint8)  # rangées du sud au nord
    np.savetxt(os.path.join(OUT, "masque_075.txt"), M, fmt="%d", delimiter="")
    P = xyz(np.radians(clat)[:, None] * np.ones((1, nl)), np.radians(clon)[None, :] * np.ones((nL, 1))).reshape(-1, 3)
    w = (np.cos(np.radians(clat))[:, None] * np.ones((1, nl))).ravel()
    mf = M.ravel().astype(float)
    cosmax = np.cos(1000.0 / R)
    with open(os.path.join(OUT, "c_ref.csv"), "w") as f:
        f.write("lat,lon,c_ref\n")
        for j in range(0, nlat, 2):
            for i in range(0, nlon, 2):
                q = xyz(np.radians(lat[j]), np.radians(lon[i]))
                m = P @ q >= cosmax
                lw = ((lon[i] + 180.0) % 360.0) - 180.0
                f.write(f"{lat[j]:.2f},{lw:.2f},{(w[m] * mf[m]).sum() / w[m].sum():.4f}\n")

# Point 4, suite : la même comparaison des côtes avec une loi commune tirée de amont_2000 (sans les calottes).
print()
print("## 11. Côtes ouest et est (groupes du point 10) : résidu de A1 avec la loi commune de chaque mesure de c")
print("mesure,groupe,n,res_med,res_p25,res_p75,res_abs_med_terres_N_35_60")
for nm in ("disque_1000", "amont_1000", "amont_2000"):
    cv = C[nm]
    tab = []
    for lo in BANDS:
        Wn, Ws = band_weights("N", lo), band_weights("S", lo) * ~ANTARCTIQUE
        Wn = Wn * ~ANTARCTIQUE
        mn, ms = Wn > 0, Ws > 0
        tab.append(wfit(np.concatenate([cv[mn], cv[ms]]), np.concatenate([A1[mn], A1[ms]]), np.concatenate([Wn[mn], Ws[ms]])))
    tab = np.array(tab)
    la = np.abs(lat)[:, None] * np.ones((1, nlon))
    i = np.clip((la - 2.5) / 5.0, 0, 17); k = np.minimum(i.astype(int), 16); t = i - k
    pred = (tab[k, 0] * (1 - t) + tab[k + 1, 0] * t) + (tab[k, 1] * (1 - t) + tab[k + 1, 1] * t) * cv
    r = A1 - pred
    landN = LAND & (lat[:, None] >= 35) & (lat[:, None] <= 60) & ~ANTARCTIQUE
    for nom, m in (("cote_ouest", base & (W_ < E_ - 0.3)), ("cote_est", base & (E_ < W_ - 0.3))):
        print(f"{nm},{nom},{int(m.sum())},{np.median(r[m]):.2f},{np.percentile(r[m], 25):.2f},{np.percentile(r[m], 75):.2f},{np.median(np.abs(r[landN])):.2f}")

# ---- La loi en service (après la contre-lecture) : amont_2000, deux hémisphères ensemble, sans les calottes ----
c = C["amont_2000"]
print()
print("## 12. Loi en service : amont_2000, deux hémisphères ensemble, sans les calottes ; A1 (°C) et retard (jours)")
print("bande,A1_a,A1_b,retard_a,retard_b")
for lo in BANDS:
    Wn, Ws = band_weights("N", lo) * ~ANTARCTIQUE, band_weights("S", lo) * ~ANTARCTIQUE
    mn, ms = Wn > 0, Ws > 0
    cc = np.concatenate([c[mn], c[ms]]); ww = np.concatenate([Wn[mn], Ws[ms]])
    a1a, a1b = wfit(cc, np.concatenate([A1[mn], A1[ms]]), ww)
    la, lb = wfit(cc, np.concatenate([LAG[mn], LAG[ms]]), ww)
    print(f"{lo}-{lo + 5},{a1a:.2f},{a1b:.2f},{la:.2f},{lb:.2f}")

# Deux compteurs (amont) : le masque et le vent de la Terre ramenés sur la grille de 0,75° (plus proche nœud NCEP),
# et la part de terres en amont calculée ici sur cette grille, même algorithme que `season.rs`.
if len(sys.argv) > 3:
    Uc = U[jj[:, None], ii[None, :]]
    Vc = V[jj[:, None], ii[None, :]]
    np.savetxt(os.path.join(OUT, "vent_075.txt"), np.stack([Uc.ravel(), Vc.ravel()], axis=1), fmt="%.6f")
    cell = np.radians(CELL)
    phi = np.radians(clat)[:, None] * np.ones((1, nl))
    lam = np.radians(clon)[None, :] * np.ones((nL, 1))
    phi, lam = phi.ravel(), lam.ravel()
    num = np.zeros(phi.size); den = 0.0; s_ = 0.0
    Lk, dsk = 2000.0, 50.0
    while s_ <= 4 * Lk:
        j = np.clip(np.floor((phi + np.pi / 2) / cell).astype(int), 0, nL - 1)
        i = np.floor((lam + np.pi) / cell).astype(int) % nl
        w = np.exp(-s_ / Lk)
        num += w * M[j, i]; den += w
        u, v = Uc[j, i], Vc[j, i]
        sp = np.maximum(np.hypot(u, v), 1e-6)
        d = dsk / R
        phi = phi - (v / sp) * d
        lam = lam - (u / sp) * d / np.maximum(np.cos(phi), 1e-3)
        over = phi > np.pi / 2
        phi = np.where(over, np.pi - phi, phi); lam = np.where(over, lam + np.pi, lam)
        under = phi < -np.pi / 2
        phi = np.where(under, -np.pi - phi, phi); lam = np.where(under, lam + np.pi, lam)
        s_ += dsk
    np.savetxt(os.path.join(OUT, "amont_ref_075.txt"), (num / den).reshape(nL, nl), fmt="%.6f")
    # Sensibilité à la grille : la part de 0,75° lue aux nœuds NCEP contre celle de 2,5° (section 1).
    cg = (num / den).reshape(nL, nl)
    jn = np.clip(np.floor((lat + 90) / CELL).astype(int), 0, nL - 1)
    inn = np.floor((((lon + 180) % 360)) / CELL).astype(int) % nl
    dif = cg[jn[:, None], inn[None, :]] - C["amont_2000"]
    print()
    print(f"## 13. amont_2000 sur 0,75° contre 2,5° aux nœuds NCEP : écart médian absolu {np.median(np.abs(dif)):.3f}, p95 {np.percentile(np.abs(dif), 95):.3f}")
