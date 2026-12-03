//! The `length` rule.

use super::Rule;
use crate::finding::Finding;
use crate::skill::Skill;

/// Most lines a `SKILL.md` body should have before we nag.
pub const MAX_BODY_LINES: usize = 500;

/// Warns when the body is longer than [`MAX_BODY_LINES`] lines.
///
/// Keep `SKILL.md` short and move detail into files it links to, so an agent
/// only loads what it needs.
#[derive(Debug, Clone, Copy, Default)]
pub struct LengthRule;

impl Rule for LengthRule {
    fn id(&self) -> &'static str {
        "length"
    }

    fn check(&self, _skill: &Skill) -> Vec<Finding> {
        todo!("step 4: count the body lines, warn above MAX_BODY_LINES")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::finding::Severity;
    use crate::skill::testing::skill;

    fn check_lines(n: usize) -> Vec<Finding> {
        let body = "line\n".repeat(n);
        LengthRule.check(&skill(None, Some("demo"), Some("irrelevant"), &body))
    }

    #[test]
    fn id_is_length() {
        assert_eq!(LengthRule.id(), "length");
    }

    #[test]
    #[ignore = "step 4"]
    fn short_body_passes() {
        assert!(check_lines(10).is_empty());
    }

    #[test]
    #[ignore = "step 4"]
    fn exactly_the_limit_passes() {
        assert!(check_lines(MAX_BODY_LINES).is_empty());
    }

    #[test]
    #[ignore = "step 4"]
    fn one_over_the_limit_warns() {
        let findings = check_lines(MAX_BODY_LINES + 1);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Warning);
        assert_eq!(findings[0].rule, "length");
    }
}
