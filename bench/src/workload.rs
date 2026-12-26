//! The fixed workload and the timed runs (SPEC-023, DEC-010): six apply paths on a 33-cubed table
//! and the parse of a 65-cubed file, all deterministic.

use lut_rs::{
    Apply, ApplyError, Body, Cube, Dialect, Domain, Interp, Layout, Lut1d, Lut3d, ParseOptions,
    Precision, Strength, WriteOptions, parse, write,
};
use std::hint::black_box;
use std::time::Instant;

/// Pixels in each apply buffer.
pub const PIXELS: usize = 1_000_000;

/// Timed repetitions of each path; the best is kept.
pub const REPS: usize = 7;

/// Lattice points per side of the table the apply paths use.
const APPLY_SIZE: u16 = 33;

/// Lattice points per side of the table that is written and parsed.
const PARSE_SIZE: u16 = 65;

/// The length of that table's text; any other length means the writer changed.
const PARSE_TEXT_LEN: usize = 7_414_890;

/// The seed of the pixel generator.
const SEED: u64 = 12345;

/// The result lines, in order.
pub const PATHS: [&str; 11] = [
    "tetrahedral_u16_rgb",
    "tetrahedral_u8_rgb",
    "tetrahedral_f32_rgb",
    "trilinear_u16_rgb",
    "trilinear_u8_rgb",
    "trilinear_f32_rgb",
    "parse_65",
    // SPEC-035 experiment: bodies the u16 tables serve.
    "shaped_tetrahedral_u16_rgb",
    "shaped_trilinear_u16_rgb",
    "d1_uniform_u16_rgb",
    "d1_perpixel_u16_rgb",
];

/// The inputs of every path.
pub struct Inputs {
    pub cube: Cube,
    pub shaped: Cube,
    pub d1: Cube,
    pub slice: Vec<f32>,
    pub u16s: Vec<u16>,
    pub u8s: Vec<u8>,
    pub f32s: Vec<f32>,
    pub text: String,
}

/// One result line.
pub struct Line {
    pub path: &'static str,
    pub rate: f64,
    pub unit: &'static str,
    pub digest: u64,
}

impl Line {
    /// `<path>\t<rate>\t<unit>\t<digest>`, the rate with 3 decimals, the digest as `0x` and 16
    /// lowercase hex digits.
    pub fn format(&self) -> String {
        format!(
            "{}\t{:.3}\t{}\t0x{:016x}",
            self.path, self.rate, self.unit, self.digest
        )
    }
}

/// FNV-1a 64 over `bytes`.
pub fn fnv1a(bytes: impl IntoIterator<Item = u8>) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// The table function of both tables.
fn table_fn([r, g, b]: [f32; 3]) -> [f32; 3] {
    [g * g, r * 0.7 + b * 0.3, (1.0 - r) * b]
}

/// Builds the inputs.
///
/// # Errors
///
/// A table that does not build, or a written 65-cubed file whose length is not the pinned one.
pub fn inputs() -> Result<Inputs, String> {
    let table =
        Lut3d::bake(APPLY_SIZE, Domain::default(), table_fn).map_err(|e| format!("bake: {e:?}"))?;

    // xorshift64: one step per sample, the low 16 bits of the state.
    let mut state = SEED;
    let u16s: Vec<u16> = (0..3 * PIXELS)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state & 0xffff) as u16
        })
        .collect();
    // The high byte of each u16 sample.
    let u8s: Vec<u8> = u16s.iter().map(|&v| (v >> 8) as u8).collect();
    let f32s: Vec<f32> = u16s.iter().map(|&v| f32::from(v) / 65535.0).collect();

    let big = Lut3d::bake(PARSE_SIZE, Domain::default(), table_fn)
        .map_err(|e| format!("bake {PARSE_SIZE}: {e:?}"))?;
    let options = WriteOptions {
        dialect: Dialect::Adobe,
        precision: Precision::Fixed(6),
    };
    let text = write(&Cube::new(Body::D3(big)), &options).map_err(|e| format!("write: {e:?}"))?;
    if text.len() != PARSE_TEXT_LEN {
        return Err(format!(
            "the {PARSE_SIZE}-cubed text is {} bytes, expected {PARSE_TEXT_LEN}",
            text.len()
        ));
    }

    // The experiment's bodies: a 1024-entry curve, alone and as the shaper of the 33-node table.
    let curve: Vec<[f32; 3]> = (0..1024_u32)
        .map(|i| {
            let t = i as f32 / 1023.0;
            [t * t, t.sqrt(), 1.0 - t]
        })
        .collect();
    let lut1 = Lut1d::from_table(1024, Domain::default(), curve.into_boxed_slice())
        .map_err(|e| format!("curve: {e:?}"))?;
    let shaped = Cube::new(Body::Shaped {
        shaper: lut1.clone(),
        lut: table.clone(),
    });
    let d1 = Cube::new(Body::D1(lut1));
    let slice: Vec<f32> = (0..PIXELS).map(|i| (i % 7) as f32 / 6.0).collect();
    Ok(Inputs {
        shaped,
        d1,
        slice,
        cube: Cube::new(Body::D3(table)),
        u16s,
        u8s,
        f32s,
        text,
    })
}

