//! The regression gate's decision (SPEC-023, DEC-010 as amended 2026-12-11): a pure function over
//! the parsed runs of each side, so the rules have their own red cases.

/// A path fails as "slower" when head's median rate is below this fraction of base's.
/// At exactly this value it passes.
pub const THRESHOLD: f64 = 0.90;

/// The fewest runs a side may have: a median of fewer is not a median.
pub const MIN_RUNS: usize = 3;

/// One result line of `lut-rs-bench run`.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub path: String,
    pub rate: f64,
    pub unit: String,
    pub digest: String,
}

/// The lines of one run, in order.
pub type Run = Vec<Row>;

/// Which side of the comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Base,
    Head,
}

/// What one path did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    /// In head only: reported, never failed.
    New,
    Slower,
    OutputChanged,
    Nondeterministic(Side),
    Missing,
}

/// One row of the report.
#[derive(Debug, Clone, PartialEq)]
pub struct PathReport {
    pub path: String,
    pub unit: String,
    pub base: Option<f64>,
    pub head: Option<f64>,
    pub ratio: Option<f64>,
    pub verdict: Verdict,
}

/// The whole report.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub rows: Vec<PathReport>,
}

impl Report {
    /// How many paths failed.
    pub fn failures(&self) -> usize {
        0
    }

    /// Whether the run passes.
    pub fn passed(&self) -> bool {
        true
    }

    /// The report as text: one row per path, then `bench: PASS` or `bench: FAIL (<n> paths)`.
    pub fn render(&self) -> String {
        String::new()
    }
}

/// Parses the text of one `lut-rs-bench run`: lines of `<path>\t<rate>\t<unit>\t<digest>`.
pub fn parse_run(text: &str) -> Result<Run, String> {
    let _ = text;
    Ok(Vec::new())
}

