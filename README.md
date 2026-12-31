# tomlstone

Parser of [TOML 1.1.0](https://toml.io/en/v1.1.0). It reads a document into a tree of tables that keeps the keys in the order of the document and the line of each key, so a program can name the line of a wrong setting. Keys and strings without escapes borrow from the input. The crate has no dependencies and no `unsafe`.

## Installation

```bash
cargo add tomlstone
```

## Usage

```rust
use tomlstone::{Error, Value};

const TEXT: &str = r#"
title = "example"

[window]
size = [120, 40]
opacity = "high"
"#;

fn main() -> Result<(), Error> {
    let document = tomlstone::parse(TEXT)?;
    assert_eq!(document.get("title"), Some(&Value::String("example".into())));

    let Some(Value::Table(window)) = document.get("window") else {
        panic!("the document has a window table");
    };
    for entry in window.entries() {
        match (&*entry.key, &entry.value) {
            ("size", Value::Array(size)) => assert_eq!(size.len(), 2),
            ("opacity", Value::Float(opacity)) => println!("opacity {opacity}"),
            (key, _) => println!("line {}: `{key}` has a wrong value", entry.line),
        }
    }

    let error = tomlstone::parse("a = 1\na = 2").unwrap_err();
    assert_eq!(error.to_string(), "line 2: key `a` is defined twice");
    Ok(())
}
```

## Contents

| Item | Contents |
| --- | --- |
| `parse` | Reads a document into its root `Table` |
| `Table` | The keys of a table, with `entries` in the order of the document and `get` for one key |
| `Entry` | A key with its value and the line where the document first names it |
| `Value` | A string, an integer, a float, a boolean, a date-time, an array, or a table |
| `Error` | The first error, with `line` and `message` |

`parse` reads tables, arrays of tables, dotted keys, inline tables, arrays, the four kinds of string, integers in four bases, floats, booleans, and dates and times. An integer is an `i64`, and one outside its range is an error. A float is the nearest `f64`, and one outside its range is infinite. A date, a time, or a date-time is checked for its form and for the range of each field, and `Value::Datetime` holds its text as the document writes it. A time may leave out its seconds, as in `07:32`, which TOML reads as `07:32:00`.

A value lies at most 64 levels below its table header, and a header names at most 64 levels below its first key. A document that nests deeper is refused. A table with many keys is indexed by a hash map, so the time of a parse grows in proportion to the length of the document.

Two tables are equal when they have the same keys with equal values. The order of the keys, their lines, and the form in which the document writes a table make no difference, so `a.b = 1` equals `[a]` with `b = 1`. The slices that `entries` returns also compare the order of the keys.

`parse` takes a `&str`, so a file that is not UTF-8 is refused by `std::fs::read_to_string` before it reaches the parser. The crate does not write TOML and does not depend on `serde`. [docs/architecture.md](https://github.com/riya-amemiya/tomlstone/blob/main/docs/architecture.md) explains how the modules work.

## Tests

`cargo test` runs the tests of each form and of each error, and every document that [toml-test](https://github.com/toml-lang/toml-test) lists for TOML 1.1.0, as packaged in `toml-test-data` 2.14.1. The 218 valid documents are compared with their expected values, and the 494 invalid ones are refused. The documents and their license are in `tests/data/toml-test`.

## Benchmark

```bash
cargo bench
```

It prints the times of this crate next to those of the [`toml`](https://crates.io/crates/toml) crate, which reads each document into a `toml::Table` and into a `toml::de::DeTable`. The `benchmark` label on a pull request runs the same benchmark on its base and its head.

## Fuzzing

```bash
cargo +nightly install cargo-fuzz --locked
cargo +nightly fuzz run parse
```

The target parses the input, checks the line of each key and of each error, and compares the values of an accepted document with those that the `toml` crate reads.

## License

[MIT](LICENSE). The test data under `tests/data/toml-test` is under the MIT license of the TOML authors.
