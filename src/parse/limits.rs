//! Size checks that run before anything is allocated.

use super::diag::{NumberError, ParseError, ParseErrorKind, advance};
use super::options::ParseOptions;

/// The specification's 3D size range.
pub const SIZE_3D_RANGE: (u32, u32) = (2, 256);
/// The specification's 1D size range.
pub const SIZE_1D_RANGE: (u32, u32) = (2, 65_536);
/// Bytes per table row: three `f32` values.
pub const ROW_BYTES: u64 = 12;

/// Checks a `LUT_3D_SIZE` token and returns the size and the row count `size^3`.
///
/// The token is plain unsigned decimal digits (`3.0` and `+3` are `BadNumber`). Order of
/// checks: the token form, the specification range, `opts.max_3d_size`, then the row count
/// and its byte cost with checked arithmetic. `line` and `column` locate the token.
///
/// # Errors
///
/// `BadNumber`, `SizeOutOfRange` or `TooLarge`.
pub fn declared_3d_rows(
    size: &[u8],
    opts: &ParseOptions,
    line: u32,
    column: u32,
) -> Result<(u32, usize), ParseError> {
    let limit = u32::from(opts.max_3d_size);
    let size = checked_size(size, SIZE_3D_RANGE, limit, line, column)?;
    let too_large = || ParseError {
        line,
        column,
        kind: ParseErrorKind::TooLarge { size, limit },
    };
    // Computed in u64 and converted at the end, so a 32-bit `usize` never wraps.
    let n = u64::from(size);
    let rows = n
        .checked_mul(n)
        .and_then(|square| square.checked_mul(n))
        .ok_or_else(too_large)?;
    rows.checked_mul(ROW_BYTES).ok_or_else(too_large)?;
    let rows = usize::try_from(rows).map_err(|_| too_large())?;
    Ok((size, rows))
}

/// Checks a `LUT_1D_SIZE` token and returns the size and the row count (the size itself),
/// with the range 2 to 65 536 and `opts.max_1d_size`. Same rules as [`declared_3d_rows`].
///
/// # Errors
///
/// `BadNumber`, `SizeOutOfRange` or `TooLarge`.
pub fn declared_1d_rows(
    size: &[u8],
    opts: &ParseOptions,
    line: u32,
    column: u32,
) -> Result<(u32, usize), ParseError> {
    let limit = opts.max_1d_size;
    let size = checked_size(size, SIZE_1D_RANGE, limit, line, column)?;
    let too_large = || ParseError {
        line,
        column,
        kind: ParseErrorKind::TooLarge { size, limit },
    };
    let rows = u64::from(size);
    rows.checked_mul(ROW_BYTES).ok_or_else(too_large)?;
    let rows = usize::try_from(rows).map_err(|_| too_large())?;
    Ok((size, rows))
}

/// Parses a size token (plain decimal digits) and checks it against the specification
/// range, then the caller's limit. Nothing is allocated. The value decides: leading zeros
/// do not count against it, and a token of any length is folded with saturation.
fn checked_size(
    token: &[u8],
    (min, max): (u32, u32),
    limit: u32,
    line: u32,
    column: u32,
) -> Result<u32, ParseError> {
    let bad = |reason: NumberError, offset: usize| ParseError {
        line,
        column: advance(column, offset),
        kind: ParseErrorKind::BadNumber { reason },
    };
    if token.is_empty() {
        return Err(bad(NumberError::Empty, 0));
    }
    if let Some(offset) = token.iter().position(|b| !b.is_ascii_digit()) {
        return Err(bad(NumberError::BadCharacter, offset));
    }
    // Saturating, so a hostile token of any length cannot overflow the conversion.
    let value = token.iter().fold(0_u64, |acc, digit| {
        acc.saturating_mul(10)
            .saturating_add(u64::from(digit.saturating_sub(b'0')))
    });
    let size = u32::try_from(value)
        .ok()
        .filter(|size| (min..=max).contains(size));
    let Some(size) = size else {
        return Err(ParseError {
            line,
            column,
            kind: ParseErrorKind::SizeOutOfRange {
                size: value,
                min,
                max,
            },
        });
    };
    if size > limit {
        return Err(ParseError {
            line,
            column,
            kind: ParseErrorKind::TooLarge { size, limit },
        });
    }
    Ok(size)
}

