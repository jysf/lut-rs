//! The embedded corpus of SPEC-037, shared by `tests/canonical.rs` and `tests/compare.rs`.
//!
//! The corpus files are embedded with `include_bytes!`, so the tests run under wasmtime, which
//! reads no files.
#![allow(
    dead_code,
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code over fixed-size inputs; each user takes only what it needs"
)]

use lut_rs::{Body, Cube, ParseOptions, parse};
use std::collections::BTreeMap;

/// Every `.cube` file under `tests/corpus/tier1` to `tier3`, sorted by tier then name. A file
/// the reader refuses (a MANIFEST `error` row) stays in the list and is skipped by `corpus()`.
pub const FILES: &[(&str, &[u8])] = &[
    (
        "tier1/blank_lines.cube",
        include_bytes!("../corpus/tier1/blank_lines.cube"),
    ),
    ("tier1/bom.cube", include_bytes!("../corpus/tier1/bom.cube")),
    (
        "tier1/comment_indented.cube",
        include_bytes!("../corpus/tier1/comment_indented.cube"),
    ),
    (
        "tier1/comment_indented_tab.cube",
        include_bytes!("../corpus/tier1/comment_indented_tab.cube"),
    ),
    (
        "tier1/comment_invalid_utf8.cube",
        include_bytes!("../corpus/tier1/comment_invalid_utf8.cube"),
    ),
    (
        "tier1/comment_mentions_lut_rs.cube",
        include_bytes!("../corpus/tier1/comment_mentions_lut_rs.cube"),
    ),
    (
        "tier1/comment_non_ascii.cube",
        include_bytes!("../corpus/tier1/comment_non_ascii.cube"),
    ),
    (
        "tier1/comment_trailing.cube",
        include_bytes!("../corpus/tier1/comment_trailing.cube"),
    ),
    (
        "tier1/comments.cube",
        include_bytes!("../corpus/tier1/comments.cube"),
    ),
    (
        "tier1/crlf.cube",
        include_bytes!("../corpus/tier1/crlf.cube"),
    ),
    (
        "tier1/domain_and_range.cube",
        include_bytes!("../corpus/tier1/domain_and_range.cube"),
    ),
    (
        "tier1/domain_and_shaper.cube",
        include_bytes!("../corpus/tier1/domain_and_shaper.cube"),
    ),
    (
        "tier1/domain_min_eq_max.cube",
        include_bytes!("../corpus/tier1/domain_min_eq_max.cube"),
    ),
    (
        "tier1/domain_min_ge_max.cube",
        include_bytes!("../corpus/tier1/domain_min_ge_max.cube"),
    ),
    (
        "tier1/domain_only.cube",
        include_bytes!("../corpus/tier1/domain_only.cube"),
    ),
    (
        "tier1/encoding_after_data.cube",
        include_bytes!("../corpus/tier1/encoding_after_data.cube"),
    ),
    (
        "tier1/encoding_duplicate.cube",
        include_bytes!("../corpus/tier1/encoding_duplicate.cube"),
    ),
    (
        "tier1/encoding_malformed.cube",
        include_bytes!("../corpus/tier1/encoding_malformed.cube"),
    ),
    (
        "tier1/encoding_unknown_side.cube",
        include_bytes!("../corpus/tier1/encoding_unknown_side.cube"),
    ),
    (
        "tier1/encoding_valid.cube",
        include_bytes!("../corpus/tier1/encoding_valid.cube"),
    ),
    (
        "tier1/encoding_version.cube",
        include_bytes!("../corpus/tier1/encoding_version.cube"),
    ),
    (
        "tier1/gamma2_17.cube",
        include_bytes!("../corpus/tier1/gamma2_17.cube"),
    ),
    (
        "tier1/identity_17.cube",
        include_bytes!("../corpus/tier1/identity_17.cube"),
    ),
    (
        "tier1/identity_1d_17.cube",
        include_bytes!("../corpus/tier1/identity_1d_17.cube"),
    ),
    (
        "tier1/identity_1d_2.cube",
        include_bytes!("../corpus/tier1/identity_1d_2.cube"),
    ),
    (
        "tier1/identity_2.cube",
        include_bytes!("../corpus/tier1/identity_2.cube"),
    ),
    (
        "tier1/identity_33.cube",
        include_bytes!("../corpus/tier1/identity_33.cube"),
    ),
    (
        "tier1/input_range_1d.cube",
        include_bytes!("../corpus/tier1/input_range_1d.cube"),
    ),
    (
        "tier1/input_range_inverted.cube",
        include_bytes!("../corpus/tier1/input_range_inverted.cube"),
    ),
    (
        "tier1/input_range_only.cube",
        include_bytes!("../corpus/tier1/input_range_only.cube"),
    ),
    (
        "tier1/input_range_unused.cube",
        include_bytes!("../corpus/tier1/input_range_unused.cube"),
    ),
    (
        "tier1/invert_17.cube",
        include_bytes!("../corpus/tier1/invert_17.cube"),
    ),
    (
        "tier1/keyword_after_data.cube",
        include_bytes!("../corpus/tier1/keyword_after_data.cube"),
    ),
    (
        "tier1/keyword_case.cube",
        include_bytes!("../corpus/tier1/keyword_case.cube"),
    ),
    (
        "tier1/keyword_repeated.cube",
        include_bytes!("../corpus/tier1/keyword_repeated.cube"),
    ),
    (
        "tier1/keyword_unknown.cube",
        include_bytes!("../corpus/tier1/keyword_unknown.cube"),
    ),
    (
        "tier1/lone_cr.cube",
        include_bytes!("../corpus/tier1/lone_cr.cube"),
    ),
    (
        "tier1/long_line.cube",
        include_bytes!("../corpus/tier1/long_line.cube"),
    ),
    (
        "tier1/long_line_250.cube",
        include_bytes!("../corpus/tier1/long_line_250.cube"),
    ),
    (
        "tier1/no_trailing_newline.cube",
        include_bytes!("../corpus/tier1/no_trailing_newline.cube"),
    ),
    (
        "tier1/non_ascii.cube",
        include_bytes!("../corpus/tier1/non_ascii.cube"),
    ),
    (
        "tier1/number_1e37.cube",
        include_bytes!("../corpus/tier1/number_1e37.cube"),
    ),
    (
        "tier1/number_hex.cube",
        include_bytes!("../corpus/tier1/number_hex.cube"),
    ),
    (
        "tier1/number_inf.cube",
        include_bytes!("../corpus/tier1/number_inf.cube"),
    ),
    (
        "tier1/number_leading_dot.cube",
        include_bytes!("../corpus/tier1/number_leading_dot.cube"),
    ),
    (
        "tier1/number_leading_zeros.cube",
        include_bytes!("../corpus/tier1/number_leading_zeros.cube"),
    ),
    (
        "tier1/number_nan.cube",
        include_bytes!("../corpus/tier1/number_nan.cube"),
    ),
    (
        "tier1/number_negative_zero.cube",
        include_bytes!("../corpus/tier1/number_negative_zero.cube"),
    ),
    (
        "tier1/number_plus_sign.cube",
        include_bytes!("../corpus/tier1/number_plus_sign.cube"),
    ),
    (
        "tier1/number_too_large.cube",
        include_bytes!("../corpus/tier1/number_too_large.cube"),
    ),
    (
        "tier1/number_trailing_dot.cube",
        include_bytes!("../corpus/tier1/number_trailing_dot.cube"),
    ),
    (
        "tier1/out_of_range.cube",
        include_bytes!("../corpus/tier1/out_of_range.cube"),
    ),
    (
        "tier1/rows_1d_wrong.cube",
        include_bytes!("../corpus/tier1/rows_1d_wrong.cube"),
    ),
    (
        "tier1/rows_extra.cube",
        include_bytes!("../corpus/tier1/rows_extra.cube"),
    ),
    (
        "tier1/rows_shaper_short.cube",
        include_bytes!("../corpus/tier1/rows_shaper_short.cube"),
    ),
    (
        "tier1/rows_short.cube",
        include_bytes!("../corpus/tier1/rows_short.cube"),
    ),
    (
        "tier1/saturation_half_17.cube",
        include_bytes!("../corpus/tier1/saturation_half_17.cube"),
    ),
    (
        "tier1/shaper_3d.cube",
        include_bytes!("../corpus/tier1/shaper_3d.cube"),
    ),
    (
        "tier1/shaper_3d_reversed.cube",
        include_bytes!("../corpus/tier1/shaper_3d_reversed.cube"),
    ),
    (
        "tier1/shaper_ranges.cube",
        include_bytes!("../corpus/tier1/shaper_ranges.cube"),
    ),
    (
        "tier1/size_1.cube",
        include_bytes!("../corpus/tier1/size_1.cube"),
    ),
    (
        "tier1/size_1d_65537.cube",
        include_bytes!("../corpus/tier1/size_1d_65537.cube"),
    ),
    (
        "tier1/size_257.cube",
        include_bytes!("../corpus/tier1/size_257.cube"),
    ),
    (
        "tier1/size_huge.cube",
        include_bytes!("../corpus/tier1/size_huge.cube"),
    ),
    (
        "tier1/swap_rb_17.cube",
        include_bytes!("../corpus/tier1/swap_rb_17.cube"),
    ),
    (
        "tier1/title_quoted.cube",
        include_bytes!("../corpus/tier1/title_quoted.cube"),
    ),
    (
        "tier1/title_unquoted.cube",
        include_bytes!("../corpus/tier1/title_unquoted.cube"),
    ),
    (
        "tier1/video_range.cube",
        include_bytes!("../corpus/tier1/video_range.cube"),
    ),
    (
        "tier1/whitespace_padding.cube",
        include_bytes!("../corpus/tier1/whitespace_padding.cube"),
    ),
    (
        "tier2/iridas_acescg_to_srgb_17.cube",
        include_bytes!("../corpus/tier2/iridas_acescg_to_srgb_17.cube"),
    ),
    (
        "tier2/iridas_srgb_to_g22_17.cube",
        include_bytes!("../corpus/tier2/iridas_srgb_to_g22_17.cube"),
    ),
    (
        "tier2/resolve_1d_srgb_to_g22_17.cube",
        include_bytes!("../corpus/tier2/resolve_1d_srgb_to_g22_17.cube"),
    ),
    (
        "tier2/resolve_3d_acescg_to_srgb_17.cube",
        include_bytes!("../corpus/tier2/resolve_3d_acescg_to_srgb_17.cube"),
    ),
    (
        "tier2/resolve_shaper_3d_17.cube",
        include_bytes!("../corpus/tier2/resolve_shaper_3d_17.cube"),
    ),
    (
        "tier3/green_to_white.cube",
        include_bytes!("../corpus/tier3/green_to_white.cube"),
    ),
    (
        "tier3/gyroflow_legal_to_full.cube",
        include_bytes!("../corpus/tier3/gyroflow_legal_to_full.cube"),
    ),
];