/// The seconds `elapsed` took, as an error if the clock did not move.
fn seconds(start: Instant) -> Result<f64, String> {
    let secs = start.elapsed().as_secs_f64();
    if secs > 0.0 {
        Ok(secs)
    } else {
        Err("the clock did not advance during a repetition".to_string())
    }
}

/// Times one apply path: one untimed warm-up, then `reps` repetitions of one call on a fresh copy
/// of `pristine`. Returns the best rate in megapixels/s and the last repetition's output.
fn time_apply<T: Copy>(
    cube: &Cube,
    pristine: &[T],
    reps: usize,
    interp: Interp,
    call: impl Fn(&Cube, &mut [T], Layout, &Apply<'_>) -> Result<(), ApplyError>,
) -> Result<(f64, Vec<T>), String> {
    time_apply_s(cube, pristine, reps, interp, Strength::Uniform(1.0), call)
}

fn time_apply_s<T: Copy>(
    cube: &Cube,
    pristine: &[T],
    reps: usize,
    interp: Interp,
    strength: Strength<'_>,
    call: impl Fn(&Cube, &mut [T], Layout, &Apply<'_>) -> Result<(), ApplyError>,
) -> Result<(f64, Vec<T>), String> {
    let opts = Apply { interp, strength };
    let mut work = pristine.to_vec();
    let mut best = 0.0_f64;
    for rep in 0..=reps {
        // The copy is outside the timed region.
        work.copy_from_slice(pristine);
        let start = Instant::now();
        let result = call(
            cube,
            black_box(work.as_mut_slice()),
            Layout::Rgb,
            black_box(&opts),
        );
        black_box(&work);
        let secs = seconds(start)?;
        result.map_err(|e| format!("apply: {e:?}"))?;
        // Repetition 0 is the warm-up.
        if rep > 0 {
            best = best.max(PIXELS as f64 / 1e6 / secs);
        }
    }
    Ok((best, work))
}

/// Times the parse of the 65-cubed text the same way. Returns the best rate in MB/s of input and
/// the digest of the last parse's table entries.
fn time_parse(text: &str, reps: usize) -> Result<(f64, u64), String> {
    let opts = ParseOptions::default();
    let mut best = 0.0_f64;
    let mut digest = 0;
    for rep in 0..=reps {
        let start = Instant::now();
        let parsed = parse(black_box(text.as_bytes()), black_box(&opts));
        black_box(&parsed);
        let secs = seconds(start)?;
        let parsed = parsed.map_err(|e| format!("parse: {e:?}"))?;
        if rep > 0 {
            best = best.max(text.len() as f64 / 1e6 / secs);
        }
        if rep == reps {
            let Body::D3(table) = &parsed.cube.body else {
                return Err("the parsed table is not a 3D table".to_string());
            };
            digest = fnv1a(
                table
                    .table()
                    .iter()
                    .flatten()
                    .flat_map(|v| v.to_bits().to_le_bytes()),
            );
        }
    }
    Ok((best, digest))
}

/// Measures every path, in the order of [`PATHS`]: one warm-up, then `reps` timed repetitions,
/// the best kept.
///
/// # Errors
///
/// Any apply or parse that returns an error.
pub fn measure(inputs: &Inputs, reps: usize) -> Result<Vec<Line>, String> {
    let cube = &inputs.cube;
    let [
        t_u16,
        t_u8,
        t_f32,
        l_u16,
        l_u8,
        l_f32,
        parse_path,
        s_t,
        s_l,
        d_u,
        d_p,
    ] = PATHS;
    let groups = [
        (Interp::Tetrahedral, [t_u16, t_u8, t_f32]),
        (Interp::Trilinear, [l_u16, l_u8, l_f32]),
    ];
    let mut lines = Vec::new();
    for (interp, [path_u16, path_u8, path_f32]) in groups {
        let (rate, out) = time_apply(cube, &inputs.u16s, reps, interp, Cube::apply_u16)?;
        lines.push(Line {
            path: path_u16,
            rate,
            unit: "MP/s",
            digest: fnv1a(out.iter().flat_map(|v| v.to_le_bytes())),
        });
        let (rate, out) = time_apply(cube, &inputs.u8s, reps, interp, Cube::apply_u8)?;
        lines.push(Line {
            path: path_u8,
            rate,
            unit: "MP/s",
            digest: fnv1a(out.iter().copied()),
        });
        let (rate, out) = time_apply(cube, &inputs.f32s, reps, interp, Cube::apply_f32)?;
        lines.push(Line {
            path: path_f32,
            rate,
            unit: "MP/s",
            digest: fnv1a(out.iter().flat_map(|v| v.to_le_bytes())),
        });
    }
    let (rate, digest) = time_parse(&inputs.text, reps)?;
    lines.push(Line {
        path: parse_path,
        rate,
        unit: "MB/s",
        digest,
    });
    let extra = [
        (
            s_t,
            &inputs.shaped,
            Interp::Tetrahedral,
            Strength::Uniform(1.0),
        ),
        (
            s_l,
            &inputs.shaped,
            Interp::Trilinear,
            Strength::Uniform(1.0),
        ),
        (
            d_u,
            &inputs.d1,
            Interp::Tetrahedral,
            Strength::Uniform(0.75),
        ),
        (
            d_p,
            &inputs.d1,
            Interp::Tetrahedral,
            Strength::PerPixel(&inputs.slice),
        ),
    ];
    for (path, cube, interp, strength) in extra {
        let (rate, out) =
            time_apply_s(cube, &inputs.u16s, reps, interp, strength, Cube::apply_u16)?;
        lines.push(Line {
            path,
            rate,
            unit: "MP/s",
            digest: fnv1a(out.iter().flat_map(|v| v.to_le_bytes())),
        });
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Pinned from the host and confirmed in the CI logs of both architectures.
    const U16_INPUT_DIGEST: u64 = 0x5945_dc3d_9055_b47e;
    const U8_INPUT_DIGEST: u64 = 0xe307_e529_7c56_ec56;
    const F32_INPUT_DIGEST: u64 = 0x9e38_1200_ab2a_c812;
    const TEXT_DIGEST: u64 = 0x60d6_292d_34e5_07e0;
    const OUTPUT_DIGESTS: [u64; 11] = [
        0x353f_4099_f573_18e3, // tetrahedral_u16_rgb
        0x0d01_16f1_d1ab_0c3e, // tetrahedral_u8_rgb
        0xac9f_0e20_31ec_8e83, // tetrahedral_f32_rgb
        0x045b_8bdd_977e_2637, // trilinear_u16_rgb
        0x993e_868c_46c0_a7c1, // trilinear_u8_rgb
        0xc3ea_4cfa_baeb_e202, // trilinear_f32_rgb
        0xa1b7_c5a5_d0b8_fb0c, // parse_65
        0x0abe_51b8_864e_4d21, // shaped_tetrahedral_u16_rgb
        0xede6_1653_5f3a_30a8, // shaped_trilinear_u16_rgb
        0xd145_8cac_d51b_5cde, // d1_uniform_u16_rgb
        0x18e4_82ff_7a27_bb7f, // d1_perpixel_u16_rgb
    ];

    #[test]
    fn fnv1a_known_vectors() {
        assert_eq!(fnv1a([]), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(*b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a(*b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn workload_inputs_pinned() {
        let inputs = inputs().expect("the inputs build");
        match &inputs.cube.body {
            Body::D3(table) => assert_eq!(table.size(), 33),
            _ => panic!("the workload table is a 3D table"),
        }
        assert_eq!(inputs.u16s.len(), 3 * PIXELS);
        assert_eq!(inputs.u8s.len(), 3 * PIXELS);
        assert_eq!(inputs.f32s.len(), 3 * PIXELS);
        assert_eq!(inputs.text.len(), 7_414_890);
        assert_eq!(
            fnv1a(inputs.u16s.iter().flat_map(|v| v.to_le_bytes())),
            U16_INPUT_DIGEST
        );
        assert_eq!(fnv1a(inputs.u8s.iter().copied()), U8_INPUT_DIGEST);
        assert_eq!(
            fnv1a(inputs.f32s.iter().flat_map(|v| v.to_le_bytes())),
            F32_INPUT_DIGEST
        );
        assert_eq!(fnv1a(inputs.text.bytes()), TEXT_DIGEST);
    }

    #[test]
    fn workload_outputs_pinned() {
        let inputs = inputs().expect("the inputs build");
        let lines = measure(&inputs, 1).expect("the workload runs");
        let digests: Vec<u64> = lines.iter().map(|l| l.digest).collect();
        assert_eq!(digests, OUTPUT_DIGESTS);
    }

    #[test]
    fn run_output_format() {
        let inputs = inputs().expect("the inputs build");
        let lines = measure(&inputs, 1).expect("the workload runs");
        assert_eq!(lines.len(), 11);
        for (line, path) in lines.iter().zip(PATHS) {
            let text = line.format();
            let fields: Vec<&str> = text.split('\t').collect();
            assert_eq!(fields.len(), 4, "{text}");
            assert_eq!(fields[0], path);
            let (whole, decimals) = fields[1].split_once('.').expect("a decimal point");
            assert!(
                !whole.is_empty() && whole.bytes().all(|b| b.is_ascii_digit()),
                "{text}"
            );
            assert_eq!(decimals.len(), 3, "{text}");
            assert!(fields[1].parse::<f64>().expect("a rate") > 0.0);
            assert_eq!(fields[2], if path == "parse_65" { "MB/s" } else { "MP/s" });
            let hex = fields[3].strip_prefix("0x").expect("a 0x prefix");
            assert_eq!(hex.len(), 16, "{text}");
            assert!(
                hex.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
                "{text}"
            );
        }
    }
}
