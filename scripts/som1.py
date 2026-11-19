#!/usr/bin/env python3
"""SOM-1 : lecture du banc `froid` avec l'ombre thermique de la simulation.

P1 : premier passage sous 32 °C de l'ombre non secourue (p1_*) contre `out/frdl/` (« 1.5_doux »).
P3 : Δ = rectale en fin d'heure couché − levé, heures de nuit d'adultes à rectale de départ ≥ 36,5 °C.

Usage : python3 scripts/som1.py [dossier des sorties] (défaut out/som1)
"""
import csv
import statistics as st
import sys
from pathlib import Path

D = Path(sys.argv[1] if len(sys.argv) > 1 else "out/som1")
FRDL = Path("out/frdl")
SEEDS = [42, 7, 1337, 2024]
SCENES = ["tempere", "froid"]


def med(xs):
    return st.median(xs) if xs else float("nan")


def p1():
    print("## P1 — passages sous 32 °C, ombre non secourue (plafond 1,5) contre out/frdl/ « 1.5_doux »")
    for sc in SCENES:
        for s in SEEDS:
            ombre = FRDL / f"{sc}_{s}.ombre.csv"
            simf = D / f"p1_{sc}_{s}.sim_passages.csv"
            if not ombre.exists() or not simf.exists():
                print(f"{sc} {s} : fichier manquant")
                continue
            adults = {r["id"] for r in csv.DictReader(ombre.open()) if r["enfant"] == "0" and int(r["heures"]) >= 200 * 24}
            ref = {r["id"]: r for r in csv.DictReader((FRDL / f"{sc}_{s}.passages.csv").open()) if r["ombre"] == "1.5_doux"}
            sim = {r["id"]: r for r in csv.DictReader(simf.open())}
            n = len(adults)
            ref_p = [i for i in adults if i in ref]
            sim_p = [i for i in adults if i in sim and sim[i]["jour"] != ""]
            both = [i for i in adults if i in ref and i in sim and sim[i]["jour"] != ""]
            same_day = sum(1 for i in both if ref[i]["jour"] == sim[i]["jour"])
            same_hour = sum(1 for i in both if ref[i]["jour"] == sim[i]["jour"] and ref[i]["heure"] == sim[i]["heure"])
            air_ref = med([float(ref[i]["air"]) for i in ref_p])
            air_sim = med([float(sim[i]["air"]) for i in sim_p])
            log = (D / f"p1_{sc}_{s}.log").read_text()
            clo = [l for l in log.splitlines() if "fermeture" in l]
            print(
                f"{sc} {s} : adultes {n} · passés frdl {len(ref_p)} sim {len(sim_p)} · même jour {same_day}/{len(both)}"
                f" (même heure {same_hour}) · air médian frdl {air_ref:+.1f} sim {air_sim:+.1f} · {clo[0][2:] if clo else ''}"
            )


def p3():
    print("\n## P3 — Δ = rectale fin d'heure couché − levé (heures de nuit, adultes, rectale de départ ≥ 36,5 °C)")
    for cap in ["1.5", "0.8"]:
        for sc in SCENES:
            line = []
            for s in SEEDS:
                f = D / f"p3_{cap}_{sc}_{s}.nuit_sim.csv"
                if not f.exists():
                    line.append(f"{s} manquant")
                    continue
                w, su, wk, suk, dawn, air_w, n_all, n_cold = [], [], [], [], [], [], 0, 0
                for r in csv.DictReader(f.open()):
                    n_all += 1
                    r0 = float(r["rectale0"])
                    if r0 < 36.5:
                        n_cold += 1
                        continue
                    d = float(r["couche_fin"]) - float(r["leve_fin"])
                    dk = float(r["couche_kj"]) - float(r["leve_kj"])
                    winter = r["trimestre"] in ("0", "3")
                    (w if winter else su).append(d)
                    (wk if winter else suk).append(dk)
                    if winter:
                        air_w.append(float(r["air"]))
                        if r["aube_h"] not in ("", "0"):
                            dawn.append(float(r["aube_couche_fin"]) - float(r["aube_leve_fin"]))
                line.append(
                    f"{s}: hiver Δ {med(w):.2f} (n {len(w)}, air {med(air_w):+.1f}, kJ {med(wk):.0f}, aube {med(dawn):.2f})"
                    f" · été Δ {med(su):.2f} (n {len(su)}, kJ {med(suk):.0f}) · départ < 36,5 : {100 * n_cold / max(n_all, 1):.0f} %"
                )
            print(f"plafond {cap} · {sc}\n  " + "\n  ".join(line))


if __name__ == "__main__":
    p1()
    p3()
