//! The writer (SPEC-011): pinned bytes, digits, every refusal and its order, accepted text, the
//! tier-1 corpus and the error text. Nothing here reads a file at run time except the golden
//! file's bless, which runs only with `LUT_RS_BLESS=1` on the host.
#![allow(
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "test code over small, fixed-size inputs"
)]

#[allow(
    clippy::arithmetic_side_effects,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap,
    dead_code,
    reason = "shared with the fuzz crate; test tooling, not library code"
)]
#[path = "../fuzz/src/check.rs"]
mod check;

#[path = "support/golden.rs"]
mod golden;

use check::{check_write, explain_refusal, same_cube_bits};
use golden::golden_cube;
use lut_rs::__test_support::MAX_MAGNITUDE;
use lut_rs::{
    Body, Cube, Dialect, Domain, Lut1d, Lut3d, ParseOptions, Parsed, Precision, TextError,
    TextField, VideoRange, WarningKind, WriteError, WriteOptions, WriteTable, parse, write,
};
use std::collections::BTreeSet;

// ── helpers ─────────────────────────────────────────────────────────────────────────────────

fn opts(dialect: Dialect, precision: Precision) -> WriteOptions {
    WriteOptions { dialect, precision }
}

fn d3(n: u16) -> Cube {
    Cube::new(Body::D3(Lut3d::identity(n).unwrap()))
}

fn d1(n: u32) -> Cube {
    Cube::new(Body::D1(Lut1d::identity(n).unwrap()))
}

fn shaped(shaper: Lut1d, lut: Lut3d) -> Cube {
    Cube::new(Body::Shaped { shaper, lut })
}

fn text_of(cube: &Cube, dialect: Dialect, precision: Precision) -> String {
    write(cube, &opts(dialect, precision)).unwrap()
}

fn refused(cube: &Cube, dialect: Dialect, precision: Precision) -> WriteError {
    write(cube, &opts(dialect, precision)).unwrap_err()
}

fn adobe_rt(cube: &Cube) -> String {
    text_of(cube, Dialect::Adobe, Precision::RoundTrip)
}

fn read_options(strict: bool) -> ParseOptions {
    ParseOptions {
        strict,
        max_3d_size: 256,
        max_1d_size: 65_536,
    }
}

fn read(text: &str) -> Parsed {
    parse(text.as_bytes(), &read_options(false)).unwrap()
}

fn comment_error(index: usize, reason: TextError) -> WriteError {
    WriteError::Text {
        field: TextField::Comment { index },
        reason,
    }
}

fn title_error(reason: TextError) -> WriteError {
    WriteError::Text {
        field: TextField::Title,
        reason,
    }
}

fn key_error(index: usize, reason: TextError) -> WriteError {
    WriteError::Text {
        field: TextField::ExtraKey { index },
        reason,
    }
}

fn rest_error(index: usize, reason: TextError) -> WriteError {
    WriteError::Text {
        field: TextField::ExtraRest { index },
        reason,
    }
}

/// The table of a 3D cube of `n` with entry `index`, channel `channel` set to `value`.
fn d3_with(n: u16, index: usize, channel: usize, value: f32, domain: Domain) -> Lut3d {
    let mut table = Lut3d::identity(n).unwrap().table().to_vec();
    table[index][channel] = value;
    Lut3d::from_table(n, domain, table.into_boxed_slice()).unwrap()
}

fn d1_with(n: u32, index: usize, channel: usize, value: f32) -> Lut1d {
    let mut table = Lut1d::identity(n).unwrap().table().to_vec();
    table[index][channel] = value;
    Lut1d::from_table(n, Domain::UNIT, table.into_boxed_slice()).unwrap()
}

fn domain(lo: [f32; 3], hi: [f32; 3]) -> Domain {
    Domain::new(lo, hi).unwrap()
}

fn above_max() -> f32 {
    f32::from_bits(MAX_MAGNITUDE.to_bits() + 1)
}

/// The value as the writer prints it: the first number of the first row of a 2-entry 1D table.
fn digits(v: f32, precision: Precision) -> String {
    let lut = Lut1d::from_table(2, Domain::UNIT, vec![[v; 3], [0.0; 3]].into_boxed_slice());
    let cube = Cube::new(Body::D1(lut.unwrap()));
    let text = text_of(&cube, Dialect::Adobe, precision);
    let row = text.lines().nth(1).unwrap().to_string();
    let first = row.split(' ').next().unwrap().to_string();
    assert_eq!(row, format!("{first} {first} {first}"));
    first
}

// ── pinned bytes ────────────────────────────────────────────────────────────────────────────

#[test]
fn adobe_3d_identity_fixed6() {
    let got = text_of(&d3(2), Dialect::Adobe, Precision::Fixed(6));
    assert_eq!(
        got,
        "LUT_3D_SIZE 2\n0.000000 0.000000 0.000000\n1.000000 0.000000 0.000000\n0.000000 1.000000 0.000000\n1.000000 1.000000 0.000000\n0.000000 0.000000 1.000000\n1.000000 0.000000 1.000000\n0.000000 1.000000 1.000000\n1.000000 1.000000 1.000000\n"
    );
}

#[test]
fn adobe_3d_identity_roundtrip() {
    assert_eq!(
        adobe_rt(&d3(2)),
        "LUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n"
    );
}

#[test]
fn adobe_1d_domain_extra_fixed6() {
    let table = vec![[0.0; 3], [0.5; 3], [1.0; 3]].into_boxed_slice();
    let lut = Lut1d::from_table(3, domain([-0.0, 0.0, 0.0], [1.0, 2.0, 1.0]), table).unwrap();
    let mut cube = Cube::new(Body::D1(lut));
    cube.extra.push(("FOO".to_string(), "a b".to_string()));
    assert_eq!(
        text_of(&cube, Dialect::Adobe, Precision::Fixed(6)),
        "LUT_1D_SIZE 3\nDOMAIN_MIN -0 0 0\nDOMAIN_MAX 1 2 1\nFOO a b\n0.000000 0.000000 0.000000\n0.500000 0.500000 0.500000\n1.000000 1.000000 1.000000\n"
    );
}

#[test]
fn resolve_shaped_roundtrip() {
    let mut cube = shaped(Lut1d::identity(2).unwrap(), Lut3d::identity(2).unwrap());
    cube.comments.push(" made".to_string());
    cube.title = Some("t".to_string());
    cube.video_range = VideoRange {
        input: true,
        output: true,
    };
    assert_eq!(
        text_of(&cube, Dialect::Resolve, Precision::RoundTrip),
        "# made\nTITLE \"t\"\nLUT_1D_SIZE 2\nLUT_1D_INPUT_RANGE 0 1\nLUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 1\nLUT_IN_VIDEO_RANGE\nLUT_OUT_VIDEO_RANGE\n0 0 0\n1 1 1\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n"
    );
}

