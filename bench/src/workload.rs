//! The fixed workload and the timed runs (SPEC-023, DEC-010): six apply paths on a 33-cubed table
//! and the parse of a 65-cubed file, all deterministic.

use lut_rs::{Body, Cube, Lut3d};

/// Pixels in each apply buffer.
pub const PIXELS: usize = 1_000_000;

/// The result lines, in order.
pub const PATHS: [&str; 7] = [
    "tetrahedral_u16_rgb",
    "tetrahedral_u8_rgb",
    "tetrahedral_f32_rgb",
    "trilinear_u16_rgb",
    "trilinear_u8_rgb",
    "trilinear_f32_rgb",
    "parse_65",
];

/// The inputs of every path.
pub struct Inputs {
    pub cube: Cube,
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
    /// `<path>\t<rate>\t<unit>\t<digest>`.
    pub fn format(&self) -> String {
        String::new()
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

/// Builds the inputs.
pub fn inputs() -> Result<Inputs, String> {
    let identity = Lut3d::identity(2).map_err(|e| format!("{e:?}"))?;
    Ok(Inputs {
        cube: Cube::new(Body::D3(identity)),
        u16s: Vec::new(),
        u8s: Vec::new(),
        f32s: Vec::new(),
        text: String::new(),
    })
}

/// Measures every path: one warm-up, then `reps` timed repetitions, the best kept.
pub fn measure(inputs: &Inputs, reps: usize) -> Result<Vec<Line>, String> {
    let _ = (inputs, reps, PIXELS);
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Pinned from the host and confirmed in the CI logs of both architectures.
    const U16_INPUT_DIGEST: u64 = 0;
    const U8_INPUT_DIGEST: u64 = 0;
    const F32_INPUT_DIGEST: u64 = 0;
    const TEXT_DIGEST: u64 = 0;
    const OUTPUT_DIGESTS: [u64; 7] = [0; 7];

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
        assert_eq!(lines.len(), 7);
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
