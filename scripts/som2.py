#!/usr/bin/env python3
"""SOM-2 : lecture du banc `froid` sans ombre, variantes main, som0, som2.

Par variante et scène (4 seeds) : part des adultes endormis par heure l'hiver (trimestres 0 et 3),
durée médiane des sommeils et causes des réveils, morts par cause, population finale, idées (découvertes),
heures de cueillette par heure d'horloge ; pour som2, somnolence à l'endormissement.

Usage : python3 scripts/som2.py [dossier] (défaut out/som2)
"""
import collections
import csv
import sys
from pathlib import Path

D = Path(sys.argv[1] if len(sys.argv) > 1 else "out/som2")
SEEDS = [42, 7, 1337, 2024]
WINTER = {"0", "3"}


def med_weighted(pairs):
    tot = sum(n for _, n in pairs)
    if tot == 0:
        return float("nan")
    acc = 0
    for v, n in sorted(pairs):
        acc += n
        if acc >= tot / 2:
            return v
    return float("nan")


for sc in ["tempere", "froid"]:
    print(f"\n## {sc}")
    for v in (sys.argv[2].split(",") if len(sys.argv) > 2 else ["main", "som0", "som2"]):
        sleep_h = collections.Counter()
        all_h = collections.Counter()
        eat_h = collections.Counter()
        durations = []
        causes = collections.Counter()
        deaths = collections.Counter()
        pops, ideas, onset = [], [], collections.Counter()
        for s in SEEDS:
            p = D / f"{v}_{sc}_{s}"
            if not Path(f"{p}.horaire.csv").exists():
                continue
            for r in csv.DictReader(open(f"{p}.horaire.csv")):
                if r["trimestre"] in WINTER:
                    h, n = int(r["heure"]), int(r["heures"])
                    all_h[h] += n
                    if r["activite"] == "Sleeping":
                        sleep_h[h] += n
                    if r["activite"] == "Eating":
                        eat_h[h] += n
            for r in csv.DictReader(open(f"{p}.reveils.csv")):
                if r["trimestre"] in WINTER:
                    durations.append((int(r["duree_sommeil"]), int(r["n"])))
                    causes[r["cause"]] += int(r["n"])
            for r in csv.DictReader(open(f"{p}.morts.csv")):
                deaths[r["cause"]] += 1
            jours = list(csv.DictReader(open(f"{p}.jours.csv")))
            pops.append(int(jours[-1]["pop"]) if jours else 0)
            ideas.append(sum(1 for r in csv.DictReader(open(f"{p}.techs.csv")) if r["evenement"] == "decouverte"))
            ep = Path(f"{p}.endormissement.csv")
            if ep.exists():
                for r in csv.DictReader(ep.open()):
                    onset[int(r["somnolence_dixiemes"])] += int(r["n"])
        frac = " ".join(f"{h}:{100 * sleep_h[h] / all_h[h]:.0f}" for h in range(24) if all_h[h])
        eat = " ".join(f"{h}:{100 * eat_h[h] / all_h[h]:.0f}" for h in range(24) if all_h[h])
        tot_c = sum(causes.values()) or 1
        print(f"### {v} · pop {pops} · idées {ideas} · morts {dict(deaths)}")
        print(f"  dort l'hiver (%/h) : {frac}")
        print(f"  cueille l'hiver (%/h) : {eat}")
        print(f"  sommeil médian {med_weighted(durations)} h · réveils : " + ", ".join(f"{c} {100 * n / tot_c:.0f} %" for c, n in causes.most_common()))
        if onset:
            tot_o = sum(onset.values())
            low = sum(n for b, n in onset.items() if b < 3)
            print(f"  endormissements à s < 0,3 : {100 * low / tot_o:.0f} % (n {tot_o}) · répartition {dict(sorted(onset.items()))}")
