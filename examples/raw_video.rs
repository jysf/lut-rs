//! Applies a `.cube` file to raw `rgb48le` video frames piped from and to ffmpeg (SPEC-027).
//!
//!     ffmpeg -i in.mov -f rawvideo -pix_fmt rgb48le - \
//!       | cargo run --release --example raw_video -- grade.cube 1920 1080 \
//!       | ffmpeg -f rawvideo -pix_fmt rgb48le -s 1920x1080 -r 24 -i - -c:v ffv1 out.mkv
//!
//! Usage: `raw_video <cube> <width> <height> [--interp tetrahedral|trilinear] [--strict]`.
//!
//! - The first ffmpeg decodes `in.mov` to `rgb48le` (little-endian `u16` R, G, B triples, no row
//!   padding; a padded source would use `Cube::apply_u16_strided`) and writes one frame after
//!   another to the pipe. Any YUV to RGB conversion happens there, by ffmpeg.
//! - This program reads whole frames of `width * height * 6` bytes, applies the cube with
//!   `Cube::apply_u16` at strength 1 (`--interp` defaults to `tetrahedral`, ffmpeg's `lut3d`
//!   default; `--strict` parses the `.cube` strictly, the default is lenient) and writes each frame
//!   to stdout. It decodes and encodes nothing and starts no process.
//! - The second ffmpeg encodes the frames. Copy the size and the frame rate from the source
//!   (`ffprobe`): the pipe carries neither. Audio is not carried either.
//!
//! Input that ends exactly on a frame boundary, with no frames at all included, is success; input
//! that ends inside a frame is an error and none of that frame is written. Exit codes: 0 done, 2 a
//! usage, input or output error (message on stderr, as in `oracle_image.rs`). The frame count is
//! printed on stderr, never stdout, which carries the video.
#![allow(
    clippy::arithmetic_side_effects,
    reason = "example code: counters over a bounded loop (the frame size itself uses checked arithmetic)"
)]

use lut_rs::{Apply, Cube, Interp, Layout, ParseOptions, Strength, parse};
use std::fmt;
use std::io::{self, BufWriter, Read, Write};
use std::process::exit;

/// What can stop the frame loop.
#[derive(Debug)]
enum VideoError {
    /// Reading the input or writing the output failed.
    Io(io::Error),
    /// The input ended inside a frame: `got` bytes of a frame of `expected`.
    Partial { got: usize, expected: usize },
    /// The frame size is zero or not a whole number of `rgb48le` pixels.
    FrameSize(usize),
    /// `apply_u16` refused the buffer.
    Apply(lut_rs::ApplyError),
}

impl fmt::Display for VideoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VideoError::Io(e) => write!(f, "i/o error: {e}"),
            VideoError::Partial { got, expected } => write!(
                f,
                "input ended inside a frame: got {got} bytes of {expected}"
            ),
            VideoError::FrameSize(n) => write!(f, "bad frame size {n}"),
            VideoError::Apply(e) => write!(f, "apply_u16 failed: {e}"),
        }
    }
}

/// The parsed command line.
#[derive(Debug)]
struct Args {
    cube: String,
    frame_bytes: usize,
    interp: Interp,
    strict: bool,
}

const USAGE: &str =
    "usage: raw_video <cube> <width> <height> [--interp tetrahedral|trilinear] [--strict]";

/// Bytes in one `rgb48le` frame: `width * height * 6`, or a usage error.
fn frame_size(width: &str, height: &str) -> Result<usize, String> {
    let dimension = |name: &str, text: &str| match text.parse::<usize>() {
        Ok(n) if n > 0 => Ok(n),
        _ => Err(format!(
            "{name} must be a positive whole number, got {text:?}"
        )),
    };
    let (w, h) = (dimension("width", width)?, dimension("height", height)?);
    w.checked_mul(h)
        .and_then(|pixels| pixels.checked_mul(6))
        .ok_or_else(|| format!("{width}x{height} frames are too large"))
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let [cube, width, height, flags @ ..] = args else {
        return Err(String::from(USAGE));
    };
    let frame_bytes = frame_size(width, height)?;
    let mut interp = Interp::Tetrahedral;
    let mut strict = false;
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        match flag.as_str() {
            "--strict" => strict = true,
            "--interp" => {
                interp = match flags.next().map(String::as_str) {
                    Some("tetrahedral") => Interp::Tetrahedral,
                    Some("trilinear") => Interp::Trilinear,
                    _ => return Err(String::from(USAGE)),
                };
            }
            _ => return Err(String::from(USAGE)),
        }
    }
    Ok(Args {
        cube: cube.clone(),
        frame_bytes,
        interp,
        strict,
    })
}

