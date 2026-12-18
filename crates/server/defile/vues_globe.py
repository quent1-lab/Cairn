#!/usr/bin/env python3
"""Défilé des seeds (chantier DEF) : vues en globe d'un lot, pour une notation hors du navigateur.

Pour chaque seed du lot, une image de 2 × 2 globes orthographiques : en haut les biomes, en bas l'altitude ;
à gauche la face centrée sur 0° de longitude et 30° nord, à droite l'antipode (180°, 30° sud). Les deux
faces couvrent toute la sphère. Même projection que la page (index.html, globeDessiner), sans ombre.

Usage : vues_globe.py <dossier du lot> <dossier de sortie> [rayon en pixels, défaut 300]
Dépendances : numpy et Pillow (sur la VM : python de ~/outils/pdfenv, Pillow installé avec pip --target).
"""
import json
import os
import sys

import numpy as np
from PIL import Image

lot, sortie = sys.argv[1], sys.argv[2]
R = int(sys.argv[3]) if len(sys.argv) > 3 else 300
meta = json.load(open(os.path.join(lot, "lot.json"), encoding="utf-8"))
L = meta["largeur"]
H = L // 2
os.makedirs(sortie, exist_ok=True)

# Les pixels du disque, une fois pour toutes.
c = (np.arange(2 * R) + 0.5 - R) / R
x, y = np.meshgrid(c, -c)
dedans = x * x + y * y <= 1
z = np.sqrt(np.clip(1 - x * x - y * y, 0, 1))


def disque(couche, phi0, lam0):
    sp, cp = np.sin(phi0), np.cos(phi0)
    lat = np.arcsin(np.clip(z * sp + y * cp, -1, 1))
    lon = lam0 + np.arctan2(x, z * cp - y * sp)
    u = (lon / (2 * np.pi) + 0.5) % 1.0
    sx = np.minimum(L - 1, (u * L).astype(int))
    sy = np.clip(((0.5 - lat / np.pi) * H).astype(int), 0, H - 1)
    out = couche[sy, sx]
    out[~dedans] = (18, 21, 28)
    return out


for seed in meta["seeds"]:
    img = np.asarray(Image.open(os.path.join(lot, "out", f"globe_{seed}_eqr.png")).convert("RGB"))
    # Couches de globe_png : 0 altitude (haut gauche), 3 biomes (bas droite), séparées par 8 pixels.
    alt = img[0:H, 0:L]
    bio = img[H + 8:2 * H + 8, L + 8:2 * L + 8]
    m = 8
    toile = np.full((4 * R + m, 4 * R + m, 3), (18, 21, 28), dtype=np.uint8)
    for ligne, couche in enumerate((bio, alt)):
        for col, (phi0, lam0) in enumerate(((np.radians(30), 0.0), (np.radians(-30), np.pi))):
            oy, ox = ligne * (2 * R + m), col * (2 * R + m)
            toile[oy:oy + 2 * R, ox:ox + 2 * R] = disque(couche, phi0, lam0)
    Image.fromarray(toile).save(os.path.join(sortie, f"globe_{seed}.png"))
print(f"{len(meta['seeds'])} vues dans {sortie}")
