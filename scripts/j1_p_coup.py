#!/usr/bin/env python3
"""J1 v2b, pas C : la chance qu'un coup détache un éclat, par percuteur, roche et bout du talon, calculée
d'avance (sans banc), et la chance qu'une séance de N coups en obtienne un.

Mêmes lois que `crates/matiere` (constantes recopiées, à tenir à jour avec elles) :
- L3 (`lois/l3_coup.rs`) : E = ½ m v², v tirée uniformément dans [V_MIN ; v_max] ;
- L1 (`lois/l1_eclat.rs`, `energie_requise_j`) : E requise = 1,54 J × (pd / 6,6 mm)^k × (K_Ic / K_ref)² ;
- un coup détache si E ≥ E requise (`gestes.rs`, `frapper`) ;
- talon : pd uniforme dans le bout (`gestes.rs`, TALON_FAVORABLE et TALON_DEFAVORABLE) ;
- percuteurs : les trois galets de chaque roche, 0,028, 0,363 et 0,698 kg (`catalogue.rs`,
  MASSE_PERCUTEUR_KG ; `bac/src/milieux.rs`) ;
- roches : silex K_Ic 1,77 ; pierre inventée de C8a 1,0 (`catalogue.rs`).

Usage : scripts/j1_p_coup.py [v_max | v_min:v_max ...]   (défaut : 9.0 5.2 ; v_min par défaut 4,28)
Rend, pour k = 2, 2,5 et 3 : p par coup (moyenne sur le talon), et la part des séances qui réussissent
en N = 360 et 1 800 coups (durée d'un coup 10 et 2 s, sur une heure).
"""
import math
import sys

V_MIN = 4.28
ANCRAGE_J, ANCRAGE_MM = 1.54, 6.6
KIC_REF = 1.77 / 1.8
ROCHES = {"silex": 1.77, "inventée": 1.0}
MASSES = (0.028, 0.363, 0.698)
BOUTS = {"favorable": (3.0, 8.0), "défavorable": (10.0, 25.0)}
N_SEANCE = (360, 1800)
PAS = 2000  # points d'intégration sur l'épaisseur du talon


def requise(pd, kic, k):
    return ANCRAGE_J * (pd / ANCRAGE_MM) ** k * (kic / KIC_REF) ** 2


def p_coup(m, pd, kic, k, v_min, v_max):
    v_req = math.sqrt(2 * requise(pd, kic, k) / m)
    return min(1.0, max(0.0, (v_max - v_req) / (v_max - v_min)))


def table(v_max, v_min=V_MIN):
    print(f"\n## v dans [{v_min} ; {v_max}] m/s")
    print("| k | bout | roche | percuteur kg | p par coup | séance 360 | séance 1 800 |")
    print("|---|---|---|---|---|---|---|")
    for k in (2.0, 2.5, 3.0):
        for bout, (a, b) in BOUTS.items():
            for roche, kic in ROCHES.items():
                for m in MASSES:
                    ps = [p_coup(m, a + (b - a) * (i + 0.5) / PAS, kic, k, v_min, v_max) for i in range(PAS)]
                    moy = sum(ps) / PAS
                    s = [sum(1 - (1 - p) ** n for p in ps) / PAS for n in N_SEANCE]
                    print(f"| {k} | {bout} | {roche} | {m} | {moy:.3f} | {s[0]:.3f} | {s[1]:.3f} |")


if __name__ == "__main__":
    for x in sys.argv[1:] or ["9.0", "5.2"]:
        bas, _, haut = x.rpartition(":")
        table(float(haut), float(bas) if bas else V_MIN)
