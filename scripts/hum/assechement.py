#!/usr/bin/env python3
"""HUM-1, débat point 2 : le rapport d'assèchement (drying ratio) d'une chaîne dans le rejeu de l'humidité.

Reproduit `humidity::replay` sur un profil synthétique : air saturé (1) venu de la mer, plaine de 25 pas, chaîne
triangulaire de hauteur h (montée puis descente de `demi` pas chacune), plaine. DR = 1 − m(après la chaîne) / m(avant),
au pied sous le vent ; et m 25 pas plus loin. Deux versions : avant HUM-1 (recharge des terres 1,5 % du déficit, pluie
toute perdue) et après (la terre rend ρ = 0,65 de la pluie). Pas de 4 km × |v| ; 1,0 d'élévation = 4 000 m.
Usage : assechement.py
"""
OE, BASE, ORO, THR, LAND_EVAP, RHO = 0.15, 0.01, 2.5, 0.01, 0.015, 0.65


def pas(m, a, b, version):
    up = max(b - max(a, 0.0) - THR, 0.0)
    r = min(BASE + ORO * up, 1.0)
    if version == "avant":
        m += LAND_EVAP * (1 - m)
        return m - m * r
    return m * (1 - r * (1 - RHO))


def profil(h, demi):
    e = [0.05] * 25
    e += [0.05 + h * (k + 1) / demi for k in range(demi)]
    e += [0.05 + h * (demi - k - 1) / demi for k in range(demi)]
    return e + [0.05] * 25


print("h_m\tdemi_pas\tversion\tDR_au_pied\tm_avant\tm_pied\tm_25_pas_apres")
for h_m in (500, 1000, 2000, 3000):
    for demi in (6, 12, 25):
        for version in ("avant", "apres"):
            e = profil(h_m / 4000, demi)
            m, hist = 1.0, []
            for a, b in zip(e, e[1:]):
                m = pas(m, a, b, version)
                hist.append(m)
            avant, pied, fin = hist[23], hist[24 + 2 * demi], hist[-1]
            print(f"{h_m}\t{demi}\t{version}\t{1 - pied / avant:.2f}\t{avant:.3f}\t{pied:.3f}\t{fin:.3f}")
