//! `compare` (SPEC-038): how far two cubes differ, over a dense sample and the tables' own
//! nodes, in the tables' own encoding.

use alloc::vec::Vec;
use core::fmt;

use crate::error::DomainError;
use crate::eval::Interp;
use crate::model::{Body, Cube, Domain, Lut1d, Lut3d, axis};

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

/// How far two cubes differ: the maxima over the sample grid and the tables' nodes, the p99
/// figures over the grid alone. Every figure is at least 0.
///
/// Only the crate builds one, so a figure can be added later.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Comparison {
    /// The largest difference in each channel.
    pub max: [f32; 3],
    /// The p99 difference in each channel (nearest rank), over the grid samples.
    pub p99: [f32; 3],
    /// The largest combined difference: the largest channel difference at a point, maximised
    /// over the points. It is the largest of [`max`](Self::max).
    pub max_combined: f32,
    /// The p99 of the combined differences, over the grid samples. It is at least each channel's
    /// p99.
    pub p99_combined: f32,
    /// The point of [`max_combined`](Self::max_combined), a grid sample or a table node: the
    /// lowest one, by blue, then green, then red; the domain's lower corner when every difference
    /// is 0.
    pub worst: [f32; 3],
    /// The number of grid samples, `samples^3`. The tables' nodes are not counted.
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

/// How far two cubes differ: the maximum and the p99 difference, per channel and combined, in
/// the tables' own encoding. The p99 is taken over a dense grid; the maximum over that grid and
/// over every node of each cube's first table.
///
/// The rule (DEC-006, SPEC-038, PATCH-006); it adds no numeric rule, the
/// evaluation is [`Cube::eval`]:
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
/// 5. The maximum is the largest difference over all points, the samples of rule 2 and the
///    nodes of rule 7. `worst` is the lowest point, by blue, then green, then red in `total_cmp`
///    order, where the combined difference reaches `max_combined`; the domain's lower corner
///    when every difference is 0. It does not depend on the order the points are visited in.
/// 6. The p99 is nearest rank over the samples of rule 2: sort the `n` differences with
///    `f32::total_cmp` and take the one at 1-based rank `ceil(99 n / 100)`.
/// 7. Both cubes are also evaluated at every node of each cube's first table (the one an input
///    meets first: the 1D table, the 3D table, or the shaper), each coordinate clamped to the
///    sampled box. A 1D table's channels are independent, so its node `k` is one point, node `k`
///    of all three channels. These points count for `max`, `max_combined` and `worst`. They do
///    not count for the p99 figures or `samples`.
///
/// The result is bit-identical on x86_64, aarch64 and wasm32, is 0 for a cube against itself,
/// and is the same for `compare(a, b)` and `compare(b, a)`. Neither cube's title, comments,
/// dialect, video-range flags or encoding is read, and the two encodings are not checked to
/// match: read [`Cube::encoding`] first if that matters.
///
/// **What the maximum guarantees.** For tables whose evaluation does not overflow (a parsed
/// table's never does):
/// - Two `D1` cubes of any sizes and domains: the difference is piecewise linear with its corners
///   at the nodes, so `max` is the true maximum over the sampled box, up to the rounding of the
///   node coordinates to `f32`. For domains near 0 that is small: 0.0011 at most in random
///   tables of up to 65,536 entries in `[0, 1]`. It can matter for a finely divided table over a
///   narrow domain far from 0, where a point between two nodes can show a visibly larger
///   difference if neighbouring entries jump.
/// - Two `D3` cubes with the same size and domain: the difference at any point is a weighted mean
///   of the differences at the nodes, so the same holds over the whole input domain. With an
///   explicit box the nodes outside it are clamped to its surface, so the maximum inside a cell
///   the box cuts is only sampled.
/// - `D3` cubes of different sizes or domains, a `D1` against a `D3`, and any shaped cube: a
///   sampled maximum. The nodes of a shaped cube's 3D table are not visited, since that needs the
///   shaper's inverse.
///
/// A maximum of 0 is not an identity check, and the p99 figures are sampled in every case. To
/// check that two tables are identical, compare [`Cube::canonical_bytes`].
///
/// **Why 68 samples.** A grid that lands on the nodes of a table sees nothing between them. A
/// smooth look baked at 17 and at 33 points has a p99 of 0 over 17 samples per axis and of 0.0445
/// over 68; its maximum is 0.0466 at both, because rule 7 visits the 33-point table's nodes. The
/// p99, and the maxima where they are sampled, still need samples between nodes. A sample every
/// 1/67 of the domain shares an interior node only with a table of `67 k + 1` points (68, 135,
/// 202, 269 and so on, as 67 is prime), so the default looks between the nodes of the usual sizes.
///
/// **Cost.** The memory is 16 bytes a sample (three channel lists and the combined list): 5.0 MB
/// at the default, 34 MB at 129 samples, and one list of a table's node coordinates, at most
/// 786 KB. The node pass grows with the table: on an Apple M4 Pro, two 3D tables of one size
/// took about 6 ms at the default at 17 and 33 points, 10 ms at 65, 40 ms at 129 and 280 ms at
/// 256, and two 65,536-entry 1D tables 5 ms. Two large tables of different sizes cost both
/// passes.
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

    let mut top = Top {
        max: [0.0; 3],
        combined: 0.0,
        worst: domain.lo(),
    };
    for blue in &nodes {
        for green in &nodes {
            for red in &nodes {
                let point = [red[0], green[1], blue[2]];
                let (each, largest) = differences(a, b, point, opts.interp);
                for (list, d) in channels.iter_mut().zip(each) {
                    list.push(d);
                }
                combined.push(largest);
                top.visit(point, each, largest);
            }
        }
    }

    // Rule 7: the tables' own nodes, which the grid steps over in a table finer than it.
    let mut at_node = |point: [f32; 3]| {
        let point = clamp_to(&domain, point);
        let (each, largest) = differences(a, b, point, opts.interp);
        top.visit(point, each, largest);
    };
    for_each_node(a, &mut at_node);
    if !same_nodes(a, b) {
        for_each_node(b, &mut at_node);
    }

    let [red, green, blue] = &mut channels;
    Ok(Comparison {
        max: top.max,
        p99: [p99(red), p99(green), p99(blue)],
        max_combined: top.combined,
        p99_combined: p99(&mut combined),
        worst: top.worst,
        samples: total,
    })
}

