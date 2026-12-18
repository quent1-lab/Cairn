"""J2-b2 — les taches d'exposition homogène, la même mesure sur la Terre et sur le globe.

Une fenêtre d'altitude de 512 × 512 pixels de ≈ 90 m. Composante de la pente vers le pôle de l'hémisphère,
p = −∇z · n̂_pôle, par différences centrées à la base de 180 m (± 1 pixel) et de 900 m (± 5). Classes : ubac si
atan(p) > s₀, adret si atan(p) < −s₀, sinon plat ; s₀ = 2° et 5°. Une tache = composante 4-connexe de pixels de terre
(altitude > 0) de même classe dans la fenêtre. Groupe de rugosité de la fenêtre : pente médiane des terres à 180 m
(< 1°, 1-5°, > 5°).

Sources :
- Terre : Copernicus DEM GLO-90 (3 secondes d'arc, ≈ 90 m), tuiles de 1° tirées comme `scripts/rel/terre.py`
  (graine, 60° S-60° N) ; la fenêtre au centre de la tuile, gardée si ≥ 10 % de terre ; nord = vers les lignes du haut.
- Globe : les fenêtres écrites par `globe_taches exposition` (index.csv : latitude, nord en coordonnées de grille, pas
  vrais en mètres).

Sous-commandes (chaque tache est écrite dans un CSV, `resume` les met en commun) :
  terre <dossier temporaire> <sortie.csv> [n tuiles] [graine]
  globe <dossier des fenêtres> <sortie.csv>
  resume <taches.csv>...
Usage : PYTHONPATH=<pylib> ~/outils/pdfenv/bin/python scripts/j2b2/exposition.py … (numpy, scipy, tifffile, imagecodecs)
"""
import csv
import math
import os
import sys
import urllib.error
import urllib.request

import numpy as np

W = 512
BASES = [(1, 180), (5, 900)]
SEUILS = [2.0, 5.0]
GROUPES = [("lisse<1deg", 0.0, 1.0), ("moyen1-5deg", 1.0, 5.0), ("rugueux>5deg", 5.0, 90.0)]
ENTETE = ["source", "unite", "fenetre", "groupe", "base_m", "seuil_deg", "classe", "aire_km2", "bord"]


def gradients(z, k, dx, dy):
    """Gradient (dz/dcolonne, dz/dligne) en m/m par différences centrées de ± k pixels, sur l'intérieur [k:-k, k:-k]."""
    gx = (z[k:-k, 2 * k:] - z[k:-k, :-2 * k]) / (2 * k * dx)
    gy = (z[2 * k:, k:-k] - z[:-2 * k, k:-k]) / (2 * k * dy)
    return gx, gy


def analyse(z, pole, dx, dy, source, unite, fenetre, sortie):
    """Écrit les taches d'une fenêtre. `pole` : direction du pôle de l'hémisphère en (colonne, ligne), unitaire."""
    from scipy import ndimage

    gx1, gy1 = gradients(z, 1, dx, dy)
    terre1 = z[1:-1, 1:-1] > 0
    if terre1.sum() == 0:
        return
    pente = np.degrees(np.arctan(np.hypot(gx1, gy1)))[terre1]
    med = float(np.median(pente))
    groupe = next(g for g, lo, hi in GROUPES if lo <= med < hi)
    pix = dx * dy / 1e6
    for k, base in BASES:
        gx, gy = gradients(z, k, dx, dy)
        terre = z[k:-k, k:-k] > 0
        p = np.degrees(np.arctan(-(gx * pole[0] + gy * pole[1])))
        sortie.writerow([source, unite, fenetre, groupe, base, "", "terre", f"{terre.sum() * pix:.4f}", 0])
        for s0 in SEUILS:
            for classe, masque in [("ubac", (p > s0) & terre), ("adret", (p < -s0) & terre)]:
                lab, n = ndimage.label(masque)
                if n == 0:
                    continue
                aires = np.bincount(lab.ravel())[1:] * pix
                bord = np.zeros(n + 1, bool)
                for b in (lab[0, :], lab[-1, :], lab[:, 0], lab[:, -1]):
                    bord[b] = True
                bord = bord[1:]
                for a, e in zip(aires, bord):
                    sortie.writerow([source, unite, fenetre, groupe, base, s0, classe, f"{a:.4f}", int(e)])


def nom_tuile(lat, lon):
    ns = "N" if lat >= 0 else "S"
    ew = "E" if lon >= 0 else "W"
    return f"Copernicus_DSM_COG_30_{ns}{abs(lat):02d}_00_{ew}{abs(lon):03d}_00_DEM"


