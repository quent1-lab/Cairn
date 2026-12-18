#!/usr/bin/env python3
"""Défilé des seeds (chantier DEF, docs/domaines/interface/chantiers/DEF.md) : le serveur.

Sert la page (index.html, relue à chaque requête), les images des lots préparés par preparer.sh,
et garde chaque note dans le lot (classements.jsonl, une ligne par note ; la dernière ligne d'une
seed fait foi, ce qui permet de revenir sur une note). Chaque ligne porte la seed, le commit du
lot et le dernier commit du générateur.

Bibliothèque standard seule. Privé : n'écoute que l'adresse donnée (Tailscale par défaut) et ne
répond qu'à la machine et aux adresses Tailscale.

Usage : serveur.py [port] [dossier des lots] [adresse d'écoute]
  défauts : 8091, out/defile du worktree, 100.81.241.91
"""
import datetime
import ipaddress
import json
import os
import re
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import unquote, urlparse

ICI = os.path.dirname(os.path.abspath(__file__))
PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 8091
LOTS = os.path.abspath(sys.argv[2] if len(sys.argv) > 2 else os.path.join(ICI, "..", "..", "..", "out", "defile"))
ADRESSE = sys.argv[3] if len(sys.argv) > 3 else "100.81.241.91"

NOTES = ("garder", "bof", "ecarter")
NOM_LOT = re.compile(r"^[\w.-]+$")
PRIVES = [ipaddress.ip_network("127.0.0.0/8"), ipaddress.ip_network("100.64.0.0/10"), ipaddress.ip_network("::1/128")]


def prive(ip):
    try:
        a = ipaddress.ip_address(ip)
    except ValueError:
        return False
    return any(a in r for r in PRIVES if r.version == a.version)


def image(lot, seed):
    return os.path.join(LOTS, lot, "out", f"globe_{seed}_eqr.png")


def notes(lot):
    """Les notes d'un lot, la dernière ligne de chaque seed faisant foi."""
    res = {}
    chemin = os.path.join(LOTS, lot, "classements.jsonl")
    if os.path.exists(chemin):
        for ligne in open(chemin, encoding="utf-8"):
            try:
                n = json.loads(ligne)
                res[str(n["seed"])] = {"note": n["note"], "mot": n.get("mot", ""), "date": n["date"]}
            except (ValueError, KeyError):
                continue  # une ligne abîmée ne cache pas les autres
    return res


def lots():
    res = []
    if not os.path.isdir(LOTS):
        return res
    for nom in sorted(os.listdir(LOTS), reverse=True):
        chemin = os.path.join(LOTS, nom, "lot.json")
        if not NOM_LOT.match(nom) or not os.path.exists(chemin):
            continue
        lot = json.load(open(chemin, encoding="utf-8"))
        # Les images arrivent une à une pendant la préparation : seules les prêtes sont montrées.
        lot["prets"] = [s for s in lot["seeds"] if os.path.exists(image(nom, s))]
        lot["notes"] = notes(nom)
        res.append(lot)
    return res


class Requete(BaseHTTPRequestHandler):
    def envoyer(self, code, corps, type_, cache="no-store"):
        self.send_response(code)
        self.send_header("Content-Type", type_)
        self.send_header("Content-Length", str(len(corps)))
        self.send_header("Cache-Control", cache)
        self.end_headers()
        self.wfile.write(corps)

    def json(self, obj, code=200):
        self.envoyer(code, json.dumps(obj, ensure_ascii=False).encode(), "application/json; charset=utf-8")

    def refuser(self):
        self.envoyer(404, b"", "text/plain")

    def do_GET(self):
        if not prive(self.client_address[0]):
            return self.refuser()
        chemin = unquote(urlparse(self.path).path)
        if chemin == "/":
            return self.envoyer(200, open(os.path.join(ICI, "index.html"), "rb").read(), "text/html; charset=utf-8")
        if chemin == "/api/lots":
            return self.json(lots())
        m = re.match(r"^/lots/([\w.-]+)/(\d+)\.png$", chemin)
        if m and os.path.exists(image(*m.groups())):
            return self.envoyer(200, open(image(*m.groups()), "rb").read(), "image/png", "max-age=86400, immutable")
        self.refuser()

    def do_POST(self):
        if not prive(self.client_address[0]) or urlparse(self.path).path != "/api/note":
            return self.refuser()
        try:
            d = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))))
            lot, seed, note = d["lot"], int(d["seed"]), d["note"]
            mot = str(d.get("mot", ""))[:500]
            if not NOM_LOT.match(lot):
                raise ValueError
            meta = json.load(open(os.path.join(LOTS, lot, "lot.json"), encoding="utf-8"))
            if note not in NOTES or seed not in meta["seeds"]:
                raise ValueError
        except (ValueError, KeyError, TypeError, OSError):
            return self.json({"erreur": "note illisible"}, 400)
        ligne = {
            "seed": seed, "note": note, "mot": mot,
            "commit": meta["commit"], "generateur": meta["generateur"], "lot": lot,
            "date": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
        }
        with open(os.path.join(LOTS, lot, "classements.jsonl"), "a", encoding="utf-8") as f:
            f.write(json.dumps(ligne, ensure_ascii=False) + "\n")
        self.json(ligne)

    def log_message(self, *args):
        pass  # pas de journal par requête


if __name__ == "__main__":
    print(f"défilé : http://{ADRESSE}:{PORT}/  (lots : {LOTS})", flush=True)
    ThreadingHTTPServer((ADRESSE, PORT), Requete).serve_forever()
