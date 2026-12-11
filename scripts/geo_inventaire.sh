#!/usr/bin/env bash
# Inventaire des calculs de position écrits en ligne (J2-a0) : différences de coordonnées,
# adressage par division euclidienne, lecture de y comme latitude ou nord.
# Usage : scripts/geo_inventaire.sh [--detail]   (depuis la racine du dépôt)
# Compte hors de crates/core/src/geo.rs ; les lignes de commentaire sont ignorées.
cd "$(dirname "$0")/.."
DIRS="crates/sim/src crates/worldgen/src crates/server/src"
declare -A MOTIFS=(
  [diff_xy]='\.(x|y) - [a-z_]'
  [diff_tuple]='\.0 - [^,;]*\.0\b|\.1 - [^,;]*\.1\b'
  [euclid]='(div|rem)_euclid'
)
total=0
for k in diff_xy diff_tuple euclid; do
  lignes=$(grep -rnE "${MOTIFS[$k]}" $DIRS --include=*.rs | grep -vE ':[0-9]+:\s*//' | grep -v 'crates/core/src/geo.rs')
  n=$(printf '%s' "$lignes" | grep -c . )
  total=$((total + n))
  echo "$k : $n"
  if [ "${1:-}" = "--detail" ]; then printf '%s\n' "$lignes" | cut -d: -f1 | sort | uniq -c | sort -rn | sed 's/^/    /'; fi
done
echo "total : $total"
