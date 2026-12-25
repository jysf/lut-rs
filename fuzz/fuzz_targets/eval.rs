//! Fuzz target: `Cube::eval` on tables from `parse` and on tables built from the bytes
//! (SPEC-016). The properties: no panic, the same input twice gives the same bits, and a
//! table whose entries are all at most `1e37` in magnitude (the reader's limit, so every parsed
//! table) gives a finite output. A built table with larger entries can overflow under tetrahedral
//! interpolation (`docs/api-contract.md`, "Finite output"), so that property is not asserted for
//! it; the determinism property is asserted for every table.
//!
//! The first byte picks the mode:
//!
//! - **A** (even): the bytes go to `parse` in lenient mode, first byte included, so the seed
//!   corpus's files (most start with `L`, an even byte) reach `eval`. On `Ok`, the cube is
//!   evaluated on triples taken from the last bytes, then on a fixed list of specials.
//! - **B** (odd): a `Lut3d` of size 2 to 5 is built from the bytes with `Lut3d::from_table`,
//!   with an optional `Lut1d` shaper. A constructor error skips the input; the decoding keeps
//!   the values finite and the domain ordered, so most inputs reach `eval`.
//!
//! The last byte also picks the interpolation (bit 3 set: tetrahedral, else trilinear), so
//! both are checked in both modes (SPEC-018).
//!
//! Set `LUT_RS_FUZZ_COUNTS=1` to print how many inputs reached `eval` in each mode.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lut_rs::{Body, Cube, Domain, Interp, Lut1d, Lut3d, ParseOptions, parse};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

/// The gate's test-only hook (`ci/gates-selftest.sh`), read once from
/// `LUT_RS_FUZZ_FAULT`: `panic` panics, `alloc` allocates and keeps 4 MiB, anything else
/// does nothing. It exists only in the targets.
fn fault() {
    static FAULT: OnceLock<String> = OnceLock::new();
    match FAULT
        .get_or_init(|| std::env::var("LUT_RS_FUZZ_FAULT").unwrap_or_default())
        .as_str()
    {
        "panic" => panic!("LUT_RS_FUZZ_FAULT=panic"),
        "alloc" => {
            // Kept (leaked), so the allocation is not optimised away.
            let kept: &'static mut [u8] = Vec::<u8>::with_capacity(4 * 1024 * 1024).leak();
            std::hint::black_box(kept);
        }
        _ => {}
    }
}

static MODE_A_INPUTS: AtomicU64 = AtomicU64::new(0);
static MODE_A_EVAL: AtomicU64 = AtomicU64::new(0);
static MODE_B_INPUTS: AtomicU64 = AtomicU64::new(0);
static MODE_B_EVAL: AtomicU64 = AtomicU64::new(0);

/// Prints the counters at every power of two of the input count and every million inputs.
fn report(total: u64) {
    static ON: OnceLock<bool> = OnceLock::new();
    if *ON.get_or_init(|| std::env::var("LUT_RS_FUZZ_COUNTS").is_ok())
        && (total.is_power_of_two() || total % 1_000_000 == 0)
    {
        eprintln!(
            "eval-counts: A inputs {} reached eval {}; B inputs {} reached eval {}",
            MODE_A_INPUTS.load(Ordering::Relaxed),
            MODE_A_EVAL.load(Ordering::Relaxed),
            MODE_B_INPUTS.load(Ordering::Relaxed),
            MODE_B_EVAL.load(Ordering::Relaxed),
        );
    }
}

/// Reads bytes in order; past the end it reads zeros, so decoding never fails.
struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> u8 {
        let b = self.data.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        b
    }

    fn bits(&mut self) -> u32 {
        u32::from_le_bytes([self.byte(), self.byte(), self.byte(), self.byte()])
    }

    /// Any finite float: the pattern is read as is unless its exponent is all ones, when one
    /// exponent bit is flipped. Subnormals, negative zero, huge and negative values occur.
    fn finite(&mut self) -> f32 {
        let bits = self.bits();
        if bits & 0x7F80_0000 == 0x7F80_0000 {
            f32::from_bits(bits ^ 0x4000_0000)
        } else {
            f32::from_bits(bits)
        }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.at)
    }

    /// A domain: the unit domain, or per channel two finite values in order. `None` if the
    /// constructor refuses it (equal bounds, or a span that overflows).
    fn domain(&mut self) -> Option<Domain> {
        if self.byte() & 1 == 0 {
            return Some(Domain::UNIT);
        }
        let mut lo = [0.0f32; 3];
        let mut hi = [0.0f32; 3];
        for c in 0..3 {
            let (a, b) = (self.finite(), self.finite());
            lo[c] = a.min(b);
            hi[c] = a.max(b);
        }
        Domain::new(lo, hi).ok()
    }
}

