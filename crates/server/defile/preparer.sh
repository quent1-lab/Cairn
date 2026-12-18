#!/usr/bin/env bash
# Défilé des seeds (chantier DEF, docs/domaines/interface/chantiers/DEF.md) : prépare un lot.
#
# Tire des seeds au hasard et rend pour chacune la carte du globe en quatre couches (altitude,
# température, humidité, biomes) avec l'exemple `globe_png` de cairn-worldgen, tel qu'il est au
# commit courant du worktree. Le lot garde la seed ET le commit qui a produit chaque image.
#
# Usage, depuis un worktree propre : crates/server/defile/preparer.sh [nombre de seeds] [largeur]
#   défauts : 40 seeds, 1024 pixels par couche (26 à 34 s par monde sur la VM).
# Sortie : out/defile/<date>_<commit>/ : lot.json, out/globe_<seed>_eqr.png, puis classements.jsonl
# (écrit par serveur.py). Travail lourd : ~/CHARGE_LOURDE, nice, scope plafonnée (~/vm/MACHINE.md).
# À lancer détaché : setsid nohup crates/server/defile/preparer.sh 40 > out/defile/preparer.log 2>&1 &
set -euo pipefail

N=${1:-40}
LARGEUR=${2:-1024}
RACINE=$(git rev-parse --show-toplevel)
cd "$RACINE"

# Une image ne vaut que par le commit qui l'a produite : rien de modifié hors commit dans ce qui
# entre dans le générateur.
if ! git diff --quiet HEAD -- crates/worldgen crates/core Cargo.lock Cargo.toml; then
  echo "preparer.sh : le générateur a des modifications hors commit ; refus." >&2
  exit 1
fi
COMMIT=$(git rev-parse --short=8 HEAD)
# Le dernier commit qui a touché le générateur : deux lots de commits différents mais de même
# générateur montrent les mêmes mondes.
GENERATEUR=$(git log -1 --format=%h --abbrev=8 -- crates/worldgen crates/core Cargo.lock Cargo.toml)
NOM="$(TZ=Europe/Paris date +%Y-%m-%d_%H%M)_$COMMIT"
LOT="$RACINE/out/defile/$NOM"
mkdir -p "$LOT/out"

SEEDS=$(python3 -c "import random; r = random.SystemRandom(); print(','.join(str(r.randrange(1, 2**32)) for _ in range($N)))")

# lot.json : ce que le serveur lit. La légende des biomes est relue dans la palette de l'exemple,
# au commit du lot, pour que la page ne la recopie pas.
python3 - "$LOT/lot.json" "$NOM" "$COMMIT" "$GENERATEUR" "$LARGEUR" "$SEEDS" <<'EOF'
import json, re, sys, datetime
chemin, nom, commit, generateur, largeur, seeds = sys.argv[1:]
palette = open("crates/worldgen/examples/commun/palette.rs", encoding="utf-8").read()
legende = [[b, [int(r), int(g), int(v)]] for b, r, g, v in
           re.findall(r"Biome::(\w+) => \[(\d+), (\d+), (\d+)\]", palette)]
json.dump({
    "nom": nom, "commit": commit, "generateur": generateur, "largeur": int(largeur),
    "date": datetime.datetime.now(datetime.timezone.utc).isoformat(timespec="seconds"),
    "seeds": [int(s) for s in seeds.split(",")], "legende": legende,
}, open(chemin, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
EOF
echo "lot $NOM : $N seeds, générateur $GENERATEUR"

# Travail lourd : un seul à la fois sur la machine.
while [ -e ~/CHARGE_LOURDE ]; do sleep 60; done
FIN=$(date -u -d "+$((N * 40 / 60 + 15)) min" +%H:%M)
echo "cairn-web — défilé des seeds : $N globes — jusqu'à $FIN UTC" > ~/CHARGE_LOURDE
trap 'rm -f ~/CHARGE_LOURDE' EXIT

source ~/.cargo/env
PLAFOND=(systemd-run --user --scope -q -p MemoryMax=1200M -p MemorySwapMax=1G --)
"${PLAFOND[@]}" nice -n 10 cargo build --release -p cairn-worldgen --example globe_png
cd "$LOT"
"${PLAFOND[@]}" env GLOBE_PNG_EQR_SEUL=1 nice -n 10 "$RACINE/target/release/examples/globe_png" "$SEEDS" "$LARGEUR"
echo "lot $NOM prêt"
