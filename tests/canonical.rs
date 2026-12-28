//! `Cube::canonical_bytes` (SPEC-037, DEC-016): the exact bytes of one cube, an independent
//! decoder over the corpus and built cubes, what the bytes ignore and what they see, and a
//! digest of the corpus pinned for every target.
//!
//! The corpus files are embedded with `include_bytes!`, so the same tests run under wasmtime,
//! which reads no files; the one test that reads the directory (`embedded_list_is_the_directory`)
//! is native only.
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
    reason = "test code over fixed-size inputs"
)]

use lut_rs::{
    Body, Cube, Dialect, Domain, Encoding, Lut1d, Lut3d, ParseOptions, Precision, Space,
    VideoRange, WriteOptions, parse, write,
};
#[path = "support/corpus.rs"]
mod corpus;
use corpus::{FILES, Kind, corpus, kind};

fn encodings() -> [Encoding; 3] {
    let token = |s: &str| Space::from_token(s).unwrap();
    [
        Encoding::UNKNOWN,
        Encoding {
            input: token("display/srgb/srgb"),
            output: token("scene-linear/aces-ap1"),
        },
        Encoding {
            input: token("log/arri-logc4"),
            output: Space::Unknown,
        },
    ]
}

fn d3_identity_3_over(domain: Domain) -> Lut3d {
    let table = Lut3d::identity(3).unwrap().into_table();
    Lut3d::from_table(3, domain, table).unwrap()
}

fn d3_identity_3_negative_zero() -> Lut3d {
    let mut table = Lut3d::identity(3).unwrap().into_table();
    table[0][1] = -0.0;
    Lut3d::from_table(3, Domain::UNIT, table).unwrap()
}

/// The five bodies of the built cubes.
fn built_bodies() -> Vec<Body> {
    let wide = Domain::new([-0.5, 0.0, 0.25], [1.5, 2.0, 1.0]).unwrap();
    vec![
        Body::D1(Lut1d::identity(5).unwrap()),
        Body::D3(Lut3d::identity(3).unwrap()),
        Body::D3(d3_identity_3_over(wide)),
        Body::D3(d3_identity_3_negative_zero()),
        Body::Shaped {
            shaper: Lut1d::identity(5).unwrap(),
            lut: Lut3d::identity(3).unwrap(),
        },
    ]
}

/// 60 cubes: five bodies, three encodings, the four video-range flag pairs.
fn built() -> Vec<(String, Cube)> {
    let mut cubes = Vec::new();
    for (b, body) in built_bodies().into_iter().enumerate() {
        for (e, encoding) in encodings().into_iter().enumerate() {
            for (input, output) in [(false, false), (true, false), (false, true), (true, true)] {
                let mut cube = Cube::new(body.clone());
                cube.encoding = encoding;
                cube.video_range = VideoRange { input, output };
                cubes.push((format!("built b{b} e{e} in={input} out={output}"), cube));
            }
        }
    }
    assert_eq!(cubes.len(), 60);
    cubes
}

/// The 58 corpus tables, then the 60 built cubes.
fn all() -> Vec<(String, Cube)> {
    let mut all = corpus();
    all.extend(built());
    assert_eq!(all.len(), 118);
    all
}

// ---- T1: the exact bytes --------------------------------------------------------------------

#[test]
fn canonical_golden() {
    let mut cube = Cube::new(Body::D1(Lut1d::identity(2).unwrap()));
    cube.encoding = Encoding {
        input: Space::from_token("display/srgb/srgb").unwrap(),
        output: Space::from_token("scene-linear/aces-ap1").unwrap(),
    };
    cube.video_range = VideoRange {
        input: true,
        output: false,
    };
    #[rustfmt::skip]
    let want: [u8; 99] = [
        0x4C, 0x52, 0x43, 0x42, 0x01, 0x01, 0x11, 0x64, 0x69, 0x73, 0x70, 0x6C, 0x61, 0x79, 0x2F, 0x73,
        0x72, 0x67, 0x62, 0x2F, 0x73, 0x72, 0x67, 0x62, 0x15, 0x73, 0x63, 0x65, 0x6E, 0x65, 0x2D, 0x6C,
        0x69, 0x6E, 0x65, 0x61, 0x72, 0x2F, 0x61, 0x63, 0x65, 0x73, 0x2D, 0x61, 0x70, 0x31, 0x01, 0x02,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x80, 0x3F, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x80, 0x3F, 0x00,
        0x00, 0x80, 0x3F,
    ];
    assert_eq!(Cube::CANONICAL_VERSION, 1);
    assert_eq!(cube.canonical_bytes(), want);
}

// ---- T2: an independent decoder -------------------------------------------------------------