/// Specials crossed per channel: NaN, both infinities, both zeros, the smallest normal and
/// the largest finite value, and 1 and -1.
fn specials() -> Vec<[f32; 3]> {
    let s = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0,
        -0.0,
        f32::MIN_POSITIVE,
        f32::MAX,
        1.0,
        -1.0,
    ];
    let mut v = Vec::new();
    for r in s {
        for g in s {
            for b in s {
                v.push([r, g, b]);
            }
        }
    }
    v
}

/// The reader's magnitude limit: a table within it evaluates to a finite output.
const FINITE_BOUND: f32 = 1e37;

/// Whether every entry of the cube, the table and the shaper, is at most `FINITE_BOUND` in
/// magnitude.
fn bounded(cube: &Cube) -> bool {
    let within = |t: &[[f32; 3]]| t.iter().flatten().all(|v| v.abs() <= FINITE_BOUND);
    match &cube.body {
        Body::D1(lut) => within(lut.table()),
        Body::D3(lut) => within(lut.table()),
        Body::Shaped { shaper, lut } => within(shaper.table()) && within(lut.table()),
    }
}

/// The properties, for one cube and one input; `bounded` is the result of [`bounded`] on the cube.
fn check_one(cube: &Cube, interp: Interp, x: [f32; 3], bounded: bool) {
    let first = cube.eval(x, interp);
    let again = cube.eval(x, interp);
    assert_eq!(
        first.map(f32::to_bits),
        again.map(f32::to_bits),
        "the same input gave different bits: {x:?}"
    );
    if bounded {
        assert!(
            first.iter().all(|v| v.is_finite()),
            "a table within 1e37 gave a non-finite output: {x:?} -> {first:?}"
        );
    }
}

/// Evaluates on the specials and on triples read from the last bytes of `data`.
fn check_cube(cube: &Cube, interp: Interp, data: &[u8]) {
    let bounded = bounded(cube);
    for x in specials() {
        check_one(cube, interp, x, bounded);
    }
    // At most 16 triples, 12 bytes each, from the end of the input.
    let tail = data.len().saturating_sub(16 * 12);
    let mut r = Reader {
        data: data.get(tail..).unwrap_or(&[]),
        at: 0,
    };
    while r.remaining() >= 12 {
        let x = [
            f32::from_bits(r.bits()),
            f32::from_bits(r.bits()),
            f32::from_bits(r.bits()),
        ];
        check_one(cube, interp, x, bounded);
    }
}

/// The interpolation: bit 3 of the last input byte, so both are fuzzed in both modes (the seed
/// files end in a line feed, 0x0A, which has the bit set; most digits do not).
fn interp_of(data: &[u8]) -> Interp {
    let last = data.last().copied().unwrap_or(0);
    if (last >> 3) & 1 == 0 {
        Interp::Trilinear
    } else {
        Interp::Tetrahedral
    }
}

/// Mode B: a 3D table of size 2 to 5, optionally with a shaper, from the bytes.
fn build(data: &[u8]) -> Option<Cube> {
    let mut r = Reader { data, at: 1 };
    let flags = r.byte();
    let size = 2 + u16::from(r.byte() % 4);
    let dom = r.domain()?;
    let n = usize::from(size);
    let mut table = Vec::with_capacity(n * n * n);
    for _ in 0..n * n * n {
        table.push([r.finite(), r.finite(), r.finite()]);
    }
    let lut = Lut3d::from_table(size, dom, table.into_boxed_slice()).ok()?;
    if flags & 1 == 0 {
        return Some(Cube::new(Body::D3(lut)));
    }
    let shaper_size = 2 + u32::from(r.byte() % 4);
    let shaper_domain = r.domain()?;
    let mut shaper_table = Vec::new();
    for _ in 0..shaper_size {
        shaper_table.push([r.finite(), r.finite(), r.finite()]);
    }
    let shaper =
        Lut1d::from_table(shaper_size, shaper_domain, shaper_table.into_boxed_slice()).ok()?;
    Some(Cube::new(Body::Shaped { shaper, lut }))
}

fuzz_target!(|data: &[u8]| {
    fault();
    let total = MODE_A_INPUTS.load(Ordering::Relaxed) + MODE_B_INPUTS.load(Ordering::Relaxed);
    report(total);
    match data.first() {
        None => {}
        Some(first) if first % 2 == 0 => {
            MODE_A_INPUTS.fetch_add(1, Ordering::Relaxed);
            if let Ok(parsed) = parse(data, &ParseOptions::default()) {
                MODE_A_EVAL.fetch_add(1, Ordering::Relaxed);
                check_cube(&parsed.cube, interp_of(data), data);
            }
        }
        Some(_) => {
            MODE_B_INPUTS.fetch_add(1, Ordering::Relaxed);
            if let Some(cube) = build(data) {
                MODE_B_EVAL.fetch_add(1, Ordering::Relaxed);
                check_cube(&cube, interp_of(data), data);
            }
        }
    }
});
