//! `lut_from_hald` (SPEC-033): a 3D table from the pixels of a Hald CLUT image.

use alloc::boxed::Box;

use crate::error::{HaldError, TableError};
use crate::model::{Domain, Lut3d};

/// The smallest and largest Hald level. Level `L` gives a table of size `L^2`, and 16 gives 256,
/// the largest 3D size the crate supports.
const MIN_LEVEL: u16 = 2;
const MAX_LEVEL: u16 = 16;

/// A 3D table from the pixels of a Hald CLUT image the caller has decoded.
///
/// A Hald image of level `L` is `L^3` pixels wide and `L^3` pixels high and holds the `L^6`
/// nodes of a table of size `N = L^2`, red fastest (P-07). The crate reads no image file: pass
/// the image's pixels row-major, decoded to `f32` (an 8-bit image as `v / 255`, a 16-bit one as
/// `v / 65535`). An 8-bit image holds only 256 levels per channel, so it carries less precision
/// than the table it makes.
///
/// The rule (DEC-006, SPEC-033):
/// 1. A `level` outside 2 to 16 returns [`HaldError::Level`], whatever the pixels are.
/// 2. `rgb.len()` other than `level^6` returns [`HaldError::Length`]. Both checks run before
///    anything is allocated.
/// 3. The first non-finite value in pixel order, then channel order, returns
///    [`HaldError::NonFinite`]; `index` counts pixels, not floats.
/// 4. Otherwise the result is a [`Lut3d`] of size `N = level^2` over [`Domain::UNIT`] whose
///    entry `r + N*g + N*N*b` is pixel `r + N*g + N*N*b`, bit for bit: no scaling, clamping or
///    rounding, so `-0.0` and values outside \[0, 1\] are kept.
///
/// Where a node is in the image: node `(r, g, b)` is at column `x = r + N * (g % L)` and row
/// `y = g / L + L * b`, so the pixel's index in the row-major slice is `y * L^3 + x`, which is
/// `r + N*g + N*N*b` again.
///
/// What the caller decodes: the pixel values are the table's output colours for the unit input
/// grid, so a table made from an identity image maps each colour to itself, to the precision of
/// the image. Colour encodings are not converted or checked.
///
/// ```
/// use lut_rs::{Interp, lut_from_hald};
///
/// // A level 2 identity image: 64 pixels, red fastest, nodes at 0, 1/3, 2/3, 1 per channel.
/// let node = |k: usize| k as f32 / 3.0;
/// let mut pixels = Vec::new();
/// for b in 0..4 {
///     for g in 0..4 {
///         for r in 0..4 {
///             pixels.push([node(r), node(g), node(b)]);
///         }
///     }
/// }
/// let lut = lut_from_hald(2, &pixels)?;
/// assert_eq!(lut.size(), 4);
/// assert_eq!(lut.eval([1.0, 0.0, 1.0], Interp::Tetrahedral), [1.0, 0.0, 1.0]);
/// # Ok::<(), lut_rs::HaldError>(())
/// ```
pub fn lut_from_hald(level: u16, rgb: &[[f32; 3]]) -> Result<Lut3d, HaldError> {
    if !(MIN_LEVEL..=MAX_LEVEL).contains(&level) {
        return Err(HaldError::Level {
            level,
            min: MIN_LEVEL,
            max: MAX_LEVEL,
        });
    }
    // `level` is at most 16 here, so `level^6` is at most 2^24 and `level^2` at most 256.
    let size = level.saturating_mul(level);
    let expected = usize::from(level).saturating_pow(6);
    if rgb.len() != expected {
        return Err(HaldError::Length {
            expected,
            found: rgb.len(),
        });
    }
    for (index, pixel) in rgb.iter().enumerate() {
        for (channel, value) in pixel.iter().enumerate() {
            if !value.is_finite() {
                return Err(HaldError::NonFinite {
                    index,
                    // A pixel has three channels, so this never saturates.
                    channel: u8::try_from(channel).unwrap_or(u8::MAX),
                });
            }
        }
    }
    // Only now is the table allocated, after the checks that bound its size.
    let table: Box<[[f32; 3]]> = rgb.into();
    Lut3d::from_table(size, Domain::UNIT, table).map_err(|e| match e {
        // The checks above make each of these unreachable; they are mapped, not unwrapped.
        TableError::Length { expected, found } => HaldError::Length { expected, found },
        TableError::NonFinite { index, channel } => HaldError::NonFinite { index, channel },
        // `TableError` is `#[non_exhaustive]` outside the crate only: a new variant is a compile error
        // here, so it is decided on purpose and not reported as a level error.
        TableError::Size(_) => HaldError::Level {
            level,
            min: MIN_LEVEL,
            max: MAX_LEVEL,
        },
    })
}
