//! Applying a [`Cube`] to a buffer of interleaved `f32` pixels (SPEC-019).

use crate::error::ApplyError;
use crate::eval::Interp;
use crate::model::Cube;

/// The sample order of an interleaved pixel buffer. A `match` outside the crate needs a
/// wildcard arm (`#[non_exhaustive]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Layout {
    /// Three samples per pixel: R, G, B.
    Rgb,
    /// Four samples per pixel: R, G, B, A.
    Rgba,
    /// Four samples per pixel: B, G, R, A.
    Bgra,
}

/// How strongly the table is applied.
///
/// Each value is clamped to [0, 1] on use (NaN counts as 0); see [`Cube::apply_f32`]. The enum
/// is `#[non_exhaustive]`, so a `match` outside the crate needs a wildcard arm.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Strength<'m> {
    /// One strength for every pixel.
    Uniform(f32),
    /// One strength per pixel: the slice holds exactly one value per pixel of the buffer.
    PerPixel(&'m [f32]),
}

/// The options of [`Cube::apply_f32`].
///
/// The fields are public and the struct is not `#[non_exhaustive]`, so callers build it with a
/// struct literal; there is no `Default`, because the interpolation is the caller's choice.
///
/// ```
/// use lut_rs::{Apply, Body, Cube, Interp, Layout, Lut3d, Strength};
///
/// let cube = Cube::new(Body::D3(Lut3d::identity(2).unwrap()));
/// let mut px = [0.25_f32, 0.5, 0.75, 1.0];
/// let opts = Apply { interp: Interp::Trilinear, strength: Strength::Uniform(1.0) };
/// cube.apply_f32(&mut px, Layout::Rgba, &opts).unwrap();
/// assert_eq!(px[3], 1.0); // alpha is never touched
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Apply<'m> {
    /// The 3D interpolation.
    pub interp: Interp,
    /// The strength.
    pub strength: Strength<'m>,
}

impl Layout {
    /// Samples per pixel: 3 or 4.
    pub(crate) fn channels(self) -> u8 {
        match self {
            Layout::Rgb => 3,
            Layout::Rgba | Layout::Bgra => 4,
        }
    }

    /// Whether the first three samples are B, G, R rather than R, G, B.
    pub(crate) fn is_bgr(self) -> bool {
        match self {
            Layout::Rgb | Layout::Rgba => false,
            Layout::Bgra => true,
        }
    }
}

/// The strength clamp (DEC-006): NaN and anything not above 0 (so `-0.0` and `-inf` too)
/// become 0, anything at or above 1 (so `+inf` too) becomes 1, everything else is kept.
///
/// The comparisons are written out because `f32::clamp` passes a NaN through.
pub(crate) fn clamp_strength(s: f32) -> f32 {
    if s.is_nan() || s <= 0.0 {
        0.0
    } else if s >= 1.0 {
        1.0
    } else {
        s
    }
}

/// The blend of one colour channel (DEC-006), with `s` already clamped.
///
/// `x + (s * (y - x))`, in that order and never fused, except at the two ends, which are
/// exact: the formula alone misses `y` at `s = 1` on wide-range input.
pub(crate) fn blend(x: f32, y: f32, s: f32) -> f32 {
    if s == 1.0 { y } else { x + (s * (y - x)) }
}

/// The two checks of every `apply_*` (DEC-006), in this order and before any write: the
/// buffer length (`Length`), then the per-pixel slice length (`StrengthLength`).
pub(crate) fn check<T>(px: &[T], layout: Layout, opts: &Apply<'_>) -> Result<(), ApplyError> {
    let channels = layout.channels();
    let whole = px.chunks_exact(usize::from(channels));
    if !whole.remainder().is_empty() {
        return Err(ApplyError::Length {
            len: px.len(),
            channels,
        });
    }
    let pixels = whole.len();
    if let Strength::PerPixel(m) = opts.strength
        && m.len() != pixels
    {
        return Err(ApplyError::StrengthLength {
            pixels,
            found: m.len(),
        });
    }
    Ok(())
}

/// The shape of a buffer whose rows may be padded (SPEC-036).
///
/// The fields are public and the struct is not `#[non_exhaustive]`, so callers build it with a
/// struct literal; there is no `Default`, as for [`Apply`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rows {
    /// Pixels per row.
    pub width: usize,
    /// Rows.
    pub height: usize,
    /// Samples from the start of one row to the start of the next.
    pub stride: usize,
}

