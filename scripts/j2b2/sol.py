"""J2-b2 — la taille et l'amplitude des taches de texture du sol, sur SoilGrids 2.0 (ISRIC).

Teneur en sable (g/kg dans SoilGrids, rendue en %) à 0-5 cm et 60-100 cm, tuile de 1° demandée par WCS en
latitude-longitude (pixel ≈ 0,0023° ; valeur ≤ 0 = pas de donnée : eau, glace, ville). SoilGrids est une prédiction
par apprentissage (covariables à 250 m-1 km) : elle **lisse les petites échelles** ; l'écart type et la longueur de
corrélation en sont des bornes basse et haute.

Par tuile et profondeur : écart type du sable ; corrélation ρ(L) des anomalies (moyenne de la tuile retirée) à
L = 0,5, 1, 2, 5, 10, 20, 40 km sur les deux axes, moyennée ; L½, la longueur où ρ passe sous 0,5 (interpolée) ; part
des pixels sableux (sable ≥ 70 % : sable et sable limoneux de l'USDA) et leurs taches 4-connexes (aires en km²,
touchant ou non le bord).

Tuiles : `--copernicus <taches.csv>` reprend les tuiles de terre de `exposition.py terre` (graine 1) ; sinon des noms
« N46E019 » donnés en arguments (groupe nommé).
Usage : PYTHONPATH=<pylib> ~/outils/pdfenv/bin/python scripts/j2b2/sol.py <groupe> <sortie_tuiles.csv>
        <sortie_taches.csv> (--copernicus <taches.csv> | N46E019 …)
        PYTHONPATH=<pylib> ~/outils/pdfenv/bin/python scripts/j2b2/sol.py resume <sortie_tuiles.csv> <sortie_taches.csv>
"""
import csv
import io
import math
import re
import sys
import urllib.request

import numpy as np

URL = ("https://maps.isric.org/mapserv?map=/map/sand.map&SERVICE=WCS&VERSION=2.0.1&REQUEST=GetCoverage"
       "&COVERAGEID=sand_{p}_mean&FORMAT=image/tiff&SUBSET=long({lo},{lo1})&SUBSET=lat({la},{la1})"
       "&SUBSETTINGCRS=http://www.opengis.net/def/crs/EPSG/0/4326&OUTPUTCRS=http://www.opengis.net/def/crs/EPSG/0/4326")
PROFONDEURS = ["0-5cm", "60-100cm"]
LAGS_KM = [0.5, 1, 2, 5, 10, 20, 40]
SABLEUX = 70.0


def lire(lat, lon, prof):
    import tifffile

    with urllib.request.urlopen(URL.format(p=prof, lo=lon, lo1=lon + 1, la=lat, la1=lat + 1), timeout=120) as r:
        donnees = r.read()
    with tifffile.TiffFile(io.BytesIO(donnees)) as t:
        z = t.asarray().astype(np.float64)
        echelle = t.pages[0].tags["ModelPixelScaleTag"].value
    z[z <= 0] = np.nan
    return z / 10.0, echelle[0], echelle[1]


def correlation(a, k, axe):
    """ρ des anomalies `a` (NaN = sans donnée) au décalage de k pixels sur `axe`."""
    if k >= a.shape[axe]:
        return float("nan")
    x = a[:, :-k] if axe == 1 else a[:-k, :]
    y = a[:, k:] if axe == 1 else a[k:, :]
    m = ~np.isnan(x) & ~np.isnan(y)
    if m.sum() < 100:
        return float("nan")
    return float(np.mean(x[m] * y[m]) / np.nanvar(a))


def mesure(nom, lat, lon, groupe, sortie_t, sortie_p):
    from scipy import ndimage

    for prof in PROFONDEURS:
        try:
            s, plon, plat = lire(lat, lon, prof)
        except Exception as e:  # tuile sans donnée ou serveur indisponible : dite, pas cachée
            print(f"# {nom} {prof} : {e}", file=sys.stderr)
            continue
        valides = ~np.isnan(s)
        if valides.mean() < 0.10:
            continue
        dx = plon * 111.32 * math.cos(math.radians(lat + 0.5))  # km
        dy = plat * 111.32
        a = s - np.nanmean(s)
        rho = []
        for L in LAGS_KM:
            r = [correlation(a, max(1, round(L / dx)), 1), correlation(a, max(1, round(L / dy)), 0)]
            rho.append(float(np.nanmean(r)) if not all(math.isnan(x) for x in r) else float("nan"))
        demi = float("nan")
        prec = (0.0, 1.0)
        for L, r in zip(LAGS_KM, rho):
            if not math.isnan(r) and r < 0.5:
                demi = prec[0] + (prec[1] - 0.5) / (prec[1] - r) * (L - prec[0])
                break
            if not math.isnan(r):
                prec = (L, r)
        sab = valides & (np.nan_to_num(s) >= SABLEUX)
        lab, n = ndimage.label(sab)
        aires = np.bincount(lab.ravel())[1:] * dx * dy
        bord = np.zeros(n + 1, bool)
        for b in (lab[0, :], lab[-1, :], lab[:, 0], lab[:, -1]):
            bord[b] = True
        for ar, e in zip(aires, bord[1:]):
            sortie_p.writerow([groupe, nom, prof, f"{ar:.3f}", int(e)])
        sortie_t.writerow([groupe, nom, prof, lat, lon, f"{valides.mean():.3f}", f"{np.nanmean(s):.1f}", f"{np.nanstd(s):.2f}"]
                          + [f"{r:.3f}" for r in rho] + [f"{demi:.2f}", f"{100 * sab.sum() / valides.sum():.2f}",
                                                         f"{valides.sum() * dx * dy:.1f}"])
        print(f"# {groupe} {nom} {prof} : sable {np.nanmean(s):.0f} ± {np.nanstd(s):.1f} %, L½ {demi:.1f} km", file=sys.stderr, flush=True)


