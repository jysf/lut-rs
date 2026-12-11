//! GPU table export (SPEC-022, DEC-008): RGBA `f32` and binary16 buffers of a 3D table, and the
//! round-to-nearest-even binary16 conversion they use.
//!
//! The conversion is written from the binary16 format definition (IEEE 754-2019, section 3.6:
//! precision 11, `emax` 15) and uses integer operations on `f32::to_bits` only: no float
//! arithmetic, no cast between float types and no `f16` type, so the bits are the same on every
//! target by construction (the `f16` primitive is not stable at the MSRV).

use crate::error::F16Overflow;
use crate::model::Lut3d;
use alloc::vec::Vec;

/// The `f32` bits of 1.0, the alpha of every texel.
const ALPHA_F32: f32 = 1.0;
/// The binary16 bits of 1.0.
const ALPHA_F16: u16 = 0x3C00;
/// The bits of the largest finite binary16 value, 65504.
const F16_MAX: u16 = 0x7BFF;
/// The `f32` bits of 65520, the smallest magnitude IEEE 754 rounds to infinity in binary16:
/// the midpoint between 65504 and the next step, 65536, which ties to the even (larger) one.
/// Values below it, down to 65504, round to 65504 and are in range.
const OVERFLOW_MAGNITUDE: u32 = 0x477F_F000;

impl Lut3d {
    /// The table as RGBA `f32`, for upload as a 3D texture or a storage buffer (DEC-008).
    ///
    /// The buffer holds `4 * N^3` values: entry `i` of [`table`](Lut3d::table) becomes values
    /// `4i` to `4i + 3`, which are red, green, blue and alpha 1.0. Red varies fastest, so the
    /// texel at `(r, g, b)` starts at `4 * (r + N*g + N*N*b)`. The values are copied bit for
    /// bit, so `-0.0` and subnormals survive. The domain is not exported: a shader maps its
    /// input with [`domain`](Lut3d::domain).
    ///
    /// # Addressing
    ///
    /// With `t = clamp((x - lo) / (hi - lo), 0, 1)` per channel (DEC-006):
    ///
    /// - **Unfiltered fetch (recommended).** Take the cell `i = min(floor(t * (N - 1)), N - 2)`
    ///   and the fraction `t * (N - 1) - i`, fetch the eight texels by integer index and
    ///   interpolate them with linear steps, red first, then green, then blue, as
    ///   [`Lut3d::eval`] does. A shader that does this agrees with the CPU path to
    ///   floating-point rounding.
    /// - **Hardware-filtered sampling.** Sample a texture of this buffer, with clamp-to-edge,
    ///   at `coord = t * (N - 1) / N + 1 / (2N)`, per channel: the first node sits at the
    ///   centre of the first texel and the last node at the centre of the last. Common GPUs
    ///   quantise the filter weights to about 8 bits, so this path cannot meet the parity
    ///   tolerance below, and only 16-bit float textures are guaranteed filterable. Use it
    ///   only where that is acceptable.
    ///
    /// The published CPU/GPU parity tolerance is `|a - b| / max(|b|, 0.1) <= 0.002`, with no NaN
    /// or infinity (DEC-008).
    ///
    /// A cube with a 1D shaper ([`Body::Shaped`](crate::Body)) exports its 3D table only: the
    /// shaper is not exported, a shader must apply it first, and v0.1 has no export for it.
    ///
    /// The buffer is `16 * N^3` bytes, 256 MiB at the largest size ([`Lut3d::MAX_SIZE`]).
    pub fn to_rgba_f32(&self) -> Vec<f32> {
        let table = self.table();
        let mut out = Vec::with_capacity(table.len().saturating_mul(4));
        for &[r, g, b] in table {
            out.extend_from_slice(&[r, g, b, ALPHA_F32]);
        }
        out
    }

