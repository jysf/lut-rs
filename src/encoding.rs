//! The colour-encoding metadata and the one owner of its comment grammar (SPEC-012,
//! DEC-015).
//!
//! A [`Cube`](crate::Cube) records the encoding it expects and produces as one header
//! comment, `# lut-rs v1: input=<space> output=<space>`. This file holds the types, the token
//! table (`token` on each enum) and [`read_comment`], the only function that knows the form of
//! the comment. The reader, the writer's refusal, `Display` and `Space::from_token` all go
//! through it. The crate never evaluates or converts a token (DEC-007).

use alloc::string::String;
use core::fmt;

/// The RGB primaries and white point a token names (DEC-015's table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Primaries {
    /// `srgb`: ITU-R BT.709 primaries, D65 (shared by sRGB).
    Srgb,
    /// `rec2020`: ITU-R BT.2020 primaries, D65.
    Rec2020,
    /// `p3-d65`: P3 primaries (SMPTE EG 432-1), D65.
    P3D65,
    /// `p3-dci`: P3 primaries, DCI white (SMPTE RP 431-2).
    P3Dci,
    /// `aces-ap0`: ACES AP0 (SMPTE ST 2065-1).
    AcesAp0,
    /// `aces-ap1`: ACES AP1.
    AcesAp1,
}

impl Primaries {
    /// Every primaries token, in table order.
    pub const ALL: &'static [Self] = &[
        Self::Srgb,
        Self::Rec2020,
        Self::P3D65,
        Self::P3Dci,
        Self::AcesAp0,
        Self::AcesAp1,
    ];

    /// The token text.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Srgb => "srgb",
            Self::Rec2020 => "rec2020",
            Self::P3D65 => "p3-d65",
            Self::P3Dci => "p3-dci",
            Self::AcesAp0 => "aces-ap0",
            Self::AcesAp1 => "aces-ap1",
        }
    }
}

/// The transfer function a token names (DEC-015's table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Transfer {
    /// `srgb`: IEC 61966-2-1 piecewise sRGB.
    Srgb,
    /// `bt1886`: ITU-R BT.1886 reference EOTF.
    Bt1886,
    /// `gamma22`: pure power 2.2.
    Gamma22,
    /// `gamma26`: pure power 2.6.
    Gamma26,
    /// `pq`: SMPTE ST 2084.
    Pq,
    /// `hlg`: ITU-R BT.2100 HLG.
    Hlg,
}

impl Transfer {
    /// Every transfer token, in table order.
    pub const ALL: &'static [Self] = &[
        Self::Srgb,
        Self::Bt1886,
        Self::Gamma22,
        Self::Gamma26,
        Self::Pq,
        Self::Hlg,
    ];

    /// The token text.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Srgb => "srgb",
            Self::Bt1886 => "bt1886",
            Self::Gamma22 => "gamma22",
            Self::Gamma26 => "gamma26",
            Self::Pq => "pq",
            Self::Hlg => "hlg",
        }
    }
}

/// The log curve a token names (DEC-015's table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LogCurve {
    /// `acescc`: ACEScc.
    AcesCc,
    /// `acescct`: ACEScct.
    AcesCct,
    /// `arri-logc3`: ARRI LogC3 (EI 800).
    ArriLogC3,
    /// `arri-logc4`: ARRI LogC4.
    ArriLogC4,
    /// `sony-slog3`: Sony S-Log3.
    SonySLog3,
    /// `red-log3g10`: RED Log3G10.
    RedLog3G10,
    /// `panasonic-vlog`: Panasonic V-Log.
    PanasonicVLog,
    /// `canon-clog3`: Canon Log 3.
    CanonCLog3,
    /// `davinci-intermediate`: DaVinci Intermediate.
    DaVinciIntermediate,
    /// `fujifilm-flog2`: Fujifilm F-Log2.
    FujifilmFLog2,
}