/// A reader written from DEC-016's table, not from `src/canonical.rs`.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> &[u8] {
        let part = &self.bytes[self.at..self.at + n];
        self.at += n;
        part
    }

    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }

    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }

    /// A length byte, then that many ASCII bytes.
    fn token(&mut self) -> String {
        let n = usize::from(self.u8());
        String::from_utf8(self.take(n).to_vec()).unwrap()
    }
}

/// One table as the decoder reads it: its size, the six domain bit patterns and every entry's
/// three bit patterns.
type Bits = (u32, [u32; 6], Vec<[u32; 3]>);

/// One table's bits as the model holds them.
fn table_bits(size: u32, domain: Domain, table: &[[f32; 3]]) -> Bits {
    let [lr, lg, lb] = domain.lo();
    let [hr, hg, hb] = domain.hi();
    (
        size,
        [lr, lg, lb, hr, hg, hb].map(f32::to_bits),
        table.iter().map(|e| e.map(f32::to_bits)).collect(),
    )
}

fn read_table(r: &mut Reader<'_>, entries_for: impl Fn(u32) -> usize) -> Bits {
    let size = r.u32();
    let domain = [(); 6].map(|()| r.u32());
    let entries = (0..entries_for(size))
        .map(|_| [r.u32(), r.u32(), r.u32()])
        .collect();
    (size, domain, entries)
}

/// The cube's tables in stored order, as bits.
fn model_tables(cube: &Cube) -> Vec<Bits> {
    match &cube.body {
        Body::D1(l) => vec![table_bits(l.size(), l.domain(), l.table())],
        Body::D3(l) => vec![table_bits(u32::from(l.size()), l.domain(), l.table())],
        Body::Shaped { shaper, lut } => vec![
            table_bits(shaper.size(), shaper.domain(), shaper.table()),
            table_bits(u32::from(lut.size()), lut.domain(), lut.table()),
        ],
    }
}

#[test]
fn canonical_decodes() {
    let mut decoded = 0;
    for (name, cube) in all() {
        let bytes = cube.canonical_bytes();
        let mut r = Reader {
            bytes: &bytes,
            at: 0,
        };
        assert_eq!(r.take(4), b"LRCB", "{name}: magic");
        assert_eq!(r.u8(), 1, "{name}: version");
        let want_kind = match kind(&cube) {
            Kind::D1 => 1,
            Kind::D3 => 2,
            Kind::Shaped => 3,
        };
        assert_eq!(r.u8(), want_kind, "{name}: kind");
        assert_eq!(r.token(), cube.encoding.input.to_string(), "{name}: input");
        assert_eq!(
            r.token(),
            cube.encoding.output.to_string(),
            "{name}: output"
        );
        let flags = u8::from(cube.video_range.input) | (u8::from(cube.video_range.output) << 1);
        assert_eq!(r.u8(), flags, "{name}: flags");
        let cube_1d = |n: u32| n as usize;
        let cube_3d = |n: u32| (n as usize).pow(3);
        let got = match kind(&cube) {
            Kind::D1 => vec![read_table(&mut r, cube_1d)],
            Kind::D3 => vec![read_table(&mut r, cube_3d)],
            Kind::Shaped => {
                let shaper = read_table(&mut r, cube_1d);
                vec![shaper, read_table(&mut r, cube_3d)]
            }
        };
        assert_eq!(r.at, bytes.len(), "{name}: trailing bytes");
        assert_eq!(got, model_tables(&cube), "{name}: tables");
        decoded += 1;
    }
    println!("CANONICAL decoded={decoded}");
    assert_eq!(decoded, 118);
}

// ---- T3: what the bytes ignore --------------------------------------------------------------

#[test]
fn canonical_ignores_file_text() {
    let (mut round_tripped, mut skipped) = (0, 0);
    for (name, cube) in all() {
        let want = cube.canonical_bytes();

        // Another title, another comment list, another unknown keyword.
        let mut other = cube.clone();
        other.title = Some("another title".to_owned());
        other.comments = vec![" one".to_owned(), " two".to_owned()];
        other.extra = vec![("FOO_BAR".to_owned(), "baz".to_owned())];
        assert_eq!(other.canonical_bytes(), want, "{name}: file text");

        // The other dialect, where the cube can be written in either.
        let free =
            kind(&cube) != Kind::Shaped && !cube.video_range.input && !cube.video_range.output;
        if free {
            other.dialect = match cube.dialect {
                Dialect::Adobe => Dialect::Resolve,
                _ => Dialect::Adobe,
            };
            assert_eq!(other.canonical_bytes(), want, "{name}: dialect");
        }

        // A RoundTrip write, read back.
        let mut plain = cube.clone();
        plain.comments.clear();
        if plain.video_range.input || plain.video_range.output {
            plain.dialect = Dialect::Resolve;
        }
        let opts = WriteOptions {
            dialect: plain.dialect,
            precision: Precision::RoundTrip,
        };
        match write(&plain, &opts) {
            Ok(text) => {
                let back = parse(text.as_bytes(), &ParseOptions::default())
                    .unwrap_or_else(|e| panic!("{name}: the written text does not parse: {e:?}"));
                assert_eq!(back.cube.canonical_bytes(), want, "{name}: round trip");
                round_tripped += 1;
            }
            Err(e) => {
                assert!(
                    !name.starts_with("tier"),
                    "{name}: every corpus table must be writable: {e:?}"
                );
                skipped += 1;
            }
        }
    }
    println!("CANONICAL roundtrip={round_tripped} skipped={skipped}");
    assert_eq!((round_tripped, skipped), (109, 9));
}

