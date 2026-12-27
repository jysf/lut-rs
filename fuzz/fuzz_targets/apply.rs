//! Fuzz target: `Cube::apply_u16` and `Cube::apply_u8` on tables from `parse` and on tables
//! built from the bytes (SPEC-020). The properties:
//!
//! - **No panic**, on any bytes, layout, interpolation and strength, including buffer lengths
//!   that are not a multiple of the channels and per-pixel slices of the wrong length.
//! - **Determinism.** The same input twice gives the same bits (and the same result).
//! - **On `Ok`:** each output equals `Cube::apply_f32` on `v / max`, then the quantiser written
//!   here from the spec (not the library's), and every alpha sample is unchanged.
//! - **On `Err`:** the buffer is unchanged, and `apply_f32` refuses the same lengths with the
//!   same error.
//!
//! The cube is built as in the `eval` target: the first byte picks the mode (A, even: the bytes
//! go to `parse` in lenient mode; B, odd: a `Lut3d` of size 2 to 5, with an optional `Lut1d`
//! shaper, or that shaper alone as a 1D table, is built from them). The apply options come from the last bytes:
//!
//! - the last byte: bit 3 the interpolation, bits 4 and 5 (mod 3) the layout;
//! - the four bytes before it: a strength, from any `f32` bit pattern;
//! - the byte before those: bit 0 picks a per-pixel slice;
//! - the one before: the slice length is off by one when it is 0 or 1 (mod 8);
//! - the one before: the buffer is one sample too long when it is 0 (mod 8);
//! - the one before: the tiled mode (below) when it is 0 (mod 16), so about one input in 16, and
//!   the strided mode (below) when it is 1 (mod 16).
//!
//! The samples come from the bytes, `u8` and `u16` alike, with the two ends over-represented.
//!
//! **The tiled mode (SPEC-035).** `apply_u16` builds per-channel tables only for a buffer of at
//! least 2^18 pixels (`fast_u16::MIN_PIXELS`), and `-max_len=65536` gives at most about 10,900
//! `u16` pixels, so the table path is never reached by a decoded buffer. In the tiled mode, when
//! the decoded buffer and slice lengths are valid, the layout is forced to `Layout::Rgb` and the
//! `k` decoded pixels are repeated to exactly 262,144 pixels (pixel `i` is pixel `i mod k`, a
//! per-pixel slice repeated the same way). The property is that the result is `Ok` and each output
//! pixel `i` equals the reference output of pixel `i mod k`: `apply_f32` on the `k` pixels, then
//! the quantiser. It is `Rgb` because of DEC-014's `-malloc_limit_mb=2`: 262,144 four-sample
//! pixels are exactly 2,097,152 bytes, at the limit, while three samples (1,572,864 bytes) and
//! each table (at most 262,144 bytes) are well under it. The unit test
//! `min_pixels_reached_by_the_fuzz_tile` fails if the threshold is raised past 2^18.
//!
//! **The strided mode (SPEC-036).** When the byte that picks the tiled mode is 1 (mod 16) instead,
//! so about one input in 16 and never both, each sample type also runs `apply_u16_strided` or
//! `apply_u8_strided` on the decoded samples, with the layout, interpolation and uniform
//! strength above, and three more bytes counted from the end: `width` is 1 plus the byte
//! 10 places from the end (mod 16), the byte 11 places from the end gives `pad` (its low three
//! bits, so not always a multiple of the channels) and the error cases (bit 3: a stride one
//! sample short of a row; bit 4: one row more than the buffer holds). `stride` is `width *
//! channels + pad` and `height` is `(len + pad) / stride`, so the last row may be unpadded and
//! `height` may be 0. A per-pixel slice has `width * height` values, plus one or minus one as
//! the contiguous slice is. The properties: no panic; the expected result is computed here from
//! the rules (`checked_mul` and saturating arithmetic: the error, in the order `Stride`,
//! `RowsLength`, `StrengthLength`, with its fields, or the contiguous `apply_*` on each row's
//! slice with its slice of the strengths); on `Ok` the buffer equals it, padding and tail
//! included, and on `Err` the error equals it and the buffer is unchanged. A failed property
//! panics with a message starting `strided property failed:`.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lut_rs::{
    Apply, ApplyError, Body, Cube, Domain, Interp, Layout, Lut1d, Lut3d, ParseOptions, Rows,
    Strength, parse,
};
use std::sync::OnceLock;

