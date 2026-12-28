//! `Cube::canonical_bytes`: the versioned byte form of a look (SPEC-037, DEC-016).

use crate::model::{Body, Cube, Domain};
use alloc::{string::ToString, vec::Vec};

/// The bytes of the magic: `LRCB`.
const MAGIC: [u8; 4] = *b"LRCB";

/// The longest token text a length byte can carry. DEC-015's longest token is 24 bytes, so the
/// cap only keeps the code total; it never changes a real cube's bytes.
const MAX_TOKEN: usize = 255;

impl Cube {
    /// The format version [`canonical_bytes`](Cube::canonical_bytes) writes in byte 4.
    pub const CANONICAL_VERSION: u8 = 1;

    /// The versioned byte form of this cube's content, for hashing and cache keys (DEC-016).
    ///
    /// Equal content gives equal bytes and different content different bytes, on every target:
    /// the bytes are copied bit patterns and token text, with no float arithmetic. The crate has
    /// no hash; the caller hashes the bytes with whatever it likes, and can read byte 4 to tell
    /// which format version made a stored hash.
    ///
    /// **Content.** The look, not the file. In: the body (its kind, each table's size, domain and
    /// entries), the encoding ([`Cube::encoding`], by its DEC-015 token texts) and the two
    /// video-range flags. Out: the title, the comments, the unknown keywords and the dialect, so a
    /// renamed, re-commented or re-dialected file keeps its bytes, and so does a table written with
    /// [`Precision::RoundTrip`](crate::Precision) and read back.
    ///
    /// **Zero.** Every entry and domain bound is kept bit for bit, so `-0.0` differs from `0.0`
    /// (`PartialEq` calls them equal). That is deliberate: a table whose zero entries are `-0.0`
    /// gives `apply_f32` outputs that differ in their sign bit. NaN and infinity cannot occur,
    /// because every entry and domain bound is finite by construction.
    ///
    /// **Layout.** All integers and floats are little-endian: the magic `LRCB`, the version, the
    /// body kind (`1` 1D, `2` 3D, `3` shaped), the input and output token texts (a length byte,
    /// then ASCII), the flags byte (bit 0 input, bit 1 output), then each table (the shaper
    /// first) as its size `u32`, six domain `f32` bit patterns (lower bound, then upper) and its
    /// entries in stored order, each as three `f32` bit patterns. The length is `9 + len(input) +
    /// len(output)` plus, for each table, `28 + 12 * entries`.
    ///
    /// **Allocation.** One `Vec` of exactly the output's length: about the size of the table, up
    /// to 201 MB for a 256-point 3D table (a 33-point one gives 431,295 bytes).
    ///
    /// **Change policy.** The bytes for a given content never change while
    /// [`CANONICAL_VERSION`](Cube::CANONICAL_VERSION) is 1. A change to the layout, the content
    /// split or a rule needs a new version, a decision that supersedes DEC-016 and a release note
    /// saying hashes change, in a minor release before 1.0 and a major one after. A new DEC-015
    /// token only gives bytes no earlier cube could produce.
    ///
    /// ```
    /// use lut_rs::{Body, Cube, Lut3d};
    ///
    /// let mut cube = Cube::new(Body::D3(Lut3d::identity(2)?));
    /// let bytes = cube.canonical_bytes();
    /// assert_eq!(&bytes[..5], b"LRCB\x01");
    ///
    /// cube.title = Some("renamed".to_owned());
    /// assert_eq!(cube.canonical_bytes(), bytes);
    /// # Ok::<(), lut_rs::SizeError>(())
    /// ```
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let input = self.encoding.input.to_string();
        let output = self.encoding.output.to_string();
        let mut out = Vec::with_capacity(self.canonical_len(input.len(), output.len()));
        out.extend_from_slice(&MAGIC);
        out.push(Self::CANONICAL_VERSION);
        out.push(match self.body {
            Body::D1(_) => 1,
            Body::D3(_) => 2,
            Body::Shaped { .. } => 3,
        });
        push_token(&mut out, &input);
        push_token(&mut out, &output);
        out.push(u8::from(self.video_range.input) | (u8::from(self.video_range.output) << 1));
        match &self.body {
            Body::D1(lut) => push_table(&mut out, lut.size(), lut.domain(), lut.table()),
            Body::D3(lut) => {
                push_table(&mut out, u32::from(lut.size()), lut.domain(), lut.table());
            }
            Body::Shaped { shaper, lut } => {
                push_table(&mut out, shaper.size(), shaper.domain(), shaper.table());
                push_table(&mut out, u32::from(lut.size()), lut.domain(), lut.table());
            }
        }
        out
    }

    /// The byte count DEC-016 gives for this cube. Only a capacity hint, so it saturates: an
    /// overflow could make the reservation wrong, never the output.
    fn canonical_len(&self, input: usize, output: usize) -> usize {
        let table = |entries: usize| entries.saturating_mul(12).saturating_add(28);
        let tables = match &self.body {
            Body::D1(lut) => table(lut.table().len()),
            Body::D3(lut) => table(lut.table().len()),
            Body::Shaped { shaper, lut } => {
                table(shaper.table().len()).saturating_add(table(lut.table().len()))
            }
        };
        tables
            .saturating_add(9)
            .saturating_add(input)
            .saturating_add(output)
    }
}

/// A token text as its length byte, then its bytes. A text over 255 bytes cannot occur (the
/// longest v1 token is 24); it is cut there rather than panicking.
fn push_token(out: &mut Vec<u8>, text: &str) {
    let bytes = text.as_bytes();
    let bytes = bytes.get(..MAX_TOKEN).unwrap_or(bytes);
    out.push(u8::try_from(bytes.len()).unwrap_or(u8::MAX));
    out.extend_from_slice(bytes);
}

/// One table: its size, its domain's six bit patterns and its entries' bit patterns.
fn push_table(out: &mut Vec<u8>, size: u32, domain: Domain, entries: &[[f32; 3]]) {
    out.extend_from_slice(&size.to_le_bytes());
    for v in domain.lo().into_iter().chain(domain.hi()) {
        out.extend_from_slice(&v.to_bits().to_le_bytes());
    }
    for entry in entries {
        for v in entry {
            out.extend_from_slice(&v.to_bits().to_le_bytes());
        }
    }
}
