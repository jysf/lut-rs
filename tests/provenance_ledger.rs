//! Structure and rules of `docs/provenance.md` (DEC-009, constraint
//! `provenance-and-clean-room`). The ledger is embedded with `include_str!`, so
//! the test does no file I/O and runs unchanged on the MSRV toolchain and under
//! wasmtime. The checker avoids indexing, slicing and arithmetic so a malformed
//! ledger yields messages, never a panic.

const HEADER: [&str; 7] = [
    "ID",
    "Fact or algorithm",
    "Used by",
    "Source",
    "Terms",
    "Status",
    "Checked",
];
const STATUSES: [&str; 4] = ["verified", "secondary", "unverified", "planned"];
const LUXEN_TITLE: &str =
    "Implementation Note 2: Approximating a Smooth Three-Dimensional Function on a Coarse Lattice";
const LUXEN_ID: &str = "2610.00203";
const REQUIRED_ROWS: u8 = 12;

/// The cells of one pipe-table line, or `None` if the line is not a table line.
fn cells(line: &str) -> Option<Vec<&str>> {
    let inner = line.trim().strip_prefix('|')?;
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    Some(inner.split('|').map(str::trim).collect())
}

fn is_separator(cells: &[&str]) -> bool {
    cells
        .iter()
        .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'))
}

fn looks_like_date(text: &str) -> bool {
    let mut chars = text.chars();
    let shape = [4usize, 2, 2];
    for (group, len) in shape.iter().enumerate() {
        if group > 0 && chars.next() != Some('-') {
            return false;
        }
        for _ in 0..*len {
            if !chars.next().is_some_and(|c| c.is_ascii_digit()) {
                return false;
            }
        }
    }
    true
}

/// One message per violated rule; empty means the ledger passes. Each message
/// starts with the rule name so a red test can assert the right rule fired.
fn check_ledger(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut lines = text.lines();

    let header_found = lines
        .by_ref()
        .any(|line| cells(line).is_some_and(|c| c == HEADER));
    if !header_found {
        problems.push("header: table with columns ID | Fact or algorithm | Used by | Source | Terms | Status | Checked not found".to_string());
        return problems;
    }

    let mut rows: Vec<Vec<&str>> = Vec::new();
    for line in lines {
        let Some(row) = cells(line) else { break };
        if is_separator(&row) {
            continue;
        }
        rows.push(row);
    }

    let mut seen_ids: Vec<&str> = Vec::new();
    for row in &rows {
        let id = row.first().copied().unwrap_or("");
        if row.len() != HEADER.len() {
            problems.push(format!(
                "columns: row {id:?} has {} cells, expected {}",
                row.len(),
                HEADER.len()
            ));
            continue;
        }
        if seen_ids.contains(&id) {
            problems.push(format!("duplicate-id: {id} appears twice"));
        }
        seen_ids.push(id);

        for (name, cell) in HEADER.iter().zip(row.iter()) {
            if cell.is_empty() {
                problems.push(format!("empty-cell: {id} has an empty {name} cell"));
            }
        }

        let cell = |n: usize| row.get(n).copied().unwrap_or("");
        let (source, terms, status, checked) = (cell(3), cell(4), cell(5), cell(6));

        if !STATUSES.contains(&status) {
            problems.push(format!("status: {id} has unknown status {status:?}"));
        }
        if status == "verified" && !looks_like_date(checked) {
            problems.push(format!(
                "verified-needs-date: {id} is verified but Checked is {checked:?}"
            ));
        }
        if status == "planned" && checked != "-" {
            problems.push(format!(
                "planned-needs-dash: {id} is planned but Checked is {checked:?}"
            ));
        }
        if id == "P-02" && status == "verified" {
            problems.push(
                "resolve-not-verified: P-02 may not be verified until the documentation shipped with Resolve is read"
                    .to_string(),
            );
        }
        if terms.contains("CC BY 4.0") && (status == "unverified" || status == "secondary") {
            problems.push(format!(
                "cc-by-claim: {id} states CC BY 4.0 but its status is {status}"
            ));
        }
        if id == "P-05" && !(source.contains(LUXEN_TITLE) && source.contains(LUXEN_ID)) {
            problems.push(format!(
                "luxen-title: P-05 source must carry the title and id {LUXEN_ID}"
            ));
        }
        if id == "P-06"
            && !(source.contains("SMPTE Motion Imaging Journal") && source.contains("129(2)"))
        {
            problems.push(
                "vandenberg-journal: P-06 source must name SMPTE Motion Imaging Journal 129(2)"
                    .to_string(),
            );
        }
        if source.contains("GPL") {
            problems.push(format!(
                "copyleft: {id} source mentions GPL (also matches LGPL and AGPL)"
            ));
        }
    }

    for n in 1..=REQUIRED_ROWS {
        let wanted = format!("P-{n:02}");
        if !seen_ids.contains(&wanted.as_str()) {
            problems.push(format!("missing-row: {wanted} is not in the ledger"));
        }
    }
    problems
}

/// A compact but valid ledger: all twelve required rows, minimum content.
struct Ledger {
    rows: Vec<[String; 7]>,
}

