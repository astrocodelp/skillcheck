//! Turning findings into output.
//!
//! `results` everywhere in this module is `&[(PathBuf, Vec<Finding>)]`: one
//! entry per `SKILL.md` that was checked, in the order they should be shown.

use std::path::PathBuf;

use crate::finding::{Finding, Severity};

/// Total `(errors, warnings)` over all files.
pub fn count(results: &[(PathBuf, Vec<Finding>)]) -> (usize, usize) {
    let total = |severity: Severity| {
        results
            .iter()
            .flat_map(|(_, findings)| findings)
            .filter(|finding| finding.severity == severity)
            .count()
    };
    (total(Severity::Error), total(Severity::Warning))
}

/// Render the human readable report.
///
/// Format, per file that has at least one finding:
///
/// ```text
/// path/to/SKILL.md
///   error[name] name must contain only lowercase letters, digits and hyphens
///   warning[length] body has 520 lines (limit 500)
/// ```
///
/// Files without findings are not listed. The output always ends with one
/// summary line, `errors: N, warnings: M`, preceded by a blank line. When
/// `color` is true, colour the severity words (red for error, yellow for
/// warning) with `owo-colors`; when false, emit plain text with no escape codes.
pub fn render_human(_results: &[(PathBuf, Vec<Finding>)], _color: bool) -> String {
    todo!("step 7: build the report string; add `use owo_colors::OwoColorize;` for colour")
}

/// Render the JSON report.
///
/// Shape (pretty printed):
///
/// ```text
/// { "files": [ { "path": "...", "findings": [ ... ] } ], "errors": 1, "warnings": 2 }
/// ```
///
/// Every checked file appears in `files`, including those with no findings.
///
/// # Errors
///
/// Returns the `serde_json` error if serialisation fails.
pub fn render_json(_results: &[(PathBuf, Vec<Finding>)]) -> Result<String, serde_json::Error> {
    todo!(
        "step 7: define small #[derive(Serialize)] structs for the report and call serde_json::to_string_pretty"
    )
}

/// Print [`render_human`] to stdout.
pub fn print_human(results: &[(PathBuf, Vec<Finding>)], color: bool) {
    println!("{}", render_human(results, color));
}

/// Print [`render_json`] to stdout.
///
/// # Errors
///
/// Returns the `serde_json` error if serialisation fails.
pub fn print_json(results: &[(PathBuf, Vec<Finding>)]) -> Result<(), serde_json::Error> {
    println!("{}", render_json(results)?);
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn sample() -> Vec<(PathBuf, Vec<Finding>)> {
        vec![
            (
                PathBuf::from("a/SKILL.md"),
                vec![
                    Finding::error("name", "bad name"),
                    Finding::warning("length", "too long"),
                ],
            ),
            (PathBuf::from("b/SKILL.md"), Vec::new()),
        ]
    }

    #[test]
    fn count_sums_by_severity() {
        assert_eq!(count(&sample()), (1, 1));
        assert_eq!(count(&[]), (0, 0));
    }

    #[test]
    #[ignore = "step 7"]
    fn human_report_lists_findings_and_summary() {
        let out = render_human(&sample(), false);
        assert!(out.contains("a/SKILL.md"));
        assert!(out.contains("error[name] bad name"));
        assert!(out.contains("warning[length] too long"));
        assert!(out.contains("errors: 1, warnings: 1"));
        assert!(!out.contains("b/SKILL.md"));
    }

    #[test]
    #[ignore = "step 7"]
    fn human_report_without_color_has_no_escape_codes() {
        assert!(!render_human(&sample(), false).contains('\u{1b}'));
    }

    #[test]
    #[ignore = "step 7"]
    fn human_report_with_color_has_escape_codes() {
        assert!(render_human(&sample(), true).contains('\u{1b}'));
    }

    #[test]
    #[ignore = "step 7"]
    fn json_report_has_the_documented_shape() {
        let out = render_json(&sample()).unwrap();
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();

        assert_eq!(json["errors"], 1);
        assert_eq!(json["warnings"], 1);
        let files = json["files"].as_array().unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0]["path"], "a/SKILL.md");
        assert_eq!(files[0]["findings"][0]["rule"], "name");
        assert_eq!(files[0]["findings"][0]["severity"], "error");
        assert_eq!(files[1]["findings"].as_array().unwrap().len(), 0);
    }
}
