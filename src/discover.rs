//! Finding `SKILL.md` files on disk.

use std::path::PathBuf;

/// Directory names that are never searched.
pub const SKIP_DIRS: [&str; 3] = ["target", ".git", "node_modules"];

/// Expand the paths given on the command line into `SKILL.md` files.
///
/// * A path that is a file is returned as given, whatever it is called.
/// * A path that is a directory is walked recursively; every file named exactly
///   `SKILL.md` is returned. Directories listed in [`SKIP_DIRS`] are not
///   entered.
/// * Paths that do not exist are skipped.
///
/// The result is sorted and has no duplicates.
pub fn find_skill_files(_paths: &[PathBuf]) -> Vec<PathBuf> {
    todo!(
        "step 6: walk directories with walkdir, filter on the file name, skip SKIP_DIRS, sort + dedup"
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    fn touch(root: &Path, relative: &str) -> PathBuf {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "x").unwrap();
        path
    }

    #[test]
    #[ignore = "step 6"]
    fn finds_skill_files_recursively_and_sorted() {
        let tmp = tempfile::tempdir().unwrap();
        let b = touch(tmp.path(), "b/SKILL.md");
        let a = touch(tmp.path(), "a/nested/SKILL.md");
        touch(tmp.path(), "a/README.md");

        let found = find_skill_files(&[tmp.path().to_path_buf()]);
        assert_eq!(found, [a, b]);
    }

    #[test]
    #[ignore = "step 6"]
    fn skips_target_git_and_node_modules() {
        let tmp = tempfile::tempdir().unwrap();
        let keep = touch(tmp.path(), "keep/SKILL.md");
        touch(tmp.path(), "target/x/SKILL.md");
        touch(tmp.path(), ".git/x/SKILL.md");
        touch(tmp.path(), "node_modules/x/SKILL.md");

        assert_eq!(find_skill_files(&[tmp.path().to_path_buf()]), [keep]);
    }

    #[test]
    #[ignore = "step 6"]
    fn explicit_files_are_kept_as_given() {
        let tmp = tempfile::tempdir().unwrap();
        let odd = touch(tmp.path(), "notes.md");
        assert_eq!(find_skill_files(std::slice::from_ref(&odd)), [odd]);
    }

    #[test]
    #[ignore = "step 6"]
    fn missing_paths_are_skipped_and_duplicates_removed() {
        let tmp = tempfile::tempdir().unwrap();
        let one = touch(tmp.path(), "one/SKILL.md");
        let paths = [
            tmp.path().to_path_buf(),
            one.clone(),
            tmp.path().join("does-not-exist"),
        ];
        assert_eq!(find_skill_files(&paths), [one]);
    }

    #[test]
    #[ignore = "step 6"]
    fn finds_the_five_repo_fixtures() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        assert_eq!(find_skill_files(&[root]).len(), 5);
    }
}
