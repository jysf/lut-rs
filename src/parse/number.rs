//! The crate's own number grammar (DEC-005).
//!
//! `str::parse::<f32>` accepts `nan`, `inf`, `infinity`, a leading `+`, `5.` and `007`,
//! so it cannot define the format. A token is validated here first and only a token
//! that passed is handed to the standard conversion.

use super::diag::{NumberError, ParseError, ParseErrorKind, Rule, Sink, advance, decide};

/// The largest magnitude accepted: the `f32` nearest to 10^37.
pub const MAX_MAGNITUDE: f32 = 1e37;

/// Converts one number token.
///
/// Grammar: `[-|+] ( digits [. digits?] | . digits ) [ (e|E) [-|+] digits ]`, digits
/// being ASCII `0-9`. `line` and `column` locate the first byte of `token`; an error
/// column is the offending byte (`NoDigits`: where a digit was expected; `BadExponent`:
/// the `e`; `TooLarge`: the first byte of the token).
///
/// # Errors
///
/// A `BadNumber` error naming the [`NumberError`](super::diag::NumberError), or
/// `Strict(NumberTrailingDot)` / `BadNumber { BadCharacter }` for `5.` and `+5` in
/// strict mode.
pub fn parse_number(
    token: &[u8],
    strict: bool,
    line: u32,
    column: u32,
    sink: &mut Sink,
) -> Result<f32, ParseError> {
    let fail = |reason: NumberError, offset: usize| ParseError {
        line,
        column: advance(column, offset),
        kind: ParseErrorKind::BadNumber { reason },
    };
    if token.is_empty() {
        return Err(fail(NumberError::Empty, 0));
    }

    // Validate the whole token before converting any of it.
    let mut at = 0_usize;
    let mut plus_at = None;
    match token.first() {
        Some(b'-') => at = 1,
        Some(b'+') => {
            plus_at = Some(0);
            at = 1;
        }
        _ => {}
    }
    let int_digits = digits_from(token, at);
    at = at.saturating_add(int_digits);
    let mut dot_at = None;
    let mut frac_digits = 0;
    if token.get(at) == Some(&b'.') {
        dot_at = Some(at);
        at = at.saturating_add(1);
        frac_digits = digits_from(token, at);
        at = at.saturating_add(frac_digits);
    }
    if int_digits == 0 && frac_digits == 0 {
        let reason = match token.get(at) {
            None | Some(b'e' | b'E') => NumberError::NoDigits,
            Some(_) => NumberError::BadCharacter,
        };
        return Err(fail(reason, at));
    }
    if matches!(token.get(at), Some(b'e' | b'E')) {
        let e_at = at;
        at = at.saturating_add(1);
        if matches!(token.get(at), Some(b'+' | b'-')) {
            at = at.saturating_add(1);
        }
        let exponent_digits = digits_from(token, at);
        if exponent_digits == 0 {
            return Err(fail(NumberError::BadExponent, e_at));
        }
        at = at.saturating_add(exponent_digits);
    }
    if at < token.len() {
        return Err(fail(NumberError::BadCharacter, at));
    }

    if let Some(offset) = plus_at {
        decide(
            Rule::NumberPlus,
            strict,
            line,
            advance(column, offset),
            sink,
        )?;
    }
    if let (Some(offset), 0) = (dot_at, frac_digits) {
        decide(
            Rule::NumberTrailingDot,
            strict,
            line,
            advance(column, offset),
            sink,
        )?;
    }

    // The token is ASCII and matches the grammar, so the standard conversion sees only a
    // finite decimal literal; it still can return infinity (overflow) or a signed zero.
    let value = core::str::from_utf8(token)
        .ok()
        .and_then(|text| text.parse::<f32>().ok())
        .ok_or_else(|| fail(NumberError::BadCharacter, 0))?;
    // Written so that NaN would also be refused.
    if (-MAX_MAGNITUDE..=MAX_MAGNITUDE).contains(&value) {
        Ok(value)
    } else {
        Err(fail(NumberError::TooLarge, 0))
    }
}