#[test]
fn resolve_unit_d3_reads_back_resolve() {
    let text = text_of(&d3(2), Dialect::Resolve, Precision::RoundTrip);
    assert!(text.contains("LUT_3D_INPUT_RANGE 0 1\n"), "{text}");
    assert_eq!(read(&text).cube.dialect, Dialect::Resolve);
    // The same cube in Adobe reads back as Adobe: the range is what tells them apart.
    assert_eq!(read(&adobe_rt(&d3(2))).cube.dialect, Dialect::Adobe);
}

#[test]
fn resolve_d1_and_d3_pinned() {
    let lut = Lut1d::from_table(
        2,
        domain([-0.5; 3], [2.0; 3]),
        vec![[0.0; 3], [1.0; 3]].into_boxed_slice(),
    )
    .unwrap();
    assert_eq!(
        text_of(
            &Cube::new(Body::D1(lut)),
            Dialect::Resolve,
            Precision::Fixed(2)
        ),
        "LUT_1D_SIZE 2\nLUT_1D_INPUT_RANGE -0.5 2\n0.00 0.00 0.00\n1.00 1.00 1.00\n"
    );
    let lut = d3_with(2, 7, 0, 0.5, domain([0.0; 3], [2.0; 3]));
    assert_eq!(
        text_of(
            &Cube::new(Body::D3(lut)),
            Dialect::Resolve,
            Precision::RoundTrip
        ),
        "LUT_3D_SIZE 2\nLUT_3D_INPUT_RANGE 0 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n0.5 1 1\n"
    );
}

#[test]
fn line_order_comments_title_size_domain_extra_rows() {
    let mut cube = d1(2);
    cube.comments = vec!["one".to_string(), String::new(), " three ".to_string()];
    cube.title = Some(" a # b ".to_string());
    cube.extra = vec![
        ("FOO".to_string(), String::new()),
        ("Bar".to_string(), "x  y".to_string()),
    ];
    assert_eq!(
        adobe_rt(&cube),
        "#one\n#\n# three \nTITLE \" a # b \"\nLUT_1D_SIZE 2\nFOO\nBar x  y\n0 0 0\n1 1 1\n"
    );
    let unit_with_domain = Cube::new(Body::D1(
        Lut1d::from_table(
            2,
            domain([0.0; 3], [2.0, 1.0, 1.0]),
            vec![[0.0; 3], [1.0; 3]].into_boxed_slice(),
        )
        .unwrap(),
    ));
    // A domain that differs in one bit is written as both lines.
    assert_eq!(
        adobe_rt(&unit_with_domain),
        "LUT_1D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 2 1 1\n0 0 0\n1 1 1\n"
    );
}

#[test]
fn negative_zero_in_unit_domain_is_written() {
    // `-0.0 == 0.0`, so a comparison by `==` would drop the sign.
    let lut = Lut1d::from_table(
        2,
        domain([0.0, -0.0, 0.0], [1.0; 3]),
        vec![[0.0; 3], [1.0; 3]].into_boxed_slice(),
    )
    .unwrap();
    let text = adobe_rt(&Cube::new(Body::D1(lut)));
    assert!(
        text.contains("DOMAIN_MIN 0 -0 0\nDOMAIN_MAX 1 1 1\n"),
        "{text}"
    );
    let back = read(&text);
    assert_eq!(
        match back.cube.body {
            Body::D1(l) => l.domain().lo().map(f32::to_bits),
            _ => panic!("not 1D"),
        },
        [0, (-0.0_f32).to_bits(), 0]
    );
}

#[test]
fn the_unit_domain_writes_no_domain_lines() {
    assert!(!adobe_rt(&d1(2)).contains("DOMAIN"));
    assert!(!adobe_rt(&d3(2)).contains("DOMAIN"));
}

#[test]
fn comments_are_written_exactly_and_lines_end_in_lf_only() {
    let mut cube = d3(2);
    cube.comments = vec!["x".to_string()];
    let text = adobe_rt(&cube);
    assert!(text.starts_with("#x\nLUT_3D_SIZE 2\n"));
    assert!(text.ends_with("1 1 1\n"));
    assert!(!text.contains('\r'));
    assert!(!text.contains("\n\n"));
}

// ── the golden file ─────────────────────────────────────────────────────────────────────────

const GOLDEN: &[u8] = include_bytes!("corpus/written/random9_roundtrip.cube");

#[test]
fn golden_bytes_match() {
    let got = adobe_rt(&golden_cube());
    if std::env::var_os("LUT_RS_BLESS").is_some() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/corpus/written/random9_roundtrip.cube"
        );
        std::fs::write(path, got.as_bytes()).unwrap();
        eprintln!("blessed {path}: rebuild and rerun without LUT_RS_BLESS to compare");
        return;
    }
    assert!(!GOLDEN.is_empty(), "the golden file is missing or empty");
    assert_eq!(
        std::str::from_utf8(GOLDEN).unwrap(),
        got,
        "the golden bytes differ from what the writer gives"
    );
}

#[test]
fn golden_file_reads_back_to_the_cube() {
    let back = read(std::str::from_utf8(GOLDEN).unwrap());
    same_cube_bits(&back.cube, &golden_cube()).unwrap();
}

// ── digits ──────────────────────────────────────────────────────────────────────────────────

#[test]
fn roundtrip_digits_pinned() {
    let rt = Precision::RoundTrip;
    assert_eq!(digits(0.1, rt), "0.1");
    assert_eq!(digits(1.0 / 3.0, rt), "0.33333334");
    assert_eq!(digits(-0.0, rt), "-0");
    let tiny = digits(f32::from_bits(1), rt);
    assert_eq!(tiny, format!("0.{}1", "0".repeat(44)));
    assert_eq!(tiny.len(), 47);
    let max = digits(MAX_MAGNITUDE, rt);
    assert_eq!(max, format!("1{}", "0".repeat(37)));
    assert_eq!(max.len(), 38);
    assert_eq!(digits(-MAX_MAGNITUDE, rt), format!("-1{}", "0".repeat(37)));
}

#[test]
fn fixed_rounds_half_even() {
    assert_eq!(digits(0.0078125, Precision::Fixed(6)), "0.007812");
    assert_eq!(digits(0.0234375, Precision::Fixed(6)), "0.023438");
    assert_eq!(digits(0.25, Precision::Fixed(1)), "0.2");
}