    /// The table as RGBA binary16 bits (IEEE 754 half precision, each value as a `u16`), with
    /// the layout, alpha and addressing of [`to_rgba_f32`](Lut3d::to_rgba_f32) (DEC-008).
    ///
    /// Each value is rounded to the nearest binary16 value, ties to even, subnormals included;
    /// alpha is `0x3C00` (1.0). A value whose magnitude is 65520 or more would round to
    /// infinity, which the parity tolerance does not allow, so it is an error: the result is
    /// [`F16Overflow`] for the first such value in table order (lowest entry index, then lowest
    /// channel). Values between 65504 and 65520 round to 65504 and are not an error. Table
    /// entries are always finite, so NaN and infinity never reach the conversion. For a
    /// result that never fails, see
    /// [`to_rgba_f16_bits_saturating`](Lut3d::to_rgba_f16_bits_saturating).
    ///
    /// binary16 keeps 11 significant bits (relative rounding error at most 2^-11 for values of
    /// 2^-14 and above). That suits ordinary tables, but a table with large entries, where an
    /// output near zero comes from cancelling large corners, can exceed the 0.002 tolerance:
    /// the 3D table of the Resolve shaper corpus file, with entries from -2030 to 12, reaches
    /// 1.26e-2 at the test's sample points and at least 1.77e-2 under denser sampling. Use
    /// [`to_rgba_f32`](Lut3d::to_rgba_f32) for such tables. The error is bounded by
    /// `2^-11 * max|corner|` of the sampled cell, plus `2^-24`.
    pub fn to_rgba_f16_bits(&self) -> Result<Vec<u16>, F16Overflow> {
        let table = self.table();
        let mut out = Vec::with_capacity(table.len().saturating_mul(4));
        for (index, entry) in table.iter().enumerate() {
            let [r, g, b] = *entry;
            for (channel, value) in [(0_u8, r), (1, g), (2, b)] {
                if value.to_bits() & 0x7FFF_FFFF >= OVERFLOW_MAGNITUDE {
                    return Err(F16Overflow {
                        index,
                        channel,
                        value,
                    });
                }
            }
            out.extend_from_slice(&[
                f32_to_f16_bits(r),
                f32_to_f16_bits(g),
                f32_to_f16_bits(b),
                ALPHA_F16,
            ]);
        }
        Ok(out)
    }

    /// Like [`to_rgba_f16_bits`](Lut3d::to_rgba_f16_bits), but a value that would overflow
    /// becomes `0x7BFF` or `0xFBFF` (plus or minus 65504) instead of an error (DEC-008).
    ///
    /// Where the erroring export succeeds, the bits are identical. Saturation loses data
    /// silently: choose it only when a clipped table is acceptable. The result never holds
    /// an infinity or a NaN.
    pub fn to_rgba_f16_bits_saturating(&self) -> Vec<u16> {
        let table = self.table();
        let mut out = Vec::with_capacity(table.len().saturating_mul(4));
        for &[r, g, b] in table {
            out.extend_from_slice(&[
                saturate(f32_to_f16_bits(r)),
                saturate(f32_to_f16_bits(g)),
                saturate(f32_to_f16_bits(b)),
                ALPHA_F16,
            ]);
        }
        out
    }
}

/// Turns an infinity into the largest finite value of its sign. Table entries are finite, so
/// an infinity here can only come from overflow.
fn saturate(bits: u16) -> u16 {
    if bits & 0x7FFF == 0x7C00 {
        (bits & 0x8000) | F16_MAX
    } else {
        bits
    }
}

