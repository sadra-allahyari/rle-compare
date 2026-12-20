# RLE in Rust and in Rattle

The same small program written twice: once in Rust, and once in [Rattle](https://github.com/anthropics/rattle), a Rust-like language whose compiler proves contracts. The aim is to see what Rattle adds over Rust, and what that costs.

The program is `rle`, a run-length encoder that reads stdin and writes stdout:

```sh
rle encode < input > packed
rle decode < packed > input
```

A stream is a list of pairs `(count, byte)`, where each pair stands for `count` copies of `byte`. `aaaaabbbc` becomes `05 61 03 62 01 63`. Counts go from 1 to 255, so a longer run takes several pairs. This is the scheme behind PackBits, TIFF, BMP and PCX.

## Layout

```
rust/
  src/main.rs         IO glue (stdin, args, stdout)
  src/codec.rs        encode, decode, round_trip
  tests/codec.rs      examples, edge cases, 40,000 random cases
rattle/
  src/main.rs         the SAME file as rust/src/main.rs, byte for byte
  src/codec.rt        the same code as codec.rs, plus contracts
  specs/Lib.antt      what a stream means: 4 lines
  proofs/Invariants.antt  one invariant per loop
  proofs/Lib.antt     8 small lemmas, plus 1 goal answered by hand
bugs/plant.sh         plants 5 classic bugs in both versions, and shows who catches them
bench/                inputs and timing for both versions
```

`main.rs` is identical in both languages. In Rattle, a `.rs` file is the **Rust dialect**: the compiler proves it memory safe, but it has no contracts. Its arithmetic and indexing are checked at run time, as in Rust. The interesting file is `codec.rt`, which is plain Rattle. Compare it with `codec.rs`:

```sh
diff rust/src/codec.rs rattle/src/codec.rt
```

## What the Rattle version proves

These are the contracts in `rattle/src/codec.rt`. They are checked for **every possible input**:

```rattle
pub fn encode(input: &[u8]) -> Vec<u8>
    ensures round_trip { specs.expand result ≡ input.now }   // the output means exactly the input
    ensures pairs { length result % 2 ≡ 0 }                   // the output is whole pairs

pub fn decode(input: &[u8]) -> Option<Vec<u8>>
    ensures valid { (out : List ℕ) → result ≡ Some out → out ≡ specs.expand input.now }
    ensures invalid { result ≡ None → length input.now % 2 ≡ 1 }

pub fn round_trip(data: &[u8]) -> Option<Vec<u8>>
    ensures { result ≡ Some data.now }      // decode(encode(x)) == x, for all x
```

All three are `#[total]`: they never panic and always terminate. There are also obligations the compiler adds by itself. **Every** `+`, every `as u8` and every `input[i]` must be proved not to overflow or go out of bounds, so the binary contains no bounds checks and no overflow checks.

`specs.expand` is the specification, in [AnTT](https://github.com/anthropics/rattle/tree/main/antt), Rattle's proof language:

```antt
abbrev pub expand : List ℕ → List ℕ
expand [] = []
expand (_ ∷ []) = []
expand (n ∷ b ∷ rest) = replicate n b ++ expand rest
```

Rust has no way to state these properties. It can only test them.

## Results

All measurements are from Dec 2026: Rattle built from source at its initial release, Rust 1.100.1, on an 8-core x86-64 Linux machine.

### 1. Planted bugs: who catches them, and when

`bugs/plant.sh` puts each bug into both `codec.rt` and `codec.rs`, then runs Rattle's checker, and Rust's compiler and tests:

| Bug | Rattle | Rust compiler | Rust tests |
|---|---|---|---|
| `MAX_RUN = 256`: a run of 256 overflows the `u8` count to 0, losing data | ❌ refused: the loop invariant `run ≤ 255` fails | compiles: `as u8` truncates silently | caught by `long_runs_split_at_255` and `random_round_trips` |
| Decode drops the odd-length check, so a truncated stream reads past the end | ❌ refused: the invariant needs an even length | compiles | caught: panic in `malformed_input` and `random_garbage_never_panics` |
| Encode does `i += 1` instead of `i += run` | ❌ refused: `loop-i-preserved` (the output no longer means the input) | compiles | caught by 3 tests |
| `input[i + run] == byte && i + run < len`: bounds test after the read | ❌ refused: `in_bounds-input-2`, line 19 | compiles | caught: index-out-of-bounds panic |
| Decode does `i += 1` (pairs misaligned) | ❌ refused: `loop-i-preserved` | compiles | caught by all 5 tests |

**An honest reading:** good Rust tests caught every one of these bugs as well. The difference is in what each side had to write, and what it guarantees:
- The Rust tests catch the bugs because someone thought of runs of exactly 256 and of truncated input. The random tests cover 40,000 inputs.
- Rattle needed no tests. Its refusal comes before anything runs, names the line and the exact fact that broke, and a pass is a guarantee for **all** inputs, not a sample.

The two diverge on bugs no test thinks of: inputs over 4 GiB, a rare length, an adversarial stream. Those are exactly the cases where fuzzers find CVEs in real decoders.

### 2. Effort

| | Rust | Rattle |
|---|---|---|
| Codec code | 33 lines | 33 lines + 10 lines of contracts |
| Assurance | 54 lines of tests | 4 lines of spec, 26 of invariants, 41 of lemmas and proof |
| Iterations | `cargo test`, then done | 7 runs of the checker (each about 5 s) until it passed |
| Full build | `cargo build --release`: about 1 s | `bazel build`: about 12 s, proofs included |

The default tactic proved every safety obligation (bounds, overflow, the casts, termination) with no help at all. What took work was the functional correctness: one invariant per loop, 8 lemmas of a few lines each about `replicate`, `drop` and `expand`, and one goal answered by hand.

### 3. Speed and size

Results of `bench/run.sh`, on 64 MiB inputs. The figure is the median of 7 runs, including the process start and the read of all of stdin:

| Input | Encoded size | Rust encode | Rattle encode | Rust decode | Rattle decode |
|---|---|---:|---:|---:|---:|
| image (long runs) | 0.6 MiB | 81 ms | 77 ms | 75 ms | 51 ms |
| text (runs of about 1) | 119 MiB | 230 ms | 195 ms | 235 ms | 281 ms |
| random bytes | 127 MiB | 211 ms | 165 ms | 224 ms | 239 ms |

| Binary | Size |
|---|---|
| Rust (`--release`, std, dynamically linked to libc) | 456 KB |
| Rattle (`o3 = True`, static, no libc) | 137 KB |

The two are in the same league. Neither version is tuned. Both push one byte at a time into a `Vec`, and both encoders produce byte-identical output, which the benchmark checks.

## How to build and run

### Rust

```sh
cd rust
cargo test                       # 5 tests
cargo build --release
echo -n aaaaabbbc | target/release/rle encode | target/release/rle decode
```

### Rattle

This needs a clone of Rattle **beside** this folder, with its compiler already built (`rattle/rattle/build/rattle`; bootstrapping takes hours). `MODULE.bazel` points at `../rattle/rattle`; edit it if your clone is elsewhere.

```sh
bazel build //rattle:rle         # verifies every proof, then compiles
bazel-bin/rattle/rle encode < some-file > packed
bazel run //rattle:rle.dev       # fast incremental proof check, about 5 s, no binary
```

The first build in this folder also proves Rattle's standard library, since Bazel keeps a cache per workspace. That took 13.5 minutes on 8 cores. Later builds take seconds.

### The comparisons

```sh
./bugs/plant.sh                  # needs cargo and bazel
cargo build --release --manifest-path rust/Cargo.toml && bazel build //rattle:rle
./bench/run.sh                   # writes 192 MiB of inputs to bench/data/ the first time
```

## How the proof works, briefly

1. **The spec** (`specs/Lib.antt`) says what a stream means. It's a definition, not code: it never runs.
2. **The contracts** (in `codec.rt`) relate each function's input and output to that definition.
3. **The compiler** turns every operation that could fail, and every contract, into a *goal*.
4. **The invariants** (`proofs/Invariants.antt`) say what holds on each pass through each loop. For `encode`: "`expand(out)` is the input up to `i`, and `out` has an even length". For `decode`: "`out`, followed by what the rest of the input means, is what the whole input means".
5. **The default tactic** (`proofs/Lib.antt`) closes the goals, helped by small lemmas such as `expand-append`, which says how `expand` distributes over `++` when the first list is whole pairs. That lemma is a 3-line induction.
6. **`round_trip` needs no proof by hand**: it follows from the contracts of `encode` and `decode`, because a caller sees only a callee's contract, never its body.

## Caveats

- Rattle is a **research preview**: it's not maintained, not security audited, and only targets x86-64 Linux. Its proofs rest on [stated assumptions](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md). For example, the compilation of source to MIR is trusted.
- A proof is only as good as its spec. Here the spec is 4 lines, which makes it easy to check by eye, and is the point.
- The contracts cover `codec.rt`. The IO glue in `main.rs` is proved safe but has no contract, so the guarantee is about the codec, not about what the program prints.