/// Fills `buf` from `input`, stopping early only at the end of the input. Returns the bytes read.
///
/// `Read::read_exact` would do, but it does not say how many bytes came before the end, and the
/// partial-frame error names them.
fn fill<R: Read>(input: &mut R, buf: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while let Some(rest) = buf.get_mut(filled..).filter(|rest| !rest.is_empty()) {
        match input.read(rest) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(filled)
}

/// Reads `frame_bytes`-sized `rgb48le` frames from `input`, applies `cube` and writes them to
/// `output`. Returns the number of frames.
fn process<R: Read, W: Write>(
    cube: &Cube,
    opts: &Apply<'_>,
    frame_bytes: usize,
    input: R,
    output: W,
) -> Result<u64, VideoError> {
    if frame_bytes == 0 || !frame_bytes.is_multiple_of(6) {
        return Err(VideoError::FrameSize(frame_bytes));
    }
    // One byte buffer and one sample buffer, reused for every frame. `fill` refills the whole
    // byte buffer or returns a short count, so no frame sees the previous one's bytes.
    let mut bytes = vec![0_u8; frame_bytes];
    let mut samples = vec![0_u16; frame_bytes / 2];
    let (mut input, mut output) = (input, output);
    let mut frames = 0_u64;
    loop {
        let got = fill(&mut input, &mut bytes).map_err(VideoError::Io)?;
        if got == 0 {
            return Ok(frames);
        }
        if got < frame_bytes {
            return Err(VideoError::Partial {
                got,
                expected: frame_bytes,
            });
        }
        for (sample, pair) in samples.iter_mut().zip(bytes.as_chunks::<2>().0) {
            *sample = u16::from_le_bytes(*pair);
        }
        cube.apply_u16(&mut samples, Layout::Rgb, opts)
            .map_err(VideoError::Apply)?;
        for (pair, sample) in bytes.as_chunks_mut::<2>().0.iter_mut().zip(&samples) {
            *pair = sample.to_le_bytes();
        }
        output.write_all(&bytes).map_err(VideoError::Io)?;
        frames += 1;
    }
}

fn fail(message: &str) -> ! {
    eprintln!("raw_video: {message}");
    exit(2)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args = parse_args(&args).unwrap_or_else(|e| fail(&e));
    let options = ParseOptions {
        strict: args.strict,
        ..ParseOptions::default()
    };
    let bytes = std::fs::read(&args.cube)
        .unwrap_or_else(|e| fail(&format!("cannot read {}: {e}", args.cube)));
    let cube = match parse(&bytes, &options) {
        Ok(parsed) => parsed.cube,
        Err(e) => fail(&format!("{} does not parse: {e}", args.cube)),
    };
    let opts = Apply {
        interp: args.interp,
        strength: Strength::Uniform(1.0),
    };
    let mut out = BufWriter::new(io::stdout().lock());
    let frames = process(&cube, &opts, args.frame_bytes, io::stdin().lock(), &mut out)
        .unwrap_or_else(|e| fail(&e.to_string()));
    out.flush()
        .unwrap_or_else(|e| fail(&format!("i/o error: {e}")));
    // stderr, never stdout: stdout carries the video.
    eprintln!("raw_video: {frames} frames");
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::cast_possible_truncation,
    reason = "test code over tiny fixed frames"
)]
mod tests {
    use super::*;
    use lut_rs::{Body, Lut3d};

