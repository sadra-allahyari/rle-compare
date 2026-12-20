//! What Rust needs in place of the Rattle proofs: examples, edge cases, and a
//! randomized round trip. They check many inputs; the proofs cover all of them.

#[path = "../src/codec.rs"]
mod codec;

use codec::{decode, encode, round_trip};

#[test]
fn examples() {
    assert_eq!(encode(b""), b"");
    assert_eq!(encode(b"aaaaabbbc"), [5, b'a', 3, b'b', 1, b'c']);
    assert_eq!(decode(&[5, b'a', 3, b'b', 1, b'c']).unwrap(), b"aaaaabbbc");
}

#[test]
fn long_runs_split_at_255() {
    for n in [254, 255, 256, 510, 511, 1000] {
        let data = vec![7u8; n];
        let packed = encode(&data);
        assert!(packed.chunks(2).all(|pair| pair[0] >= 1), "zero count at n = {n}");
        assert_eq!(decode(&packed).unwrap(), data, "n = {n}");
    }
}

#[test]
fn malformed_input() {
    assert_eq!(decode(&[5]), None);
    assert_eq!(decode(&[1, 2, 3]), None);
    assert_eq!(decode(&[0, 9]).unwrap(), b""); // a zero count stands for nothing
}

/// A small xorshift generator, so the tests need no crates.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[test]
fn random_round_trips() {
    let mut rng = Rng(0x9e3779b97f4a7c15);
    for _ in 0..20_000 {
        let mut data = Vec::new();
        let runs = rng.next() % 20;
        for _ in 0..runs {
            // Mostly short runs, sometimes long ones, from a small alphabet.
            let len = match rng.next() % 4 {
                0 => rng.next() % 600,
                _ => rng.next() % 8,
            };
            let byte = (rng.next() % 4) as u8;
            data.extend(std::iter::repeat_n(byte, len as usize));
        }
        assert_eq!(round_trip(&data).unwrap(), data);
    }
}

#[test]
fn random_garbage_never_panics() {
    let mut rng = Rng(42);
    for _ in 0..20_000 {
        let len = (rng.next() % 64) as usize;
        let junk: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
        let _ = decode(&junk);
    }
}
