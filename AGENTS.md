# AI Assistant Guide for tomlstone

## Project Overview

`tomlstone` is a Rust library that reads a [TOML 1.1.0](https://toml.io/en/v1.1.0)
document into a tree of tables, which keeps the order and the line of every
key and borrows its strings from the input.

| Path | Contents |
| --- | --- |
| `src/lib.rs` | `Error`, `Value`, `Entry`, and `Table` with its index |
| `src/parser/mod.rs` | `parse`, and lines, keys, headers, pairs, arrays, inline tables, and scalars |
| `src/parser/tables.rs` | The tables that dotted keys and headers open |
| `src/parser/strings.rs` | The four kinds of string and their escapes |
| `src/parser/number.rs` | Integers and floats |
| `src/parser/date.rs` | Dates and times |
| `tests/parse.rs`, `tests/toml_test.rs` | The tests of each form and error, and the comparison with toml-test |
| `benches/speed.rs` | The times next to those of the `toml` crate |
| `fuzz/` | The fuzz target `parse`, a workspace of its own |

Read [`docs/architecture.md`](docs/architecture.md) before changing how data
flows, and update it in the same change. Read
[`docs/claude/ci.md`](docs/claude/ci.md) before changing a workflow, Dependabot,
or the Mergify rules, or when a CI job fails.

## Commands

```sh
cargo test
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo bench
cargo +nightly fuzz run parse -- -runs=100000
```

## Code Conventions

- The crate has no `unsafe`, calls no C code, and has no dependency. `toml` is
  a dev-dependency for the benchmark. A new dependency needs the approval of
  the maintainer and an exact version when it is a dev-dependency.
- Every public item has a doc comment that says what it is or returns, and when
  it fails. Source files carry no other comments. Add one only when the
  maintainer asks for it.
- Clippy pedantic passes with `-D warnings`. The lints that are off stand in
  `[lints.clippy]` of `Cargo.toml`, and no file adds an `#[allow]`.
- The result of a parse follows TOML 1.1.0. Where the specification and the
  `toml` crate differ, the specification decides, and a test names the case.
- A crafted document never causes a panic, a stack overflow, or work that grows
  faster than the document.
- Code, tests, commits, and documentation are in English. Characters outside
  ASCII in tests are written as `\u{...}` escapes.
- A test checks one behavior and is named as a sentence.

## Pull Requests

- Commit messages and pull request titles follow Conventional Commits and are a
  single line.
- Put `!` before the colon of the title of a pull request that breaks the public
  API on purpose, such as `feat!: ...`. Without it the job `semver` fails.
- Open a pull request as soon as the change is written, formatted, and linted.
  CI runs the tests, the fuzzing, and CodeQL.
- Put the `benchmark` label on a pull request that changes the parser or
  `Table`, and compare the head with the base.
- Describe a change by what it does for this crate. No file, commit, or pull
  request names a project that depends on the crate.
- Only the maintainer pushes a version tag, because the tag publishes the crate.
