//! Loading a `SKILL.md` into memory.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::SkillError;

/// The YAML block at the top of a `SKILL.md`.
///
/// Only the two fields every rule needs are typed. Everything else
/// (`license`, `allowed-tools`, `metadata`, ...) lands in [`Frontmatter::extra`]
/// so unknown keys never cause a parse failure.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Frontmatter {
    /// The skill name. `None` when the key is missing.
    pub name: Option<String>,
    /// What the skill does and when to use it. `None` when the key is missing.
    pub description: Option<String>,
    /// All other keys, untouched.
    #[serde(flatten)]
    pub extra: BTreeMap<String, yaml_serde::Value>,
}

/// A loaded `SKILL.md`.
#[derive(Debug, Clone)]
pub struct Skill {
    /// Path of the `SKILL.md` file itself.
    pub path: PathBuf,
    /// Name of the directory that contains the file, when there is one.
    pub dir_name: Option<String>,
    /// Parsed frontmatter.
    pub frontmatter: Frontmatter,
    /// Everything after the closing `---` line.
    pub body: String,
}

/// Split `source` into `(yaml, body)`.
///
/// The source must start with a line that is exactly `---`. The YAML is
/// everything up to the next line that is exactly `---`; the body is everything
/// after that closing line. Both slices borrow from `source`, nothing is copied.
///
/// Returns `None` when the file does not start with `---` or the block is never
/// closed.
pub fn split_frontmatter(_source: &str) -> Option<(&str, &str)> {
    todo!("step 1: find the opening and closing `---` lines and return the two slices")
}

impl Skill {
    /// Read and parse the `SKILL.md` at `path`.
    ///
    /// # Errors
    ///
    /// * [`SkillError::Io`] when the file cannot be read.
    /// * [`SkillError::NoFrontmatter`] when [`split_frontmatter`] returns `None`.
    /// * [`SkillError::InvalidYaml`] when the YAML does not parse.
    pub fn load(_path: &Path) -> Result<Skill, SkillError> {
        todo!(
            "step 2: read the file, split the frontmatter, parse it with yaml_serde, fill in Skill"
        )
    }
}

/// Helpers for building a [`Skill`] in unit tests without touching the disk.
#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    /// A skill whose directory is `dir`, with the given frontmatter fields and body.
    pub(crate) fn skill(
        dir: Option<&str>,
        name: Option<&str>,
        description: Option<&str>,
        body: &str,
    ) -> Skill {
        let path = match dir {
            Some(d) => PathBuf::from(d).join("SKILL.md"),
            None => PathBuf::from("SKILL.md"),
        };
        Skill {
            path,
            dir_name: dir.map(str::to_owned),
            frontmatter: Frontmatter {
                name: name.map(str::to_owned),
                description: description.map(str::to_owned),
                extra: BTreeMap::new(),
            },
            body: body.to_owned(),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_keeps_unknown_keys_in_extra() {
        let yaml = "name: demo\ndescription: Does a thing\nlicense: MIT\nallowed-tools: Read\n";
        let fm: Frontmatter = yaml_serde::from_str(yaml).unwrap();
        assert_eq!(fm.name.as_deref(), Some("demo"));
        assert_eq!(fm.description.as_deref(), Some("Does a thing"));
        assert_eq!(fm.extra.len(), 2);
        assert!(fm.extra.contains_key("license"));
        assert!(fm.extra.contains_key("allowed-tools"));
    }

    #[test]
    fn frontmatter_fields_are_optional() {
        let fm: Frontmatter = yaml_serde::from_str("license: MIT\n").unwrap();
        assert_eq!(fm.name, None);
        assert_eq!(fm.description, None);
    }

    #[test]
    #[ignore = "step 1"]
    fn split_returns_yaml_and_body() {
        let src = "---\nname: x\n---\n# Title\n";
        assert_eq!(split_frontmatter(src), Some(("name: x\n", "# Title\n")));
    }

    #[test]
    #[ignore = "step 1"]
    fn split_allows_empty_frontmatter() {
        assert_eq!(split_frontmatter("---\n---\nbody"), Some(("", "body")));
    }

    #[test]
    #[ignore = "step 1"]
    fn split_requires_leading_delimiter() {
        assert_eq!(split_frontmatter("# Title\n---\nname: x\n---\n"), None);
        assert_eq!(split_frontmatter(""), None);
    }

    #[test]
    #[ignore = "step 1"]
    fn split_requires_closing_delimiter() {
        assert_eq!(split_frontmatter("---\nname: x\n"), None);
    }

    #[test]
    #[ignore = "step 1"]
    fn split_ignores_dashes_inside_the_body() {
        let src = "---\nname: x\n---\nbody\n---\nmore\n";
        assert_eq!(
            split_frontmatter(src),
            Some(("name: x\n", "body\n---\nmore\n"))
        );
    }

    fn write_skill(dir: &Path, folder: &str, content: &str) -> PathBuf {
        let skill_dir = dir.join(folder);
        std::fs::create_dir_all(&skill_dir).unwrap();
        let path = skill_dir.join("SKILL.md");
        std::fs::write(&path, content).unwrap();
        path
    }

    #[test]
    #[ignore = "step 2"]
    fn load_reads_a_valid_skill() {
        let tmp = tempfile::tempdir().unwrap();
        let src = "---\nname: my-skill\ndescription: Use when testing.\n---\n# Hi\n";
        let path = write_skill(tmp.path(), "my-skill", src);

        let skill = Skill::load(&path).unwrap();
        assert_eq!(skill.path, path);
        assert_eq!(skill.dir_name.as_deref(), Some("my-skill"));
        assert_eq!(skill.frontmatter.name.as_deref(), Some("my-skill"));
        assert_eq!(skill.body, "# Hi\n");
    }

    #[test]
    #[ignore = "step 2"]
    fn load_reports_missing_frontmatter() {
        let tmp = tempfile::tempdir().unwrap();
        let path = write_skill(tmp.path(), "plain", "# Just markdown\n");
        let err = Skill::load(&path).unwrap_err();
        assert!(matches!(err, SkillError::NoFrontmatter { .. }));
    }

    #[test]
    #[ignore = "step 2"]
    fn load_reports_invalid_yaml() {
        let tmp = tempfile::tempdir().unwrap();
        let path = write_skill(tmp.path(), "broken", "---\nname: [unclosed\n---\nbody\n");
        let err = Skill::load(&path).unwrap_err();
        assert!(matches!(err, SkillError::InvalidYaml { .. }));
    }

    #[test]
    #[ignore = "step 2"]
    fn load_reports_io_errors() {
        let tmp = tempfile::tempdir().unwrap();
        let err = Skill::load(&tmp.path().join("nope").join("SKILL.md")).unwrap_err();
        assert!(matches!(err, SkillError::Io { .. }));
    }
}
