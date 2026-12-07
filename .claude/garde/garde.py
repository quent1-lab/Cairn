#!/usr/bin/env python3
"""Garde-fou de cap (décision de l'utilisateur, 2026-12-07).

Lit le bloc « ## Cap » des chantiers ouverts (docs/domaines/*/chantiers/*.md) et compte, depuis le dernier point
de cap (un commit), ce qui signale un débordement. Ne dit rien quand tout va bien ; sinon, rappelle à Claude qu'il
doit s'arrêter et poser une question « point de cap » à l'utilisateur. Aucun modèle de langage n'est appelé.

Appel : `garde.py` (UserPromptSubmit : texte brut) ou `garde.py post` (PostToolUse Bash : ne parle qu'après un
`git commit`, en JSON).
"""
import datetime, glob, json, os, re, subprocess, sys

RACINE = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SEUILS = dict(decisions=3, refutations=3, bancs=2, lignes=400)


def champ(texte, nom):
    m = re.search(r"^- \*\*" + nom + r"\*\* : (.+)$", texte, re.M)
    return m.group(1).strip() if m else None


def ajouts(point, chemin):
    """Lignes ajoutées à `chemin` depuis le commit `point`, arbre de travail compris."""
    r = subprocess.run(["git", "diff", "--no-color", "-U0", point, "--", chemin], cwd=RACINE, capture_output=True, text=True)
    if r.returncode != 0:
        return None
    return [l[1:] for l in r.stdout.splitlines() if l.startswith("+") and not l.startswith("+++")]


def controle(chemin):
    texte = open(chemin, encoding="utf-8").read()
    if "\n## Cap" not in texte or (champ(texte, "Statut") or "").lower() != "ouvert":
        return None
    code = os.path.splitext(os.path.basename(chemin))[0]
    alertes = []
    ech = champ(texte, "Échéance")
    if not ech or not champ(texte, "Critère de fin"):
        alertes.append("pas d'échéance ou de critère de fin écrits")
    else:
        try:
            if datetime.date.today() > datetime.date.fromisoformat(ech[:10]):
                alertes.append(f"échéance du {ech[:10]} dépassée")
        except ValueError:
            alertes.append(f"échéance illisible ({ech})")
    try:
        prof = int(re.match(r"\d+", champ(texte, "Profondeur") or "1").group())
        permis = int(re.match(r"\d+", champ(texte, "Profondeur autorisée") or "1").group())
        if prof > permis:
            alertes.append(f"profondeur {prof} pour {permis} autorisée")
    except AttributeError:
        alertes.append("profondeur illisible")
    point = (champ(texte, "Dernier point de cap") or "").split()[0] if champ(texte, "Dernier point de cap") else None
    rel = os.path.relpath(chemin, RACINE)
    a_chantier = ajouts(point, rel) if point else None
    a_cadrage = ajouts(point, "docs/CADRAGE.md") if point else None
    if a_chantier is None or a_cadrage is None:
        alertes.append("dernier point de cap absent ou illisible")
    else:
        n = sum(1 for l in a_cadrage if re.match(r"\d+\. \*\*", l))
        if n > SEUILS["decisions"]:
            alertes.append(f"{n} décisions de cadrage depuis le dernier point (seuil {SEUILS['decisions']})")
        n = sum(len(re.findall(r"réfuté", l, re.I)) for l in a_chantier)
        if n >= SEUILS["refutations"]:
            alertes.append(f"{n} prédictions réfutées depuis le dernier point (seuil {SEUILS['refutations']})")
        n = sum(l.count("Banc lancé") for l in a_chantier)
        if n > SEUILS["bancs"]:
            alertes.append(f"{n} bancs longs lancés depuis le dernier point (seuil {SEUILS['bancs']})")
    lignes = texte.count("\n")
    if lignes > SEUILS["lignes"]:
        alertes.append(f"fichier de {lignes} lignes (seuil {SEUILS['lignes']} : archiver l'historique)")
    return (code, rel, alertes) if alertes else None


def main():
    if len(sys.argv) > 1 and sys.argv[1] == "post":
        try:
            cmd = json.load(sys.stdin).get("tool_input", {}).get("command", "")
        except (ValueError, AttributeError):
            return
        if "git commit" not in cmd:
            return
    trouves = [c for c in map(controle, sorted(glob.glob(os.path.join(RACINE, "docs/domaines/*/chantiers/*.md")))) if c]
    if not trouves:
        return
    msg = "GARDE-FOU DE CAP — " + " ; ".join(f"{code} ({rel}) : " + ", ".join(a) for code, rel, a in trouves)
    msg += (". Règle de l'utilisateur : avant toute autre action sur ce chantier, s'arrêter et lui poser une question "
            "« point de cap » (continuer avec dérogation datée, suspendre ou clore, recadrer) ; sa réponse s'écrit dans "
            "le bloc « ## Cap » (nouveau point de cap au commit, échéance, profondeur autorisée).")
    if len(sys.argv) > 1 and sys.argv[1] == "post":
        print(json.dumps({"hookSpecificOutput": {"hookEventName": "PostToolUse", "additionalContext": msg}}, ensure_ascii=False))
    else:
        print(msg)


if __name__ == "__main__":
    main()
