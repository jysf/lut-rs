//! Test-only: the kinds named in `docs/api-contract.md` against the enums (SPEC-013).
//!
//! The doc is read with `include_str!`, so the checks run on every target, wasm included. The
//! lists of variant names come from `variant_names!`, which also writes an exhaustive `match`
//! with no wildcard arm: a new variant does not compile until it is listed, and so cannot be
//! left out of the doc check. The enums are `#[non_exhaustive]` for other crates, not for this
//! one, so the match is allowed here.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

const API_CONTRACT: &str = include_str!("../docs/api-contract.md");

/// `variant_names!(Enum; A, B, C)` is `["A", "B", "C"]`, and fails to compile unless the list is
/// every variant of `Enum` (the pattern `Enum::X { .. }` fits unit, tuple and struct variants).
macro_rules! variant_names {
    ($enum:ident; $($variant:ident),+ $(,)?) => {{
        #[allow(dead_code, reason = "only its exhaustiveness is checked")]
        fn every_variant_is_listed(kind: &$enum) {
            match kind {
                $( $enum::$variant { .. } => {} )+
            }
        }
        [$(stringify!($variant)),+]
    }};
}

/// The first identifier of each row of the table under `### heading`.
fn table_names(heading: &str) -> Vec<String> {
    let start = format!("### {heading}");
    let mut in_section = false;
    let mut names = Vec::new();
    for line in API_CONTRACT.lines() {
        if line.starts_with("### ") || line.starts_with("## ") {
            in_section = line == start;
            continue;
        }
        if in_section && line.starts_with("| `") {
            let cell = line.trim_start_matches("| `");
            // The kind's name: the identifier at the start of the cell, before any fields
            // (`RowCount { expected, found }`) or payload (`Strict(kind)`).
            let name: String = cell
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            names.push(name);
        }
    }
    names
}

/// The table under `### heading` has a row for each of `kinds` and no other row.
pub(crate) fn check_table(heading: &str, kinds: &[&str]) {
    let mut found = table_names(heading);
    found.sort();
    let mut want: Vec<String> = kinds.iter().map(|k| String::from(*k)).collect();
    want.sort();
    assert_eq!(found, want, "table under `### {heading}`");
}

/// The text between `## heading` and the next `## ` heading.
fn section(heading: &str) -> String {
    let start = format!("## {heading}");
    let mut in_section = false;
    let mut text = String::new();
    for line in API_CONTRACT.lines() {
        if line.starts_with("## ") {
            in_section = line.starts_with(&start);
            continue;
        }
        if in_section {
            text.push_str(line);
            text.push('\n');
        }
    }
    text
}

/// Where a section has prose and no per-kind table: each of `kinds` is named in it, as
/// `` `Name` ``, `` `Name { `` or `` `Name( ``.
pub(crate) fn check_named_in_section(heading: &str, kinds: &[&str]) {
    let text = section(heading);
    assert!(!text.is_empty(), "no section `## {heading}` in the doc");
    let missing: Vec<&&str> = kinds
        .iter()
        .filter(|k| {
            !(text.contains(&format!("`{k}`"))
                || text.contains(&format!("`{k} {{"))
                || text.contains(&format!("`{k}(")))
        })
        .collect();
    assert!(
        missing.is_empty(),
        "not named in `## {heading}`: {missing:?}"
    );
}
