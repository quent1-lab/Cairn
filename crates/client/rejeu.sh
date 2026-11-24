#!/usr/bin/env bash
# REJ : compare les empreintes du client en natif et en WASM (sous node).
# Travail lourd (deux compilations release) : ~/CHARGE_LOURDE et nice, voir CLAUDE.md.
# Sortie : out/rej/{natif,wasm}.txt et le diff ; code de retour 1 si différent.

set -euo pipefail
cd "$(dirname "$0")/../.."
OUT=out/rej
mkdir -p "$OUT/pkg"

cargo run --release -q -p cairn-client --example empreinte > "$OUT/natif.txt"

cargo build --release --target wasm32-unknown-unknown -p cairn-client --features empreinte
wasm-bindgen --target nodejs --no-typescript --out-dir "$OUT/pkg" --out-name rej \
    target/wasm32-unknown-unknown/release/cairn_client.wasm
node -e "process.stdout.write(require('./$OUT/pkg/rej.js').empreinte_rapport())" > "$OUT/wasm.txt"

if diff "$OUT/natif.txt" "$OUT/wasm.txt" > "$OUT/diff.txt"; then
    echo "identiques ($(wc -l < "$OUT/natif.txt") empreintes)"
else
    echo "différences :"; cat "$OUT/diff.txt"; exit 1
fi