/// How many ASCII digits start at `from`.
fn digits_from(token: &[u8], from: usize) -> usize {
    token
        .get(from..)
        .unwrap_or_default()
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .count()
}

#[cfg(test)]
#[allow(
    clippy::arithmetic_side_effects,
    reason = "test code; overflow cannot occur on these literals"
)]
mod tests {
    use super::*;
    use crate::parse::diag::{NumberError, ParseErrorKind, Warning, WarningKind};
    use alloc::vec;
    use alloc::vec::Vec;

    const LINE: u32 = 7;
    const COL: u32 = 5;

    fn num(token: &str, strict: bool) -> (Result<f32, ParseError>, Vec<Warning>) {
        let mut sink = Sink::new();
        let result = parse_number(token.as_bytes(), strict, LINE, COL, &mut sink);
        (result, sink.into_warnings())
    }

    fn bad(reason: NumberError, offset: u32) -> ParseError {
        ParseError {
            line: LINE,
            column: COL + offset,
            kind: ParseErrorKind::BadNumber { reason },
        }
    }

    /// Both modes give this value and no warning.
    fn assert_value(token: &str, expected: f32) {
        for strict in [false, true] {
            let (result, warnings) = num(token, strict);
            assert_eq!(result.map(f32::to_bits), Ok(expected.to_bits()), "{token}");
            assert!(warnings.is_empty(), "{token}: {warnings:?}");
        }
    }

    /// Both modes give this error.
    fn assert_rejected(token: &str, expected: ParseError) {
        for strict in [false, true] {
            assert_eq!(num(token, strict).0, Err(expected.clone()), "{token}");
        }
    }

    #[test]
    fn plain_forms() {
        assert_value("0", 0.0);
        assert_value("1", 1.0);
        assert_value("-1", -1.0);
        assert_value("1.5", 1.5);
        assert_value("-2.25", -2.25);
        assert_value("1e3", 1000.0);
        assert_value("1E+3", 1000.0);
        assert_value("2.5e-1", 0.25);
        assert_value(".5e1", 5.0);
    }

    #[test]
    fn leading_zeros() {
        assert_value("007", 7.0);
        assert_value("-007.5", -7.5);
    }

    #[test]
    fn leading_dot() {
        assert_value(".75", 0.75);
        assert_value("-.75", -0.75);
    }

    #[test]
    fn negative_zero_keeps_sign() {
        let (result, _) = num("-0", false);
        assert_eq!(result.expect("accepted").to_bits(), 0x8000_0000);
        let (result, _) = num("0", false);
        assert_eq!(result.expect("accepted").to_bits(), 0);
        assert_value("-0.0", -0.0);
    }

    #[test]
    fn plus_sign_lenient_accepts_strict_errors() {
        let (result, warnings) = num("+5", false);
        assert_eq!(result, Ok(5.0));
        assert!(warnings.is_empty());
        assert_eq!(num("+5", true).0, Err(bad(NumberError::BadCharacter, 0)));
        assert_eq!(num("+.5e1", false).0, Ok(5.0));
        assert_eq!(num("+.5e1", true).0, Err(bad(NumberError::BadCharacter, 0)));
    }

    #[test]
    fn trailing_dot_lenient_warns_strict_errors() {
        let warn = |offset| Warning {
            line: LINE,
            column: COL + offset,
            kind: WarningKind::NumberTrailingDot,
        };
        let (result, warnings) = num("5.", false);
        assert_eq!(result, Ok(5.0));
        assert_eq!(warnings, vec![warn(1)]);
        let (result, warnings) = num("-5.", false);
        assert_eq!(result, Ok(-5.0));
        assert_eq!(warnings, vec![warn(2)]);
        let (result, warnings) = num("5.e3", false);
        assert_eq!(result, Ok(5000.0));
        assert_eq!(warnings, vec![warn(1)]);
        assert_eq!(
            num("5.", true).0,
            Err(ParseError {
                line: LINE,
                column: COL + 1,
                kind: ParseErrorKind::Strict(WarningKind::NumberTrailingDot),
            })
        );
    }

