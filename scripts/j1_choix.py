#!/usr/bin/env python3
"""J1 v2b : la grandeur du choix (recadrage du 2026-12-12, `J1-v2b.md` §5), lue dans un journal de `c8a_j1`.

Usage : scripts/j1_choix.py <journal.jsonl> [...]
        scripts/j1_choix.py --apparier <témoin.jsonl> <bras.jsonl>  (effet propre d'un bras, par graine)

Pour chaque graine de forêt et de côte :
- (a) la part des essais (coups sans séance) de percuteur de pierre portés sur la pierre inventée plutôt que sur le silex ;
- (b) la part de ces coups portés au percuteur léger (< 0,3 kg) ;
le modèle (une run) contre la moyenne des N-H de la même graine. Verdict par signe : le nombre de graines
où le modèle est au-dessus (a) ou au-dessous (b) de N-H ; seuil 13/16. Graines sans coup : sans objet.
Pour le modèle seul, quand le journal les a (C2, `J1-v2b.md` §7) : la part de ses séances tirées sur une
croyance retenue, et la part de ses coups légers portés avec un éclat (médianes sur les graines).
"""
import json
import sys
from collections import defaultdict


def parts(d):
    # En essais (séances) quand le journal les a (à partir de C1) ; sinon en coups, qui valent des
    # essais sans séance.
    q = "essais" if "inventee_essais_lourds" in d else "coups"
    ci = d[f"inventee_{q}_lourds"] + d[f"inventee_{q}_legers"]
    cs = d[f"silex_{q}_lourds"] + d[f"silex_{q}_legers"]
    leg = d[f"inventee_{q}_legers"] + d[f"silex_{q}_legers"]
    tot = ci + cs
    if tot == 0:
        return None
    return ci / tot, leg / tot


def lire(chemin):
    par_graine = defaultdict(lambda: {"modele": None, "nh": []})
    for ligne in open(chemin):
        d = json.loads(ligne)
        if d["milieu"].startswith("steppe"):
            continue
        p = parts(d)
        g = par_graine[(d["milieu"], d["graine"])]
        if d["mode"] == "Modele":
            g["modele"] = p
            if "inventee_essais_crus" in d:
                ess = sum(d[f"{r}_essais_lourds"] + d[f"{r}_essais_legers"] for r in ("inventee", "silex"))
                leg = sum(d[f"{r}_coups_legers"] for r in ("inventee", "silex"))
                g["crus"] = sum(d[f"{r}_essais_crus"] for r in ("inventee", "silex")) / ess if ess else None
                g["eclat"] = sum(d[f"{r}_coups_eclat"] for r in ("inventee", "silex")) / leg if leg else None
        elif d["mode"].startswith("Hasard("):
            if p is not None:
                g["nh"].append(p)
    return par_graine


def principal():
  for chemin in sys.argv[1:]:
    a_haut = b_bas = n = 0
    ecarts_a, ecarts_b, crus, eclat = [], [], [], []
    for (milieu, graine), g in sorted(lire(chemin).items()):
        if g["modele"] is None or not g["nh"]:
            continue
        nh_a = sum(x[0] for x in g["nh"]) / len(g["nh"])
        nh_b = sum(x[1] for x in g["nh"]) / len(g["nh"])
        n += 1
        a_haut += g["modele"][0] > nh_a
        b_bas += g["modele"][1] < nh_b
        ecarts_a.append(g["modele"][0] - nh_a)
        ecarts_b.append(g["modele"][1] - nh_b)
        if g.get("crus") is not None:
            crus.append(g["crus"])
        if g.get("eclat") is not None:
            eclat.append(g["eclat"])
    ecarts_a.sort()
    ecarts_b.sort()
    med = lambda v: v[len(v) // 2] if v else float("nan")
    print(f"{chemin}\n  (a) inventée, modèle > N-H : {a_haut}/{n} graines (écart médian {med(ecarts_a):+.3f}, "
          f"de {ecarts_a[0]:+.3f} à {ecarts_a[-1]:+.3f})\n  (b) légers, modèle < N-H : {b_bas}/{n} graines "
          f"(écart médian {med(ecarts_b):+.3f}, de {ecarts_b[0]:+.3f} à {ecarts_b[-1]:+.3f})")
    if crus:
        crus.sort()
        eclat.sort()
        print(f"  modèle : séances crues {med(crus):.3f} (de {crus[0]:.3f} à {crus[-1]:.3f}) ; "
              f"coups légers à l'éclat {med(eclat):.3f} (de {eclat[0]:.3f} à {eclat[-1]:.3f})")


def apparier(temoin, bras):
    """Effet propre d'un bras : par graine, la part (a) et (b) du modèle et la moyenne des N-H, bras − témoin."""
    t, b = lire(temoin), lire(bras)
    for k, nom in ((0, "(a) inventée"), (1, "(b) légers")):
        dm, dn = [], []
        for cle in sorted(t):
            if t[cle]["modele"] is None or b.get(cle, {}).get("modele") is None or not t[cle]["nh"] or not b[cle]["nh"]:
                continue
            dm.append(b[cle]["modele"][k] - t[cle]["modele"][k])
            nh = lambda g: sum(x[k] for x in g["nh"]) / len(g["nh"])
            dn.append(nh(b[cle]) - nh(t[cle]))
        dm.sort()
        dn.sort()
        med = lambda v: v[len(v) // 2]
        print(f"  {nom} : modèle, bras − témoin > 0 sur {sum(x > 0 for x in dm)}/{len(dm)} graines "
              f"(médiane {med(dm):+.3f}, de {dm[0]:+.3f} à {dm[-1]:+.3f}) ; N-H, médiane {med(dn):+.3f} "
              f"(de {dn[0]:+.3f} à {dn[-1]:+.3f})")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--apparier"]:
        print(f"{sys.argv[3]} contre {sys.argv[2]}")
        apparier(sys.argv[2], sys.argv[3])
    else:
        principal()
