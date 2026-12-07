//! The memory bound of `parse` (SPEC-010, DEC-014), measured with a counting allocator.
//!
//! Each input below is parsed in a lenient (or, for the last one, strict) pass with the
//! default options. The peak heap during the parse, minus what was held before it, must stay
//! within `RATIO x input length + table bytes`, where `table bytes` is 12 times the rows the
//! parse reserves for its table. `RATIO` is 32 unless `LUT_RS_MEMORY_RATIO` overrides it, which
//! is the gate self-test's red case. A breach prints `memory_bound: BREACH ...` and exits 1.
//!
//! The single-allocation ceiling has no default here: `LUT_RS_SINGLE_ALLOC_LIMIT` (bytes) must be
//! set to a positive integer, or this exits 2 before it measures anything. `ci/gates.sh` sets it
//! from `FUZZ_MALLOC_LIMIT_MB`, the same number it gives libFuzzer as `-malloc_limit_mb`, so the
//! two cannot differ (SPEC-013). The gate self-test's `fuzz-single-alloc` case sets it lower.
//!
//! The bound is the one written into `docs/api-contract.md`.

use lut_rs::{ParseOptions, parse};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Bytes currently allocated, and the highest value `CURRENT` reached since the last reset.
static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
/// The largest single allocation (or reallocation target) since the last reset.
static LARGEST: AtomicUsize = AtomicUsize::new(0);

/// The single-allocation ceiling in bytes, from `LUT_RS_SINGLE_ALLOC_LIMIT`: the libFuzzer
/// `-malloc_limit_mb` of the gate (DEC-014), which no single allocation of `parse` within
/// `-max_len=65536` may reach. There is no default: unset, not a number, or zero is exit 2.
fn single_alloc_ceiling() -> usize {
    match std::env::var("LUT_RS_SINGLE_ALLOC_LIMIT") {
        Ok(text) => match text.parse::<usize>() {
            Ok(bytes) if bytes > 0 => bytes,
            _ => {
                eprintln!(
                    "memory_bound: LUT_RS_SINGLE_ALLOC_LIMIT={text:?} is not a positive integer (bytes)"
                );
                std::process::exit(2);
            }
        },
        Err(_) => {
            eprintln!(
                "memory_bound: LUT_RS_SINGLE_ALLOC_LIMIT is not set (ci/gates.sh sets it from FUZZ_MALLOC_LIMIT_MB)"
            );
            std::process::exit(2);
        }
    }
}

fn grow(by: usize) {
    let now = CURRENT.fetch_add(by, Ordering::Relaxed).saturating_add(by);
    PEAK.fetch_max(now, Ordering::Relaxed);
}

fn shrink(by: usize) {
    CURRENT.fetch_sub(by, Ordering::Relaxed);
}

/// Forwards every call to the system allocator and counts the bytes in flight.
///
/// This is the only `unsafe` in the repository (DEC-014): it lives in test tooling, never in
/// the library, which stays `#![forbid(unsafe_code)]`.
struct Counting;