// ---- T4: what the bytes see -----------------------------------------------------------------

/// Everything the bytes should depend on, read from the model and not from `PartialEq`, which
/// calls `-0.0` equal to `0.0`.
fn content_key(cube: &Cube) -> (Kind, Vec<Bits>, Encoding, VideoRange) {
    (
        kind(cube),
        model_tables(cube),
        cube.encoding,
        cube.video_range,
    )
}

#[test]
fn canonical_sees_content() {
    let cubes = all();
    let keyed: Vec<_> = cubes
        .iter()
        .map(|(name, cube)| (name, content_key(cube), cube.canonical_bytes()))
        .collect();
    let mut differing = 0;
    for (i, a) in keyed.iter().enumerate() {
        for b in &keyed[i + 1..] {
            if a.1 != b.1 {
                assert_ne!(
                    a.2, b.2,
                    "{} and {} differ but give the same bytes",
                    a.0, b.0
                );
                differing += 1;
            } else {
                assert_eq!(
                    a.2, b.2,
                    "{} and {} are equal but differ in bytes",
                    a.0, b.0
                );
            }
        }
    }
    assert!(differing > 6_000, "too few differing pairs: {differing}");

    // Single changes against D3 identity 3.
    let base = Cube::new(Body::D3(Lut3d::identity(3).unwrap()));
    let d3 = |lut: Lut3d| Cube::new(Body::D3(lut));
    let mut changes: Vec<(&str, Cube)> = vec![("base", base.clone())];

    let mut table = Lut3d::identity(3).unwrap().into_table();
    table[13][2] = f32::from_bits(table[13][2].to_bits() + 1);
    changes.push((
        "entry 13 blue one ULP up",
        d3(Lut3d::from_table(3, Domain::UNIT, table).unwrap()),
    ));
    changes.push(("entry 0 green -0.0", d3(d3_identity_3_negative_zero())));
    let domain = Domain::new([0.0, 0.0, -0.0], [1.0, 1.0, 1.0]).unwrap();
    changes.push(("lower blue bound -0.0", d3(d3_identity_3_over(domain))));
    let logc4 = Space::from_token("log/arri-logc4").unwrap();
    let mut c = base.clone();
    c.encoding.input = logc4;
    changes.push(("input encoding", c));
    let mut c = base.clone();
    c.encoding.output = logc4;
    changes.push(("output encoding", c));
    let mut c = base.clone();
    c.video_range.input = true;
    changes.push(("input flag", c));
    let mut c = base.clone();
    c.video_range.output = true;
    changes.push(("output flag", c));

    for (i, (a_name, a)) in changes.iter().enumerate() {
        for (b_name, b) in &changes[i + 1..] {
            assert_ne!(
                a.canonical_bytes(),
                b.canonical_bytes(),
                "{a_name} and {b_name} give the same bytes"
            );
        }
    }
}

// ---- T5: the cross-platform digest ----------------------------------------------------------

/// The pinned FNV-1a 64 hash of the corpus cubes' bytes in corpus order. One literal for every
/// platform: a mismatch anywhere is a contract failure, never a reason to pin a per-platform
/// value.
const CORPUS_DIGEST: u64 = 0xD956_A0C2_6BDD_B988;

#[test]
fn canonical_digest() {
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    for (_, cube) in corpus() {
        for byte in cube.canonical_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
    println!("T5 digest = {hash:#018X}");
    assert_eq!(hash, CORPUS_DIGEST);
}

// ---- The embedded list ----------------------------------------------------------------------

/// The embedded list is every `.cube` file under the three tiers, in sorted order.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn embedded_list_is_the_directory() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("corpus");
    let mut names = Vec::new();
    for tier in ["tier1", "tier2", "tier3"] {
        let mut tier_names: Vec<String> = std::fs::read_dir(root.join(tier))
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".cube"))
            .map(|n| format!("{tier}/{n}"))
            .collect();
        tier_names.sort();
        names.extend(tier_names);
    }
    let listed: Vec<&str> = FILES.iter().map(|f| f.0).collect();
    assert_eq!(listed, names);
}