#[cfg(test)]
#[allow(
    clippy::arithmetic_side_effects,
    reason = "test code; overflow cannot occur on these literals"
)]
mod tests {
    use super::*;
    use crate::parse::diag::{NumberError, ParseErrorKind};
    use alloc::format;

    const LINE: u32 = 2;
    const COL: u32 = 13;

    fn opts_3d(max: u16) -> ParseOptions {
        ParseOptions {
            max_3d_size: max,
            ..ParseOptions::default()
        }
    }

    fn opts_1d(max: u32) -> ParseOptions {
        ParseOptions {
            max_1d_size: max,
            ..ParseOptions::default()
        }
    }

    /// The row count only; `sizes_are_returned_with_the_rows` covers the size.
    fn rows_3d(token: &str, opts: &ParseOptions) -> Result<usize, ParseError> {
        declared_3d_rows(token.as_bytes(), opts, LINE, COL).map(|(_, rows)| rows)
    }

    fn rows_1d(token: &str, opts: &ParseOptions) -> Result<usize, ParseError> {
        declared_1d_rows(token.as_bytes(), opts, LINE, COL).map(|(_, rows)| rows)
    }

    fn err(offset: u32, kind: ParseErrorKind) -> ParseError {
        ParseError {
            line: LINE,
            column: COL + offset,
            kind,
        }
    }

    fn out_of_range(size: u64, min: u32, max: u32) -> ParseError {
        err(0, ParseErrorKind::SizeOutOfRange { size, min, max })
    }

    #[test]
    fn boundary_sizes_3d() {
        let raised = opts_3d(256);
        assert_eq!(rows_3d("2", &raised), Ok(8));
        assert_eq!(rows_3d("17", &raised), Ok(4913));
        assert_eq!(rows_3d("65", &raised), Ok(274_625));
        assert_eq!(rows_3d("256", &raised), Ok(16_777_216));
        assert_eq!(rows_3d("65", &ParseOptions::default()), Ok(274_625));
    }

    #[test]
    fn boundary_sizes_1d() {
        assert_eq!(rows_1d("2", &ParseOptions::default()), Ok(2));
        assert_eq!(rows_1d("65536", &ParseOptions::default()), Ok(65_536));
        assert_eq!(rows_1d("17", &opts_1d(17)), Ok(17));
    }

    #[test]
    fn refusals_3d() {
        let raised = opts_3d(256);
        assert_eq!(rows_3d("1", &raised), Err(out_of_range(1, 2, 256)));
        assert_eq!(rows_3d("0", &raised), Err(out_of_range(0, 2, 256)));
        assert_eq!(rows_3d("257", &raised), Err(out_of_range(257, 2, 256)));
        assert_eq!(
            rows_3d("4294967295", &raised),
            Err(out_of_range(4_294_967_295, 2, 256))
        );
        assert_eq!(
            rows_3d("4000000000", &raised),
            Err(out_of_range(4_000_000_000, 2, 256))
        );
        let forty = "9".repeat(40);
        assert_eq!(
            rows_3d(&forty, &raised),
            Err(out_of_range(u64::MAX, 2, 256))
        );
        // The value decides, not the length of the token: all zeros is size 0, and
        // zero-padded digits are the number they spell.
        assert_eq!(
            rows_3d(&"0".repeat(40), &raised),
            Err(out_of_range(0, 2, 256))
        );
        assert_eq!(rows_3d("00000000017", &raised), Ok(4913));
        assert_eq!(rows_3d("0000000017", &raised), Ok(4913));
        assert_eq!(rows_3d(&format!("{}17", "0".repeat(40)), &raised), Ok(4913));
        assert_eq!(
            rows_1d(&format!("{}2", "0".repeat(40)), &ParseOptions::default()),
            Ok(2)
        );
    }

