//! Fuzz target: `Lut3d::resample` on tables built from the bytes (SPEC-031). The properties:
//! no panic; two calls give the same bits or the same error; a size outside 2 to 256 gives
//! exactly the size error; the table's own size gives a copy; on `Ok` the size and domain are the
//! right ones and every entry is the source's `eval` at its DEC-006 bake node; on
//! `Err(NonFinite { index, channel })` the `eval` at node `index` is non-finite in `channel` and
//! every earlier entry is finite; and `Err(Length)` never occurs.
//!
//! The bytes decode as the `eval` target's mode B does: a source table of size 2 to 5 through
//! `Lut3d::from_table` with any finite value and a decoded or unit domain. Then one byte picks
//! the target size (0, 1, 257, or 2 to 17) and one bit the interpolation. An input the
//! constructors refuse is skipped.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lut_rs::{Domain, Interp, Lut3d, SizeError, TableError};
use std::sync::OnceLock;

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

/// The source table, the target size and the interpolation, from the bytes.
fn decode(data: &[u8]) -> Option<(Lut3d, u16, Interp)> {
    let mut r = Reader { data, at: 0 };
    let size = 2 + u16::from(r.byte() % 4);
    let dom = r.domain()?;
    let n = usize::from(size);
    let mut table = Vec::with_capacity(n * n * n);
    for _ in 0..n * n * n {
        table.push([r.finite(), r.finite(), r.finite()]);
    }
    let lut = Lut3d::from_table(size, dom, table.into_boxed_slice()).ok()?;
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
    Some((lut, target, interp))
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

fn check(source: &Lut3d, target: u16, interp: Interp) {
    let first = source.resample(target, interp);
    let again = source.resample(target, interp);
    assert_eq!(first, again, "two calls differed: size {target}");
    // `PartialEq` on floats says `-0.0 == 0.0`, so the bits are compared as well.
    if let (Ok(a), Ok(b)) = (&first, &again) {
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
            first,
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
    match first {
        Ok(out) => {
            assert_eq!(out.size(), target, "wrong size");
            assert_eq!(out.domain(), source.domain(), "wrong domain");
            assert_eq!(out.table().len(), m * m * m, "wrong length");
            if target == source.size() {
                // The own size is a copy, whatever the interpolation.
                for (i, (a, b)) in out.table().iter().zip(source.table()).enumerate() {
                    assert_eq!(bits(*a), bits(*b), "copy differs at entry {i}");
                }
                return;
            }
            for (i, entry) in out.table().iter().enumerate() {
                let at = node_of_index(&source.domain(), m, i);
                let want = source.eval(at, interp);
                assert_eq!(bits(*entry), bits(want), "entry {i} at {at:?}");
            }
        }
        Err(TableError::NonFinite { index, channel }) => {
            assert_ne!(target, source.size(), "a copy cannot be non-finite");
            for i in 0..=index {
                let v = source.eval(node_of_index(&source.domain(), m, i), interp);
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

fuzz_target!(|data: &[u8]| {
    fault();
    if let Some((source, target, interp)) = decode(data) {
        check(&source, target, interp);
    }
});
