#!/usr/bin/env python3
"""Lit les sorties du banc `reveil_maille` (J2-d1) : coût du réveil par maille et du jour d'une maille éveillée.

Usage : scripts/j2d/reveil.py out/j2d/reveil/plan_42.csv out/j2d/reveil/globe_54.csv
"""
import csv
import statistics as st
import sys

for path in sys.argv[1:]:
    rows = list(csv.DictReader(open(path)))
    print(path, "colonnes :", ", ".join(rows[0]))
    day = "jour" if "jour" in rows[0] else "day"
    for d in sorted({r[day] for r in rows}, key=float):
        rs = [r for r in rows if r[day] == d]
        out = []
        for c in rows[0]:
            try:
                v = [float(r[c]) for r in rs]
            except ValueError:
                continue
            out.append(f"{c}={st.median(v):.4g} [{min(v):.4g}-{max(v):.4g}]")
        print(f"  jour {d} ({len(rs)} sites) :", " ; ".join(out))