def tuiles_copernicus(chemin):
    vus = []
    with open(chemin) as fh:
        for r in csv.DictReader(fh):
            if r["unite"] not in vus:
                vus.append(r["unite"])
    out = []
    for n in vus:
        m = re.search(r"_([NS])(\d+)_00_([EW])(\d+)_00_", n)
        lat = int(m.group(2)) * (1 if m.group(1) == "N" else -1)
        lon = int(m.group(4)) * (1 if m.group(3) == "E" else -1)
        out.append((f"{m.group(1)}{m.group(2)}{m.group(3)}{m.group(4)}", lat, lon))
    return out


def tuiles_nommees(noms):
    out = []
    for n in noms:
        m = re.fullmatch(r"([NS])(\d+)([EW])(\d+)", n)
        out.append((n, int(m.group(2)) * (1 if m.group(1) == "N" else -1), int(m.group(4)) * (1 if m.group(3) == "E" else -1)))
    return out


def ponderee(a, q):
    a = np.sort(a)
    c = np.cumsum(a)
    return float(a[np.searchsorted(c, q * c[-1])]) if a.size else float("nan")


def resume(chemin_t, chemin_p):
    with open(chemin_t) as fh:
        tu = list(csv.DictReader(fh))
    with open(chemin_p) as fh:
        pa = list(csv.DictReader(fh))
    print("groupe,profondeur,tuiles,sable_moyen_pct,ecart_type_p25,ecart_type_p50,ecart_type_p75,L_demi_p25_km,L_demi_p50_km,"
          "L_demi_p75_km,rho_2km_p50,rho_10km_p50,sableux_pct,taches_sableuses,aire_vue_km2,aire_vue_p90_km2,bord_pct")
    for g in sorted({r["groupe"] for r in tu}):
        for prof in PROFONDEURS:
            t = [r for r in tu if r["groupe"] == g and r["profondeur"] == prof]
            if not t:
                continue
            f = lambda k: np.array([float(r[k]) for r in t])  # noqa: E731
            q = lambda v, p: float(np.nanpercentile(v, p))  # noqa: E731
            terre = f("aire_km2").sum()
            sab = (f("sableux_pct") / 100 * f("aire_km2")).sum()
            p = [r for r in pa if r["groupe"] == g and r["profondeur"] == prof]
            aires = np.array([float(r["aire_km2"]) for r in p])
            b = np.array([r["bord"] == "1" for r in p])
            print(f"{g},{prof},{len(t)},{q(f('sable_moyen'), 50):.0f},{q(f('ecart_type'), 25):.1f},{q(f('ecart_type'), 50):.1f},"
                  f"{q(f('ecart_type'), 75):.1f},{q(f('L_demi_km'), 25):.1f},{q(f('L_demi_km'), 50):.1f},{q(f('L_demi_km'), 75):.1f},"
                  f"{q(f('rho_2km'), 50):.2f},{q(f('rho_10km'), 50):.2f},{100 * sab / terre:.1f},{aires.size},"
                  f"{ponderee(aires, 0.5):.1f},{ponderee(aires, 0.9):.0f},{100 * aires[b].sum() / max(aires.sum(), 1e-9):.0f}")


ENTETE_T = ["groupe", "tuile", "profondeur", "lat", "lon", "part_valide", "sable_moyen", "ecart_type"] + \
    [f"rho_{L:g}km" for L in LAGS_KM] + ["L_demi_km", "sableux_pct", "aire_km2"]

if __name__ == "__main__":
    if sys.argv[1] == "resume":
        resume(sys.argv[2], sys.argv[3])
        sys.exit()
    groupe, ct, cp = sys.argv[1], sys.argv[2], sys.argv[3]
    tuiles = tuiles_copernicus(sys.argv[5]) if sys.argv[4] == "--copernicus" else tuiles_nommees(sys.argv[4:])
    with open(ct, "w", newline="") as ft, open(cp, "w", newline="") as fp:
        st, sp = csv.writer(ft), csv.writer(fp)
        st.writerow(ENTETE_T)
        sp.writerow(["groupe", "tuile", "profondeur", "aire_km2", "bord"])
        for nom, lat, lon in tuiles:
            mesure(nom, lat, lon, groupe, st, sp)
            ft.flush()
            fp.flush()