/// Converts an `f32` to binary16 bits, rounding to nearest with ties to even.
///
/// - A magnitude below the smallest subnormal's rounding threshold (2^-25, a tie that goes to
///   even, zero) gives a zero; one above it gives the smallest subnormal or more. The sign
///   is kept, `-0.0` included.
/// - A magnitude of 65520 or more, and infinity, give infinity.
/// - NaN gives `sign | 0x7E00 | (mantissa >> 13)`: the quiet bit is set and the top ten payload
///   bits are kept. (Intel's `VCVTPS2PH` and Arm's `FCVT` follow the same rule.)
#[allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    reason = "every operand's range is fixed by the branch it is in, noted beside each step; \
              the casts keep at most 16 bits"
)]
pub(crate) fn f32_to_f16_bits(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let magnitude = bits & 0x7FFF_FFFF;
    if magnitude > 0x7F80_0000 {
        // NaN: quiet bit set, top ten payload bits kept (the shifted value is at most 0x3FF).
        return sign | 0x7E00 | ((magnitude & 0x007F_FFFF) >> 13) as u16;
    }
    if magnitude >= OVERFLOW_MAGNITUDE {
        // Infinity, and every finite value that rounds to it.
        return sign | 0x7C00;
    }
    if magnitude >= 0x3880_0000 {
        // A binary16 normal number: 2^-14 and above. Re-bias the exponent by 127 - 15 = 112
        // (the subtraction cannot underflow: `magnitude` is at least 113 << 23), keep the top
        // ten mantissa bits and round on the thirteen dropped ones. A round-up that carries out
        // of the mantissa increments the exponent, which is the correct next value; below
        // 65520 it cannot carry into infinity.
        let rebased = magnitude - (112 << 23);
        let kept = rebased >> 13;
        let dropped = rebased & 0x1FFF;
        let up = dropped > 0x1000 || (dropped == 0x1000 && kept & 1 == 1);
        return sign | (kept + u32::from(up)) as u16;
    }
    // Below 2^-14: a binary16 subnormal (a multiple of 2^-24) or zero.
    let exponent = magnitude >> 23;
    if exponent < 102 {
        // Below 2^-25, so under half of the smallest subnormal. (An `f32` subnormal has
        // exponent field 0.)
        return sign;
    }
    // The 24-bit significand, scaled so that one unit of the result is one step of 2^-24: the
    // value is `significand * 2^(exponent - 150)`, so shift right by `126 - exponent`, which is
    // 14 to 24 for exponent fields 112 down to 102.
    let significand = (magnitude & 0x007F_FFFF) | 0x0080_0000;
    let shift = 126 - exponent;
    let kept = significand >> shift;
    let dropped = significand & ((1 << shift) - 1);
    let half = 1 << (shift - 1);
    let up = dropped > half || (dropped == half && kept & 1 == 1);
    // `kept` is at most 0x3FF; a round-up to 0x400 is the smallest normal number, also correct.
    sign | (kept + u32::from(up)) as u16
}

/// The FNV-1a 64 digest of the binary16 result of every `f32` bit pattern, `0x00000000` to
/// `0xFFFFFFFF` in order, as little-endian bytes. Measured on hardware at design time and
/// reproduced on the build host with clang's `_Float16`, which compiles to the `FCVT`
/// instruction (SPEC-022, `docs/provenance.md`).
#[cfg(test)]
const F16_HARDWARE_DIGEST: u64 = 0xE063_384D_A55E_2325;

#[cfg(test)]
#[allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_lossless,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test code over fixed-size inputs"
)]
mod tests {
    extern crate std;

    use super::{F16_HARDWARE_DIGEST, f32_to_f16_bits};
    use alloc::vec::Vec;
    use core::sync::atomic::{AtomicU32, Ordering};
    use std::thread;

    /// Every row of SPEC-022's "IEEE vectors" table (and the negatives of a few): the `f32`
    /// bits and the binary16 bits the hardware conversion gives (measured at design time with
    /// clang's `_Float16`).
    const VECTORS: [(u32, u16); 40] = [
        (0x0000_0000, 0x0000),
        (0x8000_0000, 0x8000),
        (0x3F80_0000, 0x3C00),
        (0xBF80_0000, 0xBC00),
        (0xC000_0000, 0xC000),
        (0x477F_E000, 0x7BFF),
        (0xC77F_E000, 0xFBFF),
        (0x477F_EFFF, 0x7BFF),
        (0xC77F_EFFF, 0xFBFF),
        (0x477F_F000, 0x7C00),
        (0xC77F_F000, 0xFC00),
        (0x3880_0000, 0x0400),
        (0x387F_E000, 0x0400),
        (0x387F_C000, 0x03FF),
        (0x3380_0000, 0x0001),
        (0x3300_0000, 0x0000),
        (0x3300_0001, 0x0001),
        (0xB300_0001, 0x8001),
        (0x33C0_0000, 0x0002),
        (0x0000_0001, 0x0000),
        (0x8000_0001, 0x8000),
        (0x3F80_1000, 0x3C00),
        (0x3F80_1001, 0x3C01),
        (0x3F80_3000, 0x3C02),
        (0x44FF_F000, 0x6800),
        (0x4500_1000, 0x6800),
        (0x4500_3000, 0x6802),
        (0x3EAA_AAAB, 0x3555),
        (0x3DCC_CCCD, 0x2E66),
        (0x7F80_0000, 0x7C00),
        (0xFF80_0000, 0xFC00),
        (0x7FC0_0000, 0x7E00),
        (0xFFC0_0000, 0xFE00),
        (0x7F80_0001, 0x7E00),
        (0xFF80_0001, 0xFE00),
        (0x7FA0_0000, 0x7F00),
        (0x7FFF_FFFF, 0x7FFF),
        (0xFFFF_FFFF, 0xFFFF),
        (0x477F_E001, 0x7BFF),
        (0x3F80_0001, 0x3C00),
    ];