/// The checks of every strided `apply_*` (SPEC-036), in this order and before any write: the
/// stride against a row (`Stride`), the buffer against the rows (`RowsLength`), then the
/// per-pixel slice against the image's pixels (`StrengthLength`).
pub(crate) fn check_rows<T>(
    px: &[T],
    rows: Rows,
    layout: Layout,
    opts: &Apply<'_>,
) -> Result<(), ApplyError> {
    let Rows {
        width,
        height,
        stride,
    } = rows;
    // A row that overflows is longer than any stride.
    let Some(row) = width.checked_mul(usize::from(layout.channels())) else {
        return Err(ApplyError::Stride {
            stride,
            row: usize::MAX,
        });
    };
    if stride < row {
        return Err(ApplyError::Stride { stride, row });
    }
    // The last row need not be padded. A saturated `needed` is longer than any buffer.
    let needed = match height.checked_sub(1) {
        Some(before) => before.saturating_mul(stride).saturating_add(row),
        None => 0,
    };
    if px.len() < needed {
        return Err(ApplyError::RowsLength {
            len: px.len(),
            needed,
        });
    }
    // `width * height <= needed` here, so this cannot saturate.
    let pixels = width.saturating_mul(height);
    if let Strength::PerPixel(m) = opts.strength
        && m.len() != pixels
    {
        return Err(ApplyError::StrengthLength {
            pixels,
            found: m.len(),
        });
    }
    Ok(())
}