    #[test]
    fn empty_token() {
        assert_rejected("", bad(NumberError::Empty, 0));
    }

    #[test]
    fn sign_or_dot_without_digits() {
        assert_rejected("-", bad(NumberError::NoDigits, 1));
        assert_rejected(".", bad(NumberError::NoDigits, 1));
        assert_rejected("-.", bad(NumberError::NoDigits, 2));
        assert_rejected("-e5", bad(NumberError::NoDigits, 1));
        assert_rejected("e5", bad(NumberError::NoDigits, 0));
        assert_eq!(num("+", false).0, Err(bad(NumberError::NoDigits, 1)));
    }

    #[test]
    fn exponent_without_digits() {
        assert_rejected("1e", bad(NumberError::BadExponent, 1));
        assert_rejected("1E+", bad(NumberError::BadExponent, 1));
        assert_rejected("1e-", bad(NumberError::BadExponent, 1));
        assert_rejected("1ex", bad(NumberError::BadExponent, 1));
        assert_rejected(".5e", bad(NumberError::BadExponent, 2));
    }

    #[test]
    fn other_characters() {
        assert_rejected("0x10", bad(NumberError::BadCharacter, 1));
        assert_rejected("1,5", bad(NumberError::BadCharacter, 1));
        assert_rejected("1.2.3", bad(NumberError::BadCharacter, 3));
        assert_rejected("--5", bad(NumberError::BadCharacter, 1));
        assert_rejected("1e5x", bad(NumberError::BadCharacter, 3));
        assert_rejected("1e5.5", bad(NumberError::BadCharacter, 3));
        assert_rejected("1e5e5", bad(NumberError::BadCharacter, 3));
        assert_rejected("1f", bad(NumberError::BadCharacter, 1));
        assert_rejected("5 ", bad(NumberError::BadCharacter, 1));
        assert_eq!(num("+-5", false).0, Err(bad(NumberError::BadCharacter, 1)));
    }

    #[test]
    fn magnitude_bound() {
        assert_value("1e37", 1e37);
        assert_value("-1e37", -1e37);
        assert_value("1.00000001e37", 1e37);
        for token in [
            "1.1e37",
            "-1.1e37",
            "1e39",
            "1e99999999999",
            "-1e99999999999",
        ] {
            assert_rejected(token, bad(NumberError::TooLarge, 0));
        }
        let mut long = alloc::string::String::from("1");
        long.push_str(&"0".repeat(50));
        assert_rejected(&long, bad(NumberError::TooLarge, 0));
    }

    #[test]
    fn underflow_is_not_an_error() {
        assert_value("1e-50", 0.0);
        assert_value("-1e-50", -0.0);
        assert_value("1e-99999999999", 0.0);
        let (result, _) = num("1e-40", false);
        let value = result.expect("accepted");
        assert!(value.is_subnormal(), "{value:e}");
        assert_eq!(value.to_bits(), 0x0001_16c2);
    }

    #[test]
    fn grammar_rejects_before_conversion() {
        let cases = [
            ("nan", 0),
            ("NaN", 0),
            ("inf", 0),
            ("infinity", 0),
            ("-inf", 1),
            ("0x1p3", 1),
            ("1_0", 1),
            ("\u{661}", 0),
        ];
        for (token, offset) in cases {
            assert_rejected(token, bad(NumberError::BadCharacter, offset));
        }
    }

    #[test]
    fn std_parser_accepts_what_we_reject() {
        // If a toolchain stops accepting these, the reason for the grammar changes and
        // this test says so.
        assert!("nan".parse::<f32>().is_ok());
        assert!("inf".parse::<f32>().is_ok());
        assert!("infinity".parse::<f32>().is_ok());
    }
}