const MANIFEST: &str = include_str!("../corpus/tier1/MANIFEST.tsv");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    D1,
    D3,
    Shaped,
}

pub fn kind(cube: &Cube) -> Kind {
    match cube.body {
        Body::D1(_) => Kind::D1,
        Body::D3(_) => Kind::D3,
        Body::Shaped { .. } => Kind::Shaped,
    }
}

/// The `lenient` column of the tier-1 MANIFEST by file name; every row must name a file.
fn manifest_lenient() -> BTreeMap<String, String> {
    let mut rows = BTreeMap::new();
    for line in MANIFEST
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols[0] == "file" {
            continue;
        }
        assert!(
            rows.insert(cols[0].to_owned(), cols[2].to_owned())
                .is_none(),
            "MANIFEST names {} twice",
            cols[0]
        );
    }
    rows
}

/// Every accepted table, in corpus order, checked against the tier-1 MANIFEST's `lenient`
/// column, tier 2 and 3 accepted whole, and the counts by body.
pub fn corpus() -> Vec<(String, Cube)> {
    let manifest = manifest_lenient();
    for row in manifest.keys() {
        let path = format!("tier1/{row}");
        assert!(
            row == "MANIFEST.tsv" || FILES.iter().any(|f| f.0 == path),
            "MANIFEST row {row} names no embedded file"
        );
    }
    let mut tables = Vec::new();
    for (name, bytes) in FILES {
        let parsed = parse(bytes, &ParseOptions::default());
        if let Some(file) = name.strip_prefix("tier1/") {
            let lenient = manifest
                .get(file)
                .unwrap_or_else(|| panic!("{name} has no MANIFEST row"));
            assert!(
                matches!(lenient.as_str(), "accept" | "accept+warn" | "error"),
                "{name}: unknown lenient value {lenient}"
            );
            assert_eq!(
                parsed.is_ok(),
                lenient != "error",
                "{name}: the reader and the MANIFEST ({lenient}) disagree"
            );
        } else {
            assert!(parsed.is_ok(), "{name} must be accepted");
        }
        if let Ok(parsed) = parsed {
            tables.push(((*name).to_owned(), parsed.cube));
        }
    }
    let count = |k: Kind| tables.iter().filter(|t| kind(&t.1) == k).count();
    assert_eq!(
        (
            tables.len(),
            count(Kind::D1),
            count(Kind::D3),
            count(Kind::Shaped)
        ),
        (58, 5, 48, 5),
        "the corpus list is not 58 tables (D1 5, D3 48, Shaped 5)"
    );
    tables
}
