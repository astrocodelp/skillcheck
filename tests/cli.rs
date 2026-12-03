//! End-to-end tests: run the real binary against the fixtures in `tests/fixtures`.
//!
//! Every test is ignored until step 8 of TASKS.md.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use assert_cmd::Command;
use predicates::prelude::*;

/// The compiled `skillcheck` binary, run from the package root so the relative
/// fixture paths below resolve.
fn skillcheck() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_skillcheck"));
    cmd.current_dir(env!("CARGO_MANIFEST_DIR"));
    cmd
}

/// Run with `--format json` on one fixture and parse stdout.
fn json_for(fixture: &str, expected_code: i32) -> serde_json::Value {
    let assert = skillcheck()
        .args([
            "--format",
            "json",
            format!("tests/fixtures/{fixture}").as_str(),
        ])
        .assert()
        .code(expected_code);
    serde_json::from_slice(&assert.get_output().stdout).unwrap()
}

#[test]
#[ignore = "step 8"]
fn good_fixture_exits_zero() {
    skillcheck()
        .arg("tests/fixtures/good-skill")
        .assert()
        .success();
}

#[test]
#[ignore = "step 8"]
fn bad_name_exits_one() {
    skillcheck()
        .arg("tests/fixtures/Bad_Name")
        .assert()
        .code(1)
        .stdout(predicate::str::contains("error[name]"));
}

#[test]
#[ignore = "step 8"]
fn missing_frontmatter_exits_one() {
    skillcheck()
        .arg("tests/fixtures/no-frontmatter")
        .assert()
        .code(1);
}

#[test]
#[ignore = "step 8"]
fn missing_link_exits_one() {
    skillcheck()
        .arg("tests/fixtures/missing-link")
        .assert()
        .code(1)
        .stdout(predicate::str::contains("references/api.md"));
}

#[test]
#[ignore = "step 8"]
fn warnings_only_exit_zero_unless_strict() {
    skillcheck()
        .arg("tests/fixtures/long-body")
        .assert()
        .success();
    skillcheck()
        .args(["--strict", "tests/fixtures/long-body"])
        .assert()
        .code(1);
}

#[test]
#[ignore = "step 8"]
fn quiet_prints_nothing_but_keeps_the_exit_code() {
    skillcheck()
        .args(["--quiet", "tests/fixtures/Bad_Name"])
        .assert()
        .code(1)
        .stdout(predicate::str::is_empty());
}

#[test]
#[ignore = "step 8"]
fn no_skills_found_exits_two() {
    skillcheck()
        .arg("tests/fixtures/does-not-exist")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("no SKILL.md"));
}

#[test]
#[ignore = "step 8"]
fn json_output_for_a_clean_skill() {
    let json = json_for("good-skill", 0);
    assert_eq!(json["errors"], 0);
    assert_eq!(json["warnings"], 0);
    assert_eq!(json["files"].as_array().unwrap().len(), 1);
}

#[test]
#[ignore = "step 8"]
fn json_output_counts_errors() {
    let json = json_for("missing-link", 1);
    assert_eq!(json["errors"], 1);
    assert_eq!(json["warnings"], 0);
    assert_eq!(json["files"][0]["findings"][0]["rule"], "links");
}

#[test]
#[ignore = "step 8"]
fn json_output_counts_warnings() {
    let json = json_for("long-body", 0);
    assert_eq!(json["errors"], 0);
    assert_eq!(json["warnings"], 1);
}

#[test]
#[ignore = "step 8"]
fn no_color_env_removes_escape_codes() {
    skillcheck()
        .env("NO_COLOR", "1")
        .arg("tests/fixtures/Bad_Name")
        .assert()
        .code(1)
        .stdout(predicate::str::contains("\u{1b}").not());
}

#[test]
fn help_works_without_any_step_done() {
    skillcheck()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("--strict"));
}
