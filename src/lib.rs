//! `skillcheck`: a fast linter for `SKILL.md` files (Agent Skills format).
//!
//! The binary in `main.rs` is a thin wrapper. The flow is:
//!
//! 1. [`discover::find_skill_files`] expands the paths from the command line.
//! 2. [`Skill::load`] reads and parses each file.
//! 3. Every [`rules::Rule`] from [`rules::all`] checks the skill.
//! 4. [`report`] prints the findings.

pub mod discover;
pub mod error;
pub mod finding;
pub mod report;
pub mod rules;
pub mod skill;

use std::path::PathBuf;

pub use error::SkillError;
pub use finding::{Finding, Severity};
pub use skill::Skill;

/// Lint every `SKILL.md` reachable from `paths`.
///
/// Returns one entry per file, in the order [`discover::find_skill_files`]
/// returned them. The entry is `Err` when the file could not be loaded (see
/// [`SkillError`]), otherwise the findings of every rule in [`rules::all`]
/// concatenated in rule order.
pub fn check_paths(_paths: &[PathBuf]) -> Vec<(PathBuf, Result<Vec<Finding>, SkillError>)> {
    todo!("step 6: find files, load each one, run every rule, collect the findings")
}

/// Turn load errors into findings so the reporters only deal with one shape.
///
/// An `Err` becomes a single error finding with rule id `"load"` whose message
/// is the error text.
pub fn into_reportable(
    results: Vec<(PathBuf, Result<Vec<Finding>, SkillError>)>,
) -> Vec<(PathBuf, Vec<Finding>)> {
    results
        .into_iter()
        .map(|(path, outcome)| {
            let findings =
                outcome.unwrap_or_else(|err| vec![Finding::error("load", err.to_string())]);
            (path, findings)
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    #[test]
    fn into_reportable_turns_errors_into_findings() {
        let path = PathBuf::from("x/SKILL.md");
        let results = vec![
            (path.clone(), Err(SkillError::NoFrontmatter { path })),
            (PathBuf::from("y/SKILL.md"), Ok(Vec::new())),
        ];
        let reportable = into_reportable(results);
        assert_eq!(reportable[0].1.len(), 1);
        assert_eq!(reportable[0].1[0].rule, "load");
        assert_eq!(reportable[0].1[0].severity, Severity::Error);
        assert!(reportable[1].1.is_empty());
    }

    #[test]
    #[ignore = "step 6"]
    fn good_fixture_has_no_findings() {
        let results = check_paths(&[fixture("good-skill")]);
        assert_eq!(results.len(), 1);
        assert!(results[0].1.as_ref().unwrap().is_empty());
    }

    #[test]
    #[ignore = "step 6"]
    fn missing_frontmatter_is_a_load_error() {
        let results = check_paths(&[fixture("no-frontmatter")]);
        assert!(matches!(
            results[0].1,
            Err(SkillError::NoFrontmatter { .. })
        ));
    }

    #[test]
    #[ignore = "step 6"]
    fn bad_fixtures_produce_the_expected_rules() {
        let rule_of = |name: &str| -> Vec<&'static str> {
            let results = check_paths(&[fixture(name)]);
            results[0]
                .1
                .as_ref()
                .unwrap()
                .iter()
                .map(|f| f.rule)
                .collect()
        };
        assert_eq!(rule_of("Bad_Name"), ["name"]);
        assert_eq!(rule_of("missing-link"), ["links"]);
        assert_eq!(rule_of("long-body"), ["length"]);
    }

    #[test]
    #[ignore = "step 6"]
    fn all_fixtures_together() {
        let results =
            check_paths(&[PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")]);
        assert_eq!(results.len(), 5);
    }
}