/// Compares the runs of the base side with the runs of the head side.
///
/// # Errors
///
/// Malformed input (see the spec's "Valid input"), which is never a pass.
pub fn compare(base: &[Run], head: &[Run]) -> Result<Report, String> {
    let _ = (base, head, MIN_RUNS, THRESHOLD);
    Ok(Report { rows: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PATHS: [&str; 7] = [
        "tetrahedral_u16_rgb",
        "tetrahedral_u8_rgb",
        "tetrahedral_f32_rgb",
        "trilinear_u16_rgb",
        "trilinear_u8_rgb",
        "trilinear_f32_rgb",
        "parse_65",
    ];

    fn unit_of(path: &str) -> &'static str {
        if path == "parse_65" { "MB/s" } else { "MP/s" }
    }

    /// The digest every path has unless a test changes it.
    fn digest_of(path: &str) -> String {
        format!("0x{:016x}", path.len() as u64 * 0x0101_0101)
    }

    /// One run: each path's rate from `rate(path)`, its digest from `digest(path)`.
    fn run_with(rate: impl Fn(&str) -> f64, digest: impl Fn(&str) -> String) -> Run {
        PATHS
            .iter()
            .map(|&path| Row {
                path: path.to_string(),
                rate: rate(path),
                unit: unit_of(path).to_string(),
                digest: digest(path),
            })
            .collect()
    }

    /// A side of runs, one per entry of `rates`, every path at that rate.
    fn side(rates: &[f64]) -> Vec<Run> {
        rates.iter().map(|&r| run_with(|_| r, digest_of)).collect()
    }

    /// A side of runs, one per entry of `rates`, with `path` at that rate and the others at 100.
    fn side_with(path: &'static str, rates: &[f64]) -> Vec<Run> {
        rates
            .iter()
            .map(|&r| run_with(|p| if p == path { r } else { 100.0 }, digest_of))
            .collect()
    }

    fn row_of<'r>(report: &'r Report, path: &str) -> &'r PathReport {
        report
            .rows
            .iter()
            .find(|r| r.path == path)
            .expect("the path is in the report")
    }

    #[test]
    fn identical_runs_pass() {
        let report = compare(&side(&[100.0; 5]), &side(&[100.0; 5])).expect("valid input");
        assert_eq!(report.rows.len(), 7);
        assert!(report.rows.iter().all(|r| r.verdict == Verdict::Pass));
        assert!(report.passed());
        assert_eq!(report.failures(), 0);
        assert!(
            report.render().trim_end().ends_with("bench: PASS"),
            "{}",
            report.render()
        );
    }

    #[test]
    fn slower_boundary() {
        let base = side(&[100.0; 5]);

        let under =
            compare(&base, &side_with("tetrahedral_u16_rgb", &[89.99; 5])).expect("valid input");
        assert!(!under.passed());
        let row = row_of(&under, "tetrahedral_u16_rgb");
        assert_eq!(row.verdict, Verdict::Slower);
        let text = under.render();
        let line = text
            .lines()
            .find(|l| l.contains("tetrahedral_u16_rgb"))
            .expect("a row");
        assert!(line.contains("slower"), "{line}");
        assert!(line.contains("0.900"), "{line}");
        assert!(text.contains("bench: FAIL (1 paths)"), "{text}");

        let over =
            compare(&base, &side_with("tetrahedral_u16_rgb", &[90.01; 5])).expect("valid input");
        assert!(over.passed(), "{}", over.render());

        let exact =
            compare(&base, &side_with("tetrahedral_u16_rgb", &[90.0; 5])).expect("valid input");
        assert!(exact.passed(), "{}", exact.render());
    }

    #[test]
    fn faster_passes() {
        let report = compare(&side(&[100.0; 5]), &side(&[150.0; 5])).expect("valid input");
        assert!(report.passed());
        assert!(row_of(&report, "parse_65").ratio.expect("a ratio") > 1.4);
    }

    #[test]
    fn head_median_not_mean_or_min() {
        let base = side(&[100.0; 5]);
        // The median is 85, so it fails; the mean (103) would pass.
        let low_median =
            compare(&base, &side(&[85.0, 85.0, 85.0, 130.0, 130.0])).expect("valid input");
        assert!(!low_median.passed(), "{}", low_median.render());
        // The median is 95, so it passes; the minimum (50) would fail.
        let low_min = compare(&base, &side(&[50.0, 95.0, 95.0, 95.0, 95.0])).expect("valid input");
        assert!(low_min.passed(), "{}", low_min.render());
        // The same medians with the runs in another order: the median is of the sorted rates.
        let shuffled =
            compare(&base, &side(&[130.0, 85.0, 130.0, 85.0, 85.0])).expect("valid input");
        assert!(!shuffled.passed(), "{}", shuffled.render());
        let shuffled_min =
            compare(&base, &side(&[95.0, 95.0, 50.0, 95.0, 95.0])).expect("valid input");
        assert!(shuffled_min.passed(), "{}", shuffled_min.render());
    }

    #[test]
    fn base_median_not_max_or_mean() {
        let head = side(&[92.0; 5]);
        // The median is 100: 0.92 passes. The maximum (140) would give 0.657.
        let high_max =
            compare(&side(&[100.0, 100.0, 100.0, 100.0, 140.0]), &head).expect("valid input");
        assert!(high_max.passed(), "{}", high_max.render());
        let high_max_first =
            compare(&side(&[140.0, 100.0, 100.0, 100.0, 100.0]), &head).expect("valid input");
        assert!(high_max_first.passed(), "{}", high_max_first.render());
        // The median is 100: 0.85 fails. The mean (84) would give 1.01.
        let head = side(&[85.0; 5]);
        let low_mean =
            compare(&side(&[100.0, 100.0, 100.0, 60.0, 60.0]), &head).expect("valid input");
        assert!(!low_mean.passed(), "{}", low_mean.render());
        let low_mean_shuffled =
            compare(&side(&[60.0, 100.0, 60.0, 100.0, 100.0]), &head).expect("valid input");
        assert!(
            !low_mean_shuffled.passed(),
            "{}",
            low_mean_shuffled.render()
        );
    }

    #[test]
    fn even_count_median() {
        // The median of [90, 100, 110, 120] is 105, the mean of the two middle values.
        let base = side(&[120.0, 90.0, 110.0, 100.0]);
        // 94.4 / 105 = 0.899 fails; with the lower middle (100) it would be 0.944.
        let under = compare(&base, &side(&[94.4; 4])).expect("valid input");
        assert!(!under.passed(), "{}", under.render());
        // 94.6 / 105 = 0.901 passes; with the upper middle (110) it would be 0.860.
        let over = compare(&base, &side(&[94.6; 4])).expect("valid input");
        assert!(over.passed(), "{}", over.render());
        // The head side's even median: [90, 100, 110, 120] against 105 gives 1.0.
        let head_even =
            compare(&side(&[105.0; 4]), &side(&[120.0, 90.0, 110.0, 100.0])).expect("valid input");
        assert!(head_even.passed());
        let ratio = row_of(&head_even, "parse_65").ratio.expect("a ratio");
        assert!((ratio - 1.0).abs() < 1e-12, "{ratio}");
    }

    #[test]
    fn one_path_fails_the_run() {
        let base = side(&[100.0; 5]);
        let report =
            compare(&base, &side_with("trilinear_u8_rgb", &[50.0; 5])).expect("valid input");
        assert!(!report.passed());
        assert_eq!(report.failures(), 1);
        for row in &report.rows {
            let expected = if row.path == "trilinear_u8_rgb" {
                Verdict::Slower
            } else {
                Verdict::Pass
            };
            assert_eq!(row.verdict, expected, "{}", row.path);
        }
        assert!(report.render().contains("bench: FAIL (1 paths)"));
    }

    #[test]
    fn last_path_does_not_decide() {
        let base = side(&[100.0; 5]);
        let report =
            compare(&base, &side_with("tetrahedral_u16_rgb", &[50.0; 5])).expect("valid input");
        assert_eq!(report.rows.last().expect("rows").verdict, Verdict::Pass);
        assert_eq!(report.rows.first().expect("rows").verdict, Verdict::Slower);
        assert!(!report.passed());
        assert_eq!(report.failures(), 1);
    }

    #[test]
    fn digest_change_fails() {
        let base = side(&[100.0; 5]);
        let head: Vec<Run> = (0..5)
            .map(|_| {
                run_with(
                    |_| 100.0,
                    |p| {
                        if p == "tetrahedral_u16_rgb" {
                            "0xdeadbeefdeadbeef".to_string()
                        } else {
                            digest_of(p)
                        }
                    },
                )
            })
            .collect();
        let report = compare(&base, &head).expect("valid input");
        assert!(!report.passed());
        assert_eq!(report.failures(), 1);
        for row in &report.rows {
            let expected = if row.path == "tetrahedral_u16_rgb" {
                Verdict::OutputChanged
            } else {
                Verdict::Pass
            };
            assert_eq!(row.verdict, expected, "{}", row.path);
        }
        let text = report.render();
        let line = text
            .lines()
            .find(|l| l.contains("tetrahedral_u16_rgb"))
            .expect("a row");
        assert!(line.contains("output changed"), "{line}");
    }

    #[test]
    fn digest_change_in_one_head_round_fails() {
        // Only head's fourth round differs: the first round alone would pass it.
        let base = side(&[100.0; 5]);
        let mut head = side(&[100.0; 5]);
        for row in &mut head[3] {
            if row.path == "parse_65" {
                row.digest = "0x0000000000000001".to_string();
            }
        }
        let report = compare(&base, &head).expect("valid input");
        assert!(!report.passed());
        assert_eq!(report.failures(), 1);
        assert_ne!(row_of(&report, "parse_65").verdict, Verdict::Pass);
    }

    #[test]
    fn nondeterministic_side_fails() {
        let mut base = side(&[100.0; 5]);
        for row in &mut base[2] {
            if row.path == "trilinear_f32_rgb" {
                row.digest = "0x0000000000000001".to_string();
            }
        }
        let report = compare(&base, &side(&[100.0; 5])).expect("valid input");
        assert!(!report.passed());
        assert_eq!(report.failures(), 1);
        assert_eq!(
            row_of(&report, "trilinear_f32_rgb").verdict,
            Verdict::Nondeterministic(Side::Base)
        );
        let text = report.render();
        let line = text
            .lines()
            .find(|l| l.contains("trilinear_f32_rgb"))
            .expect("a row");
        assert!(line.contains("nondeterministic"), "{line}");
        assert!(line.contains("base"), "{line}");

        // The same fault in head names head; this check comes before the head-versus-base one.
        let mut head = side(&[100.0; 5]);
        for row in &mut head[4] {
            if row.path == "trilinear_f32_rgb" {
                row.digest = "0x0000000000000002".to_string();
            }
        }
        let report = compare(&side(&[100.0; 5]), &head).expect("valid input");
        assert_eq!(
            row_of(&report, "trilinear_f32_rgb").verdict,
            Verdict::Nondeterministic(Side::Head)
        );
        let text = report.render();
        let line = text
            .lines()
            .find(|l| l.contains("trilinear_f32_rgb"))
            .expect("a row");
        assert!(line.contains("head"), "{line}");
    }

    #[test]
    fn missing_path_fails() {
        let base = side(&[100.0; 5]);
        let head: Vec<Run> = side(&[100.0; 5])
            .into_iter()
            .map(|run| run.into_iter().filter(|r| r.path != "parse_65").collect())
            .collect();
        let report = compare(&base, &head).expect("valid input");
        assert!(!report.passed());
        assert_eq!(report.failures(), 1);
        assert_eq!(row_of(&report, "parse_65").verdict, Verdict::Missing);
        assert!(report.render().contains("missing"));
    }

    #[test]
    fn new_path_passes() {
        let base = side(&[100.0; 5]);
        let head: Vec<Run> = side(&[100.0; 5])
            .into_iter()
            .map(|mut run| {
                run.push(Row {
                    path: "extra_path".to_string(),
                    rate: 10.0,
                    unit: "MP/s".to_string(),
                    digest: "0x0000000000000003".to_string(),
                });
                run
            })
            .collect();
        let report = compare(&base, &head).expect("valid input");
        assert!(report.passed(), "{}", report.render());
        assert_eq!(report.failures(), 0);
        assert_eq!(row_of(&report, "extra_path").verdict, Verdict::New);
        assert!(report.render().contains("new, no baseline"));
    }

    fn assert_invalid(base: &[Run], head: &[Run], why: &str) {
        assert!(compare(base, head).is_err(), "{why}: expected an error");
    }

    #[test]
    fn invalid_input_is_an_error() {
        let good = side(&[100.0; 5]);

        for (what, rate) in [
            ("NaN", f64::NAN),
            ("infinite", f64::INFINITY),
            ("zero", 0.0),
            ("negative", -5.0),
        ] {
            // One run of one side, one path: the rest are valid.
            let mut head = side(&[100.0; 5]);
            head[1][2].rate = rate;
            assert_invalid(&good, &head, &format!("{what} rate in head"));
            let mut base = side(&[100.0; 5]);
            base[3][0].rate = rate;
            assert_invalid(&base, &good, &format!("{what} rate in base"));
        }

        // A line with 3 fields, and a line whose rate does not parse.
        assert!(
            parse_run("tetrahedral_u16_rgb\t31.2\tMP/s\n").is_err(),
            "3 fields"
        );
        assert!(
            parse_run("tetrahedral_u16_rgb\tfast\tMP/s\t0x0000000000000001\n").is_err(),
            "unparsable rate"
        );
        assert!(parse_run("a\t1.0\tMP/s\t0x1\tmore\n").is_err(), "5 fields");
        assert!(parse_run("").is_err(), "an empty run");

        // The unit differs between the sides.
        let mut head = side(&[100.0; 5]);
        for run in &mut head {
            run[0].unit = "MB/s".to_string();
        }
        assert_invalid(&good, &head, "unit mismatch");

        // Two runs on a side.
        assert_invalid(&side(&[100.0; 2]), &good, "two base runs");
        assert_invalid(&good, &side(&[100.0; 2]), "two head runs");
        assert_invalid(&[], &good, "no base runs");

        // A run that lists the paths in a different order, or a different set.
        let mut head = side(&[100.0; 5]);
        head[2].swap(0, 1);
        assert_invalid(&good, &head, "paths in a different order");
        let mut base = side(&[100.0; 5]);
        base[4].pop();
        assert_invalid(&base, &good, "a run with fewer paths");
    }

    #[test]
    fn nan_ratio_never_passes() {
        // Every head rate is NaN, so the median is NaN and so is the ratio. `ratio < 0.90` is
        // false for NaN, so only the validity check stands between this and a pass.
        let result = compare(&side(&[100.0; 5]), &side(&[f64::NAN; 5]));
        match result {
            Err(_) => {}
            Ok(report) => panic!("a NaN rate passed or was reported:\n{}", report.render()),
        }
        // And the same on the base side.
        assert!(compare(&side(&[f64::NAN; 5]), &side(&[100.0; 5])).is_err());
    }

    #[test]
    fn parse_run_reads_the_run_format() {
        let text = "tetrahedral_u16_rgb\t31.200\tMP/s\t0x0123456789abcdef\nparse_65\t250.500\tMB/s\t0xfedcba9876543210\n";
        let run = parse_run(text).expect("a valid run");
        assert_eq!(run.len(), 2);
        assert_eq!(run[0].path, "tetrahedral_u16_rgb");
        assert!((run[0].rate - 31.2).abs() < 1e-9);
        assert_eq!(run[0].unit, "MP/s");
        assert_eq!(run[0].digest, "0x0123456789abcdef");
        assert_eq!(run[1].path, "parse_65");
        assert_eq!(run[1].unit, "MB/s");
    }
}
