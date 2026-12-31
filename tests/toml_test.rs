use std::collections::HashMap;
use std::fs;
use std::iter::Peekable;
use std::path::{Path, PathBuf};
use std::str::Chars;

use tomlstone::{Table, Value, parse};

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/toml-test");

#[derive(Debug)]
enum Expected {
    Text(String),
    Array(Vec<Expected>),
    Table(HashMap<String, Expected>),
}

struct Reader<'a> {
    rest: Peekable<Chars<'a>>,
}

impl Reader<'_> {
    fn next(&mut self) -> char {
        self.rest.next().expect("the expected values end early")
    }

    fn token(&mut self) -> char {
        while self
            .rest
            .next_if(|c| c.is_whitespace() || *c == ',')
            .is_some()
        {}
        self.next()
    }

    fn unit(&mut self) -> u32 {
        (0..4).fold(0, |unit, _| {
            unit << 4 | self.next().to_digit(16).expect("a hexadecimal digit")
        })
    }

    fn escaped(&mut self) -> char {
        match self.next() {
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => match self.unit() {
                high @ 0xd800..0xdc00 => {
                    assert_eq!((self.next(), self.next()), ('\\', 'u'));
                    let low = self.unit() - 0xdc00;
                    char::from_u32(0x1_0000 + ((high - 0xd800) << 10 | low))
                        .expect("a surrogate pair")
                }
                unit => char::from_u32(unit).expect("a scalar value"),
            },
            c => c,
        }
    }

    fn string(&mut self) -> String {
        let mut text = String::new();
        loop {
            match self.next() {
                '"' => return text,
                '\\' => text.push(self.escaped()),
                c => text.push(c),
            }
        }
    }

    fn value(&mut self, first: char) -> Expected {
        match first {
            '"' => Expected::Text(self.string()),
            '[' => {
                let mut items = Vec::new();
                loop {
                    match self.token() {
                        ']' => return Expected::Array(items),
                        first => items.push(self.value(first)),
                    }
                }
            }
            '{' => {
                let mut table = HashMap::new();
                loop {
                    match self.token() {
                        '}' => return Expected::Table(table),
                        '"' => {
                            let key = self.string();
                            assert_eq!(self.token(), ':');
                            let first = self.token();
                            assert!(table.insert(key, self.value(first)).is_none());
                        }
                        c => panic!("{c} starts no key"),
                    }
                }
            }
            c => panic!("{c} starts no value"),
        }
    }
}

fn files(directory: &Path) -> Vec<PathBuf> {
    fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| {
            if path.is_dir() {
                files(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

fn documents(kind: &str) -> Vec<PathBuf> {
    let mut documents = files(&Path::new(DATA).join(kind));
    documents.retain(|path| {
        path.extension()
            .is_some_and(|extension| extension == "toml")
    });
    documents.sort();
    assert_ne!(documents, Vec::<PathBuf>::new());
    documents
}

fn normalized(datetime: &str) -> String {
    let mut text = datetime.to_ascii_uppercase().replace(' ', "T");
    if let Some(colon) = text.find(':')
        && !text[colon + 3..].starts_with(':')
    {
        text.insert_str(colon + 3, ":00");
    }
    match text.split_once('.') {
        Some((seconds, tail)) => {
            let zone = tail.trim_start_matches(|c: char| c.is_ascii_digit());
            let fraction = tail[..tail.len() - zone.len()].trim_end_matches('0');
            format!("{seconds}.{fraction}{zone}")
        }
        None => text,
    }
}

fn is_scalar(value: &Value, kind: &str, text: &str) -> bool {
    match value {
        Value::String(string) => kind == "string" && string == text,
        Value::Integer(integer) => kind == "integer" && text.parse() == Ok(*integer),
        Value::Float(float) => {
            kind == "float"
                && text.parse().is_ok_and(|expected: f64| {
                    expected.to_bits() == float.to_bits() || (expected.is_nan() && float.is_nan())
                })
        }
        Value::Boolean(boolean) => kind == "bool" && text == boolean.to_string(),
        Value::Datetime(datetime) => {
            matches!(
                kind,
                "datetime" | "datetime-local" | "date-local" | "time-local"
            ) && normalized(datetime) == normalized(text)
        }
        Value::Array(_) | Value::Table(_) => false,
    }
}

fn is_expected(value: &Value, expected: &Expected) -> bool {
    match (value, expected) {
        (Value::Array(items), Expected::Array(expected)) => {
            items.len() == expected.len()
                && items
                    .iter()
                    .zip(expected)
                    .all(|(item, expected)| is_expected(item, expected))
        }
        (Value::Table(table), Expected::Table(expected)) => has_expected(table, expected),
        (_, Expected::Table(tag)) => match (tag.get("type"), tag.get("value")) {
            (Some(Expected::Text(kind)), Some(Expected::Text(text))) => {
                is_scalar(value, kind, text)
            }
            _ => false,
        },
        _ => false,
    }
}

fn has_expected(table: &Table, expected: &HashMap<String, Expected>) -> bool {
    table.entries().len() == expected.len()
        && table.entries().iter().all(|entry| {
            expected
                .get(&*entry.key)
                .is_some_and(|expected| is_expected(&entry.value, expected))
        })
}

#[test]
fn a_valid_document_gives_the_expected_values() {
    for path in documents("valid") {
        let text = fs::read_to_string(&path).unwrap();
        let json = fs::read_to_string(path.with_extension("json")).unwrap();
        let mut reader = Reader {
            rest: json.chars().peekable(),
        };
        let first = reader.token();
        let Expected::Table(expected) = reader.value(first) else {
            panic!("{} has no table of expected values", path.display());
        };
        let table = parse(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert!(
            has_expected(&table, &expected),
            "{} gives {table:#?} instead of {expected:#?}",
            path.display()
        );
    }
}

#[test]
fn an_invalid_document_is_refused() {
    for path in documents("invalid") {
        if let Ok(text) = fs::read_to_string(&path) {
            assert!(parse(&text).is_err(), "{} is accepted", path.display());
        }
    }
}
