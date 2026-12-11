#!/usr/bin/env python3
"""J1 : les points 1 à 3 de C8a, un par un, pour le modèle et pour N-H, dans la même unité (part des runs),
en forêt et sur la côte (là où le silex est présent ; la steppe n'a que le point 4).

Usage : scripts/j1_c8a_points.py <journal.jsonl de c8a_j1> [coups légers minimum par pierre]

Mêmes règles que `crates/bac/examples/c8a_j1.rs` (`points`) :
1. plus d'éclats gardés de la pierre inventée que de silex ;
2. premier éclat gardé de la pierre inventée avant celui du silex (ou silex jamais gardé) ;
3. part des coups légers qui détachent plus haute sur la pierre inventée (indéfinie si aucun coup léger).
Le second argument restreint le point 3 aux runs qui ont au moins n coups légers sur chaque pierre.
"""
import json
import sys


def points(l):
    p1 = l["inventee_gardes"] > l["silex_gardes"]
    a, b = l.get("inventee_premier_garde"), l.get("silex_premier_garde")
    a = None if a is None or a < 0 else a
    b = None if b is None or b < 0 else b
    p2 = a is not None and (b is None or a < b)
    part = lambda e, c: e / c if c > 0 else None
    n = part(l["inventee_eclats_legers"], l["inventee_coups_legers"])
    x = part(l["silex_eclats_legers"], l["silex_coups_legers"])
    p3 = n is not None and x is not None and n > x
    return p1, p2, p3


def main():
    ls = [json.loads(l) for l in open(sys.argv[1]) if l.strip()]
    mini = int(sys.argv[2]) if len(sys.argv) > 2 else 0
    ls = [l for l in ls if not l["milieu"].startswith("steppe")]
    for famille, garder in (("modèle", lambda m: m == "Modele"), ("N-H", lambda m: m.startswith("Hasard("))):
        r = [l for l in ls if garder(l["mode"])]
        pts = [points(l) for l in r]
        tous = sum(1 for p in pts if all(p))
        print(f"{famille} : {len(r)} runs ; point 1 {sum(p[0] for p in pts)}, point 2 {sum(p[1] for p in pts)}, "
              f"point 3 {sum(p[2] for p in pts)}, les trois {tous} ({tous / len(r):.0%})")
        if mini:
            ok = [l for l in r if l["inventee_coups_legers"] >= mini and l["silex_coups_legers"] >= mini]
            p3 = sum(points(l)[2] for l in ok)
            print(f"  point 3 sur les runs avec au moins {mini} coups légers sur chaque pierre : {p3}/{len(ok)}")
        legers = sorted(min(l["inventee_coups_legers"], l["silex_coups_legers"]) for l in r)
        print(f"  coups légers, le moindre des deux par run : médiane {legers[len(legers) // 2]}, min {legers[0]}")


if __name__ == "__main__":
    main()