#[test]
fn fixed_zero_and_nine() {
    assert_eq!(digits(0.5, Precision::Fixed(0)), "0");
    assert_eq!(digits(1.5, Precision::Fixed(0)), "2");
    assert_eq!(digits(1.0 / 3.0, Precision::Fixed(9)), "0.333333343");
}

#[test]
fn fixed_negative_tiny() {
    assert_eq!(digits(-1e-7, Precision::Fixed(6)), "-0.000000");
    let text = text_of(
        &Cube::new(Body::D1(
            Lut1d::from_table(
                2,
                Domain::UNIT,
                vec![[-1e-7; 3], [0.0; 3]].into_boxed_slice(),
            )
            .unwrap(),
        )),
        Dialect::Adobe,
        Precision::Fixed(6),
    );
    match read(&text).cube.body {
        Body::D1(l) => assert_eq!(l.table()[0].map(f32::to_bits), [(-0.0_f32).to_bits(); 3]),
        _ => panic!("not 1D"),
    }
}

#[test]
fn domain_uses_roundtrip_digits_under_fixed() {
    let lut = Lut1d::from_table(
        2,
        domain([1e-7; 3], [2e-7; 3]),
        vec![[0.0; 3], [1.0; 3]].into_boxed_slice(),
    )
    .unwrap();
    let cube = Cube::new(Body::D1(lut));
    let text = text_of(&cube, Dialect::Adobe, Precision::Fixed(6));
    assert!(
        text.contains(
            "DOMAIN_MIN 0.0000001 0.0000001 0.0000001\nDOMAIN_MAX 0.0000002 0.0000002 0.0000002\n"
        ),
        "{text}"
    );
    let back = read(&text);
    match (&back.cube.body, &cube.body) {
        (Body::D1(a), Body::D1(b)) => {
            assert_eq!(
                a.domain().lo().map(f32::to_bits),
                b.domain().lo().map(f32::to_bits)
            );
            assert_eq!(
                a.domain().hi().map(f32::to_bits),
                b.domain().hi().map(f32::to_bits)
            );
        }
        _ => panic!("not 1D"),
    }
    // The same holds for a Resolve range.
    let text = text_of(&cube, Dialect::Resolve, Precision::Fixed(2));
    assert!(
        text.contains("LUT_1D_INPUT_RANGE 0.0000001 0.0000002\n"),
        "{text}"
    );
}

/// Both digit modes on one value: `RoundTrip` is bitwise, `Fixed(n)` stays inside its bound.
fn check_value(v: f32) {
    let cube = Cube::new(Body::D1(
        Lut1d::from_table(2, Domain::UNIT, vec![[v; 3], [0.0; 3]].into_boxed_slice()).unwrap(),
    ));
    check_write(&cube, Dialect::Adobe, Precision::RoundTrip);
    check_write(&cube, Dialect::Adobe, Precision::Fixed(6));
    for n in [0_u8, 1, 3, 9] {
        check_write(&cube, Dialect::Adobe, Precision::Fixed(n));
    }
}

#[test]
fn roundtrip_digits_sample() {
    let mut count = 0_u32;
    let mut bits = 0_u32;
    loop {
        let v = f32::from_bits(bits);
        if v.is_finite() && v.abs() <= MAX_MAGNITUDE {
            check_value(v);
            count += 1;
        }
        match bits.checked_add(65_521) {
            Some(next) => bits = next,
            None => break,
        }
    }
    assert!(count > 60_000, "{count} values checked");
    for v in [
        0.0,
        -0.0,
        f32::from_bits(1),
        -f32::from_bits(1),
        f32::MIN_POSITIVE,
        f32::from_bits(0x007F_FFFF),
        MAX_MAGNITUDE,
        -MAX_MAGNITUDE,
        1.0,
        -1.0,
        0.1,
        0.0078125,
        0.0234375,
        1e-7,
        -1e-7,
        1.0 / 3.0,
    ] {
        check_value(v);
    }
}

/// Every finite `f32` with `|v| <= MAX_MAGNITUDE`, written in cubes of 16^3 entries and read
/// back, bitwise. About four billion values: `just write-exhaustive` (release, threaded).
#[test]
#[ignore = "4.19 billion values: run with `just write-exhaustive`"]
fn roundtrip_digits_every_f32() {
    use std::sync::atomic::{AtomicU64, Ordering};
    let release = !cfg!(debug_assertions);
    assert!(release, "run this in release: `just write-exhaustive`");
    const SLICES: u32 = 4096;
    let next_slice = AtomicU64::new(0);
    let counted = AtomicU64::new(0);
    let failures = AtomicU64::new(0);
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let slice = next_slice.fetch_add(1, Ordering::Relaxed);
                    if slice >= u64::from(SLICES) {
                        return;
                    }
                    let low = (slice * (1 << 32) / u64::from(SLICES)) as u32;
                    let high = ((slice + 1) * (1 << 32) / u64::from(SLICES) - 1) as u32;
                    let mut batch: Vec<f32> = Vec::with_capacity(4096 * 3);
                    for bits in low..=high {
                        let v = f32::from_bits(bits);
                        if v.is_finite() && v.abs() <= MAX_MAGNITUDE {
                            batch.push(v);
                            if batch.len() == 4096 * 3 {
                                failures.fetch_add(flush(&batch, &counted), Ordering::Relaxed);
                                batch.clear();
                            }
                        }
                    }
                    // A short tail is padded with zeros, which are counted out again.
                    if !batch.is_empty() {
                        let real = batch.len() as u64;
                        batch.resize(4096 * 3, 0.0);
                        let bad = flush(&batch, &counted);
                        counted.fetch_sub(4096 * 3 - real, Ordering::Relaxed);
                        failures.fetch_add(bad, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    let count = counted.load(Ordering::Relaxed);
    let bad = failures.load(Ordering::Relaxed);
    println!("exhaustive: {count} values, {bad} failures");
    assert_eq!(bad, 0, "values that did not read back bitwise");
    assert_eq!(count, 4_192_304_006);

    /// Writes one 16^3 cube of `values` and returns how many entries read back differently.
    fn flush(values: &[f32], counted: &AtomicU64) -> u64 {
        let table: Vec<[f32; 3]> = values.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
        let lut = Lut3d::from_table(16, Domain::UNIT, table.into_boxed_slice()).unwrap();
        let cube = Cube::new(Body::D3(lut));
        let text = write(&cube, &opts(Dialect::Adobe, Precision::RoundTrip)).unwrap();
        counted.fetch_add(values.len() as u64, Ordering::Relaxed);
        let back = parse(text.as_bytes(), &read_options(false)).unwrap();
        let mut bad = 0;
        if let Body::D3(l) = &back.cube.body {
            for (a, b) in l.table().iter().zip(cube_table(&cube)) {
                if a.map(f32::to_bits) != b.map(f32::to_bits) {
                    bad += 1;
                }
            }
        } else {
            bad += 1;
        }
        bad
    }

    fn cube_table(cube: &Cube) -> &[[f32; 3]] {
        match &cube.body {
            Body::D3(l) => l.table(),
            _ => &[],
        }
    }
}

// ── refusals ────────────────────────────────────────────────────────────────────────────────

#[test]
fn precision_ten_refused() {
    for decimals in [10_u8, 11, 255] {
        assert_eq!(
            refused(&d3(2), Dialect::Adobe, Precision::Fixed(decimals)),
            WriteError::Precision { decimals }
        );
    }
    assert!(write(&d3(2), &opts(Dialect::Adobe, Precision::Fixed(9))).is_ok());
    assert!(write(&d3(2), &opts(Dialect::Adobe, Precision::Fixed(0))).is_ok());
}

#[test]
fn precision_default_is_fixed6() {
    assert_eq!(Precision::default(), Precision::Fixed(6));
}

#[test]
fn adobe_refuses_shaper() {
    let cube = shaped(Lut1d::identity(2).unwrap(), Lut3d::identity(2).unwrap());
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        WriteError::ShaperNeedsResolve
    );
    assert!(write(&cube, &opts(Dialect::Resolve, Precision::RoundTrip)).is_ok());
}

#[test]
fn adobe_refuses_video_input() {
    let mut cube = d3(2);
    cube.video_range.input = true;
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        WriteError::VideoRangeNeedsResolve
    );
    let text = text_of(&cube, Dialect::Resolve, Precision::RoundTrip);
    assert!(text.contains("LUT_IN_VIDEO_RANGE\n") && !text.contains("LUT_OUT_VIDEO_RANGE"));
    assert!(read(&text).cube.video_range.input);
}