impl LogCurve {
    /// Every log-curve token, in table order.
    pub const ALL: &'static [Self] = &[
        Self::AcesCc,
        Self::AcesCct,
        Self::ArriLogC3,
        Self::ArriLogC4,
        Self::SonySLog3,
        Self::RedLog3G10,
        Self::PanasonicVLog,
        Self::CanonCLog3,
        Self::DaVinciIntermediate,
        Self::FujifilmFLog2,
    ];

    /// The token text.
    pub const fn token(self) -> &'static str {
        match self {
            Self::AcesCc => "acescc",
            Self::AcesCct => "acescct",
            Self::ArriLogC3 => "arri-logc3",
            Self::ArriLogC4 => "arri-logc4",
            Self::SonySLog3 => "sony-slog3",
            Self::RedLog3G10 => "red-log3g10",
            Self::PanasonicVLog => "panasonic-vlog",
            Self::CanonCLog3 => "canon-clog3",
            Self::DaVinciIntermediate => "davinci-intermediate",
            Self::FujifilmFLog2 => "fujifilm-flog2",
        }
    }
}

/// One side of an [`Encoding`]: what the table's input or output is expressed in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Space {
    /// Not recorded (`unknown`).
    #[default]
    Unknown,
    /// A display-referred encoding: primaries and a transfer function
    /// (`display/<primaries>/<transfer>`).
    Display {
        /// The primaries.
        primaries: Primaries,
        /// The transfer function.
        transfer: Transfer,
    },
    /// A log curve (`log/<curve>`).
    Log(LogCurve),
    /// Scene-linear light in some primaries (`scene-linear/<primaries>`).
    SceneLinear {
        /// The primaries.
        primaries: Primaries,
    },
}

impl fmt::Display for Space {
    /// The token text: `unknown`, `display/srgb/srgb`, `log/arri-logc4`,
    /// `scene-linear/aces-ap1`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Unknown => f.write_str(UNKNOWN),
            Self::Display {
                primaries,
                transfer,
            } => write!(f, "{DISPLAY}{}/{}", primaries.token(), transfer.token()),
            Self::Log(curve) => write!(f, "{LOG}{}", curve.token()),
            Self::SceneLinear { primaries } => {
                write!(f, "{SCENE_LINEAR}{}", primaries.token())
            }
        }
    }
}

impl Space {
    /// The space a token text names: the exact inverse of `Display`. Anything else (another
    /// case, a missing or extra part, trailing text) is `None`.
    pub fn from_token(text: &str) -> Option<Space> {
        match space(text.as_bytes(), 0) {
            Ok((found, end)) if end == text.len() => Some(found),
            _ => None,
        }
    }
}

/// The colour encoding a table expects and produces. The crate records it and never converts
/// between encodings.
///
/// The struct is not `#[non_exhaustive]`: it has exactly these two sides, so callers build it
/// with a struct literal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Encoding {
    /// What the table's input is expressed in.
    pub input: Space,
    /// What the table's output is expressed in.
    pub output: Space,
}

impl Encoding {
    /// Neither side is recorded. This is what a cube without the comment has.
    pub const UNKNOWN: Encoding = Encoding {
        input: Space::Unknown,
        output: Space::Unknown,
    };
}

// Compile-time proof that the encoding types can cross threads.
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Primaries>();
    assert_send_sync::<Transfer>();
    assert_send_sync::<LogCurve>();
    assert_send_sync::<Space>();
    assert_send_sync::<Encoding>();
};

// ── The grammar ────────────────────────────────────────────────────────────────────────────

const UNKNOWN: &str = "unknown";
const DISPLAY: &str = "display/";
const LOG: &str = "log/";
const SCENE_LINEAR: &str = "scene-linear/";

/// What a comment's text must start with, up to the input space.
const HEAD: &str = " lut-rs v1: input=";
/// What separates the input space from the output space.
const MIDDLE: &str = " output=";
/// What makes a comment an encoding candidate, after any spaces and tabs.
const MARKER: &str = "lut-rs v";

/// The text of the comment the writer emits for `encoding`, after the `#`.
pub(crate) fn comment_text(encoding: &Encoding) -> String {
    use fmt::Write as _;
    let mut text = String::new();
    // A `String` never fails to take formatted text.
    let _ = write!(text, "{HEAD}{}{MIDDLE}{}", encoding.input, encoding.output);
    text
}

/// What [`read_comment`] makes of one comment's text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Candidate {
    /// An ordinary comment.
    NotOurs,
    /// Exactly the v1 form.
    WellFormed(Encoding),
    /// An encoding candidate that is not the v1 form. `offset` is the byte offset into the
    /// text of the first byte no completion can match, or the length of the text when it is a
    /// proper prefix of a well-formed one.
    Malformed {
        /// The byte offset into the text.
        offset: usize,
    },
}