/// The gate's test-only hook (`ci/gates-selftest.sh`), read once from `LUT_RS_FUZZ_FAULT`:
/// `panic` panics, `alloc` allocates and keeps 4 MiB, `apply` flips a bit of one `u16` output
/// before the properties are checked, `strided` flips the lowest bit of the first sample of the
/// first row after the strided call (the strided mode only), anything else does nothing. It
/// exists only in the targets.
fn fault_name() -> &'static str {
    static FAULT: OnceLock<String> = OnceLock::new();
    FAULT.get_or_init(|| std::env::var("LUT_RS_FUZZ_FAULT").unwrap_or_default())
}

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
    /// exponent bit is flipped.
    fn finite(&mut self) -> f32 {
        let bits = self.bits();
        if bits & 0x7F80_0000 == 0x7F80_0000 {
            f32::from_bits(bits ^ 0x4000_0000)
        } else {
            f32::from_bits(bits)
        }
    }

    /// A domain: the unit domain, or per channel two finite values in order. `None` if the
    /// constructor refuses it.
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

/// Mode B: a 3D table of size 2 to 5, optionally with a shaper, from the bytes; or, with flag
/// bits 0 and 1 both set, the shaper alone as a 1D table (SPEC-035: the only body whose `u16`
/// tables are used on every target, so the tiled mode reaches the tables off Apple too).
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
    if flags & 2 != 0 {
        return Some(Cube::new(Body::D1(shaper)));
    }
    Some(Cube::new(Body::Shaped { shaper, lut }))
}

/// The byte `back` places from the end (1 is the last), or 0 if there are fewer.
fn from_end(data: &[u8], back: usize) -> u8 {
    data.len()
        .checked_sub(back)
        .and_then(|i| data.get(i))
        .copied()
        .unwrap_or(0)
}

/// The spec's quantiser: `q = y * max`; NaN gives 0; `q <= 0` gives 0 (`-0.0` and `-inf`
/// too); `q >= max` gives `max` (`+inf` too); otherwise `(q + 0.5) as u32`.
fn quantise(y: f32, max: f32) -> u32 {
    let q = y * max;
    if q.is_nan() || q <= 0.0 {
        0
    } else if q >= max {
        max as u32
    } else {
        (q + 0.5) as u32
    }
}

/// The tiled mode's buffer, in pixels: the fast `u16` path's threshold, `fast_u16::MIN_PIXELS`.
const TILE_PIXELS: usize = 1 << 18;