/// The running maxima (rule 5).
struct Top {
    max: [f32; 3],
    combined: f32,
    worst: [f32; 3],
}

impl Top {
    /// Takes one point. A tie for the largest combined difference goes to the lower point, blue
    /// first, then green, then red: that is the grid's own order, and it does not depend on which
    /// cube is `a`, although the order the tables' nodes are visited in does.
    fn visit(&mut self, point: [f32; 3], each: [f32; 3], largest: f32) {
        for (top, d) in self.max.iter_mut().zip(each) {
            if d > *top {
                *top = d;
            }
        }
        let tie = largest.to_bits() == self.combined.to_bits();
        if largest > self.combined || (tie && is_before(point, self.worst)) {
            self.combined = largest;
            self.worst = point;
        }
    }
}

/// Whether `p` is below `q`, blue first, then green, then red, in `total_cmp` order.
fn is_before([pr, pg, pb]: [f32; 3], [qr, qg, qb]: [f32; 3]) -> bool {
    pb.total_cmp(&qb)
        .then(pg.total_cmp(&qg))
        .then(pr.total_cmp(&qr))
        .is_lt()
}

/// Rules 3 and 4 at one point: the difference in each channel, and the largest of them.
fn differences(a: &Cube, b: &Cube, point: [f32; 3], interp: Interp) -> ([f32; 3], f32) {
    let [xr, xg, xb] = a.eval(point, interp);
    let [yr, yg, yb] = b.eval(point, interp);
    let each = [difference(xr, yr), difference(xg, yg), difference(xb, yb)];
    let mut largest = 0.0_f32;
    for d in each {
        if d > largest {
            largest = d;
        }
    }
    (each, largest)
}

/// The table an input meets first, whose nodes rule 7 visits.
enum First<'c> {
    OneD(&'c Lut1d),
    ThreeD(&'c Lut3d),
}

fn first_table(cube: &Cube) -> First<'_> {
    match &cube.body {
        Body::D1(lut) => First::OneD(lut),
        Body::D3(lut) => First::ThreeD(lut),
        Body::Shaped { shaper, .. } => First::OneD(shaper),
    }
}

/// Calls `visit` at each node of the cube's first table. A 1D table's channels are independent, so
/// node `k` of all three at once covers every entry in `N` points; a 3D table has `N^3`.
fn for_each_node(cube: &Cube, visit: &mut impl FnMut([f32; 3])) {
    match first_table(cube) {
        First::OneD(lut) => {
            for node in axis(&lut.domain(), lut.size()) {
                visit(node);
            }
        }
        First::ThreeD(lut) => {
            let nodes = axis(&lut.domain(), u32::from(lut.size()));
            for blue in &nodes {
                for green in &nodes {
                    for red in &nodes {
                        visit([red[0], green[1], blue[2]]);
                    }
                }
            }
        }
    }
}

/// Whether the two cubes' first tables have the same nodes, so one pass covers both. It only saves
/// time: visiting them twice gives the same result.
fn same_nodes(a: &Cube, b: &Cube) -> bool {
    let same_size = match (first_table(a), first_table(b)) {
        (First::OneD(x), First::OneD(y)) => x.size() == y.size(),
        (First::ThreeD(x), First::ThreeD(y)) => x.size() == y.size(),
        _ => false,
    };
    let bits = |d: Domain| (d.lo().map(f32::to_bits), d.hi().map(f32::to_bits));
    same_size && bits(input_domain(a)) == bits(input_domain(b))
}

/// `point` moved to the nearest point of the sampled box, channel by channel. `total_cmp`, as in
/// [`union`], so no point is below the box's lower corner in the order [`is_before`] uses.
fn clamp_to(domain: &Domain, mut point: [f32; 3]) -> [f32; 3] {
    for ((x, lo), hi) in point.iter_mut().zip(domain.lo()).zip(domain.hi()) {
        if x.total_cmp(&lo).is_lt() {
            *x = lo;
        } else if x.total_cmp(&hi).is_gt() {
            *x = hi;
        }
    }
    point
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
