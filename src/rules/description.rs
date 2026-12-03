//! The `description` rule.
//!
//! Spec: <https://agentskills.io/specification>

use super::Rule;
use crate::finding::Finding;
use crate::skill::Skill;

/// Checks the `description` frontmatter field.
///
/// * Error: missing, empty, or longer than 1024 characters.
/// * Warning: shorter than 20 characters. The message must contain the words
///   `too short`.
/// * Warning: never says when to use the skill. Heuristic: the lowercased text
///   contains none of `use when`, `use for`, `when`. The message must contain
///   the words `when to use`.
#[derive(Debug, Clone, Copy, Default)]
pub struct DescriptionRule;

impl Rule for DescriptionRule {
    fn id(&self) -> &'static str {
        "description"
    }

    fn check(&self, _skill: &Skill) -> Vec<Finding> {
        todo!("step 3: validate the description field (errors and warnings, see the doc comment)")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::finding::Severity;
    use crate::skill::testing::skill;

    const GOOD: &str = "Lints SKILL.md files. Use when the user wants to validate an agent skill.";

    fn check(description: Option<&str>) -> Vec<Finding> {
        DescriptionRule.check(&skill(None, Some("demo"), description, ""))
    }

    #[test]
    fn id_is_description() {
        assert_eq!(DescriptionRule.id(), "description");
    }

    #[test]
    #[ignore = "step 3"]
    fn accepts_a_good_description() {
        assert!(check(Some(GOOD)).is_empty());
    }

    #[test]
    #[ignore = "step 3"]
    fn missing_or_empty_is_an_error() {
        for input in [None, Some("")] {
            let findings = check(input);
            assert_eq!(findings.len(), 1);
            assert_eq!(findings[0].severity, Severity::Error);
            assert_eq!(findings[0].rule, "description");
        }
    }

    #[test]
    #[ignore = "step 3"]
    fn over_1024_chars_is_an_error() {
        let long = format!("Use when needed. {}", "x".repeat(1024));
        let findings = check(Some(&long));
        assert!(findings.iter().any(|f| f.severity == Severity::Error));
    }

    #[test]
    #[ignore = "step 3"]
    fn short_description_is_a_warning() {
        let findings = check(Some("Use when short"));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Warning);
        assert!(findings[0].message.contains("too short"));
    }

    #[test]
    #[ignore = "step 3"]
    fn missing_when_to_use_is_a_warning() {
        let findings = check(Some("Converts spreadsheets into tidy reports for finance."));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Warning);
        assert!(findings[0].message.contains("when to use"));
    }

    #[test]
    #[ignore = "step 3"]
    fn the_when_check_is_case_insensitive() {
        assert!(check(Some("Formats code. USE WHEN the user asks for formatting.")).is_empty());
    }
}
