# skillcheck

A fast linter for SKILL.md files (Agent Skills format).

It checks the frontmatter (`name`, `description`), the length of the body and
that every relative link in the body points at a file that exists. The rules
follow the [Agent Skills specification](https://agentskills.io/specification).

## Install

Once published:

```sh
cargo install skillcheck
```

From source meanwhile:

```sh
git clone https://github.com/astrocodelp/skillcheck
cd skillcheck
cargo install --path .
```

## Usage

```sh
skillcheck                      # check every SKILL.md under the current directory
skillcheck skills/ my/SKILL.md  # check directories and files
skillcheck --format json .      # machine readable output
skillcheck --strict .           # warnings also fail the run
skillcheck --quiet .            # no output, exit code only
```

Exit codes:

| Code | Meaning |
| ---- | ------- |
| 0 | No errors (and no warnings with `--strict`) |
| 1 | Errors found (or warnings with `--strict`) |
| 2 | Usage or I/O error, or no SKILL.md files found |

Colour is used only when stdout is a terminal, and never when `NO_COLOR` is set.

## Rules

| Rule | Severity | Checks |
| ---- | -------- | ------ |
| `name` | error | Required, 1-64 chars, lowercase letters, digits and hyphens, no leading, trailing or double hyphen, matches the directory name |
| `description` | error / warning | Required, 1-1024 chars; warns when shorter than 20 chars or when it does not say when to use the skill |
| `length` | warning | Body longer than 500 lines |
| `links` | error | A relative link in the body points at a file that does not exist |

## Output example

```text
skills/Bad_Name/SKILL.md
  error[name] name must contain only lowercase letters, digits and hyphens
skills/missing-link/SKILL.md
  error[links] broken link: references/api.md

errors: 2, warnings: 0
```

```sh
$ skillcheck --format json skills/missing-link
{
  "files": [
    {
      "path": "skills/missing-link/SKILL.md",
      "findings": [
        { "rule": "links", "severity": "error", "message": "broken link: references/api.md" }
      ]
    }
  ],
  "errors": 1,
  "warnings": 0
}
```

## Built while learning Rust

This project is a guided scaffold for learning Rust in a day. The plan, step by
step, is in [TASKS.md](./TASKS.md).

## License

Licensed under either of [Apache License, Version 2.0](./LICENSE-APACHE) or
[MIT license](./LICENSE-MIT) at your option.
