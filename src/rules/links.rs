//! The `links` rule.

use super::Rule;
use crate::finding::Finding;
use crate::skill::Skill;

/// Errors for every relative link in the body whose target does not exist.
///
/// Targets are resolved relative to the directory that contains the
/// `SKILL.md`. These are ignored: `http://` and `https://` URLs, `mailto:`
/// links, and pure anchors such as `#usage`. A `#fragment` after a file path
/// (`guide.md#setup`) is stripped before checking the file. The message must
/// contain the missing target exactly as written in the Markdown.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinksRule;

impl Rule for LinksRule {
    fn id(&self) -> &'static str {
        "links"
    }

    fn check(&self, _skill: &Skill) -> Vec<Finding> {
        todo!(
            "step 5: extract Markdown link targets from the body and check each relative one exists"
        )
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::finding::Severity;
    use crate::skill::Skill;
    use crate::skill::testing::skill;

    /// Build a skill whose `SKILL.md` lives in `dir`, with the given body.
    fn skill_in(dir: &Path, body: &str) -> Skill {
        let mut s = skill(None, Some("demo"), Some("irrelevant"), body);
        s.path = dir.join("SKILL.md");
        s
    }

    #[test]
    fn id_is_links() {
        assert_eq!(LinksRule.id(), "links");
    }

    #[test]
    #[ignore = "step 5"]
    fn existing_relative_link_passes() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir(tmp.path().join("references")).unwrap();
        std::fs::write(tmp.path().join("references/api.md"), "# API").unwrap();

        let s = skill_in(tmp.path(), "See [the API](references/api.md).\n");
        assert!(LinksRule.check(&s).is_empty());
    }

    #[test]
    #[ignore = "step 5"]
    fn missing_relative_link_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        let s = skill_in(tmp.path(), "See [the API](references/api.md).\n");

        let findings = LinksRule.check(&s);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, Severity::Error);
        assert_eq!(findings[0].rule, "links");
        assert!(findings[0].message.contains("references/api.md"));
    }

    #[test]
    #[ignore = "step 5"]
    fn urls_mailto_and_anchors_are_ignored() {
        let tmp = tempfile::tempdir().unwrap();
        let body = "[a](https://example.com) [b](http://example.com) \
                    [c](mailto:me@example.com) [d](#usage)\n";
        assert!(LinksRule.check(&skill_in(tmp.path(), body)).is_empty());
    }

    #[test]
    #[ignore = "step 5"]
    fn fragments_are_stripped_before_checking() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("guide.md"), "# Guide").unwrap();
        let s = skill_in(tmp.path(), "[setup](guide.md#setup)\n");
        assert!(LinksRule.check(&s).is_empty());
    }

    #[test]
    #[ignore = "step 5"]
    fn each_missing_link_gets_its_own_finding() {
        let tmp = tempfile::tempdir().unwrap();
        let s = skill_in(tmp.path(), "[a](one.md)\n\n[b](two.md)\n");
        assert_eq!(LinksRule.check(&s).len(), 2);
    }

    #[test]
    #[ignore = "step 5"]
    fn a_body_without_links_passes() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(
            LinksRule
                .check(&skill_in(tmp.path(), "No links here.\n"))
                .is_empty()
        );
    }
}
