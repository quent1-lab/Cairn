#!/usr/bin/env bash
# Inventaire des calculs de position écrits en ligne dans le code de production (J2-a0) : différences de
# coordonnées, déplacements, adressage par division euclidienne, distances.
# Usage : scripts/geo_inventaire.sh [--detail|--lignes]   (depuis n'importe où). Critère de fin de J2-a0 : total 0.
# Les normes d'un écart (`hypot_p`, `sqrt`) ne comptent pas : elles portent sur un vecteur local.
# Ignore crates/core/src/geo.rs, les commentaires et tout ce qui suit le premier `#[cfg(test)]` d'un fichier
# (les tests sont des références planes, traitées à J2-a1).
cd "$(dirname "$0")/.."
DIRS="crates/sim/src crates/worldgen/src crates/server/src"
declare -A MOTIFS=(
  [ecart]='[a-z_]\.(x|y) - [a-z_]|[a-z_]\.0 - [^,;]*[a-z_]\.0\b|[a-z_]\.1 - [^,;]*[a-z_]\.1\b'
  [deplacement]='[a-z_](\.x|\.0) \+=? [^;]*\* |\+ [a-z_.]*[a-z_]\.0 \* [a-z_]'
  [euclid]='(div|rem)_euclid'
)
prod() { for f in $(find $DIRS -name '*.rs' ! -path '*/examples/*' | sort); do
  awk -v f="$f" '/^#\[cfg\(test\)\]/{exit} {print f":"NR":"$0}' "$f"; done | grep -vE '^[^:]*:[0-9]+:\s*//'; }
# Les exceptions écrites (scripts/geo_exceptions.txt) et les faux positifs connus (calculs qui ne portent pas sur
# des positions : temps, réserves, probabilités) sont retirés.
P=$(prod | grep -vE ':[0-9]+:.*(1\.0 - |tick|day|time|year|psi|wound|reserves|members|condition|subadults|rng\.|steepness|hunger|famine|drop \*|adult_death|\.0 \+ p\.|a\.0 \+ |SimTime|dx \* w\.0|carrying\.0)')
while IFS=$'\t' read -r f m; do
  case "$f" in ''|'#'*) continue;; esac
  P=$(printf '%s\n' "$P" | grep -vF -e "$f:" | cat; printf '%s\n' "$P" | grep -F -e "$f:" | grep -vF -e "$m")
done < scripts/geo_exceptions.txt
total=0
for k in ecart deplacement euclid; do
  lignes=$(printf '%s\n' "$P" | grep -E "${MOTIFS[$k]}")
  n=$(printf '%s' "$lignes" | grep -c .)
  total=$((total + n)); echo "$k : $n"
  case "${1:-}" in
    --detail) printf '%s\n' "$lignes" | cut -d: -f1 | sort | uniq -c | sort -rn | sed 's/^/    /';;
    --lignes) printf '%s\n' "$lignes" | cut -c1-170 | sed 's/^/    /';;
  esac
done
echo "total : $total"
