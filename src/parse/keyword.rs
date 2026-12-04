//! The keyword set and case handling.

use super::diag::{ParseError, Rule, Sink, decide};

/// The closed set of keywords the reader knows. Anything else is for the file-level
/// parser to judge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    /// `TITLE`
    Title,
    /// `DOMAIN_MIN`
    DomainMin,
    /// `DOMAIN_MAX`
    DomainMax,
    /// `LUT_1D_SIZE`
    Lut1dSize,
    /// `LUT_3D_SIZE`
    Lut3dSize,
    /// `LUT_1D_INPUT_RANGE`
    Lut1dInputRange,
    /// `LUT_3D_INPUT_RANGE`
    Lut3dInputRange,
    /// `LUT_IN_VIDEO_RANGE`
    LutInVideoRange,
    /// `LUT_OUT_VIDEO_RANGE`
    LutOutVideoRange,
}

/// How a keyword token was spelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// No lower-case letter in the token.
    Upper,
    /// At least one lower-case letter.
    Other,
}

/// Matches a token against the keyword set, ignoring ASCII case, and reports how it was
/// spelled. An unrecognised token gives `None` and its case is reported the same way.
pub fn classify_keyword(token: &[u8]) -> (Option<Keyword>, Case) {
    let case = if token.iter().any(u8::is_ascii_lowercase) {
        Case::Other
    } else {
        Case::Upper
    };
    let keyword = KEYWORDS
        .iter()
        .find(|(name, _)| name.as_bytes().eq_ignore_ascii_case(token))
        .map(|(_, keyword)| *keyword);
    (keyword, case)
}

const KEYWORDS: [(&str, Keyword); 9] = [
    ("TITLE", Keyword::Title),
    ("DOMAIN_MIN", Keyword::DomainMin),
    ("DOMAIN_MAX", Keyword::DomainMax),
    ("LUT_1D_SIZE", Keyword::Lut1dSize),
    ("LUT_3D_SIZE", Keyword::Lut3dSize),
    ("LUT_1D_INPUT_RANGE", Keyword::Lut1dInputRange),
    ("LUT_3D_INPUT_RANGE", Keyword::Lut3dInputRange),
    ("LUT_IN_VIDEO_RANGE", Keyword::LutInVideoRange),
    ("LUT_OUT_VIDEO_RANGE", Keyword::LutOutVideoRange),
];

/// [`classify_keyword`] plus the `KeywordCase` rule: a recognised keyword that is not in
/// upper case warns in lenient mode and is an error in strict mode. An unrecognised
/// token is returned as `None` without applying any rule.
///
/// # Errors
///
/// `Strict(KeywordCase)` in strict mode.
pub fn check_keyword(
    token: &[u8],
    strict: bool,
    line: u32,
    column: u32,
    sink: &mut Sink,
) -> Result<Option<Keyword>, ParseError> {
    let (keyword, case) = classify_keyword(token);
    if keyword.is_some() && case == Case::Other {
        decide(Rule::KeywordCase, strict, line, column, sink)?;
    }
    Ok(keyword)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::diag::{ParseErrorKind, Warning, WarningKind};
    use alloc::vec;

    const ALL: [(&str, Keyword); 9] = [
        ("TITLE", Keyword::Title),
        ("DOMAIN_MIN", Keyword::DomainMin),
        ("DOMAIN_MAX", Keyword::DomainMax),
        ("LUT_1D_SIZE", Keyword::Lut1dSize),
        ("LUT_3D_SIZE", Keyword::Lut3dSize),
        ("LUT_1D_INPUT_RANGE", Keyword::Lut1dInputRange),
        ("LUT_3D_INPUT_RANGE", Keyword::Lut3dInputRange),
        ("LUT_IN_VIDEO_RANGE", Keyword::LutInVideoRange),
        ("LUT_OUT_VIDEO_RANGE", Keyword::LutOutVideoRange),
    ];

    #[test]
    fn upper_case_keywords() {
        for (text, keyword) in ALL {
            assert_eq!(
                classify_keyword(text.as_bytes()),
                (Some(keyword), Case::Upper),
                "{text}"
            );
        }
    }

    #[test]
    fn other_case_keywords() {
        assert_eq!(
            classify_keyword(b"lut_3d_size"),
            (Some(Keyword::Lut3dSize), Case::Other)
        );
        assert_eq!(
            classify_keyword(b"Lut_3D_Size"),
            (Some(Keyword::Lut3dSize), Case::Other)
        );
        assert_eq!(
            classify_keyword(b"title"),
            (Some(Keyword::Title), Case::Other)
        );
    }

    #[test]
    fn near_misses_are_not_keywords() {
        for token in [
            &b"LUT_3D_SIZES"[..],
            b"LUT_3D",
            b"",
            b"TITLE ",
            b"LUT_3D_SIZ",
        ] {
            assert_eq!(classify_keyword(token).0, None, "{token:?}");
        }
        assert_eq!(classify_keyword(b"FOO_BAR"), (None, Case::Upper));
        assert_eq!(classify_keyword(b"foo_bar"), (None, Case::Other));
    }

    #[test]
    fn keyword_case_rule() {
        let mut sink = Sink::new();
        assert_eq!(
            check_keyword(b"LUT_3D_SIZE", false, 3, 1, &mut sink),
            Ok(Some(Keyword::Lut3dSize))
        );
        assert_eq!(
            check_keyword(b"LUT_3D_SIZE", true, 3, 1, &mut sink),
            Ok(Some(Keyword::Lut3dSize))
        );
        assert!(sink.warnings().is_empty());

        assert_eq!(
            check_keyword(b"Lut_3d_Size", false, 3, 1, &mut sink),
            Ok(Some(Keyword::Lut3dSize))
        );
        assert_eq!(
            sink.warnings(),
            [Warning {
                line: 3,
                column: 1,
                kind: WarningKind::KeywordCase
            }]
        );
        assert_eq!(
            check_keyword(b"Lut_3d_Size", true, 3, 1, &mut Sink::new()),
            Err(ParseError {
                line: 3,
                column: 1,
                kind: ParseErrorKind::Strict(WarningKind::KeywordCase)
            })
        );
    }

    #[test]
    fn unknown_tokens_apply_no_rule() {
        for strict in [false, true] {
            let mut sink = Sink::new();
            assert_eq!(check_keyword(b"foo_bar", strict, 2, 1, &mut sink), Ok(None));
            assert_eq!(sink.warnings(), vec![]);
        }
    }
}
