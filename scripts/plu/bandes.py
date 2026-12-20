#!/usr/bin/env python3
"""PLU : une colonne de sorties de `globe_pluie`, bande par bande, côte à côte (contre-lecture : lire les bandes, pas
seulement leur médiane). Usage : bandes.py <colonne> <max |lat|> <a.csv> [b.csv ...]"""
import csv
import sys

col, lim, fichiers = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
tables = [{(r["seed"], r["hem"], r["bande"]): r for r in csv.DictReader(open(f))} for f in fichiers]
print(f"# {col} : " + " → ".join(fichiers))
for (s, h, b) in tables[0]:
    if int(b.split("-")[0]) >= lim:
        continue
    print(f"{s}\t{h}\t{b}\t" + " → ".join(t[(s, h, b)].get(col, "?") for t in tables))
