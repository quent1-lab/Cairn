#!/bin/bash
# J2-d2 : une variante de globe_voie_b, un commit. Usage : j2d2.sh <commit> <nom> "seed jours km2 periode [fils]" ["…"]
C=$1; N=$2; shift 2
O=/home/sumer/cairn/out/j2d2; cd /home/sumer/cairn || exit 1; mkdir -p "$O/bin" "$O/$N"
fin() { echo "$1 $(date)" > "$O/$N.done"; exit; }
git fetch -q && git checkout -q "$C" || fin 'ARRÊT checkout'
source ~/.cargo/env
nice -n 10 cargo build -q --release -p cairn-sim --features profile --example globe_voie_b || fin 'ARRÊT build'
B="$O/bin/globe_$C"; cp target/release/examples/globe_voie_b "$B" || fin 'ARRÊT copie'
for r in "$@"; do
  read -r seed jours km2 per fils <<< "$r"; fils=${fils:-1}; f="$O/$N/s${seed}_${km2}_${jours}_f${fils}"
  systemd-run --user --scope -q -p MemoryMax=2500M -p MemorySwapMax=1G -- nice -n 10 "$B" "$seed" "$jours" "$km2" "$f.csv" "$per" "$fils" > "$f.log" 2>&1 || echo "ÉCHEC $r" >> "$O/$N/echecs"
  echo "$r $(vcgencmd measure_temp) $(vcgencmd get_throttled)" >> "$O/$N/temp.log"
done
fin fini
