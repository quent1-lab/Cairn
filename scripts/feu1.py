"""FRD-feu-1 : lecture des bras d'ombre (`out/feu1/<scène>_<seed>.feu.csv`).
Hiver = trimestres 0 et 3 ; adultes. Usage : python3 scripts/feu1.py [dossier]"""
import csv, sys, glob, os
from collections import defaultdict

d = sys.argv[1] if len(sys.argv) > 1 else "out/feu1"
WINTER = {"0", "3"}
for path in sorted(glob.glob(os.path.join(d, "*.feu.csv"))):
    run = os.path.basename(path).replace(".feu.csv", "")
    v = defaultdict(float)
    meds = defaultdict(list)
    arms = {}
    for r in csv.DictReader(open(path)):
        a = int(r["bras"]); arms[a] = f'{float(r["w"]):g}:{r["portee"]}'
        if r["trimestre"] not in WINTER or r["adulte"] not in ("1", ""):
            continue
        m, x = r["mesure"], float(r["valeur"])
        if m.endswith("_med"):
            meds[(a, m)].append(x)  # une médiane par trimestre : on garde les deux
        else:
            v[(a, m)] += x
    print(f"## {run}")
    print("bras | réveil au feu : rectale · peau · jambes | loin du feu : rectale · peau | nuits sous 32 °C | morts | réveil nuits avec / sans passage | sommeil au feu | éveil au feu (h)")
    for a in sorted(arms):
        mm = lambda k: "/".join(f"{x:.2f}" for x in meds[(a, k)]) or "-"
        n, p = v[(a, "nuits")], v[(a, "nuits_passage")]
        hs, hf = v[(a, "h_sommeil")], v[(a, "h_sommeil_feu")]
        print(f"{arms[a]:>8} | {mm('rectale_reveil_feu_med')} · {mm('peau_reveil_feu_med')} · {mm('jambes_reveil_feu_med')} | "
              f"{mm('rectale_reveil_loin_med')} · {mm('peau_reveil_loin_med')} | {100*p/max(n,1):.1f} % ({int(p)}/{int(n)}) | {int(v[(a,'morts')])} | "
              f"{mm('rectale_reveil_nuits_avec_passage_med')} / {mm('rectale_reveil_nuits_sans_passage_med')} | {100*hf/max(hs,1):.0f} % | {int(v[(a,'h_eveil_feu')])}")
    dist = {m.replace("sommeil_dist_", ""): x for (a, m), x in v.items() if a == 0 and m.startswith("sommeil_dist_")}
    tot = sum(dist.values()) or 1
    print("sommeil (témoin) par distance au foyer : " + ", ".join(f"{k} {100*x/tot:.0f} %" for k, x in sorted(dist.items())))
    acts = defaultdict(float)
    for (a, m), x in v.items():
        if m.startswith("passage_") and not m.startswith(("passage_heure", "passage_depuis")):
            acts[(a, m.split("_")[1])] += x
    hrs = defaultdict(float)
    for (a, m), x in v.items():
        if m.startswith("passage_depuis_crepuscule_"):
            hrs[(a, int(m.rsplit("_", 1)[1]))] += x
    for a in sorted(arms):
        tot = sum(x for (b, _), x in hrs.items() if b == a) or 1
        cum, q = 0, []
        for h in range(31):
            cum += hrs.get((a, h), 0)
            if not q and cum >= tot / 2: q.append(h)
        print(f"{arms[a]} : passage médian {q[0] if q else '-'} h après le crépuscule")
    sw = defaultdict(float)
    for (a, m), x in v.items():
        if m.startswith("passage_depuis_") and not m.startswith("passage_depuis_crepuscule_"):
            k = m[len("passage_depuis_"):].rsplit("_", 1)[0]
            sw[(a, k)] += x
    for a in sorted(arms):
        tot = sum(x for (b, _), x in sw.items() if b == a) or 1
        print(f"{arms[a]} : passages selon le réveil : " + ", ".join(f"{k} {100*x/tot:.0f} %" for (b, k), x in sorted(sw.items()) if b == a))
    ex = defaultdict(float)
    for (a, m), x in v.items():
        if m.startswith(("passage_air_", "passage_chute_")) or m in ("h_chute_hors_domaine", "h_vecues"):
            ex[(a, m)] += x
    for a in sorted(arms):
        hv = ex.get((a, "h_vecues"), 0) or 1
        airs = ", ".join(f"{m[len('passage_'):]} {int(x)}" for (b, m), x in sorted(ex.items()) if b == a and m.startswith("passage_air_"))
        drops = ", ".join(f"{m[len('passage_chute_'):]} {int(x)}" for (b, m), x in sorted(ex.items()) if b == a and m.startswith("passage_chute_"))
        print(f"{arms[a]} : heures hors domaine {100*ex.get((a,'h_chute_hors_domaine'),0)/hv:.1f} % · passages par air : {airs} · par chute horaire : {drops}")
    print("passages par activité : " + "; ".join(f"{arms[a]} {act} {int(x)}" for (a, act), x in sorted(acts.items())))
    print()
