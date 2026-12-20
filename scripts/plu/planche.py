#!/usr/bin/env python3
"""PLU : planches de comparaison. Usage : planche.py <motif d'image avec {seed} et {v}> <variante gauche> <variante
droite> <x0,y0,largeur,hauteur de la découpe> <sortie.png> [seeds a,b,c,d] [réduction]

Par seed, une rangée : la découpe de l'image de la variante gauche, puis celle de la droite (pillow requis)."""
import sys

from PIL import Image

motif, ga, dr, boite, sortie = sys.argv[1:6]
seeds = (sys.argv[6] if len(sys.argv) > 6 else "42,7,1337,2024").split(",")
red = float(sys.argv[7]) if len(sys.argv) > 7 else 0.5
x0, y0, l, h = map(int, boite.split(","))
lw, lh = int(l * red), int(h * red)
out = Image.new("RGB", (2 * lw + 6, len(seeds) * (lh + 6)), (16, 16, 20))
for i, s in enumerate(seeds):
    for j, v in enumerate((ga, dr)):
        im = Image.open(motif.format(seed=s, v=v)).convert("RGB").crop((x0, y0, x0 + l, y0 + h)).resize((lw, lh))
        out.paste(im, (j * (lw + 6), i * (lh + 6)))
out.save(sortie)
