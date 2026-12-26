//! `Cube::apply_u16` and `Cube::apply_u8` (SPEC-020): bit-equal to `apply_f32` on `v / max`
//! followed by the quantiser, the rounding rule, saturation, the strength ends, alpha, BGRA
//! order, the checks and their order, and one cross-platform digest.
//!
//! The reference is written here from the spec, never by calling the library's quantiser: for
//! each colour sample `v` and `max` = 65535.0 or 255.0, `x = v as f32 / max` (a division), the
//! pixel goes through `Cube::apply_f32` (the clamp, the exact ends and the literal blend, which
//! SPEC-019 pins), and each result `y` becomes `q = y * max`; NaN gives 0; `q <= 0` gives 0
//! (`-0.0` and `-inf` too); `q >= max` gives `max` (`+inf` too); otherwise `(q + 0.5) as u32`.
//! Alpha is expected unchanged.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::cast_lossless,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::type_complexity,
    reason = "test code over small, fixed-size inputs"
)]

use lut_rs::{Apply, ApplyError, Body, Cube, Domain, Interp, Layout, Lut1d, Lut3d, Strength};

const TRI: Interp = Interp::Trilinear;
const TET: Interp = Interp::Tetrahedral;
const LAYOUTS: [Layout; 3] = [Layout::Rgb, Layout::Rgba, Layout::Bgra];

// ---- helpers ---------------------------------------------------------------------------

/// The test's own pseudo-random generator: xorshift64, seeded with a literal.
struct XorShift(u64);

impl XorShift {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// A `u16` colour sample: mostly uniform, one in four near an end or a power of two.
    fn sample_u16(&mut self) -> u32 {
        let r = self.next_u64();
        if r >> 62 == 0 {
            let edges = [0, 1, 2, 255, 256, 32767, 32768, 65533, 65534, 65535];
            edges[((r >> 8) % edges.len() as u64) as usize]
        } else {
            ((r >> 20) & 0xFFFF) as u32
        }
    }
}

fn domain(lo: [f32; 3], hi: [f32; 3]) -> Domain {
    Domain::new(lo, hi).expect("test domain is valid")
}

fn lut3(n: u32, dom: Domain, mut f: impl FnMut(u32, u32, u32) -> [f32; 3]) -> Lut3d {
    let mut table = Vec::new();
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                table.push(f(r, g, b));
            }
        }
    }
    Lut3d::from_table(n as u16, dom, table.into_boxed_slice()).expect("test table is valid")
}

/// A table whose three output channels differ, depend on all three indices, are not
/// monotone, and include negative values.
fn nonsep_lut(n: u32, dom: Domain) -> Lut3d {
    let d = (n - 1) as f32;
    lut3(n, dom, |r, g, b| {
        [
            ((r * 7 + g * 3 + b) % n) as f32 / d,
            0.5 - ((b * 5 + r) % n) as f32 / d,
            ((g * 11 + b * 2) % n) as f32 / d,
        ]
    })
}

/// Entries outside [0, 1] of both signs, and zeros of both signs, so a clamp of the output
/// shows.
fn wild_lut() -> Lut3d {
    lut3(3, Domain::UNIT, |r, g, b| {
        let k = (r + 3 * g + 9 * b) as f32;
        [
            if (r + g) % 2 == 0 { -0.0 } else { 1.0 + k },
            if (g + b) % 2 == 0 { -1.5 - k } else { 0.0 },
            k * 0.125 - 1.0,
        ]
    })
}

fn d1_table() -> Vec<[f32; 3]> {
    vec![
        [-0.5, 1.5, 0.25],
        [0.25, 0.75, -0.25],
        [0.5, -0.5, 1.75],
        [1.25, 0.125, 0.5],
        [1.5, 0.625, -1.0],
    ]
}

fn d1_cube() -> Cube {
    let lut = Lut1d::from_table(5, Domain::UNIT, d1_table().into_boxed_slice()).unwrap();
    Cube::new(Body::D1(lut))
}

fn shaped_cube() -> Cube {
    Cube::new(Body::Shaped {
        shaper: Lut1d::from_table(5, Domain::UNIT, d1_table().into_boxed_slice()).unwrap(),
        lut: nonsep_lut(5, Domain::UNIT),
    })
}

/// Every body kind, a table with out-of-range entries and a per-channel domain.
fn cubes() -> Vec<Cube> {
    vec![
        Cube::new(Body::D3(nonsep_lut(5, Domain::UNIT))),
        Cube::new(Body::D3(wild_lut())),
        Cube::new(Body::D3(nonsep_lut(
            4,
            domain([0.0, -1.0, 10.0], [1.0, 1.0, 20.0]),
        ))),
        Cube::new(Body::D3(Lut3d::identity(17).unwrap())),
        d1_cube(),
        shaped_cube(),
    ]
}

