#!/usr/bin/env bash
# Times encode and decode of each input, Rust against Rattle, and checks that both
# give the same bytes. Needs python3, cargo and bazel. Run from anywhere.
set -euo pipefail
cd "$(dirname "$0")/.."
RATTLE=${RATTLE_RLE:-bazel-bin/rattle/rle}   # built by: bazel build //rattle:rle
RUST=rust/target/release/rle                 # built by: cargo build --release
[ -d bench/data ] || python3 bench/gen.py
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
ls -la "$RATTLE" "$RUST" | awk '{print "binary size:", $5, $NF}'
for f in image text random; do
  in=bench/data/$f
  "$RUST" encode < "$in" > "$TMP/$f.rle"
  "$RATTLE" encode < "$in" | cmp - "$TMP/$f.rle"
  "$RATTLE" decode < "$TMP/$f.rle" | cmp - "$in"
  echo "== $f: $(stat -c%s "$in") bytes -> $(stat -c%s "$TMP/$f.rle") encoded; Rust and Rattle agree"
  python3 -I bench/time.py 7 \
    "rust encode:$RUST encode:$in" "rattle encode:$RATTLE encode:$in" \
    "rust decode:$RUST decode:$TMP/$f.rle" "rattle decode:$RATTLE decode:$TMP/$f.rle"
done
