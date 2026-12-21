#!/usr/bin/env python3
"""J2-e : assemble la maquette des vues du globe en une seule page (données et polices incluses).

Usage : j2e-assembler.py <dossier de globe_export> <page de sortie>   (numpy et Pillow requis)
"""
import base64, io, json, os, sys
import numpy as np
from PIL import Image

src, sortie = sys.argv[1:3]
ici = os.path.dirname(os.path.abspath(__file__))
polices = os.path.join(ici, "../../../../crates/client/site/fonts")
b64 = lambda o: base64.b64encode(o).decode()
meta = json.load(open(os.path.join(src, "meta.json")))


def couche(nom, w, h, boucle):
    """PNG : rouge = biome + 16 × couvert, vert et bleu = (altitude + 200 m) × 15."""
    d, n = open(os.path.join(src, nom + ".bin"), "rb").read(), w * h
    alt = np.frombuffer(d, "<f4", n).reshape(h, w)
    bio, can = (np.frombuffer(d, "u1", n, k * n).reshape(h, w).copy() for k in (4, 5))
    # Les biomes de terre débordent en mer, pour que la côte (lue dans l'altitude) ne se teinte pas de bleu.
    terre = alt > 0
    for _ in range(12):
        for axe, pas in ((0, 1), (0, -1), (1, 1), (1, -1)):
            t, b = np.roll(terre, pas, axe), np.roll(bio, pas, axe)
            if not boucle or axe == 0:
                bord = [slice(None)] * 2
                bord[axe] = 0 if pas == 1 else -1
                t[tuple(bord)] = False
            m = t & ~terre
            bio[m], terre = b[m], terre | m
    q = np.clip(np.round((alt + 200) * 15), 0, 65535).astype("u2")
    f = io.BytesIO()
    Image.fromarray(np.dstack([bio | (can >> 4 << 4), q >> 8, q & 255]).astype("u1")).save(f, "PNG", optimize=True)
    return b64(f.getvalue())


page = open(os.path.join(ici, "j2e-vues.html"), encoding="utf-8").read()
for cle, val in {
    "META": json.dumps(meta),
    "GLOBE": couche("globe", meta["globe"]["l"], meta["globe"]["h"], True),
    "REGION": couche("region", meta["region"]["n"], meta["region"]["n"], False),
    "PIXELIFY": b64(open(os.path.join(polices, "pixelify-sans-latin.woff2"), "rb").read()),
    "INTER": b64(open(os.path.join(polices, "inter-latin.woff2"), "rb").read()),
}.items():
    page = page.replace(f"@@{cle}@@", val)
open(sortie, "w", encoding="utf-8").write(page)
print(f"{sortie} : {len(page) / 1e6:.1f} Mo")