fn opts(interp: Interp, strength: Strength<'_>) -> Apply<'_> {
    Apply { interp, strength }
}

fn samples_per_pixel(layout: Layout) -> usize {
    match layout {
        Layout::Rgb => 3,
        _ => 4,
    }
}

/// An integer sample type under test.
trait Int: Copy + PartialEq + core::fmt::Debug {
    const MAX: f32;
    fn from_u32(v: u32) -> Self;
    fn to_u32(self) -> u32;
    fn apply(cube: &Cube, px: &mut [Self], layout: Layout, o: &Apply<'_>)
    -> Result<(), ApplyError>;
}

impl Int for u8 {
    const MAX: f32 = 255.0;
    fn from_u32(v: u32) -> u8 {
        u8::try_from(v).unwrap()
    }
    fn to_u32(self) -> u32 {
        u32::from(self)
    }
    fn apply(cube: &Cube, px: &mut [u8], layout: Layout, o: &Apply<'_>) -> Result<(), ApplyError> {
        cube.apply_u8(px, layout, o)
    }
}

impl Int for u16 {
    const MAX: f32 = 65535.0;
    fn from_u32(v: u32) -> u16 {
        u16::try_from(v).unwrap()
    }
    fn to_u32(self) -> u32 {
        u32::from(self)
    }
    fn apply(cube: &Cube, px: &mut [u16], layout: Layout, o: &Apply<'_>) -> Result<(), ApplyError> {
        cube.apply_u16(px, layout, o)
    }
}

/// The reference quantiser, from the spec's text.
fn ref_quantise(y: f32, max: f32) -> u32 {
    let q = y * max;
    // NaN and everything not above 0 (`-0.0` and `-inf` too) give 0.
    if q.is_nan() || q <= 0.0 {
        0
    } else if q >= max {
        max as u32
    } else {
        (q + 0.5) as u32
    }
}

/// An interleaved integer buffer: each pixel's colour in the layout's order, then (for
/// four-sample layouts) `alpha(i)`.
fn pack<T: Int>(layout: Layout, pixels: &[[u32; 3]], alpha: &dyn Fn(usize) -> u32) -> Vec<T> {
    let mut buf = Vec::new();
    for (i, &[r, g, b]) in pixels.iter().enumerate() {
        let a = alpha(i);
        let sample = match layout {
            Layout::Rgb => vec![r, g, b],
            Layout::Rgba => vec![r, g, b, a],
            Layout::Bgra => vec![b, g, r, a],
            _ => panic!("unknown layout"),
        };
        buf.extend(sample.into_iter().map(T::from_u32));
    }
    buf
}

fn widen<T: Int>(buf: &[T]) -> Vec<u32> {
    buf.iter().map(|v| v.to_u32()).collect()
}

/// `apply_f32` on `v / max`, then the reference quantiser; alpha as it came in.
fn expected<T: Int>(
    cube: &Cube,
    layout: Layout,
    interp: Interp,
    strength: Strength<'_>,
    input: &[T],
) -> Vec<u32> {
    let step = samples_per_pixel(layout);
    let max = T::MAX;
    let is_alpha = |j: usize| step == 4 && j % 4 == 3;
    let mut f: Vec<f32> = input
        .iter()
        .enumerate()
        .map(|(j, v)| {
            if is_alpha(j) {
                0.0
            } else {
                v.to_u32() as f32 / max
            }
        })
        .collect();
    cube.apply_f32(&mut f, layout, &opts(interp, strength))
        .unwrap();
    f.iter()
        .enumerate()
        .map(|(j, &y)| {
            if is_alpha(j) {
                input[j].to_u32()
            } else {
                ref_quantise(y, max)
            }
        })
        .collect()
}

/// Applies with the library and compares every sample with `expected`.
fn check_equal<T: Int>(
    cube: &Cube,
    layout: Layout,
    interp: Interp,
    strength: Strength<'_>,
    input: &[T],
    what: &str,
) {
    let want = expected::<T>(cube, layout, interp, strength, input);
    let mut got = input.to_vec();
    T::apply(cube, &mut got, layout, &opts(interp, strength)).unwrap();
    let got = widen(&got);
    if got != want {
        let j = got.iter().zip(&want).position(|(a, b)| a != b).unwrap();
        let step = samples_per_pixel(layout);
        panic!(
            "{what}: {layout:?} {interp:?} pixel {} sample {} gave {} wanted {} (input {:?})",
            j / step,
            j % step,
            got[j],
            want[j],
            widen(&input[(j / step) * step..(j / step + 1) * step]),
        );
    }
}

/// The per-pixel strength cycle: NaN, -1 and 2 among the usual values.
fn per_pixel_cycle(n: usize) -> Vec<f32> {
    let cycle = [f32::NAN, -1.0, 0.0, 0.25, 0.5, 1.0, 2.0, 0.9];
    (0..n).map(|i| cycle[i % cycle.len()]).collect()
}

/// The whole matrix on one pixel set: every cube, layout, interpolation and the four
/// strengths (0, 0.37, 1 and per pixel).
fn run_matrix<T: Int>(pixels: &[[u32; 3]], alpha: &dyn Fn(usize) -> u32, what: &str) -> usize {
    let slice = per_pixel_cycle(pixels.len());
    let mut total = 0;
    for cube in &cubes() {
        for layout in LAYOUTS {
            let input = pack::<T>(layout, pixels, alpha);
            for interp in [TRI, TET] {
                for strength in [
                    Strength::Uniform(0.0),
                    Strength::Uniform(0.37),
                    Strength::Uniform(1.0),
                    Strength::PerPixel(&slice),
                ] {
                    check_equal::<T>(cube, layout, interp, strength, &input, what);
                    total += pixels.len();
                }
            }
        }
    }
    total
}

// ---- bit equality ------------------------------------------------------------------------

#[test]
fn apply_u8_equals_f32_then_quantise_all_values() {
    // Every u8 value in every channel position, the other two channels carrying other values.
    let mut pixels = Vec::new();
    for pos in 0..3usize {
        for v in 0..=255u32 {
            let mut p = [0u32; 3];
            p[pos] = v;
            p[(pos + 1) % 3] = (v * 5 + 17) & 255;
            p[(pos + 2) % 3] = (v * 11 + 101) & 255;
            pixels.push(p);
        }
    }
    let total = run_matrix::<u8>(&pixels, &|i| ((i * 37 + 11) & 255) as u32, "u8 all values");
    assert!(total > 100_000, "only {total}");
}

/// A sample of 2^24 for every layout (SPEC-034): `apply_u8` is exhaustive on `Rgb` for the corpus
/// (`tests/apply_u8_exhaustive.rs`); here the test cubes go through every layout and strength
/// case, on 4,096 pixels spread over the whole input space.
#[test]
fn apply_u8_sample_every_layout() {
    // 40,503 is odd, so the 4,096 products are distinct modulo 2^24.
    let pixels: Vec<[u32; 3]> = (0..4_096u32)
        .map(|k| {
            let p = k.wrapping_mul(40_503) & 0x00FF_FFFF;
            [p & 255, (p >> 8) & 255, p >> 16]
        })
        .collect();
    let total = run_matrix::<u8>(&pixels, &|i| ((i * 37 + 11) & 255) as u32, "u8 sample");
    assert!(total > 100_000, "only {total}");
}

#[test]
fn apply_u16_equals_f32_then_quantise_random() {
    let mut rng = XorShift(0x1357_9BDF_2468_ACE1);
    let mut pixels: Vec<[u32; 3]> = Vec::new();
    let marks = [0u32, 1, 32767, 32768, 65534, 65535];
    for &r in &marks {
        for &g in &marks {
            for &b in &marks {
                pixels.push([r, g, b]);
            }
        }
    }
    while pixels.len() < 2_000 {
        pixels.push([rng.sample_u16(), rng.sample_u16(), rng.sample_u16()]);
    }
    let total = run_matrix::<u16>(&pixels, &|i| ((i * 4099 + 7) & 0xFFFF) as u32, "u16 random");
    assert!(total >= 200_000, "only {total} pixels");
}

#[test]
fn apply_u16_full_red_range() {
    let cube = Cube::new(Body::D3(nonsep_lut(5, Domain::UNIT)));
    let pixels: Vec<[u32; 3]> = (0..=65535u32)
        .map(|v| [v, (v * 31 + 7) & 0xFFFF, (v * 17 + 5) & 0xFFFF])
        .collect();
    for layout in LAYOUTS {
        let input = pack::<u16>(layout, &pixels, &|i| (i & 0xFFFF) as u32);
        for interp in [TRI, TET] {
            check_equal::<u16>(
                &cube,
                layout,
                interp,
                Strength::Uniform(1.0),
                &input,
                "u16 full red range",
            );
        }
    }
}

/// Both sides of the `u16` fast path's threshold of 2^18 pixels (SPEC-035), through the public
/// `apply_u16`: every test cube, layout, interpolation and strength case on 262,143 pixels (the
/// general path) and on 262,144 (the tables, for the bodies and targets that use them), each
/// equal to the definition. The pixels spread over the whole input space: the products are odd
/// multiples, so each channel takes many values.
#[test]
#[cfg_attr(debug_assertions, ignore = "release only")]
fn apply_u16_both_sides_of_the_threshold() {
    for n in [262_143_usize, 262_144] {
        let pixels: Vec<[u32; 3]> = (0..n as u32)
            .map(|k| {
                [
                    k.wrapping_mul(40_503) & 0xFFFF,
                    k.wrapping_mul(30_011).wrapping_add(17) & 0xFFFF,
                    k.wrapping_mul(9_973).wrapping_add(5) & 0xFFFF,
                ]
            })
            .collect();
        let total = run_matrix::<u16>(
            &pixels,
            &|i| ((i * 4099 + 7) & 0xFFFF) as u32,
            "u16 threshold",
        );
        assert_eq!(total, n * 144, "compared count for {n} pixels");
    }
}

// ---- the rounding rule -------------------------------------------------------------------

/// A one-entry-deep 1D table holding `y` in every channel: every input gives exactly `y`.
fn constant_cube(y: f32) -> Cube {
    let lut = Lut1d::from_table(2, Domain::UNIT, vec![[y; 3]; 2].into_boxed_slice()).unwrap();
    Cube::new(Body::D1(lut))
}

/// The `y` with `y * max == target` exactly in `f32`, searched a few ULP either side of
/// `target / max`; `None` if the product skips `target`.
fn y_for_product(target: f32, max: f32) -> Option<f32> {
    let centre = (target / max).to_bits();
    for delta in 0..16u32 {
        for bits in [centre.wrapping_add(delta), centre.wrapping_sub(delta)] {
            let y = f32::from_bits(bits);
            if (y * max).to_bits() == target.to_bits() {
                return Some(y);
            }
        }
    }
    None
}

fn round_case<T: Int>(k: u32) {
    let max = T::MAX;
    let exact = k as f32 + 0.5;
    let below = exact.next_down();
    // Both targets must be reachable, or the case would not test the rule.
    let y_exact = y_for_product(exact, max).unwrap_or_else(|| panic!("no y gives {exact}"));
    let y_below = y_for_product(below, max).unwrap_or_else(|| panic!("no y gives {below:?}"));
    for (y, want, what) in [
        (y_exact, k + 1, "k + 0.5"),
        (y_below, k, "just below k + 0.5"),
    ] {
        let cube = constant_cube(y);
        // The 1D lerp is exact at the two ends of the domain, so those are the pixels used.
        assert_eq!(cube.eval([0.0; 3], TRI), [y; 3], "table is constant at 0");
        assert_eq!(cube.eval([1.0; 3], TRI), [y; 3], "table is constant at 1");
        for layout in LAYOUTS {
            let input = pack::<T>(layout, &[[0, 0, 0], [T::MAX as u32; 3]], &|_| 5);
            let mut got = input.clone();
            T::apply(&cube, &mut got, layout, &opts(TRI, Strength::Uniform(1.0))).unwrap();
            let step = samples_per_pixel(layout);
            for p in 0..2 {
                let rgb = [got[p * step], got[p * step + 1], got[p * step + 2]];
                // Bgra stores B, G, R, so each colour sample is still `want`.
                assert_eq!(
                    widen(&rgb),
                    vec![want; 3],
                    "{what} for k = {k}, max = {max}: {layout:?}"
                );
            }
        }
    }
}

#[test]
fn apply_int_round_half_up() {
    // Small k (odd and even) and k near the top (even and odd): half to even would give k for
    // an even k at k + 0.5, truncation would give k for every k + 0.5.
    for k in [1, 2, 3] {
        round_case::<u8>(k);
        round_case::<u16>(k);
    }
    for k in [253, 254] {
        round_case::<u8>(k);
    }
    for k in [65533, 65534] {
        round_case::<u16>(k);
    }
}

// ---- saturation --------------------------------------------------------------------------

#[test]
fn apply_int_saturates() {
    // Constant tables far outside [0, 1]: 0 and max, never a wrap.
    let below = [-0.0, -1e-9, -0.5, -1.0, -7.0, -3e38];
    let above = [1.0, 1.000_000_1, 1.5, 2.0, 255.0, 65536.0, 3e38];
    for layout in LAYOUTS {
        for &y in &below {
            let cube = constant_cube(y);
            let mut a = pack::<u8>(layout, &[[9, 99, 199]], &|_| 3);
            cube.apply_u8(&mut a, layout, &opts(TRI, Strength::Uniform(1.0)))
                .unwrap();
            assert_eq!(widen(&a)[..3], [0, 0, 0], "u8 y={y:?} {layout:?}");
            let mut b = pack::<u16>(layout, &[[9, 99, 60000]], &|_| 3);
            cube.apply_u16(&mut b, layout, &opts(TET, Strength::Uniform(1.0)))
                .unwrap();
            assert_eq!(widen(&b)[..3], [0, 0, 0], "u16 y={y:?} {layout:?}");
        }
        for &y in &above {
            let cube = constant_cube(y);
            let mut a = pack::<u8>(layout, &[[9, 99, 199]], &|_| 3);
            cube.apply_u8(&mut a, layout, &opts(TRI, Strength::Uniform(1.0)))
                .unwrap();
            assert_eq!(widen(&a)[..3], [255, 255, 255], "u8 y={y:?} {layout:?}");
            let mut b = pack::<u16>(layout, &[[9, 99, 60000]], &|_| 3);
            cube.apply_u16(&mut b, layout, &opts(TET, Strength::Uniform(1.0)))
                .unwrap();
            assert_eq!(widen(&b)[..3], [65535; 3], "u16 y={y:?} {layout:?}");
        }
    }
    // The out-of-range 3D table: every channel that the cube sends outside [0, 1] saturates,
    // and both ends are met.
    let cube = Cube::new(Body::D3(wild_lut()));
    let (mut lows, mut highs) = (0, 0);
    for r in 0..=16u32 {
        for g in 0..=16u32 {
            for b in 0..=16u32 {
                let mut px = [r * 15, g * 15, b * 15];
                px = px.map(|v| v.min(255));
                let mut buf: Vec<u8> = px.iter().map(|&v| v as u8).collect();
                let xin = buf
                    .iter()
                    .map(|&v| f32::from(v) / 255.0)
                    .collect::<Vec<_>>();
                let yin = cube.eval([xin[0], xin[1], xin[2]], TRI);
                cube.apply_u8(&mut buf, Layout::Rgb, &opts(TRI, Strength::Uniform(1.0)))
                    .unwrap();
                for c in 0..3 {
                    if yin[c] >= 1.0 {
                        assert_eq!(buf[c], 255, "high at {px:?} channel {c}");
                        highs += 1;
                    }
                    if yin[c] <= 0.0 {
                        assert_eq!(buf[c], 0, "low at {px:?} channel {c}");
                        lows += 1;
                    }
                }
            }
        }
    }
    assert!(lows > 100 && highs > 100, "lows {lows} highs {highs}");
}

// ---- strength ends -----------------------------------------------------------------------

#[test]
fn apply_int_strength_zero_is_identity() {
    // Control: every sample is unchanged, all 256 u8 and all 65,536 u16 values, whatever the
    // strength's spelling of zero.
    let zeros = [0.0, -0.0, -1.0, f32::NEG_INFINITY, f32::NAN, f32::MIN];
    let u8_pixels: Vec<[u32; 3]> = (0..256u32)
        .map(|v| [v, (v + 85) & 255, (v + 170) & 255])
        .collect();
    let u16_pixels: Vec<[u32; 3]> = (0..65536u32)
        .map(|v| [v, (v + 21845) & 0xFFFF, (v + 43690) & 0xFFFF])
        .collect();
    for cube in &cubes() {
        for layout in LAYOUTS {
            let in8 = pack::<u8>(layout, &u8_pixels, &|i| (255 - i) as u32);
            let in16 = pack::<u16>(layout, &u16_pixels, &|i| ((i * 3) & 0xFFFF) as u32);
            for interp in [TRI, TET] {
                for s in zeros {
                    let mut a = in8.clone();
                    cube.apply_u8(&mut a, layout, &opts(interp, Strength::Uniform(s)))
                        .unwrap();
                    assert_eq!(a, in8, "u8 {layout:?} s={s:?}");
                    let mut b = in16.clone();
                    cube.apply_u16(&mut b, layout, &opts(interp, Strength::Uniform(s)))
                        .unwrap();
                    assert_eq!(b, in16, "u16 {layout:?} s={s:?}");
                }
                let slice = vec![0.0f32; u16_pixels.len()];
                let mut b = in16.clone();
                cube.apply_u16(&mut b, layout, &opts(interp, Strength::PerPixel(&slice)))
                    .unwrap();
                assert_eq!(b, in16, "u16 per-pixel zero {layout:?}");
            }
        }
    }
}

#[test]
fn apply_int_strength_one_equals_eval() {
    // Strength 1 writes the quantised `Cube::eval` of `v / max`.
    let mut rng = XorShift(0x0F0F_1234_ABCD_5678);
    let u8_pixels: Vec<[u32; 3]> = (0..256u32)
        .map(|v| [v, (v * 7 + 3) & 255, (255 - v) & 255])
        .collect();
    let u16_pixels: Vec<[u32; 3]> = (0..4_000)
        .map(|_| [rng.sample_u16(), rng.sample_u16(), rng.sample_u16()])
        .collect();
    for cube in &cubes() {
        for layout in LAYOUTS {
            for interp in [TRI, TET] {
                for s in [1.0, 2.0, f32::INFINITY] {
                    let step = samples_per_pixel(layout);
                    let in8 = pack::<u8>(layout, &u8_pixels, &|_| 9);
                    let mut got = in8.clone();
                    cube.apply_u8(&mut got, layout, &opts(interp, Strength::Uniform(s)))
                        .unwrap();
                    for (i, p) in u8_pixels.iter().enumerate() {
                        let x = p.map(|v| v as f32 / 255.0);
                        let y = cube.eval(x, interp);
                        let want = y.map(|v| ref_quantise(v, 255.0));
                        let c = &got[i * step..];
                        let have = match layout {
                            Layout::Bgra => [c[2], c[1], c[0]],
                            _ => [c[0], c[1], c[2]],
                        };
                        assert_eq!(widen(&have), want, "u8 {layout:?} {interp:?} pixel {i}");
                    }
                    let in16 = pack::<u16>(layout, &u16_pixels, &|_| 9);
                    let mut got = in16.clone();
                    cube.apply_u16(&mut got, layout, &opts(interp, Strength::Uniform(s)))
                        .unwrap();
                    for (i, p) in u16_pixels.iter().enumerate() {
                        let x = p.map(|v| v as f32 / 65535.0);
                        let y = cube.eval(x, interp);
                        let want = y.map(|v| ref_quantise(v, 65535.0));
                        let c = &got[i * step..];
                        let have = match layout {
                            Layout::Bgra => [c[2], c[1], c[0]],
                            _ => [c[0], c[1], c[2]],
                        };
                        assert_eq!(widen(&have), want, "u16 {layout:?} {interp:?} pixel {i}");
                    }
                }
            }
        }
    }
}

// ---- alpha, order ------------------------------------------------------------------------

#[test]
fn apply_int_alpha_untouched() {
    let mut rng = XorShift(0x7777_1111_3333_5555);
    let pixels: Vec<[u32; 3]> = (0..256)
        .map(|_| [rng.sample_u16(), rng.sample_u16(), rng.sample_u16()])
        .collect();
    let u8_pixels: Vec<[u32; 3]> = pixels.iter().map(|p| p.map(|v| v & 255)).collect();
    for cube in &cubes() {
        for layout in [Layout::Rgba, Layout::Bgra] {
            for s in [0.0, 0.5, 1.0] {
                // Every u8 alpha value, one per pixel.
                let alphas: Vec<u32> = (0..256).collect();
                let before = pack::<u8>(layout, &u8_pixels, &|i| alphas[i]);
                let mut buf = before.clone();
                cube.apply_u8(&mut buf, layout, &opts(TRI, Strength::Uniform(s)))
                    .unwrap();
                // The colour is right too, so an alpha check never passes on an untouched buffer.
                check_equal::<u8>(cube, layout, TRI, Strength::Uniform(s), &before, "alpha");
                for i in 0..256 {
                    assert_eq!(buf[i * 4 + 3], i as u8, "u8 {layout:?} s={s} pixel {i}");
                }
                // u16 alpha: 0, 1, 32768 and 65535, cycling.
                let marks = [0u32, 1, 32768, 65535];
                let before = pack::<u16>(layout, &pixels, &|i| marks[i % 4]);
                let mut buf = before.clone();
                cube.apply_u16(&mut buf, layout, &opts(TET, Strength::Uniform(s)))
                    .unwrap();
                check_equal::<u16>(cube, layout, TET, Strength::Uniform(s), &before, "alpha");
                for i in 0..256 {
                    assert_eq!(
                        u32::from(buf[i * 4 + 3]),
                        marks[i % 4],
                        "u16 {layout:?} s={s} pixel {i}"
                    );
                }
            }
        }
    }
}

#[test]
fn apply_int_bgra_is_rgba_swapped() {
    let cube = Cube::new(Body::D3(nonsep_lut(5, Domain::UNIT)));
    let mut rng = XorShift(0x0BAD_CAFE_0BAD_F00D);
    let pixels: Vec<[u32; 3]> = (0..4_000)
        .map(|_| [rng.sample_u16(), rng.sample_u16(), rng.sample_u16()])
        .collect();
    let swapped: Vec<[u32; 3]> = pixels.iter().map(|&[r, g, b]| [b, g, r]).collect();
    for s in [1.0, 0.5] {
        for interp in [TRI, TET] {
            // 16-bit: a Bgra buffer holding (B, G, R) equals an Rgba buffer holding (R, G, B),
            // sample for sample, once the first and third samples are swapped back.
            let mut rgba = pack::<u16>(Layout::Rgba, &pixels, &|_| 77);
            let mut bgra = pack::<u16>(Layout::Bgra, &pixels, &|_| 77);
            cube.apply_u16(&mut rgba, Layout::Rgba, &opts(interp, Strength::Uniform(s)))
                .unwrap();
            cube.apply_u16(&mut bgra, Layout::Bgra, &opts(interp, Strength::Uniform(s)))
                .unwrap();
            for i in 0..pixels.len() {
                let a = &rgba[i * 4..i * 4 + 4];
                let b = &bgra[i * 4..i * 4 + 4];
                assert_eq!([a[0], a[1], a[2]], [b[2], b[1], b[0]], "u16 pixel {i}");
            }
            // The same with the plain order swapped on input: an Rgba buffer holding the
            // swapped pixels gives something else, so a missing swap cannot pass.
            let mut crossed = pack::<u16>(Layout::Rgba, &swapped, &|_| 77);
            cube.apply_u16(
                &mut crossed,
                Layout::Rgba,
                &opts(interp, Strength::Uniform(s)),
            )
            .unwrap();
            assert_ne!(crossed, rgba, "the table does not tell R from B");

            // 8-bit, the same.
            let p8: Vec<[u32; 3]> = pixels.iter().map(|p| p.map(|v| v & 255)).collect();
            let mut rgba = pack::<u8>(Layout::Rgba, &p8, &|_| 77);
            let mut bgra = pack::<u8>(Layout::Bgra, &p8, &|_| 77);
            cube.apply_u8(&mut rgba, Layout::Rgba, &opts(interp, Strength::Uniform(s)))
                .unwrap();
            cube.apply_u8(&mut bgra, Layout::Bgra, &opts(interp, Strength::Uniform(s)))
                .unwrap();
            for i in 0..p8.len() {
                let a = &rgba[i * 4..i * 4 + 4];
                let b = &bgra[i * 4..i * 4 + 4];
                assert_eq!([a[0], a[1], a[2]], [b[2], b[1], b[0]], "u8 pixel {i}");
            }
            // And the Bgra result is the quantised eval of [R, G, B].
            check_equal::<u16>(
                &cube,
                Layout::Bgra,
                interp,
                Strength::Uniform(s),
                &pack::<u16>(Layout::Bgra, &pixels, &|_| 77),
                "bgra",
            );
        }
    }
}

// ---- errors ------------------------------------------------------------------------------

fn wild_cube() -> Cube {
    Cube::new(Body::D3(wild_lut()))
}

fn run16(px: &mut [u16], layout: Layout, strength: Strength<'_>) -> Result<(), ApplyError> {
    wild_cube().apply_u16(px, layout, &opts(TRI, strength))
}

fn run8(px: &mut [u8], layout: Layout, strength: Strength<'_>) -> Result<(), ApplyError> {
    wild_cube().apply_u8(px, layout, &opts(TRI, strength))
}

#[test]
fn apply_int_errors() {
    // The cases of tests/apply_f32.rs, for both types.
    macro_rules! errors_for {
        ($t:ty, $run:ident) => {{
            let mut ten = [100 as $t; 10];
            assert_eq!(
                $run(&mut ten, Layout::Rgb, Strength::Uniform(1.0)),
                Err(ApplyError::Length {
                    len: 10,
                    channels: 3
                })
            );
            assert_eq!(
                $run(&mut ten, Layout::Rgba, Strength::Uniform(1.0)),
                Err(ApplyError::Length {
                    len: 10,
                    channels: 4
                })
            );
            assert_eq!(
                $run(&mut ten, Layout::Bgra, Strength::Uniform(0.0)),
                Err(ApplyError::Length {
                    len: 10,
                    channels: 4
                })
            );
            // Controls: whole pixels are accepted.
            let mut twelve = [100 as $t; 12];
            for layout in LAYOUTS {
                assert_eq!($run(&mut twelve, layout, Strength::Uniform(1.0)), Ok(()));
            }
            // A per-pixel slice of the wrong length.
            let mut four_px = [100 as $t; 16];
            let three = [0.5f32; 3];
            assert_eq!(
                $run(&mut four_px, Layout::Rgba, Strength::PerPixel(&three)),
                Err(ApplyError::StrengthLength {
                    pixels: 4,
                    found: 3
                })
            );
            let five = [0.5f32; 5];
            assert_eq!(
                $run(&mut four_px, Layout::Bgra, Strength::PerPixel(&five)),
                Err(ApplyError::StrengthLength {
                    pixels: 4,
                    found: 5
                })
            );
            // A slice the length of the buffer rather than the pixel count is refused.
            let sixteen = [0.5f32; 16];
            assert_eq!(
                $run(&mut four_px, Layout::Rgba, Strength::PerPixel(&sixteen)),
                Err(ApplyError::StrengthLength {
                    pixels: 4,
                    found: 16
                })
            );
            let twelve_values = [0.5f32; 12];
            let mut twelve_samples = [100 as $t; 12];
            assert_eq!(
                $run(
                    &mut twelve_samples,
                    Layout::Rgb,
                    Strength::PerPixel(&twelve_values)
                ),
                Err(ApplyError::StrengthLength {
                    pixels: 4,
                    found: 12
                })
            );
            // Control: exactly one value per pixel.
            let four = [0.5f32; 4];
            assert_eq!(
                $run(&mut four_px, Layout::Rgba, Strength::PerPixel(&four)),
                Ok(())
            );
            assert_eq!(
                $run(&mut twelve_samples, Layout::Rgb, Strength::PerPixel(&four)),
                Ok(())
            );
            // Order: both checks fail, the buffer length wins.
            let mut buf = [100 as $t; 10];
            let slice = [0.5f32; 3];
            assert_eq!(
                $run(&mut buf, Layout::Rgba, Strength::PerPixel(&slice)),
                Err(ApplyError::Length {
                    len: 10,
                    channels: 4
                })
            );
            assert_eq!(
                $run(&mut buf, Layout::Rgb, Strength::PerPixel(&slice)),
                Err(ApplyError::Length {
                    len: 10,
                    channels: 3
                })
            );
            // Control: only the slice is wrong.
            let mut buf = [100 as $t; 12];
            assert_eq!(
                $run(&mut buf, Layout::Rgba, Strength::PerPixel(&slice[..2])),
                Err(ApplyError::StrengthLength {
                    pixels: 3,
                    found: 2
                })
            );
            // Empty buffers are fine; one value for no pixels is not.
            for layout in LAYOUTS {
                let mut empty: [$t; 0] = [];
                assert_eq!($run(&mut empty, layout, Strength::Uniform(1.0)), Ok(()));
                assert_eq!($run(&mut empty, layout, Strength::PerPixel(&[])), Ok(()));
                assert_eq!(
                    $run(&mut empty, layout, Strength::PerPixel(&[1.0])),
                    Err(ApplyError::StrengthLength {
                        pixels: 0,
                        found: 1
                    })
                );
            }
        }};
    }
    errors_for!(u8, run8);
    errors_for!(u16, run16);
}

#[test]
fn apply_int_errors_leave_buffer() {
    // The table moves every pixel at strength 1, so a write before a check would show.
    let cases: [(Layout, usize, Option<usize>); 5] = [
        (Layout::Rgb, 10, None),
        (Layout::Rgba, 22, None),
        (Layout::Bgra, 10, Some(3)),
        (Layout::Rgba, 16, Some(3)),
        (Layout::Rgb, 12, Some(12)),
    ];
    for (layout, len, slice_len) in cases {
        let slice = vec![1.0f32; slice_len.unwrap_or(0)];
        let strength = match slice_len {
            Some(_) => Strength::PerPixel(&slice),
            None => Strength::Uniform(1.0),
        };
        let original16: Vec<u16> = (0..len)
            .map(|i| ((3000 + 4001 * i) % 65536) as u16)
            .collect();
        let mut buf = original16.clone();
        assert!(
            run16(&mut buf, layout, strength).is_err(),
            "{layout:?} {len}"
        );
        assert_eq!(buf, original16, "u16 {layout:?} {len} {slice_len:?}");
        let original8: Vec<u8> = (0..len).map(|i| 10 + 11 * i as u8).collect();
        let mut buf = original8.clone();
        assert!(
            run8(&mut buf, layout, strength).is_err(),
            "{layout:?} {len}"
        );
        assert_eq!(buf, original8, "u8 {layout:?} {len} {slice_len:?}");
    }
}

#[test]
fn apply_int_table_moves_pixels() {
    // The pixels of `apply_int_errors_leave_buffer` are moved by the table at strength 1, so an
    // unchanged buffer there is not a vacuous pass.
    let mut moved = [3000u16, 7001, 11002, 15003, 19004, 23005];
    let before = moved;
    run16(&mut moved, Layout::Rgb, Strength::Uniform(1.0)).unwrap();
    assert_ne!(moved, before);
    let mut moved = [10u8, 21, 32, 43, 54, 65];
    let before = moved;
    run8(&mut moved, Layout::Rgb, Strength::Uniform(1.0)).unwrap();
    assert_ne!(moved, before);
}

// ---- the cross-platform digest -------------------------------------------------------------

/// FNV-1a over the little-endian bytes of each sample (`u16` samples as two bytes, `u8`
/// samples as one).
struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xCBF2_9CE4_8422_2325)
    }

    fn push_byte(&mut self, byte: u8) {
        self.0 ^= u64::from(byte);
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
    }
}

