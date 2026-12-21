#!/usr/bin/env python3
"""NEI-b1 : choisir les stations GHCN-Daily de la référence d'épaisseur de neige.

Stations de 30° à 75° N, sous 1 000 m, qui ont SNWD, TMAX, TMIN et PRCP de 1991 (au plus tard) à 2020 (au moins).
Tirage stratifié par bande de 5° et par continent (Amérique du Nord, Europe, Asie, d'après la longitude), au plus N par
case, au hasard d'une graine fixée. Écrit la liste (identifiant, latitude, longitude, altitude) sur la sortie.

Usage : ghcn_choisir.py <ghcnd-inventory.txt> <ghcnd-stations.txt> [N=25] [graine=1]
"""
import random
import sys

inv, sta = sys.argv[1], sys.argv[2]
N = int(sys.argv[3]) if len(sys.argv) > 3 else 25
rng = random.Random(int(sys.argv[4]) if len(sys.argv) > 4 else 1)

need = {"SNWD", "TMAX", "TMIN", "PRCP"}
have = {}
for line in open(inv):
    f = line.split()
    sid, el, y0, y1 = f[0], f[3], int(f[4]), int(f[5])
    if el in need and y0 <= 1991 and y1 >= 2020:
        have.setdefault(sid, set()).add(el)

cases = {}
for line in open(sta):
    sid = line[0:11]
    if have.get(sid) != need:
        continue
    lat, lon, alt = float(line[12:20]), float(line[21:30]), float(line[31:37])
    if not (30.0 <= lat < 75.0) or alt >= 1000.0 or alt < -100.0:
        continue
    cont = "AN" if lon < -30.0 else ("EU" if lon < 60.0 else "AS")
    cases.setdefault((int(lat // 5) * 5, cont), []).append((sid, lat, lon, alt))

for key in sorted(cases):
    lst = sorted(cases[key])
    rng.shuffle(lst)
    for sid, lat, lon, alt in lst[:N]:
        print(f"{sid} {lat:.4f} {lon:.4f} {alt:.0f} {key[1]}")
    print(f"# bande {key[0]}° {key[1]} : {len(lst)} stations, {min(N, len(lst))} prises", file=sys.stderr)
