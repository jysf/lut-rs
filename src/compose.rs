//! `compose` (SPEC-032): two cubes in sequence baked into one 3D table.

use crate::error::TableError;
use crate::eval::Interp;
use crate::model::{Body, Cube, Lut3d};

/// Two cubes applied in turn, baked into one 3D table.
///
/// The rule (DEC-006, SPEC-032):
/// 1. A `size` outside 2 to 256 returns [`TableError::Size`] before anything is allocated or
///    evaluated.
/// 2. The result's domain is `first`'s input domain: the table's domain for a `D1` or `D3`
///    body, the shaper's domain for a `Shaped` one. `then`'s domain plays no part (its
///    evaluation clamps).
/// 3. The result is `Lut3d::bake(size, domain, |c| then.eval(first.eval(c, interp), interp))`,
///    with [`Cube::eval`] for both, so a `Shaped` body applies its shaper then its table and a
///    `D1` body ignores `interp`. There is no copy branch. The first non-finite result in table
///    order returns [`TableError::NonFinite`].
/// 4. Neither cube's title, comments, dialect, video-range flags or encoding is read or checked.
///
/// Loss: each entry equals sequential application at its own node, bit for bit, and between
/// nodes the result differs from applying the two cubes in turn by an amount that depends on
/// the looks. It is small for smooth pairs (under 4e-7 for affine ones) and large where the
/// first cube's output leaves the range the second clamps (0.07 to 0.32 on the corpus's ACEScg
/// pairs). A shaped `first` whose shaper domain is much wider than the inputs used keeps little
/// of its look: nodes are spread over the whole shaper domain. See `docs/api-contract.md` for
/// the measured figures.
///
/// ```
/// use lut_rs::{Body, Cube, Interp, Lut3d, compose};
///
/// let look = Cube::new(Body::D3(Lut3d::identity(2)?));
/// let baked = compose(&look, &look, 5, Interp::Tetrahedral)?;
/// assert_eq!(baked.size(), 5);
/// # Ok::<(), lut_rs::TableError>(())
/// ```
pub fn compose(
    first: &Cube,
    then: &Cube,
    size: u16,
    interp: Interp,
) -> Result<Lut3d, TableError> {
    // The size is checked inside `bake` before anything is allocated or evaluated.
    let domain = match &first.body {
        Body::D1(lut) => lut.domain(),
        Body::D3(lut) => lut.domain(),
        Body::Shaped { shaper, .. } => shaper.domain(),
    };
    Lut3d::bake(size, domain, |c| then.eval(first.eval(c, interp), interp))
}
