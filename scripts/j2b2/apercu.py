"""J2-b2 — aperçu des taches d'exposition : fenêtres de 46 km du globe et de la Terre côte à côte, par rugosité.

Ombrage du relief en gris ; ubac (pente vers le pôle au-delà de s₀) en bleu, adret en orange ; base 180 m, s₀ = 2°
(les mêmes définitions que `exposition.py`). Pour chaque tuile Terre donnée, la fenêtre du globe dont la pente médiane
est la plus proche.

Usage : PYTHONPATH=<pylib> ~/outils/pdfenv/bin/python scripts/j2b2/apercu.py <dossier des fenêtres du globe>
        <dossier temporaire> <sortie.png> <tuile Copernicus>...
"""
import csv
import math
import os
import sys
import urllib.request

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(__file__))
from exposition import W, gradients  # noqa: E402

S0 = 2.0


def mediane_pente(z, dx, dy):
    gx, gy = gradients(z, 1, dx, dy)
    t = z[1:-1, 1:-1] > 0
    return float(np.median(np.degrees(np.arctan(np.hypot(gx, gy)))[t])) if t.any() else 0.0


def image(z, pole, dx, dy):
    gx, gy = gradients(z, 1, dx, dy)
    terre = z[1:-1, 1:-1] > 0
    # Ombrage : lumière du nord-ouest de l'image, 45° de hauteur.
    nx, ny = -gx, -gy
    l = np.array([-1.0, -1.0, 1.4])
    l /= np.linalg.norm(l)
    ombre = (nx * l[0] + ny * l[1] + l[2]) / np.sqrt(nx * nx + ny * ny + 1)
    g = np.clip(0.35 + 0.65 * ombre, 0, 1)
    rgb = np.stack([g, g, g], -1)
    p = np.degrees(np.arctan(-(gx * pole[0] + gy * pole[1])))
    bleu, orange = np.array([0.25, 0.45, 0.95]), np.array([0.98, 0.6, 0.15])
    for m, c in (((p > S0) & terre, bleu), ((p < -S0) & terre, orange)):
        rgb[m] = 0.45 * rgb[m] + 0.55 * c
    rgb[~terre] = np.array([0.55, 0.7, 0.85])
    return Image.fromarray((rgb * 255).astype(np.uint8))


def main():
    dossier, tmp, sortie, tuiles = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
    import tifffile

    globe = []
    with open(os.path.join(dossier, "index.csv")) as fi:
        for r in csv.DictReader(fi):
            z = np.fromfile(os.path.join(dossier, r["fichier"]), dtype="<f4").astype(np.float64).reshape(W, W)
            dx, dy = float(r["pas_u_m"]), float(r["pas_v_m"])
            s = 1.0 if float(r["lat_deg"]) >= 0 else -1.0
            if (z > 0).mean() < 0.9:
                continue
            globe.append((mediane_pente(z, dx, dy), z, (s * float(r["nord_u"]), s * float(r["nord_v"])), dx, dy, r))
    paires = []
    for n in tuiles:
        chemin = os.path.join(tmp, n + ".tif")
        urllib.request.urlretrieve(f"https://copernicus-dem-90m.s3.amazonaws.com/{n}/{n}.tif", chemin)
        z = tifffile.imread(chemin).astype(np.float64)
        os.remove(chemin)
        lignes, colonnes = z.shape
        r0, c0 = (lignes - W) // 2, (colonnes - W) // 2
        z = z[r0:r0 + W, c0:c0 + W]
        lat = int(n.split("_")[3][1:]) * (1 if "_N" in n else -1) + 0.5
        dy, dx = 111_320.0 / lignes, 111_320.0 * math.cos(math.radians(lat)) / colonnes
        pole = (0.0, -1.0) if lat > 0 else (0.0, 1.0)
        m = mediane_pente(z, dx, dy)
        g = min(globe, key=lambda e: abs(e[0] - m))
        paires.append(((m, z, pole, dx, dy, n), g))
    marge, haut = 8, 28
    img = Image.new("RGB", (2 * (W - 2) + 3 * marge, len(paires) * (W - 2 + haut + marge) + marge + haut), "white")
    d = ImageDraw.Draw(img)
    d.text((marge, 6), "Globe (gauche) et Terre (droite), 46 km ; bleu : ubac, orange : adret (pente > 2 deg, base 180 m)", fill="black")
    for k, (t, g) in enumerate(paires):
        y = haut + k * (W - 2 + haut + marge)
        for col, (m, z, pole, dx, dy, nom) in enumerate((g, t)):
            x = marge + col * (W - 2 + marge)
            etiquette = f"globe seed {nom['seed']} lat {float(nom['lat_deg']):.0f}" if col == 0 else nom.replace("Copernicus_DSM_COG_30_", "").replace("_DEM", "")
            d.text((x, y + 6), f"{etiquette} - pente mediane {m:.1f} deg", fill="black")
            img.paste(image(z, pole, dx, dy), (x, y + haut - 6))
    img.save(sortie)


if __name__ == "__main__":
    main()
