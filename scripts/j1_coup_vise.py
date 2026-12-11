#!/usr/bin/env python3
"""J1 v2b, pas V : le coup visé lu dans un journal de `c8a_j1` (variante v, v_exces, v_pas15, v_cv037).

Usage : scripts/j1_coup_vise.py <journal.jsonl> [...]

Par roche (silex, pierre inventée), pour le modèle et pour N-H, sommé sur les runs de forêt et de côte :
- coups par éclat au percuteur lourd (validation : 1,4 à 2 coups par éclat, Bril 2015, Nonaka 2010) ;
- énergie médiane des coups qui détachent (tranches de 1 J ; Nonaka : 4,4 J les experts, 10,1 J les
  novices) ;
- part des éclats à talon écrasé (Nonaka : 19 %, 7 %, 61 %) ;
- part des coups plafonnés à 9 m/s.
"""
import json
import sys


def mediane(hist):
    n = sum(hist)
    if n == 0:
        return None
    acc = 0
    for i, k in enumerate(hist):
        acc += k
        if acc * 2 >= n:
            return i + 0.5
    return None


def lire(chemin):
    tot = {}
    for ligne in open(chemin):
        d = json.loads(ligne)
        if d["milieu"].startswith("steppe"):
            continue
        qui = "modèle" if d["mode"] == "Modele" else "N-H"
        for roche in ("silex", "inventee"):
            t = tot.setdefault((qui, roche), {"cl": 0, "el": 0, "cg": 0, "eg": 0, "pl": 0, "ec": 0, "h": [0] * 32})
            t["cl"] += d[f"{roche}_coups_lourds"]
            t["el"] += d[f"{roche}_eclats_lourds"]
            t["cg"] += d[f"{roche}_coups_legers"]
            t["eg"] += d[f"{roche}_eclats_legers"]
            t["pl"] += d.get(f"{roche}_plafonnes", 0)
            t["ec"] += d.get(f"{roche}_ecrases", 0)
            h = [int(x) for x in d.get(f"{roche}_energies_detache", "").split(",") if x]
            for i, k in enumerate(h):
                t["h"][i] += k
    return tot


for chemin in sys.argv[1:]:
    print(f"## {chemin}")
    print("| qui | roche | coups par éclat (lourd) | énergie médiane qui détache (J) | talons écrasés | coups plafonnés |")
    print("|---|---|---|---|---|---|")
    for (qui, roche), t in sorted(lire(chemin).items()):
        eclats = t["el"] + t["eg"]
        coups = t["cl"] + t["cg"]
        cpe = f"{t['cl'] / t['el']:.2f}" if t["el"] else "—"
        med = mediane(t["h"])
        print(f"| {qui} | {roche} | {cpe} ({t['el']} éclats) | {med if med is not None else '—'} | "
              f"{t['ec'] / eclats:.0%} | {t['pl'] / coups:.0%} |" if coups and eclats else
              f"| {qui} | {roche} | {cpe} | — | — | — |")
