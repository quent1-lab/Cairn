"""J2-b2 — le rayonnement direct reçu par un versant tourné vers le pôle ou vers l'équateur, relatif au plat.

Physique seule : rayonnement au sommet de l'atmosphère sur un plan incliné (pente β, azimut pôle ou équateur), intégré
sur le jour (pas de 1 min) et sur l'année (365 jours), déclinaison de Cooper (1969), excentricité ignorée (elle ne
change pas un rapport entre versants d'un même lieu). Ombres portées et diffus ignorés : borne haute de l'effet sur le
rayonnement total (le diffus, 30-50 % du global sous ciel moyen, ne dépend presque pas de l'exposition).
Usage : python3 scripts/j2b2/rayonnement.py
"""
import math


def recu(lat, beta, vers_pole, jours):
    phi, b = math.radians(lat), math.radians(beta)
    # Normale du versant dans le repère (est, nord, zénith) ; hémisphère nord : pôle = nord.
    s = 1.0 if vers_pole else -1.0
    n = (0.0, s * math.sin(b), math.cos(b))
    total = 0.0
    for d in jours:
        dec = math.radians(23.45) * math.sin(2 * math.pi * (284 + d) / 365)
        for m in range(0, 1440):
            h = math.radians((m / 4.0) - 180.0)  # angle horaire
            sun = (
                -math.cos(dec) * math.sin(h),
                math.cos(phi) * math.sin(dec) - math.sin(phi) * math.cos(dec) * math.cos(h),
                math.sin(phi) * math.sin(dec) + math.cos(phi) * math.cos(dec) * math.cos(h),
            )
            if sun[2] <= 0:
                continue
            c = sum(a * x for a, x in zip(n, sun))
            if c > 0:
                total += c
    return total


annee = range(1, 366)
saison = range(91, 274)  # avril à septembre (hémisphère nord)
print("lat_deg,pente_deg,periode,pole_sur_plat,equateur_sur_plat,pole_sur_equateur")
for lat in (30, 45, 55):
    for beta in (2, 5, 10, 20):
        for nom, jours in (("annee", annee), ("avr-sept", saison)):
            plat = recu(lat, 0, True, jours)
            p = recu(lat, beta, True, jours) / plat
            e = recu(lat, beta, False, jours) / plat
            print(f"{lat},{beta},{nom},{p:.3f},{e:.3f},{p / e:.3f}")
