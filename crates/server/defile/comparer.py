#!/usr/bin/env python3
"""Défilé des seeds (chantier DEF) : compare les notes de l'utilisateur à celles d'un autre noteur.

Lit `classements.jsonl` du lot (la dernière ligne d'une seed fait foi) et un fichier JSON d'un autre
noteur (liste de {seed, note, et éventuellement realisme, repartition, jouabilite, mot}). Imprime la
table de contingence, l'accord brut, le kappa de Cohen, l'accord à « garder ou non », et la moyenne de
chaque critère de l'autre noteur selon la note de l'utilisateur.

Usage : comparer.py <dossier du lot> <notes de l'autre noteur.json>
"""
import json
import os
import sys
from collections import Counter

NOTES = ("garder", "bof", "ecarter")
CRITERES = ("realisme", "repartition", "jouabilite")

lot, autre_chemin = sys.argv[1], sys.argv[2]
util = {}
for ligne in open(os.path.join(lot, "classements.jsonl"), encoding="utf-8"):
    d = json.loads(ligne)
    util[d["seed"]] = d
autre = {d["seed"]: d for d in json.load(open(autre_chemin, encoding="utf-8"))}
seeds = [s for s in json.load(open(os.path.join(lot, "lot.json")))["seeds"] if s in util and s in autre]
n = len(seeds)
print(f"lot {os.path.basename(os.path.normpath(lot))} : {n} seeds notées des deux côtés")

table = Counter((util[s]["note"], autre[s]["note"]) for s in seeds)
print("\nutilisateur ↓ / autre →  " + "  ".join(f"{b:>8}" for b in NOTES))
for a in NOTES:
    print(f"{a:>24}  " + "  ".join(f"{table[(a, b)]:>8}" for b in NOTES))

po = sum(table[(a, a)] for a in NOTES) / n
pa = Counter(util[s]["note"] for s in seeds)
pb = Counter(autre[s]["note"] for s in seeds)
pe = sum(pa[k] * pb[k] for k in NOTES) / n / n
kappa = (po - pe) / (1 - pe) if pe < 1 else float("nan")
print(f"\naccord brut {po:.0%} ; accord attendu au hasard {pe:.0%} ; kappa de Cohen {kappa:.2f}")
g = sum((util[s]["note"] == "garder") == (autre[s]["note"] == "garder") for s in seeds) / n
print(f"accord sur « garder ou non » : {g:.0%}")

if all(c in autre[seeds[0]] for c in CRITERES):
    print("\nmoyenne des critères de l'autre noteur selon la note de l'utilisateur :")
    for a in NOTES:
        groupe = [s for s in seeds if util[s]["note"] == a]
        if groupe:
            moy = "  ".join(f"{c} {sum(autre[s][c] for s in groupe) / len(groupe):.2f}" for c in CRITERES)
            print(f"  {a:>8} ({len(groupe):>2}) : {moy}")

print("\ndésaccords (utilisateur → autre : mot de l'autre) :")
for s in seeds:
    if util[s]["note"] != autre[s]["note"]:
        print(f"  {s:>10} : {util[s]['note']} → {autre[s]['note']} : {autre[s].get('mot', '')}")
