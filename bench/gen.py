"""Writes the benchmark's inputs to bench/data/: deterministic, about 64 MiB each."""
import os, random, sys

SIZE = 64 << 20
out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "data")
os.makedirs(out, exist_ok=True)
rng = random.Random(1)

def write(name, chunks):
    data = bytearray()
    for chunk in chunks:
        data += chunk
        if len(data) >= SIZE:
            break
    with open(os.path.join(out, name), "wb") as f:
        f.write(data[:SIZE])
    print(name, len(data[:SIZE]))

def runs(lo, hi, alphabet):
    while True:
        yield bytes([rng.choice(alphabet)]) * rng.randint(lo, hi)

# A scanned page or a simple image: long runs, where RLE shines.
write("image", runs(20, 900, b"\x00\xff\x80\x10"))
# Text: runs of about one, so the output is about twice the input.
write("text", (bytes(rng.choices(b"etaoin shrdlu\n", k=4096)) for _ in iter(int, 1)))
# Random bytes: the worst case for size.
write("random", iter(lambda: rng.randbytes(1 << 20), None))