#[test]
fn adobe_refuses_video_output() {
    let mut cube = d1(2);
    cube.video_range.output = true;
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        WriteError::VideoRangeNeedsResolve
    );
    let text = text_of(&cube, Dialect::Resolve, Precision::RoundTrip);
    assert!(text.contains("LUT_OUT_VIDEO_RANGE\n") && !text.contains("LUT_IN_VIDEO_RANGE"));
}

#[test]
fn writing_resolve_from_an_adobe_cube_is_a_conversion() {
    let cube = d3(2);
    assert_eq!(cube.dialect, Dialect::Adobe);
    let back = read(&text_of(&cube, Dialect::Resolve, Precision::RoundTrip));
    assert_eq!(back.cube.dialect, Dialect::Resolve);
}

#[test]
fn comment_line_break_refused() {
    for bad in ["a\nb", "a\rb", "\n", "\r\n"] {
        let mut cube = d3(2);
        cube.comments = vec!["fine".to_string(), bad.to_string()];
        assert_eq!(
            refused(&cube, Dialect::Adobe, Precision::RoundTrip),
            comment_error(1, TextError::LineBreak),
            "{bad:?}"
        );
    }
}

#[test]
fn comment_too_long_refused_at_250() {
    let mut cube = d3(2);
    cube.comments = vec!["x".repeat(250)];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        comment_error(0, TextError::TooLong { len: 251 })
    );
    // Bytes count, not characters: 125 two-byte characters make a 251-byte line.
    cube.comments = vec!["\u{e9}".repeat(125)];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        comment_error(0, TextError::TooLong { len: 251 })
    );
}

#[test]
fn comment_249_accepted() {
    let mut cube = d3(2);
    cube.comments = vec!["x".repeat(249)];
    let text = adobe_rt(&cube);
    assert_eq!(text.lines().next().unwrap().len(), 250);
    let back = read(&text);
    assert_eq!(back.cube.comments, cube.comments);
    assert!(back.warnings.is_empty());
}

#[test]
fn title_quote_refused() {
    let mut cube = d3(2);
    cube.title = Some("a\"b".to_string());
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        title_error(TextError::Quote)
    );
}

#[test]
fn title_line_break_refused() {
    for bad in ["a\nb", "a\rb"] {
        let mut cube = d3(2);
        cube.title = Some(bad.to_string());
        assert_eq!(
            refused(&cube, Dialect::Adobe, Precision::RoundTrip),
            title_error(TextError::LineBreak)
        );
    }
    // A quote is reported before a line break.
    let mut cube = d3(2);
    cube.title = Some("\"\n".to_string());
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        title_error(TextError::Quote)
    );
}

#[test]
fn title_too_long() {
    let mut cube = d3(2);
    cube.title = Some("t".repeat(243));
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        title_error(TextError::TooLong { len: 251 })
    );
    // 8 + 242 = 250 is the longest line.
    cube.title = Some("t".repeat(242));
    let text = adobe_rt(&cube);
    assert_eq!(text.lines().next().unwrap().len(), 250);
    assert_eq!(read(&text).cube.title, cube.title);
}

#[test]
fn resolve_per_channel_lo_refused() {
    let cube = Cube::new(Body::D3(d3_with(
        2,
        0,
        0,
        0.0,
        domain([0.0, 0.0, 0.1], [1.0; 3]),
    )));
    assert_eq!(
        refused(&cube, Dialect::Resolve, Precision::RoundTrip),
        WriteError::PerChannelDomain {
            table: WriteTable::Lut3d
        }
    );
    // Adobe holds a domain per channel.
    assert!(write(&cube, &opts(Dialect::Adobe, Precision::RoundTrip)).is_ok());
    let one = Cube::new(Body::D1(
        Lut1d::from_table(
            2,
            domain([0.1, 0.0, 0.0], [1.0; 3]),
            vec![[0.0; 3], [1.0; 3]].into_boxed_slice(),
        )
        .unwrap(),
    ));
    assert_eq!(
        refused(&one, Dialect::Resolve, Precision::RoundTrip),
        WriteError::PerChannelDomain {
            table: WriteTable::Lut1d
        }
    );
}

#[test]
fn resolve_per_channel_hi_refused() {
    let cube = Cube::new(Body::D3(d3_with(
        2,
        0,
        0,
        0.0,
        domain([0.0; 3], [1.0, 2.0, 1.0]),
    )));
    assert_eq!(
        refused(&cube, Dialect::Resolve, Precision::RoundTrip),
        WriteError::PerChannelDomain {
            table: WriteTable::Lut3d
        }
    );
}

