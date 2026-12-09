//! `Cube::apply_f32` (SPEC-019): layouts, alpha, the strength clamp, the blend with its exact
//! ends, the checks and their order, and one cross-platform digest.
//!
//! Every comparison is on bits (`to_bits()`), so `-0.0` against `0.0` and NaN payloads cannot
//! hide. The references below are written from the spec's formula, not by calling the
//! library's blend: with `s` the clamped strength, `x` the input sample and `y` the LUT's
//! output for that pixel, a colour sample becomes `x` at `s == 0`, `y` at `s == 1`, and
//! `x + (s * (y - x))` otherwise, never fused. `y` comes from `Cube::eval`, which SPEC-017 and
//! SPEC-018 check against OpenColorIO.
//!
//! The one place a NaN's bits are not compared is where an operation creates it (an infinite
//! pixel at a strength inside (0, 1) gives `inf - inf`): DEC-006 relies on no NaN payload, and
//! x86_64 and aarch64 build different ones. Those results are compared as "both NaN", and the
//! digest hashes every NaN colour sample as one value.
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

    /// A float in [0, 1) with 24 random bits (exact in f32).
    fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }

    /// A float strictly inside (0, 1).
    fn inside(&mut self) -> f32 {
        loop {
            let s = self.unit();
            if s > 0.0 {
                return s;
            }
        }
    }

    /// A float from 32 random bits: any pattern, so NaNs, infinities and subnormals appear.
    fn any_bits(&mut self) -> f32 {
        f32::from_bits((self.next_u64() >> 32) as u32)
    }

    /// A finite sample: mostly around the unit range, one in eight wide (up to 1e30).
    fn finite_sample(&mut self) -> f32 {
        if self.next_u64() >> 61 == 0 {
            let sign = if self.next_u64() >> 63 == 0 {
                1.0
            } else {
                -1.0
            };
            sign * self.unit() * 1e30
        } else {
            self.unit() * 1.5 - 0.25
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

fn d1_cube() -> Cube {
    let table = vec![
        [-0.5, 1.5, 0.25],
        [0.25, 0.75, -0.25],
        [0.5, -0.5, 1.75],
        [1.25, 0.125, 0.5],
        [1.5, 0.625, -1.0],
    ];
    let lut = Lut1d::from_table(5, Domain::UNIT, table.into_boxed_slice()).unwrap();
    Cube::new(Body::D1(lut))
}

fn shaped_cube() -> Cube {
    let table = vec![
        [-0.5, 1.5, 0.25],
        [0.25, 0.75, -0.25],
        [0.5, -0.5, 1.75],
        [1.25, 0.125, 0.5],
        [1.5, 0.625, -1.0],
    ];
    Cube::new(Body::Shaped {
        shaper: Lut1d::from_table(5, Domain::UNIT, table.into_boxed_slice()).unwrap(),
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

fn specials() -> [f32; 12] {
    [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0,
        -0.0,
        f32::MIN_POSITIVE,
        f32::from_bits(1),
        f32::MAX,
        1.0,
        0.5,
        1.0f32.next_up(),
        0.0f32.next_down(),
    ]
}

/// Alpha samples that a canonicalising or arithmetic step would damage.
fn alphas() -> [f32; 8] {
    [
        f32::from_bits(0x7FC0_1234),
        f32::from_bits(0xFFA0_0001),
        f32::INFINITY,
        f32::NEG_INFINITY,
        -0.0,
        f32::from_bits(1),
        f32::MAX,
        0.3,
    ]
}

/// The specials crossed per channel (1,728 pixels), then random pixels of finite wide values
/// and of any bit pattern.
fn pixel_set(rng: &mut XorShift, random: usize, any: usize) -> Vec<[f32; 3]> {
    let s = specials();
    let mut v = Vec::new();
    for &r in &s {
        for &g in &s {
            for &b in &s {
                v.push([r, g, b]);
            }
        }
    }
    for _ in 0..random {
        v.push([
            rng.finite_sample(),
            rng.finite_sample(),
            rng.finite_sample(),
        ]);
    }
    for _ in 0..any {
        v.push([rng.any_bits(), rng.any_bits(), rng.any_bits()]);
    }
    v
}

fn samples_per_pixel(layout: Layout) -> usize {
    match layout {
        Layout::Rgb => 3,
        _ => 4,
    }
}

/// An interleaved buffer: each pixel's colour in the layout's order, then (for four-sample
/// layouts) an alpha from `alphas()`, cycling.
fn pack(layout: Layout, pixels: &[[f32; 3]]) -> Vec<f32> {
    let a = alphas();
    let mut buf = Vec::new();
    for (i, &[r, g, b]) in pixels.iter().enumerate() {
        match layout {
            Layout::Rgb => buf.extend([r, g, b]),
            Layout::Rgba => buf.extend([r, g, b, a[i % a.len()]]),
            Layout::Bgra => buf.extend([b, g, r, a[i % a.len()]]),
            _ => panic!("unknown layout"),
        }
    }
    buf
}

/// The colour of pixel `i` as `[R, G, B]`, whatever the layout's order.
fn rgb_at(layout: Layout, buf: &[f32], i: usize) -> [f32; 3] {
    let p = &buf[i * samples_per_pixel(layout)..];
    match layout {
        Layout::Bgra => [p[2], p[1], p[0]],
        _ => [p[0], p[1], p[2]],
    }
}

fn bits3(v: [f32; 3]) -> [u32; 3] {
    v.map(f32::to_bits)
}

fn bits_all(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn opts(interp: Interp, strength: Strength<'_>) -> Apply<'_> {
    Apply { interp, strength }
}

/// The reference clamp (DEC-006): NaN and anything not above 0 become 0, anything at or above
/// 1 becomes 1.
fn ref_clamp(s: f32) -> f32 {
    if s.is_nan() || s <= 0.0 {
        0.0
    } else if s >= 1.0 {
        1.0
    } else {
        s
    }
}

/// The reference blend of one channel, from the spec's formula.
fn ref_blend(x: f32, y: f32, s: f32) -> f32 {
    if s == 0.0 {
        x
    } else if s == 1.0 {
        y
    } else {
        x + (s * (y - x))
    }
}

fn ref_blend3(x: [f32; 3], y: [f32; 3], s: f32) -> [f32; 3] {
    [0, 1, 2].map(|c| ref_blend(x[c], y[c], s))
}

/// Applies `strengths` (one value per pixel, or one for all) to `pixels` in `layout` and
/// compares every colour sample with `want(i, x, y)` and every alpha sample with its input
/// bits. `y` is `Cube::eval` of the pixel.
fn check(
    cube: &Cube,
    layout: Layout,
    interp: Interp,
    pixels: &[[f32; 3]],
    strength: Strength<'_>,
    want: impl Fn(usize, [f32; 3], [f32; 3]) -> [f32; 3],
    what: &str,
) {
    let before = pack(layout, pixels);
    let mut buf = before.clone();
    cube.apply_f32(&mut buf, layout, &opts(interp, strength))
        .unwrap();
    let step = samples_per_pixel(layout);
    for (i, &x) in pixels.iter().enumerate() {
        let y = cube.eval(x, interp);
        let got = rgb_at(layout, &buf, i);
        let expect = want(i, x, y);
        assert_eq!(
            bits3(got),
            bits3(expect),
            "{what}: {layout:?} {interp:?} pixel {i} x={x:?} y={y:?}"
        );
        if step == 4 {
            assert_eq!(
                buf[i * 4 + 3].to_bits(),
                before[i * 4 + 3].to_bits(),
                "{what}: {layout:?} pixel {i} alpha changed"
            );
        }
    }
}

// ---- strength 1 and strength 0 ------------------------------------------------------------

#[test]
fn apply_strength_one_equals_eval() {
    let mut rng = XorShift(0x1234_5678_9ABC_DEF1);
    let pixels = pixel_set(&mut rng, 2_000, 1_000);
    for cube in &cubes() {
        for layout in LAYOUTS {
            for interp in [TRI, TET] {
                for s in [1.0, 2.0, f32::INFINITY] {
                    check(
                        cube,
                        layout,
                        interp,
                        &pixels,
                        Strength::Uniform(s),
                        |_, _, y| y,
                        "uniform",
                    );
                }
                for s in [1.0, 1.5, f32::INFINITY] {
                    let slice = vec![s; pixels.len()];
                    check(
                        cube,
                        layout,
                        interp,
                        &pixels,
                        Strength::PerPixel(&slice),
                        |_, _, y| y,
                        "per-pixel",
                    );
                }
            }
        }
    }
}

#[test]
fn apply_strength_zero_is_identity() {
    let mut rng = XorShift(0x0FED_CBA9_8765_4321);
    let pixels = pixel_set(&mut rng, 2_000, 1_000);
    let zeros = [
        0.0,
        -0.0,
        -1.0,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::from_bits(0xFFC0_0001),
        0.0f32.next_down(),
        f32::MIN,
    ];
    for cube in &cubes() {
        for layout in LAYOUTS {
            for interp in [TRI, TET] {
                for s in zeros {
                    check(
                        cube,
                        layout,
                        interp,
                        &pixels,
                        Strength::Uniform(s),
                        |_, x, _| x,
                        "uniform",
                    );
                    let slice = vec![s; pixels.len()];
                    check(
                        cube,
                        layout,
                        interp,
                        &pixels,
                        Strength::PerPixel(&slice),
                        |_, x, _| x,
                        "per-pixel",
                    );
                }
            }
        }
    }
}

// ---- the blend inside (0, 1) ------------------------------------------------------------

#[test]
fn apply_formula_inside_unit_interval() {
    let mut rng = XorShift(0xA5A5_5A5A_1357_9BDF);
    let cubes = cubes();
    let mut total = 0usize;
    for (k, layout) in LAYOUTS.into_iter().enumerate() {
        // Finite pixels only here; the non-finite ones have their own test.
        let count = if k == 0 { 40_000 } else { 36_000 };
        let pixels: Vec<[f32; 3]> = (0..count)
            .map(|_| {
                [
                    rng.finite_sample(),
                    rng.finite_sample(),
                    rng.finite_sample(),
                ]
            })
            .collect();
        let slice: Vec<f32> = (0..count).map(|_| rng.inside()).collect();
        for (c, cube) in cubes.iter().enumerate() {
            let interp = if c % 2 == 0 { TRI } else { TET };
            check(
                cube,
                layout,
                interp,
                &pixels,
                Strength::PerPixel(&slice),
                |i, x, y| ref_blend3(x, y, slice[i]),
                "per-pixel formula",
            );
            total += count;
            let s = rng.inside();
            check(
                cube,
                layout,
                interp,
                &pixels,
                Strength::Uniform(s),
                |_, x, y| ref_blend3(x, y, s),
                "uniform formula",
            );
            total += count;
        }
    }
    assert!(total >= 100_000, "only {total} pixels");
}

#[test]
fn apply_clamp_matches_reference() {
    // Every strength value goes through the reference clamp, then the reference blend.
    let mut rng = XorShift(0x5151_5151_A1A1_A1A1);
    let pixels: Vec<[f32; 3]> = (0..2_000)
        .map(|_| {
            [
                rng.finite_sample(),
                rng.finite_sample(),
                rng.finite_sample(),
            ]
        })
        .collect();
    let values = [
        f32::NAN,
        f32::from_bits(0x7FC0_1234),
        f32::NEG_INFINITY,
        f32::MIN,
        -1.0,
        -0.5,
        -0.0,
        0.0,
        f32::from_bits(1),
        0.25,
        0.5,
        0.999_999_94,
        1.0,
        1.000_000_1,
        1.5,
        f32::MAX,
        f32::INFINITY,
    ];
    for cube in &cubes() {
        for layout in LAYOUTS {
            for s in values {
                check(
                    cube,
                    layout,
                    TRI,
                    &pixels,
                    Strength::Uniform(s),
                    |_, x, y| ref_blend3(x, y, ref_clamp(s)),
                    "uniform clamp",
                );
            }
            let slice: Vec<f32> = (0..pixels.len())
                .map(|i| values[i % values.len()])
                .collect();
            check(
                cube,
                layout,
                TET,
                &pixels,
                Strength::PerPixel(&slice),
                |i, x, y| ref_blend3(x, y, ref_clamp(slice[i])),
                "per-pixel clamp",
            );
        }
    }
}

#[test]
fn apply_unchanged_pixel_stays() {
    // On the identity table, a pixel the LUT returns bit for bit stays as it is at every
    // strength; the lerp form moves some of them.
    let cube = Cube::new(Body::D3(Lut3d::identity(17).unwrap()));
    let mut rng = XorShift(0x2468_ACE0_1357_9BDF);
    let mut pixels = Vec::new();
    for _ in 0..50_000 {
        let v = rng.unit();
        let p = [v, v, v];
        if bits3(cube.eval(p, TRI)) == bits3(p) {
            pixels.push(p);
        }
    }
    assert!(pixels.len() > 10_000, "only {} fixed points", pixels.len());
    for layout in LAYOUTS {
        let slice: Vec<f32> = pixels.iter().map(|_| rng.inside()).collect();
        check(
            &cube,
            layout,
            TRI,
            &pixels,
            Strength::PerPixel(&slice),
            |_, x, _| x,
            "per-pixel inside",
        );
        for s in [0.25, 0.5, 0.999_999_9] {
            check(
                &cube,
                layout,
                TRI,
                &pixels,
                Strength::Uniform(s),
                |_, x, _| x,
                "uniform inside",
            );
        }
    }
}

#[test]
fn apply_nonfinite_inside_is_nan() {
    // Documented, not special-cased: a NaN or infinite red sample at a strength inside (0, 1)
    // gives NaN on the identity table, while the LUT maps them to 0, 1 and 0.
    let cube = Cube::new(Body::D3(Lut3d::identity(17).unwrap()));
    for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut buf = [x, 0.25, 0.75];
        cube.apply_f32(&mut buf, Layout::Rgb, &opts(TRI, Strength::Uniform(0.5)))
            .unwrap();
        assert!(buf[0].is_nan(), "x = {x:?} gave {:?}", buf[0]);
        assert_eq!(buf[1].to_bits(), 0.25f32.to_bits());
        assert_eq!(buf[2].to_bits(), 0.75f32.to_bits());
        let mut buf = [x, 0.25, 0.75];
        cube.apply_f32(&mut buf, Layout::Rgb, &opts(TRI, Strength::Uniform(1.0)))
            .unwrap();
        assert!(buf[0].is_finite());
    }
}

#[test]
fn apply_difference_overflow_is_nonfinite() {
    // `y - x` overflows for x = 3e38 and y = -3e38: the literal form gives a non-finite
    // result inside (0, 1), while both ends stay exact.
    let table = vec![[-3e38_f32; 3]; 8];
    let lut =
        Lut3d::from_table(2, domain([-1e38; 3], [1e38; 3]), table.into_boxed_slice()).unwrap();
    let cube = Cube::new(Body::D3(lut));
    let mut buf = [3e38_f32; 3];
    cube.apply_f32(&mut buf, Layout::Rgb, &opts(TRI, Strength::Uniform(0.5)))
        .unwrap();
    assert!(buf.iter().all(|v| !v.is_finite()), "{buf:?}");
    let mut buf = [3e38_f32; 3];
    cube.apply_f32(&mut buf, Layout::Rgb, &opts(TRI, Strength::Uniform(1.0)))
        .unwrap();
    assert_eq!(bits3([buf[0], buf[1], buf[2]]), bits3([-3e38; 3]));
    let mut buf = [3e38_f32; 3];
    cube.apply_f32(&mut buf, Layout::Rgb, &opts(TRI, Strength::Uniform(0.0)))
        .unwrap();
    assert_eq!(bits3([buf[0], buf[1], buf[2]]), bits3([3e38; 3]));
}

// ---- alpha, order, stride, indexing -------------------------------------------------------

#[test]
fn apply_alpha_untouched() {
    let mut rng = XorShift(0x7777_1111_3333_5555);
    let pixels = pixel_set(&mut rng, 500, 500);
    for cube in &cubes() {
        for layout in [Layout::Rgba, Layout::Bgra] {
            for s in [0.0, 0.5, 1.0] {
                let before = pack(layout, &pixels);
                let mut buf = before.clone();
                cube.apply_f32(&mut buf, layout, &opts(TRI, Strength::Uniform(s)))
                    .unwrap();
                for i in 0..pixels.len() {
                    assert_eq!(
                        buf[i * 4 + 3].to_bits(),
                        before[i * 4 + 3].to_bits(),
                        "{layout:?} s={s} pixel {i}"
                    );
                }
            }
        }
    }
}

#[test]
fn apply_bgra_is_rgba_swapped() {
    let cube = Cube::new(Body::D3(nonsep_lut(5, Domain::UNIT)));
    let mut rng = XorShift(0x0BAD_CAFE_0BAD_F00D);
    let pixels: Vec<[f32; 3]> = (0..4_000)
        .map(|_| [rng.unit(), rng.unit(), rng.unit()])
        .collect();
    for s in [1.0, 0.5] {
        for interp in [TRI, TET] {
            // Each Bgra pixel's colour is the blend of eval([R, G, B]).
            check(
                &cube,
                Layout::Bgra,
                interp,
                &pixels,
                Strength::Uniform(s),
                |_, x, y| ref_blend3(x, y, s),
                "bgra",
            );
            // The same pixels as Rgba with B and R swapped.
            let mut rgba = pack(Layout::Rgba, &pixels);
            let swapped: Vec<[f32; 3]> = pixels.iter().map(|&[r, g, b]| [b, g, r]).collect();
            let mut bgra = pack(Layout::Bgra, &pixels);
            cube.apply_f32(&mut rgba, Layout::Rgba, &opts(interp, Strength::Uniform(s)))
                .unwrap();
            cube.apply_f32(&mut bgra, Layout::Bgra, &opts(interp, Strength::Uniform(s)))
                .unwrap();
            for (i, &[b, g, r]) in swapped.iter().enumerate() {
                let _ = (b, g, r);
                let from_rgba = rgb_at(Layout::Rgba, &rgba, i);
                let from_bgra = rgb_at(Layout::Bgra, &bgra, i);
                assert_eq!(bits3(from_rgba), bits3(from_bgra), "pixel {i}");
            }
            // The three output channels differ, so a missing swap cannot pass for the right
            // answer: the swapped-input result is a different colour.
            let probe = [0.2, 0.6, 0.9];
            let straight = cube.eval(probe, interp);
            let crossed = cube.eval([probe[2], probe[1], probe[0]], interp);
            assert_ne!(bits3(straight), bits3(crossed));
        }
    }
}

#[test]
fn apply_pixels_independent() {
    let mut rng = XorShift(0x9999_8888_7777_6666);
    let pixels = pixel_set(&mut rng, 100, 100);
    let slice: Vec<f32> = (0..pixels.len()).map(|_| rng.inside()).collect();
    for cube in &cubes() {
        for layout in LAYOUTS {
            let mut all = pack(layout, &pixels);
            cube.apply_f32(&mut all, layout, &opts(TET, Strength::PerPixel(&slice)))
                .unwrap();
            let step = samples_per_pixel(layout);
            let before = pack(layout, &pixels);
            for i in (0..pixels.len()).step_by(7) {
                let mut one = before[i * step..(i + 1) * step].to_vec();
                cube.apply_f32(
                    &mut one,
                    layout,
                    &opts(TET, Strength::PerPixel(&slice[i..=i])),
                )
                .unwrap();
                assert_eq!(
                    bits_all(&one),
                    bits_all(&all[i * step..(i + 1) * step]),
                    "{layout:?} pixel {i}"
                );
            }
        }
    }
}

#[test]
fn apply_per_pixel_indexed_by_pixel() {
    let cube = Cube::new(Body::D3(nonsep_lut(5, Domain::UNIT)));
    let mut rng = XorShift(0x1357_2468_ACE0_BDF9);
    let pixels: Vec<[f32; 3]> = (0..3_000)
        .map(|_| [rng.unit(), rng.unit(), rng.unit()])
        .collect();
    // A distinct value inside (0, 1) for each pixel.
    let slice: Vec<f32> = (0..pixels.len())
        .map(|i| (i as f32 + 1.0) / (pixels.len() as f32 + 2.0))
        .collect();
    for layout in LAYOUTS {
        check(
            &cube,
            layout,
            TRI,
            &pixels,
            Strength::PerPixel(&slice),
            |i, x, y| ref_blend3(x, y, slice[i]),
            "per-pixel",
        );
    }
}

#[test]
fn apply_passes_interp() {
    let cube = Cube::new(Body::D3(nonsep_lut(5, Domain::UNIT)));
    // The first point on a coarse grid where the two interpolations differ.
    let mut found = None;
    for i in 1..20 {
        let p = [i as f32 / 20.0, 0.5, 1.0 - i as f32 / 20.0];
        if bits3(cube.eval(p, TRI)) != bits3(cube.eval(p, TET)) {
            found = Some(p);
            break;
        }
    }
    let probe = found.expect("the table tells the interpolations apart");
    let tri = cube.eval(probe, TRI);
    let tet = cube.eval(probe, TET);
    for layout in LAYOUTS {
        let mut buf = pack(layout, &[probe]);
        cube.apply_f32(&mut buf, layout, &opts(TET, Strength::Uniform(1.0)))
            .unwrap();
        assert_eq!(bits3(rgb_at(layout, &buf, 0)), bits3(tet));
        assert_ne!(bits3(rgb_at(layout, &buf, 0)), bits3(tri));
        let mut buf = pack(layout, &[probe]);
        cube.apply_f32(&mut buf, layout, &opts(TRI, Strength::Uniform(1.0)))
            .unwrap();
        assert_eq!(bits3(rgb_at(layout, &buf, 0)), bits3(tri));
    }
}

#[test]
fn apply_d1_ignores_interp() {
    let cube = d1_cube();
    let mut rng = XorShift(0x4242_4242_2424_2424);
    let pixels = pixel_set(&mut rng, 200, 200);
    for layout in LAYOUTS {
        for s in [1.0, 0.5, 0.0] {
            let mut a = pack(layout, &pixels);
            let mut b = a.clone();
            cube.apply_f32(&mut a, layout, &opts(TRI, Strength::Uniform(s)))
                .unwrap();
            cube.apply_f32(&mut b, layout, &opts(TET, Strength::Uniform(s)))
                .unwrap();
            assert_eq!(bits_all(&a), bits_all(&b), "{layout:?} s={s}");
        }
    }
}

// ---- errors -----------------------------------------------------------------------------

fn wild_cube() -> Cube {
    Cube::new(Body::D3(wild_lut()))
}

fn run(px: &mut [f32], layout: Layout, strength: Strength<'_>) -> Result<(), ApplyError> {
    wild_cube().apply_f32(px, layout, &opts(TRI, strength))
}

#[test]
fn apply_length_errors() {
    let mut ten = [0.5f32; 10];
    assert_eq!(
        run(&mut ten, Layout::Rgb, Strength::Uniform(1.0)),
        Err(ApplyError::Length {
            len: 10,
            channels: 3
        })
    );
    assert_eq!(
        run(&mut ten, Layout::Rgba, Strength::Uniform(1.0)),
        Err(ApplyError::Length {
            len: 10,
            channels: 4
        })
    );
    assert_eq!(
        run(&mut ten, Layout::Bgra, Strength::Uniform(0.0)),
        Err(ApplyError::Length {
            len: 10,
            channels: 4
        })
    );
    // Controls: whole pixels are accepted.
    let mut twelve = [0.5f32; 12];
    assert_eq!(
        run(&mut twelve, Layout::Rgb, Strength::Uniform(1.0)),
        Ok(())
    );
    assert_eq!(
        run(&mut twelve, Layout::Rgba, Strength::Uniform(1.0)),
        Ok(())
    );
    assert_eq!(
        run(&mut twelve, Layout::Bgra, Strength::Uniform(1.0)),
        Ok(())
    );

    // A per-pixel slice of the wrong length.
    let mut four_px = [0.5f32; 16];
    let three = [0.5f32; 3];
    assert_eq!(
        run(&mut four_px, Layout::Rgba, Strength::PerPixel(&three)),
        Err(ApplyError::StrengthLength {
            pixels: 4,
            found: 3
        })
    );
    let five = [0.5f32; 5];
    assert_eq!(
        run(&mut four_px, Layout::Bgra, Strength::PerPixel(&five)),
        Err(ApplyError::StrengthLength {
            pixels: 4,
            found: 5
        })
    );
    // A slice the length of the buffer rather than the pixel count is refused.
    let sixteen = [0.5f32; 16];
    assert_eq!(
        run(&mut four_px, Layout::Rgba, Strength::PerPixel(&sixteen)),
        Err(ApplyError::StrengthLength {
            pixels: 4,
            found: 16
        })
    );
    let twelve_values = [0.5f32; 12];
    let mut twelve_samples = [0.5f32; 12];
    assert_eq!(
        run(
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
        run(&mut four_px, Layout::Rgba, Strength::PerPixel(&four)),
        Ok(())
    );
    assert_eq!(
        run(&mut twelve_samples, Layout::Rgb, Strength::PerPixel(&four)),
        Ok(())
    );
}

#[test]
fn apply_errors_leave_buffer() {
    // The table moves every pixel at strength 1, so a write before a check would show.
    let original: Vec<f32> = (0..22).map(|i| 0.05 * i as f32).collect();
    let cases: [(Layout, usize, Option<usize>); 5] = [
        (Layout::Rgb, 10, None),
        (Layout::Rgba, 22, None),
        (Layout::Bgra, 10, Some(3)),
        (Layout::Rgba, 16, Some(3)),
        (Layout::Rgb, 12, Some(12)),
    ];
    for (layout, len, slice_len) in cases {
        let mut buf = original[..len].to_vec();
        let slice = vec![1.0f32; slice_len.unwrap_or(0)];
        let strength = match slice_len {
            Some(_) => Strength::PerPixel(&slice),
            None => Strength::Uniform(1.0),
        };
        let result = run(&mut buf, layout, strength);
        assert!(result.is_err(), "{layout:?} {len} {slice_len:?}");
        assert_eq!(bits_all(&buf), bits_all(&original[..len]));
    }
    // Control: the table does move these pixels, so an unchanged buffer is not a vacuous pass.
    let moved = wild_cube().eval([original[0], original[1], original[2]], TRI);
    assert_ne!(bits3(moved), bits3([original[0], original[1], original[2]]));
}

#[test]
fn apply_error_order() {
    // Both checks fail: the buffer length wins.
    let mut buf = [0.5f32; 10];
    let slice = [0.5f32; 3];
    assert_eq!(
        run(&mut buf, Layout::Rgba, Strength::PerPixel(&slice)),
        Err(ApplyError::Length {
            len: 10,
            channels: 4
        })
    );
    assert_eq!(
        run(&mut buf, Layout::Rgb, Strength::PerPixel(&slice)),
        Err(ApplyError::Length {
            len: 10,
            channels: 3
        })
    );
    // Control: only the slice is wrong.
    let mut buf = [0.5f32; 12];
    assert_eq!(
        run(&mut buf, Layout::Rgba, Strength::PerPixel(&slice[..2])),
        Err(ApplyError::StrengthLength {
            pixels: 3,
            found: 2
        })
    );
}

#[test]
fn apply_empty_buffers() {
    for layout in LAYOUTS {
        let mut empty: [f32; 0] = [];
        assert_eq!(run(&mut empty, layout, Strength::Uniform(1.0)), Ok(()));
        assert_eq!(run(&mut empty, layout, Strength::Uniform(0.5)), Ok(()));
        assert_eq!(run(&mut empty, layout, Strength::Uniform(0.0)), Ok(()));
        assert_eq!(run(&mut empty, layout, Strength::PerPixel(&[])), Ok(()));
        // Control: one value for no pixels is still a length mismatch.
        assert_eq!(
            run(&mut empty, layout, Strength::PerPixel(&[1.0])),
            Err(ApplyError::StrengthLength {
                pixels: 0,
                found: 1
            })
        );
    }
}

#[test]
fn apply_error_display() {
    let a = ApplyError::Length {
        len: 10,
        channels: 4,
    };
    let b = ApplyError::StrengthLength {
        pixels: 4,
        found: 3,
    };
    assert_eq!(
        a.to_string(),
        "pixel buffer length 10 is not a multiple of 4 channels"
    );
    assert_eq!(
        b.to_string(),
        "per-pixel strength has 3 values for 4 pixels"
    );
    for e in [&a, &b] {
        let text = e.to_string();
        assert!(!text.contains('\n') && !text.is_empty());
    }
    fn is_error<E: core::error::Error + Send + Sync + 'static>(_: &E) {}
    is_error(&a);
    assert_eq!(a.clone(), a);
    assert_ne!(a, b);
}

#[test]
fn apply_public_shape() {
    // `Apply` is built with a struct literal outside the crate; the types are `Copy`.
    let slice = [0.5f32; 2];
    let o = Apply {
        interp: TRI,
        strength: Strength::PerPixel(&slice),
    };
    let copy = o;
    assert_eq!(o, copy);
    let l = Layout::Bgra;
    assert_eq!(l, l.clone());
}

// ---- the cross-platform digest ------------------------------------------------------------

/// FNV-1a over the little-endian bytes of each sample's bits. A NaN colour sample is hashed as
/// one value, because DEC-006 relies on no NaN payload; an alpha sample is hashed as it is.
struct Fnv(u64);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0xCBF2_9CE4_8422_2325)
    }

    fn push_bits(&mut self, bits: u32) {
        for byte in bits.to_le_bytes() {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
}

/// The pinned hash of every output sample. One literal for every platform: a mismatch
/// anywhere is a contract failure, never a reason to pin a per-platform value.
const APPLY_F32_DIGEST: u64 = 0x147D_3FA7_0869_ABCC;

#[test]
fn apply_f32_digest_is_pinned() {
    let mut rng = XorShift(0x6A09_E667_F3BC_C908);
    let mut hash = Fnv::new();
    let mut count = 0usize;

    let specials = specials();
    let mut pixels: Vec<[f32; 3]> = Vec::new();
    for &r in &specials {
        for &g in &specials {
            for &b in &specials {
                pixels.push([r, g, b]);
            }
        }
    }
    for _ in 0..400 {
        pixels.push([rng.unit(), rng.unit(), rng.unit()]);
    }
    for _ in 0..200 {
        pixels.push([
            rng.finite_sample(),
            rng.finite_sample(),
            rng.finite_sample(),
        ]);
    }
    let per_pixel_cycle = [f32::NAN, -1.0, 0.0, 0.25, 1.0, 2.0];
    let per_pixel: Vec<f32> = (0..pixels.len())
        .map(|i| per_pixel_cycle[i % per_pixel_cycle.len()])
        .collect();

    for cube in &cubes() {
        let interps: &[Interp] = match cube.body {
            Body::D1(_) => &[TRI],
            _ => &[TRI, TET],
        };
        for layout in LAYOUTS {
            let step = samples_per_pixel(layout);
            for &interp in interps {
                let strengths = [
                    Strength::Uniform(0.0),
                    Strength::Uniform(0.37),
                    Strength::Uniform(1.0),
                    Strength::PerPixel(&per_pixel),
                ];
                for strength in strengths {
                    let mut buf = pack(layout, &pixels);
                    cube.apply_f32(&mut buf, layout, &opts(interp, strength))
                        .unwrap();
                    for (j, sample) in buf.iter().enumerate() {
                        let is_alpha = step == 4 && j % 4 == 3;
                        if sample.is_nan() && !is_alpha {
                            hash.push_bits(0x7FC0_0000);
                        } else {
                            hash.push_bits(sample.to_bits());
                        }
                    }
                    count += pixels.len();
                }
            }
        }
    }
    assert!(count > 100_000, "only {count} pixels");
    assert_eq!(
        hash.0, APPLY_F32_DIGEST,
        "apply output bits changed: {:#018X}",
        hash.0
    );
}
