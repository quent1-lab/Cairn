#!/usr/bin/env python3
"""PLU : le résumé d'une sortie de `globe_pluie` (CSV), par seed : médianes des bandes de 5-25° (Nord et Sud) de r1,
SI, sec3, hiver ; la part à pluie d'hiver à 30-40° Nord (moyenne des 2 bandes) ; r1 médian de 45-55° ; et, si le
journal (.log) est à côté, les parts de désert et de forêt des terres.

Usage : resume.py <sortie.csv> [...]
"""
import csv
import os
import statistics as st
import sys

for chemin in sys.argv[1:]:
    rows = list(csv.DictReader(open(chemin)))
    print(f"# {chemin}")
    print("seed\tr1_5-25\tSI_5-25\tsec3_5-25\thiver_5-25\thiver_30-40N\tr1_45-55")
    biomes = {}
    log = os.path.splitext(chemin)[0] + ".log"
    if os.path.exists(log):
        for l in open(log):
            if l.startswith("biomes,"):
                c = l.strip().split(",")
                biomes[c[1]] = dict(zip(c[2::2], c[3::2]))
    for s in dict.fromkeys(r["seed"] for r in rows):
        lo = lambda r: int(r["bande"].split("-")[0])
        t = [r for r in rows if r["seed"] == s and lo(r) in (5, 10, 15, 20)]
        m = [r for r in rows if r["seed"] == s and lo(r) in (45, 50)]
        med30 = [r for r in rows if r["seed"] == s and r["hem"] == "N" and lo(r) in (30, 35)]
        f = lambda sel, k: st.median(float(r[k]) for r in sel)
        b = biomes.get(s, {})
        print(f"{s}\t{f(t, 'r1'):.2f}\t{f(t, 'SI'):.2f}\t{f(t, 'sec3'):.2f}\t{f(t, 'hiver'):.2f}\t"
              f"{st.mean(float(r['hiver']) for r in med30):.2f}\t{f(m, 'r1'):.2f}\t"
              + "\t".join(f"{k}={v}" for k, v in b.items()))
