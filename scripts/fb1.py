"""FB-1 : lecture de l'ombre du bois (`out/fb1/<scène>_<seed>.bois.csv`). Hiver = trimestres 0 et 3.
Usage : python3 scripts/fb1.py [dossier]"""
import csv, sys, glob, os
from collections import defaultdict
d = sys.argv[1] if len(sys.argv) > 1 else "out/fb1"
def med(v):
    v = sorted(v); return v[len(v)//2] if v else float("nan")
for path in sorted(glob.glob(os.path.join(d, "*.bois.csv"))):
    run = os.path.basename(path).replace(".bois.csv", "")
    rows = list(csv.DictReader(open(path)))
    w = [r for r in rows if r["trimestre"] in ("0", "3")]
    out = []
    for bout in ("bas", "haut"):
        x = [r for r in w if r["bout"] == bout]
        fire = [r for r in x if float(r["kg"]) > 0]
        inf = sum(1 for r in fire if r["rayon_m"] == "inf")
        h = [float(r["portage_h_par_membre"]) for r in fire if r["rayon_m"] != "inf"]
        rad = [float(r["rayon_m"]) for r in fire if r["rayon_m"] != "inf"]
        kgm = [float(r["kg"]) / max(1, int(r["membres"])) for r in fire]
        out.append(f"{bout} : nuits de feu {len(fire)}/{len(x)} · kg/membre/nuit méd {med(kgm):.1f} · rayon méd {med(rad):.0f} m, max {max(rad) if rad else float('nan'):.0f} · portage h/membre/jour méd {med(h):.2f}, 90e {sorted(h)[int(.9*len(h))] if h else float('nan'):.2f} · stock épuisé à 1,5 km : {inf}")
    fha = sorted(set(r["foret_ha_1500m"] for r in w))
    print(f"## {run} · forêt dans 1,5 km (ha) : {', '.join(fha[:6])}")
    for o in out: print("  " + o)