    fn opts() -> Apply<'static> {
        Apply {
            interp: Interp::Tetrahedral,
            strength: Strength::Uniform(1.0),
        }
    }

    fn identity_cube() -> Cube {
        Cube::new(Body::D3(Lut3d::identity(2).unwrap()))
    }

    /// An identity 2-point cube with the white corner moved to (0.5, 0.25, 0.75).
    fn moved_corner_cube() -> Cube {
        let id = Lut3d::identity(2).unwrap();
        let mut table = id.table().to_vec();
        *table.last_mut().unwrap() = [0.5, 0.25, 0.75];
        let lut = Lut3d::from_table(2, id.domain(), table.into_boxed_slice()).unwrap();
        Cube::new(Body::D3(lut))
    }

    /// `pixels` rgb48le pixels whose two bytes differ in every sample (for example `0x0102`).
    fn frame_samples(pixels: usize, seed: u16) -> Vec<u16> {
        (0..pixels * 3)
            .map(|i| {
                let i = i as u16;
                (((i * 7 + seed) % 250 + 1) << 8) | ((i * 13 + seed * 3) % 251 + 2)
            })
            .collect()
    }

    fn to_bytes(samples: &[u16]) -> Vec<u8> {
        samples.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn run(cube: &Cube, frame_bytes: usize, input: &[u8]) -> (Result<u64, VideoError>, Vec<u8>) {
        let mut out = Vec::new();
        let result = process(cube, &opts(), frame_bytes, input, &mut out);
        (result, out)
    }

    /// A reader that returns at most `max` bytes per call.
    struct Dribble<'a> {
        data: &'a [u8],
        max: usize,
    }

    impl Read for Dribble<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = self.max.min(buf.len()).min(self.data.len());
            buf[..n].copy_from_slice(&self.data[..n]);
            self.data = &self.data[n..];
            Ok(n)
        }
    }

    #[test]
    fn identity_frames_unchanged() {
        let mut input = Vec::new();
        for seed in 0..3 {
            input.extend(to_bytes(&frame_samples(12, seed)));
        }
        let (result, out) = run(&identity_cube(), 4 * 3 * 6, &input);
        assert_eq!(result.unwrap(), 3);
        assert_eq!(out, input);
    }

    #[test]
    fn matches_apply_u16_per_frame() {
        let cube = moved_corner_cube();
        let (a, b) = (frame_samples(6, 1), frame_samples(6, 2));
        let mut input = to_bytes(&a);
        input.extend(to_bytes(&b));
        let mut expected = Vec::new();
        for mut frame in [a, b] {
            cube.apply_u16(&mut frame, Layout::Rgb, &opts()).unwrap();
            expected.extend(to_bytes(&frame));
        }
        assert_ne!(expected, input, "the cube must change the frames");
        let (result, out) = run(&cube, 3 * 2 * 6, &input);
        assert_eq!(result.unwrap(), 2);
        assert_eq!(out, expected);
    }

    #[test]
    fn frames_are_independent() {
        let cube = moved_corner_cube();
        let frame_bytes = 3 * 2 * 6;
        let (a, b) = (
            to_bytes(&frame_samples(6, 1)),
            to_bytes(&frame_samples(6, 2)),
        );
        let (_, alone) = run(&cube, frame_bytes, &b);
        let mut both = a.clone();
        both.extend(&b);
        let (_, together) = run(&cube, frame_bytes, &both);
        assert_eq!(together.get(frame_bytes..), Some(alone.as_slice()));
    }

    #[test]
    fn zero_frames_ok() {
        let (result, out) = run(&identity_cube(), 36, &[]);
        assert_eq!(result.unwrap(), 0);
        assert!(out.is_empty());
    }

    #[test]
    fn partial_frame_is_error() {
        let frame_bytes = 3 * 2 * 6;
        let mut input = to_bytes(&frame_samples(6, 1));
        input.extend([1, 2, 3, 4, 5]);
        let (result, out) = run(&identity_cube(), frame_bytes, &input);
        let message = result.unwrap_err().to_string();
        assert!(message.contains("got 5 bytes of 36"), "{message}");
        assert_eq!(out.len(), frame_bytes, "exactly one frame is written");
    }

    #[test]
    fn short_reads() {
        let cube = moved_corner_cube();
        let frame_bytes = 3 * 2 * 6;
        let mut input = to_bytes(&frame_samples(6, 1));
        input.extend(to_bytes(&frame_samples(6, 2)));
        let (whole, whole_out) = run(&cube, frame_bytes, &input);
        let whole = whole.unwrap();
        assert_eq!(whole, 2, "the whole-buffer run is the reference");
        let mut out = Vec::new();
        let reader = Dribble {
            data: &input,
            max: 7,
        };
        let frames = process(&cube, &opts(), frame_bytes, reader, &mut out).unwrap();
        assert_eq!(frames, whole);
        assert_eq!(out, whole_out);
    }

    #[test]
    fn bad_frame_size_is_error() {
        for bad in [0, 5, 7] {
            let (result, _) = run(&identity_cube(), bad, &[0; 12]);
            assert!(matches!(result, Err(VideoError::FrameSize(n)) if n == bad));
        }
    }

    #[test]
    fn frame_size_arguments() {
        assert_eq!(frame_size("4", "3").unwrap(), 72);
        assert_eq!(frame_size("1920", "1080").unwrap(), 1920 * 1080 * 6);
        assert!(frame_size("0", "3").is_err());
        assert!(frame_size("4", "0").is_err());
        assert!(frame_size("abc", "3").is_err());
        assert!(frame_size("4", "-3").is_err());
        let max = usize::MAX.to_string();
        assert!(frame_size(&max, "2").is_err());
        assert!(frame_size(&(usize::MAX / 6 + 1).to_string(), "1").is_err());
    }

    #[test]
    fn argument_parser() {
        let s = |v: &[&str]| v.iter().map(ToString::to_string).collect::<Vec<_>>();
        let ok = parse_args(&s(&["g.cube", "4", "3"])).unwrap();
        assert_eq!((ok.frame_bytes, ok.strict), (72, false));
        assert!(matches!(ok.interp, Interp::Tetrahedral));
        let ok = parse_args(&s(&[
            "g.cube",
            "4",
            "3",
            "--interp",
            "trilinear",
            "--strict",
        ]))
        .unwrap();
        assert!(matches!(ok.interp, Interp::Trilinear) && ok.strict);
        assert!(parse_args(&s(&["g.cube", "4"])).is_err());
        assert!(parse_args(&s(&["g.cube", "4", "3", "--interp", "cubic"])).is_err());
        assert!(parse_args(&s(&["g.cube", "4", "3", "--bogus"])).is_err());
    }
}
