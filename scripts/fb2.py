"""FB-2 : lecture de la série « rester au feu la nuit » (`out/fb2/`). Hiver = trimestres 0 et 3 ; adultes.
Usage : python3 scripts/fb2.py [dossier]"""
import csv, sys, glob, os
from collections import defaultdict, Counter
d = sys.argv[1] if len(sys.argv) > 1 else "out/fb2"
W = {"0", "3"}
def q_of(day): return str(((int(day) + 135) % 360) // 90)
rows = []
for path in sorted(glob.glob(os.path.join(d, "*_v*.feu.csv"))):
    base = path[:-len(".feu.csv")]
    name = os.path.basename(base)
    scene, seed, var = name.split("_", 2)
    v = defaultdict(float)
    for r in csv.DictReader(open(path)):
        if r["bras"] != "0" or r["trimestre"] not in W or r["adulte"] != "1": continue
        if not r["mesure"].endswith("_med"): v[r["mesure"]] += float(r["valeur"])
    fb = {r["trimestre"]: r for r in csv.DictReader(open(base + ".fb2.csv"))}
    ah = sum(int(fb[q]["heures_adultes"]) for q in W if q in fb) or 1
    sat = sum(int(fb[q]["heures_froid_sature"]) for q in W if q in fb)
    stay = sum(int(fb[q]["heures_au_feu_tache"]) for q in W if q in fb)
    cl = [r for r in csv.DictReader(open(base + ".clans.csv")) if q_of(r["jour"]) in W]
    mem = sum(int(r["membres"]) for r in cl) or 1
    sub = sum(float(r["h_cueille"]) + float(r["h_chasse_act"]) for r in cl) / mem
    sleep = sum(float(r["h_dort"]) for r in cl) / mem
    abri = sum(float(r["h_abri"]) for r in cl) / mem
    deaths = Counter(r["cause"] for r in csv.DictReader(open(base + ".morts.csv")))
    pop = list(csv.DictReader(open(base + ".jours.csv")))[-1]["pop"]
    n, p = v["nuits"], v["nuits_passage"]
    rows.append((scene, seed, var, 100 * p / max(n, 1), 100 * sat / ah, stay / ah * 24, v["h_eveil_feu"] / max(n, 1), 100 * v["h_sommeil_feu"] / max(v["h_sommeil"], 1), sub, sleep, abri, 100 * v.get("h_chute_hors_domaine", 0) / max(v.get("h_vecues", 1), 1), pop, dict(deaths)))
print("scène seed var | nuits<32 % | sat % | tâche feu h/j | éveil au feu h/nuit | sommeil au feu % | subsist h/j | dort h/j | abri h/j | hors dom % | pop fin | morts")
for r in sorted(rows):
    print(f"{r[0]} {r[1]} {r[2]} | {r[3]:.1f} | {r[4]:.0f} | {r[5]:.1f} | {r[6]:.1f} | {r[7]:.0f} | {r[8]:.2f} | {r[9]:.1f} | {r[10]:.1f} | {r[11]:.1f} | {r[12]} | {r[13]}")
