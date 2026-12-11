#!/usr/bin/env python3
"""J1 v2a : lit le journal du banc d'un bras (banc_j1) et rend, par point, les grandeurs des prédictions.

Usage : scripts/j1_bras.py <journal.jsonl> [premiere_ligne]

Le journal du banc s'allonge d'un bras à l'autre ; `premiere_ligne` (comptée à partir de 1) dit où commence
le bras lu. Le champ « commit » ne dit pas le bras quand plusieurs binaires figés tournent depuis le même
dépôt (il lit le HEAD du dépôt) : c'est la position qui le dit.

Grandeurs, modèle seul, steppe exclue (vide par décision) :
- graines où l'éclat est trouvé (au moins une découverte) ;
- rang médian du premier essai réussi ;
- heures d'essai par humain et par jour (moyenne) ;
- éclats gardés par humain et par an (25 humains), moyenne et étendue ;
- runs avec au moins un essai sur un ouvrage, et avec un objet gardé après chauffer puis tailler.
"""
import json
import statistics
import sys

HUMAINS = 25


def main():
    chemin = sys.argv[1]
    debut = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    lignes = [json.loads(l) for i, l in enumerate(open(chemin), start=1) if i >= debut and l.strip()]
    points = {}
    for l in lignes:
        points.setdefault(l["point"], []).append(l)
    for point, ls in points.items():
        n0 = [l for l in ls if l["mode"] == "Neutre"]
        m = [l for l in ls if l["mode"] == "Modele" and not l["milieu"].startswith("steppe")]
        if not m:
            continue
        print(f"== {point} : {len(m)} runs du modèle hors steppe")
        trouve = sum(1 for l in m if l["decouvertes"] > 0)
        premiers = [l["premier_essai"] for l in m if l["premier_essai"] >= 0]
        print(f"  éclat trouvé {trouve}/{len(m)} ; premier essai réussi, médiane {statistics.median(premiers) if premiers else '—'}")
        print(f"  heures d'essai par humain et par jour {statistics.mean(l['heures_essai_par_jour'] for l in m):.3f}")
        if "eclats_gardes" in m[0]:
            # La durée de la run en années : 9125 jours au banc de la v1 (l'aire n'en dépend pas).
            ans = 9125 / 365
            par = [l["eclats_gardes"] / HUMAINS / ans for l in m]
            print(f"  éclats gardés par humain et par an {statistics.mean(par):.2f} (de {min(par):.2f} à {max(par):.2f})")
        if "departs" in m[0]:
            print(f"  départs par an {statistics.mean(l['departs'] for l in m) / (9125 / 365):.2f}")
        if "chaines" in m[0]:
            avec = sum(1 for l in m if l["chaines"] > 0)
            ct = sum(1 for l in m if l["chauffe_puis_taille"] > 0)
            print(f"  runs avec un essai sur un ouvrage {avec}/{len(m)} ; avec un gardé après chauffer puis tailler {ct}/{len(m)}"
                  f" ; essais sur un ouvrage, médiane {statistics.median(l['chaines'] for l in m)}")
        if n0:
            print(f"  N-0 : {sum(1 for l in n0 if l['decouvertes'] > 0)}/{len(n0)} runs avec une découverte")


if __name__ == "__main__":
    main()
