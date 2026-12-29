//! `compare` (SPEC-038): how far two cubes differ, over a dense sample, in the tables' own
//! encoding.

use alloc::vec::Vec;
use core::fmt;

use crate::error::DomainError;
use crate::eval::Interp;
use crate::model::{Body, Cube, Domain, axis};

/// What [`compare`] samples and how it evaluates.
///
/// Like `ParseOptions`, the struct is not `#[non_exhaustive]`: `CompareOptions { samples: 129,
/// ..CompareOptions::default() }` works, and adding a field later is a major-version change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompareOptions {
    /// Samples per axis, [`MIN_SAMPLES`](Self::MIN_SAMPLES) to
    /// [`MAX_SAMPLES`](Self::MAX_SAMPLES). Default 68.
    pub samples: u16,
    /// The interpolation for both cubes' 3D tables (a `D1` ignores it). Default
    /// [`Interp::Tetrahedral`].
    pub interp: Interp,
    /// The box sampled. `None` (the default): the union of the two cubes' input domains.
    pub domain: Option<Domain>,
}

impl CompareOptions {
    /// The fewest samples per axis.
    pub const MIN_SAMPLES: u16 = 2;
    /// The most samples per axis (2,146,689 points).
    pub const MAX_SAMPLES: u16 = 129;
}

impl Default for CompareOptions {
    /// 68 samples per axis, tetrahedral, over the union of the two input domains.
    fn default() -> Self {
        Self {
            samples: 68,
            interp: Interp::Tetrahedral,
            domain: None,
        }
    }
}

/// How far two cubes differ over the sample. Every figure is at least 0.
///
/// Only the crate builds one, so a figure can be added later.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Comparison {
    /// The largest difference in each channel.
    pub max: [f32; 3],
    /// The p99 difference in each channel (nearest rank).
    pub p99: [f32; 3],
    /// The largest combined difference: the largest channel difference at a point, maximised
    /// over the points. It is the largest of [`max`](Self::max).
    pub max_combined: f32,
    /// The p99 of the combined differences. It is at least each channel's p99.
    pub p99_combined: f32,
    /// The sample of [`max_combined`](Self::max_combined), the first in sample order; the
    /// domain's lower corner when every difference is 0.
    pub worst: [f32; 3],
    /// The number of samples, `samples^3`.
    pub samples: u32,
}

/// [`compare`] was given options it cannot use.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CompareError {
    /// `samples` is below `min` or above `max` (both inclusive).
    Samples {
        /// The requested samples per axis.
        samples: u16,
        /// The fewest accepted.
        min: u16,
        /// The most accepted.
        max: u16,
    },
    /// The union of the two input domains is not a valid domain (its span overflows).
    Domain(DomainError),
}

impl fmt::Display for CompareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Samples { samples, min, max } => write!(
                f,
                "{samples} samples per axis is outside the supported range {min} to {max}"
            ),
            Self::Domain(inner) => write!(f, "the union of the input domains is invalid: {inner}"),
        }
    }
}

impl core::error::Error for CompareError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Domain(inner) => Some(inner),
            Self::Samples { .. } => None,
        }
    }
}