    /// `2^k` for `k` in the normal `f64` range, built from the bits so that it is exact.
    fn pow2(k: i32) -> f64 {
        f64::from_bits(((k + 1023) as u64) << 52)
    }

    /// The value of a binary16 bit pattern as an `f64`, from the format's definition: a
    /// subnormal is `m * 2^-24`, a normal number is `(1 + m / 1024) * 2^(e - 15)`.
    fn decode(h: u16) -> f64 {
        let e = i32::from((h >> 10) & 0x1F);
        let m = f64::from(h & 0x3FF);
        let magnitude = match e {
            0 => m * pow2(-24),
            31 => {
                if m == 0.0 {
                    f64::INFINITY
                } else {
                    f64::NAN
                }
            }
            _ => (1.0 + m / 1024.0) * pow2(e - 15),
        };
        if h & 0x8000 != 0 {
            -magnitude
        } else {
            magnitude
        }
    }

    /// The independent reference: the finite binary16 values nearest `x` found by comparing
    /// exact `f64` distances, the even one at a tie. It shares no code with
    /// `f32_to_f16_bits`. A cursor makes a sweep in order cheap: it only moves forward while
    /// the input does, and searches again when the input goes back.
    struct Reference {
        /// The magnitudes of the finite binary16 patterns `0x0000..=0x7BFF`, ascending.
        magnitudes: Vec<f64>,
        cursor: usize,
    }

    impl Reference {
        fn new() -> Reference {
            Reference {
                magnitudes: (0..=0x7BFF_u16).map(decode).collect(),
                cursor: 0,
            }
        }

        /// The largest index whose magnitude is at most `a`.
        fn floor_index(&mut self, a: f64) -> usize {
            if self.magnitudes[self.cursor] > a {
                let (mut lo, mut hi) = (0, self.magnitudes.len() - 1);
                while lo < hi {
                    let mid = (lo + hi).div_ceil(2);
                    if self.magnitudes[mid] <= a {
                        lo = mid;
                    } else {
                        hi = mid - 1;
                    }
                }
                self.cursor = lo;
            }
            while self.cursor + 1 < self.magnitudes.len() && self.magnitudes[self.cursor + 1] <= a {
                self.cursor += 1;
            }
            self.cursor
        }

        fn convert(&mut self, x: f32) -> u16 {
            let bits = x.to_bits();
            let sign = ((bits >> 16) & 0x8000) as u16;
            if x.is_nan() {
                return sign | 0x7E00 | ((bits & 0x007F_FFFF) >> 13) as u16;
            }
            // Exact: every `f32` is an `f64`.
            let a = f64::from(x).abs();
            if a >= 65520.0 {
                return sign | 0x7C00;
            }
            let below = self.floor_index(a);
            let above = below + 1;
            let above_value = if below == 0x7BFF {
                65536.0
            } else {
                self.magnitudes[above]
            };
            // Near a tie both distances are exact (Sterbenz); far from one a rounded
            // distance still orders the two correctly.
            let d_below = a - self.magnitudes[below];
            let d_above = above_value - a;
            let pick_above = if d_below < d_above {
                false
            } else if d_below > d_above {
                true
            } else {
                below % 2 == 1
            };
            let magnitude = if pick_above { above } else { below };
            sign | magnitude as u16
        }
    }

    fn convert(bits: u32) -> u16 {
        f32_to_f16_bits(f32::from_bits(bits))
    }

    #[test]
    fn f16_ieee_vectors() {
        let mut reference = Reference::new();
        for (bits, expected) in VECTORS {
            assert_eq!(
                convert(bits),
                expected,
                "conversion of {bits:#010x}: got {:#06x}",
                convert(bits)
            );
            assert_eq!(
                reference.convert(f32::from_bits(bits)),
                expected,
                "reference for {bits:#010x}"
            );
        }
    }