    #[test]
    fn sizes_are_returned_with_the_rows() {
        let raised = opts_3d(256);
        assert_eq!(declared_3d_rows(b"17", &raised, LINE, COL), Ok((17, 4913)));
        assert_eq!(
            declared_3d_rows(b"00000000002", &raised, LINE, COL),
            Ok((2, 8))
        );
        assert_eq!(
            declared_1d_rows(b"4096", &ParseOptions::default(), LINE, COL),
            Ok((4096, 4096))
        );
    }

    #[test]
    fn refusals_1d() {
        let raised = opts_1d(65_536);
        assert_eq!(rows_1d("1", &raised), Err(out_of_range(1, 2, 65_536)));
        assert_eq!(
            rows_1d("65537", &raised),
            Err(out_of_range(65_537, 2, 65_536))
        );
        assert_eq!(
            rows_1d(&"7".repeat(40), &raised),
            Err(out_of_range(u64::MAX, 2, 65_536))
        );
    }

    #[test]
    fn caller_limit_comes_after_the_range() {
        let default = ParseOptions::default();
        assert_eq!(
            rows_3d("66", &default),
            Err(err(
                0,
                ParseErrorKind::TooLarge {
                    size: 66,
                    limit: 65
                }
            ))
        );
        assert_eq!(
            rows_3d("256", &default),
            Err(err(
                0,
                ParseErrorKind::TooLarge {
                    size: 256,
                    limit: 65
                }
            ))
        );
        // Out of the specification range wins over the caller's limit.
        assert_eq!(rows_3d("257", &default), Err(out_of_range(257, 2, 256)));
        assert_eq!(rows_3d("1", &opts_3d(0)), Err(out_of_range(1, 2, 256)));
        assert_eq!(
            rows_1d("100", &opts_1d(99)),
            Err(err(
                0,
                ParseErrorKind::TooLarge {
                    size: 100,
                    limit: 99
                }
            ))
        );
        assert_eq!(
            rows_1d("65537", &opts_1d(10)),
            Err(out_of_range(65_537, 2, 65_536))
        );
    }

    #[test]
    fn size_token_forms() {
        let raised = opts_3d(256);
        assert_eq!(rows_3d("17", &raised), Ok(4913));
        assert_eq!(rows_3d("017", &raised), Ok(4913));
        let bad = |offset, reason| err(offset, ParseErrorKind::BadNumber { reason });
        assert_eq!(
            rows_3d("3.0", &raised),
            Err(bad(1, NumberError::BadCharacter))
        );
        assert_eq!(
            rows_3d("+3", &raised),
            Err(bad(0, NumberError::BadCharacter))
        );
        assert_eq!(
            rows_3d("-3", &raised),
            Err(bad(0, NumberError::BadCharacter))
        );
        assert_eq!(
            rows_3d("0x11", &raised),
            Err(bad(1, NumberError::BadCharacter))
        );
        assert_eq!(
            rows_3d("1e1", &raised),
            Err(bad(1, NumberError::BadCharacter))
        );
        assert_eq!(rows_3d("", &raised), Err(bad(0, NumberError::Empty)));
        assert_eq!(
            rows_1d("2.0", &raised),
            Err(bad(1, NumberError::BadCharacter))
        );
        assert_eq!(rows_1d("", &raised), Err(bad(0, NumberError::Empty)));
        // A token that is too long and also has a bad character is refused by form first.
        let mut mixed = "9".repeat(39);
        mixed.push('x');
        assert_eq!(
            rows_3d(&mixed, &raised),
            Err(bad(39, NumberError::BadCharacter))
        );
    }

    #[test]
    fn checked_arithmetic() {
        // 256^3 rows and 12 bytes each fit in a u32 and so in a 32-bit usize; the maths is
        // done in u64 and converted with try_from, so a 32-bit target never wraps.
        let rows = rows_3d("256", &opts_3d(256)).expect("accepted");
        assert_eq!(rows, 16_777_216);
        assert_eq!(u64::try_from(rows).expect("fits") * ROW_BYTES, 201_326_592);
        assert!(u32::try_from(201_326_592_u64).is_ok());
    }
}