/// The number of leading spaces and tabs in a comment's text.
pub fn padding_len(text: &[u8]) -> usize {
    text.iter()
        .take_while(|b| matches!(b, b' ' | b'\t'))
        .count()
}

/// Classifies one comment's text (what follows the `#`).
///
/// The text is an encoding candidate when, after any spaces and tabs, it starts with
/// `lut-rs v`. A candidate is well-formed only in the exact v1 form.
pub fn read_comment(text: &[u8]) -> Candidate {
    let after_padding = text.get(padding_len(text)..).unwrap_or_default();
    if !after_padding.starts_with(MARKER.as_bytes()) {
        return Candidate::NotOurs;
    }
    match whole(text) {
        Ok(encoding) => Candidate::WellFormed(encoding),
        Err(offset) => Candidate::Malformed { offset },
    }
}

/// The v1 form, or the offset of the first byte that cannot be part of it.
fn whole(text: &[u8]) -> Result<Encoding, usize> {
    let at = literal(text, 0, HEAD)?;
    let (input, at) = space(text, at)?;
    let at = literal(text, at, MIDDLE)?;
    let (output, at) = space(text, at)?;
    if at == text.len() {
        Ok(Encoding { input, output })
    } else {
        Err(at)
    }
}

/// How many leading bytes `a` and `b` share.
fn common(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

/// `want` at `at`: the offset after it, or the offset of the first byte that differs (the end
/// of the text when the text stops inside `want`).
fn literal(text: &[u8], at: usize, want: &str) -> Result<usize, usize> {
    let shared = common(text.get(at..).unwrap_or_default(), want.as_bytes());
    let end = at.saturating_add(shared);
    if shared == want.len() {
        Ok(end)
    } else {
        Err(end)
    }
}

/// One token of `all` at `at`: the longest that matches in full, or the offset of the first
/// byte at which every token has failed.
///
/// The longest wins so that `acescct` is not read as `acescc` and a stray `t`. When two tokens
/// share a prefix (`acescc`, `acescct`) the shorter one's failure offset is never past the
/// longer one's, so taking the longest never moves the reported offset backwards.
fn token<T: Copy>(
    text: &[u8],
    at: usize,
    all: &[T],
    name: fn(T) -> &'static str,
) -> Result<(T, usize), usize> {
    let rest = text.get(at..).unwrap_or_default();
    let mut best: Option<(T, usize)> = None;
    let mut furthest = 0;
    for &candidate in all {
        let want = name(candidate).as_bytes();
        let shared = common(rest, want);
        furthest = furthest.max(shared);
        let longer = best.is_none_or(|(_, len)| shared > len);
        if shared == want.len() && longer {
            best = Some((candidate, shared));
        }
    }
    match best {
        Some((found, len)) => Ok((found, at.saturating_add(len))),
        None => Err(at.saturating_add(furthest)),
    }
}

/// A `<space>` at `at`: the space and the offset after it, or the furthest failure offset
/// over the four forms (they start with different bytes, so at most one can succeed).
fn space(text: &[u8], at: usize) -> Result<(Space, usize), usize> {
    let unknown = literal(text, at, UNKNOWN).map(|end| (Space::Unknown, end));
    let display = literal(text, at, DISPLAY).and_then(|at| {
        let (primaries, at) = token(text, at, Primaries::ALL, Primaries::token)?;
        let at = literal(text, at, "/")?;
        let (transfer, at) = token(text, at, Transfer::ALL, Transfer::token)?;
        Ok((
            Space::Display {
                primaries,
                transfer,
            },
            at,
        ))
    });
    let log = literal(text, at, LOG).and_then(|at| {
        let (curve, at) = token(text, at, LogCurve::ALL, LogCurve::token)?;
        Ok((Space::Log(curve), at))
    });
    let scene = literal(text, at, SCENE_LINEAR).and_then(|at| {
        let (primaries, at) = token(text, at, Primaries::ALL, Primaries::token)?;
        Ok((Space::SceneLinear { primaries }, at))
    });
    let mut furthest = at;
    for attempt in [unknown, display, log, scene] {
        match attempt {
            Ok(found) => return Ok(found),
            Err(offset) => furthest = furthest.max(offset),
        }
    }
    Err(furthest)
}
