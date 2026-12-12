//! `lut-rs-bench`: the evaluation half of the benchmark harness and the regression gate's decision
//! (SPEC-023, DEC-010).
//!
//! - `lut-rs-bench run` prints one result line per apply path to stdout. The parse path is in the
//!   binary `lut-rs-bench-parse`, so that evaluation code cannot move it (PATCH-001).
//! - `lut-rs-bench compare <dir>` reads `base-*.tsv` and `head-*.tsv` from `<dir>`, prints the
//!   report and exits 0 (pass), 1 (fail) or 2 (malformed input or usage).

mod compare;

use lut_rs_bench::workload;

use std::fs;
use std::path::Path;
use std::process::ExitCode;

/// Exit code of a pass.
const EXIT_PASS: u8 = 0;
/// Exit code of a failed comparison.
const EXIT_FAIL: u8 = 1;
/// Exit code of malformed input or a usage error: no real comparison gives it.
const EXIT_INVALID: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let code = match args.as_slice() {
        ["run"] => run(),
        ["compare", dir] => compare_dir(dir),
        _ => {
            eprintln!("usage: lut-rs-bench run | lut-rs-bench compare <dir>");
            EXIT_INVALID
        }
    };
    ExitCode::from(code)
}

/// Runs the apply paths once and prints the result lines, and nothing else, to stdout.
fn run() -> u8 {
    let result =
        workload::inputs().and_then(|inputs| workload::measure_apply(&inputs, workload::REPS));
    match result {
        Ok(lines) => {
            for line in lines {
                println!("{}", line.format());
            }
            EXIT_PASS
        }
        Err(message) => {
            eprintln!("lut-rs-bench: {message}");
            // A failed run is not a comparison, but exit 1 is still not 0.
            EXIT_FAIL
        }
    }
}

/// The runs in `dir` whose file names start with `prefix` and end in `.tsv`, in name order.
fn read_runs(dir: &str, prefix: &str) -> Result<Vec<compare::Run>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("cannot read {dir}: {e}"))?;
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read {dir}: {e}"))?;
        if let Some(name) = entry.file_name().to_str()
            && name.starts_with(prefix)
            && name.ends_with(".tsv")
        {
            names.push(name.to_string());
        }
    }
    names.sort();
    names
        .iter()
        .map(|name| {
            let path = Path::new(dir).join(name);
            let text = fs::read_to_string(&path).map_err(|e| format!("cannot read {name}: {e}"))?;
            compare::parse_run(&text).map_err(|e| format!("{name}: {e}"))
        })
        .collect()
}

/// Reads the runs in `dir`, prints the report and returns the exit code.
fn compare_dir(dir: &str) -> u8 {
    let report = read_runs(dir, "base-").and_then(|base| {
        let head = read_runs(dir, "head-")?;
        compare::compare(&base, &head)
    });
    match report {
        Ok(report) => {
            print!("{}", report.render());
            if report.passed() {
                EXIT_PASS
            } else {
                EXIT_FAIL
            }
        }
        Err(message) => {
            eprintln!("lut-rs-bench: malformed input: {message}");
            EXIT_INVALID
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    /// A fresh directory under the system temporary directory, removed on drop.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> TempDir {
            let path =
                std::env::temp_dir().join(format!("lut-rs-bench-{}-{tag}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create the temporary directory");
            TempDir(path)
        }

        fn arg(&self) -> &str {
            self.0.to_str().expect("a utf-8 temporary path")
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// One run file: every path at `rate`, with the digest `0x` plus 16 copies of `digit`.
    fn run_text(rate: f64, digit: char) -> String {
        let mut text = String::new();
        for path in workload::PATHS {
            let unit = if path == "parse_65" { "MB/s" } else { "MP/s" };
            let digest: String = std::iter::repeat_n(digit, 16).collect();
            text.push_str(&format!("{path}\t{rate:.3}\t{unit}\t0x{digest}\n"));
        }
        text
    }

    fn write_runs(dir: &TempDir, base_rate: f64, head_rate: f64, head_digit: char, runs: usize) {
        for round in 1..=runs {
            fs::write(
                dir.0.join(format!("base-{round}.tsv")),
                run_text(base_rate, 'a'),
            )
            .expect("write base");
            fs::write(
                dir.0.join(format!("head-{round}.tsv")),
                run_text(head_rate, head_digit),
            )
            .expect("write head");
        }
    }

    #[test]
    fn compare_dir_exit_codes() {
        let pass = TempDir::new("pass");
        write_runs(&pass, 100.0, 100.0, 'a', 5);
        assert_eq!(compare_dir(pass.arg()), EXIT_PASS);

        let slower = TempDir::new("slower");
        write_runs(&slower, 100.0, 80.0, 'a', 5);
        assert_eq!(compare_dir(slower.arg()), EXIT_FAIL);

        let moved = TempDir::new("moved");
        write_runs(&moved, 100.0, 100.0, 'b', 5);
        assert_eq!(compare_dir(moved.arg()), EXIT_FAIL);

        let few = TempDir::new("few");
        write_runs(&few, 100.0, 100.0, 'a', 2);
        assert_eq!(compare_dir(few.arg()), EXIT_INVALID);

        let missing = TempDir::new("missing");
        let nothing = missing.0.join("nothing-here");
        assert_eq!(
            compare_dir(nothing.to_str().expect("a utf-8 path")),
            EXIT_INVALID
        );
    }
}
