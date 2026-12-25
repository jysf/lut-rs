//! The parsed `.cube` file: a validated table body plus the text around it.

use super::{Lut1d, Lut3d};
use crate::encoding::Encoding;
use crate::eval::Interp;
use alloc::{string::String, vec::Vec};

/// The table a `.cube` file holds. A match over it is checked by the compiler, so the enum
/// is deliberately not `#[non_exhaustive]` (DEC-004).
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// A `LUT_1D_SIZE` file.
    D1(Lut1d),
    /// A `LUT_3D_SIZE` file.
    D3(Lut3d),
    /// A Resolve file with both size keywords: a 1D shaper applied first, then a 3D table.
    Shaped {
        /// The 1D table applied to the input before the 3D table.
        shaper: Lut1d,
        /// The 3D table.
        lut: Lut3d,
    },
}

/// The dialect a `.cube` file was read as (DEC-005).
///
/// The reader decides it from the header: any of the four Resolve keywords, or both size
/// keywords, makes the file `Resolve`; anything else is `Adobe`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Dialect {
    /// The Adobe/Iridas form: `DOMAIN_MIN`, `DOMAIN_MAX` and one size keyword.
    Adobe,
    /// The DaVinci Resolve form: input ranges, video-range flags, or a shaper plus a 3D table.
    Resolve,
}

/// The two Resolve video-range flags. Metadata only: nothing in the crate acts on them.
///
/// `input` is set by `LUT_IN_VIDEO_RANGE` and `output` by `LUT_OUT_VIDEO_RANGE`. The format
/// has exactly these two flags, so the struct is not `#[non_exhaustive]` and callers build it
/// with a struct literal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VideoRange {
    /// `LUT_IN_VIDEO_RANGE` was present.
    pub input: bool,
    /// `LUT_OUT_VIDEO_RANGE` was present.
    pub output: bool,
}

/// A `.cube` file: the table and the text that came with it.
///
/// The fields are public because no invariant crosses them: the table's own invariants
/// live in its type. The struct is `#[non_exhaustive]`, so later versions can add fields
/// (the encoding) without a breaking change; build one with [`Cube::new`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Cube {
    /// The `TITLE` value, without its quotes.
    pub title: Option<String>,
    /// The text after the `#` of each comment line before the first data row, in file order.
    pub comments: Vec<String>,
    /// The table.
    pub body: Body,
    /// Unknown keywords kept by the lenient reader as (key, rest of the line), in file order.
    pub extra: Vec<(String, String)>,
    /// The dialect the file was read as.
    pub dialect: Dialect,
    /// The video-range flags the header carried.
    pub video_range: VideoRange,
    /// The colour encoding the table expects and produces, from the `# lut-rs v1:` comment;
    /// [`Encoding::UNKNOWN`] when the file has none (DEC-015).
    pub encoding: Encoding,
}

impl Cube {
    /// A cube with `body`, no title, no comments and no extra keywords.
    ///
    /// `dialect` is `Resolve` for a [`Body::Shaped`] body and `Adobe` otherwise, and
    /// `video_range` is both flags false and `encoding` is [`Encoding::UNKNOWN`].
    pub fn new(body: Body) -> Cube {
        let dialect = match body {
            Body::Shaped { .. } => Dialect::Resolve,
            Body::D1(_) | Body::D3(_) => Dialect::Adobe,
        };
        Cube {
            title: None,
            comments: Vec::new(),
            body,
            extra: Vec::new(),
            dialect,
            video_range: VideoRange::default(),
            encoding: Encoding::UNKNOWN,
        }
    }

    /// Evaluates the cube at `rgb` (DEC-006); neither fails nor panics.
    ///
    /// - [`Body::D3`]: the 3D table, with the given `interp` (trilinear or tetrahedral).
    /// - [`Body::Shaped`]: the shaper first, then the 3D table with the given `interp`. The
    ///   shaper's output goes straight into the 3D table, whose domain clamps it.
    /// - [`Body::D1`]: the 1D table. It has one interpolation, so `interp` is ignored.
    ///
    /// The output is finite for every input when every entry of the table that produces it is at
    /// most `1e37` in magnitude (the reader's limit, so for every parsed cube): the 3D table's for
    /// `D3` and `Shaped` (the shaper's output only picks a position), the 1D table's for `D1`.
    /// A built table with larger entries can give `inf` under tetrahedral interpolation; see
    /// [`Lut3d::eval`].
    pub fn eval(&self, rgb: [f32; 3], interp: Interp) -> [f32; 3] {
        match &self.body {
            Body::D1(lut) => lut.eval(rgb),
            Body::D3(lut) => lut.eval(rgb, interp),
            Body::Shaped { shaper, lut } => lut.eval(shaper.eval(rgb), interp),
        }
    }
}

// Compile-time proof that the model types can cross threads.
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Body>();
    assert_send_sync::<Dialect>();
    assert_send_sync::<VideoRange>();
    assert_send_sync::<Cube>();
};