#[test]
fn resolve_negative_zero_mix_refused() {
    // `-0.0 == 0.0`, but the bits differ and the range would keep only one of them.
    let cube = Cube::new(Body::D3(d3_with(
        2,
        0,
        0,
        0.0,
        domain([-0.0, 0.0, 0.0], [1.0; 3]),
    )));
    assert_eq!(
        refused(&cube, Dialect::Resolve, Precision::RoundTrip),
        WriteError::PerChannelDomain {
            table: WriteTable::Lut3d
        }
    );
    // All three `-0.0` is a uniform range and is written.
    let uniform = Cube::new(Body::D3(d3_with(2, 0, 0, 0.0, domain([-0.0; 3], [1.0; 3]))));
    let text = text_of(&uniform, Dialect::Resolve, Precision::RoundTrip);
    assert!(text.contains("LUT_3D_INPUT_RANGE -0 1\n"), "{text}");
}

#[test]
fn resolve_per_channel_names_the_shaper_first() {
    let bad = domain([0.0, 0.0, 0.1], [1.0; 3]);
    let shaper = Lut1d::from_table(2, bad, vec![[0.0; 3], [1.0; 3]].into_boxed_slice()).unwrap();
    let both = shaped(shaper.clone(), d3_with(2, 0, 0, 0.0, bad));
    assert_eq!(
        refused(&both, Dialect::Resolve, Precision::RoundTrip),
        WriteError::PerChannelDomain {
            table: WriteTable::Lut1d
        }
    );
    let only_lut = shaped(Lut1d::identity(2).unwrap(), d3_with(2, 0, 0, 0.0, bad));
    assert_eq!(
        refused(&only_lut, Dialect::Resolve, Precision::RoundTrip),
        WriteError::PerChannelDomain {
            table: WriteTable::Lut3d
        }
    );
}

#[test]
fn domain_too_large_refused() {
    let cases = [
        domain([0.0; 3], [2e37; 3]),
        domain([-2e37, 0.0, 0.0], [1.0; 3]),
        domain([0.0; 3], [1.0, 1.0, above_max()]),
    ];
    for d in cases {
        let cube = Cube::new(Body::D3(d3_with(2, 0, 0, 0.0, d)));
        for dialect in [Dialect::Adobe, Dialect::Resolve] {
            let got = write(&cube, &opts(dialect, Precision::RoundTrip));
            // The per-channel check comes first in Resolve; uniform cases reach the size check.
            match (dialect, got) {
                (Dialect::Resolve, Err(WriteError::PerChannelDomain { .. })) => {}
                (_, Err(e)) => assert_eq!(
                    e,
                    WriteError::DomainTooLarge {
                        table: WriteTable::Lut3d
                    }
                ),
                (_, Ok(text)) => panic!("accepted: {text}"),
            }
        }
    }
    // A uniform large range in Resolve, and the 1D table.
    let cube = Cube::new(Body::D3(d3_with(2, 0, 0, 0.0, domain([0.0; 3], [2e37; 3]))));
    assert_eq!(
        refused(&cube, Dialect::Resolve, Precision::RoundTrip),
        WriteError::DomainTooLarge {
            table: WriteTable::Lut3d
        }
    );
    let one = Cube::new(Body::D1(
        Lut1d::from_table(
            2,
            domain([0.0; 3], [2e37; 3]),
            vec![[0.0; 3], [1.0; 3]].into_boxed_slice(),
        )
        .unwrap(),
    ));
    assert_eq!(
        refused(&one, Dialect::Adobe, Precision::RoundTrip),
        WriteError::DomainTooLarge {
            table: WriteTable::Lut1d
        }
    );
    // The limit itself is accepted and reads back.
    let edge = Cube::new(Body::D3(d3_with(
        2,
        0,
        0,
        0.0,
        domain([-MAX_MAGNITUDE; 3], [MAX_MAGNITUDE; 3]),
    )));
    for dialect in [Dialect::Adobe, Dialect::Resolve] {
        let text = text_of(&edge, dialect, Precision::RoundTrip);
        same_cube_bits(&read(&text).cube, &{
            let mut c = edge.clone();
            c.dialect = dialect;
            c
        })
        .unwrap();
    }
}

#[test]
fn extra_key_cases() {
    let refuse = [
        "",
        "FO O",
        "FO#O",
        "TITLE",
        "Title",
        "lut_3d_size",
        "nan",
        "Inf",
        "INFINITY",
        "2FOO",
        "_FOO",
        "FO\tO",
        "FO\nO",
        "FO\rO",
        "-X",
        ".X",
        "+X",
        "DOMAIN_MAX",
        "\u{d6}X",
        "#",
    ];
    for key in refuse {
        let mut cube = d3(2);
        cube.extra = vec![(key.to_string(), String::new())];
        assert_eq!(
            refused(&cube, Dialect::Adobe, Precision::RoundTrip),
            key_error(0, TextError::NotUnknownKeyword),
            "{key:?}"
        );
    }
    let accept = [
        "F\"OO",
        "FOO\u{7f}",
        "foo",
        "NANA",
        "INFO",
        "FOO-BAR",
        "X_Y",
        "A",
    ];
    for key in accept {
        let mut cube = d3(2);
        cube.extra = vec![(key.to_string(), "r".to_string())];
        let text = adobe_rt(&cube);
        let back = read(&text);
        assert_eq!(back.cube.extra, cube.extra, "{key:?}");
        same_cube_bits(&back.cube, &cube).unwrap();
    }
    let mut cube = d3(2);
    cube.extra = vec![("FO\u{d6}".to_string(), String::new())];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        key_error(0, TextError::NonAscii)
    );
}

#[test]
fn extra_rest_cases() {
    let refuse = [
        ("a\nb", TextError::LineBreak),
        ("a\rb", TextError::LineBreak),
        ("a#b", TextError::Hash),
        ("#", TextError::Hash),
        (" a", TextError::Padding),
        ("a\t", TextError::Padding),
        ("\t", TextError::Padding),
        (" ", TextError::Padding),
        ("\u{e9}", TextError::NonAscii),
    ];
    for (rest, reason) in refuse {
        let mut cube = d3(2);
        cube.extra = vec![("FOO".to_string(), rest.to_string())];
        assert_eq!(
            refused(&cube, Dialect::Adobe, Precision::RoundTrip),
            rest_error(0, reason),
            "{rest:?}"
        );
    }
    for rest in ["", "a  b", "a\tb", "\"x\"", "a\u{1}b", "a\u{7f}", "x y z"] {
        let mut cube = d3(2);
        cube.extra = vec![("FOO".to_string(), rest.to_string())];
        let back = read(&adobe_rt(&cube));
        assert_eq!(back.cube.extra, cube.extra, "{rest:?}");
    }
}

