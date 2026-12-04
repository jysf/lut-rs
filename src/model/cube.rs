//! The parsed `.cube` file: a validated table body plus the text around it.

use super::{Lut1d, Lut3d};
use alloc::{string::String, vec::Vec};

/// The table a `.cube` file holds. A match over it is checked by the compiler, so the enum
/// is deliberately not `#[non_exhaustive]` (DEC-004).
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// A `LUT_1D_SIZE` file.
    D1(Lut1d),
    /// A `LUT_3D_SIZE` file.
    D3(Lut3d),
}

/// A `.cube` file: the table and the text that came with it.
///
/// The fields are public because no invariant crosses them: the table's own invariants
/// live in its type. The struct is `#[non_exhaustive]`, so later versions can add fields
/// (the dialect, the video-range flags, the encoding) without a breaking change; build
/// one with [`Cube::new`].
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
}

impl Cube {
    /// A cube with `body`, no title, no comments and no extra keywords.
    pub fn new(body: Body) -> Cube {
        Cube {
            title: None,
            comments: Vec::new(),
            body,
            extra: Vec::new(),
        }
    }
}

// Compile-time proof that the model types can cross threads.
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Body>();
    assert_send_sync::<Cube>();
};