/// An integer sample type under test.
trait Int: Copy + PartialEq + std::fmt::Debug {
    const MAX: f32;
    /// Sample `i` of the buffer, from the bytes, with the two ends over-represented.
    fn sample(data: &[u8], i: usize) -> Self;
    fn widen(self) -> u32;
    /// The sample with its lowest bit flipped (the gate self-test's `apply` fault).
    fn flipped(self) -> Self;
    fn apply(
        cube: &Cube,
        px: &mut [Self],
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError>;
    fn apply_strided(
        cube: &Cube,
        px: &mut [Self],
        rows: Rows,
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError>;
}

fn byte_at(data: &[u8], i: usize) -> u8 {
    data.get(i % data.len().max(1)).copied().unwrap_or(0)
}

impl Int for u8 {
    const MAX: f32 = 255.0;

    fn sample(data: &[u8], i: usize) -> u8 {
        let b = byte_at(data, i);
        match i % 7 {
            0 if b & 1 == 0 => 0,
            0 => 255,
            _ => b,
        }
    }

    fn widen(self) -> u32 {
        u32::from(self)
    }

    fn flipped(self) -> u8 {
        self ^ 1
    }

    fn apply(
        cube: &Cube,
        px: &mut [u8],
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        cube.apply_u8(px, layout, opts)
    }

    fn apply_strided(
        cube: &Cube,
        px: &mut [u8],
        rows: Rows,
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        cube.apply_u8_strided(px, rows, layout, opts)
    }
}

impl Int for u16 {
    const MAX: f32 = 65535.0;

    fn sample(data: &[u8], i: usize) -> u16 {
        let b = byte_at(data, i);
        match i % 7 {
            0 if b & 1 == 0 => 0,
            0 => 65535,
            _ => u16::from_le_bytes([b, byte_at(data, i.wrapping_mul(3).wrapping_add(1))]),
        }
    }

    fn widen(self) -> u32 {
        u32::from(self)
    }

    fn flipped(self) -> u16 {
        self ^ 1
    }

    fn apply(
        cube: &Cube,
        px: &mut [u16],
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        cube.apply_u16(px, layout, opts)
    }

    fn apply_strided(
        cube: &Cube,
        px: &mut [u16],
        rows: Rows,
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        cube.apply_u16_strided(px, rows, layout, opts)
    }
}

/// The properties for one sample type.
fn check_type<T: Int>(cube: &Cube, layout: Layout, opts: &Apply<'_>, input: &[T]) {
    let step = match layout {
        Layout::Rgb => 3,
        _ => 4,
    };
    let is_alpha = |j: usize| step == 4 && j % 4 == 3;

    let mut first = input.to_vec();
    let first_result = T::apply(cube, &mut first, layout, opts);
    let mut again = input.to_vec();
    let again_result = T::apply(cube, &mut again, layout, opts);
    assert!(
        first_result == again_result && first == again,
        "apply property failed: the same input gave different results"
    );

    // The hook of the gate self-test: one flipped output bit, which the properties must see.
    if fault_name() == "apply"
        && first_result.is_ok()
        && let Some(v) = first.first_mut()
    {
        *v = v.flipped();
    }

    match first_result {
        Err(e) => {
            assert!(
                first == input,
                "apply property failed: the buffer changed on an error"
            );
            // The f32 path refuses the same lengths with the same error.
            let mut f = vec![0.0f32; input.len()];
            assert_eq!(
                cube.apply_f32(&mut f, layout, opts),
                Err(e),
                "apply property failed: apply_f32 gave another error"
            );
        }
        Ok(()) => {
            let mut f: Vec<f32> = input
                .iter()
                .enumerate()
                .map(|(j, v)| {
                    if is_alpha(j) {
                        0.0
                    } else {
                        v.widen() as f32 / T::MAX
                    }
                })
                .collect();
            cube.apply_f32(&mut f, layout, opts)
                .expect("the integer path accepted a buffer apply_f32 refuses");
            for (j, (&y, (&before, &after))) in f.iter().zip(input.iter().zip(&first)).enumerate() {
                if is_alpha(j) {
                    assert!(
                        after == before,
                        "apply property failed: alpha sample {j} changed"
                    );
                } else {
                    let want = quantise(y, T::MAX);
                    assert!(
                        after.widen() == want,
                        "apply property failed: sample {j} is {} but apply_f32 then quantise gives {want}",
                        after.widen()
                    );
                }
            }
        }
    }
}

/// The per-pixel strengths decoded from the bytes: `count` of them.
fn per_pixel_slice(data: &[u8], count: usize) -> Vec<f32> {
    (0..count)
        .map(|i| {
            let b = byte_at(data, i * 4 + 11);
            if i % 3 == 0 {
                f32::from(b) / 255.0
            } else {
                f32::from_bits(u32::from_le_bytes([
                    b,
                    byte_at(data, i * 4 + 12),
                    byte_at(data, i * 4 + 13),
                    byte_at(data, i * 4 + 14),
                ]))
            }
        })
        .collect()
}

/// The tiled mode: the `k` decoded `Rgb` pixels repeated to `TILE_PIXELS`, through `apply_u16`.
fn check_tiled(cube: &Cube, interp: Interp, per_pixel: bool, uniform: f32, data: &[u8]) {
    let k = (data.len().min(3072) / 3).max(1);
    let input: Vec<u16> = (0..k * 3).map(|i| u16::sample(data, i)).collect();
    let slice = per_pixel_slice(data, k);
    let strength = if per_pixel {
        Strength::PerPixel(&slice)
    } else {
        Strength::Uniform(uniform)
    };
    // The reference: the k pixels through `apply_f32`, then the quantiser.
    let mut want: Vec<f32> = input.iter().map(|&v| f32::from(v) / <u16 as Int>::MAX).collect();
    cube.apply_f32(&mut want, Layout::Rgb, &Apply { interp, strength })
        .expect("apply_f32 refuses a buffer of whole pixels with a slice of one value per pixel");

    let mut tiled: Vec<u16> = input
        .iter()
        .copied()
        .cycle()
        .take(TILE_PIXELS * 3)
        .collect();
    let tiled_slice: Vec<f32> = slice.iter().copied().cycle().take(TILE_PIXELS).collect();
    let strength = if per_pixel {
        Strength::PerPixel(&tiled_slice)
    } else {
        Strength::Uniform(uniform)
    };
    let result = cube.apply_u16(&mut tiled, Layout::Rgb, &Apply { interp, strength });
    assert!(
        result.is_ok(),
        "tiled property failed: apply_u16 refused a valid tiled buffer: {result:?}"
    );
    for (i, (&got, &y)) in tiled.iter().zip(want.iter().cycle()).enumerate() {
        let wanted = quantise(y, <u16 as Int>::MAX);
        assert!(
            u32::from(got) == wanted,
            "tiled property failed: sample {i} is {got} but the reference of sample {} gives {wanted}",
            i % (k * 3)
        );
    }
}

/// The error the rules give for a strided call, computed here with its own `checked_mul` and
/// saturating arithmetic: `Stride`, then `RowsLength`, then `StrengthLength`.
fn strided_error(
    len: usize,
    rows: Rows,
    step: usize,
    per_pixel_len: Option<usize>,
) -> Option<ApplyError> {
    let Some(row) = rows.width.checked_mul(step) else {
        return Some(ApplyError::Stride {
            stride: rows.stride,
            row: usize::MAX,
        });
    };
    if rows.stride < row {
        return Some(ApplyError::Stride {
            stride: rows.stride,
            row,
        });
    }
    let needed = if rows.height == 0 {
        0
    } else {
        (rows.height - 1).saturating_mul(rows.stride).saturating_add(row)
    };
    if len < needed {
        return Some(ApplyError::RowsLength { len, needed });
    }
    let pixels = rows.width.saturating_mul(rows.height);
    match per_pixel_len {
        Some(found) if found != pixels => Some(ApplyError::StrengthLength { pixels, found }),
        _ => None,
    }
}

/// The strided mode for one sample type: the call, then the properties (see the module doc).
fn check_strided<T: Int>(cube: &Cube, layout: Layout, interp: Interp, data: &[u8], input: &[T]) {
    let step = match layout {
        Layout::Rgb => 3,
        _ => 4,
    };
    let width = 1 + usize::from(from_end(data, 10) % 16);
    let b = from_end(data, 11);
    let pad = usize::from(b % 8);
    let stride = width * step + pad;
    let height = (input.len() + pad) / stride;
    let rows = if b & 8 != 0 {
        // One sample short of a row.
        Rows {
            width,
            height,
            stride: stride - pad - 1,
        }
    } else if b & 16 != 0 {
        // One row more than the buffer holds, unless it happens to be long enough.
        Rows {
            width,
            height: height + 1,
            stride,
        }
    } else {
        Rows {
            width,
            height,
            stride,
        }
    };

    let per_pixel = from_end(data, 6) & 1 == 1;
    let slice_delta = from_end(data, 7) % 8;
    let count = match slice_delta {
        0 => width * height + 1,
        1 => (width * height).saturating_sub(1),
        _ => width * height,
    };
    let slice = per_pixel_slice(data, count);
    let uniform = f32::from_bits(u32::from_le_bytes([
        from_end(data, 5),
        from_end(data, 4),
        from_end(data, 3),
        from_end(data, 2),
    ]));
    let strength = if per_pixel {
        Strength::PerPixel(&slice)
    } else {
        Strength::Uniform(uniform)
    };

    let mut got = input.to_vec();
    let result = T::apply_strided(cube, &mut got, rows, layout, &Apply { interp, strength });

    // The hook of the gate self-test: one flipped bit of the first sample, which the properties
    // must see.
    if fault_name() == "strided"
        && let Some(v) = got.first_mut()
    {
        *v = v.flipped();
    }

    let per_pixel_len = per_pixel.then_some(slice.len());
    match strided_error(input.len(), rows, step, per_pixel_len) {
        Some(want) => {
            assert!(
                result == Err(want.clone()),
                "strided property failed: expected {want:?}, got {result:?}"
            );
            assert!(
                got == input,
                "strided property failed: the buffer changed on an error"
            );
        }
        None => {
            assert!(
                result == Ok(()),
                "strided property failed: refused a valid call: {result:?}"
            );
            // The contiguous form on each row's slice, with that row's strengths.
            let row = rows.width * step;
            let mut want = input.to_vec();
            for r in 0..rows.height {
                let from = r * rows.stride;
                let strength = if per_pixel {
                    Strength::PerPixel(&slice[r * rows.width..(r + 1) * rows.width])
                } else {
                    Strength::Uniform(uniform)
                };
                let opts = Apply { interp, strength };
                let part = &mut want[from..from + row];
                assert!(
                    T::apply(cube, part, layout, &opts) == Ok(()),
                    "strided property failed: the contiguous form refused row {r}"
                );
            }
            assert!(
                got == want,
                "strided property failed: the buffer is not the contiguous result row by row, with its padding and tail unchanged"
            );
        }
    }
}

/// The apply options and buffers from the last bytes and the middle ones, then the properties.
fn check_cube(cube: &Cube, data: &[u8]) {
    let last = from_end(data, 1);
    let interp = if (last >> 3) & 1 == 0 {
        Interp::Trilinear
    } else {
        Interp::Tetrahedral
    };
    let layout = match (last >> 4) % 3 {
        0 => Layout::Rgb,
        1 => Layout::Rgba,
        _ => Layout::Bgra,
    };
    let strength_bits = u32::from_le_bytes([
        from_end(data, 5),
        from_end(data, 4),
        from_end(data, 3),
        from_end(data, 2),
    ]);
    let per_pixel = from_end(data, 6) & 1 == 1;
    let slice_delta = from_end(data, 7) % 8;
    let long_by_one = from_end(data, 8) % 8 == 0;
    let tiled = from_end(data, 9) % 16 == 0;
    let strided = from_end(data, 9) % 16 == 1;

    let step = match layout {
        Layout::Rgb => 3,
        _ => 4,
    };
    let pixels = (data.len().min(3072) / step).max(1);
    let len = pixels * step + usize::from(long_by_one);

    let slice: Vec<f32> = {
        let count = match slice_delta {
            0 => pixels + 1,
            1 => pixels.saturating_sub(1),
            _ => pixels,
        };
        per_pixel_slice(data, count)
    };
    let strength = if per_pixel {
        Strength::PerPixel(&slice)
    } else {
        Strength::Uniform(f32::from_bits(strength_bits))
    };
    let opts = Apply { interp, strength };

    let in16: Vec<u16> = (0..len).map(|i| u16::sample(data, i)).collect();
    check_type::<u16>(cube, layout, &opts, &in16);
    // The tiled mode needs a valid buffer and, with a per-pixel slice, a slice of the right length.
    if tiled && !long_by_one && !(per_pixel && slice_delta < 2) {
        check_tiled(cube, interp, per_pixel, f32::from_bits(strength_bits), data);
    }
    if strided {
        check_strided::<u16>(cube, layout, interp, data, &in16);
    }
    let in8: Vec<u8> = (0..len).map(|i| u8::sample(data, i)).collect();
    check_type::<u8>(cube, layout, &opts, &in8);
    if strided {
        check_strided::<u8>(cube, layout, interp, data, &in8);
    }
}

fuzz_target!(|data: &[u8]| {
    fault();
    match data.first() {
        None => {}
        Some(first) if first % 2 == 0 => {
            if let Ok(parsed) = parse(data, &ParseOptions::default()) {
                check_cube(&parsed.cube, data);
            }
        }
        Some(_) => {
            if let Some(cube) = build(data) {
                check_cube(&cube, data);
            }
        }
    }
});