    /// The reference alone, so that a wrong reference cannot pass beside a conversion that is
    /// wrong in the same way.
    #[test]
    fn f16_reference_matches_vectors() {
        for (bits, expected) in VECTORS {
            let got = Reference::new().convert(f32::from_bits(bits));
            assert_eq!(got, expected, "reference for {bits:#010x}: {got:#06x}");
        }
    }

    #[test]
    fn f16_sampled_patterns() {
        let mut reference = Reference::new();
        let mut checked = 0_u32;
        let mut bits = 0_u32;
        loop {
            let expected = reference.convert(f32::from_bits(bits));
            assert_eq!(
                convert(bits),
                expected,
                "pattern {bits:#010x}: got {:#06x}",
                convert(bits)
            );
            checked += 1;
            match bits.checked_add(4099) {
                Some(next) => bits = next,
                None => break,
            }
        }
        assert_eq!(checked, 1_047_809);
    }

    /// Every binary16 pattern, decoded and converted back, comes back as itself. A NaN comes
    /// back as a NaN of the same sign (a signalling one is quietened).
    #[test]
    fn f16_decode_roundtrip() {
        for h in 0..=u16::MAX {
            let exponent = (h >> 10) & 0x1F;
            let mantissa = h & 0x3FF;
            if exponent == 0x1F && mantissa != 0 {
                let widened =
                    (u32::from(h & 0x8000) << 16) | 0x7F80_0000 | (u32::from(mantissa) << 13);
                let back = convert(widened);
                assert_eq!(back & 0x8000, h & 0x8000, "NaN sign of {h:#06x}");
                assert_eq!(back & 0x7C00, 0x7C00, "NaN exponent of {h:#06x}");
                assert_ne!(back & 0x3FF, 0, "NaN payload of {h:#06x}");
            } else {
                let x = decode(h) as f32;
                assert_eq!(convert(x.to_bits()), h, "round trip of {h:#06x}");
            }
        }
    }

    const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;

    /// Every `f32` pattern against the reference, and the FNV-1a digest of all 2^32 results
    /// (little-endian bytes, patterns in order) against the hardware's. Release only: the
    /// debug build is too slow, and `ci/gates.sh test` runs it.
    #[test]
    #[cfg_attr(debug_assertions, ignore = "release only: ci/gates.sh test runs it")]
    fn f16_exhaustive() {
        // The checks run on every core, over chunks of the magnitude space; the digest is one
        // sequential chain on its own thread.
        const CHUNK: u32 = 1 << 24;
        let next = AtomicU32::new(0);
        let workers = thread::available_parallelism().map_or(1, usize::from);
        let digest = thread::scope(|scope| {
            let chain = scope.spawn(|| {
                let mut hash = FNV_OFFSET;
                for bits in 0..=u32::MAX {
                    let [low, high] = convert(bits).to_le_bytes();
                    hash = (hash ^ u64::from(low)).wrapping_mul(FNV_PRIME);
                    hash = (hash ^ u64::from(high)).wrapping_mul(FNV_PRIME);
                }
                hash
            });
            let mut checks = Vec::new();
            for _ in 0..workers {
                checks.push(scope.spawn(|| {
                    let mut reference = Reference::new();
                    loop {
                        let chunk = next.fetch_add(1, Ordering::Relaxed);
                        if chunk >= 0x8000_0000 / CHUNK {
                            return;
                        }
                        for magnitude in (chunk * CHUNK)..((chunk + 1) * CHUNK) {
                            let expected = reference.convert(f32::from_bits(magnitude));
                            assert_eq!(convert(magnitude), expected, "pattern {magnitude:#010x}");
                            let negative = magnitude | 0x8000_0000;
                            assert_eq!(
                                convert(negative),
                                expected | 0x8000,
                                "pattern {negative:#010x}"
                            );
                        }
                    }
                }));
            }
            for check in checks {
                check.join().expect("a worker found a mismatch");
            }
            chain.join().expect("the digest thread finished")
        });
        assert_eq!(digest, F16_HARDWARE_DIGEST, "digest {digest:#018x}");
    }
}