#[test]
fn extra_line_length() {
    let mut cube = d3(2);
    // `FOO ` is 4 bytes, so 246 more make 250.
    cube.extra = vec![("FOO".to_string(), "r".repeat(246))];
    let text = adobe_rt(&cube);
    assert_eq!(text.lines().nth(1).unwrap().len(), 250);
    assert_eq!(read(&text).cube.extra, cube.extra);
    cube.extra = vec![("FOO".to_string(), "r".repeat(247))];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        rest_error(0, TextError::TooLong { len: 251 })
    );
    // A key alone: no separator is written for an empty rest.
    cube.extra = vec![("K".repeat(250), String::new())];
    assert!(write(&cube, &opts(Dialect::Adobe, Precision::RoundTrip)).is_ok());
    cube.extra = vec![("K".repeat(251), String::new())];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        rest_error(0, TextError::TooLong { len: 251 })
    );
}

#[test]
fn value_too_large_at_index_and_channel() {
    let cube = Cube::new(Body::D3(d3_with(3, 5, 2, above_max(), Domain::UNIT)));
    let expected = WriteError::ValueTooLarge {
        table: WriteTable::Lut3d,
        index: 5,
        channel: 2,
    };
    for dialect in [Dialect::Adobe, Dialect::Resolve] {
        for precision in [Precision::RoundTrip, Precision::Fixed(6)] {
            assert_eq!(refused(&cube, dialect, precision), expected);
        }
    }
    let negative = Cube::new(Body::D3(d3_with(3, 26, 0, -above_max(), Domain::UNIT)));
    assert_eq!(
        refused(&negative, Dialect::Adobe, Precision::RoundTrip),
        WriteError::ValueTooLarge {
            table: WriteTable::Lut3d,
            index: 26,
            channel: 0
        }
    );
    let max = Cube::new(Body::D3(d3_with(3, 5, 2, MAX_MAGNITUDE, Domain::UNIT)));
    same_cube_bits(&read(&adobe_rt(&max)).cube, &max).unwrap();
    let one = Cube::new(Body::D1(d1_with(4, 3, 1, f32::MAX)));
    assert_eq!(
        refused(&one, Dialect::Adobe, Precision::RoundTrip),
        WriteError::ValueTooLarge {
            table: WriteTable::Lut1d,
            index: 3,
            channel: 1
        }
    );
}

#[test]
fn shaper_value_reported_before_lut_value() {
    let cube = shaped(
        d1_with(2, 1, 0, above_max()),
        d3_with(2, 0, 0, above_max(), Domain::UNIT),
    );
    assert_eq!(
        refused(&cube, Dialect::Resolve, Precision::RoundTrip),
        WriteError::ValueTooLarge {
            table: WriteTable::Lut1d,
            index: 1,
            channel: 0
        }
    );
    // Without a bad shaper value the 3D table is named.
    let only_lut = shaped(
        Lut1d::identity(2).unwrap(),
        d3_with(2, 4, 1, above_max(), Domain::UNIT),
    );
    assert_eq!(
        refused(&only_lut, Dialect::Resolve, Precision::RoundTrip),
        WriteError::ValueTooLarge {
            table: WriteTable::Lut3d,
            index: 4,
            channel: 1
        }
    );
}

// ── order: each rule with two faults ────────────────────────────────────────────────────────

#[test]
fn precision_before_dialect() {
    let cube = shaped(Lut1d::identity(2).unwrap(), Lut3d::identity(2).unwrap());
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::Fixed(10)),
        WriteError::Precision { decimals: 10 }
    );
}

#[test]
fn dialect_before_text() {
    let mut cube = shaped(Lut1d::identity(2).unwrap(), Lut3d::identity(2).unwrap());
    cube.comments = vec!["a\nb".to_string()];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        WriteError::ShaperNeedsResolve
    );
    let mut flagged = d3(2);
    flagged.video_range.input = true;
    flagged.title = Some("\"".to_string());
    assert_eq!(
        refused(&flagged, Dialect::Adobe, Precision::RoundTrip),
        WriteError::VideoRangeNeedsResolve
    );
    // The shaper is reported before the flags.
    let mut both = shaped(Lut1d::identity(2).unwrap(), Lut3d::identity(2).unwrap());
    both.video_range.output = true;
    assert_eq!(
        refused(&both, Dialect::Adobe, Precision::RoundTrip),
        WriteError::ShaperNeedsResolve
    );
}

#[test]
fn comment_before_title() {
    let mut cube = d3(2);
    cube.comments = vec!["ok".to_string(), "a\rb".to_string()];
    cube.title = Some("\"".to_string());
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        comment_error(1, TextError::LineBreak)
    );
    // Comments are checked in turn: a later fault of another kind does not jump the queue.
    cube.comments = vec!["x".repeat(250), "a\nb".to_string()];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        comment_error(0, TextError::TooLong { len: 251 })
    );
}

#[test]
fn title_before_range() {
    let mut cube = Cube::new(Body::D3(d3_with(
        2,
        0,
        0,
        0.0,
        domain([0.0, 0.0, 0.1], [1.0; 3]),
    )));
    cube.title = Some("\"".to_string());
    assert_eq!(
        refused(&cube, Dialect::Resolve, Precision::RoundTrip),
        title_error(TextError::Quote)
    );
}

#[test]
fn range_before_extra() {
    let mut cube = Cube::new(Body::D3(d3_with(
        2,
        0,
        0,
        0.0,
        domain([0.0, 0.0, 0.1], [1.0; 3]),
    )));
    cube.extra = vec![("2X".to_string(), String::new())];
    assert_eq!(
        refused(&cube, Dialect::Resolve, Precision::RoundTrip),
        WriteError::PerChannelDomain {
            table: WriteTable::Lut3d
        }
    );
    // Within the range checks: the per-channel check precedes the size check.
    let both = Cube::new(Body::D3(d3_with(
        2,
        0,
        0,
        0.0,
        domain([0.0, 0.0, 0.1], [2e37; 3]),
    )));
    assert_eq!(
        refused(&both, Dialect::Resolve, Precision::RoundTrip),
        WriteError::PerChannelDomain {
            table: WriteTable::Lut3d
        }
    );
    // The domain size check precedes the extra lines in Adobe too.
    let mut big = Cube::new(Body::D3(d3_with(2, 0, 0, 0.0, domain([0.0; 3], [2e37; 3]))));
    big.extra = vec![("2X".to_string(), String::new())];
    assert_eq!(
        refused(&big, Dialect::Adobe, Precision::RoundTrip),
        WriteError::DomainTooLarge {
            table: WriteTable::Lut3d
        }
    );
}

