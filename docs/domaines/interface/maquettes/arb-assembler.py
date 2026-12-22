#!/usr/bin/env python3
"""Maquette ARB : met dans la page la planche de l'essai 3D (e3d-a.html), un acacia en plus. Usage : arb-assembler.py <source> <page>"""
import re, sys, pathlib
ici = pathlib.Path(__file__).parent; e = (ici / "e3d-a.html").read_text(); s = open(sys.argv[1]).read()
a = e[e.index("const CW = 24"):e.index("  const peau = [")].replace("COLS = 10", "COLS = 6")
a += """  masque(5, v, (x, y, xi, yi, s) => {
    for (const sg of [-1, 1]) if (y > 11 && y < 22 && Math.abs(x - 12 - sg * (22 - y) * .3) < .8) return x < 12 ? 4 : 5;
    if (tronc(x, y, 11.2, 21, 35, 1.7)) return x < 12 ? 4 : 5;
    let b = 0; for (const [cx, cy, rx, ry] of [[12, 9, 11, 2.8], [6.5, 11.6, 5, 2], [17.5, 12, 5, 2], [12, 6.8, 6.5, 2]]) { const dx = (x - cx) / rx, dy = (y - cy) / ry; if (Math.hypot(dx, dy) < 1) b = Math.max(b, -dx * .5 - dy + (((xi * 7 + yi * 13) % 5) - 2) * .08 > .3 ? 3 : -dx * .5 - dy > -.35 ? 2 : 1); }
    return b;
  }, ['#4f6430', '#6f863c', '#93a650', '#6b4f36', '#4a3626'], '#262a17');
}
"""
s = s.replace("/*PLANCHE_A*/", a)
s = s.replace("/*NIV*/", "${tabGL(NIVEAUX)}").replace("/*NIVY*/", "${tabGL(NIV_Y)}").replace("/*AW*/", "${AW}.").replace("/*AH*/", "${AH}.")
open(sys.argv[2], "w").write(s)
