//! Fuzz target: `lut_from_hald` on a level, a pixel count and pixel values built from the bytes
//! (SPEC-033). The properties: no panic; two calls give the same bits or the same error; a level
//! outside 2 to 16 gives exactly `Level { level, min: 2, max: 16 }`; otherwise a count other than
//! `level^6` gives exactly `Length { expected: level^6, found: count }`; otherwise the first
//! non-finite value (the target's own scan, pixel order then channel order) gives exactly
//! `NonFinite { index, channel }`; otherwise `Ok` with size `level^2`, the unit domain and every
//! entry's bits equal to its pixel's.
//!
//! The bytes decode as: one byte for the level (0 to 17, 255, 256 or 65535); one byte for the
//! count mode (exactly `level^6`, one fewer, one more, zero, or a count of 0 to 4,096 from two
//! more bytes; the first three only for levels 2 to 7, else the next mode); one flag byte whose low
//! bit replaces every non-finite value by 0.5 (so `Ok` is reached often); the rest as
//! little-endian `f32` words, cycled to fill the count (0.0 if there are none).
//!
//! The gate's `-malloc_limit_mb=2` allows an exact pixel count only up to level 7 (117,649
//! pixels). Levels 8 to 16 appear with wrong counts only, so an implementation that allocates the
//! table before the count check crashes the target there.
#![no_main]

use libfuzzer_sys::fuzz_target;
use lut_rs::{Domain, HaldError, lut_from_hald};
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
}

/// The levels the target tries: 0 to 17, then 255, 256 and 65535.
fn level_from(b: u8) -> u16 {
    match b % 21 {
        k @ 0..=17 => u16::from(k),
        18 => 255,
        19 => 256,
        _ => 65535,
    }
}

/// The level, the pixels and the exact count the level asks for (zero outside 2 to 16).
fn decode(data: &[u8]) -> (u16, Vec<[f32; 3]>) {
    let mut r = Reader { data, at: 0 };
    let level = level_from(r.byte());
    let exact = if (2..=16).contains(&level) {
        usize::from(level).pow(6)
    } else {
        0
    };
    // The exact-count modes only where the pixels fit the gate's allocation limit.
    let fits = (2..=7).contains(&level);
    let mut mode = r.byte() % 5;
    while mode <= 2 && !fits {
        mode += 1;
    }
    let count = match mode {
        0 => exact,
        1 => exact - 1,
        2 => exact + 1,
        3 => 0,
        _ => {
            let n = u16::from_le_bytes([r.byte(), r.byte()]);
            usize::from(n % 4097)
        }
    };
    let replace = r.byte() & 1 == 1;
    let words: Vec<f32> = data
        .get(r.at..)
        .unwrap_or(&[])
        .chunks_exact(4)
        .map(|w| f32::from_le_bytes([w[0], w[1], w[2], w[3]]))
        .map(|v| if replace && !v.is_finite() { 0.5 } else { v })
        .collect();
    let word = |k: usize| {
        if words.is_empty() {
            0.0
        } else {
            words[k % words.len()]
        }
    };
    let pixels = (0..count)
        .map(|i| [word(3 * i), word(3 * i + 1), word(3 * i + 2)])
        .collect();
    (level, pixels)
}

fn bits(v: [f32; 3]) -> [u32; 3] {
    v.map(f32::to_bits)
}

fn check(level: u16, pixels: &[[f32; 3]]) {
    let result = lut_from_hald(level, pixels);
    let again = lut_from_hald(level, pixels);
    assert_eq!(result, again, "two calls differed: level {level}");
    // `PartialEq` on floats says `-0.0 == 0.0`, so the bits are compared as well.
    if let (Ok(a), Ok(b)) = (&result, &again) {
        assert!(
            a.table()
                .iter()
                .zip(b.table())
                .all(|(x, y)| bits(*x) == bits(*y)),
            "two calls differed in bits: level {level}"
        );
    }

    if !(2..=16).contains(&level) {
        assert_eq!(
            result,
            Err(HaldError::Level {
                level,
                min: 2,
                max: 16
            }),
            "an out-of-range level must give exactly the level error"
        );
        return;
    }
    let expected = usize::from(level).pow(6);
    if pixels.len() != expected {
        assert_eq!(
            result,
            Err(HaldError::Length {
                expected,
                found: pixels.len()
            }),
            "a wrong count must give exactly the length error"
        );
        return;
    }
    let first_bad = pixels.iter().enumerate().find_map(|(index, p)| {
        p.iter()
            .position(|v| !v.is_finite())
            .map(|channel| (index, channel as u8))
    });
    match (result, first_bad) {
        (Err(err), Some((index, channel))) => {
            assert_eq!(err, HaldError::NonFinite { index, channel });
        }
        (Ok(lut), None) => {
            let size = usize::from(level) * usize::from(level);
            assert_eq!(usize::from(lut.size()), size, "wrong size");
            assert_eq!(lut.domain(), Domain::UNIT, "wrong domain");
            assert_eq!(lut.table().len(), pixels.len(), "wrong length");
            for (i, (entry, pixel)) in lut.table().iter().zip(pixels).enumerate() {
                assert_eq!(bits(*entry), bits(*pixel), "entry {i}");
            }
        }
        (other, bad) => panic!("level {level}: got {other:?}, first non-finite is {bad:?}"),
    }
}

fuzz_target!(|data: &[u8]| {
    fault();
    let (level, pixels) = decode(data);
    check(level, &pixels);
});
