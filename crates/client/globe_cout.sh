#!/usr/bin/env bash
# J2-e, e0 : coût d'un point du globe et empreinte du terrain, en natif puis en WASM (node). Un fil.
# Travail lourd (deux compilations release) : ~/CHARGE_LOURDE et nice, voir CLAUDE.md.
set -euo pipefail
cd "$(dirname "$0")/../.."
OUT=out/j2e/cout
N=${1:-200000}
mkdir -p "$OUT/pkg"
cargo build --release -q -p cairn-client --example globe_cout
cargo build --release -q --target wasm32-unknown-unknown -p cairn-client --features empreinte
wasm-bindgen --target nodejs --no-typescript --out-dir "$OUT/pkg" --out-name cout \
    target/wasm32-unknown-unknown/release/cairn_client.wasm
target/release/examples/globe_cout "$N" > "$OUT/natif.txt"
node -e "
const m = require('./$OUT/pkg/cout.js'), n = $N;
m.globe_points_wasm(42, 20000); // le compilateur du moteur, chauffé
for (const s of [42, 7, 1337, 1845444836]) {
  const t = performance.now(), h = m.globe_points_wasm(s, n);
  console.error('wasm seed ' + s + ' : ' + ((performance.now() - t) * 1000 / n).toFixed(2) + ' us par point');
  console.log(s + ' ' + h);
}" > "$OUT/wasm.txt"
diff "$OUT/natif.txt" "$OUT/wasm.txt" && echo "terrain identique en natif et en WASM"