#[test]
fn extra_key_before_its_rest() {
    let mut cube = d3(2);
    cube.extra = vec![("2X".to_string(), "a\nb".to_string())];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        key_error(0, TextError::NotUnknownKeyword)
    );
    // An entry is finished before the next one starts.
    cube.extra = vec![
        ("OK".to_string(), "a#b".to_string()),
        ("2X".to_string(), String::new()),
    ];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        rest_error(0, TextError::Hash)
    );
    // Within a rest: line break, hash, padding, non-ASCII, then length.
    cube.extra = vec![("OK".to_string(), " \u{e9}#\n".to_string())];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        rest_error(0, TextError::LineBreak)
    );
    cube.extra = vec![("OK".to_string(), " \u{e9}#".to_string())];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        rest_error(0, TextError::Hash)
    );
    cube.extra = vec![("OK".to_string(), format!(" \u{e9}{}", "r".repeat(300)))];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        rest_error(0, TextError::Padding)
    );
    cube.extra = vec![("OK".to_string(), format!("\u{e9}{}", "r".repeat(300)))];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        rest_error(0, TextError::NonAscii)
    );
}

#[test]
fn extra_before_values() {
    let mut cube = Cube::new(Body::D3(d3_with(2, 0, 0, above_max(), Domain::UNIT)));
    cube.extra = vec![("2X".to_string(), String::new())];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        key_error(0, TextError::NotUnknownKeyword)
    );
    cube.extra.clear();
    cube.comments = vec!["a\nb".to_string()];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        comment_error(0, TextError::LineBreak)
    );
}

#[test]
fn domain_before_values() {
    let cube = Cube::new(Body::D3(d3_with(
        2,
        0,
        0,
        above_max(),
        domain([0.0; 3], [2e37; 3]),
    )));
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        WriteError::DomainTooLarge {
            table: WriteTable::Lut3d
        }
    );
}

// ── accepted text, the corpus, error text ───────────────────────────────────────────────────

#[test]
fn text_accepted_round_trips() {
    // ASCII only: no warnings in either mode.
    let mut cube = d3(2);
    cube.comments = vec![
        "\ttab".to_string(),
        "ctl\u{1}\u{7f}".to_string(),
        String::new(),
        " spaced ".to_string(),
    ];
    cube.title = Some("t # x".to_string());
    let text = adobe_rt(&cube);
    let back = read(&text);
    same_cube_bits(&back.cube, &cube).unwrap();
    assert_eq!(back.warnings, vec![]);
    let strict = parse(text.as_bytes(), &read_options(true)).unwrap();
    assert_eq!(strict.warnings, vec![]);
    same_cube_bits(&strict.cube, &cube).unwrap();

    // An empty title.
    cube.title = Some(String::new());
    let text = adobe_rt(&cube);
    assert!(text.contains("TITLE \"\"\n"));
    same_cube_bits(&read(&text).cube, &cube).unwrap();

    // Quotes and control bytes in an extra line: kept exactly, with the one warning.
    cube.extra = vec![("F\"O\u{1}".to_string(), "\"a\u{1}b\"".to_string())];
    let back = read(&adobe_rt(&cube));
    same_cube_bits(&back.cube, &cube).unwrap();
    assert_eq!(
        back.warnings.iter().map(|w| w.kind).collect::<Vec<_>>(),
        vec![WarningKind::UnknownKeyword]
    );

    // Non-ASCII text: read back exactly, with the warning; strict mode refuses it.
    let mut cube = d3(2);
    cube.comments = vec!["caf\u{e9}".to_string()];
    cube.title = Some("na\u{ef}ve".to_string());
    let text = adobe_rt(&cube);
    let back = read(&text);
    same_cube_bits(&back.cube, &cube).unwrap();
    assert_eq!(
        back.warnings.iter().map(|w| w.kind).collect::<Vec<_>>(),
        vec![WarningKind::NonAsciiText]
    );
    assert!(parse(text.as_bytes(), &read_options(true)).is_err());
}

macro_rules! tier1 {
    ($($name:literal),* $(,)?) => {
        vec![$(($name, &include_bytes!(concat!("corpus/tier1/", $name))[..])),*]
    };
}

fn tier1() -> Vec<(&'static str, &'static [u8])> {
    tier1![
        "blank_lines.cube",
        "bom.cube",
        "comment_indented.cube",
        "comment_indented_tab.cube",
        "comment_invalid_utf8.cube",
        "comment_mentions_lut_rs.cube",
        "comment_non_ascii.cube",
        "comment_trailing.cube",
        "comments.cube",
        "crlf.cube",
        "domain_and_range.cube",
        "domain_and_shaper.cube",
        "domain_min_eq_max.cube",
        "domain_min_ge_max.cube",
        "domain_only.cube",
        "encoding_after_data.cube",
        "encoding_duplicate.cube",
        "encoding_malformed.cube",
        "encoding_unknown_side.cube",
        "encoding_valid.cube",
        "encoding_version.cube",
        "gamma2_17.cube",
        "identity_17.cube",
        "identity_1d_17.cube",
        "identity_1d_2.cube",
        "identity_2.cube",
        "identity_33.cube",
        "input_range_1d.cube",
        "input_range_inverted.cube",
        "input_range_only.cube",
        "input_range_unused.cube",
        "invert_17.cube",
        "keyword_after_data.cube",
        "keyword_case.cube",
        "keyword_repeated.cube",
        "keyword_unknown.cube",
        "lone_cr.cube",
        "long_line.cube",
        "long_line_250.cube",
        "no_trailing_newline.cube",
        "non_ascii.cube",
        "number_1e37.cube",
        "number_hex.cube",
        "number_inf.cube",
        "number_leading_dot.cube",
        "number_leading_zeros.cube",
        "number_nan.cube",
        "number_negative_zero.cube",
        "number_plus_sign.cube",
        "number_too_large.cube",
        "number_trailing_dot.cube",
        "out_of_range.cube",
        "rows_1d_wrong.cube",
        "rows_extra.cube",
        "rows_shaper_short.cube",
        "rows_short.cube",
        "saturation_half_17.cube",
        "shaper_3d.cube",
        "shaper_3d_reversed.cube",
        "shaper_ranges.cube",
        "size_1.cube",
        "size_1d_65537.cube",
        "size_257.cube",
        "size_huge.cube",
        "swap_rb_17.cube",
        "title_quoted.cube",
        "title_unquoted.cube",
        "video_range.cube",
        "whitespace_padding.cube",
    ]
}