/// The pinned hash of every output sample. One literal for every platform: a mismatch
/// anywhere is a contract failure, never a reason to pin a per-platform value.
const APPLY_INT_DIGEST: u64 = 0x30A6_BDDE_8709_5A54;

/// The digest's fixed set, with the outputs produced by `produce`: the `u16` and `u8` outputs
/// of every layout, both interpolations and the three bodies, at uniform strengths 0, 0.37 and
/// 1 and a per-pixel slice holding NaN, -1, 0, 0.25, 1 and 2.
fn digest_with(
    produce: &dyn Fn(&Cube, Layout, Interp, Strength<'_>, &[u16], &[u8]) -> (Vec<u16>, Vec<u8>),
) -> (u64, usize) {
    let mut rng = XorShift(0x6A09_E667_F3BC_C908);
    let mut hash = Fnv::new();
    let mut count = 0usize;

    let marks = [0u32, 1, 127, 128, 255, 256, 32768, 65534, 65535];
    let mut pixels: Vec<[u32; 3]> = Vec::new();
    for &r in &marks {
        for &g in &marks {
            for &b in &marks {
                pixels.push([r, g, b]);
            }
        }
    }
    for _ in 0..600 {
        pixels.push([rng.sample_u16(), rng.sample_u16(), rng.sample_u16()]);
    }
    let per_pixel_cycle = [f32::NAN, -1.0, 0.0, 0.25, 1.0, 2.0];
    let per_pixel: Vec<f32> = (0..pixels.len())
        .map(|i| per_pixel_cycle[i % per_pixel_cycle.len()])
        .collect();

    // The three bodies of the spec: the 3D tables, the 1D table and the shaped one.
    for cube in &cubes() {
        let interps: &[Interp] = match cube.body {
            Body::D1(_) => &[TRI],
            _ => &[TRI, TET],
        };
        for layout in LAYOUTS {
            let in16 = pack::<u16>(layout, &pixels, &|i| ((i * 2749 + 13) & 0xFFFF) as u32);
            let p8: Vec<[u32; 3]> = pixels.iter().map(|p| p.map(|v| v & 255)).collect();
            let in8 = pack::<u8>(layout, &p8, &|i| ((i * 29 + 3) & 255) as u32);
            for &interp in interps {
                let strengths = [
                    Strength::Uniform(0.0),
                    Strength::Uniform(0.37),
                    Strength::Uniform(1.0),
                    Strength::PerPixel(&per_pixel),
                ];
                for strength in strengths {
                    let (out16, out8) = produce(cube, layout, interp, strength, &in16, &in8);
                    for v in out16 {
                        for byte in v.to_le_bytes() {
                            hash.push_byte(byte);
                        }
                    }
                    for v in out8 {
                        hash.push_byte(v);
                    }
                    count += pixels.len();
                }
            }
        }
    }
    (hash.0, count)
}

#[test]
fn apply_int_digest_is_pinned() {
    let (hash, count) = digest_with(&|cube, layout, interp, strength, in16, in8| {
        let mut a = in16.to_vec();
        cube.apply_u16(&mut a, layout, &opts(interp, strength))
            .unwrap();
        let mut b = in8.to_vec();
        cube.apply_u8(&mut b, layout, &opts(interp, strength))
            .unwrap();
        (a, b)
    });
    assert!(count > 100_000, "only {count} pixels");
    assert_eq!(
        hash, APPLY_INT_DIGEST,
        "apply_u16/apply_u8 output bits changed: {hash:#018X}"
    );
}

#[test]
fn apply_int_digest_reference_agrees() {
    // The same set through `apply_f32` then the test's quantiser must give the pinned digest,
    // so the constant is the specified result and not whatever the library did when it was set.
    let (hash, _) = digest_with(&|cube, layout, interp, strength, in16, in8| {
        let a = expected::<u16>(cube, layout, interp, strength, in16);
        let b = expected::<u8>(cube, layout, interp, strength, in8);
        (
            a.into_iter().map(|v| v as u16).collect(),
            b.into_iter().map(|v| v as u8).collect(),
        )
    });
    assert_eq!(hash, APPLY_INT_DIGEST, "reference digest {hash:#018X}");
}