impl Ledger {
    fn control() -> Self {
        let rows = (1..=REQUIRED_ROWS)
            .map(|n| {
                let id = format!("P-{n:02}");
                let (source, status, checked) = match n {
                    5 => (
                        format!("Luxen, arXiv:{LUXEN_ID}, {LUXEN_TITLE}"),
                        "verified",
                        "2026-12-03, read the page",
                    ),
                    6 => (
                        "SMPTE Motion Imaging Journal, 129(2), 2020".to_string(),
                        "verified",
                        "2026-12-03, read the page",
                    ),
                    2 => (
                        "a secondary copy".to_string(),
                        "secondary",
                        "2026-12-03, read the copy",
                    ),
                    7 => ("a description".to_string(), "planned", "-"),
                    _ => (
                        "a source".to_string(),
                        "verified",
                        "2026-12-03, read the page",
                    ),
                };
                [
                    id,
                    "fact".to_string(),
                    "SPEC-000".to_string(),
                    source,
                    "terms".to_string(),
                    status.to_string(),
                    checked.to_string(),
                ]
            })
            .collect();
        Self { rows }
    }

    fn set(mut self, id: &str, column: usize, value: &str) -> Self {
        for row in &mut self.rows {
            if row.first().is_some_and(|c| c == id)
                && let Some(cell) = row.get_mut(column)
            {
                *cell = value.to_string();
            }
        }
        self
    }

    fn without(mut self, id: &str) -> Self {
        self.rows.retain(|row| row.first().is_none_or(|c| c != id));
        self
    }

    fn render(&self) -> String {
        let mut out = format!(
            "| {} |\n|---|---|---|---|---|---|---|\n",
            HEADER.join(" | ")
        );
        for row in &self.rows {
            out.push_str(&format!("| {} |\n", row.join(" | ")));
        }
        out
    }

    fn check(&self) -> Vec<String> {
        check_ledger(&self.render())
    }
}

const SOURCE: usize = 3;
const TERMS: usize = 4;
const STATUS: usize = 5;
const CHECKED: usize = 6;

/// Asserts some message begins with `rule` and mentions `needle`.
fn assert_fires(problems: &[String], rule: &str, needle: &str) {
    assert!(
        problems
            .iter()
            .any(|p| p.starts_with(rule) && p.contains(needle)),
        "expected a {rule} message mentioning {needle}, got {problems:?}"
    );
}

#[test]
fn real_ledger_passes() {
    let problems = check_ledger(include_str!("../docs/provenance.md"));
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn minimal_valid_ledger_passes() {
    let problems = Ledger::control().check();
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn red_missing_required_row() {
    let problems = Ledger::control().without("P-07").check();
    assert_fires(&problems, "missing-row", "P-07");
}

#[test]
fn red_empty_cell() {
    let problems = Ledger::control().set("P-04", SOURCE, "").check();
    assert_fires(&problems, "empty-cell", "P-04");
}

#[test]
fn red_unknown_status() {
    let problems = Ledger::control().set("P-03", STATUS, "done").check();
    assert_fires(&problems, "status", "P-03");
}

#[test]
fn red_verified_without_date() {
    let problems = Ledger::control().set("P-01", CHECKED, "-").check();
    assert_fires(&problems, "verified-needs-date", "P-01");
}

#[test]
fn red_planned_with_date() {
    let problems = Ledger::control()
        .set("P-07", CHECKED, "2026-12-03, read the page")
        .check();
    assert_fires(&problems, "planned-needs-dash", "P-07");
}

#[test]
fn red_resolve_row_verified() {
    let problems = Ledger::control().set("P-02", STATUS, "verified").check();
    assert_fires(&problems, "resolve-not-verified", "P-02");
}

#[test]
fn red_cc_by_claim_unverified() {
    for status in ["unverified", "secondary"] {
        let problems = Ledger::control()
            .set("P-03", TERMS, "CC BY 4.0")
            .set("P-03", STATUS, status)
            .check();
        assert_fires(&problems, "cc-by-claim", "P-03");
    }
    // The control for the rule: the same claim on a verified row is allowed.
    let allowed = Ledger::control().set("P-03", TERMS, "CC BY 4.0").check();
    assert!(allowed.is_empty(), "{allowed:?}");
}

#[test]
fn red_luxen_without_real_title() {
    let no_title = Ledger::control()
        .set("P-05", SOURCE, &format!("Luxen, arXiv:{LUXEN_ID}"))
        .check();
    assert_fires(&no_title, "luxen-title", "P-05");
    let no_id = Ledger::control()
        .set("P-05", SOURCE, &format!("Luxen, {LUXEN_TITLE}"))
        .check();
    assert_fires(&no_id, "luxen-title", "P-05");
}

#[test]
fn red_vandenberg_without_journal() {
    let problems = Ledger::control().set("P-06", SOURCE, "a paper").check();
    assert_fires(&problems, "vandenberg-journal", "P-06");
}

#[test]
fn red_copyleft_marker() {
    for marker in ["GPL", "LGPL", "AGPL"] {
        let problems = Ledger::control()
            .set("P-10", SOURCE, &format!("a {marker}-3.0 project"))
            .check();
        assert_fires(&problems, "copyleft", "P-10");
    }
}

#[test]
fn malformed_input_reports_instead_of_panicking() {
    assert_fires(&check_ledger(""), "header", "not found");
    assert_fires(&check_ledger("| ID |\n|---|\n"), "header", "not found");
    let short_row = format!(
        "| {} |\n|---|---|---|---|---|---|---|\n| P-01 | only | three |\n",
        HEADER.join(" | ")
    );
    assert_fires(&check_ledger(&short_row), "columns", "P-01");
    let duplicate = Ledger::control().render().replace("P-02 |", "P-01 |");
    assert_fires(&check_ledger(&duplicate), "duplicate-id", "P-01");
    // A table that stops mid-row and lines of odd characters must not panic.
    for odd in ["|", "||||||||", "| | | | | | | |", "|\u{0}|\u{1F600}|"] {
        let text = format!("| {} |\n{odd}\n", HEADER.join(" | "));
        assert!(!check_ledger(&text).is_empty());
    }
}