def terre(tmp, chemin_sortie, n_tuiles=150, graine=1):
    import tifffile

    url = "https://copernicus-dem-90m.s3.amazonaws.com/{n}/{n}.tif"
    rng = np.random.default_rng(graine)
    faites, essais = 0, 0
    with open(chemin_sortie, "w", newline="") as fh:
        sortie = csv.writer(fh)
        sortie.writerow(ENTETE)
        while faites < n_tuiles and essais < 40 * n_tuiles:
            essais += 1
            lat = int(rng.integers(-60, 60))
            lon = int(rng.integers(-180, 180))
            n = nom_tuile(lat, lon)
            chemin = os.path.join(tmp, n + ".tif")
            try:
                urllib.request.urlretrieve(url.format(n=n), chemin)
            except urllib.error.HTTPError:
                continue
            z = tifffile.imread(chemin).astype(np.float64)
            os.remove(chemin)
            lignes, colonnes = z.shape  # tuile entière : 1° sur chaque axe
            r0, c0 = (lignes - W) // 2, (colonnes - W) // 2
            if r0 < 0 or c0 < 0:
                continue
            z = z[r0:r0 + W, c0:c0 + W]
            if (z > 0).mean() < 0.10:
                continue
            faites += 1
            lat_c = lat + 0.5
            dy = 111_320.0 / lignes
            dx = 111_320.0 * math.cos(math.radians(lat_c)) / colonnes
            pole = (0.0, -1.0) if lat_c > 0 else (0.0, 1.0)  # lignes du nord au sud
            analyse(z, pole, dx, dy, "terre", n, 0, sortie)
            fh.flush()
            print(f"# tuile {faites}/{n_tuiles} {n} ({essais} tirages)", file=sys.stderr, flush=True)
    print(f"# Copernicus GLO-90 : {faites} fenêtres, {essais} tirages, graine {graine}", file=sys.stderr)


def globe(dossier, chemin_sortie):
    with open(os.path.join(dossier, "index.csv")) as fi, open(chemin_sortie, "w", newline="") as fh:
        sortie = csv.writer(fh)
        sortie.writerow(ENTETE)
        for r in csv.DictReader(fi):
            z = np.fromfile(os.path.join(dossier, r["fichier"]), dtype="<f4").astype(np.float64).reshape(W, W)
            nord = (float(r["nord_u"]), float(r["nord_v"]))
            signe = 1.0 if float(r["lat_deg"]) >= 0 else -1.0
            pole = (signe * nord[0], signe * nord[1])
            analyse(z, pole, float(r["pas_u_m"]), float(r["pas_v_m"]), "globe", r["seed"], r["k"], sortie)


def mediane_ponderee(a):
    a = np.sort(a)
    c = np.cumsum(a)
    return float(a[np.searchsorted(c, c[-1] / 2)]) if a.size else float("nan")


def resume(chemins):
    lignes = []
    for ch in chemins:
        with open(ch) as fh:
            lignes += list(csv.DictReader(fh))
    print("source,unite,groupe,base_m,seuil_deg,classe,fenetres,taches,part_terres_pct,aire_vue_km2,p90_vue_km2,bord_pct")
    cles = {}
    for r in lignes:
        for unite in (r["unite"] if r["source"] == "globe" else "toutes", "toutes"):
            for groupe in (r["groupe"], "tous"):
                cles.setdefault((r["source"], unite, groupe, r["base_m"]), []).append(r)
    for (source, unite, groupe, base), rs in sorted(cles.items()):
        terre = sum(float(r["aire_km2"]) for r in rs if r["classe"] == "terre")
        fen = len({(r["unite"], r["fenetre"]) for r in rs if r["classe"] == "terre"})
        for s0 in SEUILS:
            for classe in ("ubac", "adret"):
                sel = [r for r in rs if r["classe"] == classe and float(r["seuil_deg"] or 0) == s0]
                if not sel:
                    continue
                a = np.array([float(r["aire_km2"]) for r in sel])
                b = np.array([r["bord"] == "1" for r in sel])
                srt = np.sort(a)
                c = np.cumsum(srt)
                p90 = float(srt[np.searchsorted(c, 0.9 * c[-1])])
                print(
                    f"{source},{unite},{groupe},{base},{s0:g},{classe},{fen},{a.size},{100 * a.sum() / terre:.1f},"
                    f"{mediane_ponderee(a):.3f},{p90:.2f},{100 * a[b].sum() / a.sum():.1f}"
                )


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "terre":
        terre(sys.argv[2], sys.argv[3], *(int(x) for x in sys.argv[4:6]))
    elif cmd == "globe":
        globe(sys.argv[2], sys.argv[3])
    elif cmd == "resume":
        resume(sys.argv[2:])
