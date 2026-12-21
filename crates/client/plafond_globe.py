#!/usr/bin/env python3
"""J2-e : les hautes terres d'un globe préparé, et ce qui reste à 4 000 m pile (l'ancien plafond du générateur).
Usage : plafond_globe.py <dossier du monde> (numpy). Lit les tuiles de niveau 3, aire vraie de chaque point."""
import glob, json, sys
import numpy as np
d = sys.argv[1]; M = json.load(open(d + "/monde.json")); C = M["cote"]; N = C + 3; n = C << 3
t = np.tan(((np.arange(n) + 0.0) / n - 0.5) * np.pi / 2); X, Y = np.meshgrid(t, t)
aire = (1 + X**2) * (1 + Y**2) / (1 + X**2 + Y**2) ** 1.5
S = 4 * np.pi * M["rayon_km"] ** 2 / (6 * aire.sum()); H, A, F = [], [], []
for f in range(6):
    h = np.empty((n, n))
    for i in range(8):
        for j in range(8):
            b = open(f"{d}/3_{f}_{i}_{j}.bin", "rb").read(); mi, pas = np.frombuffer(b, "<f4", 2)
            h[j*C:(j+1)*C, i*C:(i+1)*C] = (mi + pas * np.frombuffer(b, "<u2", N*N, 8).reshape(N, N))[1:C+1, 1:C+1]
    H.append(h); A.append(aire * S)
    c, eu, ev = (np.array(v) for v in M["faces"][f]); z = c[2] + X*eu[2] + Y*ev[2]; F.append(np.degrees(np.arcsin(z / np.sqrt(1 + X**2 + Y**2))))
H, A, F = np.array(H), np.array(A), np.array(F); terre = H > 0; T = A[terre].sum()
print(f"graine {M['seed']} : terres {T:.0f} km²")
for a in (1000, 2000, 3000, 3900, 3999): print(f"  au-dessus de {a} m : {A[H > a].sum():.0f} km², {100*A[H > a].sum()/T:.2f} % des terres")
print(f"  plus haut point : {H.max():.0f} m ; à 4 000 m pile (± 0,5 m) : {A[abs(H - 4000) < .5].sum():.1f} km²")
p = (H > 3999); print("  au-dessus de 3999 m, par bande de latitude :", {f"{b}..{b+30}": f"{A[p & (F >= b) & (F < b+30)].sum():.0f} km²" for b in range(-90, 90, 30)})
