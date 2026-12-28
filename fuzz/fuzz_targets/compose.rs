//! Fuzz target: `compose` on two cubes built from the bytes (SPEC-032). The properties: no panic;
//! two calls give the same bits or the same error; a size outside 2 to 256 gives exactly the size
//! error; on `Ok` the size and domain are the right ones (`first`'s input domain) and every entry is
//! sequential evaluation, `then.eval(first.eval(node))`, at its DEC-006 node; on
//! `Err(NonFinite { index, channel })` the sequential value at node `index` is non-finite in
//! `channel` and every earlier node's is finite; and `Err(Length)` never occurs.
//!
//! The bytes decode as the `resample` target's do, twice: each cube is a `D1` (size 2 to 9), a `D3`
//! (size 2 to 5) or a `Shaped` body (shaper 2 to 9, table 2 to 5), with any finite value and a
//! decoded or unit domain. Then one byte picks the target size (0, 1, 257, or 2 to 17) and one bit
//! the interpolation. An input the constructors refuse is skipped.
//!
//! `compare` (SPEC-038) runs on the same two cubes, with one more byte for `samples` (0, 1, 130, or
//! 2 to 9) and one bit for the interpolation, default domain. The properties: C1 a `samples`
//! outside 2 to 129 gives exactly `CompareError::Samples`, otherwise both orders give the same
//! `CompareError::Domain` or both give `Ok`; C2 on `Ok`, `compare(a, b)` and `compare(b, a)` agree
//! in every field's bits; C3 `compare(a, a)` and `compare(b, b)` are all zeros; C4 on `Ok`,
//! `samples` is `samples^3`, every figure is at least 0 (or `+inf`), each p99 is at most its
//! maximum, `max_combined` is the largest maximum and `p99_combined` is at least each p99; C5 two
//! calls give the same bits. A failed property panics with `compare property failed:`.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lut_rs::{
    Body, CompareError, CompareOptions, Comparison, Cube, Domain, Interp, Lut1d, Lut3d, SizeError,
    TableError, compare, compose,
};
use std::sync::OnceLock;

/// The value of `LUT_RS_FUZZ_FAULT`, read once.
fn fault_name() -> &'static str {
    static FAULT: OnceLock<String> = OnceLock::new();
    FAULT
        .get_or_init(|| std::env::var("LUT_RS_FUZZ_FAULT").unwrap_or_default())
        .as_str()
}

