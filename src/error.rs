//! The library error type.

use std::path::PathBuf;

use thiserror::Error;

/// Everything that can go wrong while loading a single `SKILL.md`.
///
/// Lint findings are *not* errors: a skill with a bad name still loads fine.
/// These variants mean the file could not be turned into a [`crate::Skill`].
#[derive(Debug, Error)]
pub enum SkillError {
    /// The file could not be read.
    #[error("cannot read {}: {source}", .path.display())]
    Io {
        /// File we tried to read.
        path: PathBuf,
        /// Underlying I/O error.
        source: std::io::Error,
    },

    /// The file does not start with a `---` delimited frontmatter block.
    #[error("{}: no YAML frontmatter found (expected a leading `---` block)", .path.display())]
    NoFrontmatter {
        /// File that lacks frontmatter.
        path: PathBuf,
    },

    /// The frontmatter block exists but is not valid YAML for our schema.
    #[error("{}: invalid YAML frontmatter: {source}", .path.display())]
    InvalidYaml {
        /// File with the bad frontmatter.
        path: PathBuf,
        /// Underlying YAML error.
        source: yaml_serde::Error,
    },
}
