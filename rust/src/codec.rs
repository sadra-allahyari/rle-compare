//! Run-length encoding. A stream is a list of pairs `(count, byte)`, each of which
//! stands for `count` copies of `byte`. Counts are 1 to 255, so a longer run takes
//! several pairs.
//!
//! The same code as `rattle/src/codec.rt`, minus the contracts. Here, what the
//! Rattle version proves is checked by the tests in `tests/codec.rs` instead.

/// The longest run that one pair holds: its count has to fit in a byte.
const MAX_RUN: usize = 255;

pub fn encode(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < input.len() {
        let byte = input[i];
        let mut run = 1;
        while run < MAX_RUN && i + run < input.len() && input[i + run] == byte {
            run += 1;
        }
        out.push(run as u8);
        out.push(byte);
        i += run;
    }
    out
}

pub fn decode(input: &[u8]) -> Option<Vec<u8>> {
    if input.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < input.len() {
        let count = input[i];
        let byte = input[i + 1];
        let mut k = 0;
        while k < count {
            out.push(byte);
            k += 1;
        }
        i += 2;
    }
    Some(out)
}

#[allow(dead_code)]
pub fn round_trip(data: &[u8]) -> Option<Vec<u8>> {
    let packed = encode(data);
    decode(&packed)
}
