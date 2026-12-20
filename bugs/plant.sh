#!/usr/bin/env bash
# Plants each classic RLE bug in both versions, one at a time, and reports who catches it:
# Rattle's proof check at compile time, or Rust's compiler and tests.
# Run from the repository's root. Restores both files when done.
set -uo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
# Where to run Bazel, and the target: this repository by default.
WS=${RLE_BAZEL_WS:-$ROOT}
TARGET=${RLE_TARGET:-//rattle:rle.dev}

RT=$ROOT/rattle/src/codec.rt
RS=$ROOT/rust/src/codec.rs
cp "$RT" "$RT.orig"; cp "$RS" "$RS.orig"
# `touch` after restoring: mv keeps the old time, and cargo would keep the last bug's build.
trap 'mv "$RT.orig" "$RT"; mv "$RS.orig" "$RS"; touch "$RT" "$RS"' EXIT

plant() {
  local name=$1 from=$2 to=$3
  echo "=================================================================="
  echo "BUG: $name"
  echo "     '$from'  ->  '$to'"
  for f in "$RT" "$RS"; do
    cp "$f.orig" "$f"
    python3 -I -c 'import sys; p,a,b=sys.argv[1:]; s=open(p).read(); assert s.count(a)==1, a; open(p,"w").write(s.replace(a,b))' "$f" "$from" "$to"
  done
  echo "--- Rattle (compile time):"
  (cd "$WS" && bazel run "$TARGET" 2>&1) | grep -E '^error|^    goal|passes its trial' | sed 's/^/    /' | cut -c1-160 | head -8
  echo "--- Rust (cargo build, then cargo test):"
  if ! (cd "$ROOT/rust" && cargo build -q 2>/dev/null); then
    echo "    refused by rustc"
  else
    echo "    compiles"
    (cd "$ROOT/rust" && cargo test -q 2>&1) | grep -E "^test .* FAILED|panicked at|test result" | sed 's/^/    /' | cut -c1-160 | head -6
  fi
}

plant "run of 256 overflows the u8 count" \
  'const MAX_RUN: usize = 255;' 'const MAX_RUN: usize = 256;'
plant "decode trusts a truncated stream" \
  'if input.len() % 2 != 0 {' 'if false {'
plant "encode skips the rest of a run" \
  'i += run;' 'i += 1;'
plant "bounds test after the read" \
  'i + run < input.len() && input[i + run] == byte' 'input[i + run] == byte && i + run < input.len()'
plant "decode reads pairs off by one" \
  'i += 2;' 'i += 1;'
# The contracts of the first commit allowed this one: its output still decodes to the
# input, but it never compresses. The `canonical` clause now refuses it.
plant "encoder never extends a run (output twice the input)" \
  'while run < MAX_RUN &&' 'while run < 1 &&'
