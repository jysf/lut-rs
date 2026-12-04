//! Options that change how strictly and how generously the reader behaves.

/// Options for reading a `.cube` file.
///
/// The struct is deliberately not `#[non_exhaustive]`, so a struct literal and
/// `ParseOptions { strict: true, ..ParseOptions::default() }` both work. Adding a field
/// later is therefore a major-version change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOptions {
    /// Turn the reader's lenient warnings into errors where the rule table says so.
    pub strict: bool,
    /// The largest 3D size accepted. Raisable to the specification maximum of 256.
    pub max_3d_size: u16,
    /// The largest 1D size accepted. The specification maximum is 65 536.
    pub max_1d_size: u32,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            strict: false,
            max_3d_size: 65,
            max_1d_size: 65_536,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ParseOptions;

    #[test]
    fn defaults() {
        let opts = ParseOptions::default();
        assert!(!opts.strict);
        assert_eq!(opts.max_3d_size, 65);
        assert_eq!(opts.max_1d_size, 65_536);
    }
}