// SAFETY: every method forwards its arguments unchanged to `System`, which upholds the
// `GlobalAlloc` contract; the counters are only read and written with atomics.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: `layout` comes from the caller, who upholds `GlobalAlloc::alloc`'s contract.
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            LARGEST.fetch_max(layout.size(), Ordering::Relaxed);
            grow(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` and `layout` come from a matching `alloc` call through this type.
        unsafe { System.dealloc(ptr, layout) };
        shrink(layout.size());
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as for `alloc`.
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            LARGEST.fetch_max(layout.size(), Ordering::Relaxed);
            grow(layout.size());
        }
        ptr
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: `ptr` and `layout` come from a matching `alloc` call through this type, and
        // the caller guarantees `new_size` is valid for `layout.align()`.
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            LARGEST.fetch_max(new_size, Ordering::Relaxed);
            if new_size >= layout.size() {
                grow(new_size - layout.size());
            } else {
                shrink(layout.size() - new_size);
            }
        }
        new_ptr
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

const MIB: usize = 1 << 20;
/// A table row is three `f32` values.
const ROW_BYTES: usize = 12;
const TABLE_2: &str = "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";

/// One input of about 1 MiB, how to parse it, and the rows its table reserves.
struct Case {
    name: &'static str,
    input: Vec<u8>,
    strict: bool,
    /// Rows the parse allocates for its table: the 2-point table's 8, or the reserve.
    table_rows: usize,
}

fn cases() -> Vec<Case> {
    let rows_input = |header: &str, row: &str| -> Vec<u8> {
        let mut text = String::from(header);
        while text.len() < MIB {
            text.push_str(row);
        }
        text.into_bytes()
    };
    let mut cases = Vec::new();

    let mut comments = "#\n".repeat(MIB / 2);
    comments.push_str(TABLE_2);
    cases.push(Case {
        name: "comment lines",
        input: comments.into_bytes(),
        strict: false,
        table_rows: 8,
    });

    let mut unknown = "A\n".repeat(MIB / 2);
    unknown.push_str(TABLE_2);
    cases.push(Case {
        name: "unknown keywords (lenient)",
        input: unknown.into_bytes(),
        strict: false,
        table_rows: 8,
    });

    let mut blank = "\n".repeat(MIB);
    blank.push_str(TABLE_2);
    cases.push(Case {
        name: "blank lines",
        input: blank.into_bytes(),
        strict: false,
        table_rows: 8,
    });

    // A full table followed by rows that are not part of it: the count is wrong at the end.
    let mut extra = String::from(TABLE_2);
    while extra.len() < MIB {
        extra.push_str("0 0 0\n");
    }
    cases.push(Case {
        name: "extra rows after a full table",
        input: extra.into_bytes(),
        strict: false,
        table_rows: 8,
    });

    // 65^3 rows are declared and the input has room for about 1 MiB / 6 of them: the
    // reserve is bounded by the input, not by the declared count.
    cases.push(Case {
        name: "LUT_3D_SIZE 65, rows to 1 MiB",
        input: rows_input("LUT_3D_SIZE 65\n", "0 0 0\n"),
        strict: false,
        table_rows: MIB / 6 + 1,
    });

    cases.push(Case {
        name: "LUT_1D_SIZE 65536, short",
        input: rows_input("LUT_1D_SIZE 65536\n", "0 0 0\n"),
        strict: false,
        table_rows: 65_536,
    });

    // Strict mode stops at the first unknown keyword: nothing grows.
    cases.push(Case {
        name: "unknown keywords (strict)",
        input: "A\n".repeat(MIB / 2).into_bytes(),
        strict: true,
        table_rows: 0,
    });
    cases
}

/// The 65 536-byte inputs (libFuzzer's `-max_len`) that make `parse` allocate most in one piece.
fn worst_cases() -> Vec<(&'static str, Vec<u8>)> {
    const MAX_LEN: usize = 65_536;
    let fill = |header: &str, row: &str| -> Vec<u8> {
        let mut text = String::from(header);
        while text.len() + row.len() <= MAX_LEN {
            text.push_str(row);
        }
        text.into_bytes()
    };
    vec![
        // 32 768 unknown keywords, no header: the `extra` list grows to 32 768 entries of 48
        // bytes, and its last doubling is 1 572 864 bytes (1.5 MiB). This is the largest case;
        // with a header in front it would hold a few entries fewer.
        ("max_len unknown keywords", fill("", "A\n")),
        // 32 768 comment lines: the `comments` list, 786 432 bytes at its largest.
        ("max_len comment lines", fill("", "#\n")),
        // A 3D size and rows to the end: the row reserve.
        ("max_len 3D rows", fill("LUT_3D_SIZE 65\n", "0 0 0\n")),
        ("max_len 1D rows", fill("LUT_1D_SIZE 65536\n", "0 0 0\n")),
    ]
}

fn main() {
    // Read first, so a missing ceiling stops the run before anything is measured.
    let ceiling = single_alloc_ceiling();
    let ratio: usize = match std::env::var("LUT_RS_MEMORY_RATIO") {
        Ok(text) => text.parse().unwrap_or_else(|_| {
            eprintln!("memory_bound: LUT_RS_MEMORY_RATIO={text:?} is not a number");
            std::process::exit(2);
        }),
        Err(_) => 32,
    };
    let mut breached = false;
    for case in cases() {
        let options = ParseOptions {
            strict: case.strict,
            ..ParseOptions::default()
        };
        let before = CURRENT.load(Ordering::Relaxed);
        PEAK.store(before, Ordering::Relaxed);
        let outcome = parse(&case.input, &options);
        // The peak is read while the result is still alive, then the result is dropped.
        let peak = PEAK.load(Ordering::Relaxed).saturating_sub(before);
        let kind = if outcome.is_ok() { "ok" } else { "error" };
        drop(outcome);

        let len = case.input.len();
        let table_bytes = case.table_rows * ROW_BYTES;
        let bound = ratio * len + table_bytes;
        let per_byte = peak as f64 / len as f64;
        println!(
            "{}: input {len} bytes, result {kind}, peak {peak} bytes ({per_byte:.1} per input byte), bound {bound} bytes ({ratio} per input byte + {table_bytes} table bytes)",
            case.name
        );
        if peak > bound {
            eprintln!(
                "memory_bound: BREACH on \"{}\": peak {peak} bytes is above the bound {bound} bytes",
                case.name
            );
            breached = true;
        }
    }
    for (name, input) in worst_cases() {
        for strict in [false, true] {
            let options = ParseOptions {
                strict,
                ..ParseOptions::default()
            };
            LARGEST.store(0, Ordering::Relaxed);
            let outcome = parse(&input, &options);
            let largest = LARGEST.load(Ordering::Relaxed);
            let mode = if strict { "strict" } else { "lenient" };
            drop(outcome);
            println!(
                "{name} ({mode}): input {} bytes, largest single allocation {largest} bytes, ceiling {ceiling} bytes",
                input.len()
            );
            if largest >= ceiling {
                eprintln!(
                    "memory_bound: BREACH on \"{name}\" ({mode}): single allocation of {largest} bytes reaches the ceiling {ceiling} bytes"
                );
                breached = true;
            }
        }
    }
    if breached {
        std::process::exit(1);
    }
}