#[test]
fn tier1_parse_write_parse() {
    let manifest = include_str!("corpus/tier1/MANIFEST.tsv");
    let listed: BTreeSet<&str> = manifest
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("file\t"))
        .filter_map(|l| l.split('\t').next())
        .collect();
    let files = tier1();
    let embedded: BTreeSet<&str> = files.iter().map(|(n, _)| *n).collect();
    assert_eq!(
        listed, embedded,
        "the embedded list must match the manifest"
    );
    let (mut written, mut refusals) = (0, 0);
    for (name, bytes) in files {
        let Ok(parsed) = parse(bytes, &read_options(false)) else {
            continue;
        };
        let cube = parsed.cube;
        let o = opts(cube.dialect, Precision::RoundTrip);
        match write(&cube, &o) {
            Ok(text) => {
                let back = parse(text.as_bytes(), &read_options(false))
                    .unwrap_or_else(|e| panic!("{name}: written text does not parse: {e:?}"));
                same_cube_bits(&back.cube, &cube).unwrap_or_else(|e| panic!("{name}: {e}"));
                assert_eq!(explain_refusal(&cube, &o), None, "{name}");
                written += 1;
            }
            Err(e) => {
                assert_eq!(Some(e), explain_refusal(&cube, &o), "{name}");
                refusals += 1;
            }
        }
        check_write(&cube, cube.dialect, Precision::RoundTrip);
        check_write(&cube, cube.dialect, Precision::Fixed(6));
    }
    assert!(written >= 30, "{written} files written, {refusals} refused");
}

#[test]
fn write_error_display_is_pinned() {
    let cases: [(WriteError, &str); 22] = [
        (
            WriteError::Precision { decimals: 10 },
            "Fixed(10) is not supported: decimals are 0 to 9",
        ),
        (
            WriteError::ShaperNeedsResolve,
            "the Adobe dialect cannot hold a shaper: write Resolve",
        ),
        (
            WriteError::VideoRangeNeedsResolve,
            "the Adobe dialect cannot hold video-range flags: write Resolve",
        ),
        (
            comment_error(2, TextError::LineBreak),
            "comment 2 contains a line break",
        ),
        (
            comment_error(0, TextError::TooLong { len: 251 }),
            "comment 0 would make a line of 251 bytes, over 250",
        ),
        (
            comment_error(1, TextError::EncodingMarker),
            "comment 1 comment would be read as the lut-rs encoding comment",
        ),
        (
            title_error(TextError::Quote),
            "title contains a double quote",
        ),
        (
            title_error(TextError::LineBreak),
            "title contains a line break",
        ),
        (
            title_error(TextError::TooLong { len: 300 }),
            "title would make a line of 300 bytes, over 250",
        ),
        (
            key_error(1, TextError::NotUnknownKeyword),
            "extra key 1 would not read back as an unknown keyword",
        ),
        (
            key_error(1, TextError::NonAscii),
            "extra key 1 contains non-ASCII text",
        ),
        (
            rest_error(3, TextError::LineBreak),
            "extra rest 3 contains a line break",
        ),
        (rest_error(3, TextError::Hash), "extra rest 3 contains #"),
        (
            rest_error(3, TextError::Padding),
            "extra rest 3 starts or ends with a space or tab",
        ),
        (
            rest_error(3, TextError::NonAscii),
            "extra rest 3 contains non-ASCII text",
        ),
        (
            rest_error(0, TextError::TooLong { len: 251 }),
            "extra rest 0 would make a line of 251 bytes, over 250",
        ),
        (
            WriteError::PerChannelDomain {
                table: WriteTable::Lut1d,
            },
            "the Resolve dialect holds one input range, but the 1D table domain differs by channel",
        ),
        (
            WriteError::PerChannelDomain {
                table: WriteTable::Lut3d,
            },
            "the Resolve dialect holds one input range, but the 3D table domain differs by channel",
        ),
        (
            WriteError::DomainTooLarge {
                table: WriteTable::Lut1d,
            },
            "a 1D table domain bound is larger in magnitude than 1e37, which the reader refuses",
        ),
        (
            WriteError::DomainTooLarge {
                table: WriteTable::Lut3d,
            },
            "a 3D table domain bound is larger in magnitude than 1e37, which the reader refuses",
        ),
        (
            WriteError::ValueTooLarge {
                table: WriteTable::Lut3d,
                index: 5,
                channel: 2,
            },
            "3D table entry 5, channel 2, is larger in magnitude than 1e37, which the reader refuses",
        ),
        (
            WriteError::ValueTooLarge {
                table: WriteTable::Lut1d,
                index: 0,
                channel: 0,
            },
            "1D table entry 0, channel 0, is larger in magnitude than 1e37, which the reader refuses",
        ),
    ];
    for (error, text) in cases {
        let shown = error.to_string();
        assert_eq!(shown, text);
        assert!(!shown.contains('\n') && !shown.ends_with(' '));
    }
}

#[test]
fn error_type_traits() {
    fn is_error<T: core::error::Error + Send + Sync + Clone + PartialEq>() {}
    is_error::<WriteError>();
    let o = WriteOptions {
        dialect: Dialect::Adobe,
        precision: Precision::default(),
    };
    assert_eq!(o, o);
}

#[test]
fn reasons_within_one_text_are_checked_in_order() {
    // A comment that is both too long and has a line break: the line break comes first.
    let mut cube = d3(2);
    cube.comments = vec![format!("{}\n", "x".repeat(300))];
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        comment_error(0, TextError::LineBreak)
    );
    // The same for the title, whose line break comes before its length.
    cube.comments.clear();
    cube.title = Some(format!("{}\n", "x".repeat(300)));
    assert_eq!(
        refused(&cube, Dialect::Adobe, Precision::RoundTrip),
        title_error(TextError::LineBreak)
    );
    // A key that does not start a keyword is `NotUnknownKeyword` even when it is also non-ASCII,
    // and an ASCII start with non-ASCII later is `NonAscii`.
    cube.title = None;
    for (key, reason) in [
        ("\u{d6}", TextError::NotUnknownKeyword),
        ("2\u{d6}", TextError::NotUnknownKeyword),
        ("nan\u{d6}", TextError::NonAscii),
        ("F\u{d6}\u{d6}", TextError::NonAscii),
        // A character that disqualifies the key wins over non-ASCII text, wherever it is.
        ("F#\u{d6}", TextError::NotUnknownKeyword),
        ("F\u{d6}#", TextError::NotUnknownKeyword),
        ("F\u{d6}\n", TextError::NotUnknownKeyword),
        ("F\u{d6}\r", TextError::NotUnknownKeyword),
        ("_\u{d6}", TextError::NotUnknownKeyword),
        ("F\u{d6} ", TextError::NotUnknownKeyword),
        ("F\u{d6}\t", TextError::NotUnknownKeyword),
        ("TITLE\u{d6}x", TextError::NonAscii),
    ] {
        cube.extra = vec![(key.to_string(), String::new())];
        assert_eq!(
            refused(&cube, Dialect::Adobe, Precision::RoundTrip),
            key_error(0, reason),
            "{key:?}"
        );
    }
}
