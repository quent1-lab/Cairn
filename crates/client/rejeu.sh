#!/usr/bin/env bash
# REJ : compare les empreintes du client en natif et en WASM (sous node).
# Travail lourd (deux compilations release) : ~/CHARGE_LOURDE et nice, voir CLAUDE.md.
# Sortie : out/rej/{natif,wasm}.txt et le diff ; code de retour 1 si le rejeu diffère
# ou si le témoin (bibliothèque standard) ne voit aucune différence.

set -euo pipefail
cd "$(dirname "$0")/../.."
OUT=out/rej
mkdir -p "$OUT/pkg"

cargo run --release -q -p cairn-client --example empreinte > "$OUT/natif.txt"

cargo build --release --target wasm32-unknown-unknown -p cairn-client --features empreinte
wasm-bindgen --target nodejs --no-typescript --out-dir "$OUT/pkg" --out-name rej \
    target/wasm32-unknown-unknown/release/cairn_client.wasm
node -e "process.stdout.write(require('./$OUT/pkg/rej.js').empreinte_rapport())" > "$OUT/wasm.txt"

# Le rejeu : tout sauf le témoin de la bibliothèque standard, qui doit différer.
if diff <(grep -v ' std_' "$OUT/natif.txt") <(grep -v ' std_' "$OUT/wasm.txt") > "$OUT/diff.txt"; then
    echo "rejeu identique ($(grep -vc ' std_' "$OUT/natif.txt") empreintes)"
else
    echo "rejeu différent :"; cat "$OUT/diff.txt"; exit 1
fi
# Le témoin : sans aucune différence, l'instrument ne distingue pas les deux machines.
n=$(diff <(grep ' std_' "$OUT/natif.txt") <(grep ' std_' "$OUT/wasm.txt") | grep -c '^<' || true)
echo "témoin : $n fonction(s) de la bibliothèque standard diffèrent entre natif et WASM"
[ "$n" -gt 0 ] || { echo "témoin muet : la mesure ne prouve rien"; exit 1; }
