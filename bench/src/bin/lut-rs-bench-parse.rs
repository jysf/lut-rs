//! `lut-rs-bench-parse`: the parse half of the benchmark harness (PATCH-001).
//!
//! `lut-rs-bench-parse run` prints the `parse_65` result line to stdout, in the format of
//! `lut-rs-bench run`. It must not name any apply or evaluation code of the library: the linker
//! then leaves that code out of this binary, and a change to it cannot move the parser.

use lut_rs_bench::workload;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 1 || args[0] != "run" {
        eprintln!("usage: lut-rs-bench-parse run");
        // The usage exit code of `lut-rs-bench` (2): no real run gives it.
        return ExitCode::from(2);
    }
    let result =
        workload::parse_text().and_then(|text| workload::measure_parse(&text, workload::REPS));
    match result {
        Ok(line) => {
            println!("{}", line.format());
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("lut-rs-bench-parse: {message}");
            // A failed run is not a comparison, but exit 1 is still not 0.
            ExitCode::FAILURE
        }
    }
}
