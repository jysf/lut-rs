//! GPU table export (SPEC-022, DEC-008): RGBA `f32` and binary16 buffers of a 3D table.

use crate::error::F16Overflow;
use crate::model::Lut3d;
use alloc::vec::Vec;

impl Lut3d {
    /// Stub.
    pub fn to_rgba_f32(&self) -> Vec<f32> {
        Vec::new()
    }

    /// Stub.
    pub fn to_rgba_f16_bits(&self) -> Result<Vec<u16>, F16Overflow> {
        Ok(Vec::new())
    }

    /// Stub.
    pub fn to_rgba_f16_bits_saturating(&self) -> Vec<u16> {
        Vec::new()
    }
}

/// Stub.
#[allow(dead_code, reason = "stub until the exports call it")]
pub(crate) fn f32_to_f16_bits(_x: f32) -> u16 {
    0
}

/// The FNV-1a 64 digest of the binary16 result of every `f32` bit pattern, in order,
/// measured on hardware (clang `_Float16`, SPEC-022 design).
#[cfg(test)]
const F16_HARDWARE_DIGEST: u64 = 0;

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
