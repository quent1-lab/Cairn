#!/usr/bin/env python3
"""J1 v2b, avant C1 : la séance (un essai répété dans l'heure jusqu'au premier éclat) avec la règle du
coup visé (pas V), simulée d'avance, sans banc (`J1-v2b.md` §5.3).

Mêmes lois et règles que le code (constantes recopiées, à tenir à jour avec lui) :
- L1 (`lois/l1_eclat.rs`) : E requise = 1,54 J × (pd / 6,6 mm)^k × (K_Ic / K_ref)² ;
- le coup visé (`gestes.rs`, `frapper`) : E = E_visée × lognormale de moyenne 1 (CV), plafonnée à
  ½ m (9 m/s)² ; détache si E ≥ E requise ;
- la mémoire (`bac/src/run.rs`, `energie_visee`) : après un échec, E_visée = max(base, pas × échec) ;
  base = la moyenne des réussites de l'humain (départ 10,1 J pour un débutant, 4,4 J pour un expert) ;
- talon : pd uniforme dans le bout ; percuteurs 0,028, 0,363, 0,698 kg ; silex 1,77, inventée 1,0.

Usage : scripts/j1_seance_v.py [graine]
Rend, par k, bout, roche, percuteur, base et pas : la part des séances qui réussissent en 360 et en
1 800 coups, et la médiane du nombre de coups des séances réussies.
"""
import math
import random
import sys

ANCRAGE_J, ANCRAGE_MM = 1.54, 6.6
KIC_REF = 1.77 / 1.8
ROCHES = {"silex": 1.77, "inventée": 1.0}
MASSES = (0.028, 0.363, 0.698)
BOUTS = {"favorable": (3.0, 8.0), "défavorable": (10.0, 25.0)}
V_MAX = 9.0
N_SEANCE = (360, 1800)
TIRAGES = 2000


def requise(pd, kic, k):
    return ANCRAGE_J * (pd / ANCRAGE_MM) ** k * (kic / KIC_REF) ** 2


def lognormale(cv, r):
    s2 = math.log(1 + cv * cv)
    return math.exp(r.gauss(0.0, 1.0) * math.sqrt(s2) - s2 / 2)


def seance(pd, kic, k, m, base, pas, cv, r, n_max):
    """Le nombre de coups jusqu'au premier éclat, ou None si aucun en n_max coups."""
    req = requise(pd, kic, k)
    plafond = 0.5 * m * V_MAX * V_MAX
    echec = None
    for n in range(1, n_max + 1):
        visee = base if echec is None else max(base, echec * pas)
        if min(visee * lognormale(cv, r), plafond) >= req:
            return n
        echec = visee
    return None


def main():
    r = random.Random(int(sys.argv[1]) if len(sys.argv) > 1 else 1)
    print("| k | bout | roche | percuteur kg | base J | pas | CV | séance 360 | séance 1 800 | coups (médiane) |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for k in (2.0, 2.5):
        for bout, (a, b) in BOUTS.items():
            for roche, kic in ROCHES.items():
                for m in MASSES:
                    for base in (10.1, 4.4):
                        for pas, cv in ((1.07, 0.53), (1.5, 0.53), (1.07, 0.37)):
                            ns = [seance(r.uniform(a, b), kic, k, m, base, pas, cv, r, N_SEANCE[-1]) for _ in range(TIRAGES)]
                            ok = [x for x in ns if x is not None]
                            parts = [sum(1 for x in ok if x <= n) / TIRAGES for n in N_SEANCE]
                            med = sorted(ok)[len(ok) // 2] if ok else "—"
                            print(f"| {k} | {bout} | {roche} | {m} | {base} | {pas} | {cv} | {parts[0]:.2f} | {parts[1]:.2f} | {med} |")


if __name__ == "__main__":
    main()
