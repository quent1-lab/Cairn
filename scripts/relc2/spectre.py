"""REL-c2 — le spectre du relief fin du globe réajusté avec les plateaux et le massif.

Entrées :
- la sortie de `globe_taches spectre` (4 seeds) : par lag, G_B (continentalité ramenée et plateau), G_BQ, G_Q (le
  massif par unité de niveau de base) et G_k (octave k du relief fin, à amplitude unité, avec son poids) ; par seed,
  V_k (variance de l'octave k sur les terres), sd(r_S) et z = q / sd(r_S) ;
- `out/rel/rugosite_terre.txt` (`scripts/rel/rugosite_terre.py`) : γ(L) de la Terre mis en commun.

Modèle additif : γ²(L) = G_B + 2 q G_BQ + q² G_Q + Σ a_k² G_k, avec q = z × √(Σ a_k² V_k) (le niveau de base suit
l'écart type du relief fin ; z mesuré). Ajustement de a_k (k ≥ 2, θ_k = ln a_k, borné à a_k ≥ 10⁻⁴) minimisant
Σ_L (ln γ²_modèle − ln γ²_Terre)² sur 278 m à 31 km, plus le lissage λ Σ (θ_{k−1} − 2 θ_k + θ_{k+1})² de REL-a2
(`scripts/rel/spectre.py`). Le lag de 93 m (canopée de Copernicus) sert de contrôle.

Usage : ~/outils/pdfenv/bin/python scripts/relc2/spectre.py <spectre.csv> [rugosite_terre.txt] [lambda] [egal] [sans=<seed>]
`egal` : chaque seed pèse autant (sinon : au nombre de paires) ; `sans=42` : la seed 42 retirée (contre-lecture).
"""
import sys

import numpy as np

csv_path = sys.argv[1]
terre_path = sys.argv[2] if len(sys.argv) > 2 else "out/rel/rugosite_terre.txt"
lam = float(sys.argv[3]) if len(sys.argv) > 3 else 0.3
egal = "egal" in sys.argv[4:]
sans = {float(a[5:]) for a in sys.argv[4:] if a.startswith("sans=")}

lignes = [l.strip() for l in open(csv_path)]
entete = next(l for l in lignes if l.startswith("seed,lag_m"))
cols = entete.split(",")
ks = [int(c[2:]) for c in cols if c.startswith("G_") and c[2:].isdigit()]
amps_service = None
for l in lignes:
    if l.startswith("# spectre"):
        amps_service = [float(x.strip(" '\"")) for x in l.split("[")[1].rstrip("]").split(",")]
q_service = float(lignes[0].split("q = ")[1].split(",")[0])

lags, rows = [], []
fin_entete = next(i for i, l in enumerate(lignes) if l.startswith("seed,points_terre"))
for l in lignes[: fin_entete]:
    if l and l[0].isdigit():
        rows.append([float(x) for x in l.split(",")])
lags = sorted({r[1] for r in rows})
nl = len(lags)
W = np.zeros(nl)
GB, GBQ, GQ, Gm = np.zeros(nl), np.zeros(nl), np.zeros(nl), np.zeros(nl)
G = np.zeros((nl, len(ks)))
rows = [r for r in rows if r[0] not in sans]
paires = {}
for r in rows:
    paires[(r[0], r[1])] = r[2]
for r in rows:
    i = lags.index(r[1])
    n = 1.0 if egal else r[2]
    W[i] += n
    Gm[i] += n * r[3]
    GB[i] += n * r[5]
    GBQ[i] += n * r[6]
    GQ[i] += n * r[7]
    G[i] += n * np.array(r[8 : 8 + len(ks)])
for a in (GB, GBQ, GQ, Gm):
    a /= W
G /= W[:, None]

fins = [[float(x) for x in l.split(",")] for l in lignes[fin_entete + 1:] if l and l[0].isdigit()]
fins = [f for f in fins if f[0] not in sans]
npts = np.array([f[1] for f in fins])
z = float(np.average([f[5] for f in fins], weights=npts))
sd_mes = float(np.average([f[3] for f in fins], weights=npts))
V = np.average(np.array([f[6:] for f in fins]), axis=0, weights=npts)

terre = {}
for l in open(terre_path):
    p = l.strip().split(",")
    if len(p) == 4 and p[0].isdigit():
        terre[float(p[0])] = float(p[2])
gE = np.array([terre[min(terre, key=lambda t: abs(t - L))] for L in lags])
fit = np.array([L > 150 for L in lags])

a_srv = np.array(amps_service[ks[0]:])
sd_srv = np.sqrt(a_srv ** 2 @ V)
print(f"# {csv_path} ; lambda {lam}")
print(f"# z mesuré {z:.3f} ; sd(r_S) mesuré {sd_mes:.5f}, par les V_k {sd_srv:.5f} ; q en service {q_service}, "
      f"z × sd(V_k) {z * sd_srv:.4f}")


def modele(a):
    q = z * np.sqrt(a ** 2 @ V)
    return GB + 2 * q * GBQ + q * q * GQ + G @ a ** 2, q


def loss(th):
    m, _ = modele(np.exp(th))
    r = np.log(m[fit]) - np.log(gE[fit] ** 2)
    d2 = th[:-2] - 2 * th[1:-1] + th[2:]
    return float((r ** 2).sum() + lam * (d2 ** 2).sum())


lo = np.log(1e-4)
theta = np.log(a_srv)
f = loss(theta)
step = 0.05
for it in range(40000):
    g = np.zeros_like(theta)
    for k in range(len(theta)):
        t = theta.copy()
        t[k] += 1e-6
        g[k] = (loss(t) - f) / 1e-6
    t2 = np.maximum(theta - step * g, lo)
    f2 = loss(t2)
    if f2 < f:
        theta, f = t2, f2
        step *= 1.2
    else:
        step *= 0.5
    if step < 1e-12:
        break
a = np.exp(theta)
m, q = modele(a)
m_srv, _ = modele(a_srv)
base = GB + 2 * q * GBQ + q * q * GQ
base_srv = GB + 2 * q_service * GBQ + q_service ** 2 * GQ
print(f"# perte {f:.5f}, {it} itérations ; q réajusté {q:.4f} (en service {q_service})")
print("octave,longueur_d_onde_km,amplitude,amplitude_en_service")
for i, k in enumerate(ks):
    print(f"{k},{150 / 2 ** k:.3f},{a[i]:.5f},{a_srv[i]:.5f}")
print("lag_m,gamma_Terre,gamma_mesure_service,gamma_modele_service,base_service,gamma_reajuste,base_reajustee,ajuste")
for i, L in enumerate(lags):
    print(f"{L:.0f},{gE[i]:.1f},{np.sqrt(Gm[i]):.1f},{np.sqrt(m_srv[i]):.1f},{np.sqrt(base_srv[i]):.1f},"
          f"{np.sqrt(m[i]):.1f},{np.sqrt(base[i]):.1f},{'oui' if fit[i] else 'contrôle'}")
print("# rust : [" + ", ".join(f"{x:.5}" for x in list(amps_service[: ks[0]]) + list(a)) + "]")
print(f"# base_level : {q:.4f}")
