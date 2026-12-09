//! Applying a [`Cube`] to a buffer of interleaved `f32` pixels (SPEC-019).

use crate::error::ApplyError;
use crate::eval::Interp;
use crate::model::Cube;

/// The sample order of an interleaved pixel buffer.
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
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Strength<'m> {
    /// One strength for every pixel.
    Uniform(f32),
    /// One strength per pixel.
    PerPixel(&'m [f32]),
}

/// The options of [`Cube::apply_f32`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Apply<'m> {
    /// The 3D interpolation.
    pub interp: Interp,
    /// The strength.
    pub strength: Strength<'m>,
}

impl Layout {
    fn channels(self) -> u8 {
        match self {
            Layout::Rgb => 3,
            Layout::Rgba | Layout::Bgra => 4,
        }
    }
}

impl Cube {
    /// STUB.
    pub fn apply_f32(
        &self,
        px: &mut [f32],
        layout: Layout,
        opts: &Apply<'_>,
    ) -> Result<(), ApplyError> {
        let channels = layout.channels();
        let step = usize::from(channels);
        let whole = px.chunks_exact(step);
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
}
