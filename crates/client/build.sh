#!/usr/bin/env bash
# Construit le bundle web du client dans crates/client/dist/.
#
# Prérequis (une fois) :
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version 0.2.126   # doit matcher le crate wasm-bindgen
#
# Puis, à chaque build :   crates/client/build.sh
# Pour servir :            cargo run --release -p cairn-server (le monde vivant)
#                          ou l'exemple serve (fichiers seuls)

set -euo pipefail
cd "$(dirname "$0")/../.."

OUT=crates/client/dist
WASM=target/wasm32-unknown-unknown/release/cairn_client.wasm

cargo build --release --target wasm32-unknown-unknown -p cairn-client

# Le site : l'accueil et la documentation à la racine (site/), la vue du monde
# (le client WASM) sous monde/.
rm -rf "$OUT"
mkdir -p "$OUT/monde"
cp -r crates/client/site/. "$OUT/"
wasm-bindgen --target web --no-typescript --out-dir "$OUT/monde" --out-name cairn "$WASM"
cp crates/client/index.html "$OUT/monde/index.html"
# Le globe préparé (J2-e : exemple globe_tuiles), s'il existe ; sinon la page /globe/ dit qu'il manque.
if [ -d out/globe/monde ]; then cp -r out/globe/monde "$OUT/globe/monde"; fi

echo "OK → $OUT"
echo "Servez-le :  cargo run --release -p cairn-client --example serve   puis http://localhost:8080"
