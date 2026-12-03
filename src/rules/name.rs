//! The `name` rule.
//!
//! Spec: <https://agentskills.io/specification>

use super::Rule;
use crate::finding::Finding;
use crate::skill::Skill;

/// Checks the `name` frontmatter field.
///
/// Errors when the name:
///
/// * is missing,
/// * is empty or longer than 64 characters,
/// * contains anything but lowercase letters, digits and hyphens,
/// * starts or ends with a hyphen, or contains `--`,
/// * differs from the name of the directory that holds the `SKILL.md`
///   (only checked when [`Skill::dir_name`] is `Some`).
#[derive(Debug, Clone, Copy, Default)]
pub struct NameRule;

impl Rule for NameRule {
    fn id(&self) -> &'static str {
        "name"
    }

    fn check(&self, _skill: &Skill) -> Vec<Finding> {
        todo!("step 3: validate the name field, return one Finding::error per problem")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::finding::Severity;
    use crate::skill::testing::skill;

    fn check(dir: Option<&str>, name: Option<&str>) -> Vec<Finding> {
        NameRule.check(&skill(dir, name, Some("irrelevant"), ""))
    }

    #[test]
    fn id_is_name() {
        assert_eq!(NameRule.id(), "name");
    }

    #[test]
    #[ignore = "step 3"]
    fn accepts_a_valid_name_matching_its_directory() {
        assert!(check(Some("pdf-tools"), Some("pdf-tools")).is_empty());
    }

    #[test]
    #[ignore = "step 3"]
    fn accepts_digits() {
        assert!(check(None, Some("v2-helper")).is_empty());
    }

    #[test]
    #[ignore = "step 3"]
    fn missing_name_is_an_error() {
        let findings = check(None, None);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Error);
        assert_eq!(findings[0].rule, "name");
    }

    #[test]
    #[ignore = "step 3"]
    fn empty_name_is_an_error() {
        assert!(!check(None, Some("")).is_empty());
    }

    #[test]
    #[ignore = "step 3"]
    fn sixty_four_chars_pass_and_sixty_five_fail() {
        assert!(check(None, Some(&"a".repeat(64))).is_empty());
        assert!(!check(None, Some(&"a".repeat(65))).is_empty());
    }

    #[test]
    #[ignore = "step 3"]
    fn uppercase_and_underscores_are_errors() {
        assert!(!check(None, Some("Bad")).is_empty());
        assert!(!check(None, Some("bad_name")).is_empty());
        assert!(!check(None, Some("bad name")).is_empty());
    }

    #[test]
    #[ignore = "step 3"]
    fn misplaced_hyphens_are_errors() {
        assert!(!check(None, Some("-lead")).is_empty());
        assert!(!check(None, Some("trail-")).is_empty());
        assert!(!check(None, Some("dou--ble")).is_empty());
    }

    #[test]
    #[ignore = "step 3"]
    fn must_match_the_directory_name() {
        let findings = check(Some("other-dir"), Some("my-skill"));
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Error);
    }

    #[test]
    #[ignore = "step 3"]
    fn every_finding_is_an_error() {
        let findings = check(Some("x"), Some("Bad--Name-"));
        assert!(!findings.is_empty());
        assert!(findings.iter().all(|f| f.severity == Severity::Error));
    }
}
