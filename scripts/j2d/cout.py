#!/usr/bin/env python3
"""Lit les sorties du banc `globe_voie_b` (J2-d1) : coût par an et par poste, coût unitaire par maille et par meute.

Le jour 0 (le vieillissement du jour 0 au jour 135) va à la construction ; l'an k couvre les jours 365(k-1)+1 à 365k.
`champ` est le temps écoulé du poste du champ (rejeu et diffusion) ; `gibier` et `vides` y sont compris, sommés sur les fils
quand le rejeu en a plusieurs (J2-d2).
Usage : scripts/j2d/cout.py out/j2d/cout/*.csv
"""
import csv
import sys

POSTES = [("ms_replay_game", "gibier"), ("ms_replay_empty", "vides"), ("ms_packs", "meutes")]
print("run              an  jours   total   champ  meutes   reste | gibier   vides | mailles  ms/maille  meutes(moy)  ms/meute  climat/j")
for path in sys.argv[1:]:
    name = path.rsplit("/", 1)[-1][:-4]
    rows = [{k: float(v) for k, v in r.items() if v} for r in csv.DictReader(open(path))]
    rows = [r for r in rows if "occ_zones" in r]  # une ligne en cours d'écriture
    for year in range(1, 1 + (max(len(rows) - 2, 0)) // 365 + 1):
        y = [r for r in rows if 365 * (year - 1) < r["day"] <= 365 * year]
        if not y:
            continue
        k = 365 / len(y)  # une année entamée est ramenée à 365 jours
        s = lambda c: sum(r[c] for r in y) * k / 1e3
        tot = s("ms_day")
        p = [s(c) for c, _ in POSTES]
        champ = s("ms_field")
        occ = sum(r["occ_zones"] for r in y) / len(y)
        packs = sum(r["packs"] for r in y) / len(y)
        clim = sum(r["climate_calls"] for r in y) / len(y)
        par_meute = f"{p[2] * 1e3 / packs:9.0f}" if packs else "        -"
        print(f"{name:15} {year:3} {len(y):6} {tot:7.0f} {champ:7.0f} {p[2]:7.0f} {tot - champ - p[2]:7.0f} | {p[0]:6.0f} {p[1]:7.0f} |"
              f" {occ:7.0f} {p[0] * 1e3 / max(occ, 1):10.2f} {packs:12.0f} {par_meute} {clim:9.0f}")
