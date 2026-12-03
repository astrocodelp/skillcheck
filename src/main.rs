//! Command line entry point. Parses arguments, calls the library, maps the
//! outcome to an exit code. No lint logic lives here.

use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Context;
use clap::{Parser, ValueEnum};
use skillcheck::{SkillError, check_paths, into_reportable, report};

/// A fast linter for SKILL.md files (Agent Skills format).
#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// Files or directories to check.
    #[arg(value_name = "PATHS", default_value = ".")]
    paths: Vec<PathBuf>,

    /// Output format.
    #[arg(long, value_enum, default_value_t = Format::Human)]
    format: Format,

    /// Treat warnings as errors when choosing the exit code.
    #[arg(long)]
    strict: bool,

    /// Print nothing; rely on the exit code.
    #[arg(long, short)]
    quiet: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Format {
    Human,
    Json,
}

/// Exit codes: 0 clean, 1 findings, 2 usage or I/O problem.
fn run() -> anyhow::Result<ExitCode> {
    let cli = Cli::parse();

    let results = check_paths(&cli.paths);
    if results.is_empty() {
        eprintln!("skillcheck: no SKILL.md files found");
        return Ok(ExitCode::from(2));
    }
    let io_failed = results
        .iter()
        .any(|(_, outcome)| matches!(outcome, Err(SkillError::Io { .. })));
    let results = into_reportable(results);

    if !cli.quiet {
        match cli.format {
            Format::Human => {
                let color =
                    std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
                report::print_human(&results, color);
            }
            Format::Json => {
                report::print_json(&results).context("failed to write the JSON report")?;
            }
        }
    }

    if io_failed {
        return Ok(ExitCode::from(2));
    }
    let (errors, warnings) = report::count(&results);
    let failed = errors > 0 || (cli.strict && warnings > 0);
    Ok(ExitCode::from(u8::from(failed)))
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(err) => {
            eprintln!("skillcheck: {err:#}");
            ExitCode::from(2)
        }
    }
}