/// The gate's test-only hook (`ci/gates-selftest.sh`), read once from
/// `LUT_RS_FUZZ_FAULT`: `panic` panics, `alloc` allocates and keeps 4 MiB, `compare` is read
/// by `check_compare` (it flips one bit of one figure, so C2 must fire), anything else
/// does nothing. It exists only in the targets.
fn fault() {
    match fault_name() {
        "panic" => panic!("LUT_RS_FUZZ_FAULT=panic"),
        "alloc" => {
            // Kept (leaked), so the allocation is not optimised away.
            let kept: &'static mut [u8] = Vec::<u8>::with_capacity(4 * 1024 * 1024).leak();
            std::hint::black_box(kept);
        }
        _ => {}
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

impl Reader<'_> {
    fn lut1d(&mut self) -> Option<Lut1d> {
        let size = 2 + u32::from(self.byte() % 8);
        let dom = self.domain()?;
        let table: Vec<[f32; 3]> = (0..size)
            .map(|_| [self.finite(), self.finite(), self.finite()])
            .collect();
        Lut1d::from_table(size, dom, table.into_boxed_slice()).ok()
    }

    fn lut3d(&mut self) -> Option<Lut3d> {
        let size = 2 + u16::from(self.byte() % 4);
        let dom = self.domain()?;
        let n = usize::from(size);
        let mut table = Vec::with_capacity(n * n * n);
        for _ in 0..n * n * n {
            table.push([self.finite(), self.finite(), self.finite()]);
        }
        Lut3d::from_table(size, dom, table.into_boxed_slice()).ok()
    }

    fn cube(&mut self) -> Option<Cube> {
        let body = match self.byte() % 3 {
            0 => Body::D1(self.lut1d()?),
            1 => Body::D3(self.lut3d()?),
            _ => Body::Shaped {
                shaper: self.lut1d()?,
                lut: self.lut3d()?,
            },
        };
        Some(Cube::new(body))
    }
}

/// What `compare` is asked: samples per axis and the interpolation.
type CompareArgs = (u16, Interp);

/// The two cubes, the target size and the interpolation, and what `compare` is asked, from the
/// bytes.
fn decode(data: &[u8]) -> Option<(Cube, Cube, u16, Interp, CompareArgs)> {
    let mut r = Reader { data, at: 0 };
    let first = r.cube()?;
    let then = r.cube()?;
    // 0, 1 and 257 are out of range; the other 16 values are 2 to 17.
    let target = match r.byte() % 19 {
        0 => 0,
        1 => 1,
        2 => 257,
        k => u16::from(k) - 1,
    };
    let interp = if r.byte() & 1 == 0 {
        Interp::Trilinear
    } else {
        Interp::Tetrahedral
    };
    // 0, 1 and 130 are out of range; the other 8 values are 2 to 9.
    let samples = match r.byte() % 11 {
        0 => 0,
        1 => 1,
        2 => 130,
        k => u16::from(k) - 1,
    };
    let compare_interp = if r.byte() & 1 == 0 {
        Interp::Trilinear
    } else {
        Interp::Tetrahedral
    };
    Some((first, then, target, interp, (samples, compare_interp)))
}

/// `first`'s input domain: the table's, or the shaper's for a shaped body.
fn input_domain(cube: &Cube) -> Domain {
    match &cube.body {
        Body::D1(lut) => lut.domain(),
        Body::D3(lut) => lut.domain(),
        Body::Shaped { shaper, .. } => shaper.domain(),
    }
}

/// Node `k` of `m` (DEC-006), written out here and not taken from the library.
fn node(lo: f32, hi: f32, k: usize, m: usize) -> f32 {
    if k == 0 {
        lo
    } else if k == m - 1 {
        hi
    } else {
        lo + (hi - lo) * (k as f32 / (m - 1) as f32)
    }
}

/// The node of table index `i` in a table of size `m` over `dom`, red fastest.
fn node_of_index(dom: &Domain, m: usize, i: usize) -> [f32; 3] {
    let (r, g, b) = (i % m, (i / m) % m, i / (m * m));
    let (lo, hi) = (dom.lo(), dom.hi());
    [
        node(lo[0], hi[0], r, m),
        node(lo[1], hi[1], g, m),
        node(lo[2], hi[2], b, m),
    ]
}

fn bits(v: [f32; 3]) -> [u32; 3] {
    v.map(f32::to_bits)
}

fn check(first: &Cube, then: &Cube, target: u16, interp: Interp) {
    let result = compose(first, then, target, interp);
    let again = compose(first, then, target, interp);
    assert_eq!(result, again, "two calls differed: size {target}");
    // `PartialEq` on floats says `-0.0 == 0.0`, so the bits are compared as well.
    if let (Ok(a), Ok(b)) = (&result, &again) {
        assert!(
            a.table()
                .iter()
                .zip(b.table())
                .all(|(x, y)| bits(*x) == bits(*y)),
            "two calls differed in bits: size {target}"
        );
    }

    if !(2..=256).contains(&target) {
        assert_eq!(
            result,
            Err(TableError::Size(SizeError::OutOfRange {
                size: u32::from(target),
                min: 2,
                max: 256,
            })),
            "an out-of-range size must give exactly the size error"
        );
        return;
    }

    let m = usize::from(target);
    let dom = input_domain(first);
    let sequential = |i: usize| {
        let at = node_of_index(&dom, m, i);
        then.eval(first.eval(at, interp), interp)
    };
    match result {
        Ok(out) => {
            assert_eq!(out.size(), target, "wrong size");
            assert_eq!(out.domain(), dom, "wrong domain");
            assert_eq!(out.table().len(), m * m * m, "wrong length");
            for (i, entry) in out.table().iter().enumerate() {
                assert_eq!(bits(*entry), bits(sequential(i)), "entry {i}");
            }
        }
        Err(TableError::NonFinite { index, channel }) => {
            for i in 0..=index {
                let v = sequential(i);
                if i < index {
                    assert!(v.iter().all(|c| c.is_finite()), "entry {i} is non-finite");
                } else {
                    let first_bad = v.iter().position(|c| !c.is_finite());
                    assert_eq!(
                        first_bad,
                        Some(usize::from(channel)),
                        "entry {index}: channel {channel} is not the first non-finite one"
                    );
                }
            }
        }
        Err(other) => panic!("unexpected error for size {target}: {other:?}"),
    }
}

fn fail(what: &str) -> ! {
    panic!("compare property failed: {what}");
}

/// Every field of a `Comparison` as bits.
fn comparison_bits(c: &Comparison) -> Vec<u32> {
    let mut out = Vec::new();
    out.extend(c.max.map(f32::to_bits));
    out.extend(c.p99.map(f32::to_bits));
    out.push(c.max_combined.to_bits());
    out.push(c.p99_combined.to_bits());
    out.extend(c.worst.map(f32::to_bits));
    out.push(c.samples);
    out
}

/// C1 to C5 for `compare` (SPEC-038) on the two decoded cubes.
fn check_compare(a: &Cube, b: &Cube, (samples, interp): CompareArgs) {
    let opts = CompareOptions {
        samples,
        interp,
        domain: None,
    };
    let forward = compare(a, b, &opts);
    let backward = compare(b, a, &opts);

    // C1.
    if !(2..=129).contains(&samples) {
        let want = Err(CompareError::Samples {
            samples,
            min: 2,
            max: 129,
        });
        if forward != want || backward != want {
            fail("C1 an out-of-range samples must give exactly the Samples error");
        }
        return;
    }
    let (forward, backward) = match (forward, backward) {
        (Ok(f), Ok(b)) => (f, b),
        (Err(CompareError::Domain(x)), Err(CompareError::Domain(y))) if x == y => return,
        _ => fail("C1 the two orders must both give Ok or the same Domain error"),
    };

    // C2. The hook flips one bit of `max[0]` of the second, so this must fire.
    let mut backward_bits = comparison_bits(&backward);
    if fault_name() == "compare" {
        backward_bits[0] ^= 1;
    }
    if comparison_bits(&forward) != backward_bits {
        fail("C2 compare(a, b) and compare(b, a) differ in bits");
    }

    // C3.
    for cube in [a, b] {
        match compare(cube, cube, &opts) {
            Ok(c) => {
                let zero = c.max.iter().chain(&c.p99).all(|v| v.to_bits() == 0)
                    && c.max_combined.to_bits() == 0
                    && c.p99_combined.to_bits() == 0;
                if !zero {
                    fail("C3 a cube against itself is not all zeros");
                }
            }
            Err(_) => fail("C3 a cube against itself must be Ok"),
        }
    }

    // C4.
    let n = u32::from(samples);
    if forward.samples != n * n * n {
        fail("C4 samples is not samples^3");
    }
    let figures = forward
        .max
        .iter()
        .chain(&forward.p99)
        .chain([&forward.max_combined, &forward.p99_combined]);
    if !figures.clone().all(|v| *v >= 0.0) {
        fail("C4 a figure is below 0 or NaN");
    }
    for (p, m) in forward.p99.iter().zip(&forward.max) {
        if p.total_cmp(m).is_gt() {
            fail("C4 a p99 is above its maximum");
        }
        if p.total_cmp(&forward.p99_combined).is_gt() {
            fail("C4 p99_combined is below a channel's p99");
        }
    }
    let largest = forward
        .max
        .iter()
        .fold(0.0_f32, |m, v| if v > &m { *v } else { m });
    if largest.to_bits() != forward.max_combined.to_bits() {
        fail("C4 max_combined is not the largest maximum");
    }

    // C5.
    match compare(a, b, &opts) {
        Ok(again) if comparison_bits(&again) == comparison_bits(&forward) => {}
        _ => fail("C5 two calls gave different bits"),
    }
}

fuzz_target!(|data: &[u8]| {
    fault();
    if let Some((first, then, target, interp, compare_args)) = decode(data) {
        check(&first, &then, target, interp);
        check_compare(&first, &then, compare_args);
    }
});
