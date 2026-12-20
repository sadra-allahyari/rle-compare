//! `rle encode` or `rle decode`, from standard input to standard output.
//! This file is the same in the Rust and the Rattle versions: in Rattle,
//! a `.rs` file is the "Rust dialect", which is proved safe but has no contracts.

mod codec;

use std::io::{self, Read, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mode = std::env::args().nth(1);
    let mut input = Vec::new();
    if io::stdin().read_to_end(&mut input).is_err() {
        return ExitCode::from(1);
    }
    let output = match mode.as_deref() {
        Some("encode") => codec::encode(&input),
        Some("decode") => match codec::decode(&input) {
            Some(output) => output,
            None => {
                eprintln!("rle: the input is not a valid stream");
                return ExitCode::from(2);
            }
        },
        _ => {
            eprintln!("usage: rle encode|decode < input > output");
            return ExitCode::from(2);
        }
    };
    if io::stdout().write_all(&output).is_err() {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