/// Calls `each(row, strength)` for each row of `rows`, in order: the row's `width * channels`
/// samples (the padding is never passed on) and, for a per-pixel strength, that row's `width`
/// values (`m[r * width ..]`: one per pixel of the image, not indexed by buffer position).
///
/// The buffer has passed [`check_rows`]. No call when a row or the image is empty, so
/// `chunks_mut` never gets 0.
pub(crate) fn for_rows<T>(
    px: &mut [T],
    rows: Rows,
    layout: Layout,
    strength: Strength<'_>,
    mut each: impl FnMut(&mut [T], Strength<'_>),
) {
    let row = rows.width.saturating_mul(usize::from(layout.channels()));
    if row == 0 || rows.height == 0 {
        return;
    }
    let chunks = px.chunks_mut(rows.stride).take(rows.height);
    match strength {
        Strength::PerPixel(m) => {
            for (chunk, m) in chunks.zip(m.chunks(rows.width)) {
                if let Some(chunk) = chunk.get_mut(..row) {
                    each(chunk, Strength::PerPixel(m));
                }
            }
        }
        Strength::Uniform(s) => {
            for chunk in chunks {
                if let Some(chunk) = chunk.get_mut(..row) {
                    each(chunk, Strength::Uniform(s));
                }
            }
        }
    }
}

impl Cube {
    /// Applies the cube to an interleaved `f32` pixel buffer in place (DEC-006).
    ///
    /// - **Layouts.** [`Layout::Rgb`] is R, G, B; [`Layout::Rgba`] is R, G, B, A;
    ///   [`Layout::Bgra`] is B, G, R, A. The colour of a `Bgra` pixel goes to [`Cube::eval`] as
    ///   `[R, G, B]`, and each result is written back to the sample it came from.
    /// - **Alpha** is never read or written, so its bits (a NaN payload included) are
    ///   unchanged.
    /// - **Strength** is clamped to [0, 1] per value: NaN and anything not above 0 become 0,
    ///   anything at or above 1 becomes 1. The three channels of a pixel share one strength.
    /// - **The blend**, per colour channel, with `s` the clamped strength, `x` the input
    ///   sample and `y` the cube's output for the pixel: at `s == 0` the pixel is left
    ///   untouched (the cube is not evaluated), at `s == 1` `y` is written as it is, and
    ///   otherwise `x + (s * (y - x))`, in that order and never fused. So strength 0 changes no
    ///   bit and strength 1 writes exactly what [`Cube::eval`] returns, for every input.
    /// - **Inside (0, 1)** the result can be non-finite where the formula is: a NaN or infinite
    ///   sample gives NaN (the cube maps them to finite values, which `s == 1` writes), and
    ///   `y - x` overflows for finite samples of opposite sign near `f32::MAX`.
    /// - **Output** is not clamped, and `interp` is passed to `eval` unchanged (a 1D table
    ///   ignores it).
    ///
    /// # Errors
    ///
    /// Both checks run before any sample is written, so the buffer is unchanged on an error,
    /// and the buffer's check comes first:
    ///
    /// - [`ApplyError::Length`] if `px.len()` is not a multiple of the layout's channels;
    /// - [`ApplyError::StrengthLength`] if a per-pixel slice does not hold one value per pixel.
    ///
    /// An empty buffer is `Ok(())`. The function never panics.
    ///
    /// For a buffer whose rows are padded, see [`Cube::apply_f32_strided`].
    pub fn apply_f32(
        &self,
        px: &mut [f32],
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        self.apply_samples(px, layout, opts)
    }

    /// The loop of every `apply_*`: the checks, then each pixel through [`Cube::apply_pixel`].
    pub(crate) fn apply_samples<T: Sample>(
        &self,
        px: &mut [T],
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        check(px, layout, opts)?;
        self.apply_line(px, layout, opts.strength, opts.interp);
        Ok(())
    }

    /// The general pixel loop over a checked run of whole pixels.
    #[inline(always)]
    pub(crate) fn apply_line<T: Sample>(
        &self,
        px: &mut [T],
        layout: Layout,
        strength: Strength<'_>,
        interp: Interp,
    ) {
        let step = usize::from(layout.channels());
        let bgr = layout.is_bgr();
        let chunks = px.chunks_exact_mut(step);
        match strength {
            Strength::Uniform(s) => {
                let s = clamp_strength(s);
                for chunk in chunks {
                    self.apply_pixel(chunk, bgr, s, interp);
                }
            }
            Strength::PerPixel(m) => {
                for (chunk, &s) in chunks.zip(m) {
                    self.apply_pixel(chunk, bgr, clamp_strength(s), interp);
                }
            }
        }
    }

    /// The general path over the rows of a checked strided buffer (SPEC-036): `apply_line` on
    /// each row.
    //
    // Not inlined, on purpose: the row loop in its own function leaves the contiguous loop's
    // code generation alone; folding it into `apply_line` cost the tetrahedral integer paths
    // 4% to 5% (docs/benchmarks.md "After SPEC-036").
    #[inline(never)]
    pub(crate) fn apply_rows<T: Sample>(
        &self,
        px: &mut [T],
        rows: Rows,
        layout: Layout,
        opts: &Apply<'_>,
    ) {
        for_rows(px, rows, layout, opts.strength, |row, strength| {
            self.apply_line(row, layout, strength, opts.interp);
        });
    }

    /// One pixel's first three samples, with `s` clamped. Samples past the third are not
    /// read or written. Each sample is loaded as an `f32`, the cube and the blend work on
    /// `f32`, and each result is stored back (a no-op for `f32`, the quantiser for the
    /// integer types).
    fn apply_pixel<T: Sample>(&self, chunk: &mut [T], bgr: bool, s: f32, interp: Interp) {
        if s == 0.0 {
            return;
        }
        let Some([c0, c1, c2]) = chunk.first_chunk_mut::<3>() else {
            return;
        };
        let (r, b) = if bgr { (c2, c0) } else { (c0, c2) };
        let x = [r.load(), c1.load(), b.load()];
        let y = self.eval(x, interp);
        *r = T::store(blend(x[0], y[0], s));
        *c1 = T::store(blend(x[1], y[1], s));
        *b = T::store(blend(x[2], y[2], s));
    }

    /// Applies the cube to an interleaved `u16` pixel buffer in place (SPEC-020).
    ///
    /// The result is, bit for bit, [`Cube::apply_f32`] on the buffer converted to `f32`,
    /// followed by the quantiser, for every input:
    ///
    /// - **Convert.** Each colour sample `v` becomes `x = v as f32 / 65535.0`, a division
    ///   (never a multiply by a reciprocal).
    /// - **Apply.** The pixel goes through `apply_f32`'s per-pixel rule with the same
    ///   interpolation, strength and layout: the strength clamp, the exact ends and the literal
    ///   blend `x + (s * (y - x))` (see [`Cube::apply_f32`]). Layouts and alpha are as there:
    ///   the fourth sample of [`Layout::Rgba`] and [`Layout::Bgra`] is never read or written.
    /// - **Quantise.** Each result `y` becomes `q = y * 65535.0`. NaN gives 0. `q <= 0` gives 0
    ///   (`-0.0` and `-inf` too). `q >= 65535.0` gives 65535 (`+inf` too). Anything else gives
    ///   `(q + 0.5) as u32`: halves round up, and nothing wraps. This is not ffmpeg's rule,
    ///   which rounds down (DEC-009).
    /// - **Strength.** At strength 0 the pixel is not written and the table is not evaluated;
    ///   converting and quantising a `u16` gives it back, so this equals the definition. At
    ///   strength 1 the quantised table output is written.
    /// - **Fast path** (SPEC-035). For a buffer of at least 262,144 pixels with a 1D table (and,
    ///   on Apple targets, a 3D table behind a shaper or a plain 3D table under tetrahedral
    ///   interpolation; those were measured slower with tables on other CPUs), the per-channel
    ///   steps (the shaper, the domain mapping and the cell, or a 1D table's whole
    ///   output) are computed once per call for the 65,536 sample values into tables on the heap
    ///   (at most 960 KiB, freed before it returns) and looked up per pixel, with the same
    ///   operations, so the result is the definition's bit for bit. If an allocation fails, the
    ///   general path runs, with the same result. Smaller buffers, and the other bodies, allocate
    ///   nothing.
    ///
    /// # Errors
    ///
    /// The same two checks as [`Cube::apply_f32`], in the same order, before any write:
    /// [`ApplyError::Length`], then [`ApplyError::StrengthLength`]. The buffer is unchanged
    /// on an error, and an empty buffer is `Ok(())`. The function never panics.
    ///
    /// For a buffer whose rows are padded, see [`Cube::apply_u16_strided`].
    ///
    /// ```
    /// use lut_rs::{Apply, Body, Cube, Interp, Layout, Lut3d, Strength};
    ///
    /// let cube = Cube::new(Body::D3(Lut3d::identity(2).unwrap()));
    /// let mut px = [0_u16, 32768, 65535, 7];
    /// let opts = Apply { interp: Interp::Trilinear, strength: Strength::Uniform(1.0) };
    /// cube.apply_u16(&mut px, Layout::Rgba, &opts).unwrap();
    /// assert_eq!(px, [0, 32768, 65535, 7]); // alpha (the last sample) is never touched
    /// ```
    pub fn apply_u16(
        &self,
        px: &mut [u16],
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        crate::fast_u16::apply(self, px, layout, opts)
    }

    /// Applies the cube to an interleaved `u8` pixel buffer in place (SPEC-020).
    ///
    /// The same as [`Cube::apply_u16`] with `max` = 255.0 in place of 65535.0: each colour
    /// sample `v` becomes `v as f32 / 255.0`, the pixel goes through `apply_f32`'s per-pixel
    /// rule, and each result `y` becomes `q = y * 255.0` (NaN gives 0, `q <= 0` gives 0,
    /// `q >= 255.0` gives 255, otherwise `(q + 0.5) as u32`). Alpha is never read or written.
    ///
    /// - **Fast path** (SPEC-034). Every step before the interpolation reads one channel, and a
    ///   `u8` channel has 256 values, so the conversion, the shaper, the domain mapping and the
    ///   cell (or a 1D table's whole output) are computed once per call for the 256 values into
    ///   tables on the stack (about 7 KiB), with the same operations, and looked up per pixel.
    ///   The result is the definition's bit for bit, checked on all 2^24 RGB inputs for every
    ///   accepted corpus table. "No allocation" still holds.
    ///
    /// # Errors
    ///
    /// [`ApplyError::Length`], then [`ApplyError::StrengthLength`], before any write, as for
    /// [`Cube::apply_f32`]. The function never panics.
    ///
    /// For a buffer whose rows are padded, see [`Cube::apply_u8_strided`].
    pub fn apply_u8(
        &self,
        px: &mut [u8],
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        crate::fast_u8::apply(self, px, layout, opts)
    }

    /// Applies the cube to an `f32` buffer of padded rows in place (SPEC-036).
    ///
    /// The buffer holds `rows.height` rows of `rows.width` pixels, each row starting
    /// `rows.stride` samples after the one before (a stride is in samples, and need not be a
    /// multiple of the channels). The result is, bit for bit, [`Cube::apply_f32`] on each row's
    /// `rows.width * channels` samples in turn, for every layout, interpolation and strength.
    ///
    /// - **The rows.** Row `r` is `px[r * stride .. r * stride + width * channels]`. The samples
    ///   between rows (the padding) and any after the last row are never read or written.
    /// - **The buffer** needs `(height - 1) * stride + width * channels` samples (0 for no
    ///   rows): the last row need not be padded, and a longer buffer is accepted. Its length
    ///   need not be a multiple of the channels.
    /// - **Strength.** [`Strength::PerPixel`] holds one value per pixel of the image,
    ///   `width * height` values, row-major: pixel `x` of row `r` has `m[r * width + x]`. It is
    ///   not indexed by buffer position.
    ///
    /// # Errors
    ///
    /// The checks run in this order, before any write, so the buffer is unchanged on an error:
    ///
    /// - [`ApplyError::Stride`] if `width * channels` overflows (`row` is then `usize::MAX`) or
    ///   the stride is shorter than a row, for every height, 0 and 1 included;
    /// - [`ApplyError::RowsLength`] if the buffer is shorter than the rows need;
    /// - [`ApplyError::StrengthLength`] if a per-pixel slice does not hold `width * height`
    ///   values.
    ///
    /// A `width` or `height` of 0 is `Ok(())` once the checks pass, and nothing is written. The
    /// function never panics.
    pub fn apply_f32_strided(
        &self,
        px: &mut [f32],
        rows: Rows,
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        check_rows(px, rows, layout, opts)?;
        self.apply_rows(px, rows, layout, opts);
        Ok(())
    }

    /// Applies the cube to a `u16` buffer of padded rows in place (SPEC-036).
    ///
    /// The result is, bit for bit, [`Cube::apply_u16`] on each row's `rows.width * channels`
    /// samples in turn. The rows, the buffer, the strength indexing and the checks (and their
    /// order) are those of [`Cube::apply_f32_strided`]; the padding is never read or written.
    ///
    /// **Fast path.** The tables of [`Cube::apply_u16`] are built once per call, and the choice
    /// between them and the general path counts the whole image (`width * height` pixels), not a
    /// row, so a padded frame is as fast as a contiguous one (SPEC-035, SPEC-036). The bits are
    /// the same either way.
    ///
    /// # Errors
    ///
    /// [`ApplyError::Stride`], [`ApplyError::RowsLength`], then [`ApplyError::StrengthLength`],
    /// before any write, as for [`Cube::apply_f32_strided`]. The function never panics.
    ///
    /// ```
    /// use lut_rs::{Apply, Body, Cube, Interp, Layout, Lut3d, Rows, Strength};
    ///
    /// let cube = Cube::new(Body::D3(Lut3d::identity(2).unwrap()));
    /// // Two rows of two `Rgb` pixels (6 samples), 7 samples apart: one padding sample between.
    /// let mut px = [0_u16, 32768, 65535, 65535, 0, 32768, 9, 0, 65535, 32768, 32768, 65535, 0];
    /// let rows = Rows { width: 2, height: 2, stride: 7 };
    /// let opts = Apply { interp: Interp::Trilinear, strength: Strength::Uniform(1.0) };
    /// cube.apply_u16_strided(&mut px, rows, Layout::Rgb, &opts).unwrap();
    /// assert_eq!(px[6], 9); // the padding is never touched
    /// ```
    pub fn apply_u16_strided(
        &self,
        px: &mut [u16],
        rows: Rows,
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        check_rows(px, rows, layout, opts)?;
        // `width * height <= needed <= px.len()` once the check has passed.
        let pixels = rows.width.saturating_mul(rows.height);
        crate::fast_u16::apply_rows(self, px, pixels, Some(rows), layout, opts);
        Ok(())
    }

    /// Applies the cube to a `u8` buffer of padded rows in place (SPEC-036).
    ///
    /// The result is, bit for bit, [`Cube::apply_u8`] on each row's `rows.width * channels`
    /// samples in turn. The rows, the buffer, the strength indexing and the checks (and their
    /// order) are those of [`Cube::apply_f32_strided`]; the padding is never read or written. The
    /// tables of [`Cube::apply_u8`] are built once per call, not once per row.
    ///
    /// # Errors
    ///
    /// [`ApplyError::Stride`], [`ApplyError::RowsLength`], then [`ApplyError::StrengthLength`],
    /// before any write, as for [`Cube::apply_f32_strided`]. The function never panics.
    pub fn apply_u8_strided(
        &self,
        px: &mut [u8],
        rows: Rows,
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        check_rows(px, rows, layout, opts)?;
        crate::fast_u8::apply_rows(self, px, Some(rows), layout, opts);
        Ok(())
    }
}

/// A sample type of an interleaved buffer: `f32`, `u16` or `u8`. Private: the public surface
/// is the three `apply_*` methods.
pub(crate) trait Sample: Copy {
    /// The sample as the `f32` the cube is evaluated on.
    fn load(self) -> f32;
    /// The result of the blend, as a sample.
    fn store(y: f32) -> Self;
}

impl Sample for f32 {
    fn load(self) -> f32 {
        self
    }

    fn store(y: f32) -> f32 {
        y
    }
}

impl Sample for u16 {
    fn load(self) -> f32 {
        f32::from(self) / 65535.0
    }

    fn store(y: f32) -> u16 {
        u16::try_from(quantise(y, 65535.0)).unwrap_or(u16::MAX)
    }
}

impl Sample for u8 {
    fn load(self) -> f32 {
        f32::from(self) / 255.0
    }

    fn store(y: f32) -> u8 {
        u8::try_from(quantise(y, 255.0)).unwrap_or(u8::MAX)
    }
}

/// The quantiser (SPEC-020): `q = y * max`; NaN gives 0, `q <= 0` gives 0 (`-0.0` and `-inf`
/// too), `q >= max` gives `max` (`+inf` too), otherwise `(q + 0.5) as u32`. `max` is 65535.0 or
/// 255.0. Only `*`, `+`, comparisons and the cast, which is in range there.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "`max` is 65535.0 or 255.0, and q + 0.5 lies in (0.5, max + 0.5), so each cast is in range"
)]
fn quantise(y: f32, max: f32) -> u32 {
    let q = y * max;
    if q.is_nan() || q <= 0.0 {
        0
    } else if q >= max {
        max as u32
    } else {
        (q + 0.5) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::quantise;

    /// The quantiser's rule (SPEC-020): `q = y * max`; NaN, `q <= 0` (`-0.0` and `-inf`
    /// included) give 0, `q >= max` (`+inf` included) gives `max`, else `(q + 0.5) as u32`.
    #[test]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "test values"
    )]
    fn quantise_non_finite() {
        for max in [255.0_f32, 65535.0] {
            let top = max as u32;
            assert_eq!(quantise(f32::NAN, max), 0);
            assert_eq!(quantise(f32::from_bits(0xFFC0_0001), max), 0);
            assert_eq!(quantise(f32::INFINITY, max), top);
            assert_eq!(quantise(f32::NEG_INFINITY, max), 0);
            assert_eq!(quantise(-0.0, max), 0);
            assert_eq!(quantise(0.0, max), 0);
            assert_eq!(quantise(f32::MAX, max), top);
            assert_eq!(quantise(-f32::MAX, max), 0);
            // Finite controls: the stub's constant 0 cannot pass these.
            assert_eq!(quantise(1.0, max), top);
            assert_eq!(quantise(1.5, max), top);
            assert_eq!(quantise(-0.25, max), 0);
            assert_eq!(quantise(0.5, max), (max * 0.5 + 0.5) as u32);
        }
    }

    /// The rule is `(q + 0.5) as u32` in `f32`: just below 0.5 the sum rounds up to 1.0. A
    /// `max` of 1024 (a power of two) keeps `y * max` exact, so `q` is chosen directly.
    #[test]
    fn quantise_adds_in_f32() {
        let max = 1024.0;
        let below_half = f32::from_bits(0x3EFF_FFFF);
        assert!(below_half < 0.5);
        assert_eq!(quantise(below_half / max, max), 1);
        // From 1 up the sum is exact, so the f32 just below k + 0.5 gives k.
        assert_eq!(quantise(1.5 / max, max), 2);
        assert_eq!(quantise(f32::from_bits(0x3FBF_FFFF) / max, max), 1);
    }
}
