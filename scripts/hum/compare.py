"""HUM-0 — compare deux sorties de `humidite points` (avant, après) point à point : par monde et par seed, nombre de
points de terre communs, écart moyen et maximal de l'humidité, part des points qui changent de biome, transitions.
`python3 compare.py avant.txt apres.txt`
"""
import sys
from collections import Counter, defaultdict


def lire(chemin):
    d = {}
    for l in open(chemin, encoding="utf-8"):
        c = l.rstrip("\n").split("\t")
        if len(c) == 5:
            d[(c[0], c[1], c[2])] = (float(c[3]), c[4])
    return d


a, b = lire(sys.argv[1]), lire(sys.argv[2])
par = defaultdict(list)
trans = defaultdict(Counter)
for k in a.keys() & b.keys():
    (ha, ba), (hb, bb) = a[k], b[k]
    par[(k[0], k[1])].append((hb - ha, ba != bb))
    if ba != bb:
        trans[k[0]][f"{ba} -> {bb}"] += 1
print("monde\tseed\tpoints\tdh_moy\t|dh|_moy\t|dh|_p99\t|dh|_max\tpart_biome_change")
for (m, s), v in sorted(par.items()):
    n = len(v)
    p99 = sorted(abs(x) for x, _ in v)[int(0.99 * (n - 1))]
    print(f"{m}\t{s}\t{n}\t{sum(x for x, _ in v) / n:+.4f}\t{sum(abs(x) for x, _ in v) / n:.4f}\t{p99:.4f}\t"
          f"{max(abs(x) for x, _ in v):.4f}\t{sum(c for _, c in v) / n:.3f}")
for m, c in trans.items():
    print(f"# {m} : " + ", ".join(f"{t} {n}" for t, n in c.most_common(8)))
print(f"# points seulement avant : {len(a.keys() - b.keys())}, seulement après : {len(b.keys() - a.keys())}")