/// How far two cubes differ: the maximum and the p99 difference, per channel and combined, over
/// a dense grid, in the tables' own encoding.
///
/// The rule (DEC-006, SPEC-038); it adds no numeric rule, the evaluation is [`Cube::eval`]:
/// 1. `samples` outside 2 to 129 returns [`CompareError::Samples`]. Then the domain:
///    `opts.domain` if given, otherwise the union of the two input domains (per channel the
///    smaller lower bound and the larger upper bound, with `-0.0` below `0.0`), through
///    [`Domain::new`]; an error there returns [`CompareError::Domain`] (only a span that
///    overflows, and only for built domains).
///    The input domain is the table's for a `D1` or `D3` body and the shaper's for a `Shaped`
///    one. Both checks run before anything is allocated or evaluated.
/// 2. The sample is `samples` values along each channel: the lower bound, the upper bound, and
///    between them `lo + (hi - lo) * (k / (samples - 1))` (the bake-node formula), every
///    combination, red fastest, then green, then blue.
/// 3. The difference at a point and channel, with `x` from `a` and `y` from `b`, is 0 if `x` and
///    `y` have the same bits, otherwise `|x - y|`, and `+inf` if that is NaN. So a cube against
///    itself is 0 even where evaluation gives `inf` (a built table of values near `f32::MAX`).
/// 4. The combined difference at a point is the largest of the three channel differences, so it
///    stays in the tables' own units and needs no arithmetic.
/// 5. The maximum is the largest difference over all points. `worst` is the first point, in
///    sample order, where the combined difference reaches `max_combined`.
/// 6. The p99 is nearest rank: sort the differences with `f32::total_cmp` and take the one at
///    1-based rank `ceil(99 n / 100)`.
///
/// The result is bit-identical on x86_64, aarch64 and wasm32, is 0 for a cube against itself,
/// and is the same for `compare(a, b)` and `compare(b, a)`. Neither cube's title, comments,
/// dialect, video-range flags or encoding is read, and the two encodings are not checked to
/// match: read [`Cube::encoding`] first if that matters.
///
/// **Why 68 samples.** A grid that lands on the nodes of the tables sees nothing between them:
/// a smooth look baked at 17 and at 33 points agrees exactly at 17, 33, 65 and 129 samples per
/// axis, and differs by 0.0445 over 38, 68 or 97. A sample every 1/67 of the domain shares a
/// node with a table only of 68, 135 or 202 points (67 is prime), so the default sees between
/// the nodes of the usual sizes.
///
/// **Cost.** The memory is 16 bytes a sample (three channel lists and the combined list): 5.0 MB
/// at the default, 34 MB at 129 samples. On the measured host the time was about 6 ms at the
/// default and about 40 ms at 129 for two 3D tables.
///
/// ```
/// use lut_rs::{Body, Cube, CompareError, CompareOptions, Lut3d, compare};
///
/// let a = Cube::new(Body::D3(Lut3d::identity(17)?));
/// let same = compare(&a, &a, &CompareOptions::default())?;
/// assert_eq!(same.max_combined, 0.0);
///
/// // Neither the title nor the comments are read.
/// let mut b = a.clone();
/// b.title = Some("retitled".into());
/// assert_eq!(compare(&a, &b, &CompareOptions::default())?.p99_combined, 0.0);
///
/// let one = CompareOptions { samples: 1, ..CompareOptions::default() };
/// assert_eq!(
///     compare(&a, &a, &one),
///     Err(CompareError::Samples { samples: 1, min: 2, max: 129 })
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn compare(a: &Cube, b: &Cube, opts: &CompareOptions) -> Result<Comparison, CompareError> {
    if opts.samples < CompareOptions::MIN_SAMPLES || opts.samples > CompareOptions::MAX_SAMPLES {
        return Err(CompareError::Samples {
            samples: opts.samples,
            min: CompareOptions::MIN_SAMPLES,
            max: CompareOptions::MAX_SAMPLES,
        });
    }
    let domain = match opts.domain {
        Some(domain) => domain,
        None => union(input_domain(a), input_domain(b)).map_err(CompareError::Domain)?,
    };

    let n = u32::from(opts.samples);
    let nodes = axis(&domain, n);
    let total = n.saturating_mul(n).saturating_mul(n);
    let capacity = usize::try_from(total).unwrap_or(0);
    let mut channels: [Vec<f32>; 3] = [
        Vec::with_capacity(capacity),
        Vec::with_capacity(capacity),
        Vec::with_capacity(capacity),
    ];
    let mut combined: Vec<f32> = Vec::with_capacity(capacity);

    let mut max = [0.0_f32; 3];
    let mut max_combined = 0.0_f32;
    let mut worst = domain.lo();
    for blue in &nodes {
        for green in &nodes {
            for red in &nodes {
                let point = [red[0], green[1], blue[2]];
                let x = a.eval(point, opts.interp);
                let y = b.eval(point, opts.interp);
                let mut largest = 0.0_f32;
                for ((list, top), (&x, &y)) in channels
                    .iter_mut()
                    .zip(max.iter_mut())
                    .zip(x.iter().zip(y.iter()))
                {
                    let d = difference(x, y);
                    list.push(d);
                    if d > *top {
                        *top = d;
                    }
                    if d > largest {
                        largest = d;
                    }
                }
                combined.push(largest);
                if largest > max_combined {
                    max_combined = largest;
                    worst = point;
                }
            }
        }
    }

    let [red, green, blue] = &mut channels;
    Ok(Comparison {
        max,
        p99: [p99(red), p99(green), p99(blue)],
        max_combined,
        p99_combined: p99(&mut combined),
        worst,
        samples: total,
    })
}

/// The input domain: the table's for a `D1` or `D3`, the shaper's for a `Shaped` body.
fn input_domain(cube: &Cube) -> Domain {
    match &cube.body {
        Body::D1(lut) => lut.domain(),
        Body::D3(lut) => lut.domain(),
        Body::Shaped { shaper, .. } => shaper.domain(),
    }
}

/// Per channel the smaller lower bound and the larger upper bound, with `-0.0` below `0.0`. The
/// comparisons are `total_cmp`, which is numeric order for finite values (there is no NaN rule
/// to pick) and puts `-0.0` first. `<` and `>` call `-0.0` and `0.0` a tie and keep the first
/// cube's zero, so the union's corner, and `worst` with it, would take its sign from the
/// argument order (PATCH-005).
fn union(a: Domain, b: Domain) -> Result<Domain, DomainError> {
    let mut lo = a.lo();
    let mut hi = a.hi();
    for ((lo, hi), (&other_lo, &other_hi)) in lo
        .iter_mut()
        .zip(hi.iter_mut())
        .zip(b.lo().iter().zip(b.hi().iter()))
    {
        if other_lo.total_cmp(lo).is_lt() {
            *lo = other_lo;
        }
        if other_hi.total_cmp(hi).is_gt() {
            *hi = other_hi;
        }
    }
    Domain::new(lo, hi)
}

/// Rule 3: equal bits are 0 (so `inf` against `inf` is not NaN), otherwise `|x - y|`, with NaN
/// raised to `+inf` so it can never hide from a maximum.
fn difference(x: f32, y: f32) -> f32 {
    if x.to_bits() == y.to_bits() {
        return 0.0;
    }
    let d = (x - y).abs();
    if d.is_nan() { f32::INFINITY } else { d }
}

/// Rule 6: the value at 1-based rank `ceil(99 n / 100)` of the list in `total_cmp` order. It
/// reorders `list`; `total_cmp` orders every bit pattern, so the value at a rank does not
/// depend on how the selection gets there.
fn p99(list: &mut [f32]) -> f32 {
    let rank = list.len().saturating_mul(99).div_ceil(100);
    let index = rank.saturating_sub(1);
    if index >= list.len() {
        return 0.0;
    }
    *list.select_nth_unstable_by(index, f32::total_cmp).1
}
